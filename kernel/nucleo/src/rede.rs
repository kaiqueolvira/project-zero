//! Placas de rede e soquetes dos programas (specs R01 e R03).
//!
//! A pilha vive no estado dos processos. Uma thread do kernel leva a ela o que chega e a acorda
//! na hora certa; o que ela produz sai na hora, por quem o causou.

use crate::arquivos::falha;
use crate::celula::Celula;
use crate::chamadas::{caminho, curto, esperar, ler_bytes, limite};
use crate::dispositivo::Resultado;
use crate::e1000::Intel;
use crate::processos::{self, handle, Exec};
use crate::virtio::PlacaVirtio;
use crate::{cpu, diga, mapeados, relogio, trava};
use alloc::vec::Vec;
use basculante_comum::estado::{Erro, Estado, Id, Tipo};
use basculante_comum::rede::formato::Mac;
use basculante_comum::rede::{Especie, Falha, Rede, Resultado as DaRede};
use basculante_comum::regioes::Acesso;
use core::net::{IpAddr, SocketAddr};

pub enum Aparelho {
    Virtio(PlacaVirtio),
    Intel(Intel),
}

macro_rules! no_aparelho {
    ($a:expr, $p:ident => $e:expr) => {
        match $a {
            Aparelho::Virtio($p) => $e,
            Aparelho::Intel($p) => $e,
        }
    };
}

impl Aparelho {
    fn mac(&self) -> Mac {
        no_aparelho!(self, p => p.mac)
    }
    fn cabo(&self) -> bool {
        no_aparelho!(self, p => p.cabo())
    }
    fn receber(&mut self) -> Option<Vec<u8>> {
        no_aparelho!(self, p => p.receber())
    }
    fn mandar(&mut self, b: &[u8]) -> bool {
        no_aparelho!(self, p => p.mandar(b))
    }
    fn avisa(&self) -> bool {
        match self {
            Aparelho::Virtio(_) => true,
            Aparelho::Intel(p) => p.avisa,
        }
    }
}

struct Placas {
    v: Vec<Aparelho>,
    /// Acorda a thread da rede.
    sinal: Id,
}

static PLACAS: Celula<Placas> = Celula::nova(Placas { v: Vec::new(), sinal: 0 });

/// Quadros que a thread leva de cada vez antes de dar lugar aos outros.
const POR_VEZ: usize = 32;
/// Quadros à espera de vaga na placa; o que passar disso se perde, e o TCP repete.
const ESPERANDO_VAGA: usize = 512;

/// A parte da rede no estado dos processos.
pub struct NoKernel {
    pub r: Rede,
    /// Pulsa quando algo mudou, para quem espera tentar de novo.
    mudou: Id,
    /// Até quando a thread da rede dorme.
    dorme_ate: u64,
    /// A tentativa atual já mudou algo, mesmo que ainda vá esperar.
    mexeu: bool,
}

impl NoKernel {
    pub fn novo(estado: &mut Estado) -> Self {
        let chave = [cpu::sortear(), cpu::sortear()];
        NoKernel { r: Rede::nova(chave), mudou: estado.criar_solto(Tipo::Evento { sinal: false, manual: true }), dorme_ate: 0, mexeu: false }
    }
}

pub fn estrear(a: Aparelho) -> Resultado<()> {
    let [m0, m1, m2, m3, m4, m5] = a.mac();
    diga!("rede: placa {m0:02x}:{m1:02x}:{m2:02x}:{m3:02x}:{m4:02x}:{m5:02x}{}", if a.avisa() { "" } else { ", sem avisos" });
    PLACAS.com(|p| p.v.push(a));
    Ok(())
}

pub fn iniciar(x: &mut Exec) {
    let sinal = x.estado.criar_solto(Tipo::Evento { sinal: true, manual: false });
    let macs = PLACAS.com(|p| {
        p.sinal = sinal;
        p.v.iter().map(|a| a.mac()).collect::<Vec<_>>()
    });
    for m in macs {
        x.rede.r.nova_placa(m);
    }
    // Sem placa também: os programas conversam entre si.
    x.criar_thread_do_kernel(trabalhar).expect("thread da rede");
}

/// Uma placa avisou.
pub fn atender() {
    assert!(trava::minha());
    let sinal = PLACAS.com(|p| {
        for a in &p.v {
            if let Aparelho::Intel(i) = a {
                i.confirmar();
            }
        }
        p.sinal
    });
    if sinal != 0 {
        processos::com(|x| x.estado.mudar_evento(sinal, true)).expect("sinal da rede");
    }
}

/// Milissegundos desde que o kernel começou.
fn agora(x: &Exec) -> u64 {
    x.estado.agora() * 1000 / relogio::PULSOS_POR_SEGUNDO
}

impl Exec {
    /// Manda o que a pilha produziu e acorda quem precisa saber.
    fn depois_da_rede(&mut self) {
        let acordar = PLACAS.com(|p| {
            let fila = &mut self.rede.r.saida;
            while let Some((n, b)) = fila.pop_front() {
                if !p.v[n].mandar(&b) {
                    fila.push_front((n, b));
                    break;
                }
            }
            fila.truncate(ESPERANDO_VAGA);
            let cheia = !fila.is_empty();
            let prazo = self.rede.r.prazo().unwrap_or(u64::MAX);
            (prazo < self.rede.dorme_ate || cheia).then_some(p.sinal)
        });
        self.estado.pulsar_evento(self.rede.mudou).expect("sinal da rede");
        if let Some(s) = acordar.filter(|s| *s != 0) {
            self.estado.mudar_evento(s, true).expect("sinal da rede");
        }
    }

    pub fn fechar_soquete(&mut self, numero: u32) {
        let t = agora(self);
        self.rede.r.fechar(numero, t);
        self.depois_da_rede();
    }

    fn soquete(&self, p: Id, h: u64) -> Result<u32, Erro> {
        let o = self.estado.handle(p, handle(h)?)?.objeto;
        match self.estado.tipo(o) {
            Some(&Tipo::Soquete(n)) => Ok(n),
            _ => Err(Erro::TipoErrado),
        }
    }
}

fn mostrar(r: &Rede, vistos: &mut Vec<IpAddr>) {
    let prontos: Vec<_> = r.placas.iter().flat_map(|p| &p.enderecos).filter(|e| e.pronto()).collect();
    vistos.retain(|v| prontos.iter().any(|e| e.ip == *v));
    for e in prontos {
        if !vistos.contains(&e.ip) {
            vistos.push(e.ip);
            // Sem o endereço, que pode identificar a pessoa em um registro copiado.
            diga!("rede: endereço IPv{} pronto", if e.ip.is_ipv4() { 4 } else { 6 });
        }
    }
}

extern "C" fn trabalhar() -> ! {
    processos::recolher();
    let sinal = PLACAS.com(|p| p.sinal);
    let consulta = PLACAS.com(|p| p.v.iter().any(|a| !a.avisa()));
    let mut vistos = Vec::new();
    loop {
        let (mut chegaram, mut sobrou) = (Vec::new(), false);
        PLACAS.com(|p| {
            for (n, a) in p.v.iter_mut().enumerate() {
                // Um aviso de antes de a placa entrar na lista ficou sem resposta, e a Intel não
                // avisa de novo enquanto isso.
                if let Aparelho::Intel(i) = a {
                    i.confirmar();
                }
                let antes = chegaram.len();
                while chegaram.len() < antes + POR_VEZ {
                    let Some(b) = a.receber() else { break };
                    chegaram.push((n, b));
                }
                sobrou |= chegaram.len() == antes + POR_VEZ;
            }
        });
        let cabos: Vec<bool> = PLACAS.com(|p| p.v.iter().map(|a| a.cabo()).collect());
        let limite = processos::com(|x| {
            let t = agora(x);
            for (n, c) in cabos.into_iter().enumerate() {
                if x.rede.r.placas[n].cabo != c {
                    diga!("rede: cabo {}", if c { "ligado" } else { "retirado" });
                    x.rede.r.cabo(n, c, t);
                }
            }
            for (n, b) in chegaram {
                x.rede.r.chegou(n, &b, t);
            }
            x.rede.r.passar(t);
            x.rede.dorme_ate = 0;
            x.depois_da_rede();
            mostrar(&x.rede.r, &mut vistos);
            let prazo = x.rede.r.prazo();
            let cheia = !x.rede.r.saida.is_empty();
            x.rede.dorme_ate = prazo.unwrap_or(u64::MAX);
            match prazo {
                _ if consulta || cheia => Some(1),
                Some(p) => Some(relogio::pulsos_ate(p.saturating_sub(t)).max(1)),
                None => None,
            }
        });
        if sobrou {
            processos::respirar();
        } else {
            processos::dormir(sinal, limite);
        }
    }
}

// --- chamadas ---

/// Endereço como os programas o passam: versão, zero, porta e 16 bytes.
const BYTES_ENDERECO: usize = 20;

fn escrever_endereco(a: &SocketAddr) -> [u8; BYTES_ENDERECO] {
    let mut b = [0; BYTES_ENDERECO];
    b[2..4].copy_from_slice(&a.port().to_le_bytes());
    match a.ip() {
        IpAddr::V4(i) => {
            b[0] = 4;
            b[4..8].copy_from_slice(&i.octets());
        }
        IpAddr::V6(i) => {
            b[0] = 6;
            b[4..].copy_from_slice(&i.octets());
        }
    }
    b
}

fn ler_endereco(onde: u64) -> Result<SocketAddr, Erro> {
    let b = ler_bytes(onde, BYTES_ENDERECO as u64)?;
    let porta = u16::from_le_bytes([b[2], b[3]]);
    let ip = match b[0] {
        4 => IpAddr::from(*b[4..].first_chunk::<4>().ok_or(Erro::Parametro)?),
        6 => IpAddr::from(*b[4..].first_chunk::<16>().ok_or(Erro::Parametro)?),
        _ => return Err(Erro::Parametro),
    };
    Ok(SocketAddr::new(ip, porta))
}

type Tentativa = Result<DaRede<u64>, Erro>;

/// Repete `f` até ela não pedir mais para esperar. O que deu certo pode ter mudado a pilha.
fn insistir(ms: u64, mut f: impl FnMut(&mut Exec, Id, u64) -> Tentativa) -> Result<u64, Erro> {
    let fim = processos::com(|x| limite(x.quem().1, ms).map(|l| x.estado.agora().saturating_add(l)));
    loop {
        let mut saida = None;
        esperar(|x, p| {
            let t = agora(x);
            let r = f(x, p, t);
            if core::mem::take(&mut x.rede.mexeu) {
                x.depois_da_rede();
            }
            if matches!(r, Ok(Err(Falha::Espera))) {
                let resta = fim.map(|f| f.saturating_sub(x.estado.agora()));
                if resta != Some(0) {
                    return x.estado.esperar([x.rede.mudou].into(), false, resta);
                }
            } else {
                x.depois_da_rede();
            }
            saida = Some(r);
            Ok(Some(0))
        })?;
        if let Some(r) = saida {
            return r.map(|r| r.unwrap_or_else(|f| {
                falha(if f == Falha::Espera && ms != 0 { Falha::Esgotado } else { f } as u32)
            }));
        }
    }
}

/// Uma vez só, sem esperar.
fn ja(f: impl FnMut(&mut Exec, Id, u64) -> Tentativa) -> Result<u64, Erro> {
    insistir(0, f)
}

pub fn atender_chamada(numero: u64, [a, b, c, d, e]: [u64; 5]) -> Result<u64, Erro> {
    /// O maior pedaço de cada vez.
    const PEDACO: u64 = 64 << 10;
    match numero {
        // Criar: 0 TCP, 1 UDP, 2 eco; e se é IPv6.
        97 => {
            let especie = match a {
                0 => Especie::Tcp,
                1 => Especie::Udp,
                2 => Especie::Eco,
                _ => return Err(Erro::Parametro),
            };
            ja(|x, p, _| {
                let n = match x.rede.r.abrir(especie, b != 0) {
                    Ok(n) => n,
                    Err(f) => return Ok(Err(f)),
                };
                x.dar_soquete(p, n).map(Ok)
            })
        }
        // Endereços: 0 prender, 1 ligar, 2 o daqui, 3 o de lá. Ligar espera até o limite.
        98 => {
            let dado = if b < 2 { Some(ler_endereco(c)?) } else { None };
            let mut comecou = false;
            insistir(if b == 1 { d } else { 0 }, |x, p, t| {
                let s = x.soquete(p, a)?;
                let r = &mut x.rede.r;
                let achado = match (b, dado) {
                    (0, Some(e)) => r.prender(s, e).map(Some),
                    (1, Some(e)) => {
                        if !comecou {
                            if let Err(f) = r.ligar(s, e, t) {
                                return Ok(Err(f));
                            }
                            comecou = true;
                            x.rede.mexeu = true;
                        }
                        let r = &mut x.rede.r;
                        match r.situacao(s) {
                            Ok(i) if i.falha.is_some() => {
                                let _ = r.tirar_falha(s);
                                Err(i.falha.unwrap_or(Falha::Invalido))
                            }
                            Ok(i) if i.ligado => Ok(None),
                            Ok(_) => Err(Falha::Espera),
                            Err(f) => Err(f),
                        }
                    }
                    (2, _) => r.nomes_do_soquete(s).and_then(|n| n.0.ok_or(Falha::Invalido)).map(Some),
                    (3, _) => r.nomes_do_soquete(s).and_then(|n| n.1.ok_or(Falha::Desligada)).map(Some),
                    _ => return Err(Erro::Parametro),
                };
                if let Ok(Some(e)) = &achado {
                    x.copiar_ao_usuario(p, c, &escrever_endereco(e))?;
                }
                Ok(achado.map(|_| 0))
            })
        }
        // Aceitar: soquete, onde pôr quem ligou (ou zero) e limite.
        99 => insistir(c, |x, p, _| {
            let s = x.soquete(p, a)?;
            // Um lugar ruim não custa a ligação de ninguém.
            x.preparar(p, b, if b == 0 { 0 } else { BYTES_ENDERECO }, Acesso::Gravar)?;
            let (n, quem) = match x.rede.r.aceitar(s) {
                Ok(r) => r,
                Err(f) => return Ok(Err(f)),
            };
            if b != 0 {
                if let Err(f) = x.copiar_ao_usuario(p, b, &escrever_endereco(&quem)) {
                    x.fechar_soquete(n);
                    return Err(f);
                }
            }
            x.dar_soquete(p, n).map(Ok)
        }),
        // Mandar: soquete, memória, quantos bytes, para quem (ou zero) e limite. Em uma conexão,
        // espera caber tudo; se o tempo acabar, diz quanto foi.
        100 => {
            let para = if d == 0 { None } else { Some(ler_endereco(d)?) };
            let mut foi = 0;
            let mut mandar = || insistir(e, |x, p, t| {
                let s = x.soquete(p, a)?;
                loop {
                    let n = if para.is_some() { c } else { (c - foi).min(PEDACO) };
                    if n > PEDACO {
                        return Ok(Err(Falha::Grande));
                    }
                    let onde = b.checked_add(foi).ok_or(Erro::MemoriaInvalida)?;
                    let mut m = alloc::vec![0; n as usize];
                    x.copiar_do_usuario(p, onde, &mut m)?;
                    let r = match para {
                        Some(e) => x.rede.r.mandar_para(s, e, &m, t),
                        None => x.rede.r.mandar(s, &m, t),
                    };
                    match r {
                        Ok(k) => {
                            foi += k as u64;
                            x.rede.mexeu = true;
                        }
                        Err(f) => return Ok(Err(f)),
                    }
                    if foi >= c || para.is_some() {
                        return Ok(Ok(foi));
                    }
                }
            });
            let r = loop {
                let r = mandar();
                // Continua de onde parou, sem mandar de novo o que já foi.
                if r.is_ok() || !mapeados::supriu() {
                    break r?;
                }
            };
            // Uma parte já foi: isso vale mais que a falha, que aparece na próxima vez.
            Ok(if (r as i64) < 0 && foi > 0 { foi } else { r })
        }
        // Receber: soquete, memória, tamanho (bit 32 só espia), onde pôr de quem (ou zero), limite.
        101 => insistir(e, |x, p, t| {
            let s = x.soquete(p, a)?;
            let espia = c & 1 << 32 != 0;
            let cabe = (c & 0xffff_ffff).min(PEDACO);
            let mut m = alloc::vec![0; cabe as usize];
            let de = x.rede.r.nomes_do_soquete(s).ok().and_then(|n| n.1);
            // Só tira da fila depois de entregar.
            let lido = match x.rede.r.receber_de(s, &mut m, false) {
                Err(Falha::OutroTipo) => x.rede.r.receber(s, &mut m, false, t).map(|n| (n, de)),
                r => r.map(|(n, q)| (n, Some(q))),
            };
            let (n, de) = match lido {
                Ok(r) => r,
                Err(f) => return Ok(Err(f)),
            };
            let veio = n.min(m.len());
            x.copiar_ao_usuario(p, b, &m[..veio])?;
            if let Some(de) = de.filter(|_| d != 0) {
                x.copiar_ao_usuario(p, d, &escrever_endereco(&de))?;
            }
            if !espia && x.rede.r.receber_de(s, &mut m, true) == Err(Falha::OutroTipo) {
                let _ = x.rede.r.receber(s, &mut m[..veio], true, t);
            }
            // A mensagem não coube inteira.
            Ok(if n > veio { Err(Falha::Grande) } else { Ok(n as u64) })
        }),
        // Mudar: 0 escutar, 1 terminar, 2 não juntar, 3 mandar a todos, 4 tirar a falha.
        102 => ja(|x, p, t| {
            let s = x.soquete(p, a)?;
            let r = &mut x.rede.r;
            Ok(match b {
                0 => r.escutar(s, c as usize).map(|_| 0),
                1 => r.terminar(s, c, t).map(|_| 0),
                2 | 3 => r.opcao(s, b - 2, c != 0).map(|_| 0),
                4 => r.tirar_falha(s).map(|f| f.map_or(0, |f| f as u64)),
                _ => return Err(Erro::Parametro),
            })
        }),
        // Esperar por vários: pares de handle e interesse (1 ler, 2 gravar), quantos e limite.
        // Troca cada interesse pelo que há, com 4 para falha, e diz quantos têm algo.
        103 => {
            const MAXIMO: u64 = 512;
            if b == 0 || b > MAXIMO {
                return Err(Erro::Parametro);
            }
            insistir(c, |x, p, _| {
                let mut m = alloc::vec![0; b as usize * 16];
                x.copiar_do_usuario(p, a, &mut m)?;
                let mut n = 0;
                for par in m.as_chunks_mut::<16>().0 {
                    let (h, quer) = par.split_at_mut(8);
                    let h = u64::from_le_bytes(*h.first_chunk().ok_or(Erro::Parametro)?);
                    let s = x.soquete(p, h)?;
                    let i = x.rede.r.situacao(s).unwrap_or_default();
                    let ha = u8::from(i.ler) | u8::from(i.gravar) << 1;
                    quer[0] = quer[0] & ha | u8::from(i.falha.is_some()) << 2;
                    n += u64::from(quer[0] != 0);
                }
                if n == 0 {
                    return Ok(Err(Falha::Espera));
                }
                x.copiar_ao_usuario(p, a, &m)?;
                Ok(Ok(n))
            })
        }
        // Endereços de um nome: texto, tamanho, onde pôr, quantos cabem e limite.
        104 => {
            let nome = caminho(a, b)?;
            let mut procura = None;
            let r = insistir(e, |x, p, t| {
                let i = match procura {
                    Some(i) => i,
                    None => match x.rede.r.procurar(&nome, t) {
                        Ok(i) => {
                            procura = Some(i);
                            x.depois_da_rede();
                            i
                        }
                        Err(f) => return Ok(Err(f)),
                    },
                };
                let v = match x.rede.r.achado(i, t) {
                    Ok(v) => v,
                    Err(f) => return Ok(Err(f)),
                };
                for (k, ip) in v.iter().enumerate().take(d as usize) {
                    let onde = c.checked_add((k * BYTES_ENDERECO) as u64).ok_or(Erro::MemoriaInvalida)?;
                    x.copiar_ao_usuario(p, onde, &escrever_endereco(&SocketAddr::new(*ip, 0)))?;
                }
                Ok(Ok(v.len() as u64))
            });
            if let Some(i) = procura {
                processos::com(|x| x.rede.r.desistir(i));
            }
            r
        }
        // Como uma placa está: número, onde pôr e quantos itens cabem. Cada item tem o que é (0
        // endereço, 1 roteador, 2 servidor de nomes), os bits da rede, se está pronto, se nós o
        // escolhemos, e o endereço. O cabo vai no bit 32 do resultado.
        105 => ja(|x, p, _| {
            let Some(l) = usize::try_from(a).ok().and_then(|n| x.rede.r.placas.get(n)) else { return Err(Erro::NaoEncontrado) };
            let item = |k: u8, bits: u8, pronto: bool, nosso: bool, ip: IpAddr| {
                let mut b = [0; 4 + BYTES_ENDERECO];
                b[..4].copy_from_slice(&[k, bits, pronto.into(), nosso.into()]);
                b[4..].copy_from_slice(&escrever_endereco(&SocketAddr::new(ip, 0)));
                b
            };
            let v: Vec<_> = l.enderecos.iter().map(|e| item(0, e.bits, e.pronto(), e.automatico(), e.ip))
                .chain(l.roteador.map(IpAddr::from).into_iter().chain(l.roteador6().map(IpAddr::from)).map(|i| item(1, 0, true, false, i)))
                .chain(l.dns().into_iter().map(|i| item(2, 0, true, false, i))).collect();
            let r = v.len() as u64 | u64::from(l.cabo) << 32;
            for (i, m) in v.iter().enumerate().take(curto(c)? as usize) {
                x.copiar_ao_usuario(p, b.checked_add((i * m.len()) as u64).ok_or(Erro::MemoriaInvalida)?, m)?;
            }
            Ok(Ok(r))
        }),
        _ => Err(Erro::ChamadaInvalida),
    }
}

impl Exec {
    /// Entrega o soquete a um programa, ou o fecha se não der.
    fn dar_soquete(&mut self, p: Id, n: u32) -> Result<u64, Erro> {
        let o = self.estado.criar_solto(Tipo::Soquete(n));
        let r = self.estado.abrir(p, o, Tipo::Soquete(n).mapa().tudo, false);
        self.estado.soltar(o);
        if r.is_err() {
            self.fechar_soquete(n);
        }
        r.map(u64::from)
    }
}
