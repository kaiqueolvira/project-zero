//! Pedidos sem espera e cancelamento, com um disco lento (spec K06).
//!
//! As respostas esperadas são as medidas por `basculante-diferencial 1 1 cancelar`.
#![no_std]
#![no_main]

use basculante_usuario::*;
use core::sync::atomic::{AtomicI64, AtomicU32, Ordering::SeqCst};

const GRANDE: &str = "\\grande.bin";
/// Conteúdo de cada bloco de 4 KiB do arquivo: o número dele, repetido.
const BLOCO: u64 = 4096;
const PEDIDO: usize = 1 << 20;
const DESLIGADO: i64 = TEMPO_ESGOTADO;

static ARQUIVO: AtomicI64 = AtomicI64::new(0);
static RESPOSTA: AtomicU32 = AtomicU32::new(u32::MAX);
static ONDE: AtomicI64 = AtomicI64::new(0);

fn conferir(b: &[u8], pos: u64) {
    for (i, p) in b.as_chunks::<8>().0.iter().enumerate() {
        let bloco = (pos + i as u64 * 8) / BLOCO;
        assert_eq!(u64::from_le_bytes(*p), bloco, "posição {}", pos + i as u64 * 8);
    }
}

fn abrir_grande(opcoes: u32) -> i64 {
    let h = abrir_arquivo(GRANDE, LEITURA, COMPARTILHA_TUDO, ABRIR_EXISTENTE, opcoes);
    assert!(h > 0, "abrir: {h}");
    h & 0xffff_ffff
}

extern "C" fn pedir_e_sair(o: u64) -> ! {
    // SAFETY: a memória e a estrutura vivem até o fim do programa.
    let r = unsafe { ler_sem_esperar(ARQUIVO.load(SeqCst), ONDE.load(SeqCst) as *mut u8, PEDIDO, o as *mut Sobreposto) };
    RESPOSTA.store(r, SeqCst);
    sair_da_thread(0)
}

extern "C" fn ler_esperando(pos: u64) -> ! {
    // SAFETY: só esta thread usa a memória agora.
    let b = unsafe { core::slice::from_raw_parts_mut(ONDE.load(SeqCst) as *mut u8, PEDIDO) };
    let r = ler_arquivo(ARQUIVO.load(SeqCst), b, pos);
    RESPOSTA.store(erro_de_arquivo(r), SeqCst);
    sair_da_thread(0)
}

extern "C" fn cancelar_os_meus(_: u64) -> ! {
    RESPOSTA.store(cancelar(ARQUIVO.load(SeqCst), core::ptr::null(), true), SeqCst);
    sair_da_thread(0)
}

/// Páginas livres, bytes do kernel em uso, pedidos em andamento e arquivos abertos. O cache muda de
/// tamanho sozinho, então os blocos dele não contam.
fn medir() -> [i64; 4] {
    // Um pedido que espera garante que a dona do volume terminou os anteriores.
    assert_eq!(no_caminho(3, GRANDE, 0), 0x20);
    let cache = sistema(11);
    [sistema(0) + cache, sistema(12) - cache * 4096, sistema(7), sistema(8)]
}

/// As listas do cache também crescem e encolhem um pouco, o que explica alguma diferença nos bytes.
/// Um objeto esquecido por pedido passaria muito dela: são 800.
fn nada_sobrou(antes: [i64; 4], quem: &str) {
    let agora = medir();
    let mudou: [i64; 4] = core::array::from_fn(|i| agora[i] - antes[i]);
    diga!("[cancelar] {quem}: páginas livres {:+}, bytes em uso {:+}", mudou[0], mudou[1]);
    assert!(mudou[0] >= -8 && mudou[1] <= 40960 && mudou[2..] == [0, 0], "{quem} deixou algo: {mudou:?}");
}

fn juntar(t: i64) {
    assert_eq!(esperar_um(t, SEM_LIMITE), 0);
    fechar(t);
}

#[no_mangle]
extern "C" fn inicio(filho: u64) -> ! {
    let area = alocar(4 * PEDIDO as u64);
    assert!(area > 0);
    // Usa toda a memória uma vez, para ela não mudar as contas depois.
    // SAFETY: área nossa, recém-alocada.
    unsafe { (area as *mut u8).write_bytes(1, 4 * PEDIDO) };
    let parte = |i: usize| (area as usize + i * PEDIDO) as *mut u8;
    // SAFETY: nenhum pedido usa a parte quando ela é olhada, e cada leitura é de memória comum.
    let ver = |i: usize| unsafe { core::slice::from_raw_parts(parte(i), PEDIDO) };
    let h = abrir_grande(SEM_ESPERAR);
    let ev = |ligado| criar_evento("", true, ligado);
    let mut o: [Sobreposto; 4] = core::array::from_fn(|i| Sobreposto { evento: ev(true), pos: (i * PEDIDO) as u64, ..Default::default() });
    let o = &raw mut o as *mut Sobreposto;
    // SAFETY: as quatro estruturas vivem até o fim do programa, e só o
    // kernel as muda enquanto há um pedido.
    let s = |i: usize| unsafe { &mut *o.add(i) };
    // SAFETY: a parte `i` e a estrutura `i` só têm um pedido por vez.
    let pedir = |h: i64, i: usize| unsafe { ler_sem_esperar(h, parte(i), PEDIDO, s(i)) };

    if filho != 0 {
        // Um processo que morre com pedidos no ar.
        assert_eq!((pedir(h, 0), pedir(h, 1)), (PENDENTE, PENDENTE));
        sair(7);
    }

    // Sem cancelar, os dados chegam certos, na ordem em que foram pedidos.
    assert_eq!(erro_de_arquivo(ler_arquivo(h, &mut [0; 8], 0)), 87, "sem a estrutura não há como");
    for i in 0..3 {
        assert_eq!(pedir(h, i), PENDENTE);
        assert_eq!(esperar_um(s(i).evento, 0), DESLIGADO);
        assert_eq!(s(i).ver(), (PENDENTE, 0));
    }
    let trabalho = agora();
    for i in 0..3 {
        assert_eq!(esperar_um(s(i).evento, SEM_LIMITE), 0);
        assert_eq!(s(i).ver(), (0, PEDIDO as u64));
        conferir(ver(i), s(i).pos);
    }
    let demora = agora() - trabalho;
    s(0).pos = 1 << 40;
    assert_eq!(pedir(h, 0), PENDENTE);
    assert_eq!(esperar_um(s(0).evento, SEM_LIMITE), 0);
    assert_eq!(s(0).ver(), (38, 0), "leitura depois do fim");

    // As regras de cancelamento medidas no Windows.
    let nova = |i: usize, n: u64| s(i).pos = n * PEDIDO as u64;
    (0..3).for_each(|i| nova(i, 4 + i as u64));
    (0..3).for_each(|i| assert_eq!(pedir(h, i), PENDENTE));
    assert_eq!(cancelar(h, s(3), false), 1168, "não havia este pedido");
    assert_eq!(cancelar(h, s(1), false), 0);
    assert_eq!(esperar_um(s(1).evento, 0), 0);
    assert_eq!(s(1).ver(), (CANCELADO, 0));
    assert_eq!(cancelar(h, s(1), false), 1168, "já terminou");
    assert_eq!(s(2).ver().0, PENDENTE, "os outros continuam");
    ARQUIVO.store(h, SeqCst);
    juntar(criar_thread(cancelar_os_meus, 0));
    assert_eq!((RESPOSTA.load(SeqCst), s(2).ver().0), (0, PENDENTE), "outra thread não cancela os meus");
    let copia = duplicar(h, None);
    fechar(copia);
    assert_eq!(s(2).ver().0, PENDENTE, "fechar uma cópia não cancela");
    assert_eq!(cancelar(h, core::ptr::null(), false), 0);
    assert_eq!((s(0).ver().0, s(2).ver().0), (CANCELADO, CANCELADO));

    // A thread que pediu acaba.
    nova(3, 8);
    ONDE.store(parte(3) as i64, SeqCst);
    juntar(criar_thread(pedir_e_sair, s(3) as *mut _ as u64));
    assert_eq!(RESPOSTA.load(SeqCst), PENDENTE);
    assert_eq!(esperar_um(s(3).evento, 5000), 0);
    assert_eq!(s(3).ver(), (CANCELADO, 0));

    // O último handle fecha.
    let h2 = abrir_grande(SEM_ESPERAR);
    nova(0, 9);
    assert_eq!(pedir(h2, 0), PENDENTE);
    assert_eq!(fechar(h2), 0);
    assert_eq!(esperar_um(s(0).evento, 0), 0);
    assert_eq!(s(0).ver(), (CANCELADO, 0));

    // Sem evento, quem sinaliza é o arquivo.
    let evento = core::mem::take(&mut s(0).evento);
    let h2 = abrir_grande(SEM_ESPERAR);
    assert_eq!(esperar_um(h2, 0), 0);
    s(0).pos = 0;
    assert_eq!(pedir(h2, 0), PENDENTE);
    assert_eq!(esperar_um(h2, SEM_LIMITE), 0);
    assert_eq!(s(0).ver(), (0, PEDIDO as u64));
    nova(0, 10);
    assert_eq!(pedir(h2, 0), PENDENTE);
    assert_eq!(esperar_um(h2, 0), DESLIGADO);
    fechar(h2);
    s(0).evento = evento;

    // Uma leitura comum, parada em outra thread.
    ARQUIVO.store(abrir_grande(0), SeqCst);
    RESPOSTA.store(u32::MAX, SeqCst);
    let t = criar_thread(ler_esperando, 11 * PEDIDO as u64);
    while cancelar_espera(t) != 0 {
        ceder();
    }
    juntar(t);
    assert_eq!(RESPOSTA.load(SeqCst), CANCELADO);
    fechar(ARQUIVO.load(SeqCst));

    // O arquivo é maior que o cache do kernel. Lido inteiro, o deixa cheio, e a conta da memória
    // passa a mostrar só o que os pedidos usam.
    for n in 0..16 {
        nova(0, n);
        assert_eq!(pedir(h, 0), PENDENTE);
        assert_eq!(esperar_um(s(0).evento, SEM_LIMITE), 0);
        assert_eq!(s(0).ver(), (0, PEDIDO as u64));
        conferir(ver(0), s(0).pos);
    }

    // Nada sobra: nem memória, nem pedidos, nem arquivos; e quem cancelou pode reusar a memória.
    const VOLTAS: u64 = 300;
    let mut cancelados = 0;
    let mut base = [0; 4];
    for v in 0..VOLTAS {
        // Depois de algumas voltas o cache e as listas do kernel já têm o tamanho final.
        if v == VOLTAS / 3 {
            base = medir();
        }
        let h2 = if v % 3 == 0 { abrir_grande(SEM_ESPERAR) } else { h };
        for i in 0..4 {
            nova(i, (v * 5 + i as u64 * 3) % 16);
            assert_eq!(pedir(h2, i), PENDENTE);
        }
        if v % 4 == 1 {
            dormir(v % 7);
        }
        match v % 3 {
            0 => assert_eq!(fechar(h2), 0),
            1 => (0..4).for_each(|i| _ = cancelar(h, s(i), false)),
            _ => _ = cancelar(h, core::ptr::null(), false),
        }
        for i in 0..4 {
            assert_eq!(esperar_um(s(i).evento, 0), 0, "cancelar termina o pedido na hora");
            match s(i).ver() {
                (0, n) => conferir(&ver(i)[..n as usize], s(i).pos),
                (c, n) => {
                    assert_eq!((c, n), (CANCELADO, 0));
                    cancelados += 1;
                }
            }
            // SAFETY: o pedido terminou, então a memória é só nossa.
            unsafe { parte(i).write_bytes(0xaa, PEDIDO) };
        }
        dormir(1);
        assert!((0..4).all(|i| ver(i).iter().all(|b| *b == 0xaa)), "o kernel escreveu depois de cancelar");
    }
    nada_sobrou(base, "cancelamentos");
    assert!(cancelados > VOLTAS * 2, "só {cancelados} cancelados");

    // Processos inteiros também não deixam nada. A primeira rodada só prepara as pilhas do kernel.
    let mut base = [0; 4];
    for rodada in 0..6 {
        for _ in 0..8 {
            let p = criar_processo("cancelar", 1);
            assert!(p > 0, "{p}");
            assert_eq!(esperar_um(p, SEM_LIMITE), 0);
            assert_eq!(codigo(p), 7);
            fechar(p);
        }
        // Quem morre ainda pode estar em um processador por um instante.
        dormir(100);
        if rodada == 0 {
            base = medir();
        } else {
            nada_sobrou(base, "processos encerrados");
        }
    }
    diga!("[espera] 3 MiB lidos em {demora} ms; {cancelados} de {} pedidos cancelados; nada sobrou", VOLTAS * 4);
    sair(0)
}
