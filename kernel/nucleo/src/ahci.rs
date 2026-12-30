//! Discos SATA por um controlador AHCI (spec D03), com um pedido por vez em cada porta.

use crate::diga;
use crate::disco::{self, Disco, Meio};
use crate::dispositivo::{Registros, Resultado, Troca};
use crate::interrupcoes::VETOR_DISCO;
use crate::memoria::mapear_dispositivo;
use crate::pci::{self, Lugar, Portas};
use crate::relogio;
use basculante_comum::discos::{sata::*, Pedido};
use basculante_comum::PAGINA;
use core::sync::atomic::{fence, Ordering::SeqCst};

// Do controlador.
const GERAL: u64 = 4;
const AVISOS: u64 = 8;
// De cada porta.
const AVISO: u64 = 0x10;
const COMANDO: u64 = 0x18;
const TAREFA: u64 = 0x20;
const ERROS: u64 = 0x30;
const EM_CURSO: u64 = 0x38;

const RODA: u32 = 1;
const RECEBE: u32 = 1 << 4;
const RECEBENDO: u32 = 1 << 14;
const RODANDO: u32 = 1 << 15;
/// Avisos que contam falha: do disco, da memória ou da ligação.
const FALHOU: u32 = 1 << 30 | 1 << 29 | 1 << 28 | 1 << 27;

// Posições na página de cada porta: lista de comandos, respostas e a tabela do comando.
const RESPOSTAS: usize = 1024;
const TABELA: usize = 2048;

pub struct Porta {
    controlador: Registros,
    r: Registros,
    numero: u32,
    m: Troca,
}

impl Porta {
    /// Para a porta, para os endereços dela poderem mudar.
    fn parar(&self) -> Resultado<()> {
        let muda = |tira: u32, ate: u32| {
            self.r.gravar(COMANDO, self.r.ler::<u32>(COMANDO) & !tira);
            relogio::aguardar(500, || self.r.ler::<u32>(COMANDO) & ate == 0)
        };
        if muda(RODA, RODANDO) && muda(RECEBE, RECEBENDO) { Ok(()) } else { Err("a porta SATA não parou") }
    }

    fn rodar(&self) -> Resultado<()> {
        self.r.gravar(ERROS, u32::MAX);
        self.r.gravar(AVISO, u32::MAX);
        self.r.gravar(COMANDO, self.r.ler::<u32>(COMANDO) | RECEBE);
        // Ocupado (bit 7) ou querendo dados (bit 3) não aceita pedidos.
        if !relogio::aguardar(5000, || self.r.ler::<u32>(TAREFA) & 0x88 == 0) {
            return Err("o disco SATA continua ocupado");
        }
        self.r.gravar(COMANDO, self.r.ler::<u32>(COMANDO) | RODA);
        Ok(())
    }

    fn mandar(&mut self, c: Comando, dados: Option<(u64, u32)>, grava: bool) {
        c.iter().enumerate().for_each(|(i, v)| self.m.gravar(TABELA + i * 4, *v));
        if let Some((e, n)) = dados {
            let p = TABELA + 0x80;
            self.m.gravar(p, e);
            self.m.gravar(p + 8, 0u32);
            self.m.gravar(p + 12, n - 1);
        }
        self.m.gravar(0, c.len() as u32 | u32::from(grava) << 6 | u32::from(dados.is_some()) << 16);
        self.m.gravar(4, 0u32);
        self.m.gravar(8, self.m.fisico + TABELA as u64);
        fence(SeqCst);
        self.r.gravar(EM_CURSO, 1u32);
    }

    pub fn oferecer(&mut self, p: Pedido) {
        let (dados, grava) = match p {
            Pedido::Ler { onde, bytes, .. } => (Some((onde, bytes)), false),
            Pedido::Gravar { onde, bytes, .. } => (Some((onde, bytes)), true),
            Pedido::Guardar => (None, false),
        };
        self.mandar(pedir(p), dados, grava);
    }

    pub fn pronto(&self) -> bool {
        self.r.ler::<u32>(EM_CURSO) & 1 == 0 || self.r.ler::<u32>(AVISO) & FALHOU != 0
    }

    pub fn colher(&mut self) -> Resultado<()> {
        fence(SeqCst);
        let v = self.r.ler::<u32>(AVISO);
        self.r.gravar(AVISO, v);
        // Só depois do da porta: enquanto ele existir, o do controlador volta.
        self.controlador.gravar(AVISOS, 1u32 << self.numero);
        if v & FALHOU == 0 && self.r.ler::<u32>(TAREFA) & 1 == 0 {
            return Ok(());
        }
        // Depois de um erro, a porta só aceita outro pedido se for religada.
        self.parar()?;
        self.rodar()?;
        Err("o disco informou erro")
    }

    fn abrir(controlador: Registros, numero: u32) -> Resultado<Disco> {
        let r = Registros(controlador.0 + 0x100 + u64::from(numero) * 0x80);
        let mut p = Porta { controlador, r, numero, m: Troca::nova(PAGINA as usize)? };
        p.parar()?;
        r.gravar64(0, p.m.fisico);
        r.gravar64(8, p.m.fisico + RESPOSTAS as u64);
        p.rodar()?;
        let b = Troca::nova(PAGINA as usize)?;
        p.mandar(identificar(), Some((b.fisico, 512)), false);
        if !relogio::aguardar(5000, || p.pronto()) {
            return Err("o disco SATA não respondeu");
        }
        p.colher()?;
        let d = descricao(&core::array::from_fn(|i| b.ler(i))).ok_or("tipo de disco SATA sem suporte")?;
        // Fim de pedido, com ou sem dados, e falhas.
        r.gravar(0x14, FALHOU | 0b1111);
        Disco::novo(Meio::Sata(p), d.setores, d.adia)
    }
}

/// Liga o controlador e estreia os discos dele.
pub fn iniciar(l: Lugar) -> Resultado<()> {
    pci::ligar(l);
    let base = pci::regiao(&mut Portas, l, 5).ok_or("AHCI sem registradores")?;
    let r = mapear_dispositivo(base, 0x1100).map(Registros).map_err(|_| "não mapeou o AHCI")?;
    // Se o firmware ainda manda no controlador, pede a vez.
    if r.ler::<u32>(0x24) & 1 != 0 {
        r.gravar(0x28, r.ler::<u32>(0x28) | 2);
        if !relogio::aguardar(2000, || r.ler::<u32>(0x28) & 0x11 == 0) {
            return Err("o firmware não largou o AHCI");
        }
    }
    r.gravar(GERAL, r.ler::<u32>(GERAL) | 1 << 31);
    if r.ler::<u32>(0) & 1 << 31 == 0 {
        return Err("o AHCI não alcança toda a memória");
    }
    pci::ligar_msi(l, VETOR_DISCO)?;
    r.gravar(AVISOS, u32::MAX);
    r.gravar(GERAL, r.ler::<u32>(GERAL) | 2);
    let mut certo = Ok(());
    let portas = r.ler::<u32>(0x0c);
    for n in (0..32).filter(|n| portas & 1 << n != 0) {
        let p = Registros(r.0 + 0x100 + n * 0x80);
        // Há algo ligado e conversando, e é um disco.
        if p.ler::<u32>(0x28) & 15 != 3 || p.ler::<u32>(0x24) != 0x101 {
            continue;
        }
        if let Err(m) = Porta::abrir(r, n as u32).and_then(|d| disco::estrear(d, "SATA")) {
            diga!("disco SATA {n}: {m}");
            certo = Err(m);
        }
    }
    certo
}
