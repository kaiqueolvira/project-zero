//! O que o Windows faz quando uma thread passa a agir com uma ficha, ou quando um filho a recebe,
//! e quais direitos um handle de ficha ganha.

use crate::seguranca::{fichas, Sorte, H};
use basculante_comum::seguranca::Ficha;
use std::ffi::c_void;
use std::ptr::{null, null_mut};

#[repr(C)]
struct Partida {
    n: u32,
    _a: [usize; 3],
    _b: [u32; 8],
    _c: [u16; 2],
    _d: usize,
    _e: [usize; 3],
}

#[link(name = "advapi32")]
#[allow(clashing_extern_declarations)]
extern "system" {
    fn RegOpenKeyExW(h: H, n: *const u16, o: u32, acesso: u32, r: *mut H) -> u32;
    fn SetThreadToken(t: *const H, ficha: H) -> i32;
    fn SetTokenInformation(t: H, qual: u32, d: *const c_void, n: u32) -> i32;
    fn OpenThreadToken(t: H, acesso: u32, eu_mesmo: i32, r: *mut H) -> i32;
    fn OpenProcessToken(p: H, acesso: u32, t: *mut H) -> i32;
    fn DuplicateTokenEx(t: H, acesso: u32, a: *const c_void, nivel: u32, tipo: u32, r: *mut H) -> i32;
    fn GetTokenInformation(t: H, qual: u32, d: *mut c_void, n: u32, r: *mut u32) -> i32;
    fn CreateProcessAsUserW(
        ficha: H, programa: *const u16, linha: *mut u16, a: *const c_void, b: *const c_void, herda: i32, sinais: u32,
        ambiente: *const c_void, pasta: *const u16, partida: *const Partida, r: *mut [usize; 3],
    ) -> i32;
}
#[link(name = "kernel32")]
#[allow(clashing_extern_declarations)]
extern "system" {
    fn GetCurrentProcess() -> H;
    fn CreateFileW(n: *const u16, acesso: u32, comp: u32, s: *const c_void, d: u32, f: u32, m: H) -> H;
    fn CreateEventW(s: *const c_void, manual: i32, ligado: i32, n: *const u16) -> H;
    fn OpenEventW(acesso: u32, herda: i32, n: *const u16) -> H;
    fn OpenProcess(acesso: u32, herda: i32, id: u32) -> H;
    fn DuplicateHandle(de: H, h: H, para: H, r: *mut H, acesso: u32, herda: i32, o: u32) -> i32;
    fn GetCurrentThread() -> H;
    fn CloseHandle(h: H) -> i32;
    fn GetLastError() -> u32;
    fn TerminateProcess(p: H, codigo: u32) -> i32;
    fn SetHandleInformation(h: H, quais: u32, novos: u32) -> i32;
    fn WaitForSingleObject(h: H, ms: u32) -> u32;
    fn GetExitCodeProcess(p: H, codigo: *mut u32) -> i32;
}

/// Nível com que a thread ficou agindo: 0 anônimo, 1 identificar, 2 representar.
fn nivel_da_thread() -> Option<u32> {
    let (mut h, mut n, mut t) = (null_mut(), 0u32, 0);
    // SAFETY: variáveis locais; o handle é fechado aqui.
    unsafe {
        if OpenThreadToken(GetCurrentThread(), 8, 1, &mut h) == 0 {
            return None;
        }
        assert_ne!(GetTokenInformation(h, 9, (&raw mut n).cast(), 4, &mut t), 0);
        CloseHandle(h);
    }
    Some(n)
}

/// Resposta de agir com a ficha: o erro, ou o nível que ficou.
fn agir(f: H) -> Result<u32, u32> {
    // SAFETY: troca só a ficha desta thread, e a devolve logo depois.
    unsafe {
        let r = if SetThreadToken(null(), f) == 0 { Err(GetLastError()) } else { Ok(nivel_da_thread().expect("ficha da thread")) };
        assert_ne!(SetThreadToken(null(), null_mut()), 0);
        r
    }
}

/// Se um filho pode nascer com a ficha. Ele nasce parado e é encerrado em seguida.
fn dar(f: H) -> u32 {
    nascer(f, "", |p, _| {
        // SAFETY: o filho que acabou de nascer.
        unsafe { TerminateProcess(p, 0) };
    })
}

/// Faz um filho com a ficha e o entrega a `cuidar`, com a thread dele. Sem argumentos, nasce parado.
fn nascer(f: H, argumentos: &str, cuidar: impl FnOnce(H, H)) -> u32 {
    let programa = std::env::current_exe().expect("programa");
    let mut linha: Vec<u16> = format!("\"{}\" {argumentos}", programa.display()).encode_utf16().chain([0]).collect();
    let (herda, sinais) = if argumentos.is_empty() { (0, 4) } else { (1, 0x0800_0000) };
    let p = Partida { n: 104, _a: [0; 3], _b: [0; 8], _c: [0; 2], _d: 0, _e: [0; 3] };
    let mut r = [0; 3];
    // SAFETY: estrutura do tamanho público (104 bytes) e textos vivos; os handles são do filho novo.
    unsafe {
        assert_eq!(size_of::<Partida>(), 104);
        let mut primaria = null_mut();
        assert_ne!(DuplicateTokenEx(f, 0xf01ff, null(), 2, 1, &mut primaria), 0);
        let certo = CreateProcessAsUserW(primaria, null(), linha.as_mut_ptr(), null(), null(), herda, sinais, null(), null(), &p, &mut r);
        let e = GetLastError();
        CloseHandle(primaria);
        if certo == 0 {
            return e;
        }
        cuidar(r[0] as H, r[1] as H);
        CloseHandle(r[0] as H);
        CloseHandle(r[1] as H);
        0
    }
}

/// Quantas fichas cada filho experimenta: duas respostas de dois bits por ficha não cabem, uma sim.
const POR_VEZ: usize = 14;
const CHEGOU: u32 = 0x1000_0000;

const BAIXA: u32 = 0x1000;

/// Baixa a integridade deste processo depois de nascido: com ela desde o começo, ele nem começa.
fn baixar() {
    let sid: [u8; 12] = [1, 1, 0, 0, 0, 0, 0, 16, 0, 0x10, 0, 0];
    let rotulo = (sid.as_ptr(), 0x20usize);
    let mut h = null_mut();
    // SAFETY: rótulo no formato público (endereço do SID e atributos), vivo durante a chamada.
    unsafe {
        assert_ne!(OpenProcessToken(GetCurrentProcess(), 0x88, &mut h), 0);
        assert_ne!(SetTokenInformation(h, 25, (&raw const rotulo).cast(), 16), 0, "baixar: {}", GetLastError());
        CloseHandle(h);
    }
}

/// Roda com uma ficha enfraquecida. Os argumentos são o que fazer e os handles recebidos; o código de
/// saída tem dois bits para cada um.
pub fn filho() -> ! {
    let a: Vec<String> = std::env::args().skip(4).collect();
    let mut r = CHEGOU;
    if a[0].ends_with("-baixo") {
        baixar();
    }
    for (i, h) in a[1..].iter().enumerate() {
        let h = usize::from_str_radix(h, 16).expect("handle") as H;
        let v = if a[0].starts_with("agir") {
            // 3: recusado.
            agir(h).unwrap_or(3)
        } else {
            match dar(h) {
                0 => 2,
                1314 => 1,
                // A ficha foi aceita; o filho é que não alcança o programa.
                5 => 0,
                _ => 3,
            }
        };
        r |= v << (2 * i);
    }
    std::process::exit(r as i32)
}

/// Processos com fichas enfraquecidas tentam usar outras, mais fortes, iguais e mais fracas.
fn cruzar(v: &[(H, Ficha)]) {
    for modo in ["agir", "dar", "agir-baixo", "dar-baixo"] {
        println!("{modo}: por processo, o que o Windows responde para cada ficha e se ela cabe na dele");
        let (mut certas, mut total) = (0, 0);
        for (i, (h, minha)) in v.iter().enumerate().take(if modo.starts_with("agir") { 40 } else { 16 }) {
            let alvos: Vec<usize> = (0..POR_VEZ).map(|k| (i / 2 * 5 + k) % v.len()).collect();
            let args: String = alvos.iter().map(|a| format!(" {:x}", v[*a].0 as usize)).collect();
            let mut saiu = 0;
            // SAFETY: handles nossos e do filho.
            let e = unsafe {
                alvos.iter().for_each(|a| assert_ne!(SetHandleInformation(v[*a].0, 1, 1), 0));
                nascer(*h, &format!("1 1 emprestar-filho {modo}{args}"), |p, _| {
                    if WaitForSingleObject(p, 5000) != 0 {
                        TerminateProcess(p, 1);
                    }
                    GetExitCodeProcess(p, &mut saiu);
                })
            };
            if e != 0 || saiu & 0xf000_0000 != CHEGOU {
                println!("{i:2}: não rodou ({e}, {saiu:#x})");
                continue;
            }
            let dele: String = (0..POR_VEZ).map(|k| char::from(b'0' + (saiu >> (2 * k) & 3) as u8)).collect();
            let mut minha = minha.clone();
            if modo.ends_with("-baixo") {
                minha.integridade = minha.integridade.min(BAIXA);
            }
            let nosso: String = alvos.iter().map(|a| {
                let f = &v[*a].1;
                let pode = if modo.starts_with("agir") { f.serve_a(&minha) } else { f.serve_a_filho_de(&minha) };
                if pode { '2' } else { '1' }
            }).collect();
            certas += dele.chars().zip(nosso.chars()).filter(|(a, b)| a == b || *a == '0' && *b == '2').count();
            total += POR_VEZ;
            println!("{i:2}: {dele} {nosso} alvos {}.. | integridade {:#x}, restritos {}, privilégios {:#x}", alvos[0], minha.integridade, minha.restritos.len(), minha.privilegios_que_tem);
        }
        println!("{certas} de {total} como a nossa regra");
    }
}

pub fn medir(semente: u64) {
    let mut s = Sorte(semente);
    let v = fichas(&mut s);
    // SAFETY: a ficha deste processo, só para consulta e cópia.
    let minha = unsafe {
        let mut h = null_mut();
        assert_ne!(OpenProcessToken(GetCurrentProcess(), 0xf01ff, &mut h), 0);
        h
    };
    println!("ficha: agir (erro ou nível), dar a um filho, e o que ela tem");
    for (i, (h, f)) in v.iter().enumerate() {
        let nega = f.grupos.iter().filter(|g| g.1 & 0x10 != 0).count();
        println!(
            "{i:2}: agir {:?}  dar {}  | integridade {:#x}, restritos {}{}, só negam {nega}{}, privilégios {:#x} de {:#x}",
            agir(*h), dar(*h), f.integridade, f.restritos.len(), if f.restringe_so_gravar { " (só gravar)" } else { "" },
            if f.usuario_so_nega { " e o usuário" } else { "" }, f.privilegios, f.privilegios_que_tem
        );
    }
    println!("direitos genéricos em uma ficha");
    for pedido in [0x8000_0000u32, 0x4000_0000, 0x2000_0000, 0x1000_0000, 0x0200_0000, 0, 0x200, 0x1_0000] {
        // SAFETY: handles locais, abertos e fechados aqui.
        unsafe {
            let (mut a, mut b) = (null_mut(), null_mut());
            let ra = OpenProcessToken(GetCurrentProcess(), pedido, &mut a);
            let ea = GetLastError();
            let rb = DuplicateTokenEx(minha, pedido, null(), 2, 2, &mut b);
            let eb = GetLastError();
            let ver = |r: i32, h: H, e: u32| if r == 0 { Err(e) } else { crate::donos::resposta(h).1.map(|x| format!("{:#x}", x.0)) };
            println!("{pedido:#010x}: abrir {:?}, copiar {:?}", ver(ra, a, ea), ver(rb, b, eb));
        }
    }
    so_identificar(minha);
    cruzar(&v);
}

/// O que é recusado a uma thread que age com uma ficha que só diz quem é.
fn so_identificar(minha: H) {
    let z = |t: &str| -> Vec<u16> { t.encode_utf16().chain([0]).collect() };
    let arquivo = std::env::current_exe().expect("programa");
    let (arquivo, evento) = (z(arquivo.to_str().expect("caminho comum")), z(&format!("basculante-{}", std::process::id())));
    // SAFETY: handles nossos; a thread volta à ficha do processo no fim.
    unsafe {
        let guardado = CreateEventW(null(), 1, 0, evento.as_ptr());
        for nivel in [1, 2] {
            let mut f = null_mut();
            assert_ne!(DuplicateTokenEx(minha, 0xf01ff, null(), nivel, 2, &mut f), 0);
            assert_ne!(SetThreadToken(null(), f), 0);
            let e = |certo: bool| if certo { 0 } else { GetLastError() };
            let (mut a, mut b, mut c) = (null_mut(), null_mut(), null_mut());
            let r = [
                ("abrir arquivo", e(CreateFileW(arquivo.as_ptr(), 0x8000_0000, 7, null(), 3, 0, null_mut()) != -1isize as H)),
                ("abrir evento", e(!OpenEventW(0x10_0000, 0, evento.as_ptr()).is_null())),
                ("criar evento sem nome", e(!CreateEventW(null(), 1, 0, null()).is_null())),
                ("criar evento que existe", e(!CreateEventW(null(), 1, 0, evento.as_ptr()).is_null())),
                ("abrir o processo", e(!OpenProcess(0x1000, 0, std::process::id()).is_null())),
                ("abrir chave", RegOpenKeyExW(0x8000_0002usize as H, z("SOFTWARE").as_ptr(), 0, 0x2_0019, &mut a)),
                ("abrir a ficha do processo", e(OpenProcessToken(GetCurrentProcess(), 8, &mut b) != 0)),
                ("abrir a ficha da thread como ela", e(OpenThreadToken(GetCurrentThread(), 8, 0, &mut c) != 0)),
                ("copiar para um nível maior", e(DuplicateTokenEx(f, 8, null(), 2, 2, &mut c) != 0)),
                ("copiar para ficha de processo", e(DuplicateTokenEx(f, 8, null(), 2, 1, &mut c) != 0)),
                ("duplicar o evento", e(DuplicateHandle(GetCurrentProcess(), guardado, GetCurrentProcess(), &mut c, 0, 0, 2) != 0)),
            ];
            assert_ne!(SetThreadToken(null(), null_mut()), 0);
            println!("com uma ficha de nível {nivel}: {}", r.iter().map(|(n, e)| format!("{n} {e}")).collect::<Vec<_>>().join(", "));
        }
    }
}
