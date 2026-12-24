//! `setlocale`: que nomes ela aceita e o que cada um escolhe. O que muda com o idioma está em `letras`
//! e em `costumes`.

use crate::base::*;
use crate::converte::{curtos_para_largos, largos_para_curtos};
use crate::costumes::{self, Convencao, Lugar, CONVENCAO};
use crate::letras::{IDIOMA, UTF8};
use crate::texto::*;
use alloc::string::String;
use alloc::vec::Vec;
use core::ptr::{null, null_mut};

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetACP() -> u32;
    fn GetOEMCP() -> u32;
    fn IsValidCodePage(cp: u32) -> i32;
    fn EnumSystemLocalesEx(
        f: unsafe extern "system" fn(*const u16, u32, usize) -> i32,
        quais: u32,
        valor: usize,
        r: *const u8,
    ) -> i32;
    fn GetLocaleInfoEx(idioma: *const u16, qual: u32, para: *mut u16, cabe: i32) -> i32;
}

const PARTES: [&str; 5] = [
    "LC_COLLATE",
    "LC_CTYPE",
    "LC_MONETARY",
    "LC_NUMERIC",
    "LC_TIME",
];
/// Nome do idioma de cada parte. Vazio é "C".
static NOMES: Global<[String; 5]> = Global::new([const { String::new() }; 5]);
static RESPOSTA: Global<Vec<u8>> = Global::new(Vec::new());
static RESPOSTA_LARGA: Global<Vec<u16>> = Global::new(Vec::new());
const NOME: u32 = 0x5c;
const LINGUA_EM_INGLES: u32 = 0x1001;
const PAIS_EM_INGLES: u32 = 0x1002;
const SIGLA_DA_LINGUA: u32 = 3;
const SIGLA_DO_PAIS: u32 = 7;
/// Com a marca de "número".
const PAGINA_ANSI: u32 = 0x2000_1004;
const PAGINA_OEM: u32 = 0x2000_000b;

unsafe fn texto_do_idioma(idioma: *const u16, qual: u32) -> String {
    let mut t = [0; 128];
    GetLocaleInfoEx(idioma, qual, t.as_mut_ptr(), 128);
    String::from_utf16_lossy(fatia(t.as_ptr()))
}
/// O idioma do usuário, como `Portuguese_Brazil`.
unsafe fn daqui() -> String {
    let parte = |q| texto_do_idioma(null(), q);
    alloc::format!("{}_{}", parte(LINGUA_EM_INGLES), parte(PAIS_EM_INGLES))
}
/// A página de um idioma dito como `pt-BR`; os que não têm nenhuma usam UTF-8.
unsafe fn pagina_do_idioma(nome: &str, qual: u32) -> Option<u32> {
    let mut n: Vec<u16> = nome.encode_utf16().collect();
    n.push(0);
    let mut cp = 0u32;
    let deu = GetLocaleInfoEx(n.as_ptr(), qual, (&raw mut cp).cast(), 2);
    (deu != 0).then_some(if cp <= 1 { UTF8 } else { cp })
}

/// Nome por extenso, nome da `kernel32` e as páginas ANSI e OEM.
type Completo = (String, String, u32, u32);
/// Um idioma da lista da `kernel32`, com os nomes em inglês.
struct Conhecido {
    nome: String,
    lingua: String,
    sigla: String,
    pais: String,
    sigla_do_pais: String,
}
impl Conhecido {
    /// `pt` e `pt-Latn` são de uma língua; `pt-BR` é de um lugar.
    fn sem_lugar(&self) -> bool {
        !self.nome.split('-').skip(1).any(|p| p.len() < 4)
    }
    /// O nome completo e as duas páginas, a comum e a do console.
    unsafe fn completo(&self) -> Option<Completo> {
        // O ponto separa a página, então esses países vão pela sigla.
        let pais = if self.pais.contains('.') {
            &self.sigla_do_pais
        } else {
            &self.pais
        };
        let nome = alloc::format!("{}_{}", self.lingua, pais);
        Some((
            nome,
            self.nome.clone(),
            pagina_do_idioma(&self.nome, PAGINA_ANSI)?,
            pagina_do_idioma(&self.nome, PAGINA_OEM)?,
        ))
    }
}
/// A lista só é feita se alguém pedir um nome por extenso, e quem mexe nela está com a `TRAVA`.
static CONHECIDOS: Global<Vec<Conhecido>> = Global::new(Vec::new());
unsafe extern "system" fn anotar_um(nome: *const u16, _tipo: u32, lista: usize) -> i32 {
    let parte = |q| texto_do_idioma(nome, q);
    let um = Conhecido {
        nome: String::from_utf16_lossy(fatia(nome)),
        lingua: parte(LINGUA_EM_INGLES),
        sigla: parte(SIGLA_DA_LINGUA),
        pais: parte(PAIS_EM_INGLES),
        sigla_do_pais: parte(SIGLA_DO_PAIS),
    };
    if !um.pais.is_empty() {
        (*(lista as *mut Vec<Conhecido>)).push(um)
    }
    1
}

/// Os outros nomes de línguas e países, documentados com a `setlocale`.
const LINGUAS: &[(&str, &str)] = &[
    ("american", "ENU"),
    ("american english", "ENU"),
    ("american-english", "ENU"),
    ("australian", "ENA"),
    ("belgian", "NLB"),
    ("canadian", "ENC"),
    ("chh", "ZHH"),
    ("chi", "ZHI"),
    ("chinese-hongkong", "ZHH"),
    ("chinese-simplified", "CHS"),
    ("chinese-singapore", "ZHI"),
    ("chinese-traditional", "CHT"),
    ("dutch-belgian", "NLB"),
    ("english-american", "ENU"),
    ("english-aus", "ENA"),
    ("english-belize", "ENL"),
    ("english-can", "ENC"),
    ("english-caribbean", "ENB"),
    ("english-ire", "ENI"),
    ("english-jamaica", "ENJ"),
    ("english-nz", "ENZ"),
    ("english-south africa", "ENS"),
    ("english-trinidad y tobago", "ENT"),
    ("english-uk", "ENG"),
    ("english-us", "ENU"),
    ("english-usa", "ENU"),
    ("french-belgian", "FRB"),
    ("french-canadian", "FRC"),
    ("french-luxembourg", "FRL"),
    ("french-swiss", "FRS"),
    ("german-austrian", "DEA"),
    ("german-lichtenstein", "DEC"),
    ("german-luxembourg", "DEL"),
    ("german-swiss", "DES"),
    ("irish-english", "ENI"),
    ("italian-swiss", "ITS"),
    ("norwegian-bokmal", "NOR"),
    ("norwegian-nynorsk", "NON"),
    ("portuguese-brazilian", "PTB"),
    ("spanish-argentina", "ESS"),
    ("spanish-bolivia", "ESB"),
    ("spanish-chile", "ESL"),
    ("spanish-colombia", "ESO"),
    ("spanish-costa rica", "ESC"),
    ("spanish-dominican republic", "ESD"),
    ("spanish-ecuador", "ESF"),
    ("spanish-el salvador", "ESE"),
    ("spanish-guatemala", "ESG"),
    ("spanish-honduras", "ESH"),
    ("spanish-mexican", "ESM"),
    ("spanish-modern", "ESN"),
    ("spanish-nicaragua", "ESI"),
    ("spanish-panama", "ESA"),
    ("spanish-paraguay", "ESZ"),
    ("spanish-peru", "ESR"),
    ("spanish-puerto rico", "ESU"),
    ("spanish-uruguay", "ESY"),
    ("spanish-venezuela", "ESV"),
    ("swedish-finland", "SVF"),
    ("swiss", "DES"),
    ("uk", "ENG"),
    ("us", "ENU"),
    ("usa", "ENU"),
];
const PAISES: &[(&str, &str)] = &[
    ("america", "USA"),
    ("britain", "GBR"),
    ("china", "CHN"),
    ("czech", "CZE"),
    ("england", "GBR"),
    ("great britain", "GBR"),
    ("holland", "NLD"),
    ("hong-kong", "HKG"),
    ("new-zealand", "NZL"),
    ("nz", "NZL"),
    ("pr china", "CHN"),
    ("pr-china", "CHN"),
    ("puerto-rico", "PRI"),
    ("slovak", "SVK"),
    ("south africa", "ZAF"),
    ("south korea", "KOR"),
    ("south-africa", "ZAF"),
    ("south-korea", "KOR"),
    ("trinidad & tobago", "TTO"),
    ("uk", "GBR"),
    ("united-kingdom", "GBR"),
    ("united-states", "USA"),
    ("us", "USA"),
];
fn apelido<'a>(lista: &[(&str, &'static str)], n: &'a str) -> &'a str {
    lista
        .iter()
        .find(|(a, _)| n.eq_ignore_ascii_case(a))
        .map_or(n, |x| x.1)
}

/// Um nome por extenso, `lingua` ou `lingua_pais`.
unsafe fn por_extenso(nome: &str) -> Option<Completo> {
    let (lingua, pais) = nome
        .split_once('_')
        .map_or((nome, None), |(a, b)| (a, Some(b)));
    let lingua = apelido(LINGUAS, lingua);
    if lingua.is_empty() || nome.contains(',') {
        return None;
    }
    let todos = &mut *CONHECIDOS.p();
    if todos.is_empty() {
        EnumSystemLocalesEx(anotar_um, 1, todos as *mut Vec<Conhecido> as usize, null());
    }
    let todos = &*todos;
    // Três letras são sempre uma sigla, mesmo que exista uma língua com esse nome.
    let sigla = lingua.chars().count() == 3;
    let e_a_lingua =
        |x: &Conhecido| lingua.eq_ignore_ascii_case(if sigla { &x.sigla } else { &x.lingua });
    let mut iguais = todos.iter().filter(|x| e_a_lingua(x));
    let primeiro = iguais.next()?;
    let Some(pais) = pais else {
        return primeiro.completo();
    };
    let pais = apelido(PAISES, pais);
    let sigla_do_pais = pais.chars().count() == 3;
    let dali: Vec<&Conhecido> = todos
        .iter()
        .filter(|x| {
            pais.eq_ignore_ascii_case(if sigla_do_pais {
                &x.sigla_do_pais
            } else {
                &x.pais
            })
        })
        .collect();
    if let Some(x) = dali.iter().find(|x| e_a_lingua(x)) {
        return x.completo();
    }
    // Sem a língua naquele país, serve uma parecida: a sigla com as mesmas duas letras, ou o nome com
    // a mesma primeira palavra.
    let palavra = lingua.find(|c: char| !c.is_ascii_alphabetic());
    let parecida = |x: &Conhecido| {
        let (a, b, n) = match palavra {
            _ if sigla => (lingua, &x.sigla, 2),
            Some(n) => (lingua, &x.lingua, n),
            // Observado: esta não casa com as duas normas dela.
            None if lingua.eq_ignore_ascii_case("norwegian") => return false,
            None => (lingua, &x.lingua, lingua.len()),
        };
        match (a.get(..n), b.get(..n)) {
            (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
            _ => false,
        }
    };
    if let Some(x) = dali.iter().find(|x| parecida(x)) {
        return x.completo();
    }
    // E, sem nenhuma, a primeira língua do país; menos para os nomes de uma palavra que só existem
    // junto de um lugar.
    if !sigla && palavra.is_none() && !primeiro.sem_lugar() && !iguais.any(|x| x.sem_lugar()) {
        return None;
    }
    dali.iter()
        .find(|x| !x.nome.is_empty() && !x.nome.contains('-'))?
        .completo()
}

/// O número do começo do texto, como `atoi`.
fn numero(t: &str) -> u32 {
    let fim = t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len());
    t[..fim].parse().unwrap_or(0)
}

/// Nome que a `setlocale` mostra (vazio é "C"), nome da `kernel32` e página de um idioma pedido.
unsafe fn entender(n: &str) -> Option<(String, String, u32)> {
    if n == "C" {
        return Some((String::new(), String::new(), 0));
    }
    let (nome, pagina) = n.split_once('.').map_or((n, None), |(a, b)| (a, Some(b)));
    if nome == "C" || nome == "POSIX" {
        return None;
    }
    let utf8 = |p: &str| p.eq_ignore_ascii_case("utf8") || p.eq_ignore_ascii_case("utf-8");
    // Com o ponto e nada depois só valem os nomes curtos.
    let extenso = if pagina == Some("") {
        None
    } else if nome.is_empty() {
        Some((daqui(), texto_do_idioma(null(), NOME), GetACP(), GetOEMCP()))
    } else {
        por_extenso(nome)
    };
    let Some((nome, curto, natural, oem)) = extenso else {
        // O nome curto, como `pt-BR`, fica como veio, e só a UTF-8 pode vir junto.
        if nome.is_empty() {
            return None;
        }
        let natural = pagina_do_idioma(nome, PAGINA_ANSI)?;
        return match pagina {
            None | Some("") => Some((n.into(), nome.into(), natural)),
            Some(p) if utf8(p) => Some((n.into(), nome.into(), UTF8)),
            _ => None,
        };
    };
    let cp = match pagina {
        None => natural,
        Some(p) if utf8(p) => UTF8,
        Some(p) if p.eq_ignore_ascii_case("ACP") => natural,
        Some(p) if p.eq_ignore_ascii_case("OCP") => oem,
        Some(p) => numero(p),
    };
    if cp == 65000 || cp != UTF8 && IsValidCodePage(cp) == 0 {
        return None;
    }
    Some((
        if cp == UTF8 {
            alloc::format!("{nome}.utf8")
        } else {
            alloc::format!("{nome}.{cp}")
        },
        curto,
        cp,
    ))
}
unsafe fn trocar(parte: i32, n: &str) -> Option<()> {
    let nomes = &mut *NOMES.p();
    let mut novos: [Option<(String, String, u32)>; 5] = [const { None }; 5];
    if parte == 0 && n.starts_with("LC_") {
        for p in n.split(';') {
            let (a, b) = p.split_once('=')?;
            let i = PARTES.iter().position(|x| *x == a)?;
            novos[i] = Some(entender(b)?);
        }
    } else {
        let v = entender(n)?;
        for (i, x) in novos.iter_mut().enumerate() {
            if parte == 0 || parte as usize == i + 1 {
                *x = Some(v.clone())
            }
        }
    }
    for (i, x) in novos.into_iter().enumerate() {
        let Some((nome, curto, cp)) = x else {
            continue;
        };
        // Observado: repetir o nome não refaz nada, nem os textos convertidos por outra página.
        if nomes[i] == nome {
            continue;
        }
        let lugar: Lugar = (!nome.is_empty()).then(|| {
            let mut n: Vec<u16> = curto.encode_utf16().collect();
            n.push(0);
            (n, cp)
        });
        nomes[i] = nome;
        match i {
            0 => costumes::mudar_ordem(lugar),
            1 => crate::letras::mudar_pagina(cp),
            2 => costumes::mudar_dinheiro(lugar),
            3 => costumes::mudar_numeros(lugar),
            _ => costumes::mudar_datas(lugar),
        }
    }
    Some(())
}
unsafe fn atual(parte: i32) -> String {
    let nome = |i: usize| -> &str {
        let n: &str = &(&(*NOMES.p()))[i];
        if n.is_empty() {
            "C"
        } else {
            n
        }
    };
    if parte != 0 {
        return nome(parte as usize - 1).into();
    }
    if (1..5).all(|i| nome(i) == nome(0)) {
        return nome(0).into();
    }
    let mut t = String::new();
    for (i, p) in PARTES.iter().enumerate() {
        if i > 0 {
            t.push(';')
        }
        t += p;
        t.push('=');
        t += nome(i)
    }
    t
}
static TRAVA: Trava = Trava::new();
unsafe fn mudar(parte: i32, n: Option<String>) -> Option<String> {
    let _p = TRAVA.prender();
    if let Some(n) = n {
        trocar(parte, &n)?
    }
    Some(atual(parte))
}
/// Os nomes curtos entram e saem pela página do idioma em uso; na saída, já a do novo.
unsafe fn alargar_nome(n: *const u8) -> Option<String> {
    let mut v = alloc::vec![0; tamanho(n) + 1];
    let k = curtos_para_largos(v.as_mut_ptr(), n, v.len())?;
    Some(String::from_utf16_lossy(&v[..k]))
}
unsafe fn estreitar_nome(n: &str) -> Option<Vec<u8>> {
    let mut l: Vec<u16> = n.encode_utf16().collect();
    l.push(0);
    let mut v = alloc::vec![0; largos_para_curtos(null_mut(), l.as_ptr(), 0)? + 1];
    largos_para_curtos(v.as_mut_ptr(), l.as_ptr(), v.len())?;
    Some(v)
}
#[repr(C)]
pub struct Local([usize; 2]);
static LOCAL: Global<Local> = Global::new(Local([0; 2]));

api! {
    fn setlocale(p: i32, n: *const u8) -> *const u8 {
        exigir!((0..=5).contains(&p), null());
        let n = if n.is_null() { None } else { let Some(n) = alargar_nome(n) else { return null() }; Some(n) };
        let Some(t) = mudar(p, n).and_then(|t| estreitar_nome(&t)) else { return null() };
        let r = &mut *RESPOSTA.p();
        *r = t;
        r.as_ptr()
    }
    fn _wsetlocale(p: i32, n: *const u16) -> *const u16 {
        exigir!((0..=5).contains(&p), null());
        let n = if n.is_null() { None } else { Some(String::from_utf16_lossy(fatia(n))) };
        let Some(t) = mudar(p, n) else { return null() };
        let r = &mut *RESPOSTA_LARGA.p();
        *r = t.encode_utf16().collect();
        r.push(0);
        r.as_ptr()
    }
    fn localeconv() -> *mut Convencao { CONVENCAO.p() }
    fn _configthreadlocale(m: i32) -> i32 { exigir!((-1..=2).contains(&m), -1); 2 }
    fn ___lc_codepage_func() -> u32 { IDIOMA.ler() }
    fn ___mb_cur_max_func() -> i32 {
        match IDIOMA.ler() { UTF8 => 4, _ if (128..=255).any(crate::letras::comeca) => 2, _ => 1 }
    }
    fn ___mb_cur_max_l_func(_i: usize) -> i32 { ___mb_cur_max_func() }
    fn __p___mb_cur_max() -> *mut i32 { static N: Global<i32> = Global::new(1); N.por(___mb_cur_max_func()); N.p() }
    fn _create_locale(p: i32, n: *const u8) -> *mut Local { if n.is_null() || !(0..=5).contains(&p) { null_mut() } else { LOCAL.p() } }
    fn _wcreate_locale(p: i32, n: *const u16) -> *mut Local { if n.is_null() || !(0..=5).contains(&p) { null_mut() } else { LOCAL.p() } }
    fn _get_current_locale() -> *mut Local { LOCAL.p() }
    fn _free_locale(_l: *mut Local) {}
    fn _lock_locales() {}
    fn _unlock_locales() {}
}
