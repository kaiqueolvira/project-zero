//! Todos os comandos do Narrador e as teclas de cada um (layout padrão do Windows 11).

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unidade {
    Letra,
    Palavra,
    Linha,
    Frase,
    Paragrafo,
    Pagina,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Alvo {
    Titulo(i32),
    Link,
    Marco,
    Tabela,
    Botao,
    Campo,
    Edicao,
    Combo,
    Caixa,
    Opcao,
    Lista,
    ItemLista,
    Imagem,
    Paragrafo,
    NaoLink,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cmd {
    Sair,
    Aprender,
    Proximo,
    Anterior,
    VistaProxima,
    VistaAnterior,
    ListaComandos,
    ComandosItem,
    Agir,
    Localizar,
    LocalizarProximo,
    LocalizarAnterior,
    BarraStatus,
    DataHora,
    Bateria,
    Braille,
    Cortina,
    Resumo,
    Mudo,
    Travar,
    Passar,
    Maiusculas,
    Mouse,
    Volume(i32),
    Velocidade(i32),
    Voz(i32),
    Pontuacao(i32),
    Verbosidade(i32),
    EcoLetras,
    Contexto,
    ContextoNivel,
    ContextoOrdem,
    LerItem,
    LerAvancado,
    Titulo,
    LerJanela,
    Repetir,
    Copiar,
    Historico,
    LerDoCursor,
    LerDocumento,
    LerDoInicio,
    Texto(Unidade, i32),
    Formatacao,
    TextoInicio,
    TextoFim,
    Selecao,
    CelulaPrimeira,
    CelulaUltima,
    Celula(i32, i32),
    CabecalhoLinha,
    CabecalhoColuna,
    LerLinha,
    LerColuna,
    PosicaoCelula,
    ConteudoCelula,
    ItemPrimeiro,
    ItemUltimo,
    Voltar,
    MarcoPrincipal,
    CursorAqui,
    FocarItem,
    ItemLigado,
    Pai,
    Filho,
    Irmao(i32),
    Links,
    Marcos,
    Titulos,
    Varredura,
    Parar,
    Ir(Alvo, i32),
    /// Modo de desenvolvedor: só o que os programas contam.
    Dev,
    /// Colunas da lista de mensagens do Outlook.
    Colunas,
    Anotacao,
    UltimoDaArea,
    Soletrar,
}

use Cmd::*;
use Unidade::*;

pub struct Linha(pub Cmd, pub &'static str, pub &'static str, pub &'static str);

pub const GRUPOS: [&str; 7] = ["Geral", "Voz", "Leitura", "Navegação", "Tabelas", "Texto", "Varredura"];

/// (comando, teclas separadas por espaço, o que faz, grupo)
pub const TABELA: &[Linha] = &[
    Linha(Sair, "Narr+Esc", "Desligar o Narrador", "Geral"),
    Linha(Aprender, "Narr+1", "Aprender as teclas", "Geral"),
    Linha(ListaComandos, "Narr+F1", "Mostrar os comandos", "Geral"),
    Linha(ComandosItem, "Narr+F2", "Dizer o que dá para fazer com o item", "Geral"),
    Linha(Varredura, "Narr+Space", "Ligar ou desligar a varredura", "Geral"),
    Linha(Passar, "Narr+3", "Passar a próxima tecla ao programa", "Geral"),
    Linha(Travar, "Narr+Z", "Travar a tecla Narrador", "Geral"),
    Linha(Mouse, "Narr+Alt+M", "Ler o que está sob o mouse", "Geral"),
    Linha(DataHora, "Narr+F12", "Data e hora", "Geral"),
    Linha(Bateria, "Narr+Shift+B", "Bateria e rede", "Geral"),
    Linha(BarraStatus, "Narr+\\", "Ler a barra de status", "Geral"),
    Linha(Cortina, "Narr+Ctrl+C", "Cortina: escurecer a tela", "Geral"),
    Linha(Braille, "Narr+Alt+B", "Visualizador de braille", "Geral"),
    Linha(Dev, "Narr+Ctrl+F12", "Modo de desenvolvedor", "Geral"),
    Linha(Parar, "Ctrl", "Parar a fala", "Voz"),
    Linha(Mudo, "Narr+Shift+S", "Ligar ou desligar a fala", "Voz"),
    Linha(Volume(1), "Narr+Ctrl+= Narr+Ctrl+Add", "Aumentar o volume", "Voz"),
    Linha(Volume(-1), "Narr+Ctrl+- Narr+Ctrl+Sub", "Diminuir o volume", "Voz"),
    Linha(Velocidade(1), "Narr+= Narr+Add", "Falar mais rápido", "Voz"),
    Linha(Velocidade(-1), "Narr+- Narr+Sub", "Falar mais devagar", "Voz"),
    Linha(Voz(1), "Narr+Alt+= Narr+Alt+Add", "Próxima voz", "Voz"),
    Linha(Voz(-1), "Narr+Alt+- Narr+Alt+Sub", "Voz anterior", "Voz"),
    Linha(Pontuacao(1), "Narr+Alt+]", "Dizer mais pontuação", "Voz"),
    Linha(Pontuacao(-1), "Narr+Alt+[", "Dizer menos pontuação", "Voz"),
    Linha(Verbosidade(1), "Narr+V", "Mais detalhes", "Voz"),
    Linha(Verbosidade(-1), "Narr+Shift+V", "Menos detalhes", "Voz"),
    Linha(Maiusculas, "Narr+4", "Como falar maiúsculas", "Voz"),
    Linha(EcoLetras, "Narr+2", "Dizer as letras digitadas", "Voz"),
    Linha(ContextoNivel, "Narr+Alt+/", "Quanto contexto dizer", "Voz"),
    Linha(ContextoOrdem, "Narr+Ctrl+/", "Contexto antes ou depois", "Voz"),
    Linha(LerItem, "Narr+Tab", "Ler o item (duas vezes: soletrar)", "Leitura"),
    Linha(LerAvancado, "Narr+0", "Ler o item com todos os detalhes", "Leitura"),
    Linha(Contexto, "Narr+/", "Dizer onde o item está", "Leitura"),
    Linha(Titulo, "Narr+T", "Título da janela", "Leitura"),
    Linha(LerJanela, "Narr+W", "Ler a janela", "Leitura"),
    Linha(Repetir, "Narr+X", "Repetir a última fala", "Leitura"),
    Linha(Copiar, "Narr+Ctrl+X", "Copiar a última fala", "Leitura"),
    Linha(Historico, "Narr+Alt+X", "Histórico da fala", "Leitura"),
    Linha(Selecao, "Narr+Shift+Down", "Ler a seleção (duas vezes: soletrar)", "Leitura"),
    Linha(Colunas, "Narr+H", "Dizer as colunas das mensagens do Outlook", "Leitura"),
    Linha(Resumo, "Narr+S", "Resumo da página", "Leitura"),
    Linha(Proximo, "Narr+Right", "Próximo", "Navegação"),
    Linha(Anterior, "Narr+Left", "Anterior", "Navegação"),
    Linha(VistaProxima, "Narr+PgUp Narr+Ctrl+Up", "Próxima vista", "Navegação"),
    Linha(VistaAnterior, "Narr+PgDn Narr+Ctrl+Down", "Vista anterior", "Navegação"),
    Linha(Agir, "Narr+Enter", "Ação principal do item", "Navegação"),
    Linha(ItemPrimeiro, "Narr+Home", "Primeiro item da janela", "Navegação"),
    Linha(ItemUltimo, "Narr+End", "Último item da janela", "Navegação"),
    Linha(Voltar, "Narr+Back", "Voltar um item", "Navegação"),
    Linha(MarcoPrincipal, "Narr+N", "Ir para o conteúdo principal", "Navegação"),
    Linha(CursorAqui, "Narr+[", "Levar o Narrador ao foco do teclado", "Navegação"),
    Linha(FocarItem, "Narr+'", "Levar o foco do teclado ao item", "Navegação"),
    Linha(ItemLigado, "Narr+A", "Ir para o item relacionado", "Navegação"),
    Linha(Anotacao, "Narr+Shift+A", "Ir para a anotação ou o comentário", "Navegação"),
    Linha(Pai, "Narr+Alt+Up", "Item que contém este", "Navegação"),
    Linha(Filho, "Narr+Alt+Down", "Primeiro item de dentro", "Navegação"),
    Linha(Irmao(1), "Narr+Alt+Right", "Próximo no mesmo nível", "Navegação"),
    Linha(Irmao(-1), "Narr+Alt+Left", "Anterior no mesmo nível", "Navegação"),
    Linha(Links, "Narr+F7", "Lista de links", "Navegação"),
    Linha(Titulos, "Narr+F6", "Lista de títulos", "Navegação"),
    Linha(Marcos, "Narr+F5", "Lista de marcos", "Navegação"),
    Linha(Localizar, "Narr+Ctrl+F Narr+Ctrl+Enter", "Localizar", "Navegação"),
    Linha(LocalizarProximo, "Narr+F3", "Próximo resultado", "Navegação"),
    Linha(LocalizarAnterior, "Narr+Shift+F3", "Resultado anterior", "Navegação"),
    Linha(CelulaPrimeira, "Ctrl+Alt+Home", "Primeira célula", "Tabelas"),
    Linha(CelulaUltima, "Ctrl+Alt+End", "Última célula", "Tabelas"),
    Linha(Celula(0, 1), "Ctrl+Alt+Right", "Célula à direita", "Tabelas"),
    Linha(Celula(0, -1), "Ctrl+Alt+Left", "Célula à esquerda", "Tabelas"),
    Linha(Celula(1, 0), "Ctrl+Alt+Down", "Célula de baixo", "Tabelas"),
    Linha(Celula(-1, 0), "Ctrl+Alt+Up", "Célula de cima", "Tabelas"),
    Linha(CabecalhoLinha, "Ctrl+Shift+Alt+Left", "Cabeçalho da linha", "Tabelas"),
    Linha(CabecalhoColuna, "Ctrl+Shift+Alt+Up", "Cabeçalho da coluna", "Tabelas"),
    Linha(LerLinha, "Ctrl+Shift+Alt+Right", "Ler a linha", "Tabelas"),
    Linha(LerColuna, "Ctrl+Shift+Alt+Down", "Ler a coluna", "Tabelas"),
    Linha(PosicaoCelula, "Ctrl+Shift+Alt+/", "Onde estou na tabela", "Tabelas"),
    Linha(ConteudoCelula, "Ctrl+Alt+PgDn", "Ler a célula", "Tabelas"),
    Linha(LerDocumento, "Narr+Down Narr+Ctrl+R Narr+C", "Ler tudo a partir do começo", "Texto"),
    Linha(LerDoCursor, "Narr+R", "Ler a partir daqui", "Texto"),
    Linha(LerDoInicio, "Narr+Shift+J Narr+Alt+Home", "Ler do começo até aqui", "Texto"),
    Linha(TextoInicio, "Narr+B", "Começo do texto", "Texto"),
    Linha(TextoFim, "Narr+E", "Fim do texto", "Texto"),
    Linha(Formatacao, "Narr+F Narr+Shift+F", "Formatação do texto", "Texto"),
    Linha(Texto(Pagina, -1), "Narr+Ctrl+U", "Página anterior", "Texto"),
    Linha(Texto(Pagina, 0), "Narr+Ctrl+I", "Página atual", "Texto"),
    Linha(Texto(Pagina, 1), "Narr+Ctrl+O", "Próxima página", "Texto"),
    Linha(Texto(Paragrafo, -1), "Narr+Ctrl+J", "Parágrafo anterior", "Texto"),
    Linha(Texto(Paragrafo, 0), "Narr+Ctrl+K", "Parágrafo atual", "Texto"),
    Linha(Texto(Paragrafo, 1), "Narr+Ctrl+L", "Próximo parágrafo", "Texto"),
    Linha(Texto(Frase, -1), "Narr+Ctrl+M", "Frase anterior", "Texto"),
    Linha(Texto(Frase, 0), "Narr+Ctrl+,", "Frase atual", "Texto"),
    Linha(Texto(Frase, 1), "Narr+Ctrl+.", "Próxima frase", "Texto"),
    Linha(Texto(Unidade::Linha, -1), "Narr+U", "Linha anterior", "Texto"),
    Linha(Texto(Unidade::Linha, 0), "Narr+I Narr+Up", "Linha atual", "Texto"),
    Linha(Texto(Unidade::Linha, 1), "Narr+O", "Próxima linha", "Texto"),
    Linha(Texto(Palavra, -1), "Narr+J", "Palavra anterior", "Texto"),
    Linha(Texto(Palavra, 0), "Narr+K", "Palavra atual (duas vezes: soletrar)", "Texto"),
    Linha(Texto(Palavra, 1), "Narr+L", "Próxima palavra", "Texto"),
    Linha(Texto(Letra, -1), "Narr+M", "Letra anterior", "Texto"),
    Linha(Texto(Letra, 0), "Narr+,", "Letra atual (duas vezes: \"m de Maria\")", "Texto"),
    Linha(Texto(Letra, 1), "Narr+.", "Próxima letra", "Texto"),
];

/// O layout antigo do Windows 10: os mesmos comandos em outras teclas. Ficam de fora os que usam a
/// internet (descrever imagem, comentários) e "ir para a célula número", que abre uma caixa.
pub const ANTIGO: &[(Cmd, &str)] = &[
    (Sair, "Narr+Esc"),
    (Aprender, "Narr+1"),
    (ListaComandos, "Narr+F1"),
    (ComandosItem, "Narr+F2"),
    (Varredura, "Narr+Space"),
    (Localizar, "Narr+Shift+Enter"),
    (DataHora, "Narr+C"),
    (Travar, "Narr+Z"),
    (Dev, "Narr+Shift+F12"),
    (Passar, "Narr+X"),
    (Mouse, "Narr+Num"),
    (Parar, "Ctrl"),
    (Volume(1), "Narr+PgUp"),
    (Volume(-1), "Narr+PgDn"),
    (Velocidade(1), "Narr+= Narr+Add"),
    (Velocidade(-1), "Narr+- Narr+Sub"),
    (Pontuacao(1), "Narr+Alt+= Narr+Alt+Add"),
    (Pontuacao(-1), "Narr+Alt+- Narr+Alt+Sub"),
    (Verbosidade(1), "Narr+A Narr+Ctrl+= Narr+Ctrl+Add"),
    (Verbosidade(-1), "Narr+Ctrl+- Narr+Ctrl+Sub"),
    (EcoLetras, "Narr+F12"),
    (Contexto, "Narr+/"),
    (ContextoNivel, "Narr+Alt+/"),
    (ContextoOrdem, "Narr+Ctrl+/"),
    (LerItem, "Narr+D"),
    (Soletrar, "Narr+S"),
    (LerAvancado, "Narr+0"),
    (Titulo, "Narr+T"),
    (LerJanela, "Narr+W"),
    (Repetir, "Narr+V"),
    (Selecao, "Narr+Shift+Down"),
    (Proximo, "Narr+Right"),
    (Anterior, "Narr+Left"),
    (VistaProxima, "Narr+Up"),
    (VistaAnterior, "Narr+Down"),
    (Agir, "Narr+Enter"),
    (ItemPrimeiro, "Narr+Home"),
    (ItemUltimo, "Narr+End"),
    (Voltar, "Narr+Back"),
    (MarcoPrincipal, "Narr+N"),
    (CursorAqui, "Narr+G"),
    (FocarItem, "Narr+~"),
    (ItemLigado, "Narr+Ins"),
    (Anotacao, "Narr+Shift+Ins"),
    (Pai, "Narr+Ctrl+Up"),
    (Filho, "Narr+Ctrl+Down"),
    (Irmao(1), "Narr+Ctrl+Right"),
    (Irmao(-1), "Narr+Ctrl+Left"),
    (UltimoDaArea, "Narr+Q"),
    (Ir(Alvo::Link, 1), "Narr+L"),
    (Ir(Alvo::Link, -1), "Narr+Shift+L"),
    (Ir(Alvo::Tabela, 1), "Narr+K"),
    (Ir(Alvo::Tabela, -1), "Narr+Shift+K"),
    (Celula(0, 1), "Narr+F3"),
    (Celula(0, -1), "Narr+Shift+F3"),
    (Celula(1, 0), "Narr+F4"),
    (Celula(-1, 0), "Narr+Shift+F4"),
    (PosicaoCelula, "Narr+F5"),
    (ConteudoCelula, "Narr+Shift+F6"),
    (LerColuna, "Narr+F7"),
    (LerLinha, "Narr+F8"),
    (CabecalhoColuna, "Narr+F9"),
    (CabecalhoLinha, "Narr+F10"),
    (LerDocumento, "Narr+H Narr+M"),
    (LerDoCursor, "Narr+R"),
    (LerDoInicio, "Narr+]"),
    (TextoInicio, "Narr+Y"),
    (TextoFim, "Narr+B"),
    (Formatacao, "Narr+F Narr+Shift+F"),
    (Texto(Pagina, 1), "Narr+U"),
    (Texto(Pagina, 0), "Narr+Ctrl+U"),
    (Texto(Pagina, -1), "Narr+Shift+U"),
    (Texto(Paragrafo, 1), "Narr+I"),
    (Texto(Paragrafo, 0), "Narr+Ctrl+I"),
    (Texto(Paragrafo, -1), "Narr+Shift+I"),
    (Texto(Frase, 1), "Narr+Ctrl+."),
    (Texto(Frase, 0), "Narr+Ctrl+,"),
    (Texto(Frase, -1), "Narr+Ctrl+M"),
    (Texto(Unidade::Linha, 1), "Narr+O"),
    (Texto(Unidade::Linha, 0), "Narr+Ctrl+O"),
    (Texto(Unidade::Linha, -1), "Narr+Shift+O"),
    (Texto(Palavra, 1), "Narr+P"),
    (Texto(Palavra, 0), "Narr+Ctrl+P"),
    (Texto(Palavra, -1), "Narr+Shift+P Narr+J"),
    (Texto(Letra, 1), "Narr+["),
    (Texto(Letra, 0), "Narr+Ctrl+["),
    (Texto(Letra, -1), "Narr+Shift+["),
];

/// Comando, teclas, nome e grupo de cada linha do layout escolhido.
pub fn layout(antigo: bool) -> Vec<(Cmd, &'static str, String, &'static str)> {
    if !antigo {
        return TABELA.iter().map(|l| (l.0, l.1, l.2.to_string(), l.3)).collect();
    }
    let mut v: Vec<_> = ANTIGO.iter().map(|(c, t)| (*c, *t, descricao(*c), TABELA.iter().find(|l| l.0 == *c).map_or("Navegação", |l| l.3))).collect();
    v.sort_by_key(|l| GRUPOS.iter().position(|g| *g == l.3));
    v
}

pub fn descricao(c: Cmd) -> String {
    match c {
        Ir(a, n) => {
            let t = VARREDURA.iter().find(|x| x.1 == a).map_or("Item", |x| x.2);
            if n < 0 { format!("{t} (voltando)") } else { t.into() }
        }
        Soletrar => "Soletrar o item".into(),
        UltimoDaArea => "Último item desta área".into(),
        c => TABELA.iter().find(|l| l.0 == c).map(|l| l.2).or_else(|| VARREDURA_SETAS.iter().find(|x| x.1 == c).map(|x| x.2)).unwrap_or("").into(),
    }
}

/// Letras da varredura: (tecla, para onde vai, nome). Shift volta.
pub const VARREDURA: [(&str, Alvo, &str); 24] = [
    ("H", Alvo::Titulo(0), "Título"),
    ("K", Alvo::Link, "Link"),
    ("D", Alvo::Marco, "Marco"),
    ("T", Alvo::Tabela, "Tabela"),
    ("B", Alvo::Botao, "Botão"),
    ("F", Alvo::Campo, "Campo de formulário"),
    ("E", Alvo::Edicao, "Caixa de texto"),
    ("C", Alvo::Combo, "Caixa de combinação"),
    ("X", Alvo::Caixa, "Caixa de seleção"),
    ("R", Alvo::Opcao, "Botão de opção"),
    ("L", Alvo::Lista, "Lista"),
    ("I", Alvo::ItemLista, "Item de lista"),
    ("G", Alvo::Imagem, "Imagem"),
    ("P", Alvo::Paragrafo, "Parágrafo"),
    ("N", Alvo::NaoLink, "Texto depois dos links"),
    ("1", Alvo::Titulo(1), "Título nível 1"),
    ("2", Alvo::Titulo(2), "Título nível 2"),
    ("3", Alvo::Titulo(3), "Título nível 3"),
    ("4", Alvo::Titulo(4), "Título nível 4"),
    ("5", Alvo::Titulo(5), "Título nível 5"),
    ("6", Alvo::Titulo(6), "Título nível 6"),
    ("7", Alvo::Titulo(7), "Título nível 7"),
    ("8", Alvo::Titulo(8), "Título nível 8"),
    ("9", Alvo::Titulo(9), "Título nível 9"),
];

/// Teclas da varredura que não são letras.
pub const VARREDURA_SETAS: [(&str, Cmd, &str); 12] = [
    ("Down", Proximo, "Próximo item"),
    ("Up", Anterior, "Item anterior"),
    ("Right", Texto(Letra, 1), "Próxima letra"),
    ("Left", Texto(Letra, -1), "Letra anterior"),
    ("Ctrl+Right", Texto(Palavra, 1), "Próxima palavra"),
    ("Ctrl+Left", Texto(Palavra, -1), "Palavra anterior"),
    ("Ctrl+Down", Texto(Paragrafo, 1), "Próximo parágrafo"),
    ("Ctrl+Up", Texto(Paragrafo, -1), "Parágrafo anterior"),
    ("Enter", Agir, "Ação principal"),
    ("Space", Agir, "Ação principal"),
    ("Ctrl+Home", ItemPrimeiro, "Primeiro item"),
    ("Ctrl+End", ItemUltimo, "Último item"),
];

/// Como a tecla aparece na tela.
pub fn rotulos(t: &str) -> Vec<String> {
    let (inicio, ultima) = t.rfind('+').filter(|i| *i > 0).map_or(("", t), |i| (&t[..i], &t[i + 1..]));
    let troca = |k: &str| {
        match k {
            "Narr" => "Narrador",
            "Up" => "↑",
            "Down" => "↓",
            "Left" => "←",
            "Right" => "→",
            "Space" => "Espaço",
            "Back" => "Backspace",
            "Num" => "Num Lock",
            "Ins" => "Insert",
            "Add" => "+ (num)",
            "Sub" => "- (num)",
            k => k,
        }
        .to_string()
    };
    inicio.split('+').filter(|k| !k.is_empty()).chain([ultima]).map(troca).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn grupos_conhecidos_e_textos_prontos() {
        for l in TABELA {
            assert!(GRUPOS.contains(&l.3), "{}", l.3);
            assert!(!l.2.is_empty() && !l.1.is_empty());
        }
    }

    #[test]
    fn rotulos_das_teclas() {
        assert_eq!(rotulos("Narr+Ctrl+Up"), ["Narrador", "Ctrl", "↑"]);
        assert_eq!(rotulos("Narr+="), ["Narrador", "="]);
        assert_eq!(rotulos("Ctrl"), ["Ctrl"]);
    }
}
