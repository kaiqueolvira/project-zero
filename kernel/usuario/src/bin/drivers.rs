//! Prova dos drivers no formato do Windows (D09): carregar, usar, esperar e descarregar.
#![no_std]
#![no_main]

use basculante_usuario::*;
use core::sync::atomic::{AtomicU64, Ordering::SeqCst};

/// O driver compilado de `driver-exemplo`, posto aqui por `testes/testar.py`.
static ECO: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/eco.sys"));

const AO_CONTRARIO: u64 = 0x22_2000;
const ESPERAR: u64 = 0x22_2004;
const SOLTAR: u64 = 0x22_2008;

fn carregar(nome: &str, b: &[u8]) -> i64 {
    chamar(147, nome.as_ptr() as u64, nome.len() as u64, b.as_ptr() as u64, b.len() as u64)
}
fn descarregar_driver(nome: &str) -> i64 {
    chamar(148, nome.as_ptr() as u64, nome.len() as u64, 0, 0)
}
fn abrir_dispositivo(nome: &str) -> i64 {
    chamar(149, 0, nome.as_ptr() as u64, nome.len() as u64, 0)
}
/// Função: 1 controle, 2 leitura, 3 gravação. Bytes devolvidos, ou a situação do driver em `Err`.
fn usar(h: i64, funcao: u64, codigo: u64, entrada: &[u8], saida: &mut [u8]) -> Result<usize, i64> {
    usar_em(h, funcao, codigo, entrada, (saida.as_mut_ptr() as u64, saida.len() as u64))
}
fn usar_em(h: i64, funcao: u64, codigo: u64, entrada: &[u8], saida: (u64, u64)) -> Result<usize, i64> {
    let v = [entrada.as_ptr() as u64, entrada.len() as u64, saida.0, saida.1];
    let r = chamar(149, funcao, h as u64, codigo, v.as_ptr() as u64);
    if r < 0 { Err(r) } else if r >> 62 != 0 { Err(r & 0xffff_ffff) } else { Ok(r as usize) }
}

static HANDLE: AtomicU64 = AtomicU64::new(0);

extern "C" fn esperar_no_driver(_: u64) -> ! {
    let mut b = [0u8; 32];
    let r = usar(HANDLE.load(SeqCst) as i64, 1, ESPERAR, &[], &mut b);
    assert_eq!(r, Ok(7));
    assert_eq!(&b[..8], b"acordou\0");
    sair_da_thread(3)
}

#[no_mangle]
extern "C" fn inicio(argumento: u64) -> ! {
    if argumento == 1 {
        // Morre com um pedido no driver.
        let h = abrir_dispositivo("\\??\\Eco");
        assert!(h > 0);
        let _ = usar(h, 1, ESPERAR, &[], &mut [0; 8]);
        panic!("o pedido voltou");
    }
    assert_eq!(abrir_dispositivo("\\??\\Eco"), -8, "ainda não há driver");
    // Estragados, faltando pedaços ou que não são drivers.
    let copia = alocar(ECO.len() as u64) as *mut u8;
    // SAFETY: memória nova, do tamanho certo, só nossa.
    let copia = unsafe { core::slice::from_raw_parts_mut(copia, ECO.len()) };
    copia.copy_from_slice(ECO);
    for n in [0, 1, 64, 300, 1000] {
        assert!(carregar("ruim", &copia[..n]) < 0, "{n} bytes");
    }
    let falta = copia.windows(14).position(|p| p == b"IoCreateDevice").expect("nome importado");
    copia[falta + 13] = b'X';
    assert_eq!(carregar("ruim", copia), -8, "função que não temos");
    for _ in 0..3 {
        assert_eq!(carregar("eco", ECO), 0);
        assert_eq!(carregar("eco", ECO), -16, "já está carregado");
        // O segundo não consegue criar o mesmo dispositivo; o erro é do driver.
        assert_eq!(carregar("eco2", ECO) & 0xffff_ffff, 0xc000_0035);
        let h = abrir_dispositivo("\\DosDevices\\ECO");
        assert!(h > 0, "{h}");
        let mut b = [0u8; 64];
        assert_eq!(usar(h, 1, AO_CONTRARIO, b"basculante", &mut b), Ok(10));
        assert_eq!(&b[..10], b"etnalucsab");
        assert_eq!(usar(h, 1, AO_CONTRARIO, b"basculante", &mut b[..3]), Err(0xc000_0023));
        assert_eq!(usar(h, 1, 0x22_2ffc, &[], &mut b), Err(0xc000_0010));
        assert_eq!(usar(h, 3, 0, b"guarda isto", &mut []), Ok(11));
        assert_eq!(usar(h, 2, 0, &[], &mut b), Ok(11));
        assert_eq!(&b[..11], b"guarda isto");
        assert_eq!(usar(h, 3, 0, &[7; 300], &mut []), Err(0xc000_0023));
        assert_eq!(usar_em(h, 2, 0, &[], (0xffff_8000_0000_0000, 8)), Err(-6), "memória do kernel");
        // Um pedido que só termina quando outro chega.
        HANDLE.store(h as u64, SeqCst);
        let t = criar_thread(esperar_no_driver, 0);
        assert_eq!(esperar_um(t, 100), TEMPO_ESGOTADO);
        assert_eq!(usar(h, 1, SOLTAR, b"acordou", &mut []), Ok(0));
        assert_eq!(esperar_um(t, 10_000), 0);
        assert_eq!(codigo(t), 3);
        assert_eq!(usar(h, 1, SOLTAR, &[], &mut []), Err(0xc000_0010));
        fechar(t);
        assert_eq!(descarregar_driver("eco"), -16, "aberto");
        // Encerrado no meio de um pedido: o driver fica sabendo e o solta.
        let p = criar_processo("drivers", 1);
        dormir(300);
        assert_eq!(encerrar(p, 9), 0);
        assert_eq!(esperar_um(p, 10_000), 0);
        dormir(100);
        fechar(h);
        assert_eq!(descarregar_driver("eco"), 0);
        assert_eq!(descarregar_driver("eco"), -8);
        assert_eq!(abrir_dispositivo("\\??\\Eco"), -8);
    }
    diga!("[drivers] carregado, usado e descarregado três vezes");
    let antes = sistema(12);
    for _ in 0..20 {
        assert_eq!(carregar("eco", ECO), 0);
        assert_eq!(descarregar_driver("eco"), 0);
    }
    assert!(sistema(12) <= antes, "sobraram {} bytes", sistema(12) - antes);
    diga!("[drivers] nada sobra no kernel");
    sair(0)
}
