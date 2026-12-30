//! Leitura da área de configuração PCI (spec D01), sobre qualquer forma de acesso.

/// Lugar de uma função no barramento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Lugar {
    /// Conjunto independente de até 256 barramentos; quase todo computador só tem o 0.
    pub segmento: u16,
    pub barramento: u8,
    pub dispositivo: u8,
    pub funcao: u8,
}

/// Acesso de 32 bits; `posicao` é múltipla de 4 e menor que 4096. De 256 em diante fica a área
/// estendida; quem não a alcança lê tudo ligado e não grava.
pub trait Acesso {
    fn ler(&mut self, l: Lugar, posicao: u16) -> u32;
    fn gravar(&mut self, l: Lugar, posicao: u16, v: u32);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Funcao {
    pub lugar: Lugar,
    pub fabricante: u16,
    pub modelo: u16,
    /// Classe, subclasse e interface.
    pub classe: [u8; 3],
}

/// Visita todas as funções dos barramentos `primeiro` a `ultimo` de um segmento, inclusive atrás
/// de pontes. Barramento a que nenhuma ponte leva é outro começo, como nas placas com mais de um
/// processador.
pub fn enumerar(
    a: &mut impl Acesso,
    segmento: u16,
    (primeiro, ultimo): (u8, u8),
    mut f: impl FnMut(&mut dyn Acesso, Funcao),
) {
    // Cada barramento é visitado uma vez, mesmo com pontes mal configuradas.
    let mut pendentes = [0u64; 4];
    let mut vistos = [0u64; 4];
    let mut comecos = primeiro..=ultimo;
    loop {
        let barramento = match pendentes.iter().position(|p| *p != 0) {
            Some(i) => (i as u32 * 64 + pendentes[i].trailing_zeros()) as u8,
            None => match comecos.next() {
                Some(b) if vistos[usize::from(b / 64)] & 1 << (b % 64) == 0 => b,
                Some(_) => continue,
                None => return,
            },
        };
        let (i, bit) = (usize::from(barramento / 64), 1u64 << (barramento % 64));
        pendentes[i] &= !bit;
        vistos[i] |= bit;
        for dispositivo in 0..32 {
            for funcao in 0..8 {
                let lugar = Lugar { segmento, barramento, dispositivo, funcao };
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
                    if vistos[p] & b == 0 && (primeiro..=ultimo).contains(&s) {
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
pub fn capacidades(a: &mut (impl Acesso + ?Sized), l: Lugar) -> impl Iterator<Item = (u16, u8)> {
    let mut achadas = [(0u16, 0u8); 48];
    let mut n = 0;
    if a.ler(l, 4) & (1 << 20) != 0 {
        let mut p = a.ler(l, 0x34) as u16 & 0xfc;
        while p >= 0x40 && n < achadas.len() {
            let v = a.ler(l, p);
            achadas[n] = (p, v as u8);
            n += 1;
            p = (v >> 8) as u16 & 0xfc;
        }
    }
    achadas.into_iter().take(n)
}

/// Capacidades da área estendida: (posição, identificador). Vazia se não há como chegar a ela.
pub fn estendidas(a: &mut (impl Acesso + ?Sized), l: Lugar) -> impl Iterator<Item = (u16, u16)> {
    let mut achadas = [(0u16, 0u16); 64];
    let (mut n, mut p) = (0, 0x100);
    while p >= 0x100 && n < achadas.len() {
        let v = a.ler(l, p);
        if v == 0 || v == u32::MAX {
            break;
        }
        achadas[n] = (p, v as u16);
        n += 1;
        p = (v >> 20) as u16 & !3;
    }
    achadas.into_iter().take(n)
}

/// Número de série do dispositivo, do byte mais alto para o mais baixo.
pub fn numero_de_serie(a: &mut (impl Acesso + ?Sized), l: Lugar) -> Option<[u8; 8]> {
    let p = estendidas(a, l).find(|c| c.1 == 3)?.0;
    Some((u64::from(a.ler(l, p + 8)) << 32 | u64::from(a.ler(l, p + 4))).to_be_bytes())
}

/// Endereço de memória da região `n` (0 a 5), já configurada pelo firmware.
pub fn regiao(a: &mut (impl Acesso + ?Sized), l: Lugar, n: u8) -> Option<u64> {
    if n > 5 {
        return None;
    }
    let n = u16::from(n);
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
