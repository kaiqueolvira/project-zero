//! Modos Documento e Quadro: acha as bordas do papel (ou da lousa) com visão clássica
//! (gradiente + transformada de Hough, sem IA), corrige a perspectiva pelos quatro cantos e
//! melhora o contraste.

use crate::quadro::{Gray, Quadro};

/// Cantos em fração do quadro (0..1): alto-esquerda, alto-direita, baixo-direita, baixo-esquerda.
pub type Cantos = [(f32, f32); 4];

/// Cantos usados quando nada foi achado: quase o quadro inteiro, para a pessoa ajustar à mão.
pub const CANTOS_PADRAO: Cantos = [(0.05, 0.05), (0.95, 0.05), (0.95, 0.95), (0.05, 0.95)];

struct Bordas {
    w: usize,
    h: usize,
    /// Direção do gradiente (0..180 graus) onde há borda; 255 onde não há.
    dir: Vec<u8>,
    pontos: Vec<(usize, usize, u8)>,
}

fn borrar(g: &Gray) -> Vec<f32> {
    let (w, h) = (g.width, g.height);
    let mut v: Vec<f32> = g.data.iter().map(|x| *x as f32).collect();
    for _ in 0..2 {
        let o = v.clone();
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let i = y * w + x;
                v[i] = (o[i] * 4.0
                    + (o[i - 1] + o[i + 1] + o[i - w] + o[i + w]) * 2.0
                    + o[i - w - 1]
                    + o[i - w + 1]
                    + o[i + w - 1]
                    + o[i + w + 1])
                    / 16.0;
            }
        }
    }
    v
}

fn bordas(g: &Gray) -> Bordas {
    let (w, h) = (g.width, g.height);
    let v = borrar(g);
    let mut forca = vec![0f32; w * h];
    let mut ang = vec![0f32; w * h];
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let p = |dx: isize, dy: isize| v[((y as isize + dy) * w as isize + x as isize + dx) as usize];
            let gx = p(1, -1) + 2.0 * p(1, 0) + p(1, 1) - p(-1, -1) - 2.0 * p(-1, 0) - p(-1, 1);
            let gy = p(-1, 1) + 2.0 * p(0, 1) + p(1, 1) - p(-1, -1) - 2.0 * p(0, -1) - p(1, -1);
            forca[y * w + x] = gx.hypot(gy);
            ang[y * w + x] = gy.atan2(gx).to_degrees().rem_euclid(180.0);
        }
    }
    let mut ordenada: Vec<f32> = forca.iter().copied().filter(|f| *f > 0.5).collect();
    ordenada.sort_by(f32::total_cmp);
    let corte = ordenada.get(ordenada.len() * 80 / 100).copied().unwrap_or(0.0).clamp(24.0, 160.0);
    let mut dir = vec![255u8; w * h];
    let mut pontos = Vec::new();
    for y in 2..h - 2 {
        for x in 2..w - 2 {
            let i = y * w + x;
            if forca[i] < corte {
                continue;
            }
            // Só o ponto mais forte na direção do gradiente (linha fina).
            let a = ang[i];
            let (dx, dy): (isize, isize) = match a {
                a if !(22.5..157.5).contains(&a) => (1, 0),
                a if a < 67.5 => (1, 1),
                a if a < 112.5 => (0, 1),
                _ => (-1, 1),
            };
            let viz = |s: isize| forca[(i as isize + s * (dy * w as isize + dx)) as usize];
            if forca[i] >= viz(1) && forca[i] > viz(-1) {
                let d = (a.round() as u32 % 180) as u8;
                dir[i] = d;
                pontos.push((x, y, d));
            }
        }
    }
    Bordas { w, h, dir, pontos }
}

/// Reta na forma normal: `x·cos + y·sen = rho`.
#[derive(Clone, Copy)]
struct Reta {
    graus: i32,
    rho: f32,
}

impl Reta {
    fn cs(&self) -> (f32, f32) {
        let t = (self.graus as f32).to_radians();
        (t.cos(), t.sin())
    }
    fn cruza(&self, o: &Reta) -> Option<(f32, f32)> {
        let ((a, b), (c, d)) = (self.cs(), o.cs());
        let det = a * d - b * c;
        (det.abs() > 0.2).then(|| ((self.rho * d - b * o.rho) / det, (a * o.rho - self.rho * c) / det))
    }
}

fn retas(b: &Bordas) -> Vec<Reta> {
    let diag = (b.w as f32).hypot(b.h as f32) as i32 + 2;
    let nr = (diag * 2 + 1) as usize;
    let mut votos = vec![0u16; 180 * nr];
    let tab: Vec<(f32, f32)> = (0..180).map(|a| ((a as f32).to_radians().cos(), (a as f32).to_radians().sin())).collect();
    for (x, y, d) in &b.pontos {
        for k in -3..=3 {
            let a = (*d as i32 + k).rem_euclid(180) as usize;
            let r = *x as f32 * tab[a].0 + *y as f32 * tab[a].1;
            votos[a * nr + (r.round() as i32 + diag) as usize] += 1;
        }
    }
    let minimo = (b.w.min(b.h) / 6) as u32;
    let mut out: Vec<Reta> = Vec::new();
    // Soma de vizinhos em rho: a borda real raramente cai toda numa casa só.
    let soma = |v: &[u16], a: usize, r: usize| -> u32 {
        v[a * nr + r] as u32 * 2 + v[a * nr + r - 1] as u32 + v[a * nr + r + 1] as u32
    };
    let (mut nh, mut nv) = (0, 0);
    for _ in 0..40 {
        let mut melhor = (0, 0, 0);
        for a in 0..180 {
            for r in 1..nr - 1 {
                if votos[a * nr + r] > 0 {
                    let s = soma(&votos, a, r);
                    if s > melhor.0 {
                        melhor = (s, a, r);
                    }
                }
            }
        }
        let (s, a, r) = melhor;
        if s / 2 < minimo || out.len() >= 20 {
            break;
        }
        let horizontal = (45..135).contains(&a);
        let conta = if horizontal { &mut nh } else { &mut nv };
        if *conta < 9 {
            *conta += 1;
            out.push(Reta { graus: a as i32, rho: r as f32 - diag as f32 });
        }
        for da in -6i32..=6 {
            let bruto = a as i32 + da;
            let (na, sinal) = if (0..180).contains(&bruto) { (bruto, 1) } else { (bruto.rem_euclid(180), -1) };
            for dr in -5i32..=5 {
                let rr = (r as i32 - diag) * sinal + dr + diag;
                if (0..nr as i32).contains(&rr) {
                    votos[na as usize * nr + rr as usize] = 0;
                }
            }
        }
    }
    out
}

/// Fração do lado que tem borda de verdade por baixo, na direção certa.
fn apoio(b: &Bordas, p: (f32, f32), q: (f32, f32), graus: i32) -> f32 {
    let n = ((q.0 - p.0).hypot(q.1 - p.1) / 2.0).ceil().max(4.0) as usize;
    let mut bons = 0;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let (x, y) = ((p.0 + (q.0 - p.0) * t).round() as i32, (p.1 + (q.1 - p.1) * t).round() as i32);
        let tem = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))).any(|(dx, dy)| {
            let (x, y) = (x + dx, y + dy);
            if x < 0 || y < 0 || x >= b.w as i32 || y >= b.h as i32 {
                return false;
            }
            let d = b.dir[y as usize * b.w + x as usize];
            d != 255 && {
                let dif = (d as i32 - graus).rem_euclid(180);
                dif.min(180 - dif) <= 20
            }
        });
        bons += tem as usize;
    }
    bons as f32 / n as f32
}

fn area(c: &[(f32, f32); 4]) -> f32 {
    (0..4).map(|i| { let (a, b) = (c[i], c[(i + 1) % 4]); a.0 * b.1 - b.0 * a.1 }).sum::<f32>() / 2.0
}

/// `true` se os quatro cantos formam um quadrilátero convexo, na ordem horária.
pub fn convexo(c: &Cantos) -> bool {
    (0..4).all(|i| {
        let (a, b, d) = (c[i], c[(i + 1) % 4], c[(i + 2) % 4]);
        (b.0 - a.0) * (d.1 - b.1) - (b.1 - a.1) * (d.0 - b.0) > 1e-5
    })
}

/// Procura o papel ou a lousa. `None` quando não há quatro lados convincentes.
pub fn detectar(g: &Gray) -> Option<Cantos> {
    if g.width < 40 || g.height < 40 || g.data.len() < g.width * g.height {
        return None;
    }
    let b = bordas(g);
    let rs = retas(&b);
    let (hs, vs): (Vec<Reta>, Vec<Reta>) = rs.into_iter().partition(|r| (45..135).contains(&r.graus));
    let (w, h) = (b.w as f32, b.h as f32);
    let y_no_meio = |r: &Reta| { let (c, s) = r.cs(); (r.rho - w / 2.0 * c) / s };
    let x_no_meio = |r: &Reta| { let (c, s) = r.cs(); (r.rho - h / 2.0 * s) / c };
    let mut melhor: Option<(f32, [(f32, f32); 4])> = None;
    for (i, h1) in hs.iter().enumerate() {
        for h2 in &hs[i + 1..] {
            let (cima, baixo) = if y_no_meio(h1) < y_no_meio(h2) { (h1, h2) } else { (h2, h1) };
            for (j, v1) in vs.iter().enumerate() {
                for v2 in &vs[j + 1..] {
                    let (esq, dir) = if x_no_meio(v1) < x_no_meio(v2) { (v1, v2) } else { (v2, v1) };
                    let (Some(a), Some(bb), Some(c), Some(d)) =
                        (cima.cruza(esq), cima.cruza(dir), baixo.cruza(dir), baixo.cruza(esq))
                    else {
                        continue;
                    };
                    let q = [a, bb, c, d];
                    let fora = |p: &(f32, f32)| p.0 < -2.0 || p.1 < -2.0 || p.0 > w + 1.0 || p.1 > h + 1.0;
                    if q.iter().any(fora) {
                        continue;
                    }
                    let ar = area(&q) / (w * h);
                    if ar < 0.1 || !convexo(&q.map(|p| (p.0 / w, p.1 / h))) {
                        continue;
                    }
                    let l = [
                        apoio(&b, a, bb, cima.graus),
                        apoio(&b, bb, c, dir.graus),
                        apoio(&b, c, d, baixo.graus),
                        apoio(&b, d, a, esq.graus),
                    ];
                    let (min, med) = (l.iter().copied().fold(1.0, f32::min), l.iter().sum::<f32>() / 4.0);
                    if min < 0.45 || med < 0.65 {
                        continue;
                    }
                    let nota = min + med + ar * 0.5;
                    if melhor.is_none_or(|(n, _)| nota > n) {
                        melhor = Some((nota, q));
                    }
                }
            }
        }
    }
    // O ponto `i` da grade cobre de `i` a `i + 1`: o meio dele é `i + 0,5`.
    melhor.map(|(_, q)| q.map(|p| (((p.0 + 0.5) / w).clamp(0.0, 1.0), ((p.1 + 0.5) / h).clamp(0.0, 1.0))))
}

/// Acerta os cantos ao ponto numa imagem maior: em cada lado procura, atravessado, onde a luz
/// muda mais, e refaz a reta com esses pontos. Se algo não fechar, devolve os cantos como vieram.
pub fn refinar(g: &Gray, c: Cantos) -> Cantos {
    const N: usize = 64;
    let (w, h) = (g.width as f32, g.height as f32);
    let luz = |x: f32, y: f32| -> f32 {
        let (x, y) = (x.clamp(0.0, w - 1.001), y.clamp(0.0, h - 1.001));
        let (xi, yi, fx, fy) = (x as usize, y as usize, x.fract(), y.fract());
        let p = |a: usize, b: usize| g.data[b.min(g.height - 1) * g.width + a.min(g.width - 1)] as f32;
        (p(xi, yi) * (1.0 - fx) + p(xi + 1, yi) * fx) * (1.0 - fy) + (p(xi, yi + 1) * (1.0 - fx) + p(xi + 1, yi + 1) * fx) * fy
    };
    let raio = (g.width / 100).clamp(3, 16) as i32;
    let mediana = |v: &mut Vec<f32>| -> f32 {
        v.sort_by(f32::total_cmp);
        v[v.len() / 2]
    };
    let mut retas = [((0f32, 0f32), (0f32, 0f32)); 4];
    for i in 0..4 {
        let (a, b) = (c[i], c[(i + 1) % 4]);
        let (a, b) = ((a.0 * w - 0.5, a.1 * h - 0.5), (b.0 * w - 0.5, b.1 * h - 0.5));
        let l = (b.0 - a.0).hypot(b.1 - a.1);
        if l < 20.0 {
            return c;
        }
        let n = (-(b.1 - a.1) / l, (b.0 - a.0) / l);
        let mut pts: Vec<(f32, f32)> = Vec::with_capacity(N);
        for k in 0..N {
            let t = 0.06 + 0.88 * k as f32 / (N - 1) as f32;
            let p = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            let em = |d: f32| luz(p.0 + n.0 * d, p.1 + n.1 * d);
            let melhor = (-raio * 2..=raio * 2)
                .map(|d| d as f32 / 2.0)
                .map(|d| ((em(d + 1.0) + em(d + 2.0) - em(d - 1.0) - em(d - 2.0)).abs(), d))
                .max_by(|x, y| x.0.total_cmp(&y.0));
            if let Some((_, d)) = melhor.filter(|m| m.0 > 16.0) {
                pts.push((t, d));
            }
        }
        if pts.len() < N / 3 {
            return c;
        }
        // Inclinação e deslocamento pelas medianas (Theil-Sen): letras e sombras não puxam a reta.
        let mut incl: Vec<f32> = (0..pts.len())
            .flat_map(|x| (x + 1..pts.len()).map(move |y| (x, y)))
            .filter(|&(x, y)| pts[y].0 - pts[x].0 > 0.15)
            .map(|(x, y)| (pts[y].1 - pts[x].1) / (pts[y].0 - pts[x].0))
            .collect();
        if incl.is_empty() {
            return c;
        }
        let m = mediana(&mut incl);
        let o = mediana(&mut pts.iter().map(|p| p.1 - m * p.0).collect());
        retas[i] = ((a.0 + n.0 * o, a.1 + n.1 * o), (b.0 + n.0 * (o + m), b.1 + n.1 * (o + m)));
    }
    let mut r = c;
    for (i, r) in r.iter_mut().enumerate() {
        // O canto `i` é o cruzamento do lado que chega com o que sai.
        let ((p, p2), (q, q2)) = (retas[(i + 3) % 4], retas[i]);
        let (d, e) = ((p2.0 - p.0, p2.1 - p.1), (q2.0 - q.0, q2.1 - q.1));
        let det = d.0 * e.1 - d.1 * e.0;
        if det.abs() < 1e-3 {
            return c;
        }
        let t = ((q.0 - p.0) * e.1 - (q.1 - p.1) * e.0) / det;
        *r = (((p.0 + d.0 * t + 0.5) / w).clamp(0.0, 1.0), ((p.1 + d.1 * t + 0.5) / h).clamp(0.0, 1.0));
    }
    if convexo(&r) { r } else { c }
}

/// Matriz que leva o retângulo `w` × `h` ao quadrilátero `c` (resolve 8 equações).
fn homografia(w: f64, h: f64, c: &[(f64, f64); 4]) -> Option<[f64; 9]> {
    let de = [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)];
    let mut m = [[0f64; 9]; 8];
    for i in 0..4 {
        let ((x, y), (u, v)) = (de[i], c[i]);
        m[i * 2] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u];
        m[i * 2 + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v];
    }
    for i in 0..8 {
        let p = (i..8).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs()))?;
        if m[p][i].abs() < 1e-12 {
            return None;
        }
        m.swap(i, p);
        for j in 0..8 {
            if j != i {
                let f = m[j][i] / m[i][i];
                let linha = m[i];
                m[j].iter_mut().zip(linha).for_each(|(a, b)| *a -= f * b);
            }
        }
    }
    let mut r = [1.0; 9];
    for i in 0..8 {
        r[i] = m[i][8] / m[i][i];
    }
    Some(r)
}

/// Endireita o que está dentro dos cantos. `max` limita o lado maior da saída.
pub fn corrigir(q: &Quadro, cantos: &Cantos, max: usize) -> Option<Quadro> {
    if !convexo(cantos) || q.w < 2 || q.h < 2 {
        return None;
    }
    let c = cantos.map(|(x, y)| (x as f64 * q.w as f64, y as f64 * q.h as f64));
    let lado = |a: usize, b: usize| (c[a].0 - c[b].0).hypot(c[a].1 - c[b].1);
    let (mut w, mut h) = (lado(0, 1).max(lado(3, 2)), lado(0, 3).max(lado(1, 2)));
    if w < 8.0 || h < 8.0 {
        return None;
    }
    let e = (max as f64 / w.max(h)).min(1.0);
    (w, h) = ((w * e).round(), (h * e).round());
    let m = homografia(w, h, &c)?;
    let mut out = Quadro::novo(w as usize, h as usize);
    for y in 0..out.h {
        let yy = y as f64 + 0.5;
        for x in 0..out.w {
            let xx = x as f64 + 0.5;
            let d = m[6] * xx + m[7] * yy + m[8];
            let sx = ((m[0] * xx + m[1] * yy + m[2]) / d - 0.5).clamp(0.0, (q.w - 1) as f64) as f32;
            let sy = ((m[3] * xx + m[4] * yy + m[5]) / d - 0.5).clamp(0.0, (q.h - 1) as f64) as f32;
            let (xa, ya) = (sx as usize, sy as usize);
            let (xb, yb) = ((xa + 1).min(q.w - 1), (ya + 1).min(q.h - 1));
            let (fx, fy) = (sx - xa as f32, sy - ya as f32);
            let (p, r, s, t) = (q.cor(xa, ya), q.cor(xb, ya), q.cor(xa, yb), q.cor(xb, yb));
            let mut o = [0u8; 3];
            for (k, v) in o.iter_mut().enumerate() {
                let cima = p[k] as f32 + (r[k] as f32 - p[k] as f32) * fx;
                let baixo = s[k] as f32 + (t[k] as f32 - s[k] as f32) * fx;
                *v = (cima + (baixo - cima) * fy).round() as u8;
            }
            out.por(x, y, o);
        }
    }
    Some(out)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filtro {
    Original,
    /// Papel branco, cores mantidas.
    Documento,
    PretoBranco,
    /// Lousa: fundo limpo e traços mais vivos.
    Quadro,
}

impl Filtro {
    pub fn de(i: i32) -> Self {
        match i {
            1 => Filtro::Documento,
            2 => Filtro::PretoBranco,
            3 => Filtro::Quadro,
            _ => Filtro::Original,
        }
    }
}

/// Cor do papel em cada pedaço da imagem: tira a sombra e a luz desigual.
fn fundo(q: &Quadro) -> (usize, usize, Vec<[f32; 3]>) {
    let (nx, ny) = ((q.w / 40).clamp(2, 32), (q.h / 40).clamp(2, 32));
    let mut cel = vec![[255f32; 3]; nx * ny];
    for cy in 0..ny {
        for cx in 0..nx {
            let (x0, x1) = (cx * q.w / nx, ((cx + 1) * q.w / nx).max(cx * q.w / nx + 1));
            let (y0, y1) = (cy * q.h / ny, ((cy + 1) * q.h / ny).max(cy * q.h / ny + 1));
            let mut hist = [[0u32; 256]; 3];
            let mut n = 0;
            for y in (y0..y1).step_by(((y1 - y0) / 24).max(1)) {
                for x in (x0..x1).step_by(((x1 - x0) / 24).max(1)) {
                    for (k, v) in q.cor(x, y).iter().enumerate() {
                        hist[k][*v as usize] += 1;
                    }
                    n += 1;
                }
            }
            for k in 0..3 {
                let mut falta = n / 8;
                for v in (0..256).rev() {
                    if hist[k][v] > falta {
                        cel[cy * nx + cx][k] = v as f32;
                        break;
                    }
                    falta -= hist[k][v];
                }
            }
        }
    }
    // Célula toda ocupada por figura ou letra grossa: vale o papel dos vizinhos (maior e depois
    // menor, para não puxar a parte clara para dentro da sombra) e, no fim, a média.
    let vizinhos = |c: &[[f32; 3]], junta: fn(f32, f32) -> f32, media: bool| -> Vec<[f32; 3]> {
        (0..nx * ny)
            .map(|i| {
                let (x, y) = (i % nx, i / nx);
                let viz = (y.saturating_sub(1)..=(y + 1).min(ny - 1))
                    .flat_map(|yy| (x.saturating_sub(1)..=(x + 1).min(nx - 1)).map(move |xx| c[yy * nx + xx]));
                let n = viz.clone().count() as f32;
                let s = viz.reduce(|a, b| [junta(a[0], b[0]), junta(a[1], b[1]), junta(a[2], b[2])]).unwrap_or(c[i]);
                if media { s.map(|v| v / n) } else { s }
            })
            .collect()
    };
    let m = vizinhos(&cel, f32::max, false);
    let m = vizinhos(&m, f32::min, false);
    (nx, ny, vizinhos(&m, |a, b| a + b, true))
}

pub fn filtrar(q: &Quadro, f: Filtro) -> Quadro {
    if f == Filtro::Original || q.w < 2 || q.h < 2 {
        return q.clone();
    }
    let (nx, ny, cel) = fundo(q);
    let mut out = Quadro::novo(q.w, q.h);
    let suave = |v: f32, a: f32, b: f32| { let t = ((v - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
    for y in 0..q.h {
        let gy = ((y as f32 + 0.5) * ny as f32 / q.h as f32 - 0.5).clamp(0.0, (ny - 1) as f32);
        let (ya, fy) = (gy as usize, gy.fract());
        let yb = (ya + 1).min(ny - 1);
        for x in 0..q.w {
            let gx = ((x as f32 + 0.5) * nx as f32 / q.w as f32 - 0.5).clamp(0.0, (nx - 1) as f32);
            let (xa, fx) = (gx as usize, gx.fract());
            let xb = (xa + 1).min(nx - 1);
            let p = q.cor(x, y);
            let mut v = [0f32; 3];
            for k in 0..3 {
                let l = |yy: usize| cel[yy * nx + xa][k] * (1.0 - fx) + cel[yy * nx + xb][k] * fx;
                let papel = (l(ya) * (1.0 - fy) + l(yb) * fy).max(24.0);
                v[k] = (p[k] as f32 / papel).min(1.0);
            }
            let luz = v[0] * 0.114 + v[1] * 0.587 + v[2] * 0.299;
            let r = match f {
                Filtro::PretoBranco => [suave(luz, 0.42, 0.82); 3],
                _ => {
                    let viva = if f == Filtro::Quadro { 1.7 } else { 1.1 };
                    let (a, b) = if f == Filtro::Quadro { (0.25, 0.88) } else { (0.10, 0.85) };
                    v.map(|c| ((luz + (c - luz) * viva - a) / (b - a)).clamp(0.0, 1.0))
                }
            };
            out.por(x, y, r.map(|c| (c * 255.0).round() as u8));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sintetico;

    fn perto(a: &Cantos, b: &Cantos, tol: f32) -> bool {
        a.iter().zip(b).all(|(p, q)| (p.0 - q.0).abs() < tol && (p.1 - q.1).abs() < tol)
    }

    #[test]
    fn acha_a_folha_inclinada_sobre_a_mesa() {
        for cantos in [
            [(0.25, 0.12), (0.72, 0.16), (0.78, 0.90), (0.18, 0.86)],
            [(0.10, 0.20), (0.85, 0.08), (0.92, 0.80), (0.15, 0.92)],
            [(0.33, 0.10), (0.62, 0.10), (0.62, 0.92), (0.33, 0.92)],
        ] {
            let q = sintetico::folha(640, 360, &cantos);
            let d = detectar(&q.cinza(320)).expect("a folha deveria ser achada");
            assert!(perto(&d, &cantos, 0.02), "{d:?} em vez de {cantos:?}");
            // O contorno da prévia, refinado na própria imagem reduzida.
            let r = refinar(&q.cinza(320), d);
            assert!(perto(&r, &cantos, 0.008), "prévia: {r:?} em vez de {cantos:?}");
            // Na foto inteira, erro de menos de 2 pontos.
            let q = sintetico::folha(1280, 720, &cantos);
            let r = refinar(&q.cinza(1280), d);
            assert!(perto(&r, &cantos, 0.0015), "{r:?} em vez de {cantos:?}");
        }
    }

    #[test]
    fn nada_onde_nao_ha_papel() {
        let liso = Gray { width: 320, height: 180, data: vec![90; 320 * 180] };
        assert_eq!(detectar(&liso), None);
        let t = crate::quadro::testes::textura(320, 180).cinza(320);
        assert_eq!(detectar(&t), None);
    }

    #[test]
    fn perspectiva_volta_a_ser_retangulo() {
        // Desenha um quadriculado de 4 cores em perspectiva e confere os quadrantes depois.
        let cantos: Cantos = [(0.2, 0.1), (0.8, 0.25), (0.9, 0.9), (0.1, 0.8)];
        let (w, h) = (400usize, 300usize);
        let c = cantos.map(|(x, y)| (x as f64 * w as f64, y as f64 * h as f64));
        let m = homografia(100.0, 100.0, &c).unwrap();
        let mut q = Quadro::novo(w, h);
        for y in 0..400 {
            for x in 0..400 {
                let (u, v) = (x as f64 / 4.0, y as f64 / 4.0);
                let d = m[6] * u + m[7] * v + 1.0;
                let (px, py) = ((m[0] * u + m[1] * v + m[2]) / d, (m[3] * u + m[4] * v + m[5]) / d);
                let cor = match (u < 50.0, v < 50.0) { (true, true) => [250, 0, 0], (false, true) => [0, 250, 0], (true, false) => [0, 0, 250], _ => [250, 250, 0] };
                q.por((px as usize).min(w - 1), (py as usize).min(h - 1), cor);
            }
        }
        let o = corrigir(&q, &cantos, 2000).unwrap();
        assert!(o.w > 200 && o.h > 150);
        for (fx, fy, k) in [(0.25, 0.25, 0), (0.75, 0.25, 1), (0.25, 0.75, 2)] {
            let p = o.cor((o.w as f32 * fx) as usize, (o.h as f32 * fy) as usize);
            assert!(p[k] > 180 && p[(k + 1) % 3] < 80, "{fx},{fy}: {p:?}");
        }
        assert_eq!(corrigir(&q, &cantos, 100).unwrap().w.max(corrigir(&q, &cantos, 100).unwrap().h), 100);
    }

    #[test]
    fn cantos_cruzados_sao_recusados() {
        let q = Quadro::novo(100, 100);
        let ruins: Cantos = [(0.9, 0.1), (0.1, 0.1), (0.9, 0.9), (0.1, 0.9)];
        assert!(!convexo(&ruins));
        assert!(corrigir(&q, &ruins, 500).is_none());
        assert!(convexo(&CANTOS_PADRAO));
    }

    #[test]
    fn filtros_tiram_a_sombra() {
        // Papel com sombra forte de um lado e um traço escuro.
        let mut q = Quadro::novo(400, 300);
        for y in 0..300 {
            for x in 0..400 {
                let luz = 0.4 + 0.6 * x as f32 / 400.0;
                let v = if (140..150).contains(&y) { 40.0 } else { 235.0 };
                q.por(x, y, [(v * luz) as u8; 3]);
            }
        }
        for f in [Filtro::Documento, Filtro::PretoBranco, Filtro::Quadro] {
            let o = filtrar(&q, f);
            for x in [30, 200, 380] {
                assert!(o.cor(x, 60)[0] > 235, "{f:?} papel em {x}: {:?}", o.cor(x, 60));
                assert!(o.cor(x, 145)[0] < 70, "{f:?} traço em {x}: {:?}", o.cor(x, 145));
            }
        }
        assert_eq!(filtrar(&q, Filtro::Original), q);
    }
}
