//! O ditado livre do Acesso de Voz de ponta a ponta, sem agir: o reconhecedor de comandos e o
//! modelo local ouvem o mesmo áudio sintetizado, em tempo real, e o `Juiz` decide.
//! Uso: `medida_ditado <pasta>`, com APPS_TESTE=1 e VOZ_MODELO=<arquivo>.
#![allow(dead_code)]

#[path = "../../../acesso-voz/src/certeza.rs"]
mod certeza;
#[path = "../../../acesso-voz/src/comandos.rs"]
mod comandos;
#[path = "../../../acesso-voz/src/ditado.rs"]
mod ditado;
#[path = "../../../acesso-voz/src/frases.rs"]
mod frases;
#[path = "../../../acesso-voz/src/numeros.rs"]
mod numeros;

use comandos::*;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};
use voz::{Dito, Evento, Frase, Livre, Sessao};

const VOZES: [&str; 2] = [
    r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech_OneCore\Voices\Tokens\MSTTS_V110_ptBR_MariaM",
    r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech_OneCore\Voices\Tokens\MSTTS_V110_ptBR_DanielM",
];

/// (o que é dito, é comando)
const FALAS: [(&str, bool); 16] = [
    ("a reunião ficou para sexta às dez horas", false),
    ("vírgula", true),
    ("depois do jantar o menino foi dormir", false),
    ("dormir", true),
    ("quero dormir cedo hoje", false),
    ("nova linha", true),
    ("abra uma nova linha no caderno", false),
    ("ponto final", true),
    ("fechar janela", false),
    ("abrir calculadora", false),
    ("desfazer", true),
    ("não dá mais para desfazer o que foi feito", false),
    ("apagar palavra anterior", true),
    ("você pode apagar a palavra anterior no texto", false),
    ("modo comando", true),
    ("pressionar enter", false),
];

enum Veio {
    Sapi(Evento),
    Livre(Dito),
}

fn main() {
    let pasta = std::path::PathBuf::from(std::env::args().nth(1).expect("pasta"));
    std::fs::create_dir_all(&pasta).expect("pasta");
    voz::prova::isolar_registro(&pasta);
    let rec = voz::reconhecedores().into_iter().find(|r| r.idioma == 0x416).expect("reconhecedor pt-BR");
    let (mut som, mut onde) = (vec![0i16; 16_000], Vec::new());
    for (i, (f, c)) in FALAS.iter().enumerate() {
        let arq = pasta.join(format!("ditado-{i}.wav"));
        if !arq.exists() {
            voz::sapi::sintetizar(VOZES[i % 2], f, &arq, 0).expect("sintetizar");
        }
        let de = som.len() as u64;
        som.extend(voz::prova::pcm(&arq));
        onde.push((de, som.len() as u64, *f, *c));
        som.extend(vec![0i16; 24_000]);
    }
    let (tx, rx) = channel();
    let t = tx.clone();
    let livre = Livre::abrir(true, move |d| drop(t.send(Veio::Livre(d))));
    match rx.recv() {
        Ok(Veio::Livre(Dito::Pronto)) => {}
        Ok(Veio::Livre(d)) => return println!("o modelo não abriu: {d:?}"),
        _ => return,
    }
    let gram = frases::gramatica(Modo::Ditado, false, &frases::Nomes::default());
    let sessao = Sessao::abrir(rec, voz::Modo::Comandos(gram), move |e| drop(tx.send(Veio::Sapi(e))));
    let (a, b) = (sessao.fila.clone(), livre.fila.clone());
    let t0 = Instant::now();
    let ligou = std::thread::spawn(move || {
        // O modelo entra 1 s depois, como no app: as posições dos dois não começam iguais.
        let mut desvio = None;
        for (i, p) in som.chunks(320).enumerate() {
            std::thread::sleep(Duration::from_millis(20 * i as u64).saturating_sub(t0.elapsed()));
            if i == 40 {
                desvio = Some(a.proxima());
            }
            a.por(p);
            if i >= 40 {
                b.por(p);
            }
        }
        b.fechar();
        desvio.unwrap()
    });
    let desvio = 40 * 320;
    let mut juiz = ditado::Juiz::default();
    let mut deu: Vec<(u64, String, bool)> = Vec::new();
    let ctx = Contexto { modo: Modo::Ditado, ..Default::default() };
    let vale = |f: &Frase| matches!(interpretar(&f.texto, &ctx), Leitura::Faz(a) if a.no_ditado() && certeza::confianca_basta(f, &a, 0.0).is_ok());
    for v in rx {
        juiz.tique(Instant::now());
        match v {
            Veio::Sapi(Evento::Final(f)) => {
                println!("{:6.2}s   comando ouvido \"{}\" {:.2} de {:.2} a {:.2} s; vale: {}", t0.elapsed().as_secs_f32(), f.texto, f.confianca, f.de as f32 / 16e3, f.ate as f32 / 16e3, vale(&f));
                if vale(&f) {
                    juiz.comando(f, Instant::now());
                }
            }
            Veio::Livre(Dito::Trecho { de, ate }) => {
                println!("{:6.2}s   fala de {:.2} a {:.2} s", t0.elapsed().as_secs_f32(), (de + desvio) as f32 / 16e3, (ate + desvio) as f32 / 16e3);
                juiz.fala(de + desvio, ate + desvio);
            }
            Veio::Livre(Dito::Texto { de, ate, texto }) => juiz.texto(de + desvio, ate + desvio, texto),
            Veio::Livre(Dito::Fim | Dito::Erro(_)) => break,
            _ => {}
        }
        while let Some(s) = juiz.tirar(|f| f.texto == "desligar o microfone") {
            let (de, t, comando) = match s {
                ditado::Saida::Comando(f) => (f.de, f.texto, true),
                ditado::Saida::Texto { de, texto } => (de, texto.unwrap_or_default(), false),
            };
            println!("{:6.2}s {} {t}", t0.elapsed().as_secs_f32(), if comando { "EXECUTA" } else { "escreve" });
            deu.push((de, t, comando));
        }
    }
    assert!(deu.is_sorted_by_key(|d| d.0), "fora de ordem");
    assert_eq!(ligou.join().unwrap(), desvio, "a posição da fila não bate");
    println!("\nresultado:");
    let mut certas = 0;
    for (de, ate, f, comando) in onde {
        let r: Vec<_> = deu.iter().filter(|d| d.0 + 4_000 >= de && d.0 < ate).collect();
        let ok = r.len() == 1 && r[0].2 == comando;
        certas += ok as usize;
        println!("{} {f:48} -> {:?}", if ok { "ok  " } else { "ERRO" }, r.iter().map(|d| format!("{}{}", if d.2 { "COMANDO " } else { "" }, d.1)).collect::<Vec<_>>());
    }
    println!("{certas} de {} com o destino certo", FALAS.len());
}
