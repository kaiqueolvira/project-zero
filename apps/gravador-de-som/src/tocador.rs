//! Reprodução. Uma thread lê o arquivo, ajusta a velocidade sem mudar o tom e enche uma fila
//! curta; outra esvazia a fila no aparelho de som. Em teste não há aparelho: a fila anda no
//! ritmo do relógio, em silêncio.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use crate::dsp::{Quadro, Reamostrador, Wsola};
use crate::fonte::{self, Fonte};

pub const VELOCIDADES: [f64; 10] = [0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0];
const TAXA: u32 = 48_000;
/// Som guardado na fila: pouco, para a velocidade responder na hora.
const RESERVA: usize = TAXA as usize * 3 / 20;

struct Bloco {
    q: Vec<Quadro>,
    pos: f64,
    vel: f64,
}

/// Fonte → taxa → velocidade.
struct Motor {
    f: Box<dyn Fonte>,
    de: u32,
    ream: Reamostrador,
    wsola: Wsola,
    base: f64,
    tmp: Vec<Quadro>,
}

impl Motor {
    fn novo(f: Box<dyn Fonte>, pos: f64, vel: f64) -> Motor {
        let de = f.taxa();
        let mut m = Motor { f, de, ream: Reamostrador::new(de, TAXA), wsola: Wsola::new(TAXA, vel), base: 0.0, tmp: Vec::new() };
        if pos > 0.0 {
            m.ir(pos);
        }
        m
    }

    fn ir(&mut self, pos: f64) {
        self.f.ir(pos);
        self.ream = Reamostrador::new(self.de, TAXA);
        self.wsola = Wsola::new(TAXA, self.wsola.vel);
        self.base = pos;
    }

    fn bloco(&mut self) -> Option<Bloco> {
        while self.wsola.precisa_entrada() {
            self.tmp.clear();
            let mut novos = Vec::new();
            if self.f.ler(&mut self.tmp) {
                if self.f.taxa() != self.de {
                    self.ream.fim(&mut novos);
                    self.de = self.f.taxa();
                    self.ream = Reamostrador::new(self.de, TAXA);
                }
                self.ream.processar(&self.tmp, &mut novos);
                self.wsola.entrar(&novos);
            } else {
                self.ream.fim(&mut novos);
                self.wsola.entrar(&novos);
                self.wsola.acabar();
            }
        }
        let mut q = Vec::new();
        let vel = self.wsola.vel;
        let ini = self.wsola.passo(&mut q)?;
        Some(Bloco { q, pos: self.base + ini / TAXA as f64, vel })
    }
}

#[derive(Default)]
struct Fila {
    blocos: VecDeque<Bloco>,
    i: usize,
    quadros: usize,
    pos: f64,
    fim: bool,
}

struct Comum {
    fila: Mutex<Fila>,
    tocando: AtomicBool,
    repetir: AtomicBool,
    terminou: AtomicBool,
    volume: AtomicU32,
    ganho: AtomicU32,
    /// Quantos pedidos de posição ainda não foram atendidos.
    indo: AtomicU64,
}

impl Comum {
    fn fila(&self) -> MutexGuard<'_, Fila> {
        self.fila.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn limpar(&self, pos: f64) {
        *self.fila() = Fila { pos, ..Default::default() };
        self.terminou.store(false, Ordering::Relaxed);
    }

    /// Enche `sai` com o que deve soar agora (silêncio se pausado ou sem som pronto).
    fn puxar(&self, sai: &mut [Quadro]) {
        let liga = self.tocando.load(Ordering::Relaxed);
        let alvo = if liga { f32::from_bits(self.volume.load(Ordering::Relaxed)) } else { 0.0 };
        let mut g = f32::from_bits(self.ganho.load(Ordering::Relaxed));
        // Sobe e desce o volume em 5 ms para não estalar.
        const PASSO: f32 = 1.0 / (0.005 * TAXA as f32);
        let mut fila = self.fila();
        for s in sai.iter_mut() {
            *s = [0.0; 2];
            if !liga && g <= 0.0 {
                continue;
            }
            g = if g < alvo { (g + PASSO).min(alvo) } else { (g - PASSO).max(alvo) };
            loop {
                let i = fila.i;
                let Some(b) = fila.blocos.front() else { break };
                if let Some(q) = b.q.get(i) {
                    *s = q.map(|v| (v * g).clamp(-1.0, 1.0));
                    fila.pos = b.pos + i as f64 / TAXA as f64 * b.vel;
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

enum Cmd {
    Abrir(PathBuf),
    Ir(f64),
    Velocidade(f64),
    Fechar(Sender<()>),
}

fn operario(rx: Receiver<Cmd>, c: Arc<Comum>, erro: impl Fn(String)) {
    let mut m: Option<Motor> = None;
    let (mut vel, mut ativo) = (1.0, false);
    let mut guardado = None;
    loop {
        let cheia = !ativo || c.fila().quadros >= RESERVA;
        let cmd = if guardado.is_some() {
            guardado.take()
        } else if cheia {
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
            Some(Cmd::Abrir(p)) => {
                m = match fonte::abrir(&p) {
                    Ok(f) => Some(Motor::novo(f, 0.0, vel)),
                    Err(e) => {
                        erro(e);
                        None
                    }
                };
                ativo = m.is_some();
                c.limpar(0.0);
            }
            Some(Cmd::Ir(mut s)) => {
                // Arrastando a barra chegam muitos pedidos: só o último interessa.
                while guardado.is_none() {
                    match rx.try_recv() {
                        Ok(Cmd::Ir(n)) => {
                            s = n;
                            c.indo.fetch_sub(1, Ordering::Relaxed);
                        }
                        Ok(outro) => guardado = Some(outro),
                        Err(_) => break,
                    }
                }
                if let Some(m) = &mut m {
                    m.ir(s);
                    ativo = true;
                }
                c.limpar(s);
                c.indo.fetch_sub(1, Ordering::Relaxed);
            }
            Some(Cmd::Velocidade(v)) => {
                vel = v;
                if let Some(m) = &mut m {
                    m.wsola.vel = v;
                }
            }
            Some(Cmd::Fechar(pronto)) => {
                (m, ativo) = (None, false);
                c.limpar(0.0);
                let _ = pronto.send(());
            }
            None if !cheia => {
                let Some(mo) = &mut m else {
                    ativo = false;
                    continue;
                };
                match mo.bloco() {
                    Some(b) => {
                        let mut f = c.fila();
                        f.quadros += b.q.len();
                        f.blocos.push_back(b);
                    }
                    // Repetir emenda o começo no fim, sem intervalo. Um arquivo sem som nenhum
                    // não pode virar volta sem fim.
                    None if c.repetir.load(Ordering::Relaxed) && mo.wsola.recebidos() > 0 => mo.ir(0.0),
                    None => {
                        c.fila().fim = true;
                        ativo = false;
                    }
                }
            }
            None => {}
        }
    }
}

// ---------------------------------------------------------------- saída

/// Esvazia a fila no ritmo do relógio, sem aparelho e sem som.
fn relogio_mudo(c: &std::sync::Weak<Comum>, ate: Option<Duration>) {
    let ini = Instant::now();
    let (mut antes, mut sobra, mut buf) = (ini, 0.0, Vec::new());
    while ate.is_none_or(|a| ini.elapsed() < a) {
        let Some(c) = c.upgrade() else { return };
        let agora = Instant::now();
        sobra += (agora - antes).as_secs_f64().min(0.2) * TAXA as f64;
        antes = agora;
        buf.resize(sobra as usize, [0.0; 2]);
        sobra = sobra.fract();
        c.puxar(&mut buf);
        drop(c);
        std::thread::sleep(Duration::from_millis(8));
    }
}

/// Toca na saída padrão do Windows. Sai com erro se o aparelho mudar, e quem chama reabre.
fn aparelho(c: &std::sync::Weak<Comum>) -> windows_core::Result<()> {
    use windows::Win32::Media::Audio::*;
    use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let nome = |e: &IMMDeviceEnumerator| -> windows_core::Result<String> {
            let p = e.GetDefaultAudioEndpoint(eRender, eConsole)?.GetId()?;
            let s = p.to_string().unwrap_or_default();
            windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const _));
            Ok(s)
        };
        let id = nome(&e)?;
        let cli: IAudioClient = e.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)?;
        let f = WAVEFORMATEX {
            wFormatTag: 3, // ponto flutuante
            nChannels: 2,
            nSamplesPerSec: TAXA,
            nAvgBytesPerSec: TAXA * 8,
            nBlockAlign: 8,
            wBitsPerSample: 32,
            cbSize: 0,
        };
        let bandeiras = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
        cli.Initialize(AUDCLNT_SHAREMODE_SHARED, bandeiras, 800_000, 0, &f, None)?; // 80 ms
        let sai: IAudioRenderClient = cli.GetService()?;
        let tam = cli.GetBufferSize()?;
        cli.Start()?;
        let (mut usado, mut conferi) = (Instant::now(), Instant::now());
        let r = loop {
            let Some(c) = c.upgrade() else { break Ok(()) };
            if c.tocando.load(Ordering::Relaxed) {
                usado = Instant::now();
            } else if usado.elapsed() > Duration::from_secs(3) {
                break Ok(()); // solta o aparelho quando ninguém está ouvindo
            }
            if conferi.elapsed() > Duration::from_secs(1) {
                conferi = Instant::now();
                if nome(&e).is_ok_and(|n| n != id) {
                    break Ok(()); // a saída padrão mudou: reabre na nova
                }
            }
            let livre = match cli.GetCurrentPadding() {
                Ok(p) => tam.saturating_sub(p),
                Err(e) => break Err(e),
            };
            if livre > 0 {
                match sai.GetBuffer(livre) {
                    Ok(p) => {
                        c.puxar(std::slice::from_raw_parts_mut(p as *mut Quadro, livre as usize));
                        if let Err(e) = sai.ReleaseBuffer(livre, 0) {
                            break Err(e);
                        }
                    }
                    Err(e) => break Err(e),
                }
            }
            drop(c);
            std::thread::sleep(Duration::from_millis(8));
        };
        let _ = cli.Stop();
        r
    }
}

fn saida(c: std::sync::Weak<Comum>, sem_som: impl Fn()) {
    if crate::em_teste() {
        return relogio_mudo(&c, None);
    }
    crate::mf::iniciar();
    let mut avisei = false;
    loop {
        let Some(v) = c.upgrade() else { return };
        let quer = v.tocando.load(Ordering::Relaxed);
        drop(v);
        if !quer {
            std::thread::sleep(Duration::from_millis(15));
            continue;
        }
        match aparelho(&c) {
            Ok(()) => avisei = false,
            Err(e) => {
                eprintln!("sem saída de som: {e}");
                if !avisei {
                    sem_som();
                    avisei = true;
                }
                // Sem som, mas a barra continua andando; tenta o aparelho de novo depois.
                relogio_mudo(&c, Some(Duration::from_secs(1)));
            }
        }
    }
}

// ---------------------------------------------------------------- o que a interface usa

pub struct Tocador {
    c: Arc<Comum>,
    cmd: Sender<Cmd>,
}

impl Tocador {
    /// `erro` recebe o motivo quando um arquivo não abre ou não há saída de som.
    pub fn novo(volume: f32, erro: impl Fn(String) + Send + Clone + 'static) -> Tocador {
        let c = Arc::new(Comum {
            fila: Mutex::default(),
            tocando: AtomicBool::new(false),
            repetir: AtomicBool::new(false),
            terminou: AtomicBool::new(false),
            volume: AtomicU32::new(volume.to_bits()),
            ganho: AtomicU32::new(0),
            indo: AtomicU64::new(0),
        });
        let (cmd, rx) = channel();
        let (c1, c2, erro2) = (c.clone(), Arc::downgrade(&c), erro.clone());
        let _ = std::thread::Builder::new().name("som".into()).spawn(move || operario(rx, c1, erro));
        let _ = std::thread::Builder::new()
            .name("saida".into())
            .spawn(move || saida(c2, || erro2("nenhuma saída de som está ligada neste computador".into())));
        Tocador { c, cmd }
    }

    /// Abre parado, no começo.
    pub fn abrir(&self, p: PathBuf) {
        self.c.tocando.store(false, Ordering::Relaxed);
        let _ = self.cmd.send(Cmd::Abrir(p));
    }
    /// Solta o arquivo (para poder renomear ou apagar). O retorno avisa quando soltou.
    pub fn fechar(&self) -> Receiver<()> {
        self.c.tocando.store(false, Ordering::Relaxed);
        let (tx, rx) = channel();
        let _ = self.cmd.send(Cmd::Fechar(tx));
        rx
    }
    pub fn tocar(&self, sim: bool) {
        self.c.tocando.store(sim, Ordering::Relaxed);
    }
    pub fn tocando(&self) -> bool {
        self.c.tocando.load(Ordering::Relaxed)
    }
    pub fn ir(&self, s: f64) {
        self.c.indo.fetch_add(1, Ordering::Relaxed);
        if self.cmd.send(Cmd::Ir(s.max(0.0))).is_err() {
            self.c.indo.fetch_sub(1, Ordering::Relaxed);
        }
    }
    pub fn velocidade(&self, v: f64) {
        let _ = self.cmd.send(Cmd::Velocidade(v));
    }
    pub fn volume(&self, v: f32) {
        self.c.volume.store(v.to_bits(), Ordering::Relaxed);
    }
    pub fn repetir(&self, sim: bool) {
        self.c.repetir.store(sim, Ordering::Relaxed);
    }
    /// `None` enquanto um pedido de posição não foi atendido.
    pub fn posicao(&self) -> Option<f64> {
        (self.c.indo.load(Ordering::Relaxed) == 0).then(|| self.c.fila().pos)
    }
    pub fn terminou(&self) -> bool {
        self.c.indo.load(Ordering::Relaxed) == 0 && self.c.terminou.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::tests::{frequencia, seno};

    fn arquivo(d: &std::path::Path, secs: f64) -> PathBuf {
        let p = d.join(format!("{secs}.wav"));
        let mut w = crate::mf::Escritor::novo(&p, crate::formato::Formato::Wav, 44100, 1, 0).unwrap();
        w.escrever(&seno(440.0, 44100, secs, 0.5)).unwrap();
        w.finalizar().unwrap();
        p
    }

    fn espera(s: f64, mut f: impl FnMut() -> bool) -> bool {
        let t = Instant::now();
        while t.elapsed().as_secs_f64() < s {
            if f() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        false
    }

    #[test]
    fn motor_muda_a_velocidade_e_procura() {
        let p = arquivo(&crate::pasta_teste("motor"), 6.0);
        for vel in [0.5, 1.0, 4.0] {
            let mut m = Motor::novo(fonte::abrir(&p).unwrap(), 2.0, vel);
            let mut q = Vec::new();
            let mut ult = 0.0;
            while let Some(b) = m.bloco() {
                assert!(b.pos >= ult && (b.pos >= 2.0));
                ult = b.pos;
                q.extend(b.q);
            }
            assert!((q.len() as f64 / 48000.0 - 4.0 / vel).abs() < 0.05, "{vel}");
            assert!((frequencia(&q[2000..q.len() - 2000], 48000) - 440.0).abs() < 5.0, "{vel}");
            assert!((5.8..=6.0).contains(&ult));
        }
    }

    #[test]
    fn tocador_em_silencio() {
        let d = crate::pasta_teste("toca");
        let (tx, rx) = channel();
        let t = Tocador::novo(0.5, move |e| {
            let _ = tx.send(e);
        });
        t.abrir(arquivo(&d, 2.0));
        t.tocar(true);
        assert!(espera(3.0, || t.posicao().is_some_and(|p| p > 0.2)));
        t.tocar(false);
        std::thread::sleep(Duration::from_millis(60));
        let p = t.posicao();
        std::thread::sleep(Duration::from_millis(120));
        assert_eq!(t.posicao(), p, "pausado não anda");
        t.ir(1.6);
        t.tocar(true);
        assert!(espera(3.0, || t.terminou()), "chega ao fim");
        assert!(t.posicao().unwrap() > 1.95);
        // Repetir: passa do fim para o começo.
        t.repetir(true);
        t.ir(1.7);
        assert!(espera(3.0, || t.posicao().is_some_and(|p| p > 0.1 && p < 1.0)));
        assert!(!t.terminou());
        t.abrir(d.join("nao-existe.wav"));
        assert!(rx.recv_timeout(Duration::from_secs(3)).unwrap().contains("não existe"));
    }
}
