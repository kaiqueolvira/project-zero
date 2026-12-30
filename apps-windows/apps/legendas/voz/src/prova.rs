//! Medir o reconhecedor sem microfone e sem som: áudio de arquivo, registro da pessoa intacto.
//! Usado só pela prova (`examples/prova.rs`) e por testes ligados à mão.

use crate::{Evento, Modo, Reconhecedor, Sessao};
use std::path::Path;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};
use windows::Win32::System::Registry::*;
use windows::core::HSTRING;

/// Troca o HKEY_CURRENT_USER deste processo por um arquivo na pasta de teste, porque o SAPI cria
/// ali um perfil de fala na primeira vez.
pub fn isolar_registro(pasta: &Path) {
    let mut h = HKEY::default();
    unsafe {
        RegLoadAppKeyW(&HSTRING::from(pasta.join("hkcu.dat").as_os_str()), &mut h, KEY_ALL_ACCESS.0, 0, None)
            .ok()
            .expect("abrir o registro de teste");
        RegOverridePredefKey(HKEY_CURRENT_USER, Some(h)).ok().expect("isolar o registro");
    }
}

/// Amostras de um WAV PCM de 16 bits.
pub fn pcm(arquivo: &Path) -> Vec<i16> {
    let b = std::fs::read(arquivo).unwrap();
    let p = b.windows(4).position(|x| x == b"data").unwrap() + 8;
    b[p..].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect()
}

/// Entrega o áudio (em tempo real se pedido). Devolve os eventos com o instante de cada um e o
/// instante em que a fala terminou.
pub fn ouvir(rec: &Reconhecedor, modo: Modo, audio: &[i16], tempo_real: bool) -> (Vec<(f32, Evento)>, f32) {
    let (tx, rx) = channel();
    let s = Sessao::abrir(rec.clone(), modo, move |e| {
        let _ = tx.send((Instant::now(), e));
    });
    let mut v = Vec::new();
    // Silêncio desde já, como um microfone aberto: há motor que lê o áudio antes de ficar pronto.
    let abriu = Instant::now();
    loop {
        s.fila.por(&[0i16; 320]);
        match rx.recv_timeout(Duration::from_millis(20)) {
            Ok((_, Evento::Pronto)) => break,
            Ok((_, e @ Evento::Erro(_))) => return (vec![(0.0, e)], 0.0),
            Ok(_) => {}
            Err(_) if abriu.elapsed() > Duration::from_secs(60) => {
                return (vec![(0.0, Evento::Erro("não ficou pronto em 60 s".into()))], 0.0);
            }
            Err(_) => {}
        }
    }
    if std::env::var_os("VOZ_PASSOS").is_some() {
        eprintln!("    . pronto em {:.1}s", abriu.elapsed().as_secs_f32());
    }
    s.fila.esvaziar();
    let t0 = Instant::now();
    // O arquivo termina com silêncio: conta o último som de verdade.
    let fim_fala = audio.iter().rposition(|a| a.unsigned_abs() > 300).unwrap_or(0) as f32 / 16000.0;
    let fila = s.fila.clone();
    let mut tudo = audio.to_vec();
    tudo.extend(vec![0i16; 16000 * 2]);
    let alimenta = std::thread::spawn(move || {
        for (i, p) in tudo.chunks(320).enumerate() {
            if tempo_real {
                let alvo = Duration::from_millis(20 * i as u64);
                std::thread::sleep(alvo.saturating_sub(t0.elapsed()));
            }
            fila.por(p);
        }
        fila.fechar();
    });
    while let Ok((t, e)) = rx.recv_timeout(Duration::from_secs(30)) {
        let fim = matches!(e, Evento::Fim | Evento::Erro(_));
        v.push(((t - t0).as_secs_f32(), e));
        if fim {
            break;
        }
    }
    alimenta.join().unwrap();
    (v, fim_fala)
}
