//! Mede a fala livre em português com o modelo local. Sem microfone e sem som: a voz é sintetizada
//! em arquivo. Uso: `medida_pt <pasta> <modelo.bin> [fios,fios] [contexto cheio: 0/1]`.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use voz::livre::*;
use voz::prova::pcm;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes, GetSystemTimes};

const MARIA: &str = r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech_OneCore\Voices\Tokens\MSTTS_V110_ptBR_MariaM";
const DANIEL: &str = r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech_OneCore\Voices\Tokens\MSTTS_V110_ptBR_DanielM";

/// `|` separa as formas de escrever que valem igual (número por extenso ou em algarismos).
const FRASES: [&str; 24] = [
    "bom dia a todos e sejam bem vindos",
    "hoje vamos falar sobre o clima da cidade",
    "a reunião começa às dez horas|a reunião começa às 10 horas|a reunião começa às 10h",
    "eu gosto muito de música brasileira",
    "o computador novo chegou na semana passada",
    "precisamos terminar o relatório até sexta feira",
    "ela comprou pão leite e café",
    "o trem saiu atrasado por causa da chuva",
    "obrigado pela sua atenção",
    "vamos começar com a primeira pergunta",
    "o pedido custou trezentos e quarenta e sete reais|o pedido custou 347 reais|o pedido custou r 347",
    "nasci no dia vinte e três de abril de mil novecentos e oitenta e nove|nasci no dia 23 de abril de 1989",
    "faltam quinze minutos para as oito da noite|faltam 15 minutos para as oito da noite|faltam 15 minutos para as 8 da noite",
    "o apartamento fica no número mil duzentos e cinco|o apartamento fica no número 1205",
    "a taxa subiu dois vírgula cinco por cento neste mês|a taxa subiu 2 5 neste mês|a taxa subiu 25 neste mês",
    "a Fernanda e o Guilherme viajaram para Florianópolis",
    "o doutor Henrique Albuquerque atende em Belo Horizonte|o dr henrique albuquerque atende em belo horizonte",
    "a Beatriz Nogueira trabalha na prefeitura de Campinas",
    "o João Pedro mora em Porto Alegre com a Mariana",
    "mandei a encomenda para Ribeirão Preto pelo correio",
    "quando cheguei em casa ontem à noite percebi que tinha esquecido a chave no escritório e precisei ligar para o meu irmão que mora do outro lado da cidade para ele me trazer a cópia",
    "se o tempo continuar assim até o fim da semana a gente pode ir para a praia no sábado de manhã e voltar só no domingo depois do almoço sem pegar muito trânsito na estrada",
    "o governo anunciou hoje um novo programa para a recuperação das escolas públicas que vai começar pelas cidades menores do interior e deve levar três anos até chegar às capitais|o governo anunciou hoje um novo programa para a recuperação das escolas públicas que vai começar pelas cidades menores do interior e deve levar 3 anos até chegar às capitais",
    "antes de desligar o computador salve todos os arquivos feche os programas abertos e espere alguns segundos porque a atualização pode demorar um pouco mais do que o normal",
];

fn normal(s: &str) -> Vec<String> {
    s.to_lowercase().replace('-', " ").split(|c: char| c == ' ').map(|p| p.chars().filter(|c| c.is_alphanumeric()).collect::<String>()).filter(|p| !p.is_empty()).collect()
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

struct Sorte(u32);
impl Sorte {
    fn um(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

fn ruido(n: usize) -> Vec<f32> {
    // Ruído de sala: branco misturado com grave.
    let mut s = Sorte(77);
    let mut g = 0.0;
    (0..n)
        .map(|_| {
            let b = s.um();
            g = 0.95 * g + 0.3 * b;
            g + 0.3 * b
        })
        .collect()
}

fn musica(n: usize) -> Vec<f32> {
    // Acordes com batida, trocando a cada segundo.
    let acordes = [[261.6, 329.6, 392.0], [220.0, 261.6, 329.6], [174.6, 220.0, 261.6], [196.0, 246.9, 293.7]];
    (0..n)
        .map(|i| {
            let t = i as f32 / 16_000.0;
            let a = acordes[t as usize % 4];
            let nota: f32 = a.iter().map(|f| (6.283 * f * t).sin() + 0.4 * (12.566 * f * t).sin()).sum();
            let b = (t * 2.0).fract();
            nota * (0.4 + 0.6 * (-3.0 * (t * 4.0).fract()).exp()) + 3.0 * (-20.0 * b).exp() * (6.283 * 70.0 * t).sin()
        })
        .collect()
}

fn rms(p: impl Iterator<Item = f32>) -> f32 {
    let (s, n) = p.fold((0.0, 0), |(s, n), x| (s + x * x, n + 1));
    (s / n.max(1) as f32).sqrt()
}

/// Mistura `fundo` na voz com a relação pedida, em dB, medida só onde há voz.
fn misturar(voz: &[i16], fundo: &[f32], db: f32) -> Vec<i16> {
    let v = rms(voz.iter().filter(|a| a.unsigned_abs() > 200).map(|a| *a as f32));
    let g = v / 10f32.powf(db / 20.0) / rms(fundo.iter().copied());
    voz.iter().zip(fundo).map(|(a, b)| (*a as f32 + b * g).clamp(-32768.0, 32767.0) as i16).collect()
}

fn memoria() -> (u64, u64, u64) {
    let mut c = PROCESS_MEMORY_COUNTERS::default();
    let _ = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut c, size_of::<PROCESS_MEMORY_COUNTERS>() as u32) };
    ((c.PeakWorkingSetSize >> 20) as u64, (c.WorkingSetSize >> 20) as u64, (c.PeakPagefileUsage >> 20) as u64)
}

/// Tempo de CPU em segundos: (ocioso, total, deste processo), somando todos os núcleos.
fn cpu() -> [f64; 3] {
    let mut t = [FILETIME::default(); 7];
    let [a, b, c, d, e, f, g] = &mut t;
    unsafe {
        let _ = GetSystemTimes(Some(a), Some(b), Some(c));
        let _ = GetProcessTimes(GetCurrentProcess(), d, e, f, g);
    }
    let s = |f: FILETIME| (((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64) as f64 / 1e7;
    // O tempo do núcleo já inclui o ocioso.
    [s(t[0]), s(t[1]) + s(t[2]), s(t[5]) + s(t[6])]
}

/// Uso da CPU desde `antes`, 0 a 1: (este processo, os outros).
fn uso(antes: [f64; 3]) -> (f64, f64) {
    let d = cpu();
    let t = (d[1] - antes[1]).max(1e-6);
    let meu = (d[2] - antes[2]) / t;
    (meu, 1.0 - (d[0] - antes[0]) / t - meu)
}

fn mediana(v: &mut [f32]) -> (f32, f32) {
    v.sort_unstable_by(f32::total_cmp);
    if v.is_empty() { (f32::NAN, f32::NAN) } else { (v[v.len() / 2], v[v.len() - 1]) }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pasta = PathBuf::from(&a[1]);
    let modelo = Path::new(&a[2]);
    let fios: Vec<i32> = a.get(3).map_or("4,6", String::as_str).split(',').map(|x| x.parse().unwrap()).collect();
    let contextos: Vec<Option<i32>> = if a.get(4).is_some_and(|x| x == "1") { vec![None, Some(1500)] } else { vec![None] };
    let detalhe = a.iter().any(|x| x == "tudo");
    std::fs::create_dir_all(&pasta).unwrap();
    // Sintetiza antes de carregar o modelo.
    voz::prova::isolar_registro(&pasta);
    let mut limpos = Vec::new();
    for (nome, v) in [("maria", MARIA), ("daniel", DANIEL)] {
        for (i, f) in FRASES.iter().enumerate() {
            let arq = pasta.join(format!("{nome}-{i}.wav"));
            if !arq.exists() {
                voz::sapi::sintetizar(v, f.split('|').next().unwrap(), &arq, 0).expect("sintetizar");
            }
            let mut x = vec![0i16; 8000];
            x.extend(pcm(&arq));
            x.extend(vec![0i16; 16_000]);
            limpos.push((nome, *f, x));
        }
    }
    println!("memória antes de carregar: {:?} MB (pico, agora, pico reservado)", memoria());
    if a.iter().any(|x| x == "sessao") {
        return sessao(&limpos);
    }
    let t = Instant::now();
    let mut m = Motor::abrir(modelo).expect("modelo");
    println!("carregou em {:.2}s; memória {:?} MB", t.elapsed().as_secs_f32(), memoria());

    if a.iter().any(|x| x == "bancada") {
        // O menor tempo entre várias repetições é o que mais se aproxima da máquina livre.
        for (i, alvo) in [(8, 3.0), (20, 9.0)] {
            let mut x = limpos[i].2.clone();
            x.truncate((alvo * 16_000.0) as usize);
            for contexto in [None, Some(256), Some(1500)] {
                for f in [4, 6, 8] {
                    let mut v: Vec<(f32, f64)> = (0..6)
                        .map(|_| {
                            let (i, c) = (Instant::now(), cpu());
                            m.transcrever(&x, Opcoes { fios: f, contexto }, &|| false).unwrap();
                            (i.elapsed().as_secs_f32(), uso(c).1)
                        })
                        .collect();
                    v.sort_by(|a, b| a.0.total_cmp(&b.0));
                    println!("{:.1} s de áudio, {f} fios, contexto {contexto:?}: menor {:.2}s (outros {:.0}%), mediana {:.2}s", x.len() as f32 / 16e3, v[0].0, v[0].1 * 100.0, v[3].0);
                }
            }
        }
        println!("memória {:?}", memoria());
        return;
    }
    for contexto in contextos {
        for &f in &fios {
            let o = Opcoes { fios: f, contexto };
            println!("\n##### {f} fios, contexto {contexto:?}");
            let so = a.iter().find_map(|x| x.strip_prefix("so="));
            for cond in ["limpo", "ruido 10 dB", "ruido 5 dB", "musica 10 dB"] {
                if so.is_some_and(|x| !cond.starts_with(x)) {
                    continue;
                }
                let antes = cpu();
                let (mut e, mut p, mut exatas, mut som, mut gasto, mut atrasos) = (0, 0, 0, 0.0, 0.0, Vec::new());
                let mut calmos: Vec<(f32, f32)> = Vec::new();
                let mut vozes = std::collections::BTreeMap::<&str, (usize, usize)>::new();
                for (nome, frase, limpo) in &limpos {
                    let audio = match cond {
                        "limpo" => limpo.clone(),
                        "ruido 10 dB" => misturar(limpo, &ruido(limpo.len()), 10.0),
                        "ruido 5 dB" => misturar(limpo, &ruido(limpo.len()), 5.0),
                        _ => misturar(limpo, &musica(limpo.len()), 10.0),
                    };
                    let mut c = Cortador::default();
                    let mut trechos = c.por(&audio);
                    trechos.extend(c.acabar());
                    trechos.retain(|t| t.voz);
                    let mut texto = String::new();
                    for t in &trechos {
                        let (i, c) = (Instant::now(), cpu());
                        let r = m.transcrever(&t.audio, o, &|| false).unwrap().unwrap();
                        let s = i.elapsed().as_secs_f32();
                        if uso(c).1 < 0.3 {
                            calmos.push((t.audio.len() as f32 / 16_000.0, s));
                        }
                        gasto += s;
                        som += t.audio.len() as f32 / 16_000.0;
                        atrasos.push(0.6 + s);
                        match aceitar(&r) {
                            Some(x) => texto += &format!(" {x}"),
                            None => println!("   recusado {r:?}"),
                        }
                    }
                    let ouvido = normal(&texto);
                    let (er, n) = frase.split('|').map(|v| (erros(&normal(v), &ouvido), normal(v).len())).min().unwrap();
                    e += er;
                    p += n;
                    exatas += (er == 0) as usize;
                    let z = vozes.entry(nome).or_default();
                    z.0 += er;
                    z.1 += n;
                    if er > 0 || detalhe {
                        println!("   {er} {nome}: {} -> {texto}", frase.split('|').next().unwrap());
                    }
                }
                let (md, mx) = mediana(&mut atrasos);
                println!(
                    "{cond:13} erro {:.1}% ({e}/{p}) {vozes:?} exatas {exatas}/{} | {:.2}s por segundo de áudio | atraso mediana {md:.2}s máximo {mx:.2}s | CPU: eu {:.0}%, outros {:.0}%",
                    100.0 * e as f32 / p as f32, limpos.len(), gasto / som, 100.0 * uso(antes).0, 100.0 * uso(antes).1
                );
                let (a, g) = calmos.iter().fold((0.0, 0.0), |x, y| (x.0 + y.0, x.1 + y.1));
                let (md, mx) = mediana(&mut calmos.iter().map(|x| x.1 + 0.6).collect::<Vec<_>>());
                println!("   com os outros abaixo de 30% da CPU: {} trechos, {:.2}s por segundo de áudio, atraso mediana {md:.2}s máximo {mx:.2}s", calmos.len(), g / a);
            }
            if so.is_some_and(|x| x != "nada") {
                continue;
            }
            // Nada disto tem fala: qualquer texto é invenção.
            let n = 16_000 * 30;
            let nivel = |v: Vec<f32>, r: f32| { let g = r / rms(v.iter().copied()); v.iter().map(|x| (x * g) as i16).collect::<Vec<i16>>() };
            let sala: Vec<i16> = nivel(ruido(n), 700.0);
            // Barulhos soltos: batidas de ruído que passam pelo cortador.
            let batidas: Vec<i16> = nivel(ruido(n), 4000.0).iter().enumerate().map(|(i, x)| { let t = i as f32 / 16_000.0; (*x as f32 * (if (t / 2.0).fract() < 0.4 { (t * 11.0).sin().abs() } else { 0.01 })) as i16 }).collect();
            for (nome, som) in [
                ("silêncio", vec![0i16; n]),
                ("ruído de sala", sala),
                ("tom 440", (0..n).map(|i| (5000.0 * (i as f32 * 0.1728).sin()) as i16).collect()),
                ("música", nivel(musica(n), 3000.0)),
                ("barulhos soltos", batidas),
            ] {
                let mut c = Cortador::default();
                let mut trechos = c.por(&som);
                trechos.extend(c.acabar());
                trechos.retain(|t| t.voz);
                let r: Vec<_> = trechos.iter().map(|t| m.transcrever(&t.audio, o, &|| false).unwrap().unwrap()).collect();
                let passou: Vec<_> = r.iter().filter_map(aceitar).collect();
                println!("{nome:16} 30 s: {} trechos no modelo, inventou {passou:?}; cru {r:?}", trechos.len());
                // E sem a primeira barreira:
                let r = m.transcrever(&som[..16_000 * 10], o, &|| false).unwrap().unwrap();
                println!("{:16} 10 s direto no modelo: {:?} -> {r:?}", "", aceitar(&r));
            }
            println!("memória {:?} MB (pico, agora, pico reservado)", memoria());
        }
    }
}

/// A sessão de verdade (conferência do arquivo, corte, parciais e final), em tempo real.
fn sessao(limpos: &[(&str, &str, Vec<i16>)]) {
    let (tx, rx) = std::sync::mpsc::channel();
    let abriu = Instant::now();
    let s = voz::Livre::abrir(true, move |d| drop(tx.send((Instant::now(), d))));
    match rx.recv() {
        Ok((_, voz::Dito::Pronto)) => println!("pronto em {:.2}s, com o SHA-256 conferido; memória {:?}", abriu.elapsed().as_secs_f32(), memoria()),
        x => return println!("não abriu: {x:?}"),
    }
    let mut tudo = Vec::new();
    for i in [0, 11, 20, 23, 36, 45] {
        tudo.extend_from_slice(&limpos[i].2);
    }
    let (fila, t0) = (s.fila.clone(), Instant::now());
    let n = tudo.len();
    std::thread::spawn(move || {
        for (i, p) in tudo.chunks(320).enumerate() {
            std::thread::sleep(Duration::from_millis(20 * i as u64).saturating_sub(t0.elapsed()));
            fila.por(p);
        }
        fila.fechar();
    });
    let c = cpu();
    let mut atrasos = Vec::new();
    while let Ok((t, d)) = rx.recv() {
        let t = (t - t0).as_secs_f32();
        if let voz::Dito::Texto { ate, .. } = &d {
            atrasos.push(t - *ate as f32 / 16e3);
        }
        println!("{t:6.2}s {d:?}");
        if d == voz::Dito::Fim {
            break;
        }
    }
    let (md, mx) = mediana(&mut atrasos);
    let (eu, outros) = uso(c);
    println!("{:.0} s em tempo real: atraso do fim da voz ao texto final mediana {md:.2}s máximo {mx:.2}s; CPU eu {:.0}%, outros {:.0}%; memória {:?}", n as f32 / 16e3, eu * 100.0, outros * 100.0, memoria());
    drop(s);
    println!("depois de desligar: memória {:?} (pico, agora, pico reservado)", memoria());
}
