//! Leitura da área de configuração PCI (spec D01), sobre qualquer forma de acesso.

/// Lugar de uma função no barramento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Lugar {
    pub barramento: u8,
    pub dispositivo: u8,
    pub funcao: u8,
}

/// Acesso de 32 bits; `posicao` é múltipla de 4 e menor que 256.
pub trait Acesso {
    fn ler(&mut self, l: Lugar, posicao: u8) -> u32;
    fn gravar(&mut self, l: Lugar, posicao: u8, v: u32);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Funcao {
    pub lugar: Lugar,
    pub fabricante: u16,
    pub modelo: u16,
    /// Classe, subclasse e interface.
    pub classe: [u8; 3],
}

/// Visita todas as funções, inclusive atrás de pontes.
pub fn enumerar(a: &mut impl Acesso, mut f: impl FnMut(&mut dyn Acesso, Funcao)) {
    // Cada barramento é visitado uma vez, mesmo com pontes mal configuradas.
    let mut pendentes = [0u64; 4];
    let mut vistos = [0u64; 4];
    pendentes[0] = 1;
    while let Some(i) = pendentes.iter().position(|p| *p != 0) {
        let bit = pendentes[i].trailing_zeros();
        pendentes[i] &= !(1 << bit);
        vistos[i] |= 1 << bit;
        let barramento = (i as u32 * 64 + bit) as u8;
        for dispositivo in 0..32 {
            for funcao in 0..8 {
                let lugar = Lugar { barramento, dispositivo, funcao };
                let id = a.ler(lugar, 0);
                if id & 0xffff == 0xffff {
                    if funcao == 0 {
                        break;
                    }
                    continue;
                }
                let classe = a.ler(lugar, 8);
                let tipo = a.ler(lugar, 12) >> 16;
                f(
                    a,
                    Funcao {
                        lugar,
                        fabricante: id as u16,
                        modelo: (id >> 16) as u16,
                        classe: [(classe >> 24) as u8, (classe >> 16) as u8, (classe >> 8) as u8],
                    },
                );
                if tipo & 0x7f == 1 {
                    let s = (a.ler(lugar, 0x18) >> 8) as u8;
                    let (p, b) = (usize::from(s / 64), 1u64 << (s % 64));
                    if vistos[p] & b == 0 {
                        pendentes[p] |= b;
                    }
                }
                if funcao == 0 && tipo & 0x80 == 0 {
                    break;
                }
            }
        }
    }
}

/// Lista de capacidades: (posição, identificador). Lista circular não prende o leitor.
pub fn capacidades(a: &mut (impl Acesso + ?Sized), l: Lugar) -> impl Iterator<Item = (u8, u8)> {
    let mut achadas = [(0u8, 0u8); 48];
    let mut n = 0;
    if a.ler(l, 4) & (1 << 20) != 0 {
        let mut p = a.ler(l, 0x34) as u8 & !3;
        while p >= 0x40 && n < achadas.len() {
            let v = a.ler(l, p);
            achadas[n] = (p, v as u8);
            n += 1;
            p = (v >> 8) as u8 & !3;
        }
    }
    achadas.into_iter().take(n)
}

/// Endereço de memória da região `n` (0 a 5), já configurada pelo firmware.
pub fn regiao(a: &mut (impl Acesso + ?Sized), l: Lugar, n: u8) -> Option<u64> {
    if n > 5 {
        return None;
    }
    let v = a.ler(l, 0x10 + n * 4);
    if v & 1 != 0 {
        return None;
    }
    let baixo = u64::from(v & !15);
    let e = match v >> 1 & 3 {
        0 => baixo,
        2 if n < 5 => baixo | u64::from(a.ler(l, 0x14 + n * 4)) << 32,
        _ => return None,
    };
    (e != 0).then_some(e)
}
