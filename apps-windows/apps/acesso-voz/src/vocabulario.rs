//! As palavras da pessoa para o ditado livre: a dica que o modelo recebe e as trocas
//! "quando ouvir X, escreva Y". Só contas de texto.

use crate::numeros::limpar;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Troca {
    pub ouvir: String,
    pub escrever: String,
}

pub const PALAVRAS: usize = 200;
pub const TROCAS: usize = 200;
/// Letras da dica. O modelo guarda pouco: o resto da lista não caberia, e dica longa atrasa.
const DICA: usize = 480;

/// A dica do modelo, das palavras mais novas para as mais velhas, e quantas couberam.
pub fn dica(v: &[String]) -> (String, usize) {
    let (mut s, mut n) = (String::new(), 0);
    for p in v.iter().rev() {
        if s.chars().count() + p.chars().count() + 2 > DICA {
            break;
        }
        if n > 0 {
            s.push_str(", ");
        }
        s.push_str(p);
        n += 1;
    }
    if n > 0 {
        s.push('.');
    }
    (s, n)
}

fn sem_controle(s: &str) -> String {
    crate::ditado::limpo(s)
}

pub fn conferir_palavra(p: &str, outras: &[String]) -> Result<String, String> {
    let p = sem_controle(p);
    if !(2..=40).contains(&p.chars().count()) || !p.chars().any(char::is_alphabetic) {
        return Err("Escreva uma palavra ou nome de 2 a 40 letras.".into());
    }
    if outras.contains(&p) {
        return Err("Essa palavra já está na lista.".into());
    }
    if outras.len() >= PALAVRAS {
        return Err(format!("A lista vai até {PALAVRAS} palavras."));
    }
    Ok(p)
}

pub fn conferir_troca(ouvir: &str, escrever: &str, outras: &[Troca]) -> Result<Troca, String> {
    let t = Troca { ouvir: sem_controle(ouvir), escrever: sem_controle(escrever) };
    if limpar(&t.ouvir).chars().count() < 2 || t.ouvir.chars().count() > 60 {
        return Err("Escreva o que o app ouve, com 2 a 60 letras.".into());
    }
    if t.escrever.is_empty() || t.escrever.chars().count() > 200 {
        return Err("Escreva o texto que deve sair, com até 200 letras.".into());
    }
    if outras.iter().any(|o| limpar(&o.ouvir) == limpar(&t.ouvir)) {
        return Err("Já existe uma troca para isso.".into());
    }
    if outras.len() >= TROCAS {
        return Err(format!("A lista vai até {TROCAS} trocas."));
    }
    Ok(t)
}

/// Aplica as trocas em palavras inteiras, sem ligar para acento nem maiúscula. A mais comprida
/// ganha, e o que já foi trocado não é trocado de novo.
pub fn trocar(texto: &str, trocas: &[Troca]) -> String {
    let mut regras: Vec<(Vec<String>, &str)> =
        trocas.iter().map(|t| (limpar(&t.ouvir).split(' ').map(String::from).collect(), t.escrever.as_str())).collect();
    regras.sort_by_key(|r| std::cmp::Reverse(r.0.len()));
    // (início, fim, palavra limpa)
    let mut ps: Vec<(usize, usize, String)> = Vec::new();
    let mut ini = None;
    for (i, c) in texto.char_indices().chain([(texto.len(), ' ')]) {
        match (c.is_alphanumeric(), ini) {
            (true, None) => ini = Some(i),
            (false, Some(a)) => {
                ps.push((a, i, limpar(&texto[a..i])));
                ini = None;
            }
            _ => {}
        }
    }
    let (mut s, mut de, mut i) = (String::with_capacity(texto.len()), 0, 0);
    while i < ps.len() {
        let achou = regras.iter().find(|(r, _)| i + r.len() <= ps.len() && r.iter().zip(&ps[i..]).all(|(a, b)| *a == b.2));
        let Some((r, novo)) = achou else {
            i += 1;
            continue;
        };
        s.push_str(&texto[de..ps[i].0]);
        s.push_str(novo);
        de = ps[i + r.len() - 1].1;
        i += r.len();
    }
    s.push_str(&texto[de..]);
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    fn t(a: &str, b: &str) -> Troca {
        Troca { ouvir: a.into(), escrever: b.into() }
    }

    #[test]
    fn troca_palavra_inteira() {
        let v = [t("mac tube", "Maktub"), t("mac", "Mac"), t("você", "vc")];
        assert_eq!(trocar("O Mac Tube, e o mac do VOCE: vocês.", &v), "O Maktub, e o Mac do vc: vocês.");
        assert_eq!(trocar("mac", &v), "Mac");
        assert_eq!(trocar("", &v), "");
        assert_eq!(trocar("nada aqui.", &[]), "nada aqui.");
        // O que saiu de uma troca não entra em outra.
        assert_eq!(trocar("a casa", &[t("a", "casa"), t("casa", "b")]), "casa b");
    }

    #[test]
    fn dica_tem_limite_e_prefere_as_novas() {
        assert_eq!(dica(&[]), (String::new(), 0));
        assert_eq!(dica(&["Ana".into(), "Maktub".into()]), ("Maktub, Ana.".into(), 2));
        let v: Vec<String> = (0..200).map(|i| format!("palavra{i}")).collect();
        let (s, n) = dica(&v);
        assert!(s.starts_with("palavra199, ") && s.chars().count() <= DICA + 1 && n > 30 && n < 60, "{n}");
    }

    #[test]
    fn confere_o_que_entra() {
        assert_eq!(conferir_palavra("  Kau\u{202e}ã \n", &[]).unwrap(), "Kauã");
        assert!(conferir_palavra("a", &[]).is_err() && conferir_palavra("123", &[]).is_err());
        assert!(conferir_palavra("Ana", &["Ana".into()]).is_err());
        // Nenhuma troca consegue apertar Enter.
        assert_eq!(conferir_troca("meu endereço", "Rua A\r\nCentro", &[]).unwrap().escrever, "Rua A Centro");
        assert!(conferir_troca("Você", "x", &[t("voce", "y")]).is_err());
        assert!(conferir_troca("...", "x", &[]).is_err() && conferir_troca("abc", " ", &[]).is_err());
    }
}
