//! Datas, fuso horário e relógios.

use crate::base::*;
use crate::costumes::{alargar_em, datas, estreitar_em, Datas};
use crate::descritores::encurtar;
use crate::sistema::variavel;
use crate::texto::*;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;
use core::ptr::{null, null_mut};

#[repr(C)]
#[derive(Clone, Copy)]
struct Fuso {
    diferenca: i32,
    nome: [u16; 32],
    muda: [u16; 8],
    extra: i32,
    nome_verao: [u16; 32],
    muda_verao: [u16; 8],
    extra_verao: i32,
}
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetSystemTimeAsFileTime(t: *mut u64);
    fn GetTimeZoneInformation(f: *mut Fuso) -> u32;
    fn GetLocalTime(t: *mut [u16; 8]);
    fn QueryPerformanceCounter(n: *mut i64) -> i32;
    fn QueryPerformanceFrequency(n: *mut i64) -> i32;
    fn Sleep(ms: u32);
}

pub type Data = [i32; 9];
const SEG: usize = 0;
const MIN: usize = 1;
const HORA: usize = 2;
const DIA: usize = 3;
const MES: usize = 4;
const ANO: usize = 5;
const SEMANA: usize = 6;
const DIA_ANO: usize = 7;
const VERAO: usize = 8;

const DIA_S: i64 = 86400;
const ULTIMO: i64 = 32_536_799_999;
const ULTIMO_UTC: i64 = ULTIMO + 14 * 3600;
const PRIMEIRO_UTC: i64 = -12 * 3600;

fn bissexto(a: i64) -> bool {
    a % 4 == 0 && a % 100 != 0 || a % 400 == 0
}
/// Dias entre 1970 e o primeiro dia do mês (0 a 11) do ano.
fn dias(a: i64, m: i64) -> i64 {
    let antes = a - 1;
    let mut d = antes * 365 + antes / 4 - antes / 100 + antes / 400 - 719_162;
    for k in 0..m {
        d += do_mes(a, k)
    }
    d
}
fn do_mes(a: i64, m: i64) -> i64 {
    [
        31,
        28 + bissexto(a) as i64,
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ][m as usize]
}

fn separar(t: i64) -> Data {
    let d = t.div_euclid(DIA_S);
    let s = t.rem_euclid(DIA_S);
    let mut a = 1970 + d.div_euclid(366);
    while dias(a + 1, 0) <= d {
        a += 1
    }
    let no_ano = d - dias(a, 0);
    let mut m = 0;
    let mut r = no_ano;
    while r >= do_mes(a, m) {
        r -= do_mes(a, m);
        m += 1
    }
    [
        s % 60,
        s / 60 % 60,
        s / 3600,
        r + 1,
        m,
        a - 1900,
        (d + 4).rem_euclid(7),
        no_ano,
        0,
    ]
    .map(|v| v as i32)
}
/// O contrário de `separar`, aceitando valores fora da faixa.
fn juntar(d: &Data) -> Option<i64> {
    let d = d.map(|v| v as i64);
    let a = d[ANO] + d[MES].div_euclid(12);
    if !(69..=1101).contains(&a) || !(69..=1102).contains(&d[ANO]) {
        return None;
    }
    Some(
        (dias(1900 + a, d[MES].rem_euclid(12)) + d[DIA] - 1) * DIA_S
            + d[HORA] * 3600
            + d[MIN] * 60
            + d[SEG],
    )
}

struct Local {
    pronto: bool,
    fuso: i32,
    verao: i32,
    extra: i32,
    nomes: [Vec<u16>; 2],
    /// Datas de mudança do sistema. Sem elas, valem as regras dos Estados Unidos.
    regras: Option<[[u16; 8]; 2]>,
    de: Option<Vec<u16>>,
}
static LOCAL: Global<Local> = Global::new(Local {
    pronto: false,
    fuso: 8 * 3600,
    verao: 1,
    extra: -3600,
    nomes: [Vec::new(), Vec::new()],
    regras: None,
    de: None,
});
static TRAVA: Trava = Trava::new();
static NOMES: Global<[[u8; 64]; 2]> = Global::new([[0; 64]; 2]);
static PONTEIROS: Global<[usize; 2]> = Global::new([0; 2]);

unsafe fn acertar(sempre: bool) {
    let _p = TRAVA.prender();
    let l = &mut *LOCAL.p();
    if l.pronto && !sempre {
        return;
    }
    l.pronto = true;
    let tz = variavel("TZ").filter(|v| !v.is_empty());
    if tz.is_some() && tz == l.de {
        return;
    }
    l.regras = None;
    if let Some(v) = &tz {
        let letra = |i: usize| v.get(i).copied().unwrap_or(0);
        let mut i = v.len().min(3);
        l.nomes[0] = v[..i].to_vec();
        let menos = letra(i) == 45;
        if menos || letra(i) == 43 {
            i += 1
        }
        let mut n = [0i32; 3];
        for (k, x) in n.iter_mut().enumerate() {
            if k > 0 {
                if letra(i) != 58 {
                    break;
                }
                i += 1
            }
            while (48..58).contains(&letra(i)) {
                *x = x.wrapping_mul(10) + letra(i) as i32 - 48;
                i += 1
            }
        }
        l.fuso = n[0] * 3600 + n[1] * 60 + n[2];
        if menos {
            l.fuso = -l.fuso
        }
        l.nomes[1] = v[i..].iter().take(3).copied().collect();
        l.verao = !l.nomes[1].is_empty() as i32;
    } else {
        let mut f: Fuso = core::mem::zeroed();
        if GetTimeZoneInformation(&mut f) != u32::MAX {
            l.fuso = f.diferenca * 60;
            if f.muda[1] != 0 {
                l.fuso += f.extra * 60
            }
            l.verao = 0;
            l.extra = 0;
            if f.muda_verao[1] != 0 && f.extra_verao != 0 {
                l.verao = 1;
                l.extra = (f.extra_verao - f.extra) * 60;
                l.regras = Some([f.muda_verao, f.muda]);
            }
            l.nomes = [f.nome, f.nome_verao]
                .map(|n| n.iter().take_while(|c| **c != 0).copied().collect());
        }
    }
    l.de = tz;
    for i in 0..2 {
        let mut z = l.nomes[i].clone();
        z.push(0);
        let c = encurtar(z.as_ptr());
        let d = &mut (*NOMES.p())[i];
        *d = [0; 64];
        let n = c.len().min(63);
        d[..n].copy_from_slice(&c[..n]);
        (*PONTEIROS.p())[i] = d.as_ptr() as usize;
    }
}

/// Instante da mudança, em segundos desde o começo do ano, no horário normal.
fn mudanca(r: &[u16; 8], ano: i64) -> i64 {
    let [a, m, semana, dia, h, min, s, _] = r.map(|v| v as i64);
    let hora = h * 3600 + min * 60 + s;
    let comeco = dias(ano, m - 1);
    let d = if a != 0 {
        dia - 1
    } else {
        let primeiro = (comeco + 4).rem_euclid(7);
        let mut d = (semana - primeiro).rem_euclid(7) + 7 * (dia - 1);
        while d >= do_mes(ano, m - 1) {
            d -= 7
        }
        d
    };
    (comeco + d - dias(ano, 0)) * DIA_S + hora
}
/// Se a data, em horário normal, cai no horário de verão.
unsafe fn no_verao(d: &Data) -> bool {
    let l = &*LOCAL.p();
    if l.verao == 0 {
        return false;
    }
    let ano = d[ANO] as i64 + 1900;
    let (r, ajuste) = match &l.regras {
        Some(r) => (*r, l.extra as i64),
        None if ano >= 2007 => (
            [[0, 3, 0, 2, 2, 0, 0, 0], [0, 11, 0, 1, 2, 0, 0, 0]],
            l.extra as i64,
        ),
        None => (
            [[0, 4, 0, 1, 2, 0, 0, 0], [0, 10, 0, 5, 2, 0, 0, 0]],
            l.extra as i64,
        ),
    };
    let (entra, sai) = (mudanca(&r[0], ano), mudanca(&r[1], ano) + ajuste);
    let t = d[DIA_ANO] as i64 * DIA_S + d[HORA] as i64 * 3600 + d[MIN] as i64 * 60 + d[SEG] as i64;
    if entra < sai {
        t >= entra && t < sai
    } else {
        !(t >= sai && t < entra)
    }
}
unsafe fn local(t: i64) -> Data {
    acertar(false);
    let l = &*LOCAL.p();
    let mut d = separar(t - l.fuso as i64);
    if no_verao(&d) {
        d = separar(t - l.fuso as i64 - l.extra as i64);
        d[VERAO] = 1
    }
    d
}
/// Mesmo em erro, o mês volta para a faixa de 0 a 11.
fn mes_certo(p: &mut Data) {
    if (69..=1102).contains(&p[ANO]) {
        p[MES] = p[MES].rem_euclid(12)
    }
}
unsafe fn de_local(p: *mut Data) -> i64 {
    exigir!(!p.is_null(), -1);
    let Some(t) = juntar(&*p) else {
        mes_certo(&mut *p);
        anotar(EINVAL);
        return -1;
    };
    acertar(false);
    let mut v = t + (*LOCAL.p()).fuso as i64;
    let verao = if (*p)[VERAO] < 0 {
        let d = separar(t);
        no_verao(&d)
    } else {
        (*p)[VERAO] > 0
    };
    if verao {
        v += (*LOCAL.p()).extra as i64
    }
    if !(0..=ULTIMO).contains(&v) {
        mes_certo(&mut *p);
        anotar(EINVAL);
        return -1;
    }
    *p = local(v);
    v
}
unsafe fn de_utc(p: *mut Data) -> i64 {
    exigir!(!p.is_null(), -1);
    match juntar(&*p) {
        Some(t) if (0..=ULTIMO).contains(&t) => {
            *p = separar(t);
            t
        }
        _ => {
            mes_certo(&mut *p);
            anotar(EINVAL);
            -1
        }
    }
}

const DIAS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const MESES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Semana do padrão ISO 8601 e o ano dela, só pelo dia do ano e o da semana.
fn semana_iso(d: &Data) -> (i64, i64) {
    let ano = d[ANO] as i64 + 1900;
    let dias = |a: i64| 365 + bissexto(a) as i64;
    // O dia do ano em que a semana começa.
    let segunda = d[DIA_ANO] as i64 - (d[SEMANA] as i64 + 6) % 7;
    let n = |segunda: i64| (segunda + 10) / 7;
    if segunda < -3 {
        (ano - 1, n(segunda + dias(ano - 1)))
    } else if (dias(ano) - 3..dias(ano)).contains(&segunda) {
        (ano + 1, 1)
    } else {
        (ano, n(segunda))
    }
}

/// Texto da data, com espaço contado. Letras entram enquanto couberem; números com zeros à
/// esquerda, só inteiros; os sem zeros perdem os algarismos da frente que não cabem.
struct Saida(Vec<u16>, usize);
impl Saida {
    fn unidades(&mut self, t: &[u16]) {
        let n = (self.1 - self.0.len()).min(t.len());
        self.0.extend(&t[..n])
    }
    fn texto(&mut self, t: &str) {
        for c in t.encode_utf16() {
            self.unidades(&[c])
        }
    }
    fn cheia(&self) -> bool {
        self.0.len() >= self.1
    }
    fn cabem(&self, n: usize) -> Option<()> {
        (self.1 - self.0.len() > n).then_some(())
    }
    fn numero(&mut self, v: i32, casas: usize, solto: bool) -> Option<()> {
        let mut t = String::new();
        let _ = if solto {
            write!(t, "{v}")
        } else {
            write!(t, "{v:0casas$}")
        };
        if solto {
            self.cabem(1)?;
            let livre = (self.1 - self.0.len()).saturating_sub(1);
            self.texto(&t[t.len().saturating_sub(livre)..]);
        } else {
            self.cabem(t.len())?;
            self.texto(&t)
        }
        Some(())
    }
}
/// Uma conversão de `strftime`. `None` é valor ou letra inválidos.
unsafe fn conversao(t: &mut Saida, c: u16, simples: bool, d: &Data) -> Option<()> {
    let faixa = |i: usize, a: i32, b: i32| {
        if (a..=b).contains(&d[i]) {
            Some(d[i])
        } else {
            invalido(EINVAL);
            None
        }
    };
    if let Some(l) = datas() {
        match u8::try_from(c).unwrap_or(0) {
            b'a' => t.unidades(&l.dias_curtos[faixa(SEMANA, 0, 6)? as usize]),
            b'A' => t.unidades(&l.dias[faixa(SEMANA, 0, 6)? as usize]),
            b'b' | b'h' => t.unidades(&l.meses_curtos[faixa(MES, 0, 11)? as usize]),
            b'B' => t.unidades(&l.meses[faixa(MES, 0, 11)? as usize]),
            b'p' => t.unidades(&l.metades[(faixa(HORA, 0, 23)? > 11) as usize]),
            b'x' if simples => do_idioma(t, l, &l.longa, false, d)?,
            b'x' => do_idioma(t, l, &l.curta, false, d)?,
            b'X' | b'r' => do_idioma(t, l, &l.hora, true, d)?,
            b'c' => {
                conversao(t, b'x' as u16, simples, d)?;
                t.texto(" ");
                do_idioma(t, l, &l.hora, true, d)?
            }
            _ => return conversao_comum(t, c, simples, d),
        }
        return Some(());
    }
    conversao_comum(t, c, simples, d)
}
/// Uma data ou hora nos modelos da `kernel32`, como `dd/MM/yyyy`.
unsafe fn do_idioma(t: &mut Saida, l: &Datas, m: &[u16], e_hora: bool, d: &Data) -> Option<()> {
    // Depois de encher, os valores que faltam nem são conferidos.
    if t.cheia() {
        return Some(());
    }
    if let Some(v) = l.em_outro_calendario(m, e_hora, d) {
        t.unidades(&v);
        return Some(());
    }
    let mut i = 0;
    while i < m.len() && !t.cheia() {
        let c = m[i];
        if c == b'\'' as u16 {
            let n = m[i + 1..].iter().position(|x| *x == c);
            let fim = n.map_or(m.len(), |n| i + 1 + n);
            t.unidades(&m[i + 1..fim]);
            i = fim + 1;
            continue;
        }
        let n = m[i..].iter().take_while(|x| **x == c).count();
        // Aqui a metade do dia sai mesmo com hora impossível.
        if c == b't' as u16 && n == 2 {
            t.unidades(&l.metades[(d[HORA] > 11) as usize]);
            i += n;
            continue;
        }
        let (letra, simples) = match (u8::try_from(c).unwrap_or(0), n) {
            (b'd', 1 | 2) => (b'd', n == 1),
            (b'd', 3) => (b'a', false),
            (b'd', 4) => (b'A', false),
            (b'M', 1 | 2) => (b'm', n == 1),
            (b'M', 3) => (b'b', false),
            (b'M', 4) => (b'B', false),
            (b'y', 2) => (b'y', false),
            (b'y', 4) => (b'Y', false),
            (b'h', 1 | 2) => (b'I', n == 1),
            (b'H', 1 | 2) => (b'H', n == 1),
            (b'm', 1 | 2) => (b'M', n == 1),
            (b's', 1 | 2) => (b'S', n == 1),
            // Nada do que sobra tem conversão; a era (`gg`) sai como está.
            _ => (0, false),
        };
        if letra != 0 {
            conversao(t, letra as u16, simples, d)?
        } else {
            t.unidades(&m[i..i + n])
        }
        i += n
    }
    Some(())
}
/// As conversões iguais em todo idioma, e as outras como são no "C".
unsafe fn conversao_comum(t: &mut Saida, c: u16, simples: bool, d: &Data) -> Option<()> {
    let faixa = |i: usize, a: i32, b: i32| {
        if (a..=b).contains(&d[i]) {
            Some(d[i])
        } else {
            invalido(EINVAL);
            None
        }
    };
    let par = |t: &mut Saida, v: i32| t.numero(v, 2, simples);
    let ano = d[ANO] as i64 + 1900;
    match u8::try_from(c).unwrap_or(0) {
        b'a' => t.texto(&DIAS[faixa(SEMANA, 0, 6)? as usize][..3]),
        b'A' => t.texto(DIAS[faixa(SEMANA, 0, 6)? as usize]),
        b'b' | b'h' => t.texto(&MESES[faixa(MES, 0, 11)? as usize][..3]),
        b'B' => t.texto(MESES[faixa(MES, 0, 11)? as usize]),
        b'c' if simples => {
            conversao(t, b'x' as u16, true, d)?;
            modelo(t, " %T", d)?
        }
        b'c' => modelo(t, "%a %b %e %T %Y", d)?,
        b'C' => {
            faixa(ANO, -1900, 8099)?;
            par(t, (ano / 100) as i32)?
        }
        b'd' => par(t, faixa(DIA, 1, 31)?)?,
        b'D' if simples => modelo(t, "%#m/%#d/%#y", d)?,
        b'D' => modelo(t, "%m/%d/%y", d)?,
        b'e' => {
            let v = faixa(DIA, 1, 31)?;
            if simples || v > 9 {
                t.numero(v, 2, simples)?
            } else {
                t.cabem(2)?;
                t.texto(" ");
                t.0.push(48 + v as u16)
            }
        }
        b'F' if simples => modelo(t, "%#Y-%#m-%#d", d)?,
        b'F' => modelo(t, "%Y-%m-%d", d)?,
        b'g' => {
            faixa(ANO, -1900, 8099)?;
            t.numero((semana_iso(d).0 % 100) as i32, 2, false)?
        }
        b'G' => {
            faixa(ANO, -1900, 8099)?;
            let a = semana_iso(d).0 as i32;
            // Observado: o ano -1 sai como `000/`, um a menos que o zero.
            if a < 0 {
                t.cabem(4)?;
                t.texto("000/")
            } else {
                t.numero(a, 4, false)?
            }
        }
        b'H' => par(t, faixa(HORA, 0, 23)?)?,
        b'I' => par(t, (faixa(HORA, 0, 23)? + 11) % 12 + 1)?,
        b'j' => {
            let v = faixa(DIA_ANO, 0, 365)? + 1;
            t.numero(v, 3, simples)?
        }
        b'm' => par(t, faixa(MES, 0, 11)? + 1)?,
        b'M' => par(t, faixa(MIN, 0, 59)?)?,
        b'n' => t.texto("\n"),
        b't' => t.texto("\t"),
        b'%' => t.texto("%"),
        b'p' => t.texto(if faixa(HORA, 0, 23)? < 12 { "AM" } else { "PM" }),
        b'r' if simples => modelo(t, "%#I:%#M:%#S %p", d)?,
        b'r' => modelo(t, "%I:%M:%S %p", d)?,
        b'R' if simples => modelo(t, "%#H:%#M", d)?,
        b'R' => modelo(t, "%H:%M", d)?,
        b'S' => par(t, faixa(SEG, 0, 60)?)?,
        b'T' if simples => modelo(t, "%#H:%#M:%#S", d)?,
        b'T' | b'X' => modelo(t, "%H:%M:%S", d)?,
        b'u' => t.numero((faixa(SEMANA, 0, 6)? + 6) % 7 + 1, 1, false)?,
        b'w' => t.numero(faixa(SEMANA, 0, 6)?, 1, false)?,
        b'U' => {
            let s = faixa(SEMANA, 0, 6)?;
            par(t, (faixa(DIA_ANO, 0, 365)? + 7 - s) / 7)?
        }
        b'W' => {
            let s = faixa(SEMANA, 0, 6)?;
            par(t, (faixa(DIA_ANO, 0, 365)? + 7 - (s + 6) % 7) / 7)?
        }
        b'V' => par(t, semana_iso(d).1 as i32)?,
        b'x' if simples => modelo(t, "%A, %B %d, %Y", d)?,
        b'x' => modelo(t, "%m/%d/%y", d)?,
        b'y' => {
            faixa(ANO, -1900, 8099)?;
            par(t, (ano % 100) as i32)?
        }
        b'Y' => {
            faixa(ANO, -1900, 8099)?;
            t.numero(ano as i32, 4, simples)?
        }
        b'z' => {
            acertar(false);
            let l = &*LOCAL.p();
            let f = -(l.fuso + if d[VERAO] > 0 { l.extra } else { 0 }) / 60;
            t.texto(if f < 0 { "-" } else { "+" });
            t.numero(f.abs() / 60, 2, false)?;
            t.numero(f.abs() % 60, 2, false)?
        }
        b'Z' => {
            acertar(false);
            t.unidades(&(&(*LOCAL.p()).nomes)[(d[VERAO] > 0) as usize])
        }
        _ => {
            invalido(EINVAL);
            return None;
        }
    }
    Some(())
}
unsafe fn modelo(t: &mut Saida, m: &str, d: &Data) -> Option<()> {
    let mut v = m.chars();
    while let Some(c) = v.next() {
        // Depois de encher, os valores que faltam nem são conferidos.
        if t.cheia() {
            break;
        }
        if c != '%' {
            t.texto(c.encode_utf8(&mut [0; 4]));
            continue;
        }
        let mut c = v.next().unwrap_or(' ');
        let simples = c == '#';
        if simples {
            c = v.next().unwrap_or(' ')
        }
        conversao(t, c as u16, simples, d)?;
    }
    Some(())
}
/// Escreve em `sai`. Devolve falso, com o erro anotado, se não deu.
unsafe fn formatar_data(m: &[u16], d: *const Data, sai: &mut Saida) -> bool {
    let mut i = 0;
    while i < m.len() && sai.0.len() < sai.1 {
        if m[i] != 37 {
            sai.0.push(m[i]);
            i += 1;
            continue;
        }
        i += 1;
        exigir!(!d.is_null(), false);
        let simples = m.get(i) == Some(&35);
        if simples {
            i += 1
        }
        // `E` e `O` pedem formas alternativas, que não existem.
        if matches!(m.get(i), Some(69 | 79)) {
            i += 1
        }
        (*eu()).errno = 0;
        if conversao(sai, m.get(i).copied().unwrap_or(0), simples, &*d).is_none() {
            if (*eu()).errno == 0 {
                anotar(ERANGE)
            }
            return false;
        }
        i += 1;
    }
    if sai.0.len() >= sai.1 {
        anotar(ERANGE);
        return false;
    }
    true
}
unsafe fn data_em_texto<T: Letra>(p: *mut T, cabe: usize, m: &[u16], d: *const Data) -> usize {
    exigir!(!p.is_null() && cabe > 0, 0);
    *p = T::de(0);
    let mut v = Saida(Vec::new(), cabe);
    let antes = (*eu()).errno;
    let certo = formatar_data(m, d, &mut v);
    if certo {
        (*eu()).errno = antes
    }
    let mut v = v.0;
    if !certo && size_of::<T>() == 1 {
        return 0;
    }
    if certo {
        v.push(0)
    } else if let Some(c) = v.first_mut() {
        *c = 0
    }
    let v: Vec<T> = if size_of::<T>() == 2 {
        v.iter().map(|c| T::de(*c)).collect()
    } else {
        estreitar_em(datas().map_or(0, |l| l.pagina), &v)
            .iter()
            .map(|c| T::de(*c as u16))
            .collect()
    };
    if v.len() > cabe {
        anotar(ERANGE);
        return 0;
    }
    core::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len());
    if certo {
        v.len() - 1
    } else {
        0
    }
}

/// `Tue Jan  2 03:04:05 2024` e a quebra de linha.
unsafe fn texto_fixo<T: Letra>(p: *mut T, cabe: usize, d: *const Data) -> i32 {
    exigir!(!p.is_null() && cabe > 0, EINVAL);
    *p = T::de(0);
    exigir!(cabe >= 26, EINVAL);
    exigir!(!d.is_null(), EINVAL);
    let d = &*d;
    exigir!(d[ANO] >= 0, EINVAL);
    exigir!(
        (0..12).contains(&d[MES])
            && (0..24).contains(&d[HORA])
            && (0..60).contains(&d[MIN])
            && (0..=60).contains(&d[SEG])
            && (0..7).contains(&d[SEMANA]),
        EINVAL
    );
    let ano = d[ANO] as i64 + 1900;
    exigir!(
        (1..=do_mes(ano, d[MES] as i64) as i32).contains(&d[DIA]),
        EINVAL
    );
    let mut t = String::new();
    let _ = write!(
        t,
        "{} {} {:2} {:02}:{:02}:{:02} ",
        &DIAS[d[SEMANA] as usize][..3],
        &MESES[d[MES] as usize][..3],
        d[DIA],
        d[HORA],
        d[MIN],
        d[SEG]
    );
    t.push((48 + (ano / 1000) as u8) as char);
    let _ = write!(t, "{:03}\n\0", ano % 1000);
    for (i, c) in t.bytes().enumerate() {
        *p.add(i) = T::de(c as u16)
    }
    0
}
unsafe fn agora() -> i64 {
    let mut t = 0;
    GetSystemTimeAsFileTime(&mut t);
    (t - 116_444_736_000_000_000) as i64
}
static PARTIDA: Global<i64> = Global::new(0);
static FREQUENCIA: Global<i64> = Global::new(1);
pub unsafe fn iniciar() {
    QueryPerformanceCounter(PARTIDA.p());
    QueryPerformanceFrequency(FREQUENCIA.p());
}

unsafe fn preencher(r: *mut Data, t: Option<i64>, utc: bool) -> i32 {
    if !r.is_null() {
        *r = [-1; 9]
    }
    exigir!(!r.is_null() && t.is_some(), EINVAL);
    let t = t.unwrap_or(0);
    let faixa = if utc {
        PRIMEIRO_UTC..=ULTIMO_UTC
    } else {
        0..=ULTIMO
    };
    if !faixa.contains(&t) {
        anotar(EINVAL);
        return EINVAL;
    }
    *r = if utc {
        let mut d = separar(t);
        d[SEMANA] = ((t / DIA_S + 4) % 7) as i32;
        d
    } else {
        local(t)
    };
    0
}
unsafe fn valor<T: Copy + Into<i64>>(t: *const T) -> Option<i64> {
    if t.is_null() {
        None
    } else {
        Some((*t).into())
    }
}
unsafe fn na_thread(t: Option<i64>, utc: bool) -> *mut Data {
    let r = &raw mut (*eu()).data;
    if preencher(r, t, utc) == 0 {
        r
    } else {
        null_mut()
    }
}
unsafe fn ctime<T: Letra>(p: *mut T, cabe: usize, t: Option<i64>) -> i32 {
    exigir!(!p.is_null() && cabe > 0, EINVAL);
    *p = T::de(0);
    exigir!(cabe >= 26 && t.is_some(), EINVAL);
    let mut d = [0; 9];
    let r = preencher(&mut d, t, false);
    if r != 0 {
        return r;
    }
    texto_fixo(p, cabe, &d)
}
unsafe fn hora_data<T: Letra>(p: *mut T, cabe: usize, hora: bool) -> i32 {
    exigir!(!p.is_null() && cabe > 0, EINVAL);
    if cabe < 9 {
        *p = T::de(0);
        invalido(ERANGE);
        return ERANGE;
    }
    let mut s = [0; 8];
    GetLocalTime(&mut s);
    let t = if hora {
        alloc::format!("{:02}:{:02}:{:02}\0", s[4], s[5], s[6])
    } else {
        alloc::format!("{:02}/{:02}/{:02}\0", s[1], s[3], s[0] % 100)
    };
    for (i, c) in t.bytes().enumerate() {
        *p.add(i) = T::de(c as u16)
    }
    0
}
unsafe fn ftime(d: *mut u8, longo: bool) -> i32 {
    exigir!(!d.is_null(), EINVAL);
    let t = agora();
    acertar(false);
    let i = if longo {
        d.cast::<i64>().write_unaligned(t / 10_000_000);
        8
    } else {
        d.cast::<i32>().write_unaligned((t / 10_000_000) as i32);
        4
    };
    d.add(i)
        .cast::<u16>()
        .write_unaligned((t / 10_000 % 1000) as u16);
    d.add(i + 2)
        .cast::<i16>()
        .write_unaligned(((*LOCAL.p()).fuso / 60) as i16);
    d.add(i + 4)
        .cast::<i16>()
        .write_unaligned(local(t / 10_000_000)[VERAO] as i16);
    0
}

api! {
    fn _time64(p: *mut i64) -> i64 { let t = agora() / 10_000_000; if !p.is_null() { *p = t } t }
    fn _time32(p: *mut i32) -> i32 { let t = (agora() / 10_000_000) as i32; if !p.is_null() { *p = t } t }
    fn _timespec64_get(p: *mut i64, base: i32) -> i32 {
        if p.is_null() || base != 1 { return 0; }
        let t = agora();
        *p = t / 10_000_000; p.add(1).cast::<i32>().write((t % 10_000_000 * 100) as i32);
        base
    }
    fn _timespec32_get(p: *mut i32, base: i32) -> i32 {
        if p.is_null() || base != 1 { return 0; }
        let t = agora();
        *p = (t / 10_000_000) as i32; *p.add(1) = (t % 10_000_000 * 100) as i32;
        base
    }
    fn clock() -> i32 {
        let mut n = 0;
        QueryPerformanceCounter(&mut n);
        ((n - PARTIDA.ler()) as i128 * 1000 / FREQUENCIA.ler().max(1) as i128) as i32
    }
    fn _difftime64(a: i64, b: i64) -> f64 { exigir!(a >= 0 && b >= 0, 0.0); (a - b) as f64 }
    fn _difftime32(a: i32, b: i32) -> f64 { exigir!(a >= 0 && b >= 0, 0.0); (a as i64 - b as i64) as f64 }
    fn _gmtime64(t: *const i64) -> *mut Data { na_thread(valor(t), true) }
    fn _gmtime32(t: *const i32) -> *mut Data { na_thread(valor(t), true) }
    fn _gmtime64_s(r: *mut Data, t: *const i64) -> i32 { preencher(r, valor(t), true) }
    fn _gmtime32_s(r: *mut Data, t: *const i32) -> i32 { preencher(r, valor(t), true) }
    fn _localtime64(t: *const i64) -> *mut Data { na_thread(valor(t), false) }
    fn _localtime32(t: *const i32) -> *mut Data { na_thread(valor(t), false) }
    fn _localtime64_s(r: *mut Data, t: *const i64) -> i32 { preencher(r, valor(t), false) }
    fn _localtime32_s(r: *mut Data, t: *const i32) -> i32 { preencher(r, valor(t), false) }
    fn _mktime64(p: *mut Data) -> i64 { de_local(p) }
    fn _mktime32(p: *mut Data) -> i32 { de_local(p) as i32 }
    fn _mkgmtime64(p: *mut Data) -> i64 { de_utc(p) }
    fn _mkgmtime32(p: *mut Data) -> i32 { de_utc(p) as i32 }
    fn asctime(d: *const Data) -> *const u8 { let p = &raw mut (*eu()).texto; if texto_fixo(p.cast::<u8>(), 26, d) == 0 { p.cast() } else { null() } }
    fn _wasctime(d: *const Data) -> *const u16 { let p = &raw mut (*eu()).texto_largo; if texto_fixo(p.cast::<u16>(), 26, d) == 0 { p.cast() } else { null() } }
    fn asctime_s(p: *mut u8, n: usize, d: *const Data) -> i32 { texto_fixo(p, n, d) }
    fn _wasctime_s(p: *mut u16, n: usize, d: *const Data) -> i32 { texto_fixo(p, n, d) }
    fn _ctime64(t: *const i64) -> *const u8 { let p = &raw mut (*eu()).texto; if ctime(p.cast::<u8>(), 26, valor(t)) == 0 { p.cast() } else { null() } }
    fn _ctime32(t: *const i32) -> *const u8 { let p = &raw mut (*eu()).texto; if ctime(p.cast::<u8>(), 26, valor(t)) == 0 { p.cast() } else { null() } }
    fn _wctime64(t: *const i64) -> *const u16 { let p = &raw mut (*eu()).texto_largo; if ctime(p.cast::<u16>(), 26, valor(t)) == 0 { p.cast() } else { null() } }
    fn _wctime32(t: *const i32) -> *const u16 { let p = &raw mut (*eu()).texto_largo; if ctime(p.cast::<u16>(), 26, valor(t)) == 0 { p.cast() } else { null() } }
    fn _ctime64_s(p: *mut u8, n: usize, t: *const i64) -> i32 { ctime(p, n, valor(t)) }
    fn _ctime32_s(p: *mut u8, n: usize, t: *const i32) -> i32 { ctime(p, n, valor(t)) }
    fn _wctime64_s(p: *mut u16, n: usize, t: *const i64) -> i32 { ctime(p, n, valor(t)) }
    fn _wctime32_s(p: *mut u16, n: usize, t: *const i32) -> i32 { ctime(p, n, valor(t)) }
    fn strftime(p: *mut u8, n: usize, m: *const u8, d: *const Data) -> usize {
        exigir!(!p.is_null() && n > 0, 0);
        *p = 0;
        exigir!(!m.is_null(), 0);
        let Some(m) = alargar_em(datas().map_or(0, |l| l.pagina), fatia(m)) else { anotar(EILSEQ); return 0 };
        data_em_texto(p, n, &m, d)
    }
    fn _strftime_l(p: *mut u8, n: usize, m: *const u8, d: *const Data, _i: usize) -> usize { strftime(p, n, m, d) }
    fn wcsftime(p: *mut u16, n: usize, m: *const u16, d: *const Data) -> usize { exigir!(!m.is_null(), 0); data_em_texto(p, n, fatia(m), d) }
    fn _wcsftime_l(p: *mut u16, n: usize, m: *const u16, d: *const Data, _i: usize) -> usize { wcsftime(p, n, m, d) }
    fn _Strftime(p: *mut u8, n: usize, m: *const u8, d: *const Data, _l: usize) -> usize { strftime(p, n, m, d) }
    fn _Wcsftime(p: *mut u16, n: usize, m: *const u16, d: *const Data, _l: usize) -> usize { wcsftime(p, n, m, d) }
    fn _tzset() { acertar(true) }
    fn __timezone() -> *mut i32 { &raw mut (*LOCAL.p()).fuso }
    fn __daylight() -> *mut i32 { &raw mut (*LOCAL.p()).verao }
    fn __dstbias() -> *mut i32 { &raw mut (*LOCAL.p()).extra }
    fn __tzname() -> *mut usize { PONTEIROS.p().cast() }
    fn _get_timezone(p: *mut i32) -> i32 { exigir!(!p.is_null(), EINVAL); *p = (*LOCAL.p()).fuso; 0 }
    fn _get_daylight(p: *mut i32) -> i32 { exigir!(!p.is_null(), EINVAL); *p = (*LOCAL.p()).verao; 0 }
    fn _get_dstbias(p: *mut i32) -> i32 { exigir!(!p.is_null(), EINVAL); *p = (*LOCAL.p()).extra; 0 }
    fn _get_tzname(q: *mut usize, d: *mut u8, cabe: usize, i: i32) -> i32 {
        exigir!(!q.is_null() && d.is_null() == (cabe == 0), EINVAL);
        if !d.is_null() { *d = 0 }
        exigir!(i == 0 || i == 1, EINVAL);
        let n = &(*NOMES.p())[i as usize];
        let t = tamanho(n.as_ptr()) + 1;
        *q = t;
        if d.is_null() { return 0; }
        if t > cabe { return ERANGE; }
        core::ptr::copy_nonoverlapping(n.as_ptr(), d, t);
        0
    }
    fn _strtime(p: *mut u8) -> *mut u8 { if hora_data(p, 9, true) == 0 { p } else { null_mut() } }
    fn _strdate(p: *mut u8) -> *mut u8 { if hora_data(p, 9, false) == 0 { p } else { null_mut() } }
    fn _wstrtime(p: *mut u16) -> *mut u16 { if hora_data(p, 9, true) == 0 { p } else { null_mut() } }
    fn _wstrdate(p: *mut u16) -> *mut u16 { if hora_data(p, 9, false) == 0 { p } else { null_mut() } }
    fn _strtime_s(p: *mut u8, n: usize) -> i32 { hora_data(p, n, true) }
    fn _strdate_s(p: *mut u8, n: usize) -> i32 { hora_data(p, n, false) }
    fn _wstrtime_s(p: *mut u16, n: usize) -> i32 { hora_data(p, n, true) }
    fn _wstrdate_s(p: *mut u16, n: usize) -> i32 { hora_data(p, n, false) }
    fn _ftime64(d: *mut u8) { ftime(d, true); }
    fn _ftime64_s(d: *mut u8) -> i32 { ftime(d, true) }
    fn _ftime32(d: *mut u8) { ftime(d, false); }
    fn _ftime32_s(d: *mut u8) -> i32 { ftime(d, false) }
    fn _sleep(ms: u32) { Sleep(ms.max(1)) }
}
