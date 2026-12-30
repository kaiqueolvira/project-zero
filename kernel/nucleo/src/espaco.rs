//! Memória dos programas (spec K03): páginas trazidas só quando usadas, cópia ao gravar, seções
//! compartilhadas e paginação em disco. As regras vêm de `Regioes`; aqui elas viram tabelas.
//!
//! Cada item de tabela de um programa está em um destes estados:
//! - zero: a página nunca foi usada, ou é de uma seção e ainda não foi vista por aqui;
//! - presente: ligada a um quadro, que é da seção se tiver `DA_SECAO`;
//! - `GUARDADA`: o quadro existe, mas a proteção atual não deixa ninguém usá-lo;
//! - `EM_TROCA`: o conteúdo está no disco, no lugar dado pelo endereço.
//!
//! As páginas de um arquivo só vêm quando alguém as toca, e quem as traz é a dona dos volumes. Por
//! isso um toque pode responder com uma `Falta`: quem tocou pede a página, espera e tenta de novo.
//! As que ninguém mudou saem da memória sem ir ao disco, porque o arquivo já as tem.

use crate::memoria::{self, espelho, FIM_DO_USUARIO, INICIO_DO_USUARIO, RESERVA};
use crate::processos::{limpar, Exec};
use crate::{diga, relogio, troca};
use crate::arquivos::Op as OpArquivo;
use crate::mapeados::Op as OpMapa;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::sync::Arc;
use alloc::vec::Vec;
use basculante_comum::estado::{Erro, Id, Tipo};
use basculante_comum::falhas;
use basculante_comum::imagem::{Acerto, Imagem, Zeradas};
use basculante_comum::paginas::*;
use basculante_comum::seguranca::Descritor;
use basculante_comum::regioes::*;
use basculante_comum::PAGINA;

// Bits que o processador ignora.
const DA_SECAO: u64 = 1 << 9;
const EM_TROCA: u64 = 1 << 10;
const GUARDADA: u64 = 1 << 11;

pub struct Espaco {
    pub raiz: u64,
    pub regioes: Regioes,
    pub nome: [u8; 16],
    /// Endereço que o programa quer que receba as falhas dele, ou zero.
    pub tratador: u64,
}

/// De quem é o conteúdo de um quadro. Só quadros com dono podem ir para o disco.
#[derive(Clone, Copy, PartialEq)]
enum Dono {
    Ninguem,
    /// Processo e endereço.
    Processo(Id, u64),
    /// Seção e posição nela.
    Secao(Id, u64),
}

#[derive(Clone, Copy)]
enum Lugar {
    Quadro(u64),
    Troca(u64),
}

/// O que impede um toque de terminar agora, e a dona dos volumes resolve.
#[derive(Clone, Copy)]
pub enum Falta {
    /// A página `de` deste conteúdo de arquivo.
    Pagina { dados: Id, de: u64 },
    /// Memória, tomada por páginas de arquivo mudadas: elas precisam ir ao arquivo antes.
    Lugar,
}

pub enum Parada {
    /// O código da falha do programa.
    Codigo(u32),
    Falta(Falta),
}

struct Conteudo {
    /// Quantas foram prometidas. De um arquivo só contam as mudadas.
    paginas: u64,
    lugares: BTreeMap<u64, Lugar>,
    /// O de um arquivo tem anotadas as páginas que as visões mudaram.
    mudadas: Option<BTreeSet<u64>>,
    /// Em uma seção que só reserva, as páginas que alguém já efetivou.
    efetivadas: Option<BTreeSet<u64>>,
    /// Em um programa, como ele fica na memória e a base que o conteúdo tem.
    imagem: Option<Arc<(Imagem, u64)>>,
    zeradas: Zeradas,
}

pub struct Paginas {
    donos: Vec<Dono>,
    /// Próximo quadro a examinar quando faltar memória.
    ponteiro: usize,
    secoes: BTreeMap<Id, Conteudo>,
    /// Seções de arquivo e o conteúdo que cada uma mantém vivo.
    de_arquivo: BTreeMap<Id, Id>,
    /// Páginas prometidas aos programas e quantas cabem, somando memória e disco.
    pub efetivadas: u64,
    pub limite: u64,
    /// Quantas foram para o disco e voltaram.
    pub saidas: u64,
    pub entradas: u64,
}

impl Paginas {
    pub fn nova() -> Self {
        let total = memoria::com(|g| g.total) as usize;
        Paginas {
            donos: alloc::vec![Dono::Ninguem; total],
            ponteiro: 0,
            secoes: BTreeMap::new(),
            de_arquivo: BTreeMap::new(),
            efetivadas: 0,
            limite: 0,
            saidas: 0,
            entradas: 0,
        }
    }

    /// Chamada quando já se sabe quanta memória e quanto disco há.
    pub fn medir(&mut self) {
        let livres = memoria::com(|g| g.livres()).saturating_sub(RESERVA);
        // Uma parte fica para as tabelas de páginas.
        self.limite = livres - livres / 32 + troca::lugares();
    }
}

fn numero(quadro: u64) -> usize {
    (quadro / PAGINA) as usize
}

/// Bits da tabela para uma proteção, ou `None` se nenhum acesso é permitido.
fn bits(protecao: u32) -> Option<u64> {
    if protecao & GUARDA != 0 || protecao & 0xff <= NADA {
        return None;
    }
    let grava = protecao & (ESCRITA | EXECUCAO_ESCRITA) != 0;
    Some(
        PRESENTE
            | USUARIO
            | if grava { GRAVAVEL } else { 0 }
            | if protecao & 0xff < EXECUCAO { NAO_EXECUTAVEL } else { 0 },
    )
}

/// Tira uma página que já não vale e devolve o que ela ocupava.
fn soltar_item(g: &mut memoria::Gerente, donos: &mut [Dono], item: u64) {
    let onde = item & ENDERECO;
    if item & DA_SECAO != 0 {
        return;
    }
    if item & EM_TROCA != 0 {
        troca::liberar(onde / PAGINA);
    } else {
        donos[numero(onde)] = Dono::Ninguem;
        g.devolver(onde);
    }
}

pub fn erro(f: Falha) -> Erro {
    match f {
        Falha::Parametro => Erro::Parametro,
        Falha::Endereco => Erro::Endereco,
        Falha::NaoSuportado => Erro::NaoSuportado,
        Falha::Ocupado => Erro::Ocupado,
        Falha::Acesso => Erro::AcessoNegado,
        Falha::Alinhamento => Erro::Alinhamento,
        Falha::HandleInvalido => Erro::HandleInvalido,
        Falha::Mapeado => Erro::Mapeado,
    }
}

impl Exec {
    fn espaco(&mut self, p: Id) -> Result<&mut Espaco, Erro> {
        self.espacos.get_mut(&p).ok_or(Erro::NaoEncontrado)
    }

    pub fn novo_espaco(&mut self, p: Id, nome: [u8; 16]) -> Result<(), Erro> {
        self.garantir_folga().ok_or(Erro::SemMemoria)?;
        let raiz = memoria::com(|g| g.novo_espaco()).ok_or(Erro::SemMemoria)?;
        let regioes = Regioes::nova(INICIO_DO_USUARIO, FIM_DO_USUARIO);
        self.espacos.insert(p, Espaco { raiz, regioes, nome, tratador: 0 });
        Ok(())
    }

    /// Desfaz a memória de um processo que já não tem threads.
    pub fn liberar_espaco(&mut self, p: Id) {
        let Some(e) = self.espacos.remove(&p) else { return };
        relogio::acabou(p);
        crate::maquinas::acabou(p);
        self.paginas.efetivadas -= e.regioes.total_cobradas();
        let donos = &mut self.paginas.donos;
        memoria::com(|g| {
            g.percorrer(e.raiz, 0, FIM_DO_USUARIO, &mut |g, _, item| {
                soltar_item(g, donos, item);
                0
            });
            g.liberar_tabelas(e.raiz);
        });
        for (_, _, v) in e.regioes.reservas() {
            if let Some(v) = v {
                if let Some(c) = self.paginas.secoes.get_mut(&v.secao) {
                    c.zeradas.saiu(p, 0, FIM_DO_USUARIO);
                }
                self.estado.soltar(v.secao);
            }
        }
        self.recolher_secoes();
    }

    /// Devolve o que ocupavam as seções que ninguém mais usa.
    pub fn recolher_secoes(&mut self) {
        self.recolher_arquivos();
        self.recolher_chaves();
        // Soltar uma seção pode deixar o conteúdo dela sem uso.
        loop {
            let mortas = self.estado.recolher_secoes();
            if mortas.is_empty() {
                return;
            }
            for s in mortas {
                if let Some(dados) = self.paginas.de_arquivo.remove(&s) {
                    self.estado.soltar(dados);
                } else if self.paginas.secoes.get(&s).is_some_and(|c| c.mudadas.is_some() || c.imagem.is_some()) {
                    // Antes de sair, o que mudou precisa ir ao arquivo, e ele deixa de estar em uso.
                    self.mandar(OpArquivo::Mapa(OpMapa::Soltar { dados: s }), 0);
                } else {
                    self.apagar_conteudo(s);
                }
            }
        }
    }

    /// Devolve a memória do conteúdo de uma seção.
    pub fn apagar_conteudo(&mut self, s: Id) {
        let Some(c) = self.paginas.secoes.remove(&s) else { return };
        self.paginas.efetivadas -= c.paginas;
        for l in c.lugares.into_values() {
            match l {
                Lugar::Troca(t) => troca::liberar(t),
                Lugar::Quadro(q) => {
                    self.paginas.donos[numero(q)] = Dono::Ninguem;
                    memoria::com(|g| g.devolver(q));
                }
            }
        }
    }

    // --- quadros ---

    /// Garante quadros para uma página e as tabelas dela, mandando outras páginas ao disco.
    fn garantir_folga(&mut self) -> Option<()> {
        while memoria::com(|g| g.livres()) <= RESERVA {
            self.despejar()?;
        }
        Some(())
    }

    /// Quadro zerado e ainda sem dono, que por isso não vai para o disco.
    fn quadro(&mut self) -> Option<u64> {
        self.garantir_folga()?;
        memoria::com(|g| g.quadro())
    }

    /// Manda ao disco uma página pouco usada. A escolha dá uma segunda chance: quem foi usada
    /// desde a última passagem fica.
    fn despejar(&mut self) -> Option<()> {
        self.apertar_cache();
        let ha_troca = troca::livres() > 0;
        if !ha_troca && self.paginas.secoes.values().all(|c| c.mudadas.is_none()) {
            return None;
        }
        let n = self.paginas.donos.len();
        for _ in 0..n * 2 + 1 {
            let i = self.paginas.ponteiro;
            self.paginas.ponteiro = (i + 1) % n;
            let dono = self.paginas.donos[i];
            let igual_ao_arquivo = match dono {
                Dono::Secao(secao, de) if self.sem_marca(Visao { secao, de }) => Some((secao, de)),
                _ => None,
            };
            if dono == Dono::Ninguem || !ha_troca && igual_ao_arquivo.is_none() || self.usada(dono) {
                continue;
            }
            let quadro = i as u64 * PAGINA;
            if let Some((s, de)) = igual_ao_arquivo {
                self.esconder(s, de);
                self.paginas.secoes.get_mut(&s).expect("seção dona de quadro").lugares.remove(&de);
                self.paginas.donos[i] = Dono::Ninguem;
                memoria::com(|g| g.devolver(quadro));
                return Some(());
            }
            let lugar = troca::reservar()?;
            // Primeiro ninguém mais alcança o quadro; só depois ele é copiado.
            match dono {
                Dono::Processo(p, e) => {
                    let raiz = self.espacos[&p].raiz;
                    memoria::com(|g| g.por_item(raiz, e, (lugar * PAGINA) | EM_TROCA));
                    limpar(raiz, Some(e));
                }
                Dono::Secao(s, de) => self.esconder(s, de),
                Dono::Ninguem => unreachable!(),
            }
            if troca::gravar(lugar, quadro).is_none() {
                // O disco falhou: tudo volta a ser como era.
                troca::liberar(lugar);
                if let Dono::Processo(p, e) = dono {
                    let raiz = self.espacos[&p].raiz;
                    memoria::com(|g| g.por_item(raiz, e, quadro | GUARDADA));
                }
                return None;
            }
            if let Dono::Secao(s, de) = dono {
                let c = self.paginas.secoes.get_mut(&s).expect("seção dona de quadro");
                c.lugares.insert(de, Lugar::Troca(lugar));
            }
            self.paginas.donos[i] = Dono::Ninguem;
            self.paginas.saidas += 1;
            memoria::com(|g| g.devolver(quadro));
            return Some(());
        }
        None
    }

    /// Endereços em que uma página de seção está à vista.
    fn vistas(&self, secao: Id, de: u64) -> Vec<(u64, u64)> {
        let mut v = Vec::new();
        for e in self.espacos.values() {
            v.extend(e.regioes.onde(secao, de).into_iter().map(|x| (e.raiz, x)));
        }
        v
    }

    /// Diz se a página foi usada desde a última pergunta.
    fn usada(&mut self, dono: Dono) -> bool {
        let lugares = match dono {
            Dono::Processo(p, e) => alloc::vec![(self.espacos[&p].raiz, e)],
            Dono::Secao(s, de) => self.vistas(s, de),
            Dono::Ninguem => return true,
        };
        memoria::com(|g| {
            let mut usada = false;
            for (raiz, e) in lugares {
                let item = g.item(raiz, e);
                if item & PRESENTE != 0 && item & USADA != 0 {
                    // Sem limpar o cache de tradução: um uso não visto só erra a escolha.
                    g.por_item(raiz, e, item & !USADA);
                    usada = true;
                }
            }
            usada
        })
    }

    fn esconder(&mut self, secao: Id, de: u64) {
        for (raiz, e) in self.vistas(secao, de) {
            if memoria::com(|g| g.item(raiz, e) != 0 && g.por_item(raiz, e, 0)) {
                limpar(raiz, Some(e));
            }
        }
    }

    /// Quadro de uma página de seção, criado ou trazido do disco se preciso. A de um arquivo não se
    /// cria aqui.
    fn quadro_da_secao(&mut self, v: Visao) -> Option<u64> {
        let antes = self.paginas.secoes.get(&v.secao)?.lugares.get(&v.de).copied();
        if let Some(Lugar::Quadro(q)) = antes {
            return Some(q);
        }
        if antes.is_none() && self.do_arquivo(v.secao) {
            return None;
        }
        let q = self.quadro()?;
        if let Some(Lugar::Troca(t)) = antes {
            if !self.trazer_do_disco(t, q) {
                return None;
            }
        }
        self.paginas.donos[numero(q)] = Dono::Secao(v.secao, v.de);
        self.paginas.secoes.get_mut(&v.secao)?.lugares.insert(v.de, Lugar::Quadro(q));
        Some(q)
    }

    /// Lê e libera o lugar no disco. Se falhar, devolve o quadro.
    fn trazer_do_disco(&mut self, lugar: u64, quadro: u64) -> bool {
        if troca::ler(lugar, quadro).is_none() {
            memoria::com(|g| g.devolver(quadro));
            return false;
        }
        troca::liberar(lugar);
        self.paginas.entradas += 1;
        true
    }

    // --- páginas ---

    /// Põe na tabela a página que contém `e`, com a proteção atual. Devolve o quadro.
    pub fn trazer(&mut self, p: Id, e: u64) -> Option<u64> {
        let e = e / PAGINA * PAGINA;
        self.garantir_folga()?;
        let x = self.espacos.get(&p)?;
        let (raiz, visao) = (x.raiz, x.regioes.compartilhada(e));
        let mut bits = bits(x.regioes.na_tabela(e));
        if visao.is_some_and(|v| self.sem_marca(v)) {
            bits = bits.map(|b| b & !GRAVAVEL);
        }
        let antes = memoria::com(|g| g.item(raiz, e));
        let (quadro, novo) = if let Some(v) = visao {
            let q = self.quadro_da_secao(v)?;
            (q, bits.map_or(0, |b| q | b | DA_SECAO))
        } else {
            let q = if antes == 0 || antes & DA_SECAO != 0 {
                self.quadro()?
            } else if antes & EM_TROCA != 0 {
                let q = self.quadro()?;
                if !self.trazer_do_disco((antes & ENDERECO) / PAGINA, q) {
                    return None;
                }
                q
            } else {
                antes & ENDERECO
            };
            self.paginas.donos[numero(q)] = Dono::Processo(p, e);
            (q, q | bits.unwrap_or(GUARDADA))
        };
        self.por(raiz, e, antes, novo).then_some(quadro)
    }

    fn por(&mut self, raiz: u64, e: u64, antes: u64, novo: u64) -> bool {
        let certo = memoria::com(|g| g.por_item(raiz, e, novo));
        if antes & PRESENTE != 0 {
            limpar(raiz, Some(e));
        }
        certo
    }

    /// O programa quer usar o endereço. `pilha` é a da thread que toca, que pode crescer.
    pub fn tocar(
        &mut self,
        p: Id,
        pilha: Option<(u64, u64)>,
        e: u64,
        acesso: Acesso,
    ) -> Result<(), Parada> {
        const SEM_MEMORIA: Parada = Parada::Codigo(falhas::SEM_MEMORIA);
        // Com folga, nenhuma página sai da memória até o fim deste toque.
        if self.garantir_folga().is_none() && self.mudadas() > 0 {
            return Err(Parada::Falta(Falta::Lugar));
        }
        if let Some(v) = self.visao_de_arquivo(p, e) {
            let protecao = self.espacos[&p].regioes.consultar(e).map_or(NADA, |c| c.protecao);
            if protecao & GUARDA == 0 && permite(protecao, acesso) {
                if !self.tem_pagina(v.secao, v.de) {
                    return Err(Parada::Falta(Falta::Pagina { dados: v.secao, de: v.de }));
                }
                let muda = acesso == Acesso::Gravar && protecao & (COPIA | EXECUCAO_COPIA) == 0;
                if muda && self.sem_marca(v) && self.cabe(1).is_err() {
                    return Err(Parada::Falta(Falta::Lugar));
                }
            }
        }
        let (estado, secoes) = (&self.estado, &self.paginas.secoes);
        let x = self.espacos.get_mut(&p).ok_or(Parada::Codigo(falhas::ACESSO))?;
        let visao = x.regioes.compartilhada(e);
        let toque = x.regioes.tocar(e, acesso, |v| {
            let fixa = matches!(estado.tipo(v.secao), Some(Tipo::Secao(s)) if !s.gravavel());
            secoes.get(&v.secao).is_some_and(|c| c.zeradas.ausente(v.de) || fixa && c.imagem.is_none() && !c.lugares.contains_key(&v.de))
        });
        // Uma execução proibida também traz a página, se ela não está fechada.
        let trouxe = match toque {
            Toque::Violacao => acesso == Acesso::Executar && x.regioes.consultar(e).is_ok_and(|c| c.protecao > NADA),
            _ => toque == Toque::Certo,
        };
        if let Some((c, v)) = visao.and_then(|v| Some((self.paginas.secoes.get_mut(&v.secao)?, v))) {
            let pagina = e / PAGINA * PAGINA;
            if x.regioes.compartilhada(e).is_none() {
                c.zeradas.deixou(v.de, p, pagina);
            } else if trouxe {
                c.zeradas.usou(v.de, p, pagina);
            }
        }
        match toque {
            Toque::Violacao => Err(Parada::Codigo(falhas::ACESSO)),
            Toque::Certo => {
                if let Some(v) = visao.filter(|v| acesso == Acesso::Gravar && self.sem_marca(*v)) {
                    self.marcar_mudada(v.secao, v.de);
                }
                self.trazer(p, e).map(|_| ()).ok_or(SEM_MEMORIA)
            }
            Toque::Copia => {
                let v = visao.expect("só visão tem cópia");
                self.copiar_pagina(p, e / PAGINA * PAGINA, v).ok_or(SEM_MEMORIA)
            }
            Toque::Guarda => {
                let Some((base, topo)) = pilha.filter(|(b, t)| (*b..*t).contains(&e)) else {
                    return Err(Parada::Codigo(falhas::GUARDA));
                };
                let pagina = e / PAGINA * PAGINA;
                let guardas = x.regioes.guardas(base);
                let coube = self.cabe_nele(p, guardas).is_ok()
                    && self.mudar(p, |r| {
                        let coube = r.descer_pilha(base, pagina);
                        // Sem espaço, até as páginas acima podem ter deixado de ser guarda.
                        Ok((coube, base, if coube { pagina } else { topo }))
                    }) == Ok(true);
                if !coube {
                    return Err(Parada::Codigo(falhas::PILHA));
                }
                self.trazer(p, e).map(|_| ()).ok_or(SEM_MEMORIA)
            }
        }
    }

    /// Dá ao processo a sua própria página, igual à da seção.
    fn copiar_pagina(&mut self, p: Id, e: u64, v: Visao) -> Option<()> {
        // O novo vem antes: sem dono, ele não sai da memória enquanto o outro é trazido.
        let novo = self.quadro()?;
        if self.paginas.secoes.get(&v.secao)?.lugares.contains_key(&v.de) {
            let Some(origem) = self.quadro_da_secao(v) else {
                memoria::com(|g| g.devolver(novo));
                return None;
            };
            // SAFETY: dois quadros inteiros e diferentes, no espelho.
            unsafe {
                core::ptr::copy_nonoverlapping(espelho(origem), espelho(novo), PAGINA as usize)
            };
        }
        let x = self.espacos.get(&p)?;
        let (raiz, protecao) = (x.raiz, x.regioes.na_tabela(e));
        self.paginas.donos[numero(novo)] = Dono::Processo(p, e);
        let antes = memoria::com(|g| g.item(raiz, e));
        self.por(raiz, e, antes, novo | bits(protecao).unwrap_or(GUARDADA)).then_some(())
    }

    /// Aplica uma mudança que devolve o trecho afetado, acerta as tabelas e a conta.
    fn mudar<R>(
        &mut self,
        p: Id,
        f: impl FnOnce(&mut Regioes) -> Result<(R, u64, u64), Falha>,
    ) -> Result<R, Erro> {
        let x = self.espacos.get_mut(&p).ok_or(Erro::NaoEncontrado)?;
        let antes = x.regioes.total_cobradas();
        let (r, inicio, fim) = f(&mut x.regioes).map_err(erro)?;
        let agora = x.regioes.total_cobradas();
        self.paginas.efetivadas = self.paginas.efetivadas + agora - antes;
        if agora != antes {
            self.estado.efetivou(p, agora);
        }
        let (raiz, regioes, donos) = (x.raiz, &x.regioes, &mut self.paginas.donos);
        let mut mudou = false;
        memoria::com(|g| {
            g.percorrer(raiz, inicio, fim, &mut |g, e, item| {
                let protecao = regioes.na_tabela(e);
                let novo = if protecao == 0 {
                    soltar_item(g, donos, item);
                    0
                } else if item & DA_SECAO != 0 {
                    // Volta sozinha no próximo uso.
                    0
                } else if item & EM_TROCA != 0 {
                    item
                } else {
                    item & ENDERECO | bits(protecao).unwrap_or(GUARDADA)
                };
                mudou |= item & PRESENTE != 0 && novo != item;
                novo
            });
        });
        // Nada foi alocado desde que os quadros voltaram, então ninguém os reusou ainda.
        if mudou {
            limpar(raiz, None);
        }
        Ok(r)
    }

    fn cabe(&self, paginas: u64) -> Result<(), Erro> {
        if self.paginas.efetivadas + paginas > self.paginas.limite {
            return Err(Erro::SemMemoria);
        }
        Ok(())
    }

    /// O mesmo, contando também os limites dos jobs do processo.
    fn cabe_nele(&mut self, p: Id, paginas: u64) -> Result<(), Erro> {
        self.cabe(paginas)?;
        self.estado.pode_efetivar(p, paginas)
    }

    pub fn alocar(&mut self, p: Id, e: Option<u64>, n: u64, tipo: u32, protecao: u32) -> Result<u64, Erro> {
        if tipo == EFETIVAR {
            if let Some((secao, de, ate)) = e.and_then(|e| self.espacos.get(&p)?.regioes.trecho_da_secao(e, n)) {
                return self.efetivar_na_secao(p, e.unwrap_or(0), n, protecao, secao, (de, ate));
            }
        }
        let novas = self.espaco(p)?.regioes.novas(e, n, tipo);
        // Pedido errado tem o seu próprio erro, que vem antes da falta de memória.
        if conferir(protecao).is_ok() {
            self.cabe_nele(p, novas)?;
        }
        self.mudar(p, |r| r.alocar(e, n, tipo, protecao).map(|(i, f)| (i, i, f)))
    }

    /// Efetivar dentro de uma visão. Só muda algo além da proteção se a seção só reserva; então as
    /// páginas passam a existir para todos que a enxergam.
    fn efetivar_na_secao(&mut self, p: Id, e: u64, n: u64, protecao: u32, secao: Id, (de, ate): (u64, u64)) -> Result<u64, Erro> {
        let ja = self.paginas.secoes.get(&secao).and_then(|c| c.efetivadas.as_ref());
        let faltam = ja.map_or(0, |ja| (ate - de) / PAGINA - ja.range(de..ate).count() as u64);
        if conferir(protecao).is_ok() {
            self.cabe(faltam)?;
        }
        let r = self.mudar(p, |r| r.alocar(Some(e), n, EFETIVAR, protecao).map(|(i, f)| (i, i, f)))?;
        if faltam > 0 {
            let c = self.paginas.secoes.get_mut(&secao).expect("há uma visão dela");
            c.efetivadas.as_mut().expect("só reserva").extend((de..ate).step_by(PAGINA as usize));
            c.paginas += faltam;
            self.paginas.efetivadas += faltam;
            // Página reservada não está em nenhuma tabela, então basta anotar.
            self.espacos.values_mut().for_each(|x| x.regioes.efetivou(secao, de, ate));
        }
        Ok(r)
    }

    pub fn liberar(&mut self, p: Id, e: u64, n: u64, tipo: u32) -> Result<(), Erro> {
        self.mudar(p, |r| r.liberar(e, n, tipo).map(|(i, f)| ((), i, f)))
    }

    pub fn proteger(&mut self, p: Id, e: u64, n: u64, protecao: u32) -> Result<u32, Erro> {
        let (antes, i, f) = self.mudar(p, |r| r.proteger(e, n, protecao).map(|(a, i, f)| ((a, i, f), i, f)))?;
        let x = &self.espacos[&p];
        if x.regioes.consultar(i).is_ok_and(|c| c.imagem) {
            for e in (i..f).step_by(PAGINA as usize) {
                if let Some(c) = x.regioes.compartilhada(e).and_then(|v| Some((self.paginas.secoes.get_mut(&v.secao)?, v))) {
                    c.0.zeradas.protegeu(c.1.de, p, e, protecao);
                }
            }
        }
        Ok(antes)
    }

    pub fn nova_pilha(&mut self, p: Id, tamanho: u64) -> Result<(u64, u64), Erro> {
        self.cabe_nele(p, 5)?;
        self.mudar(p, |r| r.nova_pilha(tamanho).map(|(b, t)| ((b, t), b, t)))
    }

    /// Muda a garantia da pilha de quem chama, que está usando `atual`.
    pub fn garantir_pilha(&mut self, p: Id, atual: u64, pedido: u32) -> Result<u64, Erro> {
        let pilha = self.pilha_atual().ok_or(Erro::NaoEncontrado)?;
        if u64::from(pedido) < pilha.1 - pilha.0 {
            self.cabe_nele(p, u64::from(pedido).div_ceil(PAGINA) + 1)?;
        }
        self.mudar(p, |r| r.garantir_pilha(pilha.0, atual, pedido.into()))
    }

    /// Páginas gravadas de um trecho vigiado.
    pub fn gravadas(&mut self, p: Id, e: u64, n: u64, cabem: u64, esquecer: bool) -> Result<Vec<u64>, Erro> {
        self.mudar(p, |r| r.gravadas(e, n, cabem, esquecer))
    }

    pub fn esquecer_gravadas(&mut self, p: Id, e: u64, n: u64) -> Result<(), Erro> {
        self.mudar(p, |r| r.esquecer_gravadas(e, n).map(|(i, f)| ((), i, f)))
    }

    // --- seções ---

    /// Devolve o handle e se a seção já existia.
    pub fn criar_secao(&mut self, p: Id, nome: Option<alloc::string::String>, tamanho: u64, protecao: u32, guarda: Option<&Descritor>) -> Result<(u32, bool), Erro> {
        let s = Secao::nova(protecao, tamanho).map_err(erro)?;
        let paginas = if s.reserva { 0 } else { tamanho.div_ceil(PAGINA) };
        self.cabe(paginas)?;
        let (h, existia) = self.estado.criar_guardado(p, nome, Tipo::Secao(s), s.acesso(), false, guarda)?;
        if !existia {
            let id = self.estado.objeto(p, h)?;
            self.paginas.secoes.insert(id, Conteudo { paginas, lugares: BTreeMap::new(), mudadas: None, efetivadas: s.reserva.then(BTreeSet::new), imagem: None, zeradas: Zeradas::default() });
            self.paginas.efetivadas += paginas;
        }
        Ok((h, existia))
    }

    pub fn mapear(&mut self, p: Id, handle: u32, acesso: u32, de: u64, n: u64, onde: Option<u64>) -> Result<u64, Erro> {
        let h = self.estado.handle(p, handle)?;
        let Some(&Tipo::Secao(s)) = self.estado.tipo(h.objeto) else { return Err(Erro::HandleInvalido) };
        let (protecao, n) = s.visao(h.acesso, acesso, de, n).map_err(erro)?;
        if s.imagem.is_some() || protecao & (COPIA | EXECUCAO_COPIA) != 0 {
            self.cabe_nele(p, n.div_ceil(PAGINA))?;
        }
        let v = Visao { secao: if s.dados != 0 { s.dados } else { h.objeto }, de };
        if let Some(so_dados) = s.imagem {
            let imagem = self.paginas.secoes.get(&v.secao).and_then(|c| c.imagem.clone()).ok_or(Erro::NaoEncontrado)?;
            let mut em = |onde| {
                self.mudar(p, |r| {
                    let e = r.mapear(onde, v, n, protecao)?;
                    r.e_imagem(e, &imagem.0.trechos, so_dados);
                    Ok((e, e, e))
                })
            };
            // Sem pedido, primeiro o lugar para o qual o conteúdo está pronto; ele só não é usado se
            // já estiver tomado.
            let r = match onde {
                None if !so_dados => em(Some(imagem.1 + de)).or_else(|_| em(None)),
                _ => em(onde),
            }?;
            self.estado.segurar(v.secao);
            // O Windows lê o começo de uma visão de programa ao criá-la (medido).
            if !so_dados {
                _ = self.tocar(p, None, r, Acesso::Ler);
            }
            return Ok(r);
        }
        let r = self.mudar(p, |r| r.mapear(onde, v, n, protecao).map(|e| (e, e, e)))?;
        if let Some(ja) = self.paginas.secoes.get(&v.secao).and_then(|c| c.efetivadas.as_ref()) {
            // A visão ainda não tem nada na tabela de páginas.
            self.espacos.get_mut(&p).expect("conferido").regioes.so_reservar(r, ja);
        }
        self.estado.segurar(v.secao);
        Ok(r)
    }

    // --- seções de arquivo ---

    /// Conteúdo de arquivo ainda sem páginas. Quem chama fica com a referência.
    pub fn novo_conteudo(&mut self, protecao: u32) -> Id {
        let dados = self.estado.criar_solto(Tipo::Secao(Secao { tamanho: 0, protecao, dados: 0, reserva: false, cache: 0, imagem: None }));
        let c = Conteudo { paginas: 0, lugares: BTreeMap::new(), mudadas: Some(BTreeSet::new()), efetivadas: None, imagem: None, zeradas: Zeradas::default() };
        self.paginas.secoes.insert(dados, c);
        dados
    }

    /// Conteúdo de um programa, ainda sem páginas. Quem chama fica com a referência. A memória de
    /// todas as páginas fica prometida já.
    pub fn novo_programa(&mut self, imagem: Imagem, base: u64, com_gravador: bool, acertos: &[Acerto]) -> Result<Id, Erro> {
        let paginas = imagem.trechos.iter().map(|t| (t.ate - t.de) / PAGINA).sum();
        self.cabe(paginas)?;
        let dados = self.novo_conteudo(EXECUCAO_COPIA);
        let c = self.paginas.secoes.get_mut(&dados).expect("criado agora");
        c.zeradas = Zeradas::novas(&imagem, com_gravador, acertos);
        (c.paginas, c.mudadas, c.imagem) = (paginas, None, Some(Arc::new((imagem, base))));
        self.paginas.efetivadas += paginas;
        Ok(dados)
    }

    /// Se a página de um programa recebe relocações.
    pub fn acerta(&self, dados: Id, pagina: u64, com_gravador: bool) -> bool {
        self.paginas.secoes.get(&dados).and_then(|c| c.imagem.as_ref()).is_some_and(|i| i.0.acerta(pagina, com_gravador))
    }

    /// Lugar que um programa ocupa em quem o usa primeiro.
    pub fn base_do_programa(&self, dados: Id) -> Option<(u64, u64)> {
        self.paginas.secoes.get(&dados)?.imagem.as_ref().map(|i| (i.1, i.1 + i.0.tamanho))
    }

    /// Lê ou grava bytes de um programa ainda sem visões, atravessando páginas se for preciso.
    pub fn no_programa(&mut self, dados: Id, pos: u64, b: &mut [u8], gravar: bool) -> Option<()> {
        let mut feito = 0;
        while feito < b.len() {
            let e = pos + feito as u64;
            let (de, dentro) = (e / PAGINA * PAGINA, (e % PAGINA) as usize);
            let n = (PAGINA as usize - dentro).min(b.len() - feito);
            let b = &mut b[feito..feito + n];
            if gravar {
                self.garantir_folga()?;
                self.copiar_para_pagina(dados, de, dentro, b)?;
            } else if self.tem_pagina(dados, de) {
                let q = self.quadro_da_secao(Visao { secao: dados, de })?;
                // SAFETY: o quadro inteiro está no espelho, e o trecho cabe nele.
                unsafe { core::ptr::copy_nonoverlapping(espelho(q).add(dentro), b.as_mut_ptr(), n) };
            } else {
                b.fill(0);
            }
            feito += n;
        }
        Some(())
    }

    pub fn criar_secao_de_arquivo(&mut self, p: Id, nome: Option<alloc::string::String>, s: Secao, guarda: Option<&Descritor>) -> Result<(u32, bool), Erro> {
        let (h, existia) = self.estado.criar_guardado(p, nome, Tipo::Secao(s), s.acesso(), false, guarda)?;
        if !existia {
            let id = self.estado.objeto(p, h)?;
            self.estado.segurar(s.dados);
            self.paginas.de_arquivo.insert(id, s.dados);
        }
        Ok((h, existia))
    }

    fn do_arquivo(&self, dados: Id) -> bool {
        self.paginas.secoes.get(&dados).is_some_and(|c| c.mudadas.is_some())
    }

    /// Se este conteúdo de arquivo ainda pode ser mudado pela memória: há uma visão que grava, ou
    /// uma seção gravável aberta.
    pub fn pode_mudar(&self, dados: Id) -> bool {
        let secoes = self.paginas.de_arquivo.iter().filter(|(_, d)| **d == dados);
        secoes.into_iter().any(|(s, _)| matches!(self.estado.tipo(*s), Some(Tipo::Secao(s)) if s.gravavel()))
            || self.espacos.values().any(|e| e.regioes.grava_na(dados))
    }

    /// Quantas páginas de arquivo as visões mudaram e ainda não foram guardadas.
    pub fn mudadas(&self) -> usize {
        self.paginas.secoes.values().filter_map(|c| c.mudadas.as_ref()).map(BTreeSet::len).sum()
    }

    /// Se cabe mais uma página mudada.
    pub fn cabe_mais_uma(&self) -> bool {
        self.cabe(1).is_ok()
    }

    /// A página de arquivo que está neste endereço, se ainda não é só do processo.
    fn visao_de_arquivo(&self, p: Id, e: u64) -> Option<Visao> {
        self.espacos.get(&p)?.regioes.compartilhada(e).filter(|v| self.do_arquivo(v.secao))
    }

    /// Anota o que faltou a uma cópia. Quem a pediu resolve com `tirar_falta` e a refaz.
    fn faltou(&mut self, f: Falta) -> Erro {
        self.faltas.insert(self.estado.atual().unwrap_or(0), f);
        Erro::MemoriaInvalida
    }

    /// O que faltou à última cópia desta thread.
    pub fn tirar_falta(&mut self) -> Option<Falta> {
        self.faltas.remove(&self.estado.atual().unwrap_or(0))
    }

    /// O pedido que leva ao arquivo as mudanças de um trecho de uma visão.
    pub fn mudado_na_visao(&mut self, p: Id, e: u64, n: u64) -> Result<Option<(Id, OpMapa)>, Erro> {
        let c = self.espaco(p)?.regioes.consultar(e).map_err(|_| Erro::Endereco)?;
        let v = c.visao.ok_or(Erro::Endereco)?;
        let reservas = self.espaco(p)?.regioes.reservas();
        let fim = reservas.iter().find(|r| r.0 == c.reserva).map_or(0, |r| r.1);
        if e.checked_add(n).is_none_or(|f| f > fim) {
            return Err(Erro::Endereco);
        }
        let n = if n == 0 { fim - e } else { n };
        let do_arquivo = self.do_arquivo(v.secao);
        let op = OpMapa::Guardar { dados: v.secao, de: v.de + (e - c.reserva), n };
        Ok(do_arquivo.then_some((v.secao, op)))
    }

    pub fn tem_pagina(&self, dados: Id, de: u64) -> bool {
        self.paginas.secoes.get(&dados).is_some_and(|c| c.lugares.contains_key(&de))
    }

    /// Página de arquivo que ninguém mudou por uma visão desde a última vez que foi guardada.
    fn sem_marca(&self, v: Visao) -> bool {
        let c = self.paginas.secoes.get(&v.secao);
        c.and_then(|c| c.mudadas.as_ref()).is_some_and(|m| !m.contains(&v.de))
    }

    pub fn marcar_mudada(&mut self, dados: Id, de: u64) {
        let Some(c) = self.paginas.secoes.get_mut(&dados) else { return };
        if c.mudadas.as_mut().is_some_and(|m| m.insert(de)) {
            c.paginas += 1;
            self.paginas.efetivadas += 1;
        }
    }

    /// Página nova de um arquivo, com o conteúdo dado.
    pub fn por_pagina(&mut self, dados: Id, de: u64, b: &[u8]) -> Option<()> {
        let q = self.quadro()?;
        let Some(c) = self.paginas.secoes.get_mut(&dados) else {
            memoria::com(|g| g.devolver(q));
            return None;
        };
        c.lugares.insert(de, Lugar::Quadro(q));
        self.paginas.donos[numero(q)] = Dono::Secao(dados, de);
        self.copiar_para_pagina(dados, de, 0, b)
    }

    /// O arquivo não aceitou uma página mudada: ela volta a contar como mudada. Pode já ter saído da
    /// memória.
    pub fn devolver_mudada(&mut self, dados: Id, de: u64, b: &[u8]) -> Option<()> {
        if !self.tem_pagina(dados, de) {
            self.por_pagina(dados, de, b)?;
        }
        self.marcar_mudada(dados, de);
        Some(())
    }

    fn copiar_para_pagina(&mut self, dados: Id, de: u64, pos: usize, b: &[u8]) -> Option<()> {
        assert!(pos + b.len() <= PAGINA as usize);
        let q = self.quadro_da_secao(Visao { secao: dados, de })?;
        // SAFETY: o quadro inteiro está no espelho, e o trecho cabe nele.
        unsafe { core::ptr::copy_nonoverlapping(b.as_ptr(), espelho(q).add(pos), b.len()) };
        Some(())
    }

    /// Mostra nas páginas o que uma gravação comum pôs no arquivo.
    pub fn atualizar_paginas(&mut self, dados: Id, pos: u64, b: &[u8]) {
        let mut feito = 0;
        while feito < b.len() {
            let e = pos + feito as u64;
            let (de, dentro) = (e / PAGINA * PAGINA, (e % PAGINA) as usize);
            let n = (PAGINA as usize - dentro).min(b.len() - feito);
            if self.tem_pagina(dados, de) && self.copiar_para_pagina(dados, de, dentro, &b[feito..feito + n]).is_none() {
                diga!("[kernel] faltou memória para mostrar uma gravação em um arquivo mapeado");
            }
            feito += n;
        }
    }

    /// Copia a primeira página mudada do trecho, que deixa de contar como mudada. Devolve a posição.
    pub fn copiar_mudada(&mut self, dados: Id, de: u64, fim: u64, b: &mut [u8]) -> Option<u64> {
        assert!(b.len() == PAGINA as usize);
        if de >= fim {
            return None;
        }
        let c = self.paginas.secoes.get_mut(&dados)?;
        let m = c.mudadas.as_mut()?;
        let e = *m.range(de..fim).next()?;
        m.remove(&e);
        c.paginas -= 1;
        self.paginas.efetivadas -= 1;
        // Primeiro ninguém mais grava sem ser percebido; só depois ela é copiada.
        self.esconder(dados, e);
        let Some(q) = self.quadro_da_secao(Visao { secao: dados, de: e }) else {
            self.marcar_mudada(dados, e);
            return None;
        };
        // SAFETY: como acima, no sentido contrário.
        unsafe { core::ptr::copy_nonoverlapping(espelho(q), b.as_mut_ptr(), b.len()) };
        Some(e)
    }

    pub fn desmapear(&mut self, p: Id, e: u64) -> Result<(), Erro> {
        let (v, i, f) = self.mudar(p, |r| r.desmapear(e).map(|(i, f, v)| ((v, i, f), i, f)))?;
        if let Some(c) = self.paginas.secoes.get_mut(&v.secao) {
            c.zeradas.saiu(p, i, f);
        }
        self.estado.soltar(v.secao);
        self.recolher_secoes();
        Ok(())
    }

    // --- cópias entre o kernel e os programas ---

    /// Confere se o programa pode acessar o trecho inteiro, e traz o que falta dele.
    pub fn preparar(&mut self, p: Id, inicio: u64, tamanho: usize, acesso: Acesso) -> Result<(), Erro> {
        if tamanho == 0 {
            return Ok(());
        }
        let fim = inicio.checked_add(tamanho as u64).ok_or(Erro::MemoriaInvalida)?;
        let pilha = self.pilha_atual();
        for e in (inicio / PAGINA * PAGINA..fim).step_by(PAGINA as usize) {
            match self.tocar(p, pilha, e.max(inicio), acesso) {
                Ok(()) => {}
                Err(Parada::Falta(f)) => return Err(self.faltou(f)),
                Err(Parada::Codigo(_)) => return Err(Erro::MemoriaInvalida),
            }
        }
        Ok(())
    }

    /// Chama `f` para cada pedaço de um trecho que o programa pode acessar. Nunca toca no
    /// endereço do programa: usa o espelho.
    fn pedacos(
        &mut self,
        p: Id,
        inicio: u64,
        tamanho: usize,
        acesso: Acesso,
        mut f: impl FnMut(*mut u8, usize, usize),
    ) -> Result<(), Erro> {
        if tamanho == 0 {
            return Ok(());
        }
        // Confere tudo antes, para nunca copiar só uma parte.
        self.preparar(p, inicio, tamanho, acesso)?;
        let fim = inicio + tamanho as u64;
        for e in (inicio / PAGINA * PAGINA..fim).step_by(PAGINA as usize) {
            let de = e.max(inicio);
            let n = (e + PAGINA).min(fim) - de;
            // As primeiras páginas podem ter ido ao disco enquanto as últimas vinham.
            let Some(q) = self.trazer(p, e) else {
                return Err(match self.visao_de_arquivo(p, e) {
                    Some(v) if !self.tem_pagina(v.secao, v.de) => self.faltou(Falta::Pagina { dados: v.secao, de: v.de }),
                    _ => Erro::SemMemoria,
                });
            };
            f(espelho(q + de - e), (de - inicio) as usize, n as usize);
        }
        Ok(())
    }

    pub fn copiar_do_usuario(&mut self, p: Id, de: u64, para: &mut [u8]) -> Result<(), Erro> {
        let destino = para.as_mut_ptr();
        self.pedacos(p, de, para.len(), Acesso::Ler, |o, i, n| {
            // SAFETY: `o` tem `n` bytes no espelho e `i + n` cabe em `para`.
            unsafe { core::ptr::copy_nonoverlapping(o, destino.add(i), n) }
        })
    }

    /// Lê sem nenhum efeito: só páginas que o programa já usa e pode ler agora. Assim o kernel não
    /// gasta a guarda de uma página nem adianta uma cópia.
    pub fn espiar(&mut self, p: Id, de: u64, para: &mut [u8]) -> Result<(), Erro> {
        let ultimo = de.checked_add(para.len() as u64 - 1).ok_or(Erro::MemoriaInvalida)?;
        for e in [de, ultimo] {
            let x = self.espacos.get(&p).ok_or(Erro::NaoEncontrado)?;
            let c = x.regioes.consultar(e).map_err(erro)?;
            let raiz = x.raiz;
            if bits(c.protecao).is_none() || memoria::com(|g| g.item(raiz, e)) == 0 {
                return Err(Erro::MemoriaInvalida);
            }
        }
        self.copiar_do_usuario(p, de, para)
    }

    pub fn copiar_ao_usuario(&mut self, p: Id, para: u64, de: &[u8]) -> Result<(), Erro> {
        self.pedacos(p, para, de.len(), Acesso::Gravar, |o, i, n| {
            // SAFETY: como acima, no sentido contrário.
            unsafe { core::ptr::copy_nonoverlapping(de.as_ptr().add(i), o, n) }
        })
    }

    /// Escreve em uma página de um programa ainda parado, sem olhar a proteção.
    pub fn preencher(&mut self, p: Id, e: u64, dados: &[u8]) -> Option<()> {
        for (i, b) in dados.chunks(PAGINA as usize).enumerate() {
            let q = self.trazer(p, e + i as u64 * PAGINA)?;
            // SAFETY: o quadro inteiro está no espelho, e cada pedaço cabe nele.
            unsafe { core::ptr::copy_nonoverlapping(b.as_ptr(), espelho(q), b.len()) };
        }
        Some(())
    }
}
