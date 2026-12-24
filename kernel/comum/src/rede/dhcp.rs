//! Endereço IPv4 automático (spec R03): cliente DHCP, RFCs 2131 e 2132.

use super::formato::{ip4, n16, Mac, Sorte};
use alloc::string::String;
use alloc::vec::Vec;
use core::net::Ipv4Addr;

const MAGICO: [u8; 4] = [99, 130, 83, 99];
const NENHUM: Ipv4Addr = Ipv4Addr::UNSPECIFIED;
/// Depois de tantos pedidos sem resposta, a placa ganha um endereço só da rede local.
const PEDIDOS_ATE_DESISTIR: u32 = 3;
const DE_NOVO_EM: u64 = 60_000;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Contrato {
    pub ip: Option<Ipv4Addr>,
    pub bits: u8,
    pub roteador: Option<Ipv4Addr>,
    pub dns: Vec<Ipv4Addr>,
    pub sufixo: Option<String>,
    pub mtu: Option<u16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fase {
    Parado,
    Procurando,
    Pedindo,
    Valendo,
    /// Pede mais tempo ao mesmo servidor e, mais tarde, a qualquer um.
    Renovando,
    Refazendo,
}
use Fase::*;

pub enum Novidade {
    /// Vale este contrato, novo ou renovado.
    Ganhou(Contrato),
    /// O endereço não pode mais ser usado.
    Perdeu,
    /// Ninguém respondeu: resta o endereço automático.
    Ninguem,
}

pub struct Dhcp {
    fase: Fase,
    xid: u32,
    prazo: Option<u64>,
    vezes: u32,
    inicio: u64,
    servidor: Ipv4Addr,
    contrato: Contrato,
    /// Meia-vida, sete oitavos e fim.
    datas: [u64; 3],
}

/// Um pedido a mandar: de, para e o conteúdo.
pub type Pedido = (Ipv4Addr, Ipv4Addr, Vec<u8>);

impl Dhcp {
    pub fn parado() -> Self {
        Dhcp { fase: Parado, xid: 0, prazo: None, vezes: 0, inicio: 0, servidor: NENHUM, contrato: Contrato::default(), datas: [0; 3] }
    }

    pub fn comecar(&mut self, agora: u64) {
        *self = Dhcp { fase: Procurando, prazo: Some(agora), inicio: agora, ..Self::parado() };
    }

    pub fn prazo(&self) -> Option<u64> {
        self.prazo
    }

    /// Se ainda espera por um endereço.
    pub fn esperando(&self) -> bool {
        matches!(self.fase, Procurando | Pedindo) && self.vezes <= PEDIDOS_ATE_DESISTIR
    }

    fn montar(&self, mac: &Mac, tipo: u8, agora: u64, extras: &[(u8, &[u8])]) -> Vec<u8> {
        let mut b = Vec::with_capacity(300);
        b.extend([1, 1, 6, 0]);
        b.extend(self.xid.to_be_bytes());
        b.extend((((agora - self.inicio) / 1000).min(65535) as u16).to_be_bytes());
        b.extend([0, 0]);
        // Só quem já tem o endereço o informa aqui.
        let meu = if matches!(self.fase, Renovando | Refazendo) { self.contrato.ip.unwrap_or(NENHUM) } else { NENHUM };
        b.extend(meu.octets());
        b.extend([0; 12]);
        b.extend(mac);
        b.extend([0; 10 + 64 + 128]);
        b.extend(MAGICO);
        b.extend([53, 1, tipo]);
        b.extend([61, 7, 1]);
        b.extend(mac);
        for (n, v) in extras {
            b.extend([*n, v.len() as u8]);
            b.extend(*v);
        }
        if tipo != 4 {
            // Máscara, roteador, nomes, sufixo, tamanho máximo, rotas e datas.
            b.extend([55, 9, 1, 3, 6, 15, 26, 51, 54, 58, 59]);
            b.extend([57, 2, 5, 0xdc]);
        }
        b.push(255);
        b.resize(b.len().max(300), 0);
        b
    }

    pub fn passar(&mut self, mac: &Mac, agora: u64, sorte: &mut Sorte) -> (Option<Pedido>, Option<Novidade>) {
        if self.prazo.is_none_or(|p| p > agora) {
            return (None, None);
        }
        let todos = Ipv4Addr::BROADCAST;
        // Um tanto ao acaso, para muitos computadores não pedirem juntos.
        let espera = |vezes: u32, s: &mut Sorte| (2000 << vezes.min(5)) + s.numero() % 1000;
        match self.fase {
            Parado => (None, None),
            Procurando => {
                if self.vezes == 0 {
                    self.xid = sorte.numero() as u32;
                }
                self.vezes += 1;
                let desistiu = self.vezes == PEDIDOS_ATE_DESISTIR + 1;
                let depois = if self.vezes > PEDIDOS_ATE_DESISTIR { DE_NOVO_EM } else { espera(self.vezes - 1, sorte) };
                self.prazo = Some(agora + depois);
                (Some((NENHUM, todos, self.montar(mac, 1, agora, &[]))), desistiu.then_some(Novidade::Ninguem))
            }
            Pedindo => {
                self.vezes += 1;
                if self.vezes > 4 {
                    self.comecar(agora);
                    return self.passar(mac, agora, sorte);
                }
                self.prazo = Some(agora + espera(self.vezes - 1, sorte));
                let ip = self.contrato.ip.unwrap_or(NENHUM).octets();
                (Some((NENHUM, todos, self.montar(mac, 3, agora, &[(50, &ip), (54, &self.servidor.octets())]))), None)
            }
            Valendo | Renovando | Refazendo => {
                let [meia, quase, fim] = self.datas;
                if agora >= fim {
                    self.comecar(agora);
                    return (self.passar(mac, agora, sorte).0, Some(Novidade::Perdeu));
                }
                if self.fase == Valendo {
                    (self.xid, self.inicio) = (sorte.numero() as u32, agora);
                }
                let proxima = if agora >= quase { self.fase = Refazendo; fim } else { self.fase = Renovando; quase.max(meia) };
                self.prazo = Some((agora + ((proxima - agora) / 2).max(60_000)).min(proxima));
                let para = if self.fase == Renovando { self.servidor } else { todos };
                let de = self.contrato.ip.unwrap_or(NENHUM);
                (Some((de, para, self.montar(mac, 3, agora, &[]))), None)
            }
        }
    }

    /// O endereço que veio já é de outro: avisa o servidor e recomeça mais tarde.
    pub fn conflito(&mut self, mac: &Mac, agora: u64) -> Option<Pedido> {
        let ip = self.contrato.ip?.octets();
        self.fase = Pedindo;
        let p = (NENHUM, Ipv4Addr::BROADCAST, self.montar(mac, 4, agora, &[(50, &ip), (54, &self.servidor.octets())]));
        self.comecar(agora);
        self.prazo = Some(agora + 10_000);
        Some(p)
    }

    pub fn chegou(&mut self, b: &[u8], mac: &Mac, agora: u64) -> Option<Novidade> {
        if b.len() < 240 || b[0] != 2 || b[4..8] != self.xid.to_be_bytes() || b[28..34] != *mac || b[236..240] != MAGICO {
            return None;
        }
        let mut c = Contrato { ip: Some(ip4(b, 16)?).filter(|i| !i.is_unspecified() && !i.is_multicast() && !i.is_broadcast()), ..Default::default() };
        let (mut tipo, mut servidor, mut tempo, mut t1, mut t2, mut mascara) = (0, None, None, None, None, None);
        let segundos = |v: &[u8]| v.first_chunk().map(|v| u64::from(u32::from_be_bytes(*v)));
        let mut o = &b[240..];
        while let [n, resto @ ..] = o {
            if *n == 0 {
                o = resto;
                continue;
            }
            if *n == 255 {
                break;
            }
            let [m, resto @ ..] = resto else { break };
            let Some(v) = resto.get(..usize::from(*m)) else { break };
            match n {
                1 => mascara = ip4(v, 0),
                3 => c.roteador = ip4(v, 0),
                6 => c.dns = v.as_chunks::<4>().0.iter().map(|i| Ipv4Addr::from(*i)).take(4).collect(),
                15 => c.sufixo = core::str::from_utf8(v).ok().map(|t| t.trim_end_matches('\0').into()).filter(|t: &String| !t.is_empty()),
                26 => c.mtu = n16(v, 0).filter(|m| *m >= 576),
                51 => tempo = segundos(v),
                53 => tipo = *v.first()?,
                54 => servidor = ip4(v, 0),
                58 => t1 = segundos(v),
                59 => t2 = segundos(v),
                _ => {}
            }
            o = &resto[usize::from(*m)..];
        }
        c.bits = match mascara.map(u32::from) {
            Some(m) if m.leading_ones() + m.trailing_zeros() == 32 => m.leading_ones() as u8,
            Some(_) => return None,
            // Sem máscara, vale a classe do endereço.
            None => match c.ip.map_or(0, |i| i.octets()[0]) {
                0..=127 => 8,
                128..=191 => 16,
                _ => 24,
            },
        };
        match (self.fase, tipo) {
            (Procurando, 2) => {
                c.ip?;
                self.servidor = servidor?;
                self.contrato = c;
                (self.fase, self.vezes, self.prazo) = (Pedindo, 0, Some(agora));
                None
            }
            (Pedindo | Renovando | Refazendo, 5) => {
                if self.fase == Pedindo && servidor.is_some_and(|s| s != self.servidor) {
                    return None;
                }
                c.ip?;
                self.servidor = servidor.unwrap_or(self.servidor);
                let tempo = tempo.unwrap_or(3600).max(60);
                let t2 = t2.filter(|t| *t < tempo).unwrap_or(tempo * 7 / 8);
                let t1 = t1.filter(|t| *t < t2).unwrap_or(tempo / 2);
                self.datas = [t1, t2, tempo].map(|t| agora + t * 1000);
                self.fase = Valendo;
                self.prazo = Some(self.datas[0]);
                // Sem fim: ninguém precisa renovar.
                if tempo == u64::from(u32::MAX) {
                    (self.datas, self.prazo) = ([u64::MAX; 3], None);
                }
                self.contrato = c.clone();
                Some(Novidade::Ganhou(c))
            }
            (Pedindo | Renovando | Refazendo, 6) => {
                if self.fase == Pedindo && servidor.is_some_and(|s| s != self.servidor) {
                    return None;
                }
                let tinha = self.fase != Pedindo;
                self.comecar(agora);
                self.prazo = Some(agora + 1000);
                tinha.then_some(Novidade::Perdeu)
            }
            _ => None,
        }
    }
}
