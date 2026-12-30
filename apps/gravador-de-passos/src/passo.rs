//! Um passo gravado e as palavras que o descrevem.

use crate::gesto::{Botao, Gesto};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ret {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Ret {
    pub fn cruza(&self, o: &Ret) -> Option<Ret> {
        let (x0, y0) = (self.x.max(o.x), self.y.max(o.y));
        let x1 = self.x.saturating_add(self.w).min(o.x.saturating_add(o.w));
        let y1 = self.y.saturating_add(self.h).min(o.y.saturating_add(o.h));
        (x1 > x0 && y1 > y0).then(|| Ret { x: x0, y: y0, w: x1 - x0, h: y1 - y0 })
    }
    pub fn une(&self, o: &Ret) -> Ret {
        let (x0, y0) = (self.x.min(o.x), self.y.min(o.y));
        let x1 = self.x.saturating_add(self.w).max(o.x.saturating_add(o.w));
        let y1 = self.y.saturating_add(self.h).max(o.y.saturating_add(o.h));
        Ret { x: x0, y: y0, w: x1 - x0, h: y1 - y0 }
    }
    /// O mesmo retângulo contado a partir do canto de `o`.
    pub fn dentro_de(&self, o: &Ret) -> Ret {
        Ret { x: self.x.saturating_sub(o.x), y: self.y.saturating_sub(o.y), ..*self }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Passo {
    pub id: u32,
    /// Nome do arquivo na pasta da gravação. Trocar a imagem (tapar, recortar) troca o nome.
    pub imagem: Option<String>,
    /// Por que não há imagem; vazio quando há, ou quando não era para haver.
    pub motivo: String,
    /// Milissegundos desde 1970.
    pub quando: i64,
    /// Só o nome do executável, nunca o caminho.
    pub programa: String,
    pub janela: String,
    pub descricao: String,
    pub comentario: String,
}

impl Passo {
    fn local(&self) -> Option<chrono::DateTime<chrono::Local>> {
        chrono::DateTime::from_timestamp_millis(self.quando).map(|d| d.with_timezone(&chrono::Local))
    }
    pub fn hora(&self) -> String {
        self.local().map(|d| d.format("%H:%M:%S").to_string()).unwrap_or_default()
    }
    pub fn data_hora(&self) -> String {
        self.local().map(|d| d.format("%d/%m/%Y %H:%M:%S").to_string()).unwrap_or_default()
    }
}

/// O que a acessibilidade do Windows disse sobre o lugar do clique.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Alvo {
    /// Já passou por `nome_permitido`: nunca é o conteúdo de um campo.
    pub nome: String,
    /// Número do tipo de controle da UI Automation.
    pub tipo: i32,
    /// Onde se digita. O `nome`, aí, é o do rótulo do campo.
    pub campo: bool,
    pub ret: Option<Ret>,
}

/// Há um campo de senha na janela?
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Senha {
    Nao,
    Sim,
    /// Não respondeu, demorou ou deu erro. Vale como "sim".
    #[default]
    NaoSei,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resposta {
    pub alvo: Option<Alvo>,
    pub senha: Senha,
}

pub const EDICAO: i32 = 50004;
pub const DOCUMENTO: i32 = 50030;
const COMBO: i32 = 50003;
const GIRO: i32 = 50016;
const TEXTO: i32 = 50020;

/// O tipo é um lugar onde se digita?
pub fn e_campo(tipo: i32) -> bool {
    matches!(tipo, EDICAO | DOCUMENTO)
}

/// O nome deste controle pode ser guardado? Só quando não há como ele ser algo digitado:
/// dentro de um campo ou de um documento, o "nome" de um pedaço de texto é o próprio texto.
pub fn nome_permitido(tipo: i32, em_campo: bool, em_documento: bool) -> bool {
    if em_campo || e_campo(tipo) {
        return false;
    }
    match tipo {
        // Caixas em que também se digita: alguns programas põem o valor no nome.
        COMBO | GIRO => false,
        // Texto, grupo, painel e "outros" dentro de página ou documento podem ser o que se escreveu.
        TEXTO | 50025 | 50026 | 50033 => !em_documento,
        50000..=50040 => true,
        _ => false,
    }
}

pub fn tipo_texto(tipo: i32, campo: bool) -> &'static str {
    if campo {
        return "campo de texto";
    }
    match tipo {
        50000 | 50031 => "botão",
        50001 => "calendário",
        50002 => "caixa de seleção",
        COMBO => "caixa de combinação",
        50005 => "link",
        50006 => "imagem",
        50007 => "item de lista",
        50008 => "lista",
        50009 | 50010 => "menu",
        50011 => "item de menu",
        50012 => "barra de progresso",
        50013 => "botão de opção",
        50014 | 50027 => "barra de rolagem",
        50015 => "controle deslizante",
        GIRO => "controle numérico",
        50017 => "barra de status",
        50018 => "guias",
        50019 => "guia",
        TEXTO => "texto",
        50021 => "barra de ferramentas",
        50022 => "dica",
        50023 => "árvore",
        50024 => "item de árvore",
        50026 => "grupo",
        50028 => "grade",
        50029 => "item de dados",
        50032 => "janela",
        50033 => "painel",
        50034 => "cabeçalho",
        50035 => "item de cabeçalho",
        50036 => "tabela",
        50037 => "barra de título",
        _ => "",
    }
}

/// Uma linha só, sem caracteres de controle nem de direção de texto, com no máximo `max` letras.
pub fn uma_linha(s: &str, max: usize) -> String {
    let limpo: String = s.chars().map(|c| if c.is_control() || c.is_whitespace() { ' ' } else { c }).filter(|c| !invisivel(*c)).collect();
    let junto = limpo.split(' ').filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    if junto.chars().count() <= max {
        return junto;
    }
    let mut r: String = junto.chars().take(max.saturating_sub(1)).collect();
    r.truncate(r.trim_end().len());
    r + "…"
}

/// Marcas que mudam a ordem da escrita ou não aparecem: poderiam disfarçar um texto.
pub fn invisivel(c: char) -> bool {
    matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}')
}

/// Troca nome de usuário, nome do PC e pasta pessoal, que aparecem em títulos de janela.
pub struct Dono {
    pasta: String,
    usuario: String,
    pc: String,
}

impl Dono {
    pub fn novo(pasta: &str, usuario: &str, pc: &str) -> Dono {
        Dono { pasta: pasta.into(), usuario: usuario.into(), pc: pc.into() }
    }
    pub fn deste_pc() -> Dono {
        let v = |n: &str| std::env::var(n).unwrap_or_default();
        Dono::novo(&v("USERPROFILE"), &v("USERNAME"), &v("COMPUTERNAME"))
    }
    pub fn tira(&self, s: &str) -> String {
        let s = troca(s, &self.pasta, "%USERPROFILE%");
        let s = troca(&s, &self.usuario, "[usuário]");
        troca(&s, &self.pc, "[PC]")
    }
}

/// Troca palavras inteiras, sem ligar para maiúsculas. Nomes de 1 ou 2 letras ficam: trocá-los
/// estragaria palavras comuns.
fn troca(s: &str, de: &str, para: &str) -> String {
    let alvo: Vec<char> = de.chars().flat_map(char::to_lowercase).collect();
    if alvo.len() < 3 {
        return s.into();
    }
    let v: Vec<char> = s.chars().collect();
    let igual = |c: char, d: char| c.to_lowercase().eq(std::iter::once(d));
    let (mut r, mut i) = (String::new(), 0);
    while i < v.len() {
        let fim = i + alvo.len();
        let casa = v.get(i..fim).is_some_and(|p| p.iter().zip(&alvo).all(|(c, d)| igual(*c, *d)))
            && !(i > 0 && v[i - 1].is_alphanumeric())
            && !v.get(fim).is_some_and(|c| c.is_alphanumeric());
        if casa {
            r += para;
            i = fim;
        } else {
            r.push(v[i]);
            i += 1;
        }
    }
    r
}

pub fn descreve(g: Gesto, alvo: Option<&Alvo>, janela: &str) -> String {
    let botao = |b: Botao| match b {
        Botao::Esquerdo => "botão esquerdo",
        Botao::Direito => "botão direito",
        Botao::Meio => "botão do meio",
    };
    let acao = match g {
        Gesto::Clique(b) => format!("Clique com o {}", botao(b)),
        Gesto::Duplo => "Clique duplo".into(),
        Gesto::Arrastar(b, ..) => format!("Arrastar com o {}", botao(b)),
        Gesto::Roda(n, h) => {
            let lado = match (n > 0, h) {
                (true, false) => "cima",
                (false, false) => "baixo",
                (true, true) => "a direita",
                (false, true) => "a esquerda",
            };
            format!("Rodar a roda do mouse para {lado}")
        }
    };
    let em = alvo.and_then(|a| {
        let t = tipo_texto(a.tipo, a.campo);
        match (a.nome.is_empty(), t.is_empty()) {
            (true, true) => None,
            (true, false) => Some(t.to_string()),
            (false, true) => Some(format!("\"{}\"", a.nome)),
            (false, false) if a.campo => Some(format!("{t} \"{}\"", a.nome)),
            (false, false) => Some(format!("\"{}\" ({t})", a.nome)),
        }
    });
    let mut r = acao;
    if let Some(e) = em {
        r += &format!(" em {e}");
    }
    if !janela.is_empty() {
        r += &format!(" em \"{janela}\"");
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descreve_como_no_pedido() {
        let a = Alvo { nome: "Salvar".into(), tipo: 50000, ..Default::default() };
        assert_eq!(descreve(Gesto::Clique(Botao::Esquerdo), Some(&a), "Sem título"), r#"Clique com o botão esquerdo em "Salvar" (botão) em "Sem título""#);
        let c = Alvo { nome: "Nome".into(), tipo: EDICAO, campo: true, ret: None };
        assert_eq!(descreve(Gesto::Duplo, Some(&c), "Cadastro"), r#"Clique duplo em campo de texto "Nome" em "Cadastro""#);
        assert_eq!(descreve(Gesto::Roda(-3, false), None, ""), "Rodar a roda do mouse para baixo");
        assert_eq!(descreve(Gesto::Roda(2, true), None, "X"), r#"Rodar a roda do mouse para a direita em "X""#);
        assert_eq!(descreve(Gesto::Arrastar(Botao::Esquerdo, 1, 1), Some(&Alvo { tipo: 1, ..Default::default() }), ""), "Arrastar com o botão esquerdo");
    }

    #[test]
    fn o_que_se_digita_nunca_vira_nome() {
        for t in [EDICAO, DOCUMENTO, COMBO, GIRO] {
            assert!(!nome_permitido(t, false, false), "{t}");
        }
        for t in 50000..=50040 {
            assert!(!nome_permitido(t, true, false), "{t} dentro de um campo");
        }
        // Um parágrafo num editor da web é um "texto" dentro de um "documento".
        assert!(!nome_permitido(TEXTO, false, true) && !nome_permitido(50026, false, true));
        assert!(nome_permitido(TEXTO, false, false));
        assert!(nome_permitido(50000, false, true), "botão de uma página");
        assert!(!nome_permitido(0, false, false) && !nome_permitido(99999, false, false));
    }

    #[test]
    fn tira_o_que_e_do_dono() {
        let d = Dono::novo(r"C:\Users\Fulana", "Fulana", "PC-DA-SALA");
        assert_eq!(d.tira(r"c:\users\fulana\Documentos"), r"%USERPROFILE%\Documentos");
        assert_eq!(d.tira("Pasta de fulana - pc-da-sala"), "Pasta de [usuário] - [PC]");
        assert_eq!(d.tira("Fulanas e Efulana"), "Fulanas e Efulana");
        assert_eq!(Dono::novo("", "", "").tira("nada muda"), "nada muda");
        assert_eq!(Dono::novo("", "eu", "").tira("eu e meu"), "eu e meu", "curto demais");
    }

    #[test]
    fn uma_linha_so() {
        assert_eq!(uma_linha("a\n\t b\u{202E}c  d", 80), "a bc d");
        assert_eq!(uma_linha("abcdef", 4), "abc…");
        assert_eq!(uma_linha("", 4), "");
    }

    #[test]
    fn retangulos() {
        let a = Ret { x: 0, y: 0, w: 10, h: 10 };
        assert_eq!(a.cruza(&Ret { x: 5, y: -5, w: 10, h: 10 }), Some(Ret { x: 5, y: 0, w: 5, h: 5 }));
        assert_eq!(a.cruza(&Ret { x: 10, y: 0, w: 5, h: 5 }), None);
        assert_eq!(a.une(&Ret { x: 20, y: 5, w: 5, h: 10 }), Ret { x: 0, y: 0, w: 25, h: 15 });
        // Vindo de fora, com números absurdos, não estoura.
        let _ = Ret { x: i32::MIN, y: 0, w: i32::MAX, h: 1 }.dentro_de(&Ret { x: 100, ..a });
    }

    #[test]
    fn passo_de_outra_versao_abre() {
        let p: Passo = serde_json::from_str(r#"{"id":3,"novidade":true}"#).unwrap();
        assert_eq!((p.id, p.imagem, p.descricao.as_str()), (3, None, ""));
    }
}
