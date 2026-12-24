//! Descritores: números pequenos que apontam para arquivos abertos (`_open`, `_read`, `_write`).

use crate::base::*;
use crate::letras::{IDIOMA, UTF8};
use crate::texto::*;
use alloc::vec::Vec;
use core::ptr::{null, null_mut};

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn CreateFileW(
        n: *const u16,
        acesso: u32,
        divide: u32,
        s: *const Seguranca,
        como: u32,
        op: u32,
        m: Handle,
    ) -> Handle;
    pub fn CloseHandle(h: Handle) -> i32;
    fn ReadFile(h: Handle, p: *mut u8, n: u32, lidos: *mut u32, o: *mut u8) -> i32;
    fn WriteFile(h: Handle, p: *const u8, n: u32, escritos: *mut u32, o: *mut u8) -> i32;
    fn SetFilePointerEx(h: Handle, d: i64, novo: *mut i64, de: u32) -> i32;
    fn SetEndOfFile(h: Handle) -> i32;
    fn GetFileSizeEx(h: Handle, n: *mut i64) -> i32;
    fn GetFileType(h: Handle) -> u32;
    fn GetStdHandle(q: u32) -> Handle;
    fn SetStdHandle(q: u32, h: Handle) -> i32;
    fn FlushFileBuffers(h: Handle) -> i32;
    fn DuplicateHandle(
        p: Handle,
        h: Handle,
        q: Handle,
        d: *mut Handle,
        a: u32,
        herda: i32,
        op: u32,
    ) -> i32;
    fn CreatePipe(l: *mut Handle, e: *mut Handle, s: *const Seguranca, n: u32) -> i32;
    pub fn MultiByteToWideChar(cp: u32, op: u32, s: *const u8, n: i32, d: *mut u16, m: i32) -> i32;
    pub fn WideCharToMultiByte(
        cp: u32,
        op: u32,
        s: *const u16,
        n: i32,
        d: *mut u8,
        m: i32,
        p: *const u8,
        u: *mut i32,
    ) -> i32;
    fn GetStartupInfoW(p: *mut Inicio);
}
#[repr(C)]
pub struct Seguranca {
    pub tamanho: u32,
    pub descritor: usize,
    pub herda: i32,
}
#[repr(C)]
pub struct Inicio {
    tamanho: u32,
    a: [usize; 3],
    b: [u32; 8],
    c: [u16; 2],
    reservado: *const u8,
    h: [Handle; 3],
}

pub const O_ESCREVE: i32 = 1;
pub const O_AMBOS: i32 = 2;
pub const O_ANEXA: i32 = 8;
const O_ALEATORIO: i32 = 0x10;
const O_SEQUENCIAL: i32 = 0x20;
pub const O_TEMPORARIO: i32 = 0x40;
pub const O_NAO_HERDA: i32 = 0x80;
pub const O_CRIA: i32 = 0x100;
pub const O_CORTA: i32 = 0x200;
pub const O_SO_NOVO: i32 = 0x400;
pub const O_CURTO: i32 = 0x1000;
const O_PASTA: i32 = 0x2000;
pub const O_TEXTO: i32 = 0x4000;
pub const O_BINARIO: i32 = 0x8000;
pub const O_LARGO: i32 = 0x10000;
pub const O_UTF16: i32 = 0x20000;
pub const O_UTF8: i32 = 0x40000;
const O_TIPOS: i32 = O_TEXTO | O_BINARIO | O_LARGO | O_UTF16 | O_UTF8;

const ABERTO: u8 = 1;
pub const FIM: u8 = 2;
const CANO: u8 = 8;
const NAO_HERDA: u8 = 0x10;
pub const ANEXA: u8 = 0x20;
pub const DISPOSITIVO: u8 = 0x40;
pub const TEXTO: u8 = 0x80;

/// Como o texto está gravado no arquivo.
#[derive(Clone, Copy, PartialEq)]
pub enum Codigo {
    Curto,
    Utf8,
    Utf16,
}

pub struct Descritor {
    h: Handle,
    pub marcas: u8,
    pub codigo: Codigo,
    /// Bytes lidos adiante de um cano ou da tela, que não têm como voltar.
    sobra: [u8; 4],
    quantos: u8,
    /// O último trecho lido começava, no arquivo, por quebra de linha.
    pub quebra_antes: bool,
    /// Bytes tirados do arquivo pela última leitura, e onde ela começou.
    tirados: usize,
    inicio: i64,
}
const MAXIMO: usize = 8192;
static TABELA: Global<[Descritor; MAXIMO]> = Global::new(
    [const {
        Descritor {
            h: 0,
            marcas: 0,
            codigo: Codigo::Curto,
            sobra: [0; 4],
            quantos: 0,
            quebra_antes: false,
            tirados: 0,
            inicio: 0,
        }
    }; MAXIMO],
);
static TRAVA: Trava = Trava::new();
static MASCARA: Global<i32> = Global::new(0);
pub static MODO_PADRAO: Global<i32> = Global::new(O_TEXTO);
/// Escolha do programa por gravar direto no disco. Sem efeito aqui: nada observável muda.
static GRAVA_JA: Global<i32> = Global::new(0);

/// O descritor aberto, ou erro de parâmetro.
pub unsafe fn aberto(fd: i32) -> Option<&'static mut Descritor> {
    // -2 é a entrada ou saída que não existe em programas sem tela.
    if fd != -2 {
        if let Some(d) = achado(fd) {
            return Some(d);
        }
        (*eu()).doserrno = 0;
        invalido(EBADF);
        return None;
    }
    (*eu()).doserrno = 0;
    anotar(EBADF);
    None
}
pub unsafe fn achado(fd: i32) -> Option<&'static mut Descritor> {
    let d = (*TABELA.p()).get_mut(usize::try_from(fd).ok()?)?;
    (d.marcas & ABERTO != 0).then_some(d)
}
unsafe fn padrao(fd: usize, h: Handle) {
    if fd < 3 {
        SetStdHandle((-10 - fd as i32) as u32, h);
    }
}

unsafe fn guardar(h: Handle, marcas: u8, codigo: Codigo) -> i32 {
    let _p = TRAVA.prender();
    for (i, d) in (*TABELA.p()).iter_mut().enumerate() {
        if d.marcas & ABERTO == 0 {
            *d = Descritor {
                h,
                marcas: marcas | ABERTO,
                codigo,
                sobra: [0; 4],
                quantos: 0,
                quebra_antes: false,
                tirados: 0,
                inicio: 0,
            };
            padrao(i, h);
            return i as i32;
        }
    }
    (*eu()).doserrno = 0;
    anotar(EMFILE);
    -1
}
/// O que um filho recebe: o bloco com os descritores que ele herda e os dados de início.
/// O bloco precisa durar até o filho ser criado.
pub unsafe fn abrir_heranca() -> (Vec<u8>, Inicio) {
    let _p = TRAVA.prender();
    let t = &*TABELA.p();
    let n = t
        .iter()
        .rposition(|d| d.marcas & ABERTO != 0)
        .map_or(0, |i| i + 1);
    let vai = |d: &Descritor| d.marcas & ABERTO != 0 && d.marcas & NAO_HERDA == 0;
    let mut b = (n as u32).to_le_bytes().to_vec();
    b.extend(t[..n].iter().map(|d| if vai(d) { d.marcas } else { 0 }));
    for d in &t[..n] {
        b.extend((if vai(d) { d.h } else { INVALIDO }).to_le_bytes());
    }
    let mut i: Inicio = core::mem::zeroed();
    i.tamanho = size_of::<Inicio>() as u32;
    // O tamanho cabe em 16 bits: descritores demais ficam de fora.
    if b.len() <= u16::MAX as usize {
        i.c[1] = b.len() as u16;
        i.reservado = b.as_ptr();
    }
    (b, i)
}
unsafe fn especie(h: Handle) -> Option<u8> {
    match GetFileType(h) & 0x7fff {
        0 => None,
        2 => Some(DISPOSITIVO),
        3 => Some(CANO),
        _ => Some(0),
    }
}

/// Descritores herdados e as três entradas e saídas padrão.
pub unsafe fn iniciar() {
    let mut i: Inicio = core::mem::zeroed();
    GetStartupInfoW(&mut i);
    let t = &mut *TABELA.p();
    // Bloco passado por quem abriu este programa: quantidade, uma marca por descritor e os objetos.
    if i.c[1] != 0 && !i.reservado.is_null() {
        let n = i.reservado.cast::<i32>().read_unaligned() as usize;
        let marcas = i.reservado.add(4);
        let hs = marcas.add(n).cast::<Handle>();
        for k in 0..n.min(MAXIMO) {
            let (m, h) = (*marcas.add(k), hs.add(k).read_unaligned());
            if m & ABERTO != 0
                && h != INVALIDO
                && h as isize != -2
                && (m & CANO != 0 || GetFileType(h) != 0)
            {
                t[k].h = h;
                t[k].marcas = m;
            }
        }
    }
    for (k, d) in t.iter_mut().enumerate().take(3) {
        if d.marcas & ABERTO != 0 {
            d.marcas |= TEXTO;
            continue;
        }
        let h = GetStdHandle((-10 - k as i32) as u32);
        let e = if h == 0 || h == INVALIDO {
            None
        } else {
            especie(h)
        };
        d.marcas = ABERTO | TEXTO | e.unwrap_or(DISPOSITIVO);
        d.h = if e.is_some() { h } else { -2isize as Handle };
    }
}

/// Caminho curto para largo, pela página de código do sistema ou pelo idioma UTF-8.
pub unsafe fn caminho(s: *const u8) -> Vec<u16> {
    let cp = if IDIOMA.ler() == UTF8 { UTF8 } else { 0 };
    let n = MultiByteToWideChar(cp, 0, s, -1, null_mut(), 0);
    let mut v = alloc::vec![0; n.max(1) as usize];
    MultiByteToWideChar(cp, 0, s, -1, v.as_mut_ptr(), n);
    v
}
/// O contrário de `caminho`, com o zero final.
pub unsafe fn encurtar(s: *const u16) -> Vec<u8> {
    let cp = if IDIOMA.ler() == UTF8 { UTF8 } else { 0 };
    let n = WideCharToMultiByte(cp, 0, s, -1, null_mut(), 0, null(), null_mut());
    let mut v = alloc::vec![0; n.max(1) as usize];
    WideCharToMultiByte(cp, 0, s, -1, v.as_mut_ptr(), n, null(), null_mut());
    v
}

unsafe fn abrir(nome: *const u16, op: i32, divide: i32, permissao: i32) -> i32 {
    const LER: u32 = 0x8000_0000;
    const GRAVAR: u32 = 0x4000_0000;
    const ATRIBUTO_SO_LEITURA: u32 = 1;
    let mut acesso = match op & 3 {
        0 => LER,
        O_ESCREVE => GRAVAR,
        O_AMBOS => LER | GRAVAR,
        _ => {
            invalido(EINVAL);
            return -1;
        }
    };
    if op & O_ANEXA != 0 && op & 3 == O_ESCREVE && op & (O_LARGO | O_UTF16 | O_UTF8) != 0 {
        acesso |= LER
    }
    let como = match op & (O_CRIA | O_CORTA | O_SO_NOVO) {
        O_CRIA => 4,
        x if x & (O_CRIA | O_SO_NOVO) == O_CRIA | O_SO_NOVO => 1,
        x if x & O_CORTA != 0 => {
            if x & O_CRIA != 0 {
                2
            } else {
                5
            }
        }
        _ => 3,
    };
    let divisao = match divide {
        0x10 => 0,
        0x20 => 1,
        0x30 => 2,
        0x40 => 3,
        0x80 => (acesso == LER) as u32,
        _ => {
            invalido(EINVAL);
            return -1;
        }
    };
    let mut atributos = 0x80;
    if op & O_CRIA != 0 && permissao & !MASCARA.ler() & 0x80 == 0 {
        atributos = ATRIBUTO_SO_LEITURA
    }
    let mut extra = 0;
    let mut divisao = divisao;
    if op & O_TEMPORARIO != 0 {
        extra |= 0x0400_0000;
        acesso |= 0x1_0000;
        divisao |= 4
    }
    if op & O_CURTO != 0 {
        atributos |= 0x100
    }
    if op & O_PASTA != 0 {
        extra |= 0x0200_0000
    }
    if op & O_SEQUENCIAL != 0 {
        extra |= 0x0800_0000
    } else if op & O_ALEATORIO != 0 {
        extra |= 0x1000_0000
    }
    let s = Seguranca {
        tamanho: 24,
        descritor: 0,
        herda: (op & O_NAO_HERDA == 0) as i32,
    };
    let mut h = CreateFileW(nome, acesso, divisao, &s, como, atributos | extra, 0);
    if h == INVALIDO && acesso & (LER | GRAVAR) == LER | GRAVAR && op & 3 == O_ESCREVE {
        h = CreateFileW(nome, acesso & !LER, divisao, &s, como, atributos | extra, 0);
    }
    if h == INVALIDO {
        anotar_sistema();
        return -1;
    }
    let Some(tipo) = especie(h) else {
        anotar_sistema();
        CloseHandle(h);
        if GetLastError() == 0 {
            anotar(EACCES)
        }
        return -1;
    };
    let modo = if op & O_TIPOS != 0 {
        op & O_TIPOS
    } else {
        MODO_PADRAO.ler() & O_TIPOS
    };
    let mut marcas = tipo;
    let mut codigo = Codigo::Curto;
    if modo & O_BINARIO == 0 {
        marcas |= TEXTO
    }
    if modo & O_UTF8 != 0 {
        codigo = Codigo::Utf8
    }
    if modo & O_UTF16 != 0 {
        codigo = Codigo::Utf16
    }
    // Sem código dito, só arquivo novo aberto para gravar vira UTF-16; os outros, só se tiverem marca.
    const NOVO: i32 = O_ESCREVE | O_CRIA | O_CORTA;
    if modo & O_LARGO != 0 && op & (3 | O_CRIA | O_CORTA) == NOVO {
        codigo = Codigo::Utf16
    }
    let recomeca = op & (3 | O_ANEXA | O_CORTA) == O_ESCREVE | O_ANEXA | O_CORTA;
    if op & O_ANEXA != 0 {
        marcas |= ANEXA
    }
    if op & O_NAO_HERDA != 0 {
        marcas |= NAO_HERDA
    }
    if tipo == 0 && marcas & TEXTO != 0 && op & O_AMBOS != 0 {
        // Aberto para ler e gravar: o Ctrl+Z do fim atrapalharia o que vier depois.
        let mut c = 0u8;
        let mut n = 0;
        if SetFilePointerEx(h, -1, null_mut(), 2) != 0 {
            ReadFile(h, &mut c, 1, &mut n, null_mut());
            if n == 1 && c == 26 {
                SetFilePointerEx(h, -1, null_mut(), 2);
                SetEndOfFile(h);
            }
        } else {
            anotar(EINVAL)
        }
        SetFilePointerEx(h, 0, null_mut(), 0);
    }
    if tipo == 0
        && marcas & TEXTO != 0
        && !recomeca
        && (codigo != Codigo::Curto || modo & O_LARGO != 0)
    {
        codigo = marca_inicial(h, acesso & LER != 0, acesso & GRAVAR != 0, codigo)
    }
    if acesso & LER != 0 && op & 3 == O_ESCREVE {
        // A leitura era só para achar a marca inicial.
        CloseHandle(h);
        h = CreateFileW(nome, acesso & !LER, divisao, &s, 3, atributos | extra, 0);
        if h == INVALIDO {
            anotar_sistema();
            return -1;
        }
    }
    let fd = guardar(h, marcas, codigo);
    if fd < 0 {
        CloseHandle(h);
    }
    fd
}

/// Lê a marca do começo do arquivo, ou a grava em arquivo vazio. Ela decide o código.
unsafe fn marca_inicial(h: Handle, le: bool, grava: bool, codigo: Codigo) -> Codigo {
    let mut tamanho = 0;
    GetFileSizeEx(h, &mut tamanho);
    let mut m = [0u8; 3];
    let mut n = 0;
    if tamanho == 0 {
        if grava && codigo != Codigo::Curto {
            let marca: &[u8] = if codigo == Codigo::Utf8 {
                &[0xef, 0xbb, 0xbf]
            } else {
                &[0xff, 0xfe]
            };
            WriteFile(h, marca.as_ptr(), marca.len() as u32, &mut n, null_mut());
        }
        return codigo;
    }
    if !le {
        return codigo;
    }
    SetFilePointerEx(h, 0, null_mut(), 0);
    ReadFile(h, m.as_mut_ptr(), 3, &mut n, null_mut());
    let (codigo, pula) = match m {
        [0xef, 0xbb, 0xbf] => (Codigo::Utf8, 3),
        [0xff, 0xfe, _] if n >= 2 => (Codigo::Utf16, 2),
        _ => (codigo, 0),
    };
    SetFilePointerEx(h, pula, null_mut(), 0);
    codigo
}

unsafe fn ler_cru(h: Handle, p: *mut u8, n: usize) -> Option<usize> {
    let mut lidos = 0;
    if ReadFile(
        h,
        p,
        n.min(u32::MAX as usize) as u32,
        &mut lidos,
        null_mut(),
    ) != 0
    {
        return Some(lidos as usize);
    }
    falha_de_leitura()
}
/// Traduz o último erro do sistema. Cano fechado é o fim do arquivo.
unsafe fn falha_de_leitura() -> Option<usize> {
    const ACESSO_NEGADO: u32 = 5;
    const CANO_FECHADO: u32 = 109;
    match GetLastError() {
        CANO_FECHADO => Some(0),
        ACESSO_NEGADO => {
            (*eu()).doserrno = ACESSO_NEGADO;
            anotar(EBADF);
            None
        }
        _ => {
            anotar_sistema();
            None
        }
    }
}

/// Junta `\r\n` e para no Ctrl+Z. As unidades têm um ou dois bytes.
unsafe fn ler_texto<T: Letra>(d: &mut Descritor, p: *mut T, n: usize) -> i32 {
    let t = size_of::<T>();
    let mut lidos = 0;
    if d.quantos as usize >= t {
        *p = T::de(if t == 1 {
            d.sobra[0] as u16
        } else {
            u16::from_le_bytes([d.sobra[0], d.sobra[1]])
        });
        d.quantos = 0;
        lidos = 1;
    }
    if lidos < n {
        let Some(k) = ler_cru(d.h, p.add(lidos).cast(), (n - lidos) * t) else {
            return -1;
        };
        lidos += k / t;
    }
    d.tirados = lidos;
    d.quebra_antes = lidos > 0 && (*p).n() == 10;
    let (mut i, mut j) = (0, 0);
    while i < lidos {
        let c = (*p.add(i)).n();
        i += 1;
        if c == 26 {
            if d.marcas & DISPOSITIVO == 0 {
                d.marcas |= FIM
            } else {
                *p.add(j) = T::de(c);
                j += 1
            }
            break;
        }
        if c != 13 {
            *p.add(j) = T::de(c);
            j += 1;
            continue;
        }
        if i < lidos {
            if (*p.add(i)).n() == 10 {
                i += 1;
                *p.add(j) = T::de(10)
            } else {
                *p.add(j) = T::de(13)
            }
            j += 1;
            continue;
        }
        // O `\r` ficou na ponta: espia a próxima unidade.
        let mut b = [0u8; 2];
        let seguinte = match ler_cru(d.h, b.as_mut_ptr(), t) {
            Some(k) if k == t => u16::from_le_bytes(b),
            _ => {
                *p.add(j) = T::de(13);
                j += 1;
                break;
            }
        };
        if d.marcas & (CANO | DISPOSITIVO) != 0 {
            if seguinte == 10 {
                *p.add(j) = T::de(10)
            } else {
                *p.add(j) = T::de(13);
                d.sobra[..2].copy_from_slice(&b);
                d.quantos = t as u8;
            }
            j += 1;
        } else if j == 0 && seguinte == 10 {
            *p = T::de(10);
            j = 1;
        } else {
            SetFilePointerEx(d.h, -(t as i64), null_mut(), 1);
            if seguinte != 10 {
                *p.add(j) = T::de(13);
                j += 1
            }
        }
    }
    (j * t) as i32
}
/// Arquivo UTF-8 lido como texto largo. O trecho é cortado em bytes e só depois traduzido.
unsafe fn ler_utf8(d: &mut Descritor, p: *mut u16, n: usize) -> i32 {
    let mut v = alloc::vec![0u8; n.max(4)];
    let guardados = d.quantos as usize;
    let em_ordem = d.marcas & (CANO | DISPOSITIVO) != 0;
    if em_ordem && guardados > 1 {
        // Pedaço de letra guardado de um cano: junta com o que chegar.
        v[..guardados].copy_from_slice(&d.sobra[..guardados]);
        d.quantos = 0;
    }
    let adiante = if d.quantos == 0 { guardados } else { 0 };
    if !em_ordem {
        SetFilePointerEx(d.h, 0, &mut d.inicio, 1);
        if n * 2 < v.len() {
            // Pedido menor que o mínimo de quatro bytes que a leitura tira do arquivo: se vierem
            // mais do que cabem, é erro, com o que estiver no último erro do sistema.
            let Some(k) = ler_cru(d.h, v.as_mut_ptr(), v.len()) else {
                return -1;
            };
            if k > n * 2 {
                return falha_de_leitura().map_or(-1, |k| k as i32);
            }
            SetFilePointerEx(d.h, d.inicio, null_mut(), 0);
        }
    }
    let k = ler_texto(d, v.as_mut_ptr().add(adiante), v.len() - adiante);
    if k < 0 {
        return -1;
    }
    if d.tirados == 0 && adiante == 0 {
        return 0;
    }
    v.truncate(adiante + k as usize);
    if d.tirados > n * 2 {
        anotar_sistema();
        return -1;
    }
    if v.is_empty() {
        return 0;
    }
    // Uma letra partida na ponta fica para a próxima leitura.
    // A letra começa em um dos cinco últimos bytes; se nenhum serve de começo, é erro.
    let fundo = v.len().saturating_sub(5);
    let (i, casas) = if v[v.len() - 1] < 0x80 {
        (v.len() - 1, 1)
    } else {
        let Some(i) = v[fundo..].iter().rposition(|c| (0xc0..0xf8).contains(c)) else {
            anotar(EILSEQ);
            return -1;
        };
        (
            i + fundo,
            match v[i + fundo] {
                0..=0xdf => 2,
                0xe0..=0xef => 3,
                _ => 4,
            },
        )
    };
    let volta = v.len() - i;
    if volta != casas {
        if em_ordem {
            d.sobra[..volta].copy_from_slice(&v[i..]);
            d.quantos = volta as u8;
        } else {
            SetFilePointerEx(d.h, -(volta as i64), null_mut(), 1);
            d.marcas &= !FIM;
        }
        v.truncate(i);
    }
    let r = MultiByteToWideChar(UTF8, 0, v.as_ptr(), v.len() as i32, p, n as i32);
    if r == 0 {
        anotar_sistema();
        return -1;
    }
    r * 2
}

/// Posição depois de `n` letras do último trecho lido de um arquivo UTF-8.
pub unsafe fn percorrer(fd: i32, n: usize) -> i64 {
    let Some(d) = aberto(fd) else { return -1 };
    let mut fim = 0;
    SetFilePointerEx(d.h, 0, &mut fim, 1);
    let mut v = alloc::vec![0u8; (fim - d.inicio).max(0) as usize];
    SetFilePointerEx(d.h, d.inicio, null_mut(), 0);
    let lidos = ler_cru(d.h, v.as_mut_ptr(), v.len()).unwrap_or(0);
    SetFilePointerEx(d.h, fim, null_mut(), 0);
    v.truncate(lidos);
    let mut i = 0;
    for _ in 0..n {
        i += match v.get(i) {
            None => break,
            Some(13) if v.get(i + 1) == Some(&10) => 2,
            Some(0xc0..=0xdf) => 2,
            Some(0xe0..=0xef) => 3,
            Some(0xf0..) => 4,
            _ => 1,
        };
    }
    d.inicio + i.min(v.len()) as i64
}

pub unsafe fn ler(fd: i32, p: *mut u8, n: u32) -> i32 {
    let Some(d) = aberto(fd) else { return -1 };
    if n > i32::MAX as u32 {
        invalido(EINVAL);
        return -1;
    }
    if n == 0 || d.marcas & FIM != 0 {
        return 0;
    }
    if p.is_null() {
        invalido(EINVAL);
        return -1;
    }
    if n % 2 != 0 && d.codigo != Codigo::Curto {
        invalido(EINVAL);
        return -1;
    }
    if d.marcas & TEXTO == 0 && d.codigo == Codigo::Utf8 {
        // Medido: aberto como UTF-8 e depois passado para binário, o Windows lê o trecho e avança,
        // mas nunca entrega os bytes a quem chamou.
        let mut v = alloc::vec![0u8; (n as usize / 2).max(4)];
        let Some(k) = ler_cru(d.h, v.as_mut_ptr(), v.len()) else {
            return -1;
        };
        if k > n as usize {
            anotar_sistema();
            return -1;
        }
        return k as i32;
    }
    if d.marcas & TEXTO == 0 {
        return ler_cru(d.h, p, n as usize).map_or(-1, |n| n as i32);
    }
    if d.codigo == Codigo::Curto {
        return ler_texto(d, p, n as usize);
    }
    if d.codigo == Codigo::Utf16 {
        ler_texto(d, p.cast::<u16>(), n as usize / 2)
    } else {
        ler_utf8(d, p.cast(), n as usize / 2)
    }
}

pub unsafe fn gravar(fd: i32, p: *const u8, n: u32) -> i32 {
    let Some(d) = aberto(fd) else { return -1 };
    if n == 0 {
        return 0;
    }
    if p.is_null() {
        invalido(EINVAL);
        return -1;
    }
    let largo = d.marcas & TEXTO != 0 && d.codigo != Codigo::Curto;
    if d.codigo != Codigo::Curto && n % 2 != 0 {
        invalido(EINVAL);
        return -1;
    }
    if d.marcas & ANEXA != 0 {
        SetFilePointerEx(d.h, 0, null_mut(), 2);
    }
    let dados = core::slice::from_raw_parts(p, n as usize);
    let mut trocado = Vec::new();
    if largo {
        let mut u = Vec::with_capacity(dados.len() / 2);
        for c in dados.as_chunks::<2>().0 {
            let c = u16::from_le_bytes(*c);
            if c == 10 {
                u.push(13)
            }
            u.push(c);
        }
        if d.codigo == Codigo::Utf16 {
            trocado.extend(u.iter().flat_map(|c| c.to_le_bytes()))
        } else {
            for c in char::decode_utf16(u) {
                trocado.extend(c.unwrap_or('\u{fffd}').encode_utf8(&mut [0; 4]).bytes())
            }
        }
    } else if d.marcas & TEXTO != 0 {
        trocado.reserve(dados.len() + dados.len() / 16);
        for &c in dados {
            if c == 10 {
                trocado.push(13)
            }
            trocado.push(c)
        }
    }
    let sai: &[u8] = if d.marcas & TEXTO != 0 {
        &trocado
    } else {
        dados
    };
    let mut feito = 0;
    let mut erro = 0;
    while feito < sai.len() {
        let mut k = 0;
        if WriteFile(
            d.h,
            sai.as_ptr().add(feito),
            sai.len() as u32 - feito as u32,
            &mut k,
            null_mut(),
        ) == 0
        {
            erro = GetLastError();
            break;
        }
        feito += k as usize;
        if k == 0 {
            break;
        }
    }
    if feito == sai.len() {
        return n as i32;
    }
    if feito > 0 {
        return (feito
            - sai[..feito]
                .windows(2)
                .filter(|w| d.marcas & TEXTO != 0 && *w == b"\r\n")
                .count()) as i32;
    }
    (*eu()).doserrno = erro;
    if erro == 5 {
        anotar(EBADF)
    } else if erro != 0 {
        anotar(traduzir(erro))
    } else if d.marcas & DISPOSITIVO != 0 && *p == 26 {
        return 0;
    } else {
        anotar(ENOSPC)
    }
    -1
}

pub unsafe fn mover(fd: i32, v: i64, de: i32) -> i64 {
    let Some(d) = aberto(fd) else { return -1 };
    let mut n = 0;
    if SetFilePointerEx(d.h, v, &mut n, de as u32) == 0 {
        anotar_sistema();
        return -1;
    }
    d.marcas &= !FIM;
    n
}

pub unsafe fn fechar(fd: i32) -> i32 {
    let Some(d) = aberto(fd) else { return -1 };
    let _p = TRAVA.prender();
    // Saída e erro podem ser o mesmo objeto: só o último a sair o fecha.
    let t = &*TABELA.p();
    let igual =
        fd > 0 && fd < 3 && t[3 - fd as usize].marcas & ABERTO != 0 && t[3 - fd as usize].h == d.h;
    let h = d.h;
    d.marcas = 0;
    padrao(fd as usize, 0);
    if igual || h as isize == -2 || CloseHandle(h) != 0 {
        return 0;
    }
    anotar_sistema();
    -1
}

/// Abre com os mesmos números da função de C. Devolve o descritor ou -1, com o erro anotado.
pub unsafe fn abrir_largo(nome: *const u16, op: i32, divide: i32, permissao: i32) -> i32 {
    exigir!(!nome.is_null(), -1);
    abrir(nome, op, divide, permissao)
}
unsafe fn com_erro(quem: *mut i32, r: i32) -> i32 {
    *quem = r;
    if r < 0 {
        (*eu()).errno
    } else {
        0
    }
}

pub unsafe fn cortar(fd: i32, n: i64) -> i32 {
    let Some(d) = aberto(fd) else { return EBADF };
    exigir!(n >= 0, EINVAL);
    let mut antes = 0;
    let mut fim = 0;
    if SetFilePointerEx(d.h, 0, &mut antes, 1) == 0 || SetFilePointerEx(d.h, 0, &mut fim, 2) == 0 {
        anotar_sistema();
        return (*eu()).errno;
    }
    d.marcas &= !FIM;
    let mut r = 0;
    if n > fim {
        // O pedaço novo é gravado com zeros.
        let zeros = [0u8; 4096];
        let mut falta = n - fim;
        while falta > 0 {
            if d.codigo != Codigo::Curto && falta < 4096 && falta % 2 != 0 {
                invalido(EINVAL);
                r = EINVAL;
                break;
            }
            let mut k = 0;
            if WriteFile(
                d.h,
                zeros.as_ptr(),
                falta.min(4096) as u32,
                &mut k,
                null_mut(),
            ) == 0
                || k == 0
            {
                anotar_sistema();
                r = (*eu()).errno;
                break;
            }
            falta -= k as i64;
        }
    } else if n < fim && (SetFilePointerEx(d.h, n, null_mut(), 0) == 0 || SetEndOfFile(d.h) == 0) {
        anotar_sistema();
        r = EACCES;
        anotar(r)
    }
    // Se não deu para crescer, o arquivo fica em modo binário daí em diante, como no Windows.
    if r != 0 && n > fim {
        d.marcas &= !TEXTO
    }
    SetFilePointerEx(d.h, antes, null_mut(), 0);
    r
}

api! {
    fn _wopen(n: *const u16, op: i32, p: i32) -> i32 { abrir_largo(n, op, 0x40, p) }
    fn _open(n: *const u8, op: i32, p: i32) -> i32 { exigir!(!n.is_null(), -1); abrir_largo(caminho(n).as_ptr(), op, 0x40, p) }
    fn _wsopen(n: *const u16, op: i32, d: i32, p: i32) -> i32 { abrir_largo(n, op, d, p) }
    fn _sopen(n: *const u8, op: i32, d: i32, p: i32) -> i32 { exigir!(!n.is_null(), -1); abrir_largo(caminho(n).as_ptr(), op, d, p) }
    fn _wsopen_s(f: *mut i32, n: *const u16, op: i32, d: i32, p: i32) -> i32 { exigir!(!f.is_null(), EINVAL); com_erro(f, abrir_largo(n, op, d, p)) }
    fn _sopen_s(f: *mut i32, n: *const u8, op: i32, d: i32, p: i32) -> i32 {
        exigir!(!f.is_null(), EINVAL); *f = -1; exigir!(!n.is_null(), EINVAL); com_erro(f, abrir_largo(caminho(n).as_ptr(), op, d, p))
    }
    fn _wsopen_dispatch(n: *const u16, op: i32, d: i32, p: i32, f: *mut i32, _s: i32) -> i32 { _wsopen_s(f, n, op, d, p) }
    fn _sopen_dispatch(n: *const u8, op: i32, d: i32, p: i32, f: *mut i32, _s: i32) -> i32 { _sopen_s(f, n, op, d, p) }
    fn _wcreat(n: *const u16, p: i32) -> i32 { _wopen(n, O_AMBOS | O_CRIA | O_CORTA, p) }
    fn _creat(n: *const u8, p: i32) -> i32 { _open(n, O_AMBOS | O_CRIA | O_CORTA, p) }
    fn _close(fd: i32) -> i32 { fechar(fd) }
    fn _read(fd: i32, p: *mut u8, n: u32) -> i32 { ler(fd, p, n) }
    fn _write(fd: i32, p: *const u8, n: u32) -> i32 { gravar(fd, p, n) }
    fn _lseeki64(fd: i32, v: i64, de: i32) -> i64 { mover(fd, v, de) }
    fn _lseek(fd: i32, v: i32, de: i32) -> i32 { mover(fd, v as i64, de) as i32 }
    fn _telli64(fd: i32) -> i64 { mover_sem_mexer(fd) }
    fn _tell(fd: i32) -> i32 { mover_sem_mexer(fd) as i32 }
    fn _filelengthi64(fd: i32) -> i64 {
        let Some(d) = aberto(fd) else { return -1 };
        let mut n = 0;
        if GetFileSizeEx(d.h, &mut n) == 0 { anotar_sistema(); return -1; }
        d.marcas &= !FIM;
        n
    }
    fn _filelength(fd: i32) -> i32 { _filelengthi64(fd) as i32 }
    fn _eof(fd: i32) -> i32 {
        let Some(d) = aberto(fd) else { return -1 };
        let (mut aqui, mut fim) = (0, 0);
        if SetFilePointerEx(d.h, 0, &mut aqui, 1) == 0 || GetFileSizeEx(d.h, &mut fim) == 0 { anotar_sistema(); return -1; }
        d.marcas &= !FIM;
        (aqui == fim) as i32
    }
    fn _isatty(fd: i32) -> i32 { aberto(fd).map_or(0, |d| (d.marcas & DISPOSITIVO) as i32) }
    fn _commit(fd: i32) -> i32 {
        let Some(d) = aberto(fd) else { return -1 };
        if FlushFileBuffers(d.h) != 0 { return 0; }
        (*eu()).doserrno = GetLastError();
        anotar(EBADF);
        -1
    }
    fn _setmode(fd: i32, modo: i32) -> i32 {
        exigir!([O_TEXTO, O_BINARIO, O_LARGO, O_UTF16, O_UTF8].contains(&modo), -1);
        let Some(d) = aberto(fd) else { return -1 };
        let antes = match (d.marcas & TEXTO != 0, d.codigo) { (false, _) => O_BINARIO, (_, Codigo::Curto) => O_TEXTO, (_, Codigo::Utf8) => O_UTF8, _ => O_LARGO };
        d.marcas = d.marcas & !TEXTO | if modo == O_BINARIO { 0 } else { TEXTO };
        d.codigo = match modo { O_UTF8 => Codigo::Utf8, O_LARGO | O_UTF16 => Codigo::Utf16, O_BINARIO => d.codigo, _ => Codigo::Curto };
        antes
    }
    fn _set_fmode(m: i32) -> i32 { exigir!([O_TEXTO, O_BINARIO, O_LARGO].contains(&m), EINVAL); MODO_PADRAO.por(m); 0 }
    fn _get_fmode(m: *mut i32) -> i32 { exigir!(!m.is_null(), EINVAL); *m = MODO_PADRAO.ler(); 0 }
    fn __p__fmode() -> *mut i32 { MODO_PADRAO.p() }
    fn __p__commode() -> *mut i32 { GRAVA_JA.p() }
    fn _umask(m: i32) -> i32 { MASCARA.p().replace(m & 0x180) }
    fn _umask_s(m: i32, antes: *mut i32) -> i32 { exigir!(!antes.is_null(), EINVAL); exigir!(m & !0x180 == 0, EINVAL); *antes = _umask(m); 0 }
    fn _get_osfhandle(fd: i32) -> isize { aberto(fd).map_or(-1, |d| d.h as isize) }
    fn _open_osfhandle(h: Handle, op: i32) -> i32 {
        let Some(tipo) = especie(h) else { anotar_sistema(); return -1 };
        let mut m = tipo;
        if op & O_ANEXA != 0 { m |= ANEXA }
        if op & O_TEXTO != 0 { m |= TEXTO }
        if op & O_NAO_HERDA != 0 { m |= NAO_HERDA }
        guardar(h, m, Codigo::Curto)
    }
    fn _dup(fd: i32) -> i32 {
        let Some(d) = aberto(fd) else { return -1 };
        let mut h = 0;
        if DuplicateHandle(INVALIDO, d.h, INVALIDO, &mut h, 0, 1, 2) == 0 { anotar_sistema(); return -1; }
        guardar(h, d.marcas & !NAO_HERDA, d.codigo)
    }
    fn _dup2(de: i32, para: i32) -> i32 {
        let Some(d) = aberto(de) else { return -1 };
        if !(0..MAXIMO as i32).contains(&para) { (*eu()).doserrno = 0; invalido(EBADF); return -1; }
        if de == para { return 0; }
        let mut h = 0;
        if DuplicateHandle(INVALIDO, d.h, INVALIDO, &mut h, 0, 1, 2) == 0 { anotar_sistema(); return -1; }
        if achado(para).is_some() { fechar(para); }
        let _p = TRAVA.prender();
        (*TABELA.p())[para as usize] = Descritor { h, marcas: d.marcas & !NAO_HERDA, codigo: d.codigo, sobra: d.sobra, quantos: d.quantos, quebra_antes: false, tirados: 0, inicio: 0 };
        padrao(para as usize, h);
        0
    }
    fn _pipe(p: *mut i32, n: u32, modo: i32) -> i32 {
        exigir!(!p.is_null(), -1);
        *p = -1; *p.add(1) = -1;
        exigir!(modo & !(O_NAO_HERDA | O_BINARIO | O_TEXTO) == 0 && modo & (O_BINARIO | O_TEXTO) != O_BINARIO | O_TEXTO, -1);
        let s = Seguranca { tamanho: 24, descritor: 0, herda: (modo & O_NAO_HERDA == 0) as i32 };
        let (mut l, mut e) = (0, 0);
        if CreatePipe(&mut l, &mut e, &s, n) == 0 { anotar_sistema(); return -1; }
        let texto = modo & O_TEXTO != 0 || modo & O_BINARIO == 0 && MODO_PADRAO.ler() & O_BINARIO == 0;
        let m = CANO | if texto { TEXTO } else { 0 } | if modo & O_NAO_HERDA != 0 { NAO_HERDA } else { 0 };
        *p = guardar(l, m, Codigo::Curto);
        *p.add(1) = guardar(e, m, Codigo::Curto);
        0
    }
    fn _chsize_s(fd: i32, n: i64) -> i32 { cortar(fd, n) }
    fn _chsize(fd: i32, n: i32) -> i32 { if cortar(fd, n as i64) == 0 { 0 } else { -1 } }
}

unsafe fn mover_sem_mexer(fd: i32) -> i64 {
    let Some(d) = aberto(fd) else { return -1 };
    let mut n = 0;
    if SetFilePointerEx(d.h, 0, &mut n, 1) == 0 {
        anotar_sistema();
        return -1;
    }
    d.marcas &= !FIM;
    n
}
