//! O arquivo: tabela de objetos (xref clássica, em stream ou refeita por varredura), object
//! streams, senha e árvore de páginas.

use super::cripto::{self, Cripto, Falha};
use super::filtro::{self, LIMITE, Params};
use super::fonte::Fonte;
use super::obj::*;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

const MAX_OBJETO: u32 = 8_388_607;
const MAX_ENTRADAS: usize = 3_000_000;
pub const MAX_PAGINAS: usize = 100_000;

#[derive(Clone, Copy, Debug)]
enum Entrada {
    Em(usize),
    Dentro(u32, u32),
    Livre,
}

#[derive(Debug)]
pub enum Erro {
    Senha,
    Ruim(String),
}
fn ruim<T>(s: &str) -> Result<T, Erro> {
    Err(Erro::Ruim(s.into()))
}

/// Uma página, com o que ela herdou da árvore.
#[derive(Clone, Debug)]
pub struct Pag {
    pub id: u32,
    pub dic: Rc<Dic>,
    pub recursos: Obj,
    /// O que aparece, em pontos: x0, y0, x1, y1.
    pub caixa: [f64; 4],
    /// Quartos de volta no sentido do relógio.
    pub giro: i32,
}

impl Pag {
    /// Tamanho já girado, em pontos.
    pub fn tamanho(&self) -> (f64, f64) {
        let (w, h) = (self.caixa[2] - self.caixa[0], self.caixa[3] - self.caixa[1]);
        if self.giro % 2 == 1 { (h, w) } else { (w, h) }
    }
    /// Do espaço do PDF para a fração da página vista (0 a 1, de cima para baixo).
    pub fn fracao(&self, x: f64, y: f64) -> (f64, f64) {
        let [x0, y0, x1, y1] = self.caixa;
        let (w, h) = (x1 - x0, y1 - y0);
        match self.giro {
            1 => ((y - y0) / h, (x - x0) / w),
            2 => ((x1 - x) / w, (y - y0) / h),
            3 => ((y1 - y) / h, (x1 - x) / w),
            _ => ((x - x0) / w, (y1 - y) / h),
        }
    }
    /// Retângulo em fração: x0, y0, x1, y1 em ordem.
    pub fn fracao_ret(&self, r: [f64; 4]) -> [f32; 4] {
        let (a, b) = (self.fracao(r[0], r[1]), self.fracao(r[2], r[3]));
        [a.0.min(b.0) as f32, a.1.min(b.1) as f32, a.0.max(b.0) as f32, a.1.max(b.1) as f32]
    }
}

/// Um object stream aberto: os bytes e onde começa cada objeto.
type Pacote = Rc<(Vec<u8>, Vec<(u32, usize)>)>;

pub struct Doc {
    arq: Arc<Vec<u8>>,
    /// Onde o PDF começa: pode haver lixo antes do `%PDF-`.
    base: usize,
    xref: RefCell<HashMap<u32, Entrada>>,
    pub trailer: RefCell<Dic>,
    cache: RefCell<HashMap<u32, Obj>>,
    pacotes: RefCell<HashMap<u32, Pacote>>,
    pacotes_bytes: Cell<usize>,
    /// Objetos sendo lidos agora: corta os ciclos.
    lendo: RefCell<HashSet<u32>>,
    refeito: Cell<bool>,
    pub cripto: Option<Cripto>,
    pub pags: Vec<Pag>,
    por_id: HashMap<u32, usize>,
    pub fontes: RefCell<HashMap<u32, Rc<Fonte>>>,
}

impl Doc {
    pub fn abre(arq: Arc<Vec<u8>>, senha: &str) -> Result<Doc, Erro> {
        let ini = arq.get(..arq.len().min(1024)).unwrap_or(&[]);
        let Some(base) = acha(ini, b"%PDF-", 0) else { return ruim("Este arquivo não é um PDF.") };
        let mut d = Doc {
            arq,
            base,
            xref: Default::default(),
            trailer: Default::default(),
            cache: Default::default(),
            pacotes: Default::default(),
            pacotes_bytes: Default::default(),
            lendo: Default::default(),
            refeito: Default::default(),
            cripto: None,
            pags: vec![],
            por_id: HashMap::new(),
            fontes: Default::default(),
        };
        if !d.le_xref() || !d.trailer.borrow().contains_key(&b"Root"[..]) {
            d.refaz_objetos();
        }
        d.destranca(senha)?;
        if d.refeito.get() {
            d.refaz_pacotes();
        }
        d.acha_paginas();
        if d.pags.is_empty() && !d.refeito.get() {
            d.refaz_objetos();
            d.refaz_pacotes();
            d.acha_paginas();
        }
        if d.pags.is_empty() {
            d.paginas_soltas();
        }
        if d.pags.is_empty() {
            return ruim("Não achei nenhuma página no arquivo.");
        }
        d.por_id = d.pags.iter().enumerate().rev().map(|(i, p)| (p.id, i)).collect();
        d.por_id.remove(&0);
        Ok(d)
    }

    fn b(&self) -> &[u8] {
        self.arq.get(self.base..).unwrap_or(&[])
    }
    /// "1.7", como está no arquivo.
    pub fn versao(&self) -> String {
        let v = self.b().iter().skip(5).take(3).filter(|c| c.is_ascii_digit() || **c == b'.').map(|c| *c as char).collect::<String>();
        let n = self.catalogo().and_then(|c| self.pega(&c, b"Version").nome().map(|n| String::from_utf8_lossy(n).into_owned()));
        n.filter(|n| n.len() == 3 && *n > v).unwrap_or(v)
    }

    // ------------------------------------------------------------ tabela de objetos

    fn poe(&self, n: u32, e: Entrada) {
        let mut x = self.xref.borrow_mut();
        if n <= MAX_OBJETO && x.len() < MAX_ENTRADAS {
            x.entry(n).or_insert(e);
        }
    }

    fn le_xref(&self) -> bool {
        let b = self.b();
        let cauda = b.len().saturating_sub(2048);
        let Some(k) = b.get(cauda..).and_then(|c| c.windows(9).rposition(|w| w == b"startxref")) else { return false };
        let mut l = Lex::novo(b, cauda + k + 9);
        let Tok::Valor(Obj::Int(p)) = l.tok() else { return false };
        let mut fila = vec![p];
        let mut vistos = HashSet::new();
        let mut primeiro = true;
        while let Some(p) = fila.pop() {
            let Ok(p) = usize::try_from(p) else { continue };
            if p >= b.len() || !vistos.insert(p) || vistos.len() > 4096 {
                if primeiro {
                    return false;
                }
                continue;
            }
            let Some(d) = self.secao(p) else {
                if primeiro {
                    return false;
                }
                continue;
            };
            primeiro = false;
            // A pilha solta por último o que entrou primeiro: a híbrida vale mais que a anterior.
            if let Some(q) = d.get(&b"Prev"[..]).and_then(Obj::int) {
                fila.push(q);
            }
            if let Some(q) = d.get(&b"XRefStm"[..]).and_then(Obj::int) {
                fila.push(q);
            }
            let mut t = self.trailer.borrow_mut();
            for (k, v) in d {
                t.entry(k).or_insert(v);
            }
        }
        !primeiro
    }

    /// Uma seção da tabela, clássica ou em stream. Devolve o dicionário do trailer.
    fn secao(&self, p: usize) -> Option<Dic> {
        let mut l = Lex::novo(self.b(), p);
        match l.tok() {
            Tok::Palavra(b"xref") => {}
            Tok::Valor(Obj::Int(_)) => return self.secao_stream(p),
            _ => return None,
        }
        loop {
            let ini = match l.tok() {
                Tok::Valor(Obj::Int(n)) => n,
                Tok::Palavra(b"trailer") => break,
                _ => return None,
            };
            let Tok::Valor(Obj::Int(n)) = l.tok() else { return None };
            let mut ini = u32::try_from(ini).ok()?;
            for i in 0..u32::try_from(n).ok()? {
                let volta = l.p;
                let (Tok::Valor(Obj::Int(onde)), Tok::Valor(Obj::Int(ger)), Tok::Palavra(tipo)) = (l.tok(), l.tok(), l.tok()) else {
                    // Contagem maior que a tabela.
                    l.p = volta;
                    break;
                };
                // Tabela que diz começar em 1 mas traz o objeto 0.
                if i == 0 && ini == 1 && ger == 65535 && tipo == b"f" {
                    ini = 0;
                }
                let k = ini.checked_add(i)?;
                match tipo {
                    b"n" if onde > 0 => self.poe(k, Entrada::Em(onde as usize)),
                    b"n" | b"f" => self.poe(k, Entrada::Livre),
                    _ => {
                        l.p = volta;
                        break;
                    }
                }
            }
        }
        match l.obj(true)? {
            Obj::Dic(d) => Some((*d).clone()),
            _ => None,
        }
    }

    fn secao_stream(&self, p: usize) -> Option<Dic> {
        let (_, o) = self.objeto_em(p, false)?;
        let f = o.fluxo()?.clone();
        if f.dic.get(&b"Type"[..])?.nome() != Some(b"XRef") {
            return None;
        }
        let dados = self.abre_fluxo(&f, false)?;
        let w: Vec<usize> = f.dic.get(&b"W"[..])?.arr()?.iter().map(|n| n.int().and_then(|n| usize::try_from(n).ok()).filter(|n| *n <= 8)).collect::<Option<_>>()?;
        let [a, b, c, ..] = w[..] else { return None };
        let passo = a + b + c;
        if passo == 0 {
            return None;
        }
        let tam = f.dic.get(&b"Size"[..]).and_then(Obj::int).unwrap_or(0);
        let faixas: Vec<i64> = match f.dic.get(&b"Index"[..]).and_then(Obj::arr) {
            Some(v) => v.iter().filter_map(Obj::int).collect(),
            None => vec![0, tam],
        };
        let num = |b: &[u8]| b.iter().fold(0u64, |s, c| s << 8 | *c as u64);
        let mut linhas = dados.chunks_exact(passo);
        for (ini, n) in faixas.chunks_exact(2).map(|x| (x[0], x[1])) {
            let ini = u32::try_from(ini).ok()?;
            for i in 0..u32::try_from(n).ok()? {
                let Some(l) = linhas.next() else { break };
                let tipo = if a == 0 { 1 } else { num(&l[..a]) };
                let (x, y) = (num(&l[a..a + b]), num(&l[a + b..]));
                let Some(k) = ini.checked_add(i) else { break };
                match tipo {
                    1 => self.poe(k, Entrada::Em(usize::try_from(x).ok()?)),
                    2 => self.poe(k, Entrada::Dentro(u32::try_from(x).ok()?, y as u32)),
                    _ => self.poe(k, Entrada::Livre),
                }
            }
        }
        Some(f.dic.clone())
    }

    /// Tabela estragada: varre o arquivo atrás de `N G obj` e dos trailers.
    fn refaz_objetos(&self) {
        self.refeito.set(true);
        self.limpa();
        let b = self.b();
        let mut x = HashMap::new();
        let mut p = 0;
        while let Some(k) = acha(b, b"obj", p) {
            p = k + 3;
            // Anda para trás: branco, geração, branco, número.
            let mut i = k;
            let mut volta = |dig: bool| {
                let f = i;
                while i > 0 && f - i < 12 && b.get(i - 1).is_some_and(|c| if dig { c.is_ascii_digit() } else { branco(*c) }) {
                    i -= 1;
                }
                (i, f)
            };
            volta(false);
            let g = volta(true);
            let e = volta(false);
            let n = volta(true);
            if g.0 == g.1 || e.0 == e.1 || n.0 == n.1 {
                continue;
            }
            let num = b.get(n.0..n.1).and_then(|s| std::str::from_utf8(s).ok()).and_then(|s| s.parse::<u32>().ok());
            if let Some(num) = num.filter(|n| *n <= MAX_OBJETO)
                && x.len() < MAX_ENTRADAS
            {
                x.insert(num, Entrada::Em(n.0));
            }
        }
        *self.xref.borrow_mut() = x;
        let mut t = Dic::new();
        p = 0;
        while let Some(k) = acha(b, b"trailer", p) {
            p = k + 7;
            if let Some(Obj::Dic(d)) = Lex::novo(b, p).obj(true) {
                t.extend((*d).clone());
            }
        }
        if !t.contains_key(&b"Root"[..]) {
            // Sem trailer: o dicionário das xref em stream, ou o próprio catálogo.
            let mut ids: Vec<(usize, u32)> = self.xref.borrow().iter().filter_map(|(n, e)| if let Entrada::Em(o) = e { Some((*o, *n)) } else { None }).collect();
            ids.sort_unstable();
            for (onde, n) in ids {
                let Some((_, o)) = self.objeto_em(onde, false) else { continue };
                let Some(d) = o.dic() else { continue };
                match d.get(&b"Type"[..]).and_then(Obj::nome) {
                    Some(b"XRef") => t.extend(d.iter().map(|(k, v)| (k.clone(), v.clone()))),
                    Some(b"Catalog") => {
                        t.entry(b"Root".to_vec()).or_insert(Obj::Ref(n, 0));
                    }
                    _ => {}
                }
            }
        }
        *self.trailer.borrow_mut() = t;
    }

    /// Depois da varredura: acrescenta os objetos guardados dentro de object streams.
    fn refaz_pacotes(&self) {
        self.limpa();
        let ids: Vec<(u32, usize)> = self.xref.borrow().iter().filter_map(|(n, e)| if let Entrada::Em(o) = e { Some((*n, *o)) } else { None }).collect();
        for (n, onde) in ids {
            let e = self.objeto_em(onde, false).is_some_and(|(_, o)| o.fluxo().is_some_and(|f| f.dic.get(&b"Type"[..]).and_then(Obj::nome) == Some(b"ObjStm")));
            if e && let Some(p) = self.pacote(n) {
                for (i, (k, _)) in p.1.iter().enumerate() {
                    self.poe(*k, Entrada::Dentro(n, i as u32));
                }
            }
        }
        if !self.trailer.borrow().contains_key(&b"Root"[..]) {
            let ids: Vec<u32> = self.xref.borrow().keys().copied().collect();
            let cat = ids.into_iter().find(|n| self.objeto(*n).dic().is_some_and(|d| d.get(&b"Type"[..]).and_then(Obj::nome) == Some(b"Catalog")));
            if let Some(n) = cat {
                self.trailer.borrow_mut().insert(b"Root".to_vec(), Obj::Ref(n, 0));
            }
        }
    }

    fn limpa(&self) {
        self.cache.borrow_mut().clear();
        self.pacotes.borrow_mut().clear();
        self.pacotes_bytes.set(0);
    }

    // ------------------------------------------------------------ objetos

    /// `N G obj ...` nesse lugar do arquivo.
    fn objeto_em(&self, p: usize, decifra: bool) -> Option<(u32, Obj)> {
        let b = self.b();
        let mut l = Lex::novo(b, p);
        let (Tok::Valor(Obj::Int(n)), Tok::Valor(Obj::Int(g)), Tok::Palavra(w)) = (l.tok(), l.tok(), l.tok()) else { return None };
        // "obj" pode vir grudado no que vem depois.
        let resto = w.strip_prefix(b"obj")?;
        l.p -= resto.len();
        let id = (u32::try_from(n).ok()?, g.clamp(0, 65535) as u16);
        let o = l.obj(true).unwrap_or_default();
        let o = if decifra { self.decifra(id, o) } else { o };
        let Obj::Dic(d) = &o else { return Some((id.0, o)) };
        let volta = l.p;
        if !matches!(l.tok(), Tok::Palavra(w) if w.starts_with(b"stream")) {
            return Some((id.0, o));
        }
        l.pula_ate_stream(volta);
        let ini = l.p;
        // O tamanho anunciado só vale se o fim estiver mesmo lá.
        let dito = d.get(&b"Length"[..]).map(|v| self.r(v)).and_then(|v| v.int()).and_then(|v| usize::try_from(v).ok()).and_then(|v| ini.checked_add(v));
        let vale = |f: usize| {
            let mut l = Lex::novo(b, f);
            f <= b.len() && matches!(l.tok(), Tok::Palavra(w) if w.starts_with(b"endstream") || w == b"endobj")
        };
        let fim = match dito {
            Some(f) if vale(f) => f,
            _ => {
                let mut f = acha(b, b"endstream", ini).unwrap_or(b.len());
                for c in [10u8, 13] {
                    if f > ini && b.get(f - 1) == Some(&c) {
                        f -= 1;
                    }
                }
                f
            }
        };
        Some((id.0, Obj::Fluxo(Rc::new(Fluxo { dic: (**d).clone(), ini, fim, id }))))
    }

    fn decifra(&self, id: (u32, u16), o: Obj) -> Obj {
        let Some(c) = &self.cripto else { return o };
        match o {
            Obj::Str(s) => Obj::Str(c.texto(id, &s).into()),
            Obj::Arr(a) => Obj::Arr(Rc::new(a.iter().map(|o| self.decifra(id, o.clone())).collect())),
            Obj::Dic(d) => Obj::Dic(Rc::new(d.iter().map(|(k, v)| (k.clone(), self.decifra(id, v.clone()))).collect())),
            o => o,
        }
    }

    fn pacote(&self, n: u32) -> Option<Pacote> {
        if let Some(p) = self.pacotes.borrow().get(&n) {
            return Some(p.clone());
        }
        // Um object stream nunca está dentro de outro.
        let Some(Entrada::Em(p)) = self.xref.borrow().get(&n).copied() else { return None };
        let (num, o) = self.objeto_em(p, true)?;
        if num != n {
            return None;
        }
        let f = o.fluxo()?;
        let v = self.dados(f)?;
        let quantos = usize::try_from(self.pega(&f.dic, b"N").int()?).ok()?;
        let primeiro = usize::try_from(self.pega(&f.dic, b"First").int()?).ok()?;
        let mut l = Lex::novo(&v, 0);
        let mut t = vec![];
        for _ in 0..quantos {
            let (Tok::Valor(Obj::Int(k)), Tok::Valor(Obj::Int(d))) = (l.tok(), l.tok()) else { break };
            let (Ok(k), Ok(d)) = (u32::try_from(k), usize::try_from(d)) else { break };
            t.push((k, primeiro.checked_add(d)?));
        }
        let bytes = v.len() + t.len() * 16;
        let p: Pacote = Rc::new((v, t));
        if self.pacotes_bytes.get() + bytes > 64 << 20 {
            self.pacotes.borrow_mut().clear();
            self.pacotes_bytes.set(0);
        }
        self.pacotes_bytes.set(self.pacotes_bytes.get() + bytes);
        self.pacotes.borrow_mut().insert(n, p.clone());
        Some(p)
    }

    pub fn objeto(&self, n: u32) -> Obj {
        if let Some(o) = self.cache.borrow().get(&n) {
            return o.clone();
        }
        if self.lendo.borrow().len() > 64 || !self.lendo.borrow_mut().insert(n) {
            return Obj::Nulo;
        }
        let e = self.xref.borrow().get(&n).copied();
        let o = match e {
            Some(Entrada::Em(p)) => self.objeto_em(p, true).filter(|(k, _)| *k == n).map(|(_, o)| o),
            Some(Entrada::Dentro(s, i)) => self.pacote(s).and_then(|p| {
                let (_, onde) = p.1.get(i as usize).filter(|(k, _)| *k == n).or_else(|| p.1.iter().find(|(k, _)| *k == n))?;
                Lex::novo(&p.0, *onde).obj(true)
            }),
            _ => Some(Obj::Nulo),
        };
        self.lendo.borrow_mut().remove(&n);
        let mut c = self.cache.borrow_mut();
        if c.len() > 60_000 {
            c.clear();
        }
        let o = o.unwrap_or_default();
        c.insert(n, o.clone());
        o
    }

    /// Segue as referências.
    pub fn r(&self, o: &Obj) -> Obj {
        let mut o = o.clone();
        for _ in 0..16 {
            match o {
                Obj::Ref(n, _) => o = self.objeto(n),
                _ => return o,
            }
        }
        Obj::Nulo
    }
    pub fn pega(&self, d: &Dic, k: &[u8]) -> Obj {
        d.get(k).map_or(Obj::Nulo, |o| self.r(o))
    }
    /// O dicionário nesta chave.
    pub fn pega_dic(&self, d: &Dic, k: &[u8]) -> Option<Rc<Dic>> {
        como_dic(self.pega(d, k))
    }
    /// Lista de números, já resolvida.
    pub fn numeros(&self, o: &Obj) -> Vec<f64> {
        self.r(o).arr().map(|a| a.iter().take(64).map(|n| self.r(n).num().unwrap_or(0.)).collect()).unwrap_or_default()
    }

    /// Os bytes de um stream, decifrados e abertos.
    pub fn dados(&self, f: &Fluxo) -> Option<Vec<u8>> {
        self.abre_fluxo(f, true)
    }
    fn abre_fluxo(&self, f: &Fluxo, decifra: bool) -> Option<Vec<u8>> {
        let cru = self.b().get(f.ini..f.fim)?;
        if cru.len() > LIMITE {
            return None;
        }
        let lista = |o: Obj| match o {
            Obj::Arr(a) => a.iter().take(16).map(|o| self.r(o)).collect(),
            Obj::Nulo => vec![],
            o => vec![o],
        };
        let k = |a: &[u8], b: &[u8]| {
            let v = self.pega(&f.dic, a);
            if matches!(v, Obj::Nulo) { self.pega(&f.dic, b) } else { v }
        };
        let filtros = lista(k(b"Filter", b"F"));
        let params = lista(k(b"DecodeParms", b"DP"));
        let mut v = match &self.cripto {
            Some(c) if decifra => {
                let tipo = self.pega(&f.dic, b"Type");
                let livre = tipo.nome() == Some(b"XRef") || (tipo.nome() == Some(b"Metadata") && !c.metadados) || filtros.first().and_then(Obj::nome) == Some(b"Crypt");
                if livre { cru.to_vec() } else { c.fluxo(f.id, cru) }
            }
            _ => cru.to_vec(),
        };
        for (i, n) in filtros.iter().enumerate() {
            let p = params.get(i).and_then(Obj::dic).map_or_else(Params::default, |d| Params::de(|k| self.pega(d, k)));
            v = filtro::aplica(n.nome()?, v, &p)?;
        }
        Some(v)
    }

    // ------------------------------------------------------------ senha

    fn destranca(&mut self, senha: &str) -> Result<(), Erro> {
        let t = self.trailer.borrow().clone();
        let Some(e) = self.pega_dic(&t, b"Encrypt") else { return Ok(()) };
        let id = self.pega(&t, b"ID").arr().and_then(|a| a.first().map(|o| self.r(o))).and_then(|o| o.texto().map(|s| s.to_vec())).unwrap_or_default();
        let c = cripto::abre(&e, &|d, k| self.pega(d, k), &id, senha);
        match c {
            Ok(c) => self.cripto = Some(c),
            Err(Falha::Senha) => return Err(Erro::Senha),
            Err(Falha::Desconhecida) => return ruim("Este tipo de proteção não é conhecido, então a busca e a cópia não estão disponíveis."),
        }
        // O que foi lido antes ainda estava cifrado.
        self.limpa();
        Ok(())
    }

    /// O mesmo documento sem a cifra, só na memória, para quando o Windows não sabe abrir este tipo
    /// de proteção. Só existe depois de a senha certa ter aberto o documento; as restrições do
    /// arquivo continuam em `cripto.permissoes`.
    pub fn sem_cifra(&self) -> Option<Vec<u8>> {
        let c = self.cripto.as_ref()?;
        let mut ids: Vec<u32> = self.xref.borrow().iter().filter(|(_, e)| !matches!(e, Entrada::Livre)).map(|(n, _)| *n).collect();
        ids.sort_unstable();
        let mut v = format!("%PDF-{}\n%\u{e9}\u{e9}\n", self.versao()).into_bytes();
        let mut onde = vec![];
        for n in ids {
            let o = self.objeto(n);
            let tipo = o.fluxo().map(|f| self.pega(&f.dic, b"Type"));
            let tipo = tipo.as_ref().and_then(Obj::nome);
            if matches!(tipo, Some(b"XRef" | b"ObjStm")) || matches!(o, Obj::Nulo) {
                continue;
            }
            onde.push((n, v.len()));
            v.extend(format!("{n} 0 obj\n").bytes());
            if let Obj::Fluxo(f) = &o {
                let cru = self.b().get(f.ini..f.fim)?;
                let primeiro = match self.pega(&f.dic, b"Filter") {
                    Obj::Arr(a) => a.first().map_or(Obj::Nulo, |o| self.r(o)),
                    o => o,
                };
                let livre = (tipo == Some(b"Metadata") && !c.metadados) || primeiro.nome() == Some(b"Crypt");
                let dados = if livre { cru.to_vec() } else { c.fluxo(f.id, cru) };
                let mut d = f.dic.clone();
                d.insert(b"Length".to_vec(), Obj::Int(dados.len() as i64));
                escreve(&Obj::Dic(Rc::new(d)), &mut v);
                v.extend(b"\nstream\n");
                v.extend(dados);
                v.extend(b"\nendstream");
            } else {
                escreve(&o, &mut v);
            }
            v.extend(b"\nendobj\n");
        }
        let xref = v.len();
        v.extend(b"xref\n0 1\n0000000000 65535 f \n");
        for g in onde.chunk_by(|a, b| a.0 + 1 == b.0) {
            v.extend(format!("{} {}\n", g[0].0, g.len()).bytes());
            for (_, p) in g {
                v.extend(format!("{p:010} 00000 n \n").bytes());
            }
        }
        let mut t = Dic::new();
        for k in [&b"Root"[..], b"Info", b"ID"] {
            if let Some(o) = self.trailer.borrow().get(k) {
                t.insert(k.to_vec(), o.clone());
            }
        }
        t.insert(b"Size".to_vec(), Obj::Int(onde.last()?.0 as i64 + 1));
        v.extend(b"trailer\n");
        escreve(&Obj::Dic(Rc::new(t)), &mut v);
        v.extend(format!("\nstartxref\n{xref}\n%%EOF\n").bytes());
        Some(v)
    }

    // ------------------------------------------------------------ páginas

    pub fn catalogo(&self) -> Option<Rc<Dic>> {
        let t = self.trailer.borrow().clone();
        self.pega_dic(&t, b"Root")
    }

    fn acha_paginas(&mut self) {
        let Some(raiz) = self.catalogo() else { return };
        let mut v = vec![];
        let mut vistos = HashSet::new();
        // (nó, recursos, caixa inteira, recorte, giro, profundidade)
        type Heranca = (Obj, Obj, Obj, i64);
        let mut pilha: Vec<(Obj, Heranca, usize)> = vec![(raiz.get(&b"Pages"[..]).cloned().unwrap_or_default(), Default::default(), 0)];
        let mut passos = 0;
        while let Some((o, (mut rec, mut media, mut corte, mut giro), fundo)) = pilha.pop() {
            passos += 1;
            if passos > 4 * MAX_PAGINAS || v.len() >= MAX_PAGINAS || fundo > 64 {
                break;
            }
            let id = if let Obj::Ref(n, _) = o { n } else { 0 };
            if id != 0 && !vistos.insert(id) {
                continue;
            }
            let Some(d) = como_dic(self.r(&o)) else { continue };
            let nova = |k: &[u8], v: &mut Obj| {
                if let Some(o) = d.get(k) {
                    *v = o.clone();
                }
            };
            nova(b"Resources", &mut rec);
            nova(b"MediaBox", &mut media);
            nova(b"CropBox", &mut corte);
            if let Some(g) = self.pega(&d, b"Rotate").int() {
                giro = g;
            }
            let filhos = self.pega(&d, b"Kids");
            match filhos.arr() {
                Some(f) if self.pega(&d, b"Type").nome() != Some(b"Page") => {
                    if pilha.len() + f.len() > 4 * MAX_PAGINAS {
                        break;
                    }
                    pilha.extend(f.iter().rev().map(|f| (f.clone(), (rec.clone(), media.clone(), corte.clone(), giro), fundo + 1)));
                }
                _ => v.push(self.monta(id, d, rec, &media, &corte, giro)),
            }
        }
        self.pags = v;
    }

    fn monta(&self, id: u32, dic: Rc<Dic>, recursos: Obj, media: &Obj, corte: &Obj, giro: i64) -> Pag {
        let caixa = |o: &Obj| {
            let v = self.numeros(o);
            let [a, b, c, d] = v[..] else { return None };
            let r = [a.min(c), b.min(d), a.max(c), b.max(d)];
            (r.iter().all(|x| x.abs() < 1e7) && r[2] - r[0] > 0.1 && r[3] - r[1] > 0.1).then_some(r)
        };
        let m = caixa(media).unwrap_or([0., 0., 612., 792.]);
        let c = caixa(corte).map(|c| [c[0].max(m[0]), c[1].max(m[1]), c[2].min(m[2]), c[3].min(m[3])]);
        let caixa = c.filter(|c| c[2] - c[0] > 0.1 && c[3] - c[1] > 0.1).unwrap_or(m);
        Pag { id, dic, recursos, caixa, giro: (giro.rem_euclid(360) / 90) as i32 }
    }

    /// Sem árvore: qualquer objeto que seja uma página, na ordem dos números.
    fn paginas_soltas(&mut self) {
        let mut ids: Vec<u32> = self.xref.borrow().keys().copied().collect();
        ids.sort_unstable();
        let mut v = vec![];
        for n in ids {
            let Some(d) = como_dic(self.objeto(n)) else { continue };
            if self.pega(&d, b"Type").nome() == Some(b"Page") && v.len() < MAX_PAGINAS {
                let k = |k: &[u8]| d.get(k).cloned().unwrap_or_default();
                let giro = self.pega(&d, b"Rotate").int().unwrap_or(0);
                v.push(self.monta(n, d.clone(), k(b"Resources"), &k(b"MediaBox"), &k(b"CropBox"), giro));
            }
        }
        self.pags = v;
    }

    pub fn indice_da_pagina(&self, id: u32) -> Option<usize> {
        self.por_id.get(&id).copied()
    }
}

/// Um objeto na escrita do PDF. As gerações viram todas 0.
fn escreve(o: &Obj, v: &mut Vec<u8>) {
    let nome = |n: &[u8], v: &mut Vec<u8>| {
        v.push(b'/');
        for &c in n {
            if c.is_ascii_graphic() && !delimita(c) && c != b'#' {
                v.push(c);
            } else {
                v.extend(format!("#{c:02X}").bytes());
            }
        }
    };
    match o {
        Obj::Nulo => v.extend(b"null"),
        Obj::Bool(b) => v.extend(b.to_string().bytes()),
        Obj::Int(i) => v.extend(i.to_string().bytes()),
        Obj::Real(r) => v.extend(if r.is_finite() { r.to_string() } else { "0".into() }.bytes()),
        Obj::Str(s) => {
            v.push(b'<');
            for c in s.iter() {
                v.extend(format!("{c:02X}").bytes());
            }
            v.push(b'>');
        }
        Obj::Nome(n) => nome(n, v),
        Obj::Arr(a) => {
            v.push(b'[');
            for o in a.iter() {
                escreve(o, v);
                v.push(b' ');
            }
            v.push(b']');
        }
        Obj::Dic(d) => {
            v.extend(b"<<");
            for (k, o) in d.iter() {
                nome(k, v);
                v.push(b' ');
                escreve(o, v);
            }
            v.extend(b">>");
        }
        // Fluxo é sempre objeto solto, nunca dentro de outro.
        Obj::Fluxo(_) => v.extend(b"null"),
        Obj::Ref(n, _) => v.extend(format!("{n} 0 R").bytes()),
    }
}

pub fn como_dic(o: Obj) -> Option<Rc<Dic>> {
    match o {
        Obj::Dic(d) => Some(d),
        Obj::Fluxo(f) => Some(Rc::new(f.dic.clone())),
        _ => None,
    }
}

impl Lex<'_> {
    /// Põe o cursor logo depois de `stream` e da quebra de linha que vem com ele.
    fn pula_ate_stream(&mut self, de: usize) {
        self.p = de;
        self.pula();
        self.p = (self.p + 6).min(self.b.len());
        // Alguns escrevem espaços antes da quebra.
        let mut q = self.p;
        while self.b.get(q) == Some(&b' ') {
            q += 1;
        }
        if matches!(self.b.get(q), Some(10 | 13)) {
            self.p = q;
        }
        if self.b.get(self.p) == Some(&13) {
            self.p += 1;
        }
        if self.b.get(self.p) == Some(&10) {
            self.p += 1;
        }
    }
}
