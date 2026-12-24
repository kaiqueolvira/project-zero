//! Peças dos pacotes: somas, cabeçalhos e números sorteados.

use alloc::vec::Vec;
use core::net::{IpAddr, Ipv4Addr, Ipv6Addr};

pub type Mac = [u8; 6];
pub const TODOS: Mac = [0xff; 6];

pub const ICMP: u8 = 1;
pub const TCP: u8 = 6;
pub const UDP: u8 = 17;
pub const PEDACO: u8 = 44;
pub const ICMP6: u8 = 58;

pub fn n16(b: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_be_bytes(*b.get(i..)?.first_chunk()?))
}
pub fn n32(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_be_bytes(*b.get(i..)?.first_chunk()?))
}
pub fn ip4(b: &[u8], i: usize) -> Option<Ipv4Addr> {
    Some(Ipv4Addr::from(*b.get(i..)?.first_chunk::<4>()?))
}
pub fn ip6(b: &[u8], i: usize) -> Option<Ipv6Addr> {
    Some(Ipv6Addr::from(*b.get(i..)?.first_chunk::<16>()?))
}
pub fn bytes(ip: &IpAddr) -> Vec<u8> {
    match ip {
        IpAddr::V4(i) => i.octets().to_vec(),
        IpAddr::V6(i) => i.octets().to_vec(),
    }
}

/// Soma em complemento de um, de 16 em 16 bits, ainda sem inverter.
fn somar(mut s: u64, b: &[u8]) -> u64 {
    let (pares, resto) = b.as_chunks::<2>();
    s += pares.iter().map(|p| u64::from(u16::from_be_bytes(*p))).sum::<u64>();
    s + resto.first().map_or(0, |x| u64::from(*x) << 8)
}
fn fechar(mut s: u64) -> u16 {
    while s > 0xffff {
        s = (s & 0xffff) + (s >> 16);
    }
    !(s as u16)
}

/// Zero quando `b` já contém a soma certa.
pub fn soma(b: &[u8]) -> u16 {
    fechar(somar(0, b))
}

/// A soma de TCP, UDP e ICMPv6, que também cobre os endereços.
pub fn soma_com_enderecos(de: &IpAddr, para: &IpAddr, tipo: u8, b: &[u8]) -> u16 {
    let s = somar(0, &bytes(de)) + somar(0, &bytes(para)) + u64::from(tipo) + b.len() as u64;
    fechar(somar(s, b))
}

/// Um pacote IP já conferido.
pub struct Pacote<'a> {
    pub de: IpAddr,
    pub para: IpAddr,
    pub tipo: u8,
    pub saltos: u8,
    pub dados: &'a [u8],
    /// Pedaço de um pacote maior: número, posição e se há mais.
    pub pedaco: Option<(u32, usize, bool)>,
}

pub fn abrir_v4(b: &[u8]) -> Option<Pacote<'_>> {
    let cabecalho = usize::from(b.first()? & 15) * 4;
    let total = usize::from(n16(b, 2)?);
    if b[0] >> 4 != 4 || cabecalho < 20 || total < cabecalho || total > b.len() || soma(&b[..cabecalho]) != 0 {
        return None;
    }
    let p = n16(b, 6)?;
    let (mais, posicao) = (p & 0x2000 != 0, usize::from(p & 0x1fff) * 8);
    Some(Pacote {
        de: ip4(b, 12)?.into(), para: ip4(b, 16)?.into(), tipo: b[9], saltos: b[8], dados: &b[cabecalho..total],
        pedaco: (mais || posicao > 0).then_some((n16(b, 4)?.into(), posicao, mais)),
    })
}

pub fn abrir_v6(b: &[u8]) -> Option<Pacote<'_>> {
    let total = 40 + usize::from(n16(b, 4)?);
    if b[0] >> 4 != 6 || total > b.len() {
        return None;
    }
    let (mut tipo, mut p, mut pedaco) = (b[6], 40, None);
    let b = &b[..total];
    // Cabeçalhos no caminho: salto a salto, rotas e opções do destino.
    for _ in 0..8 {
        match tipo {
            0 | 43 | 60 => {
                // Uma rota que ainda teria paradas não é para nós.
                if tipo == 43 && *b.get(p + 3)? != 0 {
                    return None;
                }
                tipo = *b.get(p)?;
                p += 8 + usize::from(*b.get(p + 1)?) * 8;
            }
            PEDACO if pedaco.is_none() => {
                let q = n16(b, p + 2)?;
                pedaco = Some((n32(b, p + 4)?, usize::from(q & !7), q & 1 != 0));
                tipo = b[p];
                p += 8;
                break;
            }
            _ => break,
        }
    }
    let inteiro = matches!(pedaco, Some((_, 0, false)));
    Some(Pacote {
        de: ip6(b, 8)?.into(), para: ip6(b, 24)?.into(), tipo, saltos: b[7], dados: b.get(p..)?,
        pedaco: pedaco.filter(|_| !inteiro),
    })
}

/// Monta um pacote IP. `pedaco`: número, posição e se há mais.
pub fn fazer_ip(de: &IpAddr, para: &IpAddr, tipo: u8, saltos: u8, numero: u16, pedaco: Option<(u32, usize, bool)>, dados: &[u8]) -> Vec<u8> {
    let mut b = Vec::with_capacity(48 + dados.len());
    match (de, para) {
        (IpAddr::V4(de), IpAddr::V4(para)) => {
            // Só o UDP e o ICMP podem ser divididos no caminho; o TCP descobre o tamanho certo.
            let marca = match pedaco {
                Some((_, p, mais)) => (p / 8) as u16 | u16::from(mais) << 13,
                None if tipo == TCP => 0x4000,
                None => 0,
            };
            b.extend([0x45, 0]);
            b.extend((20 + dados.len() as u16).to_be_bytes());
            b.extend(numero.to_be_bytes());
            b.extend(marca.to_be_bytes());
            b.extend([saltos, tipo, 0, 0]);
            b.extend(de.octets());
            b.extend(para.octets());
            let s = soma(&b);
            b[10..12].copy_from_slice(&s.to_be_bytes());
        }
        (IpAddr::V6(de), IpAddr::V6(para)) => {
            let extra = if pedaco.is_some() { 8 } else { 0 };
            b.extend([0x60, 0, 0, 0]);
            b.extend((extra + dados.len() as u16).to_be_bytes());
            b.extend([if pedaco.is_some() { PEDACO } else { tipo }, saltos]);
            b.extend(de.octets());
            b.extend(para.octets());
            if let Some((n, p, mais)) = pedaco {
                b.extend([tipo, 0]);
                b.extend((p as u16 | u16::from(mais)).to_be_bytes());
                b.extend(n.to_be_bytes());
            }
        }
        _ => unreachable!("endereços de famílias diferentes"),
    }
    b.extend(dados);
    b
}

/// Números que quem está de fora não adivinha, a partir de uma semente secreta (SipHash-2-4).
pub struct Sorte {
    chave: [u64; 2],
    vez: u64,
}

impl Sorte {
    pub fn nova(chave: [u64; 2]) -> Self {
        Sorte { chave, vez: 0 }
    }

    /// Sempre o mesmo para os mesmos bytes, enquanto o computador estiver ligado.
    pub fn resumo(&self, b: &[u8]) -> u64 {
        let [a, c] = self.chave;
        let mut v = [a ^ 0x736f_6d65_7073_6575, c ^ 0x646f_7261_6e64_6f6d, a ^ 0x6c79_6765_6e65_7261, c ^ 0x7465_6462_7974_6573];
        let volta = |v: &mut [u64; 4]| {
            v[0] = v[0].wrapping_add(v[1]);
            v[1] = v[1].rotate_left(13) ^ v[0];
            v[0] = v[0].rotate_left(32);
            v[2] = v[2].wrapping_add(v[3]);
            v[3] = v[3].rotate_left(16) ^ v[2];
            v[0] = v[0].wrapping_add(v[3]);
            v[3] = v[3].rotate_left(21) ^ v[0];
            v[2] = v[2].wrapping_add(v[1]);
            v[1] = v[1].rotate_left(17) ^ v[2];
            v[2] = v[2].rotate_left(32);
        };
        let (partes, resto) = b.as_chunks::<8>();
        let mut fim = [0; 8];
        fim[..resto.len()].copy_from_slice(resto);
        fim[7] = b.len() as u8;
        for m in partes.iter().chain([&fim]).map(|p| u64::from_le_bytes(*p)) {
            v[3] ^= m;
            volta(&mut v);
            volta(&mut v);
            v[0] ^= m;
        }
        v[2] ^= 0xff;
        (0..4).for_each(|_| volta(&mut v));
        v[0] ^ v[1] ^ v[2] ^ v[3]
    }

    pub fn numero(&mut self) -> u64 {
        self.vez += 1;
        self.resumo(&self.vez.to_le_bytes())
    }
}
