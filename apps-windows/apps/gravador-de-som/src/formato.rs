//! Formatos de arquivo, qualidade e nomes que aparecem na tela.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Formato {
    M4a,
    Mp3,
    Wma,
    Flac,
    Wav,
}

impl Formato {
    /// Na ordem do Gravador de Som do Windows.
    pub const TODOS: [Formato; 5] = [Formato::M4a, Formato::Mp3, Formato::Wma, Formato::Flac, Formato::Wav];

    pub fn ext(self) -> &'static str {
        match self {
            Formato::M4a => "m4a",
            Formato::Mp3 => "mp3",
            Formato::Wma => "wma",
            Formato::Flac => "flac",
            Formato::Wav => "wav",
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Formato::M4a => "M4A (AAC)",
            Formato::Mp3 => "MP3",
            Formato::Wma => "WMA",
            Formato::Flac => "FLAC (sem perdas)",
            Formato::Wav => "WAV (sem perdas)",
        }
    }

    pub fn de_ext(e: &str) -> Option<Formato> {
        Formato::TODOS.into_iter().find(|f| f.ext().eq_ignore_ascii_case(e))
    }

    pub fn sem_perdas(self) -> bool {
        matches!(self, Formato::Flac | Formato::Wav)
    }

    /// Kilobits por segundo pedidos ao codificador; ele usa o valor mais próximo que tiver.
    pub fn kbps(self, q: Qualidade) -> u32 {
        match (self, q) {
            (Formato::Mp3, Qualidade::Melhor) => 320,
            (Formato::Mp3, Qualidade::Alta) => 192,
            (Formato::M4a | Formato::Wma, Qualidade::Melhor) => 192,
            (Formato::M4a | Formato::Wma, Qualidade::Alta) => 128,
            (_, Qualidade::Media) => 96,
            _ => 0,
        }
    }

    /// Bytes que `quadros` amostras devem ocupar, para conferir o espaço em disco.
    pub fn estimativa(self, q: Qualidade, quadros: u64, canais: u16, taxa: u32) -> u64 {
        let pcm = quadros * canais as u64 * 2;
        match self {
            Formato::Wav | Formato::Flac => pcm,
            f => quadros / taxa.max(1) as u64 * f.kbps(q) as u64 * 125,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Qualidade {
    #[default]
    Melhor,
    Alta,
    Media,
}

impl Qualidade {
    pub const TODAS: [Qualidade; 3] = [Qualidade::Melhor, Qualidade::Alta, Qualidade::Media];

    pub fn nome(self) -> &'static str {
        match self {
            Qualidade::Melhor => "Melhor qualidade",
            Qualidade::Alta => "Alta qualidade",
            Qualidade::Media => "Qualidade média",
        }
    }
    pub fn de(i: i32) -> Qualidade {
        *Qualidade::TODAS.get(i.max(0) as usize).unwrap_or(&Qualidade::Melhor)
    }
}

/// `1:05`, `1:02:03`; com `decimos`, `1:05,3`.
pub fn tempo(secs: f64, decimos: bool) -> String {
    let d = (secs.max(0.0) * 10.0 + 1e-6).floor() as u64;
    let s = d / 10;
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    let mut t = if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") };
    if decimos {
        t += &format!(",{}", d % 10);
    }
    t
}

pub fn tamanho(b: u64) -> String {
    let v = b as f64;
    let (n, u) = match b {
        0..=1023 => return format!("{b} bytes"),
        1024..=1_048_575 => (v / 1024.0, "KB"),
        1_048_576..=1_073_741_823 => (v / 1_048_576.0, "MB"),
        _ => (v / 1_073_741_824.0, "GB"),
    };
    let t = if n >= 100.0 { format!("{n:.0}") } else { format!("{n:.1}") };
    format!("{} {u}", t.trim_end_matches(".0").replace('.', ","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn textos_de_tempo_e_tamanho() {
        assert_eq!(tempo(0.0, true), "0:00,0");
        assert_eq!(tempo(65.37, true), "1:05,3");
        assert_eq!(tempo(3723.9, false), "1:02:03");
        assert_eq!(tamanho(900), "900 bytes");
        assert_eq!(tamanho(1536), "1,5 KB");
        assert_eq!(tamanho(5 * 1_048_576), "5 MB");
    }

    #[test]
    fn extensao_ida_e_volta() {
        for f in Formato::TODOS {
            assert_eq!(Formato::de_ext(&f.ext().to_uppercase()), Some(f));
        }
        assert_eq!(Formato::de_ext("exe"), None);
    }
}
