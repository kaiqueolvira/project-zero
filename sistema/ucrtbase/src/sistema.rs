//! Começo e fim do programa, ambiente, sinais e threads.

use crate::base::*;
use crate::descritores::{caminho, encurtar};
use crate::memoria::malloc;
use crate::texto::*;
use alloc::string::String;
use alloc::vec::Vec;
use core::ptr::{null, null_mut};

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn ExitProcess(c: u32) -> !;
    fn GetCommandLineW() -> *const u16;
    fn GetModuleFileNameW(m: usize, p: *mut u16, n: u32) -> u32;
    fn GetEnvironmentStringsW() -> *const u16;
    fn FreeEnvironmentStringsW(p: *const u16) -> i32;
    fn SetEnvironmentVariableW(n: *const u16, v: *const u16) -> i32;
    fn CreateThread(
        s: usize,
        pilha: usize,
        f: unsafe extern "system" fn(*mut Nova) -> u32,
        p: *mut Nova,
        op: u32,
        id: *mut u32,
    ) -> Handle;
    fn ExitThread(c: u32) -> !;
    fn CloseHandle(h: Handle) -> i32;
    fn GetModuleHandleExW(op: u32, a: usize, m: *mut usize) -> i32;
    fn FreeLibraryAndExitThread(m: usize, c: u32) -> !;
    fn FreeLibrary(m: usize) -> i32;
    fn SetConsoleCtrlHandler(f: Option<unsafe extern "system" fn(u32) -> i32>, poe: i32) -> i32;
    fn GetCurrentProcessId() -> u32;
}

// ---- Ambiente ----

/// Lista de textos `NOME=valor`, com o ponteiro nulo no fim.
struct Lista<T>(Vec<*mut T>);
static CURTO: Global<Lista<u8>> = Global::new(Lista(Vec::new()));
static LARGO: Global<Lista<u16>> = Global::new(Lista(Vec::new()));
static P_CURTO: Global<*mut *mut u8> = Global::new(null_mut());
static P_LARGO: Global<*mut *mut u16> = Global::new(null_mut());
static TRAVA_AMBIENTE: Trava = Trava::new();

unsafe fn copia<T: Letra>(v: &[T]) -> *mut T {
    let p: *mut T = malloc(size_of_val(v)).cast();
    if !p.is_null() {
        core::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len())
    }
    p
}
unsafe fn carregar() {
    let l = &mut (*LARGO.p()).0;
    if !l.is_empty() {
        return;
    }
    let b = GetEnvironmentStringsW();
    let mut p = b;
    while !p.is_null() && *p != 0 {
        let n = tamanho(p) + 1;
        // Os nomes que começam por `=` guardam a pasta de cada unidade e não aparecem.
        if *p != 61 {
            l.push(copia(core::slice::from_raw_parts(p, n)))
        }
        p = p.add(n);
    }
    FreeEnvironmentStringsW(b);
    l.push(null_mut());
    P_LARGO.por(l.as_mut_ptr());
}
unsafe fn carregar_curto() {
    let c = &mut (*CURTO.p()).0;
    if !c.is_empty() {
        return;
    }
    carregar();
    for p in (*LARGO.p()).0.iter().filter(|p| !p.is_null()) {
        c.push(copia(&encurtar(*p)))
    }
    c.push(null_mut());
    P_CURTO.por(c.as_mut_ptr());
}
fn sem_caixa(c: u16) -> u16 {
    crate::letras::minuscula(c)
}
unsafe fn achar<T: Letra>(l: &[*mut T], nome: &[T]) -> Option<usize> {
    l.iter().position(|p| {
        !p.is_null()
            && nome.iter().enumerate().all(|(i, c)| {
                let d = *p.add(i);
                d.n() != 0 && sem_caixa(d.n()) == sem_caixa(c.n())
            })
            && (*p.add(nome.len())).n() == 61
    })
}
/// Valor de uma variável, para uso daqui.
pub unsafe fn variavel(n: &str) -> Option<Vec<u16>> {
    let _p = TRAVA_AMBIENTE.prender();
    carregar();
    let n: Vec<u16> = n.encode_utf16().collect();
    let l = &(*LARGO.p()).0;
    achar(l, &n).map(|i| fatia(l[i].add(n.len() + 1)).to_vec())
}
unsafe fn trocar<T: Letra>(l: &mut Vec<*mut T>, p: &Global<*mut *mut T>, texto: &[T], nome: usize) {
    if l.is_empty() {
        return;
    }
    let tem_valor = texto[nome + 1].n() != 0;
    match achar(l, &texto[..nome]) {
        // O texto antigo continua válido para quem ainda o usa.
        Some(i) => {
            if tem_valor {
                l[i] = copia(texto)
            } else {
                l.remove(i);
            }
        }
        None => {
            if tem_valor {
                let i = l.len() - 1;
                l.insert(i, copia(texto))
            }
        }
    }
    p.por(l.as_mut_ptr());
}
/// `t` é `NOME=valor` com o zero final.
unsafe fn por_variavel(t: &[u16]) -> i32 {
    let Some(i) = t.iter().position(|c| *c == 61).filter(|i| *i > 0) else {
        anotar(EINVAL);
        return -1;
    };
    let _p = TRAVA_AMBIENTE.prender();
    carregar();
    trocar(&mut (*LARGO.p()).0, &P_LARGO, t, i);
    trocar(&mut (*CURTO.p()).0, &P_CURTO, &encurtar(t.as_ptr()), i);
    let mut nome = t[..i].to_vec();
    nome.push(0);
    SetEnvironmentVariableW(
        nome.as_ptr(),
        if t[i + 1] == 0 {
            null()
        } else {
            t[i + 1..].as_ptr()
        },
    );
    0
}
unsafe fn com_zero(t: &[u16]) -> Vec<u16> {
    let mut v = t.to_vec();
    v.push(0);
    v
}
unsafe fn por_par(n: &[u16], v: &[u16]) -> i32 {
    if n.is_empty() || n.contains(&61) {
        anotar(EINVAL);
        return EINVAL;
    }
    let mut t = n.to_vec();
    t.push(61);
    t.extend_from_slice(v);
    t.push(0);
    if por_variavel(&t) == 0 {
        0
    } else {
        (*eu()).errno
    }
}
unsafe fn pegar<T: Letra>(l: &[*mut T], n: *const T) -> *const T {
    achar(l, fatia(n)).map_or(null(), |i| l[i].add(tamanho(n) + 1))
}
unsafe fn pegar_em<T: Letra>(quanto: *mut usize, d: *mut T, cabe: usize, v: *const T) -> i32 {
    exigir!(!quanto.is_null(), EINVAL);
    *quanto = 0;
    exigir!(d.is_null() == (cabe == 0), EINVAL);
    if !d.is_null() {
        *d = T::de(0)
    }
    if v.is_null() {
        return 0;
    }
    *quanto = tamanho(v) + 1;
    if cabe == 0 {
        return 0;
    }
    if *quanto > cabe {
        return ERANGE;
    }
    core::ptr::copy_nonoverlapping(v, d, *quanto);
    0
}
unsafe fn pegar_copia<T: Letra>(d: *mut *mut T, quanto: *mut usize, v: *const T) -> i32 {
    exigir!(!d.is_null(), EINVAL);
    *d = null_mut();
    if !quanto.is_null() {
        *quanto = 0
    }
    if v.is_null() {
        return 0;
    }
    let n = tamanho(v) + 1;
    *d = copia(core::slice::from_raw_parts(v, n));
    if !quanto.is_null() {
        *quanto = n
    }
    0
}
unsafe fn no_caminho<T: Letra>(arq: *const T, var: &str) -> Option<Vec<u16>> {
    #[link(name = "kernel32", kind = "raw-dylib")]
    extern "system" {
        fn GetFileAttributesW(n: *const u16) -> u32;
    }
    let arq: Vec<u16> = if size_of::<T>() == 2 {
        fatia(arq).iter().map(|c| c.n()).collect()
    } else {
        let mut v = caminho(arq.cast());
        v.pop();
        v
    };
    if arq.is_empty() {
        return None;
    }
    let existe = |t: &[u16]| GetFileAttributesW(com_zero(t).as_ptr()) != u32::MAX;
    if existe(&arq) {
        #[link(name = "kernel32", kind = "raw-dylib")]
        extern "system" {
            fn GetFullPathNameW(n: *const u16, t: u32, p: *mut u16, f: *mut *mut u16) -> u32;
        }
        let mut b = alloc::vec![0; 0x7fff];
        let n = GetFullPathNameW(com_zero(&arq).as_ptr(), 0x7fff, b.as_mut_ptr(), null_mut());
        b.truncate(n as usize);
        return Some(b);
    }
    for p in variavel(var)?.split(|c| *c == 59).filter(|p| !p.is_empty()) {
        let mut t = p.to_vec();
        if !matches!(t.last(), Some(92 | 47 | 58)) {
            t.push(92)
        }
        t.extend(&arq);
        if existe(&t) {
            return Some(t);
        }
    }
    None
}

// ---- Argumentos ----

static QUANTOS: Global<i32> = Global::new(0);
static ARGS_CURTOS: Global<*mut *mut u8> = Global::new(null_mut());
static ARGS_LARGOS: Global<*mut *mut u16> = Global::new(null_mut());
static PROGRAMA: Global<Vec<u16>> = Global::new(Vec::new());
static PROGRAMA_CURTO: Global<Vec<u8>> = Global::new(Vec::new());
static P_PROGRAMA: Global<*const u16> = Global::new(null());
static P_PROGRAMA_CURTO: Global<*const u8> = Global::new(null());

/// Separa a linha de comando pelas regras documentadas. O segundo valor marca o que estava entre
/// aspas, e por isso não é expandido.
fn separar(l: &[u16]) -> Vec<(Vec<u16>, bool)> {
    let mut v = Vec::new();
    let mut i = 0;
    let letra = |i: usize| l.get(i).copied().unwrap_or(0);
    // O nome do programa só conhece aspas.
    let mut t = Vec::new();
    let mut dentro = false;
    while letra(i) != 0 && (dentro || letra(i) > 32) {
        if letra(i) == 34 {
            dentro = !dentro
        } else {
            t.push(letra(i))
        }
        i += 1
    }
    v.push((t, true));
    loop {
        while matches!(letra(i), 32 | 9) {
            i += 1
        }
        if letra(i) == 0 {
            return v;
        }
        let mut t = Vec::new();
        let mut dentro = false;
        let mut aspas = false;
        loop {
            let mut barras = 0;
            while letra(i) == 92 {
                barras += 1;
                i += 1
            }
            let mut copia = true;
            if letra(i) == 34 {
                if barras % 2 == 0 {
                    aspas = true;
                    if dentro && letra(i + 1) == 34 {
                        i += 1
                    } else {
                        copia = false;
                        dentro = !dentro
                    }
                }
                barras /= 2;
            }
            t.extend(core::iter::repeat_n(92, barras));
            let c = letra(i);
            if c == 0 || !dentro && matches!(c, 32 | 9) {
                break;
            }
            if copia {
                t.push(c)
            }
            i += 1;
        }
        v.push((t, aspas));
    }
}
/// Troca `*` e `?` pelos nomes que existem, em ordem.
unsafe fn expandir(v: Vec<(Vec<u16>, bool)>) -> Vec<Vec<u16>> {
    use crate::disco::nomes;
    let mut r = Vec::new();
    for (i, (t, aspas)) in v.into_iter().enumerate() {
        if i == 0 || aspas || !t.iter().any(|c| matches!(c, 42 | 63)) {
            r.push(t);
            continue;
        }
        let pasta = t
            .iter()
            .rposition(|c| matches!(c, 92 | 47 | 58))
            .map_or(0, |k| k + 1);
        let mut achados: Vec<Vec<u16>> = nomes(&com_zero(&t))
            .into_iter()
            .filter(|n| *n != [46] && *n != [46, 46])
            .collect();
        achados.sort_by_key(|n| n.iter().map(|c| sem_caixa(*c)).collect::<Vec<_>>());
        if achados.is_empty() {
            r.push(t);
            continue;
        }
        r.extend(achados.into_iter().map(|n| [&t[..pasta], &n].concat()));
    }
    r
}
unsafe fn configurar(modo: i32) -> Vec<Vec<u16>> {
    if P_PROGRAMA.ler().is_null() {
        let mut b = alloc::vec![0u16; 0x7fff];
        let n = GetModuleFileNameW(0, b.as_mut_ptr(), 0x7fff);
        b.truncate(n as usize + 1);
        *PROGRAMA.p() = b;
        P_PROGRAMA.por((*PROGRAMA.p()).as_ptr());
        *PROGRAMA_CURTO.p() = encurtar(P_PROGRAMA.ler());
        P_PROGRAMA_CURTO.por((*PROGRAMA_CURTO.p()).as_ptr());
    }
    if modo == 0 {
        return Vec::new();
    }
    let l = GetCommandLineW();
    let v = separar(if l.is_null() || *l == 0 {
        fatia(P_PROGRAMA.ler())
    } else {
        fatia(l)
    });
    let v = if modo == 2 {
        expandir(v)
    } else {
        v.into_iter().map(|t| t.0).collect()
    };
    QUANTOS.por(v.len() as i32);
    v
}

// ---- Fim do programa ----

type Funcao = unsafe extern "C-unwind" fn();
type FuncaoE = unsafe extern "C-unwind" fn() -> i32;
/// Tabela que pertence ao programa; o conteúdo é nosso: começo, próximo e fim.
type Tabela = [*mut Option<FuncaoE>; 3];
static AO_SAIR: Global<Tabela> = Global::new([null_mut(); 3]);
static AO_SAIR_RAPIDO: Global<Tabela> = Global::new([null_mut(); 3]);
static TRAVA_SAIR: Trava = Trava::new();
static AO_SAIR_THREAD: Global<Option<unsafe extern "system" fn(usize, u32, usize)>> =
    Global::new(None);
static SAINDO: Global<bool> = Global::new(false);

unsafe fn registrar(t: *mut Tabela, f: Option<FuncaoE>) -> i32 {
    if t.is_null() {
        return -1;
    }
    let _p = TRAVA_SAIR.prender();
    let t = &mut *t;
    if t[1] == t[2] {
        let n = t[2].offset_from(t[0]) as usize;
        let novo = if n == 0 { 32 } else { n * 2 };
        let p: *mut Option<FuncaoE> = malloc(novo * 8).cast();
        if p.is_null() {
            return -1;
        }
        core::ptr::copy_nonoverlapping(t[0], p, n);
        crate::memoria::free(t[0].cast());
        *t = [p, p.add(n), p.add(novo)];
    }
    *t[1] = f;
    t[1] = t[1].add(1);
    0
}
unsafe fn executar(t: *mut Tabela) -> i32 {
    if t.is_null() {
        return -1;
    }
    // Uma função pode registrar outra enquanto roda.
    loop {
        let f = {
            let _p = TRAVA_SAIR.prender();
            let t = &mut *t;
            if t[0].is_null() || t[1] == t[0] {
                *t = [null_mut(); 3];
                return 0;
            }
            t[1] = t[1].sub(1);
            (*t[1]).take()
        };
        if let Some(f) = f {
            f();
        }
    }
}
unsafe fn sair(c: i32, rapido: bool, limpa: bool, volta: bool) {
    if limpa && !SAINDO.ler() {
        SAINDO.por(!volta);
        if !rapido {
            if let Some(f) = AO_SAIR_THREAD.p().replace(None) {
                f(0, 0, 0)
            }
        }
        executar(if rapido {
            AO_SAIR_RAPIDO.p()
        } else {
            AO_SAIR.p()
        });
        if !rapido {
            crate::fluxos::terminar()
        }
    }
    if !volta {
        ExitProcess(c as u32)
    }
}

// ---- Sinais ----

const PADRAO: usize = 0;
const IGNORA: usize = 1;
const PEGA: usize = 2;
type Tratador = unsafe extern "C-unwind" fn(i32, i32);
/// Do processo todo: interrupção, término, quebra e desistência.
static GERAIS: Global<[usize; 23]> = Global::new([0; 23]);
static COM_TELA: Global<bool> = Global::new(false);
const FPE: i32 = 8;
/// Exceções que viram sinal: código, sinal e subcódigo de conta.
const DE_EXCECAO: [(u32, i32, i32); 12] = [
    (0xc000_0005, 11, 0),
    (0xc000_001d, 4, 0),
    (0xc000_0096, 4, 0),
    (0xc000_008d, FPE, 0x82),
    (0xc000_008e, FPE, 0x83),
    (0xc000_008f, FPE, 0x86),
    (0xc000_0090, FPE, 0x81),
    (0xc000_0091, FPE, 0x84),
    (0xc000_0092, FPE, 0x8a),
    (0xc000_0093, FPE, 0x85),
    (0xc000_02b4, FPE, 0x8e),
    (0xc000_02b5, FPE, 0x8d),
];
unsafe fn lugar(s: i32) -> Option<*mut usize> {
    match s {
        2 | 15 | 21 => Some(&raw mut (*GERAIS.p())[s as usize]),
        6 | 22 => Some(&raw mut (*GERAIS.p())[22]),
        4 | 8 | 11 => Some(
            &raw mut (*eu()).livre[match s {
                4 => 0,
                8 => 1,
                _ => 2,
            }],
        ),
        _ => None,
    }
}
unsafe extern "system" fn da_tela(t: u32) -> i32 {
    let s = if t == 0 { 2 } else { 21 };
    let p = &raw mut (*GERAIS.p())[s];
    match *p {
        PADRAO => 0,
        IGNORA => 1,
        f => {
            *p = PADRAO;
            core::mem::transmute::<usize, Tratador>(f)(s as i32, 0);
            1
        }
    }
}
unsafe fn sinalizar(s: i32) -> i32 {
    let Some(p) = lugar(s) else {
        invalido(EINVAL);
        return -1;
    };
    let f = *p;
    if f == IGNORA {
        return 0;
    }
    if f == PADRAO {
        sair(3, true, false, false);
    }
    *p = PADRAO;
    if s == FPE {
        let antes = core::mem::replace(&mut (*eu()).livre[3], 0x8c);
        core::mem::transmute::<usize, Tratador>(f)(s, 0x8c);
        (*eu()).livre[3] = antes;
    } else {
        core::mem::transmute::<usize, Tratador>(f)(s, 0)
    }
    0
}
static AO_ABORTAR: Global<u32> = Global::new(3);

/// Filtro do começo do programa: transforma exceção em sinal.
unsafe fn filtrar(c: u32, p: *const usize) -> i32 {
    const PROCURA: i32 = 0;
    const CONTINUA: i32 = -1;
    let Some((_, s, sub)) = DE_EXCECAO.iter().find(|e| e.0 == c) else {
        return PROCURA;
    };
    let Some(l) = lugar(*s) else { return PROCURA };
    match *l {
        PADRAO => PROCURA,
        IGNORA => CONTINUA,
        f => {
            *l = PADRAO;
            let antes = core::mem::replace(&mut (*eu()).livre[4], p as usize);
            (*eu()).livre[3] = *sub as usize;
            core::mem::transmute::<usize, Tratador>(f)(*s, *sub);
            (*eu()).livre[4] = antes;
            CONTINUA
        }
    }
}

// ---- Threads ----

#[repr(C)]
pub struct Nova {
    funcao: usize,
    valor: usize,
    modulo: usize,
    fecha: bool,
    h: Handle,
}
unsafe extern "system" fn comeco(p: *mut Nova) -> u32 {
    let n = &*p;
    let e = eu();
    (*e).livre[5] = p as usize;
    if n.fecha {
        core::mem::transmute::<usize, unsafe extern "C-unwind" fn(usize)>(n.funcao)(n.valor);
        _endthread();
        0
    } else {
        let r = core::mem::transmute::<usize, unsafe extern "system-unwind" fn(usize) -> u32>(
            n.funcao,
        )(n.valor);
        fim_thread(r)
    }
}
unsafe fn criar(
    f: usize,
    v: usize,
    s: usize,
    pilha: u32,
    op: u32,
    id: *mut u32,
    fecha: bool,
) -> Handle {
    let mut m = 0;
    GetModuleHandleExW(4, f, &mut m);
    let p: *mut Nova = malloc(size_of::<Nova>()).cast();
    if p.is_null() {
        return 0;
    }
    *p = Nova {
        funcao: f,
        valor: v,
        modulo: m,
        fecha,
        h: 0,
    };
    const SUSPENSA: u32 = 4;
    let h = CreateThread(
        s,
        pilha as usize,
        comeco,
        p,
        op | if fecha { SUSPENSA } else { 0 },
        id,
    );
    if h == 0 {
        anotar_sistema();
        crate::memoria::free(p.cast());
        if m != 0 {
            FreeLibrary(m);
        }
        return 0;
    }
    if fecha {
        #[link(name = "kernel32", kind = "raw-dylib")]
        extern "system" {
            fn ResumeThread(h: Handle) -> u32;
        }
        (*p).h = h;
        ResumeThread(h);
    }
    h
}
unsafe fn fim_thread(c: u32) -> ! {
    let p = (*eu()).livre[5] as *mut Nova;
    if p.is_null() {
        ExitThread(c)
    }
    let Nova {
        modulo, fecha, h, ..
    } = *p;
    (*eu()).livre[5] = 0;
    crate::memoria::free(p.cast());
    if fecha {
        CloseHandle(h);
    }
    if modulo != 0 {
        FreeLibraryAndExitThread(modulo, c)
    }
    ExitThread(c)
}

// ---- Textos de erro ----

const ERROS: &[&str] = &[
    "No error",
    "Operation not permitted",
    "No such file or directory",
    "No such process",
    "Interrupted function call",
    "Input/output error",
    "No such device or address",
    "Arg list too long",
    "Exec format error",
    "Bad file descriptor",
    "No child processes",
    "Resource temporarily unavailable",
    "Not enough space",
    "Permission denied",
    "Bad address",
    DESCONHECIDO,
    "Resource device",
    "File exists",
    "Improper link",
    "No such device",
    "Not a directory",
    "Is a directory",
    "Invalid argument",
    "Too many open files in system",
    "Too many open files",
    "Inappropriate I/O control operation",
    DESCONHECIDO,
    "File too large",
    "No space left on device",
    "Invalid seek",
    "Read-only file system",
    "Too many links",
    "Broken pipe",
    "Domain error",
    "Result too large",
    DESCONHECIDO,
    "Resource deadlock avoided",
    DESCONHECIDO,
    "Filename too long",
    "No locks available",
    "Function not implemented",
    "Directory not empty",
    "Illegal byte sequence",
];
const ERROS_100: &[&str] = &[
    "address in use",
    "address not available",
    "address family not supported",
    "connection already in progress",
    "bad message",
    "operation canceled",
    "connection aborted",
    "connection refused",
    "connection reset",
    "destination address required",
    "host unreachable",
    "identifier removed",
    "operation in progress",
    "already connected",
    "too many symbolic link levels",
    "message size",
    "network down",
    "network reset",
    "network unreachable",
    "no buffer space",
    "no message available",
    "no link",
    "no message",
    "no protocol option",
    "no stream resources",
    "not a stream",
    "not connected",
    "state not recoverable",
    "not a socket",
    "not supported",
    "operation not supported",
    DESCONHECIDO,
    "value too large",
    "owner dead",
    "protocol error",
    "protocol not supported",
    "wrong protocol type",
    "stream timeout",
    "timed out",
    "text file busy",
    "operation would block",
];
const DESCONHECIDO: &str = "Unknown error";
fn texto_erro(e: i32) -> &'static str {
    let i = e as usize;
    ERROS
        .get(i)
        .or_else(|| ERROS_100.get(i.wrapping_sub(100)))
        .copied()
        .unwrap_or(DESCONHECIDO)
}
unsafe fn entregar_erro<T: Letra>(d: *mut T, cabe: usize, t: &str) -> i32 {
    exigir!(!d.is_null() && cabe > 0, EINVAL);
    let n = t.len().min(cabe - 1);
    for (i, c) in t.bytes().take(n).enumerate() {
        *d.add(i) = T::de(c as u16)
    }
    *d.add(n) = T::de(0);
    0
}
unsafe fn com_prefixo(s: Option<String>) -> String {
    let e = texto_erro((*eu()).errno);
    match s {
        Some(s) => alloc::format!("{s}: {e}\n"),
        None => alloc::format!("{e}\n"),
    }
}

type Termina = unsafe extern "C-unwind" fn();
const TERMINA: usize = 6;

api! {
    fn __p__environ() -> *mut *mut *mut u8 { P_CURTO.p() }
    fn __p__wenviron() -> *mut *mut *mut u16 { P_LARGO.p() }
    fn _initialize_narrow_environment() -> i32 { let _p = TRAVA_AMBIENTE.prender(); carregar_curto(); 0 }
    fn _initialize_wide_environment() -> i32 { let _p = TRAVA_AMBIENTE.prender(); carregar(); 0 }
    fn _get_initial_narrow_environment() -> *mut *mut u8 { _initialize_narrow_environment(); P_CURTO.ler() }
    fn _get_initial_wide_environment() -> *mut *mut u16 { _initialize_wide_environment(); P_LARGO.ler() }
    fn getenv(n: *const u8) -> *const u8 { exigir!(!n.is_null(), null()); let _p = TRAVA_AMBIENTE.prender(); carregar_curto(); pegar(&(*CURTO.p()).0, n) }
    fn _wgetenv(n: *const u16) -> *const u16 { exigir!(!n.is_null(), null()); let _p = TRAVA_AMBIENTE.prender(); carregar(); pegar(&(*LARGO.p()).0, n) }
    fn getenv_s(q: *mut usize, d: *mut u8, cabe: usize, n: *const u8) -> i32 { exigir!(!n.is_null(), EINVAL); pegar_em(q, d, cabe, getenv(n)) }
    fn _wgetenv_s(q: *mut usize, d: *mut u16, cabe: usize, n: *const u16) -> i32 { exigir!(!n.is_null(), EINVAL); pegar_em(q, d, cabe, _wgetenv(n)) }
    fn _dupenv_s(d: *mut *mut u8, q: *mut usize, n: *const u8) -> i32 { exigir!(!n.is_null(), EINVAL); pegar_copia(d, q, getenv(n)) }
    fn _wdupenv_s(d: *mut *mut u16, q: *mut usize, n: *const u16) -> i32 { exigir!(!n.is_null(), EINVAL); pegar_copia(d, q, _wgetenv(n)) }
    fn _putenv(t: *const u8) -> i32 { exigir!(!t.is_null(), -1); por_variavel(&caminho(t)) }
    fn _wputenv(t: *const u16) -> i32 { exigir!(!t.is_null(), -1); por_variavel(&com_zero(fatia(t))) }
    fn _putenv_s(n: *const u8, v: *const u8) -> i32 {
        exigir!(!n.is_null() && !v.is_null(), EINVAL);
        let (n, v) = (caminho(n), caminho(v));
        por_par(fatia(n.as_ptr()), fatia(v.as_ptr()))
    }
    fn _wputenv_s(n: *const u16, v: *const u16) -> i32 { exigir!(!n.is_null() && !v.is_null(), EINVAL); por_par(fatia(n), fatia(v)) }
    fn _searchenv_s(n: *const u8, v: *const u8, d: *mut u8, cabe: usize) -> i32 {
        exigir!(!n.is_null() && !d.is_null() && cabe > 0, EINVAL);
        *d = 0;
        let Some(r) = no_caminho(n, &String::from_utf8_lossy(fatia(v))) else { anotar(ENOENT); return ENOENT };
        let r = encurtar(com_zero(&r).as_ptr());
        exigir!(r.len() <= cabe, ERANGE, ERANGE);
        core::ptr::copy_nonoverlapping(r.as_ptr(), d, r.len());
        0
    }
    fn _wsearchenv_s(n: *const u16, v: *const u16, d: *mut u16, cabe: usize) -> i32 {
        exigir!(!n.is_null() && !d.is_null() && cabe > 0, EINVAL);
        *d = 0;
        let Some(r) = no_caminho(n, &String::from_utf16_lossy(fatia(v))) else { anotar(ENOENT); return ENOENT };
        let r = com_zero(&r);
        exigir!(r.len() <= cabe, ERANGE, ERANGE);
        core::ptr::copy_nonoverlapping(r.as_ptr(), d, r.len());
        0
    }
    fn _searchenv(n: *const u8, v: *const u8, d: *mut u8) { _searchenv_s(n, v, d, 260); }
    fn _wsearchenv(n: *const u16, v: *const u16, d: *mut u16) { _wsearchenv_s(n, v, d, 260); }

    fn _configure_narrow_argv(m: i32) -> i32 {
        exigir!((0..=2).contains(&m), EINVAL);
        let mut l: Vec<*mut u8> = configurar(m).iter().map(|t| copia(&encurtar(com_zero(t).as_ptr()))).collect();
        if m != 0 { l.push(null_mut()); ARGS_CURTOS.por(l.leak().as_mut_ptr()) }
        0
    }
    fn _configure_wide_argv(m: i32) -> i32 {
        exigir!((0..=2).contains(&m), EINVAL);
        let mut l: Vec<*mut u16> = configurar(m).iter().map(|t| copia(&com_zero(t))).collect();
        if m != 0 { l.push(null_mut()); ARGS_LARGOS.por(l.leak().as_mut_ptr()) }
        0
    }
    fn __p___argc() -> *mut i32 { QUANTOS.p() }
    fn __p___argv() -> *mut *mut *mut u8 { ARGS_CURTOS.p() }
    fn __p___wargv() -> *mut *mut *mut u16 { ARGS_LARGOS.p() }
    fn __p__pgmptr() -> *mut *const u8 { P_PROGRAMA_CURTO.p() }
    fn __p__wpgmptr() -> *mut *const u16 { P_PROGRAMA.p() }
    fn _get_pgmptr(p: *mut *const u8) -> i32 { exigir!(!p.is_null(), EINVAL); *p = P_PROGRAMA_CURTO.ler(); 0 }
    fn _get_wpgmptr(p: *mut *const u16) -> i32 { exigir!(!p.is_null(), EINVAL); *p = P_PROGRAMA.ler(); 0 }
    fn __p__acmdln() -> *mut *const u8 { static P: Global<*const u8> = Global::new(null()); if P.ler().is_null() { P.por(copia(&encurtar(GetCommandLineW()))) } P.p() }
    fn __p__wcmdln() -> *mut *const u16 { static P: Global<*const u16> = Global::new(null()); P.por(GetCommandLineW()); P.p() }
    fn _get_narrow_winmain_command_line() -> *const u8 {
        let l = fatia(*__p__acmdln());
        depois_do_nome(l).as_ptr()
    }
    fn _get_wide_winmain_command_line() -> *const u16 { depois_do_nome(core::slice::from_raw_parts(GetCommandLineW(), tamanho(GetCommandLineW()) + 1)).as_ptr() }
    fn _set_app_type(t: i32) { COM_TELA.por(t == 1) }
    fn _query_app_type() -> i32 { if COM_TELA.ler() { 1 } else { 2 } }

    fn _initterm(a: *const Option<Funcao>, b: *const Option<Funcao>) { let mut p = a; while p != b { if let Some(f) = *p { f() } p = p.add(1) } }
    fn _initterm_e(a: *const Option<FuncaoE>, b: *const Option<FuncaoE>) -> i32 {
        let mut p = a;
        while p != b { if let Some(f) = *p { let r = f(); if r != 0 { return r; } } p = p.add(1) }
        0
    }
    fn _initialize_onexit_table(t: *mut Tabela) -> i32 { if t.is_null() { return -1; }
        if (*t)[0] == (*t)[2] { *t = [null_mut(); 3] } 0 }
    fn _register_onexit_function(t: *mut Tabela, f: Option<FuncaoE>) -> i32 { registrar(t, f) }
    fn _execute_onexit_table(t: *mut Tabela) -> i32 { executar(t) }
    fn _crt_atexit(f: Option<FuncaoE>) -> i32 { registrar(AO_SAIR.p(), f) }
    fn _crt_at_quick_exit(f: Option<FuncaoE>) -> i32 { registrar(AO_SAIR_RAPIDO.p(), f) }
    fn _register_thread_local_exe_atexit_callback(f: Option<unsafe extern "system" fn(usize, u32, usize)>) { AO_SAIR_THREAD.por(f) }
    fn exit(c: i32) { sair(c, false, true, false) }
    fn _exit(c: i32) { sair(c, true, false, false) }
    fn _Exit(c: i32) { sair(c, true, false, false) }
    fn quick_exit(c: i32) { sair(c, true, true, false) }
    fn _cexit() { sair(0, false, true, true) }
    fn _c_exit() {}
    fn abort() {
        if (*GERAIS.p())[22] != PADRAO { sinalizar(22); }
        if AO_ABORTAR.ler() & 2 != 0 { fim_rapido() }
        sair(3, true, false, false)
    }
    fn _set_abort_behavior(v: u32, m: u32) -> u32 { let a = AO_ABORTAR.ler(); AO_ABORTAR.por(a & !m | v & m); a }
    fn _assert(m: *const u8, f: *const u8, l: u32) {
        let t = alloc::format!("Assertion failed: {}, file {}, line {l}\n", String::from_utf8_lossy(fatia(m)), String::from_utf8_lossy(fatia(f)));
        crate::fluxos::escrever(2, t.as_bytes());
        abort()
    }
    fn _wassert(m: *const u16, f: *const u16, l: u32) {
        let t = alloc::format!("Assertion failed: {}, file {}, line {l}\n", String::from_utf16_lossy(fatia(m)), String::from_utf16_lossy(fatia(f)));
        crate::fluxos::escrever(2, t.as_bytes());
        abort()
    }
    fn terminate() { let f = (*eu()).livre[TERMINA]; if f != 0 { core::mem::transmute::<usize, Termina>(f)() } abort() }
    fn set_terminate(f: usize) -> usize { core::mem::replace(&mut (*eu()).livre[TERMINA], f) }
    fn _get_terminate() -> usize { (*eu()).livre[TERMINA] }
    fn _set_error_mode(m: i32) -> i32 { static M: Global<i32> = Global::new(0); exigir!((0..=3).contains(&m), -1); if m == 3 { M.ler() } else { M.p().replace(m) } }

    fn signal(s: i32, f: usize) -> usize {
        if f == PEGA || f == 3 || f == 4 { anotar(EINVAL); return usize::MAX; }
        let Some(p) = lugar(s) else { anotar(EINVAL); return usize::MAX };
        if s == 2 || s == 21 { static POSTO: Global<bool> = Global::new(false); if !POSTO.ler() { POSTO.por(SetConsoleCtrlHandler(Some(da_tela), 1) != 0) } }
        core::mem::replace(&mut *p, f)
    }
    fn raise(s: i32) -> i32 { sinalizar(s) }
    fn __fpecode() -> *mut i32 { (&raw mut (*eu()).livre[3]).cast() }
    fn __pxcptinfoptrs() -> *mut usize { &raw mut (*eu()).livre[4] }
    fn _seh_filter_exe(c: u32, p: *const usize) -> i32 { filtrar(c, p) }
    fn _seh_filter_dll(c: u32, p: *const usize) -> i32 { if c == 0xe06d_7363 { filtrar(c, p) } else { 0 } }

    fn _beginthreadex(s: usize, pilha: u32, f: usize, v: usize, op: u32, id: *mut u32) -> Handle { exigir!(f != 0, 0); criar(f, v, s, pilha, op, id, false) }
    fn _beginthread(f: usize, pilha: u32, v: usize) -> Handle { exigir!(f != 0, INVALIDO); match criar(f, v, 0, pilha, 0, null_mut(), true) { 0 => INVALIDO, h => h } }
    fn _endthreadex(c: u32) { fim_thread(c) }
    fn _endthread() { fim_thread(0) }
    fn _getpid() -> u32 { GetCurrentProcessId() }
    fn getpid() -> u32 { GetCurrentProcessId() }
    fn __threadid() -> u32 { #[link(name = "kernel32", kind = "raw-dylib")] extern "system" { fn GetCurrentThreadId() -> u32; } GetCurrentThreadId() }
    fn __threadhandle() -> isize { -2 }

    fn strerror(e: i32) -> *const u8 { let p = (&raw mut (*eu()).texto).cast(); entregar_erro(p, 256, texto_erro(e)); p }
    fn _wcserror(e: i32) -> *const u16 { let p = (&raw mut (*eu()).texto_largo).cast(); entregar_erro(p, 256, texto_erro(e)); p }
    fn strerror_s(p: *mut u8, n: usize, e: i32) -> i32 { entregar_erro(p, n, texto_erro(e)) }
    fn _wcserror_s(p: *mut u16, n: usize, e: i32) -> i32 { entregar_erro(p, n, texto_erro(e)) }
    fn _strerror(s: *const u8) -> *const u8 {
        let t = com_prefixo(if s.is_null() || *s == 0 { None } else { Some(String::from_utf8_lossy(fatia(s)).into_owned()) });
        let p = (&raw mut (*eu()).texto).cast(); entregar_erro(p, 256, &t); p
    }
    fn _strerror_s(p: *mut u8, n: usize, s: *const u8) -> i32 { entregar_erro(p, n, &com_prefixo(if s.is_null() || *s == 0 { None } else { Some(String::from_utf8_lossy(fatia(s)).into_owned()) })) }
    fn __sys_nerr() -> *mut i32 { static N: Global<i32> = Global::new(43); N.p() }
    fn __sys_errlist() -> *mut *const u8 {
        static T: Global<[*const u8; 44]> = Global::new([null(); 44]);
        for i in 0..44 { if (*T.p())[i].is_null() { let mut v = texto_erro(i as i32).as_bytes().to_vec(); v.push(0); (*T.p())[i] = copia(&v) } }
        T.p().cast()
    }
    fn _resetstkoflw() -> i32 { 1 }
    fn _is_exception_typeof(_a: usize, _b: usize) -> i32 { 0 }
}
fn depois_do_nome<T: Letra>(l: &[T]) -> &[T] {
    let mut dentro = false;
    let mut i = 0;
    while l[i].n() != 0 && (dentro || l[i].n() > 32) {
        if l[i].n() == 34 {
            dentro = !dentro
        }
        i += 1
    }
    while l[i].n() != 0 && l[i].n() <= 32 {
        i += 1
    }
    &l[i..]
}
