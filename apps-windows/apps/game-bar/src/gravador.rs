//! A linha que grava: um relógio só para imagem e som, com o destino trocável. `Arquivo` grava
//! um MP4 até mandarem parar; `Reserva` guarda só os últimos 30 segundos.

use crate::audio::{CANAIS, Mesa, TAXA};
use crate::mp4::{Formato, Mp4};
use crate::tela::{Alvo, Fonte};
use crate::video::MfGuard;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const S: i64 = 10_000_000;

#[derive(Debug, PartialEq, Clone)]
pub enum Aviso {
    /// A gravação ou a reserva terminou (parada, limite, janela fechada ou erro).
    Fim(Result<Option<PathBuf>, String>),
    /// Os últimos 30 segundos foram salvos.
    Guardou(Result<PathBuf, String>),
    /// Algo que a pessoa precisa saber, sem parar a gravação.
    Nota(String),
    SemMicrofone(String),
}

#[derive(Default)]
pub struct Controle {
    pub parar: AtomicBool,
    pub mic: AtomicBool,
    pub guardar: AtomicBool,
    pub ms: AtomicU64,
}

pub enum Destino {
    Arquivo(PathBuf),
    /// Pasta dos pedaços temporários e um jeito de dar nome ao que for salvo.
    Reserva(PathBuf, Box<dyn Fn() -> PathBuf + Send>),
}

pub struct Pedido {
    pub alvo: Alvo,
    pub destino: Destino,
    pub fps: u32,
    pub alta: bool,
    pub ponteiro: bool,
    pub som_pc: bool,
    pub mic: bool,
    pub limite: Option<Duration>,
}

pub struct Gravacao {
    pub ctl: Arc<Controle>,
    fio: Option<JoinHandle<()>>,
}

impl Gravacao {
    pub fn comecar(p: Pedido, avisar: impl Fn(Aviso) + Send + 'static) -> Result<Gravacao, String> {
        let ctl = Arc::new(Controle::default());
        ctl.mic.store(p.mic, Ordering::Relaxed);
        let c = ctl.clone();
        let fio = std::thread::Builder::new()
            .name("gravacao".into())
            .spawn(move || {
                let r = gravar(p, &c, &avisar);
                avisar(Aviso::Fim(r));
            })
            .map_err(|e| e.to_string())?;
        Ok(Gravacao { ctl, fio: Some(fio) })
    }

    pub fn tempo(&self) -> Duration {
        Duration::from_millis(self.ctl.ms.load(Ordering::Relaxed))
    }

    pub fn parar(&self) {
        self.ctl.parar.store(true, Ordering::Relaxed);
    }
}

impl Drop for Gravacao {
    /// Sair do programa no meio não perde o vídeo: espera o arquivo fechar.
    fn drop(&mut self) {
        self.parar();
        if let Some(f) = self.fio.take() {
            let _ = f.join();
        }
    }
}

trait Escrita {
    fn imagem(&mut self, bgra: &[u8], t: i64, d: i64) -> Result<(), String>;
    fn som(&mut self, pcm: Vec<i16>, t: i64, d: i64) -> Result<(), String>;
}

fn txt(e: windows::core::Error) -> String {
    e.message()
}

impl Escrita for Mp4 {
    fn imagem(&mut self, bgra: &[u8], t: i64, d: i64) -> Result<(), String> {
        Mp4::imagem(self, bgra, t, d).map_err(txt)
    }
    fn som(&mut self, pcm: Vec<i16>, t: i64, d: i64) -> Result<(), String> {
        Mp4::som(self, &pcm, t, d).map_err(txt)
    }
}

/// "x.mp4" enquanto grava é "x.parcial.mp4": se o PC cair, dá para saber que ficou incompleto.
pub fn parcial(p: &Path) -> PathBuf {
    p.with_extension("parcial.mp4")
}

fn gravar(p: Pedido, c: &Controle, avisar: &dyn Fn(Aviso)) -> Result<Option<PathBuf>, String> {
    let _mf = MfGuard::new().map_err(txt)?;
    let fonte = Fonte::abrir(p.alvo, p.ponteiro)?;
    let (w, h) = fonte.tamanho();
    let f = Formato { w: w & !1, h: h & !1, fps: p.fps, alta: p.alta };
    if f.w < 16 || f.h < 16 {
        return Err("a janela é pequena demais para gravar".into());
    }
    let mut avisos = Vec::new();
    let mesa = Mesa::nova(p.som_pc, &mut avisos);
    avisos.into_iter().for_each(|a| avisar(Aviso::Nota(a)));
    match p.destino {
        Destino::Arquivo(fim) => {
            let tmp = parcial(&fim);
            fim.parent().map_or(Ok(()), std::fs::create_dir_all).map_err(|e| format!("não consegui usar a pasta: {e}"))?;
            let mut m = Mp4::novo(&tmp, f, true).map_err(|e| format!("o Windows não abriu o gravador de vídeo ({})", e.message()))?;
            let r = laco(f, fonte, mesa, c, p.limite, avisar, &mut m, |_| Ok(()));
            // Mesmo com erro no meio (disco cheio), o que já foi gravado costuma servir.
            let fechou = m.fechar().map_err(txt);
            match (r, fechou) {
                (Ok(n), Ok(())) if n > 0 => std::fs::rename(&tmp, &fim).map_err(|e| e.to_string()).map(|_| Some(fim)),
                (Err(e), Ok(())) if std::fs::rename(&tmp, &fim).is_ok() => Err(format!("a gravação parou no meio ({e}); o que deu para salvar está na pasta")),
                (r, f) => {
                    let _ = std::fs::remove_file(&tmp);
                    Err(r.err().or(f.err()).unwrap_or_else(|| "nenhuma imagem foi gravada".into()))
                }
            }
        }
        Destino::Reserva(pasta, nome) => {
            let mut r = Reserva::nova(pasta, f)?;
            let fim = laco(f, fonte, mesa, c, None, avisar, &mut r, |r| {
                if r.salvando.as_ref().is_some_and(JoinHandle::is_finished)
                    && let Some(x) = r.esperar()
                {
                    avisar(Aviso::Guardou(x));
                }
                if r.salvando.is_none()
                    && c.guardar.swap(false, Ordering::Relaxed)
                    && let Err(e) = r.salvar(nome())
                {
                    avisar(Aviso::Guardou(Err(e)));
                }
                Ok(())
            });
            // Desligar no meio de um salvamento não perde o vídeo.
            if let Some(x) = r.esperar() {
                avisar(Aviso::Guardou(x));
            }
            fim.map(|_| None)
        }
    }
}

/// Grava até mandarem parar. Devolve quantos quadros saíram.
#[allow(clippy::too_many_arguments)]
fn laco<E: Escrita>(
    f: Formato,
    mut fonte: Fonte,
    mut mesa: Mesa,
    c: &Controle,
    limite: Option<Duration>,
    avisar: &dyn Fn(Aviso),
    saida: &mut E,
    mut volta: impl FnMut(&mut E) -> Result<(), String>,
) -> Result<i64, String> {
    let mut quadro = vec![0u8; (f.w * f.h * 4) as usize];
    let (fps, dur) = (f.fps as i64, S / f.fps as i64);
    let comeco = Instant::now();
    let (mut n, mut feitos) = (0i64, 0i64);
    let mut mic = false;
    while !c.parar.load(Ordering::Relaxed) {
        let agora = (comeco.elapsed().as_nanos() / 100) as i64;
        c.ms.store((agora / 10_000) as u64, Ordering::Relaxed);
        if limite.is_some_and(|l| comeco.elapsed() >= l) {
            break;
        }
        let quer = c.mic.load(Ordering::Relaxed);
        if quer != mic {
            mic = quer;
            if let Err(e) = mesa.microfone(quer) {
                mic = false;
                c.mic.store(false, Ordering::Relaxed);
                avisar(Aviso::SemMicrofone(e));
            }
        }
        if let Some((pcm, t, d)) = mesa.ate(agora) {
            saida.som(pcm, t, d)?;
        }
        volta(saida)?;
        let hora = n * S / fps;
        if agora < hora {
            std::thread::sleep(Duration::from_micros(((hora - agora) / 10).clamp(500, 5000) as u64));
            continue;
        }
        // A janela fechou: a gravação termina e fica salva.
        if !fonte.quadro(&mut quadro, (f.w, f.h)) {
            break;
        }
        saida.imagem(&quadro, hora, dur)?;
        feitos += 1;
        n = proximo(n, agora, fps);
    }
    Ok(feitos)
}

/// Número do próximo quadro. Se a máquina atrasou, pula em vez de acumular atraso.
fn proximo(n: i64, agora: i64, fps: i64) -> i64 {
    (n + 1).max(agora * fps / S)
}

// ------------------------------------------------------------ últimos 30 segundos

const PEDACO: i64 = 5 * S;
const GUARDA: i64 = 30 * S;

/// Pedaços de 5 s no disco e o som na memória; o mais velho é apagado assim que sobram 30 s sem
/// ele. No pior caso são 40 s: até 250 MB no disco (4K alta) e 8 MB de som.
struct Reserva {
    pasta: PathBuf,
    f: Formato,
    atual: Option<(Mp4, PathBuf, i64)>,
    prontos: VecDeque<(PathBuf, i64)>,
    som: VecDeque<i16>,
    /// Amostra (por canal) onde `som` começa.
    som_ini: u64,
    n: u32,
    /// Junta os pedaços em outra linha: a captura não para enquanto salva.
    salvando: Option<JoinHandle<Result<PathBuf, String>>>,
}

/// Quantos pedaços velhos podem sair: `comecos` em ordem, `fim` = onde está a gravação.
fn sobrando(comecos: &[i64], fim: i64) -> usize {
    comecos.iter().skip(1).take_while(|c| fim - **c >= GUARDA).count()
}

impl Reserva {
    fn nova(pasta: PathBuf, f: Formato) -> Result<Reserva, String> {
        let _ = std::fs::remove_dir_all(&pasta);
        std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
        Ok(Reserva { pasta, f, atual: None, prontos: VecDeque::new(), som: VecDeque::new(), som_ini: 0, n: 0, salvando: None })
    }

    fn fechar_pedaco(&mut self) -> Result<(), String> {
        if let Some((m, p, ini)) = self.atual.take() {
            m.fechar().map_err(txt)?;
            self.prontos.push_back((p, ini));
        }
        Ok(())
    }

    /// Começa a salvar o que há guardado; o resultado sai em `esperar`.
    fn salvar(&mut self, destino: PathBuf) -> Result<(), String> {
        self.fechar_pedaco()?;
        if self.prontos.is_empty() {
            return Err("ainda não há nada guardado".into());
        }
        let pedacos: Vec<(PathBuf, i64)> = self.prontos.iter().cloned().collect();
        let (som, som_ini) = (self.som.iter().copied().collect::<Vec<i16>>(), self.som_ini);
        let fio = std::thread::Builder::new().name("salvar".into()).spawn(move || {
            let _mf = MfGuard::new().map_err(txt)?;
            destino.parent().map_or(Ok(()), std::fs::create_dir_all).map_err(|e| e.to_string())?;
            let pedacos: Vec<(&Path, i64)> = pedacos.iter().map(|(p, i)| (p.as_path(), *i)).collect();
            let tmp = parcial(&destino);
            let r = crate::mp4::juntar(&pedacos, &som, som_ini, &tmp).map_err(txt);
            let r = r.and_then(|_| std::fs::rename(&tmp, &destino).map_err(|e| e.to_string()));
            if r.is_err() {
                let _ = std::fs::remove_file(&tmp);
            }
            r.map(|_| destino)
        });
        self.salvando = Some(fio.map_err(|e| e.to_string())?);
        Ok(())
    }

    fn esperar(&mut self) -> Option<Result<PathBuf, String>> {
        Some(self.salvando.take()?.join().unwrap_or_else(|_| Err("o salvamento falhou".into())))
    }
}

impl Escrita for Reserva {
    fn imagem(&mut self, bgra: &[u8], t: i64, d: i64) -> Result<(), String> {
        if self.atual.as_ref().is_some_and(|a| t - a.2 >= PEDACO) {
            self.fechar_pedaco()?;
            let comecos: Vec<i64> = self.prontos.iter().map(|p| p.1).chain([t]).collect();
            // Enquanto salva, os pedaços velhos ainda estão sendo lidos: saem na próxima volta.
            let saem = if self.salvando.is_some() { 0 } else { sobrando(&comecos, t) };
            for _ in 0..saem {
                if let Some((p, _)) = self.prontos.pop_front() {
                    let _ = std::fs::remove_file(p);
                }
            }
        }
        if self.atual.is_none() {
            self.n += 1;
            let p = self.pasta.join(format!("{}.mp4", self.n));
            let m = Mp4::novo(&p, self.f, false).map_err(|e| format!("o Windows não abriu o gravador de vídeo ({})", e.message()))?;
            self.atual = Some((m, p, t));
        }
        let Some((m, _, ini)) = &self.atual else { return Ok(()) };
        m.imagem(bgra, t - ini, d).map_err(txt)
    }

    fn som(&mut self, pcm: Vec<i16>, _t: i64, _d: i64) -> Result<(), String> {
        self.som.extend(pcm);
        // 40 s: sempre mais do que a imagem guardada.
        let sobra = self.som.len().saturating_sub((TAXA * CANAIS * 40) as usize) / CANAIS as usize;
        self.som.drain(..sobra * CANAIS as usize);
        self.som_ini += sobra as u64;
        Ok(())
    }
}

impl Drop for Reserva {
    fn drop(&mut self) {
        let _ = self.esperar();
        self.atual = None;
        let _ = std::fs::remove_dir_all(&self.pasta);
    }
}

/// "0:05", "12:30", "1:02:03".
pub fn relogio(d: Duration) -> String {
    crate::video::format_duration(d.as_millis() as i64 * 10_000)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    fn pasta(n: &str) -> PathBuf {
        std::env::temp_dir().join(format!("game-bar-{n}-{}", std::process::id()))
    }

    fn pedido(destino: Destino) -> Pedido {
        Pedido { alvo: Alvo::Tela(0), destino, fps: 30, alta: false, ponteiro: true, som_pc: true, mic: true, limite: None }
    }

    #[test]
    fn grava_de_ponta_a_ponta_com_jogo_inventado() {
        let d = pasta("grava");
        let p = d.join("Jogo.mp4");
        let (tx, rx) = channel();
        let g = Gravacao::comecar(Pedido { limite: Some(Duration::from_millis(1500)), ..pedido(Destino::Arquivo(p.clone())) }, move |a| drop(tx.send(a))).unwrap();
        assert_eq!(rx.recv_timeout(Duration::from_secs(60)).unwrap(), Aviso::Fim(Ok(Some(p.clone()))));
        assert!(g.tempo() >= Duration::from_millis(1400));
        let _mf = MfGuard::new().unwrap();
        let i = crate::video::probe(&p, 5_000_000).unwrap();
        assert_eq!((i.width, i.height), (640, 360));
        assert!((S..3 * S).contains(&i.duration), "duração {}", i.duration);
        // O céu do jogo é azul: as cores não saíram trocadas.
        let c = i.frame.unwrap().get_pixel(600, 60).0;
        assert!(c[2] > c[0] + 40, "{c:?}");
        assert!(crate::video::audio_format(&p).is_some());
        assert!(!parcial(&p).exists());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn reserva_junta_os_pedacos_e_limpa_a_sobra() {
        let d = pasta("reserva");
        let _mf = MfGuard::new().unwrap();
        let f = Formato { w: 320, h: 180, fps: 10, alta: false };
        let mut r = Reserva::nova(d.join("tmp"), f).unwrap();
        // 48 s de jogo a 10 quadros/s, sem esperar o relógio.
        for i in 0..480i64 {
            let img = crate::tela::jogo_de_ensaio(f.w, f.h, i as u32);
            r.imagem(img.as_raw(), i * S / 10, S / 10).unwrap();
            r.som(vec![0; (TAXA * CANAIS / 10) as usize], 0, 0).unwrap();
        }
        assert!(std::fs::read_dir(d.join("tmp")).unwrap().count() <= 8);
        assert!(r.som.len() as u32 <= TAXA * CANAIS * 40);
        let sai = d.join("fim.mp4");
        r.salvar(sai.clone()).unwrap();
        assert_eq!(r.esperar(), Some(Ok(sai.clone())));
        let i = crate::video::probe(&sai, 20 * S).unwrap();
        assert!((30 * S..=36 * S).contains(&i.duration), "duração {}", i.duration as f64 / S as f64);
        // Todos os quadros guardados estão lá e em ordem, passando pelas emendas.
        let q = crate::video::Quadros::abrir(&sai).unwrap();
        let (mut n, mut antes) = (0, -1);
        while let Some((t, _)) = q.proximo().unwrap() {
            assert!(t > antes, "{t} depois de {antes}");
            assert!(antes < 0 || t - antes < S / 5, "buraco em {t}");
            (n, antes) = (n + 1, t);
        }
        assert!((300..=360).contains(&n), "{n} quadros");
        assert!(crate::video::audio_format(&sai).is_some());
        drop((q, r));
        assert!(!d.join("tmp").exists());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn salvar_sem_nada_guardado_avisa() {
        let d = pasta("vazia");
        let _mf = MfGuard::new().unwrap();
        let mut r = Reserva::nova(d.clone(), Formato { w: 320, h: 180, fps: 30, alta: false }).unwrap();
        assert!(r.salvar(d.join("x.mp4")).is_err());
    }

    #[test]
    fn quantos_pedacos_saem() {
        let c = |v: &[i64]| v.iter().map(|x| x * S).collect::<Vec<_>>();
        assert_eq!(sobrando(&c(&[0, 5, 10, 15, 20, 25, 30]), 30 * S), 0);
        assert_eq!(sobrando(&c(&[0, 5, 10, 15, 20, 25, 30, 35]), 35 * S), 1);
        assert_eq!(sobrando(&c(&[0]), 99 * S), 0);
    }

    #[test]
    fn maquina_lenta_pula_quadros() {
        assert_eq!(proximo(0, 0, 60), 1);
        assert_eq!(proximo(10, 11 * S / 60, 60), 11);
        assert_eq!(proximo(10, S, 60), 60);
    }

    #[test]
    fn tempo_na_tela() {
        assert_eq!(relogio(Duration::from_secs(65)), "1:05");
        assert_eq!(relogio(Duration::from_secs(3725)), "1:02:05");
    }
}
