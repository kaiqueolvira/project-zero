//! Revisão do documento fotografado: cantos, filtro, giro, páginas e o PDF.

use std::cell::RefCell;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use slint::{ComponentHandle, Image, Model, ModelRc, VecModel};

use crate::capture::{Event, Notify, miniatura, modo, para_slint, salvar};
use crate::documento::{self, CANTOS_PADRAO, Cantos, Filtro};
use crate::pdf::{self, Pagina};
use crate::quadro::{Quadro, gravar_arquivo};
use crate::{App, Ponto, arquivos, com_estado, evento, pasta};

#[derive(Clone)]
struct Revisao {
    quadro: Arc<Quadro>,
    cantos: Cantos,
    filtro: i32,
    giros: u8,
}

impl Revisao {
    fn montar(&self, max: usize) -> Option<Quadro> {
        let mut q = documento::filtrar(&documento::corrigir(&self.quadro, &self.cantos, max)?, Filtro::de(self.filtro));
        for _ in 0..self.giros % 4 {
            q = q.girado();
        }
        Some(q)
    }
}

#[derive(Default)]
struct Papel {
    revisao: Option<Revisao>,
    /// Dividida com quem monta as páginas: uma página pronta conta mesmo se a janela já fechou.
    paginas: Arc<Mutex<Vec<Pagina>>>,
    /// Muda a cada pedido: resultado atrasado de um pedido antigo é ignorado.
    geracao: u64,
}

thread_local! {
    static PAPEL: RefCell<Papel> = RefCell::default();
}

fn papel<R>(f: impl FnOnce(&mut Papel) -> R) -> R {
    PAPEL.with(|p| f(&mut p.borrow_mut()))
}

fn abertas(p: &Mutex<Vec<Pagina>>) -> MutexGuard<'_, Vec<Pagina>> {
    p.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn pontos(c: &Cantos, espelhar: bool) -> Vec<Ponto> {
    c.iter().map(|(x, y)| Ponto { x: if espelhar { 1.0 - x } else { *x }, y: *y }).collect()
}

pub fn abrir(ui: &App, quadro: Arc<Quadro>, achados: Option<Cantos>) {
    let cantos = achados.unwrap_or(CANTOS_PADRAO);
    ui.set_revisao_imagem(Image::from_rgb8(para_slint(&quadro)));
    ui.set_revisao_cantos(ModelRc::new(VecModel::from(pontos(&cantos, false))));
    ui.set_revisao_achou(achados.is_some());
    ui.set_revisao_aba(0);
    let filtro = if ui.get_modo() == modo::QUADRO { 3 } else { 1 };
    ui.set_revisao_filtro(filtro);
    ui.set_revisao_ocupada(false);
    ui.set_settings_open(false);
    ui.set_revisao_aberta(true);
    papel(|p| p.revisao = Some(Revisao { quadro, cantos, filtro, giros: 0 }));
    gerar(ui);
}

pub fn fechar(ui: &App) {
    ui.set_revisao_aberta(false);
    papel(|p| {
        p.revisao = None;
        p.geracao += 1;
    });
}

/// Refaz a prévia do resultado fora da thread da interface.
fn gerar(ui: &App) {
    let Some((r, g)) = papel(|p| {
        p.geracao += 1;
        p.revisao.clone().map(|r| (r, p.geracao))
    }) else {
        return;
    };
    let ruim = !documento::convexo(&r.cantos);
    ui.set_revisao_invalida(ruim);
    if ruim {
        return;
    }
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let Some(b) = r.montar(1200).map(|q| para_slint(&q)) else { return };
        let _ = weak.upgrade_in_event_loop(move |ui| {
            if papel(|p| p.geracao) == g {
                ui.set_revisao_resultado(Image::from_rgb8(b));
            }
        });
    });
}

/// Move um canto (fração da imagem). `fim`: soltou, hora de refazer o resultado.
pub fn mover(ui: &App, i: usize, x: f32, y: f32, fim: bool) {
    let p = (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0));
    papel(|e| {
        if let Some(c) = e.revisao.as_mut().and_then(|r| r.cantos.get_mut(i)) {
            *c = p;
        }
    });
    let m = ui.get_revisao_cantos();
    if i < m.row_count() {
        m.set_row_data(i, Ponto { x: p.0, y: p.1 });
    }
    if fim {
        gerar(ui);
    }
}

pub fn filtro(ui: &App, f: i32) {
    papel(|p| {
        if let Some(r) = p.revisao.as_mut() {
            r.filtro = f;
        }
    });
    gerar(ui);
    ui.set_revisao_aba(1);
}

pub fn girar(ui: &App) {
    papel(|p| {
        if let Some(r) = p.revisao.as_mut() {
            r.giros = (r.giros + 1) % 4;
        }
    });
    gerar(ui);
    ui.set_revisao_aba(1);
}

/// Salva como foto ou guarda como página do PDF, em tamanho cheio.
pub fn concluir(ui: &App, pagina: bool) {
    let Some(r) = papel(|p| p.revisao.clone()) else { return };
    ui.set_revisao_ocupada(true);
    let (weak, dir) = (ui.as_weak(), pasta());
    let sufixo = if r.filtro == 3 { "Quadro" } else { "Documento" };
    let trabalho = com_estado(|st| st.trabalho());
    let paginas = papel(|p| p.paginas.clone());
    std::thread::spawn(move || {
        let _t = trabalho;
        // `Ok(None)`: a foto falhou e a pessoa já foi avisada; a revisão fica aberta.
        let feito = r.montar(6000).ok_or("os cantos não formam um papel".to_string()).and_then(|q| {
            if pagina {
                let nova = Pagina { jpeg: q.jpeg(90)?, w: q.w, h: q.h };
                let mut ps = abertas(&paginas);
                ps.push(nova);
                return Ok(Some(Some(ps.len())));
            }
            let w2 = weak.clone();
            let avisar: Notify = Arc::new(move |e| evento(&w2, e));
            Ok(salvar(&q, arquivos::novo_caminho(&dir, sufixo, "jpg"), &avisar).then_some(None))
        });
        let _ = weak.upgrade_in_event_loop(move |ui| {
            ui.set_revisao_ocupada(false);
            match feito {
                Ok(None) => {}
                Ok(Some(nova)) => {
                    fechar(&ui);
                    if let Some(n) = nova {
                        ui.set_paginas(n as i32);
                        let aviso = if n == 1 { "Página 1 guardada.".into() } else { format!("{n} páginas guardadas.") };
                        crate::show_toast(&ui, &format!("{aviso} Fotografe a próxima ou salve o PDF."), false);
                    }
                }
                Err(e) => crate::show_toast(&ui, &format!("Não foi possível concluir: {e}."), true),
            }
        });
    });
}

pub fn descartar(ui: &App) {
    papel(|p| abertas(&p.paginas).clear());
    ui.set_paginas(0);
}

/// Grava o PDF com as páginas guardadas. As páginas só somem depois de o arquivo existir.
pub fn salvar_pdf(ui: &App) {
    let guardadas = papel(|p| p.paginas.clone());
    let ps = abertas(&guardadas).clone();
    if ps.is_empty() {
        return;
    }
    let n = ps.len();
    let (weak, destino) = (ui.as_weak(), arquivos::novo_caminho(&pasta(), "Documento", "pdf"));
    let trabalho = com_estado(|st| st.trabalho());
    std::thread::spawn(move || {
        let _t = trabalho;
        let r = escrever(&ps, &destino);
        if r.is_ok() {
            let mut g = abertas(&guardadas);
            let n = n.min(g.len());
            g.drain(..n);
        }
        let mini = ps.first().and_then(|p| image::load_from_memory(&p.jpeg).ok()).map(|i| {
            let i = i.thumbnail(240, 240).to_rgb8();
            miniatura(&Quadro::de_rgb(i.width() as usize, i.height() as usize, i.as_raw()))
        });
        match r {
            Ok(()) => {
                // Sem miniatura o PDF continua salvo: só o desenho fica em branco.
                let m = mini.unwrap_or_else(|| miniatura(&Quadro::novo(16, 16)));
                let _ = weak.upgrade_in_event_loop(move |ui| {
                    ui.set_paginas(papel(|p| abertas(&p.paginas).len()) as i32);
                    crate::show_toast(&ui, &format!("PDF salvo com {n} {}.", if n == 1 { "página" } else { "páginas" }), false);
                    crate::handle_event(&ui, Event::PhotoSaved(destino, m));
                });
            }
            Err(e) => evento(&weak, Event::PhotoFailed(format!("Não foi possível salvar o PDF: {e}"))),
        }
    });
}

fn escrever(ps: &[Pagina], destino: &std::path::Path) -> Result<(), String> {
    gravar_arquivo(destino, &pdf::montar(ps).ok_or("sem páginas")?)
}

/// Ao fechar o app: páginas ainda não salvas viram um PDF, para não se perderem.
pub fn ao_sair() {
    let ps = papel(|p| std::mem::take(&mut *abertas(&p.paginas)));
    if !ps.is_empty() {
        let _ = escrever(&ps, &arquivos::novo_caminho(&pasta(), "Documento", "pdf"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn da_foto_da_mesa_ao_pdf() {
        let c: Cantos = [(0.25, 0.12), (0.72, 0.16), (0.78, 0.90), (0.18, 0.86)];
        let q = Arc::new(crate::sintetico::folha(640, 360, &c));
        let achados = documento::detectar(&q.cinza(320)).unwrap();
        let r = Revisao { quadro: q, cantos: achados, filtro: 1, giros: 0 };
        let o = r.montar(3000).unwrap();
        // Depois do filtro o papel é branco nas bordas e a mesa sumiu.
        for (x, y) in [(6, 6), (o.w - 7, 6), (6, o.h - 7), (o.w - 7, o.h - 7)] {
            assert!(o.cor(x, y)[0] > 215, "{x},{y}: {:?}", o.cor(x, y));
        }
        let g = Revisao { giros: 1, ..r }.montar(3000).unwrap();
        assert_eq!((g.w, g.h), (o.h, o.w));
        let p = Pagina { jpeg: o.jpeg(90).unwrap(), w: o.w, h: o.h };
        let d = std::env::temp_dir().join(format!("camera-papel-{}", std::process::id())).join("x.pdf");
        escrever(&[p.clone(), p], &d).unwrap();
        assert!(std::fs::read(&d).unwrap().starts_with(b"%PDF-1.4"));
        std::fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }
}
