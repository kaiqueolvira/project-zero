//! De onde vem o som de um arquivo: WAV lido aqui mesmo, o resto pelo Windows.

use std::path::Path;

use crate::dsp::Quadro;

pub trait Fonte: Send {
    fn taxa(&self) -> u32;
    /// 1 ou 2.
    fn canais(&self) -> u16;
    /// Segundos; 0 quando não dá para saber.
    fn duracao(&self) -> f64;
    /// Acrescenta mais um pedaço em `sai`. `false` quando acabou.
    fn ler(&mut self, sai: &mut Vec<Quadro>) -> bool;
    /// Vai para o segundo pedido.
    fn ir(&mut self, secs: f64);
    /// `ler` parou por defeito no arquivo, não porque chegou ao fim.
    fn falhou(&self) -> bool;
}

/// Junta `canais` intercalados em estéreo (ordem do Windows: FL FR FC LFE BL BR SL SR).
pub fn para_estereo(ent: &[f32], canais: usize, sai: &mut Vec<Quadro>) {
    const M: f32 = 0.707;
    match canais {
        0 => {}
        1 => sai.extend(ent.iter().map(|v| [*v, *v])),
        2 => sai.extend(ent.chunks_exact(2).map(|c| [c[0], c[1]])),
        n => sai.extend(ent.chunks_exact(n).map(|c| {
            let v = |i: usize| c.get(i).copied().unwrap_or(0.0);
            let (l, r) = match n {
                3 => (v(0) + M * v(2), v(1) + M * v(2)),
                4 => (v(0) + M * v(2), v(1) + M * v(3)),
                5 => (v(0) + M * v(2) + M * v(3), v(1) + M * v(2) + M * v(4)),
                _ => (v(0) + M * v(2) + M * v(4) + M * v(6), v(1) + M * v(2) + M * v(5) + M * v(7)),
            };
            [l * 0.6, r * 0.6]
        })),
    }
}

pub fn abrir(p: &Path) -> Result<Box<dyn Fonte>, String> {
    if !p.is_file() {
        return Err("o arquivo não existe mais".into());
    }
    let wav = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("wav"));
    let nosso = if wav { crate::wav::SomWav::abrir(p) } else { Err(String::new()) };
    match nosso {
        Ok(s) => Ok(Box::new(s)),
        // Um WAV comprimido, por exemplo, só o Windows sabe ler.
        Err(e) => crate::mf::SomMf::abrir(p).map(|s| Box::new(s) as Box<dyn Fonte>).map_err(|m| if e.is_empty() { m } else { e }),
    }
}
