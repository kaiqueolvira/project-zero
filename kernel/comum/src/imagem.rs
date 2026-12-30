//! Seções de programa: o que um arquivo PE vira quando é posto na memória (spec K03, R17 a R20).
//!
//! O formato é o da especificação pública da Microsoft. O que é aceito ou recusado, e o que cada
//! página mostra, foi medido no Windows.

use crate::regioes::{COPIA, ESCRITA, EXECUCAO, EXECUCAO_COPIA, EXECUCAO_ESCRITA, EXECUCAO_LEITURA, GUARDA, LEITURA, NADA};
use crate::PAGINA;
use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

const SETOR: u64 = 0x200;
const CABECALHOS: usize = 24 + 112 + 16 * 8;
const RELOCACOES: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Defeito<E> {
    /// Não é um programa que se possa mapear.
    Ruim,
    /// As relocações apontam para fora do que a imagem tem.
    Fora,
    Leitura(E),
}

/// Pedaço da imagem com uma proteção só.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trecho {
    pub de: u64,
    pub ate: u64,
    pub protecao: u32,
    /// Onde o conteúdo começa no arquivo e quantos bytes ele tem; o resto é zero.
    pub arquivo: u64,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imagem {
    /// Em páginas inteiras.
    pub tamanho: u64,
    pub base: u64,
    /// Pede para ficar em um lugar sorteado.
    pub movel: bool,
    pub biblioteca: bool,
    /// Só pode executar se a assinatura for conferida, o que não existe aqui.
    pub assinada: bool,
    pub trechos: Vec<Trecho>,
    /// Posição na imagem do campo que diz a base, e se ele tem 8 bytes.
    pub campo_da_base: (u64, bool),
    cabecalho: u64,
    relocacoes: (u64, u64),
    /// Onde está, na tabela, a posição no arquivo de cada seção sem dados, que vira zero na memória.
    apagados: Vec<u64>,
    fim_exato: u64,
    precisa_mudar: bool,
}

/// Lugar que muda junto com a base, e se são 8 bytes.
pub type Acerto = (u64, bool);

fn n16(b: &[u8], p: usize) -> u16 {
    u16::from_le_bytes([b[p], b[p + 1]])
}
fn n32(b: &[u8], p: usize) -> u32 {
    u32::from_le_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]])
}

/// Proteção de uma seção pelo que ela declara. Quem não é compartilhado copia ao gravar.
fn protecao(marcas: u32) -> u32 {
    let (executa, le, grava) = (marcas & 1 << 29 != 0, marcas & 1 << 30 != 0, marcas & 1 << 31 != 0);
    let dividida = marcas & 1 << 28 != 0;
    match (executa, grava) {
        (true, true) if dividida => EXECUCAO_ESCRITA,
        (true, true) => EXECUCAO_COPIA,
        (false, true) if dividida => ESCRITA,
        (false, true) => COPIA,
        (true, false) if le => EXECUCAO_LEITURA,
        (true, false) => EXECUCAO,
        (false, false) if le => LEITURA,
        (false, false) => NADA,
    }
}

impl Imagem {
    /// Lê e confere os cabeçalhos. `ler` enche o pedaço inteiro a partir da posição do arquivo.
    pub fn ler<E>(total: u64, mut ler: impl FnMut(u64, &mut [u8]) -> Result<(), E>) -> Result<Imagem, Defeito<E>> {
        let mut pegar = |de: u64, n: usize| {
            // Depois do fim do arquivo há zeros.
            let mut b = vec![0; n];
            let tem = total.saturating_sub(de).min(n as u64) as usize;
            if tem > 0 {
                ler(de, &mut b[..tem]).map_err(Defeito::Leitura)?;
            }
            Ok(b)
        };
        let certo = |c: bool| if c { Ok(()) } else { Err(Defeito::Ruim) };
        let dos = pegar(0, 64)?;
        let inicio = u64::from(n32(&dos, 0x3c));
        certo(&dos[..2] == b"MZ" && inicio.is_multiple_of(4))?;
        certo(inicio + CABECALHOS as u64 <= total)?;
        let b = pegar(inicio, CABECALHOS)?;
        let (maquina, secoes, opcional, marcas) = (n16(&b, 4), n16(&b, 6), n16(&b, 20), n16(&b, 22));
        let longa = match (n16(&b, 24), maquina) {
            (0x20b, 0x8664 | 0xaa64) => true,
            (0x10b, 0x14c | 0x1c4) => false,
            _ => return Err(Defeito::Ruim),
        };
        certo(b[..4] == *b"PE\0\0" && marcas & 2 != 0 && opcional.is_multiple_of(8) && opcional > 0)?;
        let o = &b[24..];
        let base = if longa { u64::from(n32(o, 24)) | u64::from(n32(o, 28)) << 32 } else { n32(o, 28).into() };
        let (na_memoria, no_arquivo) = (u64::from(n32(o, 32)), u64::from(n32(o, 36)));
        let (declarado, cabecalho) = (u64::from(n32(o, 56)), u64::from(n32(o, 60)));
        // ARM só vale com base dinâmica, dados que não executam e seções em páginas. Ele e os
        // contêineres de aplicativo precisam poder mudar de lugar.
        let caracteristicas = n16(o, 70);
        let arm = matches!(maquina, 0x1c4 | 0xaa64);
        let precisa_mudar = arm || caracteristicas & 0x1000 != 0;
        let pode_mudar = marcas & 1 == 0 && inicio.is_multiple_of(8);
        certo(!arm || caracteristicas & 0x140 == 0x140 && na_memoria >= PAGINA)?;
        certo(!precisa_mudar || pode_mudar)?;
        let tamanho = declarado.next_multiple_of(PAGINA);
        certo(na_memoria.is_power_of_two() && no_arquivo <= na_memoria)?;
        let baixo = na_memoria < PAGINA;
        certo(no_arquivo.is_power_of_two() && no_arquivo >= SETOR || baixo && no_arquivo == na_memoria)?;
        certo(base.is_multiple_of(0x1_0000) && tamanho < 0x8000_0000)?;
        // Com seções menores que uma página, quase nada é conferido.
        certo(if baixo { cabecalho < declarado } else { declarado > 0 && cabecalho > 0 && secoes > 0 })?;

        let (onde, n) = (inicio + 24 + u64::from(opcional), usize::from(secoes) * 40);
        certo(onde + n as u64 <= declarado)?;
        let tabela = pegar(onde, n)?;
        let mut trechos = vec![Trecho {
            de: 0,
            ate: cabecalho.next_multiple_of(PAGINA),
            protecao: LEITURA,
            arquivo: 0,
            bytes: total.min(if cabecalho > PAGINA { cabecalho.next_multiple_of(SETOR) } else { cabecalho }),
        }];
        let mut proxima = cabecalho.next_multiple_of(na_memoria);
        let mut apagados = Vec::new();
        for (s, lugar) in tabela.chunks_exact(40).zip((onde..).step_by(40)) {
            let [virtual_, de, bytes, ponteiro] = [8, 12, 16, 20].map(|p| u64::from(n32(s, p)));
            if baixo {
                certo(ponteiro == de && virtual_ <= bytes && de + bytes < 1 << 32)?;
                continue;
            }
            let n = if virtual_ == 0 { bytes } else { virtual_ };
            certo(de == proxima && n > 0 && ponteiro + bytes < 1 << 32)?;
            proxima = (de + n).next_multiple_of(na_memoria);
            let ate = (de + n).next_multiple_of(PAGINA);
            let arquivo = ponteiro / SETOR * SETOR;
            if bytes == 0 && ponteiro != 0 {
                apagados.push(lugar + 20);
            }
            // O fim é arredondado, mas os dados não passam das páginas que o tamanho ocupa (medido).
            let fim = (ponteiro + bytes).next_multiple_of(no_arquivo.max(SETOR));
            let bytes = if ponteiro == 0 { 0 } else { bytes.next_multiple_of(PAGINA).min(fim - arquivo).min(total.saturating_sub(arquivo)) };
            trechos.push(Trecho { de, ate, protecao: protecao(n32(s, 36)), arquivo, bytes: bytes.min(ate - de) });
        }
        if let Some(ultima) = tabela.chunks_exact(40).last().filter(|_| !baixo) {
            // Só o fim da última seção é conferido com o do arquivo.
            let (bytes, ponteiro) = (u64::from(n32(ultima, 16)), u64::from(n32(ultima, 20)));
            certo(proxima <= tamanho && (bytes == 0 || ponteiro + bytes <= total))?;
        }
        if baixo {
            // Seções menores que uma página: o arquivo aparece como está, todo com a mesma proteção.
            let bytes = total.min(declarado.next_multiple_of(SETOR).max(PAGINA));
            trechos = vec![Trecho { de: 0, ate: tamanho, protecao: EXECUCAO_COPIA, arquivo: 0, bytes }];
        }
        let (quantos, diretorios) = if longa { (n32(o, 108), 112) } else { (n32(o, 92), 96) };
        let relocacoes = if quantos as usize > RELOCACOES {
            let p = diretorios + RELOCACOES * 8;
            (n32(o, p).into(), n32(o, p + 4).into())
        } else {
            (0, 0)
        };
        Ok(Imagem {
            tamanho,
            base,
            movel: caracteristicas & 0x1040 != 0 && pode_mudar,
            assinada: caracteristicas & 0x80 != 0,
            biblioteca: marcas & 0x2000 != 0,
            trechos,
            campo_da_base: (inicio + 24 + if longa { 24 } else { 28 }, longa),
            cabecalho,
            relocacoes,
            apagados,
            fim_exato: (if baixo { declarado } else { cabecalho }).max(PAGINA),
            precisa_mudar,
        })
    }

    /// Apaga do pedaço do arquivo, que ficará a partir de `de`, o que não aparece na memória. O
    /// resto do último setor só aparece se alguém tem o arquivo aberto para gravar (medido).
    pub fn apagar(&self, de: u64, b: &mut [u8], com_gravador: bool) {
        let resto = if com_gravador { 0..0 } else { self.fim_exato..self.trechos[0].bytes };
        for e in self.apagados.iter().filter(|e| **e < self.cabecalho).flat_map(|e| *e..*e + 4).chain(resto) {
            if let Some(b) = e.checked_sub(de).and_then(|e| b.get_mut(e as usize)) {
                *b = 0;
            }
        }
    }

    pub fn trecho(&self, e: u64) -> Option<&Trecho> {
        self.trechos.iter().find(|t| (t.de..t.ate).contains(&e))
    }

    /// Se a página recebe relocações. As que não têm nada do arquivo só as recebem quando alguém o
    /// tem aberto para gravar, e nunca em uma parte compartilhada que se grava (medido).
    pub fn acerta(&self, pagina: u64, com_gravador: bool) -> bool {
        self.trecho(pagina).is_some_and(|t| {
            pagina - t.de < t.bytes || com_gravador && !matches!(t.protecao, ESCRITA | EXECUCAO_ESCRITA)
        })
    }

    /// Onde estão as relocações, ou `None` se a imagem não pode mudar de lugar por causa delas.
    /// Um trecho vazio quer dizer que ela muda sem ter o que acertar.
    pub fn onde_relocar<E>(&self) -> Result<Option<(u64, usize)>, Defeito<E>> {
        let (de, n) = self.relocacoes;
        match (de, n) {
            (0, 0) => Ok(Some((0, 0))),
            (0, _) | (_, 0..8) => self.presa(),
            _ if de + n > self.tamanho => self.presa(),
            // A lista inteira precisa estar em partes que existem.
            _ if (de / PAGINA..(de + n).div_ceil(PAGINA)).any(|p| self.trecho(p * PAGINA).is_none()) => Err(Defeito::Fora),
            _ => Ok(Some((de, n as usize))),
        }
    }

    /// Uma lista malfeita prende a imagem na base que ela pede, se ela puder ficar lá.
    fn presa<T, E>(&self) -> Result<Option<T>, Defeito<E>> {
        if self.precisa_mudar { Err(Defeito::Ruim) } else { Ok(None) }
    }

    /// Lugares a acertar, a partir da lista de relocações. Um só erro nela prende a imagem na base.
    pub fn acertos<E>(&self, lista: &[u8]) -> Result<Option<Vec<Acerto>>, Defeito<E>> {
        let mut v = Vec::new();
        let mut resto = lista;
        while resto.len() > 8 {
            let (pagina, n) = (u64::from(n32(resto, 0)), n32(resto, 4) as usize);
            if n < 8 || n > resto.len() || !n.is_multiple_of(2) || pagina >= self.tamanho {
                return self.presa();
            }
            // Já um item errado prende qualquer imagem.
            for i in resto[8..n].chunks_exact(2) {
                let i = n16(i, 0);
                let longo = match i >> 12 {
                    0 => continue,
                    3 => false,
                    10 => true,
                    _ => return Ok(None),
                };
                let e = pagina + u64::from(i & 0xfff);
                let solta = !pagina.is_multiple_of(PAGINA);
                if e / PAGINA != pagina / PAGINA || e < self.cabecalho || solta && e % PAGINA == PAGINA - 1 {
                    return Ok(None);
                }
                // Se o bloco não começa em uma página, a que passa para a página seguinte só vale
                // quando a posição no bloco já diz isso (medido).
                let cabe = PAGINA - if longo { 8 } else { 4 };
                if e % PAGINA > cabe && u64::from(i & 0xfff) <= cabe {
                    continue;
                }
                if e + if longo { 8 } else { 4 } > self.tamanho {
                    return Err(Defeito::Fora);
                }
                // Começar onde não há nada é ignorado; acabar lá é erro.
                if self.trecho(e).is_some() {
                    if self.trecho(e + if longo { 7 } else { 3 }).is_none() {
                        return Err(Defeito::Fora);
                    }
                    v.push((e, longo));
                }
            }
            resto = &resto[n..];
        }
        if (1..8).contains(&resto.len()) {
            return self.presa();
        }
        Ok(Some(v))
    }
}

/// Páginas de um programa que não têm nada no arquivo. Com proteção de cópia, quem encontra uma
/// ainda ausente já recebe a sua ao ler; quem encontra uma presente continua a dividi-la (medido).
#[derive(Debug, Default)]
pub struct Zeradas {
    ausentes: BTreeSet<u64>,
    todas: BTreeSet<u64>,
    /// Posição na imagem, processo e endereço de cada uso.
    usos: BTreeSet<(u64, u32, u64)>,
}

impl Zeradas {
    /// Se alguém tem o arquivo aberto para gravar quando o programa é aberto, todas já nascem
    /// presentes, e as que têm relocações as recebem e não somem mais. Sem isso, estas também
    /// nascem presentes, mas continuam zeradas.
    pub fn novas(i: &Imagem, com_gravador: bool, acertos: &[Acerto]) -> Zeradas {
        let vazias = |t: &Trecho| (t.de + t.bytes.next_multiple_of(PAGINA)..t.ate).step_by(PAGINA as usize);
        // Quem grava em uma parte compartilhada nunca ganha a sua página.
        let copiam = i.trechos.iter().filter(|t| !matches!(t.protecao, ESCRITA | EXECUCAO_ESCRITA));
        let mut todas: BTreeSet<u64> = copiam.flat_map(vazias).collect();
        let mut ausentes = if com_gravador { BTreeSet::new() } else { todas.clone() };
        for (e, longo) in acertos {
            for de in [*e, e + if *longo { 7 } else { 3 }].map(|e| e / PAGINA * PAGINA) {
                ausentes.remove(&de);
                if com_gravador {
                    todas.remove(&de);
                }
            }
        }
        // O sistema já leu a lista de relocações, e as páginas dela ficaram presentes.
        if let (true, Ok(Some((de, n)))) = (i.movel, i.onde_relocar::<()>()) {
            for e in (de / PAGINA * PAGINA..de + n as u64).step_by(PAGINA as usize) {
                ausentes.remove(&e);
            }
        }
        Zeradas { ausentes, todas, usos: BTreeSet::new() }
    }

    pub fn ausente(&self, de: u64) -> bool {
        self.ausentes.contains(&de)
    }

    /// O processo passou a ver a página comum.
    pub fn usou(&mut self, de: u64, processo: u32, endereco: u64) {
        if self.todas.contains(&de) {
            self.ausentes.remove(&de);
            self.usos.insert((de, processo, endereco));
        }
    }

    /// O processo deixou de ver a página comum, porque ganhou a sua ou desfez a visão.
    pub fn deixou(&mut self, de: u64, processo: u32, endereco: u64) -> bool {
        self.usos.remove(&(de, processo, endereco))
    }

    /// Fechar a página ou pôr guarda no último uso dela a faz sumir.
    pub fn protegeu(&mut self, de: u64, processo: u32, endereco: u64, protecao: u32) {
        let tira = protecao & 0xff == NADA || protecao & GUARDA != 0;
        if tira && self.deixou(de, processo, endereco) && self.usos.range((de, 0, 0)..(de + 1, 0, 0)).next().is_none() {
            self.ausentes.insert(de);
        }
    }

    /// Nenhum uso do processo no trecho de endereços continua.
    pub fn saiu(&mut self, processo: u32, inicio: u64, fim: u64) {
        self.usos.retain(|(_, p, e)| *p != processo || !(inicio..fim).contains(e));
    }
}
