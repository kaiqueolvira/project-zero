//! Placas de rede Intel 8254x e 82574 (spec R01), pelo manual público delas.

use crate::dispositivo::{Registros, Resultado, Troca};
use crate::interrupcoes::VETOR_REDE;
use crate::memoria::mapear_dispositivo;
use crate::pci::{self, Lugar, Portas};
use crate::relogio;
use alloc::vec::Vec;
use basculante_comum::rede::formato::Mac;
use core::sync::atomic::{fence, Ordering::SeqCst};

const CONTROLE: u64 = 0;
const ESTADO: u64 = 8;
const CAUSAS: u64 = 0xc0;
const AVISAR: u64 = 0xd0;
const NAO_AVISAR: u64 = 0xd8;
const CHEGADA: u64 = 0x100;
const SAIDA: u64 = 0x400;
const INTERVALO: u64 = 0x410;
const ANEL_CHEGADA: u64 = 0x2800;
const ANEL_SAIDA: u64 = 0x3800;
const GRUPOS: u64 = 0x5200;
const ENDERECO: u64 = 0x5400;
// Dentro de cada anel: tamanho, primeiro e último.
const TAMANHO: u64 = 8;
const PRIMEIRO: u64 = 0x10;
const ULTIMO: u64 = 0x18;

const ITENS: usize = 64;
const CADA: usize = 2048;
const PRONTO: u8 = 1;

pub struct Intel {
    r: Registros,
    pub mac: Mac,
    chegada: Troca,
    saida: Troca,
    quadros: Troca,
    mandados: Troca,
    lido: usize,
    proximo: usize,
    /// Se a placa avisa quando algo chega.
    pub avisa: bool,
}

/// Modelos com os mesmos registradores.
pub fn serve(modelo: u16) -> bool {
    matches!(modelo, 0x100e | 0x100f | 0x10d3)
}

impl Intel {
    pub fn abrir(l: Lugar, modelo: u16) -> Resultado<Self> {
        pci::ligar(l);
        let base = pci::regiao(&mut Portas, l, 0).ok_or("placa sem registradores")?;
        let r = Registros(mapear_dispositivo(base, 0x2_0000).map_err(|_| "não mapeou a placa")?);
        r.gravar(NAO_AVISAR, u32::MAX);
        r.gravar(CONTROLE, r.ler::<u32>(CONTROLE) | 1 << 26);
        // O manual pede um microssegundo antes de ler de novo.
        relogio::aguardar(2, || false);
        if !relogio::aguardar(1000, || r.ler::<u32>(CONTROLE) & 1 << 26 == 0) {
            return Err("a placa não reiniciou");
        }
        relogio::aguardar(10, || false);
        r.gravar(NAO_AVISAR, u32::MAX);
        r.ler::<u32>(CAUSAS);
        // Liga o cabo e deixa a placa combinar a velocidade.
        r.gravar(CONTROLE, r.ler::<u32>(CONTROLE) & !(1 << 3 | 1 << 7 | 1 << 31) | 1 << 6 | 1 << 5);
        let (a, b) = (r.ler::<u32>(ENDERECO), r.ler::<u32>(ENDERECO + 4));
        let [m0, m1, m2, m3] = a.to_le_bytes();
        let [m4, m5, ..] = b.to_le_bytes();
        let mac = [m0, m1, m2, m3, m4, m5];
        if b & 1 << 31 == 0 || mac == [0; 6] || m0 & 1 != 0 {
            return Err("a placa não tem endereço");
        }
        (0..128).for_each(|i| r.gravar(GRUPOS + i * 4, 0u32));
        let aneis = [Troca::nova(ITENS * 16)?, Troca::nova(ITENS * 16)?];
        let memorias = [Troca::nova(ITENS * CADA)?, Troca::nova(ITENS * CADA)?];
        for (a, m) in aneis.iter().zip(&memorias) {
            (0..ITENS).for_each(|i| a.gravar(i * 16, m.fisico + (i * CADA) as u64));
        }
        for (onde, a) in [ANEL_CHEGADA, ANEL_SAIDA].into_iter().zip(&aneis) {
            r.gravar64(onde, a.fisico);
            r.gravar(onde + TAMANHO, (ITENS * 16) as u32);
            r.gravar(onde + PRIMEIRO, 0u32);
            r.gravar(onde + ULTIMO, 0u32);
        }
        if modelo == 0x10d3 {
            // O manual da 82574 manda manter este bit ligado.
            r.gravar(ANEL_SAIDA + 0x28, r.ler::<u32>(ANEL_SAIDA + 0x28) | 1 << 22);
        }
        r.gravar(INTERVALO, 0x0060_200au32);
        // Liga, completa os quadros curtos, e tenta de novo como o manual recomenda.
        r.gravar(SAIDA, 1u32 << 1 | 1 << 3 | 0xf << 4 | 0x40 << 12);
        // Liga, aceita os de todos e os de grupos, e tira a soma do fim.
        r.gravar(CHEGADA, 1u32 << 1 | 1 << 4 | 1 << 15 | 1 << 26);
        fence(SeqCst);
        r.gravar(ANEL_CHEGADA + ULTIMO, ITENS as u32 - 1);
        let avisa = pci::ligar_msi(l, VETOR_REDE).is_ok();
        if avisa {
            // Chegou, chegou demais, poucas vagas e mudança do cabo.
            r.gravar(AVISAR, 1u32 << 7 | 1 << 6 | 1 << 4 | 1 << 2);
        }
        let ([chegada, saida], [quadros, mandados]) = (aneis, memorias);
        Ok(Intel { r, mac, chegada, saida, quadros, mandados, lido: 0, proximo: 0, avisa })
    }

    pub fn cabo(&self) -> bool {
        self.r.ler::<u32>(ESTADO) & 2 != 0
    }

    /// Ler as causas as confirma.
    pub fn confirmar(&self) {
        self.r.ler::<u32>(CAUSAS);
    }

    pub fn receber(&mut self) -> Option<Vec<u8>> {
        loop {
            let d = self.lido * 16;
            let estado: u8 = self.chegada.ler(d + 12);
            if estado & PRONTO == 0 {
                return None;
            }
            fence(SeqCst);
            let n = usize::from(self.chegada.ler::<u16>(d + 8)).min(CADA);
            // Inteiro em uma vaga só e sem erros.
            let certo = estado & 2 != 0 && self.chegada.ler::<u8>(d + 13) & 0x97 == 0;
            let b = certo.then(|| self.quadros.copiar(self.lido * CADA, n));
            self.chegada.gravar(d + 12, 0u8);
            fence(SeqCst);
            self.r.gravar(ANEL_CHEGADA + ULTIMO, self.lido as u32);
            self.lido = (self.lido + 1) % ITENS;
            if b.is_some() {
                return b;
            }
        }
    }

    /// `false` se não há vaga agora.
    pub fn mandar(&mut self, b: &[u8]) -> bool {
        let i = self.proximo;
        let seguinte = (i + 1) % ITENS;
        // Uma vaga fica sempre livre: anel cheio e vazio seriam iguais para a placa.
        if seguinte == self.r.ler::<u32>(ANEL_SAIDA + PRIMEIRO) as usize {
            return false;
        }
        if b.len() > CADA {
            return true;
        }
        self.mandados.por(i * CADA, b);
        self.saida.gravar(i * 16 + 8, b.len() as u16);
        // Quadro inteiro, com a soma feita pela placa.
        self.saida.gravar(i * 16 + 10, 0u8);
        self.saida.gravar(i * 16 + 11, 1u8 | 2 | 8);
        self.saida.gravar(i * 16 + 12, 0u32);
        fence(SeqCst);
        self.proximo = seguinte;
        self.r.gravar(ANEL_SAIDA + ULTIMO, seguinte as u32);
        true
    }
}
