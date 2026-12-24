//! Nomes (spec R03): perguntas e respostas de DNS, RFCs 1035, 3596, 5452 e 6891.

use super::formato::{ip4, ip6, n16, n32};
use alloc::string::String;
use alloc::vec::Vec;
use core::net::IpAddr;

pub const A: u16 = 1;
pub const AAAA: u16 = 28;
const APELIDO: u16 = 5;
const DONO: u16 = 6;
const OPCOES: u16 = 41;

/// Maior resposta que aceitamos sem dividir pacotes.
const MAIOR: u16 = 1232;

/// Minúsculo, sem o ponto do fim, só se puder ser um nome.
pub fn arrumar(nome: &str) -> Option<String> {
    let n = nome.strip_suffix('.').unwrap_or(nome).to_ascii_lowercase();
    let parte = |p: &str| (1..=63).contains(&p.len()) && p.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_');
    (!n.is_empty() && n.len() <= 253 && n.split('.').all(parte)).then_some(n)
}

pub fn perguntar(id: u16, nome: &str, tipo: u16) -> Vec<u8> {
    let mut b = Vec::with_capacity(nome.len() + 30);
    b.extend(id.to_be_bytes());
    // Uma pergunta, com um registro de opções; o servidor deve procurar até achar.
    b.extend([1, 0, 0, 1, 0, 0, 0, 0, 0, 1]);
    for p in nome.split('.') {
        b.push(p.len() as u8);
        b.extend(p.as_bytes());
    }
    b.push(0);
    b.extend(tipo.to_be_bytes());
    b.extend([0, 1]);
    b.push(0);
    b.extend(OPCOES.to_be_bytes());
    b.extend(MAIOR.to_be_bytes());
    b.extend([0; 6]);
    b
}

#[derive(Debug, PartialEq, Eq)]
pub enum Resposta {
    /// Endereços e por quantos segundos valem.
    Achou(Vec<IpAddr>, u32),
    /// O nome existe, mas sem este tipo de endereço.
    Vazio(u32),
    NaoExiste(u32),
    /// Não coube: perguntar de novo por TCP.
    Cortada,
    /// Este servidor não ajuda.
    Falhou,
}

/// Lê um nome e devolve onde ele termina.
fn ler_nome(b: &[u8], mut p: usize) -> Option<(String, usize)> {
    let (mut nome, mut fim) = (String::new(), None);
    loop {
        match usize::from(*b.get(p)?) {
            0 => return Some((nome, fim.unwrap_or(p + 1))),
            n @ 1..=63 => {
                if !nome.is_empty() {
                    nome.push('.');
                }
                nome.extend(b.get(p + 1..p + 1 + n)?.iter().map(|c| char::from(c.to_ascii_lowercase())));
                if nome.len() > 512 {
                    return None;
                }
                p += 1 + n;
            }
            n @ 0xc0.. => {
                fim = fim.or(Some(p + 2));
                let alvo = (n & 0x3f) << 8 | usize::from(*b.get(p + 1)?);
                // Só para trás, então nunca dá volta.
                if alvo >= p {
                    return None;
                }
                p = alvo;
            }
            _ => return None,
        }
    }
}

/// `None` se não é a resposta desta pergunta.
pub fn responder(b: &[u8], id: u16, nome: &str, tipo: u16) -> Option<Resposta> {
    let marcas = n16(b, 2)?;
    if n16(b, 0)? != id || marcas & 0xf800 != 0x8000 || n16(b, 4)? != 1 {
        return None;
    }
    let (n, mut p) = ler_nome(b, 12)?;
    if n != nome || n16(b, p)? != tipo || n16(b, p + 2)? != 1 {
        return None;
    }
    p += 4;
    if marcas & 0x200 != 0 {
        return Some(Resposta::Cortada);
    }
    let codigo = marcas & 15;
    if codigo != 0 && codigo != 3 {
        return Some(Resposta::Falhou);
    }
    let (respostas, donos) = (n16(b, 6)?, n16(b, 8)?);
    let mut lista = Vec::new();
    for i in 0..u32::from(respostas) + u32::from(donos) {
        let Some((n, q)) = ler_nome(b, p) else { return Some(Resposta::Falhou) };
        let (Some(t), Some(ttl), Some(m)) = (n16(b, q), n32(b, q + 4), n16(b, q + 8)) else { return Some(Resposta::Falhou) };
        let q = q + 10;
        let Some(dado) = b.get(q..q + usize::from(m)) else { return Some(Resposta::Falhou) };
        lista.push((i < u32::from(respostas), n, t, ttl.min(86400), q, dado));
        p = q + dado.len();
    }
    // Segue os apelidos a partir do nome perguntado.
    let (mut atual, mut vale) = (String::from(nome), u32::MAX);
    for _ in 0..16 {
        let apelido = lista.iter().find(|r| r.0 && r.2 == APELIDO && r.1 == atual);
        let Some((_, _, _, ttl, q, _)) = apelido else { break };
        vale = vale.min(*ttl);
        let Some((n, _)) = ler_nome(b, *q) else { return Some(Resposta::Falhou) };
        atual = n;
    }
    let achados: Vec<IpAddr> = lista.iter().filter(|r| r.0 && r.2 == tipo && r.1 == atual).filter_map(|r| {
        vale = vale.min(r.3);
        match (tipo, r.5.len()) {
            (A, 4) => Some(ip4(r.5, 0)?.into()),
            (AAAA, 16) => Some(ip6(r.5, 0)?.into()),
            _ => None,
        }
    }).collect();
    if !achados.is_empty() {
        return Some(Resposta::Achou(achados, vale));
    }
    // O dono da zona diz por quanto tempo lembrar que não há.
    let nada = lista.iter().find(|r| !r.0 && r.2 == DONO && r.5.len() >= 20)
        .map_or(0, |r| r.3.min(n32(r.5, r.5.len() - 4).unwrap_or(0))).min(900);
    Some(if codigo == 3 { Resposta::NaoExiste(nada) } else { Resposta::Vazio(nada) })
}
