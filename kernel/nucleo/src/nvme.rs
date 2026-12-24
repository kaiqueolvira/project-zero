//! Discos NVMe (spec D03): uma fila de comandos do controlador e uma de dados, com um pedido por vez.

use crate::disco::{Disco, Meio};
use crate::dispositivo::{Registros, Resultado, Troca};
use crate::interrupcoes::VETOR_DISCO;
use crate::memoria::mapear_dispositivo;
use crate::pci::{self, Lugar, Portas};
use crate::relogio;
use basculante_comum::discos::{nvme::*, Pedido};
use basculante_comum::PAGINA;
use core::sync::atomic::{fence, Ordering::SeqCst};

const ITENS: u16 = 16;
const CONFIGURACAO: u64 = 0x14;
const SITUACAO: u64 = 0x1c;

/// Uma fila de pedidos e a de respostas dela.
struct Fila {
    pedidos: Troca,
    respostas: Troca,
    aviso_pedidos: Registros,
    aviso_respostas: Registros,
    vez: u16,
    lida: u16,
    /// Marca que as respostas novas têm. Troca a cada volta da fila.
    marca: bool,
}

impl Fila {
    fn nova(r: Registros, passo: u64, numero: u64) -> Resultado<Self> {
        Ok(Fila {
            pedidos: Troca::nova(PAGINA as usize)?,
            respostas: Troca::nova(PAGINA as usize)?,
            aviso_pedidos: Registros(r.0 + 0x1000 + numero * 2 * passo),
            aviso_respostas: Registros(r.0 + 0x1000 + (numero * 2 + 1) * passo),
            vez: 0,
            lida: 0,
            marca: true,
        })
    }

    fn oferecer(&mut self, c: &Comando) {
        let onde = usize::from(self.vez) * 64;
        c.iter().enumerate().for_each(|(i, v)| self.pedidos.gravar(onde + i * 4, *v));
        self.vez = (self.vez + 1) % ITENS;
        fence(SeqCst);
        self.aviso_pedidos.gravar(0, u32::from(self.vez));
    }

    fn pronta(&self) -> bool {
        (self.respostas.ler::<u32>(usize::from(self.lida) * 16 + 12) >> 16 & 1 == 1) == self.marca
    }

    fn colher(&mut self) -> Resultado<()> {
        let v = self.respostas.ler::<u32>(usize::from(self.lida) * 16 + 12);
        fence(SeqCst);
        self.lida = (self.lida + 1) % ITENS;
        self.marca ^= self.lida == 0;
        self.aviso_respostas.gravar(0, u32::from(self.lida));
        // Tipo e código do erro; os bits acima deles são dicas.
        if v >> 17 & 0x7ff == 0 { Ok(()) } else { Err("o disco informou erro") }
    }

    fn pedir(&mut self, c: &Comando) -> Resultado<()> {
        self.oferecer(c);
        if !relogio::aguardar(5000, || self.pronta()) {
            return Err("o controlador não respondeu");
        }
        self.colher()
    }
}

pub struct Nvme {
    fila: Fila,
    lista: Troca,
    espaco: u32,
}

impl Nvme {
    /// Liga o controlador e entrega o primeiro espaço que dá para usar.
    pub fn abrir(l: Lugar) -> Resultado<Disco> {
        pci::ligar(l);
        let base = pci::regiao(&mut Portas, l, 0).ok_or("NVMe sem registradores")?;
        let mapear = |n| mapear_dispositivo(base, n).map(Registros).map_err(|_| "não mapeou o NVMe");
        let r = mapear(0x1000)?;
        let (baixo, alto) = (r.ler::<u32>(0), r.ler::<u32>(4));
        let passo = 4u64 << (alto & 15);
        mapear(0x1000 + 4 * passo)?;
        if alto & 1 << 5 == 0 || alto >> 16 & 15 != 0 {
            return Err("o NVMe não aceita páginas de 4 KiB");
        }
        if (baixo & 0xffff) + 1 < u32::from(ITENS) {
            return Err("fila do NVMe pequena");
        }
        // O controlador diz quanto pode demorar, em meios segundos.
        let limite = u64::from(baixo >> 24).max(1) * 500;
        let chegar = |ligado: u32| {
            let mut quebrou = false;
            let certo = relogio::aguardar(limite, || {
                let s = r.ler::<u32>(SITUACAO);
                quebrou = ligado == 1 && s & 2 != 0;
                quebrou || s & 1 == ligado
            });
            if certo && !quebrou { Ok(()) } else { Err("o NVMe não ligou") }
        };
        // Desligar um que ainda está ligando não vale: espera antes.
        if r.ler::<u32>(CONFIGURACAO) & 1 != 0 {
            let _ = chegar(1);
        }
        r.gravar(CONFIGURACAO, 0u32);
        chegar(0)?;
        let mut geral = Fila::nova(r, passo, 0)?;
        r.gravar(0x24, u32::from(ITENS - 1) << 16 | u32::from(ITENS - 1));
        r.gravar64(0x28, geral.pedidos.fisico);
        r.gravar64(0x30, geral.respostas.fisico);
        // Pedidos de 64 bytes e respostas de 16.
        r.gravar(CONFIGURACAO, 4u32 << 20 | 6 << 16 | 1);
        chegar(1)?;
        pci::ligar_msix(l, VETOR_DISCO)?;

        let b = Troca::nova(PAGINA as usize)?;
        let copia = || core::array::from_fn(|i| b.ler(i));
        geral.pedir(&identificar(1, 1, 0, b.fisico))?;
        let c = controlador(&copia());
        // Os pedidos do cache têm até 64 KiB.
        if c.maior < 64 << 10 {
            return Err("o NVMe só aceita pedidos pequenos demais");
        }
        let fila = Fila::nova(r, passo, 1)?;
        geral.pedir(&criar_respostas(2, ITENS, fila.respostas.fisico))?;
        geral.pedir(&criar_pedidos(3, ITENS, fila.pedidos.fisico))?;
        geral.pedir(&identificar(4, 2, 0, b.fisico))?;
        let ativos: [u32; 16] = core::array::from_fn(|i| b.ler(i * 4));
        for e in ativos.into_iter().take_while(|e| *e != 0) {
            geral.pedir(&identificar(5, 0, e, b.fisico))?;
            if let Some(setores) = espaco(&copia()) {
                let n = Nvme { fila, lista: Troca::nova(PAGINA as usize)?, espaco: e };
                return Disco::novo(Meio::Nvme(n), setores, c.adia);
            }
        }
        Err("nenhum espaço NVMe com setores de 512 bytes")
    }

    pub fn oferecer(&mut self, p: Pedido) {
        let l = &self.lista;
        let c = pedir(self.fila.vez, self.espaco, p, l.fisico, |i, e| l.gravar(i * 8, e));
        self.fila.oferecer(&c);
    }
    pub fn pronto(&self) -> bool {
        self.fila.pronta()
    }
    pub fn colher(&mut self) -> Resultado<()> {
        self.fila.colher()
    }
}
