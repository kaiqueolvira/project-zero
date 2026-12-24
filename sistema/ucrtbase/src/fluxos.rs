//! `FILE`: arquivos com espera na memória (`fopen`, `fgetc`, `fwrite`, `printf`).

use crate::base::*;
use crate::converte::{um_largo, Fonte, PARTIDA};
use crate::descritores::*;
use crate::formata::{formatar, Args, OP_RIGOROSO};
use crate::letras::{comeca, curto, IDIOMA, UTF8};
use crate::texto::*;
use crate::varredura::varrer;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::ptr::null_mut;

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn InitializeCriticalSection(c: *mut [usize; 5]);
    fn EnterCriticalSection(c: *mut [usize; 5]);
    fn LeaveCriticalSection(c: *mut [usize; 5]);
    fn DeleteFileW(n: *const u16) -> i32;
    fn GetCurrentProcessId() -> u32;
    fn GetTempPathW(n: u32, p: *mut u16) -> u32;
    fn GetFileAttributesW(n: *const u16) -> u32;
}

const LE: u32 = 1;
const GRAVA: u32 = 2;
const ATUALIZA: u32 = 4;
const F_FIM: u32 = 8;
const F_ERRO: u32 = 0x10;
const CTRL_Z: u32 = 0x20;
const ESPERA_NOSSA: u32 = 0x40;
const ESPERA_DELE: u32 = 0x80;
const SEM_ESPERA: u32 = 0x400;
const EM_USO: u32 = 0x2000;
const GRAVA_JA: u32 = 0x4000;

pub struct Fluxo {
    p: *mut u8,
    base: *mut u8,
    /// Quantos bytes ainda há para ler, ou quantos ainda cabem.
    resta: i32,
    marcas: u32,
    fd: i32,
    cabe: i32,
    sozinho: [u8; 4],
    apagar: Vec<u16>,
    trava: [usize; 5],
}
const ESPERA: i32 = 4096;
const MAXIMO: usize = 8192;
static LISTA: Global<[*mut Fluxo; MAXIMO]> = Global::new([null_mut(); MAXIMO]);
static QUANTOS: Global<i32> = Global::new(512);
static TRAVA: Trava = Trava::new();
static GRAVA_SEMPRE: Global<i32> = Global::new(0);

struct Preso(*mut Fluxo);
impl Preso {
    unsafe fn novo(f: *mut Fluxo) -> Self {
        EnterCriticalSection(&raw mut (*f).trava);
        Self(f)
    }
}
impl Drop for Preso {
    // SAFETY: a trava foi presa em `novo` e o bloco do fluxo nunca é devolvido.
    fn drop(&mut self) {
        unsafe { LeaveCriticalSection(&raw mut (*self.0).trava) }
    }
}
macro_rules! preso {
    ($f:ident, $r:expr) => {
        exigir!(!$f.is_null(), $r);
        let _preso = Preso::novo($f);
        let $f = &mut *$f;
    };
}

unsafe fn criar() -> *mut Fluxo {
    let f = Box::into_raw(Box::new(Fluxo {
        p: null_mut(),
        base: null_mut(),
        resta: 0,
        marcas: 0,
        fd: -1,
        cabe: 0,
        sozinho: [0; 4],
        apagar: Vec::new(),
        trava: [0; 5],
    }));
    InitializeCriticalSection(&raw mut (*f).trava);
    f
}
pub unsafe fn iniciar() {
    for i in 0..3 {
        let f = criar();
        (*f).fd = i;
        (*f).marcas =
            EM_USO | if i == 0 { LE } else { GRAVA } | if i == 2 { SEM_ESPERA } else { 0 };
        // Entrada e saídas só mostram a direção depois do primeiro uso.
        (*f).marcas = EM_USO | if i == 2 { SEM_ESPERA } else { 0 } | ATUALIZA;
        (*LISTA.p())[i as usize] = f;
    }
}
pub unsafe fn padrao(i: usize) -> *mut Fluxo {
    (*LISTA.p())[i]
}

unsafe fn vago() -> *mut Fluxo {
    let _p = TRAVA.prender();
    for f in (*LISTA.p()).iter_mut().take(QUANTOS.ler() as usize) {
        if f.is_null() {
            *f = criar()
        }
        let x = &mut **f;
        if x.marcas & EM_USO == 0 {
            x.marcas = EM_USO;
            x.resta = 0;
            x.fd = -1;
            x.p = null_mut();
            x.base = null_mut();
            x.cabe = 0;
            return *f;
        }
    }
    null_mut()
}

/// A espera nasce zerada: programa que lê logo depois de gravar vê o que há nela.
const ZERADA: u32 = 8;
/// Espera de tamanho escolhido pelo programa com `setvbuf`.
const PEDIDA: u32 = 1 << 30;
/// Tamanho da primeira leitura depois de um `fseek`.
const CURTA: i32 = 512;
const GRAVA_E_LE: u32 = GRAVA | ATUALIZA;

impl Fluxo {
    fn grande(&self) -> bool {
        self.marcas & (ESPERA_NOSSA | ESPERA_DELE) != 0
    }
    fn automatica(&self) -> bool {
        self.marcas & (ESPERA_NOSSA | PEDIDA) == ESPERA_NOSSA
    }
    fn tem_espera(&self) -> bool {
        !self.base.is_null()
    }
    unsafe fn texto(&self) -> bool {
        achado(self.fd).is_some_and(|d| d.marcas & TEXTO != 0)
    }
    unsafe fn codigo(&self) -> Codigo {
        achado(self.fd)
            .filter(|d| d.marcas & TEXTO != 0)
            .map_or(Codigo::Curto, |d| d.codigo)
    }
    unsafe fn tela(&self) -> bool {
        achado(self.fd).is_some_and(|d| d.marcas & DISPOSITIVO != 0)
    }

    unsafe fn reservar(&mut self) {
        let q = HeapAlloc(GetProcessHeap(), ZERADA, ESPERA as usize);
        if self.marcas & SEM_ESPERA != 0 || q.is_null() {
            if !q.is_null() {
                HeapFree(GetProcessHeap(), 0, q);
            }
            self.marcas |= SEM_ESPERA;
            self.base = &raw mut self.sozinho[0];
            self.cabe = 2;
        } else {
            self.marcas |= ESPERA_NOSSA;
            self.base = q;
            self.cabe = ESPERA;
        }
        self.p = self.base;
        self.resta = 0;
    }
    unsafe fn devolver(&mut self) {
        if self.marcas & ESPERA_NOSSA != 0 {
            HeapFree(GetProcessHeap(), 0, self.base);
        }
        self.marcas &= !(ESPERA_NOSSA | ESPERA_DELE | PEDIDA);
        self.base = null_mut();
        self.p = null_mut();
        self.resta = 0;
        self.cabe = 0;
    }

    /// Enche a espera e devolve o primeiro byte.
    unsafe fn encher(&mut self) -> i32 {
        if self.marcas & EM_USO == 0 {
            return -1;
        }
        if self.marcas & GRAVA != 0 {
            self.marcas |= F_ERRO;
            return -1;
        }
        self.marcas |= LE;
        if !self.tem_espera() {
            self.reservar()
        } else {
            self.p = self.base
        }
        let n = ler(self.fd, self.base, self.cabe as u32);
        if self.automatica() {
            self.cabe = ESPERA
        }
        if n <= 0 {
            self.marcas |= if n == 0 { F_FIM } else { F_ERRO };
            self.resta = 0;
            return -1;
        }
        if self.marcas & ATUALIZA == 0 && achado(self.fd).is_some_and(|d| d.marcas & FIM != 0) {
            self.marcas |= CTRL_Z
        }
        self.resta = n - 1;
        self.p = self.base.add(1);
        *self.base as i32
    }
    unsafe fn pegar(&mut self) -> i32 {
        self.resta -= 1;
        if self.resta >= 0 {
            let c = *self.p;
            self.p = self.p.add(1);
            c as i32
        } else {
            self.encher()
        }
    }
    /// Passa o fluxo para gravação.
    unsafe fn virar(&mut self) -> bool {
        if self.marcas & (GRAVA | ATUALIZA) == 0 {
            anotar(EBADF);
            self.marcas |= F_ERRO;
            return false;
        }
        if self.marcas & LE != 0 {
            self.resta = 0;
            // Vale no fim do arquivo, mesmo que nenhuma leitura tenha batido nele ainda.
            if self.marcas & F_FIM == 0
                && (self.grande() && self.p == self.base
                    || _telli64(self.fd) != _filelengthi64(self.fd))
            {
                self.marcas |= F_ERRO;
                return false;
            }
            self.p = self.base;
            self.marcas &= !LE;
        }
        self.marcas = self.marcas & !F_FIM | GRAVA;
        self.resta = 0;
        if !self.tem_espera() && !(self.fd > 0 && self.fd < 3 && self.tela()) {
            self.reservar()
        }
        true
    }
    /// Sem lugar: grava o que espera e guarda `c`.
    unsafe fn esvaziar(&mut self, c: u8) -> i32 {
        if !self.virar() {
            return -1;
        }
        let certo = if self.grande() {
            let n = self.p.offset_from(self.base) as i32;
            self.p = self.base.add(1);
            self.resta = self.cabe - 1;
            let mut feito = 0;
            if n > 0 {
                feito = gravar(self.fd, self.base, n as u32)
            } else if achado(self.fd).is_some_and(|d| d.marcas & ANEXA != 0) {
                mover(self.fd, 0, 2);
            }
            *self.base = c;
            feito == n
        } else {
            gravar(self.fd, &c, 1) == 1
        };
        if !certo {
            self.marcas |= F_ERRO;
            return -1;
        }
        c as i32
    }
    unsafe fn por(&mut self, c: u8) -> i32 {
        self.resta -= 1;
        if self.resta >= 0 {
            *self.p = c;
            self.p = self.p.add(1);
            c as i32
        } else {
            self.esvaziar(c)
        }
    }
    unsafe fn despejar(&mut self) -> i32 {
        let mut r = 0;
        if self.marcas & (LE | GRAVA) == GRAVA && self.grande() {
            let n = self.p.offset_from(self.base) as i32;
            if n > 0 {
                if gravar(self.fd, self.base, n as u32) == n {
                    if self.marcas & ATUALIZA != 0 {
                        self.marcas &= !GRAVA
                    }
                } else {
                    self.marcas |= F_ERRO;
                    r = -1
                }
            }
        }
        self.p = self.base;
        self.resta = 0;
        r
    }
    unsafe fn sincronizar(&mut self) -> i32 {
        // Quem está lendo ou não tem espera fica como está.
        if self.marcas & (LE | GRAVA) == GRAVA && self.grande() && self.despejar() != 0 {
            return -1;
        }
        if self.marcas & GRAVA_JA != 0 && _commit(self.fd) != 0 {
            return -1;
        }
        0
    }

    /// Posição no arquivo. Em texto ela é uma estimativa, feita como no Windows.
    unsafe fn onde(&mut self) -> i64 {
        if self.resta < 0 {
            self.resta = 0
        }
        let pos = _telli64(self.fd);
        if pos < 0 {
            return -1;
        }
        if !self.grande() {
            return pos - self.resta as i64;
        }
        let mut andou = self.p.offset_from(self.base) as i64;
        if self.marcas & (LE | GRAVA) == 0 {
            if self.marcas & ATUALIZA == 0 {
                anotar(EINVAL);
                return -1;
            }
            return if pos == 0 { andou } else { pos + andou };
        }
        let texto = self.texto();
        let codigo = self.codigo();
        let base = self.base;
        let quebras = |n: i64| -> i64 {
            if !texto {
                return 0;
            }
            let t = core::slice::from_raw_parts(base, n as usize);
            if codigo == Codigo::Curto {
                t.iter().filter(|c| **c == 10).count() as i64
            } else {
                t.chunks_exact(2).filter(|c| **c == [10, 0]).count() as i64 * 2
            }
        };
        let lidos = andou + self.resta as i64;
        andou += quebras(andou);
        if pos == 0 {
            return andou;
        }
        // Cada letra comum ocupa dois bytes na espera e só um no arquivo UTF-8.
        let parte = if codigo == Codigo::Utf8 { 2 } else { 1 };
        if self.marcas & LE == 0 {
            return pos + andou / parte;
        }
        if self.resta == 0 {
            return pos;
        }
        if !texto {
            return pos - lidos + andou;
        }
        if codigo == Codigo::Utf8
            && core::slice::from_raw_parts(base, lidos as usize)
                .chunks_exact(2)
                .any(|c| c[0] > 127 || c[1] != 0)
        {
            return percorrer(self.fd, self.p.offset_from(base) as usize / 2);
        }
        let cru = if mover(self.fd, 0, 2) == pos {
            lidos + quebras(lidos) + (self.marcas & CTRL_Z != 0) as i64
        } else {
            mover(self.fd, pos, 0);
            let cheio = if lidos <= 512
                && self.marcas & ESPERA_NOSSA != 0
                && self.cabe == ESPERA
                && codigo == Codigo::Curto
            {
                512
            } else {
                self.cabe as i64
            };
            cheio
                + if achado(self.fd).is_some_and(|d| d.quebra_antes) {
                    if codigo == Codigo::Utf16 {
                        2
                    } else {
                        1
                    }
                } else {
                    0
                }
        };
        pos - cru / parte + andou / parte
    }
    unsafe fn ir(&mut self, mut v: i64, mut de: i32) -> i32 {
        if self.marcas & EM_USO == 0 {
            anotar(EINVAL);
            return -1;
        }
        self.marcas &= !F_FIM;
        // Quanto andar na espera. Só muda alguma coisa depois de um `ungetc`.
        let mut anda = v;
        if de == 1 {
            v += self.onde();
            de = 0
        } else {
            anda = v - _telli64(self.fd) + self.resta as i64
        }
        // Fluxo binário só de leitura: dentro da espera, basta andar nela.
        if de == 0
            && self.marcas & (LE | GRAVA | ATUALIZA) == LE
            && self.resta > 0
            && !self.texto()
            && (-(self.p.offset_from(self.base) as i64)..=self.resta as i64).contains(&anda)
        {
            self.p = self.p.offset(anda as isize);
            self.resta -= anda as i32;
            return 0;
        }
        self.despejar();
        if self.marcas & ATUALIZA != 0 {
            self.marcas &= !(LE | GRAVA)
        } else if self.marcas & LE != 0 && self.automatica() {
            self.cabe = CURTA
        }
        if mover(self.fd, v, de) == -1 {
            -1
        } else {
            0
        }
    }

    unsafe fn ler_bloco(&mut self, d: *mut u8, total: usize) -> usize {
        let mut falta = total;
        let mut tam = if self.tem_espera() {
            self.cabe as usize
        } else {
            ESPERA as usize
        };
        while falta > 0 {
            let q = d.add(total - falta);
            if self.tem_espera() && self.resta != 0 {
                if self.resta < 0 {
                    self.marcas |= F_ERRO;
                    return total - falta;
                }
                let n = falta.min(self.resta as usize);
                core::ptr::copy(self.p, q, n);
                self.p = self.p.add(n);
                self.resta -= n as i32;
                falta -= n;
            } else if falta >= tam {
                let n = if tam > 0 { falta - falta % tam } else { falta }.min(0x7fff_f000);
                // A leitura direta deixa a espera vazia.
                self.p = self.base;
                self.resta = 0;
                let r = ler(self.fd, q, n as u32);
                if r <= 0 {
                    self.marcas |= if r == 0 { F_FIM } else { F_ERRO };
                    return total - falta;
                }
                falta -= r as usize;
            } else {
                let c = self.encher();
                if c < 0 {
                    return total - falta;
                }
                *q = c as u8;
                falta -= 1;
                tam = self.cabe as usize;
            }
        }
        total
    }
    unsafe fn gravar_bloco(&mut self, d: *const u8, total: usize) -> usize {
        let mut falta = total;
        let mut tam = if self.tem_espera() {
            self.cabe as usize
        } else {
            ESPERA as usize
        };
        while falta > 0 {
            let q = d.add(total - falta);
            if self.grande() && self.resta != 0 {
                if self.resta < 0 || self.marcas & LE != 0 {
                    self.marcas |= F_ERRO;
                    return total - falta;
                }
                let n = falta.min(self.resta as usize);
                core::ptr::copy(q, self.p, n);
                self.p = self.p.add(n);
                self.resta -= n as i32;
                falta -= n;
            } else if falta >= tam {
                if self.grande() && self.despejar() != 0 {
                    return total - falta;
                }
                let n = if tam > 0 { falta - falta % tam } else { falta }.min(0x7fff_f000);
                let r = gravar(self.fd, q, n as u32);
                if r < 0 {
                    self.marcas |= F_ERRO;
                    return total - falta;
                }
                falta -= r as usize;
                if (r as usize) < n {
                    self.marcas |= F_ERRO;
                    return total - falta;
                }
            } else {
                if self.esvaziar(*q) < 0 {
                    return total - falta;
                }
                falta -= 1;
                tam = self.cabe.max(1) as usize;
            }
        }
        total
    }
    /// Letras largas saem byte por byte, menos nas saídas do programa.
    unsafe fn sair_largo(&mut self, t: &[u8]) -> bool {
        if (1..3).contains(&self.fd) {
            self.sair(t)
        } else {
            t.iter().all(|c| self.por(*c) >= 0)
        }
    }
    /// Texto inteiro de uma vez. Sem espera, sai em uma só gravação.
    unsafe fn sair(&mut self, t: &[u8]) -> bool {
        if t.is_empty() {
            return true;
        }
        if !((1..3).contains(&self.fd) && self.marcas & SEM_ESPERA != 0)
            && !(self.fd > 0 && self.fd < 3 && !self.grande() && self.tela())
        {
            return self.gravar_bloco(t.as_ptr(), t.len()) == t.len();
        }
        if !self.virar() {
            return false;
        }
        if gravar(self.fd, t.as_ptr(), t.len() as u32) != t.len() as i32 {
            self.marcas |= F_ERRO;
            return false;
        }
        true
    }

    unsafe fn pegar_largo(&mut self) -> Option<u16> {
        if self.texto() && self.codigo() == Codigo::Curto {
            let c = self.pegar();
            if c < 0 {
                return None;
            }
            let (mut t, mut k) = ([c as u8, 0], 1);
            if comeca(t[0]) {
                let c = self.pegar();
                if c < 0 {
                    self.devolve_byte(t[0]);
                    return None;
                }
                (t[1], k) = (c as u8, 2)
            }
            // Observado: lê no máximo dois bytes. O começo de uma letra maior fica guardado com o da
            // `mbtowc`, a chamada falha, e a letra só sai numa das próximas.
            let mut l = 0;
            if um_largo(&mut *PARTIDA.p(), &mut l, t.as_ptr(), k) < 0 {
                anotar(EILSEQ);
                return None;
            }
            return Some(l);
        }
        let (a, b) = (self.pegar(), self.pegar());
        (a >= 0 && b >= 0).then_some((b << 8 | a) as u16)
    }
    /// Bytes de uma letra larga como este fluxo os recebe.
    unsafe fn em_bytes(&self, c: u16, v: &mut Vec<u8>) -> bool {
        if self.texto() && self.codigo() == Codigo::Curto {
            let mut t = [0; 4];
            let Some(n) = curto(c as u32, &mut t) else {
                anotar(EILSEQ);
                // Observado: na UTF-8, meio par some e a gravação segue.
                return IDIOMA.ler() == UTF8;
            };
            v.extend(&t[..n]);
        } else {
            v.extend(c.to_le_bytes())
        }
        true
    }
    unsafe fn devolve_byte(&mut self, c: u8) -> bool {
        // Depois de gravar num fluxo de leitura e gravação também vale; só gravação, não.
        let pode =
            self.marcas & LE != 0 || matches!(self.marcas & (GRAVA | ATUALIZA), 0 | GRAVA_E_LE);
        if !pode {
            return false;
        }
        if !self.tem_espera() {
            self.reservar()
        }
        if self.p == self.base {
            if self.resta != 0 {
                return false;
            }
            self.p = self.p.add(1)
        }
        self.p = self.p.sub(1);
        *self.p = c;
        // Depois de uma leitura recusada a conta é -1, e a primeira letra devolvida se perde.
        self.resta += 1;
        self.marcas = self.marcas & !F_FIM | LE;
        true
    }
}

/// Entende o modo de `fopen`: números de `_open` e marcas do fluxo.
unsafe fn modo<T: Letra>(m: *const T) -> Option<(i32, u32)> {
    let mut p = m;
    let pula = |p: &mut *const T| {
        while (**p).n() == 32 {
            *p = p.add(1)
        }
    };
    pula(&mut p);
    let (mut op, mut marcas) = match (*p).n() as u8 {
        b'r' => (0, LE),
        b'w' => (O_ESCREVE | O_CRIA | O_CORTA, GRAVA),
        b'a' => (O_ESCREVE | O_CRIA | O_ANEXA, GRAVA),
        _ => return None,
    };
    if GRAVA_SEMPRE.ler() != 0 {
        marcas |= GRAVA_JA
    }
    p = p.add(1);
    let (mut mais, mut tipo, mut commit, mut acesso, mut codigo) =
        (false, false, false, false, false);
    let uma = |b: &mut bool| !core::mem::replace(b, true);
    loop {
        let c = (*p).n();
        p = p.add(1);
        let certo = match c as u8 {
            0 => break,
            b' ' => true,
            b'+' => {
                let r = uma(&mut mais);
                op = op & !3 | O_AMBOS;
                marcas = marcas & !(LE | GRAVA) | ATUALIZA;
                r
            }
            b'b' => {
                op |= O_BINARIO;
                uma(&mut tipo)
            }
            b't' => {
                op |= O_TEXTO;
                uma(&mut tipo)
            }
            b'c' => {
                marcas |= GRAVA_JA;
                uma(&mut commit)
            }
            b'n' => {
                marcas &= !GRAVA_JA;
                uma(&mut commit)
            }
            b'S' => {
                op |= 0x20;
                uma(&mut acesso)
            }
            b'R' => {
                op |= 0x10;
                uma(&mut acesso)
            }
            b'T' => {
                let r = op & O_CURTO == 0;
                op |= O_CURTO;
                r
            }
            b'D' => {
                let r = op & O_TEMPORARIO == 0;
                op |= O_TEMPORARIO;
                r
            }
            b'N' => {
                op |= O_NAO_HERDA;
                true
            }
            b'x' => {
                let r = op & (O_CORTA | O_SO_NOVO) == O_CORTA;
                op |= O_SO_NOVO;
                r
            }
            b',' => {
                codigo = true;
                break;
            }
            _ => false,
        };
        if !certo {
            return None;
        }
    }
    if codigo {
        pula(&mut p);
        for c in b"ccs" {
            if (*p).n() != *c as u16 {
                return None;
            }
            p = p.add(1)
        }
        pula(&mut p);
        if (*p).n() != b'=' as u16 {
            return None;
        }
        p = p.add(1);
        pula(&mut p);
        let resto: Vec<u8> = fatia(p)
            .iter()
            .map(|c| (c.n() as u8).to_ascii_uppercase())
            .collect();
        let (n, valor) = if resto.starts_with(b"UTF-8") {
            (5, O_UTF8)
        } else if resto.starts_with(b"UTF-16LE") {
            (8, O_UTF16)
        } else if resto.starts_with(b"UNICODE") {
            (7, O_LARGO)
        } else {
            return None;
        };
        if resto[n..].iter().any(|c| *c != b' ') {
            return None;
        }
        op |= valor;
    }
    Some((op, marcas))
}
unsafe fn abrir_em<T: Letra>(
    f: *mut Fluxo,
    nome: *const u16,
    m: *const T,
    divide: i32,
) -> *mut Fluxo {
    let x = &mut *f;
    let certo = if let Some((op, marcas)) = modo(m) {
        let fd = abrir_largo(nome, op, divide, 0x180);
        if fd >= 0 {
            x.fd = fd;
            x.marcas = EM_USO | marcas;
        }
        fd >= 0
    } else {
        invalido(EINVAL);
        false
    };
    if certo {
        return f;
    }
    x.marcas = 0;
    null_mut()
}
unsafe fn abrir_novo<T: Letra>(nome: *const u16, m: *const T, divide: i32) -> *mut Fluxo {
    exigir!(!m.is_null() && (*m).n() != 0, null_mut());
    exigir!(!nome.is_null(), null_mut());
    if *nome == 0 {
        anotar(EINVAL);
        return null_mut();
    }
    let f = vago();
    if f.is_null() {
        anotar(EMFILE);
        return f;
    }
    abrir_em(f, nome, m, divide)
}
unsafe fn fechar_fluxo(f: &mut Fluxo) -> i32 {
    if f.marcas & EM_USO == 0 {
        return -1;
    }
    let mut r = f.despejar();
    f.devolver();
    if fechar(f.fd) < 0 {
        r = -1
    }
    let apagar = core::mem::take(&mut f.apagar);
    if !apagar.is_empty() && DeleteFileW(apagar.as_ptr()) == 0 {
        r = -1
    }
    f.fd = -1;
    f.marcas = 0;
    r
}
unsafe fn reabrir<T: Letra>(
    nome: *const u16,
    m: *const T,
    f: *mut Fluxo,
    divide: i32,
) -> *mut Fluxo {
    exigir!(!f.is_null() && !m.is_null() && !nome.is_null(), null_mut());
    let _p = Preso::novo(f);
    let fd = (*f).fd;
    fechar_fluxo(&mut *f);
    (*f).resta = 0;
    (*f).p = null_mut();
    (*f).base = null_mut();
    (*f).cabe = 0;
    let _ = fd;
    if *nome == 0 {
        anotar(EINVAL);
        return null_mut();
    }
    abrir_em(f, nome, m, divide)
}

unsafe fn todos(mut faz: impl FnMut(&mut Fluxo) -> i32) -> i32 {
    let mut n = 0;
    let _p = TRAVA.prender();
    for &f in (*LISTA.p()).iter().take(QUANTOS.ler() as usize) {
        if f.is_null() || (*f).marcas & EM_USO == 0 {
            continue;
        }
        let _q = Preso::novo(f);
        n += faz(&mut *f);
    }
    n
}
unsafe fn sincronizar_todos() -> i32 {
    let mut r = 0;
    todos(|f| {
        if f.marcas & GRAVA != 0 && f.sincronizar() != 0 {
            r = -1
        }
        0
    });
    r
}
/// No fim do programa: grava tudo o que espera.
pub unsafe fn terminar() {
    for &f in (*LISTA.p()).iter() {
        if !f.is_null() && (*f).marcas & EM_USO != 0 && (*f).marcas & GRAVA != 0 {
            (*f).despejar();
        }
    }
}

unsafe fn imprimir<T: Letra>(op: u64, f: *mut Fluxo, m: *const T, a: Args) -> i32 {
    exigir!(!f.is_null() && !m.is_null(), -1);
    let _p = Preso::novo(f);
    let f = &mut *f;
    let largo_aqui = size_of::<T>() == 2;
    if !largo_aqui {
        exigir!(f.codigo() == Codigo::Curto, -1)
    }
    let mut v = Vec::new();
    let mut ruim = false;
    let r = formatar(op, m, a, &mut |c| {
        if largo_aqui {
            if !f.em_bytes(c, &mut v) {
                ruim = true;
                return false;
            }
        } else {
            v.push(c as u8)
        }
        true
    });
    if !f.sair(&v) {
        return -1;
    }
    if ruim {
        f.marcas |= F_ERRO;
    }
    r.unwrap_or(-1)
}

/// Lê do fluxo e devolve a última letra que não serviu.
struct DoFluxo<'a> {
    f: &'a mut Fluxo,
    vista: Option<u16>,
    fim: bool,
    largo: bool,
}
impl Fonte for DoFluxo<'_> {
    fn ver(&mut self) -> Option<u16> {
        if self.vista.is_none() && !self.fim {
            // SAFETY: o fluxo está preso durante toda a leitura.
            self.vista = unsafe {
                if self.largo {
                    self.f.pegar_largo()
                } else {
                    u16::try_from(self.f.pegar()).ok()
                }
            };
            self.fim = self.vista.is_none();
        }
        self.vista
    }
    fn andar(&mut self) {
        self.vista = None
    }
}
unsafe fn varrer_fluxo<T: Letra>(op: u64, f: *mut Fluxo, m: *const T, a: Args) -> i32 {
    exigir!(!f.is_null() && !m.is_null(), -1);
    let _p = Preso::novo(f);
    let largo = size_of::<T>() == 2;
    if !largo {
        exigir!((*f).codigo() == Codigo::Curto, -1)
    }
    let mut d = DoFluxo {
        f: &mut *f,
        vista: None,
        fim: false,
        largo,
    };
    let r = varrer(op, &mut d, m, a);
    if let Some(c) = d.vista {
        if largo {
            ungetwc(c, f);
        } else {
            (*f).devolve_byte(c as u8);
        }
    }
    r
}

unsafe fn linha(d: *mut u8, n: i32, f: *mut Fluxo) -> *mut u8 {
    exigir!(!d.is_null() || n == 0, null_mut());
    exigir!(n >= 0, null_mut());
    exigir!(!f.is_null(), null_mut());
    if n == 0 {
        return null_mut();
    }
    let _p = Preso::novo(f);
    exigir!((*f).codigo() == Codigo::Curto, null_mut());
    let mut i = 0;
    while i + 1 < n as usize {
        let c = (*f).pegar();
        if c < 0 {
            if i == 0 {
                return null_mut();
            }
            break;
        }
        *d.add(i) = c as u8;
        i += 1;
        if c == 10 {
            break;
        }
    }
    *d.add(i) = 0;
    d
}
unsafe fn linha_larga(d: *mut u16, n: i32, f: *mut Fluxo) -> *mut u16 {
    exigir!(!d.is_null() || n == 0, null_mut());
    exigir!(n >= 0, null_mut());
    exigir!(!f.is_null(), null_mut());
    if n == 0 {
        return null_mut();
    }
    let _p = Preso::novo(f);
    let mut i = 0;
    while i + 1 < n as usize {
        let Some(c) = (*f).pegar_largo() else {
            if i == 0 {
                return null_mut();
            }
            break;
        };
        *d.add(i) = c;
        i += 1;
        if c == 10 {
            break;
        }
    }
    *d.add(i) = 0;
    d
}
/// Linha da entrada sem a quebra. `cabe` é zero quando não há limite.
unsafe fn da_entrada<T: Letra>(d: *mut T, cabe: usize, largo: bool) -> *mut T {
    exigir!(!d.is_null() && cabe > 0, null_mut());
    let f = padrao(0);
    let _p = Preso::novo(f);
    let mut i = 0;
    loop {
        let c = if largo {
            (*f).pegar_largo().map_or(-1, |c| c as i32)
        } else {
            (*f).pegar()
        };
        if c < 0 {
            if i == 0 {
                return null_mut();
            }
            break;
        }
        if c == 10 {
            break;
        }
        if i < cabe {
            *d.add(i) = T::de(c as u16)
        }
        i += 1;
    }
    if i >= cabe {
        *d = T::de(0);
        invalido(ERANGE);
        return null_mut();
    }
    *d.add(i) = T::de(0);
    d
}

unsafe fn esperar(f: *mut Fluxo, b: *mut u8, m: i32, n: usize) -> i32 {
    exigir!(!f.is_null(), -1);
    exigir!([0, 4, 0x40].contains(&m), -1);
    exigir!(m == 4 || (2..=i32::MAX as usize).contains(&n), -1);
    let _p = Preso::novo(f);
    let f = &mut *f;
    f.despejar();
    f.devolver();
    f.marcas &= !SEM_ESPERA;
    if m == 4 {
        f.marcas |= SEM_ESPERA;
        f.base = &raw mut f.sozinho[0];
        f.cabe = 2;
    } else {
        let n = n & !1;
        let q = if b.is_null() {
            HeapAlloc(GetProcessHeap(), ZERADA, n)
        } else {
            b
        };
        if q.is_null() {
            return -1;
        }
        f.marcas |= if b.is_null() {
            ESPERA_NOSSA | PEDIDA
        } else {
            ESPERA_DELE
        };
        f.base = q;
        f.cabe = n as i32;
    }
    f.p = f.base;
    f.resta = 0;
    0
}

static NOME: Global<u32> = Global::new(0);
/// Nome que ainda não existe, na pasta dada.
unsafe fn nome_novo(pasta: &[u16], prefixo: &[u16]) -> Vec<u16> {
    let _p = TRAVA.prender();
    loop {
        let k = NOME.ler();
        NOME.por(k + 1);
        let mut v = pasta.to_vec();
        if v.last().is_some_and(|c| *c != 92 && *c != 47) {
            v.push(92)
        }
        v.extend(prefixo);
        v.extend(alloc::format!("{:x}.{k:x}", GetCurrentProcessId()).encode_utf16());
        v.push(0);
        if GetFileAttributesW(v.as_ptr()) == u32::MAX {
            return v;
        }
    }
}
unsafe fn pasta_temporaria() -> Vec<u16> {
    let mut b = [0u16; 270];
    let n = GetTempPathW(270, b.as_mut_ptr());
    b[..n as usize].to_vec()
}
const PREFIXO: [u16; 1] = [b's' as u16];
unsafe fn temporario() -> *mut Fluxo {
    let n = nome_novo(&pasta_temporaria(), &PREFIXO);
    abrir_novo(n.as_ptr(), c"w+bTD".as_ptr().cast::<u8>(), 0x40)
}
unsafe fn entregar_nome<T: Letra>(d: *mut T, v: &[T], cabe: usize) -> i32 {
    exigir!(!d.is_null() && cabe > 0, EINVAL);
    if v.len() > cabe {
        *d = T::de(0);
        invalido(ERANGE);
        return ERANGE;
    }
    core::ptr::copy_nonoverlapping(v.as_ptr(), d, v.len());
    0
}
static NOME_CURTO: Global<[u8; 520]> = Global::new([0; 520]);
static NOME_LARGO: Global<[u16; 270]> = Global::new([0; 270]);

unsafe fn com_erro(quem: *mut *mut Fluxo, f: *mut Fluxo) -> i32 {
    *quem = f;
    if f.is_null() {
        (*eu()).errno
    } else {
        0
    }
}
const NEGA_TUDO: i32 = 0x80;
const NADA_NEGA: i32 = 0x40;

api! {
    fn __acrt_iob_func(i: u32) -> *mut Fluxo { padrao(i as usize) }
    fn fopen(n: *const u8, m: *const u8) -> *mut Fluxo { _fsopen(n, m, NADA_NEGA) }
    fn _wfopen(n: *const u16, m: *const u16) -> *mut Fluxo { abrir_novo(n, m, NADA_NEGA) }
    fn _fsopen(n: *const u8, m: *const u8, d: i32) -> *mut Fluxo { exigir!(!n.is_null(), null_mut()); abrir_novo(caminho(n).as_ptr(), m, d) }
    fn _wfsopen(n: *const u16, m: *const u16, d: i32) -> *mut Fluxo { abrir_novo(n, m, d) }
    fn fopen_s(f: *mut *mut Fluxo, n: *const u8, m: *const u8) -> i32 { exigir!(!f.is_null(), EINVAL); com_erro(f, _fsopen(n, m, NEGA_TUDO)) }
    fn _wfopen_s(f: *mut *mut Fluxo, n: *const u16, m: *const u16) -> i32 { exigir!(!f.is_null(), EINVAL); com_erro(f, abrir_novo(n, m, NEGA_TUDO)) }
    fn freopen(n: *const u8, m: *const u8, f: *mut Fluxo) -> *mut Fluxo { exigir!(!n.is_null(), null_mut()); reabrir(caminho(n).as_ptr(), m, f, NADA_NEGA) }
    fn _wfreopen(n: *const u16, m: *const u16, f: *mut Fluxo) -> *mut Fluxo { reabrir(n, m, f, NADA_NEGA) }
    fn freopen_s(r: *mut *mut Fluxo, n: *const u8, m: *const u8, f: *mut Fluxo) -> i32 {
        exigir!(!r.is_null(), EINVAL); *r = null_mut(); exigir!(!n.is_null(), EINVAL); com_erro(r, reabrir(caminho(n).as_ptr(), m, f, NEGA_TUDO))
    }
    fn _wfreopen_s(r: *mut *mut Fluxo, n: *const u16, m: *const u16, f: *mut Fluxo) -> i32 { exigir!(!r.is_null(), EINVAL); com_erro(r, reabrir(n, m, f, NEGA_TUDO)) }
    fn _fdopen(fd: i32, m: *const u8) -> *mut Fluxo { do_descritor(fd, m) }
    fn _wfdopen(fd: i32, m: *const u16) -> *mut Fluxo { do_descritor(fd, m) }
    fn fclose(f: *mut Fluxo) -> i32 { preso!(f, -1); fechar_fluxo(f) }
    fn _fclose_nolock(f: *mut Fluxo) -> i32 { fclose(f) }
    fn _fcloseall() -> i32 {
        let mut n = 0;
        for i in 3..MAXIMO { let f = padrao(i); if !f.is_null() && (*f).marcas & EM_USO != 0 && fclose(f) == 0 { n += 1 } }
        n
    }
    fn fflush(f: *mut Fluxo) -> i32 { if f.is_null() { return sincronizar_todos(); } preso!(f, -1); f.sincronizar() }
    fn _fflush_nolock(f: *mut Fluxo) -> i32 { fflush(f) }
    fn _flushall() -> i32 { todos(|f| { f.sincronizar(); 1 }) }
    fn _fileno(f: *mut Fluxo) -> i32 { exigir!(!f.is_null(), -1); (*f).fd }
    fn feof(f: *mut Fluxo) -> i32 { exigir!(!f.is_null(), 0); ((*f).marcas & F_FIM != 0) as i32 }
    fn ferror(f: *mut Fluxo) -> i32 { exigir!(!f.is_null(), 0); ((*f).marcas & F_ERRO != 0) as i32 }
    fn clearerr(f: *mut Fluxo) { exigir!(!f.is_null(), ()); (*f).marcas &= !(F_FIM | F_ERRO); if let Some(d) = achado((*f).fd) { d.marcas &= !FIM } }
    fn clearerr_s(f: *mut Fluxo) -> i32 { exigir!(!f.is_null(), EINVAL); clearerr(f); 0 }
    fn _lock_file(f: *mut Fluxo) { EnterCriticalSection(&raw mut (*f).trava) }
    fn _unlock_file(f: *mut Fluxo) { LeaveCriticalSection(&raw mut (*f).trava) }

    fn fgetc(f: *mut Fluxo) -> i32 { preso!(f, -1); exigir!(f.codigo() == Codigo::Curto, -1); f.pegar() }
    fn getc(f: *mut Fluxo) -> i32 { fgetc(f) }
    fn _fgetc_nolock(f: *mut Fluxo) -> i32 { fgetc(f) }
    fn _getc_nolock(f: *mut Fluxo) -> i32 { fgetc(f) }
    fn getchar() -> i32 { fgetc(padrao(0)) }
    fn _fgetchar() -> i32 { fgetc(padrao(0)) }
    fn _getchar_nolock() -> i32 { fgetc(padrao(0)) }
    fn ungetc(c: i32, f: *mut Fluxo) -> i32 {
        preso!(f, -1); exigir!(f.codigo() == Codigo::Curto, -1);
        if c != -1 && f.devolve_byte(c as u8) { c as u8 as i32 } else { -1 }
    }
    fn _ungetc_nolock(c: i32, f: *mut Fluxo) -> i32 { ungetc(c, f) }
    fn fputc(c: i32, f: *mut Fluxo) -> i32 { preso!(f, -1); exigir!(f.codigo() == Codigo::Curto, -1); f.por(c as u8) }
    fn putc(c: i32, f: *mut Fluxo) -> i32 { fputc(c, f) }
    fn _fputc_nolock(c: i32, f: *mut Fluxo) -> i32 { fputc(c, f) }
    fn _putc_nolock(c: i32, f: *mut Fluxo) -> i32 { fputc(c, f) }
    fn putchar(c: i32) -> i32 { fputc(c, padrao(1)) }
    fn _fputchar(c: i32) -> i32 { fputc(c, padrao(1)) }
    fn _putchar_nolock(c: i32) -> i32 { fputc(c, padrao(1)) }
    fn fputs(s: *const u8, f: *mut Fluxo) -> i32 { exigir!(!s.is_null(), -1); preso!(f, -1); exigir!(f.codigo() == Codigo::Curto, -1); if f.sair(fatia(s)) { 0 } else { -1 } }
    fn puts(s: *const u8) -> i32 {
        exigir!(!s.is_null(), -1);
        let f = padrao(1);
        preso!(f, -1);
        exigir!(f.codigo() == Codigo::Curto, -1);
        let mut v = fatia(s).to_vec();
        v.push(10);
        if f.sair(&v) { 0 } else { -1 }
    }
    fn fgets(d: *mut u8, n: i32, f: *mut Fluxo) -> *mut u8 { linha(d, n, f) }
    fn gets(d: *mut u8) -> *mut u8 { da_entrada(d, usize::MAX, false) }
    fn gets_s(d: *mut u8, n: usize) -> *mut u8 { da_entrada(d, n, false) }
    fn _getw(f: *mut Fluxo) -> i32 { preso!(f, -1); let mut b = [0; 4]; if f.ler_bloco(b.as_mut_ptr(), 4) == 4 { i32::from_le_bytes(b) } else { -1 } }
    fn _putw(v: i32, f: *mut Fluxo) -> i32 { preso!(f, -1); if f.gravar_bloco(v.to_le_bytes().as_ptr(), 4) == 4 { v } else { -1 } }

    fn fgetwc(f: *mut Fluxo) -> u16 { preso!(f, 0xffff); f.pegar_largo().unwrap_or(0xffff) }
    fn getwc(f: *mut Fluxo) -> u16 { fgetwc(f) }
    fn _fgetwc_nolock(f: *mut Fluxo) -> u16 { fgetwc(f) }
    fn _getwc_nolock(f: *mut Fluxo) -> u16 { fgetwc(f) }
    fn getwchar() -> u16 { fgetwc(padrao(0)) }
    fn _fgetwchar() -> u16 { fgetwc(padrao(0)) }
    fn _getwchar_nolock() -> u16 { fgetwc(padrao(0)) }
    fn ungetwc(c: u16, f: *mut Fluxo) -> u16 {
        preso!(f, 0xffff);
        if c == 0xffff { return c; }
        let mut v = Vec::new();
        if !f.em_bytes(c, &mut v) { return 0xffff; }
        for b in v.iter().rev() { if !f.devolve_byte(*b) { return 0xffff; } }
        c
    }
    fn _ungetwc_nolock(c: u16, f: *mut Fluxo) -> u16 { ungetwc(c, f) }
    fn fputwc(c: u16, f: *mut Fluxo) -> u16 {
        preso!(f, 0xffff);
        let mut v = Vec::new();
        if !f.em_bytes(c, &mut v) { return 0xffff; }
        if f.sair_largo(&v) { c } else { 0xffff }
    }
    fn putwc(c: u16, f: *mut Fluxo) -> u16 { fputwc(c, f) }
    fn _fputwc_nolock(c: u16, f: *mut Fluxo) -> u16 { fputwc(c, f) }
    fn _putwc_nolock(c: u16, f: *mut Fluxo) -> u16 { fputwc(c, f) }
    fn putwchar(c: u16) -> u16 { fputwc(c, padrao(1)) }
    fn _fputwchar(c: u16) -> u16 { fputwc(c, padrao(1)) }
    fn _putwchar_nolock(c: u16) -> u16 { fputwc(c, padrao(1)) }
    fn fputws(s: *const u16, f: *mut Fluxo) -> i32 {
        exigir!(!s.is_null(), -1);
        preso!(f, -1);
        let mut v = Vec::new();
        let certo = fatia(s).iter().all(|c| f.em_bytes(*c, &mut v));
        if f.sair_largo(&v) && certo { 0 } else { -1 }
    }
    fn _putws(s: *const u16) -> i32 {
        exigir!(!s.is_null(), -1);
        let mut v = fatia(s).to_vec();
        v.extend([10, 0]);
        fputws(v.as_ptr(), padrao(1))
    }
    fn fgetws(d: *mut u16, n: i32, f: *mut Fluxo) -> *mut u16 { linha_larga(d, n, f) }
    fn _getws(d: *mut u16) -> *mut u16 { da_entrada(d, usize::MAX, true) }
    fn _getws_s(d: *mut u16, n: usize) -> *mut u16 { da_entrada(d, n, true) }

    fn fread(d: *mut u8, t: usize, n: usize, f: *mut Fluxo) -> usize { fread_s(d, usize::MAX, t, n, f) }
    fn _fread_nolock(d: *mut u8, t: usize, n: usize, f: *mut Fluxo) -> usize { fread(d, t, n, f) }
    fn fread_s(d: *mut u8, cabe: usize, t: usize, n: usize, f: *mut Fluxo) -> usize {
        if t == 0 || n == 0 { return 0; }
        exigir!(!d.is_null(), 0);
        let total = t.checked_mul(n);
        if f.is_null() || total.is_none_or(|t| t > cabe) {
            if cabe != usize::MAX { for i in 0..cabe { *d.add(i) = 0 } }
            invalido(if f.is_null() || total.is_none() { EINVAL } else { ERANGE });
            return 0;
        }
        let _p = Preso::novo(f);
        (*f).ler_bloco(d, total.unwrap_or(0)) / t
    }
    fn _fread_nolock_s(d: *mut u8, cabe: usize, t: usize, n: usize, f: *mut Fluxo) -> usize { fread_s(d, cabe, t, n, f) }
    fn fwrite(d: *const u8, t: usize, n: usize, f: *mut Fluxo) -> usize {
        if t == 0 || n == 0 { return 0; }
        exigir!(!f.is_null() && !d.is_null(), 0);
        exigir!(n <= usize::MAX / t, 0);
        let _p = Preso::novo(f);
        let f = &mut *f;
        if f.marcas & SEM_ESPERA != 0 || !f.grande() && f.tela() { return if f.sair(core::slice::from_raw_parts(d, t * n)) { n } else { 0 }; }
        f.gravar_bloco(d, t * n) / t
    }
    fn _fwrite_nolock(d: *const u8, t: usize, n: usize, f: *mut Fluxo) -> usize { fwrite(d, t, n, f) }

    fn _fseeki64(f: *mut Fluxo, v: i64, de: i32) -> i32 { exigir!((0..3).contains(&de), -1); preso!(f, -1); f.ir(v, de) }
    fn fseek(f: *mut Fluxo, v: i32, de: i32) -> i32 { _fseeki64(f, v as i64, de) }
    fn _fseek_nolock(f: *mut Fluxo, v: i32, de: i32) -> i32 { fseek(f, v, de) }
    fn _fseeki64_nolock(f: *mut Fluxo, v: i64, de: i32) -> i32 { _fseeki64(f, v, de) }
    fn _ftelli64(f: *mut Fluxo) -> i64 { preso!(f, -1); f.onde() }
    fn _ftelli64_nolock(f: *mut Fluxo) -> i64 { _ftelli64(f) }
    fn ftell(f: *mut Fluxo) -> i32 { let n = _ftelli64(f); i32::try_from(n).unwrap_or_else(|_| { anotar(EINVAL); -1 }) }
    fn _ftell_nolock(f: *mut Fluxo) -> i32 { ftell(f) }
    fn rewind(f: *mut Fluxo) {
        preso!(f, ());
        f.despejar();
        f.marcas &= !(F_ERRO | F_FIM);
        if let Some(d) = achado(f.fd) { d.marcas &= !FIM }
        if f.marcas & ATUALIZA != 0 { f.marcas &= !(LE | GRAVA) }
        mover(f.fd, 0, 0);
    }
    fn fgetpos(f: *mut Fluxo, p: *mut i64) -> i32 { exigir!(!p.is_null(), -1); *p = _ftelli64(f); if *p == -1 { -1 } else { 0 } }
    fn fsetpos(f: *mut Fluxo, p: *const i64) -> i32 { exigir!(!p.is_null(), -1); _fseeki64(f, *p, 0) }
    fn setvbuf(f: *mut Fluxo, b: *mut u8, m: i32, n: usize) -> i32 { esperar(f, b, m, n) }
    fn setbuf(f: *mut Fluxo, b: *mut u8) { esperar(f, b, if b.is_null() { 4 } else { 0 }, 512); }

    fn __stdio_common_vfprintf(op: u64, f: *mut Fluxo, m: *const u8, _i: usize, a: *const u64) -> i32 { imprimir(op, f, m, Args(a)) }
    fn __stdio_common_vfprintf_s(op: u64, f: *mut Fluxo, m: *const u8, _i: usize, a: *const u64) -> i32 { imprimir(op | OP_RIGOROSO, f, m, Args(a)) }
    fn __stdio_common_vfwprintf(op: u64, f: *mut Fluxo, m: *const u16, _i: usize, a: *const u64) -> i32 { imprimir(op, f, m, Args(a)) }
    fn __stdio_common_vfwprintf_s(op: u64, f: *mut Fluxo, m: *const u16, _i: usize, a: *const u64) -> i32 { imprimir(op | OP_RIGOROSO, f, m, Args(a)) }
    fn __stdio_common_vfscanf(op: u64, f: *mut Fluxo, m: *const u8, _i: usize, a: *const u64) -> i32 { varrer_fluxo(op, f, m, Args(a)) }
    fn __stdio_common_vfwscanf(op: u64, f: *mut Fluxo, m: *const u16, _i: usize, a: *const u64) -> i32 { varrer_fluxo(op, f, m, Args(a)) }

    fn tmpfile() -> *mut Fluxo { temporario() }
    fn tmpfile_s(f: *mut *mut Fluxo) -> i32 { exigir!(!f.is_null(), EINVAL); com_erro(f, temporario()) }
    fn tmpnam(d: *mut u8) -> *mut u8 {
        let d = if d.is_null() { NOME_CURTO.p().cast() } else { d };
        if entregar_nome(d, &encurtar(nome_novo(&pasta_temporaria(), &PREFIXO).as_ptr()), 260) == 0 { d } else { null_mut() }
    }
    fn tmpnam_s(d: *mut u8, n: usize) -> i32 { entregar_nome(d, &encurtar(nome_novo(&pasta_temporaria(), &PREFIXO).as_ptr()), n) }
    fn _wtmpnam(d: *mut u16) -> *mut u16 {
        let d = if d.is_null() { NOME_LARGO.p().cast() } else { d };
        if entregar_nome(d, &nome_novo(&pasta_temporaria(), &PREFIXO), 260) == 0 { d } else { null_mut() }
    }
    fn _wtmpnam_s(d: *mut u16, n: usize) -> i32 { entregar_nome(d, &nome_novo(&pasta_temporaria(), &PREFIXO), n) }
    fn _rmtmp() -> i32 { todos(|f| { let t = achado(f.fd).is_some_and(|_| !f.apagar.is_empty()); if t { fechar_fluxo(f); } t as i32 }) }
    fn _getmaxstdio() -> i32 { QUANTOS.ler() }
    fn _setmaxstdio(n: i32) -> i32 { exigir!((3..=8192).contains(&n), -1); QUANTOS.por(n); n }
    fn perror(s: *const u8) {
        let mut v = String::new();
        let f = padrao(2);
        let mut t = Vec::new();
        if !s.is_null() && *s != 0 { t.extend_from_slice(fatia(s)); v.push_str(": ") }
        t.extend(v.bytes());
        t.extend_from_slice(fatia(crate::sistema::strerror((*eu()).errno)));
        t.push(10);
        preso!(f, ());
        f.sair(&t);
    }
}
unsafe fn do_descritor<T: Letra>(fd: i32, m: *const T) -> *mut Fluxo {
    exigir!(!m.is_null(), null_mut());
    if aberto(fd).is_none() {
        return null_mut();
    }
    let Some((_, marcas)) = modo(m) else {
        invalido(EINVAL);
        return null_mut();
    };
    let f = vago();
    if f.is_null() {
        anotar(EMFILE);
        return f;
    }
    (*f).fd = fd;
    (*f).marcas = EM_USO | marcas;
    f
}
/// Escreve direto em uma das saídas padrão.
pub unsafe fn escrever(i: usize, t: &[u8]) {
    let f = padrao(i);
    let _p = Preso::novo(f);
    (*f).sair(t);
}
