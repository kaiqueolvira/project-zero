//! O documento de uma guia, a sessão e as configurações gravadas em disco.

use crate::editor::Editor;
use crate::pagina::Pagina;
use crate::text::{self, LineEnding};
use crate::{md, orto};
use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::path::{Path, PathBuf};

/// Tamanho e data do arquivo no disco, para perceber mudança feita por outro programa.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Carimbo {
    pub tam: u64,
    pub quando: u64,
}

impl Carimbo {
    pub fn de(p: &Path) -> std::io::Result<Carimbo> {
        let m = std::fs::metadata(p)?;
        let q = m.modified()?.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
        Ok(Carimbo { tam: m.len(), quando: q })
    }
}

fn cem() -> i32 {
    100
}

/// Como a guia vai para `sessao.json`. Os primeiros campos são os de sempre: sessões antigas
/// continuam abrindo.
#[derive(Serialize, Deserialize, Clone)]
pub struct Salvo {
    pub path: Option<PathBuf>,
    pub text: String,
    pub saved: String,
    pub line_ending: LineEnding,
    pub encoding: String,
    #[serde(default)]
    pub untitled: u32,
    #[serde(default)]
    pub cursor: usize,
    #[serde(default = "cem")]
    pub zoom: i32,
    #[serde(default)]
    pub saved_encoding: Option<String>,
    #[serde(default)]
    pub saved_ending: Option<LineEnding>,
    #[serde(default)]
    pub disco: Option<Carimbo>,
    #[serde(default)]
    pub rtl: bool,
    #[serde(default)]
    pub visao: Visao,
}

/// O que mostrar: automático (formatado nos .md), sempre formatado ou sempre a sintaxe.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub enum Visao {
    #[default]
    Auto,
    Formatada,
    Sintaxe,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fora {
    Mudou(Carimbo),
    Sumiu,
}

pub struct Doc {
    pub id: u64,
    pub path: Option<PathBuf>,
    pub ed: Editor,
    pub saved: String,
    pub fim: LineEnding,
    pub enc: &'static str,
    pub saved_fim: LineEnding,
    pub saved_enc: &'static str,
    pub untitled: u32,
    pub zoom: i32,
    pub rtl: bool,
    pub visao: Visao,
    /// Ainda sendo lido do disco (numa thread).
    pub loading: bool,
    /// Tinha bytes que a codificação não entende.
    pub ruim: bool,
    pub disco: Option<Carimbo>,
    pub fora: Option<Fora>,
    /// Cursor a restaurar quando a leitura terminar.
    pub cursor: usize,
    mexido: Cell<(u64, bool)>,
    conta: Cell<(u64, usize)>,
}

/// Acima disto, a visão formatada fica desligada (ela relê o documento a cada tecla).
pub const MAX_FORMATADO: usize = 2 * 1024 * 1024;

pub fn extensao(p: Option<&Path>) -> String {
    p.and_then(|p| p.extension()).map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

fn novo_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(1);
    N.fetch_add(1, Ordering::Relaxed)
}

impl Doc {
    pub fn novo(untitled: u32) -> Self {
        Doc {
            id: novo_id(),
            path: None,
            ed: Editor::novo(String::new()),
            saved: String::new(),
            fim: LineEnding::Crlf,
            enc: text::UTF8,
            saved_fim: LineEnding::Crlf,
            saved_enc: text::UTF8,
            untitled,
            zoom: 100,
            rtl: false,
            visao: Visao::Auto,
            loading: false,
            ruim: false,
            disco: None,
            fora: None,
            cursor: 0,
            mexido: Cell::new((u64::MAX, false)),
            conta: Cell::new((u64::MAX, 0)),
        }
    }

    pub fn de_arquivo(p: PathBuf) -> Self {
        Doc { path: Some(p), loading: true, ..Doc::novo(0) }
    }

    pub fn de_salvo(s: Salvo) -> Self {
        let mut d = Doc::novo(s.untitled);
        let velho = s.saved_encoding.is_none();
        d.enc = text::codificacao(&s.encoding);
        d.fim = s.line_ending;
        d.saved_enc = if velho { d.enc } else { text::codificacao(s.saved_encoding.as_deref().unwrap_or("")) };
        d.saved_fim = s.saved_ending.unwrap_or(d.fim);
        d.path = s.path;
        d.saved = s.saved;
        d.zoom = s.zoom.clamp(10, 500);
        d.disco = s.disco;
        d.rtl = s.rtl;
        d.visao = s.visao;
        d.cursor = s.cursor;
        d.ed = Editor::novo(s.text);
        d.ed.marca(d.cursor, d.cursor);
        d
    }

    /// Guia de arquivo sem alterações vai sem o texto: é relida do disco.
    pub fn para_salvar(&self) -> Salvo {
        let sem = self.path.is_some() && (!self.modificado() || self.loading);
        Salvo {
            path: self.path.clone(),
            text: if sem { String::new() } else { self.ed.texto().to_string() },
            saved: if sem { String::new() } else { self.saved.clone() },
            line_ending: self.fim,
            encoding: self.enc.into(),
            untitled: self.untitled,
            cursor: if self.loading { self.cursor } else { self.ed.cur },
            zoom: self.zoom,
            saved_encoding: Some(self.saved_enc.into()),
            saved_ending: Some(self.saved_fim),
            disco: self.disco,
            rtl: self.rtl,
            visao: self.visao,
        }
    }

    /// Resumo do que iria para a sessão: só regrava quando muda.
    pub fn resumo(&self) -> (u64, u64, usize, i32, &'static str, u8, bool, bool, u8) {
        (self.id, self.ed.rev, self.ed.cur, self.zoom, self.enc, self.fim as u8, self.modificado(), self.rtl, self.visao as u8)
    }

    pub fn modificado(&self) -> bool {
        if self.loading {
            return false;
        }
        if self.path.is_none() {
            return !self.ed.texto().is_empty();
        }
        if self.enc != self.saved_enc || self.fim != self.saved_fim {
            return true;
        }
        if self.mexido.get().0 != self.ed.rev {
            self.mexido.set((self.ed.rev, self.ed.texto() != self.saved));
        }
        self.mexido.get().1
    }

    pub fn gravado(&mut self, texto: String) {
        self.saved = texto;
        self.saved_enc = self.enc;
        self.saved_fim = self.fim;
        self.mexido.set((u64::MAX, false));
        self.ruim = false;
        self.fora = None;
    }

    /// Quantos caracteres há no texto.
    pub fn letras(&self) -> usize {
        if self.conta.get().0 != self.ed.rev {
            self.conta.set((self.ed.rev, self.ed.texto().chars().count()));
        }
        self.conta.get().1
    }

    pub fn ext(&self) -> String {
        extensao(self.path.as_deref())
    }
    pub fn md(&self) -> bool {
        matches!(self.ext().as_str(), "md" | "markdown")
    }

    /// Liga ou desliga a visão formatada conforme o tipo, a escolha e as configurações.
    pub fn acerta_visao(&mut self, ligada: bool) {
        let quer = match self.visao {
            Visao::Auto => self.md(),
            Visao::Formatada => true,
            Visao::Sintaxe => false,
        };
        self.ed.formata_visao(ligada && quer && self.ed.texto().len() <= MAX_FORMATADO);
    }

    pub fn titulo(&self) -> String {
        match &self.path {
            Some(p) => p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            None if self.untitled <= 1 => "Sem título".into(),
            None => format!("Sem título {}", self.untitled),
        }
    }

    /// Nome sugerido ao salvar: a primeira linha, como o Windows faz.
    pub fn sugestao(&self) -> String {
        if let Some(n) = self.path.as_ref().and_then(|p| p.file_name()) {
            return n.to_string_lossy().into_owned();
        }
        let l = self.ed.texto().lines().map(|l| md::le(l, md::Ctx::Normal).texto()).find(|l| !l.trim().is_empty()).unwrap_or_default();
        let l: String = l.chars().filter(|c| !"\\/:*?\"<>|".contains(*c) && !c.is_control()).take(40).collect();
        let l = l.trim().trim_end_matches('.');
        let e = if self.ed.formatado { "md" } else { "txt" };
        if l.is_empty() { format!("*.{e}") } else { format!("{l}.{e}") }
    }
}

fn zero() -> u32 {
    0
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Ajustes {
    pub word_wrap: bool,
    pub status_bar: bool,
    pub font_family: String,
    pub font_size: f32,
    /// 0 regular, 1 itálico, 2 negrito, 3 negrito e itálico.
    pub estilo: u8,
    /// Visão formatada de Markdown e a barra de formatação.
    pub formatacao: bool,
    pub orto: orto::Ajustes,
    pub pagina: Pagina,
    /// Abrir arquivos em outra janela, em vez de numa guia.
    pub em_janela: bool,
    /// Ao iniciar, continuar de onde parou.
    pub continua: bool,
    pub recentes: bool,
    pub busca_volta: bool,
    pub busca_caixa: bool,
    pub busca_inteira: bool,
    #[serde(default = "zero")]
    pub versao: u32,
}

pub const MONO: &str = "Ubuntu Sans Mono";
pub const SANS: &str = "Ubuntu Sans";

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes {
            word_wrap: true,
            status_bar: true,
            font_family: MONO.into(),
            font_size: 11.0,
            estilo: 0,
            formatacao: true,
            orto: Default::default(),
            pagina: Default::default(),
            em_janela: false,
            continua: true,
            recentes: true,
            busca_volta: true,
            busca_caixa: false,
            busca_inteira: false,
            versao: 2,
        }
    }
}

impl Ajustes {
    /// A versão antiga guardava o nome da fonte do Windows mas mostrava sempre a Ubuntu Sans ou a
    /// Mono: mantém o que a pessoa via.
    pub fn acerta(mut self) -> Self {
        if self.versao < 2 {
            self.font_family = if self.font_family.starts_with("Segoe UI") { SANS } else { MONO }.into();
            self.versao = 2;
        }
        self.font_size = if self.font_size.is_finite() { self.font_size.clamp(4.0, 200.0) } else { 11.0 };
        if self.pagina.valida().is_err() {
            self.pagina = Pagina::default();
        }
        self
    }
}

#[derive(Serialize, Deserialize, Default)]
pub struct Sessao {
    pub docs: Vec<Salvo>,
    pub current: usize,
}

pub fn arquivo(nome: &str) -> PathBuf {
    fluent::data_dir("bloco-de-notas").join(nome)
}

/// Arquivos do app que existem e não puderam ser lidos: gravar por cima apagaria o que há neles.
static PRESOS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

pub fn preso(nome: &str) -> bool {
    PRESOS.lock().is_ok_and(|v| v.iter().any(|n| n == nome))
}

fn prende(nome: &str) {
    if let Ok(mut v) = PRESOS.lock() {
        v.push(nome.into());
    }
}

/// Lê um JSON do app. Arquivo estragado não é jogado fora: fica guardado ao lado.
pub fn le_json<T: for<'a> Deserialize<'a> + Default>(nome: &str) -> T {
    let p = arquivo(nome);
    // Antivírus e cópias de segurança prendem o arquivo por um instante: tenta algumas vezes.
    let mut r = std::fs::read(&p);
    for _ in 0..5 {
        if r.is_ok() || r.as_ref().is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
        r = std::fs::read(&p);
    }
    let b = match r {
        Ok(b) => b,
        Err(e) => {
            if e.kind() != std::io::ErrorKind::NotFound {
                prende(nome);
            }
            return T::default();
        }
    };
    serde_json::from_slice(&b).unwrap_or_else(|_| {
        // Cada arquivo estragado ganha um nome próprio: um não apaga o outro.
        let q = chrono::Local::now().format("%Y%m%d-%H%M%S");
        if std::fs::rename(&p, arquivo(&format!("{nome}.estragado-{q}"))).is_err() {
            prende(nome);
        }
        T::default()
    })
}

pub fn grava_json<T: Serialize>(nome: &str, v: &T) -> bool {
    if preso(nome) {
        return false;
    }
    let Ok(b) = serde_json::to_vec(v) else { return false };
    let tmp = arquivo(&format!("{nome}.tmp"));
    std::fs::write(&tmp, b).and_then(|_| std::fs::rename(&tmp, arquivo(nome))).is_ok()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn arquivos_antigos_abrem() {
        let s: Sessao = serde_json::from_str(
            r#"{"docs":[{"path":null,"text":"oi\nlá","saved":"","line_ending":"Lf","encoding":"UTF-8","untitled":2,"cursor":3,"zoom":120},
                {"path":"C:\\x\\a.txt","text":"b","saved":"a","line_ending":"Crlf","encoding":"ANSI"}],"current":1}"#,
        )
        .unwrap();
        let d: Vec<Doc> = s.docs.into_iter().map(Doc::de_salvo).collect();
        assert_eq!((d[0].ed.texto(), d[0].ed.cur, d[0].zoom, d[0].titulo().as_str()), ("oi\nlá", 3, 120, "Sem título 2"));
        assert!(d[0].modificado() && d[1].modificado());
        assert_eq!((d[1].enc, d[1].saved_enc, d[1].zoom), ("ANSI", "ANSI", 100));
        let a: Ajustes = serde_json::from_str(r#"{"word_wrap":false,"status_bar":true,"font_family":"Segoe UI Variable Text","font_size":14.0}"#).unwrap();
        let a = a.acerta();
        assert_eq!((a.word_wrap, a.font_family.as_str(), a.font_size, a.formatacao), (false, SANS, 14.0, true));
        let a: Ajustes = serde_json::from_str(r#"{"font_family":"Consolas"}"#).unwrap();
        assert_eq!(a.acerta().font_family, MONO);
        let mut a = Ajustes { font_family: "Consolas".into(), ..Default::default() };
        a = serde_json::from_str::<Ajustes>(&serde_json::to_string(&a).unwrap()).unwrap().acerta();
        assert_eq!(a.font_family, "Consolas");
    }

    #[test]
    fn modificado_por_texto_codificacao_ou_fim() {
        let mut d = Doc::novo(0);
        d.path = Some("a.txt".into());
        d.ed.digita("x");
        assert!(d.modificado());
        d.ed.desfaz();
        assert!(!d.modificado());
        d.enc = text::ANSI;
        assert!(d.modificado());
        d.gravado(String::new());
        assert!(!d.modificado());
        d.fim = LineEnding::Lf;
        assert!(d.modificado());
    }

    #[test]
    fn nome_sugerido() {
        let mut d = Doc::novo(1);
        assert_eq!(d.sugestao(), "*.txt");
        d.ed.digita("\n# Lista: de/compras");
        assert_eq!(d.sugestao(), "Lista decompras.txt");
    }
}
