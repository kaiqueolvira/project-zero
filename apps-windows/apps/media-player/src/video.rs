//! Reprodução de vídeo: o Media Foundation decodifica os quadros e uma thread entrega cada um
//! na hora certa, marcada pelo som (`audio::Comum`). Girar e guardar o quadro atual saem daqui.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use slint::{Rgba8Pixel, SharedPixelBuffer};

use crate::audio::Comum;
use crate::mf::{Imagem, LeitorVideo};

pub type Quadro = SharedPixelBuffer<Rgba8Pixel>;

enum Cmd {
    Ir(f64),
    Girar(u32),
    Parar,
}

#[derive(Default)]
pub struct Shared {
    pub frame: Mutex<Option<Quadro>>,
    duracao: AtomicU64,
    /// O vídeo abriu e a duração é conhecida.
    pub abriu: AtomicBool,
    pub error: AtomicBool,
    /// Quadros mostrados e pulados (atraso), para medir.
    pub mostrados: AtomicU64,
    pub pulados: AtomicU64,
}

impl Shared {
    pub fn duration(&self) -> f64 {
        f64::from_bits(self.duracao.load(Ordering::Relaxed))
    }
}

pub struct VideoPlayer {
    tx: Sender<Cmd>,
    pub shared: Arc<Shared>,
}

impl VideoPlayer {
    /// `inicio` em segundos; `giro` extra em graus (0, 90, 180, 270).
    pub fn open(path: &str, inicio: f64, giro: u32, relogio: Arc<Comum>) -> VideoPlayer {
        let (tx, rx) = channel();
        let shared = Arc::new(Shared::default());
        let s = shared.clone();
        let path = path.to_string();
        relogio.segurar.store(true, Ordering::Relaxed);
        let r = std::thread::Builder::new().name("video".into()).spawn(move || {
            if let Err(e) = tocar(&path, inicio, giro, &rx, &s, &relogio) {
                eprintln!("erro no vídeo: {e}");
                s.error.store(true, Ordering::Relaxed);
            }
        });
        if r.is_err() {
            shared.error.store(true, Ordering::Relaxed);
        }
        VideoPlayer { tx, shared }
    }

    pub fn seek(&self, secs: f64) {
        let _ = self.tx.send(Cmd::Ir(secs));
    }

    pub fn girar(&self, graus: u32) {
        let _ = self.tx.send(Cmd::Girar(graus));
    }
}

impl Drop for VideoPlayer {
    fn drop(&mut self) {
        let _ = self.tx.send(Cmd::Parar);
    }
}

/// Gira a imagem RGBA em passos de 90° no sentido horário.
pub fn girar(px: Vec<u8>, w: u32, h: u32, graus: u32) -> (Vec<u8>, u32, u32) {
    let (wu, hu) = (w as usize, h as usize);
    let mut out;
    match graus % 360 {
        90 | 270 => {
            out = vec![0u8; px.len()];
            for y in 0..hu {
                for x in 0..wu {
                    let (nx, ny) = if graus % 360 == 90 { (hu - 1 - y, x) } else { (y, wu - 1 - x) };
                    let (a, b) = ((y * wu + x) * 4, (ny * hu + nx) * 4);
                    out[b..b + 4].copy_from_slice(&px[a..a + 4]);
                }
            }
            (out, h, w)
        }
        180 => {
            out = Vec::with_capacity(px.len());
            for p in px.chunks_exact(4).rev() {
                out.extend_from_slice(p);
            }
            (out, w, h)
        }
        _ => (px, w, h),
    }
}

/// Atraso a partir do qual o quadro nem é copiado: o vídeo alcança o som.
const ATRASO: f64 = 0.12;

fn tocar(path: &str, inicio: f64, mut giro: u32, rx: &Receiver<Cmd>, s: &Arc<Shared>, relogio: &Arc<Comum>) -> Result<(), String> {
    let soltar = || relogio.segurar.store(false, Ordering::Relaxed);
    let mut l = LeitorVideo::abrir(path, true).inspect_err(|_| soltar())?;
    s.duracao.store(l.dur.to_bits(), Ordering::Relaxed);
    s.abriu.store(true, Ordering::Relaxed);
    // Depois de procurar: descarta até este ponto e mostra o primeiro quadro na hora.
    let mut alvo = Some(inicio);
    if inicio > 0.0 {
        l.ir(inicio);
    }
    let mut pronta: Option<Imagem> = None;
    let mut fim = false;
    let mut ultima: Option<Imagem> = None;
    let mostrar = |l: &LeitorVideo, im: &Imagem, giro: u32| {
        let Some(px) = l.pixels(im) else { return };
        let (px, w, h) = girar(px, l.w, l.h, giro);
        *s.frame.lock().unwrap_or_else(|e| e.into_inner()) = Some(Quadro::clone_from_slice(&px, w, h));
        s.mostrados.fetch_add(1, Ordering::Relaxed);
    };
    let mut ultimo_quadro = Instant::now();
    loop {
        // Quanto falta para o quadro pronto.
        let falta = match (&pronta, alvo) {
            (_, Some(_)) => 0.0,
            (Some(p), None) => p.pts - relogio.posicao(),
            (None, None) if fim => 1.0,
            (None, None) => 0.0,
        };
        let espera = Duration::from_secs_f64(falta.clamp(0.0, 0.008));
        let cmd = if espera.is_zero() { rx.try_recv().map_err(|e| e == std::sync::mpsc::TryRecvError::Disconnected) } else { rx.recv_timeout(espera).map_err(|e| e == RecvTimeoutError::Disconnected) };
        match cmd {
            Ok(Cmd::Ir(mut t)) => {
                // Arrastando a barra chegam vários: só o último interessa.
                while let Ok(c) = rx.try_recv() {
                    match c {
                        Cmd::Ir(n) => t = n,
                        Cmd::Girar(g) => giro = g,
                        Cmd::Parar => return Ok(()),
                    }
                }
                l.ir(t);
                (alvo, pronta, fim) = (Some(t), None, false);
                continue;
            }
            Ok(Cmd::Girar(g)) => {
                giro = g;
                if let Some(u) = &ultima {
                    mostrar(&l, u, giro);
                }
                continue;
            }
            Ok(Cmd::Parar) | Err(true) => return Ok(()),
            Err(false) => {}
        }
        if pronta.is_none() && !fim {
            match l.proxima() {
                Ok(p) => {
                    fim = p.is_none();
                    pronta = p;
                }
                // A placa de vídeo falhou no meio: segue no processador, do mesmo ponto.
                Err(e) if l.placa => {
                    eprintln!("placa de vídeo: {e}");
                    let t = alvo.unwrap_or_else(|| relogio.posicao());
                    l = LeitorVideo::abrir(path, false).inspect_err(|_| soltar())?;
                    l.ir(t);
                    (alvo, ultima) = (Some(t), None);
                    continue;
                }
                Err(e) => {
                    soltar();
                    return Err(e);
                }
            }
        }
        if let Some(t) = alvo {
            match pronta.take() {
                // Ainda antes do ponto pedido (o arquivo só pula para quadros-chave).
                Some(p) if p.pts < t - 0.021 => ultima = Some(p),
                Some(p) => {
                    mostrar(&l, &p, giro);
                    (ultima, alvo) = (Some(p), None);
                    soltar();
                }
                None => {
                    // Pediu além do último quadro: mostra o último que houver.
                    if let Some(u) = &ultima {
                        mostrar(&l, u, giro);
                    }
                    alvo = None;
                    soltar();
                }
            }
            continue;
        }
        let agora = relogio.posicao();
        if pronta.as_ref().is_some_and(|p| p.pts <= agora + 0.002) {
            let p = pronta.take().expect("quadro");
            // Muito atrasado: pula, mas nunca fica mais de meio segundo sem imagem nova.
            if p.pts < agora - ATRASO && ultimo_quadro.elapsed() < Duration::from_millis(500) {
                s.pulados.fetch_add(1, Ordering::Relaxed);
            } else {
                mostrar(&l, &p, giro);
                ultimo_quadro = Instant::now();
            }
            ultima = Some(p);
        }
    }
}

/// Lê um quadro parado no ponto pedido, sem tocar nada.
#[cfg(test)]
pub fn quadro_em(path: &str, t: f64, placa: bool) -> Option<(Vec<u8>, u32, u32)> {
    let mut l = LeitorVideo::abrir(path, placa).ok()?;
    l.ir(t);
    while let Ok(Some(p)) = l.proxima() {
        if p.pts >= t - 0.021 {
            return Some((l.pixels(&p)?, l.w, l.h));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::Audio;
    use crate::dsp::tests::{frequencia, seno};
    use crate::fonte::Fonte;
    use crate::mf::{SomMf, faixas_audio, sintetico};
    use std::path::PathBuf;

    fn pasta(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("mp-vid-{n}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// O brilho do quadro diz o número dele: 0, 8, 16... O canto superior esquerdo é vermelho.
    fn numerado(i: u32, x: u32, y: u32) -> [u8; 3] {
        if x < 40 && y < 40 { [230, 20, 20] } else { [20 + (i * 2) as u8; 3] }
    }

    fn px(p: &(Vec<u8>, u32, u32), x: u32, y: u32) -> [u8; 3] {
        let i = ((y * p.1 + x) * 4) as usize;
        [p.0[i], p.0[i + 1], p.0[i + 2]]
    }

    #[test]
    fn girar_em_passos() {
        let p = |v: &[u8]| v.iter().flat_map(|v| [*v, 0, 0, 255]).collect::<Vec<u8>>();
        let um = |v: Vec<u8>| v.chunks(4).map(|c| c[0]).collect::<Vec<u8>>();
        let (o, w, h) = girar(p(&[1, 2, 3, 4, 5, 6]), 3, 2, 90);
        assert_eq!((um(o), w, h), (vec![4, 1, 5, 2, 6, 3], 2, 3));
        let (o, w, h) = girar(p(&[1, 2, 3, 4, 5, 6]), 3, 2, 270);
        assert_eq!((um(o), w, h), (vec![3, 6, 2, 5, 1, 4], 2, 3));
        assert_eq!(um(girar(p(&[1, 2, 3, 4, 5, 6]), 3, 2, 180).0), vec![6, 5, 4, 3, 2, 1]);
    }

    #[test]
    fn quadros_certos_faixas_de_audio_e_giro() {
        let d = pasta("q");
        let f = d.join("v.mp4");
        let sons = [seno(440.0, 48000, 3.0, 0.5), seno(1000.0, 48000, 3.0, 0.5)];
        sintetico::video(&f, 320, 180, 30, 90, 0, &sons, numerado).unwrap();
        let c = f.to_string_lossy().into_owned();
        for placa in [false, true] {
            for i in [0u32, 17, 45, 80] {
                let q = quadro_em(&c, i as f64 / 30.0, placa).unwrap_or_else(|| panic!("placa {placa}, quadro {i}"));
                assert_eq!((q.1, q.2), (320, 180));
                let v = px(&q, 200, 100);
                let esperado = 20 + i as i32 * 2;
                assert!((v[0] as i32 - esperado).abs() <= 5, "placa {placa}, quadro {i}: {v:?} x {esperado}");
                let r = px(&q, 15, 15);
                assert!(r[0] > 180 && r[2] < 80, "vermelho no canto: {r:?}");
            }
        }
        let fx = faixas_audio(&c);
        assert_eq!(fx.len(), 2, "{fx:?}");
        assert!(fx[0].padrao && !fx[1].padrao, "{fx:?}");
        let mut s = SomMf::abrir(&c, None).unwrap();
        let mut q = Vec::new();
        while q.len() < 40000 && s.ler(&mut q) {}
        assert!((frequencia(&q[5000..35000], s.taxa()) - 440.0).abs() < 3.0, "a primeira do arquivo é a padrão");
        for (fx, freq) in fx.iter().zip([440.0, 1000.0]) {
            let mut s = SomMf::abrir(&c, Some(fx.indice)).unwrap();
            s.ir(1.0);
            let mut q = Vec::new();
            while q.len() < 40000 && s.ler(&mut q) {}
            let achou = frequencia(&q[5000..35000], s.taxa());
            assert!((achou - freq).abs() < 3.0, "{fx:?}: {achou} x {freq}, taxa {}", s.taxa());
        }
        // Vídeo de celular: guardado deitado, com a marca de giro. O vermelho tem de cair onde
        // o próprio Windows põe na miniatura.
        for g in [90u32, 180, 270] {
            let f = d.join(format!("g{g}.mp4"));
            sintetico::video(&f, 320, 180, 30, 10, g, &[], numerado).unwrap();
            for placa in [false, true] {
                let q = quadro_em(&f.to_string_lossy(), 0.0, placa).unwrap();
                assert_eq!((q.1, q.2), if g == 180 { (320, 180) } else { (180, 320) }, "giro {g}, placa {placa}");
                let canto = match g {
                    90 => px(&q, 165, 15),
                    180 => px(&q, 305, 165),
                    _ => px(&q, 15, 305),
                };
                assert!(canto[0] > 180 && canto[2] < 80, "giro {g}, placa {placa}: {canto:?}");
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Vídeo e som juntos, sem dispositivo: o quadro mostrado acompanha o relógio do som.
    #[test]
    fn imagem_acompanha_o_som_em_qualquer_velocidade() {
        let d = pasta("s");
        let f = d.join("v.mp4");
        sintetico::video(&f, 320, 180, 30, 105, 0, &[seno(440.0, 48000, 3.5, 0.5)], numerado).unwrap();
        let mudo = d.join("mudo.mp4");
        sintetico::video(&mudo, 320, 180, 30, 105, 0, &[], numerado).unwrap();
        for (f, vel) in [(&f, 1.0), (&f, 2.0), (&mudo, 0.5)] {
            let c = f.to_string_lossy().into_owned();
            let mut a = Audio::new(0.0, None);
            a.velocidade(vel);
            let v = VideoPlayer::open(&c, 0.5, 0, a.comum.clone());
            let t = Instant::now();
            while !v.shared.abriu.load(Ordering::Relaxed) && t.elapsed().as_secs() < 5 {
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!((v.shared.duration() - 3.5).abs() < 0.1);
            a.play_video(&c, 0.5, None, v.shared.duration());
            a.resume();
            let conferir = |a: &Audio, por: f64| {
                let (mut n, mut soma) = (0, 0.0f64);
                let t = Instant::now();
                while t.elapsed().as_secs_f64() < por {
                    if let Some(q) = v.shared.frame.lock().unwrap().take() {
                        let pos = a.position();
                        let b = q.as_bytes();
                        let i = ((100 * q.width() + 200) * 4) as usize;
                        let quadro = (b[i] as f64 - 20.0) / 2.0 / 30.0;
                        n += 1;
                        soma += (quadro - pos).abs();
                    }
                    std::thread::sleep(Duration::from_millis(2));
                }
                (n, soma / n.max(1) as f64)
            };
            // O primeiro quadro pode sair enquanto o som ainda abre.
            conferir(&a, 0.3);
            let (n, media) = conferir(&a, 1.2 / vel);
            // 36 quadros no melhor caso; com o computador ocupado alguns são pulados.
            assert!(n >= 10, "{vel}x: só {n} quadros");
            // Em tempo de relógio: menos de 0,08 s, mesmo com o computador ocupado.
            assert!(media / vel.max(1.0) < 0.08, "{vel}x: diferença média de {media} s");
            a.seek(2.0);
            v.seek(2.0);
            conferir(&a, 0.25);
            assert!((a.position() - 2.0) < 1.0 && a.position() >= 2.0);
            drop(v);
            a.stop();
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
