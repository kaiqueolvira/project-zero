//! O vocabulário da pessoa ajuda ou atrapalha? E as outras formas de ouvir prestam? Sem microfone
//! e sem som: a voz é sintetizada em arquivo. Uso: `medida_vocab <pasta> <modelo.bin>`.

use std::path::{Path, PathBuf};
use std::time::Instant;
use voz::livre::*;
use voz::prova::pcm;

const VOZES: [(&str, &str); 2] = [
    ("maria", r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech_OneCore\Voices\Tokens\MSTTS_V110_ptBR_MariaM"),
    ("daniel", r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech_OneCore\Voices\Tokens\MSTTS_V110_ptBR_DanielM"),
];

const PALAVRAS: [&str; 12] =
    ["Maktub", "Kauê", "Thaynara", "Itaquaquecetuba", "Catppuccin", "Wesley Krauss", "Pindamonhangaba", "Slint", "Nathália", "Phosphor", "Yasmin", "Uruburetama"];

const COM_NOMES: [&str; 10] = [
    "o tema novo se chama Maktub",
    "o Kauê chegou cedo hoje",
    "mandei a planilha para a Thaynara",
    "a entrega é em Itaquaquecetuba",
    "o Wesley Krauss pediu o relatório",
    "passamos por Pindamonhangaba no domingo",
    "a Nathália e a Yasmin saíram",
    "o ônibus vai até Uruburetama",
    "os ícones são da família Phosphor",
    "a tela foi feita em Slint",
];

const COMUNS: [&str; 12] = [
    "bom dia a todos e sejam bem vindos",
    "hoje vamos falar sobre o clima da cidade",
    "eu gosto muito de música brasileira",
    "o computador novo chegou na semana passada",
    "ela comprou pão leite e café",
    "o trem saiu atrasado por causa da chuva",
    "obrigado pela sua atenção",
    "vamos começar com a primeira pergunta",
    "mandei a encomenda para Ribeirão Preto pelo correio",
    "o João Pedro mora em Porto Alegre com a Mariana",
    "a caça ao tesouro começa no sábado",
    "o conserto do rádio ficou caro",
];

fn normal(s: &str) -> Vec<String> {
    s.to_lowercase().replace('-', " ").split(' ').map(|p| p.chars().filter(|c| c.is_alphanumeric()).collect::<String>()).filter(|p| !p.is_empty()).collect()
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

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pasta = PathBuf::from(&a[1]);
    std::fs::create_dir_all(&pasta).unwrap();
    voz::prova::isolar_registro(&pasta);
    let mut falas = Vec::new();
    for (grupo, frases) in [("com nomes", &COM_NOMES[..]), ("comuns", &COMUNS[..])] {
        for (voz, v) in VOZES {
            for (i, f) in frases.iter().enumerate() {
                let arq = pasta.join(format!("{}-{voz}-{i}.wav", grupo.replace(' ', "-")));
                if !arq.exists() {
                    voz::sapi::sintetizar(v, f, &arq, 0).expect("sintetizar");
                }
                let mut x = vec![0i16; 8000];
                x.extend(pcm(&arq));
                x.extend(vec![0i16; 16_000]);
                let mut c = Cortador::default();
                let mut t = c.por(&x);
                t.extend(c.acabar());
                t.retain(|t| t.voz);
                falas.push((grupo, voz, *f, t));
            }
        }
    }
    let mut m = Motor::abrir(Path::new(&a[2])).expect("modelo");
    let o = Opcoes { fios: 4, contexto: None };
    // O mesmo texto que o app monta em `vocabulario::dica`; a cheia tem o tamanho máximo.
    let curta = format!("{}.", PALAVRAS.join(", "));
    let mut cheia = PALAVRAS.join(", ");
    for n in ["Belchior", "Anhanguera", "Quixeramobim", "Jaqueline", "Schneider", "Votuporanga", "Kubitschek", "Guaratinguetá"].iter().cycle() {
        if cheia.chars().count() + n.len() > 470 {
            break;
        }
        cheia += &format!(", {n}");
    }
    cheia.push('.');
    for (nome, dica) in [("sem dica", String::new()), ("dica curta", curta), ("dica cheia", cheia)] {
        let d = m.dica(&dica);
        println!("\n##### {nome}: {} letras, {} pedaços", dica.chars().count(), d.len());
        for grupo in ["com nomes", "comuns"] {
            let (mut e, mut p, mut exatas, mut n, mut gasto) = (0, 0, 0, 0, 0.0);
            for (_, voz, f, ts) in falas.iter().filter(|x| x.0 == grupo) {
                let mut texto = String::new();
                for t in ts {
                    let i = Instant::now();
                    let r = m.transcrever_com(&t.audio, o, &d, Busca::Direta, &|| false).unwrap().unwrap();
                    gasto += i.elapsed().as_secs_f32();
                    match aceitar(&r) {
                        Some(x) => texto += &format!(" {x}"),
                        None => println!("   recusado {r:?}"),
                    }
                }
                let er = erros(&normal(f), &normal(&texto));
                e += er;
                p += normal(f).len();
                exatas += (er == 0) as usize;
                n += 1;
                if er > 0 {
                    println!("   {er} {voz}: {f} ->{texto}");
                }
            }
            println!("{grupo:10} erro {:.1}% ({e}/{p}), exatas {exatas}/{n}, {:.2}s por fala", 100.0 * e as f32 / p as f32, gasto / n as f32);
        }
        // Sem fala nenhuma: a dica não pode virar texto.
        let mut s = 1u32;
        let ruido: Vec<i16> = (0..16_000 * 6)
            .map(|i| {
                s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let forte = if (i / 8000) % 3 == 0 { 6000.0 } else { 300.0 };
                (((s >> 16) as f32 / 32768.0 - 1.0) * forte) as i16
            })
            .collect();
        for (q, x) in [("silêncio", vec![0i16; 96_000]), ("barulho", ruido)] {
            let r = m.transcrever_com(&x, o, &d, Busca::Direta, &|| false).unwrap().unwrap();
            println!("{q}: passou {:?}; cru {r:?}", aceitar(&r));
        }
    }
    println!("\n##### outras formas de ouvir (sem dica)");
    for (_, voz, f, ts) in falas.iter().filter(|x| x.1 == "maria") {
        let Some(t) = ts.first() else { continue };
        let i = Instant::now();
        let mut v: Vec<String> = Vec::new();
        for b in [Busca::Direta, Busca::Larga, Busca::Solta(0.4), Busca::Solta(0.8)] {
            if let Some(x) = aceitar(&m.transcrever_com(&t.audio, o, &[], b, &|| false).unwrap().unwrap())
                && !v.contains(&x)
            {
                v.push(x);
            }
        }
        println!("{:.2}s {voz}: {f} -> {v:?}; a certa está entre elas: {}", i.elapsed().as_secs_f32(), v.iter().any(|x| erros(&normal(f), &normal(x)) == 0));
    }
}
