//! Sessões (spec S05): nomes separados e fim de todos os programas de uma só vez.

use basculante_comum::estado::{Erro, Estado, Id, Tipo};
use basculante_comum::seguranca::*;

const EVENTO: Tipo = Tipo::Evento { sinal: false, manual: false };

fn ficha(conta: u32, sessao: u16) -> Ficha {
    let eu = Sid::novo(5, &[21, 1, 2, 3, conta]);
    let tudo = Regra { tipo: PERMITE, sinais: 0, acesso: 0x1000_0000, quem: eu.clone() };
    Ficha {
        usuario: eu.clone(), dono: eu.clone(), grupo: eu, grupos: vec![], integridade: 0x2000, sessao,
        privilegios: 0, privilegios_que_tem: 0, permissoes: Some(vec![tudo]), ..Ficha::sistema()
    }
}

/// Um processo que está rodando, para que as conferências valham.
fn processo(e: &mut Estado, f: Ficha) -> Id {
    let p = e.criar_processo(None).unwrap().0;
    e.dar_ficha(p, f).unwrap();
    e.criar_thread(p, 0, false).unwrap();
    p
}

#[test]
fn cada_sessao_tem_seus_nomes() {
    let mut e = Estado::default();
    let sistema = processo(&mut e, Ficha::sistema());
    let (a, b) = (e.nova_sessao(sistema).unwrap(), e.nova_sessao(sistema).unwrap());
    assert!(a != 0 && a != b);
    let (um, dois) = (processo(&mut e, ficha(1001, a)), processo(&mut e, ficha(1002, b)));
    let mut criar = |p, n: &str| e.criar(p, Some(n.into()), EVENTO, 0x1f_0003, false).unwrap().1;
    assert!(!criar(um, "x"));
    assert!(!criar(dois, "x"), "o mesmo nome, em outra sessão, é outro objeto");
    assert!(criar(um, "Local\\x"));
    assert!(!criar(um, "Global\\x"));
    assert!(!criar(um, "local\\x"), "os prefixos distinguem maiúsculas");
    // Na sessão zero os dois prefixos dão no mesmo.
    assert!(!criar(sistema, "s"));
    assert!(criar(sistema, "Global\\s") && criar(sistema, "Local\\s"));
    // O nome é achado, mas o dono do objeto só deixa a si mesmo.
    assert_eq!(e.abrir_nome(dois, "Global\\x", &EVENTO, 2, false), Err(Erro::AcessoNegado));
    assert_eq!(e.abrir_nome(um, "s", &EVENTO, 2, false), Err(Erro::NaoEncontrado));
    assert!(e.abrir_nome(um, "Global\\x", &EVENTO, 2, false).is_ok());
}

#[test]
fn sair_encerra_so_a_propria_sessao() {
    let mut e = Estado::default();
    let sistema = processo(&mut e, Ficha::sistema());
    let (a, b) = (e.nova_sessao(sistema).unwrap(), e.nova_sessao(sistema).unwrap());
    let um = [0; 3].map(|_| processo(&mut e, ficha(1001, a)));
    let dois = processo(&mut e, ficha(1002, b));
    assert_eq!(e.nova_sessao(dois), Err(Erro::FaltaPrivilegio));
    assert_eq!(e.encerrar_sessao(dois, a, 1), Err(Erro::FaltaPrivilegio));
    assert_eq!(e.encerrar_sessao(sistema, 0, 1), Err(Erro::Parametro));
    assert_eq!(e.encerrar_sessao(um[0], a, 1), Ok(3));
    assert!(um.iter().all(|p| !e.vivo(*p)) && e.vivo(dois) && e.vivo(sistema));
    assert_eq!(e.encerrar_sessao(sistema, b, 1), Ok(1));
    assert_eq!(e.sessao(sistema), 0);
}

#[test]
fn a_ficha_leva_a_sessao() {
    let f = ficha(1001, 700);
    assert_eq!(Ficha::ler(&f.gravar()), Some(f.clone()));
    assert!(!Ficha { sessao: 1, ..f.clone() }.cabe_em(&f), "trocar de sessão não é enfraquecer");
    assert_eq!(f.restringir(1, &[], &[]).sessao, 700);
}

/// Medido (`emprestar`): agir nunca é recusado; o que muda é o que se consegue com a ficha.
#[test]
fn ficha_que_so_diz_quem_e() {
    let mut e = Estado::default();
    let comum = ficha(1001, 0);
    let baixa = Ficha { integridade: 0x1000, ..comum.clone() };
    let p = processo(&mut e, baixa.clone());
    let t = e.trocar().expect("a thread do processo");
    assert!(baixa.serve_a(&comum) && !comum.serve_a(&baixa));
    assert!(!ficha(1002, 0).serve_a(&comum), "outra pessoa");
    let preso = Ficha { restritos: vec![Sid::todos()], ..baixa.clone() };
    assert!(preso.serve_a(&baixa) && !baixa.serve_a(&preso));
    // Ao dar a um filho, as restrições de quem dá não contam; a pessoa e a integridade, sim.
    assert!(baixa.serve_a_filho_de(&preso) && !comum.serve_a_filho_de(&baixa) && !ficha(1002, 0).serve_a_filho_de(&comum));
    e.criar(p, Some("meu".into()), EVENTO, 0x1f_0003, false).unwrap();
    e.agir_com(t, p, &comum).unwrap();
    assert_eq!(e.abrir_nome(p, "meu", &EVENTO, 0x10_0000, false), Err(Erro::SoIdentifica));
    e.agir_com(t, p, &preso).unwrap();
    assert!(!e.valendo(p).unwrap().so_identifica);
    e.emprestar(t, None).unwrap();
    assert!(e.abrir_nome(p, "meu", &EVENTO, 0x10_0000, false).is_ok());
}
