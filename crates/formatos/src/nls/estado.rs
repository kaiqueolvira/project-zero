//! Páginas de código com estado ou com regras próprias: ISO-2022, HZ, GB18030, SMS, ISCII e UTF-7.
//!
//! `estado.bin` é gerado por `ferramentas/estado.py`, que mede o Windows. As páginas ISO-2022 e a
//! HZ são só outra escrita das páginas de dois bytes, então usam as tabelas delas.

use super::{paginas, Pagina, Tabela, SEM_VOLTA};
use std::collections::HashMap;
use std::sync::OnceLock;

const JAPONESA: u32 = 20932;
const CHINESA: u32 = 20936;
const COREANA: u32 = 51949;
const TAIWANESA: u32 = 20000;
const OCIDENTAL: u32 = 1252;

const ESC: u8 = 0x1b;
const ENTRA: u8 = 0x0e;
const SAI: u8 = 0x0f;
const DUVIDA: u8 = b'?';
/// Liga letras em várias escritas indianas; o que vem depois dela pode ser um sinal de junção.
const VIRAMA: u8 = 0xe8;
const NUKTA: u8 = 0xe9;
const TROCA_ESCRITA: u8 = 0xef;
const EXTENSAO: u8 = 0xf0;
const SEM_JUNTAR: u16 = 0x200c;
const JUNTAR: u16 = 0x200d;
const DEVANAGARI: u8 = 0x42;

/// Uma página com estado.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pagina7 {
    /// As cinco são lidas do mesmo jeito; só a escrita muda.
    Iso(u32),
    Hz,
    Gb18030,
    /// Alfabeto de SMS: a comum e as de espanhol, português, turco e grego.
    Sms(u8),
    /// Escritas indianas, pela posição a partir de 57002.
    Iscii(u8),
    Utf7,
}

/// O texto convertido. Os cortes dizem onde o Windows pode parar quando falta espaço.
#[derive(Debug, Default, PartialEq)]
pub struct Convertido<T> {
    pub tudo: Vec<T>,
    pub cortes: Vec<usize>,
    /// Parou num trecho sem sentido, porque quem chamou pediu para recusar.
    pub recusado: bool,
    /// Espaço que o Windows exige mesmo sem ter o que gravar nele.
    minimo: usize,
}

impl<T: Copy> Convertido<T> {
    fn novo() -> Self {
        Convertido {
            tudo: Vec::new(),
            cortes: Vec::new(),
            recusado: false,
            minimo: 0,
        }
    }
    fn grupo(&mut self, itens: &[T]) {
        self.tudo.extend_from_slice(itens);
        self.cortar();
    }
    fn cortar(&mut self) {
        self.cortes.push(self.tudo.len());
    }
    fn recusar(&mut self) {
        self.recusado = true;
    }
    pub fn falta_espaco(&self, cabe: usize) -> bool {
        cabe < self.tudo.len().max(self.minimo)
    }
    /// Quanto vai para um espaço de `cabe` itens.
    pub fn cabem(&self, cabe: usize) -> usize {
        self.cortes
            .iter()
            .copied()
            .take_while(|c| *c <= cabe)
            .last()
            .unwrap_or(0)
    }
}

struct Sms {
    sozinhas: Vec<u16>,
    depois_do_escape: Vec<u16>,
    voltas: HashMap<u16, u16>,
}

struct Iscii {
    letras: Vec<u16>,
    com_nukta: HashMap<u16, u16>,
}

struct Estado {
    /// Sequências de dois bytes da GB18030, por primeiro e segundo byte.
    duplas: Vec<u16>,
    /// As outras letras, na ordem das sequências de quatro bytes.
    quadruplas: Vec<u16>,
    voltas: Vec<u16>,
    sms: Vec<Sms>,
    iscii: Vec<Iscii>,
    /// Escrita e bytes de cada letra indiana.
    para_iscii: HashMap<u16, (u8, u16)>,
    /// Katakana de meia largura escrito com a largura inteira, a partir de U+FF61.
    kana: Vec<u16>,
}

const DUPLAS: usize = 126 * 190;
/// Primeira sequência de quatro bytes das letras acima de U+FFFF.
const PRIMEIRA_ALTA: u32 = 189_000;

fn estado() -> &'static Estado {
    static LIDO: OnceLock<Estado> = OnceLock::new();
    LIDO.get_or_init(|| {
        let mut t = Tabela(include_bytes!("estado.bin"));
        let u16s = |t: &mut Tabela, n: usize| -> Vec<u16> { (0..n).map(|_| t.u16()).collect() };
        let duplas = u16s(&mut t, DUPLAS);
        let mut voltas = vec![SEM_VOLTA; 1 << 16];
        for (i, letra) in duplas.iter().enumerate() {
            let segundo = 0x40 + i % 190;
            let segundo = segundo + usize::from(segundo >= 0x7f);
            voltas[usize::from(*letra)] = ((0x81 + i / 190) << 8 | segundo) as u16;
        }
        let quadruplas = (0x80..=0xffff)
            .filter(|l| !(0xd800..0xe000).contains(l) && voltas[usize::from(*l)] == SEM_VOLTA)
            .collect();
        Estado {
            duplas,
            quadruplas,
            voltas,
            sms: (0..5)
                .map(|_| Sms {
                    sozinhas: u16s(&mut t, 128),
                    depois_do_escape: u16s(&mut t, 128),
                    voltas: t.pares(),
                })
                .collect(),
            iscii: (0..10)
                .map(|_| Iscii {
                    letras: u16s(&mut t, 96),
                    com_nukta: t.pares(),
                })
                .collect(),
            para_iscii: t.lista(|t| (t.u16(), (t.u8(), t.u16()))),
            kana: u16s(&mut t, 63),
        }
    })
}

fn tabela(numero: u32) -> &'static Pagina {
    paginas()
        .pagina(numero)
        .expect("as páginas de dois bytes vêm com o programa")
}

/// Lê bytes por uma página comum, como `MultiByteToWideChar` sem opções.
fn pela_tabela(numero: u32, bytes: &[u8]) -> Vec<u16> {
    let p = tabela(numero);
    let mut saida = Vec::new();
    let mut resto = bytes;
    while let Some((&b, depois)) = resto.split_first() {
        resto = depois;
        match depois.split_first() {
            Some((&segundo, fim)) if p.guia(b) && segundo != 0 => {
                saida.push(p.dupla(b, segundo));
                resto = fim;
            }
            _ => saida.push(p.letra(b)),
        }
    }
    saida
}

/// Os bytes de uma letra numa página de dois bytes, se for exata.
fn na_tabela(numero: u32, letra: u16) -> Option<[u8; 2]> {
    tabela(numero).volta(letra).map(u16::to_be_bytes)
}

impl Pagina7 {
    pub fn nova(numero: u32) -> Option<Pagina7> {
        Some(match numero {
            50220..=50222 | 50225 | 50227 | 50229 => Pagina7::Iso(numero),
            52936 => Pagina7::Hz,
            54936 => Pagina7::Gb18030,
            55000..=55004 => Pagina7::Sms((numero - 55000) as u8),
            57002..=57011 => Pagina7::Iscii((numero - 57002) as u8),
            65000 => Pagina7::Utf7,
            _ => return None,
        })
    }

    pub fn numero(self) -> u32 {
        match self {
            Pagina7::Iso(n) => n,
            Pagina7::Hz => 52936,
            Pagina7::Gb18030 => 54936,
            Pagina7::Sms(n) => 55000 + u32::from(n),
            Pagina7::Iscii(n) => 57002 + u32::from(n),
            Pagina7::Utf7 => 65000,
        }
    }

    /// Maior caractere em bytes, a letra padrão de um byte e a larga.
    pub fn dados(self) -> (u8, u8, u16) {
        match self {
            Pagina7::Iso(_) | Pagina7::Hz => (5, DUVIDA, u16::from(DUVIDA)),
            Pagina7::Utf7 => (5, DUVIDA, 0xfffd),
            Pagina7::Gb18030 | Pagina7::Iscii(_) => (4, DUVIDA, u16::from(DUVIDA)),
            Pagina7::Sms(_) => (2, b' ', u16::from(DUVIDA)),
        }
    }

    /// Se a página aceita o pedido de recusar o que não tem sentido.
    pub fn recusa(self) -> bool {
        matches!(self, Pagina7::Gb18030 | Pagina7::Sms(_))
    }

    /// Se a leitura que não deu letra nenhuma grava um zero.
    pub fn marca_vazio(self) -> bool {
        matches!(self, Pagina7::Iso(_))
    }

    pub fn ler(self, bytes: &[u8], recusar: bool) -> Convertido<u16> {
        match self {
            Pagina7::Iso(_) => ler_iso(bytes),
            Pagina7::Hz => ler_hz(bytes),
            Pagina7::Gb18030 => ler_gb18030(bytes, recusar),
            Pagina7::Sms(n) => ler_sms(&estado().sms[usize::from(n)], bytes, recusar),
            Pagina7::Iscii(n) => ler_iscii(n, bytes),
            Pagina7::Utf7 => ler_utf7(bytes),
        }
    }

    pub fn escrever(self, texto: &[u16], recusar: bool) -> Convertido<u8> {
        match self {
            Pagina7::Iso(n) => escrever_iso(n, texto),
            Pagina7::Hz => escrever_hz(texto),
            Pagina7::Gb18030 => escrever_gb18030(texto, recusar),
            Pagina7::Sms(n) => escrever_sms(&estado().sms[usize::from(n)], texto, recusar),
            Pagina7::Iscii(n) => escrever_iscii(n, texto),
            Pagina7::Utf7 => escrever_utf7(texto),
        }
    }
}

/// O que os bytes de uma página ISO-2022 querem dizer agora.
#[derive(Clone, Copy, PartialEq)]
enum Modo {
    Ascii,
    Kana,
    /// Página de dois bytes, e se o segundo fica sem o bit alto.
    Duplo(u32, bool),
}

const ESCAPES: [(&[u8], Modo); 9] = [
    (b"$@", Modo::Duplo(JAPONESA, false)),
    (b"$B", Modo::Duplo(JAPONESA, false)),
    (b"$(@", Modo::Duplo(JAPONESA, false)),
    (b"$(B", Modo::Duplo(JAPONESA, false)),
    (b"$(D", Modo::Duplo(JAPONESA, true)),
    (b"$)A", Modo::Duplo(CHINESA, false)),
    (b"$)C", Modo::Duplo(COREANA, false)),
    (b"$)G", Modo::Duplo(TAIWANESA, false)),
    (b"$*H", Modo::Duplo(TAIWANESA, true)),
];

fn ler_iso(bytes: &[u8]) -> Convertido<u16> {
    let mut saida = Convertido::novo();
    // `guardado` é o modo a que o byte ENTRA leva.
    let (mut modo, mut guardado) = (Modo::Ascii, Modo::Ascii);
    let mut comecando = true;
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        let troca = match b {
            ESC => true,
            ENTRA => comecando || modo == Modo::Ascii,
            SAI => comecando || modo != Modo::Ascii,
            _ => false,
        };
        if troca {
            if saida.cortes.last() != Some(&saida.tudo.len()) {
                saida.cortar();
            }
            let depois = &bytes[i + 1..];
            let escape = ESCAPES.iter().find(|(e, _)| depois.starts_with(e));
            let anda = match b {
                SAI => {
                    modo = Modo::Ascii;
                    1
                }
                ENTRA => {
                    modo = guardado;
                    1
                }
                _ if depois.starts_with(b"(B") => {
                    (modo, guardado) = (Modo::Ascii, Modo::Ascii);
                    3
                }
                _ if depois.starts_with(b"(J") => {
                    (modo, guardado) = (Modo::Ascii, Modo::Kana);
                    3
                }
                _ if depois.starts_with(b"(I") => {
                    (modo, guardado) = (Modo::Kana, Modo::Kana);
                    3
                }
                _ => {
                    // Escape desconhecido é texto comum, e volta ao começo.
                    let novo = escape.map_or(Modo::Ascii, |(_, m)| *m);
                    (modo, guardado) = (novo, novo);
                    escape.map_or(0, |(e, _)| 1 + e.len())
                }
            };
            i += anda;
            if anda != 0 {
                comecando = true;
                continue;
            }
        }
        comecando = false;
        match modo {
            Modo::Ascii => {
                saida.tudo.push(tabela(OCIDENTAL).letra(b));
                i += 1;
            }
            Modo::Kana if b == 0 => {
                saida.cortar();
                modo = Modo::Ascii;
                saida.tudo.push(0);
                i += 1;
            }
            Modo::Kana => {
                saida.tudo.extend(pela_tabela(JAPONESA, &[0x8e, b | 0x80]));
                i += 1;
            }
            Modo::Duplo(pagina, sem_bit) => {
                i += ler_duplos(pagina, sem_bit, &bytes[i..], &mut saida);
            }
        }
    }
    saida.cortar();
    saida
}

/// Um trecho inteiro em pares, até a próxima troca de modo; devolve quantos bytes usou.
fn ler_duplos(pagina: u32, sem_bit: bool, bytes: &[u8], saida: &mut Convertido<u16>) -> usize {
    let (mut pares, mut fim) = (Vec::new(), Vec::new());
    let mut i = 0;
    while let Some(&b) = bytes.get(i).filter(|b| !matches!(**b, ESC | SAI)) {
        match bytes.get(i + 1) {
            None | Some(0) if b == ENTRA => i += 1,
            None => {
                fim.push(b);
                i += 1;
            }
            // Um zero no lugar do segundo byte acaba com o texto, e só sai se for o último.
            Some(0) => {
                if i + 2 == bytes.len() {
                    fim.extend([b, 0]);
                }
                i = bytes.len();
            }
            Some(&segundo) => {
                pares.push(b | 0x80);
                pares.push(if sem_bit { segundo } else { segundo | 0x80 });
                i += 2;
            }
        }
    }
    saida.grupo(&pela_tabela(pagina, &pares));
    saida.tudo.extend(pela_tabela(OCIDENTAL, &fim));
    i
}

/// Reescreve os bytes na página chinesa comum e lê tudo de uma vez: um byte que sobra se junta com
/// o que vier depois.
fn ler_hz(bytes: &[u8]) -> Convertido<u16> {
    let mut comuns = Vec::with_capacity(bytes.len());
    let mut duplo = false;
    let mut resto = bytes;
    while let Some((&b, depois)) = resto.split_first() {
        let segundo = depois.first().copied();
        let (anda, novos): (usize, &[u8]) = match (b, segundo) {
            (b'~', Some(b'{')) => {
                duplo = true;
                (2, &[])
            }
            (b'~', Some(b'}')) => {
                duplo = false;
                (2, &[])
            }
            (b'~', Some(b'\n')) => (2, &[]),
            (b'~', Some(b'~')) => (2, b"~"),
            (_, Some(s)) if duplo && s != 0 => (2, &[b | 0x80, s | 0x80]),
            _ => (1, &[b]),
        };
        comuns.extend_from_slice(novos);
        resto = &resto[anda..];
    }
    let mut saida = Convertido::novo();
    for letra in pela_tabela(CHINESA, &comuns) {
        saida.grupo(&[letra]);
    }
    saida
}

fn ler_gb18030(bytes: &[u8], recusar: bool) -> Convertido<u16> {
    let e = estado();
    let mut saida = Convertido::novo();
    let mut resto = bytes;
    while let Some(&b) = resto.first() {
        let (anda, letra) = match *resto {
            [a @ 0x81..=0xfe, s @ (0x40..=0x7e | 0x80..=0xfe), ..] => {
                let coluna = usize::from(s) - 0x40 - usize::from(s > 0x7f);
                let letra = e.duplas[(usize::from(a) - 0x81) * 190 + coluna];
                (2, char::from_u32(letra.into()))
            }
            [a @ 0x81..=0xfe, b @ 0x30..=0x39, c @ 0x81..=0xfe, d @ 0x30..=0x39, ..] => {
                let [a, b, c, d] = [a - 0x81, b - 0x30, c - 0x81, d - 0x30].map(u32::from);
                let i = ((a * 10 + b) * 126 + c) * 10 + d;
                let codigo = match i.checked_sub(PRIMEIRA_ALTA) {
                    Some(alta) => Some(0x1_0000 + alta),
                    None => e.quadruplas.get(i as usize).map(|l| u32::from(*l)),
                };
                // Bem escrita, mas sem letra: vira a padrão e não conta como erro.
                let letra = codigo.and_then(char::from_u32);
                (4, letra.or(Some(char::from(DUVIDA))))
            }
            _ => (1, (b < 0x80).then_some(b.into())),
        };
        resto = &resto[anda..];
        if letra.is_none() && recusar {
            saida.recusar();
            break;
        }
        let letra = letra.unwrap_or(char::from(DUVIDA));
        saida.grupo(letra.encode_utf16(&mut [0; 2]));
    }
    saida
}

fn escrever_gb18030(texto: &[u16], recusar: bool) -> Convertido<u8> {
    let e = estado();
    let mut saida = Convertido::novo();
    let quatro = |i: u32| {
        [
            0x81 + i / 12600,
            0x30 + i / 1260 % 10,
            0x81 + i / 10 % 126,
            0x30 + i % 10,
        ]
        .map(|b| b as u8)
    };
    for letra in char::decode_utf16(texto.iter().copied()) {
        let Ok(letra) = letra.map(u32::from) else {
            if recusar {
                saida.recusar();
                break;
            }
            saida.grupo(&[DUVIDA]);
            continue;
        };
        match u16::try_from(letra) {
            Ok(l @ 0..0x80) => saida.grupo(&[l as u8]),
            Ok(l) => match e.voltas[usize::from(l)] {
                SEM_VOLTA => {
                    let i = e.quadruplas.partition_point(|q| *q < l);
                    saida.grupo(&quatro(i as u32));
                }
                dupla => saida.grupo(&dupla.to_be_bytes()),
            },
            Err(_) => saida.grupo(&quatro(PRIMEIRA_ALTA + letra - 0x1_0000)),
        }
    }
    saida
}

/// Nas páginas de SMS e nas indianas, ou cabe tudo ou não vai nada.
fn de_uma_vez<T: Copy>(tudo: Option<Vec<T>>) -> Convertido<T> {
    let mut saida = Convertido::novo();
    match tudo {
        Some(tudo) => saida.grupo(&tudo),
        None => saida.recusar(),
    }
    saida
}

fn ler_sms(sms: &Sms, bytes: &[u8], recusar: bool) -> Convertido<u16> {
    let mut resto = bytes.iter();
    let mut letras = Vec::with_capacity(bytes.len());
    de_uma_vez(loop {
        let Some(&b) = resto.next() else {
            break Some(letras);
        };
        let letra = match b {
            ESC => {
                let Some(&b) = resto.as_slice().first() else {
                    break Some(letras);
                };
                let letra = sms.depois_do_escape.get(usize::from(b)).copied();
                if letra.is_some() {
                    resto.next();
                }
                letra.filter(|l| *l != 0)
            }
            _ => sms.sozinhas.get(usize::from(b)).copied(),
        };
        if letra.is_none() && recusar {
            break None;
        }
        letras.push(letra.unwrap_or(0x20));
    })
}

fn escrever_sms(sms: &Sms, texto: &[u16], recusar: bool) -> Convertido<u8> {
    let mut bytes = Vec::with_capacity(texto.len());
    let mut certo = true;
    for letra in texto {
        match sms.voltas.get(letra) {
            Some(b) if *b < 0x100 => bytes.push(*b as u8),
            Some(b) => bytes.extend(b.to_be_bytes()),
            None => {
                certo &= *letra == 0x20;
                bytes.push(b' ');
            }
        }
    }
    de_uma_vez((certo || !recusar).then_some(bytes))
}

/// Qual tabela de leitura vale depois do byte que troca de escrita.
fn escrita(byte: u8, pagina: u8) -> Option<usize> {
    Some(match byte {
        0x40 | 0x41 => pagina.into(),
        0x42 => 0,
        0x43 => 1,
        0x44 => 2,
        0x45 => 3,
        0x46 => 4,
        0x47 => 5,
        0x48 => 6,
        0x49 => 7,
        0x4a => 8,
        0x4b => 9,
        _ => return None,
    })
}

fn ler_iscii(pagina: u8, bytes: &[u8]) -> Convertido<u16> {
    let tabelas = &estado().iscii;
    let mut atual = &tabelas[usize::from(pagina)];
    let mut letras = Vec::with_capacity(bytes.len());
    let mut resto = bytes;
    while let Some((&b, depois)) = resto.split_first() {
        resto = depois;
        let segundo = depois.first().copied();
        if b == TROCA_ESCRITA {
            if let Some(nova) = segundo.and_then(|s| escrita(s, pagina)) {
                atual = &tabelas[nova];
                resto = &depois[1..];
                continue;
            }
        }
        let letra = match (b, segundo) {
            (0..0xa0, _) => b.into(),
            (VIRAMA, Some(s @ (VIRAMA | NUKTA))) => {
                resto = &depois[1..];
                letras.push(atual.letras[usize::from(b - 0xa0)]);
                if s == VIRAMA {
                    SEM_JUNTAR
                } else {
                    JUNTAR
                }
            }
            (EXTENSAO, Some(s @ (0xb8 | 0xbf))) if std::ptr::eq(atual, &tabelas[0]) => {
                resto = &depois[1..];
                if s == 0xb8 {
                    0x952
                } else {
                    0x970
                }
            }
            (_, Some(NUKTA)) if atual.com_nukta.contains_key(&b.into()) => {
                resto = &depois[1..];
                atual.com_nukta[&b.into()]
            }
            _ => atual.letras[usize::from(b - 0xa0)],
        };
        letras.push(letra);
    }
    de_uma_vez(Some(letras))
}

fn escrever_iscii(pagina: u8, texto: &[u16]) -> Convertido<u8> {
    let tabela = &estado().para_iscii;
    let mut bytes = Vec::with_capacity(texto.len());
    let mut atual = DEVANAGARI + pagina;
    let mut depois_da_virama = false;
    for &letra in texto {
        let virama = std::mem::take(&mut depois_da_virama);
        match (letra, tabela.get(&letra)) {
            (0..0xa0, _) => bytes.push(letra as u8),
            (SEM_JUNTAR, _) if virama => bytes.push(VIRAMA),
            (JUNTAR, _) if virama => bytes.push(NUKTA),
            (_, None) => bytes.push(DUVIDA),
            (_, Some(&(escrita, b))) => {
                if escrita != atual {
                    bytes.extend([TROCA_ESCRITA, escrita]);
                    atual = escrita;
                }
                if b > 0xff {
                    bytes.push((b >> 8) as u8);
                }
                bytes.push(b as u8);
                depois_da_virama = b == u16::from(VIRAMA);
            }
        }
    }
    de_uma_vez(Some(bytes))
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn ler_utf7(bytes: &[u8]) -> Convertido<u16> {
    let mut saida = Convertido::novo();
    let mut resto = bytes.iter().peekable();
    let (mut soma, mut bits) = (0u32, 0);
    while let Some(&b) = resto.next() {
        if b != b'+' {
            saida.grupo(&[b.into()]);
            continue;
        }
        if resto.next_if_eq(&&b'-').is_some() {
            saida.grupo(&[u16::from(b'+')]);
            continue;
        }
        saida.minimo = saida.tudo.len() + 1;
        while let Some(v) = resto
            .peek()
            .and_then(|b| BASE64.iter().position(|c| c == *b))
        {
            resto.next();
            saida.minimo = saida.tudo.len() + 1;
            soma = soma << 6 | v as u32;
            bits += 6;
            if bits >= 16 {
                bits -= 16;
                saida.grupo(&[(soma >> bits) as u16]);
            }
        }
        // Um byte alto interrompe sem jogar fora os bits que sobraram: valem para o trecho seguinte.
        if resto.peek().is_none_or(|b| **b < 0x80) {
            (soma, bits) = (0, 0);
        }
        resto.next_if_eq(&&b'-');
    }
    saida
}

fn escrever_utf7(texto: &[u16]) -> Convertido<u8> {
    let mut saida = Convertido::novo();
    let direta = |l: u16| {
        let livre = |b: &u8| {
            b.is_ascii_alphanumeric() || matches!(b, 0 | b'\t' | b'\n' | b'\r') || {
                b" '(),-./:?".contains(b)
            }
        };
        u8::try_from(l).ok().filter(livre)
    };
    let digito = |v: u32| BASE64[(v & 0x3f) as usize];
    let mut aberto = None::<(u32, u32)>;
    let fechar = |saida: &mut Convertido<u8>, aberto: &mut Option<(u32, u32)>| match aberto.take() {
        Some((_, 0)) => saida.grupo(b"-"),
        Some((soma, bits)) => saida.grupo(&[digito(soma << (6 - bits)), b'-']),
        None => {}
    };
    for &letra in texto {
        if let Some(b) = direta(letra) {
            fechar(&mut saida, &mut aberto);
            saida.grupo(&[b]);
            continue;
        }
        if letra == u16::from(b'+') {
            fechar(&mut saida, &mut aberto);
            saida.grupo(b"+");
            saida.grupo(b"-");
            continue;
        }
        let (mut soma, mut bits) = aberto.unwrap_or_else(|| {
            saida.grupo(b"+");
            (0, 0)
        });
        soma = soma << 16 | u32::from(letra);
        bits += 16;
        while bits >= 6 {
            bits -= 6;
            saida.grupo(&[digito(soma >> bits)]);
        }
        aberto = Some((soma, bits));
    }
    fechar(&mut saida, &mut aberto);
    saida
}

const COMUM: &[u8] = b"\x1b(B";
const KANA_POR_FORA: &[u8] = b"\x1b(J";

/// O que já foi anunciado numa escrita ISO-2022.
struct Anuncios {
    saida: Convertido<u8>,
    /// Escape dos dois bytes ou do kana em vigor.
    atual: Option<&'static [u8]>,
    /// Se um byte ENTRA está aberto.
    dentro: bool,
    /// O kana da 50222 só é anunciado uma vez.
    kana: bool,
}

impl Anuncios {
    fn por(&mut self, escape: &'static [u8], entra: bool, bytes: &[u8]) {
        if self.atual != Some(escape) {
            if !(escape == KANA_POR_FORA && self.kana) {
                self.saida.grupo(escape);
            }
            self.kana |= escape == KANA_POR_FORA;
            self.atual = Some(escape);
        }
        if entra && !self.dentro {
            self.saida.grupo(&[ENTRA]);
        }
        self.dentro = entra;
        self.saida.grupo(bytes);
    }

    /// Volta às letras comuns: o japonês com um escape, os outros com SAI, sem esquecer a página.
    fn sair(&mut self, japones: bool) {
        if japones && self.atual.take().is_some() {
            self.saida.grupo(COMUM);
        } else if self.dentro {
            self.saida.grupo(&[SAI]);
        }
        self.dentro = false;
    }
}

fn escrever_iso(numero: u32, texto: &[u16]) -> Convertido<u8> {
    let (pagina, normal, sem_bit): (_, &[u8], &[u8]) = match numero {
        50225 => (COREANA, b"\x1b$)C", b""),
        50227 => (CHINESA, b"\x1b$)A", b""),
        50229 => (TAIWANESA, b"\x1b$)G", b"\x1b$*H"),
        _ => (JAPONESA, b"\x1b$B", b"\x1b$(D"),
    };
    let japones = pagina == JAPONESA;
    let mut a = Anuncios {
        saida: Convertido::novo(),
        atual: None,
        dentro: false,
        kana: false,
    };
    for &letra in texto {
        if let (true, 0xff61..0xffa0) = (japones, letra) {
            let i = letra - 0xff61;
            let meia = [0x21 + i as u8];
            match numero {
                50220 => a.por(normal, false, &estado().kana[usize::from(i)].to_be_bytes()),
                50221 => a.por(b"\x1b(I", false, &meia),
                _ => a.por(KANA_POR_FORA, true, &meia),
            }
            continue;
        }
        match na_tabela(pagina, letra) {
            Some([guia, b]) if guia != 0 => {
                let escape = if b < 0x80 { sem_bit } else { normal };
                a.por(escape, !japones, &[guia & 0x7f, b & 0x7f]);
            }
            outro => {
                a.sair(japones);
                let b = outro.map(|b| b[1]).filter(|b| *b < 0x80 || !japones);
                a.saida.grupo(&[b.unwrap_or(DUVIDA)]);
            }
        }
    }
    if japones {
        a.sair(true);
    }
    a.saida
}

/// Passa pela página comum e troca os bytes altos, dois a dois; um que sobre no fim some.
fn escrever_hz(texto: &[u16]) -> Convertido<u8> {
    let mut comuns = Vec::with_capacity(texto.len() * 2);
    for letra in texto {
        let p = tabela(CHINESA);
        let bytes = p.volta(*letra).or_else(|| p.parecida(*letra));
        match bytes.map(u16::to_be_bytes) {
            Some([0, b]) => comuns.push(b),
            Some(dupla) => comuns.extend(dupla),
            None => comuns.push(DUVIDA),
        }
    }
    let mut saida = Convertido::novo();
    let mut duplo = false;
    let mut resto = &comuns[..];
    while let Some((&b, depois)) = resto.split_first() {
        resto = depois;
        if b >= 0x80 {
            let Some((&segundo, depois)) = depois.split_first() else {
                break;
            };
            resto = depois;
            if !std::mem::replace(&mut duplo, true) {
                saida.grupo(b"~{");
            }
            saida.grupo(&[b & 0x7f, segundo & 0x7f]);
            continue;
        }
        if std::mem::take(&mut duplo) {
            saida.grupo(b"~}");
        }
        if b == b'~' {
            saida.grupo(b"~");
        }
        saida.grupo(&[b]);
    }
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ler(numero: u32, bytes: &[u8]) -> Vec<u16> {
        Pagina7::nova(numero).unwrap().ler(bytes, false).tudo
    }
    fn escrever(numero: u32, texto: &str) -> Vec<u8> {
        let texto: Vec<u16> = texto.encode_utf16().collect();
        Pagina7::nova(numero).unwrap().escrever(&texto, false).tudo
    }

    /// Respostas observadas no Windows.
    #[test]
    fn escreve_como_o_windows() {
        for (numero, texto, bytes) in [
            (50220, "一ｱa", &b"\x1b$B0l%\"\x1b(Ba"[..]),
            (50221, "ｱa", b"\x1b(I1\x1b(Ba"),
            (50222, "ｱaﾞ", b"\x1b(J\x0e1\x1b(Ba\x0e^\x1b(B"),
            (50225, "a一b一", b"a\x1b$)C\x0eli\x0fb\x0eli"),
            (50229, "一纊a", b"\x1b$)G\x0eD!\x1b$*Hku\x0fa"),
            (52936, "a~一", b"a~~~{R;"),
            (54936, "aá\u{1f600}", b"a\xa8\xa2\x94\x39\xfc\x36"),
            (55000, "a€一", b"a\x1be "),
            (57002, "aक\u{94d}\u{200c}ক", b"a\xb3\xe8\xe8\xefC\xb3"),
            (65000, "a+áé-", b"a+-+AOEA6Q--"),
        ] {
            assert_eq!(escrever(numero, texto), bytes, "{numero}");
        }
    }

    #[test]
    fn le_como_o_windows() {
        for (numero, bytes, letras) in [
            (
                50220,
                &b"a\x1b$B!!0!\x1b(Ia"[..],
                &[0x61, 0x3000, 0x4e9c, 0x30fb][..],
            ),
            (50225, b"\x1b$)A0!\x0f!", &[0x554a, 0x21]),
            (50229, b"\x1b$X!", &[0x1b, 0x24, 0x58, 0x21]),
            (52936, b"~{0!~}~~~\n\xb0~{!!", &[0x554a, 0x7e, 0x554a, 0x3f]),
            (
                54936,
                b"\x81\x30\x81\x30\x90\x30\x81\x30\xff",
                &[0x80, 0xd800, 0xdc00, 0x3f],
            ),
            (54936, b"\xe3\x32\x9a\x36a", &[0x3f, 0x61]),
            (55000, b"a\x1be\x1b", &[0x61, 0x20ac]),
            (
                57003,
                b"\xb3\xef\x42\xb3\xe9\xe8\xe9",
                &[0x995, 0x958, 0x94d, 0x200d],
            ),
            (
                65000,
                b"+2D3eAA-+AOE\x80+2D3eAA",
                &[0xd83d, 0xde00, 0xe1, 0x80, 0x360f, 0x7780],
            ),
        ] {
            assert_eq!(ler(numero, bytes), letras, "{numero}");
        }
    }

    #[test]
    fn para_onde_o_windows_para() {
        let japonesa = Pagina7::Iso(50220).escrever(&[0x4e00, 0x61], false);
        assert_eq!([2, 4, 7, 8, 9].map(|n| japonesa.cabem(n)), [0, 3, 5, 8, 9]);
        let invalido = Pagina7::Gb18030.ler(b"ab\xffc", true);
        assert!(invalido.recusado && invalido.tudo == [0x61, 0x62]);
        let sinal = Pagina7::Utf7.ler(b"a+", false);
        assert!(sinal.falta_espaco(1) && !sinal.falta_espaco(2));
    }
}
