//! A tela de edição: liga os controles à receita, faz a prévia numa thread e salva em outra.

use crate::carrega::{Formato, Foto, cabe};
use crate::janela::{Depois, Espera, Janela, modelo, na_ui, no_fundo, pixels};
use crate::receita::{AJUSTES, Historico, NITIDEZ, Receita, Risco, TUDO, arrasta, automatico, corte_com, filtros, proporcao, rende, risco_em};
use crate::salvar::{self, Destino};
use crate::visor::Vaga;
use crate::{App, Est, FiltroUi, arq, sistema};
use paint_motor::Img;
use slint::platform::Key;
use slint::{Color, ComponentHandle, Image, Model, Rgba8Pixel, SharedPixelBuffer, VecModel};
use std::fmt::Write;
use std::rc::Rc;
use std::sync::Arc;

/// Maior lado da prévia: pouco px para responder na hora enquanto o controle se mexe.
const LADO_PREVIA: i32 = 1280;
const CORES: [[u8; 3]; 14] = [
    [0, 0, 0],
    [255, 255, 255],
    [230, 30, 40],
    [255, 120, 0],
    [255, 200, 0],
    [60, 180, 75],
    [0, 150, 136],
    [0, 160, 230],
    [30, 80, 220],
    [120, 60, 200],
    [230, 50, 160],
    [130, 80, 40],
    [120, 120, 120],
    [190, 190, 190],
];

struct Previa {
    vez: u64,
    base: Arc<Img>,
    receita: Receita,
    recorta: bool,
}
enum Gesto {
    Nada,
    /// Corte e ponteiro no começo, e a alça.
    Corte([f32; 4], (f32, f32), (i32, i32)),
    Risco(Risco),
    Apaga,
}

pub struct Edicao {
    pub h: Historico,
    foto: Arc<Foto>,
    base: Arc<Img>,
    fila: Vaga<Previa>,
    vez: u64,
    /// O risco solto só some da camada de cima quando a prévia com ele chega.
    solta_em: Option<u64>,
    aba: i32,
    prop: i32,
    virada: bool,
    palco: (f32, f32),
    /// Onde a prévia está: x, y, largura, altura.
    lugar: [f32; 4],
    previa: (i32, i32),
    gesto: Gesto,
    ferr: i32,
    cor: usize,
    espessura: f32,
    comparando: bool,
    filtros: Rc<VecModel<FiltroUi>>,
    fez_filtros: bool,
}

impl Edicao {
    fn nova(foto: Arc<Foto>, base: Arc<Img>, quartos: u8) -> Edicao {
        let mut h = Historico::default();
        h.atual.quartos = quartos;
        h.marca();
        Edicao {
            h,
            foto,
            previa: (base.w, base.h),
            base,
            fila: Vaga::nova("previa", |p: Previa| {
                let i = rende(&p.base, &p.receita, p.recorta);
                let (t, b) = ((i.w, i.h), pixels(&i));
                na_ui(move |j| j.chegou_previa(p.vez, t, b));
            }),
            vez: 0,
            solta_em: None,
            aba: 0,
            prop: 0,
            virada: false,
            palco: (600., 400.),
            lugar: [0.; 4],
            gesto: Gesto::Nada,
            ferr: 0,
            cor: 2,
            espessura: 8.,
            comparando: false,
            filtros: Rc::new(VecModel::from(filtros().map(|n| FiltroUi { nome: n.into(), ..Default::default() }).collect::<Vec<_>>())),
            fez_filtros: false,
        }
    }
    fn encaixa(&mut self) {
        let (w, h) = (self.previa.0.max(1) as f32, self.previa.1.max(1) as f32);
        // Folga para as alças do corte não ficarem na borda.
        let (pw, ph) = ((self.palco.0 - 32.).max(20.), (self.palco.1 - 32.).max(20.));
        let k = (pw / w).min(ph / h).min(4.);
        self.lugar = [(self.palco.0 - w * k) / 2., (self.palco.1 - h * k) / 2., w * k, h * k];
    }
    /// Proporção pedida, dividida pela do quadro.
    fn razao(&self) -> Option<f32> {
        let (w, h) = (self.base.w, self.base.h);
        let p = proporcao(self.prop, &self.h.atual, w, h)?;
        let p = if self.virada && self.prop >= 3 { 1. / p } else { p };
        let (qw, qh) = self.h.atual.quadro(w, h);
        Some(p * qh / qw)
    }
    fn recorta_na_proporcao(&mut self) {
        if let Some(p) = self.razao() {
            self.h.atual.corte = corte_com(self.h.atual.corte, p);
        }
    }
    /// Menor corte aceito: 16 px da foto.
    fn minimo(&self) -> (f32, f32) {
        let (w, h) = self.h.atual.quadro(self.foto.img.w, self.foto.img.h);
        (16. / w, 16. / h)
    }
    /// Alça debaixo do ponteiro; (0, 0) move o corte.
    fn alca(&self, x: f32, y: f32) -> Option<(i32, i32)> {
        let [lx, ly, lw, lh] = self.lugar;
        alca(self.h.atual.corte, ((x - lx) / lw, (y - ly) / lh), (14. / lw, 14. / lh))
    }
    /// Do ponteiro para a foto original, de 0 a 1.
    fn ponto(&self, x: f32, y: f32) -> [f32; 2] {
        let [lx, ly, lw, lh] = self.lugar;
        let (w, h) = (self.base.w, self.base.h);
        let (px, py) = ((x - lx) / lw * self.previa.0 as f32, (y - ly) / lh * self.previa.1 as f32);
        let (x, y) = self.h.atual.mapa(w, h, true).em(px, py);
        [(x / w as f32).clamp(-1., 2.), (y / h as f32).clamp(-1., 2.)]
    }
    fn fracao(&self) -> f32 {
        self.espessura / 1000. * if self.ferr == 1 { 3. } else { 1. }
    }
}

/// Alça do corte `c` no ponto `p`, com folga `f` (tudo em fração do quadro).
fn alca(c: [f32; 4], p: (f32, f32), f: (f32, f32)) -> Option<(i32, i32)> {
    // Num corte pequeno a folga encolhe, para sobrar meio por onde mover.
    let f = (f.0.min((c[2] - c[0]) / 3.).max(f.0 / 6.), f.1.min((c[3] - c[1]) / 3.).max(f.1 / 6.));
    if p.0 < c[0] - f.0 || p.0 > c[2] + f.0 || p.1 < c[1] - f.1 || p.1 > c[3] + f.1 {
        return None;
    }
    let lado = |v: f32, a: f32, b: f32, f: f32| if (v - a).abs() <= f { -1 } else if (v - b).abs() <= f { 1 } else { 0 };
    Some((lado(p.0, c[0], c[2], f.0), lado(p.1, c[1], c[3], f.1)))
}

impl Janela {
    pub fn liga_edicao(&self, ui: &App) {
        let g = ui.global::<Est>();
        g.set_aj_nomes(modelo(AJUSTES.iter().map(|n| (*n).into()).collect()));
        g.set_cores(modelo(CORES.iter().map(|c| Color::from_rgb_u8(c[0], c[1], c[2])).collect()));
        let j = self.clone();
        g.on_ed_palco(move |w, h| {
            if w < 8. || h < 8. {
                return;
            }
            {
                let mut s = j.st.borrow_mut();
                s.palco_ed = Some((w, h));
                if let Some(e) = &mut s.ed {
                    e.palco = (w, h);
                }
            }
            j.mostra_edicao();
        });
        let j = self.clone();
        g.on_ajuste(move |i, v, fim| j.ajusta(i, v, fim));
        let j = self.clone();
        g.on_mouse(move |fase, x, y| j.mouse(fase, x, y));
        let j = self.clone();
        g.on_comparar(move |v| {
            if let Some(e) = &mut j.st.borrow_mut().ed {
                if e.comparando == v {
                    return;
                }
                e.comparando = v;
            }
            j.est(|g| g.set_comparando(v));
            j.refaz();
        });
    }

    fn edita(&self) {
        let (f, q, vazio) = {
            let s = self.st.borrow();
            (s.v.foto.clone(), s.v.quartos, s.v.atual().is_none_or(|i| i.video))
        };
        let Some(f) = f.filter(|_| !vazio) else { return };
        if f.animada {
            self.atencao("Foto animada", "A edição usa só o primeiro quadro, e o resultado vai para uma cópia.");
        }
        self.est(|g| {
            g.set_tem_previa(false);
            g.set_cheia(false);
            g.set_caminho("".into());
            g.set_tela(2);
        });
        self.foca();
        no_fundo(move || {
            let base = Arc::new(cabe(&f.img, LADO_PREVIA));
            na_ui(move |j| {
                {
                    let mut s = j.st.borrow_mut();
                    // Saiu da edição, ou trocou de foto, antes de ficar pronta.
                    if j.tela() != 2 || !s.v.foto.as_ref().is_some_and(|x| Arc::ptr_eq(x, &f)) {
                        return;
                    }
                    let mut e = Edicao::nova(f, base, q);
                    // O palco já se mediu enquanto a base era feita.
                    if let Some(p) = s.palco_ed {
                        e.palco = p;
                    }
                    j.est(|g| g.set_filtros(e.filtros.clone().into()));
                    s.ed = Some(e);
                }
                j.refaz();
            });
        });
    }
    pub fn fecha_edicao(&self) {
        let tinha = self.st.borrow_mut().ed.take().is_some();
        if tinha || self.tela() == 2 {
            self.est(|g| {
                g.set_previa(Image::default());
                g.set_tem_previa(false);
                g.set_caminho("".into());
                g.set_comparando(false);
                g.set_filtros(Default::default());
                g.set_tela(1);
            });
            self.mostra_info();
            self.foca();
        }
    }

    /// Pede a prévia do estado atual e atualiza os controles.
    fn refaz(&self) {
        if let Some(e) = &mut self.st.borrow_mut().ed {
            e.vez += 1;
            let (receita, recorta) = if e.comparando { (Receita::default(), true) } else { (e.h.atual.clone(), e.aba != 0) };
            e.fila.pede(Previa { vez: e.vez, base: e.base.clone(), receita, recorta });
        }
        self.mostra_edicao();
    }
    fn chegou_previa(&self, vez: u64, t: (i32, i32), b: SharedPixelBuffer<Rgba8Pixel>) {
        let solta = {
            let mut s = self.st.borrow_mut();
            let Some(e) = &mut s.ed else { return };
            // De uma edição que já fechou.
            if vez > e.vez {
                return;
            }
            e.previa = t;
            let solta = e.solta_em.is_some_and(|v| vez >= v);
            if solta {
                e.solta_em = None;
            }
            solta && !matches!(e.gesto, Gesto::Risco(_))
        };
        self.est(|g| {
            g.set_previa(Image::from_rgba8(b));
            g.set_tem_previa(true);
            if solta {
                g.set_caminho("".into());
            }
        });
        self.mostra_edicao();
        self.faz_filtros();
    }
    fn mostra_edicao(&self) {
        let mut s = self.st.borrow_mut();
        let Some(e) = &mut s.ed else { return };
        e.encaixa();
        let r = &e.h.atual;
        let (w, h) = r.saida(e.foto.img.w, e.foto.img.h);
        let pode = e.h.pode();
        let traco = e.fracao() * e.base.w.max(e.base.h) as f32 * e.lugar[2] / e.previa.0.max(1) as f32;
        let c = CORES[e.cor];
        self.est(|g| {
            g.set_aba(e.aba);
            (g.set_e_x(e.lugar[0]), g.set_e_y(e.lugar[1]), g.set_e_w(e.lugar[2]), g.set_e_h(e.lugar[3]));
            (g.set_c0(r.corte[0]), g.set_c1(r.corte[1]), g.set_c2(r.corte[2]), g.set_c3(r.corte[3]));
            g.set_prop(e.prop);
            g.set_prop_virada(e.virada);
            g.set_angulo(r.angulo);
            // Trocar o modelo inteiro recriaria o slider que está sendo arrastado.
            let aj = g.get_aj();
            if aj.row_count() == r.ajustes.len() {
                r.ajustes.iter().enumerate().filter(|(i, v)| aj.row_data(*i) != Some(**v)).for_each(|(i, v)| aj.set_row_data(i, *v));
            } else {
                g.set_aj(modelo(r.ajustes.to_vec()));
            }
            g.set_filtro(r.filtro as i32);
            g.set_forca(r.forca);
            g.set_ferr(e.ferr);
            g.set_cor(e.cor as i32);
            g.set_espessura(e.espessura);
            g.set_tem_riscos(!r.riscos.is_empty());
            g.set_cam_w(traco);
            g.set_cam_cor(Color::from_argb_u8(if e.ferr == 1 { 110 } else { 255 }, c[0], c[1], c[2]));
            g.set_pode_desfazer(pode.0);
            g.set_pode_refazer(pode.1);
            g.set_mudou(e.h.mudou());
            g.set_tam_saida(format!("{w} × {h} px").into());
            if e.aba == 3 {
                g.set_cursor("cruz".into());
            } else if e.aba != 0 {
                g.set_cursor("".into());
            }
        });
    }
    /// Miniaturas dos filtros, uma vez por edição.
    fn faz_filtros(&self) {
        let b = {
            let mut s = self.st.borrow_mut();
            let Some(e) = &mut s.ed else { return };
            if e.aba != 2 || e.fez_filtros {
                return;
            }
            e.fez_filtros = true;
            e.base.clone()
        };
        no_fundo(move || {
            let m = cabe(&b, 180);
            for f in 0..filtros().count() {
                let i = pixels(&rende(&m, &Receita { filtro: f, ..Default::default() }, true));
                let b = b.clone();
                na_ui(move |j| {
                    let s = j.st.borrow();
                    let Some(e) = s.ed.as_ref().filter(|e| Arc::ptr_eq(&e.base, &b)) else { return };
                    if let Some(mut x) = e.filtros.row_data(f) {
                        (x.foto, x.tem) = (Image::from_rgba8(i), true);
                        e.filtros.set_row_data(f, x);
                    }
                });
            }
        });
    }

    /// Muda a receita; `fim` guarda um passo no desfazer.
    fn muda(&self, fim: bool, f: impl FnOnce(&mut Edicao)) {
        if let Some(e) = &mut self.st.borrow_mut().ed {
            f(e);
            if fim {
                e.h.marca();
            }
        }
        self.refaz();
    }
    fn ajusta(&self, i: i32, v: f32, fim: bool) {
        self.muda(fim && i != 102, |e| match i {
            0..=9 => e.h.atual.ajustes[i as usize] = v.clamp(if i as usize == NITIDEZ { 0. } else { -100. }, 100.),
            100 => {
                e.h.atual.angulo = v.clamp(-45., 45.);
                e.recorta_na_proporcao();
            }
            101 => e.h.atual.forca = v.clamp(0., 100.),
            _ => e.espessura = v.clamp(1., 60.),
        });
    }

    // ------------------------------------------------------------ ponteiro

    fn mouse(&self, fase: i32, x: f32, y: f32) {
        enum Feito {
            Nada,
            Mostra,
            Refaz,
            Caminho(String),
        }
        let feito = {
            let mut s = self.st.borrow_mut();
            let Some(e) = &mut s.ed else { return };
            if e.comparando {
                return;
            }
            let [lx, ly, lw, lh] = e.lugar;
            match (fase, e.aba) {
                (3, 0) => {
                    let c = match e.alca(x, y) {
                        Some((0, 0)) => "move",
                        Some((0, _)) => "ns",
                        Some((_, 0)) => "ew",
                        Some((a, b)) if a == b => "nwse",
                        Some(_) => "nesw",
                        None => "",
                    };
                    self.est(|g| g.set_cursor(c.into()));
                    Feito::Nada
                }
                (0, 0) => {
                    if let Some(a) = e.alca(x, y) {
                        e.gesto = Gesto::Corte(e.h.atual.corte, (x, y), a);
                    }
                    Feito::Nada
                }
                (0, 3) if e.ferr == 2 => {
                    e.gesto = Gesto::Apaga;
                    if apaga(e, x, y) { Feito::Refaz } else { Feito::Nada }
                }
                (0, 3) => {
                    let p = e.ponto(x, y);
                    e.gesto = Gesto::Risco(Risco { marcador: e.ferr == 1, cor: CORES[e.cor], espessura: e.fracao(), pontos: vec![p] });
                    // Um ponto só também vira traço: por isso o L para o mesmo lugar.
                    Feito::Caminho(format!("M {:.1} {:.1} L {:.1} {:.1}", x - lx, y - ly, x - lx + 0.1, y - ly))
                }
                (1, _) => match &e.gesto {
                    Gesto::Corte(c, (px, py), a) => {
                        let novo = arrasta(*c, *a, ((x - px) / lw, (y - py) / lh), e.razao(), e.minimo());
                        e.h.atual.corte = novo;
                        Feito::Mostra
                    }
                    Gesto::Apaga => if apaga(e, x, y) { Feito::Refaz } else { Feito::Nada },
                    Gesto::Risco(_) => {
                        let p = e.ponto(x, y);
                        if let Gesto::Risco(r) = &mut e.gesto
                            && r.pontos.len() < 20_000
                            && r.pontos.last() != Some(&p)
                        {
                            r.pontos.push(p);
                            Feito::Caminho(format!(" L {:.1} {:.1}", x - lx, y - ly))
                        } else {
                            Feito::Nada
                        }
                    }
                    Gesto::Nada => Feito::Nada,
                },
                (2, _) => {
                    match std::mem::replace(&mut e.gesto, Gesto::Nada) {
                        Gesto::Risco(r) => {
                            Arc::make_mut(&mut e.h.atual.riscos).push(r);
                            e.solta_em = Some(e.vez + 1);
                        }
                        Gesto::Nada => return,
                        _ => {}
                    }
                    e.h.marca();
                    Feito::Refaz
                }
                _ => Feito::Nada,
            }
        };
        match feito {
            Feito::Nada => {}
            Feito::Mostra => self.mostra_edicao(),
            Feito::Refaz => self.refaz(),
            Feito::Caminho(t) => {
                self.est(|g| {
                    let mut c = if fase == 0 { String::new() } else { g.get_caminho().to_string() };
                    let _ = c.write_str(&t);
                    g.set_caminho(c.into());
                });
            }
        }
        if fase == 0 {
            self.foca();
        }
    }

    // ------------------------------------------------------------ comandos e teclas

    pub fn comando_edicao(&self, nome: &str, n: i32) -> bool {
        match nome {
            "editar" => self.edita(),
            "ed-sair" => {
                if self.edicao_pendente() { self.pergunta_descartar(Depois::Voltar) } else { self.fecha_edicao() }
            }
            "aba" => self.muda(false, |e| e.aba = n.clamp(0, 3)),
            "prop" => self.muda(true, |e| {
                e.prop = n.clamp(0, 6);
                e.recorta_na_proporcao();
            }),
            "prop-vira" => self.muda(true, |e| {
                e.virada = !e.virada;
                e.recorta_na_proporcao();
            }),
            "ed-girar" | "ed-girar-e" => self.muda(true, |e| {
                if nome == "ed-girar" { e.h.atual.girar() } else { e.h.atual.girar_esquerda() }
                // O 4:3 deitado virou em pé junto com a foto.
                e.virada = e.virada != (e.prop >= 3);
            }),
            "ed-espelhar-h" => self.muda(true, |e| e.h.atual.espelhar(false)),
            "ed-espelhar-v" => self.muda(true, |e| e.h.atual.espelhar(true)),
            "ed-zerar" => self.muda(true, |e| {
                e.h.atual = Receita::default();
                (e.prop, e.virada) = (0, false);
            }),
            "auto" => self.muda(true, |e| {
                let a = automatico(&e.base);
                // Vinheta, calor, matiz e exposição são gosto da pessoa: ficam como estão.
                [0, 2, 3, 4, 6].into_iter().for_each(|i| e.h.atual.ajustes[i] = a[i]);
            }),
            "filtro" => self.muda(true, |e| {
                e.h.atual.filtro = (n.max(0) as usize).min(filtros().count() - 1);
                e.h.atual.forca = 100.;
            }),
            "ferr" => self.muda(false, |e| e.ferr = n.clamp(0, 2)),
            "cor" => self.muda(false, |e| e.cor = (n.max(0) as usize).min(CORES.len() - 1)),
            "limpar-riscos" => self.muda(true, |e| e.h.atual.riscos = Arc::default()),
            "desfazer" | "refazer" => self.muda(false, |e| {
                if e.h.anda(nome == "refazer") && e.h.atual.corte == TUDO {
                    (e.prop, e.virada) = (0, false);
                }
            }),
            _ => return false,
        }
        true
    }
    pub fn tecla_edicao(&self, t: &str, e: &dyn Fn(Key) -> bool, shift: bool, ctrl: bool) -> bool {
        let c = match t {
            "z" if ctrl && shift => "refazer",
            "z" if ctrl => "desfazer",
            "y" if ctrl => "refazer",
            "r" if ctrl => "ed-girar",
            "o" if !ctrl => {
                self.est(|g| g.invoke_comparar(true));
                return true;
            }
            _ if e(Key::Escape) => "ed-sair",
            _ => "",
        };
        if !c.is_empty() {
            self.comando(c);
            return true;
        }
        let d = if e(Key::LeftArrow) {
            (-1., 0.)
        } else if e(Key::RightArrow) {
            (1., 0.)
        } else if e(Key::UpArrow) {
            (0., -1.)
        } else if e(Key::DownArrow) {
            (0., 1.)
        } else {
            return false;
        };
        if self.st.borrow().ed.as_ref().is_none_or(|e| e.aba != 0) {
            return false;
        }
        self.muda(true, |e| {
            let a = if shift { (if d.0 != 0. { 1 } else { 0 }, if d.1 != 0. { 1 } else { 0 }) } else { (0, 0) };
            e.h.atual.corte = arrasta(e.h.atual.corte, a, (d.0 * 0.01, d.1 * 0.01), e.razao(), e.minimo());
        });
        true
    }

    // ------------------------------------------------------------ salvar

    /// A foto, a receita e se há algo a salvar.
    fn trabalho(&self) -> Option<(Arc<Foto>, Receita)> {
        let s = self.st.borrow();
        let f = s.v.foto.clone()?;
        let r = match &s.ed {
            Some(e) => e.h.atual.clone(),
            None => Receita { quartos: s.v.quartos, ..Default::default() },
        };
        Some((f, r))
    }
    pub fn copia_resultado(&self) {
        let Some((f, r)) = self.trabalho() else { return };
        no_fundo(move || {
            let i = rende(&f.img, &r, true);
            let c = sistema::copia_img(&i);
            let t = format!("{} × {} px", i.w, i.h);
            na_ui(move |j| j.diz(c, "Imagem copiada", &t));
        });
    }
    pub fn salva_copia(&self, tamanho: Option<(i32, i32)>, formato: Option<Formato>, qualidade: Option<u8>) {
        let Some((f, _)) = self.trabalho() else { return };
        let k = formato.unwrap_or_else(|| salvar::formato_de(&f));
        let Some(ui) = self.ui() else { return };
        let Some((para, troca)) = sistema::escolhe_salvar(ui.window(), &salvar::sugestao(&f, k), k.nome(), k.extensoes()) else { return };
        self.salva(Destino::Copia { para, troca }, tamanho, Some(k), qualidade);
    }
    pub fn pede_por_cima(&self) {
        let Some((f, r)) = self.trabalho() else { return };
        if r == Receita::default() {
            return self.atencao("Nada para salvar", "Esta foto não tem mudanças.");
        }
        match salvar::pode_por_cima(&f) {
            Err(e) => self.erro("Não dá para salvar por cima", &e),
            Ok(k) => {
                let mut t = format!("“{}” vai ser trocada pela versão editada. O original não volta.", arq::nome(&f.caminho));
                if f.exif.is_some() && !k.guarda_exif() {
                    t += &format!(" O {} não guarda os dados da câmera.", k.nome());
                }
                self.pergunta(Espera::PorCima, "Salvar por cima do original?", &t, "Salvar por cima");
            }
        }
    }
    pub fn salva(&self, destino: Destino, tamanho: Option<(i32, i32)>, formato: Option<Formato>, qualidade: Option<u8>) {
        let Some((f, receita)) = self.trabalho() else { return };
        if self.ui().is_some_and(|u| u.global::<Est>().get_salvando()) {
            return;
        }
        let por_cima = matches!(destino, Destino::PorCima);
        let p = salvar::Pedido { receita, tamanho, formato: formato.unwrap_or_else(|| salvar::formato_de(&f)), qualidade, destino };
        self.est(|g| g.set_salvando(true));
        no_fundo(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| salvar::executa(&f, &p))).unwrap_or_else(|_| Err("Faltou memória ou a imagem tem algo inesperado.".into()));
            na_ui(move |j| {
                j.est(|g| g.set_salvando(false));
                match r {
                    Err(e) => j.erro("Não foi salvo", &e),
                    Ok(x) => j.salvou(&f, &x, por_cima),
                }
            });
        });
    }
    fn salvou(&self, f: &Arc<Foto>, x: &salvar::Feito, por_cima: bool) {
        self.gravou(&x.caminho);
        let mesma = {
            let mut s = self.st.borrow_mut();
            // A pessoa já foi para outra foto: a tela fica onde está.
            let aqui = s.v.foto.as_ref().is_some_and(|a| Arc::ptr_eq(a, f));
            if aqui && !por_cima && salvar::existe_na_mesma_pasta(&f.caminho, &x.caminho) {
                let v = &mut s.v;
                let pos = v.lista.iter().position(|i| arq::mesmo(&i.caminho, &x.caminho)).or_else(|| {
                    v.lista.insert(v.pos + 1, crate::biblioteca::Item::de(&x.caminho)?);
                    Some(v.pos + 1)
                });
                if let Some(p) = pos {
                    v.pos = p;
                }
                pos.is_some()
            } else {
                aqui && por_cima
            }
        };
        if mesma {
            // Mostra o arquivo salvo, lido de volta do disco.
            self.fecha_edicao();
            self.carrega();
        } else {
            // A cópia foi para outra pasta: a edição já está guardada, não há o que perder.
            self.fecha_edicao();
        }
        let nome = arq::nome(&x.caminho);
        if x.aviso.is_empty() { self.ok("Salvo", &nome) } else { self.atencao(&format!("Salvo: {nome}"), &x.aviso) }
    }
}

/// Apaga o risco debaixo do ponteiro.
fn apaga(e: &mut Edicao, x: f32, y: f32) -> bool {
    let p = e.ponto(x, y);
    match risco_em(&e.h.atual, p, e.base.w, e.base.h) {
        Some(i) => {
            Arc::make_mut(&mut e.h.atual.riscos).remove(i);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::carrega;
    use crate::teste::foto;

    fn ed(w: i32, h: i32, quartos: u8) -> Edicao {
        let d = crate::teste::pasta(&format!("ed{w}x{h}q{quartos}"));
        let p = d.join("a.png");
        carrega::tests::grava(&p, &foto(w, h, 1), None);
        let f = Arc::new(carrega::abre(&p).unwrap());
        let b = Arc::new(cabe(&f.img, 100));
        let mut e = Edicao::nova(f, b, quartos);
        e.palco = (432., 332.);
        let (w, h) = e.h.atual.saida(e.base.w, e.base.h);
        e.previa = (w, h);
        e.encaixa();
        e
    }

    #[test]
    fn alcas_do_corte() {
        let c = [0.2, 0.2, 0.8, 0.8];
        let f = (0.03, 0.03);
        assert_eq!(alca(c, (0.2, 0.2), f), Some((-1, -1)));
        assert_eq!(alca(c, (0.81, 0.5), f), Some((1, 0)));
        assert_eq!(alca(c, (0.5, 0.79), f), Some((0, 1)));
        assert_eq!(alca(c, (0.5, 0.5), f), Some((0, 0)));
        assert_eq!(alca(c, (0.1, 0.5), f), None);
        assert_eq!(alca([0.5, 0.5, 0.52, 0.52], (0.51, 0.51), f), Some((0, 0)), "corte minúsculo ainda se move");
    }

    #[test]
    fn ponteiro_cai_no_ponto_certo_da_foto() {
        let e = ed(200, 150, 0);
        assert_eq!(e.lugar, [16., 16., 400., 300.]);
        let p = e.ponto(16. + 100., 16. + 150.);
        assert!((p[0] - 0.25).abs() < 1e-4 && (p[1] - 0.5).abs() < 1e-4, "{p:?}");
        // Girada: o canto de cima, à esquerda, é o de baixo, à esquerda, da original.
        let e = ed(200, 150, 1);
        let [x, y, ..] = e.lugar;
        let p = e.ponto(x, y);
        assert!(p[0].abs() < 1e-3 && (p[1] - 1.).abs() < 1e-3, "{p:?}");
        assert!(e.h.mudou() && e.h.pode().0, "o giro do visualizador entra como primeiro passo");
    }

    #[test]
    fn proporcao_acompanha_o_quadro() {
        let mut e = ed(200, 100, 0);
        for (k, virada, quer) in [(2, false, 1.), (3, false, 4. / 3.), (3, true, 0.75), (6, false, 9. / 16.), (1, false, 2.)] {
            (e.prop, e.virada) = (k, virada);
            e.h.atual.corte = TUDO;
            e.recorta_na_proporcao();
            let (w, h) = e.h.atual.saida(2000, 1000);
            assert!((w as f32 / h as f32 - quer).abs() < 0.01, "{k} {virada}: {w}x{h}");
        }
    }

    #[test]
    fn borracha_tira_o_risco_inteiro() {
        let mut e = ed(200, 150, 0);
        let r = |y: f32| Risco { marcador: false, cor: [0; 3], espessura: 0.01, pontos: vec![[0.1, y], [0.9, y]] };
        e.h.atual.riscos = Arc::new(vec![r(0.2), r(0.8)]);
        assert!(!apaga(&mut e, 216., 166.));
        assert!(apaga(&mut e, 216., 16. + 0.8 * 300.));
        assert_eq!(e.h.atual.riscos.len(), 1);
        assert_eq!(e.h.atual.riscos[0].pontos[0][1], 0.2);
    }
}
