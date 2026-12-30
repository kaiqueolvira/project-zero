//! Classe das chaves e atalhos entre chaves, em um registro particular (`RegLoadAppKeyW`).

use std::ffi::c_void;
use std::ptr::{null, null_mut};

type H = *mut c_void;

#[link(name = "advapi32")]
#[allow(clashing_extern_declarations)]
extern "system" {
    fn RegLoadAppKeyW(arquivo: *const u16, r: *mut H, acesso: u32, opcoes: u32, x: u32) -> u32;
    fn RegCreateKeyExW(h: H, n: *const u16, x: u32, classe: *const u16, opcoes: u32, acesso: u32, a: *const c_void, r: *mut H, d: *mut u32) -> u32;
    fn RegOpenKeyExW(h: H, n: *const u16, opcoes: u32, acesso: u32, r: *mut H) -> u32;
    fn RegCloseKey(h: H) -> u32;
    fn RegQueryValueExW(h: H, n: *const u16, x: *const u32, tipo: *mut u32, d: *mut u8, t: *mut u32) -> u32;
    fn RegSetValueExW(h: H, n: *const u16, x: u32, tipo: u32, d: *const u8, t: u32) -> u32;
    fn RegEnumKeyExW(h: H, i: u32, n: *mut u16, t: *mut u32, x: *const u32, c: *mut u16, tc: *mut u32, hora: *mut u64) -> u32;
    fn RegQueryInfoKeyW(h: H, c: *mut u16, tc: *mut u32, x: *const u32, filhos: *mut u32, maior: *mut u32, classe: *mut u32, valores: *mut u32, nome: *mut u32, dados: *mut u32, g: *mut u32, hora: *mut u64) -> u32;
    fn RegRenameKey(h: H, n: *const u16, novo: *const u16) -> u32;
    fn RegDeleteKeyExW(h: H, n: *const u16, acesso: u32, x: u32) -> u32;
}
#[link(name = "ntdll")]
#[allow(clashing_extern_declarations)]
extern "system" {
    // Documentada no Microsoft Learn (`NtQueryObject` é de winternl.h).
    fn NtQueryObject(h: H, qual: u32, d: *mut u16, n: u32, r: *mut u32) -> i32;
}

const TUDO: u32 = 0xf_003f;

fn z(t: &str) -> Vec<u16> {
    t.encode_utf16().chain([0]).collect()
}
fn curto(b: &[u16]) -> String {
    let t = String::from_utf16_lossy(b);
    if t.len() > 24 { format!("{} letras", t.len()) } else { t }
}

fn criar(h: H, nome: &str, classe: Option<&str>, opcoes: u32) -> (u32, u32, H) {
    let (mut r, mut d) = (null_mut(), 0);
    let c = classe.map(z);
    // SAFETY: textos vivos e terminados em zero.
    let e = unsafe {
        RegCreateKeyExW(h, z(nome).as_ptr(), 0, c.as_ref().map_or(null(), |c| c.as_ptr()), opcoes, TUDO, null(), &mut r, &mut d)
    };
    (e, d, r)
}

/// Erro, classe da chave e maior classe entre as filhas.
fn classe(h: H, cabe: u32) -> (u32, String, u32, u32) {
    let (mut b, mut n, mut maior) = (vec![0xffffu16; 40_000], cabe, 0);
    // SAFETY: o vetor tem mais do que o tamanho dito.
    let e = unsafe {
        RegQueryInfoKeyW(h, b.as_mut_ptr(), &mut n, null(), null_mut(), null_mut(), &mut maior, null_mut(), null_mut(), null_mut(), null_mut(), null_mut())
    };
    let t = if e == 0 { curto(&b[..n as usize]) } else { String::new() };
    (e, t, n, maior)
}

fn filha(h: H, i: u32, cabe: u32) -> (u32, String, String, u32) {
    let (mut b, mut n) = ([0u16; 300], 300);
    let (mut c, mut m) = (vec![0u16; 40_000], cabe);
    // SAFETY: vetores com pelo menos os tamanhos ditos.
    let e = unsafe { RegEnumKeyExW(h, i, b.as_mut_ptr(), &mut n, null(), c.as_mut_ptr(), &mut m, null_mut()) };
    if e == 0 { (e, curto(&b[..n as usize]), curto(&c[..m as usize]), m) } else { (e, String::new(), String::new(), m) }
}

/// Nome completo do objeto, como `NtQueryObject` diz.
fn completo(h: H) -> Vec<u16> {
    let (mut b, mut n) = (vec![0u16; 1000], 0);
    // SAFETY: vetor com o tamanho dito em bytes; a resposta tem tamanho, ponteiro e o texto.
    unsafe { assert_eq!(NtQueryObject(h, 1, b.as_mut_ptr(), 2000, &mut n), 0) };
    b[8..8 + usize::from(b[0]) / 2].to_vec()
}

pub fn medir() {
    let pasta = std::env::temp_dir().join(format!("basculante-classes-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).expect("pasta temporária");
    let mut raiz = null_mut();
    let arquivo = z(&pasta.join("r.dat").to_string_lossy());
    // SAFETY: arquivo novo em pasta nossa; os handles são locais, abertos ou nulos.
    unsafe {
        assert_eq!(RegLoadAppKeyW(arquivo.as_ptr(), &mut raiz, TUDO, 0, 0), 0);
        println!("raiz: {:?}", classe(raiz, 100));
        let (e, d, a) = criar(raiz, "a", Some("Alfa"), 0);
        println!("criar com classe: {e} {d}, lida {:?}, cabe 4 {:?}, cabe 5 {:?}, cabe 0 {:?}", classe(a, 100), classe(a, 4), classe(a, 5), classe(a, 0));
        let (e, d, b) = criar(raiz, "a", Some("Outra"), 0);
        println!("criar de novo com outra: {e} {d}, lida {:?}", classe(b, 100));
        let (e, _, b) = criar(raiz, "p\\q\\r", Some("Funda"), 0);
        println!("vários níveis: {e}, última {:?}", classe(b, 100));
        for n in ["p", "p\\q"] {
            let mut m = null_mut();
            RegOpenKeyExW(raiz, z(n).as_ptr(), 0, TUDO, &mut m);
            println!("  {n}: {:?}", classe(m, 100));
        }
        let (e, _, b) = criar(raiz, "vazia", Some(""), 0);
        println!("classe vazia: {e} {:?}", classe(b, 100));
        for n in [255, 256, 1000, 32_766, 32_767, 32_768, 39_000] {
            let (e, _, b) = criar(raiz, &format!("g{n}"), Some(&"k".repeat(n)), 0);
            println!("classe de {n}: {e} {:?}, maior da raiz {:?}", classe(b, 39_999), classe(raiz, 100));
        }
        for n in [255, 256, 1000, 32_766, 32_767, 32_768, 39_000] {
            RegDeleteKeyExW(raiz, z(&format!("g{n}")).as_ptr(), 0, 0);
        }
        println!("maior depois de excluir: {:?}", classe(raiz, 100));
        for i in 0..4 {
            println!("filha {i}: {:?}; cabe 4 {:?}", filha(raiz, i, 100), filha(raiz, i, 4));
        }
        println!("renomear: {} e a classe {:?}", RegRenameKey(raiz, z("a").as_ptr(), z("n").as_ptr()), classe(a, 100));
        println!("nome completo: {}", String::from_utf16_lossy(&completo(raiz)).split('\\').take(3).collect::<Vec<_>>().join("\\"));

        // Atalhos: criar, dizer para onde vai, abrir pelo atalho e abrir o próprio atalho.
        let (e, d, l) = criar(raiz, "atalho", None, 2);
        println!("criar atalho fixo: {e} {d}");
        let (ev, dv, lv) = criar(raiz, "volatil", None, 3);
        println!("criar atalho volátil: {ev} {dv}");
        for (que, l) in [("atalho", l), ("volatil", lv)] {
            if l.is_null() {
                continue;
            }
            let mut alvo = completo(raiz);
            alvo.extend("\\n".encode_utf16());
            let bytes: Vec<u8> = alvo.iter().flat_map(|c| c.to_le_bytes()).collect();
            println!("{que}: valor comum {}", RegSetValueExW(l, z("x").as_ptr(), 0, 4, [1u8; 4].as_ptr(), 4));
            println!("{que}: tipo errado {}", RegSetValueExW(l, z("SymbolicLinkValue").as_ptr(), 0, 1, bytes.as_ptr(), bytes.len() as u32));
            let abrir = |quando: &str| {
                let mut m = null_mut();
                let e = RegOpenKeyExW(raiz, z(que).as_ptr(), 0, TUDO, &mut m);
                println!("{que}: abrir {quando}: {e} {:?}", classe(m, 100));
                RegCloseKey(m);
                let e = RegOpenKeyExW(raiz, z(que).as_ptr(), 8, TUDO, &mut m);
                println!("{que}: abrir o próprio {quando}: {e} {:?}", classe(m, 100));
                RegCloseKey(m);
            };
            abrir("sem destino");
            println!("{que}: destino {}", RegSetValueExW(l, z("SymbolicLinkValue").as_ptr(), 0, 6, bytes.as_ptr(), bytes.len() as u32));
            abrir("com destino");
            println!("{que}: excluir {}", RegDeleteKeyExW(raiz, z(que).as_ptr(), 0, 0));
        }
        let e = criar(raiz, "n", None, 2).0;
        println!("atalho sobre chave que existe: {e}");
        let (_, _, l) = criar(raiz, "outro", None, 2);
        println!("filha dentro de um atalho: {}", criar(l, "f", None, 0).0);
        println!("excluir pelo próprio atalho: {}", RegDeleteKeyExW(l, z("").as_ptr(), 0, 0));
        let (_, _, s) = criar(raiz, "s", None, 0);
        criar(s, "um", Some("dez letras"), 0);
        RegDeleteKeyExW(s, z("um").as_ptr(), 0, 0);
        println!("maior classe sem sobrar filha: {:?}", classe(s, 100));
        RegCloseKey(raiz);

        // Atalhos de verdade, só para leitura.
        const LER: u32 = 0x2_0019;
        for (de, n) in [(0x8000_0002usize, "SYSTEM\\CurrentControlSet"), (0x8000_0001, "Software\\Classes")] {
            for (opcao, resto) in [(0, ""), (8, ""), (8, "\\nada-disso"), (0, "\\nada-disso")] {
                let mut h = null_mut();
                let e = RegOpenKeyExW(de as H, z(&format!("{n}{resto}")).as_ptr(), opcao, LER, &mut h);
                let (mut tipo, mut t) = (0, 0);
                let v = if e == 0 { RegQueryValueExW(h, z("SymbolicLinkValue").as_ptr(), null(), &mut tipo, null_mut(), &mut t) } else { 0 };
                // O nome tem a identidade do usuário: só o fim dele aparece.
                let nome = if e == 0 { String::from_utf16_lossy(&completo(h)) } else { String::new() };
                let fim = nome.rsplit('\\').next().unwrap_or("").rsplit('_').next().unwrap_or("").to_string();
                println!("{n}{resto} com {opcao}: {e}, leva a ...{fim}, destino {v} tipo {tipo} e {t} bytes");
                RegCloseKey(h);
            }
        }
    }
    let _ = std::fs::remove_dir_all(&pasta);
}
