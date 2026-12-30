//! Fuzzing dos leitores da fase 1: estraga exemplos e entrega aos leitores, atrás de pânico,
//! travamento ou resposta incoerente. Como usar: `docs/05-fuzzing.md`.
//!
//! O processo principal vigia um filho, que faz o trabalho em lotes. Cada lote depende só da semente
//! e do seu número, então pode ser refeito. Se o filho morrer, o lote é refeito gravando cada caso
//! antes de testá-lo, e sobra em disco o que matou.

use basculante_ferramentas::{cp1252, crc32};
use basculante_formatos::composto::{gravar, Composto, Novo, Versao};
use basculante_formatos::pe::Executavel;
use basculante_formatos::recursos::{aceleradores, dialogo, icone, listar, menu, textos, versao};
use basculante_formatos::{lnk, reg};
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufRead, BufReader, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const FORMATOS: [&str; 5] = ["lnk", "pe", "recursos", "reg", "composto"];
const CASOS_POR_LOTE: u64 = 20_000;
/// Um caso tem poucos KB; demorar isto é travamento.
const LIMITE_POR_CASO: Duration = Duration::from_secs(10);
const TAMANHO_MAXIMO: usize = 64 << 10;
const MORTE_POR_DEMORA: i32 = 3;
const USO: &str = "uso: fuzz <lnk|pe|recursos|reg|composto|todos> [--segundos N] [--semente N]
            [--exemplos pasta] [--falhas pasta]
     fuzz <formato> --caso <arquivo>";

struct Opcoes {
    formato: String,
    segundos: u64,
    semente: u64,
    exemplos: PathBuf,
    falhas: PathBuf,
    caso: Option<PathBuf>,
    /// Só no filho: refazer este lote, gravando cada caso.
    refazer: Option<u64>,
    filho: bool,
}

fn main() -> ExitCode {
    let resultado = opcoes().and_then(|o| match &o.caso {
        Some(caso) => ler_arquivo(caso).map(|d| um_caso(&o.formato, &d)),
        None if o.filho => trabalhar(&o).map(|()| true),
        None => vigiar(&o),
    });
    match resultado {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

fn opcoes() -> Result<Opcoes, String> {
    let mut argumentos = std::env::args().skip(1);
    let formato = argumentos.next().ok_or(USO)?;
    if formato != "todos" && !FORMATOS.contains(&formato.as_str()) {
        return Err(USO.to_string());
    }
    let mut o = Opcoes {
        formato,
        segundos: 60,
        semente: 1,
        exemplos: "testes/fuzz".into(),
        falhas: "target/falhas".into(),
        caso: None,
        refazer: None,
        filho: false,
    };
    while let Some(nome) = argumentos.next() {
        let valor = argumentos.next().ok_or(USO)?;
        let numero = || valor.parse::<u64>().map_err(|_| USO.to_string());
        match nome.as_str() {
            "--segundos" => o.segundos = numero()?,
            "--semente" => o.semente = numero()?,
            "--exemplos" => o.exemplos = valor.into(),
            "--falhas" => o.falhas = valor.into(),
            "--caso" => o.caso = Some(valor.into()),
            "--filho" => o.filho = valor == "sim",
            "--refazer" => o.refazer = Some(numero()?),
            _ => return Err(USO.to_string()),
        }
    }
    if o.formato == "todos" && (o.filho || o.caso.is_some()) {
        return Err(USO.to_string());
    }
    Ok(o)
}

fn ler_arquivo(caminho: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(caminho).map_err(|e| format!("{}: {e}", caminho.display()))
}

fn um_caso(formato: &str, dados: &[u8]) -> bool {
    match catch_unwind(AssertUnwindSafe(|| testar(formato, dados))) {
        Ok(resposta) => {
            println!("sem falha (resposta {resposta:016x})");
            true
        }
        Err(_) => false,
    }
}

// Processo principal.

fn vigiar(o: &Opcoes) -> Result<bool, String> {
    let formatos = match o.formato.as_str() {
        "todos" => FORMATOS.to_vec(),
        um => vec![um],
    };
    let cada = Duration::from_secs(o.segundos) / formatos.len() as u32;
    let mut limpo = true;
    for formato in formatos {
        let inicio = Instant::now();
        let (mut lote, mut casos, mut falhas, mut soltas) = (0, 0, 0, 0);
        // Pelo menos um lote, mesmo com pouco tempo.
        while lote == 0 || inicio.elapsed() < cada {
            let resta = cada.saturating_sub(inicio.elapsed());
            let r = filho(o, formato, lote, resta.as_secs(), None)?;
            lote = r.proximo_lote;
            casos += r.casos;
            falhas += r.falhas;
            if r.morreu {
                println!("{formato}: o processo morreu no lote {lote}; refazendo");
                let de_novo = filho(o, formato, lote, 0, Some(lote))?;
                let caso = pasta_de_falhas(o, formato)?.join(format!("lote-{lote}-ultimo.bin"));
                casos += de_novo.casos;
                if de_novo.morreu {
                    falhas += 1;
                    println!("{formato}: caso em {}", caso.display());
                } else {
                    soltas += 1;
                    println!("{formato}: não se repetiu (falta de memória ou de tempo?)");
                }
                lote += 1;
            }
        }
        let tempo = inicio.elapsed().as_secs();
        println!(
            "{formato}: semente {}, {lote} lotes, {casos} casos em {tempo} s, {falhas} falhas",
            o.semente
        );
        if soltas > 0 {
            println!("{formato}: {soltas} interrupções que não se repetiram");
        }
        limpo &= falhas == 0;
    }
    Ok(limpo)
}

#[derive(Default)]
struct Resultado {
    proximo_lote: u64,
    casos: u64,
    falhas: u64,
    morreu: bool,
}

/// Roda um filho até o tempo acabar ou ele morrer. Ele avisa cada lote terminado e cada falha.
fn filho(
    o: &Opcoes,
    formato: &str,
    lote: u64,
    segundos: u64,
    refazer: Option<u64>,
) -> Result<Resultado, String> {
    let erro = |e: std::io::Error| format!("não foi possível abrir o processo de teste: {e}");
    let mut c = Command::new(std::env::current_exe().map_err(erro)?);
    c.arg(formato).args(["--filho", "sim"]);
    c.args(["--segundos", &segundos.to_string()]);
    c.args(["--semente", &o.semente.to_string()]);
    c.arg("--exemplos").arg(&o.exemplos);
    c.arg("--falhas").arg(&o.falhas);
    if let Some(l) = refazer {
        c.args(["--refazer", &l.to_string()]);
    }
    let mut processo = c
        .env("FUZZ_LOTE", lote.to_string())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(erro)?;
    let mut r = Resultado {
        proximo_lote: lote,
        ..Resultado::default()
    };
    if let Some(saida) = processo.stdout.take() {
        for linha in BufReader::new(saida).lines().map_while(Result::ok) {
            match linha.split_once(' ') {
                Some(("lote", n)) => {
                    r.proximo_lote = n.parse::<u64>().map_or(r.proximo_lote, |n| n + 1);
                    r.casos += CASOS_POR_LOTE;
                }
                Some(("falha", texto)) => {
                    r.falhas += 1;
                    println!("{formato}: {texto}");
                }
                _ => {}
            }
        }
    }
    let fim = processo.wait().map_err(erro)?;
    if fim.code() == Some(2) {
        return Err(format!("{formato}: o processo de teste não começou"));
    }
    r.morreu = !fim.success();
    Ok(r)
}

fn pasta_de_falhas(o: &Opcoes, formato: &str) -> Result<PathBuf, String> {
    let pasta = o.falhas.join(formato);
    std::fs::create_dir_all(&pasta).map_err(|e| format!("{}: {e}", pasta.display()))?;
    Ok(pasta)
}

// Processo filho.

fn trabalhar(o: &Opcoes) -> Result<(), String> {
    let exemplos = ler_exemplos(&o.exemplos.join(&o.formato))?;
    let falhas = pasta_de_falhas(o, &o.formato)?;
    let onde = Arc::new(Mutex::new(String::new()));
    let anotar = Arc::clone(&onde);
    std::panic::set_hook(Box::new(move |p| {
        if let Ok(mut texto) = anotar.lock() {
            *texto = p.to_string().replace('\n', " ");
        }
    }));

    let feitos = Arc::new(AtomicU64::new(0));
    vigia_de_tempo(Arc::clone(&feitos));

    let inicio = Instant::now();
    let mut vistas = HashSet::new();
    let primeiro = std::env::var("FUZZ_LOTE").ok().and_then(|l| l.parse().ok());
    let mut lote = primeiro.unwrap_or(0);
    loop {
        let ultimo = falhas.join(format!("lote-{lote}-ultimo.bin"));
        let mut sorteio = Sorteio::novo(o.semente, lote);
        let mut acervo = exemplos.clone();
        let mut respostas = HashSet::new();
        for _ in 0..CASOS_POR_LOTE {
            let caso = estragar(&mut sorteio, &acervo);
            if o.refazer.is_some() {
                std::fs::write(&ultimo, &caso).map_err(|e| e.to_string())?;
            }
            match catch_unwind(AssertUnwindSafe(|| testar(&o.formato, &caso))) {
                // Resposta nova: o caso chegou a um lugar diferente e serve de partida para outros.
                Ok(resposta) if respostas.insert(resposta) && acervo.len() < 2000 => {
                    acervo.push(caso);
                }
                Ok(_) => {}
                Err(_) => {
                    let texto = onde.lock().map(|t| t.clone()).unwrap_or_default();
                    // Um arquivo por lugar do código basta.
                    if vistas.insert(texto.clone()) {
                        let nome = falhas.join(format!("panico-{:08x}.bin", crc32(&caso)));
                        std::fs::write(&nome, &caso).map_err(|e| e.to_string())?;
                        println!("falha {} no lote {lote}: {texto}", nome.display());
                    }
                }
            }
            feitos.fetch_add(1, Ordering::Relaxed);
        }
        println!("lote {lote}");
        if o.refazer.is_some() {
            return std::fs::remove_file(&ultimo).map_err(|e| e.to_string());
        }
        if inicio.elapsed().as_secs() >= o.segundos {
            return Ok(());
        }
        lote += 1;
    }
}

/// Encerra o processo se um caso não terminar; o principal refaz o lote e fica com o arquivo.
fn vigia_de_tempo(feitos: Arc<AtomicU64>) {
    std::thread::spawn(move || {
        let (mut antes, mut desde) = (u64::MAX, Instant::now());
        loop {
            std::thread::sleep(Duration::from_millis(500));
            let agora = feitos.load(Ordering::Relaxed);
            if agora != antes {
                (antes, desde) = (agora, Instant::now());
            } else if desde.elapsed() > LIMITE_POR_CASO {
                eprintln!("um caso passou de {} s", LIMITE_POR_CASO.as_secs());
                let _ = std::io::stdout().flush();
                std::process::exit(MORTE_POR_DEMORA);
            }
        }
    });
}

fn ler_exemplos(pasta: &Path) -> Result<Vec<Vec<u8>>, String> {
    let erro = |e: std::io::Error| format!("{}: {e}", pasta.display());
    let mut caminhos = Vec::new();
    for item in std::fs::read_dir(pasta).map_err(erro)? {
        caminhos.push(item.map_err(erro)?.path());
    }
    // A ordem da pasta varia entre sistemas, e o sorteio depende dela.
    caminhos.sort();
    let lidos: Result<Vec<_>, _> = caminhos.iter().map(|c| ler_arquivo(c)).collect();
    let mut exemplos = lidos?;
    exemplos.retain(|e| (1..=TAMANHO_MAXIMO).contains(&e.len()));
    if exemplos.is_empty() {
        return Err(format!("{}: nenhum exemplo", pasta.display()));
    }
    Ok(exemplos)
}

// Sorteio e mudanças.

struct Sorteio(u64);

impl Sorteio {
    fn novo(semente: u64, lote: u64) -> Self {
        // SplitMix64: sementes vizinhas dão sequências sem relação.
        let mut z = semente.rotate_left(32) ^ lote.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        z = (z ^ z >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ z >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
        Self((z ^ z >> 31).max(1))
    }

    fn numero(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn ate(&mut self, limite: usize) -> usize {
        (self.numero() >> 8) as usize % limite.max(1)
    }
}

fn estragar(s: &mut Sorteio, acervo: &[Vec<u8>]) -> Vec<u8> {
    let mut d = acervo[s.ate(acervo.len())].clone();
    for _ in 0..1 + s.ate(5) {
        if d.is_empty() {
            break;
        }
        let i = s.ate(d.len());
        match s.ate(12) {
            0..=2 => d[i] = s.numero() as u8,
            3 => d[i] ^= 1 << s.ate(8),
            4..=6 => campo(s, &mut d, i),
            7 => d.truncate(i),
            // Apaga, repete ou traz de outro exemplo um trecho.
            8 => {
                let fim = i + s.ate((d.len() - i).min(64) + 1);
                d.drain(i..fim);
            }
            9 => {
                let fim = i + s.ate((d.len() - i).min(64) + 1);
                let trecho = d[i..fim].to_vec();
                let para = s.ate(d.len());
                d.splice(para..para, trecho);
            }
            10 => {
                let outro = &acervo[s.ate(acervo.len())];
                let j = s.ate(outro.len());
                let fim = j + s.ate((outro.len() - j).min(256) + 1);
                for (a, b) in d[i..].iter_mut().zip(&outro[j..fim]) {
                    *a = *b;
                }
            }
            _ => d.extend((0..s.ate(32)).map(|_| s.0 as u8)),
        }
    }
    d.truncate(TAMANHO_MAXIMO);
    d
}

/// Troca um número de 2, 4 ou 8 bytes por um valor de borda ou por um vizinho do que havia.
fn campo(s: &mut Sorteio, d: &mut [u8], posicao: usize) {
    let largura = [2, 4, 4, 8][s.ate(4)];
    let posicao = posicao & !1;
    let Some(bytes) = d.get_mut(posicao..posicao + largura) else {
        return;
    };
    let mut atual = [0; 8];
    atual[..largura].copy_from_slice(bytes);
    let atual = u64::from_le_bytes(atual);
    let valor = match s.ate(8) {
        0 => 0,
        1 => u64::MAX,
        2 => 1 << s.ate(largura * 8),
        3 => (1 << s.ate(largura * 8)) - 1,
        4 => atual.wrapping_add(1 + s.ate(16) as u64),
        5 => atual.wrapping_sub(1 + s.ate(16) as u64),
        6 => u64::MAX - s.ate(16) as u64,
        _ => s.ate(4096) as u64,
    };
    bytes.copy_from_slice(&valor.to_le_bytes()[..largura]);
}

// O que cada formato precisa aguentar. A resposta resume o resultado, para achar casos novos.

fn testar(formato: &str, d: &[u8]) -> u64 {
    match formato {
        "lnk" => testar_lnk(d),
        "pe" => testar_pe(d),
        "recursos" => testar_recursos(d),
        "reg" => testar_reg(d),
        _ => testar_composto(d),
    }
}

fn resumir(valor: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    valor.hash(&mut h);
    h.finish()
}

/// Motivo do erro, ou o que `ver` tira do resultado.
fn ou_motivo<T, U: Hash>(
    r: Result<T, basculante_formatos::Erro>,
    ver: impl FnOnce(&T) -> U,
) -> Result<U, &'static str> {
    r.as_ref().map(ver).map_err(|e| e.motivo)
}

fn testar_lnk(d: &[u8]) -> u64 {
    resumir(ou_motivo(lnk::ler(d, cp1252), |a| {
        let destino = a.destino(|_| Some("C:\\raiz".to_string()));
        let formas = [
            destino.is_some(),
            a.destino_local.is_some(),
            a.destino_ids.is_some(),
            a.nome.is_some(),
        ];
        (formas, a.extras.len().min(4))
    }))
}

fn testar_pe(d: &[u8]) -> u64 {
    resumir(ou_motivo(Executavel::ler(d), |e| {
        (
            e.largo,
            ou_motivo(e.exportacoes(), |v| v.len().min(8)),
            ou_motivo(e.importacoes(), |v| v.len().min(4)),
            ou_motivo(e.importacoes_tardias(), |v| v.len().min(4)),
            ou_motivo(e.relocacoes(), |v| v.len().min(8)),
            ou_motivo(e.mapa(), Vec::len),
        )
    }))
}

fn testar_recursos(d: &[u8]) -> u64 {
    let arvore = ou_motivo(Executavel::ler(d), |e| {
        ou_motivo(listar(e), |r| {
            let _: Vec<_> = r.iter().map(|r| pecas(r.dados)).collect();
            r.len().min(8)
        })
    });
    resumir((arvore, pecas(d)))
}

fn pecas(d: &[u8]) -> u64 {
    let imagem = |cursor| ou_motivo(icone::imagem(d, cursor), |i| i.largura.min(4));
    resumir((
        ou_motivo(versao(d), |v| v.textos.len().min(4)),
        ou_motivo(textos(1, d), |t| t.len().min(4)),
        ou_motivo(icone::grupo(d), |_| 0),
        (imagem(false), imagem(true)),
        ou_motivo(menu::ler(d), |m| m.itens.len().min(4)),
        ou_motivo(dialogo::ler(d), |x| x.controles.len().min(4)),
        ou_motivo(aceleradores::ler(d), |a| a.len().min(4)),
    ))
}

fn testar_reg(d: &[u8]) -> u64 {
    // Uma página simples e uma de dois bytes por letra.
    let paginas = [1252, 932].map(reg::PaginaWindows::nova);
    let mut respostas = Vec::new();
    for pagina in paginas.iter().flatten() {
        respostas.push(ou_motivo(reg::ler(d, pagina), |lidas| {
            // O que gravamos, lido de volta, tem de gravar igual.
            let gravado = reg::gravar(lidas);
            if let Ok(de_novo) = reg::ler(&gravado, pagina) {
                assert!(
                    reg::gravar(&de_novo) == gravado,
                    "a segunda gravação saiu diferente"
                );
            }
            let tipos: HashSet<_> = lidas.iter().map(std::mem::discriminant).collect();
            (tipos.len(), lidas.len().min(16), gravado.len() / 16)
        }));
    }
    resumir(respostas)
}

fn testar_composto(d: &[u8]) -> u64 {
    resumir(ou_motivo(Composto::ler(d), |c| {
        let mut novos = Vec::new();
        let mut motivos = Vec::new();
        for i in c.itens() {
            let _ = c.ler_parte(i, 5000);
            match c.conteudo(i) {
                Ok(conteudo) => novos.push(Novo {
                    caminho: i.caminho.clone(),
                    tipo: i.tipo,
                    classe: i.classe,
                    estado: i.estado,
                    criacao: i.criacao,
                    alteracao: i.alteracao,
                    conteudo,
                }),
                Err(e) => motivos.push(e.motivo),
            }
        }
        let versoes = [Versao::Tres, Versao::Quatro].map(|v| {
            ou_motivo(gravar(v, &c.classe_raiz, c.estado_raiz, &novos), |g| {
                conferir_composto(g, &novos)
            })
        });
        motivos.sort_unstable();
        motivos.dedup();
        (versoes, motivos, novos.len().min(16))
    }))
}

/// O que gravamos tem de ser lido de volta com os mesmos caminhos e conteúdos.
fn conferir_composto(gravado: &[u8], novos: &[Novo]) {
    let Ok(c) = Composto::ler(gravado) else {
        panic!("não lemos o que gravamos");
    };
    let completo = c.falhas().is_empty() && c.itens().len() == novos.len();
    assert!(completo, "faltam itens no gravado");
    let mut lidos: Vec<_> = c
        .itens()
        .iter()
        .map(|i| (&i.caminho, c.conteudo(i).ok()))
        .collect();
    let mut quer: Vec<_> = novos
        .iter()
        .map(|n| (&n.caminho, Some(n.conteudo.clone())))
        .collect();
    lidos.sort();
    quer.sort();
    assert!(lidos == quer, "o gravado voltou diferente");
}
