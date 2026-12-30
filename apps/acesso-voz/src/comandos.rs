//! Interpretador dos comandos falados: texto para ação, sem tocar em nada do Windows. A gramática
//! do reconhecedor (`frases.rs`) sai das mesmas listas, então o que dá para dizer e o que se
//! entende não se separam.

use crate::numeros::{ler, limpar};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Modo {
    /// O que for comando executa; o resto vira texto.
    #[default]
    Padrao,
    Comando,
    Ditado,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clique {
    Esquerdo,
    Direito,
    Duplo,
    Triplo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direcao {
    Cima,
    Baixo,
    Esquerda,
    Direita,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JanelaAcao {
    Fechar,
    Minimizar,
    Maximizar,
    Restaurar,
    /// Trazer para a frente.
    Trocar,
}

/// Trecho do texto do campo em foco.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trecho {
    /// O que já está selecionado (ou o último ditado).
    Isso,
    Tudo,
    PalavrasAntes(u32),
    PalavrasDepois(u32),
    LetrasAntes(u32),
    LetrasDepois(u32),
    LinhasAntes(u32),
    LinhasDepois(u32),
    /// Do cursor até o começo ou o fim do texto.
    AteInicio,
    AteFim,
    Linha,
    Paragrafo,
    /// Palavras escritas no campo.
    Escrito(String),
    /// Da primeira palavra até a segunda.
    Entre(String, String),
}

/// De quanto em quanto o cursor anda.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unidade {
    Letra,
    Palavra,
    Linha,
    Paragrafo,
}

/// Onde encaixar a janela na tela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encosto {
    Esquerda,
    Direita,
    /// (à direita, embaixo)
    Canto(bool, bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lugar {
    InicioTexto,
    FimTexto,
    InicioLinha,
    FimLinha,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Formato {
    Negrito,
    Italico,
    Sublinhado,
    Maiusculas,
    Minusculas,
    Iniciais,
}

/// Teclas de um atalho: modificadores e uma tecla, pelos nomes de `TECLAS`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Combo {
    pub mods: Vec<u16>,
    pub tecla: u16,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Acao {
    Acordar,
    Dormir,
    Desligar,
    Modo(Modo),
    AbrirApp(String),
    /// Sem nome: a janela da frente.
    Janela(JanelaAcao, Option<String>),
    Encaixar(Encosto),
    AreaDeTrabalho,
    ListarJanelas,
    Clicar(Clique, String),
    ClicarNumero(Clique, u32),
    ClicarAqui(Clique),
    MostrarNumeros,
    MostrarNumerosBarra,
    MostrarGrade,
    /// Entrar no quadrado 1 a 9 da grade.
    Grade(u32),
    GradeVoltar,
    Ocultar,
    Rolar(Direcao, u32),
    RolarSempre(Direcao),
    RolarTudo(Direcao),
    Parar,
    /// Rolagem ou mouse em andamento: mais rápido ou mais devagar.
    Velocidade(bool),
    MoverMouse(Direcao, u32),
    MoverSempre(Direcao),
    /// Do ponteiro até tantos pixels adiante.
    Arrastar(Direcao, u32),
    /// Deixa a tecla apertada até "soltar teclas".
    Segurar(u16),
    SoltarTeclas,
    MarcarArrasto,
    SoltarArrasto,
    Teclas(Combo, u32),
    Escrever(String),
    Pontuar(&'static str),
    Letra(char),
    Selecionar(Trecho),
    Desmarcar,
    Apagar(Trecho),
    Corrigir(Option<String>),
    IrPara(Lugar),
    /// Logo antes ou logo depois de uma palavra escrita.
    IrAo(bool, String),
    /// (unidade, para a frente, quantas)
    Andar(Unidade, bool, u32),
    Formatar(Formato),
    Copiar,
    Recortar,
    Colar,
    Desfazer,
    Refazer,
    Personalizado(usize),
    Ajuda,
    Guia,
    Vocabulario,
}

/// Risco de uma ação executada por engano. Define a confiança mínima.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Risco {
    Leve,
    Normal,
    /// Fecha, apaga ou pode perder trabalho.
    Alto,
}

impl Acao {
    /// Vale também no modo ditado.
    pub fn no_ditado(&self) -> bool {
        use Acao::*;
        match self {
            Modo(_) | Dormir | Desligar | Pontuar(_) | Letra(_) | Desfazer => true,
            // Escolher outra forma de ouvir o que acabou de ser ditado.
            Corrigir(None) => true,
            Apagar(Trecho::LetrasAntes(1) | Trecho::PalavrasAntes(1)) => true,
            _ => false,
        }
    }

    pub fn risco(&self) -> Risco {
        use Acao::*;
        match self {
            Ocultar | Parar | Dormir | Desligar | Ajuda | Guia | Vocabulario | SoltarTeclas | Velocidade(_) | MostrarNumeros | MostrarNumerosBarra | MostrarGrade | GradeVoltar => Risco::Leve,
            Janela(JanelaAcao::Fechar, _) | Apagar(_) | Recortar | Personalizado(_) => Risco::Alto,
            // Alt+F4, Delete, Backspace e Ctrl+W/Q/X fecham ou apagam.
            Teclas(c, _) if c.perigoso() => Risco::Alto,
            Formatar(_) | Colar | Escrever(_) | Teclas(..) => Risco::Normal,
            _ => Risco::Normal,
        }
    }
}

impl Combo {
    fn perigoso(&self) -> bool {
        let ctrl = self.mods.contains(&CTRL);
        let alt = self.mods.contains(&ALT);
        matches!(self.tecla, 0x2E | 0x08)
            || (alt && self.tecla == 0x73)
            || (ctrl && matches!(self.tecla, 0x57 | 0x51 | 0x58 | 0x73))
    }

    pub fn nome(&self) -> String {
        self.mods.iter().chain([&self.tecla]).map(|v| nome_tecla(*v)).collect::<Vec<_>>().join("+")
    }
}

/// Confiança mínima por risco. `ajuste` (-0,2 a 0,2) vem das configurações, mas nunca deixa o
/// limiar cair abaixo do piso, e o das ações de risco alto é sempre o maior.
pub fn limiar(r: Risco, ajuste: f32) -> f32 {
    let (base, piso) = match r {
        Risco::Leve => (0.45, 0.40),
        Risco::Normal => (0.55, 0.50),
        Risco::Alto => (0.70, 0.65),
    };
    (base + ajuste.clamp(-0.2, 0.2)).clamp(piso, 0.95)
}

pub const CTRL: u16 = 0x11;
pub const SHIFT: u16 = 0x10;
pub const ALT: u16 = 0x12;
pub const WIN: u16 = 0x5B;

pub const MODS: &[(&str, u16)] = &[
    ("control", CTRL), ("controle", CTRL), ("ctrl", CTRL), ("shift", SHIFT), ("alt", ALT), ("windows", WIN), ("win", WIN),
];

/// Teclas pelo nome falado. O primeiro nome de cada código é o mostrado.
pub const TECLAS: &[(&str, u16)] = &[
    ("enter", 0x0D), ("escape", 0x1B), ("esc", 0x1B), ("tab", 0x09), ("espaço", 0x20), ("backspace", 0x08),
    ("delete", 0x2E), ("insert", 0x2D), ("home", 0x24), ("end", 0x23), ("page up", 0x21), ("page down", 0x22),
    ("seta para cima", 0x26), ("seta para baixo", 0x28), ("seta para a esquerda", 0x25), ("seta para a direita", 0x27),
    ("print screen", 0x2C), ("menu", 0x5D),
];

/// Nome falado das letras. "agá", "erre"...
pub const LETRAS: &[(char, &str)] = &[
    ('a', "a"), ('b', "bê"), ('c', "cê"), ('d', "dê"), ('e', "é"), ('f', "efe"), ('g', "gê"), ('h', "agá"),
    ('i', "i"), ('j', "jota"), ('k', "cá"), ('l', "ele"), ('m', "eme"), ('n', "ene"), ('o', "ó"), ('p', "pê"),
    ('q', "quê"), ('r', "erre"), ('s', "esse"), ('t', "tê"), ('u', "u"), ('v', "vê"), ('w', "dáblio"),
    ('x', "xis"), ('y', "ípsilon"), ('z', "zê"),
];

/// Pontuação falada e o que ela escreve.
pub const PONTOS: &[(&str, &str)] = &[
    ("vírgula", ","), ("ponto", "."), ("ponto final", "."), ("ponto e vírgula", ";"), ("dois pontos", ":"),
    ("ponto de interrogação", "?"), ("interrogação", "?"), ("ponto de exclamação", "!"), ("exclamação", "!"),
    ("reticências", "..."), ("travessão", "—"), ("hífen", "-"), ("abre aspas", "“"), ("fecha aspas", "”"),
    ("abre parênteses", "("), ("fecha parênteses", ")"), ("barra", "/"), ("arroba", "@"), ("cerquilha", "#"),
    ("asterisco", "*"), ("por cento", "%"), ("cifrão", "$"), ("e comercial", "&"), ("sublinhado", "_"),
    ("abre colchetes", "["), ("fecha colchetes", "]"), ("abre chaves", "{"), ("fecha chaves", "}"), ("apóstrofo", "'"),
    ("barra invertida", "\\"), ("barra vertical", "|"), ("sinal de mais", "+"), ("sinal de menos", "-"), ("sinal de igual", "="),
    ("sinal de menor", "<"), ("sinal de maior", ">"), ("símbolo de grau", "°"), ("símbolo de til", "~"),
    ("símbolo de euro", "€"), ("símbolo de parágrafo", "§"), ("três pontos", "..."),
    ("espaço", " "), ("nova linha", "\n"), ("novo parágrafo", "\n\n"),
];

pub fn nome_tecla(v: u16) -> String {
    match v {
        CTRL => "Ctrl".into(),
        SHIFT => "Shift".into(),
        ALT => "Alt".into(),
        WIN => "Win".into(),
        0x30..=0x39 | 0x41..=0x5A => (v as u8 as char).to_string(),
        0x70..=0x7B => format!("F{}", v - 0x6F),
        _ => {
            let n = TECLAS.iter().find(|t| t.1 == v).map_or("?", |t| t.0);
            n[..1].to_uppercase() + &n[1..]
        }
    }
}

fn acha_tecla(s: &str) -> Option<u16> {
    if let Some(t) = TECLAS.iter().find(|t| limpar(t.0) == s) {
        return Some(t.1);
    }
    if let Some(n) = s.strip_prefix("f ").or(s.strip_prefix("efe ")).and_then(ler).filter(|n| (1..=12).contains(n)) {
        return Some(0x6F + n as u16);
    }
    if let Some(n) = s.strip_prefix('f').and_then(|n| n.parse::<u16>().ok()).filter(|n| (1..=12).contains(n)) {
        return Some(0x6F + n);
    }
    if let Some(c) = acha_letra(s) {
        return Some(c.to_ascii_uppercase() as u16);
    }
    ler(s).filter(|n| *n < 10).map(|n| 0x30 + n as u16)
}

pub fn acha_letra(s: &str) -> Option<char> {
    let mut c = s.chars();
    if let (Some(x), None) = (c.next(), c.next())
        && x.is_ascii_lowercase()
    {
        return Some(x);
    }
    LETRAS.iter().find(|l| l.1.chars().count() > 1 && limpar(l.1) == s).map(|l| l.0)
}

/// Lê "control shift t", "alt+f4", "windows d", "enter".
pub fn combo(s: &str) -> Option<Combo> {
    let mut s = limpar(s).replace('+', " ").replace(" mais ", " ");
    while s.contains("  ") {
        s = s.replace("  ", " ");
    }
    let mut resto = s.trim();
    let mut mods = Vec::new();
    loop {
        // O nome mais comprido primeiro, senão "ctrl" nunca perde para "c".
        let achou = MODS.iter().find_map(|(n, v)| Some((resto.strip_prefix(n)?.strip_prefix(' ')?, *v)));
        let Some((r, v)) = achou else { break };
        if !mods.contains(&v) {
            mods.push(v);
        }
        resto = r;
    }
    let tecla = match acha_tecla(resto) {
        Some(t) => t,
        // "pressionar windows" sozinho abre o menu Iniciar.
        None if resto == "windows" && mods.is_empty() => WIN,
        None if resto == "alt" && mods.is_empty() => ALT,
        None => return None,
    };
    Some(Combo { mods, tecla })
}

/// Comando que a pessoa criou.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Personalizado {
    pub frase: String,
    pub passos: Vec<Passo>,
    #[serde(default = "sim")]
    pub ativo: bool,
}
fn sim() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Passo {
    Texto(String),
    Teclas(String),
    /// Arquivo, pasta ou endereço http(s).
    Abrir(String),
    /// Espera em ms entre passos.
    Esperar(u32),
}

impl Passo {
    pub fn conferir(&self) -> Result<(), String> {
        match self {
            Passo::Texto(t) if t.is_empty() => Err("Escreva o texto.".into()),
            Passo::Teclas(t) => combo(t).map(|_| ()).ok_or(format!("Não conheço o atalho \"{t}\". Exemplo: ctrl+shift+t")),
            Passo::Abrir(a) => conferir_abrir(a),
            Passo::Esperar(ms) if *ms > 10_000 => Err("A espera vai até 10 segundos.".into()),
            _ => Ok(()),
        }
    }
}

/// Só caminhos absolutos do computador e endereços http(s).
pub fn conferir_abrir(a: &str) -> Result<(), String> {
    let b = a.to_ascii_lowercase();
    if b.starts_with("https://") || b.starts_with("http://") {
        return if a.contains(char::is_whitespace) || a.len() < 11 { Err("Endereço inválido.".into()) } else { Ok(()) };
    }
    if a.contains("://") || a.starts_with(r"\\") {
        return Err("Só abro endereços http(s) e arquivos deste computador.".into());
    }
    if !std::path::Path::new(a).is_absolute() {
        return Err("Use o caminho completo do arquivo.".into());
    }
    Ok(())
}

/// Confere uma frase nova: não pode ser vazia, repetida nem esconder um comando do app.
pub fn conferir_frase(frase: &str, outros: &[Personalizado]) -> Result<(), String> {
    let f = limpar(frase);
    if f.chars().count() < 3 {
        return Err("Escreva uma frase com pelo menos 3 letras.".into());
    }
    if outros.iter().any(|p| limpar(&p.frase) == f) {
        return Err("Já existe um comando seu com essa frase.".into());
    }
    match comando(&f) {
        Some(_) => Err("Essa frase já é um comando do app.".into()),
        None => Ok(()),
    }
}

/// O que o interpretador precisa saber do momento.
#[derive(Clone, Debug, Default)]
pub struct Contexto<'a> {
    pub modo: Modo,
    pub dormindo: bool,
    pub numeros: bool,
    pub grade: bool,
    /// As opções de "corrigir" estão na tela: os números delas valem até no ditado.
    pub opcoes: bool,
    pub personalizados: &'a [Personalizado],
}

#[derive(Clone, Debug, PartialEq)]
pub enum Leitura {
    Faz(Acao),
    /// Estava dormindo e não foi "acordar".
    Dormindo,
    NaoEntendi,
}

/// Do texto reconhecido à ação, conforme o modo.
pub fn interpretar(texto: &str, c: &Contexto) -> Leitura {
    let s = limpar(texto);
    if s.is_empty() {
        return Leitura::NaoEntendi;
    }
    let cmd = comando(&s);
    if c.dormindo {
        return match cmd {
            Some(a @ (Acao::Acordar | Acao::Desligar)) => Leitura::Faz(a),
            _ => Leitura::Dormindo,
        };
    }
    // No ditado só passam o que escreve, o que apaga o que acabou de ser escrito, a troca de modo
    // e o que controla o próprio microfone.
    if c.modo == Modo::Ditado {
        if c.opcoes {
            if let Some(n) = ler(&s) {
                return Leitura::Faz(Acao::ClicarNumero(Clique::Esquerdo, n));
            }
            if cmd == Some(Acao::Ocultar) {
                return Leitura::Faz(Acao::Ocultar);
            }
        }
        if let Some(i) = c.personalizados.iter().position(|p| p.ativo && limpar(&p.frase) == s) {
            return Leitura::Faz(Acao::Personalizado(i));
        }
        return Leitura::Faz(match cmd {
            Some(a) if a.no_ditado() => a,
            Some(Acao::Escrever(t)) if s.starts_with("digitar numero ") => Acao::Escrever(t),
            _ => Acao::Escrever(texto.trim().into()),
        });
    }
    // Um número sozinho vale quando a grade ou os números estão na tela.
    if let Some(n) = ler(&s) {
        if c.grade {
            return if (1..=9).contains(&n) { Leitura::Faz(Acao::Grade(n)) } else { Leitura::NaoEntendi };
        }
        if c.numeros {
            return Leitura::Faz(Acao::ClicarNumero(Clique::Esquerdo, n));
        }
    }
    if c.grade && matches!(s.as_str(), "voltar" | "desfazer") {
        return Leitura::Faz(Acao::GradeVoltar);
    }
    if let Some(i) = c.personalizados.iter().position(|p| p.ativo && limpar(&p.frase) == s) {
        return Leitura::Faz(Acao::Personalizado(i));
    }
    match cmd {
        Some(a) => Leitura::Faz(a),
        None if c.modo == Modo::Padrao => Leitura::Faz(Acao::Escrever(texto.trim().into())),
        None => Leitura::NaoEntendi,
    }
}

/// Frases fixas. A gramática e a ajuda usam esta mesma lista.
pub fn fixos() -> Vec<(&'static str, Acao)> {
    use Acao::*;
    let k = |s: &str| Teclas(combo(s).expect(s), 1);
    vec![
        ("acordar", Acordar), ("acorde", Acordar), ("começar a ouvir", Acordar),
        ("dormir", Dormir), ("durma", Dormir), ("parar de ouvir", Dormir),
        ("desligar microfone", Desligar), ("desligar o microfone", Desligar),
        ("modo comando", Modo(self::Modo::Comando)), ("modo de comando", Modo(self::Modo::Comando)),
        ("modo ditado", Modo(self::Modo::Ditado)), ("modo de ditado", Modo(self::Modo::Ditado)),
        ("modo padrão", Modo(self::Modo::Padrao)),
        ("mostrar números", MostrarNumeros), ("mostrar os números", MostrarNumeros),
        ("ocultar números", Ocultar), ("esconder números", Ocultar), ("ocultar grade", Ocultar), ("esconder grade", Ocultar),
        ("ocultar", Ocultar), ("cancelar", Ocultar),
        ("mostrar grade", MostrarGrade), ("mostrar a grade", MostrarGrade), ("voltar grade", GradeVoltar),
        ("mostrar área de trabalho", AreaDeTrabalho), ("ir para a área de trabalho", AreaDeTrabalho),
        ("mostrar janelas", ListarJanelas), ("listar janelas", ListarJanelas),
        ("fechar janela", Janela(JanelaAcao::Fechar, None)), ("fechar esta janela", Janela(JanelaAcao::Fechar, None)),
        ("minimizar janela", Janela(JanelaAcao::Minimizar, None)), ("minimizar", Janela(JanelaAcao::Minimizar, None)),
        ("maximizar janela", Janela(JanelaAcao::Maximizar, None)), ("maximizar", Janela(JanelaAcao::Maximizar, None)),
        ("restaurar janela", Janela(JanelaAcao::Restaurar, None)), ("restaurar", Janela(JanelaAcao::Restaurar, None)),
        ("clicar", ClicarAqui(Clique::Esquerdo)), ("clicar aqui", ClicarAqui(Clique::Esquerdo)),
        ("clique duplo", ClicarAqui(Clique::Duplo)), ("clicar duas vezes", ClicarAqui(Clique::Duplo)),
        ("clicar três vezes", ClicarAqui(Clique::Triplo)), ("clique triplo", ClicarAqui(Clique::Triplo)),
        ("clicar com o direito", ClicarAqui(Clique::Direito)), ("botão direito", ClicarAqui(Clique::Direito)),
        ("marcar", MarcarArrasto), ("arrastar", SoltarArrasto), ("soltar aqui", SoltarArrasto),
        ("parar", Parar), ("parar de rolar", Parar), ("parar de mover", Parar),
        ("mais rápido", Velocidade(true)), ("mais devagar", Velocidade(false)),
        ("rolar até o começo", RolarTudo(Direcao::Cima)), ("rolar até o fim", RolarTudo(Direcao::Baixo)),
        ("soltar teclas", SoltarTeclas), ("soltar as teclas", SoltarTeclas),
        ("encaixar à esquerda", Encaixar(Encosto::Esquerda)), ("encaixar à direita", Encaixar(Encosto::Direita)),
        ("encaixar no canto superior esquerdo", Encaixar(Encosto::Canto(false, false))),
        ("encaixar no canto superior direito", Encaixar(Encosto::Canto(true, false))),
        ("encaixar no canto inferior esquerdo", Encaixar(Encosto::Canto(false, true))),
        ("encaixar no canto inferior direito", Encaixar(Encosto::Canto(true, true))),
        ("mostrar números na barra de tarefas", MostrarNumerosBarra),
        ("selecionar até o começo", Selecionar(Trecho::AteInicio)), ("selecionar até o fim", Selecionar(Trecho::AteFim)),
        ("apagar até o começo", Apagar(Trecho::AteInicio)), ("apagar até o fim", Apagar(Trecho::AteFim)),
        ("selecionar tudo", Selecionar(Trecho::Tudo)), ("selecionar isso", Selecionar(Trecho::Isso)),
        ("selecionar linha", Selecionar(Trecho::Linha)), ("selecionar parágrafo", Selecionar(Trecho::Paragrafo)),
        ("desmarcar", Desmarcar), ("cancelar seleção", Desmarcar),
        ("apagar isso", Apagar(Trecho::Isso)), ("apagar tudo", Apagar(Trecho::Tudo)),
        ("apagar linha", Apagar(Trecho::Linha)), ("apagar parágrafo", Apagar(Trecho::Paragrafo)),
        ("corrigir isso", Corrigir(None)), ("corrigir", Corrigir(None)),
        ("ir para o início", IrPara(Lugar::InicioTexto)), ("ir para o fim", IrPara(Lugar::FimTexto)),
        ("ir para o início da linha", IrPara(Lugar::InicioLinha)), ("ir para o fim da linha", IrPara(Lugar::FimLinha)),
        ("colocar em negrito", Formatar(Formato::Negrito)), ("negrito", Formatar(Formato::Negrito)),
        ("colocar em itálico", Formatar(Formato::Italico)), ("itálico", Formatar(Formato::Italico)),
        ("sublinhar", Formatar(Formato::Sublinhado)), ("sublinhar isso", Formatar(Formato::Sublinhado)),
        ("tudo em maiúsculas", Formatar(Formato::Maiusculas)), ("tudo em minúsculas", Formatar(Formato::Minusculas)),
        ("iniciais maiúsculas", Formatar(Formato::Iniciais)),
        ("copiar", Copiar), ("copiar isso", Copiar), ("recortar", Recortar), ("recortar isso", Recortar),
        ("colar", Colar), ("colar aqui", Colar), ("desfazer", Desfazer), ("desfazer isso", Desfazer), ("refazer", Refazer),
        ("mostrar comandos", Ajuda), ("o que posso dizer", Ajuda), ("ajuda", Ajuda), ("abrir guia", Guia),
        ("próximo campo", k("tab")), ("campo anterior", k("shift tab")), ("abrir menu iniciar", k("windows")),
        ("alternar janela", k("alt tab")), ("visão de tarefas", k("windows tab")),
        ("abrir pesquisa", k("windows s")), ("abrir notificações", k("windows n")), ("abrir configurações rápidas", k("windows a")),
        ("abrir vocabulário", Vocabulario), ("adicionar ao vocabulário", Vocabulario),
    ]
}

/// Tira um artigo do começo ("o bloco de notas").
fn sem_artigo(s: &str) -> &str {
    ["o ", "a ", "os ", "as "].iter().find_map(|a| s.strip_prefix(a)).unwrap_or(s)
}

fn direcao(s: &str) -> Option<Direcao> {
    Some(match s {
        "cima" => Direcao::Cima,
        "baixo" => Direcao::Baixo,
        "esquerda" | "a esquerda" => Direcao::Esquerda,
        "direita" | "a direita" => Direcao::Direita,
        _ => return None,
    })
}

/// "abrir X", "3 vezes" e o resto: comando completo já limpo, ou nada.
fn comando(s: &str) -> Option<Acao> {
    if let Some((_, a)) = fixos().into_iter().find(|(f, _)| limpar(f) == s) {
        return Some(a);
    }
    if let Some(p) = PONTOS.iter().find(|p| limpar(p.0) == s) {
        return Some(Acao::Pontuar(p.1));
    }
    let depois = |v: &[&str]| v.iter().find_map(|p| s.strip_prefix(p)).filter(|r| !r.is_empty());

    // Cliques: o tipo mais específico primeiro.
    for (inicio, tipo) in [
        (&["clicar tres vezes em ", "clicar tres vezes no ", "clicar tres vezes na "][..], Clique::Triplo),
        (&["clicar duas vezes em ", "clicar duas vezes no ", "clicar duas vezes na ", "clique duplo em "][..], Clique::Duplo),
        (&["clicar com o direito em ", "clicar com o direito no ", "clicar com o direito na "][..], Clique::Direito),
        (&["clicar em ", "clicar no ", "clicar na ", "clique em ", "tocar em "][..], Clique::Esquerdo),
    ] {
        if let Some(r) = depois(inicio) {
            let r = sem_artigo(r);
            let n = r.strip_prefix("numero ").unwrap_or(r);
            return Some(match ler(n) {
                Some(n) => Acao::ClicarNumero(tipo, n),
                None => Acao::Clicar(tipo, r.into()),
            });
        }
    }

    if let Some(r) = depois(&["rolar para ", "rolar "]) {
        if let Some(r) = r.strip_prefix("sempre para ") {
            return direcao(r).map(Acao::RolarSempre);
        }
        let (r, vezes) = tirar_vezes(r)?;
        return direcao(r).map(|d| Acao::Rolar(d, vezes));
    }
    // "mover para a direita 50"
    let distancia = |r: &str, padrao: u32| {
        ["cima", "baixo", "a esquerda", "a direita", "esquerda", "direita"].iter().find_map(|d| {
            let resto = r.strip_prefix(d)?;
            let px = if resto.is_empty() { padrao } else { ler(resto.trim())? };
            Some((direcao(d)?, px.clamp(1, 999)))
        })
    };
    if let Some(r) = depois(&["mover o mouse para ", "mover mouse para ", "mover para "]) {
        return distancia(r, 40).map(|(d, n)| Acao::MoverMouse(d, n));
    }
    if let Some(r) = depois(&["mover sempre para ", "mover o mouse sempre para "]) {
        return direcao(r).map(Acao::MoverSempre);
    }
    if let Some(r) = depois(&["arrastar para "]) {
        return distancia(r, 100).map(|(d, n)| Acao::Arrastar(d, n));
    }
    if let Some(r) = depois(&["segurar "]) {
        return MODS.iter().find(|m| m.0 == r && m.1 != WIN).map(|m| Acao::Segurar(m.1));
    }
    for (inicio, frente) in [("avancar ", true), ("voltar ", false), ("descer ", true), ("subir ", false)] {
        if let Some(a) = depois(&[inicio]).and_then(|r| andar(r, frente, matches!(inicio, "descer " | "subir "))) {
            return Some(a);
        }
    }
    for (inicio, d) in [("ir para antes de ", false), ("ir para depois de ", true)] {
        if let Some(r) = depois(&[inicio]) {
            return Some(Acao::IrAo(d, r.into()));
        }
    }
    if let Some(r) = depois(&["pressionar ", "pressione ", "apertar "]) {
        let (r, vezes) = tirar_vezes(r)?;
        return combo(r).map(|c| Acao::Teclas(c, vezes));
    }
    if let Some(r) = depois(&["letra "]) {
        return acha_letra(r).map(Acao::Letra);
    }
    if let Some(r) = depois(&["maiuscula "]) {
        return acha_letra(r).map(|c| Acao::Letra(c.to_ascii_uppercase()));
    }
    if let Some(r) = depois(&["digitar numero "]) {
        return ler(r).map(|n| Acao::Escrever(n.to_string()));
    }
    if let Some(r) = depois(&["digitar ", "escrever "]) {
        return Some(Acao::Escrever(r.into()));
    }
    if let Some(r) = depois(&["selecionar "]) {
        return Some(Acao::Selecionar(trecho(r)));
    }
    if let Some(r) = depois(&["apagar ", "excluir "]) {
        return Some(Acao::Apagar(trecho(r)));
    }
    if let Some(r) = depois(&["corrigir "]) {
        return Some(Acao::Corrigir(Some(r.into())));
    }
    for (inicio, j) in [
        ("fechar ", JanelaAcao::Fechar), ("minimizar ", JanelaAcao::Minimizar), ("maximizar ", JanelaAcao::Maximizar),
        ("restaurar ", JanelaAcao::Restaurar), ("mudar para ", JanelaAcao::Trocar), ("trocar para ", JanelaAcao::Trocar),
        ("ir para ", JanelaAcao::Trocar),
    ] {
        if let Some(r) = depois(&[inicio]) {
            return Some(Acao::Janela(j, Some(sem_artigo(r).into())));
        }
    }
    depois(&["abrir ", "abra ", "iniciar "]).map(|r| Acao::AbrirApp(sem_artigo(r).into()))
}

/// "três palavras", "palavra", "duas linhas". `linhas`: só linha e parágrafo ("subir", "descer").
fn andar(s: &str, frente: bool, linhas: bool) -> Option<Acao> {
    let (n, nome) = match s.rsplit_once(' ') {
        Some((n, nome)) => (ler(n)?, nome),
        None => (1, s),
    };
    let u = match nome.trim_end_matches('s') {
        "letra" if !linhas => Unidade::Letra,
        "palavra" if !linhas => Unidade::Palavra,
        "linha" => Unidade::Linha,
        "paragrafo" => Unidade::Paragrafo,
        _ => return None,
    };
    (1..=50).contains(&n).then_some(Acao::Andar(u, frente, n))
}

/// "baixo 3 vezes" vira ("baixo", 3). Entre 1 e 50.
fn tirar_vezes(s: &str) -> Option<(&str, u32)> {
    let Some(r) = s.strip_suffix(" vezes").or(s.strip_suffix(" vez")) else { return Some((s, 1)) };
    // O número tem uma ou várias palavras: tenta do mais comprido para o mais curto.
    let palavras: Vec<usize> = r.match_indices(' ').map(|(i, _)| i).collect();
    palavras.into_iter().find_map(|i| ler(&r[i + 1..]).map(|n| (&r[..i], n))).filter(|(_, n)| (1..=50).contains(n))
}

fn trecho(s: &str) -> Trecho {
    for (sing, plural, faz) in [
        ("palavra anterior", " palavras anteriores", Trecho::PalavrasAntes as fn(u32) -> Trecho),
        ("proxima palavra", " palavras seguintes", Trecho::PalavrasDepois),
        ("letra anterior", " letras anteriores", Trecho::LetrasAntes),
        ("proxima letra", " letras seguintes", Trecho::LetrasDepois),
        ("linha anterior", " linhas anteriores", Trecho::LinhasAntes),
        ("proxima linha", " linhas seguintes", Trecho::LinhasDepois),
    ] {
        let r = sem_artigo(s);
        if r == sing {
            return faz(1);
        }
        if let Some(n) = r.strip_suffix(plural).and_then(ler).filter(|n| (1..=100).contains(n)) {
            return faz(n);
        }
    }
    if let Some((a, b)) = s.strip_prefix("de ").and_then(|r| r.split_once(" ate ")) {
        return Trecho::Entre(a.into(), b.into());
    }
    Trecho::Escrito(s.into())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn le(s: &str) -> Leitura {
        interpretar(s, &Contexto { modo: Modo::Comando, ..Default::default() })
    }
    fn faz(s: &str) -> Acao {
        match le(s) {
            Leitura::Faz(a) => a,
            x => panic!("{s}: {x:?}"),
        }
    }
    fn tecla(m: &[u16], t: u16) -> Combo {
        Combo { mods: m.to_vec(), tecla: t }
    }

    #[test]
    fn janelas() {
        assert_eq!(faz("Abrir o Bloco de Notas."), Acao::AbrirApp("bloco de notas".into()));
        assert_eq!(faz("abra a calculadora"), Acao::AbrirApp("calculadora".into()));
        assert_eq!(faz("fechar paint"), Acao::Janela(JanelaAcao::Fechar, Some("paint".into())));
        assert_eq!(faz("fechar janela"), Acao::Janela(JanelaAcao::Fechar, None));
        assert_eq!(faz("mudar para o navegador"), Acao::Janela(JanelaAcao::Trocar, Some("navegador".into())));
        assert_eq!(faz("minimizar"), Acao::Janela(JanelaAcao::Minimizar, None));
        assert_eq!(faz("mostrar área de trabalho"), Acao::AreaDeTrabalho);
        assert_eq!(faz("ir para a área de trabalho"), Acao::AreaDeTrabalho);
    }

    #[test]
    fn cliques() {
        assert_eq!(faz("clicar em salvar"), Acao::Clicar(Clique::Esquerdo, "salvar".into()));
        assert_eq!(faz("clicar em salvar como"), Acao::Clicar(Clique::Esquerdo, "salvar como".into()));
        assert_eq!(faz("clicar em 12"), Acao::ClicarNumero(Clique::Esquerdo, 12));
        assert_eq!(faz("clicar no número vinte e três"), Acao::ClicarNumero(Clique::Esquerdo, 23));
        assert_eq!(faz("clicar duas vezes em 4"), Acao::ClicarNumero(Clique::Duplo, 4));
        assert_eq!(faz("clicar duas vezes"), Acao::ClicarAqui(Clique::Duplo));
        assert_eq!(faz("clicar com o direito em arquivo"), Acao::Clicar(Clique::Direito, "arquivo".into()));
    }

    #[test]
    fn numeros_e_grade_dependem_da_tela() {
        assert_eq!(le("cinco"), Leitura::NaoEntendi);
        let mut c = Contexto { modo: Modo::Comando, numeros: true, ..Default::default() };
        assert_eq!(interpretar("vinte e dois", &c), Leitura::Faz(Acao::ClicarNumero(Clique::Esquerdo, 22)));
        c.grade = true;
        assert_eq!(interpretar("cinco", &c), Leitura::Faz(Acao::Grade(5)));
        assert_eq!(interpretar("dez", &c), Leitura::NaoEntendi);
        assert_eq!(interpretar("zero", &c), Leitura::NaoEntendi);
        assert_eq!(interpretar("voltar", &c), Leitura::Faz(Acao::GradeVoltar));
        assert_eq!(interpretar("desfazer", &c), Leitura::Faz(Acao::GradeVoltar));
        assert_eq!(faz("desfazer"), Acao::Desfazer);
    }

    #[test]
    fn rolar_e_mouse() {
        assert_eq!(faz("rolar para baixo"), Acao::Rolar(Direcao::Baixo, 1));
        assert_eq!(faz("rolar para baixo três vezes"), Acao::Rolar(Direcao::Baixo, 3));
        assert_eq!(faz("rolar para a direita vinte e cinco vezes"), Acao::Rolar(Direcao::Direita, 25));
        assert_eq!(le("rolar para baixo noventa vezes"), Leitura::NaoEntendi);
        assert_eq!(le("rolar para dentro"), Leitura::NaoEntendi);
        assert_eq!(faz("rolar sempre para cima"), Acao::RolarSempre(Direcao::Cima));
        assert_eq!(faz("parar"), Acao::Parar);
        assert_eq!(faz("mover o mouse para a direita cem"), Acao::MoverMouse(Direcao::Direita, 100));
        assert_eq!(faz("mover para cima"), Acao::MoverMouse(Direcao::Cima, 40));
        assert_eq!(le("mover para cima muito"), Leitura::NaoEntendi);
    }

    #[test]
    fn teclas() {
        assert_eq!(faz("pressionar enter"), Acao::Teclas(tecla(&[], 0x0D), 1));
        assert_eq!(faz("pressionar control c"), Acao::Teclas(tecla(&[CTRL], 0x43), 1));
        assert_eq!(faz("pressionar control cê"), Acao::Teclas(tecla(&[CTRL], 0x43), 1));
        assert_eq!(faz("pressionar control shift erre"), Acao::Teclas(tecla(&[CTRL, SHIFT], 0x52), 1));
        assert_eq!(faz("pressionar alt f quatro"), Acao::Teclas(tecla(&[ALT], 0x73), 1));
        assert_eq!(faz("pressionar tab duas vezes"), Acao::Teclas(tecla(&[], 0x09), 2));
        assert_eq!(faz("pressionar seta para baixo cinco vezes"), Acao::Teclas(tecla(&[], 0x28), 5));
        assert_eq!(faz("pressionar windows"), Acao::Teclas(tecla(&[], WIN), 1));
        assert_eq!(le("pressionar banana"), Leitura::NaoEntendi);
        assert_eq!(le("pressionar f treze"), Leitura::NaoEntendi);
        assert_eq!(combo("Ctrl+Shift+T"), Some(tecla(&[CTRL, SHIFT], 0x54)));
        assert_eq!(combo("ctrl+"), None);
        assert_eq!(combo("Ctrl+Shift+T").unwrap().nome(), "Ctrl+Shift+T");
        assert_eq!(combo("win+d"), Some(tecla(&[WIN], 0x44)));
    }

    #[test]
    fn texto() {
        assert_eq!(faz("selecionar a palavra anterior"), Acao::Selecionar(Trecho::PalavrasAntes(1)));
        assert_eq!(faz("selecionar três palavras anteriores"), Acao::Selecionar(Trecho::PalavrasAntes(3)));
        assert_eq!(faz("apagar duas palavras seguintes"), Acao::Apagar(Trecho::PalavrasDepois(2)));
        assert_eq!(faz("apagar a letra anterior"), Acao::Apagar(Trecho::LetrasAntes(1)));
        assert_eq!(faz("selecionar relatório"), Acao::Selecionar(Trecho::Escrito("relatorio".into())));
        assert_eq!(faz("corrigir reunião"), Acao::Corrigir(Some("reuniao".into())));
        assert_eq!(faz("ir para o fim da linha"), Acao::IrPara(Lugar::FimLinha));
        assert_eq!(faz("letra jota"), Acao::Letra('j'));
        assert_eq!(faz("maiúscula agá"), Acao::Letra('H'));
        assert_eq!(faz("ponto de interrogação"), Acao::Pontuar("?"));
        assert_eq!(faz("digitar número quarenta e dois"), Acao::Escrever("42".into()));
    }

    #[test]
    fn comandos_do_original_que_faltavam() {
        assert_eq!(faz("clicar três vezes em título"), Acao::Clicar(Clique::Triplo, "titulo".into()));
        assert_eq!(faz("mover sempre para baixo"), Acao::MoverSempre(Direcao::Baixo));
        assert_eq!(faz("arrastar para a direita duzentos"), Acao::Arrastar(Direcao::Direita, 200));
        assert_eq!(faz("arrastar"), Acao::SoltarArrasto);
        assert_eq!(faz("segurar shift"), Acao::Segurar(SHIFT));
        assert_eq!(le("segurar windows"), Leitura::NaoEntendi);
        assert_eq!(faz("avançar três palavras"), Acao::Andar(Unidade::Palavra, true, 3));
        assert_eq!(faz("voltar letra"), Acao::Andar(Unidade::Letra, false, 1));
        assert_eq!(faz("subir duas linhas"), Acao::Andar(Unidade::Linha, false, 2));
        assert_eq!(le("subir duas palavras"), Leitura::NaoEntendi);
        assert_eq!(faz("ir para depois de reunião"), Acao::IrAo(true, "reuniao".into()));
        assert_eq!(faz("ir para calculadora"), Acao::Janela(JanelaAcao::Trocar, Some("calculadora".into())));
        assert_eq!(faz("selecionar de reunião até sexta"), Acao::Selecionar(Trecho::Entre("reuniao".into(), "sexta".into())));
        assert_eq!(faz("apagar duas linhas anteriores"), Acao::Apagar(Trecho::LinhasAntes(2)));
        assert_eq!(faz("selecionar próxima linha"), Acao::Selecionar(Trecho::LinhasDepois(1)));
        assert_eq!(faz("apagar até o fim").risco(), Risco::Alto);
        assert_eq!(faz("rolar até o fim"), Acao::RolarTudo(Direcao::Baixo));
        assert_eq!(faz("encaixar no canto inferior direito"), Acao::Encaixar(Encosto::Canto(true, true)));
    }

    #[test]
    fn numeros_no_ditado_so_com_as_opcoes_de_corrigir() {
        let mut c = Contexto { modo: Modo::Ditado, numeros: true, ..Default::default() };
        assert_eq!(interpretar("três", &c), Leitura::Faz(Acao::Escrever("três".into())));
        assert_eq!(interpretar("cancelar", &c), Leitura::Faz(Acao::Escrever("cancelar".into())));
        assert_eq!(interpretar("corrigir isso", &c), Leitura::Faz(Acao::Corrigir(None)));
        c.opcoes = true;
        assert_eq!(interpretar("três", &c), Leitura::Faz(Acao::ClicarNumero(Clique::Esquerdo, 3)));
        assert_eq!(interpretar("cancelar", &c), Leitura::Faz(Acao::Ocultar));
        assert_eq!(interpretar("fechar janela", &c), Leitura::Faz(Acao::Escrever("fechar janela".into())));
    }

    #[test]
    fn dormindo_so_acorda() {
        let c = Contexto { dormindo: true, ..Default::default() };
        assert_eq!(interpretar("acordar", &c), Leitura::Faz(Acao::Acordar));
        assert_eq!(interpretar("desligar microfone", &c), Leitura::Faz(Acao::Desligar));
        for s in ["fechar janela", "abrir paint", "bom dia", "apagar tudo", "dormir"] {
            assert_eq!(interpretar(s, &c), Leitura::Dormindo, "{s}");
        }
    }

    #[test]
    fn modos() {
        let ditado = Contexto { modo: Modo::Ditado, ..Default::default() };
        assert_eq!(interpretar("Fechar janela", &ditado), Leitura::Faz(Acao::Escrever("Fechar janela".into())));
        assert_eq!(interpretar("modo comando", &ditado), Leitura::Faz(Acao::Modo(Modo::Comando)));
        assert_eq!(interpretar("vírgula", &ditado), Leitura::Faz(Acao::Pontuar(",")));
        assert_eq!(interpretar("dormir", &ditado), Leitura::Faz(Acao::Dormir));
        let padrao = Contexto::default();
        assert_eq!(interpretar("Fechar janela", &padrao), Leitura::Faz(Acao::Janela(JanelaAcao::Fechar, None)));
        assert_eq!(interpretar("Bom dia, tudo bem?", &padrao), Leitura::Faz(Acao::Escrever("Bom dia, tudo bem?".into())));
        assert_eq!(le("bom dia tudo bem"), Leitura::NaoEntendi);
        assert_eq!(le("  ... "), Leitura::NaoEntendi);
    }

    #[test]
    fn risco_e_limiar() {
        for s in ["fechar janela", "fechar paint", "apagar tudo", "apagar isso", "recortar", "pressionar delete",
            "pressionar alt f 4", "pressionar control w", "pressionar backspace"] {
            assert_eq!(faz(s).risco(), Risco::Alto, "{s}");
        }
        for s in ["abrir paint", "clicar em ok", "pressionar enter", "copiar"] {
            assert_eq!(faz(s).risco(), Risco::Normal, "{s}");
        }
        assert_eq!(faz("ocultar").risco(), Risco::Leve);
        for a in [-1.0, -0.2, 0.0, 0.1, 1.0] {
            assert!(limiar(Risco::Alto, a) >= 0.65);
            assert!(limiar(Risco::Leve, a) <= limiar(Risco::Normal, a));
            assert!(limiar(Risco::Normal, a) <= limiar(Risco::Alto, a));
        }
    }

    #[test]
    fn personalizados() {
        let p = [Personalizado { frase: "Minha assinatura".into(), passos: vec![Passo::Texto("Ana".into())], ativo: true }];
        let mut c = Contexto { personalizados: &p, modo: Modo::Comando, ..Default::default() };
        assert_eq!(interpretar("minha assinatura", &c), Leitura::Faz(Acao::Personalizado(0)));
        c.dormindo = true;
        assert_eq!(interpretar("minha assinatura", &c), Leitura::Dormindo);
        let q = [Personalizado { ativo: false, ..p[0].clone() }];
        assert_eq!(interpretar("minha assinatura", &Contexto { personalizados: &q, modo: Modo::Comando, ..Default::default() }), Leitura::NaoEntendi);
        assert!(conferir_frase("minha ASSINATURA!", &p).is_err());
        assert!(conferir_frase("fechar janela", &p).is_err());
        assert!(conferir_frase("abrir o paint", &p).is_err());
        assert!(conferir_frase("oi", &p).is_err());
        assert_eq!(conferir_frase("meu endereço", &p), Ok(()));
    }

    #[test]
    fn passos_validados() {
        assert!(Passo::Teclas("ctrl+shift+t".into()).conferir().is_ok());
        assert!(Passo::Teclas("ctrl+xyz".into()).conferir().is_err());
        assert!(Passo::Abrir("https://exemplo.com/a".into()).conferir().is_ok());
        assert!(Passo::Abrir(r"C:\Windows\notepad.exe".into()).conferir().is_ok());
        for ruim in ["ms-settings:x", "file:///c:/x", r"\\servidor\x", "notas.txt", "https://a b.com", "javascript://x"] {
            assert!(Passo::Abrir(ruim.into()).conferir().is_err(), "{ruim}");
        }
        assert!(Passo::Esperar(99_999).conferir().is_err());
    }

    #[test]
    fn fixos_sao_unicos_e_se_leem() {
        let f = fixos();
        for (i, (s, a)) in f.iter().enumerate() {
            assert!(!f[..i].iter().any(|x| limpar(x.0) == limpar(s)), "repetido: {s}");
            assert_eq!(&faz(s), a, "{s}");
        }
        for p in PONTOS {
            assert_eq!(faz(p.0), Acao::Pontuar(p.1), "{}", p.0);
        }
    }
}
