//! Motor do Paint, sem nenhuma interface: tudo aqui é lógica pura e testada.

pub mod arquivo;
pub mod balde;
pub mod caixa;
pub mod cor;
pub mod documento;
pub mod estudio;
pub mod forma;
pub mod fundo;
pub mod historico;
pub mod img;
pub mod impressao;
pub mod pincel;
pub mod ret;
pub mod selecao;
pub mod texto;
pub mod transforma;
pub mod vista;

pub use img::{Img, Px};
pub use ret::Ret;

/// Maior lado e maior número de pixels aceitos (400 MB por camada).
pub const MAX_LADO: i32 = 30_000;
pub const MAX_PX: i64 = 100_000_000;

/// Confere um tamanho de tela antes de reservar memória.
pub fn tamanho_ok(w: i64, h: i64) -> Result<(), String> {
    if w < 1 || h < 1 {
        return Err("A imagem precisa ter pelo menos 1 × 1 pixel.".into());
    }
    if w > MAX_LADO as i64 || h > MAX_LADO as i64 || w * h > MAX_PX {
        return Err(format!("{w} × {h} é grande demais: o limite é {MAX_LADO} px por lado e 100 megapixels."));
    }
    Ok(())
}

/// Divide as linhas de `buf` entre as threads quando vale a pena. `f(y, linha)`.
pub(crate) fn por_linha<T: Send, F: Fn(usize, &mut [T]) + Sync>(buf: &mut [T], w: usize, f: F) {
    por_linha_area(buf, w, buf.len() as i64, f)
}
/// Igual, quando só `area` pixels das linhas são tocados: criar threads para um pincel pequeno
/// numa imagem larga custa muito mais do que pintar.
pub(crate) fn por_linha_area<T: Send, F: Fn(usize, &mut [T]) + Sync>(buf: &mut [T], w: usize, area: i64, f: F) {
    if w == 0 || buf.is_empty() {
        return;
    }
    let h = buf.len() / w;
    let n = if area < 200_000 { 1 } else { std::thread::available_parallelism().map_or(1, |n| n.get()).min(8) };
    if n <= 1 {
        for (y, l) in buf.chunks_mut(w).enumerate() {
            f(y, l);
        }
        return;
    }
    let faixa = h.div_ceil(n);
    std::thread::scope(|s| {
        for (i, pedaco) in buf.chunks_mut(faixa * w).enumerate() {
            let f = &f;
            s.spawn(move || {
                for (y, l) in pedaco.chunks_mut(w).enumerate() {
                    f(i * faixa + y, l);
                }
            });
        }
    });
}

/// Como `por_linha`, mas um item por vez, em paralelo só quando `muitos`.
pub(crate) fn por_linha_n<T: Send, F: Fn(usize, &mut T) + Sync>(itens: &mut [T], muitos: bool, f: F) {
    let n = if muitos { std::thread::available_parallelism().map_or(1, |n| n.get()).min(8) } else { 1 };
    let faixa = itens.len().div_ceil(n).max(1);
    if n <= 1 {
        itens.iter_mut().enumerate().for_each(|(i, t)| f(i, t));
        return;
    }
    std::thread::scope(|s| {
        for (k, p) in itens.chunks_mut(faixa).enumerate() {
            let f = &f;
            s.spawn(move || p.iter_mut().enumerate().for_each(|(i, t)| f(k * faixa + i, t)));
        }
    });
}
