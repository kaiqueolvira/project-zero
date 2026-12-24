//! Tabelas de texto: páginas de código, tipos de letra, trocas de letra e normalização.
//!
//! Os arquivos `.bin` são gerados por `ferramentas/nls.py`, que mede o Windows pelas funções
//! públicas; todos os números são little-endian. Uma "linha" são 256 valores de 16 bits, guardada
//! uma vez só e citada pelo número; uma lista começa pela quantidade de itens.

pub mod calendarios;
pub mod estado;
pub mod idiomas;
pub mod linguas;
pub mod lugares;
pub mod moldes;
pub mod ordem;

use std::collections::HashMap;
use std::sync::OnceLock;

/// Número que nenhuma linha usa: o byte não começa uma sequência dupla.
const SEM_LINHA: u16 = 0xffff;
/// Bytes que nenhuma página usa: a letra não tem par exato.
const SEM_VOLTA: u16 = 0xffff;
/// O que as trocas de `sem_acento` e `sem_simbolo` devolvem para a letra que some.
pub const SUMIU: u16 = 0xffff;

/// Leitor das tabelas embutidas no programa. Elas vêm do nosso gerador, não de fora.
struct Tabela(&'static [u8]);

impl Tabela {
    fn pegar(&mut self, n: usize) -> &'static [u8] {
        let (antes, depois) = self.0.split_at(n);
        self.0 = depois;
        antes
    }
    fn u8(&mut self) -> u8 {
        self.pegar(1)[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes([self.u8(), self.u8()])
    }
    fn u32(&mut self) -> u32 {
        u32::from(self.u16()) | u32::from(self.u16()) << 16
    }
    fn lista<T, C: FromIterator<T>>(&mut self, mut item: impl FnMut(&mut Self) -> T) -> C {
        let n = self.u16();
        (0..n).map(|_| item(self)).collect()
    }
    fn pares(&mut self) -> HashMap<u16, u16> {
        self.lista(|t| (t.u16(), t.u16()))
    }
    fn trios(&mut self) -> HashMap<(u16, u16), u16> {
        self.lista(|t| ((t.u16(), t.u16()), t.u16()))
    }
    fn textos(&mut self) -> HashMap<u16, Vec<u16>> {
        self.lista(|t| (t.u16(), (0..t.u8()).map(|_| t.u16()).collect()))
    }
    fn linhas(&mut self) -> Linhas {
        let n = usize::from(self.u16());
        Linhas(self.pegar(n * 512))
    }
}

struct Linhas(&'static [u8]);

impl Linhas {
    fn valor(&self, linha: u16, coluna: u8) -> u16 {
        let i = usize::from(linha) * 512 + usize::from(coluna) * 2;
        u16::from_le_bytes([self.0[i], self.0[i + 1]])
    }
}

/// Os sinais que a opção de desenhos põe no lugar dos caracteres de controle.
#[derive(Clone, Copy, PartialEq)]
enum Desenhos {
    Nenhum,
    Todos,
    SoOUltimo,
}

pub struct Pagina {
    pub numero: u16,
    /// Maior sequência, em bytes: 1 ou 2.
    pub maior: u8,
    pub padrao: [u8; 2],
    /// Pares de primeiro e último byte que começam uma sequência dupla.
    pub guias: [u8; 12],
    pub padrao_largo: u16,
    desenhos: Desenhos,
    linha: u16,
    duplas: Box<[u16; 256]>,
    /// Voltas que não são a primeira sequência que dá a letra.
    excecoes: HashMap<u16, u16>,
    /// Letras sem par exato e a mais parecida.
    parecidas: HashMap<u16, u16>,
    voltas: OnceLock<Box<[u16]>>,
}

pub struct Paginas {
    linhas: Linhas,
    paginas: Vec<Pagina>,
    desenhos: HashMap<u16, u16>,
    separadas: HashMap<u16, Vec<u16>>,
    juntas: HashMap<(u16, u16), u16>,
}

pub fn paginas() -> &'static Paginas {
    static LIDAS: OnceLock<Paginas> = OnceLock::new();
    LIDAS.get_or_init(|| {
        let mut t = Tabela(include_bytes!("nls/paginas.bin"));
        let linhas = t.linhas();
        let paginas = t.lista(|t| {
            let (numero, maior) = (t.u16(), t.u8());
            let desenhos = match t.u8() {
                0 => Desenhos::Nenhum,
                1 => Desenhos::Todos,
                _ => Desenhos::SoOUltimo,
            };
            let padrao = [t.u8(), t.u8()];
            let mut guias = [0; 12];
            guias.copy_from_slice(t.pegar(12));
            let (padrao_largo, linha) = (t.u16(), t.u16());
            let mut duplas = Box::new([SEM_LINHA; 256]);
            for _ in 0..t.u8() {
                let guia = usize::from(t.u8());
                duplas[guia] = t.u16();
            }
            Pagina {
                numero,
                maior,
                padrao,
                guias,
                padrao_largo,
                desenhos,
                linha,
                duplas,
                excecoes: t.pares(),
                parecidas: t.pares(),
                voltas: OnceLock::new(),
            }
        });
        Paginas {
            linhas,
            paginas,
            desenhos: t.pares(),
            separadas: t.textos(),
            juntas: t.trios(),
        }
    })
}

impl Paginas {
    pub fn pagina(&self, numero: u32) -> Option<&Pagina> {
        let i = self
            .paginas
            .binary_search_by_key(&numero, |p| u32::from(p.numero))
            .ok()?;
        self.paginas.get(i)
    }

    /// A letra pronta de uma letra seguida de um acento, se `WC_COMPOSITECHECK` as junta.
    pub fn juntar(&self, letra: u16, sinal: u16) -> Option<u16> {
        self.juntas.get(&(letra, sinal)).copied()
    }

    /// A letra e os acentos que `MB_COMPOSITE` põe no lugar da letra pronta.
    pub fn separar(&self, letra: u16) -> Option<&[u16]> {
        self.separadas.get(&letra).map(Vec::as_slice)
    }
}

impl Pagina {
    pub fn guia(&self, byte: u8) -> bool {
        self.duplas[usize::from(byte)] != SEM_LINHA
    }

    /// Letra de um byte sozinho.
    pub fn letra(&self, byte: u8) -> u16 {
        paginas().linhas.valor(self.linha, byte)
    }

    /// Letra de uma sequência dupla; `guia` precisa começar uma.
    pub fn dupla(&self, guia: u8, segundo: u8) -> u16 {
        paginas()
            .linhas
            .valor(self.duplas[usize::from(guia)], segundo)
    }

    /// O desenho de um caractere de controle, se a página tiver.
    pub fn desenho(&self, byte: u8) -> Option<u16> {
        match self.desenhos {
            Desenhos::Nenhum => None,
            Desenhos::SoOUltimo if byte != 0x7f => None,
            _ => paginas().desenhos.get(&u16::from(byte)).copied(),
        }
    }

    /// Bytes de uma letra que a página tem: um byte, ou dois com o primeiro na parte alta.
    pub fn volta(&self, letra: u16) -> Option<u16> {
        let voltas = self.voltas.get_or_init(|| {
            let mut voltas = vec![SEM_VOLTA; 1 << 16].into_boxed_slice();
            let mut por = |letra: u16, bytes: u16| {
                let lugar = &mut voltas[usize::from(letra)];
                if *lugar == SEM_VOLTA {
                    *lugar = bytes;
                }
            };
            for b in (0..=255).filter(|b| !self.guia(*b)) {
                por(self.letra(b), b.into());
            }
            for g in (0..=255).filter(|b| self.guia(*b)) {
                for b in 1..=255 {
                    por(self.dupla(g, b), u16::from_be_bytes([g, b]));
                }
            }
            // Exceção que dá a letra padrão quer dizer que a página não volta essa letra.
            for (letra, bytes) in &self.excecoes {
                let sem = *bytes == u16::from(self.padrao[0]);
                voltas[usize::from(*letra)] = if sem { SEM_VOLTA } else { *bytes };
            }
            voltas
        });
        Some(voltas[usize::from(letra)]).filter(|v| *v != SEM_VOLTA)
    }

    /// Bytes da letra mais parecida, para quem não tem par exato.
    pub fn parecida(&self, letra: u16) -> Option<u16> {
        self.parecidas.get(&letra).copied()
    }

    /// Se estes bytes, que deram `letra`, não querem dizer nada nesta página.
    pub fn invalida(&self, letra: u16, bytes: &[u8]) -> bool {
        let volta = || match *bytes {
            [a, b] => u16::from_be_bytes([a, b]),
            _ => bytes.first().copied().map_or(0, u16::from),
        };
        bytes.len() == 1 && (0xf700..0xf900).contains(&letra)
            || letra == self.padrao_largo && self.volta(letra) != Some(volta())
    }
}

/// Um valor para cada uma das 65536 unidades.
struct Mapa([u16; 256]);

impl Mapa {
    fn ler(t: &mut Tabela) -> Self {
        Self(std::array::from_fn(|_| t.u16()))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Troca {
    Minuscula,
    Maiuscula,
    MinusculaDoIdioma,
    MaiusculaDoIdioma,
    PrimeiraMaiuscula,
    Hiragana,
    Katakana,
    Simplificado,
    Tradicional,
    MeiaLargura,
    LarguraCheia,
    Digito,
    SemAcento,
    SemSimbolo,
}

pub struct Letras {
    linhas: Linhas,
    tipos: [Mapa; 3],
    palavra: Mapa,
    trocas: [Mapa; 14],
    /// Trocas acima de U+FFFF: minúscula e maiúscula, as do idioma, largura cheia e dígito.
    altas: [HashMap<u32, u32>; 6],
    meia: HashMap<u16, Vec<u16>>,
    ligaduras: HashMap<u16, Vec<u16>>,
}

pub fn letras() -> &'static Letras {
    static LIDAS: OnceLock<Letras> = OnceLock::new();
    LIDAS.get_or_init(|| {
        let mut t = Tabela(include_bytes!("nls/letras.bin"));
        Letras {
            linhas: t.linhas(),
            tipos: std::array::from_fn(|_| Mapa::ler(&mut t)),
            palavra: Mapa::ler(&mut t),
            trocas: std::array::from_fn(|_| Mapa::ler(&mut t)),
            altas: std::array::from_fn(|_| t.lista(|t| (t.u32(), t.u32()))),
            meia: t.textos(),
            ligaduras: t.textos(),
        }
    })
}

impl Letras {
    fn valor(&self, mapa: &Mapa, letra: u16) -> u16 {
        let [linha, coluna] = letra.to_be_bytes();
        self.linhas.valor(mapa.0[usize::from(linha)], coluna)
    }

    /// Bits de CT_CTYPE1 (0), CT_CTYPE2 (1) ou CT_CTYPE3 (2).
    pub fn tipo(&self, qual: usize, letra: u16) -> u16 {
        self.valor(&self.tipos[qual], letra)
    }

    /// Acento solto: não ocupa espaço e não é letra.
    pub fn sinal(&self, letra: u16) -> bool {
        self.tipo(2, letra) & 0x8001 == 1
    }

    /// Se depois desta letra ainda se está dentro de uma palavra.
    pub fn na_palavra(&self, dentro: bool, letra: u16) -> bool {
        self.valor(&self.palavra, letra) & (if dentro { 1 } else { 2 }) != 0
    }

    /// Se, dentro de uma palavra, esta letra faz as maiúsculas dela baixarem.
    pub fn baixa(&self, letra: u16) -> bool {
        self.valor(&self.palavra, letra) & 4 != 0
    }

    pub fn trocar(&self, troca: Troca, letra: u16) -> u16 {
        letra.wrapping_add(self.valor(&self.trocas[troca as usize], letra))
    }

    /// O mesmo para as letras acima de U+FFFF.
    pub fn trocar_alta(&self, troca: Troca, letra: u32) -> u32 {
        let mapa = match troca {
            Troca::Minuscula => 0,
            Troca::Maiuscula | Troca::PrimeiraMaiuscula => 1,
            Troca::MinusculaDoIdioma => 2,
            Troca::MaiusculaDoIdioma => 3,
            Troca::LarguraCheia => 4,
            Troca::Digito => 5,
            _ => return letra,
        };
        self.altas[mapa].get(&letra).copied().unwrap_or(letra)
    }

    /// Kana que em meia largura vira letra e sinal de som.
    pub fn meia(&self, letra: u16) -> Option<&[u16]> {
        self.meia.get(&letra).map(Vec::as_slice)
    }

    pub fn ligadura(&self, letra: u16) -> Option<&[u16]> {
        self.ligaduras.get(&letra).map(Vec::as_slice)
    }
}

struct Normal {
    separa: HashMap<u32, Vec<u32>>,
    afrouxa: HashMap<u32, Vec<u32>>,
    niveis: HashMap<u32, u8>,
    junta: HashMap<(u32, u32), u32>,
}

fn normal() -> &'static Normal {
    static LIDA: OnceLock<Normal> = OnceLock::new();
    LIDA.get_or_init(|| {
        let mut t = Tabela(include_bytes!("nls/normal.bin"));
        let textos =
            |t: &mut Tabela| t.lista(|t| (t.u32(), (0..t.u8()).map(|_| t.u32()).collect()));
        Normal {
            separa: textos(&mut t),
            afrouxa: textos(&mut t),
            niveis: t.lista(|t| (t.u32(), t.u8())),
            junta: t.lista(|t| ((t.u32(), t.u32()), t.u32())),
        }
    })
}

// Sílabas coreanas: a conta está no capítulo 3 do padrão Unicode.
const SILABA: u32 = 0xac00;
const INICIAL: u32 = 0x1100;
const VOGAL: u32 = 0x1161;
const FINAL: u32 = 0x11a7;
const VOGAIS: u32 = 21;
const FINAIS: u32 = 28;
const SILABAS: u32 = 19 * VOGAIS * FINAIS;

/// Normaliza: `compativel` troca também as formas de compatibilidade, e `juntar` monta de novo as
/// letras prontas no fim. Metade solta de par e código que não é caractere são erro, que traz o
/// resultado do que vinha antes.
pub fn normalizar(texto: &[u16], compativel: bool, juntar: bool) -> Result<Vec<u16>, Vec<u16>> {
    let n = normal();
    let mut partes: Vec<u32> = Vec::with_capacity(texto.len());
    let mut parou = false;
    for c in char::decode_utf16(texto.iter().copied()) {
        let c = c.map_or(0xffff, u32::from);
        if (0xfdd0..0xfdf0).contains(&c) || c & 0xfffe == 0xfffe {
            parou = true;
            break;
        }
        let silaba = c.wrapping_sub(SILABA);
        if silaba < SILABAS {
            partes.push(INICIAL + silaba / (VOGAIS * FINAIS));
            partes.push(VOGAL + silaba / FINAIS % VOGAIS);
            partes.extend((silaba % FINAIS != 0).then_some(FINAL + silaba % FINAIS));
            continue;
        }
        let frouxa = n.afrouxa.get(&c).filter(|_| compativel);
        match frouxa.or_else(|| n.separa.get(&c)) {
            Some(s) => partes.extend(s),
            None => partes.push(c),
        }
    }
    let nivel = |c: u32| n.niveis.get(&c).copied().unwrap_or(0);
    for trecho in partes.chunk_by_mut(|_, b| nivel(*b) != 0) {
        // O primeiro do trecho pode ser a letra ou, no começo do texto, já um sinal.
        let letra = usize::from(trecho.first().is_some_and(|c| nivel(*c) == 0));
        trecho[letra..].sort_by_key(|c| nivel(*c));
    }
    if juntar {
        partes = montar(n, &partes);
    }
    let letras = partes.into_iter().filter_map(char::from_u32);
    let pronto = letras.collect::<String>().encode_utf16().collect();
    if parou {
        Err(pronto)
    } else {
        Ok(pronto)
    }
}

/// Duas letras que, na forma de compatibilidade, são uma só. Os sinais de som separados valem pelos
/// que se juntam.
pub fn compor(letra: u16, seguinte: u16) -> Option<u16> {
    let seguinte = match seguinte {
        0x309b => 0x3099,
        0x309c => 0x309a,
        0..0x300 => return None,
        s => s,
    };
    match normalizar(&[letra, seguinte], true, true).ok()?[..] {
        [junta] => Some(junta),
        _ => None,
    }
}

fn montar(n: &Normal, partes: &[u32]) -> Vec<u32> {
    let mut saida: Vec<u32> = Vec::with_capacity(partes.len());
    let mut letra = None;
    let mut ultimo = 0; // nível do último sinal que ficou depois da letra
    for &c in partes {
        let nivel = n.niveis.get(&c).copied().unwrap_or(0);
        if let Some(i) = letra {
            let livre = saida.len() == i + 1 || ultimo < nivel;
            let a: u32 = saida[i];
            let (s, v, f) = (
                a.wrapping_sub(SILABA),
                c.wrapping_sub(VOGAL),
                c.wrapping_sub(FINAL),
            );
            let junto = if a.wrapping_sub(INICIAL) < 19 && v < VOGAIS {
                Some(SILABA + ((a - INICIAL) * VOGAIS + v) * FINAIS)
            } else if s < SILABAS && s % FINAIS == 0 && (1..FINAIS).contains(&f) {
                Some(a + f)
            } else {
                n.junta.get(&(a, c)).copied()
            };
            if let Some(junto) = junto.filter(|_| livre) {
                saida[i] = junto;
                continue;
            }
        }
        if nivel == 0 {
            letra = Some(saida.len());
        }
        ultimo = nivel;
        saida.push(c);
    }
    saida
}
