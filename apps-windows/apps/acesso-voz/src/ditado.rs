//! Ditado livre: decide, para cada fala, entre comando e texto. Uma fala tem um destino só.
//!
//! O mesmo som vai para o reconhecedor de comandos e para o modelo de fala livre. Uma fala só é
//! comando quando o comando ocupa a fala quase toda; o resto é texto, e texto nunca passa pelo
//! interpretador. Aqui não há Windows nem tela: só a conta, para dar para testar.

use std::collections::VecDeque;
use std::time::{Duration, Instant};
use voz::Frase;

/// Parte da fala que o comando precisa ocupar.
const COBRE: f32 = 0.7;
/// Folga nas pontas do comando: os dois lados marcam o começo e o fim com réguas diferentes.
const FOLGA: u64 = 1600;
/// A fala fecha logo depois da pausa; um comando sem fala nenhuma em volta não vale.
const ESPERA: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, PartialEq)]
enum Destino {
    /// Terminou de ser dita; o texto ainda está sendo calculado.
    Aberta,
    Comando(Frase),
    Texto(Option<String>),
}

/// O que fazer com uma fala.
#[derive(Clone, Debug, PartialEq)]
pub enum Saida {
    Comando(Frase),
    /// `de`: o começo da fala. Sem texto quando o modelo não entendeu.
    Texto { de: u64, texto: Option<String> },
}

#[derive(Default)]
pub struct Juiz {
    falas: VecDeque<(u64, u64, Destino)>,
    comandos: Vec<(Frase, Instant)>,
    /// Até onde as falas já tiveram destino.
    resolvido: u64,
}

fn comum(a: (u64, u64), b: (u64, u64)) -> u64 {
    a.1.min(b.1).saturating_sub(a.0.max(b.0))
}

fn cobre(f: &Frase, de: u64, ate: u64) -> bool {
    let c = (f.de.saturating_sub(FOLGA), f.ate + FOLGA);
    comum(c, (de, ate)) as f32 >= COBRE * (ate.saturating_sub(de)) as f32
}

impl Juiz {
    /// O reconhecedor de comandos ouviu algo.
    pub fn comando(&mut self, f: Frase, agora: Instant) {
        // Tarde demais: a fala já virou texto ou outro comando.
        if f.de + (f.ate.saturating_sub(f.de)) / 2 < self.resolvido {
            return;
        }
        let Some(t) = self.falas.iter_mut().max_by_key(|t| comum((f.de, f.ate), (t.0, t.1))).filter(|t| comum((f.de, f.ate), (t.0, t.1)) > 0) else {
            return self.comandos.push((f, agora));
        };
        // Um pedaço de uma frase maior não é comando.
        if t.2 == Destino::Aberta && cobre(&f, t.0, t.1) {
            t.2 = Destino::Comando(f);
        }
    }

    /// Uma fala terminou.
    pub fn fala(&mut self, de: u64, ate: u64) {
        let (tocam, resto): (Vec<_>, Vec<_>) = self.comandos.drain(..).partition(|c| comum((c.0.de, c.0.ate), (de, ate)) > 0);
        self.comandos = resto;
        let f = tocam.into_iter().map(|c| c.0).find(|f| cobre(f, de, ate));
        self.falas.push_back((de, ate, f.map_or(Destino::Aberta, Destino::Comando)));
    }

    /// O texto de uma fala chegou. Não vale se ela já é um comando.
    pub fn texto(&mut self, de: u64, ate: u64, texto: Option<String>) {
        if let Some(t) = self.falas.iter_mut().find(|t| (t.0, t.1, &t.2) == (de, ate, &Destino::Aberta)) {
            t.2 = Destino::Texto(texto);
        }
    }

    /// A próxima coisa a fazer, na ordem em que foi dita: a vírgula não pode sair antes da frase
    /// que ainda está sendo calculada. Só os comandos `urgentes` furam a fila.
    pub fn tirar(&mut self, urgente: impl Fn(&Frase) -> bool) -> Option<Saida> {
        let i = self.falas.iter().position(|t| matches!(&t.2, Destino::Comando(f) if urgente(f))).unwrap_or(0);
        if self.falas.get(i)?.2 == Destino::Aberta {
            return None;
        }
        let (de, ate, d) = self.falas.remove(i)?;
        if i == 0 {
            self.resolvido = ate;
        }
        match d {
            Destino::Comando(f) => Some(Saida::Comando(f)),
            Destino::Texto(texto) => Some(Saida::Texto { de, texto }),
            Destino::Aberta => None,
        }
    }

    /// Esquece comandos que ficaram sem fala.
    pub fn tique(&mut self, agora: Instant) {
        // Enquanto a pessoa fala sem parar, a fala em volta do comando ainda não fechou: quando
        // fechar, ele não vai ocupar a maior parte dela. Por isso pode sair daqui sem perda.
        self.comandos.retain(|c| agora.duration_since(c.1) < ESPERA);
    }
}

/// Deixa só o que é texto. Quebra de linha, tabulação e outros controles viram espaço: num chat ou
/// num terminal, uma quebra de linha enviaria o que foi escrito.
pub fn limpo(t: &str) -> String {
    let invisivel = |c: char| matches!(c, '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{206F}' | '\u{FEFF}');
    let s: String = t.chars().filter(|c| !invisivel(*c)).map(|c| if c.is_control() { ' ' } else { c }).collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod testes {
    use super::*;

    fn f(t: &str, de: u64, ate: u64) -> Frase {
        Frase { texto: t.into(), de, ate, confianca: 0.9, pior_palavra: 0.9, cobertura: 1.0, ..Default::default() }
    }

    /// Tudo o que já dá para fazer: comandos entre colchetes.
    fn sai(j: &mut Juiz) -> Vec<String> {
        std::iter::from_fn(|| j.tirar(|f| f.texto == "desligar o microfone"))
            .map(|s| match s {
                Saida::Comando(f) => format!("[{}]", f.texto),
                Saida::Texto { texto, .. } => texto.unwrap_or("?".into()),
            })
            .collect()
    }

    #[test]
    fn comando_sozinho_executa_e_nao_escreve() {
        // O comando pode chegar antes ou depois de a fala fechar.
        let (mut j, t) = (Juiz::default(), Instant::now());
        j.comando(f("dormir", 16_000, 24_000), t);
        assert!(sai(&mut j).is_empty(), "espera a fala fechar");
        j.fala(15_000, 25_600);
        assert_eq!(sai(&mut j), ["[dormir]"]);
        j.texto(15_000, 25_600, Some("Dormir.".into()));
        j.fala(50_000, 60_000);
        j.comando(f("vírgula", 51_000, 59_000), t);
        j.texto(50_000, 60_000, Some("Vírgula.".into()));
        // O mesmo comando não vale duas vezes.
        assert_eq!(sai(&mut j), ["[vírgula]"]);
        j.comando(f("vírgula", 51_000, 59_000), t);
        assert!(sai(&mut j).is_empty() && j.comandos.is_empty());
    }

    #[test]
    fn comando_no_meio_da_frase_e_texto() {
        let (mut j, t) = (Juiz::default(), Instant::now());
        // "acho que vou dormir mais cedo": só um pedaço parece comando.
        j.comando(f("dormir", 30_000, 38_000), t);
        j.fala(16_000, 64_000);
        j.texto(16_000, 64_000, Some("a".into()));
        assert_eq!(sai(&mut j), ["a"]);
        j.texto(16_000, 64_000, Some("a".into()));
        assert!(sai(&mut j).is_empty(), "não escreve duas vezes");
        // Com a fala já fechada, também.
        j.fala(100_000, 150_000);
        j.comando(f("desfazer", 100_000, 110_000), t);
        j.texto(100_000, 150_000, Some("b".into()));
        assert_eq!(sai(&mut j), ["b"]);
    }

    #[test]
    fn comando_atrasado_nao_age_sobre_o_que_ja_foi_escrito() {
        let (mut j, t) = (Juiz::default(), Instant::now());
        j.fala(0, 10_000);
        j.texto(0, 10_000, Some("a".into()));
        assert_eq!(sai(&mut j), ["a"]);
        j.comando(f("desfazer", 500, 9_500), t);
        j.fala(10_100, 20_000);
        assert!(sai(&mut j).is_empty());
    }

    #[test]
    fn sai_na_ordem_em_que_foi_dito() {
        let (mut j, t) = (Juiz::default(), Instant::now());
        j.fala(0, 50_000);
        j.fala(60_000, 70_000);
        j.comando(f("ponto final", 60_000, 70_000), t);
        assert!(sai(&mut j).is_empty(), "a frase de antes ainda não ficou pronta");
        j.texto(0, 50_000, Some("a".into()));
        assert_eq!(sai(&mut j), ["a", "[ponto final]"]);
        // Fechar o microfone não espera nada.
        j.fala(100_000, 150_000);
        j.fala(160_000, 170_000);
        j.comando(f("desligar o microfone", 160_000, 170_000), t);
        assert_eq!(sai(&mut j), ["[desligar o microfone]"]);
    }

    #[test]
    fn comando_sem_fala_e_esquecido() {
        let (mut j, t) = (Juiz::default(), Instant::now());
        j.comando(f("dormir", 0, 8_000), t);
        j.tique(t + Duration::from_secs(4));
        j.fala(0, 8_000);
        // Texto de uma fala que ninguém anunciou não é escrito.
        j.texto(90_000, 99_000, Some("x".into()));
        assert!(sai(&mut j).is_empty());
    }

    #[test]
    fn texto_nao_leva_tecla_escondida() {
        assert_eq!(limpo(" apaga tudo\r\n\tagora\u{1b}[A \u{202e}fim\u{0} "), "apaga tudo agora [A fim");
        assert_eq!(limpo("\n\r\t"), "");
        assert!(limpo("a\u{2028}b\u{85}c").chars().all(|c| !c.is_control() && c != '\u{2028}'));
    }
}
