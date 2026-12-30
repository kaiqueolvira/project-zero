//! Mede a gramática inteira do Acesso de Voz no reconhecedor de verdade, com voz sintetizada em
//! arquivo. Sem som, sem microfone e sem agir. Uso: `medida <pasta>`.
//! Fica aqui, e não no app, para compilar sem a interface.
#![allow(dead_code)]

#[path = "../../../acesso-voz/src/certeza.rs"]
mod certeza;
#[path = "../../../acesso-voz/src/comandos.rs"]
mod comandos;
#[path = "../../../acesso-voz/src/frases.rs"]
mod frases;
#[path = "../../../acesso-voz/src/numeros.rs"]
mod numeros;

use certeza::confianca_basta;
use comandos::*;
use frases::{Nomes, gramatica};
use voz::Evento;
use voz::prova::{isolar_registro, ouvir, pcm};

const VOZES: [&str; 2] = [
    r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech_OneCore\Voices\Tokens\MSTTS_V110_ptBR_MariaM",
    r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech_OneCore\Voices\Tokens\MSTTS_V110_ptBR_DanielM",
];

fn nomes() -> Nomes {
    let v = |s: &str| s.split(',').map(|x| x.trim().to_string()).collect::<Vec<_>>();
    Nomes {
        apps: v("Bloco de Notas, Calculadora, Paint, Google Chrome, Explorador de Arquivos, Configurações, Relógio, Câmera, \
                 Microsoft Edge, Word, Excel, PowerPoint, Outlook, Spotify, Terminal, Gerenciador de Tarefas, Fotos, Calendário"),
        janelas: v("Bloco de Notas, Calculadora, Google Chrome, Explorador de Arquivos"),
        itens: v("Arquivo, Editar, Exibir, Salvar, Cancelar, Nova guia, Pesquisar, Compartilhar, Fechar guia, Voltar, Avançar, \
                  Imprimir, Substituir, Página inicial, Favoritos, Histórico"),
        palavras: v("reunião, relatório, sexta, cliente, obrigado, projeto, amanhã"),
        personalizados: v("minha assinatura"),
        numeros: 60,
        opcoes: false,
    }
}

fn main() {
    let pasta = std::path::PathBuf::from(std::env::args().nth(1).expect("pasta"));
    std::fs::create_dir_all(&pasta).expect("pasta");
    isolar_registro(&pasta);
    let rec = voz::reconhecedores().into_iter().find(|r| r.idioma == 0x416).expect("reconhecedor pt-BR");
    let meus = vec![Personalizado { frase: "minha assinatura".into(), passos: vec![Passo::Texto("x".into())], ativo: true }];
    let ctx = Contexto { numeros: true, personalizados: &meus, ..Default::default() };
    let certas = [
        "abrir calculadora", "abrir google chrome", "mudar para bloco de notas", "fechar janela", "minimizar janela",
        "maximizar janela", "clicar em salvar", "clicar em compartilhar", "clicar com o direito em arquivo",
        "mostrar números", "mostrar grade", "quarenta e dois", "rolar para baixo", "rolar para cima três vezes",
        "pressionar enter", "pressionar control c", "selecionar tudo", "apagar isso", "copiar", "colar", "desfazer", "negrito",
        "nova linha", "selecionar relatório", "corrigir reunião", "mover o mouse para a direita cinquenta", "dormir", "minha assinatura",
    ];
    let conversa = [
        "hoje o almoço vai ser arroz com feijão", "você viu o jogo de ontem à noite", "preciso comprar pão e leite",
        "a reunião foi marcada para sexta", "que calor está fazendo aqui", "o cachorro latiu a noite inteira",
        "acho que vou sair mais cedo hoje", "depois a gente conversa com calma", "ele mora perto da praia", "tudo bem com você",
        "vou abrir a porta e fechar a janela porque está frio", "ela mandou copiar o texto inteiro no caderno",
        "pode colar o cartaz na parede da sala", "o menino foi dormir depois do jantar", "vamos parar aqui e descansar um pouco",
        "ele quer clicar em salvar mas não consegue", "o banco vai minimizar os custos este ano", "a ajuda chegou na hora certa",
    ];
    let faria = |f: &str, voz: usize, n: usize| -> (Option<(Acao, bool)>, String) {
        let arq = pasta.join(format!("real-{voz}-{n}.wav"));
        voz::sapi::sintetizar(VOZES[voz], f, &arq, 0).expect("sintetizar");
        let (ev, fim) = ouvir(&rec, voz::Modo::Comandos(gramatica(Modo::Padrao, false, &nomes())), &pcm(&arq), true);
        let mut nota = String::new();
        let mut acao = None;
        for (t, e) in ev {
            match e {
                Evento::Final(q) => {
                    nota += &format!("[{} {:.2}/{:.2} cobre {:.2} +{:.2}s] ", q.texto, q.confianca, q.pior_palavra, q.cobertura, t - fim);
                    if let Leitura::Faz(a) = interpretar(&q.texto, &ctx) {
                        let ok = confianca_basta(&q, &a, 0.0).is_ok();
                        if acao.as_ref().is_none_or(|(_, x)| !x) {
                            acao = Some((a, ok));
                        }
                    }
                }
                Evento::Erro(e) => panic!("{f}: {e}"),
                _ => {}
            }
        }
        (acao, nota)
    };
    let (mut boas, mut barradas, mut erradas) = (0, 0, 0);
    for v in 0..2 {
        for (n, f) in certas.iter().enumerate() {
            let Leitura::Faz(alvo) = interpretar(f, &ctx) else { panic!("{f} não é comando") };
            let (a, nota) = faria(f, v, n);
            let r = match a {
                Some((a, true)) if a == alvo => { boas += 1; "ok" }
                Some((a, true)) => { erradas += 1; println!("   faria: {}", format_args!("{a:?}")); "ERRADA" }
                _ => { barradas += 1; "não fez" }
            };
            println!("{r:8} {f:42} {nota}");
        }
    }
    let mut enganos = 0;
    for (n, f) in conversa.iter().enumerate() {
        let (a, nota) = faria(f, n % 2, 100 + n);
        let agiu = matches!(a, Some((_, true)));
        enganos += agiu as u32;
        println!("{:8} {f:42} {nota}", if agiu { "AGIU" } else { "quieto" });
    }
    println!("COMANDOS certos {boas} de {}, não fez {barradas}, fez outra coisa {erradas}. CONVERSA: agiu em {enganos} de {}", certas.len() * 2, conversa.len());
}
