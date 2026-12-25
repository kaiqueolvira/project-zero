//! Partes travadas (spec K06), contra um modelo que anota byte a byte.

use basculante_comum::partes::{Dono, Partes};

fn sorte(v: &mut u64) -> u64 {
    *v ^= *v << 13;
    *v ^= *v >> 7;
    *v ^= *v << 17;
    *v >> 16
}

#[test]
fn igual_ao_modelo() {
    let mut s = 0x1234_5678_9abc_def1;
    for _ in 0..300 {
        let mut p = Partes::default();
        // Arquivo, dono, começo, tamanho e se é exclusiva.
        let mut m: Vec<(u32, Dono, u64, u64, bool)> = Vec::new();
        for _ in 0..200 {
            let no = (sorte(&mut s) % 2) as u32;
            let dono = Dono { aberto: (sorte(&mut s) % 3) as u32, processo: (sorte(&mut s) % 2) as u32 };
            let (inicio, n) = (sorte(&mut s) % 12, 1 + sorte(&mut s) % 6);
            let toca = |t: &(u32, Dono, u64, u64, bool)| t.0 == no && (t.2..t.2 + t.3).any(|b| (inicio..inicio + n).contains(&b));
            match sorte(&mut s) % 8 {
                0..=2 => {
                    let exclusiva = sorte(&mut s).is_multiple_of(2);
                    let livre = !m.iter().any(|t| toca(t) && (exclusiva || t.4 && t.1 != dono));
                    assert_eq!(p.travar(no, dono, inicio, n, exclusiva), livre);
                    if livre {
                        m.push((no, dono, inicio, n, exclusiva));
                    }
                }
                3 | 4 => {
                    // Metade das vezes, uma que existe.
                    let (no, dono, inicio, n) = match m.get(sorte(&mut s) as usize % (2 * m.len() + 1)) {
                        Some(t) => (t.0, t.1, t.2, t.3),
                        None => (no, dono, inicio, n),
                    };
                    let i = m.iter().position(|t| (t.0, t.1, t.2, t.3) == (no, dono, inicio, n));
                    assert_eq!(p.soltar(no, dono, inicio, n), i.is_some());
                    i.map(|i| m.remove(i));
                }
                5 | 6 => {
                    let ler = !m.iter().any(|t| toca(t) && t.4 && t.1 != dono);
                    let gravar = ler && !m.iter().any(|t| toca(t) && !t.4);
                    assert_eq!(p.deixa(no, dono, inicio, n, false), ler);
                    assert_eq!(p.deixa(no, dono, inicio, n, true), gravar);
                }
                _ if sorte(&mut s).is_multiple_of(8) => {
                    p.soltar_todas(|d| d.aberto == dono.aberto);
                    m.retain(|t| t.1.aberto != dono.aberto);
                }
                _ => {}
            }
            assert_eq!(p.total(), m.len());
        }
    }
}

#[test]
fn extremos_nao_estouram() {
    let eu = Dono { aberto: 1, processo: 1 };
    let outro = Dono { aberto: 2, processo: 1 };
    let mut p = Partes::default();
    assert!(p.travar(1, eu, u64::MAX, 1, true));
    assert!(!p.travar(1, outro, u64::MAX, u64::MAX, false));
    assert!(p.travar(1, outro, 0, u64::MAX, true), "vai só até o penúltimo byte");
    assert!(!p.deixa(1, eu, 5, 1, false));
    assert!(p.deixa(2, eu, 5, 1, true), "outro arquivo");
}
