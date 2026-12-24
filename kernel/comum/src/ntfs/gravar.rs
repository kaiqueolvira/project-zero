//! Gravação em volumes NTFS (spec D07).
//!
//! Só grava em volume desligado direito e com o diário do Windows em branco: o formato dele não é
//! público, e gravar sem o aplicar perderia mudanças. Cada operação passa pelo nosso `diario`.
//!
//! O que não sabemos mudar direito (comprimido, com buracos, cifrado, descrição dividida) é
//! recusado antes de qualquer gravação.

use super::diario::{Achado, Diario, Erro, Pendente};
use super::*;
use crate::cache::Classe;
use alloc::collections::BTreeMap;
use core::cmp::Ordering;

const NOME: u32 = 0x30;
const IDENTIDADE: u32 = 0x40;
const SEGURANCA: u32 = 0x50;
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
const NAO_SEI: Falha = Falha::SemAcesso;
/// Conteúdo gravado de cada vez.
const PARTE: usize = 1 << 16;

impl From<Erro> for Falha {
    fn from(e: Erro) -> Self {
        match e {
            Erro::Disco => Falha::Disco,
            Erro::NaoCabe => Falha::Cheio,
            Erro::Mudado => Falha::SoLeitura,
        }
    }
}

fn por(b: &mut [u8], i: usize, v: &[u8]) {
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
struct Ficha {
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
    fn tem(&self, tipo: u32) -> R<bool> {
        Ok(self.lugares()?.iter().any(|l| l.2 == tipo))
    }
    fn achar(&self, tipo: u32, nome: &[u16]) -> R<Option<&[u8]>> {
        Ok(self.lugares()?.into_iter().find(|l| l.2 == tipo && l.3 == nome).map(|l| &self.b[l.0..l.0 + l.1]))
    }
    /// O valor de um atributo pequeno, no próprio registro.
    fn valor(&mut self, tipo: u32) -> R<&mut [u8]> {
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
    fn guardar_valor(&mut self, tipo: u32, nome: &[u16], valor: &[u8]) -> R<()> {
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
    fn guardar_dados(&mut self, tipo: u32, nome: &[u16], d: &Dados, grupo: u64) -> R<()> {
        if let Some(v) = &d.dentro {
            return self.guardar_valor(tipo, nome, v);
        }
        let grupos = d.trechos.last().map_or(0, |t| t.comeco + t.quantos);
        let t = escrever_trechos(&d.trechos);
        let v = arredondar(0x40 + nome.len() * 2);
        let mut b = vec![0; arredondar(v + t.len())];
        let n = b.len() as u32;
        por(&mut b, 0, &tipo.to_le_bytes());
        por(&mut b, 4, &n.to_le_bytes());
        (b[8], b[9]) = (1, nome.len() as u8);
        por(&mut b, 10, &0x40u16.to_le_bytes());
        por(&mut b, 0x18, &(grupos.wrapping_sub(1)).to_le_bytes());
        por(&mut b, 0x20, &(v as u16).to_le_bytes());
        for (i, x) in [grupos * grupo, d.tamanho, d.valido].into_iter().enumerate() {
            por(&mut b, 0x28 + i * 8, &x.to_le_bytes());
        }
        por(&mut b, 0x40, &bytes(nome));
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

pub struct Escrita<D> {
    c: Cache<Pendente<D>>,
    n: Ntfs,
    mapa: Dados,
    copia: Dados,
    diario: Diario,
    /// Só voltam a servir quando a operação que os soltou acabar.
    soltos: Vec<(u64, u64)>,
    /// Onde continuar a procurar grupos livres.
    proximo: u64,
    /// O disco falhou no meio: nada mais é gravado até abrir de novo.
    parado: bool,
    /// Centenas de nanossegundos desde 1601, em hora universal.
    pub agora: u64,
    pub recuperado: bool,
}

impl<D: Disco> Escrita<D> {
    // --- abrir e fechar ---

    /// Confere se é seguro gravar, termina o que uma queda interrompeu e marca o volume como sujo.
    /// O erro 19 (só leitura) quer dizer que ele não mudou.
    pub fn abrir(disco: D, blocos: usize) -> Result<Self, (Falha, D)> {
        let mut c = Cache::novo(Pendente { disco, novos: None, direto: false }, blocos);
        match Self::preparar(&mut c) {
            Ok((n, mapa, copia, diario, recuperado)) => Ok(Escrita {
                c, n, mapa, copia, diario, soltos: Vec::new(), proximo: 0, parado: false, agora: 0, recuperado,
            }),
            Err(e) => Err((e, c.largar().disco)),
        }
    }

    fn preparar(c: &mut Cache<Pendente<D>>) -> R<(Ntfs, Dados, Dados, Diario, bool)> {
        let mut b = [0; 512];
        c.ler(0, &mut b)?;
        if &b[3..11] != b"NTFS    " || b[510..] != [0x55, 0xaa] {
            return Err(Falha::NaoReconhecido);
        }
        let mut n = Ntfs::montar(c, &b)?;
        if n.bloco < 4096 {
            return Err(NAO_SEI);
        }
        let d = n.conteudo(c, DIARIO)?;
        if d.unidade != 0 || d.valido != d.tamanho || d.tamanho < 1 << 20 {
            return Err(Falha::SoLeitura);
        }
        let mut setores = Vec::new();
        for s in 0..d.tamanho / 512 {
            setores.push(n.onde(&d.trechos, s * 512)?.0.ok_or(Falha::Corrompido)? / 512);
        }
        let nosso = setores.split_off(setores.len() / 2);
        let mut limpo = [0; 512];
        for s in setores {
            c.disco().ler(s, &mut limpo)?;
            if limpo.iter().any(|x| *x != 0xff) {
                return Err(Falha::SoLeitura);
            }
        }
        let mut diario = Diario::novo(nosso);
        let copia = n.conteudo(c, COPIA)?;
        for s in 0..copia.valido / 512 {
            diario.copia.push(n.onde(&copia.trechos, s * 512)?.0.ok_or(Falha::Corrompido)? / 512);
        }
        let achado = diario.ver(c.disco())?;
        let sujo = Self::sujeira(c, &n)?.1 & SUJO != 0;
        let mut recuperado = false;
        match (achado, sujo) {
            (Achado::Branco, false) => {}
            (Achado::Aberto, _) => recuperado = true,
            (Achado::Cheio, true) => {
                diario.refazer(c.disco())?;
                recuperado = true;
                c.esquecer();
                n = Ntfs::montar(c, &b)?;
            }
            _ => return Err(Falha::SoLeitura),
        }
        diario.abrir(c.disco())?;
        Self::marcar(c, &n, &copia, true)?;
        let mapa = n.conteudo(c, MAPA)?;
        if mapa.dentro.is_some() || mapa.unidade != 0 {
            return Err(NAO_SEI);
        }
        Ok((n, mapa, copia, diario, recuperado))
    }

    /// Onde fica o sinal de volume sujo e quanto vale.
    fn sujeira(c: &mut Cache<Pendente<D>>, n: &Ntfs) -> R<(u64, u8)> {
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

    /// Muda o sinal com um setor só, para nenhuma queda deixar o registro pela metade. Depois
    /// iguala a cópia, que a queda anterior pode ter deixado para trás.
    fn marcar(c: &mut Cache<Pendente<D>>, n: &Ntfs, copia: &Dados, sujo: bool) -> R<()> {
        let (onde, _) = Self::sujeira(c, n)?;
        c.gravar(onde, &[u8::from(sujo)], Classe::Pasta)?;
        c.escrever(Classe::Pasta)?;
        c.barreira()?;
        let mut b = vec![0; copia.valido as usize];
        n.ler_trechos_do_disco(c, &n.tabela.trechos, 0, &mut b)?;
        Self::nos_trechos(c, n, &copia.trechos, 0, &b, Classe::Pasta)?;
        c.escrever(Classe::Pasta)?;
        Ok(c.barreira()?)
    }

    /// Devolve o disco como um volume desligado direito, com o diário em branco.
    pub fn fechar(mut self) -> Result<D, (Falha, D)> {
        let r = (|| {
            if self.parado {
                return Err(Falha::Disco);
            }
            self.diario.limpar(self.c.disco())?;
            Self::marcar(&mut self.c, &self.n, &self.copia, false)?;
            Ok(self.diario.encerrar(self.c.disco())?)
        })();
        let d = self.c.largar().disco;
        match r {
            Ok(()) => Ok(d),
            Err(e) => Err((e, d)),
        }
    }

    pub fn livres(&self) -> u32 {
        self.n.livres
    }

    /// Faz `f` por inteiro ou deixa o volume como estava.
    fn mudar<T>(&mut self, f: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        if self.parado {
            return Err(Falha::Disco);
        }
        let (tabela, livres) = (self.n.tabela.clone(), self.n.livres);
        self.c.disco().novos = Some(BTreeMap::new());
        let r = f(self).and_then(|x| {
            for (l, n) in core::mem::take(&mut self.soltos) {
                self.marcar_grupos(l, n, false)?;
            }
            self.c.escrever(Classe::Pasta)?;
            Ok(x)
        });
        let novos = self.c.disco().novos.take().unwrap_or_default();
        self.c.disco().direto = false;
        let r = r.and_then(|x| match self.diario.efetivar(self.c.disco(), novos) {
            Ok(()) => Ok(x),
            Err(e) => {
                self.parado = e != Erro::NaoCabe;
                Err(e.into())
            }
        });
        if r.is_err() {
            self.soltos.clear();
            self.c.esquecer();
            (self.n.tabela, self.n.livres) = (tabela, livres);
        }
        r
    }

    // --- grupos ---

    fn nos_trechos(c: &mut Cache<Pendente<D>>, n: &Ntfs, t: &[Trecho], mut pos: u64, mut b: &[u8], k: Classe) -> R<()> {
        while !b.is_empty() {
            let (onde, m) = n.onde(t, pos)?;
            let (agora, resto) = b.split_at(m.min(b.len() as u64) as usize);
            c.gravar(onde.ok_or(NAO_SEI)?, agora, k)?;
            (pos, b) = (pos + agora.len() as u64, resto);
        }
        Ok(())
    }

    fn marcar_grupos(&mut self, lugar: u64, quantos: u64, uso: bool) -> R<()> {
        let mut g = lugar;
        while g < lugar + quantos {
            let mut b = vec![0; (((lugar + quantos).div_ceil(8) - g / 8) as usize).min(4096)];
            self.n.ler(&mut self.c, &mut self.mapa, g / 8, &mut b)?;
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
            Self::nos_trechos(&mut self.c, &self.n, &self.mapa.trechos, comeco, &b, Classe::Pasta)?;
        }
        let q = quantos as u32;
        self.n.livres = if uso { self.n.livres.checked_sub(q) } else { Some(self.n.livres + q) }.ok_or(Falha::Corrompido)?;
        Ok(())
    }

    /// Escolhe e marca grupos livres. Começa em `perto`, para o arquivo não se dividir.
    fn alocar(&mut self, quantos: u64, perto: Option<u64>) -> R<Vec<(u64, u64)>> {
        let total = u64::from(self.n.grupos);
        if quantos > self.n.livres.into() {
            return Err(Falha::Cheio);
        }
        let inicio = perto.unwrap_or(self.proximo) % total;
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
                            let n = (self.mapa.tamanho - q * 4096).min(4096) as usize;
                            self.n.ler(&mut self.c, &mut self.mapa, q * 4096, &mut b[..n])?;
                            carregado = q;
                        }
                        solto = b[(g / 8 % 4096) as usize] & 1 << (g % 8) == 0;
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
            return Err(Falha::Corrompido);
        }
        self.proximo = v.last().map_or(inicio, |l| l.0 + l.1);
        Ok(v)
    }

    /// Mais `quantos` grupos no fim de um atributo.
    fn crescer(&mut self, d: &mut Dados, quantos: u64) -> R<()> {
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
    fn cortar(&mut self, d: &mut Dados, ficam: u64) {
        while let Some(t) = d.trechos.last_mut().filter(|t| t.comeco + t.quantos > ficam) {
            let saem = t.quantos.min(t.comeco + t.quantos - ficam);
            t.quantos -= saem;
            self.soltos.extend(t.lugar.map(|l| (l + t.quantos, saem)));
            if t.quantos == 0 {
                d.trechos.pop();
            }
        }
    }

    fn reservado(&self, d: &Dados) -> u64 {
        d.trechos.last().map_or(0, |t| t.comeco + t.quantos) * self.n.grupo
    }

    // --- registros ---

    fn ficha(&mut self, numero: u32) -> R<Ficha> {
        let mut b = self.n.ler_registro(&mut self.c, numero, false)?.0;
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

    fn cabe(&self, f: &Ficha) -> bool {
        f.b.len() <= self.n.registro
    }

    fn guardar_ficha(&mut self, f: &Ficha) -> R<()> {
        if !self.cabe(f) {
            return Err(NAO_SEI);
        }
        let mut b = f.b.clone();
        b.resize(self.n.registro, 0);
        proteger(&mut b)?;
        self.guardar_registro(f.numero, &b)
    }

    fn guardar_registro(&mut self, numero: u32, b: &[u8]) -> R<()> {
        let pos = u64::from(numero) * b.len() as u64;
        Self::nos_trechos(&mut self.c, &self.n, &self.n.tabela.trechos, pos, b, Classe::Pasta)?;
        if pos + b.len() as u64 <= self.copia.valido {
            Self::nos_trechos(&mut self.c, &self.n, &self.copia.trechos, pos, b, Classe::Pasta)?;
        }
        Ok(())
    }

    fn dados(&mut self, f: &Ficha, tipo: u32, nome: &[u16]) -> R<Option<Dados>> {
        self.n.atributo(&mut self.c, f.numero, &Registro(f.b.clone()), tipo, nome)
    }

    /// Muda um pedaço de um atributo já do tamanho certo.
    fn dentro_de(&mut self, d: &mut Dados, pos: u64, b: &[u8]) -> R<()> {
        match &mut d.dentro {
            Some(v) => por(v, pos as usize, b),
            None => Self::nos_trechos(&mut self.c, &self.n, &d.trechos, pos, b, Classe::Pasta)?,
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
        let tam = self.n.registro as u64;
        let ha = self.n.tabela.valido / tam;
        let b = self.n.tudo(&mut self.c, &mut m)?;
        let bits = ha.min(m.valido * 8);
        let livre = (u64::from(PRIMEIRO_COMUM)..bits).find(|i| b[(i / 8) as usize] & 1 << (i % 8) == 0);
        let numero = match livre {
            Some(n) => n,
            None => {
                let mais = 16;
                let mut t = self.n.tabela.clone();
                let falta = (t.valido + mais * tam).saturating_sub(self.reservado(&t));
                self.crescer(&mut t, falta.div_ceil(self.n.grupo))?;
                t.valido += mais * tam;
                t.tamanho = t.tamanho.max(t.valido);
                self.n.tabela = t.clone();
                for n in ha..ha + mais {
                    let mut b = em_branco(self.n.registro, n as u32, 1);
                    proteger(&mut b)?;
                    self.guardar_registro(n as u32, &b)?;
                }
                self.aumentar_mapa(&mut m, ha + mais)?;
                f.guardar_dados(CONTEUDO, &[], &t, self.n.grupo)?;
                ha
            }
        };
        let numero = u32::try_from(numero).map_err(|_| Falha::Cheio)?;
        let mut b = [0];
        self.n.ler(&mut self.c, &mut m, u64::from(numero) / 8, &mut b)?;
        self.dentro_de(&mut m, u64::from(numero) / 8, &[b[0] | 1 << (numero % 8)])?;
        f.guardar_dados(OCUPADOS, &[], &m, self.n.grupo)?;
        self.guardar_ficha(&f)?;
        // O que estava ali diz a vez; se estiver em uso, o mapa mentiu.
        let mut b = vec![0; self.n.registro];
        self.n.ler_trechos_do_disco(&mut self.c, &self.n.tabela.trechos, u64::from(numero) * tam, &mut b)?;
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
        let mut b = self.n.ler_registro(&mut self.c, numero, extra)?.0;
        for p in Registro(b.clone()).pedacos()? {
            if p.b[8] != 0 {
                let t = self.n.trechos(&p)?;
                self.soltos.extend(t.iter().filter_map(|t| t.lugar.map(|l| (l, t.quantos))));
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
        self.n.ler(&mut self.c, &mut m, i, &mut x)?;
        if x[0] & bit == 0 {
            return Err(Falha::Corrompido);
        }
        self.dentro_de(&mut m, i, &[x[0] ^ bit])?;
        if m.dentro.is_some() {
            f.guardar_dados(OCUPADOS, &[], &m, self.n.grupo)?;
            self.guardar_ficha(&f)?;
        }
        Ok(())
    }

    // --- nomes ---

    fn comparar(&self, a: &[u16], b: &[u16]) -> Ordering {
        let grande = |c: &u16| self.n.maiusculas[usize::from(*c)];
        a.iter().map(grande).cmp(b.iter().map(grande))
    }

    fn raiz(&mut self, f: &Ficha) -> R<Galho> {
        let v = self.dados(f, RAIZ_DO_INDICE, &do_indice())?.and_then(|d| d.dentro).ok_or(Falha::NaoEPasta)?;
        if n32(&v, 0)? != NOME || n32(&v, 8)? as usize != self.n.bloco {
            return Err(Falha::Corrompido);
        }
        Galho::ler(&v[16..])
    }

    fn galho(&mut self, blocos: &mut Option<Dados>, qual: u64) -> R<Galho> {
        Galho::ler(&self.n.bloco_de_nomes(&mut self.c, blocos, qual)?[24..])
    }

    fn passo(&self) -> u64 {
        // Contado em grupos; se o bloco é menor que um grupo, em setores.
        self.n.bloco as u64 / if self.n.grupo <= self.n.bloco as u64 { self.n.grupo } else { 512 }
    }

    /// Onde começam as linhas de um bloco, a partir do cabeçalho delas.
    fn inicio_do_bloco(&self) -> usize {
        arredondar(0x28 + (self.n.bloco / 512 + 1) * 2) - 24
    }

    fn cabe_no_bloco(&self, g: &Galho) -> bool {
        24 + self.inicio_do_bloco() + g.tamanho() <= self.n.bloco
    }

    fn guardar_galho(&mut self, blocos: &Dados, qual: u64, g: &Galho) -> R<()> {
        let pos = qual / self.passo() * self.n.bloco as u64;
        let mut b = vec![0; self.n.bloco];
        // A proteção precisa mudar em relação ao que já estava ali.
        self.n.ler_trechos_do_disco(&mut self.c, &blocos.trechos, pos, &mut b)?;
        let vez = if b.starts_with(b"INDX") { n16(&b, n16(&b, 4)?.min(510)).unwrap_or(0) } else { 0 };
        b.fill(0);
        por(&mut b, 0, b"INDX");
        por(&mut b, 4, &0x28u16.to_le_bytes());
        por(&mut b, 6, &((self.n.bloco / 512 + 1) as u16).to_le_bytes());
        por(&mut b, 0x10, &qual.to_le_bytes());
        por(&mut b, 0x28, &(vez as u16).to_le_bytes());
        let linhas = g.escrever(self.inicio_do_bloco(), Some(self.n.bloco - 24), g.fim.is_some());
        // O cabeçalho das linhas tem 16 bytes; entre ele e elas fica a proteção.
        por(&mut b, 24, &linhas[..16]);
        por(&mut b, 24 + self.inicio_do_bloco(), &linhas[self.inicio_do_bloco()..]);
        proteger(&mut b)?;
        Self::nos_trechos(&mut self.c, &self.n, &blocos.trechos, pos, &b, Classe::Pasta)
    }

    fn por_raiz(&self, f: &mut Ficha, g: &Galho) -> R<()> {
        let nome = do_indice();
        let mut v = vec![0; 16];
        por(&mut v, 0, &NOME.to_le_bytes());
        // A ordem dos nomes é a de arquivos.
        por(&mut v, 4, &1u32.to_le_bytes());
        por(&mut v, 8, &(self.n.bloco as u32).to_le_bytes());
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
    fn refazer(&mut self, f: &mut Ficha, linhas: Vec<Linha>) -> R<()> {
        let nome = do_indice();
        let velhos = self.dados(f, INDICE, &nome)?;
        let mapa = self.dados(f, OCUPADOS, &nome)?;
        let mut pequena = f.clone();
        pequena.tirar(INDICE, &nome)?;
        pequena.tirar(OCUPADOS, &nome)?;
        let raiz = Galho { linhas, fim: None };
        self.por_raiz(&mut pequena, &raiz)?;
        if self.cabe(&pequena) {
            for d in [velhos, mapa].iter_mut().flatten() {
                self.cortar(d, 0);
            }
            *f = pequena;
            return Ok(());
        }
        // De baixo para cima; cada bloco fica com três quartos, para os próximos nomes caberem.
        let passo = self.passo();
        let limite = (self.n.bloco - 24 - self.inicio_do_bloco()) * 3 / 4;
        let mut galhos: Vec<Galho> = Vec::new();
        let mut nivel = raiz;
        let mut d = velhos.unwrap_or(Dados {
            dentro: None, trechos: Vec::new(), tamanho: 0, valido: 0, cifrado: false, unidade: 0, aberta: None,
        });
        let mut m = mapa.unwrap_or(Dados {
            dentro: Some(Vec::new()), trechos: Vec::new(), tamanho: 0, valido: 0, cifrado: false, unidade: 0,
            aberta: None,
        });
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
            teste.guardar_dados(INDICE, &nome, &falso, self.n.grupo)?;
            self.por_raiz(&mut teste, &nivel)?;
            if teste.b.len() + 128 <= self.n.registro || nivel.linhas.is_empty() {
                break;
            }
        }
        let precisa = galhos.len() as u64 * self.n.bloco as u64;
        if self.reservado(&d) < precisa {
            let falta = precisa - self.reservado(&d);
            self.crescer(&mut d, falta.div_ceil(self.n.grupo))?;
        }
        d.tamanho = d.tamanho.max(precisa);
        d.valido = d.tamanho;
        for (i, g) in galhos.iter().enumerate() {
            if !self.cabe_no_bloco(g) {
                return Err(Falha::Corrompido);
            }
            self.guardar_galho(&d, i as u64 * passo, g)?;
        }
        self.aumentar_mapa(&mut m, d.valido / self.n.bloco as u64)?;
        let mut b = vec![0u8; m.valido as usize];
        (0..galhos.len()).for_each(|i| b[i / 8] |= 1 << (i % 8));
        self.dentro_de(&mut m, 0, &b)?;
        f.guardar_dados(INDICE, &nome, &d, self.n.grupo)?;
        f.guardar_dados(OCUPADOS, &nome, &m, self.n.grupo)?;
        self.por_raiz(f, &nivel)
    }

    /// Bloco livre para mais nomes.
    fn novo_bloco(&mut self, f: &mut Ficha, d: &mut Dados) -> R<u64> {
        let nome = do_indice();
        let mut m = self.dados(f, OCUPADOS, &nome)?.ok_or(Falha::Corrompido)?;
        let b = self.n.tudo(&mut self.c, &mut m)?;
        let tam = self.n.bloco as u64;
        let ha = d.valido / tam;
        let i = (0..ha.min(b.len() as u64 * 8)).find(|i| b[(i / 8) as usize] & 1 << (i % 8) == 0).unwrap_or(ha);
        if i == ha {
            let falta = (d.valido + tam).saturating_sub(self.reservado(d));
            self.crescer(d, falta.div_ceil(self.n.grupo))?;
            d.valido += tam;
            d.tamanho = d.valido;
            self.aumentar_mapa(&mut m, ha + 1)?;
            f.guardar_dados(INDICE, &nome, d, self.n.grupo)?;
        }
        let mut b = [0];
        self.n.ler(&mut self.c, &mut m, i / 8, &mut b)?;
        self.dentro_de(&mut m, i / 8, &[b[0] | 1 << (i % 8)])?;
        f.guardar_dados(OCUPADOS, &nome, &m, self.n.grupo)?;
        Ok(i * self.passo())
    }

    fn mexida(&self, f: &mut Ficha) -> R<()> {
        let v = f.valor(PADRAO)?;
        if v.len() < 0x30 {
            return Err(Falha::Corrompido);
        }
        por(v, 8, &self.agora.to_le_bytes());
        por(v, 16, &self.agora.to_le_bytes());
        Ok(())
    }

    fn por_nome(&mut self, pasta: u32, nova: Linha) -> R<()> {
        let mut f = self.ficha_inteira(pasta)?;
        let mut blocos = self.dados(&f, INDICE, &do_indice())?;
        let mut caminho = self.descer(&f, &mut blocos, &nova.nome()?, None)?;
        let (onde, mut g, i) = caminho.pop().ok_or(Falha::Corrompido)?;
        self.mexida(&mut f)?;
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
                    Some(_) => self.cabe_no_bloco(&p) && f.b.len() + 32 <= self.n.registro,
                    None => {
                        self.por_raiz(&mut tentativa, &p)?;
                        tentativa.b.len() + 32 <= self.n.registro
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
        self.refazer(&mut f, v)?;
        self.guardar_ficha(&f)
    }

    fn tirar_nome(&mut self, pasta: u32, registro: u64, nome: &[u16]) -> R<()> {
        let mut f = self.ficha_inteira(pasta)?;
        let mut blocos = self.dados(&f, INDICE, &do_indice())?;
        let mut caminho = self.descer(&f, &mut blocos, nome, Some(registro))?;
        let (onde, mut g, i) = caminho.pop().ok_or(Falha::Corrompido)?;
        self.mexida(&mut f)?;
        if g.fim.is_none() && (onde.is_none() || g.linhas.len() > 1) {
            g.linhas.remove(i);
            self.por_galho(&mut f, &blocos, onde, &g)?;
        } else {
            let mut v = Vec::new();
            let raiz = self.raiz(&f)?;
            self.todas(raiz, &mut blocos, &mut v, 0)?;
            let i = v.iter().position(|l| l.registro() == Ok(registro) && l.nome().is_ok_and(|n| n == nome));
            v.remove(i.ok_or(Falha::Corrompido)?);
            self.refazer(&mut f, v)?;
        }
        self.guardar_ficha(&f)
    }

    /// Pasta, referência completa e valor de cada nome de um arquivo.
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

    /// Guarda o registro e repete, junto de cada nome, o tamanho e as datas.
    fn guardar_arquivo(&mut self, f: &mut Ficha) -> R<()> {
        self.mexida(f)?;
        self.guardar_ficha(f)?;
        let d = self.dados(f, CONTEUDO, &[])?.ok_or(Falha::Corrompido)?;
        let ocupa = d.dentro.as_ref().map_or(self.reservado(&d), |v| arredondar(v.len()) as u64);
        let registro = Self::referencia(f)?;
        for (pasta, valor) in self.nomes(f)? {
            let nome = Entrada { numero: 0, chave: &valor, abaixo: None }.nome()?;
            let mut p = self.ficha_inteira(pasta)?;
            let mut blocos = self.dados(&p, INDICE, &do_indice())?;
            let (onde, mut g, i) =
                self.descer(&p, &mut blocos, &nome, Some(registro))?.pop().ok_or(Falha::Corrompido)?;
            let b = &mut g.linhas[i].b;
            for (i, x) in [(8, self.agora), (16, self.agora), (0x20, ocupa), (0x28, d.tamanho)] {
                // Criação e acesso não mudam: as datas do meio são a do conteúdo e a da descrição.
                por(b, 16 + 8 + i, &x.to_le_bytes());
            }
            self.por_galho(&mut p, &blocos, onde, &g)?;
            if onde.is_none() {
                self.guardar_ficha(&p)?;
            }
        }
        Ok(())
    }

    // --- operações ---

    /// A pasta e o último nome de um caminho como `\pasta\nome`.
    fn separar(&mut self, caminho: &str) -> R<(u32, Vec<u16>)> {
        let mut pasta = RAIZ;
        let mut partes: Vec<Vec<u16>> =
            caminho.split('\\').filter(|p| !p.is_empty()).map(|p| p.encode_utf16().collect()).collect();
        let nome = partes.pop().ok_or(Falha::AcessoNegado)?;
        for p in partes {
            let i = self.n.achar(&mut self.c, pasta, &p)?.ok_or(Falha::CaminhoInexistente)?;
            if !i.pasta() || i.atributos & REDIRECIONADO != 0 {
                return Err(if i.pasta() { NAO_SEI } else { Falha::CaminhoInexistente });
            }
            pasta = i.primeiro;
        }
        Ok((pasta, nome))
    }

    pub fn procurar(&mut self, caminho: &str) -> R<Item> {
        let (pasta, nome) = self.separar(caminho)?;
        self.n.achar(&mut self.c, pasta, &nome)?.ok_or(Falha::NaoExiste)
    }

    pub fn ler(&mut self, caminho: &str) -> R<Vec<u8>> {
        let mut i = self.procurar(caminho)?;
        let mut d = self.n.abrir_item(&mut self.c, &mut i)?.ok_or(Falha::EPasta)?;
        self.n.tudo(&mut self.c, &mut d)
    }

    pub fn criar(&mut self, caminho: &str, pasta: bool) -> R<u32> {
        let (dentro, nome) = self.separar(caminho)?;
        let proibida = |c: &u16| *c < 32 || char::from_u32((*c).into()).is_some_and(|c| r#""*/:<>?\|"#.contains(c));
        let ponta = nome.last().is_some_and(|c| [b' '.into(), b'.'.into()].contains(c));
        if nome.len() > 255 || nome.iter().any(proibida) || ponta {
            return Err(Falha::NomeInvalido);
        }
        if self.n.achar(&mut self.c, dentro, &nome)?.is_some() {
            return Err(Falha::JaExiste);
        }
        self.mudar(|e| {
            let mut mae = e.ficha_inteira(dentro)?;
            let (numero, vez) = e.novo_registro()?;
            let mut f = Ficha { numero, b: em_branco(e.n.registro, numero, vez) };
            f.b.truncate(n32(&f.b, 0x18)? as usize);
            por(&mut f.b, 0x12, &1u16.to_le_bytes());
            f.b[0x16] = 1 | u8::from(pasta) << 1;
            let sinais = if pasta { 0 } else { u32::from(ARQUIVO) };
            // A permissão é a da pasta: ou o número dela, ou a cópia, conforme o volume guarde.
            let da_mae = mae.valor(PADRAO)?;
            let seguranca = if da_mae.len() >= 0x48 { n32(da_mae, 0x34)? } else { 0 };
            let mut v = vec![0; if seguranca != 0 { 0x48 } else { 0x30 }];
            (0..4).for_each(|i| por(&mut v, i * 8, &e.agora.to_le_bytes()));
            por(&mut v, 0x20, &sinais.to_le_bytes());
            if seguranca != 0 {
                por(&mut v, 0x34, &seguranca.to_le_bytes());
            }
            f.guardar_valor(PADRAO, &[], &v)?;
            let mut chave = vec![0; 0x42];
            por(&mut chave, 0, &Self::referencia(&mae)?.to_le_bytes());
            (1..5).for_each(|i| por(&mut chave, i * 8, &e.agora.to_le_bytes()));
            por(&mut chave, 0x38, &(sinais | if pasta { E_PASTA } else { 0 }).to_le_bytes());
            chave[0x40] = nome.len() as u8;
            chave.extend(bytes(&nome));
            f.guardar_valor(NOME, &[], &chave)?;
            if seguranca == 0 && mae.achar(SEGURANCA, &[])?.is_some_and(|a| a[8] == 0 && a.len() <= 256) {
                let s = mae.valor(SEGURANCA)?.to_vec();
                f.guardar_valor(SEGURANCA, &[], &s)?;
            }
            if pasta {
                e.por_raiz(&mut f, &Galho { linhas: Vec::new(), fim: None })?;
            } else {
                f.guardar_valor(CONTEUDO, &[], &[])?;
            }
            e.guardar_ficha(&f)?;
            e.por_nome(dentro, Linha::nova(Self::referencia(&f)?, &chave))?;
            Ok(numero)
        })
    }

    /// Só o que sabemos mudar: conteúdo comum, inteiro e sem redirecionamento.
    fn para_mudar(&mut self, caminho: &str) -> R<(u32, Dados)> {
        let mut i = self.procurar(caminho)?;
        let d = self.n.abrir_item(&mut self.c, &mut i)?.ok_or(Falha::EPasta)?;
        if i.atributos & SO_LEITURA != 0 {
            return Err(Falha::AcessoNegado);
        }
        // Comprimido, com buracos ou cifrado.
        let especial = i.atributos & (0x200 | 0x800 | 0x4000) != 0;
        if especial || d.unidade != 0 || d.cifrado || d.trechos.iter().any(|t| t.lugar.is_none()) {
            return Err(NAO_SEI);
        }
        Ok((i.primeiro, d))
    }

    /// Conteúdo de arquivo: vai direto ao disco, antes do que o descreve.
    fn conteudo_direto(&mut self, d: &Dados, mut pos: u64, b: &[u8]) -> R<()> {
        self.c.disco().direto = true;
        let r = b.chunks(PARTE).try_for_each(|b| {
            Self::nos_trechos(&mut self.c, &self.n, &d.trechos, pos, b, Classe::Dado)?;
            pos += b.len() as u64;
            Ok(self.c.escrever(Classe::Dado)?)
        });
        self.c.disco().direto = false;
        r
    }

    fn zerar(&mut self, d: &Dados, mut de: u64, ate: u64) -> R<()> {
        let zeros = vec![0; PARTE];
        while de < ate {
            let n = (ate - de).min(PARTE as u64);
            self.conteudo_direto(d, de, &zeros[..n as usize])?;
            de += n;
        }
        Ok(())
    }

    /// Grava `b` em `pos` e, se passar do fim, aumenta o arquivo. O que já existia é trocado no
    /// próprio lugar: uma queda pode deixar parte nova e parte velha, como no Windows.
    pub fn gravar(&mut self, caminho: &str, pos: u64, b: &[u8]) -> R<()> {
        let (numero, d) = self.para_mudar(caminho)?;
        let fim = pos.checked_add(b.len() as u64).filter(|f| *f <= 1 << 44).ok_or(Falha::Grande)?;
        if b.is_empty() {
            return Ok(());
        }
        self.mudar(|e| {
            let f = e.ficha(numero)?;
            if f.tem(LISTA)? {
                if d.dentro.is_some() || fim > d.valido {
                    return Err(NAO_SEI);
                }
                return e.conteudo_direto(&d, pos, b);
            }
            e.mudar_conteudo(f, d, fim, Some((pos, b)), false)
        })
    }

    /// Corta ou aumenta. O que aumenta vale zero.
    pub fn redimensionar(&mut self, caminho: &str, tamanho: u64) -> R<()> {
        let (numero, d) = self.para_mudar(caminho)?;
        if tamanho > 1 << 44 {
            return Err(Falha::Grande);
        }
        self.mudar(|e| {
            let f = e.ficha_inteira(numero)?;
            e.mudar_conteudo(f, d, tamanho, None, true)
        })
    }

    fn mudar_conteudo(
        &mut self, mut f: Ficha, mut d: Dados, fim: u64, novo: Option<(u64, &[u8])>, exato: bool,
    ) -> R<()> {
        let tamanho = if exato { fim } else { fim.max(d.tamanho) };
        let mut velho = None;
        if let Some(v) = &d.dentro {
            if tamanho <= self.n.registro as u64 {
                let mut v = v.clone();
                v.resize(tamanho as usize, 0);
                if let Some((pos, b)) = novo {
                    por(&mut v, pos as usize, b);
                }
                let mut t = f.clone();
                t.guardar_valor(CONTEUDO, &[], &v)?;
                if self.cabe(&t) {
                    return self.guardar_arquivo(&mut t);
                }
            }
            velho = d.dentro.take();
            (d.tamanho, d.valido) = (0, 0);
        }
        if tamanho == 0 {
            self.cortar(&mut d, 0);
            f.guardar_valor(CONTEUDO, &[], &[])?;
            return self.guardar_arquivo(&mut f);
        }
        let havia = self.reservado(&d);
        let grupos = tamanho.div_ceil(self.n.grupo);
        if havia < tamanho {
            self.crescer(&mut d, grupos - havia / self.n.grupo)?;
        } else if exato {
            self.cortar(&mut d, grupos);
        }
        d.tamanho = tamanho;
        d.valido = d.valido.min(tamanho);
        if let Some(v) = velho {
            let v = &v[..v.len().min(tamanho as usize)];
            self.conteudo_direto(&d, 0, v)?;
            d.valido = v.len() as u64;
        }
        if let Some((pos, b)) = novo {
            let ate = pos + b.len() as u64;
            self.zerar(&d, d.valido, pos)?;
            self.conteudo_direto(&d, pos, b)?;
            // O resto do último grupo não pode mostrar o que outro arquivo deixou ali.
            if ate > d.valido {
                self.zerar(&d, ate, ate.next_multiple_of(self.n.grupo).min(self.reservado(&d)))?;
            }
            d.valido = d.valido.max(ate);
        }
        f.guardar_dados(CONTEUDO, &[], &d, self.n.grupo)?;
        self.guardar_arquivo(&mut f)
    }

    /// Apaga um arquivo ou uma pasta vazia. Se o arquivo tem outros nomes, só este some.
    pub fn apagar(&mut self, caminho: &str) -> R<()> {
        let (pasta, nome) = self.separar(caminho)?;
        let i = self.n.achar(&mut self.c, pasta, &nome)?.ok_or(Falha::NaoExiste)?;
        if i.atributos & SO_LEITURA != 0 && !i.pasta() {
            return Err(Falha::AcessoNegado);
        }
        self.mudar(|e| {
            let mut f = e.ficha(i.primeiro)?;
            // Outros índices do volume apontam para estes.
            if f.tem(REDIRECAO)? || f.tem(IDENTIDADE)? {
                return Err(NAO_SEI);
            }
            let dividida = e.n.lista(&mut e.c, &Registro(f.b.clone()), NOME, &[])?;
            if dividida.is_some_and(|v| v.iter().any(|x| x.0 != i.primeiro)) {
                return Err(NAO_SEI);
            }
            if i.pasta() {
                let raiz = e.raiz(&f)?;
                if !raiz.linhas.is_empty() || raiz.fim.is_some() {
                    return Err(Falha::NaoVazia);
                }
            }
            let nomes = e.nomes(&f)?;
            let nome_de = |b: &[u8]| Entrada { numero: 0, chave: b, abaixo: None }.nome();
            let espaco = |b: &[u8]| b.get(0x41).copied().unwrap_or(0);
            let mut este = None;
            for (p, b) in &nomes {
                if *p == pasta && e.comparar(&nome_de(b)?, &nome).is_eq() {
                    este = Some(b.clone());
                }
            }
            let este = este.ok_or(Falha::Corrompido)?;
            // O nome longo e o curto são um par: somem juntos.
            let par = |b: &[u8]| [1, 2].contains(&espaco(&este)) && [1, 2].contains(&espaco(b)) && b[..8] == este[..8];
            let (saem, ficam): (Vec<_>, Vec<_>) = nomes.into_iter().partition(|(_, b)| *b == este || par(b));
            let registro = Self::referencia(&f)?;
            for (p, b) in &saem {
                e.tirar_nome(*p, registro, &nome_de(b)?)?;
            }
            if !ficam.is_empty() {
                for (_, b) in &saem {
                    let l = f.lugares()?.into_iter().find(|l| l.2 == NOME && f.b[l.0..l.0 + l.1].windows(b.len()).any(|w| w == b));
                    let l = l.ok_or(Falha::Corrompido)?;
                    f.trocar(l.0, l.1, &[]);
                }
                let n = (n16(&f.b, 0x12)? as u16).checked_sub(saem.len() as u16).ok_or(Falha::Corrompido)?;
                por(&mut f.b, 0x12, &n.to_le_bytes());
                return e.guardar_ficha(&f);
            }
            if f.tem(LISTA)? {
                for x in e.extras(&f)? {
                    e.soltar_registro(x, true)?;
                }
            }
            e.soltar_registro(f.numero, false)
        })
    }

    /// Registros que continuam este.
    fn extras(&mut self, f: &Ficha) -> R<BTreeSet<u32>> {
        let r = Registro(f.b.clone());
        let p = r.pedacos()?.into_iter().find(|p| p.tipo == LISTA).ok_or(Falha::Corrompido)?;
        let mut d = self.n.abrir(&p)?;
        let b = self.n.tudo(&mut self.c, &mut d)?;
        let (mut v, mut p) = (BTreeSet::new(), 0);
        while p < b.len() {
            v.insert(numero_do_registro(n64(&b, p + 0x10)?)?);
            p += n16(&b, p + 4)?.max(0x1a);
        }
        v.remove(&f.numero);
        Ok(v)
    }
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
        Dados { dentro: None, trechos: vec![t], tamanho: n, valido: n, cifrado: false, unidade: 0, aberta: None }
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
