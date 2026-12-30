//! Registro dentro do kernel (spec K08): chamadas, segurança, avisos, transações e pedidos ruins.
#![no_std]
#![no_main]

use basculante_usuario::*;

const NAO_EXISTE: u32 = 2;
const NEGADO: u32 = 5;
const HA_MAIS: u32 = 234;
const EM_CONFLITO: u32 = 6800;
const SOMADORES: u64 = 4;
const SOMAS: u32 = 200;
const FRACO: u64 = 50;
const GRANDE: usize = (1 << 20) - 4;

static mut BUFFER: [u8; GRANDE + 64] = [0; GRANDE + 64];

fn neg(e: u32) -> i64 {
    -1000 - i64::from(e)
}

fn n32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

/// Número guardado em um valor.
fn numero(h: i64, nome: &str) -> u32 {
    let mut b = [0; 32];
    assert_eq!(ler_valor(h, nome, &mut b), 0, "valor {nome}");
    assert_eq!((n32(&b, 0), n32(&b, 4)), (4, 4));
    n32(&b, 16)
}

fn nome_do_filho(h: i64, i: u32, b: &mut [u8; 64]) -> Result<&str, u32> {
    let mut c = [0; 80];
    match filho_da_chave(h, i, &mut c) {
        0 => {}
        e => return Err(e),
    }
    let n = n32(&c, 8) as usize;
    (0..n).for_each(|i| b[i] = c[16 + i * 2]);
    Ok(core::str::from_utf8(&b[..n]).expect("nome simples"))
}

fn basico() {
    let r = criar_chave(0, "Teste");
    assert!(r > 0, "criar: {r}");
    let h = chave_com(r, 0, "Um\\Dois\\Três", TODA_CHAVE, CRIAR, core::ptr::null());
    assert_eq!(h >> 32, 0, "não existia");
    let de_novo = chave_com(r, 0, "um\\DOIS\\três\\", TODA_CHAVE, CRIAR, core::ptr::null());
    assert_eq!(de_novo >> 32, 1, "já existia");
    fechar(de_novo & 0xffff_ffff);
    let tres = h & 0xffff_ffff;
    // Nomes de valor, tipos e tamanhos.
    assert_eq!(por_valor(tres, "Número", 4, &7u32.to_le_bytes()), 0);
    assert_eq!(por_valor(tres, "", 1, &[65, 0, 0, 0]), 0);
    assert_eq!(numero(tres, "NÚMERO"), 7);
    let mut b = [0xaa; 24];
    assert_eq!(ler_valor(tres, "número", &mut b[..19]), HA_MAIS);
    assert_eq!((n32(&b, 0), n32(&b, 4), b[16]), (4, 4, 0xaa), "só o começo");
    assert_eq!(ler_valor(tres, "outro", &mut b), NAO_EXISTE);
    let mut b = [0; 64];
    assert_eq!(valor_numero(tres, 0, &mut b), 0);
    assert_eq!((n32(&b, 0), n32(&b, 4), n32(&b, 8)), (4, 4, 6));
    assert_eq!((n32(&b, 28), valor_numero(tres, 2, &mut b)), (7, 259));
    // O maior valor possível, e um byte a mais.
    // SAFETY: só esta thread usa o vetor.
    let g = unsafe { (&raw mut BUFFER).as_mut() }.expect("fixo");
    g.iter_mut().enumerate().for_each(|(i, b)| *b = ((i * 7) >> 3) as u8);
    assert_eq!(por_valor(tres, "Grande", 3, &g[..GRANDE]), 0);
    assert_eq!(por_valor(tres, "Grande", 3, &g[..GRANDE + 1]), 1450);
    g.fill(0);
    assert_eq!(ler_valor(tres, "grande", &mut g[..GRANDE + 16]), 0);
    assert!(g[16..GRANDE + 16].iter().enumerate().all(|(i, b)| *b == ((i * 7) >> 3) as u8), "o valor grande mudou");
    let mut c = [0; 8];
    assert_eq!(resumo_da_chave(tres, &mut c), 0);
    assert_eq!(c[..6], [0, 3, 0, 6, GRANDE as u32, 0]);
    let hora = u64::from(c[6]) | u64::from(c[7]) << 32;
    // Depois de 2020: o relógio do computador entrou na conta.
    assert!(hora > 132_223_104_000_000_000, "hora {hora}");
    assert_eq!(tirar_valor(tres, "GRANDE"), 0);
    // Ordem: alfabética, e as que somem ao desligar no fim.
    for (n, o) in [("b", CRIAR), ("A", CRIAR | VOLATIL), ("c", CRIAR), ("a2", CRIAR)] {
        fechar(chave_com(tres, 0, n, TODA_CHAVE, o, core::ptr::null()) & 0xffff_ffff);
    }
    let mut b = [0; 64];
    for (i, n) in ["a2", "b", "c", "A"].iter().enumerate() {
        assert_eq!(nome_do_filho(tres, i as u32, &mut b), Ok(*n));
    }
    assert_eq!(nome_do_filho(tres, 4, &mut b), Err(259));
    let v = abrir_chave(tres, "a", TODA_CHAVE);
    assert_eq!(chave_com(v, 0, "fica", TODA_CHAVE, CRIAR, core::ptr::null()), neg(1021), "fixa dentro de volátil");
    // Uma chave excluída responde 1018 a quem a tem aberta.
    assert_eq!(renomear_chave(tres, "b", "B2"), 0);
    assert_eq!(renomear_chave(tres, "b2", "C"), NEGADO);
    assert_eq!(excluir_chave(r, "Um\\Dois", 0), NEGADO, "tem filhos");
    assert_eq!(excluir_chave(r, "Um", 1), 0);
    assert_eq!(numero_ou(v, "x"), 1018);
    assert_eq!(abrir_chave(r, "Um", LER_CHAVE), neg(NAO_EXISTE));
    assert_eq!(abrir_chave(r, "\\Um", LER_CHAVE), neg(161));
    [v, tres, r].iter().for_each(|h| assert_eq!(fechar(*h), 0));
    diga!("[registro] chaves, valores de até 1 MiB, ordem e erros certos");
}

/// Classe das chaves e atalhos entre elas.
fn classes() {
    let r = criar_chave(0, "Teste");
    let a = chave_com_classe(r, "Com\\Classe", CRIAR, "Alfa");
    let mut k = [0u16; 8];
    assert_eq!((classe_da_chave(a, &mut k), k[..5] == [65, 108, 102, 97, 0]), (4, true));
    k = [0; 8];
    assert_eq!((classe_da_chave(a, &mut k[..3]), k), (4, [0; 8]), "não coube");
    let mut b = [0; 64];
    let com = abrir_chave(r, "Com", TODA_CHAVE);
    assert_eq!(filho_da_chave(com, 0, &mut b), 0);
    // "Classe" e, depois do nome, "Alfa".
    assert_eq!((n32(&b, 8), n32(&b, 12), b[16], b[28], b[34]), (6, 4, b'C', b'A', b'a'));
    let l = chave_com_classe(r, "Atalho", CRIAR | CRIAR_ATALHO, "");
    assert!(l > 0, "atalho: {l}");
    assert_eq!(chave_com_classe(r, "Com", CRIAR | CRIAR_ATALHO, ""), neg(183));
    assert_eq!(por_valor(l, "x", 4, &[0; 4]), NEGADO);
    assert_eq!(abrir_chave(r, "Atalho", LER_CHAVE), neg(NAO_EXISTE));
    let mut destino = [0u8; 40];
    "\\Registry\\Teste\\Com".bytes().enumerate().for_each(|(i, c)| destino[i * 2] = c);
    assert_eq!(por_valor(l, "SymbolicLinkValue", 6, &destino[..38]), 0);
    let c = abrir_chave(r, "Atalho\\classe", TODA_CHAVE);
    assert_eq!(classe_da_chave(c, &mut k), 4);
    let ele = chave_com(r, 0, "Atalho", TODA_CHAVE, NO_ATALHO, core::ptr::null()) & 0xffff_ffff;
    assert_eq!((valor_numero(ele, 0, &mut b), n32(&b, 0)), (234, 6));
    assert_eq!(excluir_chave(ele, "", 0), 0);
    assert_eq!(excluir_chave(r, "Com", 1), 0);
    [c, ele, l, com, a, r].iter().for_each(|h| assert_eq!(fechar(*h), 0));
    diga!("[registro] classe das chaves e atalhos certos");
}

fn numero_ou(h: i64, nome: &str) -> u32 {
    ler_valor(h, nome, &mut [0; 32])
}

extern "C" fn pede_e_sai(h: u64) -> ! {
    let (chave, evento) = ((h & 0xffff_ffff) as i64, (h >> 32) as i64);
    assert_eq!(avisar_da_chave(chave, evento, 1, false), 0);
    sair_da_thread(0)
}

fn avisos() {
    let r = criar_chave(0, "Avisos");
    let dela = abrir_chave(r, "", TODA_CHAVE);
    let (e, f) = (criar_evento("", true, true), criar_evento("", true, false));
    assert_eq!(avisar_da_chave(r, e, 1, true), 0, "nomes, em tudo");
    assert_eq!(avisar_da_chave(dela, f, 4, false), 0, "valores, só nela");
    assert_eq!(esperar_um(e, 0), 0x102, "o pedido desliga o evento");
    let a = criar_chave(r, "Dentro");
    assert_eq!((esperar_um(e, 0), esperar_um(f, 0)), (0, 0x102));
    assert_eq!(por_valor(a, "x", 4, &[1, 0, 0, 0]), 0);
    assert_eq!(esperar_um(f, 0), 0x102, "valor de outra chave");
    assert_eq!(por_valor(r, "x", 4, &[1, 0, 0, 0]), 0);
    assert_eq!(esperar_um(f, 0), 0);
    // Quem espera acorda com a mudança feita por outro processo.
    assert_eq!(avisar_da_chave(r, e, 1, true), 0);
    let p = criar_processo("registro", 60);
    assert_eq!(esperar_um(e, 5000), 0, "aviso de outro processo");
    assert_eq!(esperar_um(p, 5000), 0);
    fechar(p);
    // Um pedido acaba junto com a thread que o fez, sinalizando.
    let k = abrir_chave(r, "Dentro", TODA_CHAVE);
    let g = criar_evento("", true, false);
    let t = criar_thread(pede_e_sai, k as u64 | (g as u64) << 32);
    assert_eq!(esperar_um(t, 5000), 0);
    assert_eq!(esperar_um(g, 5000), 0, "a thread acabou");
    // Fechar a chave também solta quem espera.
    assert_eq!(avisar_da_chave(k, g, 1, false), 0);
    assert_eq!(avisar_da_chave(k, g, 0x40, false), 87);
    assert_eq!(esperar_um(g, 0), 0x102);
    fechar(k);
    assert_eq!(esperar_um(g, 0), 0);
    assert_eq!(excluir_chave(0, "Avisos", 1), 6);
    let raiz = abrir_chave(0, "", LER_CHAVE);
    assert_eq!(excluir_chave(raiz, "Avisos", 1), 0);
    [r, dela, a, e, f, g, t, raiz].iter().for_each(|h| assert_eq!(fechar(*h), 0));
    diga!("[registro] avisos chegam a quem pediu, entre processos e no fim da thread");
}

/// Soma 1 aos dois valores, juntos, e tenta de novo se outro processo passou na frente.
fn somador() {
    let r = abrir_chave(0, "Soma", TODA_CHAVE);
    assert!(r > 0);
    let mut feitas = 0;
    while feitas < SOMAS {
        let t = transacao();
        assert!(t > 0, "transação: {t}");
        let h = chave_com(r, t, "", TODA_CHAVE, 0, core::ptr::null()) & 0xffff_ffff;
        let v = numero(h, "a");
        assert_eq!(v, numero(h, "b"), "transação pela metade");
        assert_eq!(por_valor(h, "a", 4, &(v + 1).to_le_bytes()), 0);
        assert_eq!(por_valor(h, "b", 4, &(v + 1).to_le_bytes()), 0);
        match terminar_transacao(t, true) {
            0 => feitas += 1,
            EM_CONFLITO => {}
            e => panic!("confirmar: {e}"),
        }
        assert_eq!(terminar_transacao(t, true), 6701, "já terminou");
        fechar(h);
        fechar(t);
    }
}

fn transacoes() {
    let r = criar_chave(0, "Soma");
    for n in ["a", "b"] {
        assert_eq!(por_valor(r, n, 4, &[0; 4]), 0);
    }
    // Nada aparece fora antes de confirmar, e fechar a transação desiste dela.
    let t = transacao();
    let h = chave_com(r, t, "Nova", TODA_CHAVE, CRIAR, core::ptr::null());
    assert!(h > 0);
    assert_eq!(abrir_chave(r, "Nova", LER_CHAVE), neg(NAO_EXISTE));
    fechar(t);
    assert_eq!(numero_ou(h & 0xffff_ffff, "x"), 6701);
    fechar(h & 0xffff_ffff);
    assert_eq!(abrir_chave(r, "Nova", LER_CHAVE), neg(NAO_EXISTE));
    let mut p = [0; SOMADORES as usize];
    p.iter_mut().enumerate().for_each(|(i, p)| *p = criar_processo("registro", i as u64 + 1));
    for p in p {
        assert_eq!((esperar_um(p, 60_000), codigo(p)), (0, 0));
        fechar(p);
    }
    let total = SOMADORES as u32 * SOMAS;
    assert_eq!((numero(r, "a"), numero(r, "b")), (total, total), "somas perdidas");
    assert_eq!(excluir_chave(r, "", 0), 0);
    fechar(r);
    diga!("[registro] {total} transações de {SOMADORES} processos, sem perder nenhuma");
}

/// Descritor com o tamanho na frente: todos podem tudo, e até a integridade baixa grava.
fn para_todos() -> [u8; 80] {
    let mut b = [0; 80];
    b[0] = 76;
    b[4..24].copy_from_slice(&[1, 0, 0x14, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 48, 0, 0, 0, 20, 0, 0, 0]);
    b[24..52].copy_from_slice(&[2, 0, 28, 0, 1, 0, 0, 0, 0, 2, 20, 0, 0x3f, 0, 0xf, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
    b[52..80].copy_from_slice(&[2, 0, 28, 0, 1, 0, 0, 0, 0x11, 2, 20, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 16, 0, 0x10, 0, 0]);
    b
}

fn fraco() {
    assert_eq!(abrir_chave(0, "", TODA_CHAVE), neg(NEGADO));
    assert_eq!(criar_chave(0, "do fraco"), neg(NEGADO));
    assert_eq!(abrir_chave(0, "Segura", 2), neg(NEGADO), "gravar");
    let h = abrir_chave(0, "Segura", LER_CHAVE);
    assert!(h > 0, "ler: {h}");
    assert_eq!(numero(h, "x"), 5);
    assert_eq!(por_valor(h, "x", 4, &[0; 4]), NEGADO);
    assert_eq!(excluir_chave(h, "", 0), NEGADO);
    assert_eq!(excluir_chave(h, "", 2), NEGADO);
    assert_eq!(renomear_chave(h, "", "outra"), NEGADO);
    assert_eq!(renomear_chave(h, "Dentro", "outra"), NEGADO);
    // Consegue abrir a partir daqui o que o descritor de lá deixa.
    let livre = chave_com(h, 0, "Livre\\Do fraco", TODA_CHAVE, CRIAR, core::ptr::null());
    assert!(livre > 0, "na chave livre: {livre}");
    let livre = livre & 0xffff_ffff;
    assert_eq!(por_valor(livre, "x", 4, &6u32.to_le_bytes()), 0);
    // O que nasceu ali herdou as regras e o rótulo da chave de cima.
    let mut b = [0; 256];
    let n = ler_guarda(livre, 4 | 0x10, &mut b);
    assert!(n > 0);
    let n = n as usize;
    assert!(b[..n].windows(4).any(|r| r == [0, 0x12, 20, 0]), "regra herdada: {:?}", &b[..n]);
    assert!(b[..n].windows(4).any(|r| r == [0x11, 0x12, 20, 0]), "rótulo herdado");
    // Uma árvore em que algo não pode sair fica inteira.
    assert_eq!(excluir_chave(h, "Livre", 1), NEGADO);
    assert_eq!(numero(livre, "x"), 6);
}

fn seguranca() {
    let r = criar_chave(0, "Segura");
    assert_eq!(por_valor(r, "x", 4, &5u32.to_le_bytes()), 0);
    fechar(criar_chave(r, "Dentro"));
    let g = para_todos();
    let livre = chave_com(r, 0, "Livre", TODA_CHAVE, CRIAR, g.as_ptr());
    assert!(livre > 0, "livre: {livre}");
    let livre = livre & 0xffff_ffff;
    // Dentro da livre, uma só para administradores, que o programa fraco deixou de ser.
    let presa = criar_chave(livre, "Presa");
    let mut g = [0u8; 56];
    g[0] = 52;
    g[4..24].copy_from_slice(&[1, 0, 4, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0]);
    g[24..40].copy_from_slice(&[2, 0, 32, 0, 1, 0, 0, 0, 0, 0, 24, 0, 0x3f, 0, 0xf, 0]);
    g[40..56].copy_from_slice(&[1, 2, 0, 0, 0, 0, 0, 5, 32, 0, 0, 0, 32, 2, 0, 0]);
    assert_eq!(mudar_guarda(presa, 4, g.as_ptr()), 0);
    let minha = abrir_ficha(ESTE_PROCESSO, 0xf_01ff);
    let mut pedido = [0u8; 28];
    (pedido[0], pedido[4]) = (1, 1);
    pedido[12..].copy_from_slice(&[1, 2, 0, 0, 0, 0, 0, 5, 32, 0, 0, 0, 32, 2, 0, 0]);
    let fraca = enfraquecer(minha, &pedido);
    assert_eq!(ajustar_ficha(fraca, 2, 0x1000), 0);
    let p = chamar5(14, ["registro".as_ptr() as u64, 8, FRACO, 0, fraca as u64]);
    assert!(p > 0, "programa fraco: {p}");
    fechar(p >> 32);
    let p = p & 0xffff_ffff;
    assert_eq!((esperar_um(p, 20_000), codigo(p)), (0, 0));
    assert_eq!(excluir_chave(r, "Livre", 1), 0);
    assert_eq!(excluir_chave(r, "", 2), 0);
    assert_eq!(excluir_chave(r, "", 0), 0);
    [p, fraca, minha, presa, livre, r].iter().for_each(|h| assert_eq!(fechar(*h), 0));
    diga!("[registro] um programa fraco só lê, e só cria onde a chave deixa");
}

/// Pedidos sorteados, quase todos sem sentido. O kernel precisa recusar e continuar inteiro.
fn ruins() {
    let mut v = 0x1234_5678_9abc_def1u64;
    let mut sorte = |n: u64| {
        v ^= v << 13;
        v ^= v >> 7;
        v ^= v << 17;
        (v >> 16) % n
    };
    let r = criar_chave(0, "Ruins");
    let t = transacao();
    let e = criar_evento("", true, false);
    let mut b = [0u8; 256];
    let onde = b.as_mut_ptr() as u64;
    let lugares = [0, 1, onde, onde, onde, onde + 250, 0xffff_8000_0000_0000, u64::MAX - 3, 0x7fff_ffff_f000, 1 << 46];
    let numeros = [0, 1, 2, 3, 4, 16, 40, 200, 32767, 32768, (1 << 20) - 4, 1 << 20, 1 << 32, 5 << 32 | 4, 1 << 63, u64::MAX];
    let handles = [r, r, r, t, e, 0, -1, -2, 4000, 1 << 40];
    let mut aceitas = 0;
    for _ in 0..20_000 {
        for _ in 0..4 {
            b[sorte(256) as usize] = sorte(256) as u8;
        }
        let mut a = [0; 5];
        for (i, a) in a.iter_mut().enumerate() {
            *a = match sorte(3) {
                0 => lugares[sorte(10) as usize],
                1 => numeros[sorte(16) as usize],
                _ => sorte(300),
            };
            if i == 0 && sorte(8) != 0 {
                *a = handles[sorte(10) as usize] as u64;
            }
        }
        let numero = 78 + sorte(13);
        if numero == 78 {
            // O pedido fica em `b`, com um começo que às vezes serve.
            a[0] = onde;
            let raiz = handles[sorte(10) as usize] as u32;
            b[..4].copy_from_slice(&raiz.to_le_bytes());
            b[4..8].copy_from_slice(&(if sorte(3) == 0 { t as u32 } else { 0 }).to_le_bytes());
            b[8..16].copy_from_slice(&lugares[sorte(10) as usize].to_le_bytes());
            b[16..20].copy_from_slice(&(sorte(20) as u32).to_le_bytes());
            b[32..40].copy_from_slice(&if sorte(2) == 0 { 0 } else { lugares[sorte(10) as usize] }.to_le_bytes());
        }
        // Esperar o disco a cada volta só deixaria o teste lento.
        if numero == 90 && sorte(50) != 0 {
            continue;
        }
        let x = chamar5(numero, a);
        aceitas += u32::from(x >= 0);
        if (78..=88).contains(&numero) && matches!(numero, 78 | 88) && x > 0 {
            fechar(x & 0xffff_ffff);
        }
    }
    [r, t, e].iter().for_each(|h| { fechar(*h); });
    // Os sorteios podem ter excluído ou renomeado a própria chave e criado outras na raiz.
    let raiz = abrir_chave(0, "", TODA_CHAVE);
    assert_eq!(excluir_chave(raiz, "", 2), 0);
    let mut c = [0; 8];
    assert_eq!((resumo_da_chave(raiz, &mut c), c[0], c[1]), (0, 0, 0));
    fechar(raiz);
    diga!("[registro] 20000 pedidos sorteados, {aceitas} aceitos, e o kernel continua inteiro");
}

#[no_mangle]
extern "C" fn inicio(papel: u64) -> ! {
    match papel {
        0 => {}
        1..=SOMADORES => {
            somador();
            sair(0)
        }
        FRACO => {
            fraco();
            sair(0)
        }
        _ => {
            let r = abrir_chave(0, "Avisos", TODA_CHAVE);
            fechar(criar_chave(r, "De outro"));
            sair(0)
        }
    }
    let mut antes = 0;
    for volta in 0..3 {
        basico();
    classes();
        avisos();
        transacoes();
        seguranca();
        ruins();
        assert_eq!(sistema(14), 0, "chaves que ficaram abertas");
        // Com tudo no disco, a memória volta ao que era.
        assert_eq!(descarregar_se_ha(), 0);
        // Sem contar os blocos de 4 KiB do cache do volume, que cresce até o limite dele.
        let usa = sistema(12) - sistema(11) * 4096;
        if volta == 1 {
            antes = usa;
        }
        assert!(volta < 2 || usa <= antes + 16_384, "o kernel ficou com {} bytes a mais", usa - antes);
    }
    diga!("[registro] tudo certo");
    sair(0)
}

/// Sem volume não há disco para onde levar.
fn descarregar_se_ha() -> i64 {
    let raiz = abrir_chave(0, "", LER_CHAVE);
    let r = guardar_registro(raiz);
    fechar(raiz);
    r.into()
}
