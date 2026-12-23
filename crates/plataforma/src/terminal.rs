//! Terminal que controla o processo: tamanho, leitura, gravação, modo cru e Ctrl+C.

use crate::espera::{acordar, esperar};
use crate::faltas::{sigaction, Acao};
use crate::Falha;
use std::ffi::{c_int, c_short, c_ulong};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::Mutex;

#[repr(C)]
#[derive(Clone, Copy)]
struct Ajustes {
    entrada: u32,
    saida: u32,
    controle: u32,
    local: u32,
    linha: u8,
    teclas: [u8; 32],
    velocidades: [u32; 2],
}

#[repr(C)]
struct Vigiado {
    fd: c_int,
    pedido: c_short,
    visto: c_short,
}

extern "C" {
    fn tcgetattr(fd: c_int, a: *mut Ajustes) -> c_int;
    fn tcsetattr(fd: c_int, quando: c_int, a: *const Ajustes) -> c_int;
    fn tcgetpgrp(fd: c_int) -> c_int;
    fn getpgrp() -> c_int;
    fn ioctl(fd: c_int, pedido: c_ulong, ...) -> c_int;
    fn isatty(fd: c_int) -> c_int;
    fn poll(lista: *mut Vigiado, quantos: c_ulong, prazo: c_int) -> c_int;
    fn kill(processo: c_int, sinal: c_int) -> c_int;
}

/// Como o terminal estava antes do modo cru, e por onde devolvê-lo.
static ORIGINAL: Mutex<Option<(File, Ajustes)>> = Mutex::new(None);

pub struct Terminal(File);

impl Terminal {
    /// `None` se o processo não tem terminal.
    pub fn abrir() -> Option<Self> {
        let f = OpenOptions::new().read(true).write(true).open("/dev/tty");
        f.ok().map(Self)
    }

    /// Outra abertura do mesmo terminal, para passar a um filho.
    pub fn arquivo(&self) -> Result<crate::arquivos::Arquivo, Falha> {
        Ok(crate::arquivos::Arquivo(self.0.try_clone()?))
    }

    /// Colunas e linhas.
    pub fn tamanho(&self) -> (usize, usize) {
        const LER_TAMANHO: c_ulong = 0x5413;
        let mut t = [0u16; 4];
        // SAFETY: o pedido preenche quatro números de 16 bits.
        let r = unsafe { ioctl(self.0.as_raw_fd(), LER_TAMANHO, &mut t) };
        match t {
            [l, c, ..] if r == 0 && l > 0 && c > 0 => (c.into(), l.into()),
            _ => (80, 25),
        }
    }

    pub fn gravar(&self, dados: &[u8]) {
        // Terminal fechado do outro lado: não há a quem avisar.
        let _ = (&self.0).write_all(dados);
    }

    /// O que já foi digitado, esperando no máximo `prazo` milissegundos.
    pub fn ler(&self, prazo: i32) -> Vec<u8> {
        const HA_DADOS: c_short = 1;
        let mut v = Vigiado {
            fd: self.0.as_raw_fd(),
            pedido: HA_DADOS,
            visto: 0,
        };
        // SAFETY: a lista tem um item, local.
        if unsafe { poll(&mut v, 1, prazo) } <= 0 || v.visto & HA_DADOS == 0 {
            return Vec::new();
        }
        let mut b = vec![0; 4096];
        let n = (&self.0).read(&mut b).unwrap_or(0);
        b.truncate(n);
        b
    }

    /// Só quem está em primeiro plano pode ler do terminal sem ser suspenso.
    pub fn na_frente(&self) -> bool {
        // SAFETY: só consultam o sistema.
        unsafe { tcgetpgrp(self.0.as_raw_fd()) == getpgrp() }
    }

    /// Entrega cada tecla na hora e sem eco. Com `sinais`, Ctrl+C continua virando aviso.
    pub fn cru(&self, sinais: bool) {
        const SINAIS: u32 = 1;
        const LINHA_E_ECO: u32 = 2 | 0o10 | 0o100;
        const EXTRAS: u32 = 0o100000;
        const SEM_DESCARTAR: u32 = 0o200;
        /// Tradução de Enter, retirada do oitavo bit e pausa com Ctrl+S.
        const TRADUCOES: u32 = 0o40 | 0o100 | 0o200 | 0o400 | 0o2000 | 0o10000 | 1 | 2;
        const OUTROS_SINAIS: [usize; 2] = [1, 10];
        const MINIMO: usize = 6;
        const TEMPO: usize = 5;
        let mut o = ORIGINAL.lock().unwrap_or_else(|e| e.into_inner());
        if o.is_none() {
            // SAFETY: tudo zero é um valor válido, e a função preenche o resto.
            let mut a: Ajustes = unsafe { std::mem::zeroed() };
            // SAFETY: a estrutura tem o formato da biblioteca C.
            if unsafe { tcgetattr(self.0.as_raw_fd(), &mut a) } != 0 {
                return;
            }
            let Ok(f) = self.0.try_clone() else { return };
            *o = Some((f, a));
        }
        let Some((_, original)) = &*o else { return };
        let mut a = *original;
        a.entrada &= !TRADUCOES;
        a.local &= !(LINHA_E_ECO | EXTRAS | SINAIS);
        a.local |= SEM_DESCARTAR | if sinais { SINAIS } else { 0 };
        for i in OUTROS_SINAIS {
            a.teclas[i] = 0;
        }
        a.teclas[MINIMO] = 1;
        a.teclas[TEMPO] = 0;
        // SAFETY: como acima.
        unsafe { tcsetattr(self.0.as_raw_fd(), 0, &a) };
    }
}

/// Desfaz o modo cru, no fim do processo.
pub fn restaurar() {
    // Sem esperar: o processo pode estar acabando com a trava tomada.
    if let Ok(mut o) = ORIGINAL.try_lock() {
        if let Some((f, a)) = o.take() {
            // SAFETY: devolve o que o próprio sistema informou.
            unsafe { tcsetattr(f.as_raw_fd(), 0, &a) };
        }
    }
}

pub fn e_terminal(fd: i32) -> bool {
    // SAFETY: só consulta o sistema.
    unsafe { isatty(fd) == 1 }
}

const SIGINT: c_int = 2;
const SIGQUIT: c_int = 3;
static CHEGARAM: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
static TOTAL: AtomicU32 = AtomicU32::new(0);

extern "C" fn chegou(sinal: c_int) {
    CHEGARAM[usize::from(sinal == SIGQUIT)].fetch_add(1, SeqCst);
    TOTAL.fetch_add(1, SeqCst);
    acordar(&TOTAL, 1);
}

/// Passa a receber Ctrl+C (0) e Ctrl+Break (1) por `esperar_aviso`.
pub fn receber_avisos() {
    const PILHA_PROPRIA: c_int = 0x0800_0000;
    const RETOMAR: c_int = 0x1000_0000;
    let acao = Acao {
        tratador: chegou as *const () as usize,
        mascara: [0; 16],
        opcoes: PILHA_PROPRIA | RETOMAR,
        restaurador: 0,
    };
    for s in [SIGINT, SIGQUIT] {
        // SAFETY: a estrutura tem o formato da biblioteca C e o tratador só usa atômicos.
        unsafe { sigaction(s, &acao, std::ptr::null_mut()) };
    }
}

/// Dorme até chegar um aviso.
pub fn esperar_aviso() -> u32 {
    loop {
        let visto = TOTAL.load(SeqCst);
        for (i, c) in CHEGARAM.iter().enumerate() {
            if c.try_update(SeqCst, SeqCst, |n| n.checked_sub(1)).is_ok() {
                return i as u32;
            }
        }
        esperar(&TOTAL, visto, None);
    }
}

/// Manda o aviso a outro processo.
pub fn avisar(processo: u32, qual: u32) {
    let sinal = if qual == 0 { SIGINT } else { SIGQUIT };
    if let Ok(p @ 2..) = i32::try_from(processo) {
        // SAFETY: só manda um sinal.
        unsafe { kill(p, sinal) };
    }
}
