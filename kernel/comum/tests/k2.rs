use basculante_comum::entrada::*;
use basculante_comum::escala::{Escala, FOME};
use basculante_comum::estado::*;
use basculante_comum::pci;

const EVENTO: Tipo = Tipo::Evento { sinal: false, manual: false };
const MUTEX: Tipo = Tipo::Mutex { dono: None, vezes: 0, abandonado: false };

/// Um processo com `n` threads de prioridade 8.
fn com_threads(n: usize) -> (Estado, Id, Vec<Id>) {
    let mut e = Estado::default();
    let (p, _) = e.criar_processo(None).unwrap();
    let t = (0..n).map(|_| e.criar_thread(p, 8, false).unwrap().0).collect();
    (e, p, t)
}

/// Faz `t` ser a thread atual.
fn rodar(e: &mut Estado, t: Id) {
    for _ in 0..100 {
        if e.trocar() == Some(t) {
            return;
        }
    }
    panic!("a thread {t} não roda");
}

fn criar(e: &mut Estado, p: Id, t: Tipo) -> (u32, Id) {
    let h = e.criar(p, None, t).unwrap().0;
    (h, e.objeto(p, h).unwrap())
}

#[test]
fn escala_prioridade_e_fome() {
    let mut s = Escala::default();
    for (id, p) in [(1, 5), (2, 9), (3, 9)] {
        s.por(id, p, 0);
    }
    assert_eq!((s.proxima(0), s.proxima(0), s.proxima(0), s.proxima(0)), (Some(2), Some(3), Some(1), None));
    // A de baixa prioridade roda depois da espera, sem tomar o lugar da alta duas vezes seguidas.
    s.por(1, 0, 0);
    s.por(4, 0, 0);
    s.por(2, 31, FOME);
    assert_eq!(s.proxima(FOME - 1), Some(2));
    s.por(2, 31, FOME);
    assert_eq!(s.proxima(FOME), Some(1));
    assert_eq!(s.proxima(FOME), Some(2));
    assert_eq!(s.proxima(FOME), Some(4));
}

#[test]
fn fatia_de_tempo() {
    let (mut e, _, t) = com_threads(2);
    assert_eq!(e.trocar(), Some(t[0]));
    assert!(!e.pulso());
    assert!(e.pulso());
    assert_eq!(e.trocar(), Some(t[1]));
    e.pulso();
    e.pulso();
    assert_eq!(e.trocar(), Some(t[0]));
}

#[test]
fn evento_automatico_e_manual() {
    let (mut e, p, t) = com_threads(3);
    let (_, o) = criar(&mut e, p, EVENTO);
    for i in [0, 1] {
        rodar(&mut e, t[i]);
        assert_eq!(e.esperar(vec![o], false, None), Ok(None));
    }
    rodar(&mut e, t[2]);
    // Um sinal libera uma só, a que chegou primeiro.
    e.mudar_evento(o, true).unwrap();
    assert_eq!(e.tipo(o), Some(&EVENTO));
    rodar(&mut e, t[0]);
    assert_eq!(e.resultado(t[0]), 0);
    assert_eq!(e.esperar(vec![o], false, Some(0)), Ok(Some(TEMPO_ESGOTADO)));
    let (_, m) = criar(&mut e, p, Tipo::Evento { sinal: true, manual: true });
    assert_eq!(e.esperar(vec![m], false, None), Ok(Some(0)));
    assert_eq!(e.esperar(vec![o, m], false, None), Ok(Some(1)));
    e.mudar_evento(m, false).unwrap();
    assert_eq!(e.esperar(vec![m], false, Some(0)), Ok(Some(TEMPO_ESGOTADO)));
}

#[test]
fn esperar_todos_nao_toma_parte() {
    let (mut e, p, t) = com_threads(2);
    let (_, a) = criar(&mut e, p, EVENTO);
    let (_, b) = criar(&mut e, p, Tipo::Semaforo { atual: 0, maximo: 2 });
    rodar(&mut e, t[0]);
    assert_eq!(e.esperar(vec![a, b], true, None), Ok(None));
    rodar(&mut e, t[1]);
    e.mudar_evento(a, true).unwrap();
    // O evento continua disponível para outra, pois a espera não terminou.
    assert_eq!(e.esperar(vec![a], false, Some(0)), Ok(Some(0)));
    e.mudar_evento(a, true).unwrap();
    assert_eq!(e.soltar_semaforo(b, 1), Ok(0));
    rodar(&mut e, t[0]);
    assert_eq!(e.tipo(b), Some(&Tipo::Semaforo { atual: 0, maximo: 2 }));
    assert_eq!(e.esperar(vec![a, a], true, Some(0)), Err(Erro::Parametro));
    assert_eq!(e.esperar(vec![], true, None), Err(Erro::Parametro));
    assert_eq!(e.esperar(vec![999], true, None), Err(Erro::HandleInvalido));
}

#[test]
fn mutex_repetido_e_abandonado() {
    let (mut e, p, t) = com_threads(3);
    let (_, m) = criar(&mut e, p, MUTEX);
    rodar(&mut e, t[0]);
    assert_eq!(e.esperar(vec![m], false, None), Ok(Some(0)));
    assert_eq!(e.esperar(vec![m], false, None), Ok(Some(0)));
    rodar(&mut e, t[1]);
    assert_eq!(e.soltar_mutex(t[1], m), Err(Erro::NaoEDono));
    assert_eq!(e.esperar(vec![m], false, None), Ok(None));
    e.soltar_mutex(t[0], m).unwrap();
    assert_eq!(e.tipo(m), Some(&Tipo::Mutex { dono: Some(t[0]), vezes: 1, abandonado: false }));
    e.encerrar_thread(t[0], 0);
    rodar(&mut e, t[1]);
    assert_eq!(e.resultado(t[1]), ABANDONADO);
    // Quem recebe depois não vê mais a marca.
    e.soltar_mutex(t[1], m).unwrap();
    rodar(&mut e, t[2]);
    assert_eq!(e.esperar(vec![m], false, None), Ok(Some(0)));
}

#[test]
fn semaforo_limites() {
    let (mut e, p, _) = com_threads(1);
    assert_eq!(e.criar(p, None, Tipo::Semaforo { atual: 2, maximo: 1 }), Err(Erro::Parametro));
    let (_, s) = criar(&mut e, p, Tipo::Semaforo { atual: 1, maximo: 2 });
    assert_eq!(e.soltar_semaforo(s, 2), Err(Erro::Limite));
    assert_eq!(e.soltar_semaforo(s, 0), Err(Erro::Limite));
    assert_eq!(e.soltar_semaforo(s, u32::MAX), Err(Erro::Limite));
    assert_eq!(e.soltar_semaforo(s, 1), Ok(1));
    assert_eq!(e.mudar_evento(s, true), Err(Erro::TipoErrado));
}

#[test]
fn tempo_de_espera() {
    let (mut e, p, t) = com_threads(1);
    let (_, o) = criar(&mut e, p, EVENTO);
    rodar(&mut e, t[0]);
    assert_eq!(e.esperar(vec![o], false, Some(3)), Ok(None));
    assert_eq!(e.trocar(), None);
    assert!(!e.pulso() && !e.pulso());
    assert_eq!(e.trocar(), None);
    assert!(e.pulso());
    assert_eq!(e.trocar(), Some(t[0]));
    assert_eq!(e.resultado(t[0]), TEMPO_ESGOTADO);
    // O sinal que chega depois não se perde.
    e.mudar_evento(o, true).unwrap();
    assert_eq!(e.esperar(vec![o], false, Some(0)), Ok(Some(0)));
}

#[test]
fn nomes_e_handles() {
    let (mut e, p, _) = com_threads(1);
    let (q, _) = e.criar_processo(None).unwrap();
    let nome = || Some("sinal".to_string());
    let (h, existia) = e.criar(p, nome(), EVENTO).unwrap();
    let (g, existia2) = e.criar(q, nome(), Tipo::Evento { sinal: true, manual: true }).unwrap();
    assert!(!existia && existia2 && h == 4);
    assert_eq!(e.objeto(p, h), e.objeto(q, g));
    assert_eq!(e.criar(q, nome(), MUTEX), Err(Erro::TipoErrado));
    for ruim in [0, 1, 3, 5, 8, u32::MAX] {
        assert_eq!(e.objeto(p, ruim), Err(Erro::HandleInvalido));
    }
    e.fechar(p, h).unwrap();
    assert_eq!(e.fechar(p, h), Err(Erro::HandleInvalido));
    // Fechado o último handle, o nome fica livre para outro tipo.
    e.fechar(q, g).unwrap();
    assert!(!e.criar(q, nome(), MUTEX).unwrap().1);
    for _ in 0..MAXIMO_HANDLES {
        e.criar(p, None, EVENTO).unwrap();
    }
    assert_eq!(e.criar(p, None, EVENTO), Err(Erro::Limite));
}

#[test]
fn fechar_durante_a_espera() {
    let (mut e, p, t) = com_threads(2);
    let (h, o) = criar(&mut e, p, EVENTO);
    rodar(&mut e, t[0]);
    assert_eq!(e.esperar(vec![o], false, Some(5)), Ok(None));
    e.fechar(p, h).unwrap();
    assert!(e.tipo(o).is_some());
    (0..5).for_each(|_| { e.pulso(); });
    assert!(e.tipo(o).is_none());
}

#[test]
fn fim_de_processo() {
    let (mut e, p, t) = com_threads(1);
    let (q, h) = e.criar_processo(Some(p)).unwrap();
    let x = e.criar_thread(q, 8, true).unwrap().0;
    let y = e.criar_thread(q, 8, true).unwrap().0;
    let alvo = e.objeto(p, h).unwrap();
    let (_, m) = criar(&mut e, q, MUTEX);
    rodar(&mut e, y);
    assert_eq!(e.esperar(vec![m], false, None), Ok(Some(0)));
    rodar(&mut e, x);
    assert_eq!(e.esperar(vec![m], false, None), Ok(None));
    rodar(&mut e, t[0]);
    assert_eq!(e.esperar(vec![alvo], false, None), Ok(None));
    e.encerrar_processo(q, -5);
    assert_eq!(e.trocar(), Some(t[0]));
    assert_eq!(e.tipo(alvo), Some(&Tipo::Processo { id: q, codigo: Some(-5) }));
    let (th, pr) = e.recolher();
    assert_eq!((th.len(), pr), (2, vec![(q, -5)]));
    assert!(e.tipo(m).is_none(), "o mutex do processo morto deveria sumir");
    e.encerrar_processo(q, 0);
    assert_eq!(e.criar_thread(q, 8, false), Err(Erro::NaoEncontrado));
    e.encerrar_thread(t[0], 7);
    assert_eq!((e.trocar(), e.atual()), (None, None));
}

/// Milhares de operações sorteadas: nada entra em pânico e ninguém some.
#[test]
fn sorteio_longo() {
    let mut semente = 0x1234_5678u32;
    let mut sortear = move |n: u32| {
        semente ^= semente << 13;
        semente ^= semente >> 17;
        semente ^= semente << 5;
        semente % n
    };
    for _ in 0..200 {
        let (mut e, p, _) = com_threads(4);
        let mut hs: Vec<u32> = [EVENTO, MUTEX, Tipo::Semaforo { atual: 1, maximo: 3 }]
            .into_iter()
            .map(|t| e.criar(p, None, t).unwrap().0)
            .collect();
        for _ in 0..300 {
            if e.atual().is_none() && e.trocar().is_none() {
                e.pulso();
                continue;
            }
            let atual = e.atual().unwrap();
            let h = hs[sortear(hs.len() as u32) as usize];
            let o = e.objeto(p, h);
            match (sortear(9), o) {
                (0, Ok(o)) => { let _ = e.mudar_evento(o, true); }
                (1, Ok(o)) => { let _ = e.soltar_mutex(atual, o); }
                (2, Ok(o)) => { let _ = e.soltar_semaforo(o, 1); }
                (3 | 4, Ok(_)) => {
                    let mut v: Vec<Id> = hs.iter().filter_map(|h| e.objeto(p, *h).ok()).collect();
                    v.truncate(1 + sortear(3) as usize);
                    let todos = sortear(2) == 0;
                    if e.esperar(v, todos, Some(u64::from(sortear(4)))) == Ok(None) {
                        e.trocar();
                    }
                }
                (5, _) => { if e.pulso() { e.trocar(); } }
                (6, _) => { let _ = e.criar_thread(p, sortear(32) as u8, false); }
                (7, _) if sortear(10) == 0 => e.encerrar_thread(atual, 1),
                (8, _) if sortear(20) == 0 => {
                    let _ = e.fechar(p, h);
                    hs.push(e.criar(p, None, MUTEX).map_or(4, |x| x.0));
                }
                _ => {}
            }
        }
        e.encerrar_processo(p, 0);
        assert_eq!((e.trocar(), e.atual()), (None, None));
    }
}

#[test]
fn teclado() {
    let mut t = Teclado::default();
    let mut letras = |b: &[u8]| -> String {
        b.iter().filter_map(|b| t.byte(*b)).filter(|k| !k.solta).filter_map(|k| k.letra).map(char::from).collect()
    };
    assert_eq!(letras(&[0x1e, 0x9e, 0x02, 0x82, 0x39, 0x1c]), "a1 \n");
    assert_eq!(letras(&[0x2a, 0x1e, 0x02, 0xaa, 0x1e]), "A!a");
    // Trava de maiúsculas vale para letras, não para números, e Shift a inverte.
    assert_eq!(letras(&[0x3a, 0xba, 0x1e, 0x02, 0x36, 0x1e, 0xb6, 0x3a]), "A1a");
    assert_eq!(letras(&[0xe0, 0x1c, 0xe0, 0x35]), "\n/");
    // Pause não vira tecla nem estraga a seguinte.
    assert_eq!(letras(&[0xe1, 0x1d, 0x45, 0xe1, 0x9d, 0xc5, 0x1e]), "a");
    let mut t = Teclado::default();
    assert_eq!((t.byte(0xe0), t.byte(0xfa)), (None, None));
    assert_eq!(t.byte(0x48), Some(Tecla { codigo: 0xc8, solta: false, letra: None }));
    assert_eq!(t.byte(0x9e).unwrap().numero(), 0x1_1e61);
}

#[test]
fn mouse() {
    let mut m = Mouse::default();
    assert_eq!(m.byte(0), None);
    assert_eq!([0x09, 5, 3].map(|b| m.byte(b))[2], Some(Movimento { x: 5, y: -3, botoes: 1 }));
    assert_eq!([0x38, 0xff, 0xfe].map(|b| m.byte(b))[2], Some(Movimento { x: -1, y: 2, botoes: 0 }));
    assert_eq!([0x48, 9, 0].map(|b| m.byte(b))[2], Some(Movimento { x: 0, y: 0, botoes: 0 }));
    let mut p = Ponteiro::default();
    p.mover(Movimento { x: -5, y: 700, botoes: 2 }, 800, 600);
    assert_eq!((p.x, p.y, p.botoes), (0, 599, 2));
}

// --- D01 ---

#[derive(Default)]
struct Barramento(std::collections::HashMap<(u8, u8, u8, u8), u32>);
impl pci::Acesso for Barramento {
    fn ler(&mut self, l: pci::Lugar, p: u8) -> u32 {
        let ausente = if p == 0 { u32::MAX } else { 0 };
        *self.0.get(&(l.barramento, l.dispositivo, l.funcao, p)).unwrap_or(&ausente)
    }
    fn gravar(&mut self, _: pci::Lugar, _: u8, _: u32) {}
}

#[test]
fn pci_enumera_e_nao_prende() {
    let mut b = Barramento::default();
    let mut por = |b1, d, f, id, classe, tipo: u32| {
        b.0.insert((b1, d, f, 0), id);
        b.0.insert((b1, d, f, 8), classe);
        b.0.insert((b1, d, f, 12), tipo << 16);
    };
    por(0, 0, 0, 0x1111_8086, 0x0600_0000, 0);
    // Sem o aviso de várias funções, a função 1 não existe.
    por(0, 0, 1, 0x2222_8086, 0, 0);
    por(0, 3, 0, 0x3333_8086, 0x0604_0000, 0x81);
    por(0, 3, 5, 0x4444_8086, 0x0c03_3000, 0);
    por(200, 1, 0, 0x5555_1af4, 0x0100_0000, 1);
    // A ponte de trás aponta de volta para o começo.
    b.0.insert((0, 3, 0, 0x18), 200 << 8);
    b.0.insert((200, 1, 0, 0x18), 0);
    let mut v = vec![];
    pci::enumerar(&mut b, |_, f| v.push((f.lugar.barramento, f.lugar.dispositivo, f.lugar.funcao, f.modelo, f.classe)));
    assert_eq!(v, [
        (0, 0, 0, 0x1111, [6, 0, 0]), (0, 3, 0, 0x3333, [6, 4, 0]),
        (0, 3, 5, 0x4444, [12, 3, 0x30]), (200, 1, 0, 0x5555, [1, 0, 0]),
    ]);
    let l = pci::Lugar { barramento: 0, dispositivo: 0, funcao: 0 };
    b.0.extend([((0, 0, 0, 4), 1 << 20), ((0, 0, 0, 0x34), 0x40), ((0, 0, 0, 0x40), 0x4009)]);
    assert_eq!(pci::capacidades(&mut b, l).count(), 48);
    b.0.extend([((0, 0, 0, 0x10), 0xe000_000c), ((0, 0, 0, 0x14), 2), ((0, 0, 0, 0x18), 0x1001)]);
    assert_eq!(pci::regiao(&mut b, l, 0), Some(0x2_e000_0000));
    assert_eq!((pci::regiao(&mut b, l, 2), pci::regiao(&mut b, l, 3), pci::regiao(&mut b, l, 9)), (None, None, None));
}
