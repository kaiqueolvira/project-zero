//! Motor do registro (spec K08): chaves, valores, avisos e transações.
//!
//! Os erros são os códigos públicos do Windows. Nomes são UTF-16, como o Windows os guarda, porque
//! nem todo nome existente é texto válido.

use crate::seguranca::Descritor;
use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::sync::Arc;
use alloc::vec::Vec;

pub mod disco;

pub type R<T> = Result<T, u32>;
type No = u64;

pub const NAO_EXISTE: u32 = 2;
pub const NEGADO: u32 = 5;
pub const PARAMETRO: u32 = 87;
/// As regras herdadas não cabem em uma lista.
pub const HERANCA_GRANDE: u32 = 1340;
pub const CAMINHO_RUIM: u32 = 161;
pub const JA_EXISTE: u32 = 183;
pub const CLASSE_COMPRIDA: u32 = 206;
pub const FIM_DA_LISTA: u32 = 259;
pub const CHAVE_APAGADA: u32 = 1018;
/// Chave que fica, dentro de uma que some ao desligar.
pub const FILHO_FIXO: u32 = 1021;
pub const SEM_RECURSOS: u32 = 1450;
pub const TRANSACAO_ACABOU: u32 = 6701;
pub const TRANSACAO_EM_CONFLITO: u32 = 6800;

pub const MAXIMO_NOME: usize = 256;
pub const MAXIMO_NOME_DE_VALOR: usize = 16383;
/// Medido: um byte a mais dá 1450.
pub const MAXIMO_VALOR: usize = (1 << 20) - 4;
/// Medido: uma letra a mais dá 206.
pub const MAXIMO_CLASSE: usize = 32766;
/// Níveis abaixo da raiz.
pub const MAXIMO_FUNDO: usize = 509;
/// Memória que o registro inteiro pode usar.
pub const MAXIMO_TOTAL: usize = 16 << 20;
/// Quanto cada chave ou valor conta além do conteúdo.
const PESO: usize = 128;
pub const MAXIMO_TRANSACOES: usize = 16;
/// Um atalho que passa por mais atalhos que isto não leva a lugar nenhum. Limite nosso.
const MAXIMO_SALTOS: u32 = 16;
/// Tipo do valor que guarda o destino de um atalho (`REG_LINK`).
pub const DESTINO: u32 = 6;

/// O que um aviso acompanha.
pub const AVISA_NOME: u32 = 1;
pub const AVISA_VALOR: u32 = 4;
pub const AVISA_SEGURANCA: u32 = 8;
/// O pedido não acaba junto com a thread que o fez.
pub const AVISO_SEM_THREAD: u32 = 0x1000_0000;
const AVISOS: u32 = 0xf | AVISO_SEM_THREAD;

const RAIZ: No = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Valor {
    pub nome: Vec<u16>,
    pub tipo: u32,
    pub dados: Vec<u8>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Chave {
    nome: Vec<u16>,
    pai: No,
    /// Por nome em maiúsculas, que é a ordem em que o Windows lista.
    filhos: BTreeMap<Vec<u16>, No>,
    /// Na ordem em que foram criados.
    valores: Vec<Valor>,
    volatil: bool,
    /// Texto livre dado por quem criou.
    classe: Vec<u16>,
    /// Quem abre esta chave por um caminho chega ao destino dela.
    atalho: bool,
    /// Muda a cada alteração, para as transações acharem conflitos.
    versao: u64,
    hora: u64,
    maiores: Maiores,
    /// A mesma da chave de cima, na memória, quando é igual.
    seguranca: Arc<Descritor>,
    /// Quanto ela conta no total.
    peso: usize,
}

/// Maiores tamanhos já vistos. Como no Windows, apagar só os diminui quando não sobra nada.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Maiores {
    /// Em letras.
    pub nome_de_filho: u32,
    pub nome_de_valor: u32,
    /// Em bytes.
    pub valor: u32,
    /// Classe das filhas, em letras.
    pub classe: u32,
}

/// Como criar uma chave.
#[derive(Debug, Clone, Copy, Default)]
pub struct Jeito<'a> {
    pub volatil: bool,
    /// Vale para todas as que forem criadas no caminho (medido).
    pub classe: &'a [u16],
    /// A última do caminho nasce atalho; se já existe algo ali, é erro.
    pub atalho: bool,
    /// Se a última do caminho já é um atalho, é ele que se quer, e não o destino.
    pub no_atalho: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resumo {
    pub filhos: u32,
    pub valores: u32,
    pub maiores: Maiores,
    pub hora: u64,
}

/// Cada mudança possível. É também o que vai para o disco.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Mudanca {
    /// Sem descritor, vale o da chave de cima.
    Criar { no: No, pai: No, nome: Vec<u16>, volatil: bool, seguranca: Option<Arc<Descritor>> },
    Por { no: No, valor: Valor },
    Tirar { no: No, nome: Vec<u16> },
    Excluir { no: No },
    Renomear { no: No, nome: Vec<u16> },
    Proteger { no: No, seguranca: Arc<Descritor> },
    /// Só em fotos: o que não se deduz das outras.
    Marcar { no: No, hora: u64, maiores: Maiores },
    /// Logo depois de criar.
    Classe { no: No, classe: Vec<u16> },
    Atalho { no: No },
}

#[derive(Clone, Default)]
struct Arvore {
    /// Copiar a árvore só copia as referências.
    nos: BTreeMap<No, Arc<Chave>>,
    bytes: usize,
}

struct Transacao {
    arvore: Arvore,
    feitas: Vec<Mudanca>,
    criadas: BTreeSet<No>,
    /// Versão, no começo, das chaves de fora que ela mudou.
    tocadas: BTreeMap<No, u64>,
}

struct Aviso {
    filtro: u32,
    arvore: bool,
    /// Algo mudou enquanto ninguém esperava.
    pendente: bool,
    /// Evento e a thread que pediu, se o pedido acaba com ela.
    esperam: Vec<(u32, Option<u32>)>,
}

struct Aberta {
    no: No,
    transacao: Option<u32>,
    aviso: Option<Aviso>,
}

pub struct Registro {
    base: Arvore,
    abertas: BTreeMap<u32, Aberta>,
    transacoes: BTreeMap<u32, Transacao>,
    proximo: u32,
    proximo_no: No,
    versao: u64,
    /// Mudanças que ainda não foram para o disco, já no formato dele.
    diario: Vec<u8>,
    /// Se há disco para onde levar o diário.
    anota: bool,
    /// A próxima gravação precisa ser de tudo.
    refazer: bool,
    /// Número do último registro do diário.
    sequencia: u64,
    /// Soma dele.
    soma: u64,
    /// Eventos a sinalizar.
    sinais: Vec<u32>,
    /// Hora das próximas mudanças.
    pub agora: u64,
}

/// Trechos em que o Windows não iguala maiúsculas e minúsculas, embora o Unicode atual o faça.
/// Medido com `CompareStringOrdinal`, letra por letra.
const SEM_PAR: [(u16, u16); 40] = [
    (0xb5, 0xb5), (0x131, 0x131), (0x17f, 0x17f), (0x19b, 0x19b), (0x1c5, 0x1c5), (0x1c8, 0x1c8),
    (0x1cb, 0x1cb), (0x1f2, 0x1f2), (0x23f, 0x240), (0x252, 0x252), (0x25c, 0x25c), (0x261, 0x261),
    (0x264, 0x266), (0x26a, 0x26a), (0x26c, 0x26c), (0x282, 0x282), (0x287, 0x287), (0x29d, 0x29e),
    (0x345, 0x345), (0x3c2, 0x3c2), (0x3d0, 0x3d1), (0x3d5, 0x3d6), (0x3f0, 0x3f1), (0x3f3, 0x3f3),
    (0x3f5, 0x3f5), (0x525, 0x52f), (0x10d0, 0x10ff), (0x13f8, 0x13fd), (0x1c80, 0x1c8a),
    (0x1d8e, 0x1d8e), (0x1e9b, 0x1e9b), (0x1fbe, 0x1fbe), (0x2c5f, 0x2c5f), (0x2cec, 0x2cee),
    (0x2cf3, 0x2cf3), (0x2d27, 0x2d2d), (0xa661, 0xa661), (0xa699, 0xa69b), (0xa791, 0xa7f6),
    (0xab53, 0xabbf),
];

/// Letra que o Windows considera igual, ignorando maiúsculas.
pub fn maiuscula(c: u16) -> u16 {
    if c < 0x80 {
        return if (0x61..=0x7a).contains(&c) { c - 32 } else { c };
    }
    let Some(x) = char::from_u32(c.into()) else { return c };
    if SEM_PAR.iter().any(|(a, b)| (*a..=*b).contains(&c)) {
        return c;
    }
    // Gregas com iota embaixo, que no Unicode viram duas letras.
    match c {
        0x1f80..=0x1f87 | 0x1f90..=0x1f97 | 0x1fa0..=0x1fa7 => return c + 8,
        0x1fb3 | 0x1fc3 | 0x1ff3 => return c + 9,
        _ => {}
    }
    let mut m = x.to_uppercase();
    match (m.next(), m.next()) {
        (Some(m), None) => u16::try_from(u32::from(m)).unwrap_or(c),
        _ => c,
    }
}

fn dobrar(nome: &[u16]) -> Vec<u16> {
    nome.iter().map(|c| maiuscula(*c)).collect()
}

fn iguais(a: &[u16], b: &[u16]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| maiuscula(*a) == maiuscula(*b))
}

const BARRA: u16 = b'\\' as u16;

/// Partes de um caminho. Barras repetidas ou no fim não contam; no começo são erro.
fn partes(caminho: &[u16]) -> R<Vec<&[u16]>> {
    if caminho.first() == Some(&BARRA) {
        return Err(CAMINHO_RUIM);
    }
    let v: Vec<_> = caminho.split(|c| *c == BARRA).filter(|p| !p.is_empty()).collect();
    if v.iter().any(|p| p.len() > MAXIMO_NOME) { Err(PARAMETRO) } else { Ok(v) }
}

fn peso(d: &Descritor) -> usize {
    d.gravar().len()
}

/// As duas listas precisam caber no formato público, que conta até 64 KiB.
fn cabe(d: &Descritor) -> R<()> {
    let grande = |v: &Option<Vec<_>>| v.iter().flatten().map(crate::seguranca::Regra::tamanho).sum::<usize>() > 0xfff0;
    if grande(&d.sistema) || grande(&d.permissoes) { Err(HERANCA_GRANDE) } else { Ok(()) }
}

impl Arvore {
    fn nova() -> Self {
        let mut a = Arvore::default();
        let raiz = Chave::default();
        a.nos.insert(RAIZ, Arc::new(Chave { peso: peso(&raiz.seguranca), ..raiz }));
        a
    }

    fn chave(&self, no: No) -> R<&Chave> {
        self.nos.get(&no).map(|c| &**c).ok_or(CHAVE_APAGADA)
    }

    fn achar(&self, no: No, partes: &[&[u16]]) -> R<No> {
        self.achar_com(no, partes, false, &mut 0)
    }

    /// Com `no_atalho`, se a última for um atalho, é ela mesma.
    fn achar_com(&self, no: No, partes: &[&[u16]], no_atalho: bool, saltos: &mut u32) -> R<No> {
        // Quem parte de um atalho aberto e vai adiante também passa pelo destino dele (medido).
        let no = if partes.is_empty() { self.chave(no).map(|_| no) } else { self.seguir(no, saltos) }?;
        partes.iter().enumerate().try_fold(no, |n, (i, p)| {
            let f = *self.chave(n)?.filhos.get(&dobrar(p)).ok_or(NAO_EXISTE)?;
            if no_atalho && i + 1 == partes.len() { Ok(f) } else { self.seguir(f, saltos) }
        })
    }

    /// Onde um atalho leva; as outras chaves levam a elas mesmas.
    fn seguir(&self, no: No, saltos: &mut u32) -> R<No> {
        let c = self.chave(no)?;
        if !c.atalho {
            return Ok(no);
        }
        *saltos += 1;
        let destino = c.valores.iter().find(|v| v.tipo == DESTINO).filter(|_| *saltos <= MAXIMO_SALTOS).ok_or(NAO_EXISTE)?;
        let destino: Vec<u16> = destino.dados.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
        // O destino é um caminho inteiro, a partir de `\Registry`.
        let partes: Vec<&[u16]> = destino.split(|c| *c == BARRA).filter(|p| !p.is_empty()).collect();
        let (raiz, resto) = partes.split_first().filter(|_| destino.first() == Some(&BARRA)).ok_or(NAO_EXISTE)?;
        if !raiz.iter().copied().map(maiuscula).eq("REGISTRY".encode_utf16()) {
            return Err(NAO_EXISTE);
        }
        self.achar_com(RAIZ, resto, false, saltos)
    }

    /// A chave e tudo o que está acima dela.
    fn acima(&self, no: No) -> impl Iterator<Item = No> + '_ {
        core::iter::successors(Some(no), |n| self.nos.get(n).map(|c| c.pai).filter(|p| *p != 0))
    }

    fn mudar(&mut self, no: No, versao: u64, hora: u64) -> Option<&mut Chave> {
        let c = Arc::make_mut(self.nos.get_mut(&no)?);
        (c.versao, c.hora) = (versao, hora);
        Some(c)
    }

    /// `None` se a mudança não cabe nesta árvore, o que só acontece com um arquivo estragado.
    fn aplicar(&mut self, m: &Mudanca, versao: u64, hora: u64) -> Option<()> {
        match m {
            Mudanca::Criar { no, pai, nome, volatil, seguranca } => {
                if self.nos.contains_key(no) || nome.is_empty() || nome.len() > MAXIMO_NOME || nome.contains(&BARRA) {
                    return None;
                }
                let dobrado = dobrar(nome);
                if self.nos.get(pai)?.filhos.contains_key(&dobrado) || self.acima(*pai).count() > MAXIMO_FUNDO {
                    return None;
                }
                let p = self.mudar(*pai, versao, hora)?;
                p.filhos.insert(dobrado, *no);
                p.maiores.nome_de_filho = p.maiores.nome_de_filho.max(nome.len() as u32);
                let (da_mae, peso_da_mae) = (p.seguranca.clone(), p.peso);
                let (seguranca, peso) = match seguranca {
                    Some(d) if **d != *da_mae => (d.clone(), peso(d)),
                    _ => (da_mae, peso_da_mae),
                };
                self.bytes += PESO + nome.len() * 4 + peso;
                let nova = Chave { nome: nome.clone(), pai: *pai, volatil: *volatil, versao, hora, seguranca, peso, ..Default::default() };
                self.nos.insert(*no, Arc::new(nova));
            }
            Mudanca::Por { no, valor } => {
                let c = self.mudar(*no, versao, hora)?;
                c.maiores.nome_de_valor = c.maiores.nome_de_valor.max(valor.nome.len() as u32);
                c.maiores.valor = c.maiores.valor.max(valor.dados.len() as u32);
                let saiu = match c.valores.iter_mut().find(|v| iguais(&v.nome, &valor.nome)) {
                    // O nome continua escrito como na primeira vez.
                    Some(v) => {
                        let saiu = v.dados.len();
                        (v.tipo, v.dados) = (valor.tipo, valor.dados.clone());
                        saiu
                    }
                    None => {
                        c.valores.push(valor.clone());
                        self.bytes += PESO + valor.nome.len() * 2;
                        0
                    }
                };
                self.bytes = self.bytes + valor.dados.len() - saiu;
            }
            Mudanca::Tirar { no, nome } => {
                let c = self.mudar(*no, versao, hora)?;
                let i = c.valores.iter().position(|v| iguais(&v.nome, nome))?;
                let v = c.valores.remove(i);
                if c.valores.is_empty() {
                    (c.maiores.nome_de_valor, c.maiores.valor) = (0, 0);
                }
                self.bytes -= PESO + v.nome.len() * 2 + v.dados.len();
            }
            Mudanca::Excluir { no } => {
                let c = self.nos.get(no).filter(|c| c.filhos.is_empty() && c.pai != 0)?.clone();
                let p = self.mudar(c.pai, versao, hora)?;
                p.filhos.remove(&dobrar(&c.nome));
                if p.filhos.is_empty() {
                    (p.maiores.nome_de_filho, p.maiores.classe) = (0, 0);
                }
                self.nos.remove(no);
                let valores: usize = c.valores.iter().map(|v| PESO + v.nome.len() * 2 + v.dados.len()).sum();
                self.bytes -= PESO + c.nome.len() * 4 + c.classe.len() * 2 + c.peso + valores;
            }
            Mudanca::Renomear { no, nome } => {
                let (pai, velho) = self.nos.get(no).map(|c| (c.pai, c.nome.clone()))?;
                if nome.is_empty() || nome.len() > MAXIMO_NOME || nome.contains(&BARRA) || self.nos.get(&pai)?.filhos.contains_key(&dobrar(nome)) {
                    return None;
                }
                let p = self.mudar(pai, versao, hora)?;
                p.filhos.remove(&dobrar(&velho));
                p.filhos.insert(dobrar(nome), *no);
                p.maiores.nome_de_filho = p.maiores.nome_de_filho.max(nome.len() as u32);
                self.mudar(*no, versao, hora)?.nome = nome.clone();
                self.bytes = self.bytes + nome.len() * 4 - velho.len() * 4;
            }
            Mudanca::Proteger { no, seguranca } => {
                let c = self.mudar(*no, versao, hora)?;
                let saiu = core::mem::replace(&mut c.peso, peso(seguranca));
                c.seguranca = seguranca.clone();
                self.bytes = self.bytes + peso(seguranca) - saiu;
            }
            Mudanca::Classe { no, classe } => {
                let c = self.mudar(*no, versao, hora)?;
                let (pai, saiu) = (c.pai, core::mem::replace(&mut c.classe, classe.clone()).len());
                self.bytes = self.bytes + classe.len() * 2 - saiu * 2;
                if let Some(p) = self.nos.get_mut(&pai) {
                    let m = &mut Arc::make_mut(p).maiores.classe;
                    *m = (*m).max(classe.len() as u32);
                }
            }
            Mudanca::Atalho { no } => self.mudar(*no, versao, hora)?.atalho = true,
            Mudanca::Marcar { no, hora, maiores } => self.mudar(*no, versao, *hora)?.maiores = *maiores,
        }
        Some(())
    }

    /// A chave e tudo abaixo dela, dos mais fundos para cima.
    fn abaixo(&self, no: No) -> Vec<No> {
        let mut v = alloc::vec![no];
        let mut i = 0;
        while let Some(n) = v.get(i) {
            v.extend(self.nos[n].filhos.values());
            i += 1;
        }
        v.reverse();
        v
    }
}

impl Default for Registro {
    fn default() -> Self {
        Registro {
            base: Arvore::nova(), abertas: BTreeMap::new(), transacoes: BTreeMap::new(), proximo: 0,
            proximo_no: RAIZ + 1, versao: 0, diario: Vec::new(), anota: true, refazer: false, sequencia: 0, soma: 0, sinais: Vec::new(), agora: 0,
        }
    }
}

/// Árvore, chave, transação e caminho partido.
type Visto<'r, 'c> = (&'r Arvore, No, Option<u32>, Vec<&'c [u16]>);

impl Registro {
    // --- por dentro ---

    fn arvore(&self, t: Option<u32>) -> R<&Arvore> {
        match t {
            None => Ok(&self.base),
            Some(t) => self.transacoes.get(&t).map(|t| &t.arvore).ok_or(TRANSACAO_ACABOU),
        }
    }

    /// Árvore, chave e transação de uma abertura.
    fn ver(&self, a: u32) -> R<(&Arvore, No, Option<u32>)> {
        let x = self.abertas.get(&a).ok_or(6u32)?;
        let arvore = self.arvore(x.transacao)?;
        arvore.chave(x.no)?;
        Ok((arvore, x.no, x.transacao))
    }

    /// Como `ver`, com o caminho já partido. Caminho impossível é erro até em chave excluída.
    fn ver_caminho<'a>(&self, a: u32, caminho: &'a [u16]) -> R<Visto<'_, 'a>> {
        if !self.abertas.contains_key(&a) {
            return Err(6);
        }
        let partes = partes(caminho)?;
        let (arvore, no, t) = self.ver(a)?;
        Ok((arvore, no, t, partes))
    }

    /// Faz mudanças já conferidas, que chegam ao disco todas juntas ou nenhuma.
    fn fazer(&mut self, t: Option<u32>, lista: Vec<Mudanca>) -> R<()> {
        let soma = |m: &Mudanca| match m {
            Mudanca::Criar { nome, seguranca, .. } => PESO + nome.len() * 4 + seguranca.as_ref().map_or(0, |d| peso(d)),
            Mudanca::Renomear { nome, .. } => PESO + nome.len() * 4,
            Mudanca::Proteger { seguranca, .. } => peso(seguranca),
            Mudanca::Classe { classe, .. } => classe.len() * 2,
            Mudanca::Por { valor, .. } => PESO + valor.nome.len() * 2 + valor.dados.len(),
            _ => 0,
        };
        // As transações também gastam memória, até acabarem.
        let entra: usize = lista.iter().map(soma).sum();
        let feitas: usize = self.transacoes.values().flat_map(|t| &t.feitas).map(soma).sum();
        if entra > 0 && entra + feitas + self.base.bytes > MAXIMO_TOTAL {
            return Err(SEM_RECURSOS);
        }
        self.versao += 1;
        let (versao, hora) = (self.versao, self.agora);
        let Some(t) = t else {
            self.valer(&lista);
            return Ok(());
        };
        let t = self.transacoes.get_mut(&t).ok_or(TRANSACAO_ACABOU)?;
        for m in lista {
            let pai = |no: &No| t.arvore.nos[no].pai;
            let toca = match &m {
                Mudanca::Criar { pai, .. } => alloc::vec![*pai],
                Mudanca::Por { no, .. } | Mudanca::Tirar { no, .. } | Mudanca::Proteger { no, .. } => alloc::vec![*no],
                Mudanca::Excluir { no } | Mudanca::Renomear { no, .. } => alloc::vec![*no, pai(no)],
                // Classe e atalho são de uma chave que acabou de ser criada.
                Mudanca::Marcar { .. } | Mudanca::Classe { .. } | Mudanca::Atalho { .. } => Vec::new(),
            };
            for no in toca {
                // Só interessam as que já existiam fora.
                if !t.criadas.contains(&no) {
                    let v = t.arvore.nos[&no].versao;
                    t.tocadas.entry(no).or_insert(v);
                }
            }
            if let Mudanca::Criar { no, .. } = m {
                t.criadas.insert(no);
            }
            t.arvore.aplicar(&m, versao, hora).expect("mudança conferida");
            t.feitas.push(m);
        }
        Ok(())
    }

    /// Muda a árvore de todos, anota no diário e avisa quem acompanha.
    fn valer(&mut self, lista: &[Mudanca]) {
        let mut guarda = Vec::new();
        for m in lista {
            let (no, tipo) = match m {
                Mudanca::Criar { pai, .. } => (*pai, AVISA_NOME),
                Mudanca::Por { no, .. } | Mudanca::Tirar { no, .. } => (*no, AVISA_VALOR),
                Mudanca::Excluir { no } | Mudanca::Renomear { no, .. } => (self.base.nos[no].pai, AVISA_NOME),
                Mudanca::Proteger { no, .. } => (*no, AVISA_SEGURANCA),
                // Faz parte de criar, que já avisou.
                Mudanca::Classe { no, .. } | Mudanca::Atalho { no } => (*no, 0),
                Mudanca::Marcar { .. } => continue,
            };
            let some = match m {
                Mudanca::Criar { volatil, .. } => *volatil,
                Mudanca::Por { no, .. } | Mudanca::Tirar { no, .. } | Mudanca::Excluir { no } | Mudanca::Renomear { no, .. }
                | Mudanca::Proteger { no, .. } | Mudanca::Classe { no, .. } | Mudanca::Atalho { no } => {
                    self.base.nos[no].volatil
                }
                Mudanca::Marcar { .. } => true,
            };
            if !some && self.anota && !self.refazer {
                disco::gravar(&mut guarda, m);
            }
            let acima: BTreeSet<No> = self.base.acima(no).collect();
            // Quem acompanha a própria chave sabe quando ela some ou muda de nome, seja qual for o filtro.
            let ela = match m {
                Mudanca::Excluir { no } | Mudanca::Renomear { no, .. } => Some(*no),
                _ => None,
            };
            self.base.aplicar(m, self.versao, self.agora).expect("mudança conferida");
            self.contar(&acima, no, ela, tipo);
        }
        if !guarda.is_empty() {
            self.sequencia += 1;
            self.soma = disco::fechar_registro(&mut self.diario, self.sequencia, self.agora, self.soma, &guarda);
            self.limitar_espera();
        }
    }

    /// Dispara os avisos de uma mudança em `no`, que está abaixo de `acima`.
    fn contar(&mut self, acima: &BTreeSet<No>, no: No, ela: Option<No>, tipo: u32) {
        for x in self.abertas.values_mut().filter(|x| x.transacao.is_none()) {
            let Some(a) = &mut x.aviso else { continue };
            let dentro = x.no == no || a.arvore && acima.contains(&x.no);
            if ela == Some(x.no) {
                // Além de avisar, acaba o acompanhamento: o próximo pedido começa outro.
                self.sinais.extend(a.esperam.drain(..).map(|e| e.0));
                x.aviso = None;
            } else if dentro && a.filtro & tipo != 0 {
                a.pendente = a.esperam.is_empty();
                self.sinais.extend(a.esperam.drain(..).map(|e| e.0));
            }
        }
    }

    fn abrir_no(&mut self, no: No, transacao: Option<u32>) -> u32 {
        self.proximo += 1;
        self.abertas.insert(self.proximo, Aberta { no, transacao, aviso: None });
        self.proximo
    }

    // --- chaves ---

    /// Abertura da raiz, dentro ou fora de uma transação.
    pub fn raiz(&mut self, transacao: Option<u32>) -> R<u32> {
        self.arvore(transacao)?;
        Ok(self.abrir_no(RAIZ, transacao))
    }

    pub fn abrir(&mut self, a: u32, caminho: &[u16]) -> R<u32> {
        let (arvore, no, t, partes) = self.ver_caminho(a, caminho)?;
        let no = arvore.achar(no, &partes)?;
        Ok(self.abrir_no(no, t))
    }

    /// O mesmo, mas se a última do caminho é um atalho, abre o próprio atalho.
    pub fn abrir_atalho(&mut self, a: u32, caminho: &[u16]) -> R<u32> {
        let (arvore, no, t, partes) = self.ver_caminho(a, caminho)?;
        let no = arvore.achar_com(no, &partes, true, &mut 0)?;
        Ok(self.abrir_no(no, t))
    }

    /// Cria tudo o que falta no caminho. O segundo valor diz se a última já existia.
    pub fn criar(&mut self, a: u32, caminho: &[u16], volatil: bool) -> R<(u32, bool)> {
        self.criar_com(a, caminho, Jeito { volatil, ..Jeito::default() }, |mae, _| Ok(mae.clone()))
    }

    /// O mesmo, com `seguranca` dizendo o descritor de cada chave nova, a partir do descritor da de
    /// cima. O segundo valor que ela recebe diz se é a última do caminho. Se ela recusa, ficam as
    /// criadas até ali.
    pub fn criar_com(
        &mut self, a: u32, caminho: &[u16], jeito: Jeito, mut seguranca: impl FnMut(&Descritor, bool) -> R<Descritor>,
    ) -> R<(u32, bool)> {
        if !self.abertas.contains_key(&a) {
            return Err(6);
        }
        if jeito.classe.len() > MAXIMO_CLASSE {
            return Err(CLASSE_COMPRIDA);
        }
        if caminho.first() == Some(&BARRA) {
            return Err(CAMINHO_RUIM);
        }
        let volatil = jeito.volatil;
        let partes: Vec<&[u16]> = caminho.split(|c| *c == BARRA).filter(|p| !p.is_empty()).collect();
        if partes.first().is_some_and(|p| p.len() > MAXIMO_NOME) {
            return Err(PARAMETRO);
        }
        let (arvore, mut no, t) = self.ver(a)?;
        let mut faltam = &partes[..];
        if !faltam.is_empty() {
            no = arvore.seguir(no, &mut 0)?;
        }
        while let Some((p, resto)) = faltam.split_first() {
            let Some(f) = arvore.chave(no)?.filhos.get(&dobrar(p)) else { break };
            let ela_mesma = resto.is_empty() && (jeito.atalho || jeito.no_atalho);
            (no, faltam) = (if ela_mesma { *f } else { arvore.seguir(*f, &mut 0)? }, resto);
        }
        if faltam.is_empty() {
            if jeito.atalho {
                return Err(JA_EXISTE);
            }
            return Ok((self.abrir_no(no, t), true));
        }
        // Como no Windows, o que vem antes de um nome ou nível impossível é criado mesmo assim.
        let cabem = (MAXIMO_FUNDO + 1).saturating_sub(arvore.acima(no).count());
        let bons = faltam.iter().take(cabem).take_while(|p| p.len() <= MAXIMO_NOME).count();
        if bons > 0 && arvore.chave(no)?.volatil && !volatil {
            return Err(FILHO_FIXO);
        }
        let (mut lista, mut recusa) = (Vec::new(), None);
        let mut mae = arvore.chave(no)?.seguranca.clone();
        for (i, p) in faltam[..bons].iter().enumerate() {
            match seguranca(&mae, i + 1 == faltam.len()).and_then(|d| cabe(&d).map(|_| d)) {
                Ok(d) if d == *mae => {}
                Ok(d) => mae = Arc::new(d),
                Err(e) => {
                    recusa = Some(e);
                    break;
                }
            }
            let novo = self.proximo_no;
            self.proximo_no += 1;
            lista.push(Mudanca::Criar { no: novo, pai: no, nome: p.to_vec(), volatil, seguranca: Some(mae.clone()) });
            if !jeito.classe.is_empty() {
                lista.push(Mudanca::Classe { no: novo, classe: jeito.classe.to_vec() });
            }
            if jeito.atalho && i + 1 == faltam.len() {
                lista.push(Mudanca::Atalho { no: novo });
            }
            no = novo;
        }
        if !lista.is_empty() {
            self.fazer(t, lista)?;
        }
        if let Some(e) = recusa {
            return Err(e);
        }
        if bons < faltam.len() {
            return Err(PARAMETRO);
        }
        // Com vários níveis novos, a função do Windows cria um por vez, e a parte vazia depois da
        // última barra já existe.
        let havia = bons > 1 && caminho.last() == Some(&BARRA);
        Ok((self.abrir_no(no, t), havia))
    }

    /// Outra abertura da mesma chave, dentro de uma transação.
    pub fn em(&mut self, a: u32, t: u32) -> R<u32> {
        let no = self.abertas.get(&a).ok_or(6u32)?.no;
        self.arvore(Some(t))?.chave(no)?;
        Ok(self.abrir_no(no, Some(t)))
    }

    pub fn seguranca(&self, a: u32) -> R<&Descritor> {
        let (arvore, no, _) = self.ver(a)?;
        Ok(&arvore.chave(no)?.seguranca)
    }

    /// Troca o descritor. As chaves de dentro ficam como estão: no Windows, é a função que mexe
    /// nelas, uma a uma.
    pub fn proteger(&mut self, a: u32, d: Descritor) -> R<()> {
        let (_, no, t) = self.ver(a)?;
        cabe(&d)?;
        self.fazer(t, alloc::vec![Mudanca::Proteger { no, seguranca: Arc::new(d) }])
    }

    /// Se `pode` aceita os descritores de tudo o que há abaixo da chave.
    pub fn todas_abaixo(&self, a: u32, mut pode: impl FnMut(&Descritor) -> bool) -> R<bool> {
        let (arvore, no, _) = self.ver(a)?;
        Ok(arvore.abaixo(no).iter().filter(|n| **n != no).all(|n| pode(&arvore.nos[n].seguranca)))
    }

    /// Dá um descritor à raiz, se ninguém deu. Não vai para o disco: vale até alguém trocar.
    pub fn raiz_padrao(&mut self, d: Descritor) {
        if self.base.nos[&RAIZ].seguranca.dono.is_none() {
            self.base.aplicar(&Mudanca::Proteger { no: RAIZ, seguranca: Arc::new(d) }, 0, 0).expect("há raiz");
        }
    }

    /// Chaves e transações abertas, para os testes.
    pub fn abertas(&self) -> usize {
        self.abertas.len() + self.transacoes.len()
    }

    /// Fecha e solta quem esperava um aviso por esta abertura.
    pub fn fechar(&mut self, a: u32) -> R<()> {
        let x = self.abertas.remove(&a).ok_or(6u32)?;
        self.sinais.extend(x.aviso.into_iter().flat_map(|a| a.esperam).map(|e| e.0));
        Ok(())
    }

    /// Exclui uma chave sem filhos, mesmo aberta. Caminho vazio é a própria.
    pub fn excluir(&mut self, a: u32, caminho: &[u16]) -> R<()> {
        let (arvore, no, t, partes) = self.ver_caminho(a, caminho)?;
        let no = arvore.achar(no, &partes)?;
        let c = arvore.chave(no)?;
        if no == RAIZ || !c.filhos.is_empty() {
            return Err(NEGADO);
        }
        self.fazer(t, alloc::vec![Mudanca::Excluir { no }])
    }

    /// Exclui tudo o que há em uma chave e, com caminho, ela também.
    pub fn excluir_arvore(&mut self, a: u32, caminho: Option<&[u16]>) -> R<()> {
        let (arvore, no, t, partes) = self.ver_caminho(a, caminho.unwrap_or(&[]))?;
        let no = arvore.achar(no, &partes)?;
        let fica = caminho.is_none_or(|c| c.is_empty()) || no == RAIZ;
        let valores = arvore.chave(no)?.valores.iter().map(|v| Mudanca::Tirar { no, nome: v.nome.clone() });
        let mut lista: Vec<_> = if fica { valores.collect() } else { Vec::new() };
        lista.extend(arvore.abaixo(no).into_iter().filter(|n| !fica || *n != no).map(|no| Mudanca::Excluir { no }));
        if lista.is_empty() { Ok(()) } else { self.fazer(t, lista) }
    }

    pub fn renomear(&mut self, a: u32, caminho: &[u16], nome: &[u16]) -> R<()> {
        let (arvore, no, t, partes) = self.ver_caminho(a, caminho)?;
        let no = arvore.achar(no, &partes)?;
        if nome.is_empty() || nome.contains(&BARRA) || nome.len() > MAXIMO_NOME {
            return Err(PARAMETRO);
        }
        // Nem para mudar só as maiúsculas.
        if no == RAIZ {
            return Err(NEGADO);
        }
        let pai = arvore.chave(no)?.pai;
        if arvore.chave(pai)?.filhos.contains_key(&dobrar(nome)) {
            // Medido: a tentativa avisa como se tivesse dado certo.
            if t.is_none() {
                let acima: BTreeSet<No> = arvore.acima(pai).collect();
                self.contar(&acima, pai, Some(no), AVISA_NOME);
            }
            return Err(NEGADO);
        }
        self.fazer(t, alloc::vec![Mudanca::Renomear { no, nome: nome.to_vec() }])
    }

    pub fn resumo(&self, a: u32) -> R<Resumo> {
        let (arvore, no, _) = self.ver(a)?;
        let c = arvore.chave(no)?;
        Ok(Resumo { filhos: c.filhos.len() as u32, valores: c.valores.len() as u32, maiores: c.maiores, hora: c.hora })
    }

    pub fn classe(&self, a: u32) -> R<&[u16]> {
        let (arvore, no, _) = self.ver(a)?;
        Ok(&arvore.chave(no)?.classe)
    }

    /// Nome e hora do filho número `i`: em ordem alfabética, primeiro os que ficam e depois os que
    /// somem ao desligar.
    pub fn filho(&self, a: u32, i: u32) -> R<(&[u16], u64)> {
        self.filho_com_classe(a, i).map(|(nome, _, hora)| (nome, hora))
    }

    pub fn filho_com_classe(&self, a: u32, i: u32) -> R<(&[u16], &[u16], u64)> {
        let (arvore, no, _) = self.ver(a)?;
        let filhos = &arvore.chave(no)?.filhos;
        let de = |volatil| filhos.values().filter_map(|f| arvore.nos.get(f)).filter(move |c| c.volatil == volatil);
        let c = de(false).chain(de(true)).nth(i as usize).ok_or(FIM_DA_LISTA)?;
        Ok((&c.nome, &c.classe, c.hora))
    }

    // --- valores ---

    pub fn valor(&self, a: u32, nome: &[u16]) -> R<&Valor> {
        let (arvore, no, _) = self.ver(a)?;
        arvore.chave(no)?.valores.iter().find(|v| iguais(&v.nome, nome)).ok_or(NAO_EXISTE)
    }

    pub fn valor_numero(&self, a: u32, i: u32) -> R<&Valor> {
        let (arvore, no, _) = self.ver(a)?;
        arvore.chave(no)?.valores.get(i as usize).ok_or(FIM_DA_LISTA)
    }

    pub fn por_valor(&mut self, a: u32, nome: &[u16], tipo: u32, dados: &[u8]) -> R<()> {
        if self.abertas.contains_key(&a) && nome.len() > MAXIMO_NOME_DE_VALOR {
            return Err(PARAMETRO);
        }
        let (_, no, t) = self.ver(a)?;
        if dados.len() > MAXIMO_VALOR {
            return Err(SEM_RECURSOS);
        }
        // Medido: um atalho só aceita o destino, e só com o tipo certo.
        let destino = tipo == DESTINO && nome.iter().copied().map(maiuscula).eq("SYMBOLICLINKVALUE".encode_utf16());
        if self.arvore(t)?.chave(no)?.atalho && !destino {
            return Err(NEGADO);
        }
        // Gravar o que já está lá não é mudança.
        if self.valor(a, nome).is_ok_and(|v| v.tipo == tipo && v.dados == dados) {
            return Ok(());
        }
        let valor = Valor { nome: nome.to_vec(), tipo, dados: dados.to_vec() };
        self.fazer(t, alloc::vec![Mudanca::Por { no, valor }])
    }

    pub fn tirar_valor(&mut self, a: u32, nome: &[u16]) -> R<()> {
        self.valor(a, nome)?;
        let (_, no, t) = self.ver(a)?;
        self.fazer(t, alloc::vec![Mudanca::Tirar { no, nome: nome.to_vec() }])
    }

    // --- avisos ---

    /// Sinaliza `evento` na próxima mudança, uma vez. O primeiro pedido de cada abertura fixa o que
    /// ela acompanha, e o que mudou entre dois pedidos sinaliza na hora.
    pub fn avisar(&mut self, a: u32, arvore: bool, filtro: u32, evento: u32) -> R<()> {
        self.avisar_thread(a, arvore, filtro, evento, None)
    }

    /// O mesmo, com o pedido acabando junto com a thread.
    pub fn avisar_thread(&mut self, a: u32, arvore: bool, filtro: u32, evento: u32, thread: Option<u32>) -> R<()> {
        if self.abertas.contains_key(&a) && filtro & !AVISOS != 0 {
            return Err(PARAMETRO);
        }
        self.ver(a)?;
        let x = self.abertas.get_mut(&a).ok_or(6u32)?;
        let v = x.aviso.get_or_insert(Aviso { filtro, arvore, pendente: false, esperam: Vec::new() });
        if core::mem::take(&mut v.pendente) {
            self.sinais.push(evento);
        } else {
            v.esperam.push((evento, thread.filter(|_| filtro & AVISO_SEM_THREAD == 0)));
        }
        Ok(())
    }

    /// Uma thread acabou: o que ela esperava é sinalizado, mesmo sem mudança.
    pub fn thread_acabou(&mut self, thread: u32) {
        for a in self.abertas.values_mut().filter_map(|x| x.aviso.as_mut()) {
            let sinais = &mut self.sinais;
            a.esperam.retain(|(evento, t)| {
                let fica = *t != Some(thread);
                if !fica {
                    sinais.push(*evento);
                }
                fica
            });
        }
    }

    /// Eventos a sinalizar agora.
    pub fn recolher_sinais(&mut self) -> Vec<u32> {
        core::mem::take(&mut self.sinais)
    }

    // --- transações ---

    /// Começa uma transação, que vê o registro como ele está agora mais as próprias mudanças.
    pub fn comecar(&mut self) -> R<u32> {
        if self.transacoes.len() >= MAXIMO_TRANSACOES {
            return Err(SEM_RECURSOS);
        }
        self.proximo += 1;
        let t = Transacao { arvore: self.base.clone(), feitas: Vec::new(), criadas: BTreeSet::new(), tocadas: BTreeMap::new() };
        self.transacoes.insert(self.proximo, t);
        Ok(self.proximo)
    }

    /// Faz valer tudo de uma vez. Se alguém mudou as mesmas chaves nesse meio tempo, nada vale.
    pub fn confirmar(&mut self, t: u32) -> R<()> {
        let t = self.transacoes.remove(&t).ok_or(TRANSACAO_ACABOU)?;
        if t.tocadas.iter().any(|(no, v)| self.base.nos.get(no).is_none_or(|c| c.versao != *v)) {
            return Err(TRANSACAO_EM_CONFLITO);
        }
        self.versao += 1;
        self.valer(&t.feitas);
        Ok(())
    }

    pub fn desistir(&mut self, t: u32) -> R<()> {
        self.transacoes.remove(&t).map(|_| ()).ok_or(TRANSACAO_ACABOU)
    }
}
