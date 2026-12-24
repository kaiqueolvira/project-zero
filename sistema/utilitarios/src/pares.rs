//! Os pares de arquivos do `comp` e do `fc`: o segundo nome pode ter `*` e `?`, que tomam letras do
//! primeiro. Requisitos em `specs/U06/SPEC.md`, R71 a R74.

use crate::texto::codificar;
use crate::*;
use alloc::string::String;

const ESTRELA: u16 = 42;
const UMA: u16 = 63;
const PONTO: u16 = 46;

/// Onde começa o último trecho do caminho.
pub fn ultimo(t: &[u16]) -> usize {
    let n = t.iter().rposition(|c| matches!(c, 58 | 92));
    n.map_or(0, |n| n + 1)
}

pub fn tem_coringa(t: &[u16]) -> bool {
    t.iter().any(|&c| c == ESTRELA || c == UMA)
}

pub fn pasta(t: &[u16]) -> bool {
    // SAFETY: o nome termina em zero.
    let a = unsafe { GetFileAttributesW(com_zero(t).as_ptr()) };
    a != u32::MAX && a & PASTA != 0
}

/// É um aparelho, como `nul`.
pub fn aparelho(t: &[u16]) -> bool {
    completo(t).starts_with(&[92, 92, 46, 92])
}

/// O conteúdo de um arquivo do disco; aparelhos como `nul` não valem.
pub fn conteudo(nome: &[u16]) -> Option<Vec<u8>> {
    const DO_DISCO: u32 = 1;
    let h = abrir(nome).ok()?;
    // SAFETY: aberto por nós.
    let tudo = (unsafe { GetFileType(h) } == DO_DISCO).then(|| ler_tudo(h));
    // SAFETY: aberto por nós.
    unsafe { CloseHandle(h) };
    tudo
}

/// Os arquivos, sem as pastas, na ordem do disco.
pub fn arquivos(modelo: &[u16]) -> Vec<Vec<u16>> {
    let mut v = Vec::new();
    listar(modelo, |a| {
        if a.atributos & PASTA == 0 {
            v.push(a.nome().to_vec())
        }
    });
    v
}

fn encher(de: &[u16], modelo: &[u16], para: &mut Vec<u16>) -> Option<()> {
    for (i, &c) in modelo.iter().enumerate() {
        match c {
            ESTRELA => {
                para.extend_from_slice(de.get(i..)?);
                break;
            }
            UMA => para.push(*de.get(i)?),
            _ => para.push(c),
        }
    }
    Some(())
}

/// Troca os coringas do modelo pelas letras do nome que estão no mesmo lugar; `None` se faltam.
pub fn encaixar(nome: &[u16], modelo: &[u16]) -> Option<Vec<u16>> {
    if !tem_coringa(modelo) {
        return Some(modelo.to_vec());
    }
    let n = ultimo(modelo);
    let mut r = modelo[..n].to_vec();
    let modelo = &modelo[n..];
    let (base, fim) = match nome.iter().rposition(|&c| c == PONTO) {
        Some(n) => (&nome[..n], &nome[n + 1..]),
        None => (nome, &[][..]),
    };
    let ponto = modelo.iter().rposition(|&c| c == PONTO);
    encher(base, &modelo[..ponto.unwrap_or(modelo.len())], &mut r)?;
    let modelo_fim = match ponto {
        None if !modelo.contains(&ESTRELA) => return Some(r),
        Some(n) => &modelo[n + 1..],
        None => &[ESTRELA],
    };
    r.push(PONTO);
    encher(fim, modelo_fim, &mut r)?;
    Some(r)
}

/// O que se diz quando `encaixar` não consegue.
pub fn sem_encaixe(primeiro: &[u16], modelo: &[u16]) -> Vec<u16> {
    let mut t = primeiro.to_vec();
    t.extend([32; 6]);
    t.extend_from_slice(modelo);
    t.extend(
        fala(
            "\r\nFaltam letras no primeiro nome para completar\r\nos coringas do segundo\r\n\r\n",
            "\r\nThe first name has too few letters to fill\r\nthe wildcards of the second\r\n\r\n",
        )
        .encode_utf16(),
    );
    t
}

/// Um canal de saída que recebe letras.
pub struct Escrita {
    pub s: Saida,
    pub pagina: u32,
}
impl Escrita {
    pub fn letras(&mut self, t: &[u16]) {
        self.s.por(&codificar(self.pagina, t))
    }
    pub fn texto(&mut self, t: &str) {
        let t: Vec<u16> = t.encode_utf16().collect();
        self.letras(&t)
    }
}

/// `1A`, com pelo menos `casas` algarismos.
pub fn hexa(n: u64, casas: usize) -> String {
    alloc::format!("{n:0casas$X}")
}
