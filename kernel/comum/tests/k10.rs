//! Portas, canais e mensagens (spec K10).

use basculante_comum::estado::*;
use basculante_comum::seguranca::*;

const EVENTO: Tipo = Tipo::Evento { sinal: false, manual: true };

/// Servidor com uma porta "p" e um cliente, cada um com uma thread.
struct Par {
    e: Estado,
    s: Id,
    c: Id,
    ts: Id,
    tc: Id,
    porta: u32,
}

fn par(maximo: u32) -> Par {
    let mut e = Estado::default();
    let (s, c) = (e.criar_processo(None).unwrap().0, e.criar_processo(None).unwrap().0);
    // Sem o aumento por acordar, `rodar` alcança qualquer uma.
    [s, c].iter().for_each(|p| e.mudar_aumento_do_processo(*p, true).unwrap());
    let (ts, tc) = (e.criar_thread(s, 0, false).unwrap().0, e.criar_thread(c, 0, false).unwrap().0);
    let porta = e.criar_porta(s, "p".into(), maximo, None).unwrap();
    Par { e, s, c, ts, tc, porta }
}

fn receber(e: &mut Estado, p: Id, h: u32) -> Result<(Vec<u8>, Vec<u32>), Erro> {
    let d = e.proxima_mensagem(p, h)?.0.to_vec();
    Ok((d, e.tirar_mensagem(p, h)?))
}

fn rodar(e: &mut Estado, t: Id) {
    assert!((0..100).any(|_| e.trocar() == Some(t)), "a thread {t} não roda");
}

#[test]
fn ida_e_volta_em_ordem() {
    let Par { mut e, s, c, porta, .. } = par(2);
    assert_eq!(e.atender(s, porta), Err(Erro::NaoTerminou));
    assert_eq!(e.ligar(c, "x", Confianca::Anonimo), Err(Erro::NaoEncontrado));
    assert_eq!(e.criar_porta(c, "p".into(), 1, None), Err(Erro::Ocupado), "ninguém toma o nome");
    let h = e.ligar(c, "p", Confianca::Identificar).unwrap();
    // As mensagens podem sair antes de alguém atender.
    for i in 0..5 {
        e.enviar(c, h, vec![i; i as usize], &[]).unwrap();
    }
    let a = e.atender(s, porta).unwrap();
    for i in 0..5 {
        assert_eq!(receber(&mut e, s, a), Ok((vec![i; i as usize], vec![])));
    }
    assert_eq!(receber(&mut e, s, a), Err(Erro::NaoTerminou));
    e.enviar(s, a, b"oi".to_vec(), &[]).unwrap();
    assert_eq!(e.outro_lado(s, a).unwrap().0, c);
    assert_eq!(e.outro_lado(c, h).unwrap().0, s);
    // O que já chegou continua legível depois que o outro lado fecha.
    e.fechar(s, a).unwrap();
    assert_eq!(e.enviar(c, h, vec![], &[]), Err(Erro::Terminou));
    assert_eq!(receber(&mut e, c, h).unwrap().0, b"oi");
    assert_eq!(receber(&mut e, c, h), Err(Erro::Terminou));
    let x = e.ligar(c, "p", Confianca::Anonimo).unwrap();
    let a = e.atender(s, porta).unwrap();
    assert_eq!(e.outro_lado(s, a).err(), Some(Erro::AcessoNegado));
    assert_eq!(e.outro_lado(c, x).unwrap().0, s, "quem se liga sabe quem atende");
}

#[test]
fn esperas_acordam() {
    let Par { mut e, s, c, ts, tc, porta } = par(2);
    let o = e.objeto(s, porta).unwrap();
    rodar(&mut e, ts);
    assert_eq!(e.esperar(vec![o], false, None), Ok(None));
    let h = e.ligar(c, "p", Confianca::Anonimo).unwrap();
    assert!(!e.esperando(ts), "ligar acorda quem atende");
    let a = e.atender(s, porta).unwrap();
    let (os, oc) = (e.objeto(s, a).unwrap(), e.objeto(c, h).unwrap());
    rodar(&mut e, ts);
    assert_eq!(e.esperar(vec![os], false, None), Ok(None));
    e.enviar(c, h, vec![1], &[]).unwrap();
    assert!(!e.esperando(ts));
    rodar(&mut e, tc);
    assert_eq!(e.esperar(vec![oc], false, None), Ok(None));
    // O servidor morre: o cliente acorda e fica sabendo.
    e.encerrar_processo(s, 1);
    assert!(!e.esperando(tc));
    assert_eq!(receber(&mut e, c, h), Err(Erro::Terminou));
    assert_eq!(e.ligar(c, "p", Confianca::Anonimo), Err(Erro::NaoEncontrado));
}

#[test]
fn porta_fechada_solta_quem_nao_foi_atendido() {
    let Par { mut e, s, c, tc, porta, .. } = par(1);
    let h = e.ligar(c, "p", Confianca::Anonimo).unwrap();
    assert_eq!(e.ligar(c, "p", Confianca::Anonimo), Err(Erro::Ocupado));
    let o = e.objeto(c, h).unwrap();
    rodar(&mut e, tc);
    assert_eq!(e.esperar(vec![o], false, None), Ok(None));
    e.fechar(s, porta).unwrap();
    assert!(!e.esperando(tc));
    assert_eq!(e.enviar(c, h, vec![], &[]), Err(Erro::Terminou));
}

#[test]
fn anexos_levam_so_o_que_o_handle_tem() {
    let Par { mut e, s, c, porta, .. } = par(1);
    let h = e.ligar(c, "p", Confianca::Anonimo).unwrap();
    let a = e.atender(s, porta).unwrap();
    let ev = e.criar(c, Some("ev".into()), EVENTO, 0x10_0002, false).unwrap().0;
    assert_eq!(e.enviar(c, h, vec![], &[(ev, Some(0x1f_0003))]), Err(Erro::AcessoNegado));
    assert_eq!(e.enviar(c, h, vec![], &[(ev, None), (999, None)]), Err(Erro::HandleInvalido));
    for x in [h, a] {
        let (p, para) = if x == h { (c, h) } else { (s, a) };
        assert_eq!(e.enviar(p, para, vec![], &[(x, None)]), Err(Erro::NaoSuportado), "canal dentro de canal");
    }
    e.enviar(c, h, vec![7], &[(ev, None), (ev, Some(0x10_0000))]).unwrap();
    // O objeto e o nome dele continuam vivos dentro da mensagem.
    e.fechar(c, ev).unwrap();
    assert!(e.abrir_nome(c, "ev", &EVENTO, 2, false).is_ok_and(|h| e.fechar(c, h).is_ok()));
    let (_, l) = receber(&mut e, s, a).unwrap();
    assert_eq!(l.iter().map(|h| e.handle(s, *h).unwrap().acesso).collect::<Vec<_>>(), [0x10_0002, 0x10_0000]);
    l.iter().for_each(|h| e.fechar(s, *h).unwrap());
    assert_eq!(e.abrir_nome(c, "ev", &EVENTO, 2, false), Err(Erro::NaoEncontrado));
    // Uma mensagem que ninguém leu também solta o que levava.
    let ev = e.criar(c, Some("ev".into()), EVENTO, 2, false).unwrap().0;
    e.enviar(c, h, vec![], &[(ev, None)]).unwrap();
    e.fechar(c, ev).unwrap();
    e.fechar(s, a).unwrap();
    assert_eq!(e.abrir_nome(c, "ev", &EVENTO, 2, false), Err(Erro::NaoEncontrado));
}

#[test]
fn sem_lugar_para_handles_a_mensagem_fica() {
    let Par { mut e, s, c, porta, .. } = par(1);
    let h = e.ligar(c, "p", Confianca::Anonimo).unwrap();
    let a = e.atender(s, porta).unwrap();
    let ev = e.criar(c, None, EVENTO, 2, false).unwrap().0;
    e.enviar(c, h, vec![], &[(ev, None), (ev, None)]).unwrap();
    let mut cheios = vec![];
    while let Ok((x, _)) = e.criar(s, None, EVENTO, 2, false) {
        cheios.push(x);
    }
    e.fechar(s, cheios.pop().unwrap()).unwrap();
    assert_eq!(receber(&mut e, s, a), Err(Erro::Limite));
    e.fechar(s, cheios.pop().unwrap()).unwrap();
    assert_eq!(receber(&mut e, s, a).unwrap().1.len(), 2);
}

#[test]
fn quem_inunda_so_enche_a_propria_conta() {
    let Par { mut e, s, c, porta, .. } = par(4);
    let h = e.ligar(c, "p", Confianca::Anonimo).unwrap();
    let mut n = 0;
    while e.enviar(c, h, vec![0; MAXIMO_MENSAGEM], &[]).is_ok() {
        n += 1;
    }
    assert_eq!(n, MAXIMO_A_CAMINHO / (MAXIMO_MENSAGEM + 256));
    assert_eq!(e.enviar(c, h, vec![0; MAXIMO_MENSAGEM + 1], &[]), Err(Erro::Parametro));
    let outro = e.criar_processo(None).unwrap().0;
    let h2 = e.ligar(outro, "p", Confianca::Anonimo).unwrap();
    e.enviar(outro, h2, vec![1], &[]).unwrap();
    let a = e.atender(s, porta).unwrap();
    receber(&mut e, s, a).unwrap();
    assert!(e.enviar(c, h, vec![0; MAXIMO_MENSAGEM], &[]).is_ok(), "recebida, deixa de contar");
    e.fechar(c, h).unwrap();
    e.fechar(s, a).unwrap();
    let h = e.ligar(c, "p", Confianca::Anonimo).unwrap();
    for _ in 0..n {
        e.enviar(c, h, vec![0; MAXIMO_MENSAGEM], &[]).unwrap();
    }
}

#[test]
fn espera_por_espaco_na_conta() {
    let Par { mut e, s, c, tc, porta, .. } = par(4);
    let (h, outro) = (e.ligar(c, "p", Confianca::Anonimo).unwrap(), e.ligar(c, "p", Confianca::Anonimo).unwrap());
    let (a, b) = (e.atender(s, porta).unwrap(), e.atender(s, porta).unwrap());
    let encher = |e: &mut Estado| while e.enviar(c, h, vec![0; MAXIMO_MENSAGEM], &[]).is_ok() {};
    let espera = |e: &mut Estado| {
        assert!(!e.cabe_enviar(c, MAXIMO_MENSAGEM));
        rodar(e, tc);
        let o = e.espaco_para_enviar(c).unwrap();
        assert_eq!(e.esperar(vec![o], false, None), Ok(None));
    };
    encher(&mut e);
    espera(&mut e);
    receber(&mut e, s, a).unwrap();
    assert!(!e.esperando(tc) && e.cabe_enviar(c, MAXIMO_MENSAGEM));
    encher(&mut e);
    espera(&mut e);
    // O canal usado fecha sem ter nenhuma mensagem: a espera acaba e a nova tentativa sabe.
    e.fechar(s, b).unwrap();
    assert!(!e.esperando(tc));
    assert_eq!(e.enviar(c, outro, vec![], &[]), Err(Erro::Terminou));
    espera(&mut e);
    e.encerrar_processo(s, 0);
    assert!(!e.esperando(tc));
    e.encerrar_processo(c, 0);
    assert_eq!(e.objetos_vivos(), 0, "o evento some com o processo");
}

#[test]
fn agir_como_o_cliente() {
    let Par { mut e, s, c, ts, porta, .. } = par(4);
    let forte = Ficha::sistema();
    let mut fraca = forte.restringir(1, &[], &[]);
    fraca.mudar_integridade(0x1000).unwrap();
    e.dar_ficha(s, forte).unwrap();
    e.dar_ficha(c, fraca).unwrap();
    // A porta nasceu antes das fichas, sem descritor. Uma protegida não aceita integridade menor.
    let segura = e.criar_porta(s, "segura".into(), 1, None).unwrap();
    assert_eq!(e.ligar(c, "segura", Confianca::Anonimo), Err(Erro::AcessoNegado));
    e.fechar(s, segura).unwrap();
    e.criar(s, Some("so_forte".into()), EVENTO, 0x1f_0003, false).unwrap();
    rodar(&mut e, ts);
    for confianca in [Confianca::Anonimo, Confianca::Identificar] {
        e.ligar(c, "p", confianca).unwrap();
        let a = e.atender(s, porta).unwrap();
        assert_eq!(e.agir_como_outro(ts, s, a), Err(Erro::AcessoNegado));
    }
    let h = e.ligar(c, "p", Confianca::Representar).unwrap();
    let a = e.atender(s, porta).unwrap();
    assert!(e.abrir_nome(s, "so_forte", &EVENTO, 2, false).is_ok());
    e.agir_como_outro(ts, s, a).unwrap();
    assert_eq!(e.abrir_nome(s, "so_forte", &EVENTO, 2, false), Err(Erro::AcessoNegado));
    e.emprestar(ts, None).unwrap();
    assert!(e.abrir_nome(s, "so_forte", &EVENTO, 2, false).is_ok());
    // Quem se liga nunca age como quem atende.
    assert_eq!(e.agir_como_outro(ts, c, h), Err(Erro::AcessoNegado));
}

/// Cada processo segura o job do seguinte. Encerrar o primeiro derruba todos, sem recursão.
#[test]
fn corrente_de_jobs() {
    std::thread::Builder::new().stack_size(64 << 10).spawn(|| {
        let mut e = Estado::default();
        let mut todos: Vec<Id> = vec![];
        for i in 0..MAXIMO_PROCESSOS {
            let p = e.criar_processo(None).unwrap().0;
            e.criar_thread(p, 0, false).unwrap();
            if i > 0 {
                let antes = todos[i - 1];
                let j = e.criar(antes, None, Tipo::Job(Default::default()), 0x1f_003f, false).unwrap().0;
                let j = e.objeto(antes, j).unwrap();
                e.mudar_limites(j, Limites { matar_ao_fechar: true, ..Default::default() }).unwrap();
                e.associar(j, p).unwrap();
            }
            todos.push(p);
        }
        e.encerrar_processo(todos[0], 0);
        assert!(todos.iter().all(|p| !e.vivo(*p)));
        assert_eq!(e.recolher().1.len(), MAXIMO_PROCESSOS);
    }).unwrap().join().unwrap();
}

/// Operações sorteadas: nada entra em pânico e, no fim, nada sobra.
#[test]
fn sorteio_nao_deixa_restos() {
    for semente in 1..=60u64 {
        let mut v = semente.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
        let mut s = |n: usize| {
            v ^= v << 13;
            v ^= v >> 7;
            v ^= v << 17;
            (v >> 16) as usize % n
        };
        let mut e = Estado::default();
        let nasce = |e: &mut Estado| {
            let p = e.criar_processo(None).unwrap().0;
            e.criar_thread(p, 0, false).unwrap();
            p
        };
        let mut ps: Vec<Id> = (0..4).map(|_| nasce(&mut e)).collect();
        let mut recebidas = 0;
        for i in 0..20_000 {
            // Processos morrem com canais, portas e mensagens pela metade.
            if i % 100 == 99 {
                let morre = s(4);
                e.encerrar_processo(ps[morre], 0);
                ps[morre] = nasce(&mut e);
            }
            let p = ps[s(4)];
            let op = s(9);
            // Quase sempre um handle da espécie certa; às vezes, qualquer número.
            let serve = |h: &u32| e.handle(p, *h).is_ok_and(|x| match e.tipo(x.objeto) {
                Some(Tipo::Porta(_)) => op == 3,
                Some(Tipo::Canal(_)) => op >= 4,
                _ => false,
            });
            let bons: Vec<u32> = (1..=64).map(|i| i * 4).filter(serve).collect();
            let h = if bons.is_empty() || s(4) == 0 { (s(12) as u32 + 1) * 4 } else { bons[s(bons.len())] };
            match op {
                0 => _ = e.criar_porta(p, format!("p{}", s(3)), 1 + s(4) as u32, None),
                1 | 2 => _ = e.ligar(p, &format!("p{}", s(3)), Confianca::Identificar),
                3 => _ = e.atender(p, h),
                4 | 5 => {
                    let l: Vec<_> = (0..s(3)).map(|_| ((s(12) as u32 + 1) * 4, None)).collect();
                    _ = e.enviar(p, h, vec![0; s(300)], &l);
                }
                6 | 7 => recebidas += usize::from(receber(&mut e, p, h).is_ok()),
                _ => match s(3) {
                    0 => _ = e.criar(p, None, EVENTO, 0x1f_0003, false),
                    _ => _ = e.fechar(p, h),
                },
            }
        }
        assert!(recebidas > 100, "sorteio fraco: {recebidas}");
        ps.iter().for_each(|p| e.encerrar_processo(*p, 0));
        assert_eq!(e.objetos_vivos(), 0, "semente {semente}");
    }
}
