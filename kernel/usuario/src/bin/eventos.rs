//! Leitura dos acontecimentos do kernel (spec K12).
#![no_std]
#![no_main]

use basculante_usuario::*;

const NASCEU: u16 = 1;
const ACABOU: u16 = 2;
const FALHOU: u16 = 5;
const NOTA: u16 = 8;
const TROCA: u16 = 9;
const CHAMADA: u16 = 10;

fn todos(mut de: u64, mut f: impl FnMut(&Evento)) -> u64 {
    let mut b = [Evento::default(); 64];
    loop {
        let (primeiro, n) = ler_rastro(de, &mut b);
        assert!(n >= 0, "ler: {n}");
        assert!(primeiro >= de);
        if n == 0 {
            return primeiro;
        }
        b[..n as usize].iter().for_each(&mut f);
        de = primeiro + n as u64;
    }
}

#[no_mangle]
extern "C" fn inicio(papel: u64) -> ! {
    match papel {
        0 => {}
        1 => {
            assert_eq!(anotar(7, 8), 0);
            // SAFETY: não é seguro, de propósito: o programa precisa falhar.
            unsafe { (0x1000 as *const u8).read_volatile() };
            unreachable!()
        }
        _ => {
            // Sem o privilégio, nem ler nem escolher; anotar pode.
            assert_eq!(ler_rastro(0, &mut [Evento::default(); 2]).1, -18);
            assert_eq!(escolher_rastro(2), -18);
            assert_eq!(anotar(9, 9), 0);
            sair(0)
        }
    }
    let inicio = todos(0, |_| ());
    let h = criar_processo("eventos", 1);
    assert_eq!(esperar_um(h, 10_000), 0);
    fechar(h);
    let (mut vistos, mut dele, mut hora) = ([0u32; 11], 0, 0);
    let fim = todos(inicio, |e| {
        vistos[usize::from(e.tipo)] += 1;
        assert!(e.hora >= hora, "fora de ordem");
        hora = e.hora;
        match e.tipo {
            NASCEU => dele = e.processo,
            NOTA => assert_eq!((e.processo, e.a, e.b), (dele, 7, 8)),
            FALHOU => assert_eq!((e.processo, e.a), (dele, 0xc000_0005)),
            ACABOU => assert_eq!((e.processo, e.a), (dele, 0xc000_0005)),
            _ => {}
        }
    });
    assert_eq!((vistos[1], vistos[2], vistos[5], vistos[8]), (1, 1, 1, 1), "{vistos:?}");
    assert_eq!((vistos[3], vistos[4], vistos[9], vistos[10]), (1, 1, 0, 0), "{vistos:?}");

    // Com tudo ligado, aparecem as chamadas e as trocas; o anel esquece os mais antigos.
    assert_eq!(escolher_rastro(1 << 11), -3);
    assert_eq!(escolher_rastro(1 << CHAMADA | 1 << TROCA), 0x1fe);
    (0..2000).for_each(|_| dormir(0));
    dormir(20);
    assert_eq!(escolher_rastro(0x1fe), 1 << CHAMADA | 1 << TROCA);
    let mut vistos = [0u32; 11];
    let ultimo = todos(fim, |e| vistos[usize::from(e.tipo)] += 1);
    assert!(ultimo > fim + 2000 && vistos.iter().sum::<u32>() <= 1024, "{fim} {ultimo} {vistos:?}");
    assert!(vistos[10] > 500 && vistos[9] > 0, "{vistos:?}");

    // Endereços ruins e contas que passam do limite.
    for b in [0, 1, 0xffff_8000_0000_0000, u64::MAX - 7] {
        for n in [1, 2, 1 << 40, u64::MAX] {
            assert!(chamar(91, 0, b, n, 0) < 0, "{b:#x} {n}");
        }
    }
    let ficha = abrir_ficha(ESTE_PROCESSO, 0xf_01ff);
    let fraca = enfraquecer(ficha, &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert!(fraca > 0, "ficha: {fraca}");
    let p = chamar5(14, ["eventos".as_ptr() as u64, 7, 2, 0, fraca as u64]);
    assert!(p > 0, "programa fraco: {p}");
    let p = p & 0xffff_ffff;
    assert_eq!((esperar_um(p, 10_000), codigo(p)), (0, 0));
    diga!("[eventos] {} acontecimentos, na ordem e com os donos certos", ultimo);
    sair(0)
}
