//! Duas pilhas ligadas por um fio que perde, repete, atrasa e troca a ordem (specs R01 e R03).

use basculante_comum::rede::{dns, formato::*, Especie, Falha, Id, Rede};
use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

struct Acaso(u64);
impl Acaso {
    fn n(&mut self, ate: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % ate
    }
}

/// Um fio entre computadores. A hora só anda quando não há nada a fazer.
struct Fio {
    r: Vec<Rede>,
    agora: u64,
    vez: u64,
    voando: BTreeMap<(u64, u64), (usize, Vec<u8>)>,
    acaso: Acaso,
    perda: u64,
    repete: u64,
    atraso: u64,
    /// Troca ou engole um quadro.
    mexer: fn(&mut Vec<u8>) -> bool,
    maior: usize,
}

impl Fio {
    fn novo(n: usize, semente: u64) -> Self {
        let r = (0..n).map(|i| {
            let mut r = Rede::nova([semente, i as u64]);
            r.nova_placa([2, 0, 0, 0, 0, i as u8 + 1]);
            r.cabo(0, true, 0);
            r
        }).collect();
        Fio { r, agora: 0, vez: 0, voando: BTreeMap::new(), acaso: Acaso(semente | 1), perda: 0, repete: 0, atraso: 1, mexer: |_| true, maior: 0 }
    }

    fn colher(&mut self) {
        for i in 0..self.r.len() {
            while let Some((_, mut b)) = self.r[i].saida.pop_front() {
                self.maior = self.maior.max(b.len());
                if !(self.mexer)(&mut b) {
                    continue;
                }
                for para in (0..self.r.len()).filter(|p| *p != i) {
                    if self.acaso.n(100) < self.perda {
                        continue;
                    }
                    let copias = if self.acaso.n(100) < self.repete { 2 } else { 1 };
                    for _ in 0..copias {
                        self.vez += 1;
                        let quando = self.agora + 1 + self.acaso.n(self.atraso);
                        self.voando.insert((quando, self.vez), (para, b.clone()));
                    }
                }
            }
        }
    }

    /// Avança até a próxima coisa a acontecer.
    fn passo(&mut self) {
        self.colher();
        let chega = self.voando.keys().next().map(|k| k.0);
        let vence = self.r.iter().filter_map(|r| r.prazo()).min();
        let Some(t) = chega.into_iter().chain(vence).min() else {
            self.agora += 100;
            return;
        };
        self.agora = self.agora.max(t);
        while let Some(e) = self.voando.first_entry().filter(|e| e.key().0 <= self.agora) {
            let (para, b) = e.remove();
            let agora = self.agora;
            self.r[para].chegou(0, &b, agora);
        }
        let agora = self.agora;
        self.r.iter_mut().for_each(|r| r.passar(agora));
        self.colher();
    }

    fn ate(&mut self, limite: u64, mut f: impl FnMut(&mut Self) -> bool) -> bool {
        let fim = self.agora + limite;
        while !f(self) {
            if self.agora > fim {
                return false;
            }
            self.passo();
        }
        true
    }

    fn ip(&self, i: usize, v6: bool) -> Option<IpAddr> {
        self.r[i].placas[0].enderecos.iter().find(|e| e.ip.is_ipv6() == v6 && e.pronto()).map(|e| e.ip)
    }

    fn prontos(&mut self) {
        assert!(self.ate(120_000, |f| (0..f.r.len()).all(|i| f.ip(i, true).is_some() && f.ip(i, false).is_some())));
    }

    /// Uma conexão do 0 para o 1.
    fn ligados(&mut self, v6: bool, porta: u16) -> (Id, Id) {
        let e = self.r[1].abrir(Especie::Tcp, v6).unwrap();
        let ip = self.ip(1, v6).unwrap();
        self.r[1].prender(e, SocketAddr::new(ip, porta)).unwrap();
        self.r[1].escutar(e, 5).unwrap();
        // Com muita perda, a própria ligação pode falhar; um programa tentaria de novo.
        for _ in 0..30 {
            let agora = self.agora;
            let c = self.r[0].abrir(Especie::Tcp, v6).unwrap();
            self.r[0].ligar(c, SocketAddr::new(ip, porta), agora).unwrap();
            let meu = self.r[0].nomes_do_soquete(c).unwrap().0.unwrap();
            let mut a = None;
            let certo = self.ate(60_000, |f| {
                a = a.or_else(|| f.r[1].aceitar(e).ok().filter(|x| x.1 == meu).map(|x| x.0));
                let s = f.r[0].situacao(c).unwrap();
                s.falha.is_some() || a.is_some() && s.ligado
            });
            if certo && self.r[0].situacao(c).unwrap().falha.is_none() {
                self.r[1].fechar(e, self.agora);
                return (c, a.unwrap());
            }
            self.r[0].abortar(c);
            a.into_iter().for_each(|a| self.r[1].abortar(a));
        }
        panic!("não ligou");
    }

    /// Manda `n` bytes nos dois sentidos ao mesmo tempo, confere tudo e devolve o tempo gasto.
    fn trocar(&mut self, c: Id, a: Id, n: usize) -> u64 {
        let dado = |lado: usize, i: usize| (i.wrapping_mul(31) >> 3) as u8 ^ (i >> 11) as u8 ^ lado as u8;
        let ids = [c, a];
        let (mut foi, mut veio, mut fim) = ([0; 2], [0; 2], [false; 2]);
        let inicio = self.agora;
        let certo = self.ate(3_000_000, |f| {
            let agora = f.agora;
            for l in 0..2 {
                while foi[l] < n {
                    let m = (1 + f.acaso.n(9000) as usize).min(n - foi[l]);
                    let b: Vec<u8> = (foi[l]..foi[l] + m).map(|i| dado(l, i)).collect();
                    match f.r[l].mandar(ids[l], &b, agora) {
                        Ok(k) => foi[l] += k,
                        Err(Falha::Espera) => break,
                        Err(e) => panic!("mandar: {e:?}"),
                    }
                    if foi[l] == n {
                        f.r[l].terminar(ids[l], 1, agora).unwrap();
                    }
                }
                // Lê aos poucos, mas até não haver mais nada.
                let mut b = [0; 5000];
                while !fim[l] {
                    let cabe = 1 + f.acaso.n(5000) as usize;
                    match f.r[l].receber(ids[l], &mut b[..cabe], true, agora) {
                        Ok(0) => fim[l] = true,
                        Ok(k) => {
                            for (i, x) in b[..k].iter().enumerate() {
                                assert_eq!(*x, dado(1 - l, veio[l] + i), "byte {} errado", veio[l] + i);
                            }
                            veio[l] += k;
                        }
                        Err(Falha::Espera) => break,
                        Err(e) => panic!("receber: {e:?}"),
                    }
                }
            }
            fim == [true; 2]
        });
        assert!(certo, "não terminou: foi {foi:?}, veio {veio:?}");
        assert_eq!(veio, [n; 2]);
        self.agora - inicio
    }
}

#[test]
fn conexao_limpa() {
    for v6 in [false, true] {
        let mut f = Fio::novo(2, 7);
        f.prontos();
        let (c, a) = f.ligados(v6, 80);
        let t = f.trocar(c, a, 1_000_000);
        assert!(t < 5_000, "levou {t} ms");
        assert!(f.maior <= 1514);
        let agora = f.agora;
        f.r[0].fechar(c, agora);
        f.r[1].fechar(a, agora);
        assert!(f.ate(130_000, |f| f.r.iter().all(|r| r.abertos() == 0)), "sobrou conexão");
    }
}

#[test]
fn conexao_com_perda() {
    for (semente, perda, repete, atraso) in [(1, 5, 0, 1), (2, 5, 5, 30), (3, 20, 10, 20), (4, 1, 30, 60), (5, 35, 0, 5), (6, 0, 50, 100)] {
        for v6 in [false, true] {
            let mut f = Fio::novo(2, semente);
            f.prontos();
            (f.perda, f.repete, f.atraso) = (perda, repete, atraso);
            let (c, a) = f.ligados(v6, 80);
            let t = f.trocar(c, a, if perda > 10 { 100_000 } else { 400_000 });
            println!("semente {semente} perda {perda}% v6 {v6}: {t} ms");
            let agora = f.agora;
            f.r[0].fechar(c, agora);
            f.r[1].fechar(a, agora);
            assert!(f.ate(400_000, |f| f.r.iter().all(|r| r.abertos() == 0)), "sobrou conexão");
        }
    }
}

#[test]
fn estragado_nao_passa() {
    let mut f = Fio::novo(2, 9);
    f.prontos();
    let (c, a) = f.ligados(false, 80);
    f.mexer = |b| {
        // Troca um bit de alguns quadros, depois do cabeçalho Ethernet.
        let s: usize = b.iter().map(|x| usize::from(*x)).sum();
        if s.is_multiple_of(17) {
            let i = 14 + s % (b.len() - 14);
            b[i] ^= 1 << (s % 8);
        }
        true
    };
    f.trocar(c, a, 200_000);
}

#[test]
fn janela_fechada_abre_de_novo() {
    let mut f = Fio::novo(2, 11);
    f.prontos();
    let (c, a) = f.ligados(true, 80);
    let mut foi = 0;
    f.ate(30_000, |f| {
        let agora = f.agora;
        while let Ok(n) = f.r[0].mandar(c, &[7; 4000], agora) {
            foi += n;
        }
        false
    });
    // Cheio dos dois lados: um guardou para ler, o outro para mandar.
    assert_eq!(foi, 2 * basculante_comum::rede::tcp::CABE);
    // O aviso de que abriu se perde; quem manda precisa descobrir sozinho.
    f.perda = 100;
    let mut b = vec![0; 200_000];
    let agora = f.agora;
    let mut leu = f.r[1].receber(a, &mut b, true, agora).unwrap();
    f.passo();
    f.perda = 0;
    assert!(f.ate(130_000, |f| {
        let agora = f.agora;
        while let Ok(n) = f.r[1].receber(a, &mut b, true, agora) {
            assert!(b[..n].iter().all(|x| *x == 7));
            leu += n;
        }
        leu == foi
    }), "leu {leu} de {foi}");
}

#[test]
fn recusas_e_falhas() {
    let mut f = Fio::novo(2, 13);
    f.prontos();
    for v6 in [false, true] {
        let ip = f.ip(1, v6).unwrap();
        let agora = f.agora;
        let r = &mut f.r[0];
        let c = r.abrir(Especie::Tcp, v6).unwrap();
        assert_eq!(r.mandar(c, b"x", agora), Err(Falha::Desligada));
        r.ligar(c, SocketAddr::new(ip, 81), agora).unwrap();
        assert_eq!(r.ligar(c, SocketAddr::new(ip, 81), agora), Err(Falha::JaLigando));
        assert!(f.ate(5000, |f| f.r[0].situacao(c).unwrap().falha == Some(Falha::Recusada)));
        // UDP para porta fechada.
        let u = f.r[0].abrir(Especie::Udp, v6).unwrap();
        let agora = f.agora;
        f.r[0].mandar_para(u, SocketAddr::new(ip, 82), b"oi", agora).unwrap();
        assert!(f.ate(5000, |f| f.r[0].receber_de(u, &mut [0; 9], true) == Err(Falha::Resetada)));
        assert_eq!(f.r[0].receber_de(u, &mut [0; 9], true), Err(Falha::Espera));
    }
    // Ninguém com este endereço na rede.
    let IpAddr::V4(i) = f.ip(1, false).unwrap() else { panic!() };
    let outro = Ipv4Addr::from(u32::from(i) ^ 0x80);
    let c = f.r[0].abrir(Especie::Tcp, false).unwrap();
    let agora = f.agora;
    f.r[0].ligar(c, SocketAddr::new(outro.into(), 80), agora).unwrap();
    assert!(f.ate(10_000, |f| f.r[0].situacao(c).unwrap().falha == Some(Falha::SemMaquina)));
    assert_eq!(f.r[0].ligar(c, "8.8.8.8:53".parse().unwrap(), agora), Err(Falha::SemRede));
    // Fechar com dados sem ler derruba o outro lado.
    let (c, a) = f.ligados(false, 90);
    let agora = f.agora;
    f.r[0].mandar(c, b"nunca lido", agora).unwrap();
    f.ate(100, |_| false);
    let agora = f.agora;
    f.r[1].fechar(a, agora);
    assert!(f.ate(1000, |f| f.r[0].situacao(c).unwrap().falha == Some(Falha::Resetada)));
    // Cabo retirado no meio: a conexão se esgota.
    let (c, _) = f.ligados(false, 91);
    f.perda = 100;
    let agora = f.agora;
    f.r[0].mandar(c, b"perdido", agora).unwrap();
    assert!(f.ate(900_000, |f| f.r[0].situacao(c).unwrap().falha == Some(Falha::Esgotado)));
}

#[test]
fn portas() {
    let mut f = Fio::novo(1, 15);
    f.prontos();
    let r = &mut f.r[0];
    let todos = |p| SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), p);
    let (a, b) = (r.abrir(Especie::Tcp, false).unwrap(), r.abrir(Especie::Tcp, false).unwrap());
    assert_eq!(r.escutar(a, 1), Err(Falha::Invalido));
    r.prender(a, todos(80)).unwrap();
    assert_eq!(r.prender(a, todos(81)), Err(Falha::Invalido));
    assert_eq!(r.prender(b, todos(80)), Err(Falha::EmUso));
    assert_eq!(r.prender(b, "127.0.0.1:80".parse().unwrap()), Err(Falha::EmUso));
    assert_eq!(r.prender(b, "1.2.3.4:80".parse().unwrap()), Err(Falha::SemEndereco));
    let u = r.abrir(Especie::Udp, false).unwrap();
    r.prender(u, todos(80)).unwrap();
    let p = r.prender(b, todos(0)).unwrap().port();
    assert!(p >= 49152);
    assert_eq!(r.mandar_para(u, "255.255.255.255:9".parse().unwrap(), b"x", 0), Err(Falha::SemAcesso));
    r.opcao(u, 1, true).unwrap();
    r.mandar_para(u, "255.255.255.255:9".parse().unwrap(), b"x", 0).unwrap();
    assert_eq!(r.mandar_para(u, "127.0.0.1:9".parse().unwrap(), &[0; 65508], 0), Err(Falha::Grande));
}

#[test]
fn consigo_mesmo() {
    for ip in ["127.0.0.1", "::1"] {
        let ip: IpAddr = ip.parse().unwrap();
        let mut r = Rede::nova([1, 2]);
        let e = r.abrir(Especie::Tcp, ip.is_ipv6()).unwrap();
        r.prender(e, SocketAddr::new(ip, 5000)).unwrap();
        r.escutar(e, 2).unwrap();
        let c = r.abrir(Especie::Tcp, ip.is_ipv6()).unwrap();
        r.ligar(c, SocketAddr::new(ip, 5000), 0).unwrap();
        let a = r.aceitar(e).unwrap().0;
        assert_eq!(r.mandar(c, &[3; 100_000], 0).unwrap(), 100_000);
        let mut b = vec![0; 200_000];
        let mut n = 0;
        for t in 0..200 {
            n += r.receber(a, &mut b[n..], true, t * 10).unwrap_or(0);
            r.passar(t * 10);
        }
        assert_eq!(n, 100_000);
        // Mensagem grande inteira, e o eco.
        let (u, v) = (r.abrir(Especie::Udp, ip.is_ipv6()).unwrap(), r.abrir(Especie::Eco, ip.is_ipv6()).unwrap());
        r.prender(u, SocketAddr::new(ip, 6000)).unwrap();
        r.mandar_para(u, SocketAddr::new(ip, 6000), &[9; 60_000], 0).unwrap();
        assert_eq!(r.receber_de(u, &mut b, true).unwrap(), (60_000, SocketAddr::new(ip, 6000)));
        r.mandar_para(v, SocketAddr::new(ip, 3), b"eco", 0).unwrap();
        assert_eq!(r.receber_de(v, &mut b, true).unwrap(), (3, SocketAddr::new(ip, 3)));
        assert_eq!(&b[..3], b"eco");
        assert!(r.saida.is_empty(), "saiu para a rede");
    }
}

#[test]
fn mensagem_dividida() {
    for v6 in [false, true] {
        let mut f = Fio::novo(2, 17);
        f.prontos();
        (f.repete, f.atraso) = (20, 20);
        let (de, para) = (f.r[0].abrir(Especie::Udp, v6).unwrap(), f.r[1].abrir(Especie::Udp, v6).unwrap());
        let ip = f.ip(1, v6).unwrap();
        f.r[1].prender(para, SocketAddr::new(ip, 700)).unwrap();
        for n in [0, 1, 1472, 1473, 4001, 65507 - 40] {
            let b: Vec<u8> = (0..n).map(|i| (i * 7 / 3) as u8).collect();
            let agora = f.agora;
            f.r[0].mandar_para(de, SocketAddr::new(ip, 700), &b, agora).unwrap();
            let mut c = vec![0; 70_000];
            let mut r = None;
            assert!(f.ate(5000, |f| {
                r = f.r[1].receber_de(para, &mut c, true).ok();
                r.is_some()
            }), "{n} bytes não chegaram");
            assert_eq!((r.unwrap().0, &c[..n]), (n, &b[..]));
            f.ate(100, |_| false);
            while f.r[1].receber_de(para, &mut c, true).is_ok() {}
        }
    }
}

/// Um roteador de mentira: DHCP, nomes e nada mais.
struct Servidor {
    udp: Id,
    nomes: Id,
    /// Por onde vão as respostas que não cabem.
    longos: Id,
    abertas: Vec<Id>,
    tempo: u32,
    pedidos: Vec<u8>,
    perguntas: u32,
}

fn opcao(b: &[u8], n: u8) -> Option<&[u8]> {
    let mut o = &b[240..];
    while o[0] != 255 {
        if o[0] == n {
            return Some(&o[2..2 + usize::from(o[1])]);
        }
        o = &o[2 + usize::from(o[1])..];
    }
    None
}

impl Servidor {
    fn atender(&mut self, r: &mut Rede, agora: u64) {
        let mut b = [0; 2000];
        while let Ok((n, _)) = r.receber_de(self.udp, &mut b, true) {
            let p = &b[..n];
            let tipo = opcao(p, 53).unwrap()[0];
            self.pedidos.push(tipo);
            let mut s = p[..240].to_vec();
            s[0] = 2;
            s[16..20].copy_from_slice(&[10, 9, 8, 77]);
            s.extend([53, 1, if tipo == 1 { 2 } else { 5 }, 54, 4, 10, 9, 8, 1, 1, 4, 255, 255, 255, 0, 3, 4, 10, 9, 8, 1]);
            s.extend([6, 4, 10, 9, 8, 1, 15, 5, b'c', b'a', b's', b'a', 0, 51, 4]);
            s.extend(self.tempo.to_be_bytes());
            s.push(255);
            if tipo != 4 {
                r.mandar_para(self.udp, "255.255.255.255:68".parse().unwrap(), &s, agora).unwrap();
            }
        }
        while let Ok((a, _)) = r.aceitar(self.longos) {
            self.abertas.push(a);
        }
        self.abertas.retain(|a| {
            let Ok(n) = r.receber(*a, &mut b, true, agora) else { return true };
            let p = &b[2..n];
            let fim = 12 + p[12..].iter().position(|c| *c == 0).unwrap() + 5;
            let mut s = p[..fim].to_vec();
            s[2] = 0x81;
            s[10..12].fill(0);
            if p[fim - 3] == 1 {
                s[7] = 200;
                (0..200).for_each(|i| s.extend([0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4, 10, 1, 1, i]));
            }
            // Responde e fecha em seguida, tudo junto.
            s.splice(0..0, (s.len() as u16).to_be_bytes());
            assert_eq!(r.mandar(*a, &s, agora), Ok(s.len()));
            r.fechar(*a, agora);
            false
        });
        while let Ok((n, de)) = r.receber_de(self.nomes, &mut b, true) {
            self.perguntas += 1;
            let p = &b[..n];
            let fim = 12 + p[12..].iter().position(|c| *c == 0).unwrap() + 5;
            let (nome, tipo) = (String::from_utf8_lossy(&p[13..fim - 5]).into_owned(), p[fim - 3]);
            let mut s = p[..fim].to_vec();
            s[2] = 0x81;
            s[3] = 0x80;
            s[10..12].fill(0);
            if nome.starts_with("site") {
                // Um apelido, e só um endereço IPv4 para ele.
                s[7] = if tipo == 1 { 2 } else { 1 };
                s.extend([0xc0, 12, 0, 5, 0, 1, 0, 0, 0, 60, 0, 4, 1, b'x', 0xc0, 17]);
                if tipo == 1 {
                    let onde = (fim + 12) as u8;
                    s.extend([0xc0, onde, 0, 1, 0, 1, 0, 0, 0, 30, 0, 4, 10, 9, 8, 1]);
                }
            } else if nome.starts_with("longo") {
                s[2] |= 2;
            } else {
                s[3] |= 3;
            }
            r.mandar_para(self.nomes, de, &s, agora).unwrap();
        }
    }
}

/// O 1 é o roteador, com endereço posto à mão.
fn com_roteador(semente: u64, tempo: u32) -> (Fio, Servidor) {
    let mut f = Fio::novo(2, semente);
    f.r[1].fixar(0, "10.9.8.1".parse().unwrap(), 24, 0);
    let r = &mut f.r[1];
    let (udp, nomes) = (r.abrir(Especie::Udp, false).unwrap(), r.abrir(Especie::Udp, false).unwrap());
    let longos = r.abrir(Especie::Tcp, false).unwrap();
    r.prender(longos, "0.0.0.0:53".parse().unwrap()).unwrap();
    r.escutar(longos, 5).unwrap();
    r.prender(udp, "0.0.0.0:67".parse().unwrap()).unwrap();
    r.opcao(udp, 1, true).unwrap();
    r.prender(nomes, "0.0.0.0:53".parse().unwrap()).unwrap();
    f.ate(2000, |f| f.ip(1, false).is_some());
    (f, Servidor { udp, nomes, longos, abertas: vec![], tempo, pedidos: vec![], perguntas: 0 })
}

#[test]
fn endereco_automatico_e_nomes() {
    let (mut f, mut s) = com_roteador(21, 600);
    let meu: IpAddr = "10.9.8.77".parse().unwrap();
    assert!(f.ate(20_000, |f| {
        let agora = f.agora;
        s.atender(&mut f.r[1], agora);
        f.ip(0, false) == Some(meu)
    }));
    assert_eq!(s.pedidos, [1, 3]);
    let p = &f.r[0].placas[0];
    assert_eq!((p.roteador, p.dns(), p.sufixo.as_deref()), (Some(Ipv4Addr::new(10, 9, 8, 1)), vec!["10.9.8.1".parse().unwrap()], Some("casa")));
    let procurar = |f: &mut Fio, s: &mut Servidor, nome: &str| {
        let agora = f.agora;
        let i = f.r[0].procurar(nome, agora)?;
        let mut r = Err(Falha::Espera);
        assert!(f.ate(60_000, |f| {
            let agora = f.agora;
            s.atender(&mut f.r[1], agora);
            r = f.r[0].achado(i, agora);
            r != Err(Falha::Espera)
        }));
        r
    };
    let certo = Ok(vec!["10.9.8.1".parse().unwrap()]);
    assert_eq!(procurar(&mut f, &mut s, "SITE"), certo);
    assert_eq!(s.perguntas, 2);
    // Já sabido: não pergunta de novo.
    assert_eq!(procurar(&mut f, &mut s, "site.casa."), certo);
    assert_eq!(s.perguntas, 2);
    assert_eq!(procurar(&mut f, &mut s, "longo.exemplo").unwrap().len(), 200);
    assert_eq!(procurar(&mut f, &mut s, "nada.exemplo"), Err(Falha::NomeNaoExiste));
    assert_eq!(procurar(&mut f, &mut s, "a b"), Err(Falha::NomeNaoExiste));
    assert_eq!(procurar(&mut f, &mut s, "::1"), Ok(vec!["::1".parse().unwrap()]));
    assert_eq!(procurar(&mut f, &mut s, "localhost").unwrap().len(), 2);
    f.perda = 40;
    assert!((0..20).any(|_| procurar(&mut f, &mut s, "site.outra") == certo));
    f.perda = 0;
    // Renova na metade do prazo, sem trocar de endereço.
    s.pedidos.clear();
    f.ate(400_000, |f| {
        let agora = f.agora;
        s.atender(&mut f.r[1], agora);
        false
    });
    assert_eq!(s.pedidos, [3]);
    assert_eq!(f.ip(0, false), Some(meu));
    // O servidor sumiu: o endereço acaba e vem o automático.
    f.ate(700_000, |_| false);
    assert!(matches!(f.ip(0, false), Some(IpAddr::V4(i)) if i.is_link_local()));
    assert_eq!(f.r[0].abertos(), 0);
}

#[test]
fn endereco_de_outro_e_recusado() {
    let (mut f, mut s) = com_roteador(23, 600);
    // Um terceiro já usa o que o servidor vai dar.
    let mut r = Rede::nova([5, 5]);
    r.nova_placa([2, 0, 0, 0, 0, 9]);
    r.cabo(0, true, f.agora);
    r.fixar(0, "10.9.8.77".parse().unwrap(), 24, f.agora);
    f.r.push(r);
    assert!(f.ate(5000, |f| f.ip(2, false).is_some()));
    assert!(f.ate(60_000, |f| {
        let agora = f.agora;
        s.atender(&mut f.r[1], agora);
        s.pedidos.contains(&4)
    }));
    assert_ne!(f.ip(0, false), Some("10.9.8.77".parse().unwrap()));
}

#[test]
fn lixo_nao_derruba() {
    let mut f = Fio::novo(2, 25);
    f.prontos();
    let (c, a) = f.ligados(true, 80);
    let agora = f.agora;
    f.r[0].mandar(c, b"comeco", agora).unwrap();
    f.ate(100, |_| false);
    // Guarda quadros de verdade e os devolve estragados.
    let mut bons = vec![];
    for (v6, e) in [(false, Especie::Udp), (true, Especie::Udp), (false, Especie::Eco), (true, Especie::Eco)] {
        let ip = f.ip(1, v6).unwrap();
        let s = f.r[0].abrir(e, v6).unwrap();
        let agora = f.agora;
        f.r[0].mandar_para(s, SocketAddr::new(ip, 9), &[1; 3000], agora).unwrap();
        bons.extend(f.r[0].saida.iter().map(|x| x.1.clone()));
        f.ate(100, |_| false);
    }
    let agora = f.agora;
    f.r[0].mandar(c, &[1; 3000], agora).unwrap();
    bons.extend(f.r[0].saida.iter().map(|x| x.1.clone()));
    bons.push(vec![0; 60]);
    assert!(bons.len() > 8);
    let mut x = Acaso(99);
    for _ in 0..200_000 {
        let mut b = bons[x.n(bons.len() as u64) as usize].clone();
        for _ in 0..1 + x.n(4) {
            let i = 12 + x.n(b.len() as u64 - 12) as usize;
            b[i] = x.n(256) as u8;
        }
        b.truncate(14 + x.n(b.len() as u64) as usize);
        // Acerta a soma do ICMPv6, para o lixo passar da porta.
        if b.len() > 58 && b[12] == 0x86 && b[20] == ICMP6 {
            let n = b.len() - 54;
            b[18..20].copy_from_slice(&(n as u16).to_be_bytes());
            b[21] = 255;
            b[54] = 128 + x.n(10) as u8;
            b[55] = 0;
            b[56..58].fill(0);
            let s = soma_com_enderecos(&ip6(&b, 22).unwrap().into(), &ip6(&b, 38).unwrap().into(), ICMP6, &b[54..]);
            b[56..58].copy_from_slice(&s.to_be_bytes());
        }
        let agora = f.agora;
        f.r[1].chegou(0, &b, agora);
        f.r[1].saida.clear();
        if x.n(100) == 0 {
            f.agora += x.n(50);
            let agora = f.agora;
            f.r[1].passar(agora);
        }
        // Respostas de nomes estragadas também.
        let _ = dns::responder(&b[12.min(b.len())..], 0, "a", 1);
    }
    assert!(f.r[1].situacao(a).is_ok());
}

#[test]
fn resposta_de_nomes_em_circulo() {
    let mut b = dns::perguntar(5, "a.b", dns::A);
    b[2] = 0x80;
    assert_eq!(dns::responder(&b, 5, "a.b", dns::A), Some(dns::Resposta::Vazio(0)));
    assert_eq!(dns::responder(&b, 6, "a.b", dns::A), None);
    assert_eq!(dns::responder(&b, 5, "a.c", dns::A), None);
    // Nome que aponta para si mesmo.
    b[12] = 0xc0;
    b[13] = 12;
    assert_eq!(dns::responder(&b, 5, "a.b", dns::A), None);
}
