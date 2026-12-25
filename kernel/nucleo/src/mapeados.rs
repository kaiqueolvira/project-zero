//! Seções ligadas a arquivos (spec K03, R12 a R15).
//!
//! O conteúdo de um arquivo mapeado fica em páginas, as mesmas para todas as seções e visões dele.
//! Só a dona dos volumes o traz e o devolve; por isso quase tudo aqui roda na thread dela. Cada
//! página vem quando alguém a toca: `buscar` e `supriu` são o lado de quem tocou, que espera.

use crate::arquivos::{self, Arq, Pedido, CANCELADO};
use crate::celula::Celula;
use crate::espaco::Falta;
use crate::processos::com;
use crate::{diga, processos};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use basculante_comum::estado::{Erro, Id};
use basculante_comum::regioes::{Secao, EXECUCAO_ESCRITA};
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

/// Conteúdos na memória: a marca do volume e o número do arquivo nele.
static MAPAS: Celula<BTreeMap<Id, (u32, u32)>> = Celula::nova(BTreeMap::new());

// Códigos de erro públicos do Windows.
const DISCO_SAIU: u32 = 1167;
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

fn de(a: &Arq, no: u32) -> Option<Id> {
    MAPAS.com(|m| m.iter().find(|(_, v)| **v == (a.marca, no)).map(|v| *v.0))
}

pub fn atender(a: &mut Arq, id: u64, p: &Pedido, op: &Op) -> Result<u64, u32> {
    let codigo = Falha::codigo;
    let no = MAPAS.com(|m| m.get(&op.dados()).map(|v| v.1));
    match (op, no) {
        (Op::Criar { nome, tamanho, protecao, guarda }, _) => {
            let mut s = Secao::nova(*protecao, 1).map_err(|_| codigo(Falha::Parametro))?;
            let antes = a.tamanho(p.aberto).map_err(codigo)?;
            let (no, tamanho) = a.para_mapear(p.aberto, *protecao, *tamanho).map_err(codigo)?;
            cresceu(a, p.aberto, antes);
            s.tamanho = tamanho;
            let mut dados = de(a, no);
            if let Some(d) = dados.filter(|d| com(|x| x.estado.tipo(*d).is_none())) {
                // Acabou de perder o último uso, e o pedido de soltar ainda vem na fila.
                soltar(a, d, no);
                dados = None;
            }
            let novo = dados.is_none();
            let dados = dados.unwrap_or_else(|| com(|x| x.novo_conteudo(EXECUCAO_ESCRITA)));
            if novo {
                a.segurar(no);
                MAPAS.com(|m| m.insert(dados, (a.marca, no)));
            }
            s.dados = dados;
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
                if novo {
                    // Fica só a referência da seção; sem ela, o conteúdo já sai.
                    x.estado.soltar(dados);
                    x.recolher_secoes();
                }
                r.map(|(h, existia)| u64::from(h) | u64::from(existia) << 32)
            })
        }
        (Op::Trazer { dados, de }, Some(no)) => trazer(a, id, *dados, no, *de),
        (Op::Guardar { dados, de, n }, Some(no)) => guardar(a, *dados, no, *de, *n).map(|_| 0).map_err(codigo),
        (Op::Soltar { dados }, Some(no)) => {
            soltar(a, *dados, no);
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

/// Diz a `a` que arquivos dele ainda podem ser gravados pela memória.
pub fn acertar_divisao(a: &mut Arq) {
    if a.tem_mapeados() {
        let meus: Vec<(Id, u32)> = MAPAS.com(|m| m.iter().filter(|v| v.1 .0 == a.marca).map(|v| (*v.0, v.1 .1)).collect());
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

fn soltar(a: &mut Arq, dados: Id, no: u32) {
    if guardar(a, dados, no, 0, u64::MAX).is_err() {
        diga!("arquivos: um arquivo mapeado não foi todo guardado");
    }
    com(|x| x.apagar_conteudo(dados));
    MAPAS.com(|m| m.remove(&dados));
    if a.largar(no).is_err() {
        diga!("arquivos: um arquivo mapeado não fechou direito");
    }
}

/// Antes de ler ou gravar do jeito comum: o arquivo passa a ter o que as visões mudaram.
pub fn igualar(a: &mut Arq, aberto: u32, de: u64, n: u64) -> Result<(), Falha> {
    let Ok(no) = a.no(aberto) else { return Ok(()) };
    match self::de(a, no) {
        Some(d) => guardar(a, d, no, de, n),
        None => Ok(()),
    }
}

/// Depois de uma gravação comum: as visões mostram os bytes novos.
pub fn gravou(a: &Arq, aberto: u32, pos: u64, b: &[u8]) {
    if let Some(d) = a.no(aberto).ok().and_then(|no| de(a, no)) {
        com(|x| x.atualizar_paginas(d, pos, b));
    }
}

/// O arquivo cresceu, e a página em que ele acabava pode ter algo escrito depois do antigo fim.
pub fn cresceu(a: &Arq, aberto: u32, antes: u64) {
    let Ok(no) = a.no(aberto) else { return };
    let pagina = antes / PAGINA * PAGINA;
    if a.v.item(no).tamanho > antes && pagina != antes {
        if let Some(d) = de(a, no) {
            com(|x| x.tem_pagina(d, pagina).then(|| x.marcar_mudada(d, pagina)));
        }
    }
}

/// Tudo o que as visões mudaram neste volume.
pub fn igualar_todos(a: &mut Arq) -> Result<(), Falha> {
    let todos: Vec<(Id, u32)> = MAPAS.com(|m| m.iter().filter(|v| v.1 .0 == a.marca).map(|v| (*v.0, v.1 .1)).collect());
    let mut r = Ok(());
    for (d, no) in todos {
        r = r.and(guardar(a, d, no, 0, u64::MAX));
    }
    r
}
