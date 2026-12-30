//! Previsão de texto: um dicionário pequeno embutido e as palavras que a própria pessoa
//! escreveu NESTE teclado. Nada sai do computador, e uma palavra só é aprendida quando o
//! Windows confirmou, letra por letra, que o campo é de texto comum (nunca senha ou dúvida).

use crate::rotulos::compor;
use std::collections::BTreeMap;

const DICIONARIO: &str = include_str!("dicionario.txt");
pub const QUANTAS: usize = 6;
const MAIOR: usize = 24;
/// Limite do vocabulário aprendido: some a palavra menos usada.
const APRENDIDAS: usize = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Campo {
    /// Não deu para saber: tratado como senha.
    #[default]
    Duvida,
    Texto,
    Senha,
}

/// O que o Windows respondeu depois de uma letra. `alvo` muda quando o campo muda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resposta {
    pub seq: u64,
    pub campo: Campo,
    pub alvo: u64,
}

/// Palavra terminada à espera das respostas das últimas letras.
struct Candidata {
    palavra: String,
    faltam: Vec<u64>,
    alvo: Option<u64>,
}

#[derive(Default)]
pub struct Previsor {
    palavra: String,
    morta: Option<char>,
    faltam: Vec<u64>,
    alvo: Option<u64>,
    /// Alguma letra caiu num campo que não é texto comum.
    suja: bool,
    esperando: Vec<Candidata>,
    pub campo: Campo,
    /// "Aprender o que eu escrevo" está desligado.
    pub nao_aprender: bool,
    /// O vocabulário mudou e ainda não foi gravado.
    mudou: bool,
    pub aprendidas: BTreeMap<String, u32>,
}

/// Minúsculas e sem acento, para "voce" achar "você".
pub fn chao(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

fn vale(p: &str) -> bool {
    let n = p.chars().count();
    (3..=MAIOR).contains(&n) && p.chars().all(char::is_alphabetic)
}

/// Copia as maiúsculas do que já foi escrito.
fn como(digitado: &str, palavra: &str) -> String {
    let mai = digitado.chars().filter(|c| c.is_uppercase()).count();
    let n = digitado.chars().count();
    if n >= 2 && mai == n {
        palavra.to_uppercase()
    } else if digitado.starts_with(char::is_uppercase) {
        let mut c = palavra.chars();
        c.next().map(|p| p.to_uppercase().chain(c).collect()).unwrap_or_default()
    } else {
        palavra.to_string()
    }
}

/// O que falta: quantas letras apagar e o que escrever no lugar.
pub fn troca(digitado: &str, palavra: &str) -> (usize, String) {
    let igual = digitado.chars().zip(palavra.chars()).take_while(|(a, b)| a == b).count();
    (digitado.chars().count() - igual, palavra.chars().skip(igual).collect())
}

impl Previsor {
    /// Uma letra (ou tecla morta) saiu. `seq` é o número do pedido feito ao Windows.
    pub fn letra(&mut self, c: char, morta: bool, seq: u64) {
        if morta {
            if self.morta.take().is_some() {
                // Duas mortas seguidas escrevem os próprios sinais: não é palavra.
                self.sujar();
            } else {
                self.morta = Some(c);
            }
            return;
        }
        let c = match self.morta.take() {
            Some(m) => match compor(m, c) {
                Some(j) => j,
                None => {
                    self.terminar();
                    return;
                }
            },
            None => c,
        };
        if !c.is_alphabetic() {
            // "abc123" não é palavra: número junto descarta.
            if c.is_numeric() { self.sujar() } else { self.terminar() }
            return;
        }
        if self.palavra.chars().count() < MAIOR {
            self.palavra.push(c);
        } else {
            self.sujar();
        }
        self.faltam.push(seq);
    }

    fn sujar(&mut self) {
        self.suja = true;
        self.palavra.clear();
    }

    pub fn apagar(&mut self) {
        if self.morta.take().is_none() && self.palavra.pop().is_none() {
            // Passou para o texto que já estava lá: o começo da palavra é desconhecido.
            self.sujar();
        }
    }

    /// A pessoa escolheu uma sugestão. `fecha`: já veio com espaço depois.
    pub fn aceitar(&mut self, palavra: &str, fecha: bool) {
        if !self.nao_aprender && self.campo == Campo::Texto && vale(palavra) {
            *self.aprendidas.entry(palavra.to_lowercase()).or_insert(0) += 1;
            self.mudou = true;
        }
        self.esquecer();
        if !fecha {
            self.palavra = palavra.to_string();
        }
    }

    /// Fim de palavra (espaço, pontuação, Enter): guarda, se for confirmada.
    pub fn terminar(&mut self) {
        let palavra = std::mem::take(&mut self.palavra);
        let cand = Candidata { palavra, faltam: std::mem::take(&mut self.faltam), alvo: self.alvo.take() };
        let suja = std::mem::take(&mut self.suja);
        self.morta = None;
        if !suja && vale(&cand.palavra) {
            if cand.faltam.is_empty() {
                self.aprender(cand);
            } else {
                self.esperando.push(cand);
            }
        }
    }

    /// Seta, clique em outro lugar, troca de janela: não dá para saber o que está no campo.
    pub fn esquecer(&mut self) {
        self.palavra.clear();
        self.morta = None;
        self.faltam.clear();
        self.alvo = None;
        self.suja = false;
    }

    /// Resposta do Windows sobre o campo onde uma letra caiu.
    pub fn resposta(&mut self, r: Resposta) {
        self.campo = r.campo;
        let confere = |alvo: &mut Option<u64>| {
            let igual = alvo.is_none_or(|a| a == r.alvo);
            *alvo = Some(r.alvo);
            r.campo == Campo::Texto && igual
        };
        if let Some(i) = self.faltam.iter().position(|s| *s == r.seq) {
            self.faltam.remove(i);
            if !confere(&mut self.alvo) {
                self.sujar();
            }
        }
        let mut prontas = Vec::new();
        self.esperando.retain_mut(|c| {
            let Some(i) = c.faltam.iter().position(|s| *s == r.seq) else { return true };
            c.faltam.remove(i);
            if !confere(&mut c.alvo) {
                return false;
            }
            if c.faltam.is_empty() {
                prontas.push(Candidata { palavra: std::mem::take(&mut c.palavra), faltam: Vec::new(), alvo: c.alvo });
                return false;
            }
            true
        });
        prontas.into_iter().for_each(|c| self.aprender(c));
    }

    /// Há palavra nova para gravar? Pergunta uma vez e zera.
    pub fn mudou(&mut self) -> bool {
        std::mem::take(&mut self.mudou)
    }

    fn aprender(&mut self, c: Candidata) {
        // Sem nenhuma confirmação não entra.
        if c.alvo.is_none() || self.nao_aprender {
            return;
        }
        self.mudou = true;
        *self.aprendidas.entry(c.palavra.to_lowercase()).or_insert(0) += 1;
        if self.aprendidas.len() > APRENDIDAS
            && let Some(p) = self.aprendidas.iter().min_by_key(|(_, n)| **n).map(|(p, _)| p.clone())
        {
            self.aprendidas.remove(&p);
        }
    }

    pub fn digitado(&self) -> &str {
        &self.palavra
    }

    /// Sugestões para o que já foi escrito. Em senha ou dúvida, nenhuma.
    pub fn sugestoes(&self) -> Vec<String> {
        if self.campo != Campo::Texto || self.suja || self.palavra.is_empty() {
            return Vec::new();
        }
        let p = chao(&self.palavra);
        let mut minhas: Vec<(&String, &u32)> = self.aprendidas.iter().filter(|(w, _)| chao(w).starts_with(&p)).collect();
        minhas.sort_by(|a, b| b.1.cmp(a.1));
        let mut v: Vec<String> = Vec::new();
        let dic = DICIONARIO.split_whitespace().filter(|w| chao(w).starts_with(&p));
        for w in minhas.into_iter().map(|(w, _)| w.as_str()).chain(dic) {
            let w = como(&self.palavra, w);
            if w != self.palavra && !v.contains(&w) {
                v.push(w);
                if v.len() == QUANTAS {
                    break;
                }
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn escreve(p: &mut Previsor, s: &str, campo: Campo, alvo: u64) {
        for (i, c) in s.chars().enumerate() {
            let seq = i as u64 + 1;
            p.letra(c, false, seq);
            p.resposta(Resposta { seq, campo, alvo });
        }
    }

    #[test]
    fn aprende_so_em_campo_de_texto() {
        let mut p = Previsor::default();
        escreve(&mut p, "maktub", Campo::Texto, 1);
        p.terminar();
        assert_eq!(p.aprendidas.get("maktub"), Some(&1));
        // Confirmada antes do espaço também precisa ir para o disco.
        assert!(p.mudou() && !p.mudou());
        for campo in [Campo::Senha, Campo::Duvida] {
            escreve(&mut p, "segredo", campo, 1);
            assert!(p.sugestoes().is_empty());
            p.terminar();
            assert_eq!(p.aprendidas.len(), 1);
        }
    }

    #[test]
    fn resposta_atrasada_ainda_vale_e_protege() {
        let mut p = Previsor::default();
        for (i, c) in "casinha".chars().enumerate() {
            p.letra(c, false, i as u64);
        }
        p.terminar();
        assert!(p.aprendidas.is_empty());
        for i in 0..6 {
            p.resposta(Resposta { seq: i, campo: Campo::Texto, alvo: 1 });
        }
        // A última letra caiu numa senha: descarta tudo.
        p.resposta(Resposta { seq: 6, campo: Campo::Senha, alvo: 2 });
        assert!(p.aprendidas.is_empty() && p.esperando.is_empty());
    }

    #[test]
    fn troca_de_campo_no_meio_descarta() {
        let mut p = Previsor::default();
        p.letra('a', false, 1);
        p.resposta(Resposta { seq: 1, campo: Campo::Texto, alvo: 1 });
        p.letra('b', false, 2);
        p.resposta(Resposta { seq: 2, campo: Campo::Texto, alvo: 2 });
        p.letra('c', false, 3);
        p.resposta(Resposta { seq: 3, campo: Campo::Texto, alvo: 2 });
        p.terminar();
        assert!(p.aprendidas.is_empty());
    }

    #[test]
    fn numero_junto_e_opcao_desligada() {
        let mut p = Previsor::default();
        escreve(&mut p, "abc1def", Campo::Texto, 1);
        p.terminar();
        assert!(p.aprendidas.is_empty());
        p.nao_aprender = true;
        // Confirmada antes do espaço e, depois, com a resposta atrasada.
        escreve(&mut p, "palavra", Campo::Texto, 1);
        p.terminar();
        assert!(p.aprendidas.is_empty() && !p.mudou());
        for (i, c) in "palavra".chars().enumerate() {
            p.letra(c, false, i as u64);
        }
        p.terminar();
        for i in 0..7 {
            p.resposta(Resposta { seq: i, campo: Campo::Texto, alvo: 1 });
        }
        assert!(p.aprendidas.is_empty());
    }

    #[test]
    fn sugere_sem_acento_e_com_maiuscula() {
        let mut p = Previsor::default();
        escreve(&mut p, "voc", Campo::Texto, 1);
        assert_eq!(p.sugestoes()[0], "você");
        p.esquecer();
        escreve(&mut p, "Nao", Campo::Texto, 1);
        assert_eq!(p.sugestoes()[0], "Não");
        assert_eq!(troca("Nao", "Não"), (2, "ão".into()));
        assert_eq!(troca("voc", "você"), (0, "ê".into()));
        p.esquecer();
        escreve(&mut p, "RE", Campo::Texto, 1);
        assert!(p.sugestoes()[0].starts_with("RE"));
    }

    #[test]
    fn tecla_morta_vira_letra_com_acento() {
        let mut p = Previsor { campo: Campo::Texto, ..Default::default() };
        p.letra('n', false, 1);
        p.letra('~', true, 2);
        p.letra('a', false, 3);
        assert_eq!(p.digitado(), "nã");
        p.apagar();
        assert_eq!(p.digitado(), "n");
    }

    #[test]
    fn apagar_alem_da_palavra_nao_ensina_pedaco() {
        let mut p = Previsor::default();
        escreve(&mut p, "ab", Campo::Texto, 1);
        for _ in 0..3 {
            p.apagar();
        }
        escreve(&mut p, "pedaço", Campo::Texto, 1);
        p.terminar();
        assert!(p.aprendidas.is_empty());
        escreve(&mut p, "inteira", Campo::Texto, 1);
        p.terminar();
        assert_eq!(p.aprendidas.len(), 1);
    }

    #[test]
    fn aceitar_sugestao() {
        let mut p = Previsor::default();
        escreve(&mut p, "voc", Campo::Texto, 1);
        p.aceitar("você", true);
        assert_eq!(p.aprendidas.get("você"), Some(&1));
        assert_eq!(p.digitado(), "");
        p.campo = Campo::Senha;
        p.aceitar("nunca", false);
        assert_eq!(p.aprendidas.len(), 1);
    }
}
