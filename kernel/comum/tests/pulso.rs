//! Pulso do relógio (spec K01).

use basculante_comum::pulso::*;

#[test]
fn pedidos_contam_por_valor_e_por_programa() {
    let mut p = Pedidos::novo();
    assert_eq!(p.atual(), COMUM);
    // As respostas são as que `testes/pulso.py` mediu no Windows.
    assert!(!p.pedir(1, 0) && !p.desistir(1, 0) && !p.desistir(1, 1));
    assert!(p.pedir(1, 5) && !p.desistir(1, 6) && !p.desistir(2, 5));
    assert_eq!(p.atual(), 5);
    assert!(p.pedir(2, 1) && p.pedir(2, 1) && p.desistir(2, 1));
    assert_eq!(p.atual(), 1);
    assert!(p.desistir(2, 1) && !p.desistir(2, 1));
    assert_eq!(p.atual(), 5);
    p.acabou(1);
    assert_eq!(p.atual(), COMUM);
    for ms in [16, 17, 1000, 1_000_001, u32::MAX] {
        assert!(p.pedir(3, ms));
        assert_eq!(p.atual(), COMUM);
    }
}

#[test]
fn um_programa_nao_enche_a_memoria_do_kernel() {
    let mut p = Pedidos::novo();
    assert_eq!((1..1000).filter(|ms| p.pedir(1, *ms)).count(), MAXIMO_PEDIDOS);
    assert!(p.pedir(1, 1), "repetir um valor não ocupa mais lugar");
    assert!(p.pedir(2, 999), "o limite é de cada um");
}

#[test]
fn so_quem_pede_acorda_mais_cedo() {
    let mut p = Pedidos::novo();
    assert!(p.pedir(1, 1) && p.pedir(3, 16));
    assert_eq!((p.prazo(1, 33), p.prazo(2, 33), p.prazo(2, 48), p.prazo(3, 33)), (33, 48, 48, 48));
    assert_eq!(p.prazo(2, u64::MAX - 1), u64::MAX);
}

#[test]
fn a_hora_nao_perde_nem_ganha_partes_quando_o_pulso_muda() {
    let (mut agora, mut resto, mut verdade) = (0, 0, 0);
    for i in 0..10_000u64 {
        let pulso = [16, 1, 5, 16, 3][(i / 7 % 5) as usize];
        verdade += i * 7 % 23;
        resto += i * 7 % 23;
        let a = avanco(agora, resto, pulso);
        agora += a;
        resto -= a;
        assert_eq!(agora + resto, verdade);
        assert!(resto < pulso, "a hora ficou mais de um pulso atrás");
        assert!(a == 0 || agora % pulso == 0);
    }
}
