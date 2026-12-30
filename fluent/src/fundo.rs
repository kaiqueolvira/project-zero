//! Fundo vivo do Maktub, desenhado na CPU em baixa resolução (o Slint amplia com suavização,
//! o que já dá o desfoque de "vidro jateado"): lava (metaballs), bolhas (raios de sol na água)
//! e LCD (degradê parado; as linhas de CRT vêm por cima, no Slint).
//!
//! Um quadro só serve todas as janelas. Sem janela visível, no LCD ou com movimento reduzido,
//! nada anima.

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

const W: u32 = 208;
const H: u32 = 130;

type Destino = Box<dyn Fn(Option<&Image>) -> Option<bool>>;

thread_local! {
    static DESTINOS: RefCell<Vec<Destino>> = RefCell::new(Vec::new());
    static TIMER: slint::Timer = slint::Timer::default();
    static T: Cell<f32> = const { Cell::new(20.0) };
    static ULTIMO: Cell<Option<Instant>> = const { Cell::new(None) };
    static CHAVE: RefCell<String> = RefCell::new(String::new());
    static QUADRO: RefCell<Option<Image>> = const { RefCell::new(None) };
}

/// Manda cada quadro do fundo pra `f` (com `None`, só pergunta). `f` devolve `None` quando a
/// janela não existe mais (sai da lista), `Some(true)` quando ela está visível e `Some(false)`
/// quando está escondida ou minimizada (aí o fundo não precisa animar por ela).
pub fn ligar(f: impl Fn(Option<&Image>) -> Option<bool> + 'static) {
    if let Some(img) = QUADRO.with(|q| q.borrow().clone()) {
        let _ = f(Some(&img));
    }
    DESTINOS.with(|d| d.borrow_mut().push(Box::new(f)));
    acordar();
    TIMER.with(|t| {
        if !t.running() {
            t.start(slint::TimerMode::Repeated, Duration::from_millis(66), passo);
        }
    });
}

/// Força um quadro novo no próximo passo (tema mudou, evento...).
pub fn acordar() {
    CHAVE.with(|c| c.borrow_mut().clear());
}

fn passo() {
    let est = crate::tema::atual();
    let evento = crate::tema::evento_atual();
    let anima = (est.fundo != "crt" && !est.sem_movimento) || evento.is_some();
    let chave = format!("{}{:?}{:?}{}", est.fundo, est.fundo_cor, est.base_rgb, est.sem_movimento);
    let agora = Instant::now();
    let dt = ULTIMO.with(|u| u.replace(Some(agora))).map(|u| (agora - u).as_secs_f32().min(0.1)).unwrap_or(0.0);
    let mudou = CHAVE.with(|c| *c.borrow() != chave);
    if !anima && !mudou {
        return;
    }
    // Ninguém visível: não gasta CPU (mas guarda a chave pra desenhar quando voltar).
    let algum_visivel = DESTINOS.with(|d| {
        let mut vis = false;
        d.borrow_mut().retain(|f| match f(None) {
            None => false,
            Some(v) => {
                vis |= v;
                true
            }
        });
        vis
    });
    if DESTINOS.with(|d| d.borrow().is_empty()) {
        TIMER.with(|t| t.stop());
        return;
    }
    if !algum_visivel && !mudou {
        return;
    }
    CHAVE.with(|c| *c.borrow_mut() = chave);
    if !est.sem_movimento {
        T.with(|t| t.set(t.get() + dt));
    }
    let t = if est.sem_movimento { 40.0 } else { T.with(|t| t.get()) };
    let img = Image::from_rgba8(desenhar(&est, t, evento));
    QUADRO.with(|q| *q.borrow_mut() = Some(img.clone()));
    DESTINOS.with(|d| d.borrow_mut().retain(|f| f(Some(&img)).is_some()));
}

type V3 = [f32; 3];

fn hsl(h: f32, s: f32, l: f32) -> V3 {
    let h = h.rem_euclid(360.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match h as u32 / 60 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [r + m, g + m, b + m]
}

fn matiz(c: V3) -> f32 {
    let (mx, mn) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    let d = mx - mn;
    if d == 0.0 {
        return 0.0;
    }
    let h = if mx == c[0] {
        ((c[1] - c[2]) / d).rem_euclid(6.0)
    } else if mx == c[1] {
        (c[2] - c[0]) / d + 2.0
    } else {
        (c[0] - c[1]) / d + 4.0
    };
    h * 60.0
}

fn v(c: [u8; 3]) -> V3 {
    [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
}

fn mixv(a: V3, b: V3, t: f32) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn add(a: V3, b: V3, k: f32) -> V3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}

fn hs(n: f32) -> f32 {
    (n.sin() * 43758.545).fract().abs()
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn ns(x: f32) -> f32 {
    let (i, f) = (x.floor(), x.fract().abs());
    let f = f * f * (3.0 - 2.0 * f);
    hs(i) + (hs(i + 1.0) - hs(i)) * f
}

fn desenhar(est: &crate::tema::Estado, t: f32, evento: Option<([u8; 3], f32)>) -> SharedPixelBuffer<Rgba8Pixel> {
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(W, H);
    let base = v(est.base_rgb);
    let mut acc = v(est.fundo_cor);
    let mut flash = None;
    if let Some((c, k)) = evento {
        acc = mixv(acc, v(c), k);
        flash = Some((v(c), k));
    }
    let hue = matiz(acc);
    let (c1, c2, c3) = (hsl(hue, 1.0, 0.52), hsl(hue - 24.0, 1.0, 0.5), hsl(hue + 24.0, 1.0, 0.55));
    let a = W as f32 / H as f32;
    let px = buf.make_mut_slice();

    // Bolinhas da lava: posição e tamanho de cada uma neste instante.
    let mut bolas = [[0f32; 5]; 11];
    for (i, b) in bolas.iter_mut().enumerate() {
        let fi = i as f32;
        let sp = 0.16 + 0.15 * hs(fi * 7.13 + 1.0);
        let ph = hs(fi * 3.31 + 2.0) * 6.2831;
        let y = 0.5 + 0.62 * (t * sp + ph).sin();
        let x = (0.08 + 0.84 * hs(fi * 1.77 + 3.0)) * a + 0.05 * (t * sp * 1.6 + ph * 1.3).sin();
        let r = 0.05 + 0.05 * hs(fi * 5.93 + 4.0);
        let sy = 0.8 + 0.25 * (t * sp + ph).cos();
        *b = [x, y, r * r, sy, (i % 3) as f32];
    }
    let l = {
        let n = [-0.35f32, 0.55, 0.75];
        let m = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        [n[0] / m, n[1] / m, n[2] / m]
    };

    for j in 0..H {
        let uy = 1.0 - (j as f32 + 0.5) / H as f32;
        for i in 0..W {
            let ux = (i as f32 + 0.5) / W as f32;
            let mut col = match est.fundo.as_str() {
                "bolhas" => {
                    let p = [ux * a, uy];
                    let src = [a * 0.38, 1.55];
                    let d = [p[0] - src[0], p[1] - src[1]];
                    let an = d[0].atan2(-d[1]);
                    let dist = (d[0] * d[0] + d[1] * d[1]).sqrt();
                    let wv = (t * 0.21).sin() * 0.035 + (t * 0.13 + 1.7).sin() * 0.02;
                    let aa = an + wv * (1.0 - uy);
                    let mut r = ns(aa * 24.0 + t * 0.32).powi(3) * 0.85;
                    r += ns(aa * 47.0 - t * 0.47 + 3.1).powi(4) * 0.75;
                    r += ns(aa * 11.0 + t * 0.17 + 7.3).powi(2) * 0.45;
                    r *= 0.7 + 0.3 * ns(aa * 17.0 + t * 1.1 + dist * 2.0);
                    r *= smooth(-0.15, 1.0, uy).powf(1.6);
                    let mut c = mixv(base.map(|x| x * 0.32), mixv(base, acc, 0.08), uy.powf(1.3));
                    c = add(c, acc, r * 0.5);
                    c = add(c, acc, 0.1 * uy.powi(8));
                    c
                }
                "crt" => {
                    let escuro = base.map(|x| x * 0.4);
                    let topo = mixv(escuro, acc, 0.36);
                    let pe = mixv(escuro, acc, 0.12);
                    let c = mixv(pe, topo, uy);
                    let dx = (ux - 0.5) / 1.2;
                    let dy = (uy - 0.58) / 0.9;
                    let vig = smooth(0.52, 1.0, (dx * dx + dy * dy).sqrt() * 2.0) * 0.5;
                    c.map(|x| x * (1.0 - vig))
                }
                _ => {
                    // lava
                    let p = [ux * a, uy];
                    let (mut f, mut col, mut g) = (0f32, [0f32; 3], [0f32; 2]);
                    for b in &bolas {
                        let d = [p[0] - b[0], (p[1] - b[1]) * b[3]];
                        let dd = (d[0] * d[0] + d[1] * d[1]).max(1e-5);
                        let k = b[2] / dd;
                        f += k;
                        let c = if b[4] < 0.5 { c1 } else if b[4] < 1.5 { c2 } else { c3 };
                        col = add(col, c, k);
                        g[0] += -2.0 * k * d[0] / dd;
                        g[1] += -2.0 * k * d[1] / dd;
                    }
                    let yb = uy + 0.035;
                    let pb = 0.05 / yb;
                    f += pb;
                    col = add(col, c1, pb);
                    g[1] += -0.05 / (yb * yb);
                    let yt = 1.02 - uy;
                    let pt = 0.012 / yt;
                    f += pt;
                    col = add(col, c2, pt);
                    g[1] += 0.012 / (yt * yt);
                    let bc = col.map(|x| x / f);
                    let dentro = smooth(0.96, 1.04, f);
                    let n = {
                        let q = [-(g[0] / (f * f)) * 0.09, -(g[1] / (f * f)) * 0.09, 1.0];
                        let m = (q[0] * q[0] + q[1] * q[1] + 1.0).sqrt();
                        [q[0] / m, q[1] / m, q[2] / m]
                    };
                    let df = (n[0] * l[0] + n[1] * l[1] + n[2] * l[2]).max(0.0);
                    let dl = n[0] * l[0] + n[1] * l[1] + n[2] * l[2];
                    let refl_z = 2.0 * dl * n[2] - l[2];
                    let sp2 = refl_z.max(0.0).powi(40);
                    let rim = (1.0 - n[2]).powf(1.5);
                    let blob = add(add(bc.map(|x| x * (0.45 + 0.75 * df)), [1.0; 3], sp2 * 0.55), bc, rim * 0.6);
                    let mut fundo = add(base.map(|x| x * 0.55), c1, 0.35 * (1.0 - uy).powi(3));
                    fundo = add(fundo, bc, 0.28 * smooth(0.25, 0.95, f));
                    fundo = add(fundo, [0.035; 3], 1.0 - (ux * 2.0 - 1.0).abs());
                    mixv(fundo, blob, dentro)
                }
            };
            if let Some((c, k)) = flash {
                // brilho do evento subindo de baixo
                col = add(col, c, 0.4 * k * (1.0 - uy).powi(2));
            }
            px[(j * W + i) as usize] = Rgba8Pixel {
                r: (col[0].clamp(0.0, 1.0) * 255.0) as u8,
                g: (col[1].clamp(0.0, 1.0) * 255.0) as u8,
                b: (col[2].clamp(0.0, 1.0) * 255.0) as u8,
                a: 255,
            };
        }
    }
    buf
}

/// Granulado: ruído claro e escuro bem fraco, pra repetir por cima do fundo.
pub fn granulado() -> Image {
    let n = 96u32;
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(n, n);
    let mut s: u32 = 0x9E37_79B9;
    for p in buf.make_mut_slice() {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        let claro = s & 1 == 0;
        let a = ((s >> 8) % 14) as u8;
        *p = if claro { Rgba8Pixel { r: 255, g: 255, b: 255, a } } else { Rgba8Pixel { r: 0, g: 0, b: 0, a } };
    }
    Image::from_rgba8(buf)
}

/// Linhas de CRT: 1 px de `cor` (com `alfa`) a cada 3 px, pra repetir.
pub fn linhas(cor: u8, alfa: u8) -> Image {
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(1, 3);
    let s = buf.make_mut_slice();
    s[0] = Rgba8Pixel { r: cor, g: cor, b: cor, a: alfa };
    s[1] = Rgba8Pixel { r: 0, g: 0, b: 0, a: 0 };
    s[2] = Rgba8Pixel { r: 0, g: 0, b: 0, a: 0 };
    Image::from_rgba8(buf)
}
