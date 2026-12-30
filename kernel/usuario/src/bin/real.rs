//! Prova da classe de tempo real (spec K02).
#![no_std]
#![no_main]

use basculante_usuario::*;
use core::sync::atomic::{AtomicU64, Ordering::SeqCst};

const ALTA: u64 = 13;
const REAL: u64 = 24;
/// Bem mais do que os 2,5 s que uma thread comum espera até ganhar uma vez.
const DURACAO: u64 = 6000;

static GIROS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];
static PARAR: AtomicU64 = AtomicU64::new(0);

extern "C" fn girar(eu: u64) -> ! {
    while PARAR.load(SeqCst) == 0 {
        GIROS[eu as usize].fetch_add(1, SeqCst);
    }
    sair_da_thread(0)
}

/// Gira no processador 1 com duas threads na classe pedida e uma terceira ociosa, e diz quanto cada uma andou.
fn medir(classe: u64) -> [u64; 3] {
    PARAR.store(0, SeqCst);
    assert_eq!(mudar_propriedade(ESTE_PROCESSO, 0, classe), 0);
    assert_eq!(propriedade(ESTE_PROCESSO, 0), classe as i64);
    let t: [i64; 3] = core::array::from_fn(|i| criar_thread(girar, i as u64));
    for (i, t) in t.iter().enumerate() {
        assert_eq!(mudar_propriedade(*t, 3, 2), 15);
        if i == 2 {
            // No tempo real, o nível mais baixo ainda é 16; na alta, é 1.
            assert_eq!(mudar_nivel(*t, -15), 0);
            assert_eq!(propriedade(*t, 8), if classe == REAL { 16 } else { 1 });
        }
    }
    dormir(200);
    let antes: [u64; 3] = core::array::from_fn(|i| GIROS[i].load(SeqCst));
    dormir(DURACAO);
    let r = core::array::from_fn(|i| GIROS[i].load(SeqCst) - antes[i]);
    PARAR.store(1, SeqCst);
    assert_eq!(esperar(&t, true, 20_000), 0);
    let _ = t.map(fechar);
    assert_eq!(mudar_propriedade(ESTE_PROCESSO, 0, 8), 0);
    r
}

fn metade(a: u64, b: u64) {
    assert!(a.min(b) * 10 >= a.max(b) * 7, "{a} e {b}: divisão ruim");
}

fn sem_privilegio() -> ! {
    // A classe continua como estava, e as outras valem.
    assert_eq!(mudar_propriedade(ESTE_PROCESSO, 0, REAL), -18);
    assert_eq!(propriedade(ESTE_PROCESSO, 0), 8);
    assert_eq!(criar_processo_com("real", 2, REAL << 8), Err(-18));
    assert_eq!((mudar_propriedade(ESTE_PROCESSO, 0, ALTA), propriedade(ESTE_PROCESSO, 0)), (0, ALTA as i64));
    sair(33)
}

fn rodar(argumento: u64, opcoes: u64) -> i64 {
    let (p, t) = criar_processo_com("real", argumento, opcoes).expect("filho");
    assert_eq!(esperar_um(p, 30_000), 0);
    let c = codigo(p);
    (fechar(p), fechar(t));
    c
}

#[no_mangle]
extern "C" fn inicio(a: u64) -> ! {
    match a {
        1 => {
            // Perde o privilégio de aumentar prioridades e tenta.
            let f = abrir_ficha(ESTE_PROCESSO, 0xf_01ff);
            assert!(f > 0, "{f}");
            assert!(ajustar_ficha(f, 1, 1 << 14) >= 0);
            sem_privilegio()
        }
        // Devolve a classe com que nasceu.
        2 => sair(propriedade(ESTE_PROCESSO, 0) as u32),
        3 => {
            assert_eq!(mudar_propriedade(ESTE_PROCESSO, 0, REAL), 0);
            sair(rodar(2, 0) as u32)
        }
        _ => {}
    }
    assert_eq!(sistema(5), 4, "este teste espera quatro processadores");
    let [a, b, fome] = medir(ALTA);
    metade(a, b);
    assert!(fome > 0, "na classe alta, quem espera demais ganha uma vez");
    diga!("[real] classe alta: iguais dividem, e a ociosa andou {} por mil", fome * 1000 / (a + b));
    let [a, b, fome] = medir(REAL);
    metade(a, b);
    assert_eq!(fome, 0, "alguém interrompeu o tempo real");
    diga!("[real] tempo real: iguais dividem, e quem está abaixo não anda em {} s", DURACAO / 1000);
    assert_eq!((rodar(2, REAL << 8), rodar(3, 0), rodar(1, 0)), (REAL as i64, 8, 33));
    diga!("[real] o filho não herda a classe; sem privilégio, ela é recusada");
    diga!("[real] tudo certo");
    sair(0)
}
