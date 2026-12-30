//! Diário das gravações em NTFS (spec D07): cada mudança do que descreve o volume vale por inteiro
//! ou não vale.
//!
//! O formato do diário do Windows não é público. Este é nosso e só existe enquanto o volume está
//! aberto para gravar: fica na segunda metade do arquivo de diário, que precisa estar em branco, e
//! some ao fechar. A primeira metade nunca é tocada.
//!
//! Ordem de uma mudança, com uma barreira entre os passos: conteúdo novo e cópia dos setores;
//! aviso de que a cópia vale; os setores no lugar definitivo, e por último os da cópia da tabela de
//! registros; aviso de que acabou.

use crate::cache::{Disco, FalhaDeDisco, SETOR};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec;
use alloc::vec::Vec;

type Setor = [u8; SETOR];
const MARCA: &[u8; 16] = b"BASCULANTE-D07-2";
/// Cada setor mudado ocupa três números na lista: onde, a soma de antes e a de depois.
const POR_SETOR: usize = SETOR / 24;
/// Quantos registros sem nome cabem no aviso. O programa que tenha mais do que isso abertos deixa
/// os outros para o `chkdsk` se a energia faltar.
const ORFAOS: usize = 116;

/// FNV-1a. Só precisa notar um setor diferente, não resistir a quem queira enganar.
fn soma(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325, |s, x| (s ^ u64::from(*x)).wrapping_mul(0x100_0000_01b3))
}
/// Setores que cabem em um pedido ao disco.
const JUNTOS: usize = 128;

/// Divide a lista em partes de setores vizinhos, para cada uma ser um pedido só.
fn vizinhos(s: &[u64]) -> impl Iterator<Item = core::ops::Range<usize>> + '_ {
    let mut i = 0;
    core::iter::from_fn(move || {
        let a = i;
        while i < s.len() && i - a < JUNTOS && (i == a || s[i] == s[i - 1] + 1) {
            i += 1;
        }
        (i > a).then_some(a..i)
    })
}
fn ler_setores(d: &mut impl Disco, s: &[u64]) -> Result<Vec<u8>, FalhaDeDisco> {
    let mut b = vec![0; s.len() * SETOR];
    for r in vizinhos(s) {
        d.ler(s[r.start], &mut b[r.start * SETOR..r.end * SETOR])?;
    }
    Ok(b)
}
fn gravar_setores(d: &mut impl Disco, s: &[u64], b: &[u8]) -> Result<(), FalhaDeDisco> {
    vizinhos(s).try_for_each(|r| d.gravar(s[r.start], &b[r.start * SETOR..r.end * SETOR]))
}
fn numero(b: &[u8], i: usize) -> u64 {
    b[i..].first_chunk().map_or(0, |b| u64::from_le_bytes(*b))
}

pub type Mudancas = BTreeMap<u64, Setor>;

/// O disco, com as mudanças que ainda não foram para ele.
pub struct Pendente<D> {
    pub disco: D,
    /// De operações terminadas, à espera de ir juntas.
    pub novos: Mudancas,
    /// Da operação em curso, que ainda pode ser desfeita.
    pub desta: Option<Mudancas>,
    /// O conteúdo dos arquivos vai direto: nada no disco leva aos grupos novos ainda.
    pub direto: bool,
}

impl<D> Pendente<D> {
    pub fn novo(disco: D) -> Self {
        Pendente { disco, novos: Mudancas::new(), desta: None, direto: false }
    }

    /// Põe por cima do que veio do disco o que ainda não foi para ele.
    fn cobrir(&self, setor: u64, b: &mut [u8]) {
        for novos in [Some(&self.novos), self.desta.as_ref()].into_iter().flatten() {
            for (s, dados) in novos.range(setor..setor + (b.len() / SETOR) as u64) {
                b[(s - setor) as usize * SETOR..][..SETOR].copy_from_slice(dados);
            }
        }
    }
}

impl<D: Disco> Disco for Pendente<D> {
    fn ler(&mut self, setor: u64, b: &mut [u8]) -> Result<(), FalhaDeDisco> {
        self.disco.ler(setor, b)?;
        self.cobrir(setor, b);
        Ok(())
    }
    fn ler_varios(&mut self, trechos: &[(u64, usize)], mut b: &mut [u8]) -> Result<(), FalhaDeDisco> {
        self.disco.ler_varios(trechos, b)?;
        for (setor, n) in trechos {
            let (este, resto) = b.split_at_mut(*n);
            self.cobrir(*setor, este);
            b = resto;
        }
        Ok(())
    }
    fn gravar_varios(&mut self, trechos: &[(u64, usize)], mut b: &[u8]) -> Result<(), FalhaDeDisco> {
        if self.desta.is_none() || self.direto {
            return self.disco.gravar_varios(trechos, b);
        }
        for (setor, n) in trechos {
            let (este, resto) = b.split_at(*n);
            self.gravar(*setor, este)?;
            b = resto;
        }
        Ok(())
    }
    fn gravar(&mut self, setor: u64, b: &[u8]) -> Result<(), FalhaDeDisco> {
        match &mut self.desta {
            Some(desta) if !self.direto => {
                desta.extend((setor..).zip(b.as_chunks::<SETOR>().0.iter().copied()));
                Ok(())
            }
            _ => self.disco.gravar(setor, b),
        }
    }
    fn barreira(&mut self) -> Result<(), FalhaDeDisco> {
        self.disco.barreira()
    }
    fn setores(&self) -> u64 {
        self.disco.setores()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Achado {
    /// Nunca usado, ou fechado direito.
    Branco,
    /// Ficou aberto, sem mudança pela metade.
    Aberto,
    /// Ficou aberto com uma mudança copiada, talvez já aplicada em parte.
    Cheio,
    /// Outro sistema escreveu ali.
    Alheio,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Erro {
    Disco,
    /// A mudança não cabe no diário. Nada foi gravado.
    NaoCabe,
    /// Alguém mudou o volume depois da queda: aplicar a cópia o estragaria.
    Mudado,
}

impl From<FalhaDeDisco> for Erro {
    fn from(_: FalhaDeDisco) -> Self {
        Erro::Disco
    }
}

pub struct Diario {
    /// Setores do disco, na ordem do arquivo. O primeiro é o aviso.
    setores: Vec<u64>,
    /// Quantos já não estão em branco.
    usados: usize,
    /// Setores da cópia da tabela de registros. Mudam depois dos outros: o primeiro registro é
    /// preciso para chegar ao diário, e assim um dos dois está sempre inteiro.
    pub copia: Vec<u64>,
    /// Registros sem nome que ainda estão abertos: depois de uma queda, precisam ser soltos.
    pub orfaos: BTreeSet<u32>,
}

impl Diario {
    pub fn novo(setores: Vec<u64>) -> Self {
        Diario { setores, usados: 0, copia: Vec::new(), orfaos: BTreeSet::new() }
    }

    fn aviso(&self, d: &mut impl Disco, quantos: usize, copia: u64) -> Result<(), FalhaDeDisco> {
        let mut b = [0; SETOR];
        b[..16].copy_from_slice(MARCA);
        b[16..24].copy_from_slice(&(quantos as u64).to_le_bytes());
        b[24..32].copy_from_slice(&copia.to_le_bytes());
        b[32..40].copy_from_slice(&(self.orfaos.len() as u64).to_le_bytes());
        for (i, o) in self.orfaos.iter().take(ORFAOS).enumerate() {
            b[40 + i * 4..][..4].copy_from_slice(&o.to_le_bytes());
        }
        let s = soma(&b[..504]);
        b[504..].copy_from_slice(&s.to_le_bytes());
        d.gravar(self.setores[0], &b)?;
        d.barreira()
    }

    /// Põe os setores no lugar definitivo.
    fn aplicar(&self, d: &mut impl Disco, v: &[(u64, &[u8])]) -> Result<(), FalhaDeDisco> {
        for depois in [false, true] {
            let (mut s, mut b) = (Vec::new(), Vec::new());
            for x in v.iter().filter(|x| self.copia.contains(&x.0) == depois) {
                s.push(x.0);
                b.extend(x.1);
            }
            gravar_setores(d, &s, &b)?;
            d.barreira()?;
        }
        self.aviso(d, 0, 0)
    }

    fn ler(&self, d: &mut impl Disco, de: usize, n: usize) -> Result<Vec<u8>, FalhaDeDisco> {
        ler_setores(d, &self.setores[de..de + n])
    }

    pub fn ver(&mut self, d: &mut impl Disco) -> Result<Achado, FalhaDeDisco> {
        let b = self.ler(d, 0, 1)?;
        if b.starts_with(MARCA) && soma(&b[..504]) == numero(&b, 504) {
            self.usados = self.setores.len();
            let n = (numero(&b, 32) as usize).min(ORFAOS);
            self.orfaos = b[40..40 + n * 4].as_chunks().0.iter().map(|x| u32::from_le_bytes(*x)).collect();
            return Ok(if numero(&b, 16) == 0 { Achado::Aberto } else { Achado::Cheio });
        }
        for i in (0..self.setores.len()).step_by(JUNTOS) {
            if self.ler(d, i, JUNTOS.min(self.setores.len() - i))?.iter().any(|x| *x != 0xff) {
                return Ok(Achado::Alheio);
            }
        }
        Ok(Achado::Branco)
    }

    pub fn abrir(&mut self, d: &mut impl Disco) -> Result<(), FalhaDeDisco> {
        self.usados = self.usados.max(1);
        self.aviso(d, 0, 0)
    }

    /// Termina a mudança que a queda interrompeu.
    pub fn refazer(&self, d: &mut impl Disco) -> Result<(), Erro> {
        let b = self.ler(d, 0, 1)?;
        let (n, copia) = (numero(&b, 16) as usize, numero(&b, 24));
        let lista = n.div_ceil(POR_SETOR);
        if n.checked_add(lista).is_none_or(|t| t >= self.setores.len()) {
            return Err(Erro::Mudado);
        }
        let b = self.ler(d, 1, lista + n)?;
        if soma(&b) != copia {
            return Err(Erro::Mudado);
        }
        let (lista, novos) = b.split_at(lista * SETOR);
        let mut v = Vec::new();
        for (i, novo) in novos.chunks(SETOR).enumerate() {
            let p = i / POR_SETOR * SETOR + i % POR_SETOR * 24;
            let (onde, antes, depois) = (numero(lista, p), numero(lista, p + 8), numero(lista, p + 16));
            let mut agora = [0; SETOR];
            if onde >= d.setores() || soma(novo) != depois {
                return Err(Erro::Mudado);
            }
            d.ler(onde, &mut agora)?;
            if ![antes, depois].contains(&soma(&agora)) {
                return Err(Erro::Mudado);
            }
            v.push((onde, novo));
        }
        Ok(self.aplicar(d, &v)?)
    }

    /// Se uma mudança de tantos setores cabe.
    pub fn cabe(&self, setores: usize) -> bool {
        1 + setores.div_ceil(POR_SETOR) + setores <= self.setores.len()
    }

    /// Grava a mudança inteira. Se falhar com `NaoCabe`, o volume continua como estava.
    pub fn efetivar(&mut self, d: &mut impl Disco, novos: &Mudancas) -> Result<(), Erro> {
        let mut v = Vec::new();
        let onde: Vec<u64> = novos.keys().copied().collect();
        for (antes, (s, novo)) in ler_setores(d, &onde)?.chunks(SETOR).zip(novos) {
            if antes != novo {
                v.push((*s, soma(antes), *novo));
            }
        }
        // O conteúdo dos arquivos, gravado antes, também precisa estar guardado.
        if v.is_empty() {
            return Ok(d.barreira()?);
        }
        let lista = v.len().div_ceil(POR_SETOR);
        if !self.cabe(v.len()) {
            return Err(Erro::NaoCabe);
        }
        let mut b = vec![0; lista * SETOR];
        for (i, (s, antes, novo)) in v.iter().enumerate() {
            let p = i / POR_SETOR * SETOR + i % POR_SETOR * 24;
            for (j, x) in [*s, *antes, soma(novo)].into_iter().enumerate() {
                b[p + j * 8..][..8].copy_from_slice(&x.to_le_bytes());
            }
        }
        v.iter().for_each(|x| b.extend(x.2));
        self.usados = self.usados.max(1 + b.len() / SETOR);
        gravar_setores(d, &self.setores[1..][..b.len() / SETOR], &b)?;
        d.barreira()?;
        self.aviso(d, v.len(), soma(&b))?;
        let v: Vec<(u64, &[u8])> = v.iter().map(|x| (x.0, &x.2[..])).collect();
        Ok(self.aplicar(d, &v)?)
    }

    /// Deixa em branco tudo menos o aviso.
    pub fn limpar(&mut self, d: &mut impl Disco) -> Result<(), FalhaDeDisco> {
        let s = &self.setores[1..self.usados.max(1)];
        gravar_setores(d, s, &vec![0xff; s.len() * SETOR])?;
        d.barreira()
    }

    pub fn encerrar(&mut self, d: &mut impl Disco) -> Result<(), FalhaDeDisco> {
        d.gravar(self.setores[0], &[0xff; SETOR])?;
        self.usados = 0;
        d.barreira()
    }
}
