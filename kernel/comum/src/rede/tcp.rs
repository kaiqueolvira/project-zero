//! Uma conexão TCP (spec R01): RFC 9293, com as RFCs 5681, 6298, 6675, 7323 (só a escala) e 2018.
//!
//! Não sabe de placas nem de rotas: recebe segmentos e a hora, e devolve segmentos.

use super::formato::{n16, n32, soma_com_enderecos, TCP};
use super::Falha;
use alloc::collections::VecDeque;
use alloc::vec::Vec;
use core::net::SocketAddr;

pub const FIM: u8 = 1;
pub const SYN: u8 = 2;
pub const RST: u8 = 4;
pub const PSH: u8 = 8;
pub const ACK: u8 = 16;

/// Quanto cabe esperando em cada sentido.
pub const CABE: usize = 256 << 10;
/// Potência que multiplica a janela que anunciamos.
const ESCALA: u8 = 3;
const RTO_INICIAL: u64 = 1000;
const RTO_MINIMO: u64 = 300;
const RTO_MAXIMO: u64 = 60_000;
/// Uma confirmação sozinha espera este tanto, para talvez ir junto com dados.
const ATRASO_DO_ACK: u64 = 40;
const TENTATIVAS: u32 = 10;
const TENTATIVAS_AO_LIGAR: u32 = 4;
/// Quanto dura o fim, para um segmento perdido não cair em outra conexão.
const ESPERA_FINAL: u64 = 60_000;
/// Fechado pelo programa, o outro lado tem este tempo para terminar.
const ESPERA_ORFAO: u64 = 120_000;
const MAXIMO_FORA_DE_ORDEM: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    SynEnviado,
    SynRecebido,
    Ligada,
    /// Já mandamos o fim: esperando a confirmação dele, e depois o fim do outro.
    Fim1,
    Fim2,
    /// Os dois mandaram o fim ao mesmo tempo.
    Encerrando,
    EsperaFinal,
    /// O outro terminou primeiro.
    OutroFechou,
    UltimoAck,
    Fechada,
}
use Estado::*;

/// Um segmento que chegou, já com a soma conferida.
pub struct Segmento<'a> {
    pub de: u16,
    pub para: u16,
    pub seq: u32,
    pub ack: u32,
    pub sinais: u8,
    pub janela: u16,
    pub mss: Option<u16>,
    pub escala: Option<u8>,
    pub aceita_sack: bool,
    pub sack: Vec<(u32, u32)>,
    pub dados: &'a [u8],
}

impl<'a> Segmento<'a> {
    pub fn ler(b: &'a [u8]) -> Option<Self> {
        let n = usize::from(*b.get(12)? >> 4) * 4;
        let dados = b.get(n..).filter(|_| n >= 20)?;
        let mut s = Segmento {
            de: n16(b, 0)?, para: n16(b, 2)?, seq: n32(b, 4)?, ack: n32(b, 8)?, sinais: b[13], janela: n16(b, 14)?,
            mss: None, escala: None, aceita_sack: false, sack: Vec::new(), dados,
        };
        let mut o = &b[20..n];
        while let [tipo, resto @ ..] = o {
            match tipo {
                0 => break,
                1 => {
                    o = resto;
                    continue;
                }
                _ => {}
            }
            let m = usize::from(*resto.first()?);
            let v = o.get(2..m)?;
            match (tipo, v.len()) {
                (2, 2) => s.mss = n16(v, 0),
                (3, 1) => s.escala = Some(v[0].min(14)),
                (4, 0) => s.aceita_sack = true,
                (5, _) => s.sack = v.as_chunks::<8>().0.iter().filter_map(|p| Some((n32(p, 0)?, n32(p, 4)?))).collect(),
                _ => {}
            }
            o = &o[m..];
        }
        Some(s)
    }

    pub fn tem(&self, sinal: u8) -> bool {
        self.sinais & sinal != 0
    }
    /// Quantos números de sequência ocupa.
    fn tamanho(&self) -> u32 {
        self.dados.len() as u32 + u32::from(self.tem(SYN)) + u32::from(self.tem(FIM))
    }
}

/// `a` vem antes de `b`, na conta que dá a volta.
fn antes(a: u32, b: u32) -> bool {
    (a.wrapping_sub(b) as i32) < 0
}
fn ate(a: u32, b: u32) -> bool {
    !antes(b, a)
}
fn maior(a: u32, b: u32) -> u32 {
    if antes(a, b) { b } else { a }
}

/// Monta um segmento avulso, com a soma.
#[allow(clippy::too_many_arguments)]
pub fn fazer(de: SocketAddr, para: SocketAddr, seq: u32, ack: u32, sinais: u8, janela: u16, opcoes: &[u8], dados: &[&[u8]]) -> Vec<u8> {
    debug_assert!(opcoes.len().is_multiple_of(4) && opcoes.len() <= 40);
    let mut b = Vec::with_capacity(20 + opcoes.len() + dados.iter().map(|d| d.len()).sum::<usize>());
    b.extend(de.port().to_be_bytes());
    b.extend(para.port().to_be_bytes());
    b.extend(seq.to_be_bytes());
    b.extend(ack.to_be_bytes());
    b.extend([(5 + opcoes.len() as u8 / 4) << 4, sinais]);
    b.extend(janela.to_be_bytes());
    b.extend([0; 4]);
    b.extend(opcoes);
    dados.iter().for_each(|d| b.extend(*d));
    let s = soma_com_enderecos(&de.ip(), &para.ip(), TCP, &b);
    b[16..18].copy_from_slice(&s.to_be_bytes());
    b
}

/// A resposta a um segmento que não é de ninguém.
pub fn recusar(meu: SocketAddr, dele: SocketAddr, s: &Segmento) -> Option<Vec<u8>> {
    if s.tem(RST) {
        return None;
    }
    Some(if s.tem(ACK) {
        fazer(meu, dele, s.ack, 0, RST, 0, &[], &[])
    } else {
        fazer(meu, dele, 0, s.seq.wrapping_add(s.tamanho()), RST | ACK, 0, &[], &[])
    })
}

pub struct Tcp {
    pub local: SocketAddr,
    pub remoto: SocketAddr,
    pub estado: Estado,
    pub falha: Option<Falha>,
    /// Não junta pedaços pequenos.
    pub sem_atraso: bool,
    /// Foi o outro que ligou.
    pub veio_de_fora: bool,

    // O que mandamos. `saida` começa em `una`, o primeiro byte ainda não confirmado.
    saida: VecDeque<u8>,
    una: u32,
    proximo: u32,
    /// O maior número já mandado; `proximo` volta atrás quando algo se perde.
    maior: u32,
    janela: u32,
    janela_de: (u32, u32),
    escala: u8,
    minha_escala_vale: bool,
    mss: u32,
    fim_pedido: bool,
    /// O fim já foi ao menos uma vez.
    fim_mandado: bool,

    congestao: u32,
    limiar: u32,
    repetidos: u32,
    sack: bool,
    /// Trechos que o outro já tem além de `una`.
    confirmados: Vec<(u32, u32)>,
    /// Recuperando uma perda até este número; o próximo a repetir é `repetir`.
    recupera: Option<u32>,
    repetir: u32,

    rto: u64,
    media: Option<(u64, u64)>,
    medindo: Option<(u32, u64)>,
    prazo: Option<u64>,
    tentativas: u32,

    // O que chegou.
    entrada: VecDeque<u8>,
    espera: u32,
    fora: Vec<(u32, Vec<u8>)>,
    fim_dele: Option<u32>,
    /// Até onde já dissemos que ele pode mandar.
    anunciado: u32,
    ack_ate: Option<u64>,
    por_confirmar: u32,
    ack_agora: bool,

    acaba: Option<u64>,
}

type Saida = Vec<Vec<u8>>;

impl Tcp {
    fn nova(local: SocketAddr, remoto: SocketAddr, inicial: u32, mss: u32, estado: Estado) -> Self {
        Tcp {
            local, remoto, estado, falha: None, sem_atraso: false, veio_de_fora: estado == SynRecebido,
            saida: VecDeque::new(), una: inicial, proximo: inicial, maior: inicial, janela: 0, janela_de: (0, 0),
            escala: 0, minha_escala_vale: false, mss, fim_pedido: false, fim_mandado: false,
            congestao: 0, limiar: u32::MAX, repetidos: 0, sack: false, confirmados: Vec::new(), recupera: None, repetir: 0,
            rto: RTO_INICIAL, media: None, medindo: None, prazo: None, tentativas: 0,
            entrada: VecDeque::new(), espera: 0, fora: Vec::new(), fim_dele: None, anunciado: 0, ack_ate: None,
            por_confirmar: 0, ack_agora: false, acaba: None,
        }
    }

    /// Liga para alguém. `mss` é o maior pedaço que cabe no caminho.
    pub fn ativa(local: SocketAddr, remoto: SocketAddr, inicial: u32, mss: u32, agora: u64, s: &mut Saida) -> Self {
        let mut t = Self::nova(local, remoto, inicial, mss, SynEnviado);
        t.mandar_syn(agora, s);
        t
    }

    /// Responde a quem ligou.
    pub fn passiva(local: SocketAddr, remoto: SocketAddr, inicial: u32, mss: u32, p: &Segmento, agora: u64, s: &mut Saida) -> Self {
        let mut t = Self::nova(local, remoto, inicial, mss, SynRecebido);
        t.aceitar_syn(p);
        t.mandar_syn(agora, s);
        t
    }

    fn aceitar_syn(&mut self, p: &Segmento) {
        self.espera = p.seq.wrapping_add(1);
        self.anunciado = self.espera;
        self.mss = self.mss.min(p.mss.unwrap_or(536).max(64).into());
        self.sack = p.aceita_sack;
        // A escala só vale se os dois a mandarem.
        self.escala = p.escala.unwrap_or(0);
        self.janela = p.janela.into();
        self.janela_de = (p.seq, p.ack);
        self.minha_escala_vale = p.escala.is_some();
    }

    fn mandar_syn(&mut self, agora: u64, s: &mut Saida) {
        let resposta = self.estado == SynRecebido;
        let m = (self.mss as u16).to_be_bytes();
        let mut o = alloc::vec![2, 4, m[0], m[1]];
        if !resposta || self.sack {
            o.extend([1, 1, 4, 2]);
        }
        if !resposta || self.minha_escala_vale {
            o.extend([1, 3, 3, ESCALA]);
        }
        let (ack, sinais) = if resposta { (self.espera, SYN | ACK) } else { (0, SYN) };
        // Nestes segmentos a janela vai sem escala.
        s.push(fazer(self.local, self.remoto, self.una, ack, sinais, u16::MAX, &o, &[]));
        self.anunciado = self.espera.wrapping_add(u16::MAX.into());
        self.proximo = self.una.wrapping_add(1);
        self.maior = self.proximo;
        if self.tentativas == 0 {
            self.medindo = Some((self.proximo, agora));
        }
        self.prazo = Some(agora + self.rto);
    }

    // --- o que o programa faz ---

    /// Quanto dá para ler já, e se o outro terminou.
    pub fn a_ler(&self) -> (usize, bool) {
        let acabou = matches!(self.estado, Encerrando | EsperaFinal | OutroFechou | UltimoAck | Fechada);
        (self.entrada.len(), acabou)
    }
    pub fn espaco(&self) -> usize {
        if matches!(self.estado, Ligada | OutroFechou) && !self.fim_pedido { CABE - self.saida.len() } else { 0 }
    }
    pub fn fim_pedido(&self) -> bool {
        self.fim_pedido
    }

    pub fn ler(&mut self, b: &mut [u8], tirar: bool, s: &mut Saida) -> usize {
        let n = self.entrada.len().min(b.len());
        self.entrada.iter().zip(&mut b[..n]).for_each(|(x, y)| *y = *x);
        if tirar {
            self.entrada.drain(..n);
            // Avisa que há lugar de novo, mas só quando vale a pena.
            let livre = self.espera.wrapping_add(self.cabe()).wrapping_sub(self.anunciado) as i32;
            if matches!(self.estado, Ligada | Fim1 | Fim2) && livre >= (2 * self.mss).min(CABE as u32 / 2) as i32 {
                self.confirmar(s);
            }
        }
        n
    }

    pub fn gravar(&mut self, b: &[u8], agora: u64, s: &mut Saida) -> usize {
        let n = self.espaco().min(b.len());
        self.saida.extend(&b[..n]);
        self.enviar(agora, s);
        n
    }

    /// Não haverá mais nada nosso.
    pub fn terminar(&mut self, agora: u64, s: &mut Saida) {
        if !self.fim_pedido && matches!(self.estado, Ligada | OutroFechou | SynRecebido) {
            self.fim_pedido = true;
            if self.estado != SynRecebido {
                self.estado = if self.estado == Ligada { Fim1 } else { UltimoAck };
            }
            self.enviar(agora, s);
        }
    }

    /// O programa largou a conexão. Com dados sem ler, o outro precisa saber que se perderam.
    pub fn largar(&mut self, agora: u64, s: &mut Saida) {
        if self.estado == SynEnviado {
            self.fechar(None);
        } else if !self.entrada.is_empty() {
            self.abortar(s);
        } else {
            self.terminar(agora, s);
            if self.estado != EsperaFinal {
                self.acaba = Some(agora + ESPERA_ORFAO);
            }
        }
    }

    pub fn abortar(&mut self, s: &mut Saida) {
        if !matches!(self.estado, SynEnviado | EsperaFinal | Fechada) {
            s.push(fazer(self.local, self.remoto, self.proximo, self.espera, RST | ACK, 0, &[], &[]));
        }
        self.fechar(Some(Falha::Abortada));
    }

    /// Acaba sem avisar o outro lado.
    pub fn desistir(&mut self, f: Falha) {
        self.fechar(Some(f));
    }

    /// Se `seq` é de algo nosso ainda não confirmado. Avisos sobre outros números são falsos.
    pub fn a_caminho(&self, seq: u32) -> bool {
        ate(self.una, seq) && antes(seq, self.maior)
    }

    fn fechar(&mut self, f: Option<Falha>) {
        self.estado = Fechada;
        self.falha = self.falha.or(f);
        (self.prazo, self.ack_ate, self.acaba) = (None, None, None);
        self.saida = VecDeque::new();
        self.fora = Vec::new();
    }

    /// O caminho não deixa passar pedaços tão grandes.
    pub fn encolher(&mut self, mss: u32, agora: u64, s: &mut Saida) {
        if mss < self.mss && !matches!(self.estado, SynEnviado | SynRecebido | Fechada) {
            self.mss = mss.max(64);
            self.proximo = self.una;
            (self.medindo, self.recupera) = (None, None);
            self.enviar(agora, s);
        }
    }

    // --- mandar ---

    fn cabe(&self) -> u32 {
        (CABE - self.entrada.len().min(CABE)) as u32
    }

    fn anunciar(&mut self) -> u16 {
        // Nunca puxa de volta o que já foi prometido.
        let ate_onde = maior(self.espera.wrapping_add(self.cabe()), self.anunciado);
        let n = ate_onde.wrapping_sub(self.espera);
        let e = if self.minha_escala_vale { ESCALA } else { 0 };
        let v = (n >> e).min(u16::MAX.into());
        self.anunciado = maior(self.anunciado, self.espera.wrapping_add(v << e));
        v as u16
    }

    fn mandar(&mut self, seq: u32, n: u32, sinais: u8, s: &mut Saida) {
        let mut o = Vec::new();
        if self.sack && !self.fora.is_empty() {
            let mut blocos: Vec<(u32, u32)> = Vec::new();
            for (q, d) in &self.fora {
                let fim = q.wrapping_add(d.len() as u32);
                match blocos.last_mut() {
                    Some(b) if ate(*q, b.1) => b.1 = maior(b.1, fim),
                    _ => blocos.push((*q, fim)),
                }
            }
            let quantos = blocos.len().min(3);
            o.extend([1, 1, 5, 2 + 8 * quantos as u8]);
            // Os mais adiantados importam mais: são os que ele ainda pode não saber.
            for (a, b) in blocos.iter().rev().take(quantos) {
                o.extend(a.to_be_bytes());
                o.extend(b.to_be_bytes());
            }
        }
        let janela = self.anunciar();
        self.fim_mandado |= sinais & FIM != 0;
        // Sem dados, o número pode ser o do fim, que não está na fila.
        let de = if n == 0 { 0 } else { seq.wrapping_sub(self.una) as usize };
        let (a, b) = self.saida.as_slices();
        let fim = de + n as usize;
        let p1 = &a[de.min(a.len())..fim.min(a.len())];
        let p2 = &b[de.saturating_sub(a.len())..fim.saturating_sub(a.len())];
        s.push(fazer(self.local, self.remoto, seq, self.espera, sinais | ACK, janela, &o, &[p1, p2]));
        // Todo segmento leva a confirmação.
        (self.ack_ate, self.por_confirmar, self.ack_agora) = (None, 0, false);
    }

    fn confirmar(&mut self, s: &mut Saida) {
        self.mandar(self.maior, 0, 0, s);
    }

    fn sabidos(&self) -> u32 {
        self.confirmados.iter().map(|(a, b)| b.wrapping_sub(*a)).sum()
    }

    /// O próximo trecho perdido a repetir.
    fn buraco(&self) -> Option<(u32, u32)> {
        let r = self.recupera?;
        let mut q = maior(self.repetir, self.una);
        // Sem a lista do outro, só se sabe que o primeiro se perdeu.
        let limite = if self.sack { self.confirmados.last()?.0 } else { self.una.wrapping_add(self.mss) };
        for (a, b) in &self.confirmados {
            if ate(*a, q) && antes(q, *b) {
                q = *b;
            }
        }
        let limite = self.confirmados.iter().map(|c| c.0).find(|a| antes(q, *a)).unwrap_or(limite);
        let dados = self.una.wrapping_add(self.saida.len() as u32);
        let fim = [limite, r, dados, q.wrapping_add(self.mss)].into_iter().reduce(|a, b| if antes(a, b) { a } else { b })?;
        antes(q, fim).then(|| (q, fim.wrapping_sub(q)))
    }

    /// Bytes que ainda devem estar na rede.
    fn no_ar(&self) -> u32 {
        let voo = self.proximo.wrapping_sub(self.una);
        let mut perdidos = 0;
        if let (Some(_), Some(ultimo)) = (self.recupera, self.confirmados.last()) {
            // Os buracos que ainda não repetimos não estão mais lá.
            let mut q = maior(self.repetir, self.una);
            for (a, b) in &self.confirmados {
                if antes(q, *a) {
                    perdidos += a.wrapping_sub(q);
                }
                q = maior(q, *b);
            }
            debug_assert!(ate(ultimo.1, q));
        }
        voo.saturating_sub(self.sabidos()).saturating_sub(perdidos)
    }

    /// Manda tudo o que as janelas deixam.
    pub fn enviar(&mut self, agora: u64, s: &mut Saida) {
        if !matches!(self.estado, Ligada | OutroFechou | Fim1 | Encerrando | UltimoAck) {
            return;
        }
        loop {
            let ar = self.no_ar();
            if let Some((q, n)) = self.buraco() {
                if ar > 0 && ar + n > self.congestao {
                    break;
                }
                self.medindo = None;
                self.repetir = q.wrapping_add(n);
                self.mandar(q, n, 0, s);
                self.prazo = Some(agora + self.rto);
                continue;
            }
            let voo = self.proximo.wrapping_sub(self.una);
            let feitos = (voo as usize).min(self.saida.len()) as u32;
            let resto = self.saida.len() as u32 - feitos;
            let cabe = self.congestao.saturating_sub(ar).min(self.janela.saturating_sub(voo));
            let n = resto.min(cabe).min(self.mss);
            if n > 0 {
                let ultimo = n == resto;
                // Um pedaço pequeno espera, se há algo a caminho: ou enche, ou vai com a resposta.
                if n < self.mss && voo > 0 && (!ultimo || !(self.sem_atraso || self.fim_pedido)) {
                    break;
                }
                let sinais = if ultimo { PSH } else { 0 } | if ultimo && self.fim_pedido { FIM } else { 0 };
                let q = self.proximo;
                self.mandar(q, n, sinais, s);
                self.avancar(q.wrapping_add(n + u32::from(sinais & FIM != 0)), agora);
            } else if resto == 0 && self.fim_pedido && voo as usize == self.saida.len() {
                let q = self.proximo;
                self.mandar(q, 0, FIM, s);
                self.avancar(q.wrapping_add(1), agora);
            } else {
                // Janela fechada e nada a caminho: alguém precisa perguntar de vez em quando.
                if resto > 0 && voo == 0 && self.prazo.is_none() {
                    self.prazo = Some(agora + self.rto);
                }
                break;
            }
        }
    }

    fn avancar(&mut self, ate_onde: u32, agora: u64) {
        // Só se mede o que vai pela primeira vez.
        if antes(self.proximo, self.maior) {
            self.medindo = None;
        } else if self.medindo.is_none() {
            self.medindo = Some((ate_onde, agora));
        }
        self.proximo = ate_onde;
        self.maior = maior(self.maior, ate_onde);
        if self.prazo.is_none() {
            self.prazo = Some(agora + self.rto);
        }
    }

    // --- tempo ---

    pub fn prazo(&self) -> Option<u64> {
        [self.prazo, self.ack_ate, self.acaba].into_iter().flatten().min()
    }

    pub fn passar(&mut self, agora: u64, s: &mut Saida) {
        let venceu = |p: Option<u64>| p.is_some_and(|p| p <= agora);
        if venceu(self.acaba) {
            if self.estado != EsperaFinal {
                self.abortar(s);
            }
            self.fechar(None);
            return;
        }
        if venceu(self.ack_ate) {
            self.confirmar(s);
        }
        if !venceu(self.prazo) {
            return;
        }
        self.prazo = None;
        self.tentativas += 1;
        let ligando = matches!(self.estado, SynEnviado | SynRecebido);
        if self.tentativas > if ligando { TENTATIVAS_AO_LIGAR } else { TENTATIVAS } {
            self.fechar(Some(Falha::Esgotado));
            return;
        }
        self.rto = (self.rto * 2).min(RTO_MAXIMO);
        self.medindo = None;
        if ligando {
            self.mandar_syn(agora, s);
            return;
        }
        let voo = self.maior.wrapping_sub(self.una);
        if self.janela == 0 {
            // Um número já confirmado, só para ouvir a resposta.
            if !self.saida.is_empty() {
                let janela = self.anunciar();
                s.push(fazer(self.local, self.remoto, self.una.wrapping_sub(1), self.espera, ACK, janela, &[], &[]));
            } else {
                self.proximo = self.una;
                self.enviar(agora, s);
            }
            self.prazo = Some(agora + self.rto);
            return;
        }
        // Perdeu-se tudo o que estava a caminho: recomeça devagar.
        if self.tentativas == 1 {
            self.limiar = (voo / 2).max(2 * self.mss);
        }
        self.congestao = self.mss;
        self.confirmados.clear();
        (self.recupera, self.repetidos) = (None, 0);
        self.proximo = self.una;
        self.enviar(agora, s);
        if self.prazo.is_none() && voo > 0 {
            self.prazo = Some(agora + self.rto);
        }
    }

    // --- receber ---

    pub fn chegou(&mut self, p: &Segmento, agora: u64, s: &mut Saida) {
        match self.estado {
            Fechada => {}
            SynEnviado => self.chegou_ligando(p, agora, s),
            _ => {
                self.chegou_ligada(p, agora, s);
                if self.estado != Fechada {
                    self.enviar(agora, s);
                    if self.ack_agora || self.por_confirmar >= 2 {
                        self.confirmar(s);
                    } else if self.por_confirmar > 0 && self.ack_ate.is_none() {
                        self.ack_ate = Some(agora + ATRASO_DO_ACK);
                    }
                }
            }
        }
    }

    fn chegou_ligando(&mut self, p: &Segmento, agora: u64, s: &mut Saida) {
        let certo = p.tem(ACK) && p.ack == self.proximo;
        if p.tem(ACK) && !certo {
            s.extend(recusar(self.local, self.remoto, p));
            return;
        }
        if p.tem(RST) {
            if certo {
                self.fechar(Some(Falha::Recusada));
            }
            return;
        }
        if !p.tem(SYN) {
            return;
        }
        self.aceitar_syn(p);
        if certo {
            self.medir(p.ack, agora);
            self.ligar(p.ack);
            self.confirmar(s);
            self.enviar(agora, s);
        } else {
            // Os dois ligaram ao mesmo tempo.
            self.estado = SynRecebido;
            self.mandar_syn(agora, s);
        }
    }

    fn ligar(&mut self, ack: u32) {
        self.estado = Ligada;
        self.una = ack;
        (self.prazo, self.tentativas) = (None, 0);
        self.congestao = (10 * self.mss).min((2 * self.mss).max(14_600));
        if self.fim_pedido {
            self.estado = Fim1;
        }
    }

    fn chegou_ligada(&mut self, p: &Segmento, agora: u64, s: &mut Saida) {
        let n = p.tamanho();
        let janela = self.anunciado.wrapping_sub(self.espera);
        let dentro = |q: u32| q.wrapping_sub(self.espera) < janela;
        let aceito = match (n, janela) {
            // Quem já usou a janela toda ainda confirma.
            (0, _) => p.seq.wrapping_sub(self.espera) <= janela,
            // Com a janela fechada, ainda vale a confirmação que vem junto.
            (_, 0) => p.seq == self.espera,
            _ => dentro(p.seq) || dentro(p.seq.wrapping_add(n - 1)) || p.seq == self.espera,
        };
        if !aceito {
            if p.tem(RST) {
                return;
            }
            if self.estado == EsperaFinal {
                self.acaba = Some(agora + ESPERA_FINAL);
            }
            // Pode ser a repetição do pedido de ligação.
            if self.estado == SynRecebido && p.tem(SYN) {
                self.mandar_syn(agora, s);
            } else {
                // Repetido: a confirmação ainda pode trazer novidade.
                self.ack_agora = true;
                if p.tem(ACK) && antes(self.una, p.ack) && ate(p.ack, self.maior) && self.estado != SynRecebido {
                    self.chegou_ack(p, agora);
                }
            }
            return;
        }
        if p.tem(RST) {
            // Só o número exato derruba; qualquer outro pode ser de quem está chutando.
            if p.seq == self.espera {
                let f = if self.estado == SynRecebido { Falha::Recusada } else { Falha::Resetada };
                self.fechar((self.estado != EsperaFinal).then_some(f));
            } else {
                self.ack_agora = true;
            }
            return;
        }
        if p.tem(SYN) {
            self.ack_agora = true;
            return;
        }
        if !p.tem(ACK) {
            return;
        }
        if self.estado == SynRecebido {
            if p.ack != self.proximo {
                s.extend(recusar(self.local, self.remoto, p));
                return;
            }
            self.medir(p.ack, agora);
            self.ligar(p.ack);
            self.janela = u32::from(p.janela) << self.escala;
            self.janela_de = (p.seq, p.ack);
        } else if antes(self.maior, p.ack) {
            self.ack_agora = true;
            return;
        } else {
            self.chegou_ack(p, agora);
        }
        if self.estado == Fechada {
            return;
        }
        self.receber(p, agora);
    }

    fn medir(&mut self, ack: u32, agora: u64) {
        let Some((_, quando)) = self.medindo.filter(|m| ate(m.0, ack)) else { return };
        self.medindo = None;
        let r = agora - quando;
        let (m, v) = match self.media {
            None => (r, r / 2),
            Some((m, v)) => ((7 * m + r) / 8, (3 * v + m.abs_diff(r)) / 4),
        };
        self.media = Some((m, v));
        self.refazer_rto();
    }

    /// Depois de esperas dobradas, volta a valer o que foi medido.
    fn refazer_rto(&mut self) {
        if let Some((m, v)) = self.media {
            self.rto = (m + (4 * v).max(16)).clamp(RTO_MINIMO, RTO_MAXIMO);
        }
    }

    fn chegou_ack(&mut self, p: &Segmento, agora: u64) {
        let janela = u32::from(p.janela) << self.escala;
        let tinha = self.maior.wrapping_sub(self.una);
        // Está vivo, mesmo que com a janela fechada.
        if self.janela == 0 {
            self.tentativas = 0;
        }
        // O que ele diz já ter, além do que confirma.
        let mut novidade = false;
        for (a, b) in p.sack.iter().copied().take(if self.sack { 4 } else { 0 }) {
            if antes(a, b) && antes(self.una, a) && ate(b, self.maior) {
                novidade |= self.juntar(a, b);
            }
        }
        if antes(self.una, p.ack) {
            let n = p.ack.wrapping_sub(self.una);
            self.medir(p.ack, agora);
            self.saida.drain(..(n as usize).min(self.saida.len()));
            // O fim ocupa o último número.
            let tudo = self.fim_mandado && self.saida.is_empty() && p.ack == self.maior;
            self.una = p.ack;
            self.proximo = maior(self.proximo, p.ack);
            self.confirmados.retain_mut(|c| {
                c.0 = maior(c.0, p.ack);
                antes(c.0, c.1)
            });
            self.repetidos = 0;
            if self.tentativas > 0 {
                self.tentativas = 0;
                self.refazer_rto();
            }
            match self.recupera {
                Some(r) if ate(r, p.ack) => {
                    self.recupera = None;
                    self.congestao = self.limiar;
                }
                // Outra parte também se perdeu.
                Some(_) => {
                    if !self.sack {
                        self.repetir = p.ack;
                    }
                }
                None if self.congestao < self.limiar => self.congestao += n.min(2 * self.mss),
                None => self.congestao += (u64::from(self.mss) * u64::from(n) / u64::from(self.congestao)).max(1) as u32,
            }
            self.congestao = self.congestao.min(4 << 20);
            self.prazo = (self.una != self.maior).then_some(agora + self.rto);
            if tudo {
                self.prazo = None;
                match self.estado {
                    Fim1 => self.estado = Fim2,
                    Encerrando => self.acabar(agora),
                    _ => self.fechar(None),
                }
            }
        } else if p.ack == self.una && p.dados.is_empty() && !p.tem(FIM) && tinha > 0 && (novidade || janela == self.janela) {
            self.repetidos += 1;
        }
        // Três avisos iguais, ou muito já recebido depois do buraco: perdeu-se um.
        if self.recupera.is_none() && tinha > 0 && (self.repetidos >= 3 || self.sabidos() > 3 * self.mss) && self.una != self.maior {
            self.limiar = (tinha / 2).max(2 * self.mss);
            self.congestao = self.limiar;
            self.recupera = Some(self.maior);
            self.repetir = self.una;
            self.repetidos = 0;
            self.medindo = None;
        }
        let (q, a) = self.janela_de;
        if antes(q, p.seq) || q == p.seq && ate(a, p.ack) {
            let fechada = self.janela == 0;
            self.janela = janela;
            self.janela_de = (p.seq, p.ack);
            if fechada && janela > 0 {
                self.prazo = None;
                self.refazer_rto();
            }
        }
    }

    fn juntar(&mut self, a: u32, b: u32) -> bool {
        if self.confirmados.iter().any(|c| ate(c.0, a) && ate(b, c.1)) {
            return false;
        }
        let (mut a, mut b) = (a, b);
        self.confirmados.retain(|c| {
            let toca = ate(c.0, b) && ate(a, c.1);
            if toca {
                a = if antes(c.0, a) { c.0 } else { a };
                b = maior(b, c.1);
            }
            !toca
        });
        let onde = self.confirmados.iter().position(|c| antes(a, c.0)).unwrap_or(self.confirmados.len());
        self.confirmados.insert(onde, (a, b));
        true
    }

    fn acabar(&mut self, agora: u64) {
        self.estado = EsperaFinal;
        self.prazo = None;
        self.acaba = Some(agora + ESPERA_FINAL);
    }

    fn receber(&mut self, p: &Segmento, agora: u64) {
        if !matches!(self.estado, Ligada | Fim1 | Fim2) {
            if p.tamanho() > 0 {
                self.ack_agora = true;
            }
            return;
        }
        let fim_dos_dados = p.seq.wrapping_add(p.dados.len() as u32);
        if p.tem(FIM) && self.fim_dele.is_none() {
            self.fim_dele = Some(fim_dos_dados);
        }
        if !p.dados.is_empty() {
            // Só o que é novo e cabe.
            let de = maior(p.seq, self.espera);
            let ate_onde = if antes(self.anunciado, fim_dos_dados) { self.anunciado } else { fim_dos_dados };
            if !antes(de, ate_onde) {
                self.ack_agora = true;
            } else {
                let d = &p.dados[de.wrapping_sub(p.seq) as usize..ate_onde.wrapping_sub(p.seq) as usize];
                if de == self.espera && self.fora.is_empty() {
                    self.entrada.extend(d);
                    self.espera = ate_onde;
                    self.por_confirmar += 1;
                } else {
                    self.guardar(de, d);
                    self.ack_agora = true;
                }
            }
        }
        if self.fim_dele == Some(self.espera) {
            self.espera = self.espera.wrapping_add(1);
            self.ack_agora = true;
            match self.estado {
                Ligada => self.estado = OutroFechou,
                Fim1 => self.estado = Encerrando,
                _ => self.acabar(agora),
            }
        }
    }

    /// Guarda um pedaço que chegou antes da hora e aproveita os que já servem.
    fn guardar(&mut self, de: u32, d: &[u8]) {
        let fim = de.wrapping_add(d.len() as u32);
        let coberto = self.fora.iter().any(|(q, x)| ate(*q, de) && ate(fim, q.wrapping_add(x.len() as u32)));
        if !coberto && self.fora.len() < MAXIMO_FORA_DE_ORDEM {
            self.fora.retain(|(q, x)| !(ate(de, *q) && ate(q.wrapping_add(x.len() as u32), fim)));
            let onde = self.fora.iter().position(|(q, _)| antes(de, *q)).unwrap_or(self.fora.len());
            self.fora.insert(onde, (de, d.to_vec()));
        }
        while self.fora.first().is_some_and(|(q, _)| ate(*q, self.espera)) {
            let (q, x) = self.fora.remove(0);
            let ja = self.espera.wrapping_sub(q) as usize;
            if ja < x.len() {
                self.entrada.extend(&x[ja..]);
                self.espera = q.wrapping_add(x.len() as u32);
            }
        }
    }

    /// Um pedido novo pode tomar o lugar desta conexão, que só espera acabar.
    pub fn pode_dar_lugar(&self, p: &Segmento) -> bool {
        self.estado == EsperaFinal && p.tem(SYN) && !p.tem(ACK) && antes(self.espera, p.seq)
    }
}
