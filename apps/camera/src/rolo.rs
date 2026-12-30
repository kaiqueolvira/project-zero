//! Rolo da Câmera dentro do app: ver, abrir, mostrar na pasta e apagar para a Lixeira.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use slint::{ComponentHandle, Image, ModelRc, VecModel};

use crate::capture::para_slint;
use crate::quadro::Quadro;
use crate::{App, Tira, arquivos, pasta, show_toast};

#[derive(Default)]
struct Rolo {
    itens: Vec<PathBuf>,
    i: usize,
    minis: HashMap<PathBuf, Image>,
    pedidas: HashSet<PathBuf>,
    geracao: u64,
}

thread_local! {
    static ROLO: RefCell<Rolo> = RefCell::default();
}

fn rolo<R>(f: impl FnOnce(&mut Rolo) -> R) -> R {
    ROLO.with(|r| f(&mut r.borrow_mut()))
}

/// Quantas miniaturas aparecem na tira.
const TIRA: usize = 9;

/// Janela da tira: começa em, de modo que o item atual fique no meio quando der.
fn inicio_da_tira(i: usize, n: usize) -> usize {
    i.saturating_sub(TIRA / 2).min(n.saturating_sub(TIRA))
}

/// Imagem de um arquivo do rolo (o primeiro quadro, se for vídeo).
pub fn imagem_de(p: &Path) -> Option<Quadro> {
    if arquivos::is_pdf(p) {
        return None;
    }
    if arquivos::is_video(p) {
        return crate::video::primeiro_quadro(p);
    }
    let i = image::open(p).ok()?.to_rgb8();
    Some(Quadro::de_rgb(i.width() as usize, i.height() as usize, i.as_raw()))
}

pub fn abrir(ui: &App) {
    ui.set_settings_open(false);
    ui.set_rolo_aberto(true);
    ui.set_rolo_carregando(true);
    recarregar(ui, None);
}

/// Relê a pasta fora da interface e fica perto de `manter`.
fn recarregar(ui: &App, manter: Option<usize>) {
    let (weak, dir) = (ui.as_weak(), pasta());
    std::thread::spawn(move || {
        let v = arquivos::listar(&dir);
        let _ = weak.upgrade_in_event_loop(move |ui| {
            rolo(|r| {
                r.i = manter.unwrap_or(0).min(v.len().saturating_sub(1));
                r.itens = v;
            });
            ui.set_rolo_carregando(false);
            mostrar(&ui);
        });
    });
}

pub fn fechar(ui: &App) {
    ui.set_rolo_aberto(false);
    ui.set_rolo_apagar(false);
    // Solta a memória das miniaturas.
    rolo(|r| {
        let g = r.geracao + 1;
        *r = Rolo { geracao: g, ..Default::default() };
    });
}

pub fn andar(ui: &App, d: i32) {
    let mudou = rolo(|r| {
        let novo = r.i.saturating_add_signed(d as isize).min(r.itens.len().saturating_sub(1));
        std::mem::replace(&mut r.i, novo) != novo
    });
    if mudou {
        mostrar(ui);
    }
}

pub fn escolher(ui: &App, na_tira: usize) {
    rolo(|r| r.i = (inicio_da_tira(r.i, r.itens.len()) + na_tira).min(r.itens.len().saturating_sub(1)));
    mostrar(ui);
}

pub fn atual() -> Option<PathBuf> {
    rolo(|r| r.itens.get(r.i).cloned())
}

fn tira(ui: &App) {
    let v: Vec<Tira> = rolo(|r| {
        let ini = inicio_da_tira(r.i, r.itens.len());
        r.itens
            .iter()
            .enumerate()
            .skip(ini)
            .take(TIRA)
            .map(|(k, p)| Tira {
                imagem: r.minis.get(p).cloned().unwrap_or_default(),
                tem: r.minis.contains_key(p),
                atual: k == r.i,
                tipo: if arquivos::is_video(p) { 1 } else if arquivos::is_pdf(p) { 2 } else { 0 },
                nome: p.file_name().unwrap_or_default().to_string_lossy().as_ref().into(),
            })
            .collect()
    });
    ui.set_rolo_tira(ModelRc::new(VecModel::from(v)));
}

fn mostrar(ui: &App) {
    let (p, n, i, g) = rolo(|r| {
        r.geracao += 1;
        (r.itens.get(r.i).cloned(), r.itens.len(), r.i, r.geracao)
    });
    ui.set_rolo_total(n as i32);
    ui.set_rolo_posicao(i as i32);
    ui.set_rolo_tem_imagem(false);
    tira(ui);
    let Some(p) = p else { return };
    ui.set_rolo_nome(p.file_name().unwrap_or_default().to_string_lossy().as_ref().into());
    ui.set_rolo_tipo(if arquivos::is_video(&p) { 1 } else if arquivos::is_pdf(&p) { 2 } else { 0 });
    // A imagem grande primeiro, depois as miniaturas que faltam na tira.
    let faltam: Vec<PathBuf> = rolo(|r| {
        let ini = inicio_da_tira(r.i, r.itens.len());
        let v: Vec<PathBuf> =
            r.itens.iter().skip(ini).take(TIRA).filter(|p| !r.pedidas.contains(*p)).cloned().collect();
        r.pedidas.extend(v.iter().cloned());
        v
    });
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let q = imagem_de(&p).map(|q| para_slint(&q.reduzido(1600, 1600)));
        let _ = weak.upgrade_in_event_loop(move |ui| {
            if rolo(|r| r.geracao) == g {
                ui.set_rolo_ilegivel(q.is_none());
                if let Some(q) = q {
                    ui.set_rolo_imagem(Image::from_rgb8(q));
                    ui.set_rolo_tem_imagem(true);
                }
            }
        });
        for p in faltam {
            let Some(b) = imagem_de(&p).map(|q| para_slint(&q.reduzido(96, 96))) else { continue };
            let _ = weak.upgrade_in_event_loop(move |ui| {
                if ui.get_rolo_aberto() {
                    rolo(|r| r.minis.insert(p, Image::from_rgb8(b)));
                    tira(&ui);
                }
            });
        }
    });
}

/// Manda o item atual para a Lixeira (a confirmação já foi dada).
pub fn apagar(ui: &App) {
    ui.set_rolo_apagar(false);
    let Some(p) = atual() else { return };
    let i = rolo(|r| r.i);
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let r = arquivos::apagar(&p);
        let _ = weak.upgrade_in_event_loop(move |ui| {
            match r {
                Ok(()) => show_toast(&ui, "Foi para a Lixeira.", false),
                Err(e) => show_toast(&ui, &format!("Não foi possível apagar: {e}."), true),
            }
            recarregar(&ui, Some(i));
            crate::load_last_thumbnail(&ui);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tira_acompanha_o_item() {
        assert_eq!(inicio_da_tira(0, 3), 0);
        assert_eq!(inicio_da_tira(2, 3), 0);
        assert_eq!(inicio_da_tira(10, 40), 6);
        assert_eq!(inicio_da_tira(39, 40), 31);
    }
}
