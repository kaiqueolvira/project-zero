//! A linha de comando.

use crate::GetCommandLineW;
use alloc::vec::Vec;

/// A linha inteira, sem o nome do programa.
pub fn resto_da_linha() -> &'static [u16] {
    // SAFETY: o texto termina em zero e vive até o fim do processo.
    let linha = unsafe {
        let p = GetCommandLineW();
        let mut n = 0;
        while *p.add(n) != 0 {
            n += 1
        }
        core::slice::from_raw_parts(p, n)
    };
    let mut aspas = false;
    let fim = linha.iter().position(|&c| {
        aspas ^= c == 34;
        !aspas && branco(c)
    });
    &linha[fim.unwrap_or(linha.len())..]
}

pub fn branco(c: u16) -> bool {
    c == 32 || c == 9
}

/// Separa como os programas em C: barras só valem dobradas antes de aspas.
/// Observado: dentro de um trecho entre aspas, `""` é uma aspa e também acaba o trecho.
pub fn como_em_c(t: &[u16]) -> Vec<Vec<u16>> {
    let mut lista = Vec::new();
    let mut i = 0;
    loop {
        while i < t.len() && branco(t[i]) {
            i += 1
        }
        if i == t.len() {
            return lista;
        }
        let (mut um, mut aspas) = (Vec::new(), false);
        while i < t.len() && (aspas || !branco(t[i])) {
            let barras = t[i..].iter().take_while(|&&c| c == 92).count();
            i += barras;
            if t.get(i) != Some(&34) {
                um.extend(core::iter::repeat_n(92, barras));
                if barras == 0 {
                    um.push(t[i]);
                    i += 1
                }
                continue;
            }
            um.extend(core::iter::repeat_n(92, barras / 2));
            i += 1;
            if barras % 2 == 1 {
                um.push(34)
            } else if aspas && t.get(i) == Some(&34) {
                um.push(34);
                aspas = false;
                i += 1
            } else {
                aspas = !aspas
            }
        }
        lista.push(um)
    }
}

/// O número do começo do texto, como `atoi`.
pub fn numero(t: &[u16]) -> i64 {
    let mut i = t.iter().take_while(|&&c| branco(c)).count();
    let menos = t.get(i) == Some(&45);
    if menos || t.get(i) == Some(&43) {
        i += 1
    }
    let mut n = 0i64;
    while let Some(&c @ 48..=57) = t.get(i) {
        n = (n * 10 + (c - 48) as i64).min(u32::MAX as i64);
        i += 1
    }
    if menos {
        -n
    } else {
        n
    }
}

/// `t` abrevia `nome` com pelo menos `minimo` letras, sem ligar para maiúsculas.
pub fn abrevia(t: &[u16], nome: &str, minimo: usize) -> bool {
    t.len() >= minimo
        && t.len() <= nome.len()
        && t.iter()
            .zip(nome.bytes())
            .all(|(&a, b)| a < 128 && (a as u8).eq_ignore_ascii_case(&b))
}

/// Separa nos espaços fora de aspas, sem tirar as aspas. `None` se elas não têm par.
pub fn crus(t: &[u16]) -> Option<Vec<&[u16]>> {
    let mut aspas = false;
    let lista = t.split(|&c| {
        aspas ^= c == 34;
        !aspas && branco(c)
    });
    let lista = lista.filter(|a| !a.is_empty()).collect();
    (!aspas).then_some(lista)
}

pub fn sem_aspas(t: &[u16]) -> Vec<u16> {
    t.iter().copied().filter(|&c| c != 34).collect()
}

/// A letra, em maiúscula, de uma opção de uma letra só: `/s`, `+r`.
pub fn letra_da_opcao(t: &[u16]) -> Option<u8> {
    match t {
        [_, c] if *c < 128 => Some((*c as u8).to_ascii_uppercase()),
        _ => None,
    }
}

/// Corta antes da próxima `/` fora de aspas, que começa outra opção. A `/` logo depois da `/` de uma
/// opção não conta: `//` é uma opção errada só.
pub fn partir_nas_barras(t: &[u16], no_nome: bool) -> (&[u16], &[u16]) {
    let mut aspas = false;
    let n = t.iter().enumerate().position(|(i, &c)| {
        aspas ^= c == 34;
        // Observado no `xcopy`: a última `/` de um nome é parte dele.
        let do_nome = t[0] != 47 && i + 1 == t.len() && no_nome;
        c == 47 && !aspas && i > 0 && !(i == 1 && t[0] == 47) && !do_nome
    });
    t.split_at(n.unwrap_or(t.len()))
}
