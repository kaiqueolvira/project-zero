//! Variáveis de ambiente. Requisitos em `specs/A02/SPEC.md`.

use crate::caminhos::{chave, ler_nome};
use crate::objetos::ler_nome_curto;
use crate::*;
use std::sync::{Mutex, MutexGuard};

/// Nome e valor, na ordem em que o programa os vê.
pub type Variaveis = Vec<(String, String)>;
static VARIAVEIS: Mutex<Option<Variaveis>> = Mutex::new(None);

/// Usa estas no lugar das do hospedeiro.
pub fn iniciar(v: Variaveis) {
    *VARIAVEIS.lock().unwrap_or_else(|e| e.into_inner()) = Some(v);
}

/// Executa `f` com as variáveis. Na primeira vez, copia as do hospedeiro, em ordem de nome.
fn com<T>(f: impl FnOnce(&mut Variaveis) -> T) -> T {
    let mut v: MutexGuard<Option<Variaveis>> = VARIAVEIS.lock().unwrap_or_else(|e| e.into_inner());
    f(v.get_or_insert_with(|| {
        let texto = |t: std::ffi::OsString| t.to_string_lossy().into_owned();
        let mut v: Variaveis = std::env::vars_os()
            .map(|(n, v)| (texto(n), texto(v)))
            .collect();
        v.sort_by_cached_key(|(n, _)| chave(n));
        v
    }))
}

pub fn todas() -> Variaveis {
    com(|v| v.clone())
}

pub fn valor(nome: &str) -> Option<String> {
    let procurada = chave(nome);
    com(|v| {
        let achada = v.iter().find(|(n, _)| chave(n) == procurada);
        achada.map(|(_, v)| v.clone())
    })
}

/// Separa `nome=valor`. O nome pode começar com `=`.
fn separar(par: &str) -> Option<(String, String)> {
    let (i, _) = par.char_indices().skip(1).find(|(_, c)| *c == '=')?;
    Some((par[..i].into(), par[i + 1..].into()))
}

/// Lê um bloco de pares terminados em zero, com mais um zero no fim.
///
/// # Safety
/// `bloco` precisa apontar para um bloco assim, em UTF-16 ou em UTF-8.
pub unsafe fn ler_bloco(bloco: usize, largo: bool) -> Result<Variaveis, u32> {
    let mut v = Variaveis::new();
    let mut onde = bloco;
    loop {
        // SAFETY: garantido por quem chama; o bloco só acaba num texto vazio.
        let (par, passo) = unsafe {
            if largo {
                let p = onde as *const u16;
                (ler_nome(p), texto::tamanho(p) * 2 + 2)
            } else {
                let p = onde as *const u8;
                (ler_nome_curto(p), texto::tamanho(p) + 1)
            }
        };
        let par = par.unwrap_or_default();
        if par.is_empty() {
            return Ok(v);
        }
        v.push(separar(&par).ok_or(ERRO_PARAMETRO_INVALIDO)?);
        onde += passo;
    }
}

fn definir(nome: Option<String>, valor: Option<String>) -> i32 {
    let nome = nome.unwrap_or_default();
    if nome.is_empty() || nome.chars().skip(1).any(|c| c == '=') {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    let procurada = chave(&nome);
    com(|v| {
        let achada = v.iter().position(|(n, _)| chave(n) == procurada);
        match (achada, valor) {
            // O nome continua com a caixa em que foi criado.
            (Some(i), Some(novo)) => v[i].1 = novo,
            (Some(i), None) => drop(v.remove(i)),
            (None, Some(novo)) => {
                let depois = v.iter().position(|(n, _)| chave(n) > procurada);
                v.insert(depois.unwrap_or(v.len()), (nome, novo));
            }
            (None, None) => {}
        }
    });
    VERDADEIRO
}

/// # Safety
/// Os textos precisam ser nulos ou terminar em zero.
pub unsafe extern "win64" fn set_environment_variable_w(nome: *const u16, v: *const u16) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { definir(ler_nome(nome), ler_nome(v)) }
}

/// # Safety
/// Os textos precisam ser nulos ou terminar em zero.
pub unsafe extern "win64" fn set_environment_variable_a(nome: *const u8, v: *const u8) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { definir(ler_nome_curto(nome), ler_nome_curto(v)) }
}

/// Copia o texto, que inclui o zero final. Devolve o tamanho sem o zero ou, se não couber, o
/// necessário, e deixa o destino vazio.
///
/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
pub unsafe fn entregar<T: Copy + Default>(texto: &[T], para: *mut T, cabe: u32) -> u32 {
    let cabe = if para.is_null() { 0 } else { cabe as usize };
    // SAFETY: garantido por quem chama.
    unsafe {
        if texto.len() > cabe {
            if cabe > 0 {
                para.write_unaligned(T::default());
            }
            return texto.len() as u32;
        }
        para.copy_from_nonoverlapping(texto.as_ptr(), texto.len());
    }
    texto.len() as u32 - 1
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero; `para`, ter `cabe` itens graváveis.
pub unsafe extern "win64" fn get_environment_variable_w(
    nome: *const u16,
    para: *mut u16,
    cabe: u32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    match unsafe { ler_nome(nome) }.and_then(|n| valor(&n)) {
        Some(v) => {
            let v: Vec<u16> = v.encode_utf16().chain([0]).collect();
            // SAFETY: garantido por quem chama.
            unsafe { entregar(&v, para, cabe) }
        }
        None => falhar(ERRO_VARIAVEL_NAO_ACHADA, 0),
    }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero; `para`, ter `cabe` itens graváveis.
pub unsafe extern "win64" fn get_environment_variable_a(
    nome: *const u8,
    para: *mut u8,
    cabe: u32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    match unsafe { ler_nome_curto(nome) }.and_then(|n| valor(&n)) {
        // SAFETY: garantido por quem chama.
        Some(v) => unsafe { entregar(&[v.as_bytes(), &[0]].concat(), para, cabe) },
        None => falhar(ERRO_VARIAVEL_NAO_ACHADA, 0),
    }
}

/// Troca cada `%nome%` conhecido pelo valor. O valor não é expandido de novo.
pub fn expandir(texto: &str, valor: impl Fn(&str) -> Option<String>) -> String {
    let mut saida = String::new();
    let mut resto = texto;
    while let Some(i) = resto.find('%') {
        saida.push_str(&resto[..i]);
        let depois = &resto[i + 1..];
        let Some(fim) = depois.find('%') else {
            resto = &resto[i..];
            break;
        };
        match valor(&depois[..fim]) {
            Some(v) => {
                saida.push_str(&v);
                resto = &depois[fim + 1..];
            }
            None => {
                // O segundo sinal ainda pode abrir outro nome.
                saida.push_str(&resto[i..i + 1 + fim]);
                resto = &depois[fim..];
            }
        }
    }
    saida + resto
}

/// # Safety
/// `de` precisa ser nulo ou terminar em zero; `para`, ter `cabe` itens graváveis.
pub unsafe extern "win64" fn expand_environment_strings(
    de: *const u16,
    para: *mut u16,
    cabe: u32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    let de = unsafe { ler_nome(de) }.unwrap_or_default();
    let texto: Vec<u16> = expandir(&de, valor).encode_utf16().chain([0]).collect();
    // SAFETY: garantido por quem chama.
    unsafe { entregar(&texto, para, cabe) };
    texto.len() as u32
}

/// Pares `nome=valor`, cada um terminado em zero, e mais um zero no fim.
pub extern "win64" fn get_environment_strings() -> *mut u16 {
    let mut texto: Vec<u16> = Vec::new();
    for (nome, valor) in todas() {
        texto.extend(format!("{nome}={valor}").encode_utf16().chain([0]));
    }
    texto.push(0);
    if texto.len() == 1 {
        texto.push(0);
    }
    let bloco = heap::alocar(texto.len() * 2, false).cast::<u16>();
    if !bloco.is_null() {
        // SAFETY: o bloco acabou de ser criado com este tamanho.
        unsafe { bloco.copy_from_nonoverlapping(texto.as_ptr(), texto.len()) };
    }
    bloco
}

/// # Safety
/// `bloco` precisa ter vindo de `GetEnvironmentStringsW`.
pub unsafe extern "win64" fn free_environment_strings(bloco: *mut u8) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { heap::liberar_do_processo(bloco) }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn expande_como_o_windows() {
        let valor = |n: &str| (n == "A").then(|| "dois".to_string());
        for (de, para) in [
            ("a%A%b", "adoisb"),
            ("%N%", "%N%"),
            ("%%", "%%"),
            ("100%", "100%"),
            ("%A", "%A"),
            ("%N%A%", "%Ndois"),
            ("é%A%é", "édoisé"),
        ] {
            assert_eq!(expandir(de, valor), para);
        }
    }

    #[test]
    fn separa_pares() {
        let par = |a: &str, b: &str| Some((a.to_string(), b.to_string()));
        assert_eq!(separar("=C:=C:\\x"), par("=C:", "C:\\x"));
        assert_eq!(separar("b=="), par("b", "="));
        assert_eq!(separar("c="), par("c", ""));
        assert_eq!(separar("sem"), None);
        assert_eq!(separar("="), None);
    }
}
