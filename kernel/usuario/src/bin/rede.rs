//! Rede (specs R01 e R03): conversa consigo, com a rede do QEMU ou com um Linux, e o cabo.
#![no_std]
#![no_main]

use basculante_usuario::*;
use core::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use core::sync::atomic::{AtomicU64, Ordering::SeqCst};

const PEDACO: usize = 48 << 10;

fn erro(codigo: i64) -> i64 {
    -(1000 + codigo)
}
fn em(ip: impl Into<IpAddr>, porta: u16) -> SocketAddr {
    SocketAddr::new(ip.into(), porta)
}
fn dado(i: usize) -> u8 {
    (i.wrapping_mul(31) >> 3) as u8 ^ (i >> 11) as u8
}
/// Memória própria do programa.
fn memoria(n: usize) -> &'static mut [u8] {
    let e = alocar(n as u64);
    assert!(e > 0);
    // SAFETY: páginas novas, só desta fatia.
    unsafe { core::slice::from_raw_parts_mut(e as *mut u8, n) }
}

/// Devolve tudo o que chega, até o outro terminar.
extern "C" fn devolver(h: u64) -> ! {
    let b = memoria(PEDACO);
    let h = h as i64;
    loop {
        match receber_ate(h, b, u64::MAX) {
            0 => break,
            n @ 1.. => assert_eq!(mandar(h, &b[..n as usize], u64::MAX), n),
            e => panic!("devolver: {e}"),
        }
    }
    assert_eq!(terminar(h, 1), 0);
    fechar(h);
    sair_da_thread(0)
}

/// Manda e confere o que volta, sem deixar nenhum dos lados encher.
fn ida_e_volta(h: i64, total: usize) -> u64 {
    static RESTA: AtomicU64 = AtomicU64::new(0);
    extern "C" fn mandar_tudo(h: u64) -> ! {
        let b = memoria(PEDACO);
        let (n, mut i) = (RESTA.load(SeqCst) as usize, 0);
        while i < n {
            let m = PEDACO.min(n - i);
            b[..m].iter_mut().enumerate().for_each(|(k, x)| *x = dado(i + k));
            assert_eq!(mandar(h as i64, &b[..m], u64::MAX), m as i64);
            i += m;
        }
        assert_eq!(terminar(h as i64, 1), 0);
        sair_da_thread(0)
    }
    RESTA.store(total as u64, SeqCst);
    let inicio = agora();
    let t = criar_thread(mandar_tudo, h as u64);
    assert!(t > 0);
    let b = memoria(PEDACO);
    let mut i = 0;
    loop {
        match receber_ate(h, b, 120_000) {
            0 => break,
            n @ 1.. => {
                for x in &b[..n as usize] {
                    assert_eq!(*x, dado(i), "byte {i}");
                    i += 1;
                }
            }
            e => panic!("volta: {e} depois de {i} bytes"),
        }
    }
    assert_eq!(i, total);
    assert_eq!(esperar_um(t, 10_000), 0);
    fechar(t);
    liberar(b.as_ptr() as u64, 0, 0x8000);
    agora() - inicio
}

fn consigo() {
    for ip in [IpAddr::from(Ipv4Addr::LOCALHOST), IpAddr::from(Ipv6Addr::LOCALHOST)] {
        let v6 = ip.is_ipv6();
        let e = soquete(TCP, v6);
        assert!(e > 0);
        let porta = prender(e, em(ip, 0)).unwrap().port();
        assert_eq!(aceitar(e, 0), Err(erro(10022)));
        assert_eq!(escutar(e, 5), 0);
        assert_eq!(aceitar(e, 0), Err(erro(10035)));
        assert_eq!(aceitar(e, 50), Err(erro(10060)));
        let outro = soquete(TCP, v6);
        assert_eq!(prender(outro, em(ip, porta)), Err(erro(10048)));
        assert_eq!(ligar_a(outro, em(ip, 1), 5000), erro(10061));
        fechar(outro);
        let c = soquete(TCP, v6);
        assert_eq!(mandar(c, b"x", 0), erro(10057));
        assert_eq!(ligar_a(c, em(ip, porta), 5000), 0);
        assert_eq!(ligar_a(c, em(ip, porta), 5000), erro(10056));
        let (a, quem) = aceitar(e, 5000).unwrap();
        assert_eq!((Ok(quem), Ok(em(ip, porta))), (endereco(c, false), endereco(c, true)));
        // Nada a ler ainda; gravar pode.
        let mut v = [[c as u64, 1], [a as u64, 1]];
        assert_eq!(esperar_soquetes(&mut v, 0), erro(10035));
        v = [[c as u64, 3], [a as u64, 1]];
        assert_eq!(esperar_soquetes(&mut v, 100), 1);
        assert_eq!((v[0][1], v[1][1]), (2, 0));
        let t = criar_thread(devolver, a as u64);
        ida_e_volta(c, 1_000_000);
        assert_eq!(esperar_um(t, 10_000), 0);
        [t, c, e].into_iter().for_each(|h| assert_eq!(fechar(h), 0));
        // Mensagens: a que não cabe é cortada e avisada.
        let u = soquete(UDP, v6);
        let meu = prender(u, em(ip, 0)).unwrap();
        let b = memoria(PEDACO);
        b.iter_mut().enumerate().for_each(|(i, x)| *x = dado(i));
        assert_eq!(mandar_para(u, &b[..40_000], meu), 40_000);
        assert_eq!(mandar_para(u, b"abcdef", meu), 6);
        assert_eq!(mandar_para(u, b"", meu), 0);
        b.fill(0);
        assert_eq!(receber_de(u, b, 1000), Ok((40_000, meu)));
        assert!(b[..40_000].iter().enumerate().all(|(i, x)| *x == dado(i)));
        assert_eq!(receber_de(u, &mut b[..3], 1000), Err(erro(10040)));
        assert_eq!(&b[..3], b"abc");
        assert_eq!(receber_de(u, b, 1000), Ok((0, meu)));
        assert_eq!(receber_de(u, b, 30), Err(erro(10060)));
        // Memória que não é do programa.
        assert_eq!(chamar(100, u as u64, 8, 100, 0), -6);
        liberar(b.as_ptr() as u64, 0, 0x8000);
        fechar(u);
    }
    // Soquetes de quem acaba sem fechar também somem.
    dormir(50);
    let abertos = sistema(16);
    diga!("[rede] conversa consigo certa, {abertos} soquetes sobrando");
}

/// Espera a placa se configurar sozinha.
fn configurar(quer_v6: bool) -> (Ipv4Addr, IpAddr) {
    let inicio = agora();
    loop {
        let (mut v4, mut v6, mut roteador) = (None, false, None);
        let cabo = ver_placa(0, |k, _, pronto, nosso, ip| match (k, ip) {
            (0, IpAddr::V4(i)) if pronto && !nosso => v4 = Some(i),
            (0, IpAddr::V6(_)) if pronto && !nosso => v6 = true,
            (1, IpAddr::V4(_)) => roteador = Some(ip),
            _ => {}
        });
        if let (true, Some(i), Some(r), true) = (cabo, v4, roteador, v6 || !quer_v6) {
            diga!("[rede] configurada em {} ms: {i}", agora() - inicio);
            return (i, r);
        }
        assert!(agora() - inicio < 60_000, "sem endereço");
        dormir(20);
    }
}

fn eco(para: IpAddr, n: usize) {
    let h = soquete(ECO, para.is_ipv6());
    let b = memoria(PEDACO);
    b.iter_mut().enumerate().for_each(|(i, x)| *x = dado(i));
    // Com perda, alguma das vezes chega.
    let foi = (1..60).any(|i| {
        assert_eq!(mandar_para(h, &b[..n], em(para, i)), n as i64);
        // As respostas atrasadas das vezes anteriores são puladas.
        loop {
            match receber_de(h, b, 1000) {
                Ok((k, de)) if de != em(para, i) => assert_eq!(k, n),
                Ok((k, _)) => break k == n && b[..n].iter().enumerate().all(|(i, x)| *x == dado(i)),
                Err(e) => {
                    assert_eq!(e, erro(10060));
                    break false;
                }
            }
        }
    });
    assert!(foi, "sem eco de {n} bytes");
    liberar(b.as_ptr() as u64, 0, 0x8000);
    fechar(h);
}

/// Baixa uma página e devolve quantos bytes vieram e a soma deles.
fn baixar(de: SocketAddr) -> Result<(usize, u64), i64> {
    let h = soquete(TCP, de.is_ipv6());
    let r = ligar_a(h, de, 30_000);
    if r < 0 {
        fechar(h);
        return Err(r);
    }
    let pedido = b"GET / HTTP/1.0\r\n\r\n";
    assert_eq!(mandar(h, pedido, 1000), pedido.len() as i64);
    let b = memoria(PEDACO);
    let (mut n, mut soma) = (0, 0u64);
    loop {
        match receber_ate(h, b, 30_000) {
            0 => break,
            k @ 1.. => {
                n += k as usize;
                soma = b[..k as usize].iter().fold(soma, |s, x| s.wrapping_mul(31).wrapping_add((*x).into()));
            }
            e => panic!("baixar: {e}"),
        }
    }
    liberar(b.as_ptr() as u64, 0, 0x8000);
    fechar(h);
    Ok((n, soma))
}

fn com_o_qemu(roteador: IpAddr) {
    eco(roteador, 56);
    // Quem depende do próprio relógio para ver o que chegou, e não do aviso da placa, demora mais.
    let rapidos = (0..10).filter(|_| {
        dormir(40);
        let inicio = agora();
        eco(roteador, 56);
        agora() - inicio < 200
    });
    assert!(rapidos.count() >= 5, "a placa não avisa");
    // Ali o QEMU leva ao computador em que ele roda, onde o teste espera nesta porta.
    let pagina = em(roteador, 47123);
    let (n, soma) = baixar(pagina).unwrap();
    diga!("[rede] baixou {n} bytes, soma {soma}");
    diga!("[rede] pode tirar o cabo");
    let mut enderecos = 0;
    while ver_placa(0, |_, _, _, _, _| enderecos += 1) {
        enderecos = 0;
        dormir(20);
    }
    assert_eq!(enderecos, 0, "endereço sem cabo");
    assert_eq!(baixar(pagina), Err(erro(10051)));
    diga!("[rede] pode ligar o cabo");
    configurar(true);
    assert_eq!(baixar(pagina), Ok((n, soma)));
}

fn com_o_linux(roteador: IpAddr) {
    let mut v = [roteador; 8];
    // Um apelido com os dois tipos de endereço.
    let n = procurar_nome("site.prova", &mut v, 60_000);
    assert_eq!(n, 2);
    let (v6, v4) = (v[0], v[1]);
    assert!(v6.is_ipv6() && v4 == roteador, "{v:?}");
    // Uma resposta grande demais para UDP, um nome que não existe e outro sem endereço.
    assert_eq!(procurar_nome("grande.prova", &mut v, 60_000), 120);
    assert_eq!(procurar_nome("nada.prova", &mut v, 60_000), erro(11001));
    assert_eq!(procurar_nome("vazio.prova", &mut v, 60_000), erro(11004));
    diga!("[rede] nomes certos");
    for ip in [v4, v6] {
        eco(ip, 56);
        eco(ip, 4000);
        let h = soquete(TCP, ip.is_ipv6());
        // Com perda, a recusa pode demorar.
        assert_eq!(ligar_a(h, em(ip, 1), 60_000), erro(10061));
        fechar(h);
        let h = soquete(TCP, ip.is_ipv6());
        assert_eq!(ligar_a(h, em(ip, 7000), 60_000), 0);
        let total = 1_500_000;
        let ms = ida_e_volta(h, total);
        fechar(h);
        diga!("[rede] IPv{}: {total} bytes de ida e volta em {ms} ms", if ip.is_ipv4() { 4 } else { 6 });
    }
    // Agora é o Linux quem liga.
    let s = [Ipv4Addr::UNSPECIFIED.into(), IpAddr::from(Ipv6Addr::UNSPECIFIED)].map(|ip| {
        let e = soquete(TCP, ip.is_ipv6());
        prender(e, em(ip, 7000)).unwrap();
        assert_eq!(escutar(e, 5), 0);
        e
    });
    diga!("[rede] escutando");
    let mut threads = [0; 6];
    for t in &mut threads {
        let mut v = s.map(|h| [h as u64, 1]);
        assert!(esperar_soquetes(&mut v, 120_000) > 0);
        let e = if v[0][1] != 0 { s[0] } else { s[1] };
        let (a, _) = aceitar(e, 1000).unwrap();
        *t = criar_thread(devolver, a as u64);
    }
    for t in threads {
        assert_eq!(esperar_um(t, 120_000), 0);
    }
    diga!("[rede] atendeu o Linux");
    // O Linux ainda confere o que recebeu e nos manda ecos.
    dormir(4000);
}

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    consigo();
    let (_, roteador) = configurar(true);
    if roteador == IpAddr::from([10, 0, 2, 2]) {
        com_o_qemu(roteador);
    } else {
        com_o_linux(roteador);
    }
    diga!("[rede] certo");
    sair(0)
}
