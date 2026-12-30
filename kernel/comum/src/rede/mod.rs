//! A pilha de rede (specs R01 e R03): placas, vizinhos, rotas, IPv4, IPv6, ICMP, UDP, TCP e nomes.
//!
//! Só lógica: entram quadros Ethernet, pedidos e a hora em milissegundos; saem quadros.

pub mod dhcp;
pub mod dns;
pub mod formato;
pub mod tcp;

use alloc::collections::{BTreeMap, VecDeque};
use alloc::string::String;
use alloc::vec::Vec;
use core::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use dhcp::{Dhcp, Novidade};
use formato::*;
use tcp::{Segmento, Tcp};

/// Falhas, com os números que o Windows documenta para soquetes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum Falha {
    SemAcesso = 10013,
    Invalido = 10022,
    /// Ainda não dá: esperar ou tentar depois.
    Espera = 10035,
    JaLigando = 10037,
    Grande = 10040,
    OutroTipo = 10045,
    EmUso = 10048,
    SemEndereco = 10049,
    SemRede = 10051,
    Abortada = 10053,
    Resetada = 10054,
    SemMemoria = 10055,
    JaLigada = 10056,
    Desligada = 10057,
    Terminada = 10058,
    Esgotado = 10060,
    Recusada = 10061,
    SemMaquina = 10065,
    NomeNaoExiste = 11001,
    NomeDepois = 11002,
    NomeSemEndereco = 11004,
}

pub type Resultado<T> = Result<T, Falha>;
pub type Id = u32;

const MTU: u16 = 1500;
/// Quanto tempo vale saber o endereço físico de um vizinho sem conferir de novo.
const VIZINHO_VALE: u64 = 30_000;
const MAXIMO_VIZINHOS: usize = 512;
const ESPERANDO_VIZINHO: usize = 16;
const ENTRE_PERGUNTAS: u64 = 1000;
const REMONTAGENS: usize = 32;
const TEMPO_DE_REMONTAR: u64 = 30_000;
const CAMINHO_VALE: u64 = 600_000;
const MAXIMO_SOQUETES: usize = 4096;
/// Bytes à espera de leitura em um soquete UDP.
const CABE_UDP: usize = 256 << 10;
const MAIOR_UDP: usize = 65507;
/// Avisos de erro por segundo, para não servir de amplificador.
const AVISOS_POR_SEGUNDO: u32 = 50;
const PROVAS: u32 = 3;
const ENTRE_PROVAS: u64 = 250;
const TEMPO_DO_NOME: u64 = 2000;
const VOLTAS_DO_NOME: u32 = 3;
const TEMPO_DE_PROCURAR: u64 = 300_000;
const TODOS_OS_NOS: Ipv6Addr = Ipv6Addr::new(0xff02, 0, 0, 0, 0, 0, 0, 1);
const TODOS_OS_ROTEADORES: Ipv6Addr = Ipv6Addr::new(0xff02, 0, 0, 0, 0, 0, 0, 2);
const OUVEM_GRUPOS: Ipv6Addr = Ipv6Addr::new(0xff02, 0, 0, 0, 0, 0, 0, 0x16);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Endereco {
    pub ip: IpAddr,
    pub bits: u8,
    /// Ainda conferindo se mais alguém o usa: provas feitas e quando vem a próxima.
    prova: Option<(u32, u64)>,
    /// Depois disto não serve para conversas novas, e depois disto some.
    preferido: u64,
    valido: u64,
    /// Escolhido por nós, porque ninguém deu outro.
    automatico: bool,
}

impl Endereco {
    pub fn pronto(&self) -> bool {
        self.prova.is_none()
    }
    pub fn automatico(&self) -> bool {
        self.automatico
    }
}

#[derive(Default)]
struct Vizinho {
    mac: Option<Mac>,
    conferido: u64,
    /// Perguntas já feitas e quando vem a próxima.
    pergunta: Option<(u32, u64)>,
    fila: Vec<Vec<u8>>,
}

pub struct Placa {
    pub mac: Mac,
    pub cabo: bool,
    pub mtu: u16,
    pub enderecos: Vec<Endereco>,
    pub roteador: Option<Ipv4Addr>,
    dns4: Vec<Ipv4Addr>,
    pub sufixo: Option<String>,
    /// Roteadores, redes diretas e servidores de nomes anunciados por IPv6, com a validade.
    roteadores: Vec<(Ipv6Addr, u64)>,
    prefixos: Vec<(Ipv6Addr, u8, u64)>,
    dns6: Vec<(Ipv6Addr, u64)>,
    saltos: u8,
    dhcp: Dhcp,
    guardado: Option<dhcp::Contrato>,
    pergunta_roteador: Option<(u32, u64)>,
    vizinhos: BTreeMap<IpAddr, Vizinho>,
}

impl Placa {
    pub fn dns(&self) -> Vec<IpAddr> {
        self.dns4.iter().map(|i| IpAddr::from(*i)).chain(self.dns6.iter().map(|i| i.0.into())).collect()
    }
    pub fn roteador6(&self) -> Option<Ipv6Addr> {
        self.roteadores.first().map(|r| r.0)
    }
    fn tem(&self, ip: &IpAddr) -> bool {
        self.enderecos.iter().any(|e| e.ip == *ip && e.pronto())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Especie {
    Tcp,
    Udp,
    /// Perguntas de eco ("ping"). A porta faz o papel do identificador.
    Eco,
}

struct Escuta {
    cabem: usize,
    prontas: VecDeque<Id>,
}

struct Soquete {
    especie: Especie,
    v6: bool,
    local: Option<SocketAddr>,
    remoto: Option<SocketAddr>,
    /// O que chegou e não foi lido, com quem mandou.
    fila: VecDeque<(SocketAddr, Vec<u8>)>,
    bytes: usize,
    falha: Option<Falha>,
    pode_todos: bool,
    sem_atraso: bool,
    sem_leitura: bool,
    tcp: Option<Tcp>,
    escuta: Option<Escuta>,
    /// Conexão que ninguém aceitou ainda, e de quem ela é.
    da_escuta: Option<Id>,
    /// O programa já fechou; some quando a conexão acabar.
    largado: bool,
}

/// O que dá para fazer sem esperar.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Situacao {
    pub ler: bool,
    pub gravar: bool,
    pub ligado: bool,
    pub falha: Option<Falha>,
}

struct Remontagem {
    partes: Vec<(usize, Vec<u8>)>,
    total: Option<usize>,
    ate: u64,
    placa: usize,
    saltos: u8,
}

/// Um nome sendo procurado: uma pergunta por tipo de endereço.
struct Procura {
    nome: String,
    tipos: [Option<Pergunta>; 2],
    achados: Vec<IpAddr>,
    vale: u32,
    /// Por quanto tempo vale saber que não há.
    vale_nada: u32,
    existe: bool,
    falhou: bool,
    /// Quem procurava pode ter sumido sem avisar.
    ate: u64,
}

struct Pergunta {
    tipo: u16,
    id: u16,
    soquete: Id,
    por_tcp: Option<Vec<u8>>,
    servidor: IpAddr,
    vez: u32,
    prazo: u64,
}

type Conhecido = (Result<Vec<IpAddr>, Falha>, u64);

pub struct Rede {
    pub placas: Vec<Placa>,
    soquetes: BTreeMap<Id, Soquete>,
    proximo: Id,
    sorte: Sorte,
    agora: u64,
    numero: u16,
    /// Quadros prontos para sair, com a placa.
    pub saida: VecDeque<(usize, Vec<u8>)>,
    /// Pacotes de nós para nós mesmos.
    laco: VecDeque<Vec<u8>>,
    remontagens: BTreeMap<(IpAddr, IpAddr, u8, u32), Remontagem>,
    /// Maior pacote que passa até um destino.
    caminhos: BTreeMap<IpAddr, (u32, u64)>,
    procuras: BTreeMap<Id, Procura>,
    nomes: BTreeMap<String, Conhecido>,
    avisos: (u64, u32),
}

fn na_rede(ip: IpAddr, rede: IpAddr, bits: u8) -> bool {
    match (ip, rede) {
        (IpAddr::V4(a), IpAddr::V4(b)) => bits == 0 || (u32::from(a) ^ u32::from(b)) >> (32 - bits.min(32)) == 0,
        (IpAddr::V6(a), IpAddr::V6(b)) => bits == 0 || (u128::from(a) ^ u128::from(b)) >> (128 - bits.min(128)) == 0,
        _ => false,
    }
}
fn da_ligacao(ip: &Ipv6Addr) -> bool {
    ip.is_unicast_link_local()
}
/// Endereço que vai a todos os da rede dada.
fn de_todos(ip: Ipv4Addr, e: &Endereco) -> bool {
    e.bits < 31 && na_rede(ip.into(), e.ip, e.bits) && u32::from(ip) | u32::MAX << (32 - u32::from(e.bits)).min(31) == u32::MAX
}
fn grupo_de(ip: &Ipv6Addr) -> Ipv6Addr {
    let o = ip.octets();
    let mut g = Ipv6Addr::new(0xff02, 0, 0, 0, 0, 1, 0xff00, 0).octets();
    g[13..].copy_from_slice(&o[13..]);
    g.into()
}
fn mac_de_grupo(ip: &IpAddr) -> Option<Mac> {
    match ip {
        IpAddr::V4(i) if i.is_broadcast() => Some(TODOS),
        IpAddr::V4(i) if i.is_multicast() => {
            let [_, b, c, d] = i.octets();
            Some([1, 0, 0x5e, b & 0x7f, c, d])
        }
        IpAddr::V6(i) if i.is_multicast() => {
            let o = i.octets();
            Some([0x33, 0x33, o[12], o[13], o[14], o[15]])
        }
        _ => None,
    }
}
fn vazio(v6: bool) -> IpAddr {
    if v6 { Ipv6Addr::UNSPECIFIED.into() } else { Ipv4Addr::UNSPECIFIED.into() }
}
fn fazer_icmp(de: &IpAddr, para: &IpAddr, tipo: u8, codigo: u8, resto: &[u8]) -> Vec<u8> {
    let mut b = Vec::with_capacity(4 + resto.len());
    b.extend([tipo, codigo, 0, 0]);
    b.extend(resto);
    let s = if de.is_ipv4() { soma(&b) } else { soma_com_enderecos(de, para, ICMP6, &b) };
    b[2..4].copy_from_slice(&s.to_be_bytes());
    b
}
fn fazer_udp(de: SocketAddr, para: SocketAddr, dados: &[u8]) -> Vec<u8> {
    let mut b = Vec::with_capacity(8 + dados.len());
    b.extend(de.port().to_be_bytes());
    b.extend(para.port().to_be_bytes());
    b.extend((8 + dados.len() as u16).to_be_bytes());
    b.extend([0, 0]);
    b.extend(dados);
    // Zero quer dizer "sem soma"; a soma que dá zero vai com todos os bits ligados.
    let s = match soma_com_enderecos(&de.ip(), &para.ip(), UDP, &b) {
        0 => 0xffff,
        s => s,
    };
    b[6..8].copy_from_slice(&s.to_be_bytes());
    b
}

impl Rede {
    /// `chave` precisa ser secreta e diferente a cada vez que o computador liga.
    pub fn nova(chave: [u64; 2]) -> Self {
        Rede {
            placas: Vec::new(), soquetes: BTreeMap::new(), proximo: 1, sorte: Sorte::nova(chave), agora: 0, numero: 0,
            saida: VecDeque::new(), laco: VecDeque::new(), remontagens: BTreeMap::new(), caminhos: BTreeMap::new(),
            procuras: BTreeMap::new(), nomes: BTreeMap::new(), avisos: (0, 0),
        }
    }

    // --- placas ---

    pub fn nova_placa(&mut self, mac: Mac) -> usize {
        self.placas.push(Placa {
            mac, cabo: false, mtu: MTU, enderecos: Vec::new(), roteador: None, dns4: Vec::new(), sufixo: None,
            roteadores: Vec::new(), prefixos: Vec::new(), dns6: Vec::new(), saltos: 64, dhcp: Dhcp::parado(),
            guardado: None, pergunta_roteador: None, vizinhos: BTreeMap::new(),
        });
        self.placas.len() - 1
    }

    /// O cabo foi ligado ou retirado. Ligado, a placa se configura sozinha.
    pub fn cabo(&mut self, n: usize, ligado: bool, agora: u64) {
        self.agora = agora;
        if self.placas[n].cabo == ligado {
            return;
        }
        let p = &mut self.placas[n];
        p.cabo = ligado;
        p.vizinhos.clear();
        p.enderecos.clear();
        (p.roteador, p.sufixo, p.guardado, p.pergunta_roteador) = (None, None, None, None);
        (p.dns4, p.mtu, p.saltos) = (Vec::new(), MTU, 64);
        (p.roteadores, p.prefixos, p.dns6) = (Vec::new(), Vec::new(), Vec::new());
        p.dhcp = Dhcp::parado();
        // Outra rede pode ter outras respostas.
        self.nomes.clear();
        self.caminhos.clear();
        if ligado {
            p.dhcp.comecar(agora);
            let ip = self.meu_final(n, Ipv6Addr::new(0xfe80, 0, 0, 0, 0, 0, 0, 0), 0);
            self.por_endereco(n, ip.into(), 64, u64::MAX, u64::MAX, true);
            self.placas[n].pergunta_roteador = Some((0, agora + ENTRE_PROVAS * u64::from(PROVAS + 1)));
        }
        self.escoar();
    }

    /// Metade final de um endereço IPv6, que não revela o número da placa (RFC 7217).
    fn meu_final(&self, n: usize, rede: Ipv6Addr, vez: u8) -> Ipv6Addr {
        let mut b = rede.octets()[..8].to_vec();
        b.extend(self.placas[n].mac);
        b.push(vez);
        let mut o = rede.octets();
        o[8..].copy_from_slice(&self.sorte.resumo(&b).to_be_bytes());
        o.into()
    }

    fn por_endereco(&mut self, n: usize, ip: IpAddr, bits: u8, preferido: u64, valido: u64, automatico: bool) {
        let (p, agora) = (&mut self.placas[n], self.agora);
        if let Some(e) = p.enderecos.iter_mut().find(|e| e.ip == ip) {
            (e.bits, e.preferido, e.valido) = (bits, preferido, valido);
            return;
        }
        p.enderecos.push(Endereco { ip, bits, prova: Some((0, agora)), preferido, valido, automatico });
        if let IpAddr::V6(i) = ip {
            // Avisa que quer ouvir o grupo pelo qual perguntam por este endereço.
            let mut r = alloc::vec![0, 0, 0, 1, 4, 0, 0, 0];
            r.extend(grupo_de(&i).octets());
            let (de, para) = (vazio(true), OUVEM_GRUPOS.into());
            let m = fazer_icmp(&de, &para, 143, 0, &r);
            let mut d = alloc::vec![ICMP6, 0, 5, 2, 0, 0, 1, 0];
            d.extend(m);
            let b = fazer_ip(&de, &para, 0, 1, 0, None, &d);
            self.para_vizinho(n, para, b);
        }
    }

    fn conflito(&mut self, n: usize, ip: IpAddr) {
        let agora = self.agora;
        let mac = self.placas[n].mac;
        let Some(i) = self.placas[n].enderecos.iter().position(|e| e.ip == ip && e.prova.is_some()) else { return };
        let e = self.placas[n].enderecos.remove(i);
        match ip {
            IpAddr::V4(_) if e.automatico => self.endereco_automatico(n),
            IpAddr::V4(_) => {
                self.placas[n].guardado = None;
                if let Some(p) = self.placas[n].dhcp.conflito(&mac, agora) {
                    self.mandar_dhcp(n, p);
                }
            }
            IpAddr::V6(i) => {
                let mut rede = i.octets();
                rede[8..].fill(0);
                let vez = self.sorte.numero() as u8 | 1;
                let novo = self.meu_final(n, rede.into(), vez);
                self.por_endereco(n, novo.into(), 64, e.preferido, e.valido, e.automatico);
            }
        }
    }

    /// 169.254.x.y, para conversar ao menos com quem está na mesma rede (RFC 3927).
    fn endereco_automatico(&mut self, n: usize) {
        let s = self.sorte.numero();
        let ip = Ipv4Addr::new(169, 254, 1 + (s % 254) as u8, (s >> 8) as u8);
        self.por_endereco(n, ip.into(), 16, u64::MAX, u64::MAX, true);
    }

    /// Endereço posto à mão: a placa não pede outro.
    pub fn fixar(&mut self, n: usize, ip: IpAddr, bits: u8, agora: u64) {
        self.agora = agora;
        if ip.is_ipv4() {
            let p = &mut self.placas[n];
            p.dhcp = Dhcp::parado();
            p.enderecos.retain(|e| !e.ip.is_ipv4());
        } else {
            self.placas[n].prefixos.push((match ip { IpAddr::V6(i) => i, _ => return }, bits, u64::MAX));
        }
        self.por_endereco(n, ip, bits, u64::MAX, u64::MAX, false);
        self.escoar();
    }

    fn mandar_dhcp(&mut self, n: usize, (de, para, dados): dhcp::Pedido) {
        let u = fazer_udp(SocketAddr::new(de.into(), 68), SocketAddr::new(para.into(), 67), &dados);
        let b = fazer_ip(&de.into(), &para.into(), UDP, 64, 0, None, &u);
        let salto = if para.is_broadcast() || self.placas[n].enderecos.iter().any(|e| na_rede(para.into(), e.ip, e.bits)) {
            para
        } else {
            self.placas[n].roteador.unwrap_or(para)
        };
        self.para_vizinho(n, salto.into(), b);
    }

    fn novidade(&mut self, n: usize, v: Novidade) {
        match v {
            Novidade::Ganhou(c) => {
                let Some(ip) = c.ip else { return };
                self.placas[n].enderecos.retain(|e| !e.ip.is_ipv4() || e.ip == IpAddr::V4(ip));
                self.por_endereco(n, ip.into(), c.bits, u64::MAX, u64::MAX, false);
                let p = &mut self.placas[n];
                (p.roteador, p.dns4, p.sufixo) = (c.roteador, c.dns.clone(), c.sufixo.clone());
                p.mtu = c.mtu.unwrap_or(MTU).min(MTU);
                p.guardado = Some(c);
                self.nomes.clear();
            }
            Novidade::Perdeu => {
                let p = &mut self.placas[n];
                p.enderecos.retain(|e| !e.ip.is_ipv4());
                (p.roteador, p.guardado, p.dns4) = (None, None, Vec::new());
                self.derrubar_sem_endereco();
            }
            Novidade::Ninguem => {
                if !self.placas[n].enderecos.iter().any(|e| e.ip.is_ipv4()) {
                    self.endereco_automatico(n);
                }
            }
        }
    }

    /// Conexões de um endereço que não é mais nosso não têm como continuar.
    fn derrubar_sem_endereco(&mut self) {
        let ids: Vec<Id> = self.soquetes.iter().filter(|(_, s)| {
            s.tcp.as_ref().is_some_and(|t| t.estado != tcp::Estado::Fechada && !self.nosso(&t.local.ip()))
        }).map(|(i, _)| *i).collect();
        for i in ids {
            let mut fora = Vec::new();
            if let Some(t) = self.soquetes.get_mut(&i).and_then(|s| s.tcp.as_mut()) {
                t.abortar(&mut fora);
            }
            self.depois(i);
        }
    }

    pub fn nosso(&self, ip: &IpAddr) -> bool {
        ip.is_loopback() || self.placas.iter().any(|p| p.tem(ip))
    }

    /// Se alguma placa ainda está se configurando.
    pub fn configurando(&self) -> bool {
        self.placas.iter().any(|p| p.cabo && (p.dhcp.esperando() || p.enderecos.iter().any(|e| !e.pronto())))
    }

    // --- mandar ---

    fn quadro(&mut self, n: usize, para: Mac, tipo: u16, dados: &[u8]) {
        let p = &self.placas[n];
        if !p.cabo {
            return;
        }
        let mut b = Vec::with_capacity(60.max(14 + dados.len()));
        b.extend(para);
        b.extend(p.mac);
        b.extend(tipo.to_be_bytes());
        b.extend(dados);
        b.resize(b.len().max(60), 0);
        self.saida.push_back((n, b));
    }

    fn arp(&mut self, n: usize, op: u16, de: Ipv4Addr, para_mac: Mac, para: Ipv4Addr, quadro_para: Mac) {
        let mac = self.placas[n].mac;
        let mut b = alloc::vec![0, 1, 8, 0, 6, 4];
        b.extend(op.to_be_bytes());
        b.extend(mac);
        b.extend(de.octets());
        b.extend(para_mac);
        b.extend(para.octets());
        self.quadro(n, quadro_para, 0x0806, &b);
    }

    /// Pergunta o endereço físico de alguém; `direto` se já sabemos qual era.
    fn perguntar_vizinho(&mut self, n: usize, ip: IpAddr, direto: Option<Mac>) {
        match ip {
            IpAddr::V4(i) => {
                let de = self.origem_na_placa(n, &ip);
                let Some(IpAddr::V4(de)) = de else { return };
                self.arp(n, 1, de, [0; 6], i, direto.unwrap_or(TODOS));
            }
            IpAddr::V6(i) => {
                let Some(de) = self.origem_na_placa(n, &ip) else { return };
                let para: IpAddr = if direto.is_some() { ip } else { grupo_de(&i).into() };
                let mut r = alloc::vec![0; 4];
                r.extend(i.octets());
                r.extend([1, 1]);
                r.extend(self.placas[n].mac);
                let b = fazer_ip(&de, &para, ICMP6, 255, 0, None, &fazer_icmp(&de, &para, 135, 0, &r));
                let mac = direto.or_else(|| mac_de_grupo(&para)).unwrap_or(TODOS);
                self.quadro(n, mac, 0x86dd, &b);
            }
        }
    }

    /// Entrega um pacote pronto a quem está na mesma rede, perguntando antes quem é.
    fn para_vizinho(&mut self, n: usize, ip: IpAddr, pacote: Vec<u8>) {
        let tipo = if ip.is_ipv4() { 0x0800 } else { 0x86dd };
        let grupo = mac_de_grupo(&ip).or_else(|| match ip {
            IpAddr::V4(i) => self.placas[n].enderecos.iter().any(|e| de_todos(i, e)).then_some(TODOS),
            _ => None,
        });
        if let Some(m) = grupo {
            return self.quadro(n, m, tipo, &pacote);
        }
        let agora = self.agora;
        let vizinhos = &mut self.placas[n].vizinhos;
        if vizinhos.len() >= MAXIMO_VIZINHOS && !vizinhos.contains_key(&ip) {
            let velho = vizinhos.iter().min_by_key(|v| v.1.conferido).map(|v| *v.0);
            velho.map(|v| vizinhos.remove(&v));
        }
        let v = vizinhos.entry(ip).or_default();
        let perguntar = v.pergunta.is_none() && (v.mac.is_none() || agora - v.conferido > VIZINHO_VALE);
        if perguntar {
            v.pergunta = Some((1, agora + ENTRE_PERGUNTAS));
        }
        let mac = v.mac;
        match mac {
            Some(m) => self.quadro(n, m, tipo, &pacote),
            None => {
                if v.fila.len() == ESPERANDO_VIZINHO {
                    v.fila.remove(0);
                }
                v.fila.push(pacote);
            }
        }
        if perguntar {
            self.perguntar_vizinho(n, ip, mac);
        }
    }

    /// O melhor endereço nosso, em uma placa, para falar com `para`.
    fn origem_na_placa(&self, n: usize, para: &IpAddr) -> Option<IpAddr> {
        let agora = self.agora;
        let bons = self.placas[n].enderecos.iter().filter(|e| e.pronto() && e.ip.is_ipv4() == para.is_ipv4());
        bons.max_by_key(|e| {
            let (escopo, comum) = match (e.ip, para) {
                (IpAddr::V6(a), IpAddr::V6(b)) => {
                    let perto = da_ligacao(b) || b.is_multicast() && b.octets()[1] & 15 == 2;
                    (da_ligacao(&a) == perto, (u128::from(a) ^ u128::from(*b)).leading_zeros())
                }
                (IpAddr::V4(a), IpAddr::V4(b)) => (true, (u32::from(a) ^ u32::from(*b)).leading_zeros()),
                _ => (false, 0),
            };
            (escopo, e.preferido > agora, comum)
        }).map(|e| e.ip)
    }

    /// Placa, nossa origem e quem recebe o quadro.
    fn rota(&self, para: &IpAddr) -> Resultado<(usize, IpAddr, IpAddr)> {
        let ligadas = || self.placas.iter().enumerate().filter(|(_, p)| p.cabo);
        let com = |n: usize, salto: IpAddr| self.origem_na_placa(n, para).map(|o| (n, o, salto));
        let direta = ligadas().find(|(_, p)| match para {
            IpAddr::V4(i) if i.is_broadcast() || i.is_multicast() => p.enderecos.iter().any(|e| e.ip.is_ipv4() && e.pronto()),
            IpAddr::V4(_) => p.enderecos.iter().any(|e| e.pronto() && na_rede(*para, e.ip, e.bits)),
            IpAddr::V6(i) if i.is_multicast() || da_ligacao(i) => p.enderecos.iter().any(|e| e.ip.is_ipv6() && e.pronto()),
            IpAddr::V6(_) => p.prefixos.iter().any(|x| na_rede(*para, x.0.into(), x.1)),
        });
        if let Some(r) = direta.and_then(|(n, _)| com(n, *para)) {
            return Ok(r);
        }
        let por_roteador = ligadas().find_map(|(n, p)| match para {
            IpAddr::V4(_) => com(n, p.roteador?.into()),
            IpAddr::V6(_) => com(n, p.roteador6()?.into())
                .filter(|(_, o, _)| matches!(o, IpAddr::V6(o) if !da_ligacao(o))),
        });
        por_roteador.ok_or(Falha::SemRede)
    }

    /// Nossa origem ao falar com `para`.
    pub fn origem(&self, para: &IpAddr) -> Resultado<IpAddr> {
        if self.nosso(para) { Ok(*para) } else { self.rota(para).map(|r| r.1) }
    }

    /// Maior pacote que passa até `para`.
    fn caminho(&self, para: &IpAddr) -> u32 {
        if self.nosso(para) {
            return 65535;
        }
        let placa = self.rota(para).map_or(MTU, |r| self.placas[r.0].mtu);
        self.caminhos.get(para).map_or(placa.into(), |c| c.0.min(placa.into()))
    }
    fn mss(&self, para: &IpAddr) -> u32 {
        // Entre nós mesmos, algo que caiba com folga nas janelas.
        self.caminho(para).min(16_000) - if para.is_ipv4() { 40 } else { 60 }
    }

    fn mandar_ip(&mut self, de: IpAddr, para: IpAddr, tipo: u8, dados: &[u8]) -> Resultado<()> {
        self.numero = self.numero.wrapping_add(1 + (self.sorte.numero() & 7) as u16);
        let numero = self.numero;
        if self.nosso(&para) {
            if self.laco.len() < 1024 {
                self.laco.push_back(fazer_ip(&de, &para, tipo, 64, numero, None, dados));
            }
            return Ok(());
        }
        // Endereços só daqui nunca saem para a rede.
        if de.is_loopback() {
            return Err(Falha::SemEndereco);
        }
        let (n, _, salto) = self.rota(&para)?;
        let grupo = para.is_multicast();
        let saltos = if grupo { 1 } else if para.is_ipv4() { 128 } else { self.placas[n].saltos };
        let cabe = self.caminho(&para) as usize - if para.is_ipv4() { 20 } else { 40 };
        if dados.len() <= cabe || tipo == TCP {
            let b = fazer_ip(&de, &para, tipo, saltos, numero, None, dados);
            self.para_vizinho(n, salto, b);
        } else {
            let cada = (cabe - if para.is_ipv4() { 0 } else { 8 }) & !7;
            let id = if para.is_ipv4() { numero.into() } else { self.sorte.numero() as u32 };
            for (i, d) in dados.chunks(cada).enumerate() {
                let mais = (i + 1) * cada < dados.len();
                let b = fazer_ip(&de, &para, tipo, saltos, id as u16, Some((id, i * cada, mais)), d);
                self.para_vizinho(n, salto, b);
            }
        }
        Ok(())
    }

    fn mandar_segmentos(&mut self, de: IpAddr, para: IpAddr, s: Vec<Vec<u8>>) {
        for b in s {
            // Sem rota agora, o TCP repete depois.
            let _ = self.mandar_ip(de, para, TCP, &b);
        }
    }

    fn pode_avisar(&mut self) -> bool {
        let s = self.agora / 1000;
        if self.avisos.0 != s {
            self.avisos = (s, 0);
        }
        self.avisos.1 += 1;
        self.avisos.1 <= AVISOS_POR_SEGUNDO
    }

    /// Avisa quem mandou `original` que ele não chegou a ninguém.
    fn recusar(&mut self, de: IpAddr, para: IpAddr, original: &[u8], codigo4: u8, codigo6: u8) {
        if !self.nosso(&para) || de.is_unspecified() || de.is_multicast() || !self.pode_avisar() {
            return;
        }
        let (tipo, codigo, ip, maximo) = if de.is_ipv4() { (3, codigo4, ICMP, 548) } else { (1, codigo6, ICMP6, 1232) };
        let mut r = alloc::vec![0; 4];
        r.extend(&original[..original.len().min(maximo)]);
        let _ = self.mandar_ip(para, de, ip, &fazer_icmp(&para, &de, tipo, codigo, &r));
    }

    // --- receber ---

    /// Chegou um quadro Ethernet pela placa `n`.
    pub fn chegou(&mut self, n: usize, b: &[u8], agora: u64) {
        self.agora = agora;
        let (Some(para), Some(tipo)) = (b.first_chunk::<6>(), n16(b, 12)) else { return };
        let mac = self.placas[n].mac;
        if !self.placas[n].cabo || para[0] & 1 == 0 && *para != mac || b[6..12] == mac {
            return;
        }
        let _ = match tipo {
            0x0806 => self.chegou_arp(n, &b[14..]),
            0x0800 | 0x86dd => self.chegou_ip(Some(n), &b[14..], para[0] & 1 != 0),
            _ => None,
        };
        self.escoar();
    }

    /// Entrega o que mandamos a nós mesmos.
    fn escoar(&mut self) {
        // Cada pacote pode gerar outros; o limite evita que uma conversa interna prenda o kernel.
        for _ in 0..4096 {
            let Some(b) = self.laco.pop_front() else { break };
            self.chegou_ip(None, &b, false);
        }
    }

    fn aprender(&mut self, n: usize, ip: IpAddr, mac: Mac, criar: bool, trocar: bool) {
        if mac[0] & 1 != 0 || mac == [0; 6] {
            return;
        }
        let agora = self.agora;
        let vizinhos = &mut self.placas[n].vizinhos;
        if !vizinhos.contains_key(&ip) && (!criar || vizinhos.len() >= MAXIMO_VIZINHOS) {
            return;
        }
        let v = vizinhos.entry(ip).or_default();
        if v.mac.is_some_and(|m| m != mac) && !trocar {
            return;
        }
        (v.mac, v.conferido, v.pergunta) = (Some(mac), agora, None);
        let tipo = if ip.is_ipv4() { 0x0800 } else { 0x86dd };
        for b in core::mem::take(&mut v.fila) {
            self.quadro(n, mac, tipo, &b);
        }
    }

    fn chegou_arp(&mut self, n: usize, b: &[u8]) -> Option<()> {
        if b.len() < 28 || b[..6] != [0, 1, 8, 0, 6, 4] {
            return None;
        }
        let (op, mac, de, para) = (n16(b, 6)?, *b[8..].first_chunk::<6>()?, ip4(b, 14)?, ip4(b, 24)?);
        if mac == self.placas[n].mac {
            return None;
        }
        // Alguém usa, ou quer usar, o endereço que estamos conferindo.
        let disputado = if de.is_unspecified() { para } else { de };
        if op == 1 && de.is_unspecified() || !de.is_unspecified() {
            self.conflito(n, disputado.into());
        }
        let para_nos = self.placas[n].tem(&para.into());
        if !de.is_unspecified() && !self.nosso(&de.into()) {
            self.aprender(n, de.into(), mac, para_nos, true);
        }
        if op == 1 && para_nos {
            self.arp(n, 2, para, mac, de, mac);
        }
        Some(())
    }

    fn chegou_ip(&mut self, n: Option<usize>, b: &[u8], a_todos: bool) -> Option<()> {
        let p = if b.first()? >> 4 == 4 { abrir_v4(b)? } else { abrir_v6(b)? };
        if p.de.is_multicast() || n.is_some() && (p.de.is_loopback() || p.para.is_loopback()) {
            return None;
        }
        let dhcp = n.is_some() && p.tipo == UDP && p.para.is_ipv4() && n16(p.dados, 2) == Some(68) && n16(p.dados, 0) == Some(67);
        let para_nos = match p.para {
            _ if self.nosso(&p.para) || dhcp => true,
            IpAddr::V4(i) => i.is_broadcast() || n.is_some_and(|n| self.placas[n].enderecos.iter().any(|e| e.ip.is_ipv4() && de_todos(i, e))),
            IpAddr::V6(i) => i == TODOS_OS_NOS || n.is_some_and(|n| {
                self.placas[n].enderecos.iter().any(|e| matches!(e.ip, IpAddr::V6(e) if grupo_de(&e) == i))
            }),
        };
        if !para_nos {
            return None;
        }
        // Quem mandou nosso próprio endereço de volta está nos imitando.
        if n.is_some() && self.nosso(&p.de) {
            return None;
        }
        let grupo = a_todos || !self.nosso(&p.para);
        match p.pedaco {
            None => self.conteudo(n, p.de, p.para, p.tipo, p.saltos, p.dados, b, grupo),
            Some((id, pos, mais)) => {
                let inteiro = self.remontar(n?, &p, id, pos, mais)?;
                self.conteudo(n, p.de, p.para, p.tipo, p.saltos, &inteiro, b, grupo)
            }
        }
    }

    fn remontar(&mut self, n: usize, p: &Pacote, id: u32, pos: usize, mais: bool) -> Option<Vec<u8>> {
        let chave = (p.de, p.para, p.tipo, id);
        let fim = pos + p.dados.len();
        if fim > 65535 || mais && !p.dados.len().is_multiple_of(8) || p.dados.is_empty() {
            self.remontagens.remove(&chave);
            return None;
        }
        if !self.remontagens.contains_key(&chave) && self.remontagens.len() >= REMONTAGENS {
            let velha = *self.remontagens.iter().min_by_key(|r| r.1.ate)?.0;
            self.remontagens.remove(&velha);
        }
        let ate = self.agora + TEMPO_DE_REMONTAR;
        let r = self.remontagens.entry(chave).or_insert(Remontagem { partes: Vec::new(), total: None, ate, placa: n, saltos: p.saltos });
        // Repetido igual não atrapalha; por cima de outro, só pode ser má-fé (RFC 5722).
        if r.partes.iter().any(|(q, d)| *q == pos && **d == *p.dados) {
            return None;
        }
        let ruim = r.partes.iter().any(|(q, d)| pos < q + d.len() && *q < fim)
            || r.total.is_some_and(|t| fim > t || !mais) || !mais && r.partes.iter().any(|(q, d)| q + d.len() > fim);
        if ruim || r.placa != n {
            self.remontagens.remove(&chave);
            return None;
        }
        r.saltos = r.saltos.min(p.saltos);
        if !mais {
            r.total = Some(fim);
        }
        r.partes.push((pos, p.dados.to_vec()));
        if r.total != Some(r.partes.iter().map(|x| x.1.len()).sum()) {
            return None;
        }
        let mut r = self.remontagens.remove(&chave)?;
        r.partes.sort_by_key(|x| x.0);
        Some(r.partes.into_iter().flat_map(|x| x.1).collect())
    }

    #[allow(clippy::too_many_arguments)]
    fn conteudo(&mut self, n: Option<usize>, de: IpAddr, para: IpAddr, tipo: u8, saltos: u8, d: &[u8], original: &[u8], grupo: bool) -> Option<()> {
        match tipo {
            ICMP if de.is_ipv4() => (soma(d) == 0).then(|| self.chegou_icmp4(de, para, d, grupo))?,
            ICMP6 if de.is_ipv6() => (soma_com_enderecos(&de, &para, ICMP6, d) == 0).then(|| self.chegou_icmp6(n, de, para, saltos, d, grupo))?,
            UDP => self.chegou_udp(n, de, para, d, original, grupo),
            TCP if !grupo && soma_com_enderecos(&de, &para, TCP, d) == 0 => self.chegou_tcp(de, para, d),
            TCP => None,
            _ => {
                if !grupo {
                    if de.is_ipv4() {
                        self.recusar(de, para, original, 2, 0);
                    } else if self.pode_avisar() {
                        // Próximo cabeçalho desconhecido, e onde ele está.
                        let mut r = 6u32.to_be_bytes().to_vec();
                        r.extend(&original[..original.len().min(1232)]);
                        let _ = self.mandar_ip(para, de, ICMP6, &fazer_icmp(&para, &de, 4, 1, &r));
                    }
                }
                None
            }
        }
    }

    fn eco_chegou(&mut self, de: IpAddr, para: IpAddr, d: &[u8]) -> Option<()> {
        let id = n16(d, 4)?;
        let s = self.soquetes.values_mut().find(|s| {
            s.especie == Especie::Eco && s.local.is_some_and(|l| l.port() == id && (l.ip().is_unspecified() || l.ip() == para) && l.is_ipv4() == de.is_ipv4())
        })?;
        s.guardar(SocketAddr::new(de, n16(d, 6)?), &d[8..]);
        Some(())
    }

    fn chegou_icmp4(&mut self, de: IpAddr, para: IpAddr, d: &[u8], grupo: bool) -> Option<()> {
        match *d.first()? {
            0 => self.eco_chegou(de, para, d),
            8 if !grupo && d.len() >= 8 => self.mandar_ip(para, de, ICMP, &fazer_icmp(&para, &de, 0, 0, &d[4..])).ok(),
            tipo @ (3 | 11) => {
                let (codigo, o) = (*d.get(1)?, d.get(8..)?);
                let cabecalho = usize::from(o.first()? & 15) * 4;
                let maior = (tipo == 3 && codigo == 4).then(|| n16(d, 6)).flatten().map(|m| u32::from(m).max(576));
                let f = if tipo == 3 && matches!(codigo, 2 | 3) { Falha::Recusada } else { Falha::SemMaquina };
                self.deu_errado(ip4(o, 12)?.into(), ip4(o, 16)?.into(), *o.get(9)?, o.get(cabecalho..)?, f, maior)
            }
            _ => None,
        }
    }

    /// Um pacote nosso não chegou. Os endereços e as portas dizem de qual soquete ele era.
    fn deu_errado(&mut self, de: IpAddr, para: IpAddr, tipo: u8, d: &[u8], f: Falha, maior: Option<u32>) -> Option<()> {
        let (minha, dele) = (n16(d, 0)?, n16(d, 2)?);
        let (meu, outro) = (SocketAddr::new(de, minha), SocketAddr::new(para, dele));
        let (id, s) = match tipo {
            TCP => self.soquetes.iter_mut().find(|(_, s)| {
                let numero = n32(d, 4).unwrap_or(0);
                s.tcp.as_ref().is_some_and(|t| t.local == meu && t.remoto == outro && t.a_caminho(numero))
            })?,
            UDP => self.soquetes.iter_mut().find(|(_, s)| {
                s.especie == Especie::Udp && s.local.is_some_and(|l| l.port() == minha && l.is_ipv4() == de.is_ipv4())
                    && s.remoto.is_none_or(|r| r == outro)
            })?,
            ICMP | ICMP6 => {
                let id = n16(d, 4)?;
                let s = self.soquetes.iter_mut().find(|(_, s)| s.especie == Especie::Eco && s.local.is_some_and(|l| l.port() == id))?;
                s.1.falha = Some(f);
                return Some(());
            }
            _ => return None,
        };
        let id = *id;
        if let Some(m) = maior {
            let ate = self.agora + CAMINHO_VALE;
            let antes = self.caminho(&para);
            if m < antes {
                if self.caminhos.len() >= 256 {
                    self.caminhos.clear();
                }
                self.caminhos.insert(para, (m, ate));
                let (mss, agora) = (self.mss(&para), self.agora);
                let mut fora = Vec::new();
                if let Some(t) = self.soquetes.get_mut(&id).and_then(|s| s.tcp.as_mut()) {
                    t.encolher(mss, agora, &mut fora);
                }
                self.mandar_segmentos(de, para, fora);
            }
            return Some(());
        }
        match &mut s.tcp {
            // Só derruba quem ainda está ligando: depois disso o TCP insiste sozinho.
            Some(t) if t.estado == tcp::Estado::SynEnviado => {
                t.desistir(f);
                self.depois(id);
            }
            Some(_) => {}
            // O Windows avisa assim quem usa UDP.
            None => s.falha = Some(if f == Falha::Recusada { Falha::Resetada } else { f }),
        }
        Some(())
    }

    fn chegou_icmp6(&mut self, n: Option<usize>, de: IpAddr, para: IpAddr, saltos: u8, d: &[u8], grupo: bool) -> Option<()> {
        match *d.first()? {
            128 if !grupo && d.len() >= 8 => return self.mandar_ip(para, de, ICMP6, &fazer_icmp(&para, &de, 129, 0, &d[4..])).ok(),
            129 => return self.eco_chegou(de, para, d),
            tipo @ 1..=4 => {
                let o = d.get(8..)?;
                let p = Pacote { dados: o.get(40..)?, ..abrir_v6_cortado(o)? };
                let maior = (tipo == 2).then(|| n32(d, 4)).flatten().map(|m| m.max(1280));
                let f = if tipo == 1 && d[1] == 4 { Falha::Recusada } else { Falha::SemMaquina };
                return self.deu_errado(p.de, p.para, p.tipo, p.dados, f, maior);
            }
            _ => {}
        }
        // Daqui para baixo, só vale o que veio de alguém da mesma rede.
        let n = n?;
        if saltos != 255 || *d.get(1)? != 0 {
            return None;
        }
        let opcoes = |de: usize| {
            let mut v = Vec::new();
            let mut o = d.get(de..).unwrap_or(&[]);
            while let [t, m, ..] = o {
                let m = usize::from(*m) * 8;
                if m == 0 || m > o.len() {
                    return None;
                }
                v.push((*t, &o[..m]));
                o = &o[m..];
            }
            Some(v)
        };
        let fisico = |v: &[(u8, &[u8])], t: u8| v.iter().find(|o| o.0 == t).and_then(|o| o.1[2..].first_chunk::<6>().copied());
        match d[0] {
            135 => {
                let alvo = IpAddr::V6(ip6(d, 8)?);
                let v = opcoes(24)?;
                if de.is_unspecified() {
                    self.conflito(n, alvo);
                } else if let Some(m) = fisico(&v, 1) {
                    self.aprender(n, de, m, true, true);
                }
                if self.placas[n].tem(&alvo) {
                    let resposta = if de.is_unspecified() { TODOS_OS_NOS.into() } else { de };
                    // Fomos perguntados; o endereço vale no lugar do que houver.
                    let mut r = alloc::vec![if de.is_unspecified() { 0x20 } else { 0x60 }, 0, 0, 0];
                    r.extend(bytes(&alvo));
                    r.extend([2, 1]);
                    r.extend(self.placas[n].mac);
                    let b = fazer_ip(&alvo, &resposta, ICMP6, 255, 0, None, &fazer_icmp(&alvo, &resposta, 136, 0, &r));
                    self.para_vizinho(n, resposta, b);
                }
            }
            136 => {
                let alvo = IpAddr::V6(ip6(d, 8)?);
                let v = opcoes(24)?;
                self.conflito(n, alvo);
                let mac = fisico(&v, 2).or_else(|| self.placas[n].vizinhos.get(&alvo)?.mac)?;
                if !self.nosso(&alvo) {
                    self.aprender(n, alvo, mac, false, d[4] & 0x20 != 0);
                }
            }
            134 => self.anuncio(n, de, d, &opcoes(16)?, |v| fisico(v, 1))?,
            _ => {}
        }
        Some(())
    }

    /// Um roteador disse como a rede é.
    fn anuncio(&mut self, n: usize, de: IpAddr, d: &[u8], opcoes: &[(u8, &[u8])], fisico: impl Fn(&[(u8, &[u8])]) -> Option<Mac>) -> Option<()> {
        let IpAddr::V6(roteador) = de else { return None };
        if !da_ligacao(&roteador) {
            return None;
        }
        let agora = self.agora;
        let ate = |s: u32| if s == u32::MAX { u64::MAX } else { agora + u64::from(s) * 1000 };
        if let Some(m) = fisico(opcoes) {
            self.aprender(n, de, m, true, true);
        }
        let p = &mut self.placas[n];
        p.pergunta_roteador = None;
        if d[4] > 0 {
            p.saltos = d[4];
        }
        let vale = n16(d, 6)?;
        p.roteadores.retain(|r| r.0 != roteador);
        if vale > 0 && p.roteadores.len() < 8 {
            p.roteadores.push((roteador, ate(vale.into())));
        }
        for (tipo, o) in opcoes {
            match (tipo, o.len()) {
                (3, 32) => {
                    let (bits, marcas, valido, preferido, rede) = (o[2], o[3], n32(o, 4)?, n32(o, 8)?, ip6(o, 16)?);
                    if bits > 128 || rede.is_multicast() || da_ligacao(&rede) || preferido > valido {
                        continue;
                    }
                    if marcas & 0x80 != 0 {
                        let p = &mut self.placas[n].prefixos;
                        p.retain(|x| (x.0, x.1) != (rede, bits));
                        if valido > 0 && p.len() < 16 {
                            p.push((rede, bits, ate(valido)));
                        }
                    }
                    if marcas & 0x40 != 0 && bits == 64 {
                        let tem = self.placas[n].enderecos.iter().find(|e| e.ip.is_ipv6() && na_rede(e.ip, rede.into(), 64)).copied();
                        // Um anúncio falso não pode acabar com o endereço de uma vez (RFC 4862).
                        let minimo = tem.map_or(0, |e| e.valido.min(agora + 7_200_000));
                        let fim = ate(valido).max(minimo);
                        let ip = tem.map(|e| e.ip).or_else(|| (valido > 0).then(|| self.meu_final(n, rede, 0).into()));
                        if let Some(ip) = ip.filter(|_| tem.is_some() || self.placas[n].enderecos.len() < 16) {
                            self.por_endereco(n, ip, 64, ate(preferido), fim, false);
                        }
                    }
                }
                (5, 8) => {
                    let m = n32(o, 4)?;
                    if (1280..=u32::from(MTU)).contains(&m) {
                        self.placas[n].mtu = m as u16;
                    }
                }
                (25, 24..) => {
                    let vale = n32(o, 4)?;
                    for s in o[8..].as_chunks::<16>().0.iter().map(|s| Ipv6Addr::from(*s)) {
                        let l = &mut self.placas[n].dns6;
                        l.retain(|x| x.0 != s);
                        if vale > 0 && l.len() < 4 {
                            l.push((s, ate(vale)));
                        }
                    }
                }
                _ => {}
            }
        }
        Some(())
    }

    fn chegou_udp(&mut self, n: Option<usize>, de: IpAddr, para: IpAddr, d: &[u8], original: &[u8], grupo: bool) -> Option<()> {
        let (porta_dele, minha, tamanho) = (n16(d, 0)?, n16(d, 2)?, usize::from(n16(d, 4)?));
        let d = d.get(..tamanho).filter(|d| d.len() >= 8)?;
        // No IPv4 a soma pode faltar.
        if (n16(d, 6)? != 0 || de.is_ipv6()) && soma_com_enderecos(&de, &para, UDP, d) != 0 {
            return None;
        }
        let dados = &d[8..];
        if let Some(n) = n.filter(|_| minha == 68 && porta_dele == 67) {
            let (mac, agora) = (self.placas[n].mac, self.agora);
            if let Some(v) = self.placas[n].dhcp.chegou(dados, &mac, agora) {
                self.novidade(n, v);
            }
            return Some(());
        }
        let quem = SocketAddr::new(de, porta_dele);
        let mut algum = false;
        // O mais específico ganha; o que vai a todos chega a todos.
        let mut certos: Vec<(u32, Id)> = self.soquetes.iter().filter_map(|(i, s)| {
            let l = s.local.filter(|_| s.especie == Especie::Udp)?;
            let serve = l.port() == minha && l.is_ipv4() == de.is_ipv4() && (l.ip().is_unspecified() || l.ip() == para || grupo)
                && s.remoto.is_none_or(|r| r == quem);
            serve.then_some((u32::from(s.remoto.is_some()) * 2 + u32::from(!l.ip().is_unspecified()), *i))
        }).collect();
        certos.sort_by(|a, b| b.cmp(a));
        for (_, i) in certos.iter().take(if grupo { usize::MAX } else { 1 }) {
            algum = true;
            self.soquetes.get_mut(i)?.guardar(quem, dados);
        }
        if !algum && !grupo {
            self.recusar(de, para, original, 3, 4);
        }
        Some(())
    }

    fn chegou_tcp(&mut self, de: IpAddr, para: IpAddr, d: &[u8]) -> Option<()> {
        let p = Segmento::ler(d)?;
        let (meu, dele, agora) = (SocketAddr::new(para, p.para), SocketAddr::new(de, p.de), self.agora);
        let achado = self.soquetes.iter().find(|(_, s)| s.tcp.as_ref().is_some_and(|t| {
            t.local == meu && t.remoto == dele && t.estado != tcp::Estado::Fechada
        })).map(|(i, _)| *i);
        let mut fora = Vec::new();
        if let Some(i) = achado {
            let t = self.soquetes.get_mut(&i)?.tcp.as_mut()?;
            if t.pode_dar_lugar(&p) {
                t.desistir(Falha::Abortada);
                self.depois(i);
            } else {
                t.chegou(&p, agora, &mut fora);
                self.mandar_segmentos(para, de, fora);
                self.depois(i);
                return Some(());
            }
        }
        let escuta = self.soquetes.iter().filter(|(_, s)| {
            s.escuta.is_some() && s.local.is_some_and(|l| l.port() == p.para && l.is_ipv4() == de.is_ipv4() && (l.ip().is_unspecified() || l.ip() == para))
        }).max_by_key(|(_, s)| s.local.is_some_and(|l| !l.ip().is_unspecified())).map(|(i, _)| *i);
        match escuta {
            Some(e) if p.tem(tcp::SYN) && !p.tem(tcp::ACK | tcp::RST | tcp::FIM) => {
                let cabem = self.soquetes[&e].escuta.as_ref()?.cabem;
                let meias: Vec<Id> = self.soquetes.iter().filter(|(_, s)| {
                    s.da_escuta == Some(e) && s.tcp.as_ref().is_some_and(|t| t.estado == tcp::Estado::SynRecebido)
                }).map(|(i, _)| *i).collect();
                let prontas = self.soquetes[&e].escuta.as_ref()?.prontas.len();
                // Cheio: quem liga tenta de novo sozinho.
                if prontas >= cabem || self.soquetes.len() >= MAXIMO_SOQUETES {
                    return None;
                }
                // Muitos pela metade é sinal de abuso; o mais velho dá o lugar.
                if meias.len() >= cabem.max(16) {
                    self.soquetes.remove(&meias[0]);
                }
                let (mss, inicial) = (self.mss(&de), self.inicial(meu, dele));
                let mut t = Tcp::passiva(meu, dele, inicial, mss, &p, agora, &mut fora);
                t.sem_atraso = self.soquetes[&e].sem_atraso;
                let novo = Soquete { local: Some(meu), remoto: Some(dele), tcp: Some(t), da_escuta: Some(e), ..Soquete::novo(Especie::Tcp, de.is_ipv6()) };
                self.por_soquete(novo);
            }
            _ => fora.extend(tcp::recusar(meu, dele, &p)),
        }
        self.mandar_segmentos(para, de, fora);
        Some(())
    }

    /// Primeiro número de uma conexão (RFC 6528).
    fn inicial(&self, meu: SocketAddr, dele: SocketAddr) -> u32 {
        let mut b = bytes(&meu.ip());
        b.extend(bytes(&dele.ip()));
        b.extend(meu.port().to_be_bytes());
        b.extend(dele.port().to_be_bytes());
        (self.sorte.resumo(&b) as u32).wrapping_add((self.agora as u32).wrapping_mul(250))
    }

    /// Acerta o soquete depois que a conexão mudou.
    fn depois(&mut self, i: Id) {
        let Some(s) = self.soquetes.get_mut(&i) else { return };
        let Some(t) = &s.tcp else { return };
        let fechada = t.estado == tcp::Estado::Fechada;
        if let Some(f) = t.falha.filter(|_| fechada && !s.largado) {
            s.falha = s.falha.or(Some(f));
        }
        if fechada && s.largado {
            self.soquetes.remove(&i);
            return;
        }
        if let Some(e) = s.da_escuta {
            if t.estado == tcp::Estado::SynRecebido {
                return;
            }
            let Some(l) = self.soquetes.get_mut(&e).and_then(|s| s.escuta.as_mut()) else { return };
            if fechada {
                l.prontas.retain(|p| *p != i);
                self.soquetes.remove(&i);
            } else if !l.prontas.contains(&i) {
                l.prontas.push_back(i);
            }
        }
    }

    // --- tempo ---

    /// Quando `passar` precisa ser chamada de novo.
    pub fn prazo(&self) -> Option<u64> {
        let placas = self.placas.iter().filter(|p| p.cabo).flat_map(|p| {
            let e = p.enderecos.iter().flat_map(|e| [e.prova.map(|x| x.1), Some(e.valido).filter(|v| *v != u64::MAX)]);
            let v = p.vizinhos.values().map(|v| v.pergunta.map(|x| x.1));
            let r = p.roteadores.iter().map(|r| Some(r.1)).chain(p.prefixos.iter().map(|x| Some(x.2))).chain(p.dns6.iter().map(|x| Some(x.1)));
            e.chain(v).chain(r).chain([p.dhcp.prazo(), p.pergunta_roteador.map(|x| x.1)]).flatten()
        });
        let tcp = self.soquetes.values().filter_map(|s| s.tcp.as_ref()?.prazo());
        let nomes = self.procuras.values().flat_map(|p| p.tipos.iter().flatten().map(|t| t.prazo));
        let partes = self.remontagens.values().map(|r| r.ate);
        placas.chain(tcp).chain(nomes).chain(partes).filter(|p| *p != u64::MAX).min()
    }

    /// Faz o que já venceu.
    pub fn passar(&mut self, agora: u64) {
        self.agora = agora;
        for n in 0..self.placas.len() {
            if self.placas[n].cabo {
                self.passar_placa(n);
            }
        }
        self.remontagens.retain(|_, r| r.ate > agora);
        self.caminhos.retain(|_, c| c.1 > agora);
        let ids: Vec<Id> = self.soquetes.iter().filter(|(_, s)| {
            s.tcp.as_ref().and_then(|t| t.prazo()).is_some_and(|p| p <= agora)
        }).map(|(i, _)| *i).collect();
        for i in ids {
            let mut fora = Vec::new();
            let Some(t) = self.soquetes.get_mut(&i).and_then(|s| s.tcp.as_mut()) else { continue };
            t.passar(agora, &mut fora);
            let (de, para) = (t.local.ip(), t.remoto.ip());
            self.mandar_segmentos(de, para, fora);
            self.depois(i);
        }
        self.escoar();
        self.passar_nomes();
        self.escoar();
    }

    fn passar_placa(&mut self, n: usize) {
        let agora = self.agora;
        let mac = self.placas[n].mac;
        let (pedido, novidade) = self.placas[n].dhcp.passar(&mac, agora, &mut self.sorte);
        if let Some(v) = novidade {
            self.novidade(n, v);
        }
        if let Some(p) = pedido {
            self.mandar_dhcp(n, p);
        }
        // Conferir se mais alguém usa nossos endereços novos.
        for i in 0..self.placas[n].enderecos.len() {
            let e = &mut self.placas[n].enderecos[i];
            let Some((vezes, quando)) = e.prova.filter(|x| x.1 <= agora) else { continue };
            let _ = quando;
            e.prova = (vezes < PROVAS).then_some((vezes + 1, agora + ENTRE_PROVAS));
            let (ip, pronto) = (e.ip, e.pronto());
            match (ip, pronto) {
                (IpAddr::V4(i), false) => self.arp(n, 1, Ipv4Addr::UNSPECIFIED, [0; 6], i, TODOS),
                // É nosso: avisa a todos.
                (IpAddr::V4(i), true) => self.arp(n, 1, i, [0; 6], i, TODOS),
                // Uma pergunta basta no IPv6, e o intervalo de todas serve de espera.
                (IpAddr::V6(i), false) if vezes == 0 => {
                    let (de, para): (IpAddr, IpAddr) = (vazio(true), grupo_de(&i).into());
                    let mut r = alloc::vec![0; 4];
                    r.extend(i.octets());
                    let b = fazer_ip(&de, &para, ICMP6, 255, 0, None, &fazer_icmp(&de, &para, 135, 0, &r));
                    self.para_vizinho(n, para, b);
                }
                _ => {}
            }
        }
        let p = &mut self.placas[n];
        let tinha = p.enderecos.len();
        p.enderecos.retain(|e| e.valido > agora);
        let perdeu = p.enderecos.len() != tinha;
        p.roteadores.retain(|r| r.1 > agora);
        p.prefixos.retain(|r| r.2 > agora);
        p.dns6.retain(|r| r.1 > agora);
        if let Some((vezes, _)) = p.pergunta_roteador.filter(|x| x.1 <= agora) {
            p.pergunta_roteador = (vezes < 2).then_some((vezes + 1, agora + 4000));
            let para = IpAddr::V6(TODOS_OS_ROTEADORES);
            if let Some(de) = self.origem_na_placa(n, &para) {
                let mut r = alloc::vec![0, 0, 0, 0, 1, 1];
                r.extend(mac);
                let b = fazer_ip(&de, &para, ICMP6, 255, 0, None, &fazer_icmp(&de, &para, 133, 0, &r));
                self.para_vizinho(n, para, b);
            }
        }
        if perdeu {
            self.derrubar_sem_endereco();
        }
        // Vizinhos que não responderam.
        let vencidos: Vec<IpAddr> = self.placas[n].vizinhos.iter()
            .filter(|(_, v)| v.pergunta.is_some_and(|x| x.1 <= agora)).map(|(i, _)| *i).collect();
        for ip in vencidos {
            let Some(v) = self.placas[n].vizinhos.get_mut(&ip) else { continue };
            let Some((vezes, _)) = v.pergunta else { continue };
            if vezes >= 3 {
                let perdidos = core::mem::take(&mut v.fila);
                self.placas[n].vizinhos.remove(&ip);
                for b in perdidos {
                    self.nao_foi(&b);
                }
            } else {
                v.pergunta = Some((vezes + 1, agora + ENTRE_PERGUNTAS));
                self.perguntar_vizinho(n, ip, None);
            }
        }
    }

    /// Um pacote nosso não achou o vizinho.
    fn nao_foi(&mut self, b: &[u8]) -> Option<()> {
        let p = if b.first()? >> 4 == 4 { abrir_v4(b)? } else { abrir_v6(b)? };
        let d = p.dados.to_vec();
        self.deu_errado(p.de, p.para, p.tipo, &d, Falha::SemMaquina, None)
    }

    // --- soquetes ---

    fn por_soquete(&mut self, s: Soquete) -> Id {
        while self.soquetes.contains_key(&self.proximo) || self.proximo == 0 {
            self.proximo = self.proximo.wrapping_add(1);
        }
        let i = self.proximo;
        self.proximo = i.wrapping_add(1);
        self.soquetes.insert(i, s);
        i
    }

    pub fn abrir(&mut self, especie: Especie, v6: bool) -> Resultado<Id> {
        if self.soquetes.len() >= MAXIMO_SOQUETES {
            return Err(Falha::SemMemoria);
        }
        Ok(self.por_soquete(Soquete::novo(especie, v6)))
    }

    /// Soquetes que ninguém fechou, para os testes.
    pub fn em_uso(&self) -> usize {
        self.soquetes.values().filter(|s| !s.largado).count()
    }

    /// O mesmo, com as conexões que ainda estão terminando.
    pub fn abertos(&self) -> usize {
        self.soquetes.len()
    }

    fn soq(&mut self, i: Id) -> Resultado<&mut Soquete> {
        self.soquetes.get_mut(&i).filter(|s| !s.largado).ok_or(Falha::Invalido)
    }

    fn ocupada(&self, i: Id, especie: Especie, a: SocketAddr) -> bool {
        self.soquetes.iter().any(|(j, s)| {
            // Conexões que vieram de uma escuta dividem a porta dela.
            *j != i && s.especie == especie && !s.largado && !(s.tcp.is_some() && s.veio_de_fora())
                && s.local.is_some_and(|l| l.port() == a.port() && l.is_ipv4() == a.is_ipv4()
                    && (l.ip() == a.ip() || l.ip().is_unspecified() || a.ip().is_unspecified()))
        })
    }

    /// Escolhe o endereço e a porta daqui; porta zero deixa escolher.
    pub fn prender(&mut self, i: Id, a: SocketAddr) -> Resultado<SocketAddr> {
        let s = self.soq(i)?;
        let especie = s.especie;
        if s.local.is_some() || s.v6 != a.is_ipv6() {
            return Err(Falha::Invalido);
        }
        let conferindo = self.placas.iter().any(|p| p.enderecos.iter().any(|e| e.ip == a.ip()));
        if !a.ip().is_unspecified() && !self.nosso(&a.ip()) && !conferindo {
            return Err(Falha::SemEndereco);
        }
        let mut a = SocketAddr::new(a.ip(), a.port());
        if a.port() == 0 {
            let livre = (0..200).find_map(|_| {
                let p = 49152 + (self.sorte.numero() % 16384) as u16;
                let b = SocketAddr::new(a.ip(), p);
                (!self.ocupada(i, especie, b)).then_some(b)
            });
            a = livre.ok_or(Falha::SemMemoria)?;
        } else if self.ocupada(i, especie, a) {
            return Err(Falha::EmUso);
        }
        self.soq(i)?.local = Some(a);
        Ok(a)
    }

    pub fn escutar(&mut self, i: Id, cabem: usize) -> Resultado<()> {
        let s = self.soq(i)?;
        match (s.especie, &mut s.escuta) {
            (Especie::Tcp, _) if s.local.is_none() => Err(Falha::Invalido),
            (Especie::Tcp, _) if s.tcp.is_some() => Err(Falha::JaLigada),
            (Especie::Tcp, e) => {
                let cabem = cabem.clamp(1, 200);
                match e {
                    Some(e) => e.cabem = cabem,
                    None => *e = Some(Escuta { cabem, prontas: VecDeque::new() }),
                }
                Ok(())
            }
            _ => Err(Falha::OutroTipo),
        }
    }

    pub fn aceitar(&mut self, i: Id) -> Resultado<(Id, SocketAddr)> {
        let e = self.soq(i)?.escuta.as_mut().ok_or(Falha::Invalido)?;
        let n = e.prontas.pop_front().ok_or(Falha::Espera)?;
        let s = self.soq(n)?;
        s.da_escuta = None;
        Ok((n, s.remoto.ok_or(Falha::Invalido)?))
    }

    /// TCP: começa a ligar; `situacao` diz quando deu certo. Outros: fixa com quem se fala.
    pub fn ligar(&mut self, i: Id, para: SocketAddr, agora: u64) -> Resultado<()> {
        self.agora = agora;
        let s = self.soq(i)?;
        if s.v6 != para.is_ipv6() {
            return Err(Falha::Invalido);
        }
        let (especie, local) = (s.especie, s.local);
        // Zero quer dizer este computador, mas o Windows não aceita.
        if para.ip().is_unspecified() || para.port() == 0 && especie != Especie::Eco {
            return Err(Falha::SemEndereco);
        }
        let para = SocketAddr::new(para.ip(), para.port());
        if especie != Especie::Tcp {
            let origem = self.origem(&para.ip())?;
            let l = match local {
                Some(l) => l,
                None => self.prender(i, SocketAddr::new(origem, 0))?,
            };
            let s = self.soq(i)?;
            s.local = Some(if l.ip().is_unspecified() { SocketAddr::new(origem, l.port()) } else { l });
            s.remoto = Some(para);
            s.fila.retain(|f| f.0 == para);
            s.bytes = s.fila.iter().map(|f| f.1.len()).sum();
            return Ok(());
        }
        match (&s.escuta, &s.tcp) {
            (Some(_), _) => return Err(Falha::Invalido),
            (_, Some(t)) if t.estado == tcp::Estado::SynEnviado => return Err(Falha::JaLigando),
            (_, Some(t)) if t.estado != tcp::Estado::Fechada => return Err(Falha::JaLigada),
            _ => {}
        }
        if para.ip().is_multicast() || matches!(para.ip(), IpAddr::V4(i) if i.is_broadcast()) {
            return Err(Falha::SemAcesso);
        }
        let origem = self.origem(&para.ip())?;
        let origem = local.map(|l| l.ip()).filter(|i| !i.is_unspecified()).unwrap_or(origem);
        let porta = match local {
            Some(l) => l.port(),
            None => self.prender(i, SocketAddr::new(origem, 0))?.port(),
        };
        let meu = SocketAddr::new(origem, porta);
        let repetida = |t: &Tcp| t.local == meu && t.remoto == para && t.estado != tcp::Estado::Fechada;
        if self.soquetes.values().any(|s| s.tcp.as_ref().is_some_and(repetida)) {
            return Err(Falha::EmUso);
        }
        let (mss, inicial) = (self.mss(&para.ip()), self.inicial(meu, para));
        let mut fora = Vec::new();
        let mut t = Tcp::ativa(meu, para, inicial, mss, agora, &mut fora);
        let s = self.soq(i)?;
        t.sem_atraso = s.sem_atraso;
        (s.local, s.remoto, s.falha, s.tcp) = (Some(meu), Some(para), None, Some(t));
        self.mandar_segmentos(origem, para.ip(), fora);
        self.escoar();
        Ok(())
    }

    pub fn situacao(&mut self, i: Id) -> Resultado<Situacao> {
        let s = self.soq(i)?;
        let falha = s.falha;
        if let Some(e) = &s.escuta {
            return Ok(Situacao { ler: !e.prontas.is_empty(), falha, ..Default::default() });
        }
        if s.especie != Especie::Tcp {
            return Ok(Situacao { ler: !s.fila.is_empty() || falha.is_some(), gravar: true, ligado: s.remoto.is_some(), falha });
        }
        let Some(t) = &s.tcp else { return Ok(Situacao { falha, ..Default::default() }) };
        let ligado = !matches!(t.estado, tcp::Estado::SynEnviado | tcp::Estado::SynRecebido | tcp::Estado::Fechada) || t.estado == tcp::Estado::Fechada && t.falha.is_none();
        let (n, acabou) = t.a_ler();
        Ok(Situacao { ler: n > 0 || acabou || falha.is_some(), gravar: t.espaco() > 0 || falha.is_some(), ligado, falha })
    }

    /// Devolve e esquece a falha de um soquete.
    pub fn tirar_falha(&mut self, i: Id) -> Resultado<Option<Falha>> {
        Ok(self.soq(i)?.falha.take())
    }

    pub fn nomes_do_soquete(&mut self, i: Id) -> Resultado<(Option<SocketAddr>, Option<SocketAddr>)> {
        let s = self.soq(i)?;
        Ok((s.local, s.remoto))
    }

    /// 0: não juntar pedaços pequenos; 1: poder mandar a todos.
    pub fn opcao(&mut self, i: Id, qual: u64, v: bool) -> Resultado<()> {
        let s = self.soq(i)?;
        match qual {
            0 => {
                s.sem_atraso = v;
                if let Some(t) = &mut s.tcp {
                    t.sem_atraso = v;
                }
            }
            1 => s.pode_todos = v,
            _ => return Err(Falha::Invalido),
        }
        Ok(())
    }

    /// Manda em uma conexão. Pode aceitar só uma parte.
    pub fn mandar(&mut self, i: Id, b: &[u8], agora: u64) -> Resultado<usize> {
        self.agora = agora;
        let s = self.soq(i)?;
        if s.especie != Especie::Tcp {
            let para = s.remoto.ok_or(Falha::Desligada)?;
            return self.mandar_para(i, para, b, agora);
        }
        if let Some(f) = s.falha {
            return Err(f);
        }
        let t = s.tcp.as_mut().ok_or(Falha::Desligada)?;
        match t.estado {
            tcp::Estado::SynEnviado | tcp::Estado::SynRecebido => return Err(Falha::Desligada),
            _ if t.fim_pedido() => return Err(Falha::Terminada),
            tcp::Estado::Fechada => return Err(Falha::Abortada),
            _ if b.is_empty() => return Ok(0),
            _ => {}
        }
        let mut fora = Vec::new();
        let n = t.gravar(b, agora, &mut fora);
        let (de, para) = (t.local.ip(), t.remoto.ip());
        self.mandar_segmentos(de, para, fora);
        self.escoar();
        if n == 0 { Err(Falha::Espera) } else { Ok(n) }
    }

    pub fn mandar_para(&mut self, i: Id, para: SocketAddr, b: &[u8], agora: u64) -> Resultado<usize> {
        self.agora = agora;
        let s = self.soq(i)?;
        let (especie, pode_todos) = (s.especie, s.pode_todos);
        if especie == Especie::Tcp || s.v6 != para.is_ipv6() {
            return Err(Falha::Invalido);
        }
        if b.len() > MAIOR_UDP {
            return Err(Falha::Grande);
        }
        if para.ip().is_unspecified() || para.port() == 0 && especie == Especie::Udp {
            return Err(Falha::SemEndereco);
        }
        let a_todos = matches!(para.ip(), IpAddr::V4(p) if p.is_broadcast()
            || self.placas.iter().any(|x| x.enderecos.iter().any(|e| e.ip.is_ipv4() && de_todos(p, e))));
        if a_todos && !pode_todos {
            return Err(Falha::SemAcesso);
        }
        let origem = self.origem(&para.ip())?;
        let l = match self.soq(i)?.local {
            Some(l) => l,
            None => self.prender(i, SocketAddr::new(vazio(para.is_ipv6()), 0))?,
        };
        let de = if l.ip().is_unspecified() { origem } else { l.ip() };
        if especie == Especie::Eco {
            let (tipo, ip) = if para.is_ipv4() { (8, ICMP) } else { (128, ICMP6) };
            let mut r = l.port().to_be_bytes().to_vec();
            r.extend(para.port().to_be_bytes());
            r.extend(b);
            self.mandar_ip(de, para.ip(), ip, &fazer_icmp(&de, &para.ip(), tipo, 0, &r))?;
        } else {
            self.mandar_ip(de, para.ip(), UDP, &fazer_udp(SocketAddr::new(de, l.port()), para, b))?;
        }
        self.escoar();
        Ok(b.len())
    }

    /// Lê de uma conexão; zero quer dizer que o outro lado terminou.
    pub fn receber(&mut self, i: Id, b: &mut [u8], tirar: bool, agora: u64) -> Resultado<usize> {
        self.agora = agora;
        let s = self.soq(i)?;
        if s.especie != Especie::Tcp {
            return self.receber_de(i, b, tirar).map(|r| r.0);
        }
        if s.sem_leitura {
            return Err(Falha::Terminada);
        }
        let falha = s.falha;
        let t = s.tcp.as_mut().ok_or(Falha::Desligada)?;
        let (n, acabou) = t.a_ler();
        if n == 0 {
            return match falha {
                Some(f) => Err(f),
                None if acabou => Ok(0),
                None if matches!(t.estado, tcp::Estado::SynEnviado) => Err(Falha::Desligada),
                None => Err(Falha::Espera),
            };
        }
        let mut fora = Vec::new();
        let n = t.ler(b, tirar, &mut fora);
        let (de, para) = (t.local.ip(), t.remoto.ip());
        self.mandar_segmentos(de, para, fora);
        self.escoar();
        Ok(n)
    }

    /// Lê uma mensagem inteira. A que não cabe é cortada, como o Windows documenta: devolve quanto
    /// ela tinha, e quem chama compara.
    pub fn receber_de(&mut self, i: Id, b: &mut [u8], tirar: bool) -> Resultado<(usize, SocketAddr)> {
        let s = self.soq(i)?;
        if s.especie == Especie::Tcp {
            return Err(Falha::OutroTipo);
        }
        if s.sem_leitura {
            return Err(Falha::Terminada);
        }
        if s.local.is_none() {
            return Err(Falha::Invalido);
        }
        if let Some(f) = s.falha.take() {
            return Err(f);
        }
        let (de, d) = s.fila.front().ok_or(Falha::Espera)?;
        let (de, tinha) = (*de, d.len());
        let n = tinha.min(b.len());
        b[..n].copy_from_slice(&d[..n]);
        if tirar {
            s.fila.pop_front();
            s.bytes -= tinha;
        }
        Ok((tinha, de))
    }

    /// Termina um sentido ou os dois: 0 ler, 1 mandar, 2 ambos.
    pub fn terminar(&mut self, i: Id, qual: u64, agora: u64) -> Resultado<()> {
        self.agora = agora;
        let s = self.soq(i)?;
        if qual > 2 {
            return Err(Falha::Invalido);
        }
        if s.especie == Especie::Tcp && s.tcp.is_none() || s.especie != Especie::Tcp && s.remoto.is_none() {
            return Err(Falha::Desligada);
        }
        s.sem_leitura |= qual != 1;
        if let Some(t) = s.tcp.as_mut().filter(|_| qual != 0) {
            let mut fora = Vec::new();
            t.terminar(agora, &mut fora);
            let (de, para) = (t.local.ip(), t.remoto.ip());
            self.mandar_segmentos(de, para, fora);
            self.escoar();
        }
        Ok(())
    }

    /// O programa não usa mais o soquete. O que já foi mandado ainda é entregue.
    pub fn fechar(&mut self, i: Id, agora: u64) {
        self.agora = agora;
        let Some(s) = self.soquetes.get_mut(&i) else { return };
        if let Some(e) = s.escuta.take() {
            let filhas: Vec<Id> = self.soquetes.iter().filter(|(_, s)| s.da_escuta == Some(i)).map(|(j, _)| *j).chain(e.prontas).collect();
            self.soquetes.remove(&i);
            for f in filhas {
                self.abortar(f);
            }
            self.escoar();
            return;
        }
        let Some(t) = s.tcp.as_mut().filter(|t| t.estado != tcp::Estado::Fechada) else {
            self.soquetes.remove(&i);
            return;
        };
        s.largado = true;
        let mut fora = Vec::new();
        t.largar(agora, &mut fora);
        let (de, para) = (t.local.ip(), t.remoto.ip());
        self.mandar_segmentos(de, para, fora);
        self.depois(i);
        self.escoar();
    }

    /// Derruba na hora, avisando o outro lado.
    pub fn abortar(&mut self, i: Id) {
        let Some(s) = self.soquetes.remove(&i) else { return };
        if let Some(mut t) = s.tcp {
            let mut fora = Vec::new();
            t.abortar(&mut fora);
            self.mandar_segmentos(t.local.ip(), t.remoto.ip(), fora);
        }
    }

    // --- nomes ---

    fn servidores(&self) -> Vec<IpAddr> {
        self.placas.iter().filter(|p| p.cabo).flat_map(|p| p.dns()).collect()
    }

    /// Começa a procurar um nome; `achado` diz quando terminou.
    pub fn procurar(&mut self, nome: &str, agora: u64) -> Resultado<Id> {
        self.agora = agora;
        if self.procuras.len() >= 256 {
            return Err(Falha::SemMemoria);
        }
        let mut p = Procura { nome: String::new(), tipos: [None, None], achados: Vec::new(), vale: u32::MAX, vale_nada: u32::MAX, existe: false, falhou: false, ate: agora + TEMPO_DE_PROCURAR };
        let literal = nome.trim_start_matches('[').trim_end_matches(']').parse::<IpAddr>();
        if let Ok(ip) = literal {
            p.achados.push(ip);
        } else {
            let mut n = dns::arrumar(nome).ok_or(Falha::NomeNaoExiste)?;
            if n == "localhost" || n.ends_with(".localhost") {
                p.achados = alloc::vec![Ipv6Addr::LOCALHOST.into(), Ipv4Addr::LOCALHOST.into()];
            } else {
                // Um nome só, sem pontos, é da rede em que estamos.
                if !n.contains('.') && !nome.ends_with('.') {
                    if let Some(s) = self.placas.iter().filter(|p| p.cabo).find_map(|p| p.sufixo.as_deref()).and_then(dns::arrumar) {
                        n.push('.');
                        n.push_str(&s);
                    }
                }
                self.nomes.retain(|_, x| x.1 > agora);
                p.nome = n;
                if !self.nomes.contains_key(&p.nome) {
                    if self.servidores().is_empty() {
                        return Err(Falha::NomeDepois);
                    }
                    for (k, tipo) in [dns::A, dns::AAAA].into_iter().enumerate() {
                        p.tipos[k] = self.nova_pergunta(&p.nome, tipo, 0, false);
                    }
                }
            }
        }
        self.proximo = self.proximo.wrapping_add(1);
        let i = self.proximo;
        self.procuras.insert(i, p);
        self.escoar();
        Ok(i)
    }

    /// Pergunta a um servidor, a partir de uma porta sorteada só para isto.
    fn nova_pergunta(&mut self, nome: &str, tipo: u16, vez: u32, por_tcp: bool) -> Option<Pergunta> {
        let servidores = self.servidores();
        let total = servidores.len() as u32;
        for vez in vez..total * VOLTAS_DO_NOME {
            let servidor = servidores[(vez % total) as usize];
            let id = self.sorte.numero() as u16;
            let s = self.abrir(if por_tcp { Especie::Tcp } else { Especie::Udp }, servidor.is_ipv6()).ok()?;
            let (para, agora) = (SocketAddr::new(servidor, 53), self.agora);
            let b = dns::perguntar(id, nome, tipo);
            let certo = self.ligar(s, para, agora).and_then(|_| if por_tcp { Ok(0) } else { self.mandar(s, &b, agora) });
            if certo.is_ok() {
                let prazo = agora + if por_tcp { 5000 } else { TEMPO_DO_NOME << (vez / total) };
                return Some(Pergunta { tipo, id, soquete: s, por_tcp: por_tcp.then(Vec::new), servidor, vez, prazo });
            }
            self.abortar(s);
        }
        None
    }

    fn ouvir(&mut self, nome: &str, q: &mut Pergunta) -> Option<dns::Resposta> {
        let agora = self.agora;
        let mut b = [0; 1500];
        let Some(junto) = &mut q.por_tcp else {
            loop {
                match self.receber(q.soquete, &mut b, true, agora) {
                    Ok(n) => {
                        // Uma resposta que não bate pode ser de alguém tentando enganar: continua.
                        if let Some(r) = dns::responder(&b[..n.min(b.len())], q.id, nome, q.tipo) {
                            return Some(r);
                        }
                    }
                    Err(Falha::Espera) => return None,
                    Err(_) => return Some(dns::Resposta::Falhou),
                }
            }
        };
        let x = self.situacao(q.soquete).ok()?;
        if x.falha.is_some() {
            return Some(dns::Resposta::Falhou);
        }
        if !x.ligado {
            return None;
        }
        if junto.is_empty() {
            let p = dns::perguntar(q.id, nome, q.tipo);
            let mut m = (p.len() as u16).to_be_bytes().to_vec();
            m.extend(p);
            // Marca que a pergunta já foi; a resposta vem depois deste byte.
            junto.push(0);
            let _ = self.mandar(q.soquete, &m, agora);
        }
        // O fim da conexão pode chegar junto com a resposta inteira.
        let acabou = loop {
            match self.receber(q.soquete, &mut b, true, agora) {
                Ok(0) => break true,
                Ok(n) => junto.extend(&b[..n]),
                Err(Falha::Espera) => break false,
                Err(_) => break true,
            }
        };
        let tudo = &junto[1..];
        let resposta = n16(tudo, 0).and_then(|n| tudo.get(2..2 + usize::from(n)));
        match resposta {
            Some(r) => Some(dns::responder(r, q.id, nome, q.tipo).unwrap_or(dns::Resposta::Falhou)),
            None => acabou.then_some(dns::Resposta::Falhou),
        }
    }

    /// Olha as respostas que chegaram às procuras em andamento.
    pub fn passar_nomes(&mut self) {
        let ids: Vec<Id> = self.procuras.keys().copied().collect();
        for i in ids {
            let Some(mut p) = self.procuras.remove(&i) else { continue };
            if p.ate <= self.agora {
                p.tipos.into_iter().flatten().for_each(|q| self.abortar(q.soquete));
                continue;
            }
            let mut mexeu = false;
            for k in 0..2 {
                let Some(mut q) = p.tipos[k].take() else { continue };
                let r = self.ouvir(&p.nome, &mut q);
                let venceu = q.prazo <= self.agora;
                if r.is_none() && !venceu {
                    p.tipos[k] = Some(q);
                    continue;
                }
                mexeu = true;
                self.abortar(q.soquete);
                use dns::Resposta::*;
                match r {
                    Some(Achou(v, ttl)) => {
                        p.achados.extend(v);
                        (p.existe, p.vale) = (true, p.vale.min(ttl));
                    }
                    Some(Vazio(ttl)) => (p.existe, p.vale_nada) = (true, p.vale_nada.min(ttl)),
                    Some(NaoExiste(ttl)) => p.vale_nada = p.vale_nada.min(ttl),
                    Some(Cortada) if q.por_tcp.is_none() => {
                        // Pergunta ao mesmo servidor, sem limite de tamanho.
                        let _ = q.servidor;
                        p.tipos[k] = self.nova_pergunta(&p.nome, q.tipo, q.vez, true);
                        p.falhou |= p.tipos[k].is_none();
                    }
                    _ => {
                        p.tipos[k] = self.nova_pergunta(&p.nome, q.tipo, q.vez + 1, false);
                        p.falhou |= p.tipos[k].is_none();
                    }
                }
            }
            let dura = if p.achados.is_empty() { p.vale_nada } else { p.vale };
            if mexeu && p.tipos.iter().all(|t| t.is_none()) && !(p.falhou && p.achados.is_empty()) && dura > 0 {
                let r = self.resposta(&p);
                if self.nomes.len() >= 1024 {
                    self.nomes.clear();
                }
                // Com um dos tipos sem resposta, a lista pode estar incompleta: vale pouco.
                let vale = if p.falhou { 5 } else { dura };
                self.nomes.insert(p.nome.clone(), (r, self.agora + u64::from(vale) * 1000));
            }
            self.procuras.insert(i, p);
        }
    }

    fn resposta(&self, p: &Procura) -> Resultado<Vec<IpAddr>> {
        if p.achados.is_empty() {
            return Err(match (p.falhou, p.existe) {
                (true, _) => Falha::NomeDepois,
                (_, true) => Falha::NomeSemEndereco,
                _ => Falha::NomeNaoExiste,
            });
        }
        let mut v = p.achados.clone();
        // Primeiro os que temos como alcançar; entre eles, o IPv6.
        v.sort_by_key(|ip| (self.origem(ip).is_err(), ip.is_ipv4()));
        Ok(v)
    }

    /// O resultado de uma procura, que então some. `Espera` se ela não terminou.
    pub fn achado(&mut self, i: Id, agora: u64) -> Resultado<Vec<IpAddr>> {
        self.agora = agora;
        let p = self.procuras.get(&i).ok_or(Falha::Invalido)?;
        if p.tipos.iter().any(|t| t.is_some()) {
            return Err(Falha::Espera);
        }
        let mut p = self.procuras.remove(&i).ok_or(Falha::Invalido)?;
        if p.achados.is_empty() && !p.existe && !p.falhou {
            if let Some((r, _)) = self.nomes.get(&p.nome) {
                match r {
                    Ok(v) => p.achados = v.clone(),
                    Err(f) => return Err(*f),
                }
            }
        }
        // Sem nenhuma resposta nem nada guardado, faltou rede.
        p.falhou |= p.achados.is_empty() && !p.existe && p.vale_nada == u32::MAX;
        self.resposta(&p)
    }

    /// Esquece uma procura que ninguém mais espera.
    pub fn desistir(&mut self, i: Id) {
        if let Some(p) = self.procuras.remove(&i) {
            p.tipos.into_iter().flatten().for_each(|q| self.abortar(q.soquete));
        }
    }
}

/// O começo de um pacote IPv6 nosso, devolvido dentro de um aviso: pode vir cortado.
fn abrir_v6_cortado(o: &[u8]) -> Option<Pacote<'_>> {
    (o.first()? >> 4 == 6).then_some(())?;
    Some(Pacote { de: ip6(o, 8)?.into(), para: ip6(o, 24)?.into(), tipo: o[6], saltos: 0, dados: &[], pedaco: None })
}

impl Soquete {
    fn novo(especie: Especie, v6: bool) -> Self {
        Soquete {
            especie, v6, local: None, remoto: None, fila: VecDeque::new(), bytes: 0, falha: None, pode_todos: false,
            sem_atraso: false, sem_leitura: false, tcp: None, escuta: None, da_escuta: None, largado: false,
        }
    }

    fn veio_de_fora(&self) -> bool {
        self.tcp.as_ref().is_some_and(|t| t.veio_de_fora)
    }

    fn guardar(&mut self, de: SocketAddr, d: &[u8]) {
        if !self.sem_leitura && self.bytes + d.len() <= CABE_UDP && self.fila.len() < 1024 {
            self.bytes += d.len();
            self.fila.push_back((de, d.to_vec()));
        }
    }
}
