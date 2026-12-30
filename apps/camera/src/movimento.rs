//! Quanto a imagem andou entre dois quadros (correlação normalizada em pirâmide, sem IA) e a
//! estabilização digital, que usa essa medida para compensar o tremor da mão ou da mesa.

use crate::quadro::{Gray, Quadro};

/// O que estava em `p` no quadro A aparece em `p + (dx, dy)` no quadro B. `nota` vai de 0 a 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mov {
    pub dx: f32,
    pub dy: f32,
    pub nota: f32,
}

fn metade(g: &Gray) -> Gray {
    let (w, h) = (g.width / 2, g.height / 2);
    let mut data = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let i = y * 2 * g.width + x * 2;
            let s = g.data[i] as u16 + g.data[i + 1] as u16 + g.data[i + g.width] as u16 + g.data[i + g.width + 1] as u16;
            data.push((s / 4) as u8);
        }
    }
    Gray { width: w, height: h, data }
}

/// Correlação normalizada (média zero) na parte em comum. Não liga para mudança de brilho.
fn correlacao(a: &Gray, b: &Gray, dx: i32, dy: i32) -> f32 {
    let (w, h) = (a.width as i32, a.height as i32);
    let (x0, x1) = (0.max(-dx), w.min(w - dx));
    let (y0, y1) = (0.max(-dy), h.min(h - dy));
    if (x1 - x0) * 4 < w || (y1 - y0) * 4 < h {
        return -1.0;
    }
    let (mut sa, mut sb, mut saa, mut sbb, mut sab) = (0i64, 0i64, 0i64, 0i64, 0i64);
    // Em imagem grande, linha sim, linha não.
    let passo = if h > 60 { 2 } else { 1 };
    let mut linhas = 0i64;
    let mut y = y0;
    while y < y1 {
        let la = &a.data[(y * w + x0) as usize..(y * w + x1) as usize];
        let lb = &b.data[((y + dy) * w + x0 + dx) as usize..((y + dy) * w + x1 + dx) as usize];
        let (mut ta, mut tb, mut taa, mut tbb, mut tab) = (0i32, 0i32, 0i32, 0i32, 0i32);
        for (p, q) in la.iter().zip(lb) {
            let (p, q) = (*p as i32, *q as i32);
            ta += p;
            tb += q;
            taa += p * p;
            tbb += q * q;
            tab += p * q;
        }
        sa += ta as i64;
        sb += tb as i64;
        saa += taa as i64;
        sbb += tbb as i64;
        sab += tab as i64;
        linhas += 1;
        y += passo;
    }
    let n = (linhas * (x1 - x0) as i64) as f64;
    let va = saa as f64 - (sa as f64).powi(2) / n;
    let vb = sbb as f64 - (sb as f64).powi(2) / n;
    if va < n * 2.0 || vb < n * 2.0 {
        return 0.0; // imagem lisa: não dá para medir
    }
    ((sab as f64 - sa as f64 * sb as f64 / n) / (va * vb).sqrt()) as f32
}

/// Mede o deslocamento, procurando até `max_dx` × `max_dy` pontos para cada lado.
pub fn estimar(a: &Gray, b: &Gray, max_dx: usize, max_dy: usize) -> Mov {
    if a.width != b.width || a.height != b.height || a.width < 16 || a.height < 16 {
        return Mov::default();
    }
    let mut niveis = vec![(a.clone(), b.clone())];
    while niveis.last().is_some_and(|(g, _)| g.width > 90 && g.height > 40) {
        let (x, y) = niveis.last().map(|(x, y)| (metade(x), metade(y))).unwrap_or_default();
        niveis.push((x, y));
    }
    let e = 1i32 << (niveis.len() - 1);
    let (mut rx, mut ry) = (max_dx as i32 / e + 1, max_dy as i32 / e + 1);
    let (mut cx, mut cy, mut nota) = (0, 0, -1.0);
    for (i, (g, k)) in niveis.iter().rev().enumerate() {
        if i > 0 {
            (cx, cy) = (cx * 2, cy * 2);
            (rx, ry) = (2, 2);
            nota = -1.0;
        }
        let (bx, by) = (cx, cy);
        for dy in by - ry..=by + ry {
            for dx in bx - rx..=bx + rx {
                let c = correlacao(g, k, dx, dy);
                if c > nota {
                    (cx, cy, nota) = (dx, dy, c);
                }
            }
        }
    }
    let (g, k) = &niveis[0];
    // Vértice da parábola: fração de ponto.
    let fino = |m: f32, p: f32| {
        let d = m - 2.0 * nota + p;
        if d < -1e-6 { ((m - p) / (2.0 * d)).clamp(-0.5, 0.5) } else { 0.0 }
    };
    let fx = fino(correlacao(g, k, cx - 1, cy), correlacao(g, k, cx + 1, cy));
    let fy = fino(correlacao(g, k, cx, cy - 1), correlacao(g, k, cx, cy + 1));
    Mov { dx: cx as f32 + fx, dy: cy as f32 + fy, nota: nota.max(0.0) }
}

/// Estabilização digital: segue o caminho suave da câmera e desloca a janela de recorte.
#[derive(Default)]
pub struct Estabilizador {
    anterior: Option<Gray>,
    /// Caminho medido e caminho suavizado, em pontos do quadro inteiro.
    caminho: (f32, f32),
    suave: (f32, f32),
}

/// Quanto de cada lado do quadro fica reservado para compensar o tremor.
pub const MARGEM: f32 = 0.06;

impl Estabilizador {
    /// Recebe o próximo quadro e devolve quanto a janela de recorte deve andar.
    pub fn passo(&mut self, q: &Quadro) -> (f32, f32) {
        let g = q.cinza(160);
        let e = q.w as f32 / g.width as f32;
        if let Some(a) = self.anterior.as_ref().filter(|a| a.width == g.width && a.height == g.height) {
            let m = estimar(a, &g, 14, 14);
            if m.nota > 0.4 {
                self.caminho.0 += m.dx * e;
                self.caminho.1 += m.dy * e;
            }
        }
        self.anterior = Some(g);
        let eixo = |c: f32, s: &mut f32, lim: f32| {
            *s += (c - *s) * 0.08;
            // Movimento de propósito (virar a câmera): o caminho suave acompanha.
            *s = s.clamp(c - lim, c + lim);
            c - *s
        };
        (
            eixo(self.caminho.0, &mut self.suave.0, q.w as f32 * MARGEM),
            eixo(self.caminho.1, &mut self.suave.1, q.h as f32 * MARGEM),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quadro::{Recorte, enquadrar, recortar, testes::textura};

    fn janela(q: &Quadro, x: f32, y: f32, w: usize, h: usize) -> Quadro {
        let mut o = Quadro::novo(w, h);
        recortar(q, &Recorte { x, y, w: w as f32, h: h as f32 }, &mut o);
        o
    }

    #[test]
    fn mede_deslocamento_mesmo_com_brilho_diferente() {
        let t = textura(700, 300);
        let a = janela(&t, 100.0, 60.0, 320, 180).cinza(320);
        for (dx, dy) in [(0, 0), (37, -6), (-90, 11), (130, 0)] {
            let mut b = janela(&t, 100.0 + 0.0 - dx as f32 + 0.0, 60.0 - dy as f32, 320, 180).cinza(320);
            if dx == 130 {
                continue; // fora da textura
            }
            for v in &mut b.data {
                *v = (*v as f32 * 0.6 + 20.0) as u8;
            }
            let m = estimar(&a, &b, 140, 30);
            assert!((m.dx - dx as f32).abs() < 1.0 && (m.dy - dy as f32).abs() < 1.0, "{dx},{dy}: {m:?}");
            assert!(m.nota > 0.9);
        }
    }

    #[test]
    fn imagem_lisa_nao_inventa_movimento() {
        let g = Gray { width: 160, height: 90, data: vec![120; 160 * 90] };
        assert_eq!(estimar(&g, &g, 14, 14).nota, 0.0);
    }

    #[test]
    fn estabilizador_reduz_o_tremor() {
        let t = textura(520, 320);
        let mut e = Estabilizador::default();
        let mut s = 7u32;
        let (mut antes, mut depois): (Vec<f32>, Vec<f32>) = (vec![], vec![]);
        for i in 0..40 {
            s = s.wrapping_mul(1103515245).wrapping_add(12345);
            let tremor = ((s >> 16) % 13) as f32 - 6.0;
            let q = janela(&t, 60.0 + tremor, 40.0, 320, 180);
            let d = e.passo(&q);
            let (r, ..) = enquadrar(320, 180, None, 1.0, MARGEM, d);
            if i > 10 {
                // Posição do recorte na cena: sem estabilizar é o tremor puro.
                antes.push(tremor);
                depois.push(tremor + r.x);
            }
        }
        let desvio = |v: &[f32]| {
            let m = v.iter().sum::<f32>() / v.len() as f32;
            (v.iter().map(|x| (x - m).powi(2)).sum::<f32>() / v.len() as f32).sqrt()
        };
        assert!(desvio(&depois) < desvio(&antes) * 0.35, "{} -> {}", desvio(&antes), desvio(&depois));
    }
}
