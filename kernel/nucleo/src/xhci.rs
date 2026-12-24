//! Controlador xHCI (spec D04): anéis de mensagens, comandos e avisos.
//!
//! Quem espera uma resposta dorme; quem a recebe é `colher`, chamada pela interrupção e por
//! quem espera.

use crate::dispositivo::{Registros, Resultado, Troca};
use crate::interrupcoes::VETOR_USB;
use crate::memoria::mapear_dispositivo;
use crate::pci::{self, Lugar, Portas};
use crate::relogio;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use basculante_comum::usb::mensagem::{self, Mensagem};
use basculante_comum::usb::Velocidade;
use basculante_comum::PAGINA;
use core::sync::atomic::{fence, Ordering::SeqCst};

const COMANDO: u64 = 0;
const ESTADO: u64 = 4;
const CONTROLE_DOS_COMANDOS: u64 = 0x18;
const VAGAS: u64 = 0x30;
const QUANTAS_VAGAS: u64 = 0x38;
const PORTAS: u64 = 0x400;
/// Do primeiro interruptor, na área de execução.
const INTERRUPTOR: u64 = 0x20;

const POR_ANEL: usize = PAGINA as usize / 16;

/// Fila circular que o controlador lê.
pub struct Anel {
    m: Troca,
    i: usize,
    ciclo: u32,
}

impl Anel {
    pub fn novo() -> Resultado<Self> {
        Ok(Anel { m: Troca::nova(PAGINA as usize)?, i: 0, ciclo: 1 })
    }

    /// Onde a próxima mensagem vai ficar, com o ciclo no bit 0.
    pub fn onde(&self) -> u64 {
        (self.m.fisico + self.i as u64 * 16) | u64::from(self.ciclo)
    }

    fn gravar(&self, i: usize, m: Mensagem) {
        (0..3).for_each(|k| self.m.gravar(i * 16 + k * 4, m[k]));
        // O ciclo entrega a mensagem, então vai por último.
        fence(SeqCst);
        self.m.gravar(i * 16 + 12, m[3] | self.ciclo);
    }

    /// Põe a mensagem e devolve o endereço dela.
    pub fn por(&mut self, m: Mensagem) -> u64 {
        let onde = self.m.fisico + self.i as u64 * 16;
        self.gravar(self.i, m);
        self.i += 1;
        if self.i == POR_ANEL - 1 {
            // Volta ao começo e inverte o ciclo, sem cortar um pedido em vários pedaços.
            let (e, segue) = (self.m.fisico, m[3] & mensagem::SEGUE);
            self.gravar(self.i, [e as u32, (e >> 32) as u32, 0, mensagem::EMENDA << 10 | 2 | segue]);
            self.i = 0;
            self.ciclo ^= 1;
        }
        onde
    }

    pub fn devolver(self) {
        self.m.devolver();
    }
}

pub struct Controlador {
    r: Registros,
    execucao: Registros,
    sinos: Registros,
    pub portas: u8,
    /// Bytes de cada parte de uma descrição.
    passo: usize,
    /// Endereço da descrição de cada vaga.
    vagas: Troca,
    /// Descrição que vai com um comando.
    pub entrada: Troca,
    comandos: Anel,
    avisos: Troca,
    lido: usize,
    ciclo: u32,
    respostas: BTreeMap<u64, Option<Mensagem>>,
    /// Parou por falha própria.
    pub morto: bool,
}

/// O que `Controlador::avisos` conta a quem cuida dos aparelhos.
pub enum Aviso {
    Porta,
    Transferiu(Mensagem),
}

#[derive(Debug, Clone, Copy)]
pub struct Porta(u32);

impl Porta {
    pub fn ligada(self) -> bool {
        self.0 & 1 != 0
    }
    pub fn pronta(self) -> bool {
        self.0 & 2 != 0
    }
    /// Alguém foi ligado ou desligado desde a última confirmação.
    pub fn trocou(self) -> bool {
        self.0 & 1 << 17 != 0
    }
    pub fn velocidade(self) -> Option<Velocidade> {
        Velocidade::de(self.0 >> 10 & 15)
    }
}

impl Controlador {
    pub fn abrir(l: Lugar) -> Resultado<Self> {
        pci::ligar(l);
        let base = pci::regiao(&mut Portas, l, 0).ok_or("xHCI sem registradores")?;
        let mapear = |de: u64, n: u64| mapear_dispositivo(base + de, n).map(Registros).map_err(|_| "não mapeou o xHCI");
        let c = mapear(0, 0x20)?;
        let (p1, p2, p3) = (c.ler::<u32>(4), c.ler::<u32>(8), c.ler::<u32>(0x10));
        let (portas, maximo) = ((p1 >> 24) as u8, p1 & 0xff);
        if p3 & 1 == 0 {
            return Err("o xHCI não alcança toda a memória");
        }
        let r = mapear(c.ler::<u8>(0).into(), PORTAS + u64::from(portas) * 16)?;
        let sinos = mapear((c.ler::<u32>(0x14) & !3).into(), 1024)?;
        let execucao = mapear((c.ler::<u32>(0x18) & !31).into(), 0x40)?;
        tomar_do_firmware(u64::from(p3 >> 16) * 4, &mapear)?;

        let espera = |onde: u64, bits: u32, valor: u32| relogio::aguardar(2000, || r.ler::<u32>(onde) & bits == valor);
        // Pronto para ouvir, parado e então reiniciado.
        let certo = espera(ESTADO, 1 << 11, 0)
            && {
                r.gravar(COMANDO, r.ler::<u32>(COMANDO) & !1);
                espera(ESTADO, 1, 1)
            }
            && {
                r.gravar(COMANDO, 2u32);
                espera(COMANDO, 2, 0) && espera(ESTADO, 1 << 11, 0)
            };
        if !certo {
            return Err("o xHCI não reiniciou");
        }
        if r.ler::<u32>(8) & 1 == 0 {
            return Err("o xHCI não aceita páginas de 4 KiB");
        }
        let quer = p2 >> 27 | (p2 >> 21 & 31) << 5;
        let vagas = Troca::nova(PAGINA as usize)?;
        if quer > 0 {
            // Memória que o controlador pede só para ele.
            let lista = Troca::nova(quer as usize * 8)?;
            for i in 0..quer as usize {
                lista.gravar(i * 8, Troca::nova(PAGINA as usize)?.fisico);
            }
            vagas.gravar(0, lista.fisico);
        }
        let comandos = Anel::novo()?;
        let avisos = Troca::nova(PAGINA as usize)?;
        let segmentos = Troca::nova(PAGINA as usize)?;
        segmentos.gravar(0, avisos.fisico);
        segmentos.gravar(8, POR_ANEL as u64);
        r.gravar(QUANTAS_VAGAS, maximo);
        r.gravar64(VAGAS, vagas.fisico);
        r.gravar64(CONTROLE_DOS_COMANDOS, comandos.onde());
        execucao.gravar(INTERRUPTOR + 8, 1u32);
        execucao.gravar64(INTERRUPTOR + 0x18, avisos.fisico);
        execucao.gravar64(INTERRUPTOR + 0x10, segmentos.fisico);
        pci::ligar_msix(l, VETOR_USB).or_else(|_| pci::ligar_msi(l, VETOR_USB))?;
        // No máximo um aviso a cada 125 us.
        execucao.gravar(INTERRUPTOR + 4, 500u32);
        execucao.gravar(INTERRUPTOR, 3u32);
        r.gravar(COMANDO, 1u32 | 4);
        if !espera(ESTADO, 1, 0) {
            return Err("o xHCI não começou");
        }
        Ok(Controlador {
            r, execucao, sinos, portas, vagas, comandos, avisos,
            passo: if p3 & 4 != 0 { 64 } else { 32 },
            entrada: Troca::nova(PAGINA as usize)?,
            lido: 0,
            ciclo: 1,
            respostas: BTreeMap::new(),
            morto: false,
        })
    }

    /// Lê os avisos novos.
    pub fn avisos(&mut self) -> Vec<Aviso> {
        let mut v = Vec::new();
        let e = self.r.ler::<u32>(ESTADO);
        // Falha de memória ou interna: só um reinício resolve. Tudo ligado também é sinal de que
        // o controlador sumiu.
        self.morto |= e & (1 << 2 | 1 << 12) != 0;
        self.r.gravar(ESTADO, 1u32 << 3);
        self.execucao.gravar(INTERRUPTOR, 3u32);
        let antes = self.lido;
        for _ in 0..POR_ANEL {
            let ciclo: u32 = self.avisos.ler(self.lido * 16 + 12);
            if ciclo & 1 != self.ciclo {
                break;
            }
            fence(SeqCst);
            let m: Mensagem = core::array::from_fn(|i| self.avisos.ler(self.lido * 16 + i * 4));
            self.lido += 1;
            if self.lido == POR_ANEL {
                self.lido = 0;
                self.ciclo ^= 1;
            }
            match mensagem::tipo(&m) {
                mensagem::TRANSFERIU => v.push(Aviso::Transferiu(m)),
                mensagem::COMANDO_FEITO => {
                    if let Some(r) = self.respostas.get_mut(&mensagem::endereco(&m)) {
                        *r = Some(m);
                    }
                }
                mensagem::PORTA_MUDOU => v.push(Aviso::Porta),
                _ => {}
            }
        }
        if self.lido != antes || e & 1 << 3 != 0 {
            self.execucao.gravar64(INTERRUPTOR + 0x18, (self.avisos.fisico + self.lido as u64 * 16) | 8);
        }
        v
    }

    pub fn mandar(&mut self, m: Mensagem) -> u64 {
        let onde = self.comandos.por(m);
        self.respostas.insert(onde, None);
        self.tocar(0, 0);
        onde
    }
    pub fn respondeu(&self, onde: u64) -> bool {
        self.morto || self.respostas.get(&onde).is_some_and(Option::is_some)
    }
    pub fn resposta(&mut self, onde: u64) -> Option<Mensagem> {
        self.respostas.remove(&onde)?
    }

    /// Avisa que há mensagens novas no anel de um ponto.
    pub fn tocar(&self, vaga: u8, ponto: u8) {
        fence(SeqCst);
        self.sinos.gravar(u64::from(vaga) * 4, u32::from(ponto));
    }

    pub fn por_vaga(&self, vaga: u8, contexto: u64) {
        self.vagas.gravar(usize::from(vaga) * 8, contexto);
    }

    /// Prepara a descrição que vai com o próximo comando. A parte 0 é a vaga; as outras, os pontos.
    pub fn descrever(&self, partes: &[(u8, &[u32])]) {
        self.entrada.por(0, &[0; PAGINA as usize]);
        let quais = partes.iter().fold(0u32, |q, (n, _)| q | 1 << n);
        self.entrada.gravar(4, quais);
        for (n, palavras) in partes {
            let onde = self.passo * (usize::from(*n) + 1);
            palavras.iter().enumerate().for_each(|(i, v)| self.entrada.gravar(onde + i * 4, *v));
        }
    }

    pub fn porta(&self, n: u8) -> Porta {
        Porta(self.r.ler(PORTAS + u64::from(n - 1) * 16))
    }

    /// Só estes bits podem ser repetidos: os outros mudam a porta quando gravados.
    fn mudar_porta(&self, n: u8, bits: u32) {
        let onde = PORTAS + u64::from(n - 1) * 16;
        self.r.gravar(onde, self.r.ler::<u32>(onde) & (1 << 9 | 3 << 14 | 7 << 25) | bits);
    }
    pub fn confirmar_porta(&self, n: u8) {
        self.mudar_porta(n, 0x7f << 17);
    }
    pub fn reiniciar_porta(&self, n: u8) {
        self.mudar_porta(n, 1 << 4);
    }
    pub fn alimentar_portas(&self) {
        (1..=self.portas).for_each(|n| self.mudar_porta(n, 1 << 9));
    }
}

/// Se o firmware ainda usa o controlador, pede a vez e desliga os avisos dele.
fn tomar_do_firmware(primeira: u64, mapear: &impl Fn(u64, u64) -> Resultado<Registros>) -> Resultado<()> {
    let mut p = primeira;
    // A lista tem limite, para uma volta não prender o kernel.
    for _ in 0..64 {
        if p == 0 {
            break;
        }
        let r = mapear(p, 8)?;
        let v = r.ler::<u32>(0);
        if v & 0xff == 1 {
            r.gravar(0, v | 1 << 24);
            if !relogio::aguardar(2000, || r.ler::<u32>(0) & 1 << 16 == 0) {
                // Firmware que não responde não pode impedir o uso: toma assim mesmo.
                r.gravar(0, r.ler::<u32>(0) & !(1 << 16) | 1 << 24);
            }
            r.gravar(4, r.ler::<u32>(4) & !(1 | 1 << 4 | 7 << 13) | 7 << 29);
        }
        let salto = u64::from(v >> 8 & 0xff) * 4;
        if salto == 0 {
            break;
        }
        p += salto;
    }
    Ok(())
}
