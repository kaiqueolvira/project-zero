//! Tratamento de som em memória, sem dispositivo: reamostragem, velocidade sem mudar o tom
//! (WSOLA), equalizador de 10 faixas e limitador. Tudo em estéreo, `f32`.

pub type Quadro = [f32; 2];

// ---------------------------------------------------------------- reamostragem

const MEIO: usize = 16; // metade do filtro, em amostras
const FASES: usize = 256;

/// Muda a taxa de amostragem com um filtro sinc janelado. Com taxas iguais, copia sem tocar.
pub struct Reamostrador {
    passo: f64,
    igual: bool,
    pos: f64,
    buf: Vec<Quadro>,
    tabela: Vec<f32>,
}

impl Reamostrador {
    pub fn new(de: u32, para: u32) -> Self {
        let igual = de == para;
        let corte = (para as f64 / de as f64).min(1.0) * if igual { 1.0 } else { 0.96 };
        let mut tabela = Vec::new();
        if !igual {
            tabela.reserve((FASES + 1) * MEIO * 2);
            for f in 0..=FASES {
                let frac = f as f64 / FASES as f64;
                let ini = tabela.len();
                let mut soma = 0.0;
                for k in 0..MEIO * 2 {
                    let x = k as f64 - (MEIO as f64 - 1.0) - frac;
                    let s = if x.abs() < 1e-9 { corte } else { (std::f64::consts::PI * x * corte).sin() / (std::f64::consts::PI * x) };
                    let j = x / MEIO as f64;
                    let w = if j.abs() >= 1.0 { 0.0 } else { 0.42 + 0.5 * (std::f64::consts::PI * j).cos() + 0.08 * (2.0 * std::f64::consts::PI * j).cos() };
                    soma += s * w;
                    tabela.push((s * w) as f32);
                }
                for v in &mut tabela[ini..] {
                    *v /= soma as f32;
                }
            }
        }
        Reamostrador { passo: de as f64 / para as f64, igual, pos: MEIO as f64, buf: vec![[0.0; 2]; if igual { 0 } else { MEIO }], tabela }
    }

    pub fn processar(&mut self, ent: &[Quadro], sai: &mut Vec<Quadro>) {
        if self.igual {
            sai.extend_from_slice(ent);
            return;
        }
        self.buf.extend_from_slice(ent);
        while (self.pos as usize) + MEIO < self.buf.len() {
            let i = self.pos as usize;
            let f = (self.pos - i as f64) * FASES as f64;
            let (fi, ff) = (f as usize, (f - f.floor()) as f32);
            let a = &self.tabela[fi * MEIO * 2..(fi + 1) * MEIO * 2];
            let b = &self.tabela[(fi + 1) * MEIO * 2..(fi + 2) * MEIO * 2];
            let mut q = [0.0f32; 2];
            for ((s, a), b) in self.buf[i + 1 - MEIO..i + 1 + MEIO].iter().zip(a).zip(b) {
                let c = a + (b - a) * ff;
                q[0] += s[0] * c;
                q[1] += s[1] * c;
            }
            sai.push(q);
            self.pos += self.passo;
        }
        let tirar = (self.pos as usize).saturating_sub(MEIO).min(self.buf.len());
        self.buf.drain(..tirar);
        self.pos -= tirar as f64;
    }

    /// Solta o que ficou preso no filtro (fim do arquivo).
    pub fn fim(&mut self, sai: &mut Vec<Quadro>) {
        if !self.igual {
            self.processar(&[[0.0; 2]; MEIO], sai);
        }
    }
}

// ---------------------------------------------------------------- velocidade sem mudar o tom

/// WSOLA: corta o som em pedaços e emenda cada um no ponto mais parecido com a continuação
/// natural. Com velocidade 1 a saída é idêntica à entrada, amostra por amostra.
pub struct Wsola {
    pub vel: f64,
    hs: usize,
    busca: usize,
    ent: Vec<Quadro>,
    /// Quadros já descartados do começo de `ent` (posição absoluta no fluxo).
    base: u64,
    /// Onde a leitura deveria estar, em quadros absolutos.
    alvo: f64,
    /// Começo da continuação natural do último pedaço, absoluto.
    cont: u64,
    acabou: bool,
}

/// Um passo de quantas amostras a correlação pula (basta para achar o ponto de emenda).
const DEC: usize = 4;

impl Wsola {
    pub fn new(taxa: u32, vel: f64) -> Self {
        Wsola {
            vel,
            hs: (taxa as usize / 50).max(64),
            busca: (taxa as usize * 12 / 1000).max(32),
            ent: Vec::new(),
            base: 0,
            alvo: 0.0,
            cont: 0,
            acabou: false,
        }
    }

    pub fn entrar(&mut self, q: &[Quadro]) {
        self.ent.extend_from_slice(q);
    }

    /// Quadros recebidos desde o começo.
    pub fn recebidos(&self) -> u64 {
        self.base + self.ent.len() as u64
    }

    pub fn acabar(&mut self) {
        self.acabou = true;
    }

    /// Mais som vai chegar (a próxima faixa entrou na sequência).
    pub fn continuar(&mut self) {
        self.acabou = false;
    }

    fn normal(&self) -> bool {
        (self.vel - 1.0).abs() < 1e-6
    }

    pub fn precisa_entrada(&self) -> bool {
        if self.acabou {
            return false;
        }
        let ate = if self.normal() { self.cont + self.hs as u64 } else { (self.alvo as u64).max(self.cont) + (self.busca + self.hs) as u64 };
        self.recebidos() < ate
    }

    fn q(&self, abs: u64) -> Quadro {
        abs.checked_sub(self.base).and_then(|i| self.ent.get(i as usize)).copied().unwrap_or([0.0; 2])
    }

    /// Produz o próximo pedaço. Devolve a posição (em quadros de entrada) onde ele começa,
    /// ou `None` quando acabou.
    pub fn passo(&mut self, sai: &mut Vec<Quadro>) -> Option<f64> {
        let total = self.recebidos();
        if self.normal() {
            let ini = self.cont;
            if ini >= total {
                return None;
            }
            let n = (total - ini).min(self.hs as u64);
            let i = (ini - self.base) as usize;
            sai.extend_from_slice(&self.ent[i..i + n as usize]);
            self.cont = ini + n;
            self.alvo = self.cont as f64;
            self.descartar();
            return Some(ini as f64);
        }
        if self.alvo >= total as f64 {
            return None;
        }
        let ini = self.alvo;
        let p = self.melhor(ini as u64);
        let falta = ((total as f64 - ini) / self.vel).ceil() as usize;
        let n = self.hs.min(falta.max(1));
        for k in 0..n {
            let a = self.q(self.cont + k as u64);
            let b = self.q(p + k as u64);
            let g = 0.5 - 0.5 * (std::f32::consts::PI * (k as f32 + 0.5) / self.hs as f32).cos();
            sai.push([a[0] + (b[0] - a[0]) * g, a[1] + (b[1] - a[1]) * g]);
        }
        self.cont = p + n as u64;
        self.alvo += n as f64 * self.vel;
        self.descartar();
        Some(ini)
    }

    fn descartar(&mut self) {
        let min = self.cont.min((self.alvo as u64).saturating_sub(self.busca as u64));
        let n = min.saturating_sub(self.base).min(self.ent.len() as u64) as usize;
        // Só descarta de tempos em tempos: mover a memória a cada pedaço custa à toa.
        if n > 8192 {
            self.ent.drain(..n);
            self.base += n as u64;
        }
    }

    fn melhor(&self, alvo: u64) -> u64 {
        let mono = |abs: u64| {
            let q = self.q(abs);
            q[0] + q[1]
        };
        let refer: Vec<f32> = (0..self.hs / DEC).map(|k| mono(self.cont + (k * DEC) as u64)).collect();
        let nota = |p: u64| {
            let (mut c, mut e) = (0.0f32, 1e-9f32);
            for (k, r) in refer.iter().enumerate() {
                let v = mono(p + (k * DEC) as u64);
                c += v * r;
                e += v * v;
            }
            c / e.sqrt()
        };
        let ini = alvo.saturating_sub(self.busca as u64).max(self.base);
        let fim = alvo + self.busca as u64;
        let (mut melhor, mut nm) = (alvo, nota(alvo) + 1e-6);
        let mut p = ini;
        while p <= fim {
            let n = nota(p);
            if n > nm {
                (melhor, nm) = (p, n);
            }
            p += DEC as u64;
        }
        for p in melhor.saturating_sub(DEC as u64 - 1).max(self.base)..=melhor + DEC as u64 - 1 {
            let n = nota(p);
            if n > nm {
                (melhor, nm) = (p, n);
            }
        }
        melhor
    }
}

// ---------------------------------------------------------------- equalizador

pub const FAIXAS: [f32; 10] = [31.25, 62.5, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];
pub const GANHO_MAX: f32 = 12.0;

/// Predefinidos: os do Media Player do Windows e os clássicos dos tocadores.
pub const PREDEFINIDOS: &[(&str, [f32; 10])] = &[
    ("Plano", [0.0; 10]),
    ("Reforço de graves", [7.0, 6.0, 5.0, 3.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ("Reforço de agudos", [0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 3.0, 5.0, 6.0, 7.0]),
    ("Fones de ouvido", [3.0, 5.0, 3.0, 0.0, -1.0, 0.0, 1.0, 3.0, 5.0, 6.0]),
    ("Notebook", [0.0, 2.0, 5.0, 5.0, 3.0, 1.0, 1.0, 2.0, 4.0, 4.0]),
    ("Alto-falantes portáteis", [0.0, 3.0, 6.0, 5.0, 2.0, 0.0, 2.0, 3.0, 4.0, 3.0]),
    ("Aparelho de som", [4.0, 3.0, 2.0, 0.0, -1.0, -1.0, 0.0, 2.0, 3.0, 3.0]),
    ("TV", [-2.0, 0.0, 2.0, 2.0, 2.0, 3.0, 4.0, 3.0, 1.0, 0.0]),
    ("Carro", [5.0, 4.0, 1.0, -1.0, -1.0, 0.0, 1.0, 3.0, 4.0, 4.0]),
    ("Clássico", [4.0, 3.0, 2.0, 1.0, -1.0, -1.0, 0.0, 2.0, 3.0, 4.0]),
    ("Rock", [5.0, 4.0, 3.0, 1.0, -1.0, -1.0, 1.0, 3.0, 4.0, 5.0]),
    ("Pop", [-1.0, 1.0, 3.0, 4.0, 4.0, 3.0, 1.0, 0.0, -1.0, -1.0]),
    ("Jazz", [3.0, 2.0, 1.0, 2.0, -1.0, -1.0, 0.0, 1.0, 3.0, 4.0]),
    ("Eletrônica", [5.0, 5.0, 2.0, 0.0, -2.0, 1.0, 1.0, 2.0, 4.0, 5.0]),
    ("Voz", [-3.0, -2.0, 0.0, 2.0, 4.0, 4.0, 4.0, 2.0, 0.0, -2.0]),
];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct AjusteEq {
    pub ligado: bool,
    pub ganhos: [f32; 10],
    /// Pré-ganho pedido pela pessoa, em dB. A folga para não estourar é somada sozinha.
    pub pre: f32,
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [[f32; 2]; 2],
}

/// Largura de cada faixa: uma oitava.
const Q: f64 = 1.414;

fn pico(freq: f64, db: f64, taxa: f64) -> Option<([f64; 3], [f64; 2])> {
    if freq >= taxa * 0.49 || db.abs() < 0.01 {
        return None;
    }
    let a = 10f64.powf(db / 40.0);
    let w = 2.0 * std::f64::consts::PI * freq / taxa;
    let al = w.sin() / (2.0 * Q);
    let a0 = 1.0 + al / a;
    Some(([(1.0 + al * a) / a0, -2.0 * w.cos() / a0, (1.0 - al * a) / a0], [-2.0 * w.cos() / a0, (1.0 - al / a) / a0]))
}

/// Resposta do conjunto de filtros em `f` Hz, em dB (sem o pré-ganho).
pub fn resposta(ganhos: &[f32; 10], f: f64, taxa: f64) -> f64 {
    let w = 2.0 * std::f64::consts::PI * f / taxa;
    let mut total = 0.0;
    for (fr, g) in FAIXAS.iter().zip(ganhos) {
        let Some((b, a)) = pico(*fr as f64, *g as f64, taxa) else { continue };
        let m = |c0: f64, c1: f64, c2: f64| {
            let re = c0 + c1 * w.cos() + c2 * (2.0 * w).cos();
            let im = c1 * w.sin() + c2 * (2.0 * w).sin();
            re * re + im * im
        };
        total += 10.0 * (m(b[0], b[1], b[2]) / m(1.0, a[0], a[1])).log10();
    }
    total
}

/// Quanto baixar (dB, ≤ 0) para o maior reforço do equalizador não passar do nível original.
pub fn folga(ganhos: &[f32; 10], taxa: f64) -> f32 {
    let mut max = 0.0f64;
    let mut f = 20.0;
    while f < taxa * 0.49 {
        max = max.max(resposta(ganhos, f, taxa));
        f *= 1.03;
    }
    -max as f32
}

pub struct Equalizador {
    taxa: u32,
    ajuste: AjusteEq,
    filtros: [Option<Biquad>; 10],
    alvo: f32,
    ganho: f32,
}

impl Equalizador {
    pub fn new(taxa: u32) -> Self {
        Equalizador { taxa, ajuste: AjusteEq::default(), filtros: [None; 10], alvo: 1.0, ganho: 1.0 }
    }

    pub fn ajustar(&mut self, a: AjusteEq) {
        self.ajuste = a;
        for i in 0..10 {
            let c = if a.ligado { pico(FAIXAS[i] as f64, a.ganhos[i] as f64, self.taxa as f64) } else { None };
            // Guarda o estado do filtro: trocar no meio da música não dá estalo.
            let z = self.filtros[i].map(|f| f.z).unwrap_or_default();
            self.filtros[i] = c.map(|(b, a)| Biquad { b: b.map(|v| v as f32), a: a.map(|v| v as f32), z });
        }
        self.alvo = if a.ligado { 10f32.powf((a.pre + folga(&a.ganhos, self.taxa as f64)) / 20.0) } else { 1.0 };
    }

    pub fn zerar(&mut self) {
        for f in self.filtros.iter_mut().flatten() {
            f.z = Default::default();
        }
        self.ganho = self.alvo;
    }

    pub fn processar(&mut self, q: &mut [Quadro]) {
        if q.is_empty() || (!self.ajuste.ligado && self.ganho == 1.0) {
            return;
        }
        let passo = (self.alvo - self.ganho) / q.len() as f32;
        for s in q.iter_mut() {
            self.ganho += passo;
            s[0] *= self.ganho;
            s[1] *= self.ganho;
        }
        self.ganho = self.alvo;
        for f in self.filtros.iter_mut().flatten() {
            for s in q.iter_mut() {
                for c in 0..2 {
                    let x = s[c];
                    let y = f.b[0] * x + f.z[c][0];
                    f.z[c][0] = f.b[1] * x - f.a[0] * y + f.z[c][1];
                    f.z[c][1] = f.b[2] * x - f.a[1] * y;
                    s[c] = y;
                }
            }
        }
    }
}

/// Limitador: nenhuma amostra passa de 1,0. Som que já cabe passa sem mudar.
pub struct Limitador {
    ganho: f32,
    volta: f32,
}

impl Limitador {
    pub fn new(taxa: u32) -> Self {
        Limitador { ganho: 1.0, volta: 1.0 - (-1.0 / (0.08 * taxa as f32)).exp() }
    }

    pub fn processar(&mut self, q: &mut [Quadro]) {
        for s in q {
            let pico = s[0].abs().max(s[1].abs());
            // `max` ignora NaN: confere os dois lados.
            if !s[0].is_finite() || !s[1].is_finite() {
                *s = [0.0; 2];
                continue;
            }
            if self.ganho < 1.0 {
                self.ganho += (1.0 - self.ganho) * self.volta;
                if self.ganho > 0.9999 {
                    self.ganho = 1.0;
                }
            }
            if pico * self.ganho > 1.0 {
                self.ganho = 1.0 / pico;
            }
            if self.ganho < 1.0 {
                s[0] = (s[0] * self.ganho).clamp(-1.0, 1.0);
                s[1] = (s[1] * self.ganho).clamp(-1.0, 1.0);
            }
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn seno(freq: f64, taxa: u32, secs: f64, amp: f32) -> Vec<Quadro> {
        (0..(taxa as f64 * secs) as usize)
            .map(|i| {
                let v = (2.0 * std::f64::consts::PI * freq * i as f64 / taxa as f64).sin() as f32 * amp;
                [v, v]
            })
            .collect()
    }

    /// Frequência por passagens em zero (subindo), com interpolação.
    pub fn frequencia(q: &[Quadro], taxa: u32) -> f64 {
        let mut z = Vec::new();
        for i in 1..q.len() {
            if q[i - 1][0] < 0.0 && q[i][0] >= 0.0 {
                z.push(i as f64 - 1.0 + (-q[i - 1][0] / (q[i][0] - q[i - 1][0])) as f64);
            }
        }
        if z.len() < 2 { 0.0 } else { (z.len() - 1) as f64 / (z[z.len() - 1] - z[0]) * taxa as f64 }
    }

    pub fn rms(q: &[Quadro]) -> f64 {
        (q.iter().map(|s| (s[0] as f64).powi(2)).sum::<f64>() / q.len().max(1) as f64).sqrt()
    }

    fn esticar(ent: &[Quadro], taxa: u32, vel: f64) -> Vec<Quadro> {
        let mut w = Wsola::new(taxa, vel);
        let mut sai = Vec::new();
        for p in ent.chunks(1000) {
            w.entrar(p);
            while !w.precisa_entrada() {
                if w.passo(&mut sai).is_none() {
                    break;
                }
            }
        }
        w.acabar();
        while w.passo(&mut sai).is_some() {}
        sai
    }

    #[test]
    fn velocidade_mantem_o_tom_e_muda_a_duracao() {
        let taxa = 48000;
        for freq in [110.0, 440.0, 1000.0] {
            let ent = seno(freq, taxa, 3.0, 0.5);
            for vel in [0.25, 0.5, 0.75, 1.25, 1.5, 2.0] {
                let s = esticar(&ent, taxa, vel);
                let dur = s.len() as f64 / taxa as f64;
                assert!((dur - 3.0 / vel).abs() < 0.03, "{vel}x: durou {dur}");
                let f = frequencia(&s, taxa);
                assert!((f - freq).abs() / freq < 0.01, "{freq} Hz a {vel}x virou {f}");
                let r = rms(&s[2000..s.len() - 2000]);
                assert!((r - 0.3535).abs() < 0.03, "nível a {vel}x: {r}");
            }
        }
    }

    #[test]
    fn velocidade_normal_e_identica() {
        let ent = seno(333.0, 44100, 1.3, 0.9);
        assert_eq!(esticar(&ent, 44100, 1.0), ent);
    }

    #[test]
    fn reamostra_sem_mudar_tom_nem_nivel() {
        for (de, para) in [(44100, 48000), (48000, 44100), (96000, 48000), (22050, 48000)] {
            let ent = seno(1000.0, de, 1.0, 0.5);
            let mut r = Reamostrador::new(de, para);
            let mut s = Vec::new();
            for p in ent.chunks(777) {
                r.processar(p, &mut s);
            }
            r.fim(&mut s);
            assert!((s.len() as i64 - para as i64).abs() <= 2, "{de}->{para}: {}", s.len());
            assert!((frequencia(&s, para) - 1000.0).abs() < 1.0);
            assert!((rms(&s[500..s.len() - 500]) - 0.3535).abs() < 0.005);
        }
        // Som acima do limite da taxa nova some em vez de virar outro tom.
        let mut r = Reamostrador::new(96000, 44100);
        let mut s = Vec::new();
        r.processar(&seno(30000.0, 96000, 1.0, 0.5), &mut s);
        assert!(rms(&s[500..]) < 0.01);
    }

    #[test]
    fn equalizador_reforca_a_faixa_certa_sem_estourar() {
        let taxa = 48000;
        for (nome, g) in PREDEFINIDOS {
            let mut maior = 0.0f32;
            for f in [31.25, 62.5, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0] {
                let mut eq = Equalizador::new(taxa);
                eq.ajustar(AjusteEq { ligado: true, ganhos: *g, pre: 0.0 });
                eq.zerar();
                let mut s = seno(f, taxa, 0.5, 1.0);
                eq.processar(&mut s);
                let fim = &s[12000..];
                maior = fim.iter().fold(maior, |m, q| m.max(q[0].abs()));
                let db = 20.0 * (rms(fim) / 0.7071).log10();
                let esperado = resposta(g, f, taxa as f64) + folga(g, taxa as f64) as f64;
                assert!((db - esperado).abs() < 0.3, "{nome} em {f}: {db} x {esperado}");
            }
            assert!(maior <= 1.02, "{nome} passou do nível: {maior}");
        }
    }

    #[test]
    fn equalizador_desligado_nao_toca_no_som() {
        let ent = seno(440.0, 48000, 0.2, 0.7);
        let mut s = ent.clone();
        let mut eq = Equalizador::new(48000);
        eq.ajustar(AjusteEq { ligado: false, ganhos: [12.0; 10], pre: 12.0 });
        eq.processar(&mut s);
        assert_eq!(s, ent);
    }

    #[test]
    fn limitador_segura_o_pico() {
        let mut s = seno(440.0, 48000, 1.0, 4.0);
        s.push([f32::NAN, 0.0]);
        Limitador::new(48000).processar(&mut s);
        assert!(s.iter().all(|q| q[0].abs() <= 1.0 && q[1].abs() <= 1.0));
        let ent = seno(440.0, 48000, 0.1, 1.0);
        let mut s = ent.clone();
        Limitador::new(48000).processar(&mut s);
        assert_eq!(s, ent);
    }
}
