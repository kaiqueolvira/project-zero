//! Cache de disco com escrita adiada e em ordem (spec K07).
//!
//! O que muda fica na memória e vai ao disco depois, em grupos. Entre um grupo e o seguinte há uma
//! barreira: o disco só recebe o segundo com o primeiro já guardado. É o que mantém o volume
//! inteiro se a energia faltar no meio.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

pub const SETOR: usize = 512;
const POR_BLOCO: usize = 8;
const BLOCO: usize = SETOR * POR_BLOCO;
/// Maior pedido ao disco, em setores.
const MAXIMO_PEDIDO: usize = 128;
/// Por maior que seja o cache, só isto em blocos pode esperar para ir ao disco.
const MAXIMO_SUJOS: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FalhaDeDisco;

pub trait Disco {
    /// O começo é em setores; o tamanho, múltiplo de um setor.
    fn ler(&mut self, setor: u64, b: &mut [u8]) -> Result<(), FalhaDeDisco>;
    fn gravar(&mut self, setor: u64, b: &[u8]) -> Result<(), FalhaDeDisco>;
    /// Lê vários trechos: setor e bytes de cada um, seguidos em `b`. Em qualquer ordem, ou ao mesmo
    /// tempo, se o disco souber.
    fn ler_varios(&mut self, trechos: &[(u64, usize)], mut b: &mut [u8]) -> Result<(), FalhaDeDisco> {
        for (setor, n) in trechos {
            let (este, resto) = b.split_at_mut(*n);
            self.ler(*setor, este)?;
            b = resto;
        }
        Ok(())
    }
    /// O mesmo para gravar.
    fn gravar_varios(&mut self, trechos: &[(u64, usize)], mut b: &[u8]) -> Result<(), FalhaDeDisco> {
        for (setor, n) in trechos {
            let (este, resto) = b.split_at(*n);
            self.gravar(*setor, este)?;
            b = resto;
        }
        Ok(())
    }
    /// Só volta quando tudo o que já foi gravado sobrevive à falta de energia.
    fn barreira(&mut self) -> Result<(), FalhaDeDisco>;
    fn setores(&self) -> u64;
}

/// Ordem em que as mudanças vão ao disco.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Classe {
    /// Conteúdo. Nada que já esteja no disco leva a ele antes dos outros grupos.
    Dado,
    /// Quais partes do disco estão em uso.
    Mapa,
    /// Nomes e tamanhos.
    Pasta,
}

struct Bloco {
    dados: Box<[u8]>,
    /// Setores com conteúdo certo, um bit para cada.
    validos: u8,
    sujos: [Option<Classe>; POR_BLOCO],
    uso: u64,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Contas {
    /// Pedidos de leitura e de escrita feitos ao disco.
    pub leituras: u64,
    pub escritas: u64,
}

pub struct Cache<D> {
    disco: D,
    blocos: BTreeMap<u64, Bloco>,
    maximo: usize,
    vez: u64,
    sujos: usize,
    /// Um pedido inteiro, em memória seguida.
    troca: Vec<u8>,
    pub contas: Contas,
}

type Resultado<T> = Result<T, FalhaDeDisco>;

/// Junta setores em trechos seguidos: o começo e os bytes de cada um.
fn juntar(setores: &[u64]) -> Vec<(u64, usize)> {
    let mut v: Vec<(u64, usize)> = Vec::new();
    for s in setores {
        match v.last_mut() {
            Some((c, n)) if *c + (*n / SETOR) as u64 == *s => *n += SETOR,
            _ => v.push((*s, SETOR)),
        }
    }
    v
}

impl<D: Disco> Cache<D> {
    /// Guarda até cerca de `maximo` blocos de 4 KiB.
    pub fn novo(disco: D, maximo: usize) -> Self {
        Cache {
            disco, blocos: BTreeMap::new(), maximo: maximo.max(64), vez: 0, sujos: 0,
            troca: vec![0; MAXIMO_PEDIDO * SETOR], contas: Contas::default(),
        }
    }

    pub fn setores(&self) -> u64 {
        self.disco.setores()
    }

    pub fn disco(&mut self) -> &mut D {
        &mut self.disco
    }

    pub fn largar(self) -> D {
        self.disco
    }

    /// Blocos de 4 KiB guardados agora.
    pub fn blocos(&self) -> usize {
        self.blocos.len()
    }

    /// Setores à espera de ir ao disco.
    pub fn sujos(&self) -> usize {
        self.sujos
    }

    /// Passa a guardar até cerca de tantos blocos e solta já os que passam disso.
    pub fn mudar_maximo(&mut self, maximo: usize) {
        self.maximo = maximo.max(64);
        self.folga();
    }

    /// Metade do lugar já é de mudanças que esperam: é hora de gravar.
    pub fn cheio(&self) -> bool {
        self.sujos > (self.maximo / 2).min(MAXIMO_SUJOS) * POR_BLOCO
    }

    fn bloco(&mut self, n: u64) -> &mut Bloco {
        self.vez += 1;
        let vez = self.vez;
        let b = self.blocos.entry(n).or_insert_with(|| Bloco {
            dados: vec![0; BLOCO].into(), validos: 0, sujos: [None; POR_BLOCO], uso: 0,
        });
        b.uso = vez;
        b
    }

    fn valido(&self, setor: u64) -> bool {
        self.blocos.get(&(setor / POR_BLOCO as u64)).is_some_and(|b| b.validos & 1 << (setor % 8) != 0)
    }

    /// Traz do disco o que ainda não está aqui, no menor número de pedidos.
    pub fn trazer(&mut self, setor: u64, n: u64) -> Resultado<()> {
        self.folga();
        let fim = setor.checked_add(n).filter(|f| *f <= self.setores()).ok_or(FalhaDeDisco)?;
        let faltam: Vec<u64> = (setor..fim).filter(|s| !self.valido(*s)).collect();
        for parte in faltam.chunks(MAXIMO_PEDIDO) {
            let trechos = juntar(parte);
            let mut troca = core::mem::take(&mut self.troca);
            let r = self.disco.ler_varios(&trechos, &mut troca[..parte.len() * SETOR]);
            self.contas.leituras += trechos.len() as u64;
            if r.is_ok() {
                for (x, dados) in parte.iter().zip(troca.chunks(SETOR)) {
                    let (b, j) = (self.bloco(x / POR_BLOCO as u64), (x % 8) as usize);
                    b.dados[j * SETOR..][..SETOR].copy_from_slice(dados);
                    b.validos |= 1 << j;
                }
            }
            self.troca = troca;
            r?;
        }
        Ok(())
    }

    /// Esquece os blocos menos usados, se passou do máximo. Nunca os que esperam ir ao disco.
    fn folga(&mut self) {
        if self.blocos.len() <= self.maximo {
            return;
        }
        let livre = |b: &Bloco| b.sujos.iter().all(Option::is_none);
        let mut v: Vec<(u64, u64)> = self.blocos.iter().filter(|b| livre(b.1)).map(|(n, b)| (b.uso, *n)).collect();
        v.sort_unstable();
        let demais = self.blocos.len() - self.maximo * 3 / 4;
        for (_, n) in v.into_iter().take(demais) {
            self.blocos.remove(&n);
        }
    }

    /// `pos` é em bytes, a partir do começo do disco.
    pub fn ler(&mut self, pos: u64, b: &mut [u8]) -> Resultado<()> {
        if b.is_empty() {
            return Ok(());
        }
        let s = SETOR as u64;
        // Em partes, para o que foi trazido não ser esquecido antes de ser copiado.
        let parte = MAXIMO_PEDIDO * SETOR;
        for (i, b) in b.chunks_mut(parte).enumerate() {
            let pos = pos + (i * parte) as u64;
            let fim = pos + b.len() as u64;
            self.trazer(pos / s, fim.div_ceil(s) - pos / s)?;
            let mut feito = 0;
            while feito < b.len() {
                let p = pos + feito as u64;
                let dentro = (p % BLOCO as u64) as usize;
                let n = (BLOCO - dentro).min(b.len() - feito);
                b[feito..feito + n].copy_from_slice(&self.bloco(p / BLOCO as u64).dados[dentro..dentro + n]);
                feito += n;
            }
        }
        Ok(())
    }

    /// Muda na memória; o disco só recebe em `escrever`.
    pub fn gravar(&mut self, pos: u64, b: &[u8], classe: Classe) -> Resultado<()> {
        if b.is_empty() {
            return Ok(());
        }
        let s = SETOR as u64;
        let fim = pos + b.len() as u64;
        if fim > self.setores() * s {
            return Err(FalhaDeDisco);
        }
        self.folga();
        // Só os setores das pontas podem ter uma parte que fica como estava.
        for (p, inteiro) in [(pos, pos.is_multiple_of(s)), (fim - 1, fim.is_multiple_of(s))] {
            if !inteiro {
                self.trazer(p / s, 1)?;
            }
        }
        let mut feito = 0;
        while feito < b.len() {
            let p = pos + feito as u64;
            let dentro = (p % BLOCO as u64) as usize;
            let n = (BLOCO - dentro).min(b.len() - feito);
            let bloco = self.bloco(p / BLOCO as u64);
            bloco.dados[dentro..dentro + n].copy_from_slice(&b[feito..feito + n]);
            let mut novos = 0;
            for j in dentro / SETOR..=(dentro + n - 1) / SETOR {
                bloco.validos |= 1 << j;
                novos += usize::from(bloco.sujos[j].is_none());
                // O que ainda ia no primeiro grupo continua nele: ninguém no disco leva até lá.
                bloco.sujos[j] = Some(bloco.sujos[j].map_or(classe, |c| c.min(classe)));
            }
            self.sujos += novos;
            feito += n;
        }
        Ok(())
    }

    /// Manda ao disco as mudanças de um grupo. Se o disco falhar, o que faltou continua à espera.
    pub fn escrever(&mut self, classe: Classe) -> Resultado<()> {
        let mut lista = Vec::new();
        for (n, b) in &self.blocos {
            for (j, c) in b.sujos.iter().enumerate() {
                if *c == Some(classe) {
                    lista.push(n * POR_BLOCO as u64 + j as u64);
                }
            }
        }
        for parte in lista.chunks(MAXIMO_PEDIDO) {
            let trechos = juntar(parte);
            for (s, dados) in parte.iter().zip(self.troca.chunks_mut(SETOR)) {
                let b = &self.blocos[&(s / POR_BLOCO as u64)];
                dados.copy_from_slice(&b.dados[(s % 8) as usize * SETOR..][..SETOR]);
            }
            let r = self.disco.gravar_varios(&trechos, &self.troca[..parte.len() * SETOR]);
            self.contas.escritas += trechos.len() as u64;
            // Se um deles falhou, todos continuam à espera: gravar de novo não estraga nada.
            r?;
            for s in parte {
                let b = self.blocos.get_mut(&(s / POR_BLOCO as u64)).expect("está na lista");
                b.sujos[(s % 8) as usize] = None;
            }
            self.sujos -= parte.len();
        }
        Ok(())
    }

    pub fn barreira(&mut self) -> Resultado<()> {
        self.disco.barreira()
    }

    /// Desiste do que ainda não foi ao disco e volta a ler tudo dele.
    pub fn esquecer(&mut self) {
        self.blocos.clear();
        self.sujos = 0;
    }
}
