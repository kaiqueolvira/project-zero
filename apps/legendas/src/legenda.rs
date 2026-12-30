//! O texto das legendas: frases prontas, a parcial de cada fonte e o filtro de palavrões. Fica
//! só na memória e com limite; para o disco vai apenas quando a pessoa clica em salvar.

use std::collections::VecDeque;
use voz::Fonte;

/// Quantas frases prontas ficam na memória.
const LIMITE: usize = 60;
/// Quantas ficam para a pessoa salvar, se pedir: umas quatro horas de fala.
const GUARDADAS: usize = 4000;

#[derive(Clone, Debug, PartialEq)]
pub struct Linha {
    pub fonte: Fonte,
    pub texto: String,
}

#[derive(Default)]
pub struct Legenda {
    prontas: VecDeque<Linha>,
    parciais: Vec<Linha>,
    /// Tudo desde que abriu ou limpou, com a hora.
    tudo: VecDeque<(String, Linha)>,
}

impl Legenda {
    pub fn parcial(&mut self, fonte: Fonte, texto: &str) {
        self.parciais.retain(|p| p.fonte != fonte);
        if !texto.trim().is_empty() {
            self.parciais.push(Linha { fonte, texto: texto.trim().into() });
        }
    }

    pub fn pronta(&mut self, fonte: Fonte, texto: &str) {
        self.parciais.retain(|p| p.fonte != fonte);
        if texto.trim().is_empty() {
            return;
        }
        let l = Linha { fonte, texto: frase(texto.trim()) };
        self.tudo.push_back((hora(), l.clone()));
        if self.tudo.len() > GUARDADAS {
            self.tudo.pop_front();
        }
        self.prontas.push_back(l);
        while self.prontas.len() > LIMITE {
            self.prontas.pop_front();
        }
    }

    pub fn limpar(&mut self) {
        self.prontas.clear();
        self.parciais.clear();
        self.tudo.clear();
    }

    /// O texto todo para salvar: uma linha por frase, com a hora. Vazio quando não há nada.
    pub fn transcricao(&self, filtrar: bool) -> String {
        let marcar = self.tudo.iter().any(|l| l.1.fonte == Fonte::Microfone);
        self.tudo
            .iter()
            .map(|(h, l)| {
                let quem = if marcar && l.fonte == Fonte::Microfone { "Você: " } else { "" };
                let t = if filtrar { censurar(&l.texto) } else { l.texto.clone() };
                format!("[{h}] {quem}{t}\r\n")
            })
            .collect()
    }

    pub fn tem_texto(&self) -> bool {
        !self.tudo.is_empty()
    }

    pub fn vazia(&self) -> bool {
        self.prontas.is_empty() && self.parciais.is_empty()
    }

    /// Texto a mostrar: (prontas, parcial). Com as duas fontes ligadas, o microfone é marcado
    /// com "Você:" na troca de quem fala.
    pub fn mostrar(&self, filtrar: bool, marcar: bool) -> (String, String) {
        let limpa = |t: &str| if filtrar { censurar(t) } else { t.to_string() };
        let mut s = String::new();
        let mut ultima = None;
        for l in &self.prontas {
            if marcar && ultima != Some(l.fonte) {
                if !s.is_empty() {
                    s.push('\n');
                }
                if l.fonte == Fonte::Microfone {
                    s.push_str("Você: ");
                }
            } else if !s.is_empty() {
                s.push(' ');
            }
            s.push_str(&limpa(&l.texto));
            ultima = Some(l.fonte);
        }
        let p = self
            .parciais
            .iter()
            .map(|l| {
                let quem = if marcar && l.fonte == Fonte::Microfone && ultima != Some(l.fonte) { "Você: " } else { "" };
                format!("{quem}{}", limpa(&l.texto))
            })
            .collect::<Vec<_>>()
            .join("\n");
        (s, p)
    }
}

/// Hora do relógio do computador, "10:42:07".
fn hora() -> String {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond)
}

/// O reconhecedor não pontua: começa com maiúscula e fecha com ponto se faltar.
fn frase(t: &str) -> String {
    let mut c = t.chars();
    let mut s: String = c.next().map(|p| p.to_uppercase().collect()).unwrap_or_default();
    s.push_str(c.as_str());
    if s.ends_with(char::is_alphanumeric) {
        s.push('.');
    }
    s
}

/// Palavrões por inteiro (já sem acento).
const INTEIRAS: &[&str] = &[
    "bosta", "bostas", "cacete", "cu", "cuzao", "cuzoes", "corno", "cornos", "buceta", "bucetas", "boceta", "piroca",
    "viado", "viados", "xoxota", "babaca", "babacas", "otario", "otaria", "escroto", "escrota", "vadia",
    "vadias", "vagabunda", "arrombado", "arrombada", "pqp", "fdp", "vsf", "tnc", "krl", "ass", "asshole", "bitch",
    "bitches", "bastard", "bastards", "bullshit", "cunt", "cunts", "dick", "dickhead", "piss", "pissed", "pussy", "slut",
    "sluts", "whore", "whores", "cock",
];
/// Palavrões que vêm com terminações variadas.
const COMECOS: &[&str] = &["caralh", "porra", "merda", "foder", "fodid", "fodeu", "fodas", "fude", "punhet", "puta", "putinha", "desgrac", "fuck", "shit", "motherfuck"];

/// Troca as letras do palavrão por asteriscos, menos a primeira.
pub fn censurar(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    let mut palavra = String::new();
    let fecha = |s: &mut String, p: &mut String| {
        let limpa: String = p.chars().flat_map(char::to_lowercase).map(sem_acento).collect();
        if INTEIRAS.contains(&limpa.as_str()) || COMECOS.iter().any(|c| limpa.starts_with(c)) {
            for (i, c) in p.chars().enumerate() {
                s.push(if i == 0 { c } else { '*' });
            }
        } else {
            s.push_str(p);
        }
        p.clear();
    };
    for c in t.chars() {
        if c.is_alphanumeric() {
            palavra.push(c);
        } else {
            fecha(&mut s, &mut palavra);
            s.push(c);
        }
    }
    fecha(&mut s, &mut palavra);
    s
}

fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'ã' | 'â' => 'a',
        'é' | 'ê' => 'e',
        'í' => 'i',
        'ó' | 'ô' | 'õ' => 'o',
        'ú' | 'ü' => 'u',
        'ç' => 'c',
        c => c,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use Fonte::*;

    #[test]
    fn parcial_vira_pronta() {
        let mut l = Legenda::default();
        assert!(l.vazia());
        l.parcial(Computador, "bom");
        l.parcial(Computador, "bom dia a");
        assert_eq!(l.mostrar(false, false), ("".into(), "bom dia a".into()));
        l.pronta(Computador, "bom dia a todos");
        l.parcial(Computador, "hoje");
        assert_eq!(l.mostrar(false, false), ("Bom dia a todos.".into(), "hoje".into()));
        l.limpar();
        assert!(l.vazia());
    }

    #[test]
    fn duas_fontes_nao_se_misturam() {
        let mut l = Legenda::default();
        l.parcial(Computador, "um");
        l.parcial(Microfone, "dois");
        l.pronta(Computador, "um");
        l.pronta(Microfone, "dois!");
        l.pronta(Microfone, "três");
        l.pronta(Computador, "quatro");
        assert_eq!(l.mostrar(false, true).0, "Um.\nVocê: Dois! Três.\nQuatro.");
        assert_eq!(l.mostrar(false, true).1, "");
    }

    #[test]
    fn transcricao_so_com_o_que_foi_dito() {
        let mut l = Legenda::default();
        assert!(!l.tem_texto() && l.transcricao(true).is_empty());
        l.parcial(Computador, "ainda não acabou");
        assert!(l.transcricao(true).is_empty());
        l.pronta(Computador, "que merda");
        l.pronta(Microfone, "oi");
        let t = l.transcricao(true);
        let v: Vec<&str> = t.lines().collect();
        assert_eq!(v.len(), 2);
        assert!(v[0].starts_with('[') && v[0].ends_with("] Que m****."), "{t}");
        assert!(v[1].ends_with("] Você: Oi."));
        assert!(l.transcricao(false).contains("Que merda."));
        // Passa do que cabe na faixa, e limpar esquece tudo.
        for i in 0..200 {
            l.pronta(Computador, &format!("frase {i}"));
        }
        assert_eq!(l.transcricao(false).lines().count(), 202);
        l.limpar();
        assert!(!l.tem_texto());
    }

    #[test]
    fn memoria_limitada() {
        let mut l = Legenda::default();
        for i in 0..500 {
            l.pronta(Computador, &format!("frase {i}"));
        }
        assert_eq!(l.prontas.len(), LIMITE);
        l.pronta(Computador, "   ");
        assert_eq!(l.prontas.len(), LIMITE);
        assert!(l.mostrar(false, false).0.ends_with("Frase 499."));
    }

    #[test]
    fn filtro_pega_palavrao_e_deixa_o_resto() {
        assert_eq!(censurar("Que merda, hein? PORRA!"), "Que m****, hein? P****!");
        assert_eq!(censurar("cuzão e fudeu"), "c**** e f****");
        assert_eq!(censurar("what the fucking shit"), "what the f****** s***");
        for boa in ["cuidado com o acusado", "a deputada disputa a computação", "classe de assistência", "o cuco", "grass and class", "reputação"] {
            assert_eq!(censurar(boa), boa);
        }
    }
}
