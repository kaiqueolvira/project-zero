//! Prova do reconhecedor local sem microfone e sem som: sintetiza frases em arquivos WAV e as
//! entrega ao reconhecedor. Uso: `prova <pasta> [rapido]`.
//!
//! O registro da pessoa não é tocado (veja `voz::prova`).

use voz::gramatica::*;
use voz::*;
use voz::prova::{isolar_registro, ouvir, pcm};

const MARIA: &str = r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech_OneCore\Voices\Tokens\MSTTS_V110_ptBR_MariaM";
const DANIEL: &str = r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech_OneCore\Voices\Tokens\MSTTS_V110_ptBR_DanielM";
const DAVID: &str = r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech_OneCore\Voices\Tokens\MSTTS_V110_enUS_DavidM";

fn normal(s: &str) -> Vec<String> {
    s.to_lowercase().replace(|c: char| !c.is_alphanumeric() && c != ' ', "").split_whitespace().map(String::from).collect()
}

fn erros(a: &[String], b: &[String]) -> usize {
    let mut l: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut ant = l[0];
        l[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let sub = ant + (x != y) as usize;
            ant = l[j + 1];
            l[j + 1] = sub.min(l[j] + 1).min(ant + 1);
        }
    }
    l[b.len()]
}

fn comandos() -> Gramatica {
    let mut g = Gramatica::default();
    g.por("apps", false, um(["bloco de notas", "calculadora", "paint", "navegador", "explorador de arquivos", "configurações"]));
    g.por("num", false, um((1..=60).map(|n| n.to_string()).collect::<Vec<_>>()));
    g.por("abrir", true, seq([um(["abrir", "fechar", "minimizar", "maximizar", "mudar para"]), regra("apps")]));
    g.por("rolar", true, seq([t("rolar para"), um(["cima", "baixo"])]));
    g.por("clicar", true, seq([t("clicar em"), um(["salvar", "arquivo", "editar", "cancelar", "pesquisar"])]));
    g.por("mostrar", true, um(["mostrar números", "mostrar grade", "ocultar números", "dormir", "acordar"]));
    g.por("numero", true, regra("num"));
    g.por("tecla", true, seq([t("pressionar"), um(["enter", "escape", "control c", "control v", "alt tab"])]));
    g.por("texto", true, um(["selecionar tudo", "apagar isso", "nova linha", "colocar em negrito"]));
    g
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let pasta = std::path::PathBuf::from(&args[1]);
    let tempo_real = args.get(2).map(String::as_str) != Some("rapido");
    std::fs::create_dir_all(&pasta).unwrap();
    let recs = reconhecedores();
    for r in &recs {
        println!("{:#x} {} ditado={} onecore={}", r.idioma, r.nome, r.ditado, r.onecore);
    }
    isolar_registro(&pasta);

    let pt_cmd = [
        "abrir bloco de notas", "fechar calculadora", "minimizar navegador", "rolar para baixo", "clicar em salvar",
        "mostrar números", "42", "pressionar control c", "selecionar tudo", "mudar para configurações",
    ];
    let fora = [
        "hoje o almoço vai ser arroz com feijão", "você viu o jogo de ontem à noite", "preciso comprar pão e leite",
        "a reunião foi marcada para sexta", "que calor está fazendo", "o cachorro latiu a noite inteira",
    ];
    let pt_livre = [
        "bom dia a todos e sejam bem vindos", "hoje vamos falar sobre o clima da cidade", "a reunião começa às dez horas",
        "eu gosto muito de música brasileira", "o computador novo chegou na semana passada", "precisamos terminar o relatório até sexta feira",
        "ela comprou pão leite e café", "o trem saiu atrasado por causa da chuva", "obrigado pela sua atenção",
        "vamos começar com a primeira pergunta",
    ];
    let en_livre = [
        "good morning and welcome to the show", "today we will talk about the weather", "the meeting starts at ten o'clock",
        "I like listening to music at night", "the new computer arrived last week", "we need to finish the report by friday",
        "she bought bread milk and coffee", "the train was late because of the rain", "thank you for your attention",
        "let us start with the first question",
    ];

    let teste = |rotulo: &str, rec: &Reconhecedor, voz: &str, frases: &[&str], modo: &dyn Fn() -> Modo| {
        println!("\n== {rotulo} | {}", rec.nome);
        let (mut e, mut p, mut certas, mut atrasos, mut parciais) = (0, 0, 0, Vec::new(), Vec::new());
        for (i, f) in frases.iter().enumerate() {
            let arq = pasta.join(format!("{}-{i}.wav", rotulo.replace(' ', "_")));
            voz::sapi::sintetizar(voz, f, &arq, 0).expect("sintetizar");
            let audio = pcm(&arq);
            let (ev, fim) = ouvir(rec, modo(), &audio, tempo_real);
            let mut texto = Vec::new();
            let mut detalhe = String::new();
            for (t, x) in &ev {
                match x {
                    Evento::Final(q) => {
                        texto.extend(normal(&q.texto));
                        atrasos.push(t - fim);
                        detalhe += &format!(" [{} conf={:.2} pior={:.2} faixa={} cobre={:.2} +{:.2}s]", q.texto, q.confianca, q.pior_palavra, q.faixa, q.cobertura, t - fim);
                    }
                    Evento::Rejeitado(q) => detalhe += &format!(" (rejeitado {} {:.2})", q.texto, q.confianca),
                    Evento::Parcial(_) if parciais.len() <= i => parciais.push(*t),
                    Evento::Erro(m) => detalhe += &format!(" ERRO {m}"),
                    _ => {}
                }
            }
            let alvo = normal(f);
            e += erros(&alvo, &texto);
            p += alvo.len();
            certas += (alvo == texto) as usize;
            println!("  {f:50} ->{detalhe}");
            if detalhe.contains("ERRO") {
                break;
            }
        }
        let media = |v: &[f32]| if v.is_empty() { f32::NAN } else { v.iter().sum::<f32>() / v.len() as f32 };
        println!("  RESUMO exatas {certas}/{} erro de palavras {:.0}% atraso após a fala {:.2}s primeira parcial {:.2}s",
            frases.len(), 100.0 * e as f32 / p as f32, media(&atrasos), media(&parciais));
    };

    let pt = recs.iter().find(|r| r.idioma == 0x416).expect("reconhecedor pt-BR");
    let so_ingles = args.iter().any(|a| a == "ingles");
    if !so_ingles {
    teste("cmd maria", pt, MARIA, &pt_cmd, &|| Modo::Comandos(comandos()));
    teste("cmd daniel", pt, DANIEL, &pt_cmd, &|| Modo::Comandos(comandos()));
    teste("fora maria", pt, MARIA, &fora, &|| Modo::Comandos(comandos()));
    teste("ditado maria", pt, MARIA, &pt_livre, &|| Modo::Ditado);
    }
    for r in recs.iter().filter(|r| r.idioma == 0x409) {
        teste(if r.onecore { "ditado en onecore" } else { "ditado en desk" }, r, DAVID, &en_livre, &|| Modo::Ditado);
    }
}
