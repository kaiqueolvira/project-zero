//! A galeria na tela: varredura em segundo plano, grade virtualizada, seleção e miniaturas.

use crate::biblioteca::{Conteudo, Grupo, Indice, Item, Leiaute, Lido, Ordem, Secao, Selecao, Tipo, Vista, distribui, le_dados, organiza, varre};
use crate::janela::{Janela, NoMenu, acerta, item, modelo, na_ui, no_fundo};
use crate::minis::{LADO_DISCO, Memoria, Oficina, Pedido};
use crate::{App, Celula, Est, PastaUi, Titulo, arq, icones as ic, sistema};
use slint::platform::Key;
use slint::{ComponentHandle, Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Miniaturas na memória: além disso, saem as que não aparecem há mais tempo.
const MAX_MEMORIA: usize = 96 << 20;
const LADOS: [f32; 3] = [110., 160., 240.];

pub struct Galeria {
    pub itens: Vec<Item>,
    pub sel: Selecao,
    pub vista: Vista,
    pub oficina: Oficina,
    pub mem: Memoria<Image>,
    pub lei: Leiaute,
    secoes: Vec<Secao>,
    /// Posição na tela do item com foco do teclado.
    foco: Option<usize>,
    pub pagina: i32,
    grade: (f32, f32),
    /// Trecho (y) para o qual as células já existem.
    pronto: (f32, f32),
    celulas: Rc<VecModel<Celula>>,
    titulos: Rc<VecModel<Titulo>>,
    vez: Arc<AtomicU64>,
    varrendo: bool,
    conta: HashMap<PathBuf, usize>,
}

impl Galeria {
    pub fn nova(vista: Vista, oficina: Oficina) -> Galeria {
        Galeria {
            itens: vec![],
            sel: Selecao::default(),
            vista,
            oficina,
            mem: Memoria::nova(MAX_MEMORIA),
            lei: Leiaute { linhas: vec![], altura: 0., ordem: vec![] },
            secoes: vec![],
            foco: None,
            pagina: 0,
            grade: (800., 600.),
            pronto: (0., 0.),
            celulas: Rc::default(),
            titulos: Rc::default(),
            vez: Arc::default(),
            varrendo: false,
            conta: HashMap::new(),
        }
    }
    pub fn vazia(&self) -> bool {
        self.lei.ordem.is_empty()
    }
    /// A grade está na tela? (Nas páginas Pastas e Tema os comandos de foto não valem.)
    fn na_grade(&self) -> bool {
        !matches!(self.pagina, 2 | 3)
    }
    fn com_foco(&self) -> Option<&Item> {
        self.itens.get(*self.lei.ordem.get(self.foco?)? as usize)
    }
    /// Os marcados, na ordem da tela, ou o que tem o foco.
    pub fn alvos(&self) -> Vec<PathBuf> {
        if !self.na_grade() {
            return vec![];
        }
        if self.sel.itens.is_empty() {
            return self.com_foco().map(|i| i.caminho.to_path_buf()).into_iter().collect();
        }
        self.lei.ordem.iter().map(|k| &self.itens[*k as usize].caminho).filter(|c| self.sel.itens.contains(*c)).map(|c| c.to_path_buf()).collect()
    }
    /// A lista na ordem da tela, para o visualizador passar de uma para outra.
    pub fn lista(&self) -> Vec<Item> {
        self.lei.ordem.iter().map(|k| self.itens[*k as usize].clone()).collect()
    }
    fn leiaute(&mut self, lado: f32, rio: bool) {
        self.lei = distribui(&self.secoes, &self.itens, self.grade.0, lado, rio);
    }
    /// Primeira foto visível e quanto dela já passou, para a tela não pular quando a lista muda.
    fn marco(&self, topo: f32) -> Option<(Arc<Path>, f32)> {
        if topo < 8. {
            return None;
        }
        self.lei.linhas[self.lei.visiveis(topo, topo + self.grade.1)].iter().find_map(|l| match &l.c {
            Conteudo::Fotos(v) if l.y + l.h > topo => Some((self.itens[v.first()?.item as usize].caminho.clone(), topo - l.y)),
            _ => None,
        })
    }
    fn onde(&self, (p, d): &(Arc<Path>, f32)) -> Option<f32> {
        self.lei.linhas.iter().find_map(|l| match &l.c {
            Conteudo::Fotos(v) if v.iter().any(|c| self.itens[c.item as usize].caminho == *p) => Some(l.y + d.min(l.h)),
            _ => None,
        })
    }
}

/// Coloca as células novas nas mesmas vagas das que continuam: assim só muda o que saiu da tela.
fn encaixa(m: &VecModel<Celula>, novas: Vec<Celula>) {
    let mut novas: HashMap<i32, Celula> = novas.into_iter().map(|c| (c.item, c)).collect();
    let mut livres = vec![];
    for i in 0..m.row_count() {
        let Some(v) = m.row_data(i) else { continue };
        match novas.remove(&v.item) {
            Some(c) if c != v => m.set_row_data(i, c),
            Some(_) => {}
            None => livres.push(i),
        }
    }
    let mut livres = livres.into_iter();
    let mut resto = novas.into_values();
    for c in resto.by_ref() {
        match livres.next() {
            Some(i) => m.set_row_data(i, c),
            None => m.push(c),
        }
    }
    livres.rev().for_each(|i| {
        m.remove(i);
    });
}

impl Janela {
    pub fn liga_galeria(&self, ui: &App) {
        let g = ui.global::<Est>();
        {
            let s = self.st.borrow();
            g.set_celulas(ModelRc::from(s.g.celulas.clone()));
            g.set_titulos(ModelRc::from(s.g.titulos.clone()));
        }
        let j = self.clone();
        g.on_navegar(move |n| j.navega(n));
        let j = self.clone();
        g.on_tira_pasta(move |i| {
            {
                let mut s = j.st.borrow_mut();
                if i < 0 || i as usize >= s.prefs.pastas.len() {
                    return;
                }
                s.prefs.pastas.remove(i as usize);
            }
            j.grava_prefs();
            j.mostra_pastas();
            j.varre();
        });
        let j = self.clone();
        g.on_buscar(move |t| {
            {
                let mut s = j.st.borrow_mut();
                if s.g.vista.busca == t.as_str() {
                    return;
                }
                s.g.vista.busca = t.into();
            }
            j.reorganiza(false);
        });
        let j = self.clone();
        g.on_grade(move |w, h| j.tamanho_grade(w, h));
        let j = self.clone();
        g.on_rolou(move || j.mostra_grade(false));
        let j = self.clone();
        g.on_clicou(move |i, ctrl, shift| {
            let marcando = !j.st.borrow().g.sel.itens.is_empty();
            if ctrl || shift || marcando { j.marca(i, shift) } else { j.abre_da_galeria(i) }
        });
        let j = self.clone();
        g.on_marcou(move |i, shift| j.marca(i, shift));
        let j = self.clone();
        g.on_marcou_secao(move |l| {
            {
                let mut s = j.st.borrow_mut();
                let g = &mut s.g;
                let Some(Conteudo::Titulo { itens, .. }) = g.lei.linhas.get(l as usize).map(|l| &l.c) else { return };
                let v: Vec<Arc<Path>> = g.lei.ordem[itens.start as usize..itens.end as usize].iter().map(|k| g.itens[*k as usize].caminho.clone()).collect();
                if v.iter().all(|p| g.sel.itens.contains(p)) {
                    v.iter().for_each(|p| {
                        g.sel.itens.remove(p);
                    });
                } else {
                    g.sel.itens.extend(v);
                }
            }
            j.mostra_grade(true);
        });
        let j = self.clone();
        g.on_direito(move |i, x, y| j.menu_da_foto(i, x, y));
    }

    // ------------------------------------------------------------ pastas e varredura

    pub fn mostra_pastas(&self) {
        let s = self.st.borrow();
        let v = s
            .prefs
            .pastas
            .iter()
            .map(|p| PastaUi {
                nome: p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned()).into(),
                caminho: p.display().to_string().into(),
                n: s.g.conta.get(p).map(|n| n.to_string()).unwrap_or_default().into(),
            })
            .collect();
        self.est(|g| g.set_pastas(modelo(v)));
    }
    pub fn poe_pasta(&self, p: &Path) {
        let nova = self.st.borrow_mut().prefs.poe_pasta(p);
        if !nova {
            return self.atencao("Essa pasta já está na galeria", &p.display().to_string());
        }
        self.grava_prefs();
        self.mostra_pastas();
        if self.st.borrow().g.pagina != 2 {
            self.navega(0);
        }
        self.varre();
    }
    fn navega(&self, n: i32) {
        {
            let mut s = self.st.borrow_mut();
            let s = &mut *s;
            let pasta = usize::try_from(n - 10).ok().and_then(|i| s.prefs.pastas.get(i)).cloned();
            s.g.pagina = if n >= 10 && pasta.is_none() { 0 } else { n };
            s.g.vista.favoritos = n == 1;
            s.g.sel.limpa();
            s.g.foco = None;
            let titulo = match (&pasta, s.g.pagina) {
                (Some(p), _) => arq::nome(p),
                (_, 1) => "Favoritos".into(),
                (_, 2) => "Pastas".into(),
                (_, 3) => "Tema".into(),
                _ => "Galeria".into(),
            };
            s.g.vista.pasta = pasta;
            let pagina = s.g.pagina;
            self.est(|g| {
                g.set_pagina(pagina);
                g.set_titulo(titulo.into());
            });
        }
        self.reorganiza(false);
        self.foca();
    }

    /// Lê de novo as pastas escolhidas. Primeiro aparece a lista; as datas e proporções que faltam
    /// chegam aos poucos.
    pub fn varre(&self) {
        let (pastas, vez, eu, indice) = {
            let mut s = self.st.borrow_mut();
            let eu = s.g.vez.fetch_add(1, Ordering::SeqCst) + 1;
            s.g.varrendo = !s.prefs.pastas.is_empty();
            (s.prefs.pastas.clone(), s.g.vez.clone(), eu, s.indice.clone())
        };
        if pastas.is_empty() {
            self.st.borrow_mut().g.conta.clear();
            return self.chegou_lista(vec![], HashMap::new());
        }
        self.est(|g| g.set_andamento("Procurando fotos…".into()));
        self.reorganiza(true);
        no_fundo(move || {
            // Só esta espera a vez: com o computador ocupado, o que está na tela vem antes.
            sistema::em_segundo_plano();
            let vale = || vez.load(Ordering::SeqCst) == eu;
            let mut ultimo = Instant::now();
            let mut itens = varre(&pastas, true, |n| {
                if ultimo.elapsed() > Duration::from_millis(400) {
                    ultimo = Instant::now();
                    na_ui(move |j| j.est(|g| g.set_andamento(format!("{n} encontradas…").into())));
                }
                vale()
            });
            if !vale() {
                return;
            }
            let arquivo = fluent::data_dir("fotos").join("indice.json");
            let falta: Vec<Item> = {
                let mut t = indice.lock().unwrap_or_else(|e| e.into_inner());
                let t = t.get_or_insert_with(|| Indice::le(&arquivo));
                t.enxuga(&itens);
                itens.iter_mut().filter_map(|i| (!t.completa(i)).then(|| i.clone())).collect()
            };
            let conta = pastas.iter().map(|p| (p.clone(), itens.iter().filter(|i| i.caminho.starts_with(p)).count())).collect();
            let total = falta.len();
            na_ui(move |j| {
                if j.st.borrow().g.vez.load(Ordering::SeqCst) == eu {
                    j.chegou_lista(itens, conta);
                    if total > 0 {
                        j.est(|g| g.set_andamento(format!("Lendo datas: 0 de {total}").into()));
                    }
                }
            });
            if total == 0 {
                return;
            }
            let (mut lote, mut ultimo) = (vec![], Instant::now());
            for (n, i) in falta.iter().enumerate() {
                if !vale() {
                    return;
                }
                let l = le_dados(i);
                if let Some(t) = indice.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                    t.poe(i, l.clone());
                }
                lote.push((i.caminho.clone(), l));
                if ultimo.elapsed() > Duration::from_millis(1500) || n + 1 == total {
                    ultimo = Instant::now();
                    let v = std::mem::take(&mut lote);
                    let fim = n + 1 == total;
                    na_ui(move |j| {
                        if j.st.borrow().g.vez.load(Ordering::SeqCst) == eu {
                            j.chegaram_dados(v);
                            j.est(|g| g.set_andamento(if fim { "".into() } else { format!("Lendo datas: {} de {total}", n + 1).into() }));
                        }
                    });
                }
            }
            if let Some(t) = indice.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
                t.grava(&arquivo);
            }
        });
    }
    fn chegou_lista(&self, itens: Vec<Item>, conta: HashMap<PathBuf, usize>) {
        {
            let mut s = self.st.borrow_mut();
            let g = &mut s.g;
            g.varrendo = false;
            if !g.sel.itens.is_empty() {
                let v: HashSet<&Arc<Path>> = itens.iter().map(|i| &i.caminho).collect();
                g.sel.itens.retain(|p| v.contains(p));
            }
            g.itens = itens;
            g.conta = conta;
        }
        self.est(|g| g.set_andamento("".into()));
        self.mostra_pastas();
        self.reorganiza(true);
    }
    fn chegaram_dados(&self, v: Vec<(Arc<Path>, Lido)>) {
        let v: HashMap<Arc<Path>, Lido> = v.into_iter().collect();
        for i in self.st.borrow_mut().g.itens.iter_mut() {
            if let Some(l) = v.get(&i.caminho) {
                crate::biblioteca::aplica(i, l);
            }
        }
        self.reorganiza(true);
    }
    /// Um arquivo foi gravado pelo app: entra na galeria (se for de uma pasta escolhida) ou é
    /// atualizado nela.
    pub fn gravou(&self, p: &Path) {
        let Some(mut i) = Item::de(p) else { return };
        let lido = le_dados(&i);
        crate::biblioteca::aplica(&mut i, &lido);
        {
            let mut s = self.st.borrow_mut();
            let s = &mut *s;
            if let Some(v) = s.v.lista.iter_mut().find(|v| arq::mesmo(&v.caminho, p)) {
                *v = Item { caminho: v.caminho.clone(), ..i.clone() };
            }
            match s.g.itens.iter_mut().find(|v| arq::mesmo(&v.caminho, p)) {
                Some(v) => *v = Item { caminho: v.caminho.clone(), ..i },
                None if s.prefs.pastas.iter().any(|d| p.starts_with(d)) => {
                    for (d, n) in s.g.conta.iter_mut() {
                        *n += p.starts_with(d) as usize;
                    }
                    s.g.itens.push(i);
                }
                None => {}
            }
        }
        self.mostra_pastas();
        self.reorganiza(true);
    }

    // ------------------------------------------------------------ grade

    /// Refaz filtro, ordem e grupos. `mantem` deixa a tela no mesmo lugar.
    pub fn reorganiza(&self, mantem: bool) {
        let topo = self.ui().map_or(0., |u| -u.global::<Est>().get_rolagem());
        let y = {
            let mut s = self.st.borrow_mut();
            let s = &mut *s;
            let marco = if mantem { s.g.marco(topo) } else { None };
            let foco = if mantem { s.g.com_foco().map(|i| i.caminho.clone()) } else { None };
            // Índices antigos não valem mais: a lista pode ter encolhido.
            s.g.secoes = organiza(&s.g.itens, &s.g.vista, &s.prefs.favoritos);
            s.g.leiaute(LADOS[s.prefs.tamanho.clamp(0, 2) as usize], s.prefs.rio);
            s.g.foco = foco.and_then(|f| s.g.lei.ordem.iter().position(|k| s.g.itens[*k as usize].caminho == f));
            let vazia = if !s.g.lei.ordem.is_empty() {
                0
            } else if s.prefs.pastas.is_empty() {
                1
            } else if s.g.varrendo && s.g.itens.is_empty() {
                2
            } else if !s.g.vista.busca.trim().is_empty() {
                4
            } else if s.g.vista.favoritos {
                5
            } else {
                3
            };
            let (n, bytes) = s.g.lei.ordem.iter().map(|k| &s.g.itens[*k as usize]).fold((0usize, 0u64), |(n, b), i| (n + 1, b + i.tamanho));
            let altura = s.g.lei.altura;
            self.est(|g| {
                g.set_vazia(vazia);
                g.set_altura(altura);
                g.set_resumo(if n == 0 { "".into() } else { format!("{n} {} · {}", if n == 1 { "item" } else { "itens" }, arq::tamanho_txt(bytes)).into() });
            });
            marco.and_then(|m| s.g.onde(&m)).unwrap_or(if mantem { topo } else { 0. })
        };
        self.rola(y);
        self.mostra_grade(true);
    }
    fn rola(&self, y: f32) {
        let (max, alt) = {
            let s = self.st.borrow();
            ((s.g.lei.altura + 12. - s.g.grade.1).max(0.), s.g.grade.1)
        };
        if alt > 0. {
            self.est(|g| g.set_rolagem(-y.clamp(0., max)));
        }
    }
    fn tamanho_grade(&self, w: f32, h: f32) {
        if w < 40. || h < 1. {
            return;
        }
        let topo = self.ui().map_or(0., |u| -u.global::<Est>().get_rolagem());
        let y = {
            let mut s = self.st.borrow_mut();
            let s = &mut *s;
            if s.g.grade == (w, h) {
                return;
            }
            let marco = s.g.marco(topo);
            let muda = s.g.grade.0 != w;
            s.g.grade = (w, h);
            if muda {
                s.g.leiaute(LADOS[s.prefs.tamanho.clamp(0, 2) as usize], s.prefs.rio);
            }
            let altura = s.g.lei.altura;
            self.est(|g| g.set_altura(altura));
            marco.and_then(|m| s.g.onde(&m)).unwrap_or(topo)
        };
        self.rola(y);
        self.mostra_grade(true);
    }
    /// Lado em px das miniaturas pedidas, igual para todas: assim a memória serve a grade e a tira.
    pub fn lado_mini(&self) -> i32 {
        let t = LADOS[self.st.borrow().prefs.tamanho.clamp(0, 2) as usize];
        ((t * 1.6 * self.escala()).round() as i32).clamp(96, LADO_DISCO)
    }
    pub fn pedido(i: &Item, lado: i32) -> Pedido {
        Pedido { caminho: i.caminho.clone(), mudou: i.mudou, tamanho: i.tamanho, lado }
    }

    /// Cria as células perto da tela e pede as miniaturas que faltam. Sem `tudo`, só trabalha
    /// quando a rolagem sai do trecho que já está pronto.
    pub fn mostra_grade(&self, tudo: bool) {
        let Some(ui) = self.ui() else { return };
        let est = ui.global::<Est>();
        let topo = -est.get_rolagem();
        let lado = self.lado_mini();
        let mut s = self.st.borrow_mut();
        let s = &mut *s;
        let fav = &s.prefs.favoritos;
        let g = &mut s.g;
        let alt = g.grade.1;
        if !tudo && topo >= g.pronto.0 && topo + alt <= g.pronto.1 {
            return;
        }
        let folga = (alt * 0.6).max(300.);
        g.pronto = (topo - folga, topo + alt + folga);
        let foco = g.foco.and_then(|f| g.lei.ordem.get(f)).copied();
        let (mut cel, mut tit) = (vec![], vec![]);
        // Pedidos: primeiro o que aparece, depois a folga.
        let (mut ja, mut depois) = (vec![], vec![]);
        for n in g.lei.visiveis(g.pronto.0, g.pronto.1) {
            let l = &g.lei.linhas[n];
            match &l.c {
                Conteudo::Titulo { texto, itens } => {
                    let v = &g.lei.ordem[itens.start as usize..itens.end as usize];
                    let marcado = !g.sel.itens.is_empty() && v.iter().all(|k| g.sel.itens.contains(&g.itens[*k as usize].caminho));
                    tit.push(Titulo { y: l.y, texto: texto.into(), n: v.len() as i32, marcado, secao: n as i32 });
                }
                Conteudo::Fotos(v) => {
                    for c in v {
                        let i = &g.itens[c.item as usize];
                        let p = Janela::pedido(i, lado);
                        let m = if i.na_nuvem { Some(None) } else { g.mem.pega(&p) };
                        if m.is_none() {
                            if l.y + l.h > topo && l.y < topo + alt { &mut ja } else { &mut depois }.push(p);
                        }
                        let foto = m.clone().flatten();
                        cel.push(Celula {
                            x: c.x,
                            y: l.y,
                            w: c.w,
                            h: l.h,
                            item: c.item as i32,
                            tem: foto.is_some(),
                            foto: foto.unwrap_or_default(),
                            falhou: matches!(m, Some(None)) && !i.na_nuvem,
                            video: i.video,
                            nuvem: i.na_nuvem,
                            fav: fav.contains(&*i.caminho),
                            marcada: g.sel.itens.contains(&i.caminho),
                            foco: foco == Some(c.item),
                            nome: i.nome().into(),
                        });
                    }
                }
            }
        }
        ja.append(&mut depois);
        if est.get_tela() == 0 {
            g.oficina.pede(ja);
        }
        let n = g.sel.itens.len();
        let texto = if n == 0 {
            String::new()
        } else {
            let b: u64 = g.itens.iter().filter(|i| g.sel.itens.contains(&i.caminho)).map(|i| i.tamanho).sum();
            format!("{n} {} · {}", if n == 1 { "selecionada" } else { "selecionadas" }, arq::tamanho_txt(b))
        };
        let (celulas, titulos) = (g.celulas.clone(), g.titulos.clone());
        encaixa(&celulas, cel);
        acerta(&titulos, tit);
        est.set_n_marcadas(n as i32);
        est.set_t_marcadas(texto.into());
    }

    pub fn chegou_mini(&self, p: Pedido, b: Option<SharedPixelBuffer<Rgba8Pixel>>) {
        let bytes = b.as_ref().map_or(64, |b| (b.width() * b.height() * 4) as usize);
        let foto = b.map(Image::from_rgba8);
        let mut s = self.st.borrow_mut();
        let g = &mut s.g;
        let m = g.celulas.clone();
        let achou = (0..m.row_count()).find_map(|n| {
            let c = m.row_data(n)?;
            let i = g.itens.get(c.item as usize)?;
            (i.caminho == p.caminho && i.mudou == p.mudou).then_some((n, c))
        });
        g.mem.poe(p.clone(), foto.clone(), bytes);
        if let Some((n, mut c)) = achou {
            c.tem = foto.is_some();
            c.falhou = foto.is_none();
            c.foto = foto.clone().unwrap_or_default();
            m.set_row_data(n, c);
        }
        s.v.chegou_mini(&p, foto);
    }

    // ------------------------------------------------------------ seleção e abrir

    fn marca(&self, i: i32, shift: bool) {
        {
            let mut s = self.st.borrow_mut();
            let g = &mut s.g;
            let Some(c) = g.itens.get(i as usize).map(|i| i.caminho.clone()) else { return };
            if shift {
                let ordem: Vec<Arc<Path>> = g.lei.ordem.iter().map(|k| g.itens[*k as usize].caminho.clone()).collect();
                g.sel.faixa(&ordem, &c);
            } else {
                g.sel.alterna(&c);
            }
            g.foco = g.lei.ordem.iter().position(|k| *k == i as u32);
        }
        self.mostra_grade(true);
        self.foca();
    }
    fn abre_da_galeria(&self, i: i32) {
        let (lista, pos) = {
            let mut s = self.st.borrow_mut();
            let pos = s.g.lei.ordem.iter().position(|k| *k == i as u32);
            s.g.foco = pos;
            (s.g.lista(), pos)
        };
        let Some(pos) = pos else { return };
        self.mostra_grade(true);
        if lista[pos].video { self.toca(&lista[pos].caminho) } else { self.abre_lista(lista, pos) }
    }
    /// Vídeo: abre no Media Player.
    pub fn toca(&self, p: &Path) {
        match sistema::abre_video(p) {
            Ok(onde) => self.ok("Abrindo o vídeo", &format!("{} no {onde}", arq::nome(p))),
            Err(e) => self.erro("Não deu para abrir o vídeo", &e),
        }
    }
    fn menu_da_foto(&self, i: i32, x: f32, y: f32) {
        let v = {
            let mut s = self.st.borrow_mut();
            let s = &mut *s;
            let Some(it) = s.g.itens.get(i as usize).cloned() else { return };
            // Fora da seleção, o clique vale só para esta foto.
            if !s.g.sel.itens.contains(&it.caminho) {
                s.g.sel.limpa();
            }
            s.g.foco = s.g.lei.ordem.iter().position(|k| *k == i as u32);
            let um = s.g.sel.itens.len() <= 1;
            let fav = s.prefs.favoritos.contains(&*it.caminho);
            vec![
                if it.video { item("abrir-item", ic::VIDEO, "Abrir no Media Player", "Enter") } else { item("abrir-item", ic::IMAGE, "Abrir", "Enter") }.se(um),
                item("selecionar", ic::CHECK, "Selecionar", "Espaço").marcado(s.g.sel.itens.contains(&it.caminho)),
                item("favorito", ic::HEART, if um && fav { "Tirar dos favoritos" } else { "Favoritar" }, ""),
                item("copiar", ic::COPY, "Copiar", "Ctrl+C").linha(),
                item("copiar-caminho", ic::LINK, "Copiar caminho", "Ctrl+Shift+C"),
                item("compartilhar", ic::SHARE_NETWORK, "Compartilhar…", ""),
                item("mostrar", ic::FOLDER_OPEN, "Mostrar na pasta", "").se(um),
                item("renomear", ic::TEXT_T, "Renomear…", "F2").se(um),
                item("lixeira", ic::TRASH, "Mandar para a Lixeira…", "Del").linha().perigo(),
            ]
        };
        self.mostra_grade(true);
        self.abre_menu(v, x, y);
    }

    // ------------------------------------------------------------ comandos e teclas

    pub fn comando_galeria(&self, nome: &str, n: i32) -> bool {
        match nome {
            "adicionar-pasta" => {
                if let Some(p) = self.ui().and_then(|u| sistema::escolhe_pasta(u.window())) {
                    self.poe_pasta(&p);
                }
            }
            "atualizar" => self.varre(),
            "tudo" => {
                {
                    let mut s = self.st.borrow_mut();
                    if s.g.na_grade() {
                        s.g.sel.itens = s.g.lei.ordem.iter().map(|k| s.g.itens[*k as usize].caminho.clone()).collect();
                    }
                }
                self.mostra_grade(true);
            }
            "limpar" => {
                self.st.borrow_mut().g.sel.limpa();
                self.mostra_grade(true);
                self.foca();
            }
            "abrir-item" => {
                let i = {
                    let s = self.st.borrow();
                    s.g.foco.and_then(|f| s.g.lei.ordem.get(f)).copied()
                };
                if let Some(i) = i {
                    self.abre_da_galeria(i as i32);
                }
            }
            "selecionar" => {
                let i = {
                    let s = self.st.borrow();
                    s.g.foco.and_then(|f| s.g.lei.ordem.get(f)).copied()
                };
                if let Some(i) = i {
                    self.marca(i as i32, false);
                }
            }
            "ordem" | "sentido" | "grupo" | "tipo" | "tam" | "rio" => {
                {
                    let mut s = self.st.borrow_mut();
                    let s = &mut *s;
                    let p = &mut s.prefs;
                    match nome {
                        "ordem" => p.ordem = [Ordem::Tirada, Ordem::Criada, Ordem::Modificada, Ordem::Nome, Ordem::Tamanho][n.clamp(0, 4) as usize],
                        "sentido" => p.crescente = n == 1,
                        "grupo" => p.grupo = [Grupo::Mes, Grupo::Pasta, Grupo::Nenhum][n.clamp(0, 2) as usize],
                        "tipo" => p.tipo = [Tipo::Tudo, Tipo::Fotos, Tipo::Videos][n.clamp(0, 2) as usize],
                        "tam" => {
                            p.tamanho = n.clamp(0, 2);
                            s.g.mem.limpa();
                        }
                        _ => p.rio = n == 1,
                    }
                    let v = &mut s.g.vista;
                    (v.ordem, v.crescente, v.grupo, v.tipo) = (p.ordem, p.crescente, p.grupo, p.tipo);
                }
                self.grava_prefs();
                self.reorganiza(matches!(nome, "tam" | "rio"));
            }
            _ => return false,
        }
        true
    }

    pub fn tecla_galeria(&self, t: &str, e: &dyn Fn(Key) -> bool, shift: bool, ctrl: bool) -> bool {
        if ctrl && t == "f" {
            self.est(|g| g.set_vez_busca(g.get_vez_busca() + 1));
            return true;
        }
        if ctrl && shift && t == "r" {
            self.comando("atualizar");
            return true;
        }
        if !self.st.borrow().g.na_grade() || self.st.borrow().g.vazia() {
            return false;
        }
        let c = match t {
            "a" if ctrl => "tudo",
            " " => "selecionar",
            _ if e(Key::Return) => "abrir-item",
            _ if e(Key::Escape) => "limpar",
            _ => "",
        };
        if !c.is_empty() {
            self.comando(c);
            return true;
        }
        let (y, h, vista) = {
            let mut s = self.st.borrow_mut();
            let g = &mut s.g;
            let n = g.lei.ordem.len();
            let pag = (g.grade.1 / 180.).max(1.) as i32;
            let desce = |f: usize, d: i32, k: i32| (0..k).fold(f, |f, _| g.lei.vertical(f, d));
            let novo = match g.foco {
                _ if e(Key::Home) => 0,
                _ if e(Key::End) => n - 1,
                Some(f) if e(Key::RightArrow) => (f + 1).min(n - 1),
                Some(f) if e(Key::LeftArrow) => f.saturating_sub(1),
                Some(f) if e(Key::DownArrow) => desce(f, 1, 1),
                Some(f) if e(Key::UpArrow) => desce(f, -1, 1),
                Some(f) if e(Key::PageDown) => desce(f, 1, pag),
                Some(f) if e(Key::PageUp) => desce(f, -1, pag),
                None if [Key::RightArrow, Key::LeftArrow, Key::DownArrow, Key::UpArrow, Key::PageDown, Key::PageUp].into_iter().any(e) => 0,
                _ => return false,
            };
            if shift {
                let ordem: Vec<Arc<Path>> = g.lei.ordem.iter().map(|k| g.itens[*k as usize].caminho.clone()).collect();
                if g.sel.ancora.is_none() {
                    g.sel.ancora = g.foco.map(|f| ordem[f].clone());
                }
                g.sel.faixa(&ordem, &ordem[novo]);
            }
            g.foco = Some(novo);
            let Some((l, _)) = g.lei.acha(novo) else { return true };
            (g.lei.linhas[l].y, g.lei.linhas[l].h, g.grade.1)
        };
        let topo = self.ui().map_or(0., |u| -u.global::<Est>().get_rolagem());
        if y < topo + 6. {
            self.rola(if y < 60. { 0. } else { y - 6. });
        } else if y + h > topo + vista - 6. {
            self.rola(y + h + 12. - vista);
        }
        self.mostra_grade(true);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn celulas_reaproveitam_as_vagas() {
        let c = |i: i32, y: f32| Celula { item: i, y, ..Default::default() };
        let m = VecModel::from(vec![c(1, 0.), c(2, 0.), c(3, 0.), c(4, 0.)]);
        encaixa(&m, vec![c(3, 0.), c(4, 5.), c(5, 9.)]);
        let v: Vec<i32> = (0..m.row_count()).map(|i| m.row_data(i).unwrap().item).collect();
        assert_eq!(v, [5, 3, 4], "3 e 4 ficam na ordem; 5 usa a vaga do 1");
        assert_eq!(m.row_data(2).unwrap().y, 5.);
        encaixa(&m, vec![]);
        assert_eq!(m.row_count(), 0);
        encaixa(&m, vec![c(7, 0.), c(8, 0.)]);
        assert_eq!(m.row_count(), 2);
    }
}
