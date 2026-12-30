//! Fila de áudio (PCM 16 kHz, 16 bits, mono) entre a captura e o reconhecedor.
//! Do lado do reconhecedor ela aparece como um `IStream` que espera o áudio chegar.
//! Fica só na memória, com tamanho máximo: nada de áudio vai para o disco.

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use windows::Win32::Foundation::{E_NOTIMPL, E_POINTER, S_FALSE, S_OK};
use windows::Win32::System::Com::{
    ISequentialStream_Impl, IStream, IStream_Impl, LOCKTYPE, STATFLAG, STATSTG, STGC, STREAM_SEEK,
};
use windows::core::{HRESULT, Ref, Result, implement};

pub const TAXA: u32 = 16_000;
/// No máximo 20 s guardados; se o reconhecedor atrasar mais que isso, o mais velho sai.
const LIMITE: usize = TAXA as usize * 2 * 20;

#[derive(Default)]
struct Dentro {
    dados: VecDeque<u8>,
    fechada: bool,
    lidos: u64,
    perdidos: u64,
    esvaziados: u64,
    /// Volume (rms) de cada quadro de 20 ms já lido, com o número do primeiro guardado.
    volumes: VecDeque<u16>,
    primeiro: u64,
    quadro: Vec<i16>,
}

/// Bytes de um quadro de 20 ms.
const QUADRO: u64 = TAXA as u64 * 2 / 50;
/// Pausa que separa uma fala da outra: 400 ms.
const PAUSA: usize = 20;

impl Dentro {
    fn medir(&mut self, b: &[u8]) {
        for c in b.chunks_exact(2) {
            self.quadro.push(i16::from_le_bytes([c[0], c[1]]));
            if self.quadro.len() as u64 * 2 == QUADRO {
                let e = self.quadro.iter().map(|a| (*a as f64).powi(2)).sum::<f64>() / self.quadro.len() as f64;
                self.volumes.push_back(e.sqrt() as u16);
                self.quadro.clear();
                if self.volumes.len() > 1000 {
                    self.volumes.pop_front();
                    self.primeiro += 1;
                }
            }
        }
    }
}

/// Quanto da fala em volta está dentro das `palavras` (faixas de quadros), de 0 a 1.
/// Um comando dito sozinho cobre quase tudo; um pedaço de conversa parecido com um comando, não.
pub fn cobertura(volumes: &[u16], palavras: &[(usize, usize)]) -> f32 {
    let (Some(ini), Some(fim)) = (palavras.iter().map(|p| p.0).min(), palavras.iter().map(|p| p.1).max()) else { return 1.0 };
    let mut ordem = volumes.to_vec();
    ordem.sort_unstable();
    let Some(alto) = ordem.get(ordem.len() * 95 / 100) else { return 1.0 };
    let piso = ordem[ordem.len() / 10];
    // Voz: bem acima do ruído de fundo e não muito abaixo do pico.
    let corte = (piso.saturating_mul(3)).max(alto / 12).max(60);
    let voz = |i: usize| volumes.get(i).is_some_and(|v| *v >= corte);
    // Estende para os lados até uma pausa.
    let (mut a, mut quieto) = (ini, 0);
    for i in (0..ini).rev() {
        quieto = if voz(i) { 0 } else { quieto + 1 };
        if quieto >= PAUSA {
            break;
        }
        a = i;
    }
    let (mut b, mut quieto) = (fim, 0);
    for i in fim..volumes.len() {
        quieto = if voz(i) { 0 } else { quieto + 1 };
        if quieto >= PAUSA {
            break;
        }
        b = i + 1;
    }
    let total = (a..b).filter(|i| voz(*i)).count();
    let dentro = (a..b).filter(|i| voz(*i) && palavras.iter().any(|p| (p.0..p.1).contains(i))).count();
    if total == 0 { 1.0 } else { dentro as f32 / total as f32 }
}

#[derive(Default)]
pub struct Fila {
    m: Mutex<Dentro>,
    c: Condvar,
}

impl Fila {
    pub fn nova() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn por(&self, amostras: &[i16]) {
        let mut d = self.m.lock().unwrap();
        if d.fechada {
            return;
        }
        d.dados.extend(amostras.iter().flat_map(|a| a.to_le_bytes()));
        let sobra = d.dados.len().saturating_sub(LIMITE) & !1;
        if sobra > 0 {
            d.dados.drain(..sobra);
            d.perdidos += sobra as u64;
        }
        self.c.notify_all();
    }

    /// Joga fora o que ainda não foi lido (usado ao pausar e ao dormir).
    pub fn esvaziar(&self) {
        let mut d = self.m.lock().unwrap();
        d.esvaziados += d.dados.len() as u64;
        d.dados.clear();
    }

    /// Fim do áudio: quem estiver esperando recebe o que houver e o fluxo termina.
    pub fn fechar(&self) {
        self.m.lock().unwrap().fechada = true;
        self.c.notify_all();
    }

    /// Fechada e toda lida.
    pub fn acabou(&self) -> bool {
        let d = self.m.lock().unwrap();
        d.fechada && d.dados.len() < 2
    }

    /// Cobertura da fala por palavras dadas em bytes desde o começo do áudio.
    pub fn cobertura(&self, palavras: &[(u64, u64)]) -> f32 {
        let d = self.m.lock().unwrap();
        let q = |b: u64| (b / QUADRO).saturating_sub(d.primeiro) as usize;
        let v: Vec<u16> = d.volumes.iter().copied().collect();
        let p: Vec<_> = palavras.iter().map(|p| (q(p.0), q(p.1))).collect();
        cobertura(&v, &p)
    }

    /// Áudio esperando, em ms.
    pub fn atraso_ms(&self) -> u32 {
        (self.m.lock().unwrap().dados.len() as u64 * 1000 / (TAXA as u64 * 2)) as u32
    }

    /// Quanto áudio foi descartado por atraso, em ms.
    pub fn perdidos_ms(&self) -> u64 {
        self.m.lock().unwrap().perdidos * 1000 / (TAXA as u64 * 2)
    }

    /// Tira tudo o que chegou, esperando até `limite` se não houver nada. Devolve a posição do
    /// primeiro (em amostras desde o começo), as amostras e se a fila acabou.
    pub fn tirar(&self, limite: Duration) -> (u64, Vec<i16>, bool) {
        let d = self.m.lock().unwrap();
        let (mut d, _) = self.c.wait_timeout_while(d, limite, |d| d.dados.len() < 2 && !d.fechada).unwrap();
        let onde = (d.lidos + d.perdidos + d.esvaziados) / 2;
        let n = d.dados.len() & !1;
        let b: Vec<u8> = d.dados.drain(..n).collect();
        d.lidos += n as u64;
        (onde, b.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect(), d.fechada)
    }

    /// Posição da próxima amostra que chegar, como o leitor da fila vai contar.
    pub fn proxima(&self) -> u64 {
        let d = self.m.lock().unwrap();
        (d.lidos + d.dados.len() as u64) / 2
    }

    /// Espera `alvo.len()` bytes (ou o fim) e devolve quantos leu.
    pub fn ler(&self, alvo: &mut [u8]) -> usize {
        let mut d = self.m.lock().unwrap();
        while d.dados.len() < alvo.len() && !d.fechada {
            d = self.c.wait(d).unwrap();
        }
        let n = alvo.len().min(d.dados.len());
        for (a, b) in alvo.iter_mut().zip(d.dados.drain(..n)) {
            *a = b;
        }
        d.lidos += n as u64;
        d.medir(&alvo[..n]);
        n
    }
}

#[implement(IStream)]
pub struct Fluxo(pub Arc<Fila>);

impl ISequentialStream_Impl for Fluxo_Impl {
    fn Read(&self, pv: *mut core::ffi::c_void, cb: u32, lidos: *mut u32) -> HRESULT {
        if pv.is_null() {
            return E_POINTER;
        }
        // SAFETY: o contrato do IStream garante `cb` bytes graváveis em `pv`.
        let alvo = unsafe { std::slice::from_raw_parts_mut(pv as *mut u8, cb as usize) };
        let n = self.0.ler(alvo) as u32;
        if !lidos.is_null() {
            unsafe { *lidos = n };
        }
        if n < cb { S_FALSE } else { S_OK }
    }
    fn Write(&self, _: *const core::ffi::c_void, _: u32, _: *mut u32) -> HRESULT {
        E_NOTIMPL
    }
}

impl IStream_Impl for Fluxo_Impl {
    fn Seek(&self, _: i64, _: STREAM_SEEK, nova: *mut u64) -> Result<()> {
        // O SAPI só pergunta a posição atual.
        if !nova.is_null() {
            unsafe { *nova = self.0.m.lock().unwrap().lidos };
        }
        Ok(())
    }
    fn SetSize(&self, _: u64) -> Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn CopyTo(&self, _: Ref<'_, IStream>, _: u64, _: *mut u64, _: *mut u64) -> Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn Commit(&self, _: &STGC) -> Result<()> {
        Ok(())
    }
    fn Revert(&self) -> Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn LockRegion(&self, _: u64, _: u64, _: &LOCKTYPE) -> Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn UnlockRegion(&self, _: u64, _: u64, _: u32) -> Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn Stat(&self, s: *mut STATSTG, _: &STATFLAG) -> Result<()> {
        if s.is_null() {
            return Err(E_POINTER.into());
        }
        unsafe { s.write(STATSTG::default()) };
        Ok(())
    }
    fn Clone(&self) -> Result<IStream> {
        Err(E_NOTIMPL.into())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_em_ordem_e_termina() {
        let f = Fila::nova();
        f.por(&[1, 2, 3]);
        f.fechar();
        let mut b = [0u8; 4];
        assert_eq!(f.ler(&mut b), 4);
        assert_eq!(b, [1, 0, 2, 0]);
        assert_eq!(f.ler(&mut b), 2);
        assert_eq!(f.ler(&mut b), 0);
    }

    #[test]
    fn nao_cresce_sem_fim() {
        let f = Fila::nova();
        for _ in 0..30 {
            f.por(&vec![0; TAXA as usize]);
        }
        assert_eq!(f.atraso_ms(), 20_000);
        assert_eq!(f.perdidos_ms(), 10_000);
    }

    #[test]
    fn cobertura_separa_comando_de_conversa() {
        // 1 s de silêncio, 1 s de fala, 1 s de silêncio.
        let mut v = vec![5u16; 50];
        v.extend([2000; 50]);
        v.extend([5; 50]);
        assert!(cobertura(&v, &[(52, 75), (75, 98)]) > 0.9);
        // Só o fim da fala parece um comando.
        assert!(cobertura(&v, &[(80, 99)]) < 0.5);
        // Pedaços soltos com fala no meio.
        assert!(cobertura(&v, &[(50, 62), (90, 100)]) < 0.6);
        // Outra fala depois de uma pausa longa não conta.
        let mut w = v.clone();
        w.extend([2000; 100]);
        assert!(cobertura(&w, &[(50, 100)]) > 0.9);
        assert_eq!(cobertura(&[], &[]), 1.0);
    }

    #[test]
    fn tirar_conta_a_posicao() {
        let f = Fila::nova();
        assert_eq!(f.tirar(Duration::ZERO), (0, vec![], false));
        f.por(&[1, 2, 3]);
        assert_eq!(f.tirar(Duration::ZERO), (0, vec![1, 2, 3], false));
        f.por(&[4, 5]);
        f.esvaziar();
        assert_eq!(f.proxima(), 3);
        f.por(&[6]);
        assert_eq!(f.proxima(), 4);
        f.fechar();
        assert_eq!(f.tirar(Duration::ZERO), (5, vec![6], true));
    }

    #[test]
    fn quem_le_espera_chegar() {
        let f = Fila::nova();
        let g = f.clone();
        let t = std::thread::spawn(move || {
            let mut b = [0u8; 2];
            (g.ler(&mut b), b)
        });
        std::thread::sleep(std::time::Duration::from_millis(20));
        f.por(&[7]);
        assert_eq!(t.join().unwrap(), (2, [7, 0]));
    }
}
