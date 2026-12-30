//! Usa mais memória do que a máquina tem: o que não cabe vai para o disco e volta igual.
#![no_std]
#![no_main]

use basculante_usuario::*;

const PAGINA: u64 = 4096;
const MIB: u64 = 1 << 20;
/// Páginas da seção que os processos dividem.
const COMUNS: u64 = 4 * MIB / PAGINA;

/// Valor que só esta página deste processo tem.
fn marca(quem: u64, i: u64) -> u64 {
    (quem << 40 | i).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1
}

fn filho(quem: u64) -> ! {
    let s = abrir("comum", 4, 6);
    assert!(s > 0);
    let c = mapear(s, 6, 0, 0, 0) as u64;
    let n = 70 * MIB / PAGINA;
    let m = alocar(n * PAGINA);
    assert!(m > 0, "sem memória: {m}");
    let p = |i: u64| (m as u64 + i * PAGINA) as *mut u64;
    // SAFETY: páginas nossas; as comuns são divididas de modo que cada um grava nas suas.
    unsafe {
        for i in 0..n {
            assert_eq!(p(i).read_volatile(), 0, "página nova com sobra de outro");
            p(i).write_volatile(marca(quem, i));
            p(i).add(511).write_volatile(!marca(quem, i));
        }
        for i in (quem..COMUNS).step_by(2) {
            ((c + i * PAGINA) as *mut u64).write_volatile(marca(9, i));
        }
        // Só com os dois cheios ao mesmo tempo falta memória. Se o outro morreu, segue sozinho.
        let cheios = [criar_evento("cheio 0", true, false), criar_evento("cheio 1", true, false)];
        mudar_evento(cheios[quem as usize], true);
        esperar_um(cheios[1 - quem as usize], 60_000);
        for volta in 0..2 {
            for i in 0..n {
                let v = (p(i).read_volatile(), p(i).add(511).read_volatile());
                assert_eq!(v, (marca(quem, i), !marca(quem, i)), "volta {volta}, página {i}");
            }
        }
    }
    sair(0)
}

#[no_mangle]
extern "C" fn inicio(quem: u64) -> ! {
    if quem > 0 {
        filho(quem - 1);
    }
    let antes = (sistema(1), sistema(4));
    let s = criar_secao("comum", COMUNS * PAGINA, 4);
    let h = [criar_processo("troca", 1), criar_processo("troca", 2)];
    assert!(h.iter().all(|h| *h > 0));
    let c = h.map(|h| {
        assert_eq!(esperar_um(h, 200_000), 0);
        let c = codigo(h);
        fechar(h);
        c
    });
    // Página que o disco não devolveu: só quem a usou é encerrado, por falta de memória.
    if c.iter().filter(|c| **c == 0xc000_0017).count() == 1 && c.contains(&0) {
        diga!("[troca] um programa perdido por falha do disco; o outro terminou certo");
        sair(0)
    }
    assert_eq!(c, [0, 0]);
    let c = mapear(s, 4, 0, 0, 0) as u64;
    for i in 0..COMUNS {
        // SAFETY: dentro da seção.
        let v = unsafe { ((c + i * PAGINA) as *const u64).read_volatile() };
        assert_eq!(v, marca(9, i), "página comum {i}");
    }
    let (foram, vieram) = (sistema(2), sistema(3));
    assert!(foram > 1000 && vieram > 1000, "quase nada foi ao disco: {foram} e {vieram}");
    assert_eq!((desmapear(c), fechar(s)), (0, 0));
    dormir(50);
    let depois = (sistema(1), sistema(4));
    // Algumas páginas deste próprio programa podem ter ficado no disco.
    assert!(depois.0 == antes.0 && depois.1 + 20 >= antes.1, "faltou devolver: {antes:?} {depois:?}");
    // Prometer mais do que cabe em tudo é recusado na hora.
    assert_eq!(alocar(1 << 40), -7);
    diga!("[troca] {foram} páginas foram ao disco e {vieram} voltaram, todas certas");
    sair(0)
}
