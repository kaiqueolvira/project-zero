use argon2::{Algorithm, Argon2, AssociatedData, ParamsBuilder, Version};
use basculante_contas::*;

fn memoria() -> Vec<Bloco> {
    vec![Bloco::new(); BLOCOS]
}

/// Exemplo do Argon2id na RFC 9106, seção 5.3.
#[test]
fn vetor_da_rfc_9106() {
    let p = ParamsBuilder::new().m_cost(32).t_cost(3).p_cost(4)
        .data(AssociatedData::new(&[4; 12]).unwrap()).output_len(32).build().unwrap();
    let a = Argon2::new_with_secret(&[3; 8], Algorithm::Argon2id, Version::V0x13, p).unwrap();
    let mut r = [0; 32];
    a.hash_password_into_with_memory(&[1; 32], &[2; 16], &mut r, &mut vec![Bloco::new(); 32][..]).unwrap();
    let hex: String = r.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, "0d640df58d78766c08c037a34a8b53c9d01ef0452d75b65eb52520e96b01e659");
}

#[test]
fn so_a_senha_certa_confere() {
    let mut m = memoria();
    let g = Guardada::nova("çenha 1".as_bytes(), [7; 16], &mut m).unwrap();
    let g = Guardada::ler(g.bytes()).unwrap();
    assert_eq!(g.confere("çenha 1".as_bytes(), &mut m), Ok(true));
    for errada in ["", "çenha 2", "Çenha 1", "çenha 1 "] {
        assert_eq!(g.confere(errada.as_bytes(), &mut m), Ok(false), "{errada:?}");
    }
    // A memória usada na conta anterior não muda o resultado, e o sorteio muda.
    let igual = Guardada::nova("çenha 1".as_bytes(), [7; 16], &mut m).unwrap();
    let outra = Guardada::nova("çenha 1".as_bytes(), [8; 16], &mut m).unwrap();
    assert_eq!(g.bytes(), igual.bytes());
    assert_ne!(g.bytes()[32..], outra.bytes()[32..]);
    assert_eq!(Guardada::de_ninguem().confere(b"", &mut m), Ok(false));
}

#[test]
fn bytes_estragados_e_pedidos_ruins() {
    let mut m = memoria();
    let bons = *Guardada::nova(b"a", [1; 16], &mut m).unwrap().bytes();
    assert!(Guardada::ler(&bons[..63]).is_err());
    for (i, v) in [(0, 9), (7, 1), (8, 0), (8, 200), (12, 2)] {
        let mut b = bons;
        b[i] = v;
        assert!(Guardada::ler(&b).is_err(), "byte {i} = {v}");
    }
    let mut b = bons;
    b[40] ^= 1;
    assert_eq!(Guardada::ler(&b).unwrap().confere(b"a", &mut m), Ok(false));
    assert_eq!(Guardada::ler(&bons).unwrap().confere(&[0; MAIOR_SENHA + 1], &mut m), Err(Falha::SenhaGrande));
    assert_eq!(Guardada::ler(&bons).unwrap().confere(b"a", &mut m[..100]), Err(Falha::Guardado));
}
