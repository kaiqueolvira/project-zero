//! Cria volumes FAT32 e exFAT vazios (spec D05). O disco dado já deve estar zerado.

use crate::cache::{Disco, FalhaDeDisco};
use crate::volume::Formato;
use alloc::vec;
use alloc::vec::Vec;

fn por(b: &mut [u8], i: usize, v: &[u8]) {
    b[i..i + v.len()].copy_from_slice(v);
}

/// `setores` do disco e `por_grupo` setores em cada grupo, uma potência de dois.
pub fn formatar<D: Disco>(d: &mut D, formato: Formato, por_grupo: u32) -> Result<(), FalhaDeDisco> {
    formatar_em(d, formato, por_grupo, 1)
}

/// O mesmo, para um disco que se diz de setores de `k` vezes 512 bytes, até 4096. As medidas
/// pedidas continuam em setores de 512.
pub fn formatar_em<D: Disco>(d: &mut D, formato: Formato, por_grupo: u32, k: u32) -> Result<(), FalhaDeDisco> {
    let setores = d.setores();
    if !matches!(k, 1 | 2 | 4 | 8) || por_grupo < k || !setores.is_multiple_of(k.into()) || !por_grupo.is_power_of_two() || por_grupo > 128 || setores < 65_536 {
        return Err(FalhaDeDisco);
    }
    match formato {
        Formato::Fat32 => fat32(d, setores as u32, por_grupo, k),
        Formato::ExFat => exfat(d, setores, por_grupo, k),
        Formato::Ntfs => Err(FalhaDeDisco),
    }?;
    d.barreira()
}

fn fat32<D: Disco>(d: &mut D, setores: u32, por_grupo: u32, k: u32) -> Result<(), FalhaDeDisco> {
    let reservados = 32 * k;
    // A tabela descreve um pouco mais do que existe; nunca menos.
    let tabela = ((setores - reservados) / por_grupo + 2).div_ceil(128).next_multiple_of(k);
    let grupos = (setores - reservados - 2 * tabela) / por_grupo;
    if grupos < 65_525 {
        return Err(FalhaDeDisco);
    }
    let mut b = vec![0; 512];
    por(&mut b, 0, b"\xeb\x58\x90BASCULA ");
    por(&mut b, 11, &(512 * k as u16).to_le_bytes());
    b[13] = (por_grupo / k) as u8;
    por(&mut b, 14, &((reservados / k) as u16).to_le_bytes());
    (b[16], b[21]) = (2, 0xf8);
    por(&mut b, 24, &[63, 0, 255, 0]);
    por(&mut b, 32, &(setores / k).to_le_bytes());
    por(&mut b, 36, &(tabela / k).to_le_bytes());
    por(&mut b, 44, &2u32.to_le_bytes());
    por(&mut b, 48, &[1, 0, 6, 0]);
    (b[64], b[66]) = (0x80, 0x29);
    por(&mut b, 67, b"\x23\x12\x26\x20NO NAME    FAT32   \x55\xaa"[..23].as_ref());
    por(&mut b, 510, &[0x55, 0xaa]);
    let mut r = vec![0; 512];
    por(&mut r, 0, b"RRaA");
    por(&mut r, 484, b"rrAa");
    por(&mut r, 488, &(grupos - 1).to_le_bytes());
    por(&mut r, 492, &3u32.to_le_bytes());
    por(&mut r, 510, &[0x55, 0xaa]);
    for copia in [0, 6] {
        d.gravar(copia * u64::from(k), &b)?;
        d.gravar((copia + 1) * u64::from(k), &r)?;
    }
    let mut t = vec![0; 512];
    for (i, v) in [0x0fff_fff8u32, 0x0fff_ffff, 0x0fff_ffff].into_iter().enumerate() {
        por(&mut t, i * 4, &v.to_le_bytes());
    }
    d.gravar(reservados.into(), &t)?;
    d.gravar((reservados + tabela).into(), &t)
}

fn exfat<D: Disco>(d: &mut D, setores: u64, por_grupo: u32, k: u32) -> Result<(), FalhaDeDisco> {
    // Antes da tabela vão os doze setores do começo e a cópia deles.
    let inicio = (24 * k).max(128);
    let tabela = (((setores - u64::from(inicio)) / u64::from(por_grupo)) as u32 + 2).div_ceil(128).next_multiple_of(k);
    let dados = (inicio + tabela).next_multiple_of(por_grupo);
    let grupos = ((setores - u64::from(dados)) / u64::from(por_grupo)) as u32;
    let bytes = por_grupo as usize * 512;
    // Maiúsculas de todas as letras que têm uma só, com os trechos que não mudam resumidos.
    let maiuscula = |c: u16| {
        let mut m = char::from_u32(c.into())?.to_uppercase();
        match (m.next(), m.next()) {
            (Some(m), None) => u16::try_from(u32::from(m)).ok(),
            _ => None,
        }
    };
    let mut letras: Vec<u16> = Vec::new();
    let mut iguais = 0u16;
    for c in 0..=u16::MAX {
        let m = maiuscula(c).unwrap_or(c);
        if m == c && c != u16::MAX {
            iguais += 1;
            continue;
        }
        if iguais > 0 {
            letras.extend([0xffff, iguais]);
        }
        iguais = 0;
        if c != u16::MAX {
            letras.push(m);
        }
    }
    // A última letra, 0xffff, também não muda.
    letras.extend([0xffff, 1]);
    let letras: Vec<u8> = letras.iter().flat_map(|c| c.to_le_bytes()).collect();
    let soma = letras.iter().fold(0u32, |s, x| s.rotate_right(1).wrapping_add((*x).into()));

    let tamanho_mapa = grupos.div_ceil(8);
    let partes = [tamanho_mapa as usize, letras.len(), 1].map(|n| n.div_ceil(bytes) as u32);
    let primeiros = [2, 2 + partes[0], 2 + partes[0] + partes[1]];
    let usados = partes.iter().sum::<u32>();
    if usados + 1 > grupos {
        return Err(FalhaDeDisco);
    }
    let posicao = |g: u32| u64::from(dados) + u64::from(g - 2) * u64::from(por_grupo);

    let mut t = vec![0; ((usados + 2) as usize * 4).next_multiple_of(512)];
    por(&mut t, 0, &0xffff_fff8u32.to_le_bytes());
    por(&mut t, 4, &u32::MAX.to_le_bytes());
    for (primeiro, n) in primeiros.into_iter().zip(partes) {
        for g in primeiro..primeiro + n {
            let v = if g + 1 == primeiro + n { u32::MAX } else { g + 1 };
            por(&mut t, g as usize * 4, &v.to_le_bytes());
        }
    }
    d.gravar(inicio.into(), &t)?;
    let mut mapa = vec![0; (tamanho_mapa as usize).next_multiple_of(512)];
    (0..usados).for_each(|i| mapa[i as usize / 8] |= 1 << (i % 8));
    d.gravar(posicao(primeiros[0]), &mapa)?;
    let n = letras.len();
    let mut letras = letras;
    letras.resize(n.next_multiple_of(512), 0);
    d.gravar(posicao(primeiros[1]), &letras)?;
    let mut raiz = vec![0; 512];
    raiz[0] = 0x81;
    por(&mut raiz, 20, &primeiros[0].to_le_bytes());
    por(&mut raiz, 24, &u64::from(tamanho_mapa).to_le_bytes());
    raiz[32] = 0x82;
    por(&mut raiz, 36, &soma.to_le_bytes());
    por(&mut raiz, 52, &primeiros[1].to_le_bytes());
    por(&mut raiz, 56, &(n as u64).to_le_bytes());
    d.gravar(posicao(primeiros[2]), &raiz)?;

    let setor = 512 * k as usize;
    let mut boot = vec![0; 12 * setor];
    por(&mut boot, 0, b"\xeb\x76\x90EXFAT   ");
    por(&mut boot, 72, &(setores / u64::from(k)).to_le_bytes());
    for (i, v) in [inicio / k, tabela / k, dados / k, grupos, primeiros[2], 0x2026_1223].into_iter().enumerate() {
        por(&mut boot, 80 + i * 4, &v.to_le_bytes());
    }
    por(&mut boot, 104, &[0, 1]);
    por(&mut boot, 108, &[9 + k.trailing_zeros() as u8, (por_grupo / k).trailing_zeros() as u8, 1, 0x80, 0xff]);
    // O primeiro setor tem a marca no byte 510; os outros, no fim.
    por(&mut boot, 510, &[0x55, 0xaa]);
    for s in 1..9 {
        por(&mut boot, (s + 1) * setor - 2, &[0x55, 0xaa]);
    }
    let bytes = boot[..11 * setor].iter().enumerate().filter(|(i, _)| !matches!(i, 106 | 107 | 112));
    let soma = bytes.fold(0u32, |s, (_, x)| s.rotate_right(1).wrapping_add((*x).into()));
    boot[11 * setor..].chunks_mut(4).for_each(|x| x.copy_from_slice(&soma.to_le_bytes()));
    d.gravar(12 * u64::from(k), &boot)?;
    d.gravar(0, &boot)
}
