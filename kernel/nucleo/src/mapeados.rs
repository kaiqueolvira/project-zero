//! Seções ligadas a arquivos (spec K03, R12 a R20).
//!
//! O conteúdo de um arquivo mapeado fica em páginas, as mesmas para todas as seções e visões dele.
//! Só a dona dos volumes o traz e o devolve; por isso quase tudo aqui roda na thread dela. Cada
//! página vem quando alguém a toca: `buscar` e `supriu` são o lado de quem tocou, que espera.

use crate::arquivos::{self, Arq, Pedido, CANCELADO};
use crate::celula::Celula;
use crate::espaco::Falta;
use crate::processos::com;
use crate::{cpu, diga, processos};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use basculante_comum::estado::{Erro, Id};
use basculante_comum::imagem::{Acerto, Defeito, Imagem};
use basculante_comum::regioes::{Secao, EXECUCAO_ESCRITA, SECAO_IMAGEM};
use basculante_comum::seguranca::Descritor;
use basculante_comum::volume::Falha;
use basculante_comum::PAGINA;

pub enum Op {
    Criar { nome: Option<String>, tamanho: u64, protecao: u32, guarda: Option<Descritor> },
    /// Põe na memória a página, e as seguintes se der.
    Trazer { dados: Id, de: u64 },
    /// Leva aos arquivos tudo o que as visões mudaram, em todos os volumes, porque falta memória.
    Aliviar,
    /// Leva ao arquivo o que as visões mudaram no trecho.
    Guardar { dados: Id, de: u64, n: u64 },
    /// Ninguém mais usa o conteúdo.
    Soltar { dados: Id },
}

impl Op {
    fn dados(&self) -> Id {
        match self {
            Op::Criar { .. } | Op::Aliviar => 0,
            Op::Trazer { dados, .. } | Op::Guardar { dados, .. } | Op::Soltar { dados } => *dados,
        }
    }
}

/// Conteúdos na memória: a marca do volume, o número do arquivo nele e se é um programa.
static MAPAS: Celula<BTreeMap<Id, (u32, u32, bool)>> = Celula::nova(BTreeMap::new());

// Códigos de erro públicos do Windows.
const DISCO_SAIU: u32 = 1167;
const FALTA_MEMORIA: u32 = 8;
pub const FALTA_COMPROMISSO: u32 = 1455;

/// O pedido que resolve uma falta.
pub fn para(f: Falta) -> Op {
    match f {
        Falta::Pagina { dados, de } => Op::Trazer { dados, de },
        Falta::Lugar => Op::Aliviar,
    }
}

/// Pede o que faltou a esta thread e espera. O erro é o código do Windows. Como em
/// `arquivos::pedir`, quem chama não pode ter memória alocada na pilha.
pub fn buscar(f: Falta) -> Result<(), u32> {
    let objeto = if let Falta::Pagina { dados, .. } = f { dados } else { 0 };
    match arquivos::pedir(Pedido { objeto, ..Pedido::novo(arquivos::Op::Mapa(para(f))) }) {
        Ok(0) => Ok(()),
        Ok(r) => Err((-(r as i64) - 1000) as u32),
        Err(_) => Err(DISCO_SAIU),
    }
}

/// Se a última cópia desta thread falhou só porque faltava uma página de arquivo, e ela já veio.
pub fn supriu() -> bool {
    com(|x| x.tirar_falta()).is_some_and(|f| buscar(f).is_ok())
}

/// Volume em que está o conteúdo de um pedido.
pub fn volume(op: &Op) -> Option<u32> {
    MAPAS.com(|m| m.get(&op.dados()).map(|v| v.0))
}

/// O volume saiu sem aviso: o que só estava nas páginas se perde.
pub fn perdido(op: &Op) -> Result<u64, u32> {
    if let Op::Soltar { dados } = op {
        MAPAS.com(|m| m.remove(dados));
        com(|x| x.apagar_conteudo(*dados));
        return Ok(0);
    }
    Err(DISCO_SAIU)
}

/// O conteúdo já foi solto: não há mais o que guardar, nem de onde trazer.
pub fn sem_conteudo(op: &Op) -> Result<u64, u32> {
    if let Op::Trazer { .. } = op { Err(DISCO_SAIU) } else { Ok(0) }
}

/// Atende `Aliviar`: `guardar` leva aos arquivos o que der. Só é erro se não adiantou nada.
pub fn aliviar(guardar: impl FnOnce()) -> Result<u64, u32> {
    let antes = com(|x| x.mudadas());
    guardar();
    let (depois, cabe) = com(|x| (x.mudadas(), x.cabe_mais_uma()));
    if cabe && (depois == 0 || depois < antes) { Ok(0) } else { Err(FALTA_COMPROMISSO) }
}

fn de(a: &Arq, no: u32, programa: bool) -> Option<Id> {
    MAPAS.com(|m| m.iter().find(|(_, v)| **v == (a.marca, no, programa)).map(|v| *v.0))
}

/// O mesmo, se ainda está em uso, já com uma referência, que `abrir_secao` solta: outro processador
/// pode fechar a última seção a qualquer momento. Quem acabou de perder o último uso sai já, porque o
/// pedido de soltar ainda vem na fila.
fn em_uso(a: &mut Arq, no: u32, programa: bool) -> Option<Id> {
    let d = de(a, no, programa)?;
    if com(|x| x.estado.tipo(d).is_some().then(|| x.estado.segurar(d)).is_some()) {
        return Some(d);
    }
    soltar(a, d, no, programa);
    None
}

/// Cria a seção sobre um conteúdo e solta a referência de quem chama. Fica só a da seção; sem
/// nenhuma, ele já sai.
fn abrir_secao(id: u64, p: &Pedido, nome: &Option<String>, s: Secao, guarda: &Option<Descritor>) -> Result<u64, u32> {
    com(|x| {
        let r = if x.vivo(id) {
            x.criar_secao_de_arquivo(p.processo, nome.clone(), s, guarda.as_ref()).map_err(|e| match e {
                Erro::TipoErrado => 6,
                Erro::AcessoNegado => 5,
                _ => 1816,
            })
        } else {
            Err(CANCELADO)
        };
        x.estado.soltar(s.dados);
        x.recolher_secoes();
        r.map(|(h, existia)| u64::from(h) | u64::from(existia) << 32)
    })
}

/// Lugar sorteado para um programa, longe dos que já estão na memória.
fn sortear_base(i: &Imagem) -> u64 {
    const GRANULO: u64 = 0x1_0000;
    let (de, ate): (u64, u64) = match (i.base < 1 << 32, i.biblioteca) {
        (true, _) => (0x5000_0000, 0x7800_0000),
        (false, true) => (0x7ff8_0000_0000, 0x7fff_0000_0000),
        (false, false) => (0x7ff6_0000_0000, 0x7ff8_0000_0000),
    };
    let vaos = ((ate - de).saturating_sub(i.tamanho) / GRANULO).max(1);
    let mut b = de;
    for _ in 0..64 {
        b = de + cpu::sortear() % vaos * GRANULO;
        let livre = |d: &Id| com(|x| x.base_do_programa(*d)).is_none_or(|(i2, f2)| f2 <= b || b + i.tamanho <= i2);
        if MAPAS.com(|m| m.iter().filter(|v| v.1 .2).map(|v| *v.0).collect::<Vec<_>>()).iter().all(livre) {
            break;
        }
    }
    b
}

fn defeito(d: Defeito<Falha>) -> Falha {
    match d {
        Defeito::Ruim => Falha::NaoEPrograma,
        Defeito::Fora => Falha::ForaDaImagem,
        Defeito::Leitura(e) => e,
    }
}

/// Enche o pedaço com o que o arquivo tem; depois do fim dele, zeros.
fn ler(a: &mut Arq, no: u32, pos: u64, b: &mut [u8]) -> Result<(), Falha> {
    let n = if pos < a.v.item(no).tamanho { a.v.ler(no, pos, b)? } else { 0 };
    b[n..].fill(0);
    Ok(())
}

/// Põe um programa na memória inteiro, já com as relocações do lugar dele.
fn carregar(a: &mut Arq, id: u64, no: u32, imagem: Imagem, com_gravador: bool) -> Result<Id, u32> {
    const PEDACO: u64 = 16 * PAGINA;
    let codigo = Falha::codigo;
    let base = if imagem.movel { sortear_base(&imagem) } else { imagem.base };
    let mut lista = None;
    if imagem.movel {
        if let Some((de, n)) = imagem.onde_relocar().map_err(|d| codigo(defeito(d)))? {
            let mut b = alloc::vec![0; n];
            // A lista está no arquivo do mesmo jeito que ficará na memória.
            let mut feito = 0;
            while feito < n {
                let e = de + feito as u64;
                let Some(t) = imagem.trecho(e) else { return Err(codigo(Falha::ForaDaImagem)) };
                let m = ((t.ate - e) as usize).min(n - feito);
                let tem = t.bytes.saturating_sub(e - t.de).min(m as u64) as usize;
                ler(a, no, t.arquivo + e - t.de, &mut b[feito..feito + tem]).map_err(codigo)?;
                feito += m;
            }
            imagem.apagar(de, &mut b, com_gravador);
            lista = imagem.acertos(&b).map_err(|d| codigo(defeito(d)))?;
        }
    }
    // Uma lista ruim prende o programa na base que ele pediu.
    let (base, lista) = match lista {
        Some(l) => (base, l),
        None => (imagem.base, Vec::new()),
    };
    let mudanca = base.wrapping_sub(imagem.base);
    let (campo, longo) = imagem.campo_da_base;
    let modelo = imagem.clone();
    let dados = com(|x| x.novo_programa(imagem, base, com_gravador, &lista)).map_err(|_| FALTA_COMPROMISSO)?;
    let r = (|| {
        let mut b = alloc::vec![0; PEDACO as usize];
        for t in &modelo.trechos {
            let mut feito = 0;
            while feito < t.bytes {
                let m = PEDACO.min(t.bytes - feito);
                let b = &mut b[..m as usize];
                ler(a, no, t.arquivo + feito, b).map_err(codigo)?;
                modelo.apagar(t.de + feito, b, com_gravador);
                com(|x| if x.vivo(id) { x.no_programa(dados, t.de + feito, b, true).ok_or(FALTA_COMPROMISSO) } else { Err(CANCELADO) })?;
                feito += m;
                processos::respirar();
            }
        }
        if mudanca == 0 {
            return Ok(());
        }
        for l in lista.chunks(256) {
            com(|x| l.iter().try_for_each(|(e, longo)| somar(x, dados, (*e, *longo), mudanca, com_gravador))).ok_or(FALTA_COMPROMISSO)?;
            processos::respirar();
        }
        com(|x| somar(x, dados, (campo, longo), mudanca, com_gravador)).ok_or(FALTA_COMPROMISSO)
    })();
    if let Err(e) = r {
        com(|x| {
            x.estado.soltar(dados);
            x.apagar_conteudo(dados);
            x.recolher_secoes();
        });
        return Err(e);
    }
    Ok(dados)
}

fn somar(x: &mut processos::Exec, dados: Id, (e, longo): Acerto, mudanca: u64, com_gravador: bool) -> Option<()> {
    let mut b = [0; 8];
    let b = &mut b[..if longo { 8 } else { 4 }];
    x.no_programa(dados, e, b, false)?;
    let antes = b.iter().rev().fold(0, |v, b| v << 8 | u64::from(*b));
    let n = b.len();
    b.copy_from_slice(&antes.wrapping_add(mudanca).to_le_bytes()[..n]);
    let corte = n.min((PAGINA - e % PAGINA) as usize);
    let (b1, b2) = b.split_at_mut(corte);
    for (e, b) in [(e, b1), (e + corte as u64, b2)] {
        if !b.is_empty() && x.acerta(dados, e / PAGINA * PAGINA, com_gravador) {
            x.no_programa(dados, e, b, true)?;
        }
    }
    Some(())
}

fn criar_de_programa(a: &mut Arq, id: u64, p: &Pedido, nome: &Option<String>, tamanho: u64, protecao: u32, guarda: &Option<Descritor>) -> Result<u64, u32> {
    let codigo = Falha::codigo;
    let mut s = Secao::de_programa(protecao).map_err(|_| codigo(Falha::Parametro))?;
    let (no, total, com_gravador) = a.para_imagem(p.aberto, s.protecao).map_err(codigo)?;
    let dados = match em_uso(a, no, true) {
        Some(d) => d,
        None => {
            // O que as visões de dados mudaram também vale.
            igualar(a, p.aberto, 0, u64::MAX).map_err(codigo)?;
            let imagem = Imagem::ler(total, |de, b| ler(a, no, de, b)).map_err(|d| codigo(defeito(d)))?;
            if imagem.assinada && s.imagem == Some(false) {
                return Err(codigo(Falha::SemAssinatura));
            }
            if tamanho > imagem.tamanho {
                return Err(codigo(Falha::PassaDaImagem));
            }
            let d = carregar(a, id, no, imagem, com_gravador)?;
            a.segurar(no, true);
            MAPAS.com(|m| m.insert(d, (a.marca, no, true)));
            d
        }
    };
    let (de, ate) = com(|x| x.base_do_programa(dados)).expect("em uso");
    s.tamanho = if tamanho == 0 { ate - de } else { tamanho };
    if s.tamanho > ate - de {
        // Com o programa já na memória, o código é outro (medido).
        com(|x| {
            x.estado.soltar(dados);
            x.recolher_secoes();
        });
        return Err(FALTA_MEMORIA);
    }
    s.dados = dados;
    abrir_secao(id, p, nome, s, guarda)
}

pub fn atender(a: &mut Arq, id: u64, p: &Pedido, op: &Op) -> Result<u64, u32> {
    let codigo = Falha::codigo;
    let no = MAPAS.com(|m| m.get(&op.dados()).copied());
    match (op, no) {
        (Op::Criar { nome, tamanho, protecao, guarda }, _) if protecao & SECAO_IMAGEM != 0 => {
            criar_de_programa(a, id, p, nome, *tamanho, *protecao, guarda)
        }
        (Op::Criar { nome, tamanho, protecao, guarda }, _) => {
            let mut s = Secao::nova(*protecao, 1).map_err(|_| codigo(Falha::Parametro))?;
            // Em arquivo, só reservar não tem efeito (medido).
            s.reserva = false;
            let antes = a.tamanho(p.aberto).map_err(codigo)?;
            let (no, tamanho) = a.para_mapear(p.aberto, s.protecao, *tamanho).map_err(codigo)?;
            cresceu(a, p.aberto, antes);
            s.tamanho = tamanho;
            let dados = em_uso(a, no, false);
            let novo = dados.is_none();
            let dados = dados.unwrap_or_else(|| com(|x| x.novo_conteudo(EXECUCAO_ESCRITA)));
            if novo {
                a.segurar(no, false);
                MAPAS.com(|m| m.insert(dados, (a.marca, no, false)));
            }
            s.dados = dados;
            abrir_secao(id, p, nome, s, guarda)
        }
        (Op::Trazer { dados, de }, Some((_, no, _))) => trazer(a, id, *dados, no, *de),
        (Op::Guardar { dados, de, n }, Some((_, no, _))) => guardar(a, *dados, no, *de, *n).map(|_| 0).map_err(codigo),
        (Op::Soltar { dados }, Some((_, no, programa))) => {
            soltar(a, *dados, no, programa);
            Ok(0)
        }
        (op, _) => sem_conteudo(op),
    }
}

/// Traz a página e, no mesmo pedido ao disco, as seguintes do mesmo pedaço de 64 KiB. Só a falta da
/// primeira é erro.
fn trazer(a: &mut Arq, id: u64, dados: Id, no: u32, de: u64) -> Result<u64, u32> {
    const PEDACO: u64 = 16 * PAGINA;
    let mut b = alloc::vec![0; PEDACO as usize];
    let fim = (de / PEDACO + 1) * PEDACO;
    // Depois do fim do arquivo não há o que adiantar.
    let fim = fim.min(a.v.item(no).tamanho.next_multiple_of(PAGINA)).max(de + PAGINA);
    let mut n = (fim - de) as usize;
    let k = a.v.ler(no, de, &mut b[..n]).or_else(|_| {
        n = PAGINA as usize;
        a.v.ler(no, de, &mut b[..n])
    });
    b[k.map_err(Falha::codigo)?..].fill(0);
    let por = |n: usize| com(|x| {
        // Zero: quem espera é a própria dona dos volumes.
        if id != 0 && !x.vivo(id) {
            return Err(CANCELADO);
        }
        for (i, b) in b[..n].chunks(PAGINA as usize).enumerate() {
            let p = de + i as u64 * PAGINA;
            if !x.tem_pagina(dados, p) && x.por_pagina(dados, p, b).is_none() {
                return if i == 0 { Err(FALTA_COMPROMISSO) } else { Ok(0) };
            }
        }
        Ok(0)
    });
    let r = por(n);
    if r != Err(FALTA_COMPROMISSO) {
        return r;
    }
    // As mudadas ocupam tudo: guardadas, elas podem sair. O que se leu das seguintes pode ter ficado
    // velho com isso; a primeira nem estava na memória, então ninguém a mudou.
    let _ = igualar_todos(a);
    por(PAGINA as usize)
}

/// Diz a `a` que arquivos dele ainda podem ser gravados pela memória. O que muda em um programa nunca
/// vai ao arquivo.
pub fn acertar_divisao(a: &mut Arq) {
    if a.tem_mapeados() {
        let meus: Vec<(Id, u32)> = MAPAS.com(|m| m.iter().filter(|v| v.1 .0 == a.marca && !v.1 .2).map(|v| (*v.0, v.1 .1)).collect());
        a.pela_memoria = com(|x| meus.into_iter().filter(|(d, _)| x.pode_mudar(*d)).map(|(_, no)| no).collect());
    }
}

/// Leva ao arquivo o que as visões mudaram no trecho. O arquivo não cresce por isso.
fn guardar(a: &mut Arq, dados: Id, no: u32, de: u64, n: u64) -> Result<(), Falha> {
    let mut b = alloc::vec![0; PAGINA as usize];
    let fim = de.saturating_add(n);
    let mut e = de / PAGINA * PAGINA;
    loop {
        let total = a.v.item(no).tamanho;
        let Some(p) = com(|x| x.copiar_mudada(dados, e, fim, &mut b)) else { return Ok(()) };
        if p < total {
            let m = (total - p).min(PAGINA) as usize;
            if let Err(f) = a.v.gravar(no, p, &b[..m]) {
                if com(|x| x.devolver_mudada(dados, p, &b)).is_none() {
                    diga!("arquivos: uma mudança em um arquivo mapeado se perdeu");
                }
                return Err(f);
            }
        }
        e = p + PAGINA;
    }
}

fn soltar(a: &mut Arq, dados: Id, no: u32, programa: bool) {
    if !programa && guardar(a, dados, no, 0, u64::MAX).is_err() {
        diga!("arquivos: um arquivo mapeado não foi todo guardado");
    }
    com(|x| x.apagar_conteudo(dados));
    MAPAS.com(|m| m.remove(&dados));
    if a.largar(no, programa).is_err() {
        diga!("arquivos: um arquivo mapeado não fechou direito");
    }
}

/// Antes de ler ou gravar do jeito comum: o arquivo passa a ter o que as visões mudaram.
pub fn igualar(a: &mut Arq, aberto: u32, de: u64, n: u64) -> Result<(), Falha> {
    let Ok(no) = a.no(aberto) else { return Ok(()) };
    match self::de(a, no, false) {
        Some(d) => guardar(a, d, no, de, n),
        None => Ok(()),
    }
}

/// Depois de uma gravação comum: as visões mostram os bytes novos.
pub fn gravou(a: &Arq, aberto: u32, pos: u64, b: &[u8]) {
    if let Some(d) = a.no(aberto).ok().and_then(|no| de(a, no, false)) {
        com(|x| x.atualizar_paginas(d, pos, b));
    }
}

/// O arquivo cresceu, e a página em que ele acabava pode ter algo escrito depois do antigo fim.
pub fn cresceu(a: &Arq, aberto: u32, antes: u64) {
    let Ok(no) = a.no(aberto) else { return };
    let pagina = antes / PAGINA * PAGINA;
    if a.v.item(no).tamanho > antes && pagina != antes {
        if let Some(d) = de(a, no, false) {
            com(|x| x.tem_pagina(d, pagina).then(|| x.marcar_mudada(d, pagina)));
        }
    }
}

/// Tudo o que as visões mudaram neste volume.
pub fn igualar_todos(a: &mut Arq) -> Result<(), Falha> {
    let todos: Vec<(Id, u32)> = MAPAS.com(|m| m.iter().filter(|v| v.1 .0 == a.marca && !v.1 .2).map(|v| (*v.0, v.1 .1)).collect());
    let mut r = Ok(());
    for (d, no) in todos {
        r = r.and(guardar(a, d, no, 0, u64::MAX));
    }
    r
}
