//! Reprodução de som. Uma thread decodifica e trata o som (velocidade, equalizador) e enche
//! uma fila curta; o dispositivo só esvazia. A troca de faixa acontece dentro da fila, sem
//! intervalo. Em teste não há dispositivo: a fila é esvaziada no ritmo do relógio, em silêncio.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rodio::cpal::traits::{DeviceTrait, HostTrait};
use rodio::{OutputStream, Source, cpal};

use crate::dsp::{AjusteEq, Equalizador, Limitador, Quadro, Reamostrador, Wsola};
use crate::fonte::{self, ComSilencio, Fonte};

// ---------------------------------------------------------------- motor (sem dispositivo)

/// Pedaço de som pronto para tocar.
pub struct Bloco {
    pub quadros: Vec<Quadro>,
    /// Faixa a que pertence e onde começa nela, em segundos.
    pub faixa: u64,
    pub pos: f64,
    pub vel: f64,
}

struct Marco {
    quadro: u64,
    faixa: u64,
    pos: f64,
}

/// Junta tudo: fonte → taxa → velocidade → equalizador → limitador.
pub struct Motor {
    taxa: u32,
    atual: Option<Box<dyn Fonte>>,
    proxima: Option<(u64, Box<dyn Fonte>)>,
    faixa: u64,
    ream: Reamostrador,
    ream_de: u32,
    wsola: Wsola,
    eq: Equalizador,
    lim: Limitador,
    marcos: VecDeque<Marco>,
    tmp: Vec<Quadro>,
}

impl Motor {
    pub fn new(taxa: u32) -> Self {
        Motor {
            taxa,
            atual: None,
            proxima: None,
            faixa: 0,
            ream: Reamostrador::new(taxa, taxa),
            ream_de: taxa,
            wsola: Wsola::new(taxa, 1.0),
            eq: Equalizador::new(taxa),
            lim: Limitador::new(taxa),
            marcos: VecDeque::new(),
            tmp: Vec::new(),
        }
    }

    fn recomecar(&mut self, pos: f64) {
        let de = self.atual.as_ref().map(|f| f.taxa()).unwrap_or(self.taxa);
        self.ream = Reamostrador::new(de, self.taxa);
        self.ream_de = de;
        self.wsola = Wsola::new(self.taxa, self.wsola.vel);
        self.eq.zerar();
        self.marcos = VecDeque::from([Marco { quadro: 0, faixa: self.faixa, pos }]);
    }

    pub fn abrir(&mut self, faixa: u64, mut f: Box<dyn Fonte>, inicio: f64) {
        if inicio > 0.0 {
            f.ir(inicio);
        }
        self.atual = Some(f);
        self.proxima = None;
        self.faixa = faixa;
        self.recomecar(inicio);
    }

    pub fn emendar(&mut self, p: Option<(u64, Box<dyn Fonte>)>) {
        self.proxima = p;
    }

    pub fn ir(&mut self, secs: f64) {
        if let Some(f) = &mut self.atual {
            f.ir(secs);
        }
        self.recomecar(secs);
    }

    pub fn velocidade(&mut self, v: f64) {
        self.wsola.vel = v;
    }

    pub fn equalizar(&mut self, a: AjusteEq) {
        self.eq.ajustar(a);
    }

    /// O próximo pedaço pronto; `None` quando não há mais nada.
    pub fn bloco(&mut self) -> Option<Bloco> {
        while self.wsola.precisa_entrada() {
            self.alimentar();
        }
        let mut quadros = Vec::new();
        let vel = self.wsola.vel;
        let ini = self.wsola.passo(&mut quadros)?;
        self.eq.processar(&mut quadros);
        self.lim.processar(&mut quadros);
        while self.marcos.len() > 1 && self.marcos[1].quadro as f64 <= ini {
            self.marcos.pop_front();
        }
        let m = self.marcos.front()?;
        Some(Bloco { quadros, faixa: m.faixa, pos: m.pos + (ini - m.quadro as f64) / self.taxa as f64, vel })
    }

    fn alimentar(&mut self) {
        self.tmp.clear();
        let mut novos = Vec::new();
        let tem = self.atual.as_mut().is_some_and(|f| f.ler(&mut self.tmp));
        if tem {
            let de = self.atual.as_ref().map(|f| f.taxa()).unwrap_or(self.taxa);
            if de != self.ream_de {
                self.ream.fim(&mut novos);
                self.ream = Reamostrador::new(de, self.taxa);
                self.ream_de = de;
            }
            self.ream.processar(&self.tmp, &mut novos);
            self.wsola.entrar(&novos);
            return;
        }
        // Acabou: emenda a próxima no mesmo fluxo, sem um quadro de silêncio no meio.
        let Some((id, f)) = self.proxima.take() else {
            self.ream.fim(&mut novos);
            self.wsola.entrar(&novos);
            self.wsola.acabar();
            self.atual = None;
            return;
        };
        if f.taxa() != self.ream_de {
            self.ream.fim(&mut novos);
            self.wsola.entrar(&novos);
            self.ream = Reamostrador::new(f.taxa(), self.taxa);
            self.ream_de = f.taxa();
        }
        self.marcos.push_back(Marco { quadro: self.wsola.recebidos(), faixa: id, pos: 0.0 });
        self.faixa = id;
        self.atual = Some(f);
        self.wsola.continuar();
    }
}

// ---------------------------------------------------------------- fila entre as threads

#[derive(Default)]
struct Fila {
    blocos: VecDeque<Bloco>,
    /// Quadro atual dentro do primeiro bloco.
    i: usize,
    quadros: usize,
    pos: f64,
    faixa: u64,
    fim: bool,
}

/// O que as threads dividem. Também é o relógio do vídeo.
pub struct Comum {
    fila: Mutex<Fila>,
    tocando: AtomicBool,
    /// O vídeo segura o som até o primeiro quadro estar pronto.
    pub segurar: AtomicBool,
    terminou: AtomicBool,
    volume: AtomicU32,
    taxa: AtomicU32,
    ganho: AtomicU32,
    /// Dispositivo que ainda pode puxar; os antigos param sozinhos.
    dono: AtomicU64,
}

impl Comum {
    fn new() -> Self {
        Comum {
            fila: Mutex::default(),
            tocando: AtomicBool::new(false),
            segurar: AtomicBool::new(false),
            terminou: AtomicBool::new(false),
            volume: AtomicU32::new(1f32.to_bits()),
            taxa: AtomicU32::new(48000),
            ganho: AtomicU32::new(0),
            dono: AtomicU64::new(0),
        }
    }

    fn fila(&self) -> std::sync::MutexGuard<'_, Fila> {
        self.fila.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn posicao(&self) -> f64 {
        self.fila().pos
    }

    /// Enche `sai` com o que deve soar agora (silêncio se pausado ou sem som pronto).
    fn puxar(&self, sai: &mut [Quadro]) {
        let liga = self.tocando.load(Ordering::Relaxed) && !self.segurar.load(Ordering::Relaxed);
        let vol = f32::from_bits(self.volume.load(Ordering::Relaxed));
        let mut g = f32::from_bits(self.ganho.load(Ordering::Relaxed));
        let alvo = if liga { vol } else { 0.0 };
        let taxa = self.taxa.load(Ordering::Relaxed).max(1) as f32;
        // Sobe e desce o volume em 5 ms para não estalar.
        let passo = 1.0 / (0.005 * taxa);
        let mut fila = self.fila();
        for s in sai.iter_mut() {
            if !liga && g <= 0.0 {
                *s = [0.0; 2];
                continue;
            }
            g = if g < alvo { (g + passo).min(alvo) } else { (g - passo).max(alvo) };
            loop {
                let i = fila.i;
                let Some(b) = fila.blocos.front() else {
                    *s = [0.0; 2];
                    break;
                };
                if let Some(q) = b.quadros.get(i) {
                    let (faixa, pos) = (b.faixa, b.pos + i as f64 / taxa as f64 * b.vel);
                    *s = [q[0] * g, q[1] * g];
                    (fila.faixa, fila.pos) = (faixa, pos);
                    fila.i += 1;
                    fila.quadros = fila.quadros.saturating_sub(1);
                    break;
                }
                fila.blocos.pop_front();
                fila.i = 0;
            }
        }
        if fila.fim && fila.quadros == 0 && liga {
            self.terminou.store(true, Ordering::Relaxed);
        }
        self.ganho.store(g.to_bits(), Ordering::Relaxed);
    }
}

/// Liga a fila ao rodio.
struct Torneira {
    c: Arc<Comum>,
    dono: u64,
    taxa: u32,
    buf: Vec<Quadro>,
    i: usize,
}

impl Iterator for Torneira {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.i >= self.buf.len() * 2 {
            if self.c.dono.load(Ordering::Relaxed) != self.dono {
                return None;
            }
            self.c.puxar(&mut self.buf);
            self.i = 0;
        }
        let v = self.buf[self.i / 2][self.i % 2];
        self.i += 1;
        Some(v)
    }
}

impl Source for Torneira {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        self.taxa
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

// ---------------------------------------------------------------- comandos

/// O que abrir.
#[derive(Clone, Debug)]
pub struct Pedido {
    pub caminho: String,
    pub inicio: f64,
    /// Vídeo: faixa de áudio escolhida e duração da imagem.
    pub video: Option<(Option<u32>, f64)>,
}

enum Cmd {
    Abrir(u64, Pedido, Option<Sender<Result<f64, String>>>),
    Emendar(Option<(u64, String)>),
    Ir(f64),
    Velocidade(f64),
    Eq(AjusteEq),
    Taxa(u32),
    Parar,
}

/// Som guardado na fila: pouco, para velocidade e equalizador responderem na hora.
const RESERVA: f64 = 0.15;

fn abrir_pedido(p: &Pedido) -> Result<Box<dyn Fonte>, String> {
    match p.video {
        None => fonte::abrir(Path::new(&p.caminho)),
        Some((faixa, dur)) => {
            let som = crate::mf::SomMf::abrir(&p.caminho, faixa).ok().map(|s| Box::new(s) as Box<dyn Fonte>);
            let dur = if dur > 0.0 { dur } else { som.as_ref().map(|s| s.duracao()).unwrap_or(0.0) };
            Ok(Box::new(ComSilencio { som, dur, feitos: 0 }))
        }
    }
}

fn operario(rx: Receiver<Cmd>, c: Arc<Comum>) {
    crate::mf::iniciar();
    let mut taxa = c.taxa.load(Ordering::Relaxed);
    let mut m = Motor::new(taxa);
    let (mut vel, mut eq) = (1.0, AjusteEq::default());
    // O que foi aberto por último (a faixa que soa e a emendada), para poder reabrir.
    let mut abertos: Vec<(u64, Pedido)> = Vec::new();
    let mut ativo = false;
    let limpar = |pos: f64, faixa: u64| {
        let mut f = c.fila();
        f.blocos.clear();
        (f.i, f.quadros, f.fim) = (0, 0, false);
        (f.pos, f.faixa) = (pos, faixa);
        c.terminou.store(false, Ordering::Relaxed);
    };
    let reabrir = |m: &mut Motor, abertos: &[(u64, Pedido)], id: u64, pos: f64| -> bool {
        let Some((_, p)) = abertos.iter().find(|(i, _)| *i == id) else { return false };
        match abrir_pedido(p) {
            Ok(f) => {
                m.abrir(id, f, pos);
                true
            }
            Err(_) => false,
        }
    };
    loop {
        let cheia = !ativo || c.fila().quadros as f64 >= RESERVA * taxa as f64;
        let cmd = if cheia {
            match rx.recv_timeout(Duration::from_millis(if ativo { 10 } else { 1000 })) {
                Ok(c) => Some(c),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        } else {
            match rx.try_recv() {
                Ok(c) => Some(c),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => return,
            }
        };
        match cmd {
            Some(Cmd::Abrir(id, p, volta)) => {
                let r = abrir_pedido(&p).map(|f| {
                    let dur = f.duracao();
                    m.abrir(id, f, p.inicio);
                    dur
                });
                ativo = r.is_ok();
                limpar(if ativo { p.inicio } else { 0.0 }, id);
                abertos = vec![(id, p)];
                if let Some(v) = volta {
                    let _ = v.send(r);
                }
            }
            Some(Cmd::Emendar(p)) => m.emendar(p.and_then(|(id, caminho)| {
                let f = fonte::abrir(Path::new(&caminho)).ok()?;
                abertos.push((id, Pedido { caminho, inicio: 0.0, video: None }));
                if abertos.len() > 3 {
                    abertos.remove(0);
                }
                Some((id, f))
            })),
            Some(Cmd::Ir(s)) => {
                let id = c.fila().faixa;
                // Se a leitura já terminou ou já passou para a próxima, volta para a que soa.
                if id == m.faixa && m.atual.is_some() {
                    m.ir(s);
                } else {
                    ativo = reabrir(&mut m, &abertos, id, s);
                }
                limpar(s, id);
            }
            Some(Cmd::Velocidade(v)) => {
                vel = v;
                m.velocidade(v);
            }
            Some(Cmd::Eq(a)) => {
                eq = a;
                m.equalizar(a);
            }
            Some(Cmd::Taxa(t)) => {
                let (pos, id) = {
                    let f = c.fila();
                    (f.pos, f.faixa)
                };
                taxa = t;
                m = Motor::new(t);
                m.velocidade(vel);
                m.equalizar(eq);
                if ativo {
                    ativo = reabrir(&mut m, &abertos, id, pos);
                }
                limpar(pos, id);
                c.taxa.store(t, Ordering::Relaxed);
            }
            Some(Cmd::Parar) => {
                limpar(0.0, 0);
                m = Motor::new(taxa);
                m.velocidade(vel);
                m.equalizar(eq);
                abertos.clear();
                ativo = false;
            }
            None if !cheia => match m.bloco() {
                Some(b) => {
                    let mut f = c.fila();
                    f.quadros += b.quadros.len();
                    f.blocos.push_back(b);
                }
                None => {
                    c.fila().fim = true;
                    ativo = false;
                }
            },
            None => {}
        }
    }
}

// ---------------------------------------------------------------- saída

enum Saida {
    Acordar,
    Escolher(Option<String>),
}

fn nome_padrao() -> Option<String> {
    cpal::default_host().default_output_device().and_then(|d| d.name().ok())
}

/// Nomes dos dispositivos de saída (vazio em teste: nada é aberto nem perguntado).
pub fn dispositivos() -> Vec<String> {
    if fluent::em_teste() || cfg!(test) {
        return Vec::new();
    }
    let v = cpal::default_host().output_devices().map(|d| d.filter_map(|d| d.name().ok()).collect::<Vec<_>>());
    v.unwrap_or_default()
}

fn achar(nome: &Option<String>) -> Option<cpal::Device> {
    let h = cpal::default_host();
    nome.as_ref()
        .and_then(|n| h.output_devices().ok()?.find(|d| d.name().is_ok_and(|x| x == *n)))
        .or_else(|| h.default_output_device())
}

/// Dona do dispositivo: abre quando algo toca, troca quando a pessoa (ou o Windows) muda de
/// saída e solta depois de um tempo sem uso.
fn porteiro(rx: Receiver<Saida>, c: Arc<Comum>, cmd: Sender<Cmd>, mut escolha: Option<String>) {
    let mut aberto: Option<(OutputStream, String)> = None;
    let mut parado = Instant::now();
    loop {
        let espera = if aberto.is_some() { Duration::from_secs(2) } else { Duration::from_secs(3600) };
        match rx.recv_timeout(espera) {
            Ok(Saida::Escolher(n)) => escolha = n,
            Ok(Saida::Acordar) | Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if c.tocando.load(Ordering::Relaxed) {
            parado = Instant::now();
        } else {
            if parado.elapsed() > Duration::from_secs(30) && aberto.take().is_some() {
                c.dono.fetch_add(1, Ordering::Relaxed);
            }
            continue;
        }
        let existe = escolha.clone().filter(|n| dispositivos().contains(n));
        let quero = existe.clone().or_else(nome_padrao).unwrap_or_default();
        if aberto.as_ref().is_some_and(|(_, n)| *n == quero) {
            continue;
        }
        let dono = c.dono.fetch_add(1, Ordering::Relaxed) + 1;
        aberto = None;
        let r = achar(&existe).ok_or("nenhum dispositivo de saída".to_string()).and_then(|d| {
            let taxa = d.default_output_config().map_err(|e| e.to_string())?.sample_rate().0;
            let (s, h) = OutputStream::try_from_device(&d).map_err(|e| e.to_string())?;
            if taxa != c.taxa.load(Ordering::Relaxed) {
                let _ = cmd.send(Cmd::Taxa(taxa));
            }
            h.play_raw(Torneira { c: c.clone(), dono, taxa, buf: vec![[0.0; 2]; 256], i: usize::MAX }).map_err(|e| e.to_string())?;
            Ok(s)
        });
        match r {
            Ok(s) => aberto = Some((s, quero)),
            Err(e) => {
                eprintln!("sem saída de áudio: {e}");
                // Sem som, mas o vídeo e a barra continuam andando.
                let c = c.clone();
                std::thread::spawn(move || relogio_mudo(c, dono));
            }
        }
    }
}

/// Esvazia a fila no ritmo do relógio, sem dispositivo e sem som.
fn relogio_mudo(c: Arc<Comum>, dono: u64) {
    let mut antes = Instant::now();
    let mut sobra = 0.0;
    let mut buf = Vec::new();
    while c.dono.load(Ordering::Relaxed) == dono {
        std::thread::sleep(Duration::from_millis(8));
        let agora = Instant::now();
        sobra += (agora - antes).as_secs_f64().min(0.2) * c.taxa.load(Ordering::Relaxed) as f64;
        antes = agora;
        buf.resize(sobra as usize, [0.0; 2]);
        sobra = sobra.fract();
        c.puxar(&mut buf);
    }
}

// ---------------------------------------------------------------- o que a interface usa

pub struct Audio {
    pub comum: Arc<Comum>,
    cmd: Sender<Cmd>,
    saida: Option<Sender<Saida>>,
    id: u64,
    aberto: bool,
}

impl Audio {
    pub fn new(volume: f32, dispositivo: Option<String>) -> Audio {
        let comum = Arc::new(Comum::new());
        comum.volume.store(volume.to_bits(), Ordering::Relaxed);
        let (cmd, rx) = channel();
        let c = comum.clone();
        let _ = std::thread::Builder::new().name("som".into()).spawn(move || operario(rx, c));
        let saida = if fluent::em_teste() || cfg!(test) {
            let c = comum.clone();
            std::thread::spawn(move || relogio_mudo(c, 0));
            None
        } else {
            let (tx, rx) = channel();
            let (c, cmd) = (comum.clone(), cmd.clone());
            let _ = std::thread::Builder::new().name("saida".into()).spawn(move || porteiro(rx, c, cmd, dispositivo));
            Some(tx)
        };
        Audio { comum, cmd, saida, id: 0, aberto: false }
    }

    fn tocar(&self, v: bool) {
        self.comum.tocando.store(v, Ordering::Relaxed);
        if let (true, Some(s)) = (v, &self.saida) {
            let _ = s.send(Saida::Acordar);
        }
    }

    /// Abre e começa a tocar. Devolve a duração informada pelo arquivo.
    pub fn play(&mut self, caminho: &str) -> Result<f64, String> {
        self.id += 1;
        self.comum.segurar.store(false, Ordering::Relaxed);
        let (tx, rx) = channel();
        let p = Pedido { caminho: caminho.into(), inicio: 0.0, video: None };
        let _ = self.cmd.send(Cmd::Abrir(self.id, p, Some(tx)));
        let r = rx.recv_timeout(Duration::from_secs(20)).unwrap_or_else(|_| Err("o arquivo demorou demais para abrir".into()));
        self.aberto = r.is_ok();
        self.tocar(self.aberto);
        r
    }

    /// Som de um vídeo: não espera abrir; fica seguro até o primeiro quadro.
    pub fn play_video(&mut self, caminho: &str, inicio: f64, faixa: Option<u32>, dur: f64) {
        self.id += 1;
        let p = Pedido { caminho: caminho.into(), inicio, video: Some((faixa, dur)) };
        self.comum.terminou.store(false, Ordering::Relaxed);
        let _ = self.cmd.send(Cmd::Abrir(self.id, p, None));
        self.aberto = true;
    }

    /// Deixa a próxima música pronta para entrar sem intervalo. Devolve o número dela.
    pub fn emendar(&mut self, caminho: Option<&str>) -> u64 {
        let _ = self.cmd.send(Cmd::Emendar(caminho.map(|c| (self.id + 1, c.to_string()))));
        if caminho.is_some() {
            self.id += 1;
        }
        self.id
    }

    /// Número da faixa que está soando.
    pub fn faixa(&self) -> u64 {
        self.comum.fila().faixa
    }

    pub fn stop(&mut self) {
        if self.aberto {
            self.tocar(false);
            let _ = self.cmd.send(Cmd::Parar);
            self.comum.fila().pos = 0.0;
            self.comum.terminou.store(false, Ordering::Relaxed);
            self.aberto = false;
        }
        self.comum.segurar.store(false, Ordering::Relaxed);
    }

    pub fn pause(&self) {
        self.tocar(false);
    }

    pub fn resume(&self) {
        self.tocar(true);
    }

    pub fn seek(&self, secs: f64) {
        self.comum.terminou.store(false, Ordering::Relaxed);
        let _ = self.cmd.send(Cmd::Ir(secs.max(0.0)));
    }

    pub fn set_volume(&self, v: f32) {
        self.comum.volume.store(v.to_bits(), Ordering::Relaxed);
    }

    pub fn velocidade(&self, v: f64) {
        let _ = self.cmd.send(Cmd::Velocidade(v));
    }

    pub fn equalizar(&self, a: AjusteEq) {
        let _ = self.cmd.send(Cmd::Eq(a));
    }

    pub fn dispositivo(&self, nome: Option<String>) {
        if let Some(s) = &self.saida {
            let _ = s.send(Saida::Escolher(nome));
        }
    }

    pub fn position(&self) -> f64 {
        self.comum.posicao()
    }

    pub fn finished(&self) -> bool {
        self.comum.terminou.load(Ordering::Relaxed)
    }

    pub fn active(&self) -> bool {
        self.aberto
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::tests::{frequencia, rms, seno};
    use crate::mf::{Formato, sintetico};

    pub struct Mem {
        pub q: Vec<Quadro>,
        pub i: usize,
        pub taxa: u32,
    }

    impl Fonte for Mem {
        fn taxa(&self) -> u32 {
            self.taxa
        }
        fn duracao(&self) -> f64 {
            self.q.len() as f64 / self.taxa as f64
        }
        fn ler(&mut self, sai: &mut Vec<Quadro>) -> bool {
            let n = (self.q.len() - self.i).min(1000);
            sai.extend_from_slice(&self.q[self.i..self.i + n]);
            self.i += n;
            n > 0
        }
        fn ir(&mut self, s: f64) {
            self.i = ((s * self.taxa as f64) as usize).min(self.q.len());
        }
    }

    fn mem(q: &[Quadro], taxa: u32) -> Box<dyn Fonte> {
        Box::new(Mem { q: q.to_vec(), i: 0, taxa })
    }

    fn tudo(m: &mut Motor) -> Vec<Bloco> {
        std::iter::from_fn(|| m.bloco()).collect()
    }

    fn junta(b: &[Bloco]) -> Vec<Quadro> {
        b.iter().flat_map(|b| b.quadros.iter().copied()).collect()
    }

    #[test]
    fn troca_de_faixa_sem_intervalo() {
        let ent = seno(300.0, 48000, 2.0, 0.8);
        let (a, b) = ent.split_at(41_234);
        let mut m = Motor::new(48000);
        m.abrir(1, mem(a, 48000), 0.0);
        m.emendar(Some((2, mem(b, 48000))));
        let bl = tudo(&mut m);
        assert_eq!(junta(&bl), ent, "nenhum quadro a mais, a menos ou diferente");
        assert_eq!(bl.last().unwrap().faixa, 2);
        let v = bl.iter().find(|b| b.faixa == 2).unwrap();
        assert!(v.pos < 0.021, "a posição recomeça na faixa nova: {}", v.pos);
    }

    #[test]
    fn emenda_com_taxas_e_velocidade_diferentes() {
        let mut m = Motor::new(48000);
        m.velocidade(1.5);
        m.abrir(1, mem(&seno(440.0, 44100, 3.0, 0.5), 44100), 0.0);
        m.emendar(Some((2, mem(&seno(440.0, 48000, 3.0, 0.5), 48000))));
        let bl = tudo(&mut m);
        let q = junta(&bl);
        assert!((q.len() as f64 / 48000.0 - 4.0).abs() < 0.05);
        assert!((frequencia(&q, 48000) - 440.0).abs() < 3.0);
        for j in q[2000..q.len() - 2000].chunks(960) {
            assert!(rms(j) > 0.2, "buraco na emenda");
        }
        let mut antes = (0, -1.0);
        for b in &bl {
            assert!((b.faixa, b.pos) > antes, "a posição só anda para a frente");
            antes = (b.faixa, b.pos);
        }
    }

    #[test]
    fn procurar_no_meio() {
        let mut m = Motor::new(48000);
        m.abrir(1, mem(&seno(440.0, 48000, 3.0, 0.5), 48000), 0.0);
        m.bloco();
        m.ir(2.0);
        let b = tudo(&mut m);
        assert_eq!(b[0].pos, 2.0);
        assert_eq!(junta(&b).len(), 48000);
    }

    #[test]
    fn formatos_de_arquivo_e_posicao_exata() {
        let dir = std::env::temp_dir().join(format!("mp-som-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // 3 s de 500 Hz e depois 3 s de 1500 Hz: dá para saber em que ponto o som está.
        let mut q = seno(500.0, 48000, 3.0, 0.5);
        q.extend(seno(1500.0, 48000, 3.0, 0.5));
        for f in Formato::TODOS.into_iter().chain([Formato::Mp3]) {
            let p = dir.join(format!("{f:?}.{}", f.ext()));
            sintetico::som(&p, f, 48000, &q).unwrap_or_else(|e| panic!("{f:?}: {e}"));
            let mut s = fonte::abrir(&p).unwrap_or_else(|e| panic!("{f:?}: {e}"));
            assert!((s.duracao() - 6.0).abs() < 0.2, "{f:?}: {}", s.duracao());
            for (ir, freq) in [(0.5, 500.0), (4.0, 1500.0), (1.0, 500.0)] {
                s.ir(ir);
                let mut v = Vec::new();
                while v.len() < 24000 && s.ler(&mut v) {}
                assert!((frequencia(&v[4000..20000], 48000) - freq).abs() < 3.0, "{f:?} em {ir}");
            }
            // O ponto da troca de tom, contado a partir de 2 s.
            s.ir(2.0);
            let mut v = Vec::new();
            while s.ler(&mut v) {}
            let troca = v.chunks(480).position(|c| frequencia(c, 48000) > 1200.0).unwrap() as f64 / 100.0;
            assert!((troca - 1.0).abs() < 0.08, "{f:?}: troca em {troca}");
            if matches!(f, Formato::Flac | Formato::Alac | Formato::Wav) {
                s.ir(0.0);
                let mut v = Vec::new();
                while s.ler(&mut v) {}
                // O ALAC do Windows fecha o último bloco com silêncio (até 4096 amostras).
                let sobra = v.len().checked_sub(q.len()).unwrap_or_else(|| panic!("{f:?} faltou som"));
                assert!(sobra == 0 || (f == Formato::Alac && sobra < 4096), "{f:?} sem perda: {sobra}");
                assert!(v.iter().zip(&q).all(|(a, b)| (a[0] - b[0]).abs() < 0.0002), "{f:?}");
            }
        }
        assert!(fonte::abrir(&dir.join("nao-existe.mp3")).is_err());
        std::fs::write(dir.join("lixo.mp3"), [7u8; 5000]).unwrap();
        assert!(fonte::abrir(&dir.join("lixo.mp3")).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn espera(quanto: f64, mut f: impl FnMut() -> bool) -> bool {
        let t = Instant::now();
        while t.elapsed().as_secs_f64() < quanto {
            if f() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        false
    }

    /// O caminho inteiro com threads, sem dispositivo: tocar, pausar, procurar, emendar, acabar.
    #[test]
    fn tocador_completo_em_silencio() {
        let dir = std::env::temp_dir().join(format!("mp-toc-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (a, b) = (dir.join("a.wav"), dir.join("b.wav"));
        sintetico::som(&a, Formato::Wav, 44100, &seno(440.0, 44100, 3.0, 0.5)).unwrap();
        sintetico::som(&b, Formato::Wav, 48000, &seno(440.0, 48000, 1.0, 0.5)).unwrap();
        let (a, b) = (a.to_string_lossy().into_owned(), b.to_string_lossy().into_owned());
        let mut p = Audio::new(0.5, None);
        assert!((p.play(&a).unwrap() - 3.0).abs() < 0.01);
        let prim = p.faixa();
        assert!(espera(3.0, || p.position() > 0.2));
        p.pause();
        std::thread::sleep(Duration::from_millis(60));
        let pos = p.position();
        std::thread::sleep(Duration::from_millis(150));
        assert_eq!(p.position(), pos, "pausado não anda");
        p.seek(2.5);
        assert!(espera(3.0, || (p.position() - 2.5).abs() < 0.001));
        let seg = p.emendar(Some(&b));
        p.resume();
        assert!(espera(5.0, || p.faixa() == seg), "entrou a próxima");
        assert_ne!(prim, seg);
        assert!(!p.finished());
        assert!(espera(5.0, || p.finished()), "acabou");
        // Depois do fim ainda dá para voltar.
        p.seek(0.2);
        assert!(espera(3.0, || p.position() > 0.3 && !p.finished()));
        assert!(p.play("nada.mp3").is_err());
        p.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
