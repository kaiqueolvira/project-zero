//! O que fica guardado: sites, notícias já baixadas, lidas e salvas. `acervo.json` serve para ler
//! sem internet; `sites.json` é a escolha da pessoa.

use crate::feed::{Feed, link_ok};
use crate::fontes::SUGESTOES;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::path::{Path, PathBuf};

/// Notícias guardadas por site e tempo máximo. As salvas não entram na conta.
const POR_SITE: usize = 200;
const DIAS: i64 = 30;
pub const MAX_SITES: usize = 100;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Site {
    pub nome: String,
    pub url: String,
    pub categoria: String,
    pub ligado: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Sites {
    pub lista: Vec<Site>,
    /// Tamanho da letra das notícias, em %.
    pub letra: u32,
    /// A pessoa já mandou baixar uma vez. Antes disso o app não usa a internet.
    pub comecou: bool,
}

impl Default for Sites {
    fn default() -> Self {
        let lista = SUGESTOES.iter().map(|s| Site { nome: s.nome.into(), url: s.url.into(), categoria: s.categoria.into(), ligado: s.ligado }).collect();
        Sites { lista, letra: 100, comecou: false }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Noticia {
    pub site: String,
    pub titulo: String,
    pub resumo: String,
    pub link: String,
    pub data: i64,
    pub lida: bool,
    pub salva: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Acervo {
    pub noticias: Vec<Noticia>,
    /// Última vez que algum site respondeu.
    pub quando: i64,
}

fn ler<T: DeserializeOwned + Default>(p: &Path) -> T {
    let Ok(b) = std::fs::read(p) else { return T::default() };
    serde_json::from_slice(&b).unwrap_or_else(|_| {
        let _ = std::fs::copy(p, p.with_extension("estragado.json"));
        T::default()
    })
}

pub fn gravar<T: Serialize>(p: &Path, v: &T) -> Result<(), String> {
    let b = serde_json::to_vec(v).map_err(|e| e.to_string())?;
    let t = p.with_extension("tmp");
    std::fs::write(&t, b).and_then(|_| std::fs::rename(&t, p)).map_err(|e| format!("Não deu para gravar: {e}"))
}

pub fn dos_sites() -> PathBuf {
    fluent::data_dir("noticias").join("sites.json")
}

pub fn do_acervo() -> PathBuf {
    fluent::data_dir("noticias").join("acervo.json")
}

impl Sites {
    pub fn abrir(p: &Path) -> Sites {
        let mut s: Sites = ler(p);
        s.lista.retain(|x| rede::endereco_ok(&x.url) && !x.nome.is_empty());
        s.lista.truncate(MAX_SITES);
        s.letra = s.letra.clamp(80, 160);
        s
    }

    pub fn juntar(&mut self, s: Site) -> Result<(), String> {
        if self.lista.iter().any(|x| x.url.eq_ignore_ascii_case(&s.url)) {
            return Err("Este site já está na lista.".into());
        }
        if self.lista.len() >= MAX_SITES {
            return Err(format!("Já são {MAX_SITES} sites. Tire um para pôr outro."));
        }
        self.lista.push(s);
        Ok(())
    }
}

impl Acervo {
    pub fn abrir(p: &Path) -> Acervo {
        let mut a: Acervo = ler(p);
        for n in &mut a.noticias {
            // O arquivo pode ter sido mexido: o link passa pela mesma peneira de quando chega.
            n.link = link_ok(&n.link).unwrap_or_default();
        }
        a
    }

    /// Entra o que é novo; o que já estava mantém lida, salva e a posição no tempo.
    pub fn juntar(&mut self, site: &str, f: Feed, agora: i64) -> usize {
        let mut novas = 0;
        for i in f.itens {
            let ja = self.noticias.iter_mut().find(|n| n.site == site && if i.link.is_empty() { n.titulo == i.titulo } else { n.link == i.link });
            if let Some(n) = ja {
                n.titulo = i.titulo;
                n.resumo = i.resumo;
                continue;
            }
            // Data no futuro (relógio errado do site) não pode prender a notícia no topo.
            let data = i.data.filter(|d| *d > 0).unwrap_or(agora).min(agora);
            if agora - data > DIAS * 86400 {
                continue;
            }
            self.noticias.push(Noticia { site: site.into(), titulo: i.titulo, resumo: i.resumo, link: i.link, data, lida: false, salva: false });
            novas += 1;
        }
        self.noticias.sort_by_key(|n| std::cmp::Reverse(n.data));
        let mut conta = 0;
        self.noticias.retain(|n| {
            if n.site != site || n.salva {
                return true;
            }
            conta += 1;
            conta <= POR_SITE && agora - n.data <= DIAS * 86400
        });
        self.quando = agora;
        novas
    }

    /// Tira as notícias de um site; as salvas ficam.
    pub fn tirar_site(&mut self, site: &str) {
        self.noticias.retain(|n| n.site != site || n.salva);
    }
}

/// Lista de sites em OPML, o formato que os leitores de RSS trocam entre si.
pub fn para_opml(s: &Sites) -> String {
    let e = |t: &str| t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let mut o = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<opml version=\"2.0\">\n<head><title>Notícias</title></head>\n<body>\n");
    for x in s.lista.iter().filter(|x| x.ligado) {
        o.push_str(&format!("<outline type=\"rss\" text=\"{}\" category=\"{}\" xmlUrl=\"{}\"/>\n", e(&x.nome), e(&x.categoria), e(&x.url)));
    }
    o + "</body>\n</opml>\n"
}

pub fn de_opml(t: &str) -> Result<Vec<Site>, String> {
    let ruim = |_| "Este arquivo não é uma lista de sites (OPML).".to_string();
    let op = roxmltree::ParsingOptions { allow_dtd: false, nodes_limit: 50_000, ..Default::default() };
    let d = roxmltree::Document::parse_with_options(t.trim_start_matches('\u{FEFF}'), op).map_err(ruim)?;
    if !d.root_element().has_tag_name("opml") {
        return Err("Este arquivo não é uma lista de sites (OPML).".into());
    }
    let v = d.descendants().filter(|n| n.has_tag_name("outline")).filter_map(|n| {
        let url = n.attribute("xmlUrl").map(str::trim)?.to_string();
        // Feed antigo em http: tenta o mesmo endereço em https.
        let url = url.strip_prefix("http://").map(|r| format!("https://{r}")).unwrap_or(url);
        let nome = crate::feed::texto_puro(n.attribute("text").or(n.attribute("title")).unwrap_or(&url), 80);
        let cat = n.attribute("category").or_else(|| n.parent().and_then(|p| p.attribute("text"))).unwrap_or_default();
        let cat = crate::fontes::CATEGORIAS.iter().find(|c| c.eq_ignore_ascii_case(cat)).unwrap_or(&"Outros");
        (rede::endereco_ok(&url) && !nome.is_empty()).then(|| Site { nome, url, categoria: cat.to_string(), ligado: true })
    });
    Ok(v.take(MAX_SITES).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed::Item;

    fn feed(v: &[(&str, Option<i64>)]) -> Feed {
        Feed { titulo: "x".into(), itens: v.iter().map(|(t, d)| Item { titulo: t.to_string(), link: format!("https://x.com/{t}"), data: *d, ..Default::default() }).collect() }
    }

    #[test]
    fn junta_sem_repetir() {
        let agora = 1_798_115_400;
        let mut a = Acervo::default();
        assert_eq!(a.juntar("s", feed(&[("a", Some(agora - 100)), ("b", Some(agora + 9999)), ("c", None), ("velha", Some(agora - 40 * 86400))]), agora), 3);
        assert!(a.noticias.iter().all(|n| n.data <= agora));
        a.noticias.iter_mut().find(|n| n.titulo == "a").unwrap().lida = true;
        assert_eq!(a.juntar("s", feed(&[("a", Some(agora)), ("d", Some(agora))]), agora), 1);
        assert_eq!(a.noticias.len(), 4);
        assert!(a.noticias.iter().find(|n| n.titulo == "a").unwrap().lida);
        // Um mês depois só a salva continua.
        a.noticias.iter_mut().find(|n| n.titulo == "a").unwrap().salva = true;
        a.juntar("s", feed(&[]), agora + 31 * 86400);
        assert_eq!(a.noticias.iter().map(|n| n.titulo.as_str()).collect::<Vec<_>>(), ["a"]);
        a.tirar_site("s");
        assert_eq!(a.noticias.len(), 1);
    }

    #[test]
    fn limite_por_site() {
        let mut a = Acervo::default();
        let nomes: Vec<String> = (0..300).map(|i| i.to_string()).collect();
        let v: Vec<_> = nomes.iter().enumerate().map(|(i, n)| (n.as_str(), Some(1_000_000_000 + i as i64))).collect();
        a.juntar("s", feed(&v), 1_000_000_400);
        assert_eq!((a.noticias.len(), a.noticias[0].titulo.as_str()), (POR_SITE, "299"));
    }

    #[test]
    fn opml_ida_e_volta() {
        let mut s = Sites { lista: vec![], letra: 100, comecou: true };
        s.juntar(Site { nome: "A & 3 < 5 \"x\"".into(), url: "https://x.com/f?a=1&b=2".into(), categoria: "Mundo".into(), ligado: true }).unwrap();
        assert!(s.juntar(s.lista[0].clone()).is_err());
        assert_eq!(de_opml(&para_opml(&s)).unwrap(), s.lista);
        let fora = r#"<opml><body><outline text="Tecnologia"><outline text="T" xmlUrl="http://t.com/f"/><outline text="R" xmlUrl="file:///c:/x"/></outline></body></opml>"#;
        let v = de_opml(fora).unwrap();
        assert_eq!((v.len(), v[0].url.as_str(), v[0].categoria.as_str()), (1, "https://t.com/f", "Tecnologia"));
        assert!(de_opml("<rss/>").is_err() && de_opml("oi").is_err());
    }

    #[test]
    fn arquivos_estranhos() {
        let d = std::env::temp_dir().join(format!("noticias-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("sites.json");
        assert_eq!(Sites::abrir(&p), Sites::default());
        std::fs::write(&p, r#"{"lista":[{"nome":"x","url":"http://x.com"},{"nome":"y","url":"https://y.com/f"}],"letra":9}"#).unwrap();
        let s = Sites::abrir(&p);
        assert_eq!((s.lista.len(), s.letra), (1, 80));
        std::fs::write(&p, "{").unwrap();
        assert_eq!(Sites::abrir(&p), Sites::default());
        let p = d.join("acervo.json");
        std::fs::write(&p, r#"{"noticias":[{"titulo":"t","link":"file:///c:/x.exe"}]}"#).unwrap();
        assert_eq!(Acervo::abrir(&p).noticias[0].link, "");
        gravar(&p, &Acervo::default()).unwrap();
        assert_eq!(Acervo::abrir(&p), Acervo::default());
        let _ = std::fs::remove_dir_all(&d);
    }
}
