//! HDR: junta várias fotos da mesma cena, tiradas com exposições diferentes, ficando com a
//! parte bem exposta de cada uma (contas clássicas, sem IA).
//!
//! A luz de cada ponto é a média das exposições, que sempre cresce com a luz da cena, passada por
//! uma única curva de tons para a foto toda. Por isso não nasce halo em volta de bordas fortes,
//! como acontece ao misturar as fotos por pirâmide. O realce do detalhe usa um filtro que
//! respeita bordas, e a cor vem de quem está bem exposto em cada ponto.

use crate::movimento;
use crate::quadro::Quadro;

/// Imagem de um canal em ponto flutuante.
struct Plano {
    w: usize,
    h: usize,
    d: Vec<f32>,
}

impl Plano {
    /// Média numa janela quadrada de raio `r` (menor na beirada), em tempo que não depende de `r`.
    fn media(&self, r: usize) -> Plano {
        let (w, h) = (self.w, self.h);
        let mut meio = vec![0f32; w * h];
        for (o, l) in meio.chunks_exact_mut(w).zip(self.d.chunks_exact(w)) {
            let mut soma: f64 = l[..r.min(w)].iter().map(|v| *v as f64).sum();
            for x in 0..w {
                if x + r < w {
                    soma += l[x + r] as f64;
                }
                if x > r {
                    soma -= l[x - r - 1] as f64;
                }
                o[x] = (soma / ((x + r).min(w - 1) + 1 - x.saturating_sub(r)) as f64) as f32;
            }
        }
        let mut soma = vec![0f64; w];
        let junta = |soma: &mut [f64], y: usize, k: f64| {
            soma.iter_mut().zip(&meio[y * w..(y + 1) * w]).for_each(|(s, v)| *s += k * *v as f64)
        };
        (0..r.min(h)).for_each(|y| junta(&mut soma, y, 1.0));
        let mut d = vec![0f32; w * h];
        for y in 0..h {
            if y + r < h {
                junta(&mut soma, y + r, 1.0);
            }
            if y > r {
                junta(&mut soma, y - r - 1, -1.0);
            }
            let n = ((y + r).min(h - 1) + 1 - y.saturating_sub(r)) as f64;
            d[y * w..(y + 1) * w].iter_mut().zip(&soma).for_each(|(o, s)| *o = (s / n) as f32);
        }
        Plano { w, h, d }
    }
}

/// Reta `a·luz + b` de cada pedaço (filtro guiado de He, em 1/`E` do tamanho): alisa textura e
/// deixa as bordas fortes como estão.
struct Guia {
    a: Plano,
    b: Plano,
}

/// Quantas vezes a guia é menor que a foto.
const E: usize = 4;

impl Guia {
    fn nova(luz: &[f32], w: usize, h: usize) -> Guia {
        let (gw, gh) = (w.div_ceil(E), h.div_ceil(E));
        let mut p = Plano { w: gw, h: gh, d: vec![0.0; gw * gh] };
        for gy in 0..gh {
            for gx in 0..gw {
                let (x1, y1) = (((gx + 1) * E).min(w), ((gy + 1) * E).min(h));
                let (mut s, mut n) = (0.0, 0.0);
                for y in gy * E..y1 {
                    for v in &luz[y * w + gx * E..y * w + x1] {
                        s += v;
                        n += 1.0;
                    }
                }
                p.d[gy * gw + gx] = s / n;
            }
        }
        let r = (gw / 40).max(2);
        let m = p.media(r);
        p.d.iter_mut().for_each(|v| *v *= *v);
        // Variação bem acima disto é borda; abaixo, textura.
        const TEXTURA: f32 = 6.0 * 6.0;
        let mut a = p.media(r);
        a.d.iter_mut().zip(&m.d).for_each(|(q, m)| {
            let var = (*q - m * m).max(0.0);
            *q = var / (var + TEXTURA);
        });
        let mut b = m;
        b.d.iter_mut().zip(&a.d).for_each(|(m, a)| *m *= 1.0 - a);
        Guia { a: a.media(r), b: b.media(r) }
    }

    fn lisa(&self, x: usize, y: usize, luz: f32) -> f32 {
        let (w, h) = (self.a.w, self.a.h);
        let gx = ((x as f32 + 0.5) / E as f32 - 0.5).clamp(0.0, (w - 1) as f32);
        let gy = ((y as f32 + 0.5) / E as f32 - 0.5).clamp(0.0, (h - 1) as f32);
        let (xa, ya) = (gx as usize, gy as usize);
        let (xb, yb, fx, fy) = ((xa + 1).min(w - 1), (ya + 1).min(h - 1), gx - xa as f32, gy - ya as f32);
        let le = |d: &[f32]| {
            (d[ya * w + xa] * (1.0 - fx) + d[ya * w + xb] * fx) * (1.0 - fy)
                + (d[yb * w + xa] * (1.0 - fx) + d[yb * w + xb] * fx) * fy
        };
        le(&self.a.d) * luz + le(&self.b.d)
    }
}

/// Curva de tons da foto toda: dá mais espaço aos tons que mais aparecem, com limite, e nunca
/// desce (o que é mais claro na cena continua mais claro na foto).
fn curva(luz: &[f32]) -> [f32; 257] {
    let mut h = [0f32; 256];
    luz.iter().for_each(|v| h[(*v as usize).min(255)] += 1.0);
    let cada = luz.len() as f32 / 256.0;
    let incl = h.map(|n| 0.5 + 0.5 * (n / cada).min(3.0));
    let total: f32 = incl.iter().sum();
    let mut c = [0f32; 257];
    for i in 0..256 {
        c[i + 1] = c[i] + incl[i] * 255.0 / total;
    }
    c
}

/// Tira o "fantasma" do que se mexeu entre as fotos: onde `f` mostra outra cena que não a da
/// `base`, entra a própria base levada para a exposição de `f`. Vale só onde a base tem detalhe.
fn sem_fantasma(f: &Quadro, base: &Quadro) -> Quadro {
    // Para cada faixa de tons da base, a mediana do que `f` mostra nos mesmos pontos. Como o que
    // se mexe é a menor parte da foto, a mediana segue só a diferença de exposição.
    const F: usize = 64;
    let tabela = |a: &mut dyn Iterator<Item = u8>, b: &mut dyn Iterator<Item = u8>| -> ([f32; 256], [f32; 256]) {
        let mut h = vec![[0u32; 256]; F];
        a.zip(b).for_each(|(x, y)| h[x as usize * F / 256][y as usize] += 1);
        let mut pts: Vec<(f32, f32, f32)> = Vec::with_capacity(F);
        // Mais luz na cena nunca vira menos luz na foto: faixas vizinhas fora de ordem (onde o que
        // se mexeu é maioria) se juntam na média, pelo número de pontos (regressão crescente).
        let mut grupos: Vec<(f32, f32, usize)> = Vec::with_capacity(F);
        for (i, l) in h.iter().enumerate() {
            let n: u32 = l.iter().sum();
            let mut s = 0;
            let m = l.iter().position(|c| {
                s += c;
                s * 2 > n
            });
            if let Some(m) = m.filter(|_| n >= 24) {
                pts.push(((i as f32 + 0.5) * 256.0 / F as f32, 0.0, m as f32));
                let mut g = (m as f32, n as f32, 1);
                while let Some(u) = grupos.pop_if(|u| u.0 > g.0) {
                    g = ((u.0 * u.1 + g.0 * g.1) / (u.1 + g.1), u.1 + g.1, u.2 + g.2);
                }
                grupos.push(g);
            }
        }
        let niveis = grupos.iter().flat_map(|g| std::iter::repeat_n(g.0, g.2));
        // O segundo número vira o quanto a faixa teve de ceder: ali a tabela é menos certa.
        pts.iter_mut().zip(niveis).for_each(|(p, v)| (p.1, p.2) = (v, (p.2 - v).abs()));
        let le = |t: usize| {
            let t = t as f32;
            match pts.iter().position(|p| p.0 >= t) {
                Some(0) => (pts[0].1, pts[0].2),
                Some(i) => {
                    let (p, q) = (pts[i - 1], pts[i]);
                    let k = (t - p.0) / (q.0 - p.0);
                    (p.1 + (q.1 - p.1) * k, p.2 + (q.2 - p.2) * k)
                }
                None => pts.last().map_or((t, 0.0), |p| (p.1, p.2)),
            }
        };
        (std::array::from_fn(|t| le(t).0), std::array::from_fn(|t| le(t).1))
    };
    let (lb, lf) = (base.cinza(base.w), f.cinza(f.w));
    let mut out = f.clone();
    if lb.data.len() != base.w * base.h || lf.data.len() != lb.data.len() {
        return out;
    }
    let (luz, luz_d) = tabela(&mut lb.data.iter().copied(), &mut lf.data.iter().copied());
    let cor: [([f32; 256], [f32; 256]); 3] = std::array::from_fn(|c| {
        tabela(&mut base.px.iter().skip(c).step_by(4).copied(), &mut f.px.iter().skip(c).step_by(4).copied())
    });
    // Quanto pode variar sem ser outra cena. Na foto escura tudo fica mais perto (o sol e o céu
    // diferem pouco), então a folga encolhe junto com a exposição.
    let folga = |t: &[f32; 256], duvida: &[f32; 256]| -> [f32; 256] {
        std::array::from_fn(|v| {
            let (a, b) = (v.saturating_sub(16), (v + 16).min(255));
            (9.0 * (t[b] - t[a]) / (b - a) as f32).clamp(3.5, 9.0) + duvida[v]
        })
    };
    let (luz_f, cor_f) = (folga(&luz, &luz_d), cor.each_ref().map(|c| folga(&c.0, &c.1)));
    for (i, (p, b)) in out.px.as_chunks_mut::<4>().0.iter_mut().zip(base.px.as_chunks::<4>().0).enumerate() {
        let vb = lb.data[i];
        if (12..=243).contains(&vb) {
            // A cor também conta: um objeto pode ter a mesma luz do fundo e outra cor. Vale menos
            // que a luz, porque o ruído de um canal sozinho é maior.
            let canais = (0..3)
                .filter(|&c| (12..=243).contains(&b[c]))
                .map(|c| (cor[c].0[b[c] as usize] - p[c] as f32).abs() * 0.6 / cor_f[c][b[c] as usize]);
            let dif = canais.fold((luz[vb as usize] - lf.data[i] as f32).abs() / luz_f[vb as usize], f32::max);
            let d = (dif - 1.0).max(0.0);
            let k = 1.0 - (-d * d).exp();
            for c in 0..3 {
                p[c] = (p[c] as f32 + (cor[c].0[b[c] as usize] - p[c] as f32) * k).round() as u8;
            }
        }
    }
    out
}

/// Desloca a imagem em pontos inteiros, repetindo a borda.
fn deslocar(q: &Quadro, dx: i32, dy: i32) -> Quadro {
    if dx == 0 && dy == 0 {
        return q.clone();
    }
    let mut o = Quadro::novo(q.w, q.h);
    for y in 0..q.h {
        let sy = (y as i32 + dy).clamp(0, q.h as i32 - 1) as usize;
        for x in 0..q.w {
            let sx = (x as i32 + dx).clamp(0, q.w as i32 - 1) as usize;
            o.por(x, y, q.cor(sx, sy));
        }
    }
    o
}

/// Funde as exposições. Todas precisam ter o mesmo tamanho. `None` se não houver o que fundir.
pub fn fundir(fotos: &[Quadro]) -> Option<Quadro> {
    let base = fotos.get(fotos.len() / 2)?;
    if fotos.iter().any(|f| f.w != base.w || f.h != base.h) || base.w < 16 || base.h < 16 {
        return None;
    }
    // Alinha pela foto do meio (a câmera pode ter mexido um pouco entre uma e outra).
    let g0 = base.cinza(320);
    let e = base.w as f32 / g0.width as f32;
    let alinhadas: Vec<Quadro> = fotos
        .iter()
        .map(|f| {
            let m = movimento::estimar(&g0, &f.cinza(320), 16, 16);
            if m.nota > 0.5 {
                deslocar(f, (m.dx * e).round() as i32, (m.dy * e).round() as i32)
            } else {
                f.clone()
            }
        })
        .collect();

    let meio = fotos.len() / 2;
    let limpas: Vec<Option<Quadro>> = std::thread::scope(|s| {
        let t: Vec<_> = (0..alinhadas.len())
            .map(|i| {
                let al = &alinhadas;
                (i != meio).then(|| s.spawn(move || sem_fantasma(&al[i], &al[meio])))
            })
            .collect();
        t.into_iter().map(|t| t.and_then(|t| t.join().ok())).collect()
    });
    let fotos: Vec<Quadro> = limpas.into_iter().zip(alinhadas).map(|(l, a)| l.unwrap_or(a)).collect();

    let (w, h) = (fotos[0].w, fotos[0].h);
    let mut luz = vec![0f32; w * h];
    let parte = 1.0 / fotos.len() as f32;
    for f in &fotos {
        luz.iter_mut().zip(f.px.as_chunks::<4>().0).for_each(|(l, p)| *l += luma(p[0], p[1], p[2]) * parte);
    }
    let guia = Guia::nova(&luz, w, h);
    let curva = curva(&luz);
    // Quanto cada valor está longe do preto e do estourado.
    let bem: [f32; 256] = std::array::from_fn(|v| (-(v as f32 / 255.0 - 0.5).powi(2) / (2.0 * 0.2 * 0.2)).exp());

    let ponto = |i: usize| -> [u8; 3] {
        let l = luz[i];
        let k = (l as usize).min(255);
        let detalhe = (0.8 * (l - guia.lisa(i % w, i / w, l))).clamp(-16.0, 16.0);
        let alvo = (curva[k] + (curva[k + 1] - curva[k]) * (l - k as f32) + detalhe).clamp(0.0, 255.0);
        let (mut cor, mut soma) = ([0f32; 3], 0f32);
        for f in &fotos {
            let p = &f.px[i * 4..i * 4 + 3];
            let peso = bem[p[0] as usize] * bem[p[1] as usize] * bem[p[2] as usize] + 1e-6;
            soma += peso;
            (0..3).for_each(|c| cor[c] += peso * p[c] as f32);
        }
        let cor = cor.map(|c| c / soma);
        let lc = cor[0] * 0.114 + cor[1] * 0.587 + cor[2] * 0.299;
        // Mesma cor na luz pedida; se algum canal passaria do limite, perde cor em vez de luz.
        let dif = cor.map(|c| (c - lc) * (alvo / lc.max(8.0)).min(3.0));
        let cabe = dif.iter().fold(1f32, |m, d| {
            let espaco = if *d > 0.0 { 255.0 - alvo } else { alvo };
            if d.abs() > espaco { m.min(espaco / d.abs()) } else { m }
        });
        dif.map(|d| (alvo + d * cabe).round().clamp(0.0, 255.0) as u8)
    };
    let mut out = Quadro::novo(w, h);
    let linhas = h.div_ceil(4);
    std::thread::scope(|s| {
        for (n, faixa) in out.px.chunks_mut(linhas * w * 4).enumerate() {
            let ponto = &ponto;
            s.spawn(move || {
                for (i, p) in faixa.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    p[..3].copy_from_slice(&ponto(n * linhas * w + i));
                }
            });
        }
    });
    Some(out)
}

fn luma(b: u8, g: u8, r: u8) -> f32 {
    b as f32 * 0.114 + g as f32 * 0.587 + r as f32 * 0.299
}

/// Exposições a pedir ao aparelho (a escala dele é em passos de 2×): uma abaixo, a atual e uma
/// acima, sem sair da faixa. `None` se a faixa não der pelo menos duas.
pub fn exposicoes(atual: i32, min: i32, max: i32, passo: i32) -> Option<Vec<i32>> {
    let p = passo.max(1).max(if max - min > 40 { (max - min) / 8 } else { 1 });
    let c = atual.clamp(min, max);
    let mut v: Vec<i32> = vec![(c - 2 * p).max(min), c, (c + 2 * p).min(max)];
    v.dedup();
    (v.len() >= 2).then_some(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quadro::testes::textura;

    /// Cena com metade muito escura e metade muito clara, vista com um ganho de exposição.
    fn cena(ganho: f32, dx: usize) -> Quadro {
        let t = textura(220, 120);
        let mut q = Quadro::novo(200, 120);
        for y in 0..120 {
            for x in 0..200 {
                let luz = if x + dx < 104 { 0.12 } else { 2.4 };
                q.por(x, y, t.cor(x + dx, y).map(|v| ((v as f32 * 0.6 + 50.0) * luz * ganho).min(255.0) as u8));
            }
        }
        q
    }

    fn contraste(q: &Quadro, x0: usize, x1: usize) -> f32 {
        let v: Vec<f32> = (10..110).flat_map(|y| (x0..x1).map(move |x| (x, y))).map(|(x, y)| q.cor(x, y)[1] as f32).collect();
        let m = v.iter().sum::<f32>() / v.len() as f32;
        (v.iter().map(|a| (a - m).powi(2)).sum::<f32>() / v.len() as f32).sqrt()
    }

    #[test]
    fn recupera_sombra_e_luz() {
        let fotos = [cena(0.3, 0), cena(1.0, 0), cena(4.0, 0)];
        let r = fundir(&fotos).unwrap();
        // Na foto do meio a sombra quase não tem detalhe e a luz está estourada.
        assert!(contraste(&r, 10, 90) > contraste(&fotos[1], 10, 90) * 1.5);
        // Onde ela estourou (sem detalhe nenhum), o resultado traz de volta o desenho da foto escura.
        let ps: Vec<(f32, f32)> = (10..110)
            .flat_map(|y| (120..190).map(move |x| (x, y)))
            .filter(|&(x, y)| fotos[1].cor(x, y)[1] == 255)
            .map(|(x, y)| (r.cor(x, y)[1] as f32, fotos[0].cor(x, y)[1] as f32))
            .collect();
        assert!(ps.len() > 500, "{}", ps.len());
        let n = ps.len() as f32;
        let (ma, mb) = (ps.iter().map(|p| p.0).sum::<f32>() / n, ps.iter().map(|p| p.1).sum::<f32>() / n);
        let soma = |f: &dyn Fn(f32, f32) -> f32| ps.iter().map(|p| f(p.0 - ma, p.1 - mb)).sum::<f32>();
        let (vr, vf) = (soma(&|a, _| a * a), soma(&|_, b| b * b));
        assert!((vr / n).sqrt() > 5.0, "desvio {}", (vr / n).sqrt());
        assert!(soma(&|a, b| a * b) / (vr * vf).sqrt() > 0.6, "correlação {}", soma(&|a, b| a * b) / (vr * vf).sqrt());
    }

    #[test]
    fn alinha_antes_de_fundir() {
        let parada = fundir(&[cena(0.4, 4), cena(1.0, 4), cena(2.5, 4)]).unwrap();
        let mexida = fundir(&[cena(0.4, 0), cena(1.0, 4), cena(2.5, 8)]).unwrap();
        let erro: f32 = (20..180)
            .map(|x| (parada.cor(x, 60)[1] as f32 - mexida.cor(x, 60)[1] as f32).abs())
            .sum::<f32>()
            / 160.0;
        assert!(erro < 12.0, "{erro}");
    }

    #[test]
    fn o_que_se_mexe_nao_vira_fantasma() {
        // Um quadrado que anda de uma foto para a outra, sobre um fundo com desenho.
        let foto = |ganho: f32, x0: usize| {
            let t = textura(200, 120);
            let mut q = Quadro::novo(200, 120);
            for y in 0..120 {
                for x in 0..200 {
                    // Um sol amarelo, parado, e o quadrado, claro igual em todas as fotos.
                    if (x0..x0 + 24).contains(&x) && (40..64).contains(&y) {
                        q.por(x, y, [60, 70, 230]);
                        continue;
                    }
                    let v = if (165..190).contains(&x) && (8..30).contains(&y) { [70.0, 170.0, 200.0] } else { t.cor(x, y).map(|v| v as f32 * 0.3 + 50.0) };
                    q.por(x, y, v.map(|v| (v * ganho).min(255.0) as u8));
                }
            }
            q
        };
        let parada = fundir(&[foto(0.5, 90), foto(1.0, 90), foto(1.9, 90)]).unwrap();
        let mexida = fundir(&[foto(0.5, 50), foto(1.0, 90), foto(1.9, 130)]).unwrap();
        // O sol e a grama guardam a cor.
        for (x, y) in [(178, 18), (20, 100), (100, 100), (60, 20)] {
            let (a, b) = (parada.cor(x, y), mexida.cor(x, y));
            assert!((0..3).all(|k| a[k].abs_diff(b[k]) < 14), "{x},{y}: {a:?} e {b:?}");
        }
        // Onde o quadrado estava nas outras fotos fica só o fundo.
        for x in [62, 142] {
            let media = |q: &Quadro| (44..60).map(|y| q.cor(x, y)[1] as f32).sum::<f32>() / 16.0;
            assert!((media(&parada) - media(&mexida)).abs() < 14.0, "{x}: {} e {}", media(&parada), media(&mexida));
            let mut pior = (0, 0, 0);
            for (x, y) in (x - 20..x + 20).flat_map(|x| (32..72).map(move |y| (x, y))).filter(|p| !(86..118).contains(&p.0)) {
                let (a, b) = (parada.cor(x, y)[1], mexida.cor(x, y)[1]);
                pior = pior.max((a.abs_diff(b), x, y));
            }
            println!("resto do que se mexeu, perto de {x}: no máximo {} em {},{}", pior.0, pior.1, pior.2);
            assert!(pior.0 < 20, "{pior:?}");
        }
    }

    #[test]
    fn sol_que_anda_nao_deixa_contorno() {
        // Sol pouco mais claro que o céu: na foto escura a diferença é de uns 20 níveis. Embaixo, a
        // paisagem parada segura o alinhamento (sem ela, ele seguiria o sol).
        let foto = |ganho: f32, cx: f32| {
            let t = textura(320, 180);
            let mut q = Quadro::novo(320, 180);
            for y in 0..180 {
                for x in 0..320 {
                    let sol = (x as f32 - cx).hypot(y as f32 - 60.0) < 24.0;
                    let v = if y >= 110 { t.cor(x, y).map(|v| v as f32 * 0.8 + 10.0) } else if sol { [130.0, 205.0, 225.0] } else { t.cor(x, y).map(|v| v as f32 * 0.15 + 120.0) };
                    q.por(x, y, v.map(|v| (v * ganho).min(255.0) as u8));
                }
            }
            q
        };
        for (escura, clara) in [(0.25, 4.0), (0.5, 2.0), (1.0, 1.0)] {
            let parada = fundir(&[foto(escura, 160.0), foto(1.0, 160.0), foto(clara, 160.0)]).unwrap();
            let mexida = fundir(&[foto(escura, 150.0), foto(1.0, 160.0), foto(clara, 170.0)]).unwrap();
            let pior = (28..92)
                .flat_map(|y| (118..202).map(move |x| (x, y)))
                .map(|(x, y)| {
                    // Média de 5×5: um contorno tem vários pontos de largura; a borda da textura,
                    // que o alinhamento pode mover em 1 ponto, não conta.
                    let soma: f32 = (y - 2..=y + 2)
                        .flat_map(|y| (x - 2..=x + 2).map(move |x| (x, y)))
                        .map(|(x, y)| {
                            let (a, b) = (parada.cor(x, y), mexida.cor(x, y));
                            luma(a[0], a[1], a[2]) - luma(b[0], b[1], b[2])
                        })
                        .sum();
                    ((soma / 25.0).abs(), x, y)
                })
                .fold((0.0, 0, 0), |m, p| if p.0 > m.0 { p } else { m });
            println!("exposições {escura} e {clara}: resto de {:.1} em {},{}", pior.0, pior.1, pior.2);
            assert!(pior.0 < 6.0, "{escura} e {clara}: {pior:?}");
        }
    }

    /// Disco sobre céu liso, visto com um ganho; `v` e `ceu` são a luz de cada um na foto do meio.
    fn disco(w: usize, h: usize, ganho: f32, v: f32, ceu: f32) -> Quadro {
        let mut q = Quadro::novo(w, h);
        let r = h as f32 / 7.0;
        for y in 0..h {
            for x in 0..w {
                let d = (x as f32 - w as f32 / 2.0).hypot(y as f32 - h as f32 / 2.0);
                // Beirada suave de 1 ponto, como numa lente.
                let k = (r - d + 0.5).clamp(0.0, 1.0);
                let l = ((ceu + (v - ceu) * k) * ganho).min(255.0);
                q.por(x, y, [l as u8, (l * 0.95) as u8, (l * 0.9) as u8]);
            }
        }
        q
    }

    #[test]
    fn borda_forte_nao_cria_halo() {
        let (w, h) = (640usize, 360usize);
        let r = h as f32 / 7.0;
        let l = |q: &Quadro, x: usize, y: usize| {
            let c = q.cor(x, y);
            luma(c[0], c[1], c[2])
        };
        // Sol estourado, sol claro, sol sobre céu escuro e um disco escuro.
        for (v, ceu) in [(700.0, 120.0), (235.0, 130.0), (400.0, 40.0), (25.0, 150.0)] {
            let q = fundir(&[disco(w, h, 0.3, v, ceu), disco(w, h, 1.0, v, ceu), disco(w, h, 3.0, v, ceu)]).unwrap();
            let longe = l(&q, 12, 12);
            let (mut min, mut max) = (f32::MAX, f32::MIN);
            for y in 0..h {
                for x in 0..w {
                    if (x as f32 - w as f32 / 2.0).hypot(y as f32 - h as f32 / 2.0) > r + 2.0 {
                        min = min.min(l(&q, x, y));
                        max = max.max(l(&q, x, y));
                    }
                }
            }
            println!("disco {v}, céu {ceu}: céu longe {longe:.1}, perto {min:.1} a {max:.1}, disco {:.1}", l(&q, w / 2, h / 2));
            assert!(min > longe - 3.0 && max < longe + 3.0, "disco {v}, céu {ceu}: {min} a {max}, longe {longe}");
            // A ordem dos tons da cena é mantida.
            assert_eq!(l(&q, w / 2, h / 2) > longe, v > ceu);
        }
    }

    /// Medida, não prova: `cargo test ... tempo_em_1080p -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn tempo_em_1080p() {
        let f = [0.3, 1.0, 3.0].map(|g| disco(1920, 1080, g, 700.0, 120.0));
        for _ in 0..3 {
            let t = std::time::Instant::now();
            assert!(fundir(&f).is_some());
            println!("1080p: {} ms", t.elapsed().as_millis());
        }
    }

    #[test]
    fn faixa_de_exposicao() {
        assert_eq!(exposicoes(-5, -11, -2, 1), Some(vec![-7, -5, -3]));
        assert_eq!(exposicoes(-2, -11, -2, 1), Some(vec![-4, -2]));
        assert_eq!(exposicoes(3, 3, 3, 1), None);
        assert!(fundir(&[]).is_none());
        assert!(fundir(&[Quadro::novo(32, 32), Quadro::novo(16, 32)]).is_none());
    }
}
