//! A galeria sem a tela: achar os arquivos das pastas escolhidas, agrupar, ordenar, buscar,
//! selecionar e calcular onde cada miniatura fica.

use crate::arq::{self, natural};
use crate::exif;
use chrono::{DateTime, Datelike, Local, NaiveDateTime};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Mais do que isso numa lista só não ajuda ninguém e pesa.
pub const MAX_ITENS: usize = 200_000;

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub caminho: Arc<Path>,
    pub tamanho: u64,
    /// Segundos desde 1970, para conferir se o arquivo mudou.
    pub mudou: i64,
    pub criado: i64,
    /// Data em que a foto foi tirada; sem EXIF, a do arquivo.
    pub data: NaiveDateTime,
    pub tem_exif: bool,
    /// Largura ÷ altura, quando já se sabe.
    pub proporcao: f32,
    pub video: bool,
    /// Só o nome está no computador (OneDrive): ler baixaria o arquivo, então não leio.
    pub na_nuvem: bool,
}

fn segundos(t: std::io::Result<std::time::SystemTime>) -> i64 {
    t.ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64)
}
fn local(s: i64) -> NaiveDateTime {
    DateTime::from_timestamp(s, 0).unwrap_or_default().with_timezone(&Local).naive_local()
}

impl Item {
    pub fn de(p: &Path) -> Option<Item> {
        let m = std::fs::metadata(p).ok()?;
        Item::com(p.to_path_buf(), &m)
    }
    fn com(p: PathBuf, m: &std::fs::Metadata) -> Option<Item> {
        use std::os::windows::fs::MetadataExt;
        if !m.is_file() || !arq::aceita(&p) {
            return None;
        }
        // OFFLINE, RECALL_ON_OPEN e RECALL_ON_DATA_ACCESS
        let na_nuvem = m.file_attributes() & (0x1000 | 0x4_0000 | 0x40_0000) != 0;
        let mudou = segundos(m.modified());
        Some(Item { video: arq::e_video(&p), caminho: p.into(), tamanho: m.len(), mudou, criado: segundos(m.created()), data: local(mudou), tem_exif: false, proporcao: 0., na_nuvem })
    }
    pub fn nome(&self) -> String {
        arq::nome(&self.caminho)
    }
}

/// Fotos e vídeos das pastas (com as de dentro). Atalhos e pastas-espelho não são seguidos, para
/// não sair do que a pessoa escolheu. `segue` devolve `false` para parar no meio.
pub fn varre(pastas: &[PathBuf], sub: bool, mut segue: impl FnMut(usize) -> bool) -> Vec<Item> {
    let mut v: Vec<Item> = vec![];
    let mut vistos: HashSet<Arc<Path>> = HashSet::new();
    for p in pastas {
        let w = walkdir::WalkDir::new(p).follow_links(false).max_depth(if sub { 32 } else { 1 });
        let oculto = |e: &walkdir::DirEntry| {
            use std::os::windows::fs::MetadataExt;
            e.depth() > 0 && e.metadata().is_ok_and(|m| m.file_attributes() & 0x6 != 0)
        };
        for e in w.into_iter().filter_entry(|e| !oculto(e)).flatten() {
            if !arq::aceita(e.path()) {
                continue;
            }
            let Some(i) = e.metadata().ok().and_then(|m| Item::com(e.path().to_path_buf(), &m)) else { continue };
            // Uma pasta dentro da outra não repete as fotos.
            if vistos.insert(i.caminho.clone()) {
                v.push(i);
            }
            if v.len() >= MAX_ITENS || (v.len() % 256 == 0 && !segue(v.len())) {
                return v;
            }
        }
    }
    v
}

// ------------------------------------------------------------ índice (datas e proporções já lidas)

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Lido {
    pub mudou: i64,
    pub tamanho: u64,
    /// Data EXIF como segundos do relógio da câmera (sem fuso).
    #[serde(default)]
    pub data: Option<i64>,
    #[serde(default)]
    pub proporcao: f32,
}

/// Guardado em disco: na segunda abertura nada precisa ser relido.
#[derive(Default, Serialize, Deserialize)]
pub struct Indice(HashMap<PathBuf, Lido>);

impl Indice {
    pub fn le(p: &Path) -> Indice {
        std::fs::read(p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
    pub fn grava(&self, p: &Path) {
        if let Ok(b) = serde_json::to_vec(self) {
            let _ = arq::grava(p, &b, arq::Modo::Troca);
        }
    }
    /// Completa o item com o que já se sabe; `false` se o arquivo ainda precisa ser lido.
    pub fn completa(&self, i: &mut Item) -> bool {
        match self.0.get(&*i.caminho) {
            Some(l) if l.mudou == i.mudou && l.tamanho == i.tamanho => {
                aplica(i, l);
                true
            }
            _ => i.video || i.na_nuvem,
        }
    }
    pub fn poe(&mut self, i: &Item, l: Lido) {
        self.0.insert(i.caminho.to_path_buf(), l);
    }
    /// Esquece o que saiu das pastas.
    pub fn enxuga(&mut self, itens: &[Item]) {
        let v: HashSet<&Path> = itens.iter().map(|i| &*i.caminho).collect();
        self.0.retain(|p, _| v.contains(p.as_path()));
    }
}

pub fn aplica(i: &mut Item, l: &Lido) {
    if let Some(d) = l.data.and_then(|s| DateTime::from_timestamp(s, 0)).map(|d| d.naive_utc()) {
        (i.data, i.tem_exif) = (d, true);
    }
    i.proporcao = l.proporcao;
}

pub fn le_dados(i: &Item) -> Lido {
    let c = exif::cabecalho(&i.caminho);
    let proporcao = c.tamanho.filter(|t| t.0 > 0 && t.1 > 0).map_or(0., |(w, h)| w as f32 / h as f32);
    Lido { mudou: i.mudou, tamanho: i.tamanho, data: c.exif.and_then(|e| e.data).map(|d| d.and_utc().timestamp()), proporcao }
}

// ------------------------------------------------------------ vista: filtro, ordem e grupos

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Ordem {
    #[default]
    Tirada,
    Criada,
    Modificada,
    Nome,
    Tamanho,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Grupo {
    #[default]
    Mes,
    Pasta,
    Nenhum,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Tipo {
    #[default]
    Tudo,
    Fotos,
    Videos,
}

#[derive(Clone, Debug, Default)]
pub struct Vista {
    pub ordem: Ordem,
    /// Do menor para o maior (o padrão é o mais novo primeiro).
    pub crescente: bool,
    pub grupo: Grupo,
    pub tipo: Tipo,
    pub busca: String,
    pub pasta: Option<PathBuf>,
    pub favoritos: bool,
}

/// Sem acento e em minúsculas, para a busca achar "férias" com "ferias".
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

pub struct Secao {
    pub titulo: String,
    pub itens: Vec<u32>,
}

const MESES: [&str; 12] = ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];

pub fn mes(d: NaiveDateTime) -> String {
    format!("{} de {}", MESES[d.month0() as usize % 12], d.year())
}

fn data_de(i: &Item, o: Ordem) -> NaiveDateTime {
    match o {
        Ordem::Criada => local(i.criado),
        Ordem::Modificada => local(i.mudou),
        _ => i.data,
    }
}

/// Aplica filtro, ordem e grupos. Devolve índices de `itens`.
pub fn organiza(itens: &[Item], v: &Vista, favoritos: &HashSet<PathBuf>) -> Vec<Secao> {
    let termos: Vec<String> = simples(&v.busca).split_whitespace().map(String::from).collect();
    let mut idx: Vec<u32> = (0..itens.len() as u32)
        .filter(|k| {
            let i = &itens[*k as usize];
            (v.tipo == Tipo::Tudo || i.video == (v.tipo == Tipo::Videos))
                && (!v.favoritos || favoritos.contains(&*i.caminho))
                && v.pasta.as_ref().is_none_or(|p| i.caminho.starts_with(p))
                && (termos.is_empty() || {
                    let n = simples(&i.nome());
                    termos.iter().all(|t| n.contains(t))
                })
        })
        .collect();
    let i = |k: &u32| &itens[*k as usize];
    let desempate = |a: &u32, b: &u32| natural(&i(a).nome(), &i(b).nome()).then_with(|| i(a).caminho.cmp(&i(b).caminho));
    idx.sort_by(|a, b| {
        let o = match v.ordem {
            Ordem::Nome => natural(&i(a).nome(), &i(b).nome()),
            Ordem::Tamanho => i(a).tamanho.cmp(&i(b).tamanho),
            o => data_de(i(a), o).cmp(&data_de(i(b), o)),
        };
        (if v.crescente { o } else { o.reverse() }).then_with(|| desempate(a, b))
    });
    let por_data = matches!(v.ordem, Ordem::Tirada | Ordem::Criada | Ordem::Modificada);
    match v.grupo {
        Grupo::Pasta => {
            let mut m: HashMap<&Path, Vec<u32>> = HashMap::new();
            for k in idx {
                m.entry(i(&k).caminho.parent().unwrap_or(Path::new(""))).or_default().push(k);
            }
            let mut s: Vec<_> = m.into_iter().collect();
            s.sort_by(|a, b| natural(&a.0.to_string_lossy(), &b.0.to_string_lossy()));
            s.into_iter().map(|(p, itens)| Secao { titulo: p.display().to_string(), itens }).collect()
        }
        // Agrupar por mês só faz sentido quando a ordem é por data.
        Grupo::Mes if por_data => {
            let mut s: Vec<Secao> = vec![];
            for k in idx {
                let t = mes(data_de(i(&k), v.ordem));
                match s.last_mut() {
                    Some(u) if u.titulo == t => u.itens.push(k),
                    _ => s.push(Secao { titulo: t, itens: vec![k] }),
                }
            }
            s
        }
        _ if idx.is_empty() => vec![],
        _ => vec![Secao { titulo: String::new(), itens: idx }],
    }
}

// ------------------------------------------------------------ leiaute por linhas

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Celula {
    pub item: u32,
    pub x: f32,
    pub w: f32,
}
pub enum Conteudo {
    Titulo { texto: String, itens: std::ops::Range<u32> },
    Fotos(Vec<Celula>),
}
pub struct Linha {
    pub y: f32,
    pub h: f32,
    pub c: Conteudo,
}

pub struct Leiaute {
    pub linhas: Vec<Linha>,
    pub altura: f32,
    /// Índices de `itens` na ordem em que aparecem.
    pub ordem: Vec<u32>,
}

pub const VAO: f32 = 6.;
pub const TITULO: f32 = 44.;

/// `rio`: linhas cheias que respeitam a proporção de cada foto; sem ele, quadrados.
pub fn distribui(secoes: &[Secao], itens: &[Item], largura: f32, lado: f32, rio: bool) -> Leiaute {
    let largura = largura.max(80.);
    let lado = lado.clamp(40., largura);
    let (mut linhas, mut ordem, mut y) = (vec![], vec![], 0f32);
    for s in secoes {
        let ini = ordem.len() as u32;
        ordem.extend(&s.itens);
        if !s.titulo.is_empty() {
            linhas.push(Linha { y, h: TITULO, c: Conteudo::Titulo { texto: s.titulo.clone(), itens: ini..ordem.len() as u32 } });
            y += TITULO;
        }
        if !rio {
            let n = (((largura + VAO) / (lado + VAO)).floor() as usize).max(1);
            let w = (largura - VAO * (n - 1) as f32) / n as f32;
            for c in s.itens.chunks(n) {
                let v = c.iter().enumerate().map(|(k, i)| Celula { item: *i, x: k as f32 * (w + VAO), w }).collect();
                linhas.push(Linha { y, h: w, c: Conteudo::Fotos(v) });
                y += w + VAO;
            }
            continue;
        }
        let prop = |i: u32| {
            let p = itens.get(i as usize).map_or(0., |i| i.proporcao);
            if p.is_finite() && p > 0. { p.clamp(0.5, 2.6) } else if itens.get(i as usize).is_some_and(|i| i.video) { 1.6 } else { 1.33 }
        };
        let mut linha: Vec<u32> = vec![];
        let mut soma = 0f32;
        let mut fecha = |linha: &mut Vec<u32>, soma: &mut f32, cheia: bool| {
            if linha.is_empty() {
                return;
            }
            let util = largura - VAO * (linha.len() - 1) as f32;
            let h = if cheia { util / *soma } else { lado.min(util / *soma) };
            let mut x = 0.;
            let v = linha
                .iter()
                .map(|i| {
                    let c = Celula { item: *i, x, w: prop(*i) * h };
                    x += c.w + VAO;
                    c
                })
                .collect();
            linhas.push(Linha { y, h, c: Conteudo::Fotos(v) });
            y += h + VAO;
            linha.clear();
            *soma = 0.;
        };
        for i in &s.itens {
            linha.push(*i);
            soma += prop(*i);
            if soma * lado + VAO * (linha.len() - 1) as f32 >= largura {
                fecha(&mut linha, &mut soma, true);
            }
        }
        fecha(&mut linha, &mut soma, false);
    }
    Leiaute { linhas, altura: y, ordem }
}

impl Leiaute {
    /// Linhas que aparecem entre `y0` e `y1`.
    pub fn visiveis(&self, y0: f32, y1: f32) -> std::ops::Range<usize> {
        let a = self.linhas.partition_point(|l| l.y + l.h < y0);
        let b = self.linhas.partition_point(|l| l.y <= y1);
        a..b.max(a)
    }
    /// Linha e coluna do item na posição `pos` da ordem.
    pub fn acha(&self, pos: usize) -> Option<(usize, usize)> {
        let alvo = *self.ordem.get(pos)?;
        self.linhas.iter().enumerate().find_map(|(l, x)| match &x.c {
            Conteudo::Fotos(v) => v.iter().position(|c| c.item == alvo).map(|c| (l, c)),
            _ => None,
        })
    }
    /// Posição na ordem depois de subir (-1) ou descer (1) uma linha, no mesmo lugar da tela.
    pub fn vertical(&self, pos: usize, d: i32) -> usize {
        let Some((l, c)) = self.acha(pos) else { return 0 };
        let meio = |c: &Celula| c.x + c.w / 2.;
        let Conteudo::Fotos(v) = &self.linhas[l].c else { return pos };
        let x = meio(&v[c]);
        let mut k = l as i32 + d;
        while let Some(n) = usize::try_from(k).ok().and_then(|k| self.linhas.get(k)) {
            if let Conteudo::Fotos(v) = &n.c {
                let alvo = v.iter().min_by(|a, b| (meio(a) - x).abs().total_cmp(&(meio(b) - x).abs())).map(|c| c.item);
                return alvo.and_then(|a| self.ordem.iter().position(|o| *o == a)).unwrap_or(pos);
            }
            k += d;
        }
        pos
    }
}

// ------------------------------------------------------------ seleção

/// Seleção por caminho: continua certa quando a lista muda de ordem.
#[derive(Default)]
pub struct Selecao {
    pub itens: HashSet<Arc<Path>>,
    pub ancora: Option<Arc<Path>>,
}

impl Selecao {
    pub fn alterna(&mut self, p: &Arc<Path>) {
        if !self.itens.remove(p) {
            self.itens.insert(p.clone());
        }
        self.ancora = Some(p.clone());
    }
    /// Marca tudo entre a âncora e `ate`, na ordem da tela.
    pub fn faixa(&mut self, ordem: &[Arc<Path>], ate: &Arc<Path>) {
        let a = self.ancora.as_ref().and_then(|a| ordem.iter().position(|p| p == a)).unwrap_or(0);
        let Some(b) = ordem.iter().position(|p| p == ate) else { return };
        self.itens.extend(ordem[a.min(b)..=a.max(b)].iter().cloned());
        if self.ancora.is_none() {
            self.ancora = ordem.get(a).cloned();
        }
    }
    pub fn limpa(&mut self) {
        self.itens.clear();
        self.ancora = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::carrega::tests::grava;
    use crate::teste::{foto, pasta};

    fn item(n: &str, data: &str, prop: f32) -> Item {
        let data = NaiveDateTime::parse_from_str(data, "%Y-%m-%d %H:%M").unwrap();
        Item { caminho: Path::new(n).into(), tamanho: n.len() as u64, mudou: data.and_utc().timestamp(), criado: 0, data, tem_exif: false, proporcao: prop, video: arq::e_video(Path::new(n)), na_nuvem: false }
    }
    fn nomes(s: &[Secao], v: &[Item]) -> Vec<(String, Vec<String>)> {
        s.iter().map(|s| (s.titulo.clone(), s.itens.iter().map(|i| v[*i as usize].nome()).collect())).collect()
    }

    #[test]
    fn agrupa_por_mes_por_pasta_e_filtra() {
        let v = [
            item("C:/f/praia 2.jpg", "2024-07-15 10:00", 1.5),
            item("C:/f/praia 10.jpg", "2024-07-15 10:00", 1.5),
            item("C:/f/sub/Férias.png", "2024-08-01 00:00", 0.7),
            item("C:/g/filme.mp4", "2023-07-31 23:59", 0.),
        ];
        let fav: HashSet<PathBuf> = [PathBuf::from("C:/g/filme.mp4")].into();
        let mut a = Vista::default();
        let r = nomes(&organiza(&v, &a, &fav), &v);
        assert_eq!(r[0], ("agosto de 2024".into(), vec!["Férias.png".to_string()]));
        assert_eq!(r[1], ("julho de 2024".into(), vec!["praia 2.jpg".into(), "praia 10.jpg".into()]));
        assert_eq!(r[2].0, "julho de 2023", "o mesmo mês de outro ano é outro grupo");
        a.crescente = true;
        assert_eq!(nomes(&organiza(&v, &a, &fav), &v)[0].0, "julho de 2023");
        a.grupo = Grupo::Pasta;
        let r = nomes(&organiza(&v, &a, &fav), &v);
        assert_eq!(r.iter().map(|r| r.1.len()).collect::<Vec<_>>(), [2, 1, 1]);
        a.pasta = Some("C:/f".into());
        assert_eq!(organiza(&v, &a, &fav).len(), 2);
        a = Vista { busca: "FERIAS".into(), ..Default::default() };
        assert_eq!(nomes(&organiza(&v, &a, &fav), &v)[0].1, ["Férias.png"]);
        a = Vista { favoritos: true, ..Default::default() };
        assert_eq!(nomes(&organiza(&v, &a, &fav), &v)[0].1, ["filme.mp4"]);
        a = Vista { tipo: Tipo::Fotos, ordem: Ordem::Nome, crescente: true, ..Default::default() };
        let r = nomes(&organiza(&v, &a, &fav), &v);
        assert_eq!((r.len(), r[0].0.as_str()), (1, ""), "por nome não há meses");
        assert_eq!(r[0].1, ["Férias.png", "praia 2.jpg", "praia 10.jpg"]);
        a.busca = "nada disso".into();
        assert!(organiza(&v, &a, &fav).is_empty());
    }

    #[test]
    fn linhas_preenchem_a_largura_e_nada_se_perde() {
        let v: Vec<Item> = (0..5000).map(|i| item(&format!("C:/f/{i}.jpg"), &format!("20{:02}-0{}-01 00:00", 10 + i % 9, 1 + i % 8), [0., 0.6, 1.5, 9., 1.][i % 5])).collect();
        let s = organiza(&v, &Vista::default(), &HashSet::new());
        for rio in [true, false] {
            for larg in [90., 380., 1200., 3000.] {
                let l = distribui(&s, &v, larg, 160., rio);
                let mut vistos = HashSet::new();
                let mut fim = 0.;
                for k in &l.linhas {
                    assert!(k.y >= fim - 0.01);
                    fim = k.y + k.h;
                    if let Conteudo::Fotos(c) = &k.c {
                        let u = c.last().unwrap();
                        assert!(u.x + u.w <= larg + 0.5, "{} {larg}", u.x + u.w);
                        assert!(k.h > 5. && k.h.is_finite());
                        c.iter().for_each(|c| assert!(vistos.insert(c.item)));
                    }
                }
                assert_eq!((vistos.len(), l.ordem.len()), (5000, 5000));
                // só uma parte pequena entra na tela por vez
                let r = l.visiveis(l.altura / 2., l.altura / 2. + 900.);
                assert!(!r.is_empty() && r.len() < 40);
                assert!(l.linhas[r.start].y <= l.altura / 2. + 0.1);
                assert!(l.visiveis(-10., 0.).start == 0);
            }
        }
        assert_eq!(distribui(&[], &v, 500., 160., true).altura, 0.);
    }

    #[test]
    fn setas_andam_pelas_linhas() {
        let v: Vec<Item> = (0..10).map(|i| item(&format!("C:/f/{i}.jpg"), "2024-01-01 00:00", 1.)).collect();
        let s = organiza(&v, &Vista { crescente: true, ..Default::default() }, &HashSet::new());
        let l = distribui(&s, &v, 4. * 100. + 3. * VAO, 100., false);
        assert_eq!(l.vertical(1, 1), 5);
        assert_eq!(l.vertical(7, 1), 9, "na última linha, a mais próxima");
        assert_eq!(l.vertical(5, -1), 1);
        assert_eq!(l.vertical(2, -1), 2, "já está em cima");
        assert_eq!(l.acha(9), Some((3, 1)));
    }

    #[test]
    fn selecao_por_faixa() {
        let o: Vec<Arc<Path>> = (0..6).map(|i| Path::new(&format!("{i}")).into()).collect();
        let mut s = Selecao::default();
        s.alterna(&o[4]);
        s.faixa(&o, &o[2]);
        assert_eq!(s.itens.len(), 3);
        s.alterna(&o[3]);
        assert!(!s.itens.contains(&o[3]) && s.itens.len() == 2);
        s.limpa();
        s.faixa(&o, &o[1]);
        assert_eq!(s.itens.len(), 2, "sem âncora, vale do começo");
    }

    #[test]
    fn varre_so_o_que_foi_escolhido_e_usa_a_data_da_foto() {
        let d = pasta("varre");
        std::fs::create_dir_all(d.join("sub/mais")).unwrap();
        std::fs::create_dir_all(d.join("outra")).unwrap();
        let e = exif::tests::monta(false, 6, false);
        grava(&d.join("sub/a.jpg"), &foto(60, 40, 1), None);
        // com EXIF: gravado à mão para manter a orientação 6
        let mut j = vec![];
        let mut c = image::codecs::jpeg::JpegEncoder::new(&mut j);
        image::ImageEncoder::set_exif_metadata(&mut c, e).unwrap();
        c.encode(&[90; 60 * 40 * 3], 60, 40, image::ColorType::Rgb8.into()).unwrap();
        std::fs::write(d.join("sub/mais/b.jpg"), j).unwrap();
        std::fs::write(d.join("sub/c.txt"), b"x").unwrap();
        std::fs::write(d.join("sub/d.mp4"), b"x").unwrap();
        grava(&d.join("outra/fora.png"), &foto(10, 10, 1), None);
        let mut v = varre(&[d.join("sub"), d.join("sub/mais")], true, |_| true);
        assert_eq!(v.len(), 3, "sem o txt, sem repetir a pasta de dentro, sem a pasta não escolhida");
        assert_eq!(varre(&[d.join("sub")], false, |_| true).len(), 2);
        assert!(varre(&[d.join("sumiu")], true, |_| true).is_empty());
        let mut ind = Indice::default();
        for i in &mut v {
            if !ind.completa(i) {
                let l = le_dados(i);
                aplica(i, &l);
                ind.poe(i, l);
            }
        }
        let b = v.iter().find(|i| i.nome() == "b.jpg").unwrap();
        assert_eq!((mes(b.data), b.tem_exif), ("julho de 2024".into(), true));
        assert!((b.proporcao - 40. / 60.).abs() < 0.01, "a proporção já é a da foto em pé");
        let a = v.iter().find(|i| i.nome() == "a.jpg").unwrap();
        assert!(!a.tem_exif && a.data == local(a.mudou), "sem EXIF, a data do arquivo");
        // o índice volta do disco e descarta o que mudou
        let p = d.join("indice.json");
        ind.grava(&p);
        let ind = Indice::le(&p);
        let mut novo = Item::de(&b.caminho).unwrap();
        assert!(ind.completa(&mut novo) && novo == *b);
        novo.tamanho += 1;
        assert!(!ind.completa(&mut novo));
        std::fs::write(&p, b"lixo").unwrap();
        assert!(Indice::le(&p).0.is_empty());
    }
}
