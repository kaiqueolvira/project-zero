//! A lista de gravações: arquivos de som de uma pasta, mais as marcas de cada um.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::sistema::{erro_disco, mover};

pub const EXTENSOES: [&str; 6] = ["m4a", "mp3", "wma", "flac", "wav", "aac"];

#[derive(Clone, Debug)]
pub struct Item {
    pub caminho: PathBuf,
    pub nome: String,
    pub quando: SystemTime,
    pub tam: u64,
    /// Segundos. `None` enquanto não foi lida; negativa se o arquivo não abre.
    pub dur: Option<f64>,
}

pub fn e_som(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| EXTENSOES.iter().any(|x| x.eq_ignore_ascii_case(e)))
}

/// Mais recentes primeiro. Pasta que não existe é lista vazia.
pub fn listar(pasta: &Path) -> Vec<Item> {
    let mut v: Vec<Item> = std::fs::read_dir(pasta)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let caminho = e.path();
            let nome = caminho.file_stem()?.to_string_lossy().into_owned();
            let m = e.metadata().ok().filter(|m| m.is_file())?;
            if !e_som(&caminho) || e.file_name().to_string_lossy().starts_with(".gravando-") {
                return None;
            }
            Some(Item { caminho, nome, quando: m.modified().ok()?, tam: m.len(), dur: None })
        })
        .collect();
    v.sort_by(|a, b| b.quando.cmp(&a.quando).then_with(|| a.nome.cmp(&b.nome)));
    v
}

/// Minúsculas e sem acento, para a busca achar "gravacao" em "Gravação".
pub fn simples(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

// ---------------------------------------------------------------- nomes

/// Confere um nome digitado (sem extensão).
pub fn limpar_nome(s: &str) -> Result<String, String> {
    let s = s.trim().trim_end_matches('.').trim_end();
    if s.is_empty() {
        return Err("Digite um nome.".into());
    }
    if s.chars().any(|c| "\\/:*?\"<>|".contains(c) || c.is_control()) {
        return Err("O nome não pode ter \\ / : * ? \" < > |".into());
    }
    if s.encode_utf16().count() > 180 {
        return Err("O nome é comprido demais.".into());
    }
    let base = s.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    let numerado = base.len() == 4 && (base.starts_with("COM") || base.starts_with("LPT")) && base.ends_with(|c: char| c.is_ascii_digit());
    if numerado || ["CON", "PRN", "AUX", "NUL"].contains(&base.as_str()) {
        return Err("O Windows reserva esse nome. Use outro.".into());
    }
    Ok(s.to_string())
}

/// Já há uma gravação com esse nome, em qualquer formato?
fn ocupado(pasta: &Path, nome: &str) -> bool {
    EXTENSOES.iter().any(|e| pasta.join(format!("{nome}.{e}")).exists())
}

/// Põe `de` em `pasta` com o nome pedido ou o próximo livre ("Nome (2)"), sem substituir nada.
pub fn mover_para_livre(de: &Path, pasta: &Path, nome: &str, ext: &str) -> Result<PathBuf, String> {
    for i in 1..10_000 {
        let n = if i == 1 { nome.to_string() } else { format!("{nome} ({i})") };
        if ocupado(pasta, &n) {
            continue;
        }
        let p = pasta.join(format!("{n}.{ext}"));
        match mover(de, &p) {
            Ok(()) => return Ok(p),
            // Alguém criou o arquivo neste instante: tenta o próximo número.
            Err(e) if matches!(e.raw_os_error(), Some(80 | 183)) => {}
            Err(e) => return Err(erro_disco(&e)),
        }
    }
    Err("há gravações demais com esse nome".into())
}

/// Nome para o arquivo que ainda está sendo escrito; não aparece na lista.
pub fn temporario(pasta: &Path, ext: &str) -> PathBuf {
    static N: AtomicU64 = AtomicU64::new(0);
    pasta.join(format!(".gravando-{}-{}.{ext}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)))
}

pub fn renomear(p: &Path, novo: &str) -> Result<PathBuf, String> {
    let novo = limpar_nome(novo)?;
    let pasta = p.parent().ok_or("O arquivo não está numa pasta.")?;
    let antigo = p.file_stem().unwrap_or_default().to_string_lossy();
    if novo == antigo {
        return Ok(p.to_path_buf());
    }
    // Trocar só maiúsculas e minúsculas não é conflito.
    if ocupado(pasta, &novo) && novo.to_lowercase() != antigo.to_lowercase() {
        return Err("Já existe uma gravação com esse nome.".into());
    }
    let alvo = pasta.join(match p.extension() {
        Some(e) => format!("{novo}.{}", e.to_string_lossy()),
        None => novo,
    });
    mover(p, &alvo).map_err(|e| format!("Não deu para renomear: {}.", erro_disco(&e)))?;
    Ok(alvo)
}

/// Copia para a pasta das gravações, depois de conferir que abre. O original não é tocado.
pub fn importar(p: &Path, pasta: &Path) -> Result<PathBuf, String> {
    if !e_som(p) {
        return Err("não é um arquivo de som que eu conheça".into());
    }
    let mut s = crate::fonte::abrir(p)?;
    let mut v = Vec::new();
    if !s.ler(&mut v) {
        return Err("o arquivo não tem som".into());
    }
    drop(s);
    crate::sistema::gravavel(pasta)?;
    let ext = p.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    let nome = limpar_nome(&p.file_stem().unwrap_or_default().to_string_lossy()).unwrap_or_else(|_| "Gravação importada".into());
    let tmp = temporario(pasta, &ext);
    let r = std::fs::copy(p, &tmp).map_err(|e| erro_disco(&e)).and_then(|_| mover_para_livre(&tmp, pasta, &nome, &ext));
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r
}

// ---------------------------------------------------------------- marcas

#[derive(Clone, Serialize, Deserialize, Default, Debug)]
#[serde(default)]
struct Ficha {
    tam: u64,
    marcas: Vec<f64>,
}

/// Marcas de cada gravação. O arquivo de som não é mexido; elas ficam nos dados do app.
#[derive(Default)]
pub struct Catalogo {
    arquivo: PathBuf,
    m: BTreeMap<String, Ficha>,
}

fn chave(p: &Path) -> String {
    p.to_string_lossy().to_lowercase()
}

impl Catalogo {
    pub fn ler(arquivo: PathBuf) -> Catalogo {
        let m = match std::fs::read(&arquivo) {
            Ok(b) => serde_json::from_slice(&b).unwrap_or_else(|_| {
                // Estragado: guarda uma cópia em vez de gravar por cima.
                let _ = std::fs::rename(&arquivo, arquivo.with_extension("estragado"));
                BTreeMap::new()
            }),
            Err(_) => BTreeMap::new(),
        };
        Catalogo { arquivo, m }
    }

    pub fn marcas(&mut self, p: &Path, tam: u64) -> Vec<f64> {
        if let Some(f) = self.m.get(&chave(p)) {
            return if f.tam == tam { f.marcas.clone() } else { Vec::new() };
        }
        // Renomeado pelo Explorador: mesmo tamanho, e o arquivo antigo não existe mais.
        let velha = self.m.iter().find(|(k, f)| f.tam == tam && !Path::new(k).exists()).map(|(k, _)| k.clone());
        let Some(f) = velha.and_then(|k| self.m.remove(&k)) else { return Vec::new() };
        let m = f.marcas.clone();
        self.m.insert(chave(p), f);
        self.gravar();
        m
    }

    pub fn definir(&mut self, p: &Path, tam: u64, marcas: &[f64]) {
        if marcas.is_empty() {
            self.m.remove(&chave(p));
        } else {
            self.m.insert(chave(p), Ficha { tam, marcas: marcas.to_vec() });
        }
        self.gravar();
    }

    pub fn mudou_nome(&mut self, de: &Path, para: &Path) {
        if let Some(f) = self.m.remove(&chave(de)) {
            self.m.insert(chave(para), f);
            self.gravar();
        }
    }

    fn gravar(&self) {
        if let Ok(b) = serde_json::to_vec(&self.m) {
            let _ = crate::sistema::gravar_inteiro(&self.arquivo, &b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nomes() {
        assert_eq!(limpar_nome("  Reunião 3. ").unwrap(), "Reunião 3");
        for r in ["", "  ", "a/b", "a:b", "NUL", "com1.x", "...", "a\nb"] {
            assert!(limpar_nome(r).is_err(), "{r:?}");
        }
        assert!(limpar_nome(&"x".repeat(200)).is_err());
        assert!(limpar_nome("contrato").is_ok());
        assert!(simples("Gravação ÉPICA").contains("gravacao epica"));
    }

    #[test]
    fn renomeia_com_conflito() {
        let d = crate::pasta_teste("nomes");
        std::fs::write(d.join("a.wav"), b"a").unwrap();
        std::fs::write(d.join("b.mp3"), b"b").unwrap();
        let a = d.join("a.wav");
        assert!(renomear(&a, "b").unwrap_err().contains("Já existe"));
        assert!(renomear(&a, "B").is_err());
        assert!(renomear(&a, "x|y").is_err());
        assert_eq!(std::fs::read(&a).unwrap(), b"a");
        assert_eq!(std::fs::read(d.join("b.mp3")).unwrap(), b"b");
        let n = renomear(&a, "A").unwrap();
        assert_eq!(listar(&d).iter().filter(|i| i.nome == "A").count(), 1);
        let n = renomear(&n, "Nova v1.2").unwrap();
        assert_eq!(n.file_name().unwrap(), "Nova v1.2.wav");
        assert!(renomear(&d.join("sumiu.wav"), "q").is_err());
    }

    #[test]
    fn nome_livre_nao_substitui() {
        let d = crate::pasta_teste("livre");
        for i in 0..3 {
            let t = temporario(&d, "wav");
            std::fs::write(&t, [i]).unwrap();
            mover_para_livre(&t, &d, "Gravação", "wav").unwrap();
        }
        for (n, i) in [("Gravação.wav", 0), ("Gravação (2).wav", 1), ("Gravação (3).wav", 2)] {
            assert_eq!(std::fs::read(d.join(n)).unwrap(), [i]);
        }
        std::fs::write(d.join(".gravando-1.wav"), b"").unwrap();
        std::fs::write(d.join("nota.txt"), b"").unwrap();
        assert_eq!(listar(&d).len(), 3);
        assert!(listar(&d.join("nao-existe")).is_empty());
    }

    #[test]
    fn importa_so_o_que_e_som() {
        let d = crate::pasta_teste("importa");
        let p = d.join("fora.wav");
        let mut w = crate::wav::EscritorWav::criar(&p, 48000, 1).unwrap();
        w.escrever(&[100; 4800]).unwrap();
        w.finalizar().unwrap();
        let dest = d.join("dentro");
        assert_eq!(importar(&p, &dest).unwrap().file_name().unwrap(), "fora.wav");
        assert_eq!(importar(&p, &dest).unwrap().file_name().unwrap(), "fora (2).wav");
        assert!(p.exists());
        std::fs::write(d.join("falso.mp3"), b"nao sou musica").unwrap();
        std::fs::write(d.join("a.exe"), b"MZ").unwrap();
        assert!(importar(&d.join("falso.mp3"), &dest).is_err());
        assert!(importar(&d.join("a.exe"), &dest).is_err());
        assert_eq!(std::fs::read_dir(&dest).unwrap().count(), 2);
    }

    #[test]
    fn marcas_seguem_o_arquivo() {
        let d = crate::pasta_teste("marcas");
        let (a, b, c) = (d.join("a.wav"), d.join("b.wav"), d.join("c.wav"));
        std::fs::write(&a, b"12345").unwrap();
        let j = d.join("marcas.json");
        let mut k = Catalogo::ler(j.clone());
        k.definir(&a, 5, &[1.0, 2.0]);
        std::fs::rename(&a, &b).unwrap();
        k.mudou_nome(&a, &b);
        let mut k = Catalogo::ler(j.clone());
        assert_eq!(k.marcas(&b, 5), [1.0, 2.0]);
        assert!(k.marcas(&b, 6).is_empty(), "outro arquivo com o mesmo nome");
        std::fs::rename(&b, &c).unwrap(); // pelo Explorador
        assert_eq!(k.marcas(&c, 5), [1.0, 2.0]);
        std::fs::write(&j, b"{{{").unwrap();
        assert!(Catalogo::ler(j.clone()).marcas(&c, 5).is_empty());
        assert!(j.with_extension("estragado").exists());
    }
}
