//! Datas, horas, durações, números e moedas escritos no jeito de cada idioma. Requisitos em `specs/A06/SPEC.md`.
//!
//! Um molde é o texto que diz como escrever, como `dd/MM/yyyy`. Quem devolve nada recusou o que foi pedido.

use super::calendarios::*;
use super::idiomas::{Idioma, Tela};

/// Opções das datas.
pub const DATA_LONGA: u32 = 2;
pub const CALENDARIO_ALTERNATIVO: u32 = 4;
pub const DATA_ANO_E_MES: u32 = 8;
pub const DA_ESQUERDA: u32 = 0x10;
pub const DA_DIREITA: u32 = 0x20;
pub const DIRECAO_DO_TEXTO: u32 = 0x40;
/// Opções das horas.
pub const SEM_MINUTOS: u32 = 1;
pub const SEM_SEGUNDOS: u32 = 2;
pub const SEM_MARCADOR: u32 = 4;
pub const DE_24_HORAS: u32 = 8;

/// Maior molde e maior resultado de uma data ou hora.
pub const MAIOR: usize = 255;
const ASPA: u16 = b'\'' as u16;

#[derive(Clone, Copy, Default)]
pub struct Momento {
    pub ano: u16,
    pub mes: u16,
    pub dia: u16,
    pub hora: u16,
    pub minuto: u16,
    pub segundo: u16,
    pub milesimo: u16,
}

/// Um pedaço do molde.
#[derive(Clone)]
enum Peca {
    /// Uma letra que pede um valor, quantas vezes ela aparece e onde termina.
    Campo(u8, usize, usize),
    /// O que veio entre aspas.
    Aspas(Vec<u16>),
    Solta(u16),
}

/// Os campos de uma duração.
const DAS_DURACOES: &[u8] = b"dhHmsf";

fn partir(molde: &[u16], letras: &[u8]) -> Vec<Peca> {
    let mut pecas = Vec::new();
    let mut i = 0;
    while let Some(&c) = molde.get(i) {
        if c == ASPA {
            let (texto, fim) = entre_aspas(molde, i);
            pecas.push(Peca::Aspas(texto));
            i = fim;
        } else if let Some(&letra) = letras.iter().find(|l| u16::from(**l) == c) {
            // Só as durações misturam horas maiúsculas e minúsculas, e lá elas são o mesmo campo.
            let n = if letras == DAS_DURACOES && letra.eq_ignore_ascii_case(&b'h') {
                let hora = |c: &&u16| matches!(u8::try_from(**c), Ok(b'h' | b'H'));
                molde[i..].iter().take_while(hora).count()
            } else {
                repetidas(molde, i)
            };
            i += n;
            pecas.push(Peca::Campo(letra, n, i));
        } else {
            pecas.push(Peca::Solta(c));
            i += 1;
        }
    }
    pecas
}

fn repetidas(molde: &[u16], i: usize) -> usize {
    molde[i..].iter().take_while(|c| **c == molde[i]).count()
}

/// O texto que começa na aspa em `i` e onde ele acaba. Duas aspas seguidas lá dentro valem uma.
fn entre_aspas(molde: &[u16], mut i: usize) -> (Vec<u16>, usize) {
    let mut texto = Vec::new();
    i += 1;
    while let Some(&c) = molde.get(i) {
        i += 1;
        if c == ASPA {
            if molde.get(i) != Some(&ASPA) {
                break;
            }
            i += 1;
        }
        texto.push(c);
    }
    (texto, i)
}

fn com_zeros(valor: impl std::fmt::Display, algarismos: usize) -> Vec<u16> {
    format!("{valor:0>algarismos$}").encode_utf16().collect()
}

/// Números com letras hebraicas, sem os milhares.
fn em_hebraico(valor: i32) -> Vec<u16> {
    const LETRAS: [(i32, char); 22] = [
        (400, 'ת'),
        (300, 'ש'),
        (200, 'ר'),
        (100, 'ק'),
        (90, 'צ'),
        (80, 'פ'),
        (70, 'ע'),
        (60, 'ס'),
        (50, 'נ'),
        (40, 'מ'),
        (30, 'ל'),
        (20, 'כ'),
        (10, 'י'),
        (9, 'ט'),
        (8, 'ח'),
        (7, 'ז'),
        (6, 'ו'),
        (5, 'ה'),
        (4, 'ד'),
        (3, 'ג'),
        (2, 'ב'),
        (1, 'א'),
    ];
    let mut resto = valor % 1000;
    let mut texto = Vec::new();
    while resto > 0 {
        // O 15 e o 16 se escrevem 9 e 6, 9 e 7, para não formar um nome sagrado.
        let teto = if matches!(resto, 15 | 16) { 9 } else { resto };
        let Some((n, letra)) = LETRAS.iter().find(|(n, _)| *n <= teto) else {
            break;
        };
        texto.push(*letra as u16);
        resto -= n;
    }
    match texto.len() {
        0 => {}
        1 => texto.push(ASPA),
        n => texto.insert(n - 1, u16::from(b'"')),
    }
    texto
}

/// Escreve a data. Sem molde, vale o do idioma. O dia da semana do pedido não conta: ele sai da data.
pub fn data(
    idioma: &Idioma,
    molde: Option<&[u16]>,
    opcoes: u32,
    quando: &Momento,
) -> Option<Vec<u16>> {
    const CALENDARIO_OPCIONAL: u32 = 0x100b;
    let (ano, mes, dia) = (
        i32::from(quando.ano),
        i32::from(quando.mes),
        i32::from(quando.dia),
    );
    let existe = (1601..=30827).contains(&ano)
        && (1..=12).contains(&mes)
        && (1..=dias_do_mes(ano, mes)).contains(&dia);
    if !existe || molde.is_some_and(|m| m.len() > MAIOR) {
        return None;
    }
    let alternativo = (opcoes & CALENDARIO_ALTERNATIVO != 0)
        .then(|| idioma.numero(CALENDARIO_OPCIONAL))
        .flatten()
        .and_then(|n| idioma.calendario(n));
    let calendario = alternativo.or_else(|| idioma.calendarios().next())?;
    let data = converter(calendario.numero, ano, mes, dia)?;
    let do_idioma;
    let molde = match molde {
        Some(m) => m,
        None => {
            let tipo = match opcoes {
                o if o & DATA_LONGA != 0 => DATAS_LONGAS,
                o if o & DATA_ANO_E_MES != 0 => ANO_E_MES,
                _ => DATAS_CURTAS,
            };
            do_idioma = calendario.valor(tipo, false);
            &do_idioma
        }
    };
    let pecas = partir(molde, b"dMyg");
    let da_semana = dias(ano, mes, dia) % 7;
    let escrita = Escrita {
        calendario,
        data,
        da_semana: da_semana as u32,
        molde,
        pecas: &pecas,
    };
    let trechos = (0..pecas.len()).map(|i| escrita.trecho(i));
    Some(com_direcao(
        idioma,
        calendario.numero,
        opcoes,
        trechos.collect(),
    ))
}

/// Junta os trechos e, se for pedido, marca a direção do texto antes de cada um.
fn com_direcao(idioma: &Idioma, calendario: u8, opcoes: u32, trechos: Vec<Trecho>) -> Vec<u16> {
    const LEITURA: u32 = 0x70;
    const PARA_A_DIREITA: u16 = 0x200e;
    const PARA_A_ESQUERDA: u16 = 0x200f;
    let automatica = opcoes & DIRECAO_DO_TEXTO != 0;
    let base = idioma.nome_da_base();
    let lingua_hebraica = base == "he" || base.starts_with("he-");
    let hebraico = automatica && (lingua_hebraica || calendario == HEBRAICO);
    let marca = if opcoes & DA_DIREITA != 0 {
        Some(PARA_A_ESQUERDA)
    } else if opcoes & DA_ESQUERDA != 0 {
        Some(PARA_A_DIREITA)
    } else if !automatica {
        None
    } else if idioma.numero(LEITURA) == Some(1) && calendario != GREGORIANO_EM_INGLES && !hebraico {
        Some(PARA_A_ESQUERDA)
    } else {
        Some(PARA_A_DIREITA)
    };
    let mut texto = Vec::new();
    for trecho in trechos {
        texto.extend(marca.filter(|_| !trecho.solto));
        texto.extend(trecho.texto);
    }
    if !hebraico {
        return texto;
    }
    // Medido: em hebraico, a direção sai das letras do resultado, e todas as marcas mudam para ela, até as que já
    // vinham no molde. Sem letra hebraica, o calendário hebraico sozinho não mexe nas do molde.
    let tem_letra = texto.iter().any(|c| (0x590..0x600).contains(c));
    let marca = if tem_letra {
        PARA_A_ESQUERDA
    } else if lingua_hebraica && (calendario != HEBRAICO || !idioma.inventado()) {
        PARA_A_DIREITA
    } else {
        return texto;
    };
    for c in &mut texto {
        if matches!(*c, PARA_A_DIREITA | PARA_A_ESQUERDA) {
            *c = marca;
        }
    }
    texto
}

struct Trecho {
    texto: Vec<u16>,
    /// Não veio de um campo nem de aspas.
    solto: bool,
}

struct Escrita<'a> {
    calendario: &'static Calendario,
    data: Data,
    da_semana: u32,
    molde: &'a [u16],
    pecas: &'a [Peca],
}

impl Escrita<'_> {
    fn trecho(&self, i: usize) -> Trecho {
        let texto = match &self.pecas[i] {
            Peca::Solta(c) => {
                return Trecho {
                    texto: vec![*c],
                    solto: true,
                }
            }
            Peca::Aspas(texto) => texto.clone(),
            Peca::Campo(b'd', n, _) => self.dia(*n),
            Peca::Campo(b'M', n, _) => self.mes(*n, i),
            Peca::Campo(b'y', n, fim) => self.ano(*n, *fim),
            Peca::Campo(..) => {
                let mut eras = self.calendario.valores(ERAS, false);
                eras.nth(self.data.era).unwrap_or_default()
            }
        };
        Trecho {
            texto,
            solto: false,
        }
    }

    fn numero(&self, valor: i32, algarismos: usize) -> Vec<u16> {
        if self.calendario.numero == HEBRAICO {
            em_hebraico(valor)
        } else {
            com_zeros(valor, algarismos)
        }
    }

    fn dia(&self, n: usize) -> Vec<u16> {
        match n {
            1 | 2 => self.numero(self.data.dia, n),
            3 => self.calendario.valor(DIAS_CURTOS + self.da_semana, false),
            _ => self.calendario.valor(DIAS + self.da_semana, false),
        }
    }

    fn mes(&self, n: usize, i: usize) -> Vec<u16> {
        let primeiro = match n {
            1 | 2 => return self.numero(self.data.mes, n),
            3 => MESES_CURTOS,
            _ => MESES,
        };
        let tipo = primeiro + self.data.nome_do_mes;
        self.calendario.valor(tipo, self.ao_lado_do_dia(i))
    }

    /// O nome do mês vai para o genitivo se o campo anterior é o dia do mês, ou se é ele o próximo que não é
    /// outro mês.
    fn ao_lado_do_dia(&self, i: usize) -> bool {
        let campo = |p: &Peca| match p {
            Peca::Campo(letra, n, _) => Some((*letra, *n)),
            _ => None,
        };
        let antes = self.pecas[..i].iter().rev().find_map(campo);
        let mut depois = self.pecas[i + 1..].iter().filter_map(campo);
        let depois = depois.find(|(letra, _)| *letra != b'M');
        let dia = |c: Option<(u8, usize)>| matches!(c, Some((b'd', 1 | 2)));
        dia(antes) || dia(depois)
    }

    fn ano(&self, n: usize, fim: usize) -> Vec<u16> {
        const ANO: u16 = '年' as u16;
        const PRIMEIRO: u16 = '元' as u16;
        let ano = self.data.ano;
        match self.calendario.numero {
            HEBRAICO => em_hebraico(ano),
            JAPONES => {
                // O ano um de uma era tem nome próprio quando a palavra "ano" vem colada.
                let seguinte = match self.molde.get(fim) {
                    Some(&ASPA) => self.molde.get(fim + 1),
                    outro => outro,
                };
                if ano == 1 && seguinte == Some(&ANO) {
                    return vec![PRIMEIRO];
                }
                com_zeros(if n > 2 { ano } else { ano % 100 }, n.min(2))
            }
            _ if n > 2 => com_zeros(ano, 1),
            _ => com_zeros(ano % 100, n),
        }
    }
}

/// Escreve a hora. Sem molde, vale o do idioma.
pub fn hora(
    idioma: &Idioma,
    molde: Option<&[u16]>,
    opcoes: u32,
    quando: &Momento,
) -> Option<Vec<u16>> {
    // Medido: aceita o segundo 60.
    let existe = quando.hora < 24
        && quando.minuto < 60
        && quando.segundo <= 60
        && quando.milesimo < 1000
        && molde.is_none_or(|m| m.len() <= MAIOR);
    if !existe {
        return None;
    }
    let do_idioma;
    let molde = match molde {
        Some(m) => m,
        None => {
            let curta = opcoes & (SEM_MINUTOS | SEM_SEGUNDOS) != 0;
            do_idioma = idioma.horas(curta).next()?;
            &do_idioma
        }
    };
    Some(escrever_hora(idioma, molde, opcoes, quando))
}

fn escrever_hora(idioma: &Idioma, molde: &[u16], opcoes: u32, quando: &Momento) -> Vec<u16> {
    const LETRAS: &[u8] = b"hHmst";
    let mut texto = Escrito::default();
    // Onde acabou o último campo, escrito ou não, no texto e no molde.
    let mut marca = (0, 0);
    let mut i = 0;
    let em = |i: usize| molde.get(i).and_then(|c| u8::try_from(*c).ok());
    while let Some(&c) = molde.get(i) {
        if c == ASPA {
            let (trecho, fim) = entre_aspas(molde, i);
            texto.extend(trecho);
            i = fim;
            continue;
        }
        let Some(&letra) = LETRAS.iter().find(|l| u16::from(**l) == c) else {
            texto.extend([c]);
            i += 1;
            continue;
        };
        let comeco = i;
        let n = repetidas(molde, i);
        i += n;
        let tirar = letra == b'm' && opcoes & SEM_MINUTOS != 0
            || letra == b's' && opcoes & (SEM_MINUTOS | SEM_SEGUNDOS) != 0;
        if tirar {
            // Do que separava este campo do anterior só fica o que estava entre aspas; do que o separa do próximo,
            // só os espaços, e só se ainda vier algo. Medido: se logo depois dele vem uma aspa, o Windows olha uma
            // letra sim, outra não.
            texto.truncate(marca.0);
            texto.extend(so_entre_aspas(molde, marca.1, comeco));
            marca = (texto.len(), i);
            let passo = if em(i) == Some(b'\'') { 2 } else { 1 };
            i += passo - 1;
            let para: &[u8] = if letra == b'm' { b"hHt" } else { b"hHmt" };
            while i < molde.len() && !em(i).is_some_and(|c| para.contains(&c)) {
                if em(i) == Some(b' ') {
                    texto.0.push((u16::from(b' '), true));
                }
                i += passo;
            }
            continue;
        }
        if letra == b't' && opcoes & SEM_MARCADOR != 0 {
            texto.truncate(marca.0);
            marca = (texto.len(), i);
            while i < molde.len() && !em(i).is_some_and(|c| b"hHms".contains(&c)) {
                i += 1;
            }
            continue;
        }
        if letra == b't' {
            let marcador = marcador(idioma, n, quando.hora >= 12);
            // Medido: num idioma sem marcador, ele leva junto o que o separava do campo anterior.
            if marcador.is_empty() {
                texto.truncate(marca.0);
            }
            texto.extend(marcador);
        } else {
            let doze = letra == b'h' && opcoes & DE_24_HORAS == 0;
            let valor = match letra {
                b'm' => quando.minuto,
                b's' => quando.segundo,
                _ if doze && quando.hora.is_multiple_of(12) => 12,
                _ if doze => quando.hora % 12,
                _ => quando.hora,
            };
            texto.extend(com_zeros(valor, n.min(2)));
        }
        marca = (texto.len(), i);
    }
    texto.pronto()
}

/// O texto da hora. Os espaços marcados só ficam se vier algo depois deles.
#[derive(Default)]
struct Escrito(Vec<(u16, bool)>);

impl Escrito {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn truncate(&mut self, n: usize) {
        self.0.truncate(n);
    }
    fn extend(&mut self, texto: impl IntoIterator<Item = u16>) {
        self.0.extend(texto.into_iter().map(|c| (c, false)));
    }
    fn pronto(self) -> Vec<u16> {
        let fim = self.0.iter().rposition(|(_, espera)| !espera);
        let certos = self.0.into_iter().take(fim.map_or(0, |i| i + 1));
        certos.map(|(c, _)| c).collect()
    }
}

/// O que está entre aspas de um campo a outro. Se a aspa não fecha antes do segundo, ele também entra. Duas
/// aspas coladas não valem uma aqui.
fn so_entre_aspas(molde: &[u16], mut i: usize, ate: usize) -> Vec<u16> {
    let mut texto = Vec::new();
    let fim = ate + repetidas(molde, ate);
    while i < ate {
        if molde[i] == ASPA {
            let dentro = molde[i + 1..fim].iter().take_while(|c| **c != ASPA);
            let antes = texto.len();
            texto.extend(dentro);
            i += 1 + texto.len() - antes;
        }
        i += 1;
    }
    texto
}

/// Antes ou depois do meio-dia: inteiro, só a primeira letra ou, com três letras no molde, o mais curto.
fn marcador(idioma: &Idioma, n: usize, tarde: bool) -> Vec<u16> {
    let (inteiro, curto) = if tarde { (0x29, 0x7f) } else { (0x28, 0x7e) };
    let tipo = if n == 3 { curto } else { inteiro };
    let mut texto = idioma.dado(tipo, false, Tela::Ingles).unwrap_or_default();
    if n == 1 {
        texto.truncate(1);
    }
    texto
}

/// Escreve uma duração, em centenas de nanossegundos. O maior campo do molde leva tudo; os outros, o que sobra.
pub fn duracao(idioma: &Idioma, molde: Option<&[u16]>, quanto: u64) -> Vec<u16> {
    const DURACAO: u32 = 0x5d;
    const SEGUNDO: u64 = 10_000_000;
    let do_idioma;
    let molde = match molde {
        Some(m) => m,
        None => {
            do_idioma = idioma
                .dado(DURACAO, false, Tela::Ingles)
                .unwrap_or_default();
            &do_idioma
        }
    };
    let pecas = partir(molde, DAS_DURACOES);
    let campo = |p: &Peca| match p {
        Peca::Campo(letra, ..) => Some(letra.to_ascii_lowercase()),
        _ => None,
    };
    let tem = |quais: &[u8]| {
        let mut campos = pecas.iter().filter_map(campo);
        campos.any(|c| quais.contains(&c))
    };
    let resto = |valor: u64, maiores: &[u8], cabe: u64| {
        if tem(maiores) {
            valor % cabe
        } else {
            valor
        }
    };
    let segundos = quanto / SEGUNDO;
    let mut texto = Vec::new();
    for peca in &pecas {
        let (letra, n) = match peca {
            Peca::Solta(c) => {
                texto.push(*c);
                continue;
            }
            Peca::Aspas(t) => {
                texto.extend(t);
                continue;
            }
            Peca::Campo(letra, n, _) => (*letra, *n),
        };
        texto.extend(match letra {
            b'd' => com_zeros(segundos / 86400, n),
            b'h' | b'H' => com_zeros(resto(segundos / 3600, b"d", 24), n),
            b'm' => com_zeros(resto(segundos / 60, b"dh", 60), n),
            b's' => com_zeros(resto(segundos, b"dhm", 60), n),
            _ => {
                // Até nove algarismos depois da vírgula, dos quais só sete contam.
                let n = n.min(9) as u32;
                let nanos = u128::from(resto(quanto, b"dhms", SEGUNDO)) * 100;
                com_zeros(nanos / 10u128.pow(9 - n), n as usize)
            }
        });
    }
    texto
}

/// Como escrever um número.
pub struct Numero {
    pub casas: u32,
    pub zero_na_frente: u32,
    /// Tamanho dos grupos, um por algarismo; o último se repete, a não ser que seja zero.
    pub grupos: u32,
    pub decimal: Vec<u16>,
    pub milhar: Vec<u16>,
    pub negativo: u32,
}

pub struct Moeda {
    pub numero: Numero,
    pub positivo: u32,
    pub simbolo: Vec<u16>,
}

fn sem_algarismos(texto: &[u16], maior: usize) -> bool {
    let algarismo = |c: &u16| (u16::from(b'0')..=u16::from(b'9')).contains(c);
    texto.len() <= maior && !texto.iter().any(algarismo)
}

impl Numero {
    fn vale(&self, negativos: u32) -> bool {
        self.casas <= 9
            && self.zero_na_frente <= 1
            && self.grupos <= 9999
            && self.negativo < negativos
            && sem_algarismos(&self.decimal, 3)
            && sem_algarismos(&self.milhar, 3)
            && !(self.decimal.is_empty() && self.casas > 0)
    }

    pub fn do_idioma(idioma: &Idioma) -> Option<Self> {
        Self::com_dados(idioma, [0x11, 0x10, 0xe, 0xf, 0x1010])
    }

    /// Casas, grupos, sinal decimal, sinal de milhar e jeito do negativo.
    fn com_dados(idioma: &Idioma, tipos: [u32; 5]) -> Option<Self> {
        const ZERO_NA_FRENTE: u32 = 0x12;
        let texto = |tipo| idioma.dado(tipo, false, Tela::Ingles);
        // "3;2;0" é 32: o zero do fim diz que o último se repete.
        let grupos = String::from_utf16_lossy(&texto(tipos[1])?);
        let grupos = match grupos.strip_suffix(";0") {
            Some(g) => g.replace(';', ""),
            None => format!("{}0", grupos.replace(';', "")),
        };
        Some(Self {
            casas: idioma.numero(tipos[0])?,
            zero_na_frente: idioma.numero(ZERO_NA_FRENTE)?,
            grupos: grupos.parse().ok()?,
            decimal: texto(tipos[2])?,
            milhar: texto(tipos[3])?,
            negativo: idioma.numero(tipos[4])?,
        })
    }
}

impl Moeda {
    pub fn do_idioma(idioma: &Idioma) -> Option<Self> {
        Some(Self {
            numero: Numero::com_dados(idioma, [0x19, 0x18, 0x16, 0x17, 0x1c])?,
            positivo: idioma.numero(0x1b)?,
            simbolo: idioma.simbolo_da_moeda()?,
        })
    }
}

/// O valor sem sinal, já escrito, e se é negativo. O valor vem como texto: sinal, algarismos e um ponto.
fn arrumar(valor: &[u16], como: &Numero) -> Option<(bool, Vec<u16>)> {
    let valor = String::from_utf16(valor).ok()?;
    let (negativo, valor) = match valor.strip_prefix('-') {
        Some(resto) => (true, resto),
        None => (false, valor.as_str()),
    };
    let (inteiro, fracao) = valor.split_once('.').unwrap_or((valor, ""));
    if !inteiro
        .bytes()
        .chain(fracao.bytes())
        .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let casas = como.casas as usize;
    let inteiro = inteiro.trim_start_matches('0');
    let mut algarismos: Vec<u8> = inteiro.bytes().collect();
    algarismos.extend(fracao.bytes().chain(std::iter::repeat(b'0')).take(casas));
    if fracao.as_bytes().get(casas).is_some_and(|b| *b >= b'5') {
        let mut i = algarismos.len();
        loop {
            if i == 0 {
                algarismos.insert(0, b'1');
                break;
            }
            i -= 1;
            if algarismos[i] != b'9' {
                algarismos[i] += 1;
                break;
            }
            algarismos[i] = b'0';
        }
    }
    let cresceu = algarismos.len() > inteiro.len() + casas;
    let nada = algarismos.iter().all(|b| *b == b'0');
    let (inteiro, fracao) = algarismos.split_at(algarismos.len() - casas);
    let mut texto = agrupar(inteiro, como, cresceu);
    if inteiro.is_empty() && (como.zero_na_frente == 1 || casas == 0) {
        texto.push(u16::from(b'0'));
    }
    if casas > 0 {
        texto.extend(&como.decimal);
        texto.extend(fracao.iter().map(|b| u16::from(*b)));
    }
    Some((negativo && !nada, texto))
}

/// `cresceu` quando o arredondamento criou o primeiro algarismo.
fn agrupar(inteiro: &[u8], como: &Numero, cresceu: bool) -> Vec<u16> {
    let tamanhos: Vec<usize> = como
        .grupos
        .to_string()
        .bytes()
        .map(|b| usize::from(b - b'0'))
        .collect();
    let mut grupos = Vec::new();
    let mut resto = inteiro;
    let mut i = 0;
    while !resto.is_empty() {
        let ultimo = i + 1 >= tamanhos.len();
        let tamanho = tamanhos[i.min(tamanhos.len() - 1)];
        let corte = if ultimo && tamanho == 0 {
            0
        } else {
            resto.len().saturating_sub(tamanho)
        };
        grupos.push(&resto[corte..]);
        resto = &resto[..corte];
        i += 1;
    }
    if cresceu {
        // Medido: o algarismo novo ganha um separador só, mesmo com grupos vazios antes dele.
        if let Some(novo) = grupos.pop_if(|g| g.len() == 1) {
            while grupos.pop_if(|g| g.is_empty()).is_some() {}
            grupos.push(novo);
        }
    }
    let mut texto = Vec::new();
    for (i, grupo) in grupos.iter().rev().enumerate() {
        if i > 0 {
            texto.extend(&como.milhar);
        }
        texto.extend(grupo.iter().map(|b| u16::from(*b)));
    }
    texto
}

/// Troca `1` pelo valor e `$` pela moeda.
fn preencher(jeito: &str, valor: &[u16], moeda: &[u16]) -> Vec<u16> {
    let mut texto = Vec::new();
    for c in jeito.encode_utf16() {
        match u8::try_from(c) {
            Ok(b'1') => texto.extend(valor),
            Ok(b'$') => texto.extend(moeda),
            _ => texto.push(c),
        }
    }
    texto
}

pub fn numero(valor: &[u16], como: &Numero) -> Option<Vec<u16>> {
    const NEGATIVOS: [&str; 5] = ["(1)", "-1", "- 1", "1-", "1 -"];
    if !como.vale(NEGATIVOS.len() as u32) {
        return None;
    }
    let (negativo, valor) = arrumar(valor, como)?;
    let jeito = if negativo {
        NEGATIVOS[como.negativo as usize]
    } else {
        "1"
    };
    Some(preencher(jeito, &valor, &[]))
}

pub fn moeda(valor: &[u16], como: &Moeda) -> Option<Vec<u16>> {
    const POSITIVOS: [&str; 4] = ["$1", "1$", "$ 1", "1 $"];
    const NEGATIVOS: [&str; 16] = [
        "($1)", "-$1", "$-1", "$1-", "(1$)", "-1$", "1-$", "1$-", "-1 $", "-$ 1", "1 $-", "$ 1-",
        "$ -1", "1- $", "($ 1)", "(1 $)",
    ];
    let positivo = POSITIVOS.get(como.positivo as usize)?;
    if !como.numero.vale(NEGATIVOS.len() as u32) || !sem_algarismos(&como.simbolo, 12) {
        return None;
    }
    let (negativo, valor) = arrumar(valor, &como.numero)?;
    let jeito = if negativo {
        NEGATIVOS[como.numero.negativo as usize]
    } else {
        positivo
    };
    Some(preencher(jeito, &valor, &como.simbolo))
}

#[cfg(test)]
mod testes {
    use super::super::idiomas::idiomas;
    use super::*;

    const QUANDO: Momento = Momento {
        ano: 2026,
        mes: 12,
        dia: 4,
        hora: 15,
        minuto: 7,
        segundo: 9,
        milesimo: 45,
    };

    fn largo(texto: &str) -> Vec<u16> {
        texto.encode_utf16().collect()
    }

    type Escreve = fn(&Idioma, Option<&[u16]>, u32, &Momento) -> Option<Vec<u16>>;

    fn com(escreve: Escreve, nome: &str, molde: Option<&str>, opcoes: u32) -> String {
        let molde = molde.map(largo);
        let texto = escreve(&idiomas().do_nome(nome), molde.as_deref(), opcoes, &QUANDO);
        String::from_utf16(&texto.unwrap()).unwrap()
    }

    #[test]
    fn datas() {
        assert_eq!(com(data, "pt-BR", None, 0), "04/12/2026");
        assert_eq!(
            com(data, "pt-BR", None, 2),
            "sexta-feira, 4 de dezembro de 2026"
        );
        assert_eq!(com(data, "ja-JP", None, 4), "令和8年12月4日");
        assert_eq!(com(data, "he-IL", None, 4), "כ\"ד כסלו תשפ\"ז");
        assert_eq!(com(data, "ru-RU", Some("MMMM M d"), 0), "декабря 12 4");
        assert_eq!(com(data, "ru-RU", Some("MMMM y d"), 0), "Декабрь 26 4");
    }

    #[test]
    fn horas() {
        assert_eq!(com(hora, "en-US", None, 0), "3:07:09 PM");
        assert_eq!(
            com(hora, "en-US", Some("h 'a' mm 'b' ss 'c' tt 'd'"), 1),
            "3a    PM d"
        );
        assert_eq!(
            com(hora, "en-US", Some("h 'a' mm 'b' ss 'c' tt 'd'"), 2),
            "3 a 07b  PM d"
        );
        assert_eq!(com(hora, "en-US", Some("tt h:mm:ss"), 4), "3:07:09");
        assert_eq!(com(hora, "en-US", Some("s'' "), 2), "");
    }

    #[test]
    fn duracoes() {
        let quanto = (39 * 3600 + 7 * 60 + 9) * 10_000_000 + 1_234_567;
        let com = |molde: &str| {
            let texto = duracao(&idiomas().do_nome("en-US"), Some(&largo(molde)), quanto);
            String::from_utf16(&texto).unwrap()
        };
        assert_eq!(com("d:hh:mm:ss.fff"), "1:15:07:09.123");
        assert_eq!(com("m:ss"), "2347:09");
        assert_eq!(com("fffffffffff"), "140829123456700");
        assert_eq!(com("s d"), "9 1");
    }

    #[test]
    fn numeros() {
        let com = |valor: &str, grupos, casas| {
            let como = Numero {
                casas,
                zero_na_frente: 1,
                grupos,
                decimal: largo("."),
                milhar: largo(","),
                negativo: 1,
            };
            numero(&largo(valor), &como).map(|t| String::from_utf16(&t).unwrap())
        };
        assert_eq!(com("-1234567.5", 32, 1).as_deref(), Some("-12,34,567.5"));
        assert_eq!(com("-1234567.5", 100, 1).as_deref(), Some("-123456,,7.5"));
        assert_eq!(com("-1234567.5", 0, 0).as_deref(), Some("-1234568"));
        assert_eq!(com("9.7", 100, 0).as_deref(), Some("1,0"));
        assert_eq!(com("999.995", 3, 2).as_deref(), Some("1,000.00"));
        assert_eq!(com("-0.004", 3, 2).as_deref(), Some("0.00"));
        assert_eq!(com("1e3", 3, 2), None);
        let real = Moeda::do_idioma(&idiomas().do_nome("pt-BR")).unwrap();
        let texto = moeda(&largo("-1234567.891"), &real).unwrap();
        assert_eq!(String::from_utf16(&texto).unwrap(), "-R$ 1.234.567,89");
    }
}
