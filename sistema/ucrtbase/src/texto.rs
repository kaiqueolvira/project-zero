//! Texto terminado em zero, curto (`u8`) e largo (`u16`), com o mesmo código para os dois.

use crate::base::*;
use crate::converte::largo;
use crate::costumes::{chave, em_ordem_simples, ordenar};
use crate::letras::*;
use crate::memoria::pegar;
use alloc::vec::Vec;
use core::ptr::{null, null_mut};

pub trait Letra: Copy + PartialEq + PartialOrd + 'static {
    fn de(c: u16) -> Self;
    fn n(self) -> u16;
    /// Onde a thread guarda a posição de `strtok`.
    unsafe fn palavra() -> *mut *mut Self;
}
impl Letra for u8 {
    fn de(c: u16) -> Self {
        c as u8
    }
    fn n(self) -> u16 {
        self as u16
    }
    unsafe fn palavra() -> *mut *mut u8 {
        &raw mut (*eu()).palavra
    }
}
impl Letra for u16 {
    fn de(c: u16) -> Self {
        c
    }
    fn n(self) -> u16 {
        self
    }
    unsafe fn palavra() -> *mut *mut u16 {
        &raw mut (*eu()).palavra_larga
    }
}

pub unsafe fn tamanho<T: Letra>(s: *const T) -> usize {
    let mut n = 0;
    while (*s.add(n)).n() != 0 {
        n += 1
    }
    n
}
pub unsafe fn tamanho_ate<T: Letra>(s: *const T, max: usize) -> usize {
    let mut n = 0;
    while n < max && (*s.add(n)).n() != 0 {
        n += 1
    }
    n
}
pub unsafe fn fatia<'a, T: Letra>(s: *const T) -> &'a [T] {
    core::slice::from_raw_parts(s, tamanho(s))
}

fn igual(c: u16) -> u16 {
    c
}
unsafe fn comparar<T: Letra>(a: *const T, b: *const T, max: usize, f: fn(u16) -> u16) -> i32 {
    for i in 0..max {
        let (x, y) = (f((*a.add(i)).n()), f((*b.add(i)).n()));
        if x != y {
            return x as i32 - y as i32;
        }
        if x == 0 {
            break;
        }
    }
    0
}
fn sinal(n: i32) -> i32 {
    n.signum()
}

unsafe fn achar<T: Letra>(mut s: *const T, c: u16) -> *const T {
    loop {
        if (*s).n() == c {
            return s;
        }
        if (*s).n() == 0 {
            return null();
        }
        s = s.add(1);
    }
}
unsafe fn achar_ultimo<T: Letra>(s: *const T, c: u16) -> *const T {
    let mut i = tamanho(s) as isize;
    while i >= 0 {
        if (*s.offset(i)).n() == c {
            return s.offset(i);
        }
        i -= 1
    }
    null()
}
unsafe fn achar_texto<T: Letra>(a: *const T, b: *const T) -> *const T {
    let (x, y) = (fatia(a), fatia(b));
    if y.is_empty() {
        return a;
    }
    x.windows(y.len())
        .position(|w| w == y)
        .map_or(null(), |i| a.add(i))
}
/// Quantos do começo estão (ou não) no conjunto.
unsafe fn extensao<T: Letra>(s: *const T, conjunto: *const T, dentro: bool) -> usize {
    let c = fatia(conjunto);
    fatia(s)
        .iter()
        .take_while(|l| c.contains(l) == dentro)
        .count()
}
unsafe fn proxima<T: Letra>(s: *mut T, conjunto: *const T, onde: *mut *mut T) -> *mut T {
    let mut s = if s.is_null() { *onde } else { s };
    if s.is_null() {
        return s;
    }
    s = s.add(extensao(s, conjunto, true));
    if (*s).n() == 0 {
        *onde = s;
        return null_mut();
    }
    let fim = s.add(extensao(s, conjunto, false));
    if (*fim).n() == 0 {
        *onde = fim
    } else {
        *fim = T::de(0);
        *onde = fim.add(1)
    }
    s
}
unsafe fn copiar<T: Letra>(d: *mut T, s: *const T, n: usize) {
    core::ptr::copy(s, d, n);
    *d.add(n) = T::de(0);
}
unsafe fn copiar_n<T: Letra>(d: *mut T, s: *const T, n: usize) -> *mut T {
    let k = tamanho_ate(s, n);
    core::ptr::copy(s, d, k);
    d.add(k).write_bytes(0, n - k);
    d
}
unsafe fn duplicar<T: Letra>(s: *const T) -> *mut T {
    if s.is_null() {
        return null_mut();
    }
    let n = tamanho(s);
    let d = pegar((n + 1) * size_of::<T>(), 0).cast::<T>();
    if !d.is_null() {
        copiar(d, s, n)
    }
    d
}
unsafe fn trocar<T: Letra>(s: *mut T, max: usize, f: impl Fn(u16) -> u16) -> *mut T {
    for i in 0..tamanho_ate(s, max) {
        *s.add(i) = T::de(f((*s.add(i)).n()))
    }
    s
}

pub const CORTAR: usize = usize::MAX;

/// Cópia e emenda seguras. `max` é o limite pedido; `CORTAR` aceita o que couber.
unsafe fn seguro<T: Letra>(
    d: *mut T,
    cabe: usize,
    s: *const T,
    max: Option<usize>,
    emenda: bool,
) -> i32 {
    if max == Some(0) && d.is_null() && cabe == 0 {
        return 0;
    }
    exigir!(!d.is_null() && cabe > 0, EINVAL);
    let inicio = if emenda { tamanho_ate(d, cabe) } else { 0 };
    if inicio == cabe {
        *d = T::de(0);
        invalido(EINVAL);
        return EINVAL;
    }
    if max == Some(0) {
        if !emenda {
            *d = T::de(0)
        }
        return 0;
    }
    if s.is_null() {
        *d = T::de(0);
        invalido(EINVAL);
        return EINVAL;
    }
    let livre = cabe - inicio;
    let n = tamanho_ate(s, max.unwrap_or(CORTAR).min(livre));
    if n < livre {
        copiar(d.add(inicio), s, n);
        return 0;
    }
    if max == Some(CORTAR) {
        copiar(d.add(inicio), s, livre - 1);
        return STRUNCATE;
    }
    // O texto que coube fica, menos a primeira letra, como no Windows.
    core::ptr::copy(s, d.add(inicio), livre);
    *d = T::de(0);
    invalido(ERANGE);
    ERANGE
}

/// Confere o fim do texto antes de trocar.
unsafe fn trocar_seguro<T: Caixa>(s: *mut T, cabe: usize, sobe: bool) -> i32 {
    exigir!(!s.is_null(), EINVAL);
    if tamanho_ate(s, cabe) == cabe {
        *s = T::de(0);
        invalido(EINVAL);
        return EINVAL;
    }
    T::mudar(s, cabe, sobe)
}
/// Troca enquanto procura o fim, então o que foi trocado fica mesmo em caso de erro.
unsafe fn encher_seguro<T: Letra>(s: *mut T, cabe: usize, c: u16, n: usize) -> i32 {
    exigir!(!s.is_null() && cabe > 0, EINVAL);
    trocar(s, n.min(cabe - 1), |_| c);
    if tamanho_ate(s, cabe) == cabe {
        *s = T::de(0);
        invalido(EINVAL);
        return EINVAL;
    }
    0
}

unsafe fn inverter<T: Letra>(s: *mut T) -> *mut T {
    core::slice::from_raw_parts_mut(s, tamanho(s)).reverse();
    s
}

fn desce_larga(c: u16) -> u16 {
    // Observado: na UTF-8 a comparação não desce as letras de 128 a 255, que a `towlower` desce.
    if IDIOMA.ler() == UTF8 && (128..256).contains(&c) {
        return c;
    }
    caixa_larga(c, false)
}

/// O texto inteiro em maiúsculas ou minúsculas, sem mudar de tamanho.
trait Caixa: Letra {
    unsafe fn mudar(s: *mut Self, cabe: usize, sobe: bool) -> i32;
}
impl Caixa for u16 {
    unsafe fn mudar(s: *mut u16, _: usize, sobe: bool) -> i32 {
        let c_puro = IDIOMA.ler() == 0;
        trocar(s, CORTAR, |c| match (c_puro && c > 127, sobe) {
            (true, _) => c,
            (_, true) => maiuscula(c),
            _ => minuscula(c),
        });
        0
    }
}
impl Caixa for u8 {
    unsafe fn mudar(s: *mut u8, cabe: usize, sobe: bool) -> i32 {
        if IDIOMA.ler() != UTF8 && !(128..=255).any(comeca) {
            if fatia(s).iter().any(|c| sem_letra(*c)) {
                anotar(EILSEQ);
                return EILSEQ;
            }
            trocar(
                s,
                CORTAR,
                if sobe {
                    maiuscula_curta
                } else {
                    minuscula_curta
                },
            );
            return 0;
        }
        let t = fatia(s);
        let (mut v, mut i) = (Vec::with_capacity(t.len()), 0);
        while i < t.len() {
            let Ok((n, l)) = largo(s.add(i), t.len() - i) else {
                anotar(EILSEQ);
                return EILSEQ;
            };
            let velha = &t[i..i + n];
            i += n;
            let mut b = [0; 4];
            let nova = u16::try_from(l).ok().and_then(|c| {
                curto(
                    if sobe { maiuscula(c) } else { minuscula(c) } as u32,
                    &mut b,
                )
            });
            v.extend_from_slice(nova.map_or(velha, |n| &b[..n]))
        }
        if v.len() >= cabe {
            *s = 0;
            invalido(ERANGE);
            return ERANGE;
        }
        copiar(s, v.as_ptr(), v.len());
        0
    }
}

/// Observado: na ordem do "C" as largas ignoram o idioma das letras; as de um byte, não.
fn so_ascii(c: u16) -> u16 {
    if (65..91).contains(&c) {
        c + 32
    } else {
        c
    }
}

macro_rules! duplas {
    ($T:ty, $baixo:ident $simples:ident, $nlen:ident $cmp:ident $ncmp:ident $icmp:ident $nicmp:ident $icmpl:ident $nicmpl:ident $coll:ident $colll:ident $icoll:ident $ncoll:ident $nicoll:ident
     $chr:ident $rchr:ident $str:ident $spn:ident $cspn:ident $pbrk:ident $toks:ident
     $cpy:ident $cat:ident $ncpy:ident $ncat:ident $cpys:ident $cats:ident $ncpys:ident $ncats:ident
     $dup:ident $rev:ident $set:ident $nset:ident $sets:ident $nsets:ident $lwr:ident $upr:ident $lwrs:ident $uprs:ident $xfrm:ident) => { api! {
        fn $nlen(s: *const $T, n: usize) -> usize { tamanho_ate(s, n) }
        fn $cmp(a: *const $T, b: *const $T) -> i32 { sinal(comparar(a, b, CORTAR, igual)) }
        fn $ncmp(a: *const $T, b: *const $T, n: usize) -> i32 {
            let r = comparar(a, b, n, igual);
            // Só a versão curta reduz a -1, 0 ou 1.
            if size_of::<$T>() == 1 { sinal(r) } else { r }
        }
        fn $icmp(a: *const $T, b: *const $T) -> i32 {
            exigir!(!a.is_null() && !b.is_null(), i32::MAX); comparar(a, b, CORTAR, $baixo)
        }
        fn $nicmp(a: *const $T, b: *const $T, n: usize) -> i32 {
            if n == 0 { return 0; }
            exigir!(!a.is_null() && !b.is_null() && n <= i32::MAX as usize, i32::MAX);
            comparar(a, b, n, $baixo)
        }
        fn $icmpl(a: *const $T, b: *const $T, _i: usize) -> i32 { $icmp(a, b) }
        fn $nicmpl(a: *const $T, b: *const $T, n: usize, _i: usize) -> i32 { $nicmp(a, b, n) }
        fn $coll(a: *const $T, b: *const $T) -> i32 {
            exigir!(!a.is_null() && !b.is_null(), i32::MAX);
            if em_ordem_simples() { $cmp(a, b) } else { ordenar(a, b, None, false) }
        }
        fn $colll(a: *const $T, b: *const $T, _i: usize) -> i32 { $coll(a, b) }
        fn $icoll(a: *const $T, b: *const $T) -> i32 {
            exigir!(!a.is_null() && !b.is_null(), i32::MAX);
            if em_ordem_simples() { comparar(a, b, CORTAR, $simples) } else { ordenar(a, b, None, true) }
        }
        fn $ncoll(a: *const $T, b: *const $T, n: usize) -> i32 {
            if n == 0 { return 0; }
            exigir!(!a.is_null() && !b.is_null() && n <= i32::MAX as usize, i32::MAX);
            if em_ordem_simples() { $ncmp(a, b, n) } else { ordenar(a, b, Some(n), false) }
        }
        fn $nicoll(a: *const $T, b: *const $T, n: usize) -> i32 {
            if n == 0 { return 0; }
            exigir!(!a.is_null() && !b.is_null() && n <= i32::MAX as usize, i32::MAX);
            if em_ordem_simples() { comparar(a, b, n, $simples) } else { ordenar(a, b, Some(n), true) }
        }
        fn $chr(s: *const $T, c: i32) -> *const $T { achar(s, <$T>::de(c as u16).n()) }
        fn $rchr(s: *const $T, c: i32) -> *const $T { achar_ultimo(s, <$T>::de(c as u16).n()) }
        fn $str(a: *const $T, b: *const $T) -> *const $T { achar_texto(a, b) }
        fn $spn(a: *const $T, b: *const $T) -> usize { extensao(a, b, true) }
        fn $cspn(a: *const $T, b: *const $T) -> usize { extensao(a, b, false) }
        fn $pbrk(a: *const $T, b: *const $T) -> *const $T {
            let p = a.add(extensao(a, b, false)); if (*p).n() == 0 { null() } else { p }
        }
        fn $toks(s: *mut $T, c: *const $T, onde: *mut *mut $T) -> *mut $T {
            exigir!(!onde.is_null() && !c.is_null() && (!s.is_null() || !(*onde).is_null()), null_mut());
            proxima(s, c, onde)
        }
        fn $cpy(d: *mut $T, s: *const $T) -> *mut $T { copiar(d, s, tamanho(s)); d }
        fn $cat(d: *mut $T, s: *const $T) -> *mut $T { copiar(d.add(tamanho(d)), s, tamanho(s)); d }
        fn $ncpy(d: *mut $T, s: *const $T, n: usize) -> *mut $T { copiar_n(d, s, n) }
        fn $ncat(d: *mut $T, s: *const $T, n: usize) -> *mut $T {
            copiar(d.add(tamanho(d)), s, tamanho_ate(s, n)); d
        }
        fn $cpys(d: *mut $T, cabe: usize, s: *const $T) -> i32 { seguro(d, cabe, s, None, false) }
        fn $cats(d: *mut $T, cabe: usize, s: *const $T) -> i32 { seguro(d, cabe, s, None, true) }
        fn $ncpys(d: *mut $T, cabe: usize, s: *const $T, n: usize) -> i32 { seguro(d, cabe, s, Some(n), false) }
        fn $ncats(d: *mut $T, cabe: usize, s: *const $T, n: usize) -> i32 { seguro(d, cabe, s, Some(n), true) }
        fn $dup(s: *const $T) -> *mut $T { duplicar(s) }
        fn $rev(s: *mut $T) -> *mut $T { inverter(s) }
        fn $set(s: *mut $T, c: i32) -> *mut $T { trocar(s, CORTAR, |_| c as u16) }
        fn $nset(s: *mut $T, c: i32, n: usize) -> *mut $T { trocar(s, n, |_| c as u16) }
        fn $sets(s: *mut $T, cabe: usize, c: i32) -> i32 { encher_seguro(s, cabe, c as u16, CORTAR) }
        fn $nsets(s: *mut $T, cabe: usize, c: i32, n: usize) -> i32 {
            if n == 0 && s.is_null() && cabe == 0 { return 0; }
            encher_seguro(s, cabe, c as u16, n)
        }
        fn $lwr(s: *mut $T) -> *mut $T { exigir!(!s.is_null(), s); <$T>::mudar(s, tamanho(s) + 1, false); s }
        fn $upr(s: *mut $T) -> *mut $T { exigir!(!s.is_null(), s); <$T>::mudar(s, tamanho(s) + 1, true); s }
        fn $lwrs(s: *mut $T, cabe: usize) -> i32 { trocar_seguro(s, cabe, false) }
        fn $uprs(s: *mut $T, cabe: usize) -> i32 { trocar_seguro(s, cabe, true) }
        fn $xfrm(d: *mut $T, s: *const $T, n: usize) -> usize {
            exigir!(n <= i32::MAX as usize && (n == 0 || !d.is_null()) && !s.is_null(), i32::MAX as usize);
            if !em_ordem_simples() { return chave(d, s, n); }
            let t = tamanho(s);
            if n > 0 { copiar_n(d, s, n); }
            t
        }
    } };
}
duplas!(u8, minuscula_curta minuscula_curta, strnlen strcmp strncmp _stricmp _strnicmp _stricmp_l _strnicmp_l strcoll _strcoll_l _stricoll _strncoll _strnicoll
    strchr strrchr strstr strspn strcspn strpbrk strtok_s
    strcpy strcat strncpy strncat strcpy_s strcat_s strncpy_s strncat_s
    _strdup _strrev _strset _strnset _strset_s _strnset_s _strlwr _strupr _strlwr_s _strupr_s strxfrm);
duplas!(u16, desce_larga so_ascii, wcsnlen wcscmp wcsncmp _wcsicmp _wcsnicmp _wcsicmp_l _wcsnicmp_l wcscoll _wcscoll_l _wcsicoll _wcsncoll _wcsnicoll
    wcschr wcsrchr wcsstr wcsspn wcscspn wcspbrk wcstok_s
    wcscpy wcscat wcsncpy wcsncat wcscpy_s wcscat_s wcsncpy_s wcsncat_s
    _wcsdup _wcsrev _wcsset _wcsnset _wcsset_s _wcsnset_s _wcslwr _wcsupr _wcslwr_s _wcsupr_s wcsxfrm);

api! {
    fn strtok(s: *mut u8, c: *const u8) -> *mut u8 { proxima(s, c, u8::palavra()) }
    /// Sem o terceiro argumento, usa a posição da thread, como a versão antiga.
    fn wcstok(s: *mut u16, c: *const u16, onde: *mut *mut u16) -> *mut u16 {
        proxima(s, c, if onde.is_null() { u16::palavra() } else { onde })
    }
    fn __strncnt(s: *const u8, n: usize) -> usize { tamanho_ate(s, n) }
    fn __wcsncnt(s: *const u16, n: usize) -> usize { tamanho_ate(s, n) }
}

#[no_mangle]
pub unsafe extern "C" fn strlen(s: *const core::ffi::c_char) -> usize {
    tamanho(s.cast::<u8>())
}
api! { fn wcslen(s: *const u16) -> usize { tamanho(s) } }
