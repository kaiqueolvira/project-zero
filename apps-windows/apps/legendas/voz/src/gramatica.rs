//! Gramática de comandos descrita como dados puros. `sapi` a transforma na gramática do
//! reconhecedor; aqui não há nada do Windows.

/// Pedaço de uma frase aceita.
#[derive(Clone, Debug, PartialEq)]
pub enum No {
    /// Uma ou mais palavras ditas em ordem.
    Texto(String),
    /// Em sequência.
    Seq(Vec<No>),
    /// Um destes.
    Um(Vec<No>),
    /// Pode faltar.
    Talvez(Box<No>),
    /// Uma ou mais vezes.
    Repete(Box<No>),
    /// O que está numa regra de nome dado (compartilhada entre frases).
    Regra(String),
}

pub fn t(s: &str) -> No {
    No::Texto(s.into())
}
pub fn um<I: IntoIterator<Item = S>, S: AsRef<str>>(v: I) -> No {
    No::Um(v.into_iter().map(|s| t(s.as_ref())).collect())
}
pub fn seq<const N: usize>(v: [No; N]) -> No {
    No::Seq(v.into())
}
pub fn talvez(n: No) -> No {
    No::Talvez(Box::new(n))
}
pub fn regra(s: &str) -> No {
    No::Regra(s.into())
}
pub fn repete(n: No) -> No {
    No::Repete(Box::new(n))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Regra {
    pub nome: String,
    /// Regra de entrada: pode ser dita sozinha.
    pub entrada: bool,
    pub corpo: No,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gramatica {
    pub regras: Vec<Regra>,
}

impl Gramatica {
    pub fn por(&mut self, nome: &str, entrada: bool, corpo: No) -> &mut Self {
        self.regras.push(Regra { nome: nome.into(), entrada, corpo });
        self
    }

    /// Confere antes de entregar ao Windows: nomes únicos, regras citadas existentes, nenhuma
    /// regra recursiva e nenhuma alternativa vazia.
    pub fn conferir(&self) -> Result<(), String> {
        for (i, r) in self.regras.iter().enumerate() {
            if self.regras[..i].iter().any(|x| x.nome == r.nome) {
                return Err(format!("regra repetida: {}", r.nome));
            }
            self.conferir_no(&r.corpo, &mut vec![r.nome.clone()])?;
        }
        if !self.regras.iter().any(|r| r.entrada) {
            return Err("nenhuma regra de entrada".into());
        }
        Ok(())
    }

    fn conferir_no(&self, n: &No, pilha: &mut Vec<String>) -> Result<(), String> {
        match n {
            No::Texto(s) if s.trim().is_empty() => Err(format!("texto vazio em {}", pilha[0])),
            No::Texto(_) => Ok(()),
            No::Seq(v) | No::Um(v) if v.is_empty() => Err(format!("lista vazia em {}", pilha[0])),
            No::Seq(v) | No::Um(v) => v.iter().try_for_each(|x| self.conferir_no(x, pilha)),
            No::Talvez(x) | No::Repete(x) => self.conferir_no(x, pilha),
            No::Regra(nome) => {
                if pilha.contains(nome) {
                    return Err(format!("regra recursiva: {nome}"));
                }
                let r = self.regras.iter().find(|r| &r.nome == nome).ok_or(format!("falta a regra {nome}"))?;
                pilha.push(nome.clone());
                let ok = self.conferir_no(&r.corpo, pilha);
                pilha.pop();
                ok
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn confere_erros() {
        let mut g = Gramatica::default();
        assert!(g.conferir().is_err());
        g.por("a", true, seq([t("abrir"), regra("apps")]));
        assert_eq!(g.conferir(), Err("falta a regra apps".into()));
        g.por("apps", false, um(["bloco de notas", "paint"]));
        assert_eq!(g.conferir(), Ok(()));
        g.por("b", true, regra("c")).por("c", false, talvez(regra("b")));
        assert!(g.conferir().unwrap_err().contains("recursiva"));
        let mut g = Gramatica::default();
        g.por("a", true, No::Um(vec![]));
        assert!(g.conferir().unwrap_err().contains("vazia"));
    }
}
