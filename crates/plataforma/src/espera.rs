//! Espera num endereço de memória e relógio do hospedeiro.

use std::ffi::{c_int, c_long, c_void};
use std::sync::atomic::AtomicU32;
use std::time::Duration;

#[repr(C)]
struct Tempo {
    segundos: c_long,
    nanos: c_long,
}

extern "C" {
    fn syscall(numero: c_long, ...) -> c_long;
    fn clock_gettime(qual: c_int, t: *mut Tempo) -> c_int;
}
const FUTEX: c_long = 202;
const ESPERAR: c_int = 128;
const ACORDAR: c_int = 129;
/// Tirando este bit, a espera vale entre processos.
const SO_AQUI: c_int = 128;

/// Dorme enquanto `onde` valer `valor`. Pode acordar à toa. Falso se o prazo acabou.
pub fn esperar(onde: &AtomicU32, valor: u32, prazo: Option<Duration>) -> bool {
    const PRAZO_ACABOU: i32 = 110;
    let tempo = prazo.map(|p| Tempo {
        segundos: p.as_secs() as c_long,
        nanos: p.subsec_nanos().into(),
    });
    let tempo: *const Tempo = tempo.as_ref().map_or(std::ptr::null(), |t| t);
    let endereco = onde.as_ptr().cast::<c_void>();
    // SAFETY: o endereço é de um valor vivo, e o prazo é nulo ou local.
    let r = unsafe { syscall(FUTEX, endereco, ESPERAR, valor, tempo) };
    r == 0 || std::io::Error::last_os_error().raw_os_error() != Some(PRAZO_ACABOU)
}

/// Acorda até `quantos` dos que esperam neste endereço. O endereço não é lido.
pub fn acordar(onde: *const AtomicU32, quantos: i32) {
    // SAFETY: o sistema só usa o endereço como nome da fila.
    unsafe { syscall(FUTEX, onde.cast::<c_void>(), ACORDAR, quantos) };
}

/// Dorme enquanto `onde`, em memória comum a outro processo, valer `valor`. Pode acordar à toa.
pub fn esperar_comum(onde: &AtomicU32, valor: u32) {
    let sem_prazo = std::ptr::null::<Tempo>();
    let endereco = onde.as_ptr().cast::<c_void>();
    // SAFETY: o endereço é de um valor vivo, e não há prazo.
    unsafe { syscall(FUTEX, endereco, ESPERAR & !SO_AQUI, valor, sem_prazo) };
}

/// Como `acordar`, para quem espera em `esperar_comum`.
pub fn acordar_comum(onde: &AtomicU32, quantos: i32) {
    let endereco = onde.as_ptr().cast::<c_void>();
    // SAFETY: o sistema só usa o endereço como nome da fila.
    unsafe { syscall(FUTEX, endereco, ACORDAR & !SO_AQUI, quantos) };
}

/// Um dos relógios do hospedeiro.
pub(crate) fn relogio(qual: c_int) -> Duration {
    let mut t = Tempo {
        segundos: 0,
        nanos: 0,
    };
    // SAFETY: a estrutura é local e gravável.
    unsafe { clock_gettime(qual, &mut t) };
    Duration::new(t.segundos as u64, t.nanos as u32)
}

/// Há quanto tempo o computador está ligado.
pub fn ligado_ha() -> Duration {
    relogio(7)
}
