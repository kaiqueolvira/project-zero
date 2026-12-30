//! Estado da janela: vista, ponteiro, teclado, comandos e arquivos.

use crate::ajustes::Ajustes;
use crate::letras::{Gdi, familias};
use crate::{App, CamadaUi, Est, PincelUi, Risco, sistema};
use fluent::tema::{self, Evento};
use paint_motor::arquivo::{self, Formato};
use paint_motor::documento::Doc;
use paint_motor::estudio::{Botao, Cursor, Estudio, Ferramenta, Giro, Mods, TAM_MAX};
use paint_motor::forma::{Estilo, Forma, icone};
use paint_motor::impressao::Pagina;
use paint_motor::pincel::{Pincel, Ponta, Traco};
use paint_motor::texto::{Alinha, Tecla};
use paint_motor::vista::{Quadro, Vista, ZOOM_MAX, ZOOM_MIN};
use paint_motor::{Img, Px, Ret, cor};
use slint::platform::Key;
use slint::{ComponentHandle, Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

/// O que fazer depois de resolver "salvar as alterações?".
#[derive(Clone)]
pub enum Depois {
    Novo,
    Escolher,
    Abrir(PathBuf),
    Sair,
}

/// Arrasto que é da vista, não da ferramenta.
enum Arrasto {
    Vista { de: (f32, f32), ox: i32, oy: i32 },
    /// Alças do papel: eixos que mudam e tamanho provisório.
    Papel { x: bool, y: bool, tam: (i32, i32) },
}

pub struct Estado {
    /// Versão da imagem na última miniatura flutuante desenhada (0 = refazer).
    mini_versao: u64,
    /// Imagem pequena e escolhas do diálogo "Remover fundo".
    pub fundo_base: Option<Img>,
    pub e: Estudio,
    pub aj: Ajustes,
    v: Vista,
    /// O que está na janela, sem as marcações (alfa multiplicado).
    base: Vec<Px>,
    tudo: bool,
    tam_doc: (i32, i32),
    escala: f32,
    pub arquivo: Option<PathBuf>,
    pub formato: Option<Formato>,
    pub nome: String,
    mouse: Option<(f32, f32)>,
    arrasto: Option<Arrasto>,
    pub espera: Option<Depois>,
    fase: i32,
    agendado: bool,
    versao_ui: u64,
    pub cor_ativa: i32,
    pub hsv: (f32, f32, f32),
    pub pagina: Pagina,
    pub papel: (f32, f32),
    pub previa: Option<Img>,
    pub redim_pct: bool,
    pub redim_prop: bool,
    fontes: Vec<String>,
}

#[derive(Clone)]
pub struct Janela {
    ui: slint::Weak<App>,
    pub st: Rc<RefCell<Estado>>,
    relogio: Rc<Timer>,
    aviso: Rc<Timer>,
}

pub fn cor_slint(c: Px) -> slint::Color {
    slint::Color::from_argb_u8(c[3], c[0], c[1], c[2])
}
pub fn cor_px(c: slint::Color) -> Px {
    [c.red(), c.green(), c.blue(), 255]
}
pub fn imagem(i: &Img) -> Image {
    Image::from_rgba8(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(i.bytes(), i.w as u32, i.h as u32))
}
pub fn modelo<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}
fn textos(v: impl Iterator<Item = impl AsRef<str>>) -> ModelRc<SharedString> {
    modelo(v.map(|s| SharedString::from(s.as_ref())).collect())
}

/// Folga em volta do papel, para alcançar as alças dele.
const FOLGA: f32 = 24.;

impl Janela {
    pub fn nova(ui: &App) -> Janela {
        let aj = Ajustes::le();
        let mut e = Estudio::novo(Rc::new(Gdi::novo()));
        e.op = aj.op.clone();
        e.escolhe(aj.ferramenta);
        let st = Estado {
            mini_versao: 0,
            fundo_base: None,
            e,
            v: Vista { zoom: 1., ox: 0, oy: 0, w: 1, h: 1 },
            base: vec![[0; 4]; 1],
            tudo: true,
            tam_doc: (0, 0),
            escala: 1.,
            arquivo: None,
            formato: None,
            nome: "Sem título".into(),
            mouse: None,
            arrasto: None,
            espera: None,
            fase: 0,
            agendado: false,
            versao_ui: 0,
            cor_ativa: 1,
            hsv: (0., 0., 0.),
            pagina: Pagina::default(),
            papel: (210., 297.),
            previa: None,
            redim_pct: true,
            redim_prop: true,
            fontes: vec![],
            aj,
        };
        let j = Janela { ui: ui.as_weak(), st: Rc::new(RefCell::new(st)), relogio: Rc::new(Timer::default()), aviso: Rc::new(Timer::default()) };
        let g = ui.global::<Est>();
        g.set_basicas(modelo(cor::BASICAS.map(cor_slint).to_vec()));
        g.set_estilos(textos(Estilo::TODOS.iter().map(|e| e.nome())));
        g.set_forma_nomes(textos(Forma::TODAS.iter().map(|f| f.nome())));
        g.set_forma_caminhos(textos(Forma::TODAS.iter().map(|f| icone(*f, 24.))));
        g.set_formatos(textos(Formato::TODOS.iter().map(|f| format!("{} (*.{})", f.nome(), f.extensoes()[0]))));
        g.set_pinceis(modelo(Pincel::TODOS.map(|p| PincelUi { nome: p.nome().into(), amostra: imagem(&amostra(p)) }).to_vec()));
        j.liga(ui);
        j.liga_telas(ui);
        // A borda do papel usa a cor do tema.
        let k = j.clone();
        tema::ligar(move |_| {
            let vivo = k.ui.upgrade().is_some();
            if vivo && let Ok(mut st) = k.st.try_borrow_mut() {
                st.tudo = true;
                drop(st);
                k.agenda();
            }
            vivo
        });
        j.desenha();
        j
    }

    pub fn ui(&self) -> Option<App> {
        self.ui.upgrade()
    }

    /// Mexe no estado e pede um redesenho (vários pedidos seguidos viram um quadro só).
    pub fn faz<R>(&self, f: impl FnOnce(&mut Estado) -> R) -> R {
        let r = f(&mut self.st.borrow_mut());
        self.agenda();
        r
    }

    fn liga(&self, ui: &App) {
        let g = ui.global::<Est>();
        let j = self.clone();
        g.on_comando(move |c| j.comando(&c));
        let j = self.clone();
        g.on_ferramenta(move |n| {
            if let Some(f) = ferramenta_de(n) {
                j.faz(|s| s.e.escolhe(f));
                j.foca();
            }
        });
        let j = self.clone();
        g.on_opcao(move |o, v| j.opcao(&o, v));
        let j = self.clone();
        g.on_fonte_nome(move |n| {
            j.faz(|s| {
                s.e.op.fonte.familia = n.to_string();
                s.e.opcoes_mudaram();
            });
            j.foca();
        });
        let j = self.clone();
        g.on_fonte_pt(move |t| {
            if let Some(v) = numero(&t) {
                j.faz(|s| {
                    s.e.op.fonte.pt = v.clamp(1., 500.);
                    s.e.opcoes_mudaram();
                });
            }
            j.foca();
        });
        let j = self.clone();
        g.on_fonte_busca(move |t| {
            let mut s = j.st.borrow_mut();
            if s.fontes.is_empty() {
                s.fontes = familias();
            }
            let t = t.to_lowercase();
            let v: Vec<SharedString> = s.fontes.iter().filter(|f| f.to_lowercase().contains(&t)).map(|f| f.into()).collect();
            if let Some(ui) = j.ui() {
                let g = ui.global::<Est>();
                g.set_n_fontes(v.len() as i32);
                g.set_fontes(modelo(v));
            }
        });
        let j = self.clone();
        g.on_cor(move |c, q| {
            j.faz(|s| {
                if q == 2 || s.cor_ativa == 2 { s.e.op.cor2 = cor_px(c) } else { s.e.op.cor1 = cor_px(c) }
                s.e.opcoes_mudaram();
            });
        });
        let j = self.clone();
        g.on_camada(move |a, i| j.camada(&a, i));
        let j = self.clone();
        g.on_camada_mover(move |de, para| {
            j.faz(|s| {
                let n = s.e.doc.camadas.len() as i32;
                let para = para.clamp(0, n - 1);
                s.e.move_camada((n - 1 - de).max(0) as usize, (n - 1 - para) as usize);
            });
        });
        let j = self.clone();
        g.on_camada_opacidade(move |v, fim| j.faz(|s| s.e.opacidade_camada((v.clamp(0, 100) * 255 / 100) as u8, fim)));
        let j = self.clone();
        g.on_tamanho(move |w, h| {
            let Some(ui) = j.ui() else { return };
            let esc = ui.window().scale_factor();
            j.faz(|s| {
                let (w, h) = (((w * esc).round() as i32).max(1), ((h * esc).round() as i32).max(1));
                s.escala = esc;
                (s.v.w, s.v.h) = (w, h);
                s.base = vec![[0; 4]; w as usize * h as usize];
                s.limita();
            });
        });
        let j = self.clone();
        g.on_ponteiro(move |k, b, x, y, shift, ctrl| j.ponteiro(k, b, x, y, Mods { shift, ctrl }));
        let j = self.clone();
        g.on_duplo(move || j.faz(|s| s.e.duplo()));
        let j = self.clone();
        g.on_saiu(move || {
            j.st.borrow_mut().mouse = None;
            j.agenda();
        });
        let j = self.clone();
        g.on_roda(move |dx, dy, shift, ctrl, x, y| {
            let mut s = j.st.borrow_mut();
            let esc = s.escala;
            if ctrl {
                let p = (x * esc, y * esc);
                let z = Vista::passo(s.v.zoom, if dy > 0. { 1 } else { -1 });
                s.zoom_em(z, p);
            } else {
                let (dx, dy) = if shift { (dy, dx) } else { (dx, dy) };
                s.v.ox -= (dx * esc) as i32;
                s.v.oy -= (dy * esc) as i32;
                s.limita();
            }
            drop(s);
            j.agenda();
        });
        let j = self.clone();
        g.on_rolar(move |deitada, v| {
            let mut s = j.st.borrow_mut();
            let f = (FOLGA * s.escala) as i32;
            let (img, jan) = if deitada { (s.e.doc.w, s.v.w) } else { (s.e.doc.h, s.v.h) };
            let o = -f + (((img as f32 * s.v.zoom) as i32 + 2 * f - jan) as f32 * v) as i32;
            if deitada { s.v.ox = o } else { s.v.oy = o }
            s.limita();
            drop(s);
            j.agenda();
        });
        let j = self.clone();
        g.on_zoom_pos_mudou(move |p| {
            let mut s = j.st.borrow_mut();
            // Escala logarítmica, com um encaixe em 100 %.
            let mut z = ZOOM_MIN * (ZOOM_MAX / ZOOM_MIN).powf(p / 100.);
            if (z - 1.).abs() < 0.06 {
                z = 1.;
            }
            let c = (s.v.w as f32 / 2., s.v.h as f32 / 2.);
            s.zoom_em(z, c);
            drop(s);
            j.agenda();
        });
        let j = self.clone();
        g.on_tecla(move |t, shift, ctrl, alt| j.tecla(&t, shift, ctrl, alt));
        // Texto pronto do teclado de composição (japonês, chinês, coreano) ou do painel de emojis.
        let j = self.clone();
        g.on_texto_pronto(move |t| {
            j.faz(|s| s.e.no_texto(|ed, _| ed.insere(&t)));
        });
        let j = self.clone();
        g.on_mini_ir(move |x, y| {
            j.faz(|s| {
                let (x, y) = (x.clamp(0., 1.) * s.e.doc.w as f32 * s.v.zoom, y.clamp(0., 1.) * s.e.doc.h as f32 * s.v.zoom);
                (s.v.ox, s.v.oy) = (x as i32 - s.v.w / 2, y as i32 - s.v.h / 2);
                s.limita();
            });
        });
        let j = self.clone();
        g.on_zoom_txt(move |t| {
            match numero(&t).filter(|n| *n > 0.) {
                Some(n) => j.faz(|s| {
                    let c = (s.v.w as f32 / 2., s.v.h as f32 / 2.);
                    s.zoom_em((n / 100.).clamp(ZOOM_MIN, ZOOM_MAX), c);
                }),
                None => j.erro("Zoom", "Use um número de 10 a 800."),
            }
            j.foca();
        });
        let j = self.clone();
        ui.window().on_close_requested(move || {
            if j.st.borrow().e.mudou() {
                j.pergunta(Depois::Sair);
                return slint::CloseRequestResponse::KeepWindowShown;
            }
            let _ = slint::quit_event_loop();
            slint::CloseRequestResponse::HideWindow
        });
    }

    pub fn foca(&self) {
        if let Some(ui) = self.ui() {
            ui.invoke_focar();
        }
    }

    // ------------------------------------------------------------ desenho

    /// Junta vários movimentos do ponteiro num quadro só.
    pub fn agenda(&self) {
        let mut s = self.st.borrow_mut();
        if std::mem::replace(&mut s.agendado, true) {
            return;
        }
        drop(s);
        let j = self.clone();
        Timer::single_shot(Duration::from_millis(5), move || j.desenha());
    }

    pub fn desenha(&self) {
        let Some(ui) = self.ui() else { return };
        let mut s = self.st.borrow_mut();
        let s = &mut *s;
        s.agendado = false;
        if let Some(a) = s.e.aviso.take() {
            self.mostra(&ui, Evento::Atencao, "Atenção", &a);
        }
        let r = s.e.atualiza();
        if s.tam_doc != (s.e.doc.w, s.e.doc.h) {
            s.tam_doc = (s.e.doc.w, s.e.doc.h);
            s.limita();
        }
        let alvo = if std::mem::take(&mut s.tudo) { Ret::novo(0, 0, s.v.w, s.v.h) } else { s.v.ret(r) };
        s.v.desenha(s.e.composto(), &mut s.base, alvo, s.aj.grade);
        let mut b = SharedPixelBuffer::<Rgba8Pixel>::new(s.v.w as u32, s.v.h as u32);
        let px = b.make_mut_bytes().as_chunks_mut::<4>().0;
        px.copy_from_slice(&s.base);
        s.marcas(&mut Quadro { px, w: s.v.w, h: s.v.h });
        let g = ui.global::<Est>();
        g.set_tela(Image::from_rgba8_premultiplied(b));
        s.sincroniza(&g);
        // Relógio só quando algo se mexe sozinho: spray apertado ou contorno andando.
        let spray = s.e.ocupado() && s.e.ferramenta() == Ferramenta::Pincel && s.e.op.pincel == Pincel::Spray;
        let anda = (s.e.tem_selecao() || s.e.tem_solto()) && !tema::atual().sem_movimento;
        if spray || anda {
            let ms = Duration::from_millis(if spray { 30 } else { 140 });
            if !self.relogio.running() || self.relogio.interval() != ms {
                let j = self.clone();
                self.relogio.start(TimerMode::Repeated, ms, move || {
                    let mut s = j.st.borrow_mut();
                    s.e.tique();
                    s.fase = (s.fase + 1) % 8;
                    drop(s);
                    j.desenha();
                });
            }
        } else {
            self.relogio.stop();
        }
    }

    fn ponteiro(&self, k: i32, b: i32, x: f32, y: f32, m: Mods) {
        let mut st = self.st.borrow_mut();
        let s = &mut *st;
        let t = (x * s.escala, y * s.escala);
        let p = s.v.para_img(t.0, t.1);
        s.mouse = Some(t);
        match k {
            0 if b == 2 => s.arrasto = Some(Arrasto::Vista { de: t, ox: s.v.ox, oy: s.v.oy }),
            // Nas ferramentas de seleção o botão direito abre o menu, como no original.
            0 if b == 1 && matches!(s.e.ferramenta(), Ferramenta::Selecao | Ferramenta::Laco) => {}
            0 => {
                let botao = if b == 1 { Botao::Dir } else { Botao::Esq };
                if botao == Botao::Esq
                    && !s.e.tem_solto()
                    && let Some((_, (x, y))) = s.alcas_papel().into_iter().find(|(q, _)| (q.0 - t.0).abs().max((q.1 - t.1).abs()) <= 7. * s.escala)
                {
                    s.arrasto = Some(Arrasto::Papel { x, y, tam: s.tam_doc });
                } else if s.e.ferramenta() == Ferramenta::Lupa {
                    let z = Vista::passo(s.v.zoom, if botao == Botao::Esq { 1 } else { -1 });
                    s.zoom_em(z, t);
                } else {
                    s.e.aperta(p, botao, m);
                }
            }
            1 => match &mut s.arrasto {
                Some(Arrasto::Vista { de, ox, oy }) => {
                    s.v.ox = *ox - (t.0 - de.0) as i32;
                    s.v.oy = *oy - (t.1 - de.1) as i32;
                    s.limita();
                }
                Some(Arrasto::Papel { x, y, tam }) => {
                    if *x {
                        tam.0 = (p.0.round() as i32).clamp(1, paint_motor::MAX_LADO);
                    }
                    if *y {
                        tam.1 = (p.1.round() as i32).clamp(1, paint_motor::MAX_LADO);
                    }
                }
                None if s.e.ocupado() => s.e.arrasta(p, m),
                None => {}
            },
            _ => match s.arrasto.take() {
                Some(Arrasto::Papel { tam, .. }) => {
                    let r = s.e.redimensiona_tela(tam.0, tam.1);
                    drop(st);
                    self.erro_se("Não deu para mudar o tamanho", r);
                    self.agenda();
                    return;
                }
                Some(_) => {}
                None if s.e.ocupado() => s.e.solta(p, m),
                None => {}
            },
        }
        drop(st);
        self.agenda();
    }

    // ------------------------------------------------------------ teclado

    pub fn tecla(&self, t: &str, shift: bool, ctrl: bool, alt: bool) -> bool {
        let Some(ui) = self.ui() else { return false };
        let e = |k: Key| SharedString::from(k) == t;
        let dialogo = ui.global::<Est>().get_dialogo();
        if !dialogo.is_empty() {
            if e(Key::Escape) {
                self.comando("fechar-dialogo");
                return true;
            }
            return false;
        }
        // AltGr chega como Ctrl+Alt e serve para digitar.
        let ctrl = ctrl && !alt;
        let min = t.to_lowercase();
        let texto = self.st.borrow().e.editando_texto();
        if ctrl {
            let c = match (min.as_str(), shift) {
                ("n", true) => {
                    self.camada("nova", 0);
                    return true;
                }
                ("x", true) => "cortar",
                ("i", true) => "inverter-cores",
                ("n", _) => "novo",
                ("o", _) => "abrir",
                ("s", true) => "salvar-como",
                ("s", _) => "salvar",
                ("p", _) => "imprimir",
                ("z", true) | ("y", _) => "refazer",
                ("z", _) => "desfazer",
                ("a", _) => "tudo",
                ("c", _) => "copiar",
                ("x", _) => "recortar",
                ("v", _) => "colar",
                ("w", _) => "redim",
                ("e", _) => "props",
                ("r", _) => "reguas",
                ("g", _) => "grade",
                ("0", _) => "zoom100",
                ("b", _) => "negrito",
                ("i", _) => "italico",
                ("u", _) => "sublinhado",
                ("+" | "=", _) => "tam+",
                ("-", _) => "tam-",
                _ if e(Key::PageUp) => "zoom+",
                _ if e(Key::PageDown) => "zoom-",
                _ if e(Key::Insert) => "copiar",
                _ => "",
            };
            if !c.is_empty() {
                self.comando(c);
                return true;
            }
        }
        if e(Key::Menu) || (shift && e(Key::F10)) {
            ui.global::<Est>().set_vez_menu(ui.global::<Est>().get_vez_menu() + 1);
            return true;
        }
        if e(Key::F11) || e(Key::F12) {
            self.comando(if e(Key::F11) { "cheia" } else { "salvar-como" });
            return true;
        }
        if texto {
            let k = [
                (Key::LeftArrow, Tecla::Esquerda),
                (Key::RightArrow, Tecla::Direita),
                (Key::UpArrow, Tecla::Cima),
                (Key::DownArrow, Tecla::Baixo),
                (Key::Home, Tecla::Inicio),
                (Key::End, Tecla::Fim),
                (Key::Backspace, Tecla::Apaga),
                (Key::Delete, Tecla::Deleta),
            ]
            .into_iter()
            .find(|(k, _)| e(*k));
            if let Some((_, k)) = k {
                self.faz(|s| s.e.no_texto(|ed, l| ed.tecla(k, shift, ctrl, l)));
                return true;
            }
            if e(Key::Return) {
                self.faz(|s| s.e.no_texto(|ed, _| ed.insere("\n")));
                return true;
            }
            if e(Key::Escape) {
                self.faz(|s| s.e.esc());
                return true;
            }
            // As teclas especiais do Slint ficam em áreas de uso privado e de controle.
            let digitavel = !t.is_empty() && t.chars().all(|c| !c.is_control() && !('\u{F700}'..='\u{F8FF}').contains(&c));
            if digitavel && !ctrl {
                self.faz(|s| s.e.no_texto(|ed, _| ed.insere(t)));
                return true;
            }
            return false;
        }
        if e(Key::Escape) {
            if ui.global::<Est>().get_ver_tema() {
                self.comando("tema");
            } else if ui.global::<Est>().get_cheia() && !self.st.borrow().e.tem_solto() && !self.st.borrow().e.tem_selecao() {
                self.comando("cheia");
            } else {
                self.faz(|s| s.e.esc());
            }
            return true;
        }
        if e(Key::Return) {
            self.faz(|s| {
                if s.e.ocupado() {
                    return;
                }
                // Enter fecha um polígono aberto; no resto, grava o que está solto.
                let antes = s.e.marcas().alcas.len();
                s.e.fecha_poligono();
                if s.e.marcas().alcas.len() == antes {
                    s.e.assenta();
                }
            });
            return true;
        }
        if e(Key::Delete) || e(Key::Backspace) {
            return self.faz(|s| s.e.exclui());
        }
        let n = if ctrl { 10 } else { 1 };
        for (k, d) in [(Key::LeftArrow, (-n, 0)), (Key::RightArrow, (n, 0)), (Key::UpArrow, (0, -n)), (Key::DownArrow, (0, n))] {
            if e(k) {
                self.faz(|s| {
                    if !s.e.empurra(d.0, d.1) {
                        s.v.ox += (d.0 as f32 * 40. * s.escala) as i32;
                        s.v.oy += (d.1 as f32 * 40. * s.escala) as i32;
                        s.limita();
                    }
                });
                return true;
            }
        }
        if ctrl || alt {
            return false;
        }
        let f = match min.as_str() {
            "s" => Ferramenta::Selecao,
            "l" => Ferramenta::Laco,
            "p" => Ferramenta::Lapis,
            "b" => Ferramenta::Pincel,
            "f" => Ferramenta::Balde,
            "t" => Ferramenta::Texto,
            "e" => Ferramenta::Borracha,
            "i" => Ferramenta::ContaGotas,
            "u" => Ferramenta::Forma,
            "z" => Ferramenta::Lupa,
            "x" => {
                self.comando("trocar-cores");
                return true;
            }
            _ => return false,
        };
        self.faz(|s| s.e.escolhe(f));
        true
    }

    // ------------------------------------------------------------ comandos

    fn opcao(&self, o: &str, v: i32) {
        self.faz(|s| {
            let f = s.e.ferramenta();
            let op = &mut s.e.op;
            let em = |n: usize| (v.max(0) as usize).min(n - 1);
            match o {
                "tam" => {
                    if let Some(t) = op.tam(f) {
                        *t = v.clamp(1, TAM_MAX);
                    }
                }
                "opacidade" => op.opacidade = v.clamp(1, 100),
                "tolerancia" => op.tolerancia = v.clamp(0, 100),
                "pincel" => op.pincel = Pincel::TODOS[em(Pincel::TODOS.len())],
                "contorno" => op.contorno = Estilo::TODOS[em(Estilo::TODOS.len())],
                "interior" => op.interior = Estilo::TODOS[em(Estilo::TODOS.len())],
                "forma" => {
                    op.forma = Forma::TODAS[em(Forma::TODAS.len())];
                    // Forma nova: a que estava solta fica gravada como estava.
                    s.e.assenta();
                    return;
                }
                "borracha-cor2" => op.borracha_cor2 = v != 0,
                "pt" => {
                    const PT: [f32; 16] = [8., 9., 10., 11., 12., 14., 16., 18., 20., 24., 28., 36., 48., 72., 96., 144.];
                    let a = op.fonte.pt;
                    let n = if v > 0 { PT.into_iter().find(|p| *p > a) } else { PT.into_iter().rev().find(|p| *p < a) };
                    op.fonte.pt = n.unwrap_or(a);
                }
                "alinha" => op.alinha = [Alinha::Esquerda, Alinha::Centro, Alinha::Direita][em(3)],
                "cor-ativa" => {
                    s.cor_ativa = v;
                    return;
                }
                _ => return,
            }
            s.e.opcoes_mudaram();
        });
    }

    fn camada(&self, a: &str, i: i32) {
        let r = self.faz(|s| {
            let k = (s.e.doc.camadas.len() as i32 - 1 - i).max(0) as usize;
            match a {
                "ativa" => s.e.ativa(k),
                "visivel" => {
                    let v = s.e.doc.camadas.get(k).is_some_and(|c| c.visivel);
                    s.e.mostra_camada(k, !v);
                }
                "nova" => return s.e.nova_camada(),
                "duplicar" => return s.e.duplica_camada(),
                "mesclar" => {
                    s.e.mescla_camada();
                }
                "apagar" => {
                    s.e.apaga_camada();
                }
                "fundo-cor" => {
                    let c = s.e.op.cor2;
                    s.e.fundo(Some(c), Some(true));
                }
                "fundo-visivel" => {
                    let v = s.e.doc.fundo.visivel;
                    s.e.fundo(None, Some(!v));
                }
                _ => {}
            }
            Ok(())
        });
        self.erro_se("Camadas", r);
    }

    pub fn comando(&self, c: &str) {
        let Some(ui) = self.ui() else { return };
        let g = ui.global::<Est>();
        match c {
            "novo" => self.antes_de(Depois::Novo),
            "abrir" => self.antes_de(Depois::Escolher),
            "salvar" => {
                self.salva();
            }
            "salvar-como" => self.dialogo("formato"),
            "sair" => self.antes_de(Depois::Sair),
            "sim-salvar" => {
                self.fecha_dialogo_so();
                // Sem arquivo ainda, `salva` abre "Salvar como" e a espera continua depois dele.
                if self.salva() {
                    self.segue();
                }
            }
            "nao-salvar" => {
                self.fecha_dialogo_so();
                self.segue();
            }
            "fechar-dialogo" => {
                self.st.borrow_mut().espera = None;
                self.fecha_dialogo_so();
            }
            "colar-de" => {
                if let Some(p) = sistema::escolhe_abrir(ui.window(), "Colar de") {
                    match sistema::abre_arquivo(&p) {
                        Ok(a) => self.cola(a.doc.achatar()),
                        Err(e) => self.erro("Não deu para abrir a imagem", &e),
                    }
                }
            }
            "scanner" => match sistema::digitaliza(ui.window()) {
                Ok(v) => {
                    // Cada página depois da primeira ganha a própria camada.
                    for (k, i) in v.into_iter().enumerate() {
                        if k > 0 {
                            let r = self.faz(|s| s.e.nova_camada());
                            self.erro_se("Camadas", r);
                        }
                        self.cola(i);
                    }
                }
                Err(e) => self.erro("Não deu para importar", &e),
            },
            "compartilhar" => self.compartilha(),
            "salvar-projeto" => self.salva_formato((Formato::TODOS.len() - 1) as i32),
            "fundo" => {
                self.abre_fundo();
                self.dialogo("fundo");
            }
            "miniatura" => {
                self.faz(|s| {
                    s.aj.miniatura ^= true;
                    s.mini_versao = 0;
                });
            }
            "colar" => {
                if self.st.borrow().e.editando_texto() {
                    if let Some(t) = sistema::cola_txt() {
                        self.faz(|s| s.e.no_texto(|ed, _| ed.insere(&t)));
                    }
                    return;
                }
                match sistema::cola_img() {
                    Ok(Some(i)) => self.cola(i),
                    Ok(None) => self.mostra(&ui, Evento::Atencao, "Nada para colar", "A área de transferência não tem uma imagem."),
                    Err(e) => self.erro("Não deu para colar", &e),
                }
            }
            "copiar" | "recortar" => {
                if let Some(t) = self.st.borrow().e.texto_marcado() {
                    if t.is_empty() {
                        return;
                    }
                    let r = sistema::copia_txt(&t);
                    let ok = r.is_ok();
                    self.erro_se("Área de transferência", r);
                    if ok && c == "recortar" {
                        self.apaga_texto();
                    }
                    return;
                }
                let Some(i) = self.st.borrow_mut().e.copia() else { return };
                match sistema::copia_img(&i) {
                    Ok(()) if c == "recortar" => {
                        self.faz(|s| s.e.exclui());
                    }
                    Ok(()) => {}
                    Err(e) => self.erro("Área de transferência", &e),
                }
            }
            "redim" => {
                self.abre_redim();
                self.dialogo("redim");
            }
            "props" => {
                self.abre_props();
                self.dialogo("props");
            }
            "cores" => {
                let mut s = self.st.borrow_mut();
                s.hsv = cor::hsv(if s.cor_ativa == 2 { s.e.op.cor2 } else { s.e.op.cor1 });
                drop(s);
                self.mostra_cor();
                self.dialogo("cores");
            }
            "cor-ok" | "cor-guardar" => {
                self.faz(|s| {
                    let c = cor::de_hsv(s.hsv.0, s.hsv.1, s.hsv.2);
                    s.aj.guarda_cor(c);
                    s.versao_ui = 0;
                });
                if c == "cor-ok" {
                    self.faz(|s| {
                        let c = cor::de_hsv(s.hsv.0, s.hsv.1, s.hsv.2);
                        if s.cor_ativa == 2 { s.e.op.cor2 = c } else { s.e.op.cor1 = c }
                        s.e.opcoes_mudaram();
                    });
                    self.fecha_dialogo_so();
                }
            }
            "recentes" => self.dialogo("recentes"),
            "parede" => self.dialogo("parede"),
            "imprimir" => {
                self.abre_impressao();
                self.dialogo("impr");
            }
            "imprimir-ok" => self.imprime(),
            "tema" => {
                g.set_ver_tema(!g.get_ver_tema());
                self.st.borrow_mut().tudo = true;
                self.agenda();
            }
            "cheia" => g.set_cheia(!g.get_cheia()),
            _ => {
                let r = self.faz(|s| s.comando(c));
                if r.is_none() {
                    self.erro("Paint", &format!("Comando desconhecido: {c}"));
                }
            }
        }
    }

    fn apaga_texto(&self) {
        self.faz(|s| s.e.no_texto(|ed, _| ed.insere("")));
    }

    fn cola(&self, i: Img) {
        let r = self.faz(|s| {
            let p = s.v.para_img(0., 0.);
            s.e.cola(i, (p.0.max(0.).ceil() as i32, p.1.max(0.).ceil() as i32))
        });
        self.erro_se("Não deu para colar", r);
        self.foca();
    }

    // ------------------------------------------------------------ avisos e diálogos

    pub fn dialogo(&self, d: &str) {
        if let Some(ui) = self.ui() {
            let g = ui.global::<Est>();
            g.set_d_erro("".into());
            g.set_dialogo(d.into());
        }
    }
    pub fn fecha_dialogo_so(&self) {
        self.dialogo("");
        self.foca();
    }
    fn mostra(&self, ui: &App, ev: Evento, titulo: &str, texto: &str) {
        let g = ui.global::<Est>();
        g.set_t_icone(match ev {
            Evento::Ok => "\u{e184}".into(),
            Evento::Erro => "\u{e4f8}".into(),
            Evento::Atencao => "\u{e4e0}".into(),
        });
        g.set_t_titulo(titulo.into());
        g.set_t_texto(texto.into());
        g.set_t_ver(true);
        tema::evento(ev);
        let w = self.ui.clone();
        self.aviso.start(TimerMode::SingleShot, Duration::from_millis(4000), move || {
            if let Some(ui) = w.upgrade() {
                ui.global::<Est>().set_t_ver(false);
            }
        });
    }
    pub fn certo(&self, titulo: &str, texto: &str) {
        if let Some(ui) = self.ui() {
            self.mostra(&ui, Evento::Ok, titulo, texto);
        }
    }
    pub fn erro(&self, titulo: &str, texto: &str) {
        if let Some(ui) = self.ui() {
            self.mostra(&ui, Evento::Erro, titulo, texto);
        }
    }
    pub fn erro_se(&self, titulo: &str, r: Result<(), String>) {
        if let Err(e) = r {
            self.erro(titulo, &e);
        }
    }

    // ------------------------------------------------------------ arquivos

    fn pergunta(&self, d: Depois) {
        self.st.borrow_mut().espera = Some(d);
        self.dialogo("salvar");
    }
    /// Passa pela pergunta "salvar as alterações?" se houver o que perder.
    fn antes_de(&self, d: Depois) {
        let mudou = self.st.borrow().e.mudou();
        self.fecha_dialogo_so();
        if mudou {
            self.pergunta(d);
        } else {
            self.st.borrow_mut().espera = Some(d);
            self.segue();
        }
    }
    pub fn pede_abrir(&self, p: PathBuf) {
        self.antes_de(Depois::Abrir(p));
    }
    fn segue(&self) {
        let d = self.st.borrow_mut().espera.take();
        match d {
            None => {}
            Some(Depois::Novo) => {
                self.faz(|s| {
                    s.e.troca_doc(Doc::novo(1152, 648));
                    s.define_arquivo(None, None);
                });
                self.foca();
            }
            Some(Depois::Escolher) => {
                let p = self.ui().and_then(|ui| sistema::escolhe_abrir(ui.window(), "Abrir"));
                if let Some(p) = p {
                    self.abre(&p);
                }
            }
            Some(Depois::Abrir(p)) => self.abre(&p),
            Some(Depois::Sair) => {
                let _ = slint::quit_event_loop();
            }
        }
    }
    pub fn abre(&self, p: &Path) {
        match sistema::abre_arquivo(p) {
            Ok(a) => {
                self.faz(|s| {
                    s.e.troca_doc(a.doc);
                    s.aj.lembra(p);
                    s.define_arquivo(Some(p.to_path_buf()), a.formato);
                    let grande = s.e.doc.w > s.v.w || s.e.doc.h > s.v.h;
                    if grande && s.v.w > 1 { s.ajusta() } else { s.zoom_em(1., (0., 0.)) }
                });
                self.foca();
            }
            Err(e) => {
                self.st.borrow_mut().aj.recentes.retain(|r| r != p || r.exists());
                self.erro(&format!("Não deu para abrir {}", nome_de(p)), &e);
                self.agenda();
            }
        }
    }
    /// Salva no arquivo atual, ou abre "Salvar como". `true` se já salvou.
    fn salva(&self) -> bool {
        let alvo = {
            let s = self.st.borrow();
            s.arquivo.clone().zip(s.formato)
        };
        match alvo {
            Some((p, f)) => self.grava(&p, f),
            None => {
                self.dialogo("formato");
                false
            }
        }
    }
    pub fn salva_formato(&self, n: i32) {
        let Some(ui) = self.ui() else { return };
        let f = Formato::TODOS[(n.max(0) as usize).min(Formato::TODOS.len() - 1)];
        self.fecha_dialogo_so();
        let nome = {
            let s = self.st.borrow();
            Path::new(&s.nome).file_stem().map_or_else(|| s.nome.clone(), |n| n.to_string_lossy().into_owned())
        };
        match sistema::escolhe_salvar(ui.window(), &nome, f) {
            Some(p) => {
                if self.grava(&p, f) {
                    self.segue();
                } else {
                    self.st.borrow_mut().espera = None;
                }
            }
            None => self.st.borrow_mut().espera = None,
        }
    }
    fn grava(&self, p: &Path, f: Formato) -> bool {
        let r = self.faz(|s| {
            s.e.assenta();
            arquivo::salva(&s.e.doc, p, f)?;
            s.e.marca_salvo();
            s.aj.lembra(p);
            s.define_arquivo(Some(p.to_path_buf()), Some(f));
            let transparente = !s.e.doc.fundo.visivel && !f.guarda_transparencia();
            Ok::<_, String>(if s.e.doc.camadas.len() > 1 && f != Formato::Projeto {
                "As camadas foram juntadas no arquivo. Para guardá-las separadas, salve como projeto."
            } else if transparente {
                "Este tipo não guarda transparência: ela foi preenchida com a cor de fundo."
            } else {
                ""
            })
        });
        match r {
            Ok(t) => {
                self.certo(&format!("{} salvo", nome_de(p)), t);
                true
            }
            Err(e) => {
                self.erro("Não deu para salvar", &e);
                false
            }
        }
    }
    /// Manda a imagem como está para o painel de compartilhar do Windows.
    fn compartilha(&self) {
        let (img, dpi, nome) = {
            let mut s = self.st.borrow_mut();
            s.e.assenta();
            (s.e.doc.achatar(), s.e.doc.dpi, s.nome.clone())
        };
        self.agenda();
        let w = self.ui.clone();
        std::thread::spawn(move || {
            let r = sistema::copia_para_compartilhar(&nome)
                .and_then(|p| arquivo::salva(&Doc::de_imagem(img, dpi), &p, Formato::Png).map(|()| p))
                .and_then(|p| sistema::prepara_compartilhar(&p));
            let _ = w.upgrade_in_event_loop(move |ui| {
                // `Janela` não viaja entre linhas de execução: a daqui é a que o app abriu.
                let Some(j) = crate::ABERTA.with_borrow(|j| j.clone()) else { return };
                match r.and_then(|a| sistema::compartilha(ui.window(), a)) {
                    Ok(()) if fluent::em_teste() => j.certo("Compartilhar", "No modo de teste o painel do Windows não abre."),
                    Ok(()) => {}
                    Err(e) => j.erro("Não deu para compartilhar", &e),
                }
            });
        });
    }
    /// Imagem final, opaca, para papel de parede e impressão.
    pub fn final_opaca(&self) -> Img {
        self.faz(|s| {
            s.e.assenta();
            let mut i = s.e.doc.achatar();
            let f = s.e.doc.fundo.cor;
            i.mapeia(|p| paint_motor::img::sobre(f, p, 255));
            i
        })
    }
    pub fn ao_sair(&self) {
        let mut s = self.st.borrow_mut();
        s.aj.op = s.e.op.clone();
        s.aj.ferramenta = s.e.ferramenta();
        if let Err(e) = s.aj.grava() {
            eprintln!("paint: {e}");
        }
    }
}

pub fn nome_de(p: &Path) -> String {
    p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned())
}
/// Número digitado, com vírgula ou ponto.
pub fn numero(t: &str) -> Option<f32> {
    t.trim().trim_end_matches('%').trim().replace(',', ".").parse::<f32>().ok().filter(|v| v.is_finite())
}
pub fn tamanho_disco(n: u64) -> String {
    let v = n as f64;
    match n {
        0..1024 => format!("{n} B"),
        1024..1_048_576 => format!("{:.1} KB", v / 1024.).replace('.', ","),
        _ => format!("{:.1} MB", v / 1_048_576.).replace('.', ","),
    }
}

fn n_ferramenta(f: Ferramenta) -> i32 {
    match f {
        Ferramenta::Selecao => 0,
        Ferramenta::Laco => 1,
        Ferramenta::Lapis => 2,
        Ferramenta::Balde => 3,
        Ferramenta::Texto => 4,
        Ferramenta::Borracha => 5,
        Ferramenta::ContaGotas => 6,
        Ferramenta::Lupa => 7,
        Ferramenta::Pincel => 8,
        Ferramenta::Forma => 9,
    }
}
fn ferramenta_de(n: i32) -> Option<Ferramenta> {
    Ferramenta::TODAS.into_iter().find(|f| n_ferramenta(*f) == n)
}

/// Amostra de um pincel para o menu: um S desenhado pelo próprio motor.
fn amostra(p: Pincel) -> Img {
    let (w, h) = (180, 56);
    let mut i = Img::nova(w, h, [0; 4]);
    let tam = if matches!(p, Pincel::Spray | Pincel::Aquarela | Pincel::Oleo) { 24. } else { 14. };
    let mut t = Traco::novo(Ponta::Pincel(p), [0, 0, 0, 255], tam, 255, w, h, 7);
    for k in 0..=30 {
        let a = k as f32 / 30.;
        t.ponto(&mut i, 16. + a * 148., 28. - (a * std::f32::consts::TAU).sin() * 13.);
    }
    t.termina(&mut i);
    i
}

impl Estado {
    fn define_arquivo(&mut self, p: Option<PathBuf>, f: Option<Formato>) {
        self.nome = p.as_deref().map_or_else(|| "Sem título".into(), nome_de);
        // Formatos que só abrem (webp, ico) pedem "Salvar como".
        self.formato = f;
        self.arquivo = p;
        self.versao_ui = 0;
    }

    fn comando(&mut self, c: &str) -> Option<()> {
        let e = &mut self.e;
        match c {
            "desfazer" => e.desfaz(),
            "refazer" => e.refaz(),
            "tudo" => e.seleciona_tudo(),
            "inverter-sel" => e.inverte_selecao(),
            "excluir" => {
                e.exclui();
            }
            "sel-transparente" => e.op.sel_transparente = !e.op.sel_transparente,
            "cortar" => {
                e.corta();
            }
            "girar-d" => e.gira(Giro::Direita),
            "girar-e" => e.gira(Giro::Esquerda),
            "girar-180" => e.gira(Giro::Meia),
            "espelhar-h" => e.gira(Giro::EspelhaH),
            "espelhar-v" => e.gira(Giro::EspelhaV),
            "inverter-cores" => e.inverte_cores(),
            "limpar" => e.limpa_camada(),
            "negrito" => e.op.fonte.negrito ^= true,
            "italico" => e.op.fonte.italico ^= true,
            "sublinhado" => e.op.fonte.sublinhado ^= true,
            "tachado" => e.op.fonte.tachado ^= true,
            "texto-opaco" => e.op.texto_opaco ^= true,
            "trocar-cores" => std::mem::swap(&mut e.op.cor1, &mut e.op.cor2),
            "tam+" | "tam-" => {
                let f = e.ferramenta();
                if let Some(t) = e.op.tam(f) {
                    *t = (*t + if c == "tam+" { 1 } else { -1 }).clamp(1, TAM_MAX);
                }
            }
            "zoom+" | "zoom-" | "zoom100" => {
                let z = if c == "zoom100" { 1. } else { Vista::passo(self.v.zoom, if c == "zoom+" { 1 } else { -1 }) };
                self.zoom_em(z, (self.v.w as f32 / 2., self.v.h as f32 / 2.));
                return Some(());
            }
            "ajustar" => {
                self.ajusta();
                return Some(());
            }
            "reguas" => self.aj.reguas ^= true,
            "grade" => {
                self.aj.grade ^= true;
                self.tudo = true;
            }
            "status" => self.aj.status ^= true,
            "camadas" => self.aj.camadas ^= true,
            _ => return None,
        }
        if matches!(c, "sel-transparente" | "negrito" | "italico" | "sublinhado" | "tachado" | "texto-opaco" | "trocar-cores" | "tam+" | "tam-") {
            self.e.opcoes_mudaram();
        }
        Some(())
    }

    // ------------------------------------------------------------ vista

    fn limita(&mut self) {
        self.v.limita(self.e.doc.w, self.e.doc.h, (FOLGA * self.escala) as i32);
        self.e.zoom = self.v.zoom / self.escala;
        self.tudo = true;
    }
    fn zoom_em(&mut self, z: f32, p: (f32, f32)) {
        self.v = self.v.com_zoom(z, p.0, p.1);
        self.limita();
    }
    fn ajusta(&mut self) {
        let f = 2. * FOLGA * self.escala;
        let z = ((self.v.w as f32 - f) / self.e.doc.w as f32).min((self.v.h as f32 - f) / self.e.doc.h as f32);
        self.zoom_em(z, (0., 0.));
    }

    /// Alças para mudar o tamanho do papel, em pixels da janela, e os eixos que cada uma muda.
    fn alcas_papel(&self) -> [((f32, f32), (bool, bool)); 3] {
        let (w, h) = (self.e.doc.w as f32, self.e.doc.h as f32);
        let f = 7. * self.escala;
        let t = |x: f32, y: f32| self.v.para_tela((x, y));
        let (a, b, c) = (t(w, h / 2.), t(w / 2., h), t(w, h));
        [((c.0 + f, c.1 + f), (true, true)), ((a.0 + f, a.1), (true, false)), ((b.0, b.1 + f), (false, true))]
    }

    fn marcas(&self, q: &mut Quadro) {
        let est = tema::atual();
        let ink = cor_px(est.ink);
        let acc = cor_px(est.accent);
        let v = &self.v;
        // Borda do papel, para ele não sumir num tema claro.
        let (a, b) = (v.para_tela((0., 0.)), v.para_tela((self.e.doc.w as f32, self.e.doc.h as f32)));
        let r = Ret { x0: a.0.round() as i32 - 1, y0: a.1.round() as i32 - 1, x1: b.0.round() as i32 + 1, y1: b.1.round() as i32 + 1 };
        let fina = [ink[0], ink[1], ink[2], 90];
        for l in [
            Ret { y1: r.y0 + 1, ..r },
            Ret { y0: r.y1 - 1, ..r },
            Ret { x1: r.x0 + 1, y0: r.y0 + 1, y1: r.y1 - 1, ..r },
            Ret { x0: r.x1 - 1, y0: r.y0 + 1, y1: r.y1 - 1, ..r },
        ] {
            q.cheio(l, fina);
        }
        let lado = (7. * self.escala).round() as i32;
        let m = self.e.marcas();
        if !self.e.tem_solto() {
            for (p, _) in self.alcas_papel() {
                q.alca(p, lado, ink);
            }
        }
        if let Some(Arrasto::Papel { tam, .. }) = &self.arrasto {
            let f = v.para_tela((tam.0 as f32, tam.1 as f32));
            q.tracejado(&[a, (f.0, a.1), f, (a.0, f.1)], true, 0);
        }
        for r in &m.marcados {
            let (a, b) = (v.para_tela((r.x0 as f32, r.y0 as f32)), v.para_tela((r.x1 as f32, r.y1 as f32)));
            q.cheio(Ret { x0: a.0 as i32, y0: a.1 as i32, x1: b.0 as i32, y1: b.1 as i32 }, [acc[0], acc[1], acc[2], 90]);
        }
        if m.mascara && let Some(s) = &self.e.selecao {
            q.contorno(v, s.ret, |x, y| s.contem(x, y), self.fase);
        }
        for (p, fecha) in &m.linhas {
            let t: Vec<_> = p.iter().map(|p| v.para_tela(*p)).collect();
            q.tracejado(&t, *fecha, self.fase);
        }
        for p in &m.alcas {
            q.alca(v.para_tela(*p), lado, acc);
        }
        if let Some((p, h)) = m.cursor {
            let t = v.para_tela(p);
            let larg = (2. * self.escala).round() as i32;
            let r = Ret::novo(t.0.round() as i32, t.1.round() as i32, larg, (h * v.zoom).round() as i32);
            q.cheio(Ret { x0: r.x0 - 1, y0: r.y0 - 1, x1: r.x1 + 1, y1: r.y1 + 1 }, [255, 255, 255, 160]);
            q.cheio(r, acc);
        }
    }

    // ------------------------------------------------------------ propriedades da tela

    fn sincroniza(&mut self, g: &Est) {
        let e = &mut self.e;
        let f = e.ferramenta();
        g.set_nome(self.nome.as_str().into());
        g.set_mudou(e.mudou());
        g.set_pode_desfazer(e.pode_desfazer());
        g.set_pode_refazer(e.pode_refazer());
        g.set_tem_sel(e.tem_selecao() || e.editando_texto());
        // rolagem
        let folga = 2. * FOLGA * self.escala;
        let rol = |o: i32, img: i32, jan: i32| {
            let t = img as f32 * self.v.zoom + folga;
            let tam = (jan as f32 / t).min(1.);
            (((o as f32 + folga / 2.) / (t - jan as f32).max(1.)).clamp(0., 1.), tam)
        };
        let (px, tx) = rol(self.v.ox, e.doc.w, self.v.w);
        let (py, ty) = rol(self.v.oy, e.doc.h, self.v.h);
        g.set_rol_x(px);
        g.set_rol_tx(tx);
        g.set_rol_y(py);
        g.set_rol_ty(ty);
        // cursor e barra de status
        let p = self.mouse.map(|m| self.v.para_img(m.0, m.1));
        let c = match (&self.arrasto, p) {
            (Some(Arrasto::Vista { .. }), _) => 9,
            (Some(Arrasto::Papel { x, y, .. }), _) => if *x && *y { 6 } else if *x { 4 } else { 5 },
            (None, Some(p)) if !e.ocupado() => {
                let t = self.mouse.unwrap_or_default();
                let papel = (!e.tem_solto())
                    .then(|| self.alcas_papel().into_iter().find(|(q, _)| (q.0 - t.0).abs().max((q.1 - t.1).abs()) <= 7. * self.escala))
                    .flatten();
                match (papel, self.e.cursor(p)) {
                    (Some((_, (true, true))), _) => 6,
                    (Some((_, (true, false))), _) => 4,
                    (Some(_), _) => 5,
                    (_, Cursor::Normal) => 0,
                    (_, Cursor::Cruz) => 1,
                    (_, Cursor::Mover) => 2,
                    (_, Cursor::Texto) => 3,
                    (_, Cursor::LesteOeste) => 4,
                    (_, Cursor::NorteSul) => 5,
                    (_, Cursor::Desce) => 6,
                    (_, Cursor::Sobe) => 7,
                    (_, Cursor::Girar) => 8,
                }
            }
            _ => g.get_cursor(),
        };
        let e = &mut self.e;
        g.set_cursor(c);
        let dentro = p.filter(|p| e.doc.ret().contem(p.0.floor() as i32, p.1.floor() as i32));
        g.set_s_pos(dentro.map_or_else(String::new, |p| format!("{}, {} px", p.0.floor(), p.1.floor())).into());
        g.set_s_sel(e.tamanho_marcado().map_or_else(String::new, |(w, h)| format!("sel. {w} × {h}")).into());
        g.set_s_tam(format!("{} × {} px", e.doc.w, e.doc.h).into());
        let z = self.v.zoom * 100.;
        g.set_s_zoom(if (z - z.round()).abs() < 0.05 { format!("{z:.0}%") } else { format!("{z:.1}%").replace('.', ",") }.into());
        g.set_zoom_pos((self.v.zoom / ZOOM_MIN).ln() / (ZOOM_MAX / ZOOM_MIN).ln() * 100.);
        // ferramenta
        g.set_ferr(n_ferramenta(f));
        g.set_ferr_nome(f.nome().into());
        let tam = e.op.tam(f).map_or(1, |t| *t);
        g.set_tam(tam);
        let marca = matches!(f, Ferramenta::Pincel | Ferramenta::Borracha | Ferramenta::Lapis);
        g.set_marca(if marca { tam as f32 * self.v.zoom / self.escala } else { 0. });
        g.set_marca_quadrada(f == Ferramenta::Borracha);
        let op = &e.op;
        fn em<T: PartialEq>(v: &[T], x: &T) -> i32 {
            v.iter().position(|y| y == x).unwrap_or(0) as i32
        }
        g.set_opacidade(op.opacidade);
        g.set_tolerancia(op.tolerancia);
        g.set_pincel(em(&Pincel::TODOS, &op.pincel));
        g.set_forma(em(&Forma::TODAS, &op.forma));
        g.set_contorno(em(&Estilo::TODOS, &op.contorno));
        g.set_interior(em(&Estilo::TODOS, &op.interior));
        g.set_sel_transparente(op.sel_transparente);
        g.set_borracha_cor2(op.borracha_cor2);
        g.set_fonte(op.fonte.familia.as_str().into());
        g.set_pt(op.fonte.pt.to_string().replace('.', ",").into());
        g.set_negrito(op.fonte.negrito);
        g.set_italico(op.fonte.italico);
        g.set_sublinhado(op.fonte.sublinhado);
        g.set_tachado(op.fonte.tachado);
        g.set_alinha(op.alinha as i32);
        g.set_texto_opaco(op.texto_opaco);
        g.set_cor1(cor_slint(op.cor1));
        g.set_cor2(cor_slint(op.cor2));
        g.set_cor_ativa(self.cor_ativa);
        // camadas
        let d = &e.doc;
        let n = d.camadas.len();
        g.set_n_camadas(n as i32);
        g.set_ativa((n - 1 - d.ativa) as i32);
        g.set_camada_op((d.camada().opacidade as i32 * 100 + 127) / 255);
        g.set_fundo_cor(cor_slint(d.fundo.cor));
        g.set_fundo_visivel(d.fundo.visivel);
        if self.versao_ui != e.versao {
            self.versao_ui = e.versao;
            let v: Vec<CamadaUi> = d
                .camadas
                .iter()
                .enumerate()
                .rev()
                .map(|(i, c)| CamadaUi { nome: c.nome.as_str().into(), visivel: c.visivel, ativa: i == d.ativa, mini: imagem(&Doc::miniatura(&c.img, 96, 72)) })
                .collect();
            // Troca linha por linha, para não recriar (e perder o foco de) quem não mudou.
            let m = g.get_camadas();
            if m.row_count() == v.len() {
                v.into_iter().enumerate().for_each(|(i, c)| m.set_row_data(i, c));
            } else {
                g.set_camadas(modelo(v));
            }
            g.set_proprias(modelo(self.aj.proprias.iter().map(|c| cor_slint(*c)).collect()));
            g.set_n_proprias(self.aj.proprias.len() as i32);
            g.set_recentes(modelo(
                self.aj
                    .recentes
                    .iter()
                    .map(|p| crate::Recente { nome: nome_de(p).into(), pasta: p.parent().map_or_else(String::new, |p| p.display().to_string()).into() })
                    .collect(),
            ));
            let disco = self.arquivo.as_ref().and_then(|p| std::fs::metadata(p).ok()).map_or_else(String::new, |m| tamanho_disco(m.len()));
            g.set_s_arq(disco.into());
        }
        // Onde o campo escondido do texto fica: a janela de composição do Windows aparece ali.
        let texto = e.editando_texto();
        if let Some((p, h)) = texto.then(|| e.marcas().cursor).flatten() {
            let t = self.v.para_tela(p);
            g.set_ime_x(t.0 / self.escala);
            g.set_ime_y(t.1 / self.escala);
            g.set_ime_h((h * self.v.zoom / self.escala).max(8.));
        }
        g.set_editando(texto);
        // miniatura flutuante
        g.set_ver_mini(self.aj.miniatura);
        if self.aj.miniatura {
            let (w, h) = (e.doc.w as f32, e.doc.h as f32);
            let (a, b) = (self.v.para_img(0., 0.), self.v.para_img(self.v.w as f32, self.v.h as f32));
            let c = |v: f32, t: f32| (v / t).clamp(0., 1.);
            g.set_mini_x(c(a.0, w));
            g.set_mini_y(c(a.1, h));
            g.set_mini_w(c(b.0, w) - c(a.0, w));
            g.set_mini_h(c(b.1, h) - c(a.1, h));
            // No meio de um traço ela espera: refazer a cada ponto pesaria em imagem grande.
            if !e.ocupado() && (self.mini_versao != e.versao || e.tem_solto()) {
                self.mini_versao = e.versao;
                g.set_mini(imagem(&Doc::miniatura(e.composto(), 208, 150)));
            }
        }
        // ver
        g.set_ver_reguas(self.aj.reguas);
        g.set_ver_grade(self.aj.grade);
        g.set_ver_camadas(self.aj.camadas);
        g.set_ver_status(self.aj.status);
        if self.aj.reguas {
            g.set_riscos_x(modelo(riscos(self.v.zoom, self.v.ox, self.v.w, self.escala)));
            g.set_riscos_y(modelo(riscos(self.v.zoom, self.v.oy, self.v.h, self.escala)));
        }
    }
}

/// Divisões da régua: passo redondo com pelo menos 60 px entre números e 5 divisões por número.
fn riscos(zoom: f32, o: i32, tam: i32, esc: f32) -> Vec<Risco> {
    let passo = [5, 10, 25, 50, 100, 250, 500, 1000, 2500, 5000].into_iter().find(|p| *p as f32 * zoom / esc >= 60.).unwrap_or(10_000);
    let fino = passo / 5;
    let ini = ((o as f32 / zoom) as i32).div_euclid(fino) - 1;
    let fim = (((o + tam) as f32 / zoom) as i32).div_euclid(fino) + 1;
    (ini..=fim)
        .map(|k| {
            let v = k * fino;
            let maior = k.rem_euclid(5) == 0;
            Risco { pos: (v as f32 * zoom - o as f32) / esc, texto: if maior { v.to_string() } else { String::new() }.into(), maior }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeros_e_tamanhos() {
        assert_eq!(numero(" 12,5 "), Some(12.5));
        assert_eq!(numero("50%"), Some(50.));
        assert_eq!(numero("NaN"), None);
        assert_eq!(numero("abc"), None);
        assert_eq!(tamanho_disco(2048), "2,0 KB");
        assert_eq!(tamanho_disco(12), "12 B");
    }

    #[test]
    fn regua_redonda() {
        let r = riscos(1., 0, 300, 1.);
        let maiores: Vec<_> = r.iter().filter(|r| r.maior).map(|r| r.texto.to_string()).collect();
        assert!(maiores.contains(&"0".into()) && maiores.contains(&"100".into()), "{maiores:?}");
        assert!(riscos(8., 100, 300, 1.).iter().any(|r| r.maior));
        for f in Ferramenta::TODAS {
            assert_eq!(ferramenta_de(n_ferramenta(f)), Some(f));
        }
    }
}
