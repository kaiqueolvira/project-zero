//! Leitura de volumes NTFS (spec D06). Nada aqui grava: isso é com `gravar` (spec D07).
//!
//! Tudo o que vem do disco é conferido: um volume estragado dá erro, nunca derruba o kernel.

use crate::cache::{Cache, Disco};
use crate::volume::{Falha, Item, OCULTO, PASTA, SISTEMA, SO_LEITURA, ARQUIVO};
use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

pub mod diario;
pub mod gravar;
pub mod permissoes;
#[cfg(test)]
mod testes;

type R<T> = Result<T, Falha>;

const PADRAO: u32 = 0x10;
const LISTA: u32 = 0x20;
const CONTEUDO: u32 = 0x80;
const RAIZ_DO_INDICE: u32 = 0x90;
const INDICE: u32 = 0xa0;
const FIM: u32 = 0xffff_ffff;

pub const RAIZ: u32 = 5;
const MAPA: u32 = 6;
const MAIUSCULAS: u32 = 10;
/// Daqui para baixo são os arquivos do próprio formato.
const PRIMEIRO_COMUM: u32 = 24;

pub const REDIRECIONADO: u16 = 0x400;
/// Atributos que os programas veem: os comuns, esparso, redirecionado, comprimido e cifrado.
const VISIVEIS: u16 = SO_LEITURA | OCULTO | SISTEMA | ARQUIVO | 0x80 | 0x100 | 0x200 | REDIRECIONADO | 0x800 | 0x1000 | 0x2000 | 0x4000;

pub const COMPRIMIDO: u16 = 1;
const CIFRADO: u16 = 0x4000;
/// Listas e pastas maiores que isto só existem em volume estragado.
const MAXIMO_NA_MEMORIA: u64 = 16 << 20;
/// Profundidade de uma árvore de nomes. As de verdade passam pouco de 4.
const MAXIMO_NIVEIS: u32 = 16;

fn n16(b: &[u8], i: usize) -> R<usize> {
    let b = b.get(i..).and_then(|b| b.first_chunk()).ok_or(Falha::Corrompido)?;
    Ok(u16::from_le_bytes(*b).into())
}
fn n32(b: &[u8], i: usize) -> R<u32> {
    let b = b.get(i..).and_then(|b| b.first_chunk()).ok_or(Falha::Corrompido)?;
    Ok(u32::from_le_bytes(*b))
}
fn n64(b: &[u8], i: usize) -> R<u64> {
    let b = b.get(i..).and_then(|b| b.first_chunk()).ok_or(Falha::Corrompido)?;
    Ok(u64::from_le_bytes(*b))
}
fn parte(b: &[u8], i: usize, n: usize) -> R<&[u8]> {
    i.checked_add(n).and_then(|f| b.get(i..f)).ok_or(Falha::Corrompido)
}
fn letras(b: &[u8]) -> Vec<u16> {
    b.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect()
}

/// Grupos seguidos do conteúdo. Sem lugar no disco, valem zero.
#[derive(Debug, Clone, Copy)]
struct Trecho {
    comeco: u64,
    quantos: u64,
    lugar: Option<u64>,
}

/// O conteúdo de um atributo.
#[derive(Clone)]
pub struct Dados {
    /// Os pequenos ficam dentro do registro.
    dentro: Option<Vec<u8>>,
    trechos: Vec<Trecho>,
    pub tamanho: u64,
    pub valido: u64,
    cifrado: bool,
    /// Grupos que são comprimidos juntos; zero se não é comprimido.
    unidade: u64,
    /// A última unidade aberta, para leituras pequenas não a refazerem.
    aberta: Option<(u64, Vec<u8>)>,
    /// Os sinais e a unidade como estão no disco, para guardar de volta.
    sinais: u16,
    potencia: u16,
}

impl Dados {
    fn vazio() -> Self {
        Dados {
            dentro: None, trechos: Vec::new(), tamanho: 0, valido: 0, cifrado: false, unidade: 0, aberta: None,
            sinais: 0, potencia: 0,
        }
    }
}

/// Desfaz a troca que protege o fim de cada setor de um registro.
fn conferir(b: &mut [u8], marca: &[u8; 4]) -> R<()> {
    if !b.starts_with(marca) {
        return Err(Falha::Corrompido);
    }
    let (onde, quantos) = (n16(b, 4)?, n16(b, 6)?);
    if quantos != b.len() / 512 + 1 {
        return Err(Falha::Corrompido);
    }
    let troca = parte(b, onde, quantos * 2)?.to_vec();
    for (s, certo) in b.as_chunks_mut::<512>().0.iter_mut().zip(troca[2..].as_chunks::<2>().0) {
        if s[510..] != troca[..2] {
            return Err(Falha::Corrompido);
        }
        s[510..].copy_from_slice(certo);
    }
    Ok(())
}

fn ler_trechos(mut b: &[u8], mut comeco: u64, grupos: u64) -> R<Vec<Trecho>> {
    let mut v = Vec::new();
    let mut lugar = 0i64;
    loop {
        let c = *b.first().ok_or(Falha::Corrompido)?;
        if c == 0 {
            return Ok(v);
        }
        let (n, m) = (usize::from(c & 15), usize::from(c >> 4));
        if n == 0 || n > 8 || m > 8 {
            return Err(Falha::Corrompido);
        }
        let numero = |b: &[u8]| {
            let sinal = if b.last().is_some_and(|x| x & 0x80 != 0) { 0xff } else { 0 };
            let mut v = [sinal; 8];
            v[..b.len()].copy_from_slice(b);
            i64::from_le_bytes(v)
        };
        let quantos = u64::try_from(numero(parte(b, 1, n)?)).map_err(|_| Falha::Corrompido)?;
        let onde = if m == 0 { None } else {
            lugar = lugar.checked_add(numero(parte(b, 1 + n, m)?)).ok_or(Falha::Corrompido)?;
            let l = u64::try_from(lugar).map_err(|_| Falha::Corrompido)?;
            l.checked_add(quantos).filter(|f| *f <= grupos).ok_or(Falha::Corrompido)?;
            Some(l)
        };
        let fim = comeco.checked_add(quantos).filter(|f| quantos > 0 && *f <= 1 << 52).ok_or(Falha::Corrompido)?;
        v.push(Trecho { comeco, quantos, lugar: onde });
        comeco = fim;
        b = &b[1 + n + m..];
    }
}

/// Um pedaço de atributo, como está em um registro.
struct Pedaco<'a> {
    tipo: u32,
    nome: Vec<u16>,
    /// Grupo do conteúdo em que este pedaço começa.
    comeco: u64,
    b: &'a [u8],
}

struct Registro(Vec<u8>);

impl Registro {
    fn pasta(&self) -> R<bool> {
        Ok(n16(&self.0, 0x16)? & 2 != 0)
    }

    fn pedacos(&self) -> R<Vec<Pedaco<'_>>> {
        let mut v = Vec::new();
        let mut p = n16(&self.0, 0x14)?;
        loop {
            let tipo = n32(&self.0, p)?;
            if tipo == FIM {
                return Ok(v);
            }
            let n = n32(&self.0, p + 4)? as usize;
            let b = parte(&self.0, p, n)?;
            if n < 0x18 {
                return Err(Falha::Corrompido);
            }
            let nome = letras(parte(b, n16(b, 10)?, usize::from(b[9]) * 2)?);
            let comeco = if b[8] != 0 { n64(b, 0x10)? } else { 0 };
            v.push(Pedaco { tipo, nome, comeco, b });
            p += n;
        }
    }
}

/// Um nome em uma pasta.
struct Entrada<'a> {
    numero: u32,
    /// O que há sobre o arquivo; vazio na última do bloco.
    chave: &'a [u8],
    /// Bloco com os nomes menores que este.
    abaixo: Option<u64>,
}

impl Entrada<'_> {
    fn nome(&self) -> R<Vec<u16>> {
        let n = usize::from(*self.chave.get(0x40).ok_or(Falha::Corrompido)?);
        Ok(letras(parte(self.chave, 0x42, n * 2)?))
    }
    /// O nome curto, que existe só para programas antigos.
    fn curto(&self) -> bool {
        self.chave.get(0x41) == Some(&2)
    }
    fn item(&self, pasta: u32) -> R<Item> {
        let sinais = n32(self.chave, 0x38)?;
        let e_pasta = if sinais & 0x1000_0000 != 0 { PASTA } else { 0 };
        let tamanho = n64(self.chave, 0x30)?;
        let datas = [n64(self.chave, 8)?, n64(self.chave, 0x20)?, n64(self.chave, 0x10)?];
        Ok(Item::do_ntfs(self.nome()?, sinais as u16 & VISIVEIS | e_pasta, (pasta, self.numero), tamanho, datas))
    }
}

/// As entradas de um bloco, ou da raiz. `b` começa no cabeçalho delas.
fn entradas(b: &[u8]) -> R<Vec<Entrada<'_>>> {
    let (mut p, fim) = (n32(b, 0)? as usize, n32(b, 4)? as usize);
    let b = parte(b, 0, fim)?;
    let mut v = Vec::new();
    loop {
        let n = n16(b, p + 8)?;
        let e = parte(b, p, n)?;
        let sinais = n16(e, 12)?;
        let ultima = sinais & 2 != 0;
        if n < 16 {
            return Err(Falha::Corrompido);
        }
        v.push(Entrada {
            // Os 16 bits de cima contam quantas vezes o registro foi reusado.
            numero: if ultima { 0 } else { numero_do_registro(n64(e, 0)?)? },
            chave: if ultima { &[] } else { parte(e, 16, n16(e, 10)?)? },
            abaixo: if sinais & 1 != 0 { Some(n64(e, n - 8)?) } else { None },
        });
        if ultima {
            return Ok(v);
        }
        p += n;
    }
}

fn numero_do_registro(r: u64) -> R<u32> {
    u32::try_from(r & 0xffff_ffff_ffff).map_err(|_| Falha::Corrompido)
}

/// Abre uma unidade comprimida (LZNT1). O que faltar vale zero.
fn abrir_unidade(b: &[u8], n: usize) -> R<Vec<u8>> {
    let mut v = Vec::with_capacity(n);
    let mut p = 0;
    while v.len() < n && p + 2 <= b.len() {
        let c = n16(b, p)?;
        if c == 0 {
            break;
        }
        let bloco = parte(b, p + 2, (c & 0xfff) + 1)?;
        p += 2 + bloco.len();
        let inicio = v.len();
        if c & 0x8000 == 0 {
            v.extend(bloco);
        } else {
            let mut q = 0;
            while q < bloco.len() {
                let sinais = bloco[q];
                q += 1;
                for bit in 0..8 {
                    if q >= bloco.len() {
                        break;
                    }
                    if sinais & 1 << bit == 0 {
                        v.push(bloco[q]);
                        q += 1;
                        continue;
                    }
                    let t = n16(bloco, q)?;
                    q += 2;
                    // Quanto mais longe no bloco, mais bits dizem a distância e menos o tamanho.
                    let feito = v.len() - inicio;
                    let para_distancia = (usize::BITS - feito.saturating_sub(1).leading_zeros()).max(4);
                    let para_tamanho = 16u32.checked_sub(para_distancia).ok_or(Falha::Corrompido)?;
                    let (tamanho, distancia) = ((t & ((1 << para_tamanho) - 1)) + 3, (t >> para_tamanho) + 1);
                    if distancia > feito || feito + tamanho > 4096 {
                        return Err(Falha::Corrompido);
                    }
                    for _ in 0..tamanho {
                        v.push(v[v.len() - distancia]);
                    }
                }
            }
        }
        if v.len() - inicio > 4096 {
            return Err(Falha::Corrompido);
        }
        v.resize(inicio + 4096, 0);
    }
    v.resize(n, 0);
    Ok(v)
}

pub struct Ntfs {
    pub grupo: u64,
    pub grupos: u32,
    pub livres: u32,
    /// Bytes de um registro e de um bloco de nomes.
    registro: usize,
    bloco: usize,
    /// Onde está a tabela de registros.
    tabela: Dados,
    pub maiusculas: Vec<u16>,
}

impl Ntfs {
    /// `b` é o primeiro setor, que já disse ser NTFS.
    pub fn montar<D: Disco>(c: &mut Cache<D>, b: &[u8; 512]) -> R<Self> {
        let por_grupo = match b[13] {
            n @ 0..=0x80 => u64::from(n),
            // Grupos maiores que 64 KiB são guardados como potência.
            n => 1u64.checked_shl(256 - u32::from(n)).unwrap_or(0),
        };
        if n16(b, 11)? != 512 || !por_grupo.is_power_of_two() || por_grupo > 4096 {
            return Err(Falha::NaoReconhecido);
        }
        let grupo = por_grupo * 512;
        let setores = n64(b, 40)?;
        let grupos = u32::try_from(setores / por_grupo).map_err(|_| Falha::Corrompido)?;
        // Em grupos ou, se negativo, como potência de dois em bytes.
        let medida = |x: u8| {
            let n = if x < 0x80 { u64::from(x) * grupo } else { 1u64.checked_shl(256 - u32::from(x)).unwrap_or(0) };
            if n.is_power_of_two() && (512..=65536).contains(&n) { Ok(n as usize) } else { Err(Falha::Corrompido) }
        };
        if setores > c.setores() || grupos == 0 {
            return Err(Falha::Corrompido);
        }
        let mut n = Ntfs {
            grupo, grupos, livres: 0, registro: medida(b[64])?, bloco: medida(b[68])?,
            tabela: Dados::vazio(),
            maiusculas: Vec::new(),
        };
        // A cópia só é usada quando o original não presta.
        n.achar_tabela(c, n64(b, 48)?).or_else(|_| n.achar_tabela(c, n64(b, 56)?))?;
        let mut m = n.conteudo(c, MAIUSCULAS)?;
        let m = n.tudo(c, &mut m)?;
        if m.len() != 0x2_0000 {
            return Err(Falha::Corrompido);
        }
        n.maiusculas = letras(&m);
        n.contar_livres(c)?;
        Ok(n)
    }

    /// A tabela descreve a si mesma: o primeiro registro diz onde estão os outros.
    fn achar_tabela<D: Disco>(&mut self, c: &mut Cache<D>, onde: u64) -> R<()> {
        if onde >= self.grupos.into() {
            return Err(Falha::Corrompido);
        }
        let mut b = vec![0; self.registro];
        c.ler(onde * self.grupo, &mut b)?;
        conferir(&mut b, b"FILE")?;
        let r = Registro(b);
        let primeiro = r.pedacos()?.into_iter().find(|p| p.tipo == CONTEUDO && p.nome.is_empty() && p.comeco == 0);
        self.tabela = self.abrir(&primeiro.ok_or(Falha::Corrompido)?)?;
        // Muito dividida, o resto da descrição está em registros que ela mesma guarda.
        for (numero, comeco) in self.lista(c, &r, CONTEUDO, &[])?.unwrap_or_default() {
            if comeco > 0 {
                let x = self.ler_registro(c, numero, true)?;
                self.continuar(&x, comeco)?;
            }
        }
        self.completa(&self.tabela)
    }

    fn continuar(&mut self, r: &Registro, comeco: u64) -> R<()> {
        let mut p = r.pedacos()?.into_iter();
        let p = p.find(|p| p.tipo == CONTEUDO && p.nome.is_empty() && p.comeco == comeco).ok_or(Falha::Corrompido)?;
        let mais = self.trechos(&p)?;
        self.tabela.trechos.extend(mais);
        Ok(())
    }

    fn contar_livres<D: Disco>(&mut self, c: &mut Cache<D>) -> R<()> {
        let mut m = self.conteudo(c, MAPA)?;
        let bytes = u64::from(self.grupos).div_ceil(8);
        if m.tamanho < bytes {
            return Err(Falha::Corrompido);
        }
        let mut b = vec![0; 1 << 16];
        let (mut p, mut usados) = (0, 0u32);
        while p < bytes {
            let n = (bytes - p).min(b.len() as u64) as usize;
            self.ler(c, &mut m, p, &mut b[..n])?;
            if p + n as u64 == bytes && !self.grupos.is_multiple_of(8) {
                b[n - 1] &= (1 << (self.grupos % 8)) - 1;
            }
            usados += b[..n].iter().map(|x| x.count_ones()).sum::<u32>();
            p += n as u64;
        }
        self.livres = self.grupos - usados;
        Ok(())
    }

    /// `extra`: continuação de outro registro.
    fn ler_registro<D: Disco>(&self, c: &mut Cache<D>, numero: u32, extra: bool) -> R<Registro> {
        let mut b = vec![0; self.registro];
        let pos = u64::from(numero) * self.registro as u64;
        if pos + self.registro as u64 > self.tabela.valido {
            return Err(Falha::Corrompido);
        }
        self.ler_trechos_do_disco(c, &self.tabela.trechos, pos, &mut b)?;
        conferir(&mut b, b"FILE")?;
        if n16(&b, 0x16)? & 1 == 0 || (n64(&b, 0x20)? & 0xffff_ffff_ffff != 0) != extra {
            return Err(Falha::Corrompido);
        }
        Ok(Registro(b))
    }

    fn trechos(&self, p: &Pedaco) -> R<Vec<Trecho>> {
        ler_trechos(p.b.get(n16(p.b, 0x20)?..).ok_or(Falha::Corrompido)?, p.comeco, self.grupos.into())
    }

    fn abrir(&self, p: &Pedaco) -> R<Dados> {
        let sinais = n16(p.b, 12)? as u16;
        let mut d = Dados { cifrado: sinais & CIFRADO != 0, sinais, ..Dados::vazio() };
        if p.b[8] == 0 {
            let v = parte(p.b, n16(p.b, 0x14)?, n32(p.b, 0x10)? as usize)?.to_vec();
            (d.tamanho, d.valido, d.dentro) = (v.len() as u64, v.len() as u64, Some(v));
            return Ok(d);
        }
        (d.tamanho, d.valido) = (n64(p.b, 0x30)?, n64(p.b, 0x38)?);
        d.potencia = n16(p.b, 0x22)? as u16;
        if d.valido > d.tamanho || d.tamanho > i64::MAX as u64 {
            return Err(Falha::Corrompido);
        }
        if sinais & COMPRIMIDO != 0 {
            d.unidade = 1u64.checked_shl(n16(p.b, 0x22)? as u32).unwrap_or(0);
            // O Windows só usa 16 grupos, com grupos de até 4 KiB.
            if !(1..=16).contains(&d.unidade) || d.unidade * self.grupo > 65536 {
                return Err(Falha::Corrompido);
            }
        }
        d.trechos = self.trechos(p)?;
        Ok(d)
    }

    /// Os trechos precisam cobrir tudo, em ordem.
    fn completa(&self, d: &Dados) -> R<()> {
        let mut fim = 0;
        for t in &d.trechos {
            if t.comeco != fim {
                return Err(Falha::Corrompido);
            }
            fim += t.quantos;
        }
        if d.dentro.is_none() && fim < d.valido.div_ceil(self.grupo) { Err(Falha::Corrompido) } else { Ok(()) }
    }

    /// Registros que guardam os pedaços de um atributo, quando não couberam em um só.
    fn lista<D: Disco>(&self, c: &mut Cache<D>, r: &Registro, tipo: u32, nome: &[u16]) -> R<Option<Vec<(u32, u64)>>> {
        let Some(p) = r.pedacos()?.into_iter().find(|p| p.tipo == LISTA) else { return Ok(None) };
        let mut d = self.abrir(&p)?;
        self.completa(&d)?;
        let b = self.tudo(c, &mut d)?;
        let (mut v, mut p) = (Vec::new(), 0);
        while p < b.len() {
            let n = n16(&b, p + 4)?;
            let e = parte(&b, p, n)?;
            if n < 0x1a {
                return Err(Falha::Corrompido);
            }
            if n32(e, 0)? == tipo && letras(parte(e, e[7].into(), usize::from(e[6]) * 2)?) == nome {
                v.push((numero_do_registro(n64(e, 0x10)?)?, n64(e, 8)?));
            }
            p += n;
        }
        Ok(Some(v))
    }

    fn atributo<D: Disco>(&self, c: &mut Cache<D>, numero: u32, r: &Registro, tipo: u32, nome: &[u16]) -> R<Option<Dados>> {
        let do_nome = |p: &Pedaco| p.tipo == tipo && p.nome == nome;
        let Some(partes) = self.lista(c, r, tipo, nome)? else {
            let Some(p) = r.pedacos()?.into_iter().find(do_nome) else { return Ok(None) };
            let d = self.abrir(&p)?;
            self.completa(&d)?;
            return Ok(Some(d));
        };
        let mut junto: Option<Dados> = None;
        for (n, comeco) in partes {
            let outro;
            let x = if n == numero { r } else {
                outro = self.ler_registro(c, n, true)?;
                &outro
            };
            let p = x.pedacos()?.into_iter().find(|p| do_nome(p) && p.comeco == comeco).ok_or(Falha::Corrompido)?;
            match &mut junto {
                None => junto = Some(self.abrir(&p)?),
                Some(d) => d.trechos.extend(self.trechos(&p)?),
            }
        }
        if let Some(d) = &junto {
            self.completa(d)?;
        }
        Ok(junto)
    }

    fn conteudo<D: Disco>(&self, c: &mut Cache<D>, numero: u32) -> R<Dados> {
        let r = self.ler_registro(c, numero, false)?;
        self.atributo(c, numero, &r, CONTEUDO, &[])?.ok_or(Falha::Corrompido)
    }

    fn tudo<D: Disco>(&self, c: &mut Cache<D>, d: &mut Dados) -> R<Vec<u8>> {
        if d.tamanho > MAXIMO_NA_MEMORIA {
            return Err(Falha::Corrompido);
        }
        let mut b = vec![0; d.tamanho as usize];
        self.ler(c, d, 0, &mut b)?;
        Ok(b)
    }

    // --- conteúdo ---

    /// Lugar no disco e bytes seguidos a partir de `pos`.
    fn onde(&self, t: &[Trecho], pos: u64) -> R<(Option<u64>, u64)> {
        let g = pos / self.grupo;
        let t = t.get(t.partition_point(|t| t.comeco + t.quantos <= g)).ok_or(Falha::Corrompido)?;
        let dentro = pos - t.comeco * self.grupo;
        Ok((t.lugar.map(|l| l * self.grupo + dentro), t.quantos * self.grupo - dentro))
    }

    fn ler_trechos_do_disco<D: Disco>(&self, c: &mut Cache<D>, t: &[Trecho], mut pos: u64, mut b: &mut [u8]) -> R<()> {
        while !b.is_empty() {
            let (onde, n) = self.onde(t, pos)?;
            let n = n.min(b.len() as u64) as usize;
            let (agora, resto) = b.split_at_mut(n);
            match onde {
                Some(onde) => c.ler(onde, agora)?,
                None => agora.fill(0),
            }
            (pos, b) = (pos + n as u64, resto);
        }
        Ok(())
    }

    /// Lê `b` inteiro; quem chama já conferiu que cabe no tamanho.
    pub fn ler<D: Disco>(&self, c: &mut Cache<D>, d: &mut Dados, pos: u64, b: &mut [u8]) -> R<()> {
        if d.cifrado {
            return Err(Falha::AcessoNegado);
        }
        if let Some(v) = &d.dentro {
            b.copy_from_slice(parte(v, pos as usize, b.len())?);
            return Ok(());
        }
        let bons = d.valido.saturating_sub(pos).min(b.len() as u64) as usize;
        let (mut b, resto) = b.split_at_mut(bons);
        resto.fill(0);
        if d.unidade == 0 {
            return self.ler_trechos_do_disco(c, &d.trechos, pos, b);
        }
        let n = d.unidade * self.grupo;
        let mut pos = pos;
        while !b.is_empty() {
            let u = pos / n;
            if d.aberta.as_ref().is_none_or(|a| a.0 != u) {
                d.aberta = Some((u, self.unidade(c, d, u)?));
            }
            let (_, v) = d.aberta.as_ref().expect("recém-aberta");
            let v = &v[(pos % n) as usize..];
            let m = v.len().min(b.len());
            let (agora, depois) = b.split_at_mut(m);
            agora.copy_from_slice(&v[..m]);
            (pos, b) = (pos + m as u64, depois);
        }
        Ok(())
    }

    fn unidade<D: Disco>(&self, c: &mut Cache<D>, d: &Dados, u: u64) -> R<Vec<u8>> {
        let n = d.unidade * self.grupo;
        // Só os grupos do começo têm lugar; os que a compressão poupou, não.
        let mut cheios = 0;
        while cheios < n {
            match self.onde(&d.trechos, u * n + cheios) {
                Ok((Some(_), m)) => cheios += m,
                Ok((None, _)) => break,
                // O fim do arquivo pode deixar a última unidade pela metade.
                Err(_) if cheios > 0 => break,
                Err(e) => return Err(e),
            }
        }
        let cheios = cheios.min(n);
        let mut b = vec![0; cheios as usize];
        self.ler_trechos_do_disco(c, &d.trechos, u * n, &mut b)?;
        if cheios == 0 || cheios == n {
            b.resize(n as usize, 0);
            return Ok(b);
        }
        abrir_unidade(&b, n as usize)
    }

    /// Traz para o cache o que provavelmente será lido em seguida.
    pub fn adiantar<D: Disco>(&self, c: &mut Cache<D>, d: &Dados, mut pos: u64, quanto: u64) -> R<()> {
        let fim = pos.saturating_add(quanto).min(d.valido);
        while d.dentro.is_none() && pos < fim {
            let (onde, n) = self.onde(&d.trechos, pos)?;
            let n = n.min(fim - pos);
            if let Some(o) = onde {
                c.trazer(o / 512, (o + n).div_ceil(512) - o / 512)?;
            }
            pos += n;
        }
        Ok(())
    }

    // --- pastas ---

    /// Completa o item com o que o próprio arquivo diz, que é mais novo do que o da pasta.
    pub fn abrir_item<D: Disco>(&self, c: &mut Cache<D>, i: &mut Item) -> R<Option<Dados>> {
        if i.atributos & REDIRECIONADO != 0 {
            return Err(Falha::SemAcesso);
        }
        let numero = i.primeiro;
        let r = self.ler_registro(c, numero, false)?;
        let padrao = self.atributo(c, numero, &r, PADRAO, &[])?.ok_or(Falha::Corrompido)?;
        let padrao = padrao.dentro.ok_or(Falha::Corrompido)?;
        i.atributos = n32(&padrao, 0x20)? as u16 & VISIVEIS;
        i.datas = [n64(&padrao, 0)?, n64(&padrao, 0x18)?, n64(&padrao, 8)?];
        if r.pasta()? {
            i.atributos |= PASTA;
            return Ok(None);
        }
        let d = self.atributo(c, numero, &r, CONTEUDO, &[])?.ok_or(Falha::Corrompido)?;
        i.por_tamanho(d.tamanho);
        Ok(Some(d))
    }

    /// Raiz e blocos dos nomes de uma pasta.
    fn indice<D: Disco>(&self, c: &mut Cache<D>, numero: u32) -> R<(Vec<u8>, Option<Dados>)> {
        let nome: Vec<u16> = "$I30".encode_utf16().collect();
        let r = self.ler_registro(c, numero, false)?;
        let raiz = self.atributo(c, numero, &r, RAIZ_DO_INDICE, &nome)?.and_then(|d| d.dentro).ok_or(Falha::NaoEPasta)?;
        if n32(&raiz, 8)? as usize != self.bloco || n32(&raiz, 0)? != 0x30 {
            return Err(Falha::Corrompido);
        }
        Ok((raiz, self.atributo(c, numero, &r, INDICE, &nome)?))
    }

    fn bloco_de_nomes<D: Disco>(&self, c: &mut Cache<D>, d: &mut Option<Dados>, qual: u64) -> R<Vec<u8>> {
        let d = d.as_mut().ok_or(Falha::Corrompido)?;
        // Contado em grupos; se o bloco é menor que um grupo, em setores.
        let passo = if self.grupo <= self.bloco as u64 { self.grupo } else { 512 };
        let pos = qual.checked_mul(passo).filter(|p| *p < d.valido).ok_or(Falha::Corrompido)?;
        if d.valido - pos < self.bloco as u64 {
            return Err(Falha::Corrompido);
        }
        let mut b = vec![0; self.bloco];
        self.ler(c, d, pos, &mut b)?;
        conferir(&mut b, b"INDX")?;
        if n64(&b, 16)? != qual { Err(Falha::Corrompido) } else { Ok(b) }
    }

    pub fn listar<D: Disco>(&self, c: &mut Cache<D>, pasta: u32) -> R<Vec<Item>> {
        let (raiz, mut blocos) = self.indice(c, pasta)?;
        let (mut v, mut vistos) = (Vec::new(), BTreeSet::new());
        self.percorrer(c, pasta, &raiz[16..], &mut blocos, &mut vistos, &mut v, 0)?;
        Ok(v)
    }

    fn percorrer<D: Disco>(
        &self, c: &mut Cache<D>, pasta: u32, b: &[u8], blocos: &mut Option<Dados>, vistos: &mut BTreeSet<u64>,
        v: &mut Vec<Item>, nivel: u32,
    ) -> R<()> {
        for e in entradas(b)? {
            if let Some(q) = e.abaixo {
                if !vistos.insert(q) || nivel == MAXIMO_NIVEIS {
                    return Err(Falha::Corrompido);
                }
                let b = self.bloco_de_nomes(c, blocos, q)?;
                self.percorrer(c, pasta, &b[24..], blocos, vistos, v, nivel + 1)?;
            }
            // O Windows também não mostra os arquivos do formato.
            if !e.chave.is_empty() && !e.curto() && e.numero >= PRIMEIRO_COMUM {
                v.push(e.item(pasta)?);
            }
        }
        Ok(())
    }

    /// Desce pela árvore até o nome, sem ler a pasta toda.
    pub fn achar<D: Disco>(&self, c: &mut Cache<D>, pasta: u32, nome: &[u16]) -> R<Option<Item>> {
        let grande = |n: &[u16]| -> Vec<u16> { n.iter().map(|c| self.maiusculas[usize::from(*c)]).collect() };
        let nome = grande(nome);
        let (mut b, mut blocos) = self.indice(c, pasta)?;
        let mut cabecalho = 16;
        for _ in 0..=MAXIMO_NIVEIS {
            let mut abaixo = None;
            for e in entradas(&b[cabecalho..])? {
                let ordem = if e.chave.is_empty() { core::cmp::Ordering::Greater } else { grande(&e.nome()?).cmp(&nome) };
                if ordem.is_eq() {
                    if e.numero < PRIMEIRO_COMUM {
                        return if e.numero == RAIZ { Ok(None) } else { Err(Falha::AcessoNegado) };
                    }
                    return e.item(pasta).map(Some);
                }
                if ordem.is_gt() {
                    abaixo = e.abaixo;
                    break;
                }
            }
            let Some(q) = abaixo else { return Ok(None) };
            b = self.bloco_de_nomes(c, &mut blocos, q)?;
            cabecalho = 24;
        }
        Err(Falha::Corrompido)
    }
}
