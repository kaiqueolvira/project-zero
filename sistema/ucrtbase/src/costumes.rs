//! Ordem, números, dinheiro e datas do idioma: tudo de `setlocale` que não é `LC_CTYPE`.

use crate::base::*;
use crate::descritores::{MultiByteToWideChar, WideCharToMultiByte};
use crate::letras::{primeiro, LCMapStringEx, IDIOMA, UTF8};
use crate::texto::*;
use alloc::vec::Vec;
use core::ptr::{null, null_mut};

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetLocaleInfoEx(idioma: *const u16, qual: u32, para: *mut u16, cabe: i32) -> i32;
    fn CompareStringEx(
        idioma: *const u16,
        op: u32,
        a: *const u16,
        na: i32,
        b: *const u16,
        nb: i32,
        r1: usize,
        r2: usize,
        r3: usize,
    ) -> i32;
    fn GetTimeFormatEx(
        idioma: *const u16,
        op: u32,
        dia: *const [u16; 8],
        modelo: *const u16,
        d: *mut u16,
        n: i32,
    ) -> i32;
    fn GetDateFormatEx(
        idioma: *const u16,
        op: u32,
        dia: *const [u16; 8],
        modelo: *const u16,
        d: *mut u16,
        n: i32,
        calendario: *const u16,
    ) -> i32;
}

/// Idioma de uma parte: nome da `kernel32`, com o zero final, e página. O "C" não tem nenhum.
pub type Lugar = Option<(Vec<u16>, u32)>;

unsafe fn dado(nome: &[u16], qual: u32) -> Vec<u16> {
    let mut t = [0; 200];
    GetLocaleInfoEx(nome.as_ptr(), qual, t.as_mut_ptr(), 200);
    fatia(t.as_ptr()).to_vec()
}
unsafe fn valor(nome: &[u16], qual: u32) -> u32 {
    let mut n = 0u32;
    GetLocaleInfoEx(
        nome.as_ptr(),
        qual | 0x2000_0000,
        (&raw mut n).cast::<u16>(),
        2,
    );
    n
}

/// Converte tudo, sem zero final. `None` se houver letra inválida na página.
pub unsafe fn alargar_em(cp: u32, t: &[u8]) -> Option<Vec<u16>> {
    if t.is_empty() {
        return Some(Vec::new());
    }
    let op = if cp == 0 { 0 } else { 8 };
    let n = MultiByteToWideChar(cp, op, t.as_ptr(), t.len() as i32, null_mut(), 0);
    if n <= 0 {
        return None;
    }
    let mut v = alloc::vec![0; n as usize];
    MultiByteToWideChar(cp, op, t.as_ptr(), t.len() as i32, v.as_mut_ptr(), n);
    Some(v)
}
pub unsafe fn estreitar_em(cp: u32, t: &[u16]) -> Vec<u8> {
    if t.is_empty() {
        return Vec::new();
    }
    let (p, q) = (t.as_ptr(), t.len() as i32);
    let n = WideCharToMultiByte(cp, 0, p, q, null_mut(), 0, null(), null_mut());
    let mut v = alloc::vec![0; n.max(0) as usize];
    WideCharToMultiByte(cp, 0, p, q, v.as_mut_ptr(), n, null(), null_mut());
    v
}

// Ordem

static ORDEM: Global<Lugar> = Global::new(None);
pub unsafe fn mudar_ordem(l: Lugar) {
    *ORDEM.p() = l
}
pub unsafe fn em_ordem_simples() -> bool {
    (*ORDEM.p()).is_none()
}
unsafe fn largas<T: Letra>(cp: u32, t: &[T]) -> Option<Vec<u16>> {
    if size_of::<T>() == 2 {
        return Some(t.iter().map(|c| c.n()).collect());
    }
    alargar_em(cp, core::slice::from_raw_parts(t.as_ptr().cast(), t.len()))
}
/// Compara pelo idioma. Com `n`, só essas letras (ou bytes); sem ele, os textos todos.
pub unsafe fn ordenar<T: Letra>(
    a: *const T,
    b: *const T,
    n: Option<usize>,
    sem_caixa: bool,
) -> i32 {
    let Some((nome, cp)) = &*ORDEM.p() else {
        return 0;
    };
    let parte = |p: *const T| core::slice::from_raw_parts(p, tamanho_ate(p, n.unwrap_or(CORTAR)));
    let (a, b) = (parte(a), parte(b));
    // Observado: com limite, um texto vazio vem antes até de letras que não contam na ordem.
    if n.is_some() && (a.is_empty() || b.is_empty()) {
        // Também observado: o primeiro byte de uma letra, sozinho, conta como nada.
        let nada = |t: &[T]| {
            let so = size_of::<T>() == 1 && *cp != UTF8 && t.len() == 1;
            t.is_empty() || so && primeiro(*cp, t[0].n() as u8)
        };
        return !nada(a) as i32 - !nada(b) as i32;
    }
    let (Some(mut a), Some(mut b)) = (largas(*cp, a), largas(*cp, b)) else {
        anotar(EINVAL);
        return i32::MAX;
    };
    a.push(0);
    b.push(0);
    let r = CompareStringEx(
        nome.as_ptr(),
        0x1000 | sem_caixa as u32,
        a.as_ptr(),
        a.len() as i32,
        b.as_ptr(),
        b.len() as i32,
        0,
        0,
        0,
    );
    if r == 0 {
        anotar(EINVAL);
        return i32::MAX;
    }
    r - 2
}
/// Chave de ordenação de `s`, um byte por letra. Devolve o tamanho, sem o zero final.
pub unsafe fn chave<T: Letra>(d: *mut T, s: *const T, cabe: usize) -> usize {
    let Some((nome, cp)) = &*ORDEM.p() else {
        return 0;
    };
    const NAO_DEU: usize = i32::MAX as usize;
    if cabe > 0 {
        *d = T::de(0)
    }
    let Some(mut t) = largas(*cp, fatia(s)) else {
        anotar(EILSEQ);
        return NAO_DEU;
    };
    t.push(0);
    let fazer = |d: *mut u8, n: i32| {
        let (p, q) = (t.as_ptr(), t.len() as i32);
        LCMapStringEx(nome.as_ptr(), 0x400, p, q, d.cast(), n, null(), null(), 0)
    };
    let n = fazer(null_mut(), 0);
    if n <= 0 {
        anotar(EILSEQ);
        return NAO_DEU;
    }
    if cabe > 0 {
        if n as usize > cabe {
            anotar(ERANGE)
        } else {
            let mut v = alloc::vec![0u8; n as usize];
            fazer(v.as_mut_ptr(), n);
            for (i, c) in v.iter().enumerate() {
                *d.add(i) = T::de(*c as u16)
            }
        }
    }
    n as usize - 1
}

// Números e dinheiro

/// O ponto decimal. Nos idiomas do Windows é sempre `.`, `,` ou `/`.
static PONTO: Global<u16> = Global::new(b'.' as u16);
pub fn ponto() -> u16 {
    PONTO.ler()
}

/// Textos e limites do idioma, na ordem de `struct lconv`.
#[repr(C)]
pub struct Convencao {
    curtos: [*const u8; 10],
    limites: [u8; 8],
    largos: [*const u16; 8],
}
const V: *const u8 = c"".as_ptr().cast();
const VL: *const u16 = {
    const V: &[u16; 1] = &[0];
    V.as_ptr()
};
const PONTO_CURTO: *const u8 = c".".as_ptr().cast();
const PONTO_LARGO: *const u16 = {
    const P: &[u16; 2] = &[46, 0];
    P.as_ptr()
};
pub static CONVENCAO: Global<Convencao> = Global::new(Convencao {
    curtos: [PONTO_CURTO, V, V, V, V, V, V, V, V, V],
    limites: [127; 8],
    largos: [PONTO_LARGO, VL, VL, VL, VL, VL, VL, VL],
});
/// Os textos que a `CONVENCAO` aponta: primeiro os dos números, depois os do dinheiro.
type Textos = (Vec<Vec<u8>>, Vec<Vec<u16>>);
static TEXTOS: Global<[Textos; 2]> = Global::new([const { (Vec::new(), Vec::new()) }; 2]);

/// `3;2;0` vira os bytes 3 e 2.
fn grupos(t: &[u16]) -> Vec<u8> {
    t.split(|c| *c == b';' as u16)
        .filter_map(|p| {
            p.iter()
                .try_fold(0u8, |v, c| Some(v * 10 + (*c as u8).checked_sub(48)?))
        })
        .filter(|n| *n != 0)
        .chain([0])
        .collect()
}
unsafe fn textos(nome: &[u16], quais: &[u32], grupo: u32) -> Textos {
    let mut largos: Vec<Vec<u16>> = Vec::new();
    for q in quais {
        let mut t = dado(nome, *q);
        t.push(0);
        largos.push(t)
    }
    let mut curtos: Vec<Vec<u8>> = largos
        .iter()
        .map(|t| estreitar_em(IDIOMA.ler(), t))
        .collect();
    curtos.push(grupos(&dado(nome, grupo)));
    (curtos, largos)
}
pub unsafe fn mudar_numeros(l: Lugar) {
    let c = &mut *CONVENCAO.p();
    let Some((nome, _)) = l else {
        PONTO.por(b'.' as u16);
        c.curtos[..3].copy_from_slice(&[PONTO_CURTO, V, V]);
        c.largos[..2].copy_from_slice(&[PONTO_LARGO, VL]);
        (&mut (*TEXTOS.p()))[0] = Default::default();
        return;
    };
    let t = textos(&nome, &[0xe, 0xf], 0x10);
    PONTO.por(t.1[0][0]);
    for i in 0..3 {
        c.curtos[i] = t.0[i].as_ptr()
    }
    for i in 0..2 {
        c.largos[i] = t.1[i].as_ptr()
    }
    (&mut (*TEXTOS.p()))[0] = t
}
pub unsafe fn mudar_dinheiro(l: Lugar) {
    let c = &mut *CONVENCAO.p();
    let Some((nome, _)) = l else {
        c.curtos[3..].fill(V);
        c.largos[2..].fill(VL);
        c.limites = [127; 8];
        (&mut (*TEXTOS.p()))[1] = Default::default();
        return;
    };
    let t = textos(&nome, &[0x15, 0x14, 0x16, 0x17, 0x50, 0x51], 0x18);
    // Nos curtos, os grupos ficam no meio.
    for (i, k) in [0, 1, 2, 3, 6, 4, 5].into_iter().enumerate() {
        c.curtos[3 + i] = t.0[k].as_ptr()
    }
    for i in 0..6 {
        c.largos[2 + i] = t.1[i].as_ptr()
    }
    for (l, q) in c
        .limites
        .iter_mut()
        .zip([0x1a, 0x19, 0x54, 0x55, 0x56, 0x57, 0x52, 0x53])
    {
        *l = valor(&nome, q) as u8
    }
    (&mut (*TEXTOS.p()))[1] = t
}

// Datas

/// Nomes e modelos de data e hora de um idioma.
pub struct Datas {
    nome: Vec<u16>,
    pub pagina: u32,
    gregoriano: bool,
    pub dias_curtos: [Vec<u16>; 7],
    pub dias: [Vec<u16>; 7],
    pub meses_curtos: [Vec<u16>; 12],
    pub meses: [Vec<u16>; 12],
    pub metades: [Vec<u16>; 2],
    pub curta: Vec<u16>,
    pub longa: Vec<u16>,
    pub hora: Vec<u16>,
}
static DATAS: Global<Option<Datas>> = Global::new(None);
pub unsafe fn datas() -> Option<&'static Datas> {
    (*DATAS.p()).as_ref()
}
pub unsafe fn mudar_datas(l: Lugar) {
    let novas = l.map(|(nome, pagina)| {
        let d = |q: u32| dado(&nome, q);
        // Na `kernel32` a semana começa na segunda.
        let dia = |de: u32| core::array::from_fn(|i| d(de + (i as u32 + 6) % 7));
        let mes = |de: u32| core::array::from_fn(|i| d(de + i as u32));
        Datas {
            pagina,
            gregoriano: valor(&nome, 0x1009) == 1,
            dias_curtos: dia(0x31),
            dias: dia(0x2a),
            meses_curtos: mes(0x44),
            meses: mes(0x38),
            metades: [d(0x28), d(0x29)],
            curta: d(0x1f),
            longa: d(0x20),
            hora: d(0x1003),
            nome,
        }
    });
    *DATAS.p() = novas
}
impl Datas {
    /// A data ou a hora pela `kernel32`, para quem usa outro calendário. `None` se ela recusar.
    pub unsafe fn em_outro_calendario(
        &self,
        modelo: &[u16],
        e_hora: bool,
        d: &[i32; 9],
    ) -> Option<Vec<u16>> {
        if self.gregoriano {
            return None;
        }
        let dia = [d[5] + 1900, d[4] + 1, d[6], d[3], d[2], d[1], d[0], 0].map(|v| v as u16);
        let mut m = modelo.to_vec();
        m.push(0);
        let mut t = [0; 400];
        let p = t.as_mut_ptr();
        let nome = self.nome.as_ptr();
        let n = if e_hora {
            GetTimeFormatEx(nome, 0, &dia, m.as_ptr(), p, 400)
        } else {
            GetDateFormatEx(nome, 0, &dia, m.as_ptr(), p, 400, null())
        };
        (n > 0).then(|| fatia(t.as_ptr()).to_vec())
    }
}
