//! Prova da D02: vários pedidos ao disco ao mesmo tempo, com o arquivo que `testar.py` prepara.
#![no_std]
#![no_main]

use basculante_usuario::*;

const BLOCO: usize = 4096;
const BLOCOS: usize = 1024;
/// O bloco que o teste faz falhar, quando pede isso ao QEMU.
const RUIM: usize = 517;

static mut MEMORIA: [u64; 8192] = [0; 8192];

fn encher(b: &mut [u64], n: usize) {
    b.fill(n as u64);
}

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    // SAFETY: só a thread inicial existe e só aqui se pega esta memória.
    let m = unsafe { &mut *core::ptr::addr_of_mut!(MEMORIA) };
    let h = abrir_arquivo("\\grande.bin", LEITURA | ESCRITA, COMPARTILHA_TUDO, ABRIR_EXISTENTE, 0);
    assert!(h > 0, "{h}");
    let h = h & 0xffff_ffff;
    let mut erros = 0;
    // Os blocos pares vêm um a um; ao pedir tudo, faltam só os ímpares, que não são seguidos.
    for parte in (0..BLOCOS).step_by(16) {
        for i in (parte..parte + 16).step_by(2) {
            let n = ler_arquivo(h, bytes(&mut m[..512]), (i * BLOCO) as u64);
            assert_eq!((n, m[0], m[511]), (BLOCO as i64, i as u64, i as u64));
        }
        m.fill(u64::MAX);
        let n = ler_arquivo(h, bytes(m), (parte * BLOCO) as u64);
        if n < 0 {
            assert!((parte..parte + 16).contains(&RUIM), "falhou em {parte}: {n}");
            erros += 1;
            // Os vizinhos continuam certos.
            for i in (parte..parte + 16).filter(|i| *i != RUIM) {
                let n = ler_arquivo(h, bytes(&mut m[..512]), (i * BLOCO) as u64);
                assert_eq!((n, m[0], m[511]), (BLOCO as i64, i as u64, i as u64));
            }
            continue;
        }
        assert_eq!(n, (16 * BLOCO) as i64);
        for (i, b) in m.chunks(512).enumerate() {
            assert!(b.iter().all(|x| *x == (parte + i) as u64), "bloco {} trocado", parte + i);
        }
    }
    if erros == 0 {
        // Muda um bloco sim, outro não, e manda tudo ao disco.
        for i in (0..BLOCOS).step_by(2) {
            encher(&mut m[..512], i + 5000);
            assert_eq!(gravar_arquivo(h, bytes(&mut m[..512]), (i * BLOCO) as u64), BLOCO as i64);
        }
    }
    assert_eq!((descarregar(), fechar(h)), (0, 0));
    diga!("[varios] {BLOCOS} blocos certos, {} pedidos juntos, {erros} com erro", sistema(17));
    sair(0)
}

fn bytes(b: &mut [u64]) -> &mut [u8] {
    // SAFETY: a mesma memória, vista como bytes; qualquer valor serve nos dois tipos.
    unsafe { core::slice::from_raw_parts_mut(b.as_mut_ptr().cast(), b.len() * 8) }
}
