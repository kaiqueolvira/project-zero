//! Mensagens e memória entre processos: um servidor, clientes ao mesmo tempo, um cliente fraco e um
//! que se comporta mal.
#![no_std]
#![no_main]

use basculante_usuario::*;

const NEGADO: i64 = -13;
const FECHOU: i64 = -11;
const OCUPADO: i64 = -16;
const NAO_SUPORTADO: i64 = -15;
const CLIENTES: u64 = 4;
const TROCAS: u64 = 500;
const GRANDE: usize = 2 << 20;
/// Papéis: 1 a `CLIENTES` são clientes comuns.
const FRACO: u64 = 50;
const RUIM: u64 = 60;
const LENTO: u64 = 71;
const ELO: u64 = 100;
/// Primeiro byte de um pedido a quem recebe devagar.
const PEDE_SOMA: u8 = 1;
const FIM: u8 = 2;

/// Descritor com o tamanho na frente: todos podem `0x1f0003`, e até a integridade baixa grava.
fn para_todos() -> [u8; 80] {
    let mut b = [0; 80];
    b[0] = 76;
    b[4..24].copy_from_slice(&[1, 0, 0x14, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 48, 0, 0, 0, 20, 0, 0, 0]);
    b[24..52].copy_from_slice(&[2, 0, 28, 0, 1, 0, 0, 0, 0, 0, 20, 0, 3, 0, 0x1f, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
    // Rótulo S-1-16-4096, que só proíbe gravar a quem está abaixo dele.
    b[52..80].copy_from_slice(&[2, 0, 28, 0, 1, 0, 0, 0, 0x11, 0, 20, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 16, 0, 0x10, 0, 0]);
    b
}

fn sorte(v: &mut u64) -> u64 {
    *v ^= *v << 13;
    *v ^= *v >> 7;
    *v ^= *v << 17;
    *v >> 16
}

fn soma(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325, |s, b| (s ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3))
}

fn criar(papel: u64) -> i64 {
    let p = criar_processo("conversa", papel);
    assert!(p > 0, "processo {papel}: {p}");
    p
}

/// Espera o processo e exige que ele tenha terminado bem.
fn terminar(p: i64) {
    assert_eq!(esperar_um(p, 60_000), 0, "um processo não terminou");
    assert_eq!(codigo(p), 0);
    fechar(p);
}

fn cliente(eu: u64) {
    let c = ligar("servidor", IDENTIFICAR);
    assert!(c > 0, "ligar: {c}");
    let mut v = (eu * 0x9e37_79b9_7f4a_7c15) | 1;
    let (mut b, mut r) = ([0u8; 4096], [0u8; 64]);
    for i in 0..TROCAS {
        let n = 8 + sorte(&mut v) as usize % 4000;
        b[..8].copy_from_slice(&i.to_le_bytes());
        b[8..n].iter_mut().for_each(|x| *x = sorte(&mut v) as u8);
        assert_eq!(enviar(c, &b[..n], &[]), 0);
        assert_eq!(receber(c, &mut r, &mut []), Ok((16, 0)));
        assert_eq!(r[..8], i.to_le_bytes(), "resposta fora de ordem");
        assert_eq!(r[8..16], soma(&b[..n]).to_le_bytes(), "conteúdo trocado");
    }
    // Um bloco grande vai por memória compartilhada; o servidor só recebe o direito de ler.
    let s = criar_secao("", GRANDE as u64, 4);
    let m = mapear(s, 2, 0, 0, 0);
    assert!(m > 0, "mapear: {m}");
    // SAFETY: a visão tem `GRANDE` bytes e o servidor só mexe nela depois da mensagem.
    let memoria = unsafe { core::slice::from_raw_parts_mut(m as *mut u8, GRANDE) };
    memoria.chunks_mut(8).for_each(|x| x.copy_from_slice(&sorte(&mut v).to_le_bytes()));
    let certa = soma(memoria);
    assert_eq!(enviar(c, b"memoria", &[(s as u32, 4)]), 0);
    // O handle daqui já pode fechar: a mensagem segura a seção.
    assert_eq!(fechar(s), 0);
    assert_eq!(receber(c, &mut r, &mut []), Ok((8, 0)));
    assert_eq!(r[..8], certa.to_le_bytes());
    assert_eq!(desmapear(m as u64), 0);
    // Sai sem fechar o canal: o kernel fecha.
}

/// Sem privilégios e com integridade baixa, mas a porta aceita todos.
fn fraco() {
    let c = ligar("servidor", REPRESENTAR);
    assert!(c > 0, "ligar: {c}");
    assert_eq!(ligar("reservada", ANONIMO), NEGADO);
    assert_eq!(agir_como_outro(c), NEGADO, "agir como o servidor");
    let mut r = [0; 8];
    assert_eq!(enviar(c, b"quem sou", &[]), 0);
    assert_eq!(receber(c, &mut r, &mut []), Ok((1, 0)));
    assert_eq!(r[0], 1, "o servidor não agiu como o cliente");
}

fn ruim() {
    let c = ligar("servidor", ANONIMO);
    assert!(c > 0);
    let b = [0u8; 16 << 10];
    let mut h = [0; 8];
    // Endereços do kernel e fora do lugar.
    for e in [0, 0xffff_8000_0000_0000, u64::MAX - 8, 0x7fff_ffff_f000] {
        assert!(chamar5(73, [c as u64, e, 100, 0, 0]) < 0);
        assert!(chamar5(73, [c as u64, b.as_ptr() as u64, 1, e, 2]) < 0);
    }
    for n in [u64::MAX, 1 << 40, (16 << 10) + 1] {
        assert!(chamar5(73, [c as u64, b.as_ptr() as u64, n, 0, 0]) < 0);
        assert!(chamar5(73, [c as u64, b.as_ptr() as u64, 1, b.as_ptr() as u64, n | 1 << 20]) < 0);
    }
    assert_eq!(enviar(c, b"x", &[(c as u32, u32::MAX)]), NAO_SUPORTADO);
    let e = criar_evento("", false, false) as u32;
    let so_esperar = duplicar(e.into(), Some(0x10_0000)) as u32;
    assert_eq!(enviar(c, b"x", &[(so_esperar, 0x1f_0003)]), NEGADO);
    assert_eq!(criar_porta("servidor", 4, core::ptr::null()), OCUPADO, "tomar o nome do servidor");
    // Uma resposta para um lugar ruim não some.
    assert_eq!(enviar(c, b"quem sou", &[]), 0);
    assert_eq!(esperar_um(c, 5000), 0);
    assert!(chamar5(74, [c as u64, 0xffff_8000_0000_0000, 64, 0, 0]) < 0);
    assert_eq!(tentar_receber(c, &mut [], &mut []), Err(-4), "não cabe");
    assert_eq!(proxima_mensagem(c), 1);
    assert_eq!(receber(c, &mut [0; 8], &mut h), Ok((1, 0)));
    // Pede para não ser atendido, inunda até o limite e some com mensagens e handles no caminho.
    assert_eq!(enviar(c, b"ignore", &[]), 0);
    let mut n = 0;
    let r = loop {
        let r = enviar(c, &b, &[(e, u32::MAX), (e, u32::MAX)]);
        if r != 0 {
            break r;
        }
        n += 1;
    };
    assert!(r == OCUPADO && n > 10, "{r} depois de {n}");
}

fn servidor() -> u64 {
    let g = para_todos();
    let porta = criar_porta("servidor", 16, g.as_ptr());
    assert!(porta > 0, "porta: {porta}");
    assert!(criar_porta("reservada", 1, core::ptr::null()) > 0);
    assert!(criar_evento("do servidor", true, false) > 0);
    let mut processos = [0; CLIENTES as usize + 2];
    for (i, p) in processos[..CLIENTES as usize].iter_mut().enumerate() {
        *p = criar(i as u64 + 1);
    }
    let minha = abrir_ficha(ESTE_PROCESSO, 0xf_01ff);
    let fraca = enfraquecer(minha, &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(ajustar_ficha(fraca, 2, 0x1000), 0);
    let r = chamar5(14, ["conversa".as_ptr() as u64, 8, FRACO, 0, fraca as u64]);
    assert!(r > 0, "cliente fraco: {r}");
    fechar(r >> 32);
    processos[CLIENTES as usize] = r & 0xffff_ffff;
    processos[CLIENTES as usize + 1] = criar(RUIM);
    let faltam = processos.len();

    // A porta e os canais em uma espera só.
    let mut lista = [0i64; 20];
    lista[0] = porta;
    let (mut n, mut fim, mut mensagens) = (1, 0, 0);
    let mut ignorado = 0;
    let (mut b, mut h) = ([0u8; 16 << 10], [0u32; 8]);
    while fim < faltam {
        let i = esperar(&lista[..n], false, 30_000);
        assert!((0..n as i64).contains(&i), "espera: {i}");
        if i == 0 {
            lista[n] = atender(porta);
            assert!(lista[n] > 0);
            n += 1;
            continue;
        }
        let c = lista[i as usize];
        let (t, q) = match tentar_receber(c, &mut b, &mut h) {
            Ok(r) => r,
            Err(FECHOU) => {
                assert_eq!(fechar(c), 0);
                n -= 1;
                lista[i as usize] = lista[n];
                fim += 1;
                continue;
            }
            Err(e) => panic!("receber: {e}"),
        };
        mensagens += 1;
        match &b[..t] {
            b"memoria" => {
                assert_eq!(q, 1);
                let s = h[0].into();
                assert!(mapear(s, 2, 0, 0, 0) < 0, "gravar na memória do cliente");
                let m = mapear(s, 4, 0, 0, 0);
                assert!(m > 0, "mapear: {m}");
                // SAFETY: a visão tem `GRANDE` bytes e o cliente espera a resposta sem mexer nela.
                let r = soma(unsafe { core::slice::from_raw_parts(m as *const u8, GRANDE) });
                assert_eq!((desmapear(m as u64), fechar(s)), (0, 0));
                assert_eq!(enviar(c, &r.to_le_bytes(), &[]), 0);
            }
            b"quem sou" => {
                // Como o cliente, o servidor só pode o que o cliente pode.
                let r = agir_como_outro(c);
                let como_ele = abrir("do servidor", 0, 2);
                assert_eq!(agir_como(0), 0);
                assert!(abrir("do servidor", 0, 2) > 0);
                assert_eq!(enviar(c, &[u8::from(r == 0 && como_ele == NEGADO)], &[]), 0);
            }
            b"ignore" => {
                // Guarda o canal fora da espera até o dono dele acabar.
                ignorado = c;
                n -= 1;
                lista[i as usize] = lista[n];
                assert_eq!(esperar_um(processos[CLIENTES as usize + 1], 30_000), 0);
                assert!(proxima_mensagem(c) > 0, "o que já saiu continua lá");
                assert_eq!(fechar(c), 0);
                fim += 1;
            }
            dados => {
                let mut r = [0; 16];
                r[..8].copy_from_slice(&dados[..8]);
                r[8..].copy_from_slice(&soma(dados).to_le_bytes());
                assert_eq!(enviar(c, &r, &[]), 0);
            }
        }
    }
    assert!(ignorado != 0);
    processos.into_iter().for_each(terminar);
    mensagens
}

/// Devolve tudo o que recebe.
fn eco(c: i64) {
    let mut b = [0; 64];
    while let Ok((n, _)) = receber(c, &mut b, &mut []) {
        assert_eq!(enviar(c, &b[..n], &[]), 0);
    }
}

/// Recebe devagar e devolve a soma de tudo; com `FIM` no começo, acaba sem ler o resto.
fn lento(c: i64) {
    let (mut b, mut total) = ([0; 4096], 0u64);
    while let Ok((n, _)) = receber(c, &mut b, &mut []) {
        match b[0] {
            PEDE_SOMA => assert_eq!(enviar(c, &total.to_le_bytes(), &[]), 0),
            FIM => {
                dormir(1500);
                return;
            }
            _ => total = total.wrapping_mul(31).wrapping_add(soma(&b[..n])),
        }
        if total % 8 == 0 {
            dormir(1);
        }
    }
}

/// Quem manda mais do que cabe espera por espaço, sem perder nada (spec K10).
fn conta_cheia(porta: i64) {
    let p = criar(LENTO);
    assert_eq!(esperar_um(porta, 20_000), 0);
    let c = atender(porta);
    let (mut b, mut total) = ([0u8; 4096], 0u64);
    for i in 0..2000u32 {
        b[4..8].copy_from_slice(&i.to_le_bytes());
        total = total.wrapping_mul(31).wrapping_add(soma(&b));
        assert_eq!(enviar_esperando(c, &b, &[], u32::MAX), 0, "mensagem {i}");
    }
    assert_eq!(enviar_esperando(c, &[PEDE_SOMA], &[], u32::MAX), 0);
    let mut r = [0; 8];
    assert_eq!(receber(c, &mut r, &mut []), Ok((8, 0)));
    assert_eq!(u64::from_le_bytes(r), total, "as 2000 chegaram inteiras e em ordem");
    // O outro para de ler: um prazo curto vence, e quem espera sem prazo acorda quando ele acaba.
    assert_eq!(enviar(c, &[FIM], &[]), 0);
    while enviar(c, &b, &[]) == 0 {}
    let antes = agora();
    assert_eq!(enviar_esperando(c, &b, &[], 50), OCUPADO);
    assert!(agora() - antes >= 50, "o prazo venceu cedo demais");
    assert_eq!(enviar_esperando(c, &b, &[], u32::MAX), FECHOU);
    fechar(c);
    terminar(p);
    diga!("[conversa] 8 MiB enviados esperando por espaço, e nenhuma espera presa");
}

/// Cada elo cria o próximo dentro de um job que só ele segura.
fn elo(n: u64) -> ! {
    if n < ELO + 40 {
        let j = chamar(39, 0, 0, 0, 0);
        assert_eq!(chamar(42, j as u64, 1 << 33, 0, 0), 0);
        let (p, t) = criar_processo_com("conversa", n + 1, SUSPENSO).expect("elo");
        assert_eq!(chamar(40, j as u64, p as u64, 0, 0), 0);
        assert_eq!(retomar(t), 1);
    } else {
        mudar_evento(abrir("corrente pronta", 0, 2), true);
    }
    loop {
        dormir(60_000);
    }
}

#[no_mangle]
extern "C" fn inicio(papel: u64) -> ! {
    match papel {
        0 => {}
        LENTO => { lento(ligar("eco", ANONIMO)); sair(0) }
        1..=CLIENTES => { cliente(papel); sair(0) }
        FRACO => { fraco(); sair(0) }
        RUIM => { ruim(); sair(0) }
        ELO.. => elo(papel),
        _ => { eco(ligar("eco", ANONIMO)); sair(0) }
    }
    // Este e as threads do próprio kernel.
    let sempre = sistema(13);
    let mensagens = servidor();
    diga!("[conversa] {mensagens} mensagens de {} processos, com 2 MiB por cliente em memória compartilhada", CLIENTES + 2);

    let porta = criar_porta("eco", 1, core::ptr::null());
    let p = criar(70);
    assert_eq!(esperar_um(porta, 20_000), 0);
    let c = atender(porta);
    let antes = agora();
    for i in 0..5000u64 {
        assert_eq!(enviar(c, &i.to_le_bytes(), &[]), 0);
        let mut b = [0; 8];
        assert_eq!(receber(c, &mut b, &mut []), Ok((8, 0)));
        assert_eq!(b, i.to_le_bytes());
    }
    let ms = agora() - antes;
    fechar(c);
    terminar(p);
    diga!("[conversa] 5000 idas e voltas em {ms} ms");
    conta_cheia(porta);

    let pronta = criar_evento("corrente pronta", true, false);
    let p = criar(ELO);
    assert_eq!(esperar_um(pronta, 60_000), 0, "a corrente não ficou pronta");
    encerrar(p, 0);
    let fim = agora() + 20_000;
    while sistema(13) > sempre {
        assert!(agora() < fim, "sobraram {} processos", sistema(13) - sempre);
        dormir(10);
    }
    diga!("[conversa] corrente de 41 processos encerrada de uma vez");
    sair(0)
}
