//! Gravação em volumes NTFS (spec D07).
//!
//! Só grava em volume desligado direito e com o diário do Windows em branco: o formato dele não é
//! público, e gravar sem o aplicar perderia mudanças. Cada operação passa pelo nosso `diario`.
//!
//! O que não sabemos mudar direito (comprimido, com buracos, cifrado, descrição dividida) é
//! recusado antes de qualquer gravação.

use super::permissoes::da_tabela;
use super::diario::{Achado, Diario, Erro, Mudancas, Pendente};
use super::*;
use crate::cache::Classe;
use alloc::collections::BTreeMap;
use core::cmp::Ordering;

const NOME: u32 = 0x30;
const IDENTIDADE: u32 = 0x40;
pub(super) const SEGURANCA: u32 = 0x50;
const VOLUME: u32 = 0x70;
const OCUPADOS: u32 = 0xb0;
const REDIRECAO: u32 = 0xc0;

const COPIA: u32 = 1;
const DIARIO: u32 = 2;
const SOBRE_O_VOLUME: u32 = 3;
/// O volume precisa ser examinado.
const SUJO: u8 = 1;
/// Sinal de pasta na cópia dos atributos que fica junto do nome.
const E_PASTA: u32 = 0x1000_0000;
/// Usa algo do formato que lemos, mas ainda não sabemos mudar.
pub(super) const NAO_SEI: Falha = Falha::SemAcesso;
/// Conteúdo gravado de cada vez.
const PARTE: usize = 1 << 16;
/// Maior arquivo: o limite que o Windows documenta para grupos de 4 KiB.
const MAIOR: u64 = (1 << 44) - (1 << 16);
pub const ESPARSO: u16 = 0x8000;
/// Atributos que os programas mudam.
const MUDAVEIS: u16 = SO_LEITURA | OCULTO | SISTEMA | ARQUIVO | 0x100 | 0x1000 | 0x2000;
/// Setores que esperam para ir juntos ao disco. Mais do que isso só gasta memória.
const JUNTOS: usize = 512;

impl From<Erro> for Falha {
    fn from(e: Erro) -> Self {
        match e {
            Erro::Disco => Falha::Disco,
            Erro::NaoCabe => Falha::Cheio,
            Erro::Mudado => Falha::SoLeitura,
        }
    }
}

pub(super) fn por(b: &mut [u8], i: usize, v: &[u8]) {
    b[i..i + v.len()].copy_from_slice(v);
}
fn arredondar(n: usize) -> usize {
    n.next_multiple_of(8)
}
fn bytes(n: &[u16]) -> Vec<u8> {
    n.iter().flat_map(|c| c.to_le_bytes()).collect()
}
fn do_indice() -> Vec<u16> {
    "$I30".encode_utf16().collect()
}

/// Protege o fim de cada setor; o contrário de `conferir`.
fn proteger(b: &mut [u8]) -> R<()> {
    let (onde, quantos) = (n16(b, 4)?, n16(b, 6)?);
    let vez = match (n16(b, onde)? as u16).wrapping_add(1) {
        0 | 0xffff => 1,
        v => v,
    };
    parte(b, onde, quantos * 2)?;
    por(b, onde, &vez.to_le_bytes());
    for s in 0..b.len() / 512 {
        let fim = s * 512 + 510;
        let certo = [b[fim], b[fim + 1]];
        por(b, onde + 2 + s * 2, &certo);
        por(b, fim, &vez.to_le_bytes());
    }
    Ok(())
}

pub(super) fn escrever_trechos(t: &[Trecho]) -> Vec<u8> {
    let curto = |n: i64| -> Vec<u8> {
        let b = n.to_le_bytes();
        // Menor quantidade de bytes que ainda guarda o sinal.
        let k = (1..8).find(|k| n >> (k * 8 - 1) == 0 || n >> (k * 8 - 1) == -1).unwrap_or(8);
        b[..k].to_vec()
    };
    let (mut v, mut antes) = (Vec::new(), 0);
    for t in t {
        let n = curto(t.quantos as i64);
        let l = t.lugar.map_or(Vec::new(), |l| curto(l as i64 - core::mem::replace(&mut antes, l as i64)));
        v.push((l.len() << 4 | n.len()) as u8);
        v.extend(n);
        v.extend(l);
    }
    v.push(0);
    v
}

/// Registro sem uso, do tamanho inteiro.
fn em_branco(tamanho: usize, numero: u32, vez: u16) -> Vec<u8> {
    let mut b = vec![0; tamanho];
    let trocas = tamanho / 512 + 1;
    let primeiro = arredondar(0x30 + trocas * 2);
    por(&mut b, 0, b"FILE");
    for (i, x) in [(4, 0x30), (6, trocas), (0x10, vez.into()), (0x14, primeiro)] {
        por(&mut b, i, &(x as u16).to_le_bytes());
    }
    for (i, x) in [(0x18, primeiro as u32 + 8), (0x1c, tamanho as u32), (0x2c, numero), (primeiro, FIM)] {
        por(&mut b, i, &x.to_le_bytes());
    }
    b
}

/// Um registro aberto para mudar, só com a parte em uso.
#[derive(Clone)]
pub(super) struct Ficha {
    numero: u32,
    b: Vec<u8>,
}

/// Posição, tamanho, tipo e nome de um atributo no registro.
type Lugar = (usize, usize, u32, Vec<u16>);

impl Ficha {
    fn lugares(&self) -> R<Vec<Lugar>> {
        let mut p = n16(&self.b, 0x14)?;
        let mut v = Vec::new();
        for x in Registro(self.b.clone()).pedacos()? {
            v.push((p, x.b.len(), x.tipo, x.nome));
            p += x.b.len();
        }
        Ok(v)
    }
    pub(super) fn tem(&self, tipo: u32) -> R<bool> {
        Ok(self.lugares()?.iter().any(|l| l.2 == tipo))
    }
    fn achar(&self, tipo: u32, nome: &[u16]) -> R<Option<&[u8]>> {
        Ok(self.lugares()?.into_iter().find(|l| l.2 == tipo && l.3 == nome).map(|l| &self.b[l.0..l.0 + l.1]))
    }
    /// O valor de um atributo pequeno, no próprio registro.
    pub(super) fn valor(&mut self, tipo: u32) -> R<&mut [u8]> {
        let l = self.lugares()?.into_iter().find(|l| l.2 == tipo).ok_or(Falha::Corrompido)?;
        let a = &mut self.b[l.0..l.0 + l.1];
        let (n, v) = (n32(a, 0x10)? as usize, n16(a, 0x14)?);
        if a[8] != 0 || v + n > a.len() {
            return Err(Falha::Corrompido);
        }
        Ok(&mut a[v..v + n])
    }
    fn trocar(&mut self, p: usize, n: usize, novo: &[u8]) {
        self.b.splice(p..p + n, novo.iter().copied());
        let usado = self.b.len() as u32;
        por(&mut self.b, 0x18, &usado.to_le_bytes());
    }
    fn tirar(&mut self, tipo: u32, nome: &[u16]) -> R<()> {
        if let Some(l) = self.lugares()?.into_iter().find(|l| l.2 == tipo && l.3 == nome) {
            self.trocar(l.0, l.1, &[]);
        }
        Ok(())
    }
    /// Põe ou troca um atributo, mantendo o número dele se já existia.
    fn guardar(&mut self, tipo: u32, nome: &[u16], mut novo: Vec<u8>) -> R<()> {
        let v = self.lugares()?;
        if let Some(l) = v.iter().find(|l| l.2 == tipo && l.3 == nome) {
            let id = [self.b[l.0 + 14], self.b[l.0 + 15]];
            por(&mut novo, 14, &id);
            self.trocar(l.0, l.1, &novo);
            return Ok(());
        }
        let id = n16(&self.b, 0x28)? as u16;
        por(&mut novo, 14, &id.to_le_bytes());
        por(&mut self.b, 0x28, &id.wrapping_add(1).to_le_bytes());
        let depois = v.iter().find(|l| l.2 > tipo || l.2 == tipo && l.3[..] > *nome);
        let fim = v.last().map_or(n16(&self.b, 0x14)?, |l| l.0 + l.1);
        self.trocar(depois.map_or(fim, |l| l.0), 0, &novo);
        Ok(())
    }
    pub(super) fn guardar_valor(&mut self, tipo: u32, nome: &[u16], valor: &[u8]) -> R<()> {
        let v = arredondar(0x18 + nome.len() * 2);
        let mut b = vec![0; arredondar(v + valor.len())];
        let n = b.len() as u32;
        por(&mut b, 0, &tipo.to_le_bytes());
        por(&mut b, 4, &n.to_le_bytes());
        b[9] = nome.len() as u8;
        por(&mut b, 10, &0x18u16.to_le_bytes());
        por(&mut b, 0x10, &(valor.len() as u32).to_le_bytes());
        por(&mut b, 0x14, &(v as u16).to_le_bytes());
        // Os nomes também ficam em um índice, e o formato avisa.
        b[0x16] = u8::from(tipo == NOME);
        por(&mut b, 0x18, &bytes(nome));
        por(&mut b, v, valor);
        self.guardar(tipo, nome, b)
    }
    pub(super) fn guardar_dados(&mut self, tipo: u32, nome: &[u16], d: &Dados, grupo: u64) -> R<()> {
        if let Some(v) = &d.dentro {
            self.guardar_valor(tipo, nome, v)?;
            // O conteúdo pequeno também diz se deve ser comprimido quando crescer.
            let l = self.lugares()?.into_iter().find(|l| l.2 == tipo && l.3 == nome).ok_or(Falha::Corrompido)?;
            por(&mut self.b, l.0 + 12, &d.sinais.to_le_bytes());
            return Ok(());
        }
        let ocupados = d.trechos.iter().filter(|t| t.lugar.is_some()).map(|t| t.quantos).sum::<u64>();
        let grupos = d.trechos.last().map_or(0, |t| t.comeco + t.quantos);
        self.guardar_pedaco(tipo, nome, d, grupo, ocupados * grupo, grupos * grupo)
    }
    /// Um pedaço, ou o único, de um atributo que mora fora do registro.
    fn guardar_pedaco(&mut self, tipo: u32, nome: &[u16], d: &Dados, grupo: u64, ocupado: u64, reservado: u64) -> R<()> {
        debug_assert!(reservado.is_multiple_of(grupo));
        let comeco = d.trechos.first().map_or(0, |t| t.comeco);
        let fim = d.trechos.last().map_or(0, |t| t.comeco + t.quantos);
        let t = escrever_trechos(&d.trechos);
        // Comprimido ou com buracos, o cabeçalho também conta os grupos de verdade.
        let cabecalho = if d.sinais == 0 { 0x40 } else { 0x48 };
        let v = arredondar(cabecalho + nome.len() * 2);
        let mut b = vec![0; arredondar(v + t.len())];
        let n = b.len() as u32;
        por(&mut b, 0, &tipo.to_le_bytes());
        por(&mut b, 4, &n.to_le_bytes());
        (b[8], b[9]) = (1, nome.len() as u8);
        por(&mut b, 10, &(cabecalho as u16).to_le_bytes());
        por(&mut b, 12, &d.sinais.to_le_bytes());
        por(&mut b, 0x10, &comeco.to_le_bytes());
        por(&mut b, 0x18, &fim.wrapping_sub(1).to_le_bytes());
        por(&mut b, 0x20, &(v as u16).to_le_bytes());
        por(&mut b, 0x22, &d.potencia.to_le_bytes());
        // Só o primeiro pedaço diz os tamanhos.
        if comeco == 0 {
            for (i, x) in [reservado, d.tamanho, d.valido].into_iter().enumerate() {
                por(&mut b, 0x28 + i * 8, &x.to_le_bytes());
            }
            if d.sinais != 0 {
                por(&mut b, 0x40, &ocupado.to_le_bytes());
            }
        }
        por(&mut b, cabecalho, &bytes(nome));
        por(&mut b, v, &t);
        self.guardar(tipo, nome, b)
    }
}

/// Um nome em uma pasta, como está no disco, sem o bloco de baixo.
#[derive(Clone, PartialEq)]
struct Linha {
    b: Vec<u8>,
    abaixo: Option<u64>,
}

impl Linha {
    fn nova(registro: u64, chave: &[u8]) -> Self {
        let mut b = vec![0; arredondar(16 + chave.len())];
        por(&mut b, 0, &registro.to_le_bytes());
        por(&mut b, 10, &(chave.len() as u16).to_le_bytes());
        por(&mut b, 16, chave);
        Linha { b, abaixo: None }
    }
    fn chave(&self) -> R<&[u8]> {
        parte(&self.b, 16, n16(&self.b, 10)?)
    }
    fn nome(&self) -> R<Vec<u16>> {
        Entrada { numero: 0, chave: self.chave()?, abaixo: None }.nome()
    }
    fn registro(&self) -> R<u64> {
        n64(&self.b, 0)
    }
    fn tamanho(&self) -> usize {
        self.b.len() + 8 * usize::from(self.abaixo.is_some())
    }
}

/// As linhas de um bloco e o que vem depois da última.
#[derive(Clone)]
struct Galho {
    linhas: Vec<Linha>,
    fim: Option<u64>,
}

impl Galho {
    fn ler(b: &[u8]) -> R<Self> {
        let mut p = n32(b, 0)? as usize;
        let mut g = Galho { linhas: Vec::new(), fim: None };
        for e in entradas(b)? {
            if e.chave.is_empty() {
                g.fim = e.abaixo;
                break;
            }
            let n = n16(b, p + 8)?;
            let mut l = parte(b, p, arredondar(16 + e.chave.len()))?.to_vec();
            l[12..16].fill(0);
            g.linhas.push(Linha { b: l, abaixo: e.abaixo });
            p += n;
        }
        // Ou todas têm bloco abaixo, ou nenhuma.
        if g.linhas.iter().any(|l| l.abaixo.is_some() != g.fim.is_some()) { Err(Falha::Corrompido) } else { Ok(g) }
    }
    fn tamanho(&self) -> usize {
        self.linhas.iter().map(Linha::tamanho).sum::<usize>() + 16 + 8 * usize::from(self.fim.is_some())
    }
    /// Cabeçalho e linhas. `de` é onde elas começam; `lugar`, o que há para elas.
    fn escrever(&self, de: usize, lugar: Option<usize>, sinal: bool) -> Vec<u8> {
        let mut b = vec![0; de];
        let fim = Linha { b: vec![0; 16], abaixo: self.fim };
        for (i, l) in self.linhas.iter().chain([&fim]).enumerate() {
            let p = b.len();
            b.extend(&l.b);
            b.extend(l.abaixo.into_iter().flat_map(u64::to_le_bytes));
            por(&mut b, p + 8, &(l.tamanho() as u16).to_le_bytes());
            b[p + 12] = u8::from(l.abaixo.is_some()) | u8::from(i == self.linhas.len()) << 1;
        }
        let usado = b.len() as u32;
        por(&mut b, 0, &(de as u32).to_le_bytes());
        por(&mut b, 4, &usado.to_le_bytes());
        por(&mut b, 8, &lugar.map_or(usado, |l| l as u32).to_le_bytes());
        b[12] = u8::from(sinal);
        b
    }
}

/// Caminho da raiz até um nome: bloco (a raiz não tem), linhas e posição.
type Caminho = Vec<(Option<u64>, Galho, usize)>;

/// O que é preciso para gravar em um volume, além de o ler.
struct Gravacao {
    mapa: Dados,
    copia: Dados,
    diario: Diario,
    /// Grupos soltos por mudanças que ainda não foram ao disco: até lá, não servem de novo.
    soltos: BTreeMap<u64, u64>,
    /// Soltos pela operação em curso.
    desta: Vec<(u64, u64)>,
    /// Onde continuar a procurar grupos livres.
    proximo: u64,
    /// O volume está marcado como em uso.
    aberto: bool,
    /// O disco falhou no meio de uma mudança.
    parado: bool,
}

pub struct Estado {
    pub n: Ntfs,
    g: Option<Gravacao>,
    /// Já se viu que é seguro gravar. Conferir lê o diário inteiro.
    aceito: bool,
    /// Já se viu que não é seguro gravar.
    recusado: bool,
    /// Ao montar, uma mudança interrompida foi terminada ou desfeita.
    pub recuperado: bool,
}

/// Os setores do nosso diário e os que ele não pode ver mudados.
fn separar_diario<D: Disco>(c: &mut Cache<Pendente<D>>, n: &Ntfs) -> R<(Vec<u64>, Diario)> {
    let d = n.conteudo(c, DIARIO)?;
    if n.bloco < 4096 || d.unidade != 0 || d.valido != d.tamanho || d.tamanho < 1 << 20 {
        return Err(Falha::SoLeitura);
    }
    let lugar = |s: u64| Ok(n.onde(&d.trechos, s * 512)?.0.ok_or(Falha::Corrompido)? / 512);
    let mut setores = (0..d.tamanho / 512).map(lugar).collect::<R<Vec<_>>>()?;
    let mut diario = Diario::novo(setores.split_off(setores.len() / 2));
    let copia = n.conteudo(c, COPIA)?;
    for s in 0..copia.valido / 512 {
        diario.copia.push(n.onde(&copia.trechos, s * 512)?.0.ok_or(Falha::Corrompido)? / 512);
    }
    Ok((setores, diario))
}

fn em_branco_tudo<D: Disco>(d: &mut D, setores: &[u64]) -> R<bool> {
    let mut b = vec![0; PARTE];
    let mut i = 0;
    while i < setores.len() {
        let mut m = 1;
        while m < PARTE / 512 && setores.get(i + m) == Some(&(setores[i] + m as u64)) {
            m += 1;
        }
        d.ler(setores[i], &mut b[..m * 512])?;
        if b[..m * 512].iter().any(|x| *x != 0xff) {
            return Ok(false);
        }
        i += m;
    }
    Ok(true)
}

impl Estado {
    /// Se fomos nós que deixamos o volume pela metade, termina ou desfaz a última mudança.
    pub fn montar<D: Disco>(c: &mut Cache<Pendente<D>>, b: &[u8; 512]) -> R<Self> {
        let mut e = Estado { n: Ntfs::montar(c, b)?, g: None, recusado: false, aceito: false, recuperado: false };
        // Sem diário que se entenda, só se lê.
        let Ok((antes, mut diario)) = separar_diario(c, &e.n) else {
            e.recusado = true;
            return Ok(e);
        };
        let achado = diario.ver(&mut c.disco().disco)?;
        if !matches!(achado, Achado::Aberto | Achado::Cheio) {
            return Ok(e);
        }
        let sujo = sujeira(c, &e.n).map(|s| s.1 & SUJO != 0);
        let certo = em_branco_tudo(&mut c.disco().disco, &antes)? && (sujo == Ok(true) || sujo == Ok(false) && achado == Achado::Aberto);
        if !certo {
            // Outro sistema mexeu depois da queda: a nossa cópia já não vale.
            e.recusado = true;
            return Ok(e);
        }
        if achado == Achado::Cheio {
            match diario.refazer(&mut c.disco().disco) {
                Err(Erro::Disco) => return Err(Falha::Disco),
                Err(_) => {
                    e.recusado = true;
                    return Ok(e);
                }
                Ok(()) => {}
            }
        }
        c.esquecer();
        e.n = Ntfs::montar(c, b)?;
        e.recuperado = true;
        let orfaos = core::mem::take(&mut diario.orfaos);
        e.comecar(c, diario)?;
        let mut w = Escrita { c, e: &mut e, agora: 0 };
        for o in orfaos {
            w.mudar(|w| if w.ficha(o).is_ok_and(|f| n16(&f.b, 0x12) == Ok(0)) { w.soltar_tudo(o) } else { Ok(()) })?;
        }
        w.descarregar()?;
        Ok(e)
    }

    fn comecar<D: Disco>(&mut self, c: &mut Cache<Pendente<D>>, diario: Diario) -> R<()> {
        let (mapa, copia) = (self.n.conteudo(c, MAPA)?, self.n.conteudo(c, COPIA)?);
        if mapa.dentro.is_some() || mapa.unidade != 0 {
            return Err(Falha::SoLeitura);
        }
        self.g = Some(Gravacao {
            mapa, copia, diario, soltos: BTreeMap::new(), desta: Vec::new(), proximo: 0, aberto: false, parado: false,
        });
        self.acordar(c)
    }

    /// Confere, na primeira vez, se é seguro gravar. Não muda nada no disco.
    pub fn aceita<D: Disco>(&mut self, c: &mut Cache<Pendente<D>>) -> R<bool> {
        if self.g.is_none() && !self.recusado && !self.aceito {
            let (antes, mut diario) = separar_diario(c, &self.n)?;
            let branco = em_branco_tudo(&mut c.disco().disco, &antes)?
                && diario.ver(&mut c.disco().disco)? == Achado::Branco;
            self.recusado = !branco || sujeira(c, &self.n).map_or(true, |s| s.1 & SUJO != 0);
            self.aceito = !self.recusado;
        }
        Ok(!self.recusado)
    }

    /// Marca o volume como em uso antes da primeira mudança.
    pub fn acordar<D: Disco>(&mut self, c: &mut Cache<Pendente<D>>) -> R<()> {
        if !self.aceita(c)? {
            return Err(Falha::SoLeitura);
        }
        if self.g.is_none() {
            let (_, diario) = separar_diario(c, &self.n)?;
            return self.comecar(c, diario);
        }
        let g = self.g.as_mut().expect("conferido acima");
        if !g.aberto {
            g.diario.abrir(&mut c.disco().disco)?;
            marcar(c, &self.n, &g.copia, true)?;
            g.aberto = true;
        }
        Ok(())
    }

    /// Se há algo à espera de ir ao disco ou o volume ainda está marcado como em uso.
    pub fn pendente(&self) -> bool {
        self.g.as_ref().is_some_and(|g| g.aberto)
    }
}

/// Onde fica o sinal de volume sujo e quanto vale.
fn sujeira<D: Disco>(c: &mut Cache<Pendente<D>>, n: &Ntfs) -> R<(u64, u8)> {
    let r = n.ler_registro(c, SOBRE_O_VOLUME, false)?;
    let f = Ficha { numero: SOBRE_O_VOLUME, b: r.0 };
    let l = f.lugares()?.into_iter().find(|l| l.2 == VOLUME).ok_or(Falha::Corrompido)?;
    let v = parte(&f.b, l.0 + n16(&f.b, l.0 + 0x14)?, 12)?;
    // Só o NTFS 3 é descrito; outros sinais pedem coisas que não sabemos fazer.
    if v[8] != 3 || v[9] > 1 || v[10] & !SUJO != 0 || v[11] != 0 {
        return Err(Falha::SoLeitura);
    }
    let p = l.0 + n16(&f.b, l.0 + 0x14)? + 10;
    if p % 512 >= 510 {
        return Err(Falha::SoLeitura);
    }
    let (lugar, _) = n.onde(&n.tabela.trechos, u64::from(SOBRE_O_VOLUME) * n.registro as u64 + p as u64)?;
    Ok((lugar.ok_or(Falha::Corrompido)?, v[10]))
}

/// Muda o sinal com um setor só, para nenhuma queda deixar o registro pela metade. Depois iguala a
/// cópia, que uma queda anterior pode ter deixado para trás.
fn marcar<D: Disco>(c: &mut Cache<Pendente<D>>, n: &Ntfs, copia: &Dados, sujo: bool) -> R<()> {
    let (onde, _) = sujeira(c, n)?;
    c.gravar(onde, &[u8::from(sujo)], Classe::Pasta)?;
    c.escrever(Classe::Pasta)?;
    c.barreira()?;
    let mut b = vec![0; copia.valido as usize];
    n.ler_trechos_do_disco(c, &n.tabela.trechos, 0, &mut b)?;
    nos_trechos(c, n, &copia.trechos, 0, &b, Classe::Pasta)?;
    c.escrever(Classe::Pasta)?;
    Ok(c.barreira()?)
}

pub(super) fn nos_trechos<D: Disco>(
    c: &mut Cache<Pendente<D>>, n: &Ntfs, t: &[Trecho], mut pos: u64, mut b: &[u8], k: Classe,
) -> R<()> {
    while !b.is_empty() {
        let (onde, m) = n.onde(t, pos)?;
        let (agora, resto) = b.split_at(m.min(b.len() as u64) as usize);
        c.gravar(onde.ok_or(NAO_SEI)?, agora, k)?;
        (pos, b) = (pos + agora.len() as u64, resto);
    }
    Ok(())
}

/// O volume durante uma mudança.
pub struct Escrita<'a, D> {
    pub c: &'a mut Cache<Pendente<D>>,
    pub e: &'a mut Estado,
    /// Centenas de nanossegundos desde 1601.
    pub agora: u64,
}

impl<D: Disco> Escrita<'_, D> {
    // --- mudanças inteiras ---

    fn g(&mut self) -> &mut Gravacao {
        self.e.g.as_mut().expect("`acordar` vem antes de qualquer mudança")
    }

    /// Faz `f` por inteiro ou deixa tudo como estava. O resultado vai ao disco depois, junto com o
    /// de outras.
    pub(super) fn mudar<T>(&mut self, mut f: impl FnMut(&mut Self) -> R<T>) -> R<T> {
        self.e.acordar(self.c)?;
        let r = self.tentar(&mut f);
        // O espaço que falta pode ser o que as mudanças à espera soltaram.
        if r.as_ref().err() == Some(&Falha::Cheio) && !self.g().soltos.is_empty() {
            self.levar()?;
            return self.tentar(&mut f);
        }
        r
    }

    fn tentar<T>(&mut self, f: &mut impl FnMut(&mut Self) -> R<T>) -> R<T> {
        if self.g().parado {
            return Err(Falha::Disco);
        }
        let (tabela, livres, orfaos) = (self.e.n.tabela.clone(), self.e.n.livres, self.g().diario.orfaos.clone());
        self.c.disco().desta = Some(Mudancas::new());
        let r = f(self).and_then(|x| {
            for (l, n) in self.g().desta.clone() {
                self.marcar_grupos(l, n, false)?;
            }
            self.c.escrever(Classe::Pasta)?;
            self.juntar()?;
            Ok(x)
        });
        self.c.disco().desta = None;
        self.c.disco().direto = false;
        let soltos = core::mem::take(&mut self.g().desta);
        if r.is_ok() {
            self.g().soltos.extend(soltos);
        } else {
            // O conteúdo à espera é de mudanças anteriores, ou de grupos que ninguém usa.
            self.escrever_conteudo()?;
            self.c.esquecer();
            (self.e.n.tabela, self.e.n.livres) = (tabela, livres);
            self.g().diario.orfaos = orfaos;
        }
        r
    }

    /// Soma a operação às que esperam. Se não couberem juntas, as outras vão antes.
    fn juntar(&mut self) -> R<()> {
        let desta = self.c.disco().desta.take().unwrap_or_default();
        let novos = &self.c.disco().novos;
        let total = novos.len() + desta.keys().filter(|s| !novos.contains_key(s)).count();
        if !self.g().diario.cabe(desta.len()) {
            return Err(Falha::Cheio);
        }
        if total > JUNTOS || !self.g().diario.cabe(total) {
            self.levar()?;
        }
        self.c.disco().novos.extend(desta);
        Ok(())
    }

    fn escrever_conteudo(&mut self) -> R<()> {
        let antes = core::mem::replace(&mut self.c.disco().direto, true);
        let r = self.c.escrever(Classe::Dado);
        self.c.disco().direto = antes;
        Ok(r?)
    }

    /// Leva ao disco o que está à espera. O volume continua marcado como em uso.
    fn levar(&mut self) -> R<()> {
        self.escrever_conteudo()?;
        let g = self.e.g.as_mut().expect("há mudanças");
        let p = self.c.disco();
        if g.parado {
            // A falha pode ter vindo no meio: a cópia que está no disco diz o que falta.
            if g.diario.ver(&mut p.disco)? == Achado::Cheio {
                g.diario.refazer(&mut p.disco)?;
            }
        }
        g.parado = true;
        g.diario.efetivar(&mut p.disco, &p.novos)?;
        g.parado = false;
        p.novos.clear();
        g.soltos.clear();
        Ok(())
    }

    /// Leva tudo ao disco e deixa o volume como um desligado direito, a não ser que ainda haja
    /// arquivo aberto sem nome.
    pub fn descarregar(&mut self) -> R<()> {
        if !self.e.pendente() {
            return Ok(());
        }
        self.levar()?;
        let g = self.e.g.as_mut().expect("pendente");
        if !g.diario.orfaos.is_empty() {
            return Ok(());
        }
        g.diario.limpar(&mut self.c.disco().disco)?;
        marcar(self.c, &self.e.n, &g.copia, false)?;
        g.diario.encerrar(&mut self.c.disco().disco)?;
        g.aberto = false;
        Ok(())
    }

    // --- grupos ---

    fn marcar_grupos(&mut self, lugar: u64, quantos: u64, uso: bool) -> R<()> {
        let mut g = lugar;
        while g < lugar + quantos {
            let mut b = vec![0; (((lugar + quantos).div_ceil(8) - g / 8) as usize).min(4096)];
            let mapa = &mut self.e.g.as_mut().expect("aberto").mapa;
            self.e.n.ler(self.c, mapa, g / 8, &mut b)?;
            let comeco = g / 8;
            while g < lugar + quantos && g / 8 < comeco + b.len() as u64 {
                let (i, bit) = ((g / 8 - comeco) as usize, 1 << (g % 8));
                // Soltar o que já está solto, ou o contrário, é sinal de volume estragado.
                if (b[i] & bit != 0) == uso {
                    return Err(Falha::Corrompido);
                }
                b[i] ^= bit;
                g += 1;
            }
            let mapa = &self.e.g.as_ref().expect("aberto").mapa;
            nos_trechos(self.c, &self.e.n, &mapa.trechos, comeco, &b, Classe::Pasta)?;
        }
        let q = quantos as u32;
        self.e.n.livres = if uso { self.e.n.livres.checked_sub(q) } else { Some(self.e.n.livres + q) }.ok_or(Falha::Corrompido)?;
        Ok(())
    }

    /// Se o grupo foi solto por uma mudança que ainda não está no disco.
    fn esperando(&self, grupo: u64) -> bool {
        let g = self.e.g.as_ref().expect("aberto");
        g.soltos.range(..=grupo).next_back().is_some_and(|(l, n)| grupo < l + n)
    }

    /// Escolhe e marca grupos livres. Começa em `perto`, para o arquivo não se dividir.
    fn alocar(&mut self, quantos: u64, perto: Option<u64>) -> R<Vec<(u64, u64)>> {
        let total = u64::from(self.e.n.grupos);
        if quantos > self.e.n.livres.into() {
            return Err(Falha::Cheio);
        }
        let inicio = perto.unwrap_or(self.g().proximo) % total;
        let (mut v, mut falta) = (Vec::new(), quantos);
        // Primeiro só pedaços bons; se não bastar, qualquer um.
        for minimo in [quantos.min(16), 1] {
            for (mut g, fim) in [(inicio, total), (0, inicio)] {
                let mut livre: Option<u64> = None;
                let mut b = [0; 4096];
                let mut carregado = u64::MAX;
                while g <= fim && falta > 0 {
                    let mut solto = false;
                    if g < fim {
                        let q = g / 8 / 4096;
                        if q != carregado {
                            let mapa = &mut self.e.g.as_mut().expect("aberto").mapa;
                            let n = (mapa.tamanho - q * 4096).min(4096) as usize;
                            self.e.n.ler(self.c, mapa, q * 4096, &mut b[..n])?;
                            carregado = q;
                        }
                        solto = b[(g / 8 % 4096) as usize] & 1 << (g % 8) == 0 && !self.esperando(g);
                    }
                    if solto {
                        livre.get_or_insert(g);
                    }
                    if let Some(l) = livre.filter(|l| !solto || g + 1 - l == falta) {
                        let n = if solto { g + 1 - l } else { g - l };
                        // O que segue o próprio arquivo sempre serve.
                        if n >= minimo.min(falta) || perto == Some(l) {
                            self.marcar_grupos(l, n, true)?;
                            v.push((l, n));
                            falta -= n;
                            carregado = u64::MAX;
                        }
                        livre = None;
                    }
                    g += 1;
                }
            }
        }
        if falta > 0 {
            return Err(Falha::Cheio);
        }
        self.g().proximo = v.last().map_or(inicio, |l| l.0 + l.1);
        Ok(v)
    }

    /// Mais `quantos` grupos no fim de um atributo.
    pub(super) fn crescer(&mut self, d: &mut Dados, quantos: u64) -> R<()> {
        let perto = d.trechos.last().and_then(|t| t.lugar.map(|l| l + t.quantos));
        for (lugar, quantos) in self.alocar(quantos, perto)? {
            match d.trechos.last_mut() {
                Some(t) if t.lugar.is_some_and(|l| l + t.quantos == lugar) => t.quantos += quantos,
                u => {
                    let comeco = u.map_or(0, |t| t.comeco + t.quantos);
                    d.trechos.push(Trecho { comeco, quantos, lugar: Some(lugar) });
                }
            }
        }
        Ok(())
    }

    /// Solta tudo o que passa de `ficam` grupos.
    pub(super) fn cortar(&mut self, d: &mut Dados, ficam: u64) {
        while let Some(t) = d.trechos.last_mut().filter(|t| t.comeco + t.quantos > ficam) {
            let saem = t.quantos.min(t.comeco + t.quantos - ficam);
            t.quantos -= saem;
            self.g().desta.extend(t.lugar.map(|l| (l + t.quantos, saem)));
            if t.quantos == 0 {
                d.trechos.pop();
            }
        }
    }

    pub(super) fn reservado(&self, d: &Dados) -> u64 {
        d.trechos.last().map_or(0, |t| t.comeco + t.quantos) * self.e.n.grupo
    }

    // --- registros ---

    pub(super) fn ficha(&mut self, numero: u32) -> R<Ficha> {
        let mut b = self.e.n.ler_registro(self.c, numero, false)?.0;
        let usado = n32(&b, 0x18)? as usize;
        if usado > b.len() || usado < 0x38 || n32(&b, usado - 8)? != FIM && n32(&b, usado - 4)? != FIM {
            return Err(Falha::Corrompido);
        }
        b.truncate(usado);
        Ok(Ficha { numero, b })
    }

    /// Como `ficha`, mas recusa as divididas em vários registros.
    fn ficha_inteira(&mut self, numero: u32) -> R<Ficha> {
        let f = self.ficha(numero)?;
        if f.tem(LISTA)? { Err(NAO_SEI) } else { Ok(f) }
    }

    pub(super) fn cabe(&self, f: &Ficha) -> bool {
        f.b.len() <= self.e.n.registro
    }

    pub(super) fn guardar_ficha(&mut self, f: &Ficha) -> R<()> {
        if !self.cabe(f) {
            return Err(NAO_SEI);
        }
        let mut b = f.b.clone();
        b.resize(self.e.n.registro, 0);
        proteger(&mut b)?;
        self.guardar_registro(f.numero, &b)
    }

    fn guardar_registro(&mut self, numero: u32, b: &[u8]) -> R<()> {
        let pos = u64::from(numero) * b.len() as u64;
        nos_trechos(self.c, &self.e.n, &self.e.n.tabela.trechos, pos, b, Classe::Pasta)?;
        let copia = &self.e.g.as_ref().expect("aberto").copia;
        if pos + b.len() as u64 <= copia.valido {
            nos_trechos(self.c, &self.e.n, &copia.trechos, pos, b, Classe::Pasta)?;
        }
        Ok(())
    }

    pub(super) fn dados(&mut self, f: &Ficha, tipo: u32, nome: &[u16]) -> R<Option<Dados>> {
        self.e.n.atributo(self.c, f.numero, &Registro(f.b.clone()), tipo, nome)
    }

    /// Muda um pedaço de um atributo já do tamanho certo.
    fn dentro_de(&mut self, d: &mut Dados, pos: u64, b: &[u8]) -> R<()> {
        match &mut d.dentro {
            Some(v) => por(v, pos as usize, b),
            None => nos_trechos(self.c, &self.e.n, &d.trechos, pos, b, Classe::Pasta)?,
        }
        Ok(())
    }

    /// Aumenta um mapa de bits até ter `bits`, com os novos livres.
    fn aumentar_mapa(&mut self, d: &mut Dados, bits: u64) -> R<()> {
        while d.valido * 8 < bits {
            let pos = d.valido;
            if let Some(v) = &mut d.dentro {
                v.extend([0; 8]);
            } else if pos + 8 > self.reservado(d) {
                self.crescer(d, 1)?;
            }
            d.valido += 8;
            d.tamanho = d.tamanho.max(d.valido);
            self.dentro_de(d, pos, &[0; 8])?;
        }
        Ok(())
    }

    /// Acha um registro livre, ou aumenta a tabela, e o marca em uso. Devolve também a vez dele.
    fn novo_registro(&mut self) -> R<(u32, u16)> {
        let mut f = self.ficha_inteira(0)?;
        let mut m = self.dados(&f, OCUPADOS, &[])?.ok_or(Falha::Corrompido)?;
        let tam = self.e.n.registro as u64;
        let ha = self.e.n.tabela.valido / tam;
        let b = self.e.n.tudo(self.c, &mut m)?;
        let bits = ha.min(m.valido * 8);
        let livre = (u64::from(PRIMEIRO_COMUM)..bits).find(|i| b[(i / 8) as usize] & 1 << (i % 8) == 0);
        let numero = match livre {
            Some(n) => n,
            None => {
                let mais = 16;
                let mut t = self.e.n.tabela.clone();
                let falta = (t.valido + mais * tam).saturating_sub(self.reservado(&t));
                self.crescer(&mut t, falta.div_ceil(self.e.n.grupo))?;
                t.valido += mais * tam;
                t.tamanho = t.tamanho.max(t.valido);
                self.e.n.tabela = t.clone();
                for n in ha..ha + mais {
                    let mut b = em_branco(self.e.n.registro, n as u32, 1);
                    proteger(&mut b)?;
                    self.guardar_registro(n as u32, &b)?;
                }
                self.aumentar_mapa(&mut m, ha + mais)?;
                f.guardar_dados(CONTEUDO, &[], &t, self.e.n.grupo)?;
                ha
            }
        };
        let numero = u32::try_from(numero).map_err(|_| Falha::Cheio)?;
        let mut b = [0];
        self.e.n.ler(self.c, &mut m, u64::from(numero) / 8, &mut b)?;
        self.dentro_de(&mut m, u64::from(numero) / 8, &[b[0] | 1 << (numero % 8)])?;
        f.guardar_dados(OCUPADOS, &[], &m, self.e.n.grupo)?;
        self.guardar_ficha(&f)?;
        // O que estava ali diz a vez; se estiver em uso, o mapa mentiu.
        let mut b = vec![0; self.e.n.registro];
        self.e.n.ler_trechos_do_disco(self.c, &self.e.n.tabela.trechos, u64::from(numero) * tam, &mut b)?;
        if conferir(&mut b, b"FILE").is_err() {
            return Ok((numero, 1));
        }
        if n16(&b, 0x16)? & 1 != 0 {
            return Err(Falha::Corrompido);
        }
        Ok((numero, (n16(&b, 0x10)? as u16).max(1)))
    }

    /// Solta o registro e aumenta a vez dele, para nenhuma referência antiga servir.
    fn soltar_registro(&mut self, numero: u32, extra: bool) -> R<()> {
        let mut b = self.e.n.ler_registro(self.c, numero, extra)?.0;
        for p in Registro(b.clone()).pedacos()? {
            if p.b[8] != 0 {
                let t = self.e.n.trechos(&p)?;
                self.g().desta.extend(t.iter().filter_map(|t| t.lugar.map(|l| (l, t.quantos))));
            }
        }
        let vez = match (n16(&b, 0x10)? as u16).wrapping_add(1) {
            0 => 1,
            v => v,
        };
        por(&mut b, 0x10, &vez.to_le_bytes());
        let sinais = n16(&b, 0x16)? as u16 & !1;
        por(&mut b, 0x16, &sinais.to_le_bytes());
        proteger(&mut b)?;
        self.guardar_registro(numero, &b)?;
        let mut f = self.ficha_inteira(0)?;
        let mut m = self.dados(&f, OCUPADOS, &[])?.ok_or(Falha::Corrompido)?;
        let (i, bit, mut x) = (u64::from(numero) / 8, 1 << (numero % 8), [0]);
        self.e.n.ler(self.c, &mut m, i, &mut x)?;
        if x[0] & bit == 0 {
            return Err(Falha::Corrompido);
        }
        self.dentro_de(&mut m, i, &[x[0] ^ bit])?;
        if m.dentro.is_some() {
            f.guardar_dados(OCUPADOS, &[], &m, self.e.n.grupo)?;
            self.guardar_ficha(&f)?;
        }
        Ok(())
    }

    // --- nomes ---

    fn comparar(&self, a: &[u16], b: &[u16]) -> Ordering {
        let grande = |c: &u16| self.e.n.maiusculas[usize::from(*c)];
        a.iter().map(grande).cmp(b.iter().map(grande))
    }

    fn raiz(&mut self, f: &Ficha) -> R<Galho> {
        let v = self.dados(f, RAIZ_DO_INDICE, &do_indice())?.and_then(|d| d.dentro).ok_or(Falha::NaoEPasta)?;
        if n32(&v, 0)? != NOME || n32(&v, 8)? as usize != self.e.n.bloco {
            return Err(Falha::Corrompido);
        }
        Galho::ler(&v[16..])
    }

    fn galho(&mut self, blocos: &mut Option<Dados>, qual: u64) -> R<Galho> {
        Galho::ler(&self.e.n.bloco_de_nomes(self.c, blocos, qual)?[24..])
    }

    fn passo(&self) -> u64 {
        // Contado em grupos; se o bloco é menor que um grupo, em setores.
        self.e.n.bloco as u64 / if self.e.n.grupo <= self.e.n.bloco as u64 { self.e.n.grupo } else { 512 }
    }

    /// Onde começam as linhas de um bloco, a partir do cabeçalho delas.
    fn inicio_do_bloco(&self) -> usize {
        arredondar(0x28 + (self.e.n.bloco / 512 + 1) * 2) - 24
    }

    fn cabe_no_bloco(&self, g: &Galho) -> bool {
        24 + self.inicio_do_bloco() + g.tamanho() <= self.e.n.bloco
    }

    fn guardar_galho(&mut self, blocos: &Dados, qual: u64, g: &Galho) -> R<()> {
        let pos = qual / self.passo() * self.e.n.bloco as u64;
        let mut b = vec![0; self.e.n.bloco];
        // A proteção precisa mudar em relação ao que já estava ali.
        self.e.n.ler_trechos_do_disco(self.c, &blocos.trechos, pos, &mut b)?;
        let vez = if b.starts_with(b"INDX") { n16(&b, n16(&b, 4)?.min(510)).unwrap_or(0) } else { 0 };
        b.fill(0);
        por(&mut b, 0, b"INDX");
        por(&mut b, 4, &0x28u16.to_le_bytes());
        por(&mut b, 6, &((self.e.n.bloco / 512 + 1) as u16).to_le_bytes());
        por(&mut b, 0x10, &qual.to_le_bytes());
        por(&mut b, 0x28, &(vez as u16).to_le_bytes());
        let linhas = g.escrever(self.inicio_do_bloco(), Some(self.e.n.bloco - 24), g.fim.is_some());
        // O cabeçalho das linhas tem 16 bytes; entre ele e elas fica a proteção.
        por(&mut b, 24, &linhas[..16]);
        por(&mut b, 24 + self.inicio_do_bloco(), &linhas[self.inicio_do_bloco()..]);
        proteger(&mut b)?;
        nos_trechos(self.c, &self.e.n, &blocos.trechos, pos, &b, Classe::Pasta)
    }

    fn por_raiz(&self, f: &mut Ficha, g: &Galho) -> R<()> {
        let nome = do_indice();
        let mut v = vec![0; 16];
        por(&mut v, 0, &NOME.to_le_bytes());
        // A ordem dos nomes é a de arquivos.
        por(&mut v, 4, &1u32.to_le_bytes());
        por(&mut v, 8, &(self.e.n.bloco as u32).to_le_bytes());
        v[12] = self.passo() as u8;
        let grande = f.achar(INDICE, &nome)?.is_some();
        v.extend(g.escrever(16, None, grande));
        f.guardar_valor(RAIZ_DO_INDICE, &nome, &v)
    }

    fn por_galho(&mut self, f: &mut Ficha, blocos: &Option<Dados>, onde: Option<u64>, g: &Galho) -> R<()> {
        match onde {
            None => self.por_raiz(f, g),
            Some(q) => self.guardar_galho(blocos.as_ref().ok_or(Falha::Corrompido)?, q, g),
        }
    }

    /// Desce até `nome`. Com `exato`, só serve a linha desse registro e desse nome, sem trocar
    /// maiúsculas; sem ele, para onde o nome deveria entrar.
    fn descer(&mut self, f: &Ficha, blocos: &mut Option<Dados>, nome: &[u16], exato: Option<u64>) -> R<Caminho> {
        let mut v: Caminho = vec![(None, self.raiz(f)?, 0)];
        loop {
            let (_, g, i) = v.last_mut().ok_or(Falha::NaoExiste)?;
            let desce = loop {
                let Some(l) = g.linhas.get(*i) else {
                    break g.fim;
                };
                let n = l.nome()?;
                let ordem = self.comparar(&n, nome);
                if ordem.is_eq() {
                    match exato {
                        Some(r) if l.registro()? == r && n == nome => return Ok(v),
                        None => return Err(Falha::JaExiste),
                        _ => {}
                    }
                }
                if ordem.is_ge() {
                    break l.abaixo;
                }
                *i += 1;
            };
            match desce {
                Some(q) if v.len() <= MAXIMO_NIVEIS as usize => {
                    let g = self.galho(blocos, q)?;
                    v.push((Some(q), g, 0));
                }
                Some(_) => return Err(Falha::Corrompido),
                None if exato.is_none() => return Ok(v),
                None => return Err(Falha::NaoExiste),
            }
        }
    }

    /// Todas as linhas, em ordem.
    fn todas(&mut self, g: Galho, blocos: &mut Option<Dados>, v: &mut Vec<Linha>, nivel: u32) -> R<()> {
        if nivel > MAXIMO_NIVEIS || v.len() > 1 << 20 {
            return Err(Falha::Corrompido);
        }
        for l in g.linhas {
            if let Some(q) = l.abaixo {
                let g = self.galho(blocos, q)?;
                self.todas(g, blocos, v, nivel + 1)?;
            }
            v.push(Linha { abaixo: None, ..l });
        }
        if let Some(q) = g.fim {
            let g = self.galho(blocos, q)?;
            self.todas(g, blocos, v, nivel + 1)?;
        }
        Ok(())
    }

    /// Refaz a árvore inteira de uma pasta. É o caminho dos casos difíceis: raiz cheia, bloco que
    /// ficaria vazio e nome que separa dois blocos.
    fn refazer(&mut self, f: &mut Ficha, linhas: Vec<Linha>, folga: usize) -> R<()> {
        let nome = do_indice();
        let velhos = self.dados(f, INDICE, &nome)?;
        let mapa = self.dados(f, OCUPADOS, &nome)?;
        let mut pequena = f.clone();
        pequena.tirar(INDICE, &nome)?;
        pequena.tirar(OCUPADOS, &nome)?;
        let raiz = Galho { linhas, fim: None };
        self.por_raiz(&mut pequena, &raiz)?;
        if pequena.b.len() + folga <= self.e.n.registro {
            for d in [velhos, mapa].iter_mut().flatten() {
                self.cortar(d, 0);
            }
            *f = pequena;
            return Ok(());
        }
        // De baixo para cima; cada bloco fica com três quartos, para os próximos nomes caberem.
        let passo = self.passo();
        let limite = (self.e.n.bloco - 24 - self.inicio_do_bloco()) * 3 / 4;
        let mut galhos: Vec<Galho> = Vec::new();
        let mut nivel = raiz;
        let mut d = velhos.unwrap_or(Dados::vazio());
        let mut m = mapa.unwrap_or(Dados { dentro: Some(Vec::new()), ..Dados::vazio() });
        loop {
            let mut acima = Galho { linhas: Vec::new(), fim: None };
            let mut agora = Galho { linhas: Vec::new(), fim: None };
            let total = nivel.linhas.len();
            for (i, l) in nivel.linhas.into_iter().enumerate() {
                if agora.tamanho() + l.tamanho() > limite && !agora.linhas.is_empty() && i + 1 < total {
                    agora.fim = l.abaixo;
                    acima.linhas.push(Linha { b: l.b, abaixo: Some(galhos.len() as u64 * passo) });
                    galhos.push(core::mem::replace(&mut agora, Galho { linhas: Vec::new(), fim: None }));
                } else {
                    agora.linhas.push(l);
                }
            }
            agora.fim = nivel.fim;
            acima.fim = Some(galhos.len() as u64 * passo);
            galhos.push(agora);
            nivel = acima;
            // Só entra na raiz se couber com folga para o resto da descrição crescer.
            let mut teste = f.clone();
            let falso = Dados { dentro: None, tamanho: 1, valido: 1, ..d.clone() };
            teste.guardar_dados(INDICE, &nome, &falso, self.e.n.grupo)?;
            self.por_raiz(&mut teste, &nivel)?;
            if teste.b.len() + folga.max(128) <= self.e.n.registro || nivel.linhas.is_empty() {
                break;
            }
        }
        let precisa = galhos.len() as u64 * self.e.n.bloco as u64;
        if self.reservado(&d) < precisa {
            let falta = precisa - self.reservado(&d);
            self.crescer(&mut d, falta.div_ceil(self.e.n.grupo))?;
        }
        d.tamanho = d.tamanho.max(precisa);
        d.valido = d.tamanho;
        for (i, g) in galhos.iter().enumerate() {
            if !self.cabe_no_bloco(g) {
                return Err(Falha::Corrompido);
            }
            self.guardar_galho(&d, i as u64 * passo, g)?;
        }
        self.aumentar_mapa(&mut m, d.valido / self.e.n.bloco as u64)?;
        let mut b = vec![0u8; m.valido as usize];
        (0..galhos.len()).for_each(|i| b[i / 8] |= 1 << (i % 8));
        self.dentro_de(&mut m, 0, &b)?;
        f.guardar_dados(INDICE, &nome, &d, self.e.n.grupo)?;
        f.guardar_dados(OCUPADOS, &nome, &m, self.e.n.grupo)?;
        self.por_raiz(f, &nivel)
    }

    /// Bloco livre para mais nomes.
    fn novo_bloco(&mut self, f: &mut Ficha, d: &mut Dados) -> R<u64> {
        let nome = do_indice();
        let mut m = self.dados(f, OCUPADOS, &nome)?.ok_or(Falha::Corrompido)?;
        let b = self.e.n.tudo(self.c, &mut m)?;
        let tam = self.e.n.bloco as u64;
        let ha = d.valido / tam;
        let i = (0..ha.min(b.len() as u64 * 8)).find(|i| b[(i / 8) as usize] & 1 << (i % 8) == 0).unwrap_or(ha);
        if i == ha {
            let falta = (d.valido + tam).saturating_sub(self.reservado(d));
            self.crescer(d, falta.div_ceil(self.e.n.grupo))?;
            d.valido += tam;
            d.tamanho = d.valido;
            self.aumentar_mapa(&mut m, ha + 1)?;
            f.guardar_dados(INDICE, &nome, d, self.e.n.grupo)?;
        }
        let mut b = [0];
        self.e.n.ler(self.c, &mut m, i / 8, &mut b)?;
        self.dentro_de(&mut m, i / 8, &[b[0] | 1 << (i % 8)])?;
        f.guardar_dados(OCUPADOS, &nome, &m, self.e.n.grupo)?;
        Ok(i * self.passo())
    }

    /// Anota a hora da mudança; com `conteudo`, também a do conteúdo.
    pub(super) fn mexida(&self, f: &mut Ficha, conteudo: bool) -> R<()> {
        let v = f.valor(PADRAO)?;
        if v.len() < 0x30 {
            return Err(Falha::Corrompido);
        }
        if conteudo {
            por(v, 8, &self.agora.to_le_bytes());
        }
        por(v, 16, &self.agora.to_le_bytes());
        Ok(())
    }

    fn por_nome(&mut self, pasta: u32, nova: Linha) -> R<()> {
        let mut f = self.ficha_inteira(pasta)?;
        let mut blocos = self.dados(&f, INDICE, &do_indice())?;
        let mut caminho = self.descer(&f, &mut blocos, &nova.nome()?, None)?;
        let (onde, mut g, i) = caminho.pop().ok_or(Falha::Corrompido)?;
        self.mexida(&mut f, true)?;
        g.linhas.insert(i, nova.clone());
        let mut tentativa = f.clone();
        let pronto = match onde {
            None => {
                self.por_raiz(&mut tentativa, &g)?;
                self.cabe(&tentativa)
            }
            Some(q) if self.cabe_no_bloco(&g) => {
                self.por_galho(&mut tentativa, &blocos, Some(q), &g)?;
                true
            }
            Some(q) => {
                // Divide em dois; o do meio sobe, se houver lugar para ele.
                let (acima, mut p, j) = caminho.pop().ok_or(Falha::Corrompido)?;
                let metade = g.tamanho() / 2;
                let mut soma = 0;
                let meio = g.linhas.iter().position(|l| {
                    soma += l.tamanho();
                    soma > metade
                });
                let meio = meio.unwrap_or(1).clamp(1, g.linhas.len() - 2);
                let direita = Galho { linhas: g.linhas.split_off(meio + 1), fim: g.fim };
                let sobe = g.linhas.pop().ok_or(Falha::Corrompido)?;
                g.fim = sobe.abaixo;
                p.linhas.insert(j, Linha { b: sobe.b, abaixo: Some(q) });
                // Reserva o pior caso do mapa e dos trechos antes de saber se cabe.
                let cabe = match acima {
                    Some(_) => self.cabe_no_bloco(&p) && f.b.len() + 32 <= self.e.n.registro,
                    None => {
                        self.por_raiz(&mut tentativa, &p)?;
                        tentativa.b.len() + 32 <= self.e.n.registro
                    }
                };
                if cabe {
                    let d = blocos.as_mut().ok_or(Falha::Corrompido)?;
                    let novo = self.novo_bloco(&mut tentativa, d)?;
                    match p.linhas.get_mut(j + 1) {
                        Some(l) => l.abaixo = Some(novo),
                        None => p.fim = Some(novo),
                    }
                    self.por_galho(&mut tentativa, &blocos, Some(q), &g)?;
                    self.por_galho(&mut tentativa, &blocos, Some(novo), &direita)?;
                    self.por_galho(&mut tentativa, &blocos, acima, &p)?;
                }
                cabe
            }
        };
        if pronto {
            return self.guardar_ficha(&tentativa);
        }
        let mut v = Vec::new();
        let raiz = self.raiz(&f)?;
        self.todas(raiz, &mut blocos, &mut v, 0)?;
        let nome = nova.nome()?;
        let mut i = v.len();
        for (j, l) in v.iter().enumerate() {
            if self.comparar(&l.nome()?, &nome).is_gt() {
                i = j;
                break;
            }
        }
        v.insert(i, nova);
        self.refazer(&mut f, v, 0)?;
        self.guardar_ficha(&f)
    }

    fn tirar_nome(&mut self, pasta: u32, registro: u64, nome: &[u16]) -> R<()> {
        let mut f = self.ficha_inteira(pasta)?;
        let mut blocos = self.dados(&f, INDICE, &do_indice())?;
        let mut caminho = self.descer(&f, &mut blocos, nome, Some(registro))?;
        let (onde, mut g, i) = caminho.pop().ok_or(Falha::Corrompido)?;
        self.mexida(&mut f, true)?;
        if g.fim.is_none() && (onde.is_none() || g.linhas.len() > 1) {
            g.linhas.remove(i);
            self.por_galho(&mut f, &blocos, onde, &g)?;
        } else {
            let mut v = Vec::new();
            let raiz = self.raiz(&f)?;
            self.todas(raiz, &mut blocos, &mut v, 0)?;
            let i = v.iter().position(|l| l.registro() == Ok(registro) && l.nome().is_ok_and(|n| n == nome));
            v.remove(i.ok_or(Falha::Corrompido)?);
            self.refazer(&mut f, v, 0)?;
        }
        self.guardar_ficha(&f)
    }

    /// Pasta e valor de cada nome de um arquivo.
    fn nomes(&self, f: &Ficha) -> R<Vec<(u32, Vec<u8>)>> {
        let mut v = Vec::new();
        for p in Registro(f.b.clone()).pedacos()?.iter().filter(|p| p.tipo == NOME) {
            let b = parte(p.b, n16(p.b, 0x14)?, n32(p.b, 0x10)? as usize)?.to_vec();
            v.push((numero_do_registro(n64(&b, 0)?)?, b));
        }
        Ok(v)
    }

    fn referencia(f: &Ficha) -> R<u64> {
        Ok(u64::from(f.numero) | (n16(&f.b, 0x10)? as u64) << 48)
    }

    /// O que as pastas repetem sobre o arquivo: datas, tamanhos e atributos.
    fn resumo(&mut self, f: &Ficha, chave: &mut [u8]) -> R<()> {
        let mut c = f.clone();
        let p = c.valor(PADRAO)?;
        por(chave, 8, parte(p, 0, 32)?);
        let pasta = n16(&f.b, 0x16)? & 2 != 0;
        por(chave, 0x38, &(n32(p, 0x20)? | if pasta { E_PASTA } else { 0 }).to_le_bytes());
        if !pasta {
            let d = self.dados(f, CONTEUDO, &[])?.ok_or(Falha::Corrompido)?;
            let ocupa = if d.sinais == 0 { self.reservado(&d) } else { self.ocupado(&d) };
            let ocupa = d.dentro.as_ref().map_or(ocupa, |v| arredondar(v.len()) as u64);
            por(chave, 0x28, &ocupa.to_le_bytes());
            por(chave, 0x30, &d.tamanho.to_le_bytes());
        }
        Ok(())
    }

    /// Repete, em cada pasta com um nome do arquivo, o que mudou nele. O registro já foi guardado.
    pub(super) fn espalhar(&mut self, f: &Ficha) -> R<()> {
        let registro = Self::referencia(f)?;
        for (pasta, valor) in self.nomes(f)? {
            let nome = nome_da_chave(&valor)?;
            let mut p = self.ficha_inteira(pasta)?;
            let mut blocos = self.dados(&p, INDICE, &do_indice())?;
            let (onde, mut g, i) =
                self.descer(&p, &mut blocos, &nome, Some(registro))?.pop().ok_or(Falha::Corrompido)?;
            self.resumo(f, &mut g.linhas[i].b[16..])?;
            self.por_galho(&mut p, &blocos, onde, &g)?;
            if onde.is_none() {
                self.guardar_ficha(&p)?;
            }
        }
        Ok(())
    }

    // --- criar, apagar e trocar nomes ---

    /// O nome não pode existir na pasta; quem chama já conferiu as letras.
    ///
    /// Sem `descritor`, a permissão é uma cópia da permissão da pasta.
    pub fn criar(&mut self, dentro: u32, nome: &[u16], atributos: u16, descritor: Option<&[u8]>) -> R<u32> {
        let pasta = atributos & PASTA != 0;
        self.mudar(|e| {
            let mut mae = e.ficha_inteira(dentro)?;
            let (numero, vez) = e.novo_registro()?;
            let mut f = Ficha { numero, b: em_branco(e.e.n.registro, numero, vez) };
            f.b.truncate(n32(&f.b, 0x18)? as usize);
            por(&mut f.b, 0x12, &1u16.to_le_bytes());
            f.b[0x16] = 1 | u8::from(pasta) << 1;
            let seguranca = if descritor.is_none() { da_tabela(mae.valor(PADRAO)?)?.unwrap_or(0) } else { 0 };
            let mut v = vec![0; if seguranca != 0 { 0x48 } else { 0x30 }];
            (0..4).for_each(|i| por(&mut v, i * 8, &e.agora.to_le_bytes()));
            // A compressão se herda; o que não dá para comprimir nasce comum.
            let comprime = n32(mae.valor(PADRAO)?, 0x20)? & 0x800 != 0 && e.e.n.grupo <= 4096;
            let especial = if comprime { 0x800 } else { 0 };
            por(&mut v, 0x20, &(u32::from(atributos & MUDAVEIS) | especial).to_le_bytes());
            if seguranca != 0 {
                por(&mut v, 0x34, &seguranca.to_le_bytes());
            }
            f.guardar_valor(PADRAO, &[], &v)?;
            let copia = match (descritor, seguranca) {
                (None, 0) => e.e.n.seguranca(e.c, dentro)?,
                (d, _) => d.map(<[u8]>::to_vec),
            };
            if let Some(d) = copia {
                e.por_seguranca(&mut f, &d)?;
            }
            if pasta {
                e.por_raiz(&mut f, &Galho { linhas: Vec::new(), fim: None })?;
            } else {
                let sinais = u16::from(comprime) * COMPRIMIDO;
                let d = Dados { dentro: Some(Vec::new()), sinais, ..Dados::vazio() };
                f.guardar_dados(CONTEUDO, &[], &d, e.e.n.grupo)?;
            }
            e.dar_nome(&mut f, &mae, nome)?;
            Ok(numero)
        })
    }

    /// Põe um nome no arquivo e na pasta.
    fn dar_nome(&mut self, f: &mut Ficha, mae: &Ficha, nome: &[u16]) -> R<()> {
        let mut chave = vec![0; 0x42];
        por(&mut chave, 0, &Self::referencia(mae)?.to_le_bytes());
        chave[0x40] = nome.len() as u8;
        chave.extend(bytes(nome));
        self.abrir_espaco(f, arredondar(24 + chave.len()))?;
        // O conteúdo pode ter saído do registro, e aí ocupa outro tanto.
        self.resumo(f, &mut chave)?;
        f.guardar_valor(NOME, &[], &chave)?;
        self.guardar_com_lista(f)?;
        self.por_nome(mae.numero, Linha::nova(Self::referencia(f)?, &chave))
    }

    /// Tira do arquivo e da pasta este nome e, se houver, o curto que faz par com ele.
    fn tirar_nomes(&mut self, f: &mut Ficha, pasta: u32, nome: &[u16]) -> R<()> {
        let registro = Self::referencia(f)?;
        let espaco = |b: &[u8]| b.get(0x41).copied().unwrap_or(0);
        let nomes = self.nomes(f)?;
        let mut este = None;
        for (p, b) in &nomes {
            if *p == pasta && nome_da_chave(b)? == nome {
                este = Some(b.clone());
            }
        }
        let este = este.ok_or(Falha::NaoExiste)?;
        let par = |b: &[u8]| [1, 2].contains(&espaco(&este)) && [1, 2].contains(&espaco(b)) && b[..8] == este[..8];
        let mut n = n16(&f.b, 0x12)? as u16;
        for (p, b) in nomes.iter().filter(|(_, b)| *b == este || par(b)) {
            self.tirar_nome(*p, registro, &nome_da_chave(b)?)?;
            for l in f.lugares()? {
                let a = &f.b[l.0..l.0 + l.1];
                if l.2 == NOME && parte(a, n16(a, 0x14)?, n32(a, 0x10)? as usize)? == &b[..] {
                    f.trocar(l.0, l.1, &[]);
                    break;
                }
            }
            n = n.checked_sub(1).ok_or(Falha::Corrompido)?;
        }
        por(&mut f.b, 0x12, &n.to_le_bytes());
        Ok(())
    }

    /// O que impede tirar o nome de um arquivo.
    fn conferir_solto(&mut self, f: &Ficha) -> R<()> {
        // Outros índices do volume apontam para estes.
        if f.tem(REDIRECAO)? || f.tem(IDENTIDADE)? {
            return Err(NAO_SEI);
        }
        // Se um nome mora em outro registro, não o acharíamos.
        if f.tem(LISTA)? {
            self.so_conteudo_fora(f)?;
        }
        Ok(())
    }

    /// Tira um nome. O conteúdo continua até `soltar`, para quem ainda tem o arquivo aberto.
    pub fn tirar(&mut self, numero: u32, pasta: u32, nome: &[u16]) -> R<()> {
        self.mudar(|e| {
            let mut f = e.ficha(numero)?;
            e.conferir_solto(&f)?;
            if n16(&f.b, 0x16)? & 2 != 0 {
                let raiz = e.raiz(&f)?;
                if !raiz.linhas.is_empty() || raiz.fim.is_some() {
                    return Err(Falha::NaoVazia);
                }
            }
            e.tirar_nomes(&mut f, pasta, nome)?;
            if n16(&f.b, 0x12)? == 0 {
                e.g().diario.orfaos.insert(numero);
            }
            e.guardar_ficha(&f)
        })
    }

    /// Solta um arquivo que já não tem nome. Se ainda tem algum, não faz nada.
    pub fn soltar(&mut self, numero: u32) -> R<()> {
        self.mudar(|e| {
            if n16(&e.ficha(numero)?.b, 0x12)? == 0 { e.soltar_tudo(numero) } else { Ok(()) }
        })
    }

    fn soltar_tudo(&mut self, numero: u32) -> R<()> {
        let f = self.ficha(numero)?;
        if f.tem(LISTA)? {
            for x in self.extras(&f)? {
                self.soltar_registro(x, true)?;
            }
        }
        self.g().diario.orfaos.remove(&numero);
        self.soltar_registro(numero, false)
    }

    /// Troca o nome, a pasta ou os dois. `sai` é o arquivo que tinha o nome novo, se havia, com o
    /// nome dele e se a memória ainda usa o conteúdo, que então fica até `soltar`.
    pub fn renomear(&mut self, numero: u32, de: (u32, &[u16]), para: (u32, &[u16]), sai: Option<(u32, &[u16], bool)>) -> R<()> {
        self.mudar(|e| {
            if let Some((outro, nome, em_uso)) = sai {
                let mut o = e.ficha(outro)?;
                e.conferir_solto(&o)?;
                e.tirar_nomes(&mut o, para.0, nome)?;
                e.guardar_ficha(&o)?;
                match n16(&o.b, 0x12)? {
                    0 if em_uso => _ = e.g().diario.orfaos.insert(outro),
                    0 => e.soltar_tudo(outro)?,
                    _ => {}
                }
            }
            let mut f = e.ficha(numero)?;
            if f.tem(LISTA)? {
                e.so_conteudo_fora(&f)?;
            }
            let antes = n16(&f.b, 0x12)? as u16;
            e.tirar_nomes(&mut f, de.0, de.1)?;
            // Um nome longo com par curto vira um nome só.
            let n = (n16(&f.b, 0x12)? as u16 + 1).min(antes);
            por(&mut f.b, 0x12, &n.to_le_bytes());
            e.mexida(&mut f, false)?;
            let mae = e.ficha_inteira(para.0)?;
            e.dar_nome(&mut f, &mae, para.1)
        })
    }

    pub fn mudar_atributos(&mut self, numero: u32, atributos: u16) -> R<()> {
        self.mudar(|e| {
            let mut f = e.ficha(numero)?;
            let v = f.valor(PADRAO)?;
            let novos = n32(v, 0x20)? & !u32::from(MUDAVEIS) | u32::from(atributos & MUDAVEIS);
            por(v, 0x20, &novos.to_le_bytes());
            e.mexida(&mut f, false)?;
            e.guardar_ficha(&f)?;
            e.espalhar(&f)
        })
    }

    /// Só anota a hora, como o Windows faz quando o tamanho pedido é o que o arquivo já tem.
    pub fn tocar(&mut self, numero: u32) -> R<()> {
        self.mudar(|e| {
            let mut f = e.ficha(numero)?;
            e.mexida(&mut f, true)?;
            e.guardar_ficha(&f)?;
            e.espalhar(&f)
        })
    }

    /// Troca as datas de criação, acesso e gravação que vierem. A da mudança do registro passa a ser a
    /// de agora, o que ainda não foi comparado com o Windows.
    pub fn datas(&mut self, numero: u32, novas: [Option<u64>; 3]) -> R<()> {
        self.mudar(|e| {
            let mut f = e.ficha(numero)?;
            e.mexida(&mut f, false)?;
            let v = f.valor(PADRAO)?;
            for (onde, t) in [0, 24, 8].into_iter().zip(novas) {
                t.into_iter().for_each(|t| por(v, onde, &t.to_le_bytes()));
            }
            e.guardar_ficha(&f)?;
            e.espalhar(&f)
        })
    }

    /// Passa a aceitar buracos (`ESPARSO`) ou a guardar como os comprimidos (`COMPRIMIDO`). O que
    /// gravamos em um arquivo comprimido fica sem compressão, o que o formato permite.
    pub fn especial(&mut self, numero: u32, qual: u16) -> R<()> {
        self.mudar(|e| {
            let mut f = e.ficha(numero)?;
            let mut atributos = if qual == COMPRIMIDO { 0x800 } else { 0x200 };
            let unidade = 16;
            if qual == COMPRIMIDO && unidade * e.e.n.grupo > 65536 {
                return Err(Falha::Parametro);
            }
            let v = f.valor(PADRAO)?;
            atributos |= n32(v, 0x20)?;
            por(v, 0x20, &atributos.to_le_bytes());
            e.mexida(&mut f, false)?;
            if n16(&f.b, 0x16)? & 2 != 0 {
                e.guardar_ficha(&f)?;
                return e.espalhar(&f);
            }
            let (_, mut d) = e.para_mudar(numero)?;
            if d.sinais & qual != 0 {
                return Ok(());
            }
            if d.dentro.is_none() && qual == COMPRIMIDO {
                // Uma parte incompleta seria lida como comprimida.
                let falta = (e.reservado(&d) / e.e.n.grupo).next_multiple_of(unidade) - e.reservado(&d) / e.e.n.grupo;
                if d.trechos.iter().any(|t| t.lugar.is_none()) {
                    return Err(NAO_SEI);
                }
                e.crescer(&mut d, falta)?;
                (d.unidade, d.potencia) = (unidade, 4);
            }
            d.sinais |= qual;
            e.guardar_conteudo(f, &d)
        })
    }

    // --- conteúdo ---

    /// O conteúdo e se ele mora em mais de um registro. Recusa o que não sabemos mudar.
    fn para_mudar(&mut self, numero: u32) -> R<(Ficha, Dados)> {
        let f = self.ficha(numero)?;
        let d = self.dados(&f, CONTEUDO, &[])?.ok_or(Falha::EPasta)?;
        if d.cifrado {
            return Err(Falha::AcessoNegado);
        }
        if f.tem(REDIRECAO)? || d.sinais & !(COMPRIMIDO | ESPARSO) != 0 {
            return Err(NAO_SEI);
        }
        Ok((f, d))
    }

    /// Conteúdo de arquivo. Pode chegar ao disco antes do que o descreve, nunca depois.
    fn por_conteudo(&mut self, d: &Dados, mut pos: u64, b: &[u8]) -> R<()> {
        for b in b.chunks(PARTE) {
            nos_trechos(self.c, &self.e.n, &d.trechos, pos, b, Classe::Dado)?;
            pos += b.len() as u64;
            if self.c.cheio() {
                self.escrever_conteudo()?;
            }
        }
        Ok(())
    }

    fn zerar(&mut self, d: &Dados, mut de: u64, ate: u64) -> R<()> {
        let zeros = vec![0; PARTE];
        while de < ate {
            let n = (ate - de).min(PARTE as u64);
            self.por_conteudo(d, de, &zeros[..n as usize])?;
            de += n;
        }
        Ok(())
    }

    /// Grava `b` em `pos` e, se passar do fim, aumenta o arquivo. O que já existia é trocado no
    /// próprio lugar: uma queda pode deixar parte nova e parte velha, como no Windows.
    pub fn gravar(&mut self, numero: u32, pos: u64, b: &[u8]) -> R<()> {
        let fim = pos.checked_add(b.len() as u64).filter(|f| *f <= MAIOR).ok_or(Falha::Parametro)?;
        self.mudar(|e| {
            let (f, d) = e.para_mudar(numero)?;
            e.mudar_conteudo(f, d, fim, Some((pos, b)), false)
        })
    }

    /// Corta ou aumenta. O que aumenta vale zero.
    pub fn redimensionar(&mut self, numero: u32, tamanho: u64) -> R<()> {
        if tamanho > MAIOR {
            return Err(Falha::Parametro);
        }
        self.mudar(|e| {
            let (f, d) = e.para_mudar(numero)?;
            e.mudar_conteudo(f, d, tamanho, None, true)
        })
    }

    fn mudar_conteudo(
        &mut self, mut f: Ficha, mut d: Dados, fim: u64, novo: Option<(u64, &[u8])>, exato: bool,
    ) -> R<()> {
        let tamanho = if exato { fim } else { fim.max(d.tamanho) };
        self.mexida(&mut f, true)?;
        let grupo = self.e.n.grupo;
        let mut velho = None;
        if let Some(v) = &d.dentro {
            if tamanho <= self.e.n.registro as u64 {
                let mut v = v.clone();
                v.resize(tamanho as usize, 0);
                if let Some((pos, b)) = novo {
                    por(&mut v, pos as usize, b);
                }
                let mut t = f.clone();
                let sinais = d.sinais;
                t.guardar_dados(CONTEUDO, &[], &Dados { dentro: Some(v), sinais, ..Dados::vazio() }, grupo)?;
                if self.cabe(&t) {
                    self.guardar_ficha(&t)?;
                    return self.espalhar(&t);
                }
            }
            velho = d.dentro.take();
            (d.tamanho, d.valido) = (0, 0);
        }
        if tamanho == 0 {
            self.cortar(&mut d, 0);
            d = Dados { dentro: Some(Vec::new()), sinais: d.sinais, ..Dados::vazio() };
            return self.guardar_conteudo(f, &d);
        }
        if d.sinais != 0 {
            self.mudar_por_partes(&mut d, tamanho, velho, novo)?;
            return self.guardar_conteudo(f, &d);
        }
        let havia = self.reservado(&d);
        if havia < tamanho {
            self.crescer(&mut d, tamanho.div_ceil(grupo) - havia / grupo)?;
        } else if exato {
            self.cortar(&mut d, tamanho.div_ceil(grupo));
        }
        d.tamanho = tamanho;
        d.valido = d.valido.min(tamanho);
        if let Some(v) = velho {
            let v = &v[..v.len().min(tamanho as usize)];
            self.por_conteudo(&d, 0, v)?;
            d.valido = v.len() as u64;
        }
        if let Some((pos, b)) = novo {
            let ate = pos + b.len() as u64;
            self.zerar(&d, d.valido, pos)?;
            self.por_conteudo(&d, pos, b)?;
            // O resto do último grupo não pode mostrar o que outro arquivo deixou ali.
            if ate > d.valido {
                self.zerar(&d, ate, ate.next_multiple_of(grupo).min(self.reservado(&d)))?;
            }
            d.valido = d.valido.max(ate);
        }
        self.guardar_conteudo(f, &d)
    }

    /// Conteúdo comprimido ou com buracos. Cada parte mudada vai inteira para grupos novos, sem
    /// compressão, ou vira um buraco se for toda zero.
    fn mudar_por_partes(&mut self, d: &mut Dados, tamanho: u64, velho: Option<Vec<u8>>, novo: Option<(u64, &[u8])>) -> R<()> {
        let grupo = self.e.n.grupo;
        let unidade = match d.unidade {
            // A compressão conta sempre de 16 em 16 grupos, de qualquer tamanho.
            0 if d.sinais & COMPRIMIDO != 0 => 16,
            0 => (65536 / grupo).max(1),
            n => n,
        };
        let passo = unidade * grupo;
        let grupos = tamanho.div_ceil(passo) * unidade;
        // Uma unidade cortada no meio continua inteira no disco; só o que passa dela sai.
        self.cortar(d, grupos);
        let ha = self.reservado(d) / grupo;
        if ha < grupos {
            d.trechos.push(Trecho { comeco: ha, quantos: grupos - ha, lugar: None });
        }
        // Volta a compressão guardada no atributo, se o conteúdo morava no registro.
        if d.sinais & COMPRIMIDO != 0 && d.unidade == 0 {
            (d.unidade, d.potencia) = (unidade, unidade.trailing_zeros() as u16);
        }
        let antes = d.valido.min(tamanho);
        // O que está depois do último byte bom pode ser lixo: vira buraco.
        let bons = antes.div_ceil(passo) * unidade;
        if bons < grupos {
            self.trocar_parte(d, bons, vec![Trecho { comeco: 0, quantos: grupos - bons, lugar: None }]);
        }
        let novos: Vec<(u64, &[u8])> = velho.as_ref().map(|v| (0, &v[..])).into_iter().chain(novo).collect();
        let mut mudam: BTreeSet<u64> =
            novos.iter().flat_map(|(p, b)| p / passo..(p + b.len() as u64).min(tamanho).div_ceil(passo)).collect();
        if !antes.is_multiple_of(passo) && tamanho > antes {
            mudam.insert(antes / passo);
        }
        let mut fonte = Dados { valido: antes, aberta: None, ..d.clone() };
        let mut lidos = Vec::new();
        for u in mudam {
            let mut b = vec![0; passo as usize];
            let bons = antes.saturating_sub(u * passo).min(passo) as usize;
            if bons > 0 {
                self.e.n.ler(self.c, &mut fonte, u * passo, &mut b[..bons])?;
            }
            for (p, x) in &novos {
                let (inicio, fim) = ((*p).max(u * passo), (p + x.len() as u64).min((u + 1) * passo).min(tamanho));
                if inicio < fim {
                    por(&mut b, (inicio - u * passo) as usize, &x[(inicio - p) as usize..(fim - p) as usize]);
                }
            }
            lidos.push((u, b));
        }
        for (u, b) in lidos {
            let mut parte = Dados::vazio();
            if b.iter().any(|x| *x != 0) {
                self.crescer(&mut parte, unidade)?;
                self.por_conteudo(&parte, 0, &b)?;
            } else {
                parte.trechos.push(Trecho { comeco: 0, quantos: unidade, lugar: None });
            }
            self.trocar_parte(d, u * unidade, parte.trechos);
        }
        d.tamanho = tamanho;
        // Tudo o que vem depois do último byte bom é buraco ou foi zerado.
        d.valido = tamanho;
        d.aberta = None;
        Ok(())
    }

    /// Troca os grupos a partir de `comeco` e solta os que estavam ali.
    fn trocar_parte(&mut self, d: &mut Dados, comeco: u64, novos: Vec<Trecho>) {
        let fim = comeco + novos.iter().map(|t| t.quantos).sum::<u64>();
        let mut v: Vec<Trecho> = Vec::new();
        let mut por = |t: Trecho| match v.last_mut() {
            _ if t.quantos == 0 => {}
            Some(u) if u.lugar.map(|l| l + u.quantos) == t.lugar => u.quantos += t.quantos,
            _ => v.push(t),
        };
        let pedaco = |t: &Trecho, de: u64, ate: u64| {
            let (de, ate) = (de.max(t.comeco), ate.min(t.comeco + t.quantos));
            Trecho { comeco: de, quantos: ate.saturating_sub(de), lugar: t.lugar.map(|l| l + (de - t.comeco)) }
        };
        for t in &d.trechos {
            por(pedaco(t, 0, comeco.max(t.comeco)));
        }
        novos.iter().for_each(|t| por(Trecho { comeco: comeco + t.comeco, ..*t }));
        for t in &d.trechos {
            if t.comeco + t.quantos > fim {
                por(pedaco(t, fim, u64::MAX));
            }
        }
        for t in &d.trechos {
            if t.comeco < fim && t.comeco + t.quantos > comeco {
                let p = pedaco(t, comeco, fim);
                if let Some(l) = p.lugar {
                    self.g().desta.push((l, p.quantos));
                }
            }
        }
        d.trechos = v;
    }

    /// Bytes de grupos de verdade, sem contar os buracos.
    fn ocupado(&self, d: &Dados) -> u64 {
        d.trechos.iter().filter(|t| t.lugar.is_some()).map(|t| t.quantos).sum::<u64>() * self.e.n.grupo
    }

    /// Guarda a descrição do conteúdo, em quantos registros precisar, e avisa as pastas.
    fn guardar_conteudo(&mut self, f: Ficha, d: &Dados) -> R<()> {
        let f = self.descrever(f, d, 0)?;
        self.espalhar(&f)
    }

    /// Deixa `folga` bytes livres no registro. Se faltar espaço, saem o conteúdo do arquivo ou os
    /// nomes da pasta e, por último, as permissões. Diz se mexeu; as pastas de cima
    /// ainda não sabem da mudança.
    pub(super) fn abrir_espaco(&mut self, f: &mut Ficha, folga: usize) -> R<bool> {
        let registro = self.e.n.registro;
        if f.b.len() + folga <= registro {
            return Ok(false);
        }
        if n16(&f.b, 0x16)? & 2 == 0 {
            self.tirar_conteudo(f, folga)?;
        } else if !f.tem(LISTA)? && !self.raiz(f)?.linhas.is_empty() {
            let mut blocos = self.dados(f, INDICE, &do_indice())?;
            let (raiz, mut v) = (self.raiz(f)?, Vec::new());
            self.todas(raiz, &mut blocos, &mut v, 0)?;
            self.refazer(f, v, folga)?;
        }
        if f.b.len() + folga > registro {
            if let Some(v) = self.dados(f, SEGURANCA, &[])?.and_then(|d| d.dentro).filter(|v| v.len() > 0x50) {
                self.seguranca_fora(f, &v)?;
            }
        }
        Ok(true)
    }

    /// Guarda o registro depois de pôr ou tirar atributos. A lista, se houver, precisa dizer os que
    /// estão nele.
    pub(super) fn guardar_com_lista(&mut self, f: &mut Ficha) -> R<()> {
        if f.tem(LISTA)? {
            let d = self.dados(f, CONTEUDO, &[])?.ok_or(NAO_SEI)?;
            *f = self.descrever(f.clone(), &d, 0)?;
            return Ok(());
        }
        self.guardar_ficha(f)
    }

    fn tirar_conteudo(&mut self, f: &mut Ficha, folga: usize) -> R<()> {
        let Some(mut d) = self.dados(f, CONTEUDO, &[])? else { return Ok(()) };
        if let Some(mut v) = d.dentro.take() {
            if v.is_empty() {
                return Ok(());
            }
            let tamanho = v.len() as u64;
            (d.tamanho, d.valido) = (0, 0);
            if d.sinais != 0 {
                self.mudar_por_partes(&mut d, tamanho, Some(v), None)?;
            } else {
                self.crescer(&mut d, tamanho.div_ceil(self.e.n.grupo))?;
                v.resize(self.reservado(&d) as usize, 0);
                self.por_conteudo(&d, 0, &v)?;
                (d.tamanho, d.valido) = (tamanho, tamanho);
            }
        }
        *f = self.descrever(f.clone(), &d, folga)?;
        Ok(())
    }

    fn descrever(&mut self, mut f: Ficha, d: &Dados, folga: usize) -> R<Ficha> {
        let limite = self.e.n.registro.saturating_sub(folga);
        let mut fora = if f.tem(LISTA)? { self.so_conteudo_fora(&f)? } else { Vec::new() };
        if !fora.is_empty() || f.tem(LISTA)? {
            // A lista é refeita; se ela tinha grupos, eles saem.
            if let Some(mut l) = self.lista_como_dados(&f)? {
                self.cortar(&mut l, 0);
            }
            f.tirar(LISTA, &[])?;
        }
        let mut inteira = f.clone();
        inteira.guardar_dados(CONTEUDO, &[], d, self.e.n.grupo)?;
        if inteira.b.len() <= limite {
            for x in fora {
                self.soltar_so_registro(x)?;
            }
            self.guardar_ficha(&inteira)?;
            return Ok(inteira);
        }
        if d.dentro.is_some() {
            return Err(NAO_SEI);
        }
        f.tirar(CONTEUDO, &[])?;
        // Cada pedaço ocupa um registro só para ele, com o que couber de trechos.
        let lugar = self.e.n.registro - 0x60 - 0x48 - 24;
        let mut pedacos: Vec<Vec<Trecho>> = Vec::new();
        let (mut bytes_do_pedaco, mut antes) = (0, 0);
        for t in &d.trechos {
            // No pior caso, um trecho ocupa 17 bytes.
            if bytes_do_pedaco + 17 > lugar || pedacos.is_empty() {
                pedacos.push(Vec::new());
                (bytes_do_pedaco, antes) = (1, 0);
            }
            pedacos.last_mut().expect("posto acima").push(*t);
            // Cada lugar é contado a partir do anterior. O fim da lista não conta de novo.
            bytes_do_pedaco += escrever_trechos(&[Trecho { lugar: t.lugar.map(|l| l.wrapping_sub(antes)), ..*t }]).len() - 1;
            antes = t.lugar.unwrap_or(antes);
        }
        while fora.len() > pedacos.len() {
            let x = fora.pop().expect("sobra");
            self.soltar_so_registro(x)?;
        }
        while fora.len() < pedacos.len() {
            fora.push(self.novo_registro()?.0);
        }
        let base = Self::referencia(&f)?;
        let mut linhas = Vec::new();
        for l in f.lugares()? {
            linhas.push((l.2, l.3, 0, base, n16(&f.b, l.0 + 14)? as u16));
        }
        for (x, t) in fora.iter().zip(pedacos) {
            let vez = self.vez_de(*x)?;
            let mut b = em_branco(self.e.n.registro, *x, vez);
            b[0x16] = 1;
            por(&mut b, 0x20, &base.to_le_bytes());
            b.truncate(n32(&b, 0x18)? as usize);
            let mut r = Ficha { numero: *x, b };
            let comeco = t[0].comeco;
            r.guardar_pedaco(CONTEUDO, &[], &Dados { trechos: t, aberta: None, ..d.clone() }, self.e.n.grupo, self.ocupado(d), self.reservado(d))?;
            self.guardar_ficha(&r)?;
            linhas.push((CONTEUDO, Vec::new(), comeco, Self::referencia(&r)?, 0));
        }
        linhas.sort_by(|a, b| (a.0, &a.1, a.2).cmp(&(b.0, &b.1, b.2)));
        let mut lista = Vec::new();
        for (tipo, nome, comeco, registro, id) in linhas {
            let p = lista.len();
            lista.resize(p + arredondar(0x1a + nome.len() * 2), 0);
            let n = (lista.len() - p) as u16;
            por(&mut lista, p, &tipo.to_le_bytes());
            por(&mut lista, p + 4, &n.to_le_bytes());
            (lista[p + 6], lista[p + 7]) = (nome.len() as u8, 0x1a);
            por(&mut lista, p + 8, &comeco.to_le_bytes());
            por(&mut lista, p + 0x10, &registro.to_le_bytes());
            por(&mut lista, p + 0x18, &id.to_le_bytes());
            por(&mut lista, p + 0x1a, &bytes(&nome));
        }
        let mut t = f.clone();
        t.guardar_valor(LISTA, &[], &lista)?;
        if t.b.len() > limite {
            let mut l = Dados { tamanho: lista.len() as u64, valido: lista.len() as u64, ..Dados::vazio() };
            self.crescer(&mut l, (lista.len() as u64).div_ceil(self.e.n.grupo))?;
            let mut b = lista;
            b.resize(self.reservado(&l) as usize, 0);
            nos_trechos(self.c, &self.e.n, &l.trechos, 0, &b, Classe::Pasta)?;
            t = f;
            t.guardar_dados(LISTA, &[], &l, self.e.n.grupo)?;
        }
        self.guardar_ficha(&t)?;
        Ok(t)
    }

    /// Quantas vezes o registro já foi usado, contando esta.
    fn vez_de(&mut self, numero: u32) -> R<u16> {
        let mut b = vec![0; self.e.n.registro];
        let pos = u64::from(numero) * b.len() as u64;
        self.e.n.ler_trechos_do_disco(self.c, &self.e.n.tabela.trechos, pos, &mut b)?;
        Ok(conferir(&mut b, b"FILE").and_then(|()| n16(&b, 0x10)).map_or(1, |v| (v as u16).max(1)))
    }

    fn lista_como_dados(&mut self, f: &Ficha) -> R<Option<Dados>> {
        let r = Registro(f.b.clone());
        let p = r.pedacos()?.into_iter().find(|p| p.tipo == LISTA);
        p.map(|p| self.e.n.abrir(&p)).transpose()
    }

    /// Registros que continuam este.
    fn extras(&mut self, f: &Ficha) -> R<BTreeSet<u32>> {
        let mut d = self.lista_como_dados(f)?.ok_or(Falha::Corrompido)?;
        let b = self.e.n.tudo(self.c, &mut d)?;
        let (mut v, mut p) = (BTreeSet::new(), 0);
        while p < b.len() {
            v.insert(numero_do_registro(n64(&b, p + 0x10)?)?);
            p += n16(&b, p + 4)?.max(0x1a);
        }
        v.remove(&f.numero);
        Ok(v)
    }

    /// Os registros que continuam este, se só guardam o conteúdo principal.
    pub(super) fn so_conteudo_fora(&mut self, f: &Ficha) -> R<Vec<u32>> {
        let v = self.extras(f)?;
        for x in &v {
            let r = self.e.n.ler_registro(self.c, *x, true)?;
            if r.pedacos()?.iter().any(|p| p.tipo != CONTEUDO || !p.nome.is_empty()) {
                return Err(NAO_SEI);
            }
        }
        Ok(v.into_iter().collect())
    }

    /// Solta um registro de continuação sem soltar os grupos que ele descrevia.
    fn soltar_so_registro(&mut self, numero: u32) -> R<()> {
        let mut b = self.e.n.ler_registro(self.c, numero, true)?.0;
        let vazio = em_branco(b.len(), numero, 1);
        let primeiro = n16(&vazio, 0x14)?;
        por(&mut b, primeiro, &vazio[primeiro..]);
        por(&mut b, 0x14, &vazio[0x14..0x16]);
        por(&mut b, 0x18, &vazio[0x18..0x1c]);
        proteger(&mut b)?;
        self.guardar_registro(numero, &b)?;
        self.soltar_registro(numero, true)
    }
}

fn nome_da_chave(b: &[u8]) -> R<Vec<u16>> {
    Entrada { numero: 0, chave: b, abaixo: None }.nome()
}

/// Um volume vazio de 4 MiB, com o que a leitura e a gravação usam e nada mais.
#[cfg(test)]
pub(super) fn formatar_para_teste(grupo: usize, registro: usize) -> Vec<u8> {
    const TOTAL: usize = 4 << 20;
    let mut disco = vec![0; TOTAL];
    let g = grupo as u64;
    let mut livre = 0;
    let mut lugar = |tamanho: usize| {
        let quantos = tamanho.div_ceil(grupo) as u64;
        let t = Trecho { comeco: 0, quantos, lugar: Some(livre) };
        livre += quantos;
        let n = tamanho as u64;
        Dados { trechos: vec![t], tamanho: n, valido: n, ..Dados::vazio() }
    };
    let grupos = TOTAL / grupo;
    let partida = lugar(8192);
    let tabela = lugar((32 * registro).next_multiple_of(grupo));
    let registros = tabela.tamanho as usize / registro;
    let copia = lugar(4 * registro);
    let diario = lugar(1 << 20);
    let mapa = lugar(grupos.div_ceil(8));
    let maiusculas = lugar(0x2_0000);
    let ocupados = lugar(8);
    let onde = |d: &Dados| (d.trechos[0].lugar.unwrap() * g) as usize;

    por(&mut disco, 3, b"NTFS    ");
    por(&mut disco, 11, &512u16.to_le_bytes());
    disco[13] = (grupo / 512) as u8;
    por(&mut disco, 40, &(TOTAL as u64 / 512).to_le_bytes());
    por(&mut disco, 48, &(onde(&tabela) as u64 / g).to_le_bytes());
    por(&mut disco, 56, &(onde(&copia) as u64 / g).to_le_bytes());
    let medida = |n: usize| if n >= grupo { (n / grupo) as u8 } else { (n.trailing_zeros() as u8).wrapping_neg() };
    (disco[64], disco[68]) = (medida(registro), medida(4096));
    por(&mut disco, 510, &[0x55, 0xaa]);

    let i = onde(&diario);
    disco[i..i + (1 << 20)].fill(0xff);
    for g in 0..livre {
        disco[onde(&mapa) + g as usize / 8] |= 1 << (g % 8);
    }
    for c in 0..=0xffffu16 {
        let mut m = char::from_u32(c.into()).into_iter().flat_map(char::to_uppercase);
        let m = m.next().filter(|x| m.next().is_none() && u32::from(*x) < 0x1_0000).map_or(c, |x| x as u16);
        por(&mut disco, onde(&maiusculas) + usize::from(c) * 2, &m.to_le_bytes());
    }
    por(&mut disco, onde(&ocupados), &[0xff, 0xff, 0xff]);
    for numero in 0..registros as u32 {
        let mut b = em_branco(registro, numero, 1);
        if numero < PRIMEIRO_COMUM {
            let usado = n32(&b, 0x18).unwrap() as usize;
            b.truncate(usado);
            let mut f = Ficha { numero, b };
            f.b[0x16] = 1;
            f.guardar_valor(PADRAO, &[], &[0; 0x30]).unwrap();
            let d = match numero {
                0 => Some(&tabela),
                COPIA => Some(&copia),
                DIARIO => Some(&diario),
                MAPA => Some(&mapa),
                7 => Some(&partida),
                MAIUSCULAS => Some(&maiusculas),
                _ => None,
            };
            if let Some(d) = d {
                f.guardar_dados(CONTEUDO, &[], d, g).unwrap();
            }
            match numero {
                0 => f.guardar_dados(OCUPADOS, &[], &ocupados, g).unwrap(),
                SOBRE_O_VOLUME => f.guardar_valor(VOLUME, &[], &[0, 0, 0, 0, 0, 0, 0, 0, 3, 1, 0, 0]).unwrap(),
                RAIZ => {
                    f.b[0x16] = 3;
                    let mut v = vec![0; 16];
                    v[0] = NOME as u8;
                    v[4] = 1;
                    por(&mut v, 8, &4096u32.to_le_bytes());
                    v.extend(Galho { linhas: Vec::new(), fim: None }.escrever(16, None, false));
                    f.guardar_valor(RAIZ_DO_INDICE, &do_indice(), &v).unwrap();
                }
                _ => {}
            }
            b = f.b;
            b.resize(registro, 0);
        }
        proteger(&mut b).unwrap();
        por(&mut disco, onde(&tabela) + numero as usize * registro, &b);
        if numero < 4 {
            por(&mut disco, onde(&copia) + numero as usize * registro, &b);
        }
    }
    disco
}
