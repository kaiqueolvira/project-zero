//! De um item da tela para a frase falada: tipo, estado, posição, pontuação e letras.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub nome: String,
    /// Tipo de controle do UI Automation (50000 em diante).
    pub tipo: i32,
    /// Texto próprio do programa para o tipo, quando foge do padrão.
    pub tipo_texto: String,
    pub valor: String,
    pub marcado: Option<Marca>,
    pub expandido: Option<bool>,
    pub selecionado: bool,
    pub selecionavel: bool,
    pub ligado: bool,
    pub focavel: bool,
    pub senha: bool,
    pub obrigatorio: bool,
    pub so_leitura: bool,
    pub fora: bool,
    /// 1 a 9 quando é título.
    pub titulo: i32,
    /// Nome do marco da página ("principal", "navegação").
    pub marco: String,
    pub posicao: Option<(i32, i32)>,
    pub nivel: i32,
    pub descricao: String,
    pub atalho: String,
    pub ret: (i32, i32, i32, i32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marca {
    Nao,
    Sim,
    Meio,
}

pub const BOTAO: i32 = 50000;
pub const CAIXA: i32 = 50002;
pub const COMBO: i32 = 50003;
pub const EDICAO: i32 = 50004;
pub const LINK: i32 = 50005;
pub const IMAGEM: i32 = 50006;
pub const ITEM_LISTA: i32 = 50007;
pub const LISTA: i32 = 50008;
pub const RADIO: i32 = 50013;
pub const BARRA_STATUS: i32 = 50017;
pub const TEXTO: i32 = 50020;
pub const GRUPO: i32 = 50026;
pub const GRADE: i32 = 50028;
pub const DOCUMENTO: i32 = 50030;
pub const JANELA: i32 = 50032;
pub const PAINEL: i32 = 50033;
pub const TABELA: i32 = 50036;

pub fn tipo(t: i32) -> &'static str {
    match t {
        BOTAO => "botão",
        50001 => "calendário",
        CAIXA => "caixa de seleção",
        COMBO => "caixa de combinação",
        EDICAO => "edição",
        LINK => "link",
        IMAGEM => "imagem",
        ITEM_LISTA => "item de lista",
        LISTA => "lista",
        50009 => "menu",
        50010 => "barra de menus",
        50011 => "item de menu",
        50012 => "barra de progresso",
        RADIO => "botão de opção",
        50014 => "barra de rolagem",
        50015 => "controle deslizante",
        50016 => "seletor de número",
        BARRA_STATUS => "barra de status",
        50018 => "guias",
        50019 => "guia",
        50021 => "barra de ferramentas",
        50022 => "dica",
        50023 => "árvore",
        50024 => "item de árvore",
        GRUPO => "grupo",
        50027 => "alça",
        GRADE => "grade",
        50029 => "item",
        DOCUMENTO => "documento",
        50031 => "botão de divisão",
        JANELA => "janela",
        50034 => "cabeçalho",
        50035 => "item de cabeçalho",
        TABELA => "tabela",
        50037 => "barra de título",
        50038 => "separador",
        50040 => "barra de aplicativo",
        _ => "",
    }
}

impl Item {
    /// Vale parar neste item ao navegar? Painéis sem nome só atrapalham.
    pub fn interessa(&self) -> bool {
        if self.fora {
            return false;
        }
        let vazio = self.nome.trim().is_empty() && self.valor.is_empty();
        match self.tipo {
            PAINEL | GRUPO | JANELA | 50025 | 50014 | 50027 | 50037 | 50038 => !vazio && (self.focavel || self.titulo > 0 || !self.marco.is_empty()),
            TEXTO | IMAGEM => !vazio,
            _ => !vazio || self.focavel,
        }
    }

    fn tipo_falado(&self) -> String {
        if self.titulo > 0 {
            return format!("título nível {}", self.titulo);
        }
        if !self.marco.is_empty() {
            return format!("marco {}", self.marco);
        }
        // O texto do programa só ganha do nosso quando o tipo é genérico.
        let nosso = tipo(self.tipo);
        if nosso.is_empty() || self.tipo == GRUPO { if self.tipo_texto.is_empty() { nosso.into() } else { self.tipo_texto.clone() } } else { nosso.into() }
    }

    fn estados(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        match (self.marcado, self.tipo) {
            (Some(Marca::Sim), BOTAO) => v.push("ligado".into()),
            (Some(Marca::Nao), BOTAO) => v.push("desligado".into()),
            (Some(Marca::Sim), _) => v.push("marcado".into()),
            (Some(Marca::Nao), _) => v.push("desmarcado".into()),
            (Some(Marca::Meio), _) => v.push("parcialmente marcado".into()),
            _ => {}
        }
        match self.expandido {
            Some(true) => v.push("expandido".into()),
            Some(false) => v.push("recolhido".into()),
            None => {}
        }
        if self.selecionado && self.tipo != RADIO {
            v.push("selecionado".into());
        } else if self.selecionado {
            v.push("marcado".into());
        } else if self.selecionavel && self.tipo == RADIO {
            v.push("desmarcado".into());
        } else if self.selecionavel && self.focavel && self.tipo == ITEM_LISTA {
            v.push("não selecionado".into());
        }
        if !self.ligado {
            v.push("desativado".into());
        }
        if self.obrigatorio {
            v.push("obrigatório".into());
        }
        if self.so_leitura && self.tipo == EDICAO {
            v.push("somente leitura".into());
        }
        v
    }

    /// A frase, com mais detalhe conforme o nível.
    pub fn dizer(&self, nivel: i32) -> String {
        let mut v: Vec<String> = Vec::new();
        let mut por = |t: &str| {
            let t = t.trim();
            if !t.is_empty() {
                v.push(t.to_string());
            }
        };
        por(&self.nome);
        // Texto comum não precisa dizer que é texto.
        if nivel >= 2 && self.tipo != TEXTO || self.titulo > 0 && nivel >= 2 {
            por(&self.tipo_falado());
        }
        if self.senha {
            por("senha");
        } else if self.valor.trim() != self.nome.trim() {
            por(&self.valor);
        }
        if nivel >= 3 {
            for e in self.estados() {
                por(&e);
            }
        } else if self.marcado.is_some() || !self.ligado {
            // Estado que muda o que a pessoa pode fazer nunca some.
            for e in self.estados().iter().filter(|e| !e.contains("selecionado")) {
                por(e);
            }
        }
        if nivel >= 4 {
            if let Some((a, b)) = self.posicao {
                por(&format!("{a} de {b}"));
            }
            if self.nivel > 0 && self.tipo == 50024 {
                por(&format!("nível {}", self.nivel));
            }
        }
        if nivel >= 5 {
            por(&self.descricao);
            if !self.atalho.is_empty() {
                por(&format!("atalho {}", self.atalho));
            }
        }
        if v.is_empty() { "sem nome".into() } else { v.join(", ") }
    }
}

const SINAIS: [(char, &str, i32); 34] = [
    ('@', "arroba", 1),
    ('#', "cerquilha", 1),
    ('$', "cifrão", 1),
    ('%', "por cento", 1),
    ('&', "e comercial", 1),
    ('*', "asterisco", 1),
    ('+', "mais", 1),
    ('=', "igual", 1),
    ('<', "menor que", 1),
    ('>', "maior que", 1),
    ('/', "barra", 1),
    ('\\', "barra invertida", 1),
    ('|', "barra vertical", 1),
    ('~', "til", 1),
    ('^', "circunflexo", 1),
    ('_', "sublinhado", 1),
    ('`', "acento grave", 2),
    ('(', "abre parênteses", 2),
    (')', "fecha parênteses", 2),
    ('[', "abre colchetes", 2),
    (']', "fecha colchetes", 2),
    ('{', "abre chaves", 2),
    ('}', "fecha chaves", 2),
    ('"', "aspas", 2),
    ('“', "abre aspas", 2),
    ('”', "fecha aspas", 2),
    (':', "dois pontos", 2),
    (';', "ponto e vírgula", 2),
    ('-', "hífen", 2),
    ('\'', "apóstrofo", 3),
    (',', "vírgula", 3),
    ('.', "ponto", 3),
    ('!', "exclamação", 3),
    ('?', "interrogação", 3),
];

fn sinal(c: char) -> Option<&'static str> {
    SINAIS.iter().find(|s| s.0 == c).map(|s| s.1)
}

/// Troca sinais por palavras conforme o nível. O sinal fica junto, para a voz manter a pausa.
pub fn pontuar(t: &str, nivel: i32) -> String {
    let mut s = String::with_capacity(t.len());
    for c in t.chars() {
        match SINAIS.iter().find(|x| x.0 == c && x.2 <= nivel) {
            Some((_, n, _)) => {
                s.push(' ');
                s += n;
                s.push(if matches!(c, ',' | '.' | '!' | '?' | ':' | ';') { c } else { ' ' });
            }
            None => s.push(c),
        }
    }
    s
}

pub fn letra(c: char, maiusculas: i32) -> String {
    let nome = match c {
        ' ' | '\u{a0}' => "espaço".to_string(),
        '\t' => "tabulação".into(),
        '\r' | '\n' => "nova linha".into(),
        c => match sinal(c) {
            Some(n) => n.into(),
            None => c.to_lowercase().collect(),
        },
    };
    if c.is_uppercase() && maiusculas == 1 { format!("{nome} maiúscula") } else { nome }
}

pub fn soletrar(t: &str, maiusculas: i32) -> String {
    t.trim().chars().take(400).map(|c| letra(c, maiusculas)).collect::<Vec<_>>().join(", ")
}

/// "a de Ana": tira a dúvida entre letras parecidas.
pub fn fonetica(c: char) -> String {
    const N: [&str; 26] = [
        "Ana", "Beatriz", "Carlos", "Daniel", "Eduardo", "Fernanda", "Gustavo", "Helena", "Igor", "João", "Karina", "Lucas", "Maria", "Natália", "Otávio", "Paulo", "Quitéria", "Rafael",
        "Sandra", "Tiago", "Úrsula", "Vitória", "Wilson", "Xavier", "Yara", "Zeca",
    ];
    let b = c.to_ascii_lowercase();
    if b.is_ascii_lowercase() { format!("{b} de {}", N[(b as u8 - b'a') as usize]) } else { letra(c, 1) }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn item() -> Item {
        Item { nome: "Salvar".into(), tipo: BOTAO, ligado: true, focavel: true, posicao: Some((2, 5)), descricao: "Grava".into(), atalho: "Ctrl+S".into(), ..Default::default() }
    }

    #[test]
    fn niveis_de_detalhe() {
        let i = item();
        assert_eq!(i.dizer(1), "Salvar");
        assert_eq!(i.dizer(3), "Salvar, botão");
        assert_eq!(i.dizer(4), "Salvar, botão, 2 de 5");
        assert_eq!(i.dizer(5), "Salvar, botão, 2 de 5, Grava, atalho Ctrl+S");
        assert_eq!(Item { ligado: false, ..item() }.dizer(1), "Salvar, desativado");
    }

    #[test]
    fn estados_e_senha() {
        let c = Item { nome: "Lembrar".into(), tipo: CAIXA, marcado: Some(Marca::Nao), ligado: true, ..Default::default() };
        assert_eq!(c.dizer(3), "Lembrar, caixa de seleção, desmarcado");
        let s = Item { nome: "Código".into(), tipo: EDICAO, senha: true, valor: "1234".into(), ligado: true, ..Default::default() };
        assert!(!s.dizer(5).contains("1234"), "a senha nunca é falada");
        let t = Item { nome: "Notícias".into(), tipo: TEXTO, titulo: 2, ligado: true, ..Default::default() };
        assert_eq!(t.dizer(3), "Notícias, título nível 2");
        assert_eq!(Item { ligado: true, ..Default::default() }.dizer(1), "sem nome");
    }

    #[test]
    fn paineis_vazios_sao_pulados() {
        assert!(!Item { tipo: PAINEL, ..Default::default() }.interessa());
        assert!(item().interessa() && !Item { fora: true, ..item() }.interessa());
    }

    #[test]
    fn pontuacao_por_nivel() {
        assert_eq!(pontuar("a@b, c", 0), "a@b, c");
        assert_eq!(pontuar("a@b, c", 1), "a arroba b, c");
        assert_eq!(pontuar("oi.", 3), "oi ponto.");
    }

    #[test]
    fn letras() {
        assert_eq!(soletrar("Ab ", 1), "a maiúscula, b");
        assert_eq!(fonetica('M'), "m de Maria");
        assert_eq!(letra(' ', 0), "espaço");
    }
}
