//! Discos de qualquer tipo, vistos do mesmo jeito (spec D03), com limite de tempo. Os virtio aceitam
//! vários pedidos ao mesmo tempo (spec D02); os outros, um por vez.
//!
//! Só recebe gravações um disco que comece com uma marca nossa ou que seja, inteiro, um volume
//! FAT32 ou exFAT sem partições. Os outros são apenas lidos. Discos USB podem ter partições: a
//! pessoa os liga para serem usados.

use crate::ahci::Porta;
use crate::celula::Celula;
use crate::dispositivo::{Resultado, Troca};
use crate::nvme::Nvme;
use crate::usb::Pendrive;
use crate::virtio::Bloco;
use crate::{cpu, diga, processos, relogio, troca};
pub use basculante_comum::discos::Pedido;
use basculante_comum::estado::Id;
use basculante_comum::usb::particao;
use basculante_comum::PAGINA;
use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};

const SETOR: usize = 512;

static INTERRUPCOES: AtomicU32 = AtomicU32::new(0);

/// O maior número de pedidos que já esteve em um disco ao mesmo tempo.
static MAIS_JUNTOS: AtomicUsize = AtomicUsize::new(0);

pub fn mais_juntos() -> usize {
    MAIS_JUNTOS.load(Relaxed)
}

pub fn interrupcao() {
    INTERRUPCOES.fetch_add(1, Relaxed);
}

pub enum Meio {
    Virtio(Bloco),
    Nvme(Nvme),
    Sata(Porta),
    Usb(Pendrive),
}

pub struct Disco {
    meio: Meio,
    m: Troca,
    /// Onde o volume começa; zero se ele é o disco todo.
    comeco: u64,
    pub setores: u64,
    /// Guarda dados em memória própria até receber `Pedido::Guardar`.
    pub adia: bool,
    /// Passou do limite sem responder. Ainda pode mexer na memória do pedido, então não é mais usado.
    perdido: bool,
}

impl Disco {
    pub fn novo(meio: Meio, setores: u64, adia: bool) -> Resultado<Self> {
        Ok(Disco { meio, m: Troca::nova(PAGINA as usize)?, comeco: 0, setores, adia, perdido: false })
    }

    /// Só para um disco retirado, que não escreve mais na memória.
    pub fn devolver(self) {
        if !self.perdido {
            self.m.devolver();
        }
    }

    /// Acha o volume de um disco removível, com ou sem tabela de partições. Daqui em diante o
    /// disco é só aquela parte.
    pub fn achar_volume(&mut self, sinal: Id) -> Resultado<bool> {
        if let Meio::Usb(d) = &mut self.meio {
            d.sinal = sinal;
        }
        let (onde, bytes) = (self.m.fisico, SETOR as u32);
        self.pedir_dormindo(Pedido::Ler { setor: 0, onde, bytes }, sinal)?;
        if self.tem_volume() {
            return Ok(true);
        }
        let tabela = core::array::from_fn(|i| self.m.ler(i));
        let Some((comeco, setores)) = particao(&tabela, self.setores) else { return Ok(false) };
        (self.comeco, self.setores) = (comeco, setores);
        self.pedir_dormindo(Pedido::Ler { setor: 0, onde, bytes }, sinal)?;
        Ok(self.tem_volume())
    }

    /// Assinatura de boot e o nome do formato. A descrição inteira é conferida ao montar.
    fn tem_volume(&self) -> bool {
        (self.m.igual(3, b"EXFAT   ") || self.m.igual(3, b"NTFS    ") || self.m.igual(82, b"FAT32   ")) && self.m.igual(510, &[0x55, 0xaa])
    }

    fn pronto(&self) -> bool {
        match &self.meio {
            Meio::Virtio(d) => d.pronto(),
            Meio::Nvme(d) => d.pronto(),
            Meio::Sata(d) => d.pronto(),
            Meio::Usb(d) => d.pronto(),
        }
    }

    fn oferecer(&mut self, p: Pedido) -> Resultado<()> {
        if self.perdido {
            return Err("o disco parou de responder");
        }
        if !p.cabe(self.setores) {
            return Err("pedido fora do disco");
        }
        let p = p.a_partir_de(self.comeco);
        match &mut self.meio {
            Meio::Virtio(d) => d.oferecer(p),
            Meio::Nvme(d) => d.oferecer(p),
            Meio::Sata(d) => d.oferecer(p),
            Meio::Usb(d) => d.oferecer(p),
        }
        Ok(())
    }

    fn colher(&mut self) -> Resultado<()> {
        if !self.pronto() {
            self.perdido = true;
            return Err("o disco não respondeu");
        }
        match &mut self.meio {
            Meio::Virtio(d) => d.colher(),
            Meio::Nvme(d) => d.colher(),
            Meio::Sata(d) => d.colher(),
            Meio::Usb(d) => d.colher(),
        }
    }

    /// Espera sem trocar de thread. Sem `dormir`, consulta sem parar: é o único jeito com as
    /// interrupções desligadas.
    pub fn pedir(&mut self, p: Pedido, dormir: bool) -> Resultado<()> {
        self.oferecer(p)?;
        let fim = relogio::pulsos() + 2 * relogio::PULSOS_POR_SEGUNDO;
        while dormir && !self.pronto() && relogio::pulsos() < fim {
            cpu::esperar_interrupcao();
        }
        relogio::aguardar(if dormir { 0 } else { 30_000 }, || self.pronto());
        self.colher()
    }

    /// Faz um pedido com a thread parada até a interrupção ligar `sinal`.
    pub fn pedir_dormindo(&mut self, p: Pedido, sinal: Id) -> Resultado<()> {
        self.oferecer(p)?;
        let fim = relogio::pulsos() + 60 * relogio::PULSOS_POR_SEGUNDO;
        while !self.pronto() && relogio::pulsos() <= fim {
            processos::dormir(sinal, Some(relogio::PULSOS_POR_SEGUNDO));
        }
        self.colher()
    }

    /// Pedidos que o disco ainda aceita, com `fora` à espera de resposta.
    fn vagas(&self, fora: usize) -> usize {
        match &self.meio {
            Meio::Virtio(d) => d.vagas(),
            _ => 1 - fora.min(1),
        }
    }

    /// Faz vários pedidos com a thread parada, quantos o disco aceitar ao mesmo tempo. Ele os
    /// termina em qualquer ordem. Volta quando nenhum está em andamento; depois de um erro, os que
    /// faltavam não são feitos.
    pub fn varios_dormindo(&mut self, pedidos: impl IntoIterator<Item = Pedido>, sinal: Id) -> Resultado<()> {
        let mut pedidos = pedidos.into_iter();
        let (mut fora, mut r) = (0, Ok(()));
        loop {
            while r.is_ok() && self.vagas(fora) > 0 {
                let Some(p) = pedidos.next() else { break };
                r = self.oferecer(p);
                fora += usize::from(r.is_ok());
            }
            if fora == 0 {
                return r;
            }
            MAIS_JUNTOS.fetch_max(fora, Relaxed);
            let fim = relogio::pulsos() + 60 * relogio::PULSOS_POR_SEGUNDO;
            while !self.pronto() && relogio::pulsos() <= fim {
                processos::dormir(sinal, Some(relogio::PULSOS_POR_SEGUNDO));
            }
            r = r.and(self.colher());
            if self.perdido {
                return r.and(Err("o disco não respondeu"));
            }
            fora -= 1;
        }
    }

    /// Um setor, na memória própria.
    fn setor(&mut self, gravar: bool, setor: u64) -> Resultado<()> {
        let (onde, bytes) = (self.m.fisico, SETOR as u32);
        self.pedir(if gravar { Pedido::Gravar { setor, onde, bytes } } else { Pedido::Ler { setor, onde, bytes } }, true)
    }
}

/// Disco com arquivos, até a thread dona dele o pegar.
static VOLUME: Celula<Option<Disco>> = Celula::nova(None);

pub fn ha_volume() -> bool {
    VOLUME.com(|v| v.is_some())
}
pub fn tomar_volume() -> Option<Disco> {
    VOLUME.com(Option::take)
}

/// Olha o começo do disco e decide para que ele serve.
pub fn estrear(mut d: Disco, tipo: &str) -> Resultado<()> {
    let antes = INTERRUPCOES.load(Relaxed);
    d.setor(false, 0)?;
    diga!("disco: {} setores, setor 0 lido ({tipo})", d.setores);
    if d.m.igual(0, troca::MARCA) {
        if troca::lugares() > 0 {
            return Ok(());
        }
        let n = troca::instalar(d)?;
        diga!("disco: usado para a troca, com {n} páginas");
        return Ok(());
    }
    if d.tem_volume() && !ha_volume() {
        VOLUME.com(|v| *v = Some(d));
        return Ok(());
    }
    if !d.m.igual(0, b"BASCULANTE DISCO DE TESTE") {
        return Ok(());
    }
    // Copia o setor 1 para o 2 e confere.
    d.setor(false, 1)?;
    let copia: [u8; SETOR] = core::array::from_fn(|i| d.m.ler(i));
    d.setor(true, 2)?;
    d.pedir(Pedido::Guardar, true)?;
    d.m.por(0, &[0; SETOR]);
    d.setor(false, 2)?;
    if !d.m.igual(0, &copia) {
        return Err("o setor gravado voltou diferente");
    }
    diga!("disco: leitura e gravação certas, {} interrupções", INTERRUPCOES.load(Relaxed) - antes);
    Ok(())
}
