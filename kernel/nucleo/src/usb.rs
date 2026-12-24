//! Aparelhos USB (spec D04): teclado, mouse, disco e hub, ligados e retirados a qualquer hora.
//!
//! Uma thread do kernel cuida das portas e apresenta cada aparelho. Os avisos do controlador chegam
//! pela interrupção; os discos são usados pela dona dos volumes.

use crate::celula::Celula;
use crate::disco::{Disco, Meio, Pedido};
use crate::dispositivo::{Resultado, Troca};
use crate::pci::Lugar;
use crate::processos::{self, com, Exec};
use crate::xhci::{Anel, Aviso, Controlador};
use crate::{arquivos, diga, entrada, relogio, trava};
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use basculante_comum::estado::{Id, Tipo};
use basculante_comum::usb::disco::{self as comandos, Comando, Resposta};
use basculante_comum::usb::mensagem::{self, Mensagem, CERTO, CURTO};
use basculante_comum::usb::ponteiro::{self, Formato};
use basculante_comum::usb::teclado::Teclado;
use basculante_comum::usb::*;
use basculante_comum::PAGINA;

// Posições na página de cada aparelho.
const CONTROLE: usize = 0;
const MAXIMO_CONTROLE: usize = 1024;
const ENVELOPE: usize = 1024;
const RESPOSTA: usize = 1088;
const PEQUENO: usize = 1152;
const RELATORIOS: usize = 2048;
const POR_RELATORIO: usize = 512;
const MAXIMO_FUNCOES: usize = 4;

/// Espera antes de repetir a tecla apertada, e entre as repetições, em pulsos.
const ANTES_DE_REPETIR: u64 = relogio::PULSOS_POR_SEGUNDO / 2;
const ENTRE_REPETICOES: u64 = 2 * relogio::PULSO_COMUM;

/// Um aparelho: controlador, vaga e o número de série que demos, para nunca o confundir com o
/// próximo que ocupar a mesma vaga.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chave {
    c: usize,
    vaga: u8,
    pub serie: u32,
}

enum Uso {
    Teclado { t: Teclado, luzes: u8 },
    Ponteiro(Formato),
    Hub { portas: u8, mudou: bool },
}

/// Uma parte do aparelho que manda relatórios.
struct Funcao {
    ponto: u8,
    interface: u8,
    bytes: u32,
    uso: Uso,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fase {
    Envelope,
    Dados,
    Resposta,
    Fim(Resposta),
}

struct Massa {
    entra: Ponto,
    sai: Ponto,
    interface: u8,
    numero: u32,
    /// Memória do comando atual, e se os dados vêm do disco.
    dados: Option<(u64, u32, bool)>,
    fase: Fase,
}

struct Aparelho {
    serie: u32,
    ligacao: Ligacao,
    /// Hub e porta dele, se não está direto no controlador.
    pai: Option<(u8, u8)>,
    contexto: Troca,
    m: Troca,
    aneis: BTreeMap<u8, Anel>,
    controle: Option<Mensagem>,
    funcoes: Vec<Funcao>,
    massa: Option<Massa>,
}

struct Barramento {
    x: Controlador,
    aparelhos: BTreeMap<u8, Aparelho>,
    /// Portas em que o aparelho não funcionou; só se tenta de novo quando ele sair.
    desistiu: Vec<(Option<(u8, u8)>, u8)>,
}

struct Usb {
    v: Vec<Barramento>,
    serie: u32,
    /// Acorda a thread das portas.
    sinal: Id,
    repete: Option<(u8, u64)>,
}

static USB: Celula<Usb> = Celula::nova(Usb { v: Vec::new(), serie: 0, sinal: 0, repete: None });

enum Saida {
    Tecla(u8, bool),
    Aponta(ponteiro::Aviso),
}

/// Liga o controlador. Os aparelhos são apresentados depois, pela thread.
pub fn abrir(l: Lugar) -> Resultado<()> {
    let x = Controlador::abrir(l)?;
    x.alimentar_portas();
    diga!("USB: controlador xHCI com {} portas", x.portas);
    USB.com(|u| u.v.push(Barramento { x, aparelhos: BTreeMap::new(), desistiu: Vec::new() }));
    Ok(())
}

pub fn ha_controlador() -> bool {
    USB.com(|u| !u.v.is_empty())
}

pub fn iniciar(x: &mut Exec) {
    if ha_controlador() {
        let sinal = x.estado.criar_solto(Tipo::Evento { sinal: true, manual: false });
        USB.com(|u| u.sinal = sinal);
        x.criar_thread_do_kernel(trabalhar).expect("thread do USB");
    }
}

fn no<R>(k: Chave, f: impl FnOnce(&mut Controlador, &mut Aparelho) -> R) -> Option<R> {
    USB.com(|u| {
        let b = u.v.get_mut(k.c)?;
        let a = b.aparelhos.get_mut(&k.vaga).filter(|a| a.serie == k.serie)?;
        Some(f(&mut b.x, a))
    })
}
fn controlador<R>(c: usize, f: impl FnOnce(&mut Controlador) -> R) -> R {
    USB.com(|u| f(&mut u.v[c].x))
}

/// Recebe o que os controladores têm a dizer e entrega teclas e movimentos.
pub fn colher() {
    let (saidas, acordar) = USB.com(|u| {
        let (mut saidas, mut acordar) = (Vec::new(), false);
        for b in &mut u.v {
            for a in b.x.avisos() {
                match a {
                    Aviso::Porta => acordar = true,
                    Aviso::Transferiu(m) => {
                        let vaga = mensagem::aparelho(&m);
                        if let Some(a) = b.aparelhos.get_mut(&vaga) {
                            acordar |= a.receber(&b.x, vaga, m, &mut saidas);
                        }
                    }
                }
            }
        }
        for s in &saidas {
            if let Saida::Tecla(c, solta) = *s {
                let modifica = matches!(c, 0x1d | 0x2a | 0x36 | 0x38 | 0x9d | 0xb8 | 0xdb | 0xdc);
                if !solta && !modifica {
                    u.repete = Some((c, relogio::pulsos() + ANTES_DE_REPETIR));
                } else if u.repete.is_some_and(|r| r.0 == c) {
                    u.repete = None;
                }
                // A thread conta o tempo da repetição e cuida das luzes.
                acordar = true;
            }
        }
        (saidas, if acordar { u.sinal } else { 0 })
    });
    for s in saidas {
        match s {
            Saida::Tecla(c, solta) => entrada::tecla(c, solta),
            Saida::Aponta(a) => entrada::apontar(a),
        }
    }
    if acordar != 0 {
        com(|x| _ = x.estado.mudar_evento(acordar, true));
    }
}

/// A interrupção do controlador.
pub fn atender() {
    assert!(trava::minha());
    colher();
}

impl Aparelho {
    fn por(&mut self, x: &Controlador, vaga: u8, ponto: u8, ms: &[Mensagem]) -> Option<u64> {
        let anel = self.aneis.get_mut(&ponto)?;
        let mut ultimo = 0;
        ms.iter().for_each(|m| ultimo = anel.por(*m));
        x.tocar(vaga, ponto);
        Some(ultimo)
    }

    fn pedir_relatorio(&mut self, x: &Controlador, vaga: u8, i: usize) {
        let (ponto, bytes) = (self.funcoes[i].ponto, self.funcoes[i].bytes);
        let onde = self.m.fisico + (RELATORIOS + i * POR_RELATORIO) as u64;
        self.por(x, vaga, ponto, &[mensagem::dados(onde, bytes, true)]);
    }

    /// Uma transferência terminou. Devolve se a thread das portas precisa olhar.
    fn receber(&mut self, x: &Controlador, vaga: u8, m: Mensagem, saidas: &mut Vec<Saida>) -> bool {
        let (ponto, r) = (mensagem::ponto(&m), mensagem::resultado(&m));
        // De 26 a 28: o anel foi parado por nós.
        if (26..=28).contains(&r) {
            return false;
        }
        let certo = matches!(r, CERTO | CURTO);
        if ponto == 1 {
            self.controle = Some(m);
            return false;
        }
        if let Some(i) = self.funcoes.iter().position(|f| f.ponto == ponto) {
            // Com erro, o ponto para. Se o aparelho saiu, a porta conta.
            if !certo {
                return true;
            }
            let f = &mut self.funcoes[i];
            let n = f.bytes.saturating_sub(mensagem::resto(&m)) as usize;
            let mut b = [0; POR_RELATORIO];
            b[..n].iter_mut().enumerate().for_each(|(k, b)| *b = self.m.ler(RELATORIOS + i * POR_RELATORIO + k));
            match &mut f.uso {
                Uso::Teclado { t, .. } => t.relatorio(&b[..n], |c, s| saidas.push(Saida::Tecla(c, s))),
                Uso::Ponteiro(f) => saidas.extend(f.ler(&b[..n]).map(Saida::Aponta)),
                Uso::Hub { mudou, .. } => {
                    // O próximo aviso só é pedido depois de a thread olhar as portas.
                    *mudou = true;
                    return true;
                }
            }
            self.pedir_relatorio(x, vaga, i);
            return false;
        }
        self.avancar_disco(x, vaga, certo);
        false
    }

    fn mandar_ao_disco(&mut self, x: &Controlador, vaga: u8, c: &Comando, dados: Option<(u64, u32, bool)>) {
        let Some(d) = &mut self.massa else { return };
        d.numero = d.numero.wrapping_add(1);
        (d.dados, d.fase) = (dados, Fase::Envelope);
        let (_, bytes, entra) = dados.unwrap_or_default();
        self.m.por(ENVELOPE, &comandos::envelope(d.numero, bytes, entra, c));
        let ponto = d.sai.numero();
        self.por(x, vaga, ponto, &[mensagem::dados(self.m.fisico + ENVELOPE as u64, 31, true)]);
    }

    /// Envelope, dados e resposta, um depois do outro.
    fn avancar_disco(&mut self, x: &Controlador, vaga: u8, certo: bool) {
        let Some(d) = &mut self.massa else { return };
        d.fase = match (d.fase, d.dados) {
            (Fase::Fim(_), _) => return,
            _ if !certo => Fase::Fim(Resposta::Perdido),
            (Fase::Envelope, Some(_)) => Fase::Dados,
            (Fase::Envelope, None) | (Fase::Dados, _) => Fase::Resposta,
            (Fase::Resposta, _) => {
                Fase::Fim(comandos::resposta(&core::array::from_fn(|i| self.m.ler(RESPOSTA + i)), d.numero))
            }
        };
        let (fase, entra, sai) = (d.fase, d.entra.numero(), d.sai.numero());
        match (fase, d.dados) {
            (Fase::Dados, Some((onde, bytes, vem))) => {
                // Um pedaço não pode atravessar um múltiplo de 64 KiB.
                let (mut de, fim, mut ms) = (onde, onde + u64::from(bytes), Vec::new());
                while de < fim {
                    let ate = fim.min((de & !0xffff) + 0x1_0000);
                    ms.push(mensagem::dados(de, (ate - de) as u32, ate == fim));
                    de = ate;
                }
                self.por(x, vaga, if vem { entra } else { sai }, &ms);
            }
            (Fase::Resposta, _) => {
                self.m.por(RESPOSTA, &[0; 13]);
                self.por(x, vaga, entra, &[mensagem::dados(self.m.fisico + RESPOSTA as u64, 13, true)]);
            }
            _ => {}
        }
    }
}

/// Dorme até `pronto` ou o limite. Só para threads do kernel.
fn ate(ms: u64, sinal: Id, mut pronto: impl FnMut() -> bool) -> bool {
    let fim = relogio::pulsos() + relogio::pulsos_ate(ms) + relogio::PULSO_COMUM;
    loop {
        colher();
        if pronto() {
            return true;
        }
        if relogio::pulsos() > fim {
            return false;
        }
        processos::dormir(sinal, Some(1));
    }
}

fn descansar(ms: u64, sinal: Id) {
    ate(ms, sinal, || false);
}

fn comandar(c: usize, sinal: Id, m: Mensagem) -> Resultado<Mensagem> {
    let onde = controlador(c, |x| x.mandar(m));
    ate(5000, sinal, || controlador(c, |x| x.respondeu(onde)));
    let r = controlador(c, |x| x.resposta(onde)).ok_or("o controlador USB não respondeu")?;
    if mensagem::resultado(&r) == CERTO { Ok(r) } else { Err("o controlador USB recusou um comando") }
}

/// Tira um ponto da falha e descarta o que ele tinha a fazer.
fn soltar_ponto(k: Chave, sinal: Id, ponto: u8) -> Resultado<()> {
    // Um dos dois é o certo, conforme o ponto tenha falhado ou não; o outro é recusado.
    let _ = comandar(k.c, sinal, mensagem::destravar(k.vaga, ponto));
    let _ = comandar(k.c, sinal, mensagem::parar(k.vaga, ponto));
    let onde = no(k, |_, a| a.aneis.get(&ponto).map(Anel::onde)).flatten().ok_or(RETIRADO)?;
    comandar(k.c, sinal, mensagem::mover_anel(k.vaga, ponto, onde)).map(|_| ())
}

const RETIRADO: &str = "o aparelho USB foi retirado";

/// Pedido de controle. Os dados ficam no começo da página do aparelho.
fn controle(k: Chave, sinal: Id, p: [u8; 8]) -> Resultado<()> {
    assert!(usize::from(u16::from_le_bytes([p[6], p[7]])) <= MAXIMO_CONTROLE);
    no(k, |x, a| {
        let (ms, n) = mensagem::controle(p, a.m.fisico + CONTROLE as u64);
        a.controle = None;
        a.por(x, k.vaga, 1, &ms[..n]);
    })
    .ok_or(RETIRADO)?;
    ate(5000, sinal, || no(k, |x, a| a.controle.is_some() || x.morto).unwrap_or(true));
    match no(k, |_, a| a.controle).ok_or(RETIRADO)? {
        Some(m) if matches!(mensagem::resultado(&m), CERTO | CURTO) => Ok(()),
        r => {
            soltar_ponto(k, sinal, 1)?;
            Err(if r.is_some() { "o aparelho USB recusou um pedido" } else { "o aparelho USB não respondeu" })
        }
    }
}

/// Lê uma descrição.
fn descricao(k: Chave, sinal: Id, pedido: [u8; 3], indice: u16, n: usize) -> Resultado<Vec<u8>> {
    let [quem, tipo, numero] = pedido;
    let ([i, j], n) = (indice.to_le_bytes(), n.min(MAXIMO_CONTROLE));
    no(k, |_, a| a.m.por(CONTROLE, &[0; MAXIMO_CONTROLE])).ok_or(RETIRADO)?;
    controle(k, sinal, [quem, 6, numero, tipo, i, j, n as u8, (n >> 8) as u8])?;
    no(k, |_, a| (0..n).map(|i| a.m.ler(CONTROLE + i)).collect()).ok_or(RETIRADO)
}

/// Apresenta um aparelho novo. Se falhar, nada dele fica.
fn adicionar(c: usize, sinal: Id, ligacao: Ligacao, pai: Option<(u8, u8)>) -> Resultado<()> {
    let vaga = mensagem::aparelho(&comandar(c, sinal, mensagem::abrir_vaga())?);
    let feito = (|| {
        let (contexto, m, anel) = (Troca::nova(PAGINA as usize)?, Troca::nova(PAGINA as usize)?, Anel::novo()?);
        let onde = anel.onde();
        let k = USB.com(|u| {
            u.serie += 1;
            let b = &mut u.v[c];
            b.x.por_vaga(vaga, contexto.fisico);
            let a = Aparelho {
                serie: u.serie, ligacao, pai, contexto, m, controle: None, funcoes: Vec::new(), massa: None,
                aneis: BTreeMap::from([(1, anel)]),
            };
            b.aparelhos.insert(vaga, a);
            Chave { c, vaga, serie: u.serie }
        });
        apresentar(k, sinal, ligacao, onde)
    })();
    if feito.is_err() {
        remover(c, sinal, vaga);
    }
    feito
}

fn apresentar(k: Chave, sinal: Id, l: Ligacao, onde: u64) -> Resultado<()> {
    let v = l.velocidade;
    let com_pacote = |n| Ponto { pacote: n, ..Ponto::CONTROLE }.descricao(v, onde);
    let entrada = controlador(k.c, |x| {
        x.descrever(&[(0, &vaga(&l, 1, None)), (1, &com_pacote(v.pacote_inicial()))]);
        x.entrada.fisico
    });
    comandar(k.c, sinal, mensagem::dar_endereco(k.vaga, entrada))?;
    descansar(10, sinal);
    let d = descricao(k, sinal, [0x80, 1, 0], 0, 8)?;
    let pacote = v.pacote(d[7]).ok_or("descrição USB inválida")?;
    if pacote != v.pacote_inicial() {
        controlador(k.c, |x| x.descrever(&[(1, &com_pacote(pacote))]));
        comandar(k.c, sinal, mensagem::corrigir(k.vaga, entrada))?;
    }
    let d = descricao(k, sinal, [0x80, 1, 0], 0, 18)?;
    let (fabricante, modelo) = (u16::from_le_bytes([d[8], d[9]]), u16::from_le_bytes([d[10], d[11]]));
    let hub = d[4] == 9;
    let n = descricao(k, sinal, [0x80, 2, 0], 0, 9)?;
    let b = descricao(k, sinal, [0x80, 2, 0], 0, u16::from_le_bytes([n[2], n[3]]).into())?;
    let (numero, interfaces) = configuracao(&b, v).ok_or("configuração USB inválida")?;

    let (mut funcoes, mut massa, mut pontos) = (Vec::new(), None, Vec::new());
    for i in &interfaces {
        let relata = i.ponto(3, true).filter(|_| funcoes.len() < MAXIMO_FUNCOES);
        let uso = match (i.classe, relata) {
            ([9, 0, 0 | 1], Some(_)) if hub => Some(Uso::Hub { portas: 0, mudou: true }),
            ([3, 1, 1], Some(_)) => Some(Uso::Teclado { t: Teclado::default(), luzes: 0 }),
            // O formato só é conhecido depois, com o aparelho configurado.
            ([3, ..], Some(_)) if i.relatorio > 0 => None,
            ([8, 6, 0x50], _) if massa.is_none() => {
                if let (Some(entra), Some(sai)) = (i.ponto(2, true), i.ponto(2, false)) {
                    pontos.extend([entra, sai]);
                    let fase = Fase::Fim(Resposta::Certo);
                    massa = Some(Massa { entra, sai, interface: i.numero, numero: 0, dados: None, fase });
                }
                continue;
            }
            _ => continue,
        };
        let p = relata.expect("conferido acima");
        pontos.push(p);
        let bytes = (u32::from(p.pacote) * (u32::from(p.rajada) + 1)).min(POR_RELATORIO as u32);
        funcoes.push((i.relatorio, uso, p.numero(), i.numero, bytes));
    }
    if pontos.is_empty() {
        diga!("USB: {fabricante:04x}:{modelo:04x} sem uso conhecido");
    }
    let maior = pontos.iter().map(Ponto::numero).max().unwrap_or(1);
    let mut partes = Vec::new();
    for p in &pontos {
        let anel = Anel::novo()?;
        partes.push((p.numero(), p.descricao(v, anel.onde())));
        no(k, |_, a| a.aneis.insert(p.numero(), anel)).ok_or(RETIRADO)?;
    }
    let configurar = |hub: Option<u8>, partes: &[(u8, [u32; 5])]| {
        let a_vaga = vaga(&l, maior, hub);
        let mut v: Vec<(u8, &[u32])> = alloc::vec![(0, &a_vaga)];
        v.extend(partes.iter().map(|(n, p)| (*n, &p[..])));
        controlador(k.c, |x| x.descrever(&v));
        comandar(k.c, sinal, mensagem::configurar(k.vaga, entrada))
    };
    if !partes.is_empty() {
        configurar(None, &partes)?;
    }
    controle(k, sinal, [0, 9, numero, 0, 0, 0, 0, 0])?;

    for (relatorio, uso, ponto, interface, bytes) in funcoes {
        let uso = match uso {
            Some(Uso::Hub { .. }) => {
                let d = descricao(k, sinal, [0xa0, 0x29, 0], 0, 9)?;
                let portas = d[2].min(15);
                configurar(Some(portas), &[])?;
                for p in 1..=portas {
                    controle(k, sinal, [0x23, 3, 8, 0, p, 0, 0, 0])?;
                }
                descansar(u64::from(d[5]) * 2, sinal);
                diga!("USB: hub {fabricante:04x}:{modelo:04x} com {portas} portas");
                Uso::Hub { portas, mudou: true }
            }
            Some(u) => {
                // Relatório simples, e só quando algo muda. Quem não tem a escolha recusa.
                controle(k, sinal, [0x21, 0x0b, 0, 0, interface, 0, 0, 0])?;
                let _ = controle(k, sinal, [0x21, 0x0a, 0, 0, interface, 0, 0, 0]);
                diga!("USB: teclado {fabricante:04x}:{modelo:04x}");
                u
            }
            None => {
                let b = descricao(k, sinal, [0x81, 0x22, 0], interface.into(), relatorio.into())?;
                let Some(f) = ponteiro::formato(&b) else { continue };
                let _ = controle(k, sinal, [0x21, 0x0b, 1, 0, interface, 0, 0, 0]);
                let _ = controle(k, sinal, [0x21, 0x0a, 0, 0, interface, 0, 0, 0]);
                diga!("USB: mouse {fabricante:04x}:{modelo:04x}");
                Uso::Ponteiro(f)
            }
        };
        no(k, |x, a| {
            a.funcoes.push(Funcao { ponto, interface, bytes, uso });
            // O do hub começa quando a thread olhar as portas dele.
            if !matches!(a.funcoes.last(), Some(Funcao { uso: Uso::Hub { .. }, .. })) {
                a.pedir_relatorio(x, k.vaga, a.funcoes.len() - 1);
            }
        })
        .ok_or(RETIRADO)?;
    }
    if massa.is_some() {
        no(k, |_, a| a.massa = massa).ok_or(RETIRADO)?;
        let d = estrear_disco(k, sinal)?;
        diga!("USB: disco {fabricante:04x}:{modelo:04x}, {} setores", d.setores);
        arquivos::chegou_disco(d, k);
    }
    Ok(())
}

/// Esquece o aparelho e os que estão atrás dele. O disco que ele era passa a dar erro.
fn remover(c: usize, sinal: Id, vaga: u8) {
    let filhos: Vec<u8> = USB.com(|u| {
        u.v[c].aparelhos.iter().filter(|(_, a)| a.pai.is_some_and(|p| p.0 == vaga)).map(|a| *a.0).collect()
    });
    // No máximo cinco níveis, garantidos por `Ligacao::atras`.
    filhos.into_iter().for_each(|f| remover(c, sinal, f));
    let fechou = comandar(c, sinal, mensagem::fechar_vaga(vaga)).is_ok();
    let Some(mut a) = USB.com(|u| {
        u.v[c].x.por_vaga(vaga, 0);
        u.v[c].aparelhos.remove(&vaga)
    }) else {
        return;
    };
    for f in &mut a.funcoes {
        if let Uso::Teclado { t, .. } = &mut f.uso {
            let mut soltas = Vec::new();
            t.soltar(|c, _| soltas.push(c));
            soltas.into_iter().for_each(|c| entrada::tecla(c, true));
            USB.com(|u| u.repete = None);
        }
    }
    if a.massa.is_some() {
        arquivos::saiu_disco(Chave { c, vaga, serie: a.serie });
    }
    // Se o controlador não confirmou, ele ainda pode usar esta memória.
    if fechou {
        a.contexto.devolver();
        a.m.devolver();
        a.aneis.into_values().for_each(Anel::devolver);
    }
}

// Discos.

/// Um disco USB, do jeito que o resto do kernel vê os discos.
pub struct Pendrive {
    k: Chave,
    /// O que acorda quem espera por este disco.
    pub sinal: Id,
    pedido: Pedido,
}

impl Pendrive {
    pub fn oferecer(&mut self, p: Pedido) {
        self.pedido = p;
        let dados = match p {
            Pedido::Guardar => None,
            Pedido::Ler { onde, bytes, .. } => Some((onde, bytes, true)),
            Pedido::Gravar { onde, bytes, .. } => Some((onde, bytes, false)),
        };
        no(self.k, |x, a| a.mandar_ao_disco(x, self.k.vaga, &comandos::pedir(p), dados));
    }

    pub fn pronto(&self) -> bool {
        colher();
        fim(self.k).is_none_or(|f| f.is_some())
    }

    pub fn colher(&mut self) -> Resultado<()> {
        for _ in 0..3 {
            match fim(self.k).ok_or(RETIRADO)?.ok_or("o disco USB não respondeu")? {
                Resposta::Certo => return Ok(()),
                Resposta::Falhou => match motivo(self.k, self.sinal)? {
                    // Nem todo disco tem o que guardar.
                    5 if self.pedido == Pedido::Guardar => return Ok(()),
                    // Algo mudou no disco, ou ele estava acordando: vale tentar de novo.
                    2 | 6 => descansar(50, self.sinal),
                    _ => return Err("o disco informou erro"),
                },
                Resposta::Perdido => recomecar(self.k, self.sinal)?,
            }
            self.oferecer(self.pedido);
            ate(30_000, self.sinal, || fim(self.k).is_none_or(|f| f.is_some()));
        }
        Err("o disco USB continua falhando")
    }
}

/// `None` se o aparelho não existe mais; por dentro, o resultado, se já terminou.
fn fim(k: Chave) -> Option<Option<Resposta>> {
    no(k, |x, a| match a.massa.as_ref().map(|d| d.fase) {
        Some(Fase::Fim(r)) => Some(r),
        _ if x.morto => Some(Resposta::Perdido),
        _ => None,
    })
}

/// Um comando com até 64 bytes de resposta, que ficam em `PEQUENO`.
fn perguntar(k: Chave, sinal: Id, c: &Comando, bytes: u32) -> Resultado<Resposta> {
    no(k, |x, a| {
        a.m.por(PEQUENO, &[0; 64]);
        let onde = a.m.fisico + PEQUENO as u64;
        a.mandar_ao_disco(x, k.vaga, c, (bytes > 0).then_some((onde, bytes, true)));
    });
    ate(10_000, sinal, || fim(k).is_none_or(|f| f.is_some()));
    match fim(k).ok_or(RETIRADO)? {
        Some(Resposta::Perdido) | None => {
            recomecar(k, sinal)?;
            Ok(Resposta::Perdido)
        }
        Some(r) => Ok(r),
    }
}

fn pequeno<const N: usize>(k: Chave) -> Resultado<[u8; N]> {
    no(k, |_, a| core::array::from_fn(|i| a.m.ler(PEQUENO + i))).ok_or(RETIRADO)
}

fn motivo(k: Chave, sinal: Id) -> Resultado<u8> {
    match perguntar(k, sinal, &comandos::motivo(), 18)? {
        Resposta::Certo => Ok(comandos::tipo_do_motivo(&pequeno(k)?)),
        _ => Err("o disco USB não explicou a falha"),
    }
}

/// Volta os dois lados ao começo depois de um desencontro.
fn recomecar(k: Chave, sinal: Id) -> Resultado<()> {
    let (entra, sai, interface) =
        no(k, |_, a| a.massa.as_ref().map(|d| (d.entra, d.sai, d.interface))).flatten().ok_or(RETIRADO)?;
    // O controlador para antes, para nada antigo escrever na memória de um pedido novo.
    soltar_ponto(k, sinal, entra.numero())?;
    soltar_ponto(k, sinal, sai.numero())?;
    controle(k, sinal, [0x21, 0xff, 0, 0, interface, 0, 0, 0])?;
    for p in [entra, sai] {
        controle(k, sinal, [2, 1, 0, 0, p.endereco, 0, 0, 0])?;
    }
    no(k, |_, a| a.massa.as_mut().map(|d| d.fase = Fase::Fim(Resposta::Certo)));
    Ok(())
}

fn estrear_disco(k: Chave, sinal: Id) -> Resultado<Disco> {
    if perguntar(k, sinal, &comandos::identificar(), 36)? != Resposta::Certo || pequeno::<1>(k)?[0] & 31 != 0 {
        return Err("tipo de disco USB sem suporte");
    }
    // Discos de verdade levam alguns segundos para acordar.
    let mut pronto = false;
    for _ in 0..50 {
        pronto = perguntar(k, sinal, &comandos::pronto(), 0)? == Resposta::Certo;
        if pronto {
            break;
        }
        let _ = motivo(k, sinal);
        descansar(100, sinal);
    }
    if !pronto || perguntar(k, sinal, &comandos::capacidade(), 8)? != Resposta::Certo {
        return Err("o disco USB não ficou pronto");
    }
    let (setores, bytes) = match comandos::tamanho_do_disco(&pequeno(k)?) {
        Some(t) => t,
        None if perguntar(k, sinal, &comandos::capacidade_grande(), 32)? == Resposta::Certo => {
            comandos::tamanho_grande(&pequeno(k)?)
        }
        None => return Err("o disco USB não disse o tamanho"),
    };
    if bytes != 512 {
        return Err("disco USB com setores que não são de 512 bytes");
    }
    // A dona dos volumes troca o sinal pelo dela.
    Disco::novo(Meio::Usb(Pendrive { k, sinal, pedido: Pedido::Guardar }), setores, true)
}

// Portas.

extern "C" fn trabalhar() -> ! {
    processos::recolher();
    let sinal = USB.com(|u| u.sinal);
    loop {
        let n = USB.com(|u| u.v.len());
        for c in 0..n {
            (1..=controlador(c, |x| x.portas)).for_each(|p| olhar_porta(c, sinal, p));
            olhar_hubs(c, sinal);
            acender(c, sinal);
        }
        let agora = relogio::pulsos();
        let (repetir, limite) = USB.com(|u| {
            let Some((c, quando)) = &mut u.repete else { return (None, None) };
            let vez = agora >= *quando;
            if vez {
                *quando = agora + ENTRE_REPETICOES;
            }
            (vez.then_some(*c), Some(*quando - agora))
        });
        repetir.into_iter().for_each(|c| entrada::tecla(c, false));
        processos::dormir(sinal, limite);
        colher();
    }
}

fn na_porta(c: usize, pai: Option<(u8, u8)>, raiz: u8) -> Option<u8> {
    USB.com(|u| {
        let achou = |a: &Aparelho| a.pai == pai && a.ligacao.raiz == raiz;
        u.v[c].aparelhos.iter().find(|(_, a)| achou(a)).map(|(v, _)| *v)
    })
}

/// Tenta algumas vezes: aparelhos de verdade às vezes falham logo depois de ligados.
fn tentar(c: usize, sinal: Id, lugar: (Option<(u8, u8)>, u8), mut uma: impl FnMut() -> Resultado<()>) {
    let mut r = Ok(());
    for _ in 0..3 {
        r = uma();
        if r.is_ok() {
            return;
        }
        descansar(100, sinal);
    }
    if let Err(m) = r {
        diga!("USB: porta {}: {m}", lugar.0.map_or(lugar.1, |p| p.1));
        USB.com(|u| u.v[c].desistiu.push(lugar));
    }
}

fn olhar_porta(c: usize, sinal: Id, p: u8) {
    let porta = controlador(c, |x| x.porta(p));
    let atual = na_porta(c, None, p);
    let lugar = (None, p);
    if porta.trocou() || !porta.ligada() {
        controlador(c, |x| x.confirmar_porta(p));
        USB.com(|u| u.v[c].desistiu.retain(|d| *d != lugar));
        if let Some(v) = atual {
            remover(c, sinal, v);
            diga!("USB: aparelho retirado da porta {p}");
        }
    } else if atual.is_some() {
        return;
    }
    if !porta.ligada() || USB.com(|u| u.v[c].desistiu.contains(&lugar)) {
        return;
    }
    tentar(c, sinal, lugar, || {
        // Contato firme antes de conversar.
        descansar(100, sinal);
        let estado = || controlador(c, |x| x.porta(p));
        if !estado().ligada() {
            return Ok(());
        }
        // As portas rápidas já se entendem sozinhas; as outras precisam ser reiniciadas.
        if !estado().pronta() {
            controlador(c, |x| x.reiniciar_porta(p));
            if !ate(1000, sinal, || estado().pronta()) {
                return Err("a porta USB não reiniciou");
            }
        }
        descansar(20, sinal);
        controlador(c, |x| x.confirmar_porta(p));
        let velocidade = estado().velocidade().ok_or("velocidade USB desconhecida")?;
        let r = adicionar(c, sinal, Ligacao { raiz: p, rota: 0, velocidade, tradutor: None }, None);
        if r.is_err() {
            controlador(c, |x| x.reiniciar_porta(p));
        }
        r
    });
}

fn olhar_hubs(c: usize, sinal: Id) {
    // Um hub recém-achado entra na lista e é olhado na mesma vez.
    while let Some((k, i, portas, l)) = USB.com(|u| {
        u.v[c].aparelhos.iter_mut().find_map(|(vaga, a)| {
            let (serie, l) = (a.serie, a.ligacao);
            a.funcoes.iter_mut().enumerate().find_map(|(i, f)| match &mut f.uso {
                Uso::Hub { portas, mudou } if *mudou => {
                    *mudou = false;
                    Some((Chave { c, vaga: *vaga, serie }, i, *portas, l))
                }
                _ => None,
            })
        })
    }) {
        for p in 1..=portas {
            // Se o hub saiu, a porta dele conta depois.
            if olhar_porta_do_hub(k, sinal, l, p).is_err() {
                break;
            }
        }
        no(k, |x, a| a.pedir_relatorio(x, k.vaga, i));
    }
}

fn olhar_porta_do_hub(k: Chave, sinal: Id, l: Ligacao, p: u8) -> Resultado<()> {
    const LIGADA: u32 = 1;
    const TROCOU: u32 = 1 << 16;
    const REINICIOU: u32 = 1 << 20;
    let estado = || -> Resultado<u32> {
        controle(k, sinal, [0xa3, 0, 0, 0, p, 0, 4, 0])?;
        no(k, |_, a| a.m.ler(CONTROLE)).ok_or(RETIRADO)
    };
    let confirmar = |e: u32| -> Resultado<()> {
        (16..=20).filter(|b| e >> b & 1 != 0).try_for_each(|b| controle(k, sinal, [0x23, 1, b, 0, p, 0, 0, 0]))
    };
    let (e, lugar) = (estado()?, (Some((k.vaga, p)), l.raiz));
    confirmar(e)?;
    let atual = na_porta(k.c, lugar.0, l.raiz);
    if e & TROCOU != 0 || e & LIGADA == 0 {
        USB.com(|u| u.v[k.c].desistiu.retain(|d| *d != lugar));
        if let Some(v) = atual {
            remover(k.c, sinal, v);
            diga!("USB: aparelho retirado da porta {p} do hub");
        }
    } else if atual.is_some() {
        return Ok(());
    }
    if e & LIGADA == 0 || USB.com(|u| u.v[k.c].desistiu.contains(&lugar)) {
        return Ok(());
    }
    tentar(k.c, sinal, lugar, || {
        descansar(100, sinal);
        controle(k, sinal, [0x23, 3, 4, 0, p, 0, 0, 0])?;
        let mut e = 0;
        for _ in 0..20 {
            descansar(20, sinal);
            e = estado()?;
            if e & REINICIOU != 0 {
                break;
            }
        }
        confirmar(e)?;
        if e & LIGADA == 0 {
            return Ok(());
        }
        if e & 2 == 0 {
            return Err("a porta do hub não reiniciou");
        }
        let v = if e & 1 << 9 != 0 { Velocidade::Baixa } else if e & 1 << 10 != 0 { Velocidade::Alta } else { Velocidade::Cheia };
        let nova = l.atras(k.vaga, p, v).ok_or("hubs demais em sequência")?;
        adicionar(k.c, sinal, nova, lugar.0)
    });
    Ok(())
}

/// Acerta a luz de maiúsculas dos teclados.
fn acender(c: usize, sinal: Id) {
    let quer = u8::from(entrada::maiusculas()) << 1;
    let lista: Vec<_> = USB.com(|u| {
        let mut v = Vec::new();
        for (vaga, a) in &mut u.v[c].aparelhos {
            for f in &mut a.funcoes {
                if let Uso::Teclado { luzes, .. } = &mut f.uso {
                    if core::mem::replace(luzes, quer) != quer {
                        v.push((Chave { c, vaga: *vaga, serie: a.serie }, f.interface));
                    }
                }
            }
        }
        v
    });
    for (k, interface) in lista {
        no(k, |_, a| a.m.gravar(CONTROLE, quer));
        // Teclado sem luzes recusa, e tudo bem.
        let _ = controle(k, sinal, [0x21, 9, 0, 2, interface, 0, 1, 0]);
    }
}
