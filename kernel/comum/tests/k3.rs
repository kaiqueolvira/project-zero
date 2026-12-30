//! Segurança (spec K09): leitores contra entrada hostil, fichas e auditoria.

use basculante_comum::estado::{Erro, Estado, Tipo};
use basculante_comum::seguranca::*;

const EVENTO: Tipo = Tipo::Evento { sinal: false, manual: false };

fn sorte(v: &mut u64) -> usize {
    *v ^= *v << 13;
    *v ^= *v >> 7;
    *v ^= *v << 17;
    (*v >> 16) as usize
}

fn regra(tipo: u8, sinais: u8, acesso: u32, quem: Sid) -> Regra {
    Regra { tipo, sinais, acesso, quem }
}

#[test]
fn leitores_aguentam_bytes_estragados() {
    let mut f = Ficha::sistema();
    f.restritos.push(Sid::todos());
    let d = Descritor {
        dono: Some(Sid::todos()), grupo: Some(Sid::novo(5, &[21, 1, 2, 3, 4])),
        permissoes: Some(vec![regra(PERMITE, 0, 1, Sid::todos()), regra(NEGA, 8, 2, Sid::novo(5, &[18]))]),
        sistema: Some(vec![regra(ROTULO, 0, 1, Sid::integridade(0x1000))]),
    };
    assert_eq!(Ficha::ler(&f.gravar()), Some(f.clone()));
    assert_eq!(Descritor::ler(&d.gravar()), Some(d.clone()));
    let mut s = 0x1234_5678_9abc_def1;
    for original in [f.gravar(), d.gravar()] {
        for n in 0..original.len() {
            _ = (Ficha::ler(&original[..n]), Descritor::ler(&original[..n]));
        }
        for _ in 0..200_000 {
            let mut b = original.clone();
            for _ in 0..1 + sorte(&mut s) % 4 {
                let i = sorte(&mut s) % b.len();
                b[i] = sorte(&mut s) as u8;
            }
            if let Some(d) = Descritor::ler(&b) {
                assert_eq!(Descritor::ler(&d.gravar()), Some(d));
            }
            if let Some(f) = Ficha::ler(&b) {
                assert_eq!(Ficha::ler(&f.gravar()), Some(f));
            }
        }
    }
}

#[test]
fn copia_fraca_cabe_na_original_e_nunca_o_contrario() {
    let f = Ficha::sistema();
    let fracas = [
        f.restringir(1, &[], &[]),
        f.restringir(0, &[Sid::novo(5, &[32, 544])], &[]),
        f.restringir(0, &[], &[Sid::todos()]),
        f.restringir(0, std::slice::from_ref(&f.usuario), &[]),
        { let mut g = f.clone(); g.mudar_integridade(0x1000).unwrap(); g },
        { let mut g = f.clone(); g.obedece_integridade = true; g.grupos.remove(1); g },
    ];
    for g in &fracas {
        assert!(g.cabe_em(&f));
        assert!(!f.cabe_em(g));
    }
    // Tirar da lista um grupo que só nega devolveria poder.
    let mut sem = fracas[1].clone();
    sem.grupos.remove(0);
    assert!(!sem.cabe_em(&fracas[1]));
}

#[test]
fn auditoria_e_conta_que_depura() {
    let mut e = Estado::default();
    let (forte, h) = {
        let p = e.criar_processo(None).unwrap().0;
        e.dar_ficha(p, Ficha::sistema()).unwrap();
        let d = Descritor {
            permissoes: Some(vec![]),
            sistema: Some(vec![regra(AUDITA, AO_PERMITIR | AO_NEGAR, 2, Sid::todos())]), ..Default::default()
        };
        let r = e.criar_guardado(p, Some("a".into()), EVENTO, 0x1f_0003, false, Some(&d)).unwrap();
        (p, r.0)
    };
    // Ninguém tem direito; o dono só lê e muda as permissões.
    assert_eq!(e.abrir_nome(forte, "a", &EVENTO, 2, false), Err(Erro::AcessoNegado));
    assert!(e.abrir_nome(forte, "a", &EVENTO, LER_CONTROLE, false).is_ok());
    let a = e.ler_aviso(forte).unwrap().unwrap();
    assert_eq!((a.pedido, a.permitido), (2, false));
    assert_eq!(e.ler_aviso(forte), Ok(None), "só o que a regra cita é anotado");
    // A lista de auditoria exige um direito que este handle não tem.
    assert_eq!(e.descritor(forte, h, AUDITORIA), Err(Erro::AcessoNegado));
    let h = e.abrir_nome(forte, "a", &EVENTO, LISTA_DE_AUDITORIA, false).unwrap();
    assert_eq!(e.descritor(forte, h, AUDITORIA).unwrap().sistema.unwrap().len(), 1);

    // Quem pode depurar abre qualquer processo; sem o privilégio, não.
    let outro = e.criar_processo(None).unwrap().0;
    let mut f = Ficha::sistema();
    f.usuario = Sid::novo(5, &[21, 9]);
    f.dono = f.usuario.clone();
    f.permissoes = Some(vec![]);
    e.dar_ficha(outro, f).unwrap();
    let alvo = e.objeto_do_processo(outro).unwrap();
    assert!(e.abrir_conferido(forte, alvo, 0x1f_ffff, false).is_ok());
    let ficha = e.ficha_do_processo(forte).unwrap();
    e.ficha_mut(ficha).unwrap().mudar_privilegios(1 << PRIVILEGIO_DEPURAR, false);
    assert_eq!(e.abrir_conferido(forte, alvo, 0x10, false), Err(Erro::AcessoNegado));
}
