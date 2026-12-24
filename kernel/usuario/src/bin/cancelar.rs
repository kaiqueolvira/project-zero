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

extern "C" fn travar_esperando(h: u64) -> ! {
    RESPOSTA.store(travar_parte(h as i64, EXCLUSIVA, 0, 10), SeqCst);
    sair_da_thread(0)
}

/// O outro processo da prova das partes, com uma cópia herdada do handle.
fn herdeiro(h: i64) -> ! {
    assert_eq!(erro_de_arquivo(ler_arquivo(h, &mut [0; 8], 0)), 33, "a trava é do outro processo");
    assert_eq!(destravar_parte(h, 0, 100), 158, "não é minha");
    assert_eq!(travar_parte(h, SEM_AGUARDAR | EXCLUSIVA, 1000, 100), 0);
    // Fica travada: quem solta é o fim do processo.
    sair(9)
}

/// Fecha o único handle deste processo e continua vivo: a trava dele sai, embora o pai use o arquivo.
fn herdeiro_que_larga(h: i64) -> ! {
    let [travou, feche, fim] = etapas();
    assert_eq!(travar_parte(h, SEM_AGUARDAR | EXCLUSIVA, 3000, 100), 0);
    mudar_evento(travou, true);
    assert_eq!(esperar_um(feche, 10_000), 0);
    fechar(h);
    assert_eq!(esperar_um(fim, 10_000), 0);
    sair(9)
}

fn etapas() -> [i64; 3] {
    // O bit 32 diz que o outro processo já o criou.
    ["Travou", "Feche", "Fim"].map(|n| {
        let h = criar_evento(n, true, false);
        assert!(h > 0, "evento {n}: {h}");
        h & 0xffff_ffff
    })
}

/// Partes travadas, com as respostas medidas por `basculante-diferencial 1 1 partes`.
fn partes() {
    let abrir = |opcoes| {
        let h = abrir_arquivo(GRANDE, LEITURA | ESCRITA, COMPARTILHA_TUDO, ABRIR_EXISTENTE, opcoes);
        assert!(h > 0, "abrir: {h}");
        h & 0xffff_ffff
    };
    let mut o: [Sobreposto; 5] = core::array::from_fn(|_| Sobreposto { evento: criar_evento("", true, true), ..Default::default() });
    let o = &raw mut o as *mut Sobreposto;
    // SAFETY: as estruturas vivem até o fim da função, e todo pedido termina antes.
    let s = |i: usize| unsafe { &mut *o.add(i) };
    let pedir = |h: i64, i: usize, modo: u64, pos: u64, n: u64| {
        s(i).pos = pos;
        // SAFETY: como acima, e cada estrutura só tem um pedido por vez.
        assert_eq!(unsafe { travar_sem_esperar(h, modo, n, s(i)) }, PENDENTE);
    };
    // Um pedido que termina logo: a resposta vem na estrutura.
    let fim = |i: usize| {
        assert_eq!(esperar_um(s(i).evento, 5000), 0, "a trava {i} não veio");
        s(i).ver().0
    };
    let ja = |h: i64, i: usize, modo: u64, pos: u64, n: u64| {
        pedir(h, i, modo | SEM_AGUARDAR, pos, n);
        fim(i)
    };
    // Um pedido atendido depois garante que a dona do volume viu os anteriores.
    let espera = |i: usize| {
        assert_eq!(no_caminho(3, GRANDE, 0), 0x20);
        assert_eq!((esperar_um(s(i).evento, 0), s(i).ver()), (DESLIGADO, (PENDENTE, 0)), "a trava {i} não esperou");
    };

    let (a, b, c) = (abrir(SEM_ESPERAR), abrir(SEM_ESPERAR), abrir(SEM_ESPERAR));
    assert_eq!(travar_parte(a, EXCLUSIVA, 0, 100), 87, "sem a estrutura não há como");
    assert_eq!(ja(a, 0, EXCLUSIVA, 0, 100), 0);
    pedir(b, 1, EXCLUSIVA, 50, 100);
    espera(1);
    assert_eq!(ja(c, 2, EXCLUSIVA, 50, 10), 33);
    assert_eq!(ja(c, 2, EXCLUSIVA, 120, 10), 0, "quem espera não trava nada ainda");
    assert_eq!(destravar_parte(c, 120, 10), 0);
    assert_eq!(cancelar(b, s(1), false), 0);
    assert_eq!((esperar_um(s(1).evento, 0), s(1).ver()), (0, (CANCELADO, 0)));
    pedir(b, 1, EXCLUSIVA, 0, 100);
    espera(1);
    assert_eq!(destravar_parte(a, 0, 100), 0);
    assert_eq!(fim(1), 0);
    assert_eq!(ja(a, 0, 0, 0, 1), 33, "quem esperava é o novo dono");

    // A fila é por ordem de chegada, e fechar o arquivo também solta.
    pedir(a, 0, EXCLUSIVA, 0, 100);
    pedir(c, 2, EXCLUSIVA, 0, 100);
    assert_eq!(destravar_parte(b, 0, 100), 0);
    assert_eq!(fim(0), 0);
    espera(2);
    fechar(a);
    assert_eq!(fim(2), 0);
    assert_eq!(destravar_parte(c, 0, 100), 0);

    // Quem já pode não espera por quem ainda não pode.
    let a = abrir(SEM_ESPERAR);
    assert_eq!((ja(a, 0, EXCLUSIVA, 0, 100), ja(a, 3, EXCLUSIVA, 200, 100)), (0, 0));
    pedir(b, 1, EXCLUSIVA, 0, 300);
    pedir(c, 2, EXCLUSIVA, 200, 100);
    assert_eq!(destravar_parte(a, 200, 100), 0);
    assert_eq!(fim(2), 0);
    espera(1);
    assert_eq!((destravar_parte(a, 0, 100), destravar_parte(c, 200, 100)), (0, 0));
    assert_eq!(fim(1), 0);
    assert_eq!(destravar_parte(b, 0, 300), 0);

    // Divididas e exclusivas.
    assert_eq!(ja(a, 0, 0, 0, 100), 0);
    pedir(b, 1, EXCLUSIVA, 0, 100);
    assert_eq!(ja(c, 2, 0, 0, 100), 0, "uma dividida nova passa por quem espera");
    assert_eq!(destravar_parte(a, 0, 100), 0);
    espera(1);
    assert_eq!(destravar_parte(c, 0, 100), 0);
    assert_eq!(fim(1), 0);
    pedir(b, 3, EXCLUSIVA, 0, 100);
    espera(3);
    fechar(b);
    assert_eq!(fim(3), 158, "fechar acaba com a própria espera");

    // Outra abertura, uma cópia do handle e outro processo.
    let e = abrir(0);
    let d = chamar5(49, [GRANDE.as_ptr() as u64, GRANDE.len() as u64, u64::from(LEITURA | ESCRITA) | 7 << 32, u64::from(ABRIR_EXISTENTE) << 32, 1]);
    assert!(d > 0, "abrir para herdar: {d}");
    let d = d & 0xffff_ffff;
    let copia = duplicar(d, None);
    assert_eq!(travar_parte(d, EXCLUSIVA, 0, 100), 0);
    let ler = |h: i64| erro_de_arquivo(ler_arquivo(h, &mut [0; 8], 0));
    assert_eq!((ler(copia), ler(e)), (0, 33));
    // Um pedido maior que um pedaço é conferido inteiro antes de começar.
    const DOIS_PEDACOS: usize = 128 << 10;
    let area = alocar(DOIS_PEDACOS as u64);
    assert!(area > 0);
    // SAFETY: área nossa, recém-alocada e zerada, que só este trecho usa.
    let grande = unsafe { core::slice::from_raw_parts_mut(area as *mut u8, DOIS_PEDACOS) };
    assert_eq!(travar_parte(d, EXCLUSIVA, 100_000, 10), 0);
    assert_eq!(erro_de_arquivo(ler_arquivo(e, grande, 200)), 33);
    assert!(grande.iter().all(|b| *b == 0), "leu um pedaço antes de falhar");
    // Se gravasse algo, a imagem do disco não bateria no fim.
    assert_eq!(erro_de_arquivo(gravar_arquivo(e, grande, 200)), 33);
    assert_eq!((destravar_parte(d, 100_000, 10), liberar(area as u64, 0, 0x8000)), (0, 0));
    let (p, t) = criar_processo_com("cancelar", 2 | (d as u64) << 8, 4).expect("herdeiro");
    fechar(t);
    assert_eq!(esperar_um(p, SEM_LIMITE), 0);
    assert_eq!(codigo(p), 9);
    fechar(p);
    // O fim do processo e a soltura são quase juntos; quem espera recebe.
    assert_eq!(travar_parte(e, EXCLUSIVA, 1000, 100), 0);
    assert_eq!(ler(e), 33, "a trava do pai fica");
    let [travou, feche, fim] = etapas();
    let (p, t) = criar_processo_com("cancelar", 3 | (d as u64) << 8, 4).expect("herdeiro");
    fechar(t);
    assert_eq!(esperar_um(travou, 10_000), 0);
    assert_eq!(travar_parte(e, SEM_AGUARDAR | EXCLUSIVA, 3000, 100), 33);
    mudar_evento(feche, true);
    // Só sai da espera quando a trava dele se for.
    assert_eq!(travar_parte(e, EXCLUSIVA, 3000, 100), 0);
    assert_eq!(esperar_um(p, 0), DESLIGADO, "o filho continua vivo");
    assert_eq!(destravar_parte(e, 3000, 100), 0);
    mudar_evento(fim, true);
    assert_eq!((esperar_um(p, 10_000), codigo(p)), (0, 9));
    [p, travou, feche, fim].iter().for_each(|h| _ = fechar(*h));
    fechar(copia);
    assert_eq!(ler(e), 33, "fechar uma cópia não solta");

    // Uma espera comum, solta por outra thread.
    RESPOSTA.store(u32::MAX, SeqCst);
    let t = criar_thread(travar_esperando, e as u64);
    while cancelar_espera(t) != 0 {
        ceder();
    }
    juntar(t);
    assert_eq!(RESPOSTA.load(SeqCst), CANCELADO);

    // Esperas canceladas em massa não deixam pedido, trava nem memória.
    let mut base = [0; 4];
    for v in 0..1500 {
        if v == 500 {
            base = medir();
        }
        pedir(a, v % 2, EXCLUSIVA, 0, 100);
        assert_eq!(cancelar(a, s(v % 2), false), 0);
    }
    nada_sobrou(base, "esperas por partes");
    [a, c, d, e].iter().for_each(|h| assert_eq!(fechar(*h), 0));
    let h = abrir(0);
    assert_eq!(travar_parte(h, SEM_AGUARDAR | EXCLUSIVA, 0, u64::MAX), 0, "nenhuma trava ficou");
    assert_eq!(fechar(h), 0);
    (0..5).for_each(|i| _ = fechar(s(i).evento));
    diga!("[cancelar] partes travadas como no Windows");
}

/// Confere os avisos recebidos, em ordem.
fn conferir_avisos(b: &[u8], esperados: &[(u32, &str)]) {
    let v = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().expect("quatro bytes")) as usize;
    let mut i = 0;
    for (k, (acao, nome)) in esperados.iter().enumerate() {
        assert_eq!(v(i + 4), *acao as usize, "{nome}");
        assert!(b[i + 12..][..v(i + 8)].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).eq(nome.encode_utf16()), "{nome}");
        assert_eq!(v(i) == 0, k + 1 == esperados.len(), "quantos avisos depois de {nome}");
        i += v(i);
    }
}

/// Avisos de mudança em pasta, com as respostas medidas por `basculante-diferencial ... avisos`.
fn avisos_de_pasta() {
    const TUDO: u32 = 0x17f;
    let pasta = |c: &str, acesso: u32| {
        let h = abrir_arquivo(c, acesso, COMPARTILHA_TUDO, ABRIR_EXISTENTE, SEM_ESPERAR | 0x0200_0000);
        assert!(h > 0, "abrir {c}: {h}");
        h & 0xffff_ffff
    };
    let criar = |c: &str| {
        let h = abrir_arquivo(c, LEITURA | ESCRITA, COMPARTILHA_TUDO, 1, 0);
        assert!(h > 0, "criar {c}: {h}");
        h
    };
    assert_eq!(no_caminho(2, "\\av", 0), 0);
    let mut o: [Sobreposto; 3] = core::array::from_fn(|_| Sobreposto { evento: criar_evento("", true, false), ..Default::default() });
    let o = &raw mut o as *mut Sobreposto;
    // SAFETY: as estruturas vivem até o fim da função, e todo pedido termina antes.
    let s = |i: usize| unsafe { &mut *o.add(i) };
    let area = alocar(3 * 4096);
    assert!(area > 0);
    // SAFETY: área nossa; cada parte só tem um pedido por vez, e só é lida depois dele.
    let ver = |i: usize| unsafe { core::slice::from_raw_parts((area as usize + i * 4096) as *const u8, 4096) };
    // SAFETY: como acima.
    let pedir = |h: i64, i: usize, n: usize, arvore: bool, filtro: u32| unsafe {
        avisos_sem_esperar(h, (area as usize + i * 4096) as *mut u8, n, arvore, filtro, s(i))
    };
    let fim = |i: usize| {
        assert_eq!(esperar_um(s(i).evento, 5000), 0, "o aviso {i} não veio");
        s(i).ver()
    };

    let raiz = pasta("\\", LEITURA);
    let dentro = pasta("\\av", LEITURA);
    let so_aqui = pasta("\\", LEITURA);
    assert_eq!(pedir(raiz, 0, 4096, true, TUDO), PENDENTE);
    assert_eq!(pedir(dentro, 1, 4096, false, 1), PENDENTE);
    assert_eq!(pedir(so_aqui, 2, 4096, false, TUDO), PENDENTE);
    let h = criar("\\av\\Um.txt");
    let (r, n) = fim(0);
    assert_eq!((r, n), (0, 12 + 18));
    conferir_avisos(ver(0), &[(1, "av\\Um.txt")]);
    assert_eq!(fim(1), (0, 24));
    conferir_avisos(ver(1), &[(1, "Um.txt")]);
    // Gravar só avisa ao fechar.
    assert_eq!(pedir(raiz, 0, 4096, true, TUDO), PENDENTE);
    assert_eq!(gravar_arquivo(h, b"conteudo", 0), 8);
    assert_eq!(s(0).ver(), (PENDENTE, 0));
    fechar(h);
    assert_eq!(fim(0).0, 0);
    conferir_avisos(ver(0), &[(3, "av\\Um.txt")]);
    // Troca de nome, e o que mudou enquanto ninguém pedia.
    assert_eq!(mover("\\av\\um.txt", "\\av\\dois", false), 0);
    assert_eq!(mover("\\av\\dois", "\\tres", false), 0);
    assert_eq!(pedir(raiz, 0, 4096, true, TUDO), PENDENTE);
    assert_eq!(fim(0).0, 0);
    conferir_avisos(ver(0), &[(4, "av\\Um.txt"), (5, "av\\dois"), (2, "av\\dois"), (1, "tres")]);
    assert_eq!(pedir(dentro, 1, 4096, false, 1), PENDENTE);
    assert_eq!(fim(1).0, 0);
    conferir_avisos(ver(1), &[(4, "Um.txt"), (5, "dois"), (2, "dois")]);
    assert_eq!(fim(2).0, 0);
    conferir_avisos(ver(2), &[(1, "tres")]);

    // Não coube: zero bytes, e o seguinte volta ao normal.
    let pouco = pasta("\\av", LEITURA);
    assert_eq!(pedir(pouco, 2, 20, false, 1), PENDENTE);
    fechar(criar("\\av\\comprido"));
    assert_eq!(fim(2), (0, 0));
    assert_eq!(pedir(pouco, 2, 20, false, 1), PENDENTE);
    fechar(criar("\\av\\abc"));
    assert_eq!(fim(2), (0, 18));
    conferir_avisos(ver(2), &[(1, "abc")]);
    // Cancelar, e fechar com o pedido no ar.
    assert_eq!(pedir(pouco, 2, 20, false, 1), PENDENTE);
    assert_eq!(cancelar(pouco, s(2), false), 0);
    assert_eq!(s(2).ver(), (CANCELADO, 0));
    assert_eq!(pedir(pouco, 2, 20, false, 1), PENDENTE);
    fechar(pouco);
    assert_eq!(fim(2), (0, 0));

    // Pedidos impossíveis.
    let outra = pasta("\\", LEITURA);
    assert_eq!((pedir(outra, 2, 4096, false, 0), pedir(outra, 2, 4096, false, 0x1000)), (87, 87));
    let sem = pasta("\\", 0x80);
    assert_eq!(pedir(sem, 2, 4096, false, 1), 5);
    let arquivo = abrir_grande(SEM_ESPERAR);
    assert_eq!(pedir(arquivo, 2, 4096, false, 1), PENDENTE);
    assert_eq!(fim(2).0, 87);
    [outra, sem, arquivo, so_aqui].iter().for_each(|h| assert_eq!(fechar(*h), 0));

    // A pasta acompanhada é removida.
    for c in ["\\av\\comprido", "\\av\\abc", "\\tres"] {
        assert_eq!(no_caminho(0, c, 0), 0);
    }
    assert_eq!(pedir(dentro, 1, 4096, false, 1), PENDENTE);
    assert_eq!(fim(1).0, 0);
    conferir_avisos(ver(1), &[(1, "comprido"), (1, "abc"), (2, "comprido"), (2, "abc")]);
    assert_eq!(pedir(dentro, 1, 4096, false, 1), PENDENTE);
    assert_eq!(no_caminho(1, "\\av", 0), 0);
    assert_eq!(fim(1).0, 5);
    fechar(dentro);

    // Pedidos cancelados em massa não deixam nada.
    let mut base = [0; 4];
    for v in 0..1500 {
        if v == 500 {
            base = medir();
        }
        let h = pasta("\\", LEITURA);
        assert_eq!(pedir(h, 2, 4096, true, TUDO), PENDENTE);
        if v % 2 == 0 {
            assert_eq!(cancelar(h, s(2), false), 0);
        }
        assert_eq!(fechar(h), 0);
        assert_eq!(esperar_um(s(2).evento, 0), 0);
    }
    nada_sobrou(base, "avisos");
    fechar(raiz);
    (0..3).for_each(|i| _ = fechar(s(i).evento));
    assert_eq!(liberar(area as u64, 0, 0x8000), 0);
    diga!("[cancelar] avisos de mudança como no Windows");
}

fn juntar(t: i64) {
    assert_eq!(esperar_um(t, SEM_LIMITE), 0);
    fechar(t);
}

#[no_mangle]
extern "C" fn inicio(filho: u64) -> ! {
    if filho & 0xff == 2 {
        herdeiro((filho >> 8) as i64);
    }
    if filho & 0xff == 3 {
        herdeiro_que_larga((filho >> 8) as i64);
    }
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

    partes();
    avisos_de_pasta();

    // O arquivo é maior que o cache do kernel. Lido inteiro, o deixa cheio, e a conta da memória
    // passa a mostrar só o que os pedidos usam.
    for n in 0..16 {
        nova(0, n);
        assert_eq!(pedir(h, 0), PENDENTE);
        assert_eq!(esperar_um(s(0).evento, SEM_LIMITE), 0);
        assert_eq!(s(0).ver(), (0, PEDIDO as u64));
        conferir(ver(0), s(0).pos);
    }

    // O cache devolve a memória quando um programa a usa, e volta a crescer depois.
    let cheio = sistema(11);
    const FOLGA: i64 = 1024 + 512;
    let n = ((sistema(0) - FOLGA).min(sistema(1)) * 4096) as u64;
    let area = alocar(n);
    assert!(area > 0, "alocar {n}: {area}");
    // SAFETY: área nossa, recém-alocada, com `n` bytes; só este trecho a usa.
    (0..n).step_by(4096).for_each(|i| unsafe { (area as *mut u8).add(i as usize).write_volatile(1) });
    // O limite é refeito depois de cada pedido, e a conta sai junto com a do pedido seguinte.
    (0..2).for_each(|_| assert_eq!(no_caminho(3, GRANDE, 0), 0x20));
    let apertado = sistema(11);
    assert!(apertado * 4 < cheio, "o cache não encolheu: {cheio} e {apertado} blocos");
    let reler = |de: core::ops::Range<u64>| {
        for n in de {
            nova(0, n);
            assert_eq!(pedir(h, 0), PENDENTE);
            assert_eq!(esperar_um(s(0).evento, SEM_LIMITE), 0);
            assert_eq!(s(0).ver(), (0, PEDIDO as u64));
            conferir(ver(0), s(0).pos);
        }
    };
    reler(0..1);
    assert!(sistema(11) * 4 < cheio, "cresceu sem ter memória");
    let antes = sistema(0);
    assert_eq!(liberar(area as u64, 0, 0x8000), 0);
    assert!(sistema(0) - antes >= n as i64 / 4096, "as páginas não voltaram: {antes} e {}", sistema(0));
    let area = alocar(4096);
    // SAFETY: área nossa, recém-alocada.
    assert_eq!(unsafe { (area as *const u8).read_volatile() }, 0, "a memória nova veio com o que havia antes");
    assert_eq!(liberar(area as u64, 0, 0x8000), 0);
    reler(1..5);
    let voltou = sistema(11);
    assert!(voltou > apertado * 4, "o cache não voltou a crescer: {apertado} e {voltou} blocos");
    diga!("[cancelar] cache com {cheio} blocos, {apertado} sem memória livre e {voltou} depois");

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
