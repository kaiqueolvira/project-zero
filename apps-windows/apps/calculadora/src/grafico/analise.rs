//! Análise de uma função y = f(x): domínio, imagem, zeros, extremos, inflexões, assíntotas,
//! paridade, período e monotonia. Tudo é **numérico** (amostras, bisseção, diferenças), então a
//! tela avisa que os resultados são aproximados.

use super::expr::{Ambiente, No, Unidade};

pub struct Item {
    pub titulo: &'static str,
    pub texto: String,
}

struct F<'a> {
    n: &'a No,
    amb: &'a Ambiente,
}

impl F<'_> {
    fn v(&self, x: f64) -> f64 {
        let y = self.n.valor(x, 0.0, self.amb);
        if y.is_finite() { y } else { f64::NAN }
    }
    /// Segunda derivada por diferença.
    fn d2(&self, x: f64) -> f64 {
        let h = 1e-3 * x.abs().max(1.0);
        (self.v(x + h) - 2.0 * self.v(x) + self.v(x - h)) / (h * h)
    }
    /// |f| cresce sem parar chegando em `b` pelo lado `s` (±1)?
    fn diverge(&self, b: f64, s: f64) -> Option<f64> {
        let u = b.abs().max(1.0);
        let [p, q, r] = [1e-4, 1e-7, 1e-10].map(|d| self.v(b + s * d * u));
        // Dentro do polo a conta pode já ter estourado: conta como infinito.
        let (d1, d2) = (q.abs() - p.abs(), r.abs() - q.abs());
        if p.is_nan() || q.is_nan() {
            return None;
        }
        if d1 > 1e-2 && (r.is_nan() || d2 > d1 * 0.5) { Some(q.signum()) } else { None }
    }
    fn continua(&self, x: f64) -> bool {
        let d = 1e-7 * x.abs().max(1.0);
        let y = self.v(x);
        [x - d, x + d].iter().all(|p| (self.v(*p) - y).abs() < 1e-3 * (1.0 + y.abs()))
    }
}

/// Arredonda para um valor redondo (ou fração de π) quando está colado nele.
fn redondo(x: f64) -> f64 {
    let tol = 2e-6 * x.abs().max(1.0);
    if x.abs() < 2e-6 {
        return 0.0;
    }
    for q in [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 100.0, 1000.0] {
        let r = (x * q).round() / q;
        if (r - x).abs() < tol {
            return r;
        }
    }
    let pi = std::f64::consts::PI;
    for q in [1.0, 2.0, 3.0, 4.0, 6.0, 12.0] {
        let r = (x / pi * q).round() / q * pi;
        if (r - x).abs() < tol {
            return r;
        }
    }
    x
}

pub fn numero(v: f64) -> String {
    if v == f64::INFINITY {
        return "+∞".into();
    }
    if v == f64::NEG_INFINITY {
        return "−∞".into();
    }
    let v = redondo(v);
    if v == 0.0 {
        return "0".into();
    }
    let pi = std::f64::consts::PI;
    for q in [1i64, 2, 3, 4, 6, 12] {
        let p = v / pi * q as f64;
        if p.round() != 0.0 && p.round().abs() < 200.0 && (p - p.round()).abs() < 1e-9 * p.abs().max(1.0) {
            let p = p.round() as i64;
            let sinal = if p < 0 { "−" } else { "" };
            let num = if p.abs() == 1 { "π".into() } else { format!("{}π", p.abs()) };
            return if q == 1 { format!("{sinal}{num}") } else { format!("{sinal}{num}/{q}") };
        }
    }
    if !(1e-4..1e7).contains(&v.abs()) {
        return format!("{v:.4e}").replace('.', ",").replace('-', "−");
    }
    let casas = (5 - v.abs().log10().floor() as i32).clamp(0, 8) as usize;
    let s = format!("{v:.casas$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { &s };
    s.replace('.', ",").replace('-', "−")
}

fn bissecao(a: f64, b: f64, pred: impl Fn(f64) -> bool) -> (f64, f64) {
    // pred(a) vale, pred(b) não.
    let (mut a, mut b) = (a, b);
    for _ in 0..70 {
        let m = (a + b) / 2.0;
        if m == a || m == b {
            break;
        }
        if pred(m) { a = m } else { b = m }
    }
    (a, b)
}

/// Máximo de g em [a, c] (seção áurea).
fn topo(g: impl Fn(f64) -> f64, mut a: f64, mut c: f64) -> f64 {
    let k = (5f64.sqrt() - 1.0) / 2.0;
    let (mut x1, mut x2) = (c - k * (c - a), a + k * (c - a));
    let (mut y1, mut y2) = (g(x1), g(x2));
    for _ in 0..80 {
        if y1 >= y2 || y2.is_nan() {
            (c, x2, y2) = (x2, x1, y1);
            x1 = c - k * (c - a);
            y1 = g(x1);
        } else {
            (a, x1, y1) = (x1, x2, y2);
            x2 = a + k * (c - a);
            y2 = g(x2);
        }
    }
    (a + c) / 2.0
}

fn unicos(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v.dedup_by(|a, b| (*a - *b).abs() < 1e-5 * b.abs().max(1.0));
    v
}

#[derive(Clone, Copy, Debug)]
struct Peca {
    a: f64,
    b: f64,
    /// A ponta pertence ao domínio?
    fa: bool,
    fb: bool,
}

#[derive(Default, Debug)]
struct Pontos {
    pecas: Vec<Peca>,
    polos: Vec<f64>,
    zeros: Vec<f64>,
    maximos: Vec<f64>,
    minimos: Vec<f64>,
    inflexoes: Vec<f64>,
    toda_zero: bool,
}

fn varrer(f: &F, xs: &[f64], ate: f64) -> Pontos {
    let ys: Vec<f64> = xs.iter().map(|x| f.v(*x)).collect();
    let mut p = Pontos::default();
    let n = xs.len();
    // Domínio e polos.
    let mut ini: Option<(f64, bool)> = None;
    let fecha = |ini: &mut Option<(f64, bool)>, b: f64, fb: bool, p: &mut Pontos| {
        if let Some((a, fa)) = ini.take() {
            if b > a || (fa && fb) {
                p.pecas.push(Peca { a, b, fa, fb });
            }
        }
    };
    for i in 0..n {
        let ok = !ys[i].is_nan();
        if i == 0 {
            if ok {
                ini = Some((f64::NEG_INFINITY, false));
            }
            continue;
        }
        let antes = !ys[i - 1].is_nan();
        let borda = |dentro: f64, fora: f64| {
            let (d, _) = bissecao(dentro, fora, |x| !f.v(x).is_nan());
            let r = redondo(d);
            // e^x passa do maior número que cabe perto de x = 709: isso não é fim do domínio.
            let estouro = f.v(d).abs() > 1e290;
            (r, !f.v(r).is_nan(), estouro)
        };
        match (antes, ok) {
            (true, false) => {
                let (b, fb, estouro) = borda(xs[i - 1], xs[i]);
                if estouro && f.diverge(b, -1.0).is_none() && ys[i..].iter().all(|y| y.is_nan()) {
                    fecha(&mut ini, f64::INFINITY, false, &mut p);
                    continue;
                }
                if f.diverge(b, -1.0).is_some() {
                    p.polos.push(b);
                }
                fecha(&mut ini, b, fb, &mut p);
            }
            (false, true) => {
                let (a, fa, estouro) = borda(xs[i], xs[i - 1]);
                if estouro && f.diverge(a, 1.0).is_none() && ys[..i].iter().all(|y| y.is_nan()) {
                    ini = Some((f64::NEG_INFINITY, false));
                    continue;
                }
                if f.diverge(a, 1.0).is_some() {
                    p.polos.push(a);
                }
                ini = Some((a, fa));
            }
            (true, true) => {
                let (a, b) = (ys[i - 1], ys[i]);
                let mut polo = None;
                if (a < 0.0) != (b < 0.0) && a != 0.0 && b != 0.0 {
                    let (z, _) = bissecao(xs[i - 1], xs[i], |x| (f.v(x) < 0.0) == (a < 0.0));
                    let r = redondo(z);
                    if f.diverge(r, -1.0).is_some() || f.diverge(r, 1.0).is_some() {
                        polo = Some(r);
                    } else if f.v(z).abs() < 1e-6 * (a.abs() + b.abs()).max(1e-9) || f.v(r) == 0.0 {
                        p.zeros.push(if f.v(r).abs() < 1e-5 * (1.0 + a.abs()) { r } else { z });
                    }
                } else if i + 1 < n && !ys[i + 1].is_nan() && b.abs() > a.abs() && b.abs() > ys[i + 1].abs() {
                    // Polo par (1/x²): o módulo dispara sem trocar de sinal.
                    let t = redondo(topo(|x| f.v(x).abs(), xs[i - 1], xs[i + 1]));
                    if f.diverge(t, 1.0).is_some() && f.diverge(t, -1.0).is_some() {
                        polo = Some(t);
                    }
                }
                if let Some(r) = polo {
                    if !p.polos.last().is_some_and(|q| (q - r).abs() < 1e-6 * r.abs().max(1.0)) {
                        p.polos.push(r);
                        fecha(&mut ini, r, false, &mut p);
                        ini = Some((r, false));
                    }
                }
            }
            _ => {}
        }
    }
    fecha(&mut ini, f64::INFINITY, false, &mut p);

    // Zeros exatos nas amostras e zeros que só encostam no eixo.
    let mut seguidos = 0;
    for i in 0..n {
        if ys[i] == 0.0 {
            seguidos += 1;
            if seguidos > 3 {
                p.toda_zero = true;
            }
            p.zeros.push(xs[i]);
        } else {
            seguidos = 0;
        }
    }
    let perto_de_polo = |x: f64, p: &Pontos| p.polos.iter().any(|q| (q - x).abs() < 1e-3 * x.abs().max(1.0));
    for i in 1..n - 1 {
        let (a, b, c) = (ys[i - 1], ys[i], ys[i + 1]);
        if a.is_nan() || b.is_nan() || c.is_nan() {
            continue;
        }
        for s in [1.0, -1.0] {
            let (a, b, c) = (s * a, s * b, s * c);
            if b > a && b >= c && !(b == c && ys.get(i + 2) == Some(&(s * c))) {
                let x = topo(|x| s * f.v(x), xs[i - 1], xs[i + 1]);
                let r = redondo(x);
                let x = if s * f.v(r) >= s * f.v(x) - 1e-9 * (1.0 + b.abs()) { r } else { x };
                if perto_de_polo(x, &p) || !f.continua(x) {
                    continue;
                }
                let y = f.v(x);
                // O topo tem de ser topo: um degrau ou ruído de arredondamento não conta.
                let d = (xs[i + 1] - xs[i - 1]) / 2.0;
                let ganho = (s * y - s * f.v(x - d)).min(s * y - s * f.v(x + d));
                if ganho.is_nan() || ganho <= 1e-13 * (1.0 + y.abs()) {
                    continue;
                }
                if s > 0.0 { p.maximos.push(x) } else { p.minimos.push(x) }
                if y.abs() < 1e-10 {
                    p.zeros.push(x);
                }
            }
        }
    }
    // Inflexões, só na parte densa.
    let mut ant: Option<(f64, f64)> = None;
    for x in xs.iter().filter(|x| x.abs() <= ate).step_by(4) {
        // Desloca um pouco para não cair em cima de cantos e degraus.
        let x = x + 0.00137;
        let d = f.d2(x);
        if d.is_nan() {
            ant = None;
            continue;
        }
        if d.abs() < 1e-6 * (1.0 + f.v(x).abs()) {
            continue;
        }
        if let Some((xa, da)) = ant {
            if (da < 0.0) != (d < 0.0) && x - xa < 3.0 {
                let (z, _) = bissecao(xa, x, |t| (f.d2(t) < 0.0) == (da < 0.0));
                let ok = f.continua(z) && f.d2(z).abs() < 0.2 * d.abs().max(da.abs()) && !perto_de_polo(z, &p);
                if ok {
                    // A segunda diferença é menos exata: tolerância maior para arredondar.
                    let r = redondo(z);
                    let r2 = (z * 100.0).round() / 100.0;
                    p.inflexoes.push(if r != z { r } else if (z - r2).abs() < 2e-5 { r2 } else { z });
                }
            }
        }
        ant = Some((x, d));
    }
    p.polos = unicos(std::mem::take(&mut p.polos));
    p.zeros = unicos(std::mem::take(&mut p.zeros));
    p.maximos = unicos(std::mem::take(&mut p.maximos));
    p.minimos = unicos(std::mem::take(&mut p.minimos));
    p.inflexoes = unicos(std::mem::take(&mut p.inflexoes));
    p
}

fn periodo(f: &F, p: &Pontos) -> Option<f64> {
    let volta = match f.amb.unidade {
        Unidade::Rad => 2.0 * std::f64::consts::PI,
        Unidade::Grau => 360.0,
        Unidade::Grado => 400.0,
    };
    let mut cand: Vec<f64> = (1..=24).flat_map(|k| [volta / k as f64, volta * k as f64, 1.0 / k as f64, k as f64]).collect();
    for l in [&p.maximos, &p.minimos, &p.polos, &p.zeros] {
        cand.extend(l.iter().skip(1).take(8).map(|x| x - l[0]));
    }
    cand.retain(|t| *t > 1e-3);
    cand.sort_by(f64::total_cmp);
    let xs: Vec<f64> = (0..160).map(|i| -37.0 + i as f64 * 0.4637 + 0.0113).collect();
    let bate = |t: f64, tol: f64| {
        let mut validos = 0;
        xs.iter().all(|x| {
            let (a, b, c) = (f.v(*x), f.v(x + t), f.v(x + 5.0 * t));
            if a.is_nan() && b.is_nan() && c.is_nan() {
                return true;
            }
            validos += 1;
            (a - b).abs() < tol * (1.0 + a.abs() * a.abs()) && (a - c).abs() < 5.0 * tol * (1.0 + a.abs() * a.abs())
        }) && validos > 10
    };
    let t = cand.into_iter().find(|t| bate(*t, 1e-4))?;
    // Troca pelo valor exato mais próximo, se ele servir melhor.
    let r = redondo(t);
    Some(if bate(r, 1e-6) { r } else { t })
}

fn intervalo(p: &Peca) -> String {
    if p.a == f64::NEG_INFINITY && p.b == f64::INFINITY {
        return "todos os números reais".into();
    }
    if p.a == p.b {
        return format!("{{{}}}", numero(p.a));
    }
    format!("{}{} ; {}{}", if p.fa { "[" } else { "(" }, numero(p.a), numero(p.b), if p.fb { "]" } else { ")" })
}

fn lista(v: &[f64], f: Option<&F>) -> String {
    const MAX: usize = 12;
    let mut s: Vec<String> = v
        .iter()
        .take(MAX)
        .map(|x| match f {
            Some(f) => format!("({} ; {})", numero(*x), numero(f.v(*x))),
            None => format!("x = {}", numero(*x)),
        })
        .collect();
    if v.len() > MAX {
        s.push(format!("e mais {}", v.len() - MAX));
    }
    s.join("\n")
}

/// Limite de f no infinito pelo lado `s`: assíntota (m, b) de y = m·x + b.
fn assintota(f: &F, s: f64) -> Option<(f64, f64)> {
    let y: Vec<f64> = [1.0e4, 3.7e4, 1.1e6, 4.3e6].iter().map(|x| f.v(s * x)).collect();
    if y.iter().any(|v| v.is_nan()) {
        // exp(-x) longe demais ainda é número; NaN aqui é estouro ou fora do domínio.
        return None;
    }
    let perto = |a: f64, b: f64, t: f64| (a - b).abs() < t;
    if perto(y[2], y[3], 1e-4) && perto(y[0], y[2], 1e-2) && perto(y[1], y[2], 1e-2) {
        // Frações de π antes de arredondar: atan(x) tende a π/2, não a 1,5708.
        let pi = std::f64::consts::PI;
        let fracao = [1.0, 2.0, 3.0, 4.0, 6.0].iter().map(|q| (y[3] / pi * q).round() / q * pi).find(|r| *r != 0.0 && perto(*r, y[3], 1e-6));
        return Some((0.0, fracao.unwrap_or_else(|| redondo((y[3] * 1e4).round() / 1e4))));
    }
    let m1 = (y[1] - y[0]) / (s * 2.7e4);
    let m2 = (y[3] - y[2]) / (s * 3.2e6);
    if perto(m1, m2, 1e-6 * (1.0 + m2.abs())) && m2.abs() > 1e-6 {
        let m = redondo(m2);
        let (b1, b2) = (y[1] - m * s * 3.7e4, y[2] - m * s * 1.1e6);
        if perto(b1, b2, 1e-2) {
            return Some((m, redondo((b2 * 1e3).round() / 1e3)));
        }
    }
    None
}

fn imagem(f: &F, pts: &Pontos, xs: &[f64], assint: &[Option<(f64, f64)>; 2]) -> String {
    // Cada pedaço contínuo dá uma faixa; depois junta as que se encostam.
    let mut faixas: Vec<Peca> = vec![];
    for p in &pts.pecas {
        let mut r = Peca { a: f64::INFINITY, b: f64::NEG_INFINITY, fa: true, fb: true };
        // `folga`: uma amostra só fecha a ponta se for igual a ela (e^x chega perto de 0 e nunca o
        // alcança); extremos e bordas são achados com um errinho.
        let mut poe = |y: f64, fechado: bool, folga: f64| {
            if y < r.a - 1e-12 {
                (r.a, r.fa) = (y, fechado);
            } else if (y - r.a).abs() <= folga {
                r.fa |= fechado;
            }
            if y > r.b + 1e-12 {
                (r.b, r.fb) = (y, fechado);
            } else if (y - r.b).abs() <= folga {
                r.fb |= fechado;
            }
        };
        let extremos = pts.maximos.iter().chain(&pts.minimos).map(|x| (x, 1e-9));
        for (x, folga) in xs.iter().map(|x| (x, 0.0)).chain(extremos).filter(|(x, _)| **x > p.a && **x < p.b) {
            let y = f.v(*x);
            if !y.is_nan() {
                // Longe do zero, e^x vira 0 por falta de precisão: isso é limite, não valor.
                let limite = x.abs() > 100.0 && assint[(*x > 0.0) as usize].is_some_and(|(m, l)| m == 0.0 && l == y);
                poe(y, !limite, folga);
            }
        }
        for (x, fechado, s, k) in [(p.a, p.fa, 1.0, 0), (p.b, p.fb, -1.0, 1)] {
            if x.is_infinite() {
                match assint[k] {
                    Some((0.0, l)) => poe(l, false, 0.0),
                    _ => {
                        // Sem assíntota horizontal: cresce sem limite ou fica oscilando.
                        let (mut y1, y2) = (f.v(-s * 1e4), f.v(-s * 1e6));
                        if y1.is_nan() {
                            // Já estourou em 10⁴ (e^x): a amostra de fora diz o sinal.
                            let fora = xs.iter().map(|x| (x * -s, f.v(*x))).filter(|(_, y)| !y.is_nan()).max_by(|a, b| a.0.total_cmp(&b.0));
                            y1 = fora.map_or(0.0, |q| q.1);
                        }
                        let y2 = if y2.is_nan() { f64::INFINITY.copysign(y1) } else { y2 };
                        if y2.abs() > y1.abs() * 1.2 && y2.abs() > 10.0 {
                            poe(f64::INFINITY.copysign(y2), false, 0.0);
                        }
                    }
                }
            } else if let Some(sinal) = f.diverge(x, s) {
                poe(f64::INFINITY * sinal, false, 0.0);
            } else if fechado {
                poe(f.v(x), true, 1e-9);
            } else {
                let y = f.v(x + s * 1e-10 * x.abs().max(1.0));
                if !y.is_nan() {
                    poe(y, false, 0.0);
                }
            }
        }
        if r.a <= r.b {
            // Uma ponta aberta tem o valor do limite: as amostras coladas nele não o alcançam.
            for (_, l) in assint.iter().flatten().filter(|(m, _)| *m == 0.0) {
                if (r.a - l).abs() < 1e-7 && r.a != *l {
                    (r.a, r.fa) = (*l, false);
                }
                if (r.b - l).abs() < 1e-7 && r.b != *l {
                    (r.b, r.fb) = (*l, false);
                }
            }
            faixas.push(r);
        }
    }
    faixas.sort_by(|a, b| a.a.total_cmp(&b.a));
    let mut j: Vec<Peca> = vec![];
    for p in faixas {
        match j.last_mut() {
            Some(u) if p.a < u.b || (p.a == u.b && (p.fa || u.fb)) => {
                if p.a == u.a {
                    u.fa |= p.fa;
                }
                if p.b > u.b {
                    (u.b, u.fb) = (p.b, p.fb);
                } else if p.b == u.b {
                    u.fb |= p.fb;
                }
            }
            _ => j.push(p),
        }
    }
    if j.is_empty() { "nenhum valor".into() } else { j.iter().map(intervalo).collect::<Vec<_>>().join("  ∪  ") }
}

pub fn analisar(n: &No, amb: &Ambiente) -> Vec<Item> {
    let f = F { n, amb };
    const ATE: f64 = 100.0;
    // Miolo denso (de 0,005 em 0,005, passando pelos inteiros) e pontas cada vez mais espaçadas.
    let mut xs: Vec<f64> = (-20_000..=20_000).map(|i| i as f64 / 200.0).collect();
    let longe: Vec<f64> = (1..=1500).map(|i| ATE * 10f64.powf(i as f64 / 375.0)).collect();
    let mut todos: Vec<f64> = longe.iter().rev().map(|x| -x).collect();
    todos.append(&mut xs);
    todos.extend(&longe);
    let mut pts = varrer(&f, &todos, ATE);

    let mut r = vec![];
    let mut poe = |titulo, texto: String| r.push(Item { titulo, texto });
    if pts.pecas.is_empty() {
        poe("Domínio", "Não achei nenhum valor de x em que a função exista.".into());
        return r;
    }
    let validos: Vec<f64> = todos.iter().map(|x| f.v(*x)).filter(|y| !y.is_nan()).collect();
    let constante = validos.iter().all(|y| (y - validos[0]).abs() < 1e-12);

    let t = if constante { None } else { periodo(&f, &pts) };
    let mut amostras = todos;
    if let Some(t) = t {
        // Periódica: refaz a conta em torno do zero, com passo do tamanho do período, e
        // guarda só o que cai em [0, T).
        amostras = (-600..=1800).map(|i| i as f64 * t / 1200.0).collect();
        pts = varrer(&f, &amostras, 2.0 * t);
        let dentro = |v: &mut Vec<f64>| v.retain(|x| *x > -1e-6 && *x < t - 1e-6 * t.max(1.0));
        dentro(&mut pts.polos);
        dentro(&mut pts.zeros);
        dentro(&mut pts.maximos);
        dentro(&mut pts.minimos);
        dentro(&mut pts.inflexoes);
    }
    let rep = |s: String| if t.is_some() && !s.is_empty() { format!("{s}\n(e repete a cada {})", numero(t.unwrap_or(0.0))) } else { s };

    // Domínio
    let inteira = pts.pecas.len() == 1 && pts.pecas[0].a.is_infinite() && pts.pecas[0].b.is_infinite();
    let so_furos = pts.pecas.windows(2).all(|p| p[0].b == p[1].a) && pts.pecas[0].a.is_infinite() && pts.pecas[pts.pecas.len() - 1].b.is_infinite();
    let dominio = if inteira {
        "todos os números reais".to_string()
    } else if so_furos {
        let furos: Vec<f64> = pts.pecas.windows(2).map(|p| p[0].b).filter(|x| t.is_none_or(|t| *x > -1e-6 && *x < t - 1e-6 * t.max(1.0))).collect();
        let s: Vec<String> = furos.iter().take(12).map(|x| numero(*x)).collect();
        let mais = if furos.len() > 12 { "…" } else { "" };
        rep(format!("todos os reais, menos x = {}{mais}", s.join(" ; ")))
    } else if let Some(t) = t {
        let s: Vec<String> = pts.pecas.iter().filter(|p| p.b > 1e-9 && p.a < t && p.a.is_finite() && p.b.is_finite()).map(intervalo).collect();
        rep(if s.is_empty() { "parte dos números reais".into() } else { s.join("  ∪  ") })
    } else {
        let s: Vec<String> = pts.pecas.iter().take(8).map(intervalo).collect();
        s.join("  ∪  ") + if pts.pecas.len() > 8 { " ∪ …" } else { "" }
    };
    poe("Domínio", dominio);

    let assint = if t.is_some() || constante { [None, None] } else { [assintota(&f, -1.0), assintota(&f, 1.0)] };
    if constante {
        poe("Imagem", format!("{{{}}}", numero(validos[0])));
    } else {
        poe("Imagem", imagem(&f, &pts, &amostras, &assint));
    }

    let zeros = if pts.toda_zero {
        "a função vale zero em trechos inteiros".into()
    } else if pts.zeros.is_empty() {
        "nenhum encontrado".into()
    } else {
        rep(lista(&pts.zeros, None))
    };
    poe("Zeros (cruza o eixo x)", zeros);
    let y0 = f.v(0.0);
    poe("Cruza o eixo y em", if y0.is_nan() { "não cruza (não existe em x = 0)".into() } else { format!("y = {}", numero(y0)) });

    if constante {
        poe("Tipo", "função constante".into());
        return r;
    }
    let ou = |v: &[f64]| if v.is_empty() { "nenhum encontrado".to_string() } else { rep(lista(v, Some(&f))) };
    poe("Mínimos locais", ou(&pts.minimos));
    poe("Máximos locais", ou(&pts.maximos));
    poe("Pontos de inflexão", ou(&pts.inflexoes));

    poe("Assíntotas verticais", if pts.polos.is_empty() { "nenhuma encontrada".into() } else { rep(lista(&pts.polos, None)) });
    // Uma reta não é assíntota de si mesma.
    let reta = |l: &(f64, f64)| [-7.3, 0.41, 5.9, 63.0].iter().all(|x| (f.v(*x) - l.0 * x - l.1).abs() < 1e-9 * (1.0 + x.abs()));
    let mut hs: Vec<String> = vec![];
    for (l, lado) in assint.iter().zip(["x → −∞", "x → +∞"]) {
        if let Some(l) = l.as_ref().filter(|l| !reta(l)) {
            let eq = match l {
                (0.0, b) => format!("y = {}", numero(*b)),
                (m, b) => {
                    let mx = if *m == 1.0 { "x".into() } else if *m == -1.0 { "−x".into() } else { format!("{}x", numero(*m)) };
                    if *b == 0.0 { format!("y = {mx}") } else { format!("y = {mx} {} {}", if *b < 0.0 { "−" } else { "+" }, numero(b.abs())) }
                }
            };
            hs.push(format!("{eq}  ({lado})"));
        }
    }
    poe("Assíntotas horizontais e oblíquas", if hs.is_empty() { "nenhuma encontrada".into() } else { hs.join("\n") });

    // Paridade
    let igual = |a: f64, b: f64| (a.is_nan() && b.is_nan()) || (a - b).abs() <= 1e-9 * (1.0 + a.abs());
    let prova: Vec<f64> = (1..400).map(|i| i as f64 * 0.0731).collect();
    let par = prova.iter().all(|x| igual(f.v(*x), f.v(-x)));
    let impar = prova.iter().all(|x| igual(f.v(*x), -f.v(-x)));
    poe("Paridade", if par { "par: f(−x) = f(x)" } else if impar { "ímpar: f(−x) = −f(x)" } else { "nem par nem ímpar" }.into());
    poe("Período", t.map_or("não é periódica".into(), numero));

    // Monotonia
    let mut cortes: Vec<f64> = pts.maximos.iter().chain(&pts.minimos).copied().collect();
    cortes.sort_by(f64::total_cmp);
    let mut trechos: Vec<(Peca, i32)> = vec![];
    let limite = t.map(|t| (0.0, t));
    for p in &pts.pecas {
        let (pa, pb) = match limite {
            Some((a, b)) => (p.a.max(a), p.b.min(b)),
            None => (p.a, p.b),
        };
        if pa >= pb {
            continue;
        }
        let mut a = pa;
        for b in cortes.iter().copied().filter(|x| *x > pa + 1e-9 && *x < pb - 1e-9).chain([pb]) {
            let (i0, i1) = (a.max(-1000.0).min(b - 1e-6), b.min(1000.0).max(a + 1e-6));
            let y: Vec<f64> = (1..8).map(|k| f.v(i0 + (i1 - i0) * k as f64 / 8.0)).collect();
            let sobe = y.windows(2).all(|w| w[1] >= w[0]);
            let desce = y.windows(2).all(|w| w[1] <= w[0]);
            let tipo = match (sobe, desce) {
                (true, true) => 0,
                (true, false) => 1,
                (false, true) => -1,
                _ => 2,
            };
            trechos.push((Peca { a, b, fa: false, fb: false }, tipo));
            a = b;
        }
    }
    let nome = |t: i32| match t {
        1 => "crescente",
        -1 => "decrescente",
        0 => "constante",
        _ => "varia",
    };
    let s: Vec<String> = trechos
        .iter()
        .take(12)
        .map(|(p, k)| if p.a.is_infinite() && p.b.is_infinite() { format!("{} em todos os reais", nome(*k)) } else { format!("{} em {}", nome(*k), intervalo(p)) })
        .collect();
    let mais = if trechos.len() > 12 { format!("\ne mais {} trechos", trechos.len() - 12) } else { String::new() };
    poe("Monotonia", rep(s.join("\n") + &mais));
    r
}

#[cfg(test)]
mod tests {
    use super::super::expr::Equacao;
    use super::*;

    fn a(s: &str) -> Vec<Item> {
        analisar(Equacao::ler(s).unwrap().funcao().unwrap(), &Ambiente::default())
    }
    fn q<'a>(v: &'a [Item], t: &str) -> &'a str {
        &v.iter().find(|i| i.titulo.starts_with(t)).unwrap_or_else(|| panic!("sem {t}")).texto
    }

    #[test]
    fn parabola() {
        let v = a("x^2 - 4");
        assert_eq!(q(&v, "Domínio"), "todos os números reais");
        assert_eq!(q(&v, "Imagem"), "[−4 ; +∞)");
        assert_eq!(q(&v, "Zeros"), "x = −2\nx = 2");
        assert_eq!(q(&v, "Cruza o eixo y"), "y = −4");
        assert_eq!(q(&v, "Mínimos"), "(0 ; −4)");
        assert_eq!(q(&v, "Máximos"), "nenhum encontrado");
        assert_eq!(q(&v, "Pontos de inf"), "nenhum encontrado");
        assert!(q(&v, "Paridade").starts_with("par"));
        assert_eq!(q(&v, "Período"), "não é periódica");
        assert_eq!(q(&v, "Monotonia"), "decrescente em (−∞ ; 0)\ncrescente em (0 ; +∞)");
    }

    #[test]
    fn cubica() {
        let v = a("x^3 - 3x");
        assert_eq!(q(&v, "Máximos"), "(−1 ; 2)");
        assert_eq!(q(&v, "Mínimos"), "(1 ; −2)");
        assert_eq!(q(&v, "Pontos de inf"), "(0 ; 0)");
        assert!(q(&v, "Paridade").starts_with("ímpar"));
        assert_eq!(q(&v, "Zeros"), "x = −1,73205\nx = 0\nx = 1,73205");
    }

    #[test]
    fn hiperbole() {
        let v = a("1/x");
        assert_eq!(q(&v, "Domínio"), "todos os reais, menos x = 0");
        assert_eq!(q(&v, "Imagem"), "(−∞ ; 0)  ∪  (0 ; +∞)");
        assert_eq!(q(&v, "Zeros"), "nenhum encontrado");
        assert_eq!(q(&v, "Assíntotas v"), "x = 0");
        assert_eq!(q(&v, "Assíntotas h"), "y = 0  (x → −∞)\ny = 0  (x → +∞)");
        assert_eq!(q(&v, "Monotonia"), "decrescente em (−∞ ; 0)\ndecrescente em (0 ; +∞)");
        let v = a("1/(x-1)^2");
        assert_eq!(q(&v, "Assíntotas v"), "x = 1");
        assert_eq!(q(&v, "Imagem"), "(0 ; +∞)");
        let v = a("x + 1/x");
        assert_eq!(q(&v, "Assíntotas h"), "y = x  (x → −∞)\ny = x  (x → +∞)");
    }

    #[test]
    fn trigonometricas() {
        let v = a("sin(x)");
        assert_eq!(q(&v, "Período"), "2π");
        assert_eq!(q(&v, "Imagem"), "[−1 ; 1]");
        assert!(q(&v, "Zeros").starts_with("x = 0\nx = π\n(e repete a cada 2π"), "{}", q(&v, "Zeros"));
        assert!(q(&v, "Máximos").starts_with("(π/2 ; 1)"));
        assert!(q(&v, "Pontos de inf").starts_with("(0 ; 0)\n(π ; 0)"), "{}", q(&v, "Pontos de inf"));
        let v = a("tan(x)");
        assert_eq!(q(&v, "Período"), "π");
        assert!(q(&v, "Assíntotas v").starts_with("x = π/2"));
        assert_eq!(q(&v, "Imagem"), "todos os números reais");
        assert_eq!(q(&a("sin(3x) + 2"), "Período"), "2π/3");
        assert_eq!(q(&a("x sin(x)"), "Período"), "não é periódica");
    }

    #[test]
    fn dominio_parcial_e_constante() {
        let v = a("sqrt(x-2)");
        assert_eq!(q(&v, "Domínio"), "[2 ; +∞)");
        assert_eq!(q(&v, "Imagem"), "[0 ; +∞)");
        assert_eq!(q(&v, "Assíntotas v"), "nenhuma encontrada");
        let v = a("ln(x)");
        assert_eq!(q(&v, "Domínio"), "(0 ; +∞)");
        assert_eq!(q(&v, "Assíntotas v"), "x = 0");
        assert_eq!(q(&v, "Imagem"), "todos os números reais");
        let v = a("e^x");
        assert_eq!(q(&v, "Domínio"), "todos os números reais");
        assert_eq!(q(&a("e^(-x)"), "Domínio"), "todos os números reais");
        assert_eq!(q(&a("1/(1+x^2)"), "Imagem"), "(0 ; 1]");
        assert_eq!(q(&a("x^2/(1+x^4)"), "Mínimos"), "(0 ; 0)");
        assert_eq!(q(&v, "Imagem"), "(0 ; +∞)");
        assert_eq!(q(&v, "Assíntotas h"), "y = 0  (x → −∞)");
        assert_eq!(q(&a("atan(x)"), "Assíntotas h"), "y = −π/2  (x → −∞)\ny = π/2  (x → +∞)");
        let v = a("7");
        assert_eq!(q(&v, "Imagem"), "{7}");
        assert_eq!(q(&v, "Tipo"), "função constante");
        assert!(a("sqrt(-1-x^2)").len() == 1);
        assert_eq!(q(&a("2x+1"), "Assíntotas h"), "nenhuma encontrada");
        assert_eq!(q(&a("|x|"), "Mínimos"), "(0 ; 0)");
    }
}
