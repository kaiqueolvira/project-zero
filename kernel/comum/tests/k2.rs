use basculante_comum::acessos::{Operacao, TUDO};
use basculante_comum::pulso::em_100_ns;
use basculante_comum::entrada::*;
use basculante_comum::escala::{Escala, FOME};
use basculante_comum::estado::*;
use basculante_comum::variaveis::{Bloco, Lugares, LUGARES};
use basculante_comum::{acpi, pci};
use basculante_comum::prioridade::Classe;

const EVENTO: Tipo = Tipo::Evento { sinal: false, manual: false };
const MUTEX: Tipo = Tipo::Mutex { dono: None, vezes: 0, abandonado: false };

/// Um processo com `n` threads de prioridade 8.
fn com_threads(n: usize) -> (Estado, Id, Vec<Id>) {
    let mut e = Estado::default();
    let (p, _) = e.criar_processo(None).unwrap();
    // Sem o aumento por acordar, `rodar` alcança qualquer uma.
    e.mudar_aumento_do_processo(p, true).unwrap();
    let t = (0..n).map(|_| e.criar_thread(p, 0, false).unwrap().0).collect();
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
    let h = e.criar(p, None, t, TUDO, false).unwrap().0;
    (h, e.objeto(p, h).unwrap())
}

#[test]
fn escala_prioridade_e_fome() {
    let mut s = Escala::default();
    let todas = |_: u32| true;
    for (id, p) in [(1, 5), (2, 9), (3, 9)] {
        s.por(id, p, 0);
    }
    assert_eq!([0; 4].map(|a| s.proxima(a, todas)), [Some(2), Some(3), Some(1), None]);
    // A de baixa prioridade roda depois da espera, sem tomar o lugar da alta duas vezes seguidas.
    s.por(1, 0, 0);
    s.por(4, 0, 0);
    s.por(2, 15, FOME);
    assert_eq!(s.proxima(FOME - 1, todas), Some(2));
    s.por(2, 15, FOME);
    assert_eq!(s.proxima(FOME, todas), Some(1));
    assert_eq!(s.proxima(FOME, todas), Some(2));
    assert_eq!(s.proxima(FOME, |t| t != 4), None);
    // Tempo real não cede nem a quem passa fome.
    s.por(2, 16, FOME);
    assert_eq!(s.proxima(FOME * 9, todas), Some(2));
    assert_eq!(s.proxima(FOME * 9, todas), Some(4));
}

/// A classe de tempo real, pelo que a documentação diz dela.
#[test]
fn tempo_real() {
    use basculante_comum::prioridade::{ajustar_nivel, base, Classe::TempoReal};
    use basculante_comum::seguranca::{Ficha, PRIVILEGIO_PRIORIDADE};
    // Tabela pública das prioridades, com os níveis que só esta classe tem.
    for (nivel, certa) in [(-15, 16), (-7, 17), (-3, 21), (-2, 22), (-1, 23), (0, 24), (1, 25), (2, 26), (3, 27), (6, 30), (15, 31)] {
        assert_eq!(ajustar_nivel(TempoReal, nivel), Some(nivel));
        assert_eq!(base(TempoReal, nivel), certa);
    }
    assert_eq!([-8, 7, 14, 17].map(|n| ajustar_nivel(TempoReal, n)), [None; 4]);
    assert_eq!(TempoReal.do_filho(), Classe::Normal);

    let mut e = Estado::default();
    let (p, _) = e.criar_processo(None).unwrap();
    let (q, _) = e.criar_processo(None).unwrap();
    let t = [0; 2].map(|_| e.criar_thread(p, 0, false).unwrap().0);
    let comum = e.criar_thread(q, 0, false).unwrap().0;
    let o = e.objeto_do_processo(p).unwrap();
    e.mudar_classe(o, TempoReal).unwrap();
    // As duas dividem o tempo; a comum não ganha nem a vez de quem passa fome.
    let mut vezes = [0u32; 2];
    for _ in 0..FOME * 4 / FATIA {
        let r = e.trocar().unwrap();
        assert_ne!(r, comum);
        vezes[usize::from(r == t[1])] += 1;
        (0..FATIA).for_each(|_| _ = e.pulso());
    }
    assert!(vezes[0].abs_diff(vezes[1]) <= 1, "{vezes:?}");
    // Acordar não aumenta a prioridade; quem fica pronto tira a comum na hora.
    e.esperar(vec![], false, Some(FATIA)).unwrap();
    let outra = e.trocar().unwrap();
    assert!(t.contains(&outra));
    e.esperar(vec![], false, Some(FATIA * 3)).unwrap();
    assert_eq!(e.trocar(), Some(comum));
    e.avancar(FATIA);
    assert!(e.trocar().is_some_and(|r| r != comum));
    assert!(t.iter().all(|t| e.prioridade(*t) == Some(24)));

    // Só entra nela quem tem o privilégio.
    let mut f = Ficha::sistema();
    e.dar_ficha(q, f.clone()).unwrap();
    assert_eq!(e.pode_a_classe(q, TempoReal), Ok(()));
    f.privilegios &= !(1 << PRIVILEGIO_PRIORIDADE);
    e.dar_ficha(q, f).unwrap();
    assert_eq!(e.pode_a_classe(q, TempoReal), Err(Erro::FaltaPrivilegio));
    assert_eq!(e.pode_a_classe(q, Classe::Alta), Ok(()));
}

#[test]
fn fatia_de_tempo() {
    let (mut e, _, t) = com_threads(2);
    assert_eq!(e.trocar(), Some(t[0]));
    (1..FATIA).for_each(|_| assert!(!e.pulso()));
    assert!(e.pulso());
    assert_eq!(e.trocar(), Some(t[1]));
    (0..FATIA).for_each(|_| _ = e.pulso());
    assert_eq!(e.trocar(), Some(t[0]));
}

/// Interrompida por outra mais importante, a thread volta à frente das iguais.
#[test]
fn interrompida_volta_a_frente() {
    let (mut e, p, t) = com_threads(2);
    let (_, o) = criar(&mut e, p, EVENTO);
    let alta = e.criar_thread(p, 2, false).unwrap().0;
    assert_eq!(e.trocar(), Some(alta));
    assert_eq!(e.esperar(vec![o], false, None), Ok(None));
    assert_eq!(e.trocar(), Some(t[0]));
    e.pulso();
    e.mudar_evento(o, true).unwrap();
    assert!(e.convem_trocar());
    assert_eq!(e.trocar(), Some(alta));
    assert_eq!(e.esperar(vec![o], false, None), Ok(None));
    assert_eq!(e.trocar(), Some(t[0]));
    // Só resta o que faltava da fatia, sem o pulso já gasto.
    (1..FATIA - 1).for_each(|_| assert!(!e.pulso()));
    assert!(e.pulso());
    assert_eq!(e.trocar(), Some(t[1]));
}

/// Quem recebe o que esperava passa à frente das iguais por uma fatia.
#[test]
fn aumento_ao_acordar() {
    for ligado in [true, false] {
        let (mut e, p, t) = com_threads(2);
        e.mudar_aumento(t[0], !ligado).unwrap();
        let (_, o) = criar(&mut e, p, EVENTO);
        rodar(&mut e, t[0]);
        assert_eq!(e.esperar(vec![o], false, None), Ok(None));
        rodar(&mut e, t[1]);
        e.mudar_evento(o, true).unwrap();
        assert_eq!(e.convem_trocar(), ligado);
        assert_eq!(e.prioridade(t[0]), Some(8));
        if ligado {
            assert_eq!(e.trocar(), Some(t[0]));
            assert!((0..FATIA).any(|_| e.pulso()) || !ligado);
            assert_eq!(e.trocar(), Some(t[1]));
        }
        // Só o tempo passar não dá aumento.
        rodar(&mut e, t[0]);
        assert_eq!(e.esperar(vec![], false, Some(1)), Ok(None));
        rodar(&mut e, t[1]);
        assert!(!e.pulso());
    }
}

#[test]
fn varios_processadores() {
    let (mut e, p, t) = com_threads(3);
    e.ligar_processadores(2);
    let (_, o) = criar(&mut e, p, EVENTO);
    assert_eq!(e.trocar(), Some(t[0]));
    assert_eq!(e.avisos(), 0b10);
    e.no_processador(1);
    assert_eq!(e.trocar(), Some(t[1]));
    assert_eq!((e.avisos(), e.avisos()), (0, 0));
    // Encerrada de longe: o outro é avisado, e a memória dela só volta quando ele a larga.
    e.encerrar_thread(t[0], 1);
    assert_eq!(e.avisos(), 0b01);
    assert_eq!(e.recolher(), (vec![], vec![]));
    e.no_processador(0);
    assert!(!e.pode_seguir() && e.convem_trocar() && e.fisica() == Some(t[0]));
    assert_eq!(e.trocar(), Some(t[2]));
    assert_eq!(e.recolher(), (vec![(t[0], p)], vec![]));
    // Suspensa e retomada antes de o outro perceber: segue lá, sem entrar na fila.
    e.suspender(t[1]).unwrap();
    assert_eq!(e.avisos(), 0b10);
    e.retomar(t[1]).unwrap();
    assert_eq!(e.esperar(vec![o], false, None), Ok(None));
    assert_eq!(e.trocar(), None);
    e.no_processador(1);
    assert!(e.pode_seguir());
    // Afinidade: a acordada só serve ao processador 1, que está com prioridade igual.
    e.mudar_afinidade_da_thread(t[2], 0b10).unwrap();
    assert_eq!(e.mudar_afinidade(p, 0b100), Err(Erro::Parametro));
    e.mudar_evento(o, true).unwrap();
    e.avisos();
    e.no_processador(0);
    assert!(!e.convem_trocar());
    assert_eq!(e.trocar(), None);
    e.no_processador(1);
    (0..FATIA).for_each(|_| _ = e.pulso());
    assert_eq!(e.trocar(), Some(t[2]));
    assert_eq!(e.avisos(), 0b01);
    // Mudar a afinidade de quem roda o faz sair daqui.
    e.mudar_afinidade_da_thread(t[2], 0b01).unwrap();
    assert!(e.convem_trocar());
}

/// Nada se perde nem roda em dois lugares com quatro processadores e operações sorteadas.
#[test]
fn sorteio_com_processadores() {
    let mut x = 0x9e37_79b9u32;
    let mut sortear = move |n: u32| {
        (x, _) = ((x ^ x << 13) ^ (x ^ x << 13) >> 17, 0);
        x ^= x << 5;
        x % n
    };
    for _ in 0..100 {
        let (mut e, p, mut t) = com_threads(6);
        e.mudar_aumento_do_processo(p, false).unwrap();
        e.ligar_processadores(4);
        let o: Vec<Id> = [EVENTO, MUTEX, Tipo::Semaforo { atual: 1, maximo: 3 }].map(|t| criar(&mut e, p, t).1).into();
        for _ in 0..400 {
            e.no_processador(sortear(4) as usize);
            if e.convem_trocar() {
                e.trocar();
            }
            let alvo = t[sortear(t.len() as u32) as usize];
            let ob = o[sortear(3) as usize];
            match (sortear(12), e.atual()) {
                (0, _) => _ = e.pulso(),
                (1, _) => _ = e.suspender(alvo),
                (2 | 3, _) => _ = e.retomar(alvo),
                (4, _) => _ = e.mudar_evento(ob, true),
                (5, Some(a)) => _ = e.soltar_mutex(a, ob),
                (6, _) => _ = e.soltar_semaforo(ob, 1),
                (7 | 8, Some(_)) => {
                    if e.esperar(vec![ob], false, Some(u64::from(sortear(5)))) == Ok(None) {
                        e.trocar();
                    }
                }
                (9, _) if sortear(8) == 0 => e.encerrar_thread(alvo, 1),
                (10, _) if t.len() < 40 => t.push(e.criar_thread(p, sortear(5) as i32 - 2, false).map_or(0, |x| x.0)),
                (11, _) => _ = e.mudar_afinidade_da_thread(alvo, 1 + u64::from(sortear(15))),
                _ => {}
            }
            e.avisos();
            let mut rodam: Vec<Id> = (0..4).filter_map(|c| { e.no_processador(c); e.fisica() }).collect();
            let n = rodam.len();
            rodam.sort();
            rodam.dedup();
            assert_eq!(rodam.len(), n, "a mesma thread em dois processadores");
            if e.threads_do(p).is_empty() {
                break;
            }
        }
        e.encerrar_processo(p, 0);
        let mut mortas = 0;
        for c in 0..4 {
            e.no_processador(c);
            assert_eq!(e.trocar(), None);
            mortas += e.recolher().1.len();
        }
        assert_eq!(mortas, 1);
    }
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
    assert_eq!(e.esperar(vec![a, a], false, Some(0)), Ok(Some(TEMPO_ESGOTADO)));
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
    assert_eq!(e.criar(p, None, Tipo::Semaforo { atual: 2, maximo: 1 }, TUDO, false), Err(Erro::Parametro));
    let (_, s) = criar(&mut e, p, Tipo::Semaforo { atual: 1, maximo: 2 });
    assert_eq!(e.soltar_semaforo(s, 2), Err(Erro::Limite));
    assert_eq!(e.soltar_semaforo(s, 0), Err(Erro::Parametro));
    assert_eq!(e.soltar_semaforo(s, u32::MAX), Err(Erro::Limite));
    assert_eq!(e.soltar_semaforo(s, 1), Ok(1));
    assert_eq!(e.mudar_evento(s, true), Err(Erro::TipoErrado));
}

#[test]
fn temporizador_avisa_na_hora() {
    let (mut e, p, t) = com_threads(2);
    let (_, o) = criar(&mut e, p, Tipo::temporizador(false));
    rodar(&mut e, t[0]);
    e.armar(o, em_100_ns(3), 0).unwrap();
    assert_eq!(e.esperar(vec![o], false, None), Ok(None));
    e.avancar(2);
    assert!(e.esperando(t[0]));
    e.avancar(1);
    assert!(!e.esperando(t[0]));
    rodar(&mut e, t[0]);
    assert_eq!(e.resultado(t[0]), 0);
    // Automático: um sinal, uma espera.
    assert_eq!(e.esperar(vec![o], false, Some(0)), Ok(Some(TEMPO_ESGOTADO)));
    e.avancar(100);
    assert_eq!(e.esperar(vec![o], false, Some(0)), Ok(Some(TEMPO_ESGOTADO)));
    // Vence no mesmo pulso em que a espera acabaria: vale o sinal.
    e.armar(o, em_100_ns(2), 0).unwrap();
    assert_eq!(e.esperar(vec![o], false, Some(2)), Ok(None));
    e.avancar(2);
    rodar(&mut e, t[0]);
    assert_eq!(e.resultado(t[0]), 0);
}

#[test]
fn temporizador_periodico_nao_atrasa() {
    let (mut e, p, t) = com_threads(1);
    let (h, o) = criar(&mut e, p, Tipo::temporizador(false));
    rodar(&mut e, t[0]);
    // 20 ms não é múltiplo do pulso; em 10 s ainda são 500 sinais.
    e.armar(o, 200_000, 20).unwrap();
    let mut sinais = 0;
    for _ in 0..10_240 {
        e.avancar(1);
        sinais += u32::from(e.esperar(vec![o], false, Some(0)) == Ok(Some(0)));
    }
    assert_eq!(sinais, 500);
    // Períodos perdidos de uma vez valem um sinal só.
    e.avancar(10_240);
    assert_eq!(e.esperar(vec![o], false, Some(0)), Ok(Some(0)));
    assert_eq!(e.esperar(vec![o], false, Some(0)), Ok(Some(TEMPO_ESGOTADO)));
    e.cancelar_temporizador(o).unwrap();
    e.avancar(10_240);
    assert_eq!(e.esperar(vec![o], false, Some(0)), Ok(Some(TEMPO_ESGOTADO)));
    assert_eq!(e.armar(o, 0, u32::MAX), Err(Erro::Parametro));
    // Fechar um armado não deixa nada, mesmo com a hora no fim da conta.
    let vivos = e.objetos_vivos();
    e.armar(o, u64::MAX, 1).unwrap();
    e.fechar(p, h).unwrap();
    assert_eq!(e.objetos_vivos(), vivos - 1);
    e.avancar(1000);
}

#[test]
fn temporizador_em_espera_de_todos() {
    let (mut e, p, t) = com_threads(1);
    let (_, a) = criar(&mut e, p, Tipo::temporizador(true));
    let (_, b) = criar(&mut e, p, Tipo::temporizador(false));
    let (_, ev) = criar(&mut e, p, EVENTO);
    rodar(&mut e, t[0]);
    e.armar(a, em_100_ns(1), 0).unwrap();
    e.armar(b, em_100_ns(2), 0).unwrap();
    assert_eq!(e.esperar(vec![a, b], true, None), Ok(None));
    e.avancar(1);
    assert!(e.esperando(t[0]));
    e.avancar(1);
    assert!(!e.esperando(t[0]));
    assert_eq!(e.esperar(vec![a], false, Some(0)), Ok(Some(0)));
    assert_eq!(e.esperar(vec![b], false, Some(0)), Ok(Some(TEMPO_ESGOTADO)));
    assert_eq!(e.armar(ev, 0, 0), Err(Erro::TipoErrado));
    // Sem permissão, o erro é de permissão mesmo na espécie errada.
    for (acesso, erro) in [(1, Erro::AcessoNegado), (2, Erro::TipoErrado)] {
        assert_eq!(e.conferir(ev, acesso, Operacao::ArmarTemporizador), Err(erro));
        assert_eq!(e.conferir(ev, acesso, Operacao::CancelarTemporizador), Err(erro));
    }
    assert_eq!(e.cancelar_temporizador(ev), Err(Erro::TipoErrado));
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
    let (h, existia) = e.criar(p, nome(), EVENTO, TUDO, false).unwrap();
    let (g, existia2) = e.criar(q, nome(), Tipo::Evento { sinal: true, manual: true }, TUDO, false).unwrap();
    assert!(!existia && existia2 && h == 4);
    assert_eq!(e.objeto(p, h), e.objeto(q, g));
    assert_eq!(e.criar(q, nome(), MUTEX, TUDO, false), Err(Erro::TipoErrado));
    for ruim in [0, 1, 3, 5, 8, u32::MAX] {
        assert_eq!(e.objeto(p, ruim), Err(Erro::HandleInvalido));
    }
    e.fechar(p, h).unwrap();
    assert_eq!(e.fechar(p, h), Err(Erro::HandleInvalido));
    // Fechado o último handle, o nome fica livre para outro tipo.
    e.fechar(q, g).unwrap();
    assert!(!e.criar(q, nome(), MUTEX, TUDO, false).unwrap().1);
    for _ in 0..MAXIMO_HANDLES {
        e.criar(p, None, EVENTO, TUDO, false).unwrap();
    }
    assert_eq!(e.criar(p, None, EVENTO, TUDO, false), Err(Erro::Limite));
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
    let x = e.criar_thread(q, 0, true).unwrap().0;
    let y = e.criar_thread(q, 0, true).unwrap().0;
    let alvo = e.objeto(p, h).unwrap();
    let (_, m) = criar(&mut e, q, MUTEX);
    rodar(&mut e, y);
    assert_eq!(e.esperar(vec![m], false, None), Ok(Some(0)));
    rodar(&mut e, x);
    assert_eq!(e.esperar(vec![m], false, None), Ok(None));
    rodar(&mut e, t[0]);
    assert_eq!(e.esperar(vec![alvo], false, None), Ok(None));
    e.encerrar_processo(q, 0xc000_0005);
    assert_eq!(e.trocar(), Some(t[0]));
    assert_eq!(e.tipo(alvo), Some(&Tipo::Processo { id: q, codigo: Some(0xc000_0005), classe: Classe::Normal }));
    let (th, pr) = e.recolher();
    assert_eq!((th.len(), pr), (2, vec![(q, 0xc000_0005)]));
    assert!(e.tipo(m).is_none(), "o mutex do processo morto deveria sumir");
    e.encerrar_processo(q, 0);
    assert_eq!(e.criar_thread(q, 0, false), Err(Erro::NaoEncontrado));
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
            .map(|t| e.criar(p, None, t, TUDO, false).unwrap().0)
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
                (6, _) => { let _ = e.criar_thread(p, sortear(5) as i32 - 2, false); }
                (7, _) if sortear(10) == 0 => e.encerrar_thread(atual, 1),
                (8, _) if sortear(20) == 0 => {
                    let _ = e.fechar(p, h);
                    hs.push(e.criar(p, None, MUTEX, TUDO, false).map_or(4, |x| x.0));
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
        b.iter().filter_map(|b| t.byte(*b)).filter(|k| !k.solta).filter_map(|k| k.letra).collect()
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
    assert_eq!(t.byte(0x48), Some(Tecla { codigo: 0xc8, solta: false, acento: None, letra: None }));
    assert_eq!(t.byte(0x9e).unwrap().numero(), 0x61_0001_1e61);
}

#[test]
fn travas_e_teclado_numerico() {
    let mut t = Teclado::default();
    let mut letras = |b: &[u8]| -> String {
        b.iter().filter_map(|b| t.byte(*b)).filter(|k| !k.solta).filter_map(|k| k.letra).collect()
    };
    let numeros: Vec<u8> = (0x47..=0x53).collect();
    assert_eq!(letras(&numeros), "-+");
    // Segurar a trava não a liga e desliga.
    assert_eq!(letras(&[0x45, 0x45, 0x45, 0xc5]), "");
    assert_eq!(letras(&numeros), "789-456+1230.");
    // Shift volta às setas; as setas de verdade nunca dão número.
    assert_eq!(letras(&[0x2a, 0x47, 0xaa, 0x47, 0xe0, 0x47]), "7");
    t.mudar_disposicao(Disposicao::Brasileira);
    assert_eq!(t.byte(0x53).unwrap().letra, Some(','));
    assert_eq!(t.travas(), Travas { rolagem: false, numerica: true, maiusculas: false });
    let _ = [0x46, 0xc6, 0x3a, 0xba].map(|b| t.byte(b));
    assert_eq!((t.travas().bits(), t.travas().bits_usb()), (7, 7));
    let _ = [0x45, 0xc5].map(|b| t.byte(b));
    assert_eq!((t.travas().bits(), t.travas().bits_usb()), (5, 6));
}

#[test]
fn luzes_do_teclado() {
    let (nada, num) = (Travas::default(), Travas { numerica: true, ..Default::default() });
    let duas = Travas { maiusculas: true, ..num };
    let mut l = Luzes::default();
    assert_eq!(l.acertar(nada), None);
    assert_eq!(l.acertar(num), Some(0xed));
    // Teclas no meio da conversa não são respostas, e um pedido novo espera a vez.
    assert_eq!((l.resposta(0x1e, num), l.acertar(num)), (None, None));
    assert_eq!(l.resposta(0xfe, num), Some(0xed));
    assert_eq!(l.resposta(0xfa, num), Some(2));
    assert_eq!(l.resposta(0xfe, duas), Some(2));
    // A trava mudou no meio: começa de novo.
    assert_eq!([0xfa, 0xfa, 0xfa].map(|b| l.resposta(b, duas)), [Some(0xed), Some(6), None]);
    assert_eq!((l.acertar(duas), l.resposta(0xfa, duas)), (None, None));
    // Teclado sem luzes: desiste, sem insistir para sempre.
    assert_eq!(l.acertar(nada), Some(0xed));
    assert_eq!([0xfe; 4].map(|b| l.resposta(b, nada)), [Some(0xed), Some(0xed), Some(0xed), None]);
    assert_eq!(l.acertar(nada), None);
}

#[test]
fn teclado_brasileiro() {
    let mut t = Teclado::default();
    assert_eq!(t.mudar_disposicao(Disposicao::Brasileira), Disposicao::Americana);
    let mut letras = |b: &[u8]| -> String {
        b.iter().filter_map(|b| t.byte(*b)).filter(|k| !k.solta).flat_map(|k| k.acento.into_iter().chain(k.letra)).collect()
    };
    // Soltar o acento, ou a tecla anterior, não o perde.
    assert_eq!(letras(&[0x1e, 0x27, 0x28, 0x9e, 0xa8, 0x1e, 0x18]), "ação");
    assert_eq!(letras(&[0x3a, 0xba, 0x27, 0x1a, 0x12, 0x3a, 0xba]), "ÇÉ");
    // Sem combinação, os dois aparecem; espaço dá só o acento.
    assert_eq!(letras(&[0x1a, 0x14, 0x1a, 0x39, 0x1a, 0x1a, 0x1e]), "´t´´´a");
    assert_eq!(letras(&[0x73, 0x2a, 0x73, 0x07, 0xaa, 0x16, 0x7e, 0x56]), "/?ü.\\");
    assert_eq!(letras(&[0xe0, 0x38, 0x2e, 0x03, 0x1f, 0xe0, 0x1c, 0xe0, 0x35, 0xe0, 0xb8, 0x03, 0xe0, 0x35]), "₢²2/");
    let mut t = Teclado::default();
    // Na americana, o Alt da direita não muda as letras.
    assert_eq!([0xe0, 0x38, 0x03].map(|b| t.byte(b))[2].unwrap().letra, Some('2'));
    t.mudar_disposicao(Disposicao::Brasileira);
    t.byte(0x1a);
    // Trocar a disposição esquece o acento.
    t.mudar_disposicao(Disposicao::Brasileira);
    assert_eq!(t.byte(0x1e).unwrap().acento, None);
    let k = Tecla { codigo: 0x14, solta: false, acento: Some('´'), letra: Some('₢') };
    assert_eq!(k.numero(), 0x20a2_b400_1400);
}

#[test]
fn mouse() {
    let mut m = Mouse::default();
    assert_eq!(m.byte(0), None);
    assert_eq!([0x09, 5, 3].map(|b| m.byte(b))[2], Some(Movimento { x: 5, y: -3, botoes: 1, roda: 0 }));
    assert_eq!([0x38, 0xff, 0xfe].map(|b| m.byte(b))[2], Some(Movimento { x: -1, y: 2, botoes: 0, roda: 0 }));
    assert_eq!([0x48, 9, 0].map(|b| m.byte(b))[2], Some(Movimento { x: 0, y: 0, botoes: 0, roda: 0 }));
    // Com roda, são quatro bytes; para o lado da pessoa é negativo.
    let mut r = Mouse::novo(true);
    assert_eq!([0x08, 1, 0, 1].map(|b| r.byte(b))[3], Some(Movimento { x: 1, y: 0, botoes: 0, roda: -1 }));
    assert_eq!([0x08, 0, 0, 0xff].map(|b| r.byte(b))[3], Some(Movimento { x: 0, y: 0, botoes: 0, roda: 1 }));
    let mut p = Ponteiro::default();
    p.mover(Movimento { x: -5, y: 700, botoes: 2, roda: 3 }, 800, 600);
    assert_eq!((p.x, p.y, p.botoes, p.roda), (0, 599, 2, 3));
}

#[test]
fn toque() {
    let mut t = TelaDeToque::nova([(0, 0x7fff); 2], 800, 600);
    let mut mandar = |avisos: &[(u16, u16, u32)]| {
        let mut v = vec![];
        avisos.iter().for_each(|a| t.aviso(a.0, a.1, a.2, |x| v.push(x)));
        v
    };
    const FIM: (u16, u16, u32) = (0, 0, 0);
    let um = |dedo, fase, x, y| Toque { dedo, fase, x, y };
    // Nada sai antes do fim do conjunto.
    assert!(mandar(&[(3, 0x2f, 0), (3, 0x39, 5), (3, 0x35, 0x4000), (3, 0x36, 0x7fff)]).is_empty());
    assert_eq!(mandar(&[FIM, FIM]), [um(0, Fase::Baixou, 400, 599)]);
    // Dois dedos no mesmo conjunto.
    let v = mandar(&[(3, 0x36, 0), (3, 0x2f, 1), (3, 0x39, 6), (3, 0x35, 0), (3, 0x36, 0), FIM]);
    assert_eq!(v, [um(0, Fase::Moveu, 400, 0), um(1, Fase::Baixou, 0, 0)]);
    // Contato trocado sem aviso de que o anterior subiu.
    assert_eq!(mandar(&[(3, 0x39, 7), FIM]), [um(1, Fase::Subiu, 0, 0), um(1, Fase::Baixou, 0, 0)]);
    // Posição que não acompanhamos, tecla e valor fora da faixa não estragam nada.
    let v = mandar(&[(3, 0x2f, 99), (3, 0x39, 8), (1, 0x14a, 1), (3, 0x2f, 0), (3, 0x35, 0xffff_0000), FIM]);
    assert_eq!(v, [um(0, Fase::Moveu, 0, 0)]);
    let v = mandar(&[(3, 0x39, u32::MAX), (3, 0x2f, 1), (3, 0x39, u32::MAX), FIM, FIM]);
    assert_eq!(v, [um(0, Fase::Subiu, 0, 0), um(1, Fase::Subiu, 0, 0)]);
    assert_eq!(um(3, Fase::Subiu, 5, 6).numero(), 0x203_0006_0005);
}

#[test]
fn quem_viu_o_dedo_baixar_o_ve_subir() {
    let mut s = 7u64;
    let mut sorte = move |n: u64| {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (s >> 33) % n
    };
    let (mut f, mut contados, mut maior) = (FilaDeToques::default(), 0, 0);
    let (mut na_tela, mut vistos) = ([false; DEDOS], [false; DEDOS]);
    let (mut lidos, mut perdeu) = (0, false);
    for i in 0..200_000u32 {
        // Em ondas: ora ninguém lê, ora só se lê.
        if i / 1000 % 2 == 0 {
            let d = sorte(DEDOS as u64) as usize;
            let fase = if !na_tela[d] { Fase::Baixou } else if sorte(3) == 0 { Fase::Moveu } else { Fase::Subiu };
            na_tela[d] = fase != Fase::Subiu;
            let entrou = f.por(Toque { dedo: d as u8, fase, x: i, y: 0 });
            contados += usize::from(entrou);
            perdeu |= !entrou && fase == Fase::Baixou;
            maior = maior.max(contados);
        } else if let Some(t) = f.tirar() {
            contados -= 1;
            lidos += 1;
            let d = usize::from(t.dedo);
            assert_eq!(vistos[d], t.fase != Fase::Baixou, "{t:?}");
            vistos[d] = t.fase != Fase::Subiu;
        }
    }
    assert!(perdeu && lidos > 10_000 && maior <= FilaDeToques::CABEM, "{lidos} {maior}");
    while f.tirar().is_some() {
        contados -= 1;
    }
    assert_eq!(contados, 0);
    assert!(!f.por(Toque { dedo: 99, fase: Fase::Baixou, x: 0, y: 0 }));
}

// --- D01 ---

#[derive(Default)]
struct Barramento(std::collections::HashMap<(u8, u8, u8, u16), u32>);
impl pci::Acesso for Barramento {
    fn ler(&mut self, l: pci::Lugar, p: u16) -> u32 {
        let ausente = if p == 0 { u32::MAX } else { 0 };
        *self.0.get(&(l.barramento, l.dispositivo, l.funcao, p)).unwrap_or(&ausente)
    }
    fn gravar(&mut self, _: pci::Lugar, _: u16, _: u32) {}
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
    pci::enumerar(&mut b, 0, (0, 255), |_, f| v.push((f.lugar.barramento, f.lugar.dispositivo, f.lugar.funcao, f.modelo, f.classe)));
    assert_eq!(v, [
        (0, 0, 0, 0x1111, [6, 0, 0]), (0, 3, 0, 0x3333, [6, 4, 0]),
        (0, 3, 5, 0x4444, [12, 3, 0x30]), (200, 1, 0, 0x5555, [1, 0, 0]),
    ]);
    let l = pci::Lugar { segmento: 0, barramento: 0, dispositivo: 0, funcao: 0 };
    b.0.extend([((0, 0, 0, 4), 1 << 20), ((0, 0, 0, 0x34), 0x40), ((0, 0, 0, 0x40), 0x4009)]);
    assert_eq!(pci::capacidades(&mut b, l).count(), 48);
    b.0.extend([((0, 0, 0, 0x10), 0xe000_000c), ((0, 0, 0, 0x14), 2), ((0, 0, 0, 0x18), 0x1001)]);
    assert_eq!(pci::regiao(&mut b, l, 0), Some(0x2_e000_0000));
    assert_eq!((pci::regiao(&mut b, l, 2), pci::regiao(&mut b, l, 3), pci::regiao(&mut b, l, 9)), (None, None, None));

    // Área estendida: ausente (zeros), com número de série e em círculo.
    assert_eq!(pci::estendidas(&mut b, l).count(), 0);
    b.0.extend([((0, 0, 0, 0x100), 0x1401_0001), ((0, 0, 0, 0x140), 0x0001_0003)]);
    b.0.extend([((0, 0, 0, 0x144), 0xff12_3456), ((0, 0, 0, 0x148), 0x5254_00ff)]);
    assert_eq!(pci::estendidas(&mut b, l).collect::<Vec<_>>(), [(0x100, 1), (0x140, 3)]);
    assert_eq!(pci::numero_de_serie(&mut b, l), Some([0x52, 0x54, 0, 0xff, 0xff, 0x12, 0x34, 0x56]));
    b.0.insert((0, 0, 0, 0x140), 0x1001_0002);
    assert_eq!(pci::estendidas(&mut b, l).count(), 64);
}

#[test]
fn pci_com_mais_de_um_comeco() {
    let mut b = Barramento::default();
    for (n, id) in [(0, 1), (0x40, 2), (0x41, 3), (0x90, 4)] {
        b.0.insert((n, 1, 0, 0), id << 16 | 0x8086);
        b.0.insert((n, 1, 0, 8), 0x0100_0000);
    }
    // O 0x40 leva ao 0x41, que não pode aparecer duas vezes.
    b.0.extend([((0x40, 1, 0, 12), 1 << 16), ((0x40, 1, 0, 0x18), 0x41 << 8)]);
    let mut achar = |faixa| {
        let mut v = vec![];
        pci::enumerar(&mut b, 7, faixa, |_, f| v.push((f.lugar.segmento, f.lugar.barramento, f.modelo)));
        v
    };
    assert_eq!(achar((0, 255)), [(7, 0, 1), (7, 0x40, 2), (7, 0x41, 3), (7, 0x90, 4)]);
    assert_eq!(achar((0x40, 0x40)), [(7, 0x40, 2)]);
    assert_eq!(achar((0x80, 255)), [(7, 0x90, 4)]);
}

#[test]
fn acpi_diz_onde_esta_a_configuracao() {
    let mut t = vec![0u8; 44 + 3 * 16 + 5];
    t[..4].copy_from_slice(b"MCFG");
    for (i, (base, segmento, primeiro, ultimo)) in [(0xe000_0000u64, 0u16, 0, 255), (0xd000_0001, 1, 0, 1), (0x40_0000_0000, 2, 0x40, 0x7f)].into_iter().enumerate() {
        let i = &mut t[44 + i * 16..][..16];
        i[..8].copy_from_slice(&base.to_le_bytes());
        i[8..10].copy_from_slice(&segmento.to_le_bytes());
        (i[10], i[11]) = (primeiro, ultimo);
    }
    assert_eq!(acpi::configuracoes(&t), None, "a soma não fecha");
    t[9] = 0u8.wrapping_sub(t.iter().fold(0, |s, b| s.wrapping_add(*b)));
    let v: Vec<_> = acpi::configuracoes(&t).unwrap().into_iter().flatten().collect();
    // A do meio não começa em 1 MB redondo.
    assert_eq!(v, [
        acpi::Configuracao { base: 0xe000_0000, segmento: 0, primeiro: 0, ultimo: 255 },
        acpi::Configuracao { base: 0x40_0000_0000, segmento: 2, primeiro: 0x40, ultimo: 0x7f },
    ]);
}

// --- comportamentos medidos no Windows ---

#[test]
fn pulsar_e_sinalizar_com_espera() {
    let (mut e, p, t) = com_threads(3);
    let (_, a) = criar(&mut e, p, Tipo::Evento { sinal: false, manual: true });
    let (_, b) = criar(&mut e, p, EVENTO);
    rodar(&mut e, t[0]);
    assert_eq!(e.esperar(vec![a], false, None), Ok(None));
    rodar(&mut e, t[1]);
    assert_eq!(e.esperar(vec![a, b], true, None), Ok(None));
    e.mudar_evento(b, true).unwrap();
    rodar(&mut e, t[2]);
    // O pulso acorda quem espera um só; quem espera todos chega tarde.
    e.pulsar_evento(a).unwrap();
    assert!(!e.esperando(t[0]) && e.esperando(t[1]));
    assert_eq!(e.tipo(a), Some(&Tipo::Evento { sinal: false, manual: true }));
    // Quem sinaliza e espera recebe antes de quem espera por todos.
    assert_eq!(e.sinalizar_e_esperar(a, b, Some(0)), Ok(Some(0)));
    assert!(e.esperando(t[1]));
    e.mudar_evento(b, true).unwrap();
    assert!(!e.esperando(t[1]));
    let (_, m) = criar(&mut e, p, MUTEX);
    assert_eq!(e.sinalizar_e_esperar(m, a, None), Err(Erro::NaoEDono));
}

#[test]
fn suspender_e_retomar() {
    let (mut e, p, t) = com_threads(2);
    let (_, o) = criar(&mut e, p, EVENTO);
    rodar(&mut e, t[0]);
    assert_eq!(e.esperar(vec![o], false, None), Ok(None));
    rodar(&mut e, t[1]);
    assert_eq!((e.suspender(t[0]), e.suspender(t[0])), (Ok(0), Ok(1)));
    // O sinal fica guardado, pois a suspensa não está na fila.
    e.mudar_evento(o, true).unwrap();
    assert!(e.esperando(t[0]));
    assert_eq!((e.retomar(t[0]), e.retomar(t[0]), e.retomar(t[0])), (Ok(2), Ok(1), Ok(0)));
    assert!(!e.esperando(t[0]));
    assert_eq!(e.tipo(o), Some(&EVENTO));
    e.encerrar_thread(t[0], 0);
    assert_eq!((e.suspender(t[0]), e.retomar(t[0])), (Err(Erro::Terminou), Ok(0)));
}

#[test]
fn jobs() {
    let (mut e, eu, _) = com_threads(1);
    let limites = Limites { ativos: Some(2), matar_ao_fechar: true, ..Limites::default() };
    let (h, j) = criar(&mut e, eu, Tipo::Job(Job::default()));
    e.mudar_limites(j, limites).unwrap();
    let filho = |e: &mut Estado| {
        let (p, h) = e.criar_processo(Some(eu)).unwrap();
        e.criar_thread(p, 0, false).unwrap();
        (p, e.objeto(eu, h).unwrap())
    };
    let ((a, oa), (b, _), (c, _)) = (filho(&mut e), filho(&mut e), filho(&mut e));
    assert_eq!((e.associar(j, a), e.associar(j, a), e.associar(j, b)), (Ok(()), Ok(()), Ok(())));
    assert_eq!(e.associar(j, c), Err(Erro::Cota));
    let (n, _) = filho(&mut e);
    assert_eq!(e.herdar_job(n, a, false), Err(Erro::Cota));
    assert_eq!(e.herdar_job(n, a, true), Err(Erro::Terminou));
    e.encerrar_processo(b, 3);
    assert_eq!(e.job(j).map(|j| (j.ativos, j.total)), Ok((1, 2)));
    e.fechar(eu, h).unwrap();
    assert!(matches!(e.tipo(oa), Some(Tipo::Processo { codigo: Some(0), .. })));
    assert!(!e.no_job(c, None) && !e.threads_do(c).is_empty());
}

/// Porta com `maximo` threads trabalhando.
fn porta(e: &mut Estado, dono: Id, maximo: u32) -> (u32, Id) {
    criar(e, dono, Tipo::porta_de_conclusao(maximo))
}
fn aviso_de(n: u64) -> Conclusao {
    Conclusao { chave: n, bytes: 0, erro: 0, onde: 0 }
}

#[test]
fn porta_de_conclusao() {
    let (mut e, p, t) = com_threads(3);
    let (h, o) = porta(&mut e, p, 1);
    assert_eq!(e.para_porta(p, h), Ok(o));
    assert_eq!(e.para(p, h, Operacao::Esperar), Err(Erro::TipoErrado));
    // As três esperam; a última a chegar é a primeira a ser atendida.
    for i in 0..3 {
        rodar(&mut e, t[i]);
        assert_eq!(e.esperar_conclusoes(o, 2, None), Ok(None));
    }
    (1..=5).for_each(|n| e.postar(o, aviso_de(n)).unwrap());
    // Só uma pode trabalhar por vez, e ela leva o que havia quando acordou.
    assert_eq!(t.iter().map(|t| e.esperando(*t)).collect::<Vec<_>>(), [true, true, false]);
    assert_eq!(e.pegar_conclusoes(t[2]), [aviso_de(1)]);
    // Ela dorme em outra coisa: a vaga é de outra.
    let (_, ev) = criar(&mut e, p, EVENTO);
    rodar(&mut e, t[2]);
    assert_eq!(e.esperar([ev].into(), false, None), Ok(None));
    assert_eq!((e.esperando(t[0]), e.esperando(t[1])), (true, false));
    assert_eq!(e.pegar_conclusoes(t[1]), [aviso_de(2), aviso_de(3)]);
    // Quem volta a pedir recebe na hora.
    rodar(&mut e, t[1]);
    assert_eq!(e.esperar_conclusoes(o, 8, None), Ok(Some(0)));
    assert_eq!(e.pegar_conclusoes(t[1]), [aviso_de(4), aviso_de(5)]);
    assert_eq!(e.esperar_conclusoes(o, 1, Some(0)), Ok(Some(TEMPO_ESGOTADO)));
    assert_eq!(e.esperar_conclusoes(o, 0, None), Err(Erro::Parametro));
    // Fechar acorda quem ainda esperava.
    e.fechar(p, h).unwrap();
    assert!(!e.esperando(t[0]));
    assert_eq!(e.resultado(t[0]), ABANDONADO);
}

#[test]
fn porta_cheia() {
    let (mut e, p, _) = com_threads(1);
    let (_, o) = porta(&mut e, p, 0);
    (0..MAXIMO_CONCLUSOES).for_each(|n| e.postar(o, aviso_de(n as u64)).unwrap());
    assert_eq!(e.postar(o, aviso_de(0)), Err(Erro::Limite));
}

/// Mensagem e processo de tudo o que há na porta.
fn chegaram(e: &mut Estado, t: Id, o: Id) -> Vec<(u64, u32, Id)> {
    rodar(e, t);
    if e.esperar_conclusoes(o, 100, Some(0)) != Ok(Some(0)) {
        return Vec::new();
    }
    e.pegar_conclusoes(t).iter().map(|c| (c.chave, c.bytes, c.onde as Id)).collect()
}

#[test]
fn avisos_e_limites_de_job() {
    let (mut e, eu, t) = com_threads(1);
    let (_, o) = porta(&mut e, eu, 0);
    let ((hf, fora), (_, dentro)) = (criar(&mut e, eu, Tipo::Job(Job::default())), criar(&mut e, eu, Tipo::Job(Job::default())));
    let filho = |e: &mut Estado| {
        let p = e.criar_processo(Some(eu)).unwrap().0;
        (p, e.criar_thread(p, 0, false).unwrap().0)
    };
    let ((a, ta), (b, _)) = (filho(&mut e), filho(&mut e));
    e.associar(fora, a).unwrap();
    // Ligar depois conta quem já estava lá; duas vezes, não pode.
    assert_eq!((e.ligar_porta(fora, o, 1), e.ligar_porta(fora, o, 1)), (Ok(()), Err(Erro::Parametro)));
    e.ligar_porta(dentro, o, 2).unwrap();
    e.associar(dentro, a).unwrap();
    e.associar(dentro, b).unwrap();
    assert_eq!(chegaram(&mut e, t[0], o), [(1, 6, a), (2, 6, a), (2, 6, b), (1, 6, b)]);

    // Vale o limite mais apertado, e cada processo só gera um aviso.
    let mem = |n| Limites { memoria_do_processo: Some(n), ..Limites::default() };
    assert_eq!(e.mudar_limites(fora, mem(0)), Err(Erro::Parametro));
    e.mudar_limites(fora, mem(100)).unwrap();
    e.mudar_limites(dentro, mem(50)).unwrap();
    e.efetivou(a, 40);
    assert_eq!((e.pode_efetivar(a, 10), e.pode_efetivar(a, 11), e.pode_efetivar(a, 11)), (Ok(()), Err(Erro::SemMemoria), Err(Erro::SemMemoria)));
    assert_eq!(chegaram(&mut e, t[0], o), [(2, 9, a)]);
    e.mudar_limites(dentro, Limites::default()).unwrap();
    e.mudar_limites(fora, Limites { memoria_do_job: Some(60), ..Limites::default() }).unwrap();
    e.efetivou(b, 15);
    assert_eq!((e.pode_efetivar(b, 5), e.pode_efetivar(b, 6)), (Ok(()), Err(Erro::SemMemoria)));
    assert_eq!(chegaram(&mut e, t[0], o), [(1, 10, b)]);
    assert_eq!(e.job(fora).unwrap().picos, [40, 55]);

    // Tempo: só conta quem roda, e o do job a partir de quando o limite foi dado.
    rodar(&mut e, ta);
    e.gastar(30);
    let tempo = Limites { tempo_do_job: Some(20), avisar_no_fim: true, ..Limites::default() };
    e.mudar_limites(fora, tempo).unwrap();
    e.gastar(19);
    assert!(e.vivo(a));
    e.gastar(1);
    e.gastar(50);
    assert_eq!(chegaram(&mut e, t[0], o), [(1, 1, 0)]);
    e.mudar_limites(dentro, Limites { tempo_do_processo: Some(110), ..Limites::default() }).unwrap();
    rodar(&mut e, ta);
    e.gastar(10);
    assert_eq!(chegaram(&mut e, t[0], o), [(2, 2, a)]);
    assert_eq!((e.job(dentro).unwrap().terminados, e.job(fora).unwrap().tempo), (1, 110));

    // O job inteiro encerrado só avisa que ficou vazio; o que perdeu os handles se cala.
    e.terminar_job(dentro, 9).unwrap();
    assert_eq!(chegaram(&mut e, t[0], o), [(2, 4, 0), (1, 4, 0)]);
    let (c, _) = filho(&mut e);
    e.associar(fora, c).unwrap();
    e.fechar(eu, hf).unwrap();
    assert_eq!(chegaram(&mut e, t[0], o), [(1, 6, c)]);
    e.encerrar_processo(c, 0);
    assert_eq!(chegaram(&mut e, t[0], o), []);
}

/// O aviso de job vazio é um só: enquanto espera na porta, os seguintes se juntam nele, que volta
/// ao fim da fila quando é lido.
#[test]
fn aviso_de_vazio_nao_se_repete() {
    let (mut e, eu, t) = com_threads(1);
    let (_, o) = porta(&mut e, eu, 0);
    let (_, j) = criar(&mut e, eu, Tipo::Job(Job::default()));
    e.ligar_porta(j, o, 1).unwrap();
    let p: Vec<Id> = (0..3).map(|_| e.criar_processo(Some(eu)).unwrap().0).collect();
    for p in &p {
        e.associar(j, *p).unwrap();
        e.encerrar_processo(*p, 0);
    }
    let [a, b, c] = p[..] else { unreachable!() };
    assert_eq!(chegaram(&mut e, t[0], o), [(1, 6, a), (1, 7, a), (1, 4, 0), (1, 6, b), (1, 7, b), (1, 6, c), (1, 7, c)]);
    assert_eq!(chegaram(&mut e, t[0], o), [(1, 4, 0)]);
    assert_eq!(chegaram(&mut e, t[0], o), []);
}

/// Quem entra em um job que assim passa do limite de memória é avisado, e fica.
#[test]
fn entrar_acima_do_limite() {
    let (mut e, eu, t) = com_threads(1);
    let (_, o) = porta(&mut e, eu, 0);
    let ((_, fora), (_, dentro)) = (criar(&mut e, eu, Tipo::Job(Job::default())), criar(&mut e, eu, Tipo::Job(Job::default())));
    let p = [0; 2].map(|_| e.criar_processo(Some(eu)).unwrap().0);
    e.efetivou(p[0], 10);
    e.efetivou(p[1], 100);
    e.ligar_porta(fora, o, 1).unwrap();
    e.ligar_porta(dentro, o, 2).unwrap();
    e.associar(fora, p[0]).unwrap();
    e.associar(dentro, p[0]).unwrap();
    let mem = |n| Limites { memoria_do_job: Some(n), ..Limites::default() };
    e.mudar_limites(fora, mem(50)).unwrap();
    e.mudar_limites(dentro, mem(50)).unwrap();
    chegaram(&mut e, t[0], o);
    e.associar(dentro, p[1]).unwrap();
    assert_eq!(chegaram(&mut e, t[0], o), [(2, 6, p[1]), (1, 6, p[1]), (2, 10, p[1])]);
    // Já avisou: a recusa seguinte é calada, até ele entrar em outro job.
    assert_eq!(e.pode_efetivar(p[1], 1), Err(Erro::SemMemoria));
    assert_eq!(chegaram(&mut e, t[0], o), []);
    let (_, outro) = criar(&mut e, eu, Tipo::Job(Job::default()));
    e.associar(outro, p[1]).unwrap();
    assert_eq!((e.pode_efetivar(p[1], 1), e.pode_efetivar(p[1], 1)), (Err(Erro::SemMemoria), Err(Erro::SemMemoria)));
    assert_eq!(chegaram(&mut e, t[0], o), [(2, 10, p[1])]);
}

#[test]
fn variaveis_por_thread() {
    let (mut l, mut a, mut b) = (Lugares::novo(), Bloco::novo(), Bloco::novo());
    assert_eq!((l.pegar(), l.pegar(), l.soltar(0), l.soltar(0), l.pegar()), (Some(0), Some(1), true, false, Some(0)));
    assert!(a.por(&l, 0, 7) && b.por(&l, 0, 8));
    assert_eq!((a.ler(&l, 0), b.ler(&l, 0), a.ler(&l, 1)), (Some(7), Some(8), Some(0)));
    // Quem pega o lugar de novo não vê o que ficou, em nenhuma thread.
    assert_eq!((l.soltar(0), l.pegar()), (true, Some(0)));
    assert_eq!((a.ler(&l, 0), b.ler(&l, 0)), (Some(0), Some(0)));
    assert_eq!((a.ler(&l, LUGARES), a.por(&l, LUGARES, 1)), (None, false));
    // O que foi posto com o lugar livre some só para quem o pediu.
    assert!(l.soltar(0) && a.por(&l, 0, 11) && b.por(&l, 0, 22));
    let n = l.pegar().unwrap();
    a.zerar(n);
    assert_eq!((n, a.ler(&l, 0), b.ler(&l, 0)), (0, Some(0), Some(22)));
    (2..LUGARES).for_each(|n| assert_eq!(l.pegar(), Some(n)));
    assert_eq!(l.pegar(), None);
}
