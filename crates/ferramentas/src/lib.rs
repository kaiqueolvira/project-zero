//! Apoio comum às ferramentas de linha de comando.

const ALTOS: [u16; 32] = [
    0x20AC, 0x81, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039,
    0x0152, 0x8D, 0x017D, 0x8F, 0x90, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014,
    0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x9D, 0x017E, 0x0178,
];

/// Página de código 1252. Byte sem definição vira o controle de mesmo número.
pub fn cp1252(bytes: &[u8]) -> String {
    let letra = |b: &u8| match b {
        0x80..=0x9F => char::from_u32(ALTOS[usize::from(b - 0x80)].into()).unwrap_or('\u{FFFD}'),
        _ => char::from(*b),
    };
    bytes.iter().map(letra).collect()
}

/// A mesma página 1252, com leitura e gravação.
pub struct Cp1252;

impl basculante_formatos::reg::PaginaCodigo for Cp1252 {
    fn ler(&self, bytes: &[u8]) -> String {
        cp1252(bytes)
    }

    fn gravar(&self, texto: &[u16]) -> Vec<u8> {
        let byte = |u: &u16| match u {
            0..=0x7F | 0xA0..=0xFF => *u as u8,
            _ => ALTOS
                .iter()
                .position(|a| a == u)
                .map_or(b'?', |i| 0x80 + i as u8),
        };
        texto.iter().map(byte).collect()
    }
}

/// CRC-32 comum (o mesmo do ZIP), para comparar conteúdos sem imprimi-los.
pub fn crc32(dados: &[u8]) -> u32 {
    !dados.iter().fold(!0, |mut c, b| {
        c ^= u32::from(*b);
        for _ in 0..8 {
            c = c >> 1 ^ (0xEDB8_8320 & (c & 1).wrapping_neg());
        }
        c
    })
}

/// Texto em ASCII: letras, números e `-._` ficam como estão; o resto vira `\uXXXX`.
pub fn escapar(t: &[u16]) -> String {
    t.iter()
        .map(|u| match u8::try_from(*u) {
            Ok(b) if b.is_ascii_alphanumeric() || b"-._".contains(&b) => char::from(b).to_string(),
            _ => format!("\\u{u:04x}"),
        })
        .collect()
}
