//! Som em memória, sem aparelho: reamostragem e velocidade sem mudar o tom (WSOLA). Mesmo
//! tratamento do Media Player. Tudo em estéreo, `f32`.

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

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn seno(freq: f64, taxa: u32, secs: f64, amp: f32) -> Vec<Quadro> {
        (0..(taxa as f64 * secs).round() as usize)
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

    #[test]
    fn velocidade_de_meia_a_quatro_vezes_mantem_o_tom() {
        let taxa = 48000;
        for freq in [110.0, 440.0, 1000.0] {
            let ent = seno(freq, taxa, 4.0, 0.5);
            for vel in crate::tocador::VELOCIDADES {
                let mut w = Wsola::new(taxa, vel);
                let mut s = Vec::new();
                for p in ent.chunks(1000) {
                    w.entrar(p);
                    while !w.precisa_entrada() && w.passo(&mut s).is_some() {}
                }
                w.acabar();
                while w.passo(&mut s).is_some() {}
                let dur = s.len() as f64 / taxa as f64;
                assert!((dur - 4.0 / vel).abs() < 0.03, "{vel}x: durou {dur}");
                let f = frequencia(&s, taxa);
                assert!((f - freq).abs() / freq < 0.01, "{freq} Hz a {vel}x virou {f}");
                if vel == 1.0 {
                    assert_eq!(s, ent);
                }
            }
        }
    }

    #[test]
    fn reamostra_sem_mudar_o_tom() {
        for (de, para) in [(44100, 48000), (48000, 44100), (16000, 48000)] {
            let mut r = Reamostrador::new(de, para);
            let mut s = Vec::new();
            r.processar(&seno(1000.0, de, 1.0, 0.5), &mut s);
            r.fim(&mut s);
            assert!((s.len() as f64 / para as f64 - 1.0).abs() < 0.005);
            assert!((frequencia(&s[2000..s.len() - 2000], para) - 1000.0).abs() < 1.0);
        }
    }
}
