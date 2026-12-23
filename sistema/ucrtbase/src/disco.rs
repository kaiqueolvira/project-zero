//! Arquivos e pastas pelo nome: `stat`, `_findfirst`, `_mkdir`, `remove`, `_fullpath`.

use crate::base::*;
use crate::descritores::*;
use crate::memoria::malloc;
use crate::texto::*;
use alloc::vec::Vec;
use core::ptr::{null, null_mut};

#[repr(C)]
#[derive(Clone, Copy)]
struct Achado {
    atributos: u32,
    tempos: [[u32; 2]; 3],
    alto: u32,
    baixo: u32,
    r: [u32; 2],
    nome: [u16; 260],
    curto: [u16; 14],
}
#[repr(C)]
#[derive(Default)]
struct Ficha {
    atributos: u32,
    tempos: [[u32; 2]; 3],
    volume: u32,
    alto: u32,
    baixo: u32,
    ligacoes: u32,
    indice: [u32; 2],
}

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetFileAttributesW(n: *const u16) -> u32;
    fn SetFileAttributesW(n: *const u16, a: u32) -> i32;
    fn DeleteFileW(n: *const u16) -> i32;
    fn MoveFileExW(a: *const u16, b: *const u16, op: u32) -> i32;
    fn CreateDirectoryW(n: *const u16, s: usize) -> i32;
    fn RemoveDirectoryW(n: *const u16) -> i32;
    fn GetCurrentDirectoryW(n: u32, p: *mut u16) -> u32;
    fn SetCurrentDirectoryW(n: *const u16) -> i32;
    fn GetFullPathNameW(n: *const u16, t: u32, p: *mut u16, f: *mut *mut u16) -> u32;
    fn FindFirstFileW(n: *const u16, a: *mut Achado) -> Handle;
    fn FindNextFileW(h: Handle, a: *mut Achado) -> i32;
    fn FindClose(h: Handle) -> i32;
    fn CreateFileW(
        n: *const u16,
        acesso: u32,
        divide: u32,
        s: *const Seguranca,
        como: u32,
        op: u32,
        m: Handle,
    ) -> Handle;
    fn GetFileInformationByHandle(h: Handle, f: *mut Ficha) -> i32;
    fn GetFileType(h: Handle) -> u32;
    fn SetFileTime(h: Handle, c: *const u64, a: *const u64, g: *const u64) -> i32;
    fn GetSystemTimeAsFileTime(t: *mut u64);
    fn GetLogicalDrives() -> u32;
}
const SO_LEITURA: u32 = 1;
const PASTA: u32 = 0x10;

fn feito(r: i32) -> i32 {
    if r != 0 {
        0
    } else {
        anotar_sistema();
        -1
    }
}
/// Segundos desde 1970 de um tempo de arquivo; zero continua zero.
fn segundos(t: [u32; 2]) -> i64 {
    let t = (t[1] as u64) << 32 | t[0] as u64;
    if t == 0 {
        0
    } else {
        (t as i64 - 116_444_736_000_000_000).div_euclid(10_000_000)
    }
}

/// O que `stat` devolve, no maior formato.
struct Estado {
    volume: u32,
    modo: u16,
    ligacoes: i16,
    tamanho: i64,
    tempos: [i64; 3],
}
unsafe fn executavel(n: &[u16]) -> bool {
    let ponto = n.iter().rposition(|c| *c == 46);
    ponto.is_some_and(|i| {
        ["exe", "bat", "cmd", "com"].iter().any(|e| {
            n[i + 1..]
                .iter()
                .map(|c| (*c as u8 as char).to_ascii_lowercase() as u16)
                .eq(e.encode_utf16())
        })
    })
}
fn modo(atributos: u32, executa: bool) -> u16 {
    let m = if atributos & PASTA != 0 {
        0x4000 | 0o111
    } else {
        0x8000
    } | 0o444
        | if atributos & SO_LEITURA == 0 {
            0o222
        } else {
            0
        };
    m | if executa { 0o111 } else { 0 }
}
unsafe fn estado_por_nome(n: *const u16) -> Option<Estado> {
    let t = fatia(n);
    if t.iter().any(|c| *c == 42 || *c == 63) {
        anotar(ENOENT);
        (*eu()).doserrno = 2;
        return None;
    }
    let h = CreateFileW(n, 0x80, 7, null(), 3, 0x0200_0000, 0);
    if h == INVALIDO {
        anotar_sistema();
        anotar(ENOENT);
        return None;
    }
    let letra = if t.get(1) == Some(&58) {
        t[0]
    } else {
        let mut b = [0u16; 270];
        if GetCurrentDirectoryW(270, b.as_mut_ptr()) != 0 && b[1] == 58 {
            b[0]
        } else {
            0
        }
    };
    let volume = if letra == 0 {
        0
    } else {
        (letra as u32 | 32).wrapping_sub(97)
    };
    let r = estado(h, volume, executavel(t));
    CloseHandle(h);
    // A tela e os canos não ficam em unidade nenhuma.
    r.map(|e| Estado {
        volume: if e.modo & 0xf000 == 0x2000 {
            u32::MAX
        } else {
            e.volume
        },
        ..e
    })
}
unsafe fn estado(h: Handle, volume: u32, executa: bool) -> Option<Estado> {
    match GetFileType(h) & 0x7fff {
        1 => {}
        t @ (2 | 3) => {
            return Some(Estado {
                volume,
                modo: if t == 2 { 0x2000 } else { 0x1000 },
                ligacoes: 1,
                tamanho: 0,
                tempos: [0; 3],
            })
        }
        0 => {
            anotar(EBADF);
            return None;
        }
        _ => {
            anotar_sistema();
            return None;
        }
    }
    let mut f = Ficha::default();
    if GetFileInformationByHandle(h, &mut f) == 0 {
        anotar_sistema();
        return None;
    }
    let grava = segundos(f.tempos[2]);
    let outro = |t| if t == [0, 0] { grava } else { segundos(t) };
    Some(Estado {
        volume,
        modo: modo(f.atributos, executa),
        ligacoes: 1,
        tamanho: if f.atributos & PASTA != 0 {
            0
        } else {
            (f.alto as i64) << 32 | f.baixo as i64
        },
        tempos: [outro(f.tempos[1]), grava, outro(f.tempos[0])],
    })
}
/// Escreve o estado em um dos quatro formatos: tamanho e tempos de 32 ou 64 bits.
unsafe fn entregar(e: Option<Estado>, d: *mut u8, grande: bool, tempo_longo: bool) -> i32 {
    let (onde, tempos) = if grande { (24, 32) } else { (20, 24) };
    let cada = if tempo_longo { 8 } else { 4 };
    let total = (tempos + 3 * cada + 7) & !7;
    core::ptr::write_bytes(d, 0, if grande || tempo_longo { total } else { 36 });
    let Some(e) = e else { return -1 };
    if !grande && e.tamanho > i32::MAX as i64 {
        anotar(132);
        return -1;
    }
    d.cast::<u32>().write_unaligned(e.volume);
    d.add(6).cast::<u16>().write_unaligned(e.modo);
    d.add(8).cast::<i16>().write_unaligned(e.ligacoes);
    d.add(16).cast::<u32>().write_unaligned(e.volume);
    if grande {
        d.add(onde).cast::<i64>().write_unaligned(e.tamanho)
    } else {
        d.add(onde).cast::<i32>().write_unaligned(e.tamanho as i32)
    }
    for (i, t) in e.tempos.iter().enumerate() {
        let p = d.add(tempos + i * cada);
        if tempo_longo {
            p.cast::<i64>().write_unaligned(*t)
        } else {
            p.cast::<i32>().write_unaligned(*t as i32)
        }
    }
    0
}
unsafe fn por_descritor(fd: i32) -> Option<Estado> {
    aberto(fd)?;
    let h = _get_osfhandle(fd) as Handle;
    let especial = GetFileType(h) & 0x7fff != 1;
    estado(h, if especial { fd as u32 } else { 0 }, false)
}
macro_rules! estados {
    ($($curto:ident $larga:ident $fd:ident $grande:literal $longo:literal;)*) => { api! { $(
        fn $curto(n: *const u8, d: *mut u8) -> i32 { exigir!(!n.is_null() && !d.is_null(), -1); entregar(estado_por_nome(caminho(n).as_ptr()), d, $grande, $longo) }
        fn $larga(n: *const u16, d: *mut u8) -> i32 { exigir!(!n.is_null() && !d.is_null(), -1); entregar(estado_por_nome(n), d, $grande, $longo) }
        fn $fd(fd: i32, d: *mut u8) -> i32 { exigir!(!d.is_null(), -1); entregar(por_descritor(fd), d, $grande, $longo) }
    )* } };
}
estados! {
    _stat64 _wstat64 _fstat64 true true;
    _stat64i32 _wstat64i32 _fstat64i32 false true;
    _stat32 _wstat32 _fstat32 false false;
    _stat32i64 _wstat32i64 _fstat32i64 true false;
}

unsafe fn entregar_achado<T: Letra>(a: &Achado, d: *mut u8, grande: bool, longo: bool) {
    let atributos = if a.atributos == 0x80 { 0 } else { a.atributos };
    d.cast::<u32>().write_unaligned(atributos);
    let mut p = if longo { 8 } else { 4 };
    for t in [a.tempos[0], a.tempos[1], a.tempos[2]] {
        let s = if t == [0, 0] { -1 } else { segundos(t) };
        if longo {
            d.add(p).cast::<i64>().write_unaligned(s);
            p += 8
        } else {
            d.add(p).cast::<i32>().write_unaligned(s as i32);
            p += 4
        }
    }
    if grande {
        d.add(p)
            .cast::<u64>()
            .write_unaligned((a.alto as u64) << 32 | a.baixo as u64);
        p += 8
    } else {
        d.add(p).cast::<u32>().write_unaligned(a.baixo);
        p += 4
    }
    let q = d.add(p).cast::<T>();
    if size_of::<T>() == 2 {
        copiar_nome(q, &a.nome)
    } else {
        copiar_nome(q, &encurtar(a.nome.as_ptr()))
    }
}
unsafe fn copiar_nome<T: Letra, U: Letra>(d: *mut T, s: &[U]) {
    for (i, c) in s.iter().take(260).enumerate() {
        *d.add(i) = T::de(c.n());
        if c.n() == 0 {
            break;
        }
    }
}
unsafe fn procurar<T: Letra>(n: *const u16, d: *mut u8, grande: bool, longo: bool) -> isize {
    let mut a: Achado = core::mem::zeroed();
    let h = FindFirstFileW(n, &mut a);
    if h == INVALIDO {
        erro_busca();
        return -1;
    }
    entregar_achado::<T>(&a, d, grande, longo);
    h as isize
}
unsafe fn proximo<T: Letra>(h: isize, d: *mut u8, grande: bool, longo: bool) -> i32 {
    exigir!(h != -1 && h != 0, -1);
    let mut a: Achado = core::mem::zeroed();
    if FindNextFileW(h as Handle, &mut a) == 0 {
        erro_busca();
        return -1;
    }
    entregar_achado::<T>(&a, d, grande, longo);
    0
}
unsafe fn erro_busca() {
    match GetLastError() {
        2 | 3 | 18 | 53 => anotar(ENOENT),
        8 => anotar(ENOMEM),
        _ => anotar(EINVAL),
    }
}
macro_rules! buscas {
    ($($p:ident $s:ident $wp:ident $ws:ident $grande:literal $longo:literal;)*) => { api! { $(
        fn $p(n: *const u8, d: *mut u8) -> isize { exigir!(!n.is_null() && !d.is_null(), -1); procurar::<u8>(caminho(n).as_ptr(), d, $grande, $longo) }
        fn $s(h: isize, d: *mut u8) -> i32 { exigir!(!d.is_null(), -1); proximo::<u8>(h, d, $grande, $longo) }
        fn $wp(n: *const u16, d: *mut u8) -> isize { exigir!(!n.is_null() && !d.is_null(), -1); procurar::<u16>(n, d, $grande, $longo) }
        fn $ws(h: isize, d: *mut u8) -> i32 { exigir!(!d.is_null(), -1); proximo::<u16>(h, d, $grande, $longo) }
    )* } };
}
buscas! {
    _findfirst64 _findnext64 _wfindfirst64 _wfindnext64 true true;
    _findfirst64i32 _findnext64i32 _wfindfirst64i32 _wfindnext64i32 false true;
    _findfirst32 _findnext32 _wfindfirst32 _wfindnext32 false false;
    _findfirst32i64 _findnext32i64 _wfindfirst32i64 _wfindnext32i64 true false;
}

unsafe fn pasta_atual() -> Vec<u16> {
    let n = GetCurrentDirectoryW(0, null_mut());
    let mut v = alloc::vec![0; n as usize + 1];
    let n = GetCurrentDirectoryW(v.len() as u32, v.as_mut_ptr());
    v.truncate(n as usize);
    v.push(0);
    v
}
/// Entrega um texto com o zero final: na memória dada ou em uma nova.
unsafe fn entregar_texto<T: Letra>(d: *mut T, cabe: usize, v: &[T], minimo: usize) -> *mut T {
    let mut d = d;
    if d.is_null() {
        d = malloc(v.len().max(minimo) * size_of::<T>()).cast();
        if d.is_null() {
            return d;
        }
    } else if v.len() > cabe {
        *d = T::de(0);
        anotar(ERANGE);
        return null_mut();
    }
    core::ptr::copy_nonoverlapping(v.as_ptr(), d, v.len());
    d
}
unsafe fn completo(n: *const u16) -> Option<Vec<u16>> {
    let q = GetFullPathNameW(n, 0, null_mut(), null_mut());
    if q == 0 {
        anotar_sistema();
        return None;
    }
    let mut v = alloc::vec![0; q as usize + 1];
    let k = GetFullPathNameW(n, v.len() as u32, v.as_mut_ptr(), null_mut());
    v.truncate(k as usize);
    v.push(0);
    Some(v)
}
unsafe fn acesso(n: *const u16, m: i32) -> i32 {
    exigir!(!n.is_null() && m & !6 == 0, EINVAL);
    let a = GetFileAttributesW(n);
    if a == u32::MAX {
        anotar_sistema();
        return (*eu()).errno;
    }
    if a & PASTA == 0 && a & SO_LEITURA != 0 && m & 2 != 0 {
        (*eu()).doserrno = 5;
        anotar(EACCES);
        return EACCES;
    }
    0
}
unsafe fn mudar_pasta(n: *const u16) -> i32 {
    feito(SetCurrentDirectoryW(n))
}
unsafe fn permitir(n: *const u16, m: i32) -> i32 {
    let a = GetFileAttributesW(n);
    if a == u32::MAX {
        anotar_sistema();
        return -1;
    }
    feito(SetFileAttributesW(
        n,
        if m & 0x80 != 0 {
            a & !SO_LEITURA
        } else {
            a | SO_LEITURA
        },
    ))
}
unsafe fn datar(h: Handle, t: *const [i64; 2]) -> i32 {
    let mut agora = 0;
    GetSystemTimeAsFileTime(&mut agora);
    let de = |s: i64| (s * 10_000_000 + 116_444_736_000_000_000) as u64;
    let v = if t.is_null() {
        [agora; 2]
    } else {
        [de((*t)[0]), de((*t)[1])]
    };
    if SetFileTime(h, null(), &v[0], &v[1]) == 0 {
        anotar(EINVAL);
        return -1;
    }
    0
}
unsafe fn datar_nome(n: *const u16, t: *const [i64; 2]) -> i32 {
    let fd = abrir_largo(n, 2 | O_BINARIO, 0x40, 0);
    if fd < 0 {
        return -1;
    }
    let r = datar(_get_osfhandle(fd) as Handle, t);
    fechar(fd);
    r
}
unsafe fn longos(t: *const [i32; 2]) -> Option<[i64; 2]> {
    if t.is_null() {
        None
    } else {
        Some([(*t)[0] as i64, (*t)[1] as i64])
    }
}

/// Divide um caminho em unidade, pasta, nome e extensão: posições onde cada parte termina.
unsafe fn partes<T: Letra>(p: &[T]) -> [usize; 4] {
    let unidade = if p.get(1).is_some_and(|c| c.n() == 58) {
        2
    } else {
        0
    };
    let barra = |c: &T| c.n() == 92 || c.n() == 47;
    let pasta = p
        .iter()
        .rposition(barra)
        .map_or(unidade, |i| (i + 1).max(unidade));
    let nome = p[pasta..]
        .iter()
        .rposition(|c| c.n() == 46)
        .map_or(p.len(), |i| pasta + i);
    [unidade, pasta, nome, p.len()]
}
unsafe fn dividir<T: Letra>(p: *const T, d: [*mut T; 4], cabe: [usize; 4]) -> i32 {
    for i in 0..4 {
        exigir!(d[i].is_null() == (cabe[i] == 0), EINVAL);
    }
    exigir!(!p.is_null(), EINVAL);
    let p = fatia(p);
    let fim = partes(p);
    let mut de = 0;
    let mut r = 0;
    for i in 0..4 {
        if !d[i].is_null() {
            let t = &p[de..fim[i]];
            if t.len() >= cabe[i] {
                r = ERANGE;
                break;
            }
            core::ptr::copy_nonoverlapping(t.as_ptr(), d[i], t.len());
            *d[i].add(t.len()) = T::de(0);
        }
        de = fim[i];
    }
    if r != 0 {
        for i in 0..4 {
            if !d[i].is_null() {
                *d[i] = T::de(0)
            }
        }
        anotar(r)
    }
    r
}
unsafe fn juntar<T: Letra>(
    d: *mut T,
    cabe: usize,
    u: *const T,
    p: *const T,
    n: *const T,
    e: *const T,
) -> i32 {
    exigir!(!d.is_null() && cabe > 0, EINVAL);
    let parte = |s: *const T| if s.is_null() { &[][..] } else { fatia(s) };
    let mut v: Vec<T> = Vec::new();
    if let Some(c) = parte(u).first() {
        v.push(*c);
        v.push(T::de(58))
    }
    v.extend_from_slice(parte(p));
    if parte(p).last().is_some_and(|c| c.n() != 92 && c.n() != 47) {
        v.push(T::de(92))
    }
    v.extend_from_slice(parte(n));
    if parte(e).first().is_some_and(|c| c.n() != 46) {
        v.push(T::de(46))
    }
    v.extend_from_slice(parte(e));
    v.push(T::de(0));
    if v.len() > cabe {
        *d = T::de(0);
        invalido(ERANGE);
        return ERANGE;
    }
    core::ptr::copy_nonoverlapping(v.as_ptr(), d, v.len());
    0
}
/// `XXXXXX` do fim vira uma letra e o número do processo.
unsafe fn modelo<T: Letra>(d: *mut T, cabe: usize, existe: impl Fn(*const T) -> bool) -> i32 {
    #[link(name = "kernel32", kind = "raw-dylib")]
    extern "system" {
        fn GetCurrentThreadId() -> u32;
    }
    exigir!(!d.is_null() && cabe > 0, EINVAL);
    let n = tamanho_ate(d, cabe);
    if n == cabe || n < 6 || (1..=6).any(|i| (*d.add(n - i)).n() != 88) {
        *d = T::de(0);
        invalido(EINVAL);
        return EINVAL;
    }
    let mut k = GetCurrentThreadId();
    for i in 1..=5 {
        *d.add(n - i) = T::de(48 + (k % 10) as u16);
        k /= 10
    }
    for l in 97..=122 {
        *d.add(n - 6) = T::de(l);
        if !existe(d) {
            return 0;
        }
    }
    *d = T::de(0);
    anotar(EEXIST);
    EEXIST
}
const L: usize = 0x7fff;

api! {
    fn _unlink(n: *const u8) -> i32 { exigir!(!n.is_null(), -1); _wunlink(caminho(n).as_ptr()) }
    fn _wunlink(n: *const u16) -> i32 { feito(DeleteFileW(n)) }
    fn unlink(n: *const u8) -> i32 { _unlink(n) }
    fn remove(n: *const u8) -> i32 { _unlink(n) }
    fn _wremove(n: *const u16) -> i32 { _wunlink(n) }
    fn rename(a: *const u8, b: *const u8) -> i32 { exigir!(!a.is_null() && !b.is_null(), -1); _wrename(caminho(a).as_ptr(), caminho(b).as_ptr()) }
    fn _wrename(a: *const u16, b: *const u16) -> i32 { exigir!(!a.is_null() && !b.is_null(), -1); feito(MoveFileExW(a, b, 2)) }
    fn _mkdir(n: *const u8) -> i32 { exigir!(!n.is_null(), -1); _wmkdir(caminho(n).as_ptr()) }
    fn _wmkdir(n: *const u16) -> i32 { feito(CreateDirectoryW(n, 0)) }
    fn _rmdir(n: *const u8) -> i32 { exigir!(!n.is_null(), -1); _wrmdir(caminho(n).as_ptr()) }
    fn _wrmdir(n: *const u16) -> i32 { feito(RemoveDirectoryW(n)) }
    fn _chdir(n: *const u8) -> i32 { exigir!(!n.is_null(), -1); mudar_pasta(caminho(n).as_ptr()) }
    fn _wchdir(n: *const u16) -> i32 { exigir!(!n.is_null(), -1); mudar_pasta(n) }
    fn _getcwd(d: *mut u8, n: i32) -> *mut u8 { exigir!(d.is_null() || n > 0, null_mut()); entregar_texto(d, n as usize, &encurtar(pasta_atual().as_ptr()), n.max(0) as usize) }
    fn _wgetcwd(d: *mut u16, n: i32) -> *mut u16 { exigir!(d.is_null() || n > 0, null_mut()); entregar_texto(d, n as usize, &pasta_atual(), n.max(0) as usize) }
    fn _getdcwd(u: i32, d: *mut u8, n: i32) -> *mut u8 { if u != 0 && u != _getdrive() { anotar(EACCES); return null_mut(); } _getcwd(d, n) }
    fn _wgetdcwd(u: i32, d: *mut u16, n: i32) -> *mut u16 { if u != 0 && u != _getdrive() { anotar(EACCES); return null_mut(); } _wgetcwd(d, n) }
    fn _getdrive() -> i32 { let v = pasta_atual(); if v.get(1) == Some(&58) { (v[0] as i32 | 32) - 96 } else { 0 } }
    fn _chdrive(u: i32) -> i32 {
        if !(1..=26).contains(&u) { (*eu()).doserrno = 15; invalido(EACCES); return -1; }
        mudar_pasta([64 + u as u16, 58, 0].as_ptr())
    }
    fn _getdrives() -> u32 { GetLogicalDrives() }
    fn _access(n: *const u8, m: i32) -> i32 { if _access_s(n, m) == 0 { 0 } else { -1 } }
    fn _waccess(n: *const u16, m: i32) -> i32 { if acesso(n, m) == 0 { 0 } else { -1 } }
    fn _access_s(n: *const u8, m: i32) -> i32 { exigir!(!n.is_null(), EINVAL); acesso(caminho(n).as_ptr(), m) }
    fn _waccess_s(n: *const u16, m: i32) -> i32 { acesso(n, m) }
    fn _chmod(n: *const u8, m: i32) -> i32 { exigir!(!n.is_null(), -1); permitir(caminho(n).as_ptr(), m) }
    fn _wchmod(n: *const u16, m: i32) -> i32 { exigir!(!n.is_null(), -1); permitir(n, m) }
    fn _findclose(h: isize) -> i32 { if FindClose(h as Handle) != 0 { return 0; } anotar(EINVAL); -1 }
    fn _fullpath(d: *mut u8, n: *const u8, cabe: usize) -> *mut u8 {
        if n.is_null() || *n == 0 { return _getcwd(d, cabe.min(L) as i32); }
        exigir!(d.is_null() || cabe > 0, null_mut());
        completo(caminho(n).as_ptr()).map_or(null_mut(), |v| entregar_texto(d, cabe, &encurtar(v.as_ptr()), 0))
    }
    fn _wfullpath(d: *mut u16, n: *const u16, cabe: usize) -> *mut u16 {
        if n.is_null() || *n == 0 { return _wgetcwd(d, cabe.min(L) as i32); }
        exigir!(d.is_null() || cabe > 0, null_mut());
        completo(n).map_or(null_mut(), |v| entregar_texto(d, cabe, &v, 0))
    }
    fn _utime64(n: *const u8, t: *const [i64; 2]) -> i32 { exigir!(!n.is_null(), -1); datar_nome(caminho(n).as_ptr(), t) }
    fn _wutime64(n: *const u16, t: *const [i64; 2]) -> i32 { exigir!(!n.is_null(), -1); datar_nome(n, t) }
    fn _futime64(fd: i32, t: *const [i64; 2]) -> i32 { if aberto(fd).is_none() { return -1; } datar(_get_osfhandle(fd) as Handle, t) }
    fn _utime32(n: *const u8, t: *const [i32; 2]) -> i32 { exigir!(!n.is_null(), -1); let v = longos(t); datar_nome(caminho(n).as_ptr(), v.as_ref().map_or(null(), |v| v)) }
    fn _wutime32(n: *const u16, t: *const [i32; 2]) -> i32 { exigir!(!n.is_null(), -1); let v = longos(t); datar_nome(n, v.as_ref().map_or(null(), |v| v)) }
    fn _futime32(fd: i32, t: *const [i32; 2]) -> i32 { let v = longos(t); _futime64(fd, v.as_ref().map_or(null(), |v| v)) }
    fn _splitpath(p: *const u8, a: *mut u8, b: *mut u8, c: *mut u8, d: *mut u8) { let n = |p: *mut u8| if p.is_null() { 0 } else { L }; dividir(p, [a, b, c, d], [n(a), n(b), n(c), n(d)]); }
    fn _wsplitpath(p: *const u16, a: *mut u16, b: *mut u16, c: *mut u16, d: *mut u16) { let n = |p: *mut u16| if p.is_null() { 0 } else { L }; dividir(p, [a, b, c, d], [n(a), n(b), n(c), n(d)]); }
    fn _splitpath_s(p: *const u8, a: *mut u8, na: usize, b: *mut u8, nb: usize, c: *mut u8, nc: usize, d: *mut u8, nd: usize) -> i32 { dividir(p, [a, b, c, d], [na, nb, nc, nd]) }
    fn _wsplitpath_s(p: *const u16, a: *mut u16, na: usize, b: *mut u16, nb: usize, c: *mut u16, nc: usize, d: *mut u16, nd: usize) -> i32 { dividir(p, [a, b, c, d], [na, nb, nc, nd]) }
    fn _makepath(d: *mut u8, u: *const u8, p: *const u8, n: *const u8, e: *const u8) { juntar(d, L, u, p, n, e); }
    fn _wmakepath(d: *mut u16, u: *const u16, p: *const u16, n: *const u16, e: *const u16) { juntar(d, L, u, p, n, e); }
    fn _makepath_s(d: *mut u8, cabe: usize, u: *const u8, p: *const u8, n: *const u8, e: *const u8) -> i32 { juntar(d, cabe, u, p, n, e) }
    fn _wmakepath_s(d: *mut u16, cabe: usize, u: *const u16, p: *const u16, n: *const u16, e: *const u16) -> i32 { juntar(d, cabe, u, p, n, e) }
    fn _mktemp_s(d: *mut u8, n: usize) -> i32 { modelo(d, n, |p| GetFileAttributesW(caminho(p).as_ptr()) != u32::MAX) }
    fn _wmktemp_s(d: *mut u16, n: usize) -> i32 { modelo(d, n, |p| GetFileAttributesW(p) != u32::MAX) }
    fn _mktemp(d: *mut u8) -> *mut u8 { exigir!(!d.is_null(), null_mut()); if _mktemp_s(d, tamanho(d) + 1) == 0 { d } else { null_mut() } }
    fn _wmktemp(d: *mut u16) -> *mut u16 { exigir!(!d.is_null(), null_mut()); if _wmktemp_s(d, tamanho(d) + 1) == 0 { d } else { null_mut() } }
}
/// Nomes que combinam com um modelo, na ordem do sistema.
pub unsafe fn nomes(m: &[u16]) -> Vec<Vec<u16>> {
    let mut a: Achado = core::mem::zeroed();
    let h = FindFirstFileW(m.as_ptr(), &mut a);
    let mut v = Vec::new();
    if h == INVALIDO {
        return v;
    }
    loop {
        v.push(fatia(a.nome.as_ptr()).to_vec());
        if FindNextFileW(h, &mut a) == 0 {
            break;
        }
    }
    FindClose(h);
    v
}
