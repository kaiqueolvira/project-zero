//! Ortografia pelo verificador que já vem no Windows (`ISpellChecker`): tudo local, nesta máquina.
//! O COM vive numa thread própria; a interface só consulta o que já foi verificado. Palavra só é
//! marcada quando está errada em todos os idiomas ligados (pt-BR e en-US).

use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::mpsc::{Receiver, Sender, channel};
use unicode_segmentation::UnicodeSegmentation;
use windows::Win32::Globalization::*;
use windows::Win32::System::Com::*;
use windows::core::{HSTRING, PWSTR};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Ajustes {
    pub liga: bool,
    pub auto: bool,
    pub pt: bool,
    pub en: bool,
    /// Extensões em que a ortografia fica desligada.
    pub fora: Vec<String>,
}

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes { liga: true, auto: false, pt: true, en: true, fora: vec![] }
    }
}

/// Tipos de arquivo com ortografia, como no original. "" = documento ainda sem nome.
pub const TIPOS: [(&str, &str); 7] = [
    ("txt", "Texto (.txt) e documentos novos"),
    ("md", "Markdown (.md)"),
    ("srt", "Legendas (.srt)"),
    ("ass", "Legendas (.ass)"),
    ("lrc", "Letras de música (.lrc)"),
    ("lic", "Licenças (.lic)"),
    ("log", "Registros (.log)"),
];

impl Ajustes {
    /// Verifica este tipo de arquivo? Código e configuração ficam de fora, como no original.
    pub fn vale(&self, ext: &str) -> bool {
        let e = match ext {
            "" => "txt",
            "markdown" => "md",
            e => e,
        };
        self.liga && (self.pt || self.en) && TIPOS.iter().any(|t| t.0 == e) && !self.fora.iter().any(|f| f == e)
    }
}

pub enum Pedido {
    Idiomas { pt: bool, en: bool },
    Linhas(u32, Vec<(u64, String)>),
    Sugere(u64, String),
    /// (número do pedido, palavra)
    Corrige(u64, String),
    /// Só por ação da pessoa.
    Adiciona(String),
    Ignora(String),
}

pub enum Resposta {
    Linhas(u32, Vec<(u64, Vec<(usize, usize)>)>),
    Sugestoes(u64, Vec<String>),
    Correcao(u64, String, Option<String>),
    /// Idiomas que o Windows tem para verificar (pt-BR, en-US).
    Tem(bool, bool),
}

/// Palavras de um texto que faz sentido verificar: nada de endereço, código ou número.
pub fn palavras(t: &str) -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    for (ini, pedaco) in t.split_word_bound_indices().filter(|p| p.1.chars().any(char::is_alphabetic)) {
        if pedaco.chars().any(|c| c.is_numeric() || c == '_') || pedaco.contains('.') || pedaco.graphemes(true).count() < 2 {
            continue;
        }
        // O "bloco" sem espaços em volta decide se é endereço, caminho ou e-mail.
        let a = t[..ini].rfind(char::is_whitespace).map_or(0, |i| i + t[i..].chars().next().map_or(1, char::len_utf8));
        let z = t[ini..].find(char::is_whitespace).map_or(t.len(), |i| ini + i);
        let b = &t[a..z];
        if b.contains("://") || b.contains('@') || b.contains('\\') || b.starts_with("www.") || b.contains("](") {
            continue;
        }
        v.push((ini, ini + pedaco.len()));
    }
    v
}

fn sem_acento(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'ê' | 'è' | 'ë' => 'e',
            'í' | 'î' | 'ì' | 'ï' => 'i',
            'ó' | 'ô' | 'õ' | 'ò' | 'ö' => 'o',
            'ú' | 'û' | 'ù' | 'ü' => 'u',
            'ç' => 'c',
            'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'A',
            'É' | 'Ê' | 'È' | 'Ë' => 'E',
            'Í' | 'Î' | 'Ì' | 'Ï' => 'I',
            'Ó' | 'Ô' | 'Õ' | 'Ò' | 'Ö' => 'O',
            'Ú' | 'Û' | 'Ù' | 'Ü' => 'U',
            'Ç' => 'C',
            c => c,
        })
        .collect()
}

/// Correção automática cautelosa: só acento que faltou ou duas letras vizinhas trocadas.
pub fn escolhe(p: &str, sugestoes: &[String]) -> Option<String> {
    let a: Vec<char> = p.chars().collect();
    if a.len() < 2 || a.iter().skip(1).any(|c| c.is_uppercase()) {
        return None;
    }
    let chave = sem_acento(p);
    let mut so_acento = sugestoes.iter().filter(|s| s.as_str() != p && sem_acento(s) == chave);
    match (so_acento.next(), so_acento.next()) {
        (Some(s), None) => return Some(s.clone()),
        (Some(_), Some(_)) => return None,
        _ => {}
    }
    let b: Vec<char> = sugestoes.first()?.chars().collect();
    if a.len() < 4 || a.len() != b.len() {
        return None;
    }
    let d: Vec<usize> = (0..a.len()).filter(|i| a[*i] != b[*i]).collect();
    (d.len() == 2 && d[1] == d[0] + 1 && a[d[0]] == b[d[1]] && a[d[1]] == b[d[0]]).then(|| b.iter().collect())
}

/// Distância de edição, em meios pontos: trocar só o acento custa metade.
fn distancia(a: &str, b: &str) -> usize {
    let l = |s: &str| (s.to_lowercase().chars().collect::<Vec<_>>(), sem_acento(&s.to_lowercase()).chars().collect::<Vec<_>>());
    let ((a, ax), (b, bx)) = (l(a), l(b));
    let mut v: Vec<usize> = (0..=b.len()).map(|i| i * 2).collect();
    for i in 0..a.len() {
        let mut canto = v[0];
        v[0] += 2;
        for j in 0..b.len() {
            let troca = canto + if a[i] == b[j] { 0 } else if ax[i] == bx[j] { 1 } else { 2 };
            canto = v[j + 1];
            v[j + 1] = troca.min(v[j] + 2).min(v[j + 1] + 2);
        }
    }
    v[b.len()]
}

struct Oficina {
    fabrica: Option<ISpellCheckerFactory>,
    ligados: Vec<ISpellChecker>,
    sabe: HashMap<String, bool>,
    ignora: HashSet<String>,
}

fn texto(p: PWSTR) -> Option<String> {
    if p.is_null() {
        return None;
    }
    unsafe {
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s
    }
}

impl Oficina {
    fn nova() -> Self {
        let fabrica = unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER).ok()
        };
        Oficina { fabrica, ligados: vec![], sabe: HashMap::new(), ignora: HashSet::new() }
    }

    fn tem(&self, l: &str) -> bool {
        self.fabrica.as_ref().is_some_and(|f| unsafe { f.IsSupported(&HSTRING::from(l)) }.is_ok_and(|b| b.as_bool()))
    }

    fn idiomas(&mut self, pt: bool, en: bool) {
        self.sabe.clear();
        self.ligados.clear();
        for l in [(pt, "pt-BR"), (en, "en-US")].iter().filter(|l| l.0).map(|l| l.1) {
            if self.tem(l) {
                if let Some(c) = self.fabrica.as_ref().and_then(|f| unsafe { f.CreateSpellChecker(&HSTRING::from(l)) }.ok()) {
                    self.ligados.push(c);
                }
            }
        }
    }

    fn errada(&mut self, p: &str) -> bool {
        if self.ligados.is_empty() || self.ignora.contains(&p.to_lowercase()) {
            return false;
        }
        if let Some(e) = self.sabe.get(p) {
            return *e;
        }
        let h = HSTRING::from(p.replace('’', "'"));
        let e = self.ligados.iter().all(|c| unsafe {
            let mut e = None;
            c.Check(&h).is_ok_and(|en| en.Next(&mut e).is_ok() && e.is_some())
        });
        if self.sabe.len() > 50_000 {
            self.sabe.clear();
        }
        self.sabe.insert(p.to_string(), e);
        e
    }

    fn sugere(&self, p: &str) -> Vec<String> {
        let h = HSTRING::from(p);
        let listas: Vec<Vec<String>> = self
            .ligados
            .iter()
            .map(|c| unsafe {
                let mut v = Vec::new();
                if let Ok(en) = c.Suggest(&h) {
                    let mut s = [PWSTR::null()];
                    while v.len() < 6 && en.Next(&mut s, None).is_ok() {
                        match texto(s[0]) {
                            Some(t) => v.push(t),
                            None => break,
                        }
                        s = [PWSTR::null()];
                    }
                }
                v
            })
            .collect();
        // Junta os idiomas; as mais parecidas com o que foi digitado vêm primeiro.
        let mut out: Vec<String> = Vec::new();
        for k in 0..6 {
            for l in &listas {
                if let Some(s) = l.get(k).filter(|s| !out.contains(s) && s.as_str() != p) {
                    out.push(s.clone());
                }
            }
        }
        out.sort_by_key(|s| distancia(p, s));
        out.truncate(5);
        out
    }

    fn corrige(&mut self, p: &str) -> Option<String> {
        if !self.errada(p) {
            return None;
        }
        let h = HSTRING::from(p);
        for c in &self.ligados {
            unsafe {
                let mut e = None;
                if c.Check(&h).is_ok_and(|en| en.Next(&mut e).is_ok()) {
                    if let Some(e) = e.filter(|e| e.CorrectiveAction().is_ok_and(|a| a == CORRECTIVE_ACTION_REPLACE)) {
                        if let Some(t) = e.Replacement().ok().and_then(texto) {
                            return Some(t);
                        }
                    }
                }
            }
        }
        escolhe(p, &self.sugere(p))
    }

    fn atende(&mut self, p: Pedido) -> Option<Resposta> {
        match p {
            Pedido::Idiomas { pt, en } => {
                self.idiomas(pt, en);
                Some(Resposta::Tem(self.tem("pt-BR"), self.tem("en-US")))
            }
            Pedido::Linhas(g, ls) => Some(Resposta::Linhas(
                g,
                ls.into_iter()
                    .map(|(k, t)| {
                        let v = palavras(&t).into_iter().filter(|&(a, z)| self.errada(&t[a..z])).collect();
                        (k, v)
                    })
                    .collect(),
            )),
            Pedido::Sugere(n, p) => Some(Resposta::Sugestoes(n, self.sugere(&p))),
            Pedido::Corrige(n, p) => {
                let c = self.corrige(&p);
                Some(Resposta::Correcao(n, p, c))
            }
            Pedido::Adiciona(p) => {
                self.sabe.clear();
                self.ignora.insert(p.to_lowercase());
                // Em teste, o dicionário do dono não é tocado.
                if !fluent::em_teste() && !cfg!(test) {
                    if let Some(c) = self.ligados.first() {
                        let _ = unsafe { c.Add(&HSTRING::from(p)) };
                    }
                }
                None
            }
            Pedido::Ignora(p) => {
                self.ignora.insert(p.to_lowercase());
                None
            }
        }
    }
}

/// Abre a thread do verificador. `responde` é chamada nela.
fn liga(responde: impl Fn(Resposta) + Send + 'static) -> Sender<Pedido> {
    let (tx, rx): (_, Receiver<Pedido>) = channel();
    let _ = std::thread::Builder::new().name("ortografia".into()).spawn(move || {
        let mut o = Oficina::nova();
        while let Ok(p) = rx.recv() {
            if let Some(r) = o.atende(p) {
                responde(r);
            }
        }
    });
    tx
}

/// Lado da interface: guarda o que já foi verificado, por texto de linha.
pub struct Orto {
    tx: Sender<Pedido>,
    ger: u32,
    prontas: HashMap<u64, Vec<(usize, usize)>>,
    faltam: RefCell<HashMap<u64, String>>,
    pedidas: HashSet<u64>,
    pub tem: (bool, bool),
}

fn chave(t: &str) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

impl Orto {
    pub fn nova(a: &Ajustes, responde: impl Fn(Resposta) + Send + 'static) -> Self {
        let tx = liga(responde);
        let _ = tx.send(Pedido::Idiomas { pt: a.pt, en: a.en });
        Orto { tx, ger: 0, prontas: HashMap::new(), faltam: RefCell::default(), pedidas: HashSet::new(), tem: (true, true) }
    }

    /// Erros da linha, se já verificada; senão anota para o próximo `pede`.
    pub fn erros(&self, t: &str) -> Vec<(usize, usize)> {
        if t.trim().is_empty() {
            return vec![];
        }
        let k = chave(t);
        match self.prontas.get(&k) {
            Some(v) => v.clone(),
            None => {
                if !self.pedidas.contains(&k) {
                    self.faltam.borrow_mut().insert(k, t.to_string());
                }
                vec![]
            }
        }
    }

    /// Manda verificar o que apareceu na tela e ainda não foi visto.
    pub fn pede(&mut self) {
        let f: Vec<_> = self.faltam.borrow_mut().drain().collect();
        if !f.is_empty() {
            self.pedidas.extend(f.iter().map(|x| x.0));
            let _ = self.tx.send(Pedido::Linhas(self.ger, f));
        }
    }
    pub fn falta(&self) -> bool {
        !self.faltam.borrow().is_empty()
    }

    pub fn recebe(&mut self, g: u32, v: Vec<(u64, Vec<(usize, usize)>)>) -> bool {
        if g != self.ger {
            return false;
        }
        if self.prontas.len() > 20_000 {
            self.prontas.clear();
            self.pedidas.clear();
        }
        self.prontas.extend(v);
        true
    }

    fn zera(&mut self) {
        self.ger += 1;
        self.prontas.clear();
        self.pedidas.clear();
        self.faltam.borrow_mut().clear();
    }

    pub fn idiomas(&mut self, a: &Ajustes) {
        self.zera();
        let _ = self.tx.send(Pedido::Idiomas { pt: a.pt, en: a.en });
    }
    pub fn envia(&mut self, p: Pedido) {
        if matches!(p, Pedido::Adiciona(_) | Pedido::Ignora(_)) {
            self.zera();
        }
        let _ = self.tx.send(p);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn separa_palavras() {
        let t = "Olá, mundo-novo a www.site.com fulano@x.com C:\\pasta\\nome v2 guarda-chuva d'água https://a.b/c fim.";
        let v: Vec<&str> = palavras(t).iter().map(|&(a, z)| &t[a..z]).collect();
        assert_eq!(v, ["Olá", "mundo", "novo", "guarda", "chuva", "d'água", "fim"]);
    }

    #[test]
    fn correcao_so_quando_e_certa() {
        let s = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(escolhe("nao", &s(&["não", "nau"])), Some("não".into()));
        assert_eq!(escolhe("Voce", &s(&["Você"])), Some("Você".into()));
        assert_eq!(escolhe("bebe", &s(&["bebê", "bebé"])), None);
        assert_eq!(escolhe("csaa", &s(&["casa"])), Some("casa".into()));
        assert_eq!(escolhe("coza", &s(&["coisa"])), None);
        assert_eq!(escolhe("NASA", &s(&["Naša"])), None);
    }

    #[test]
    fn tipos() {
        let mut a = Ajustes::default();
        assert!(a.vale("") && a.vale("txt") && a.vale("markdown") && !a.vale("rs") && !a.vale("json"));
        a.fora.push("md".into());
        assert!(!a.vale("md"));
        assert_eq!((distancia("voce", "você"), distancia("coza", "coisa"), distancia("abc", "")), (1, 4, 6));
    }

    /// Usa o verificador do Windows com palavras inventadas (não lê nem grava o dicionário).
    #[test]
    fn verificador_do_windows() {
        let mut o = Oficina::nova();
        o.idiomas(true, true);
        println!("pt-BR: {}, en-US: {}", o.tem("pt-BR"), o.tem("en-US"));
        if !o.tem("pt-BR") {
            return;
        }
        assert!(o.errada("xqzwkj") && !o.errada("casa"));
        assert!(!o.sugere("caxorro").is_empty());
        println!("caxorro → {:?}; voce → {:?} {:?}; nao → {:?} {:?}", o.sugere("caxorro"), o.sugere("voce"), o.corrige("voce"), o.sugere("nao"), o.corrige("nao"));
        o.atende(Pedido::Ignora("xqzwkj".into()));
        assert!(!o.errada("xqzwkj"));
        if o.tem("en-US") {
            assert!(!o.errada("house"), "certa em inglês não é marcada");
            o.idiomas(true, false);
            assert!(o.errada("houses"));
        }
    }
}
