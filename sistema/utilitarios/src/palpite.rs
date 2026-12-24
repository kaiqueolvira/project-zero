//! Descobre se os bytes são UTF-16, com os mesmos critérios de `IsTextUnicode`. Números em R7 a R10.

/// Mais bytes de baixo variando que de cima.
pub const ESTATISTICA: u32 = 2;
/// Tem quebra de linha, espaço, tabulação ou o espaço largo.
pub const CONTROLES: u32 = 4;
/// Começa com a marca.
pub const MARCA: u32 = 8;
const AO_CONTRARIO: u32 = 0x70;
/// Tem caractere que não existe em texto, ou fins de linha partidos.
pub const PROIBIDO: u32 = 0x100;
const IMPAR: u32 = 0x200;
/// Tem byte zero, fora o último.
pub const ZERO: u32 = 0x1000;

/// Marcas dos testes de `IsTextUnicode`.
pub fn testar(b: &[u8]) -> u32 {
    let n = b.len() / 2;
    if n == 0 || (n == 1 && b.len() == 2 && b[1] == 0 && b[0] != 0) {
        return 5;
    }
    let mut r = if b.len() % 2 != 0 { IMPAR } else { 0 };
    let letra = |i: usize| u16::from_le_bytes([b[2 * i], b[2 * i + 1]]);
    // A última letra não conta se o byte de cima dela é zero.
    let conta = if r == 0 && n > 1 && letra(n - 1) < 256 {
        n - 1
    } else {
        n
    };
    let vistas = conta.min(256);
    let (mut baixo, mut cima, mut antes) = (0i32, 0i32, (0i32, 0i32));
    let mut quebras = 0;
    for i in 0..vistas {
        let c = letra(i);
        let par = ((c & 255) as i32, (c >> 8) as i32);
        baixo += (par.0 - antes.0).abs();
        cima += (par.1 - antes.1).abs();
        match c {
            9 | 10 | 13 | 32 | 0x3000 => r |= CONTROLES,
            0x900 | 0xa00 | 0xd00 | 0x2000 => r |= 0x40,
            0 | 0x0a0d | 0xfffe | 0xffff => r |= PROIBIDO,
            _ => (),
        }
        if par.0 == 0 || (par.1 == 0 && i + 1 < vistas) {
            r |= ZERO
        }
        // Fim de linha comum fora do par: a letra termina em CR, e a seguinte começa em LF.
        if i > 0 && matches!((antes.1, par.0), (13, 10) | (10, 13)) {
            quebras += 1
        }
        antes = par
    }
    if vistas == conta && (antes == (10, 13) || antes.1 == 0x1a) {
        quebras += 1
    }
    if quebras > 0 && n < 20 * (quebras + 1) {
        r |= PROIBIDO
    }
    match letra(0) {
        0xfeff => r |= MARCA,
        0xfffe => r |= 0x80,
        _ => (),
    }
    if cima * 3 < baixo {
        r |= ESTATISTICA
    }
    if baixo * 3 < cima {
        r |= 0x20
    }
    if cima == 0 && baixo < 127 {
        r |= 1
    }
    if baixo == 0 && cima > 0 {
        r |= 0x10
    }
    r
}

/// Junta as marcas: alguma das pedidas, e nada que negue.
pub fn e_utf16(marcas: u32, pedidas: u32) -> bool {
    if marcas & MARCA != 0 {
        return true;
    }
    marcas != 5 && marcas & (AO_CONTRARIO | PROIBIDO | IMPAR) == 0 && marcas & pedidas != 0
}
