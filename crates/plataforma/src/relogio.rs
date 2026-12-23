//! Relógios, tempo de processador e fuso do hospedeiro.

use crate::espera::relogio;
use std::ffi::{c_int, c_long};
use std::time::Duration;

extern "C" {
    fn getrusage(de_quem: c_int, uso: *mut [c_long; 18]) -> c_int;
}

/// Como `ligado_ha`, sem contar o tempo suspenso.
pub fn acordado_ha() -> Duration {
    relogio(1)
}

/// Tempo de processador gasto por este processo.
pub fn ciclos_do_processo() -> Duration {
    relogio(2)
}

/// Tempo de processador gasto por esta thread.
pub fn ciclos_da_thread() -> Duration {
    relogio(3)
}

/// Tempo de processador no núcleo e no programa.
#[derive(Clone, Copy, Default)]
pub struct Gasto {
    pub nucleo: Duration,
    pub programa: Duration,
}

/// Quanto tempo depois de ligar o computador começou, e o gasto.
pub type Tempos = (Duration, Gasto);

/// Deste processo inteiro, ou só desta thread.
pub fn gasto(so_a_thread: bool) -> Gasto {
    let mut u = [0; 18];
    // SAFETY: `u` tem os 144 bytes que o sistema preenche.
    unsafe { getrusage(so_a_thread.into(), &mut u) };
    let ler = |i: usize| Duration::new(u[i] as u64, u[i + 1] as u32 * 1000);
    Gasto {
        nucleo: ler(2),
        programa: ler(0),
    }
}

/// O núcleo conta em centésimos de segundo nos arquivos de `/proc`.
fn centesimos(n: u64) -> Duration {
    Duration::from_millis(n * 10)
}

/// De um processo ou de uma thread deste. Serve também para quem terminou e ainda não foi recolhido.
pub fn de_outro(id: u32, e_thread: bool) -> Option<Tempos> {
    let pasta = if e_thread { "self/task/" } else { "" };
    let texto = std::fs::read_to_string(format!("/proc/{pasta}{id}/stat")).ok()?;
    // O nome, entre parênteses, pode ter espaços.
    let campos: Vec<&str> = texto.rsplit_once(')')?.1.split_whitespace().collect();
    let ler = |i: usize| campos.get(i)?.parse().ok().map(centesimos);
    let g = Gasto {
        programa: ler(11)?,
        nucleo: ler(12)?,
    };
    Some((ler(19)?, g))
}

/// De todos os processadores juntos: tempo parado, no núcleo e nos programas.
pub fn do_sistema() -> Option<[Duration; 3]> {
    let texto = std::fs::read_to_string("/proc/stat").ok()?;
    let linha = texto.lines().next()?.strip_prefix("cpu")?;
    let v: Vec<u64> = linha.split_whitespace().flat_map(str::parse).collect();
    let [programa, baixa, nucleo, parado, disco, ..] = v[..] else {
        return None;
    };
    Some([parado + disco, nucleo, programa + baixa].map(centesimos))
}

/// Nomes da IANA que podem ser o do fuso deste computador, do mais ao menos importante.
pub fn fuso() -> impl Iterator<Item = String> {
    let variavel = std::env::var("TZ").ok();
    let ligacao = || {
        let l = std::fs::read_link("/etc/localtime").ok()?;
        l.into_os_string().into_string().ok()
    };
    let arquivo = || std::fs::read_to_string("/etc/timezone").ok();
    let limpar = |n: String| {
        let n = n.trim().trim_start_matches(':');
        n.rsplit_once("zoneinfo/").map_or(n, |(_, n)| n).to_owned()
    };
    [variavel, ligacao(), arquivo()]
        .into_iter()
        .flatten()
        .map(limpar)
}
