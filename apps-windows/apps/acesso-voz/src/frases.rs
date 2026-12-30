//! O que dá para dizer agora: a gramática que o reconhecedor recebe e a lista de comandos da
//! ajuda. Sai das listas de `comandos.rs` mais o que está na tela (apps, janelas, itens).

use crate::comandos::*;
use crate::numeros::{ler, limpar, por_extenso};
use voz::Gramatica;
use voz::gramatica::{No, regra, repete, seq, t, talvez, um};

/// Nomes vindos do computador, do momento.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Nomes {
    pub apps: Vec<String>,
    pub janelas: Vec<String>,
    /// Itens clicáveis da janela da frente.
    pub itens: Vec<String>,
    /// Palavras escritas no campo em foco (para selecionar, apagar e corrigir).
    pub palavras: Vec<String>,
    pub personalizados: Vec<String>,
    /// Maior número mostrado na tela; 0 sem números nem grade.
    pub numeros: u32,
    /// Os números são das opções de "corrigir".
    pub opcoes: bool,
}

/// Limite por lista: gramática grande demais derruba o acerto e o tempo de resposta.
const MAXIMO: usize = 150;

/// Deixa o nome dizível: sem símbolos, números por extenso, até 6 palavras.
pub fn falavel(s: &str) -> Option<String> {
    let mut v = Vec::new();
    for p in s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).take(6) {
        match p.parse::<u32>() {
            Ok(n) if n < 1000 => v.push(por_extenso(n)),
            Ok(_) => {}
            Err(_) => v.push(p.to_string()),
        }
    }
    let r = v.join(" ");
    r.chars().any(char::is_alphabetic).then_some(r)
}

fn lista(v: &[String]) -> Vec<String> {
    let mut r: Vec<String> = Vec::new();
    for s in v.iter().filter_map(|s| falavel(s)) {
        if !r.contains(&s) {
            r.push(s);
        }
        if r.len() == MAXIMO {
            break;
        }
    }
    r
}

/// Monta a gramática do momento. Dormindo, só existe "acordar" e "desligar o microfone": é a
/// garantia de que nada mais pode disparar.
pub fn gramatica(modo: Modo, dormindo: bool, n: &Nomes) -> Gramatica {
    let mut g = Gramatica::default();
    let fixas: Vec<&str> = fixos()
        .into_iter()
        .filter(|(_, a)| {
            if dormindo {
                matches!(a, Acao::Acordar | Acao::Desligar)
            } else {
                *a != Acao::Acordar && (modo != Modo::Ditado || a.no_ditado() || (n.opcoes && *a == Acao::Ocultar))
            }
        })
        .map(|(f, _)| f)
        .collect();
    g.por("fixos", true, um(fixas));
    if dormindo {
        return g;
    }
    g.por("pontos", true, um(PONTOS.iter().map(|p| p.0)));
    g.por("letras", false, um(LETRAS.iter().map(|l| l.1)));
    g.por("letra", true, seq([um(["letra", "maiúscula"]), regra("letras")]));
    g.por("digitar numero", true, seq([t("digitar número"), um((0..=100).map(por_extenso))]));
    // Frases que já existem no app não chegam aqui (`conferir_frase`).
    let meus = lista(&n.personalizados);
    if !meus.is_empty() {
        g.por("meus", true, um(meus));
    }
    if modo == Modo::Ditado {
        g.por("apagar", true, um(["apagar letra anterior", "apagar palavra anterior"]));
        if n.opcoes && n.numeros > 0 {
            g.por("numero", true, um((1..=n.numeros.min(9)).map(por_extenso)));
        }
        return g;
    }

    // Sem 11 a 14 nem 16 a 19: na medida, "três vezes" virou "treze vezes".
    let quantas = (2..=10).chain([15, 20, 25, 30, 40, 50]);
    g.por("vezes", false, seq([um(quantas.map(por_extenso)), t("vezes")]));
    g.por("direcao", false, um(["cima", "baixo", "a esquerda", "a direita"]));

    g.por("rolar", true, seq([um(["rolar para", "rolar sempre para"]), regra("direcao")]));
    g.por("rolar vezes", true, seq([t("rolar para"), regra("direcao"), regra("vezes")]));
    let px = um((1..=20).map(|i| por_extenso(i * 25)).chain((1..=10).map(por_extenso)));
    g.por("pixels", false, px);
    g.por("mover", true, seq([um(["mover o mouse para", "mover para"]), regra("direcao"), talvez(regra("pixels"))]));
    g.por("mover sempre", true, seq([t("mover sempre para"), regra("direcao")]));
    g.por("arrastar", true, seq([t("arrastar para"), regra("direcao"), talvez(regra("pixels"))]));
    g.por("segurar", true, seq([t("segurar"), um(["control", "shift", "alt"])]));
    g.por("quantos", false, um((2..=20).map(por_extenso)));
    g.por("andar um", true, seq([um(["avançar", "voltar"]), um(["letra", "palavra", "parágrafo"])]));
    g.por("andar varios", true, seq([um(["avançar", "voltar"]), regra("quantos"), um(["letras", "palavras", "parágrafos"])]));
    g.por("subir um", true, um(["subir linha", "descer linha"]));
    g.por("subir varios", true, seq([um(["subir", "descer"]), regra("quantos"), t("linhas")]));

    let mods = um(["control", "shift", "alt", "windows"]);
    let teclas: Vec<String> =
        TECLAS.iter().map(|x| x.0.to_string()).chain((1..=12).map(|i| format!("f {}", por_extenso(i)))).collect();
    g.por("teclas", false, No::Um(vec![um(teclas), regra("letras"), um((0..=9).map(por_extenso))]));
    g.por("pressionar", true, seq([t("pressionar"), talvez(seq([mods.clone(), talvez(mods)])), regra("teclas"), talvez(regra("vezes"))]));
    g.por("pressionar windows", true, t("pressionar windows"));

    let verbos = um(["selecionar", "apagar"]);
    g.por("trecho um", true, seq([verbos.clone(), um(["palavra anterior", "próxima palavra", "letra anterior", "próxima letra", "linha anterior", "próxima linha"])]));
    g.por(
        "trecho varios",
        true,
        seq([
            verbos,
            regra("quantos"),
            um(["palavras anteriores", "palavras seguintes", "letras anteriores", "letras seguintes", "linhas anteriores", "linhas seguintes"]),
        ]),
    );

    let palavras = lista(&n.palavras);
    if !palavras.is_empty() {
        g.por("palavra", false, um(palavras));
        g.por("escrito", true, seq([um(["selecionar", "apagar", "corrigir"]), repete(regra("palavra"))]));
        g.por("entre", true, seq([um(["selecionar de", "apagar de"]), regra("palavra"), t("até"), regra("palavra")]));
        g.por("ir ao", true, seq([um(["ir para antes de", "ir para depois de"]), regra("palavra")]));
    }
    let apps = lista(&n.apps);
    if !apps.is_empty() {
        g.por("apps", true, seq([t("abrir"), um(apps)]));
    }
    let janelas = lista(&n.janelas);
    if !janelas.is_empty() {
        g.por("janelas", true, seq([um(["mudar para", "fechar", "minimizar", "maximizar", "restaurar"]), um(janelas)]));
    }
    let clicar = um(["clicar em", "clicar duas vezes em", "clicar três vezes em", "clicar com o direito em"]);
    let itens: Vec<String> = lista(&n.itens).into_iter().filter(|i| ler(&limpar(i)).is_none()).collect();
    if !itens.is_empty() {
        g.por("itens", true, seq([clicar.clone(), um(itens)]));
    }
    if n.numeros > 0 {
        g.por("numeros", false, um((1..=n.numeros.min(300)).map(por_extenso)));
        g.por("numero", true, regra("numeros"));
        g.por("clicar numero", true, seq([clicar, talvez(t("número")), regra("numeros")]));
    }
    g
}

pub struct Ajuda {
    pub grupo: &'static str,
    pub frase: &'static str,
    pub faz: &'static str,
}

const fn a(grupo: &'static str, frase: &'static str, faz: &'static str) -> Ajuda {
    Ajuda { grupo, frase, faz }
}

/// A ajuda. Cada frase de exemplo é conferida nos testes contra o interpretador.
pub const AJUDA: &[Ajuda] = &[
    a("Microfone", "Acordar", "Volta a obedecer aos comandos"),
    a("Microfone", "Dormir", "Só atende a \"acordar\""),
    a("Microfone", "Desligar o microfone", "Fecha o microfone"),
    a("Microfone", "Modo comando", "Só executa comandos"),
    a("Microfone", "Modo ditado", "Escreve; com o ditado livre ligado nos Ajustes, qualquer fala"),
    a("Microfone", "Modo padrão", "Comandos e texto"),
    a("Apps e janelas", "Abrir calculadora", "Abre um app do menu Iniciar"),
    a("Apps e janelas", "Mudar para calculadora", "Traz a janela para a frente"),
    a("Apps e janelas", "Fechar calculadora", "Fecha a janela desse app"),
    a("Apps e janelas", "Fechar janela", "Fecha a janela da frente"),
    a("Apps e janelas", "Minimizar", "Minimiza a janela da frente"),
    a("Apps e janelas", "Maximizar", "Maximiza a janela da frente"),
    a("Apps e janelas", "Restaurar", "Volta ao tamanho de antes"),
    a("Apps e janelas", "Encaixar à esquerda", "Metade da tela; também à direita e nos quatro cantos"),
    a("Apps e janelas", "Visão de tarefas", "Mostra todas as janelas do Windows"),
    a("Apps e janelas", "Abrir pesquisa", "Pesquisa do Windows; também notificações e configurações rápidas"),
    a("Apps e janelas", "Mostrar área de trabalho", "Minimiza tudo"),
    a("Apps e janelas", "Mostrar janelas", "Lista as janelas abertas"),
    a("Clicar", "Clicar em salvar", "Clica no item com esse nome"),
    a("Clicar", "Clicar duas vezes em salvar", "Clique duplo no item"),
    a("Clicar", "Clicar três vezes em salvar", "Clique triplo, que seleciona o parágrafo"),
    a("Clicar", "Mostrar números na barra de tarefas", "Numera os botões da barra do Windows"),
    a("Clicar", "Clicar com o direito em salvar", "Botão direito no item"),
    a("Clicar", "Mostrar números", "Põe um número em cada item clicável"),
    a("Clicar", "Clicar em doze", "Clica no item 12; com os números na tela, basta \"doze\""),
    a("Clicar", "Ocultar números", "Tira os números"),
    a("Mouse", "Mostrar grade", "Divide a tela em 9; diga o número para aproximar"),
    a("Mouse", "Voltar grade", "Volta um passo na grade"),
    a("Mouse", "Clicar aqui", "Clica onde o ponteiro está"),
    a("Mouse", "Mover o mouse para a direita cinquenta", "Move em pixels"),
    a("Mouse", "Marcar", "Marca o começo do arrasto"),
    a("Mouse", "Arrastar", "Arrasta do ponto marcado até o ponteiro"),
    a("Mouse", "Mover sempre para baixo", "Move sem parar até \"parar\""),
    a("Mouse", "Mais rápido", "Acelera a rolagem ou o mouse; \"mais devagar\" freia"),
    a("Mouse", "Arrastar para a direita duzentos", "Arrasta o que está sob o ponteiro, em pixels"),
    a("Rolar", "Rolar até o fim", "Vai para o fim; \"rolar até o começo\" volta"),
    a("Rolar", "Rolar para baixo", "Rola um passo"),
    a("Rolar", "Rolar para baixo cinco vezes", "Rola vários passos"),
    a("Rolar", "Rolar sempre para baixo", "Rola até você dizer \"parar\""),
    a("Rolar", "Parar", "Para de rolar"),
    a("Teclas", "Pressionar enter", "Aperta uma tecla"),
    a("Teclas", "Pressionar control shift tê", "Aperta um atalho"),
    a("Teclas", "Pressionar tab três vezes", "Repete a tecla"),
    a("Teclas", "Segurar shift", "Deixa a tecla apertada por até um minuto"),
    a("Teclas", "Soltar teclas", "Solta o que estava apertado"),
    a("Escrever", "Letra agá", "Escreve uma letra"),
    a("Escrever", "Maiúscula agá", "Escreve uma letra maiúscula"),
    a("Escrever", "Digitar número quarenta e dois", "Escreve o número"),
    a("Escrever", "Espaço", "Escreve um espaço"),
    a("Escrever", "Vírgula", "Escreve a pontuação"),
    a("Escrever", "Nova linha", "Quebra a linha"),
    a("Editar", "Selecionar tudo", "Seleciona o texto todo"),
    a("Editar", "Selecionar palavra anterior", "Seleciona para trás"),
    a("Editar", "Selecionar três palavras seguintes", "Seleciona para a frente"),
    a("Editar", "Selecionar relatório", "Seleciona a palavra escrita no campo"),
    a("Editar", "Selecionar de reunião até sexta", "Seleciona de uma palavra até a outra"),
    a("Editar", "Selecionar até o fim", "Do cursor até o fim do texto"),
    a("Editar", "Avançar três palavras", "Anda com o cursor; também \"voltar\", \"subir\" e \"descer\""),
    a("Editar", "Ir para depois de relatório", "Põe o cursor junto da palavra"),
    a("Editar", "Corrigir isso", "No ditado livre, mostra outras formas de ouvir a última fala"),
    a("Editar", "Apagar isso", "Apaga o que está selecionado"),
    a("Editar", "Apagar palavra anterior", "Apaga para trás"),
    a("Editar", "Corrigir relatório", "Seleciona a palavra e mostra opções"),
    a("Editar", "Ir para o fim da linha", "Move o cursor"),
    a("Editar", "Copiar", "Copia a seleção"),
    a("Editar", "Colar", "Cola"),
    a("Editar", "Desfazer", "Desfaz"),
    a("Formatar", "Negrito", "Liga ou desliga o negrito"),
    a("Formatar", "Itálico", "Liga ou desliga o itálico"),
    a("Formatar", "Sublinhar", "Liga ou desliga o sublinhado"),
    a("Formatar", "Tudo em maiúsculas", "Troca a seleção para maiúsculas"),
    a("Formatar", "Tudo em minúsculas", "Troca a seleção para minúsculas"),
    a("Formatar", "Iniciais maiúsculas", "Primeira letra de cada palavra"),
    a("Ajuda", "Abrir vocabulário", "Suas palavras e trocas do ditado"),
    a("Ajuda", "O que posso dizer", "Abre esta lista"),
];

/// Procura na ajuda por todas as palavras digitadas, sem ligar para acento.
pub fn buscar(texto: &str) -> Vec<&'static Ajuda> {
    let q = limpar(texto);
    AJUDA
        .iter()
        .filter(|x| {
            let alvo = limpar(&format!("{} {} {}", x.grupo, x.frase, x.faz));
            q.split(' ').all(|p| alvo.contains(p))
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn nomes() -> Nomes {
        let v = |s: &[&str]| s.iter().map(|x| x.to_string()).collect();
        Nomes {
            apps: v(&["Bloco de Notas", "7-Zip", "Paint"]),
            janelas: v(&["Relatório.txt - Bloco de Notas"]),
            itens: v(&["Salvar", "Abrir…", "12", "Salvar como..."]),
            palavras: v(&["reunião", "sexta"]),
            personalizados: v(&["minha assinatura"]),
            numeros: 60,
            opcoes: false,
        }
    }

    /// Uma frase de cada alternativa: primeira, última e a do meio.
    fn exemplos(g: &Gramatica, n: &No) -> Vec<String> {
        match n {
            No::Texto(s) => vec![s.clone()],
            No::Regra(r) => exemplos(g, &g.regras.iter().find(|x| &x.nome == r).unwrap().corpo),
            No::Um(v) => v.iter().flat_map(|x| exemplos(g, x)).collect(),
            No::Talvez(x) => [vec![String::new()], exemplos(g, x)].concat(),
            No::Repete(x) => exemplos(g, x),
            No::Seq(v) => v.iter().fold(vec![String::new()], |ac, x| {
                let e = exemplos(g, x);
                // Cada parte passa por todas as suas opções, sem multiplicar tudo por tudo.
                (0..ac.len().max(e.len())).map(|i| format!("{} {}", ac[i % ac.len()], e[i % e.len()])).collect()
            }),
        }
    }

    #[test]
    fn tudo_que_a_gramatica_aceita_vira_comando() {
        let meus = [Personalizado { frase: "minha assinatura".into(), passos: vec![], ativo: true }];
        let g = gramatica(Modo::Comando, false, &nomes());
        g.conferir().unwrap();
        let mut n = 0;
        for r in g.regras.iter().filter(|r| r.entrada) {
            for f in exemplos(&g, &r.corpo) {
                // "pressionar" com modificador repetido não existe como atalho útil, mas é lido.
                let c = Contexto { modo: Modo::Comando, numeros: true, personalizados: &meus, ..Default::default() };
                assert!(matches!(interpretar(&f, &c), Leitura::Faz(_)), "{}: {f:?}", r.nome);
                n += 1;
            }
        }
        assert!(n > 500, "{n}");
    }

    #[test]
    fn ditado_so_escreve() {
        let meus = [Personalizado { frase: "minha assinatura".into(), passos: vec![], ativo: true }];
        let g = gramatica(Modo::Ditado, false, &nomes());
        let c = Contexto { modo: Modo::Ditado, personalizados: &meus, ..Default::default() };
        for r in g.regras.iter().filter(|r| r.entrada) {
            for f in exemplos(&g, &r.corpo) {
                let Leitura::Faz(a) = interpretar(&f, &c) else { panic!("{f}") };
                match a {
                    Acao::Escrever(t) => assert!(t.chars().all(|c| c.is_ascii_digit()), "{f} escreveria {t}"),
                    Acao::Personalizado(0) => {}
                    a => assert!(a.no_ditado(), "{f}: {a:?}"),
                }
            }
        }
        // Comando de janela não passa.
        assert_eq!(interpretar("fechar janela", &c), Leitura::Faz(Acao::Escrever("fechar janela".into())));
    }

    #[test]
    fn opcoes_de_corrigir_valem_no_ditado() {
        let g = gramatica(Modo::Ditado, false, &Nomes { numeros: 5, opcoes: true, ..Default::default() });
        g.conferir().unwrap();
        let c = Contexto { modo: Modo::Ditado, opcoes: true, ..Default::default() };
        let r = g.regras.iter().find(|r| r.nome == "numero").unwrap();
        for f in exemplos(&g, &r.corpo) {
            assert!(matches!(interpretar(&f, &c), Leitura::Faz(Acao::ClicarNumero(..))), "{f}");
        }
        let sem = gramatica(Modo::Ditado, false, &Nomes { numeros: 5, ..Default::default() });
        assert!(!sem.regras.iter().any(|r| r.nome == "numero"));
    }

    #[test]
    fn dormindo_so_ha_como_acordar() {
        let g = gramatica(Modo::Padrao, true, &nomes());
        g.conferir().unwrap();
        assert_eq!(g.regras.len(), 1);
        for f in exemplos(&g, &g.regras[0].corpo) {
            let c = Contexto { dormindo: true, ..Default::default() };
            assert!(matches!(interpretar(&f, &c), Leitura::Faz(Acao::Acordar | Acao::Desligar)), "{f}");
        }
    }

    #[test]
    fn sem_nomes_continua_valida() {
        for m in [Modo::Padrao, Modo::Comando, Modo::Ditado] {
            gramatica(m, false, &Nomes::default()).conferir().unwrap();
        }
    }

    #[test]
    fn nomes_dizíveis() {
        assert_eq!(falavel("Salvar como...").as_deref(), Some("salvar como"));
        assert_eq!(falavel("7-Zip").as_deref(), Some("sete zip"));
        assert_eq!(falavel("★ ..."), None);
        assert_eq!(falavel("Relatório 2024 (final).docx").as_deref(), Some("relatório final docx"));
    }

    #[test]
    fn exemplos_da_ajuda_funcionam() {
        for x in AJUDA {
            let c = Contexto { modo: Modo::Comando, ..Default::default() };
            assert!(matches!(interpretar(x.frase, &c), Leitura::Faz(_)), "{}", x.frase);
        }
    }

    #[test]
    fn busca_sem_acento() {
        assert!(buscar("numeros").iter().any(|x| x.frase == "Mostrar números"));
        assert_eq!(buscar("negrito").len(), 1);
        assert_eq!(buscar("").len(), AJUDA.len());
        assert!(buscar("xyzxyz").is_empty());
    }
}
