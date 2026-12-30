//! Lógica do USB (spec D04).

use basculante_comum::discos::Pedido;
use basculante_comum::usb::{disco, mensagem, ponteiro, teclado, *};

/// Um mouse com roda, como os de escritório descrevem: 3 botões, 5 bits de sobra, x, y e roda.
const MOUSE: &[u8] = &[
    5, 1, 9, 2, 0xa1, 1, 9, 1, 0xa1, 0, 5, 9, 0x19, 1, 0x29, 3, 0x15, 0, 0x25, 1, 0x95, 3, 0x75, 1, 0x81, 2, 0x95, 1,
    0x75, 5, 0x81, 3, 5, 1, 9, 0x30, 9, 0x31, 9, 0x38, 0x15, 0x81, 0x25, 0x7f, 0x75, 8, 0x95, 3, 0x81, 6, 0xc0, 0xc0,
];

#[test]
fn mouse_com_roda() {
    let f = ponteiro::formato(MOUSE).unwrap();
    let a = f.ler(&[0b101, 5, 0xfd, 0xff]).unwrap();
    assert_eq!(a, ponteiro::Aviso { botoes: Some(5), posicao: Some(ponteiro::Posicao::Andou(5, -3)), roda: -1 });
    // Relatório curto: só vale o que veio inteiro.
    let a = f.ler(&[1, 5]).unwrap();
    assert_eq!((a.botoes, a.posicao), (Some(1), None));
    assert_eq!(f.ler(&[]), None);
}

#[test]
fn mesa_com_numero_e_12_bits() {
    // Relatório 2: x e y absolutos de 12 bits, de 0 a 4000.
    let d = [
        5, 1, 9, 2, 0xa1, 1, 0x85, 2, 9, 0x30, 9, 0x31, 0x15, 0, 0x26, 0xa0, 0x0f, 0x75, 12, 0x95, 2, 0x81, 2, 0xc0,
    ];
    let f = ponteiro::formato(&d).unwrap();
    let ler = |x: u32, y: u32| {
        let v = x | y << 12;
        f.ler(&[2, v as u8, (v >> 8) as u8, (v >> 16) as u8])
    };
    assert_eq!(ler(4000, 0).unwrap().posicao, Some(ponteiro::Posicao::Em(65535, 0)));
    assert_eq!(ler(2000, 4000).unwrap().posicao, Some(ponteiro::Posicao::Em(32767, 65535)));
    assert_eq!(ler(4001, 0), None);
    assert_eq!(f.ler(&[1, 0, 0, 0]), None);
    // Um teclado não aponta.
    assert_eq!(ponteiro::formato(&[5, 1, 9, 6, 0xa1, 1, 5, 7, 0x19, 0, 0x29, 101, 0x75, 8, 0x95, 6, 0x81, 0, 0xc0]), None);
}

#[test]
fn teclas_que_mudaram() {
    let mut t = teclado::Teclado::default();
    let mut ver = |r: [u8; 8]| {
        let mut v = Vec::new();
        t.relatorio(&r, |c, s| v.push((c, s)));
        v
    };
    assert_eq!(ver([2, 0, 4, 0, 0, 0, 0, 0]), [(0x2a, false), (0x1e, false)]);
    assert_eq!(ver([2, 0, 5, 4, 0, 0, 0, 0]), [(0x30, false)]);
    // Teclas demais: nada muda.
    assert_eq!(ver([2, 0, 1, 1, 1, 1, 1, 1]), []);
    // Seta estendida entra, as outras saem.
    assert_eq!(ver([0, 0, 0x4f, 0, 0, 0, 0, 0]), [(0x2a, true), (0x30, true), (0x1e, true), (0xcd, false)]);
    // Repetida no mesmo relatório conta uma vez; código desconhecido, nenhuma.
    assert_eq!(ver([0, 0, 0x4f, 4, 4, 0xf0, 0, 0]), [(0x1e, false)]);
    let mut v = Vec::new();
    t.soltar(|c, s| v.push((c, s)));
    assert_eq!(v, [(0xcd, true), (0x1e, true)]);
}

#[test]
fn configuracao_de_um_teclado_com_mouse() {
    let mut c = vec![9, 2, 0, 0, 2, 1, 0, 0xa0, 50];
    c.extend([9, 4, 0, 0, 1, 3, 1, 1, 0, 9, 0x21, 0x11, 1, 0, 1, 0x22, 63, 0, 7, 5, 0x81, 3, 8, 0, 10]);
    c.extend([9, 4, 1, 0, 1, 3, 1, 2, 0, 9, 0x21, 0x11, 1, 0, 1, 0x22, 52, 0, 7, 5, 0x82, 3, 4, 0, 1]);
    // Outra forma da mesma interface, que não conta.
    c.extend([9, 4, 1, 1, 1, 3, 1, 2, 0, 7, 5, 0x83, 3, 4, 0, 1]);
    let (n, i) = configuracao(&c, Velocidade::Cheia).unwrap();
    assert_eq!((n, i.len()), (1, 2));
    assert_eq!((i[1].numero, i[1].classe, i[1].relatorio, i[1].pontos.len()), (1, [3, 1, 2], 52, 1));
    let p = i[0].ponto(3, true).unwrap();
    assert_eq!((p.numero(), p.pacote), (3, 8));
    // 10 ms: a maior potência que não passa disso é 8 ms, ou 64 vezes 125 us.
    assert_eq!(p.descricao(Velocidade::Cheia, 0x1_2345_6781), [6 << 16, 3 << 1 | 7 << 3 | 8 << 16, 0x2345_6781, 1, 8 | 8 << 16]);
    // Dois pontos com o mesmo número.
    c.extend([9, 4, 2, 0, 1, 3, 1, 2, 0, 7, 5, 0x81, 3, 4, 0, 1]);
    assert_eq!(configuracao(&c, Velocidade::Cheia), None);
}

#[test]
fn caminho_pelos_hubs() {
    let raiz = Ligacao { raiz: 3, rota: 0, velocidade: Velocidade::Alta, tradutor: None };
    let a = raiz.atras(7, 2, Velocidade::Alta).unwrap();
    let b = a.atras(8, 5, Velocidade::Baixa).unwrap();
    assert_eq!((b.raiz, b.rota, b.tradutor), (3, 0x52, Some((8, 5))));
    // Atrás de um hub lento, quem traduz continua sendo o rápido.
    let c = raiz.atras(7, 1, Velocidade::Cheia).unwrap().atras(9, 4, Velocidade::Cheia).unwrap();
    assert_eq!((c.rota, c.tradutor), (0x41, Some((7, 1))));
    assert_eq!(vaga(&b, 3, None), [0x52 | 2 << 20 | 3 << 27, 3 << 16, 8 | 5 << 8, 0]);
    let fundo = (0..5).try_fold(raiz, |l, i| l.atras(i, 1, Velocidade::Alta)).unwrap();
    assert_eq!(fundo.atras(9, 1, Velocidade::Alta), None);
}

#[test]
fn pedidos_de_controle_e_de_disco() {
    // Descrição do aparelho, 18 bytes: pedido, dados que entram e confirmação que sai.
    let (m, n) = mensagem::controle([0x80, 6, 0, 1, 0, 0, 18, 0], 0x5000);
    assert_eq!((n, m[0]), (3, [0x0100_0680, 18 << 16, 8, 2 << 10 | 1 << 6 | 3 << 16]));
    assert_eq!((m[1], m[2]), ([0x5000, 0, 18, 3 << 10 | 1 << 16], [0, 0, 0, 4 << 10 | 1 << 5]));
    let (m, n) = mensagem::controle([0, 9, 1, 0, 0, 0, 0, 0], 0);
    assert_eq!((n, m[1]), (2, [0, 0, 0, 4 << 10 | 1 << 5 | 1 << 16]));

    let c = disco::pedir(Pedido::Ler { setor: 0x0102_0304, onde: 0, bytes: 1024 });
    assert_eq!(c[..10], [0x28, 0, 1, 2, 3, 4, 0, 0, 2, 0]);
    let c = disco::pedir(Pedido::Gravar { setor: 1 << 32, onde: 0, bytes: 512 });
    assert_eq!(c[..14], [0x8a, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1]);
    let e = disco::envelope(9, 512, false, &c);
    assert_eq!((&e[..4], e[4], e[9], e[12], e[14], e[15]), (&b"USBC"[..], 9, 2, 0, 16, 0x8a));
    let mut r = *b"USBS\x09\0\0\0\0\0\0\0\0";
    assert_eq!(disco::resposta(&r, 9), disco::Resposta::Certo);
    assert_eq!(disco::resposta(&r, 8), disco::Resposta::Perdido);
    r[8] = 1;
    assert_eq!(disco::resposta(&r, 9), disco::Resposta::Falhou);
    r[12] = 2;
    assert_eq!(disco::resposta(&r, 9), disco::Resposta::Perdido);
    assert_eq!(disco::tamanho_do_disco(&[0, 0, 0xff, 0xff, 0, 0, 2, 0]), Some((65536, 512)));
    assert_eq!(disco::tamanho_do_disco(&[255; 8]), None);
}

#[test]
fn tabela_de_particoes() {
    let mut s = [0; 512];
    s[510..].copy_from_slice(&[0x55, 0xaa]);
    assert_eq!(particao(&s, 1000), None);
    s[446 + 16 + 4] = 0x0c;
    s[446 + 16 + 8] = 63;
    s[446 + 16 + 12..][..2].copy_from_slice(&900u16.to_le_bytes());
    assert_eq!(particao(&s, 1000), Some((63, 900)));
    // Passa do fim do disco.
    assert_eq!(particao(&s, 962), None);
}

struct Sorteio(u64);

impl Sorteio {
    fn proximo(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn ate(&mut self, n: u64) -> u64 {
        self.proximo() % n
    }
}

/// Aparelho mentiroso: nada do que ele diga pode derrubar o kernel.
#[test]
fn lixo_nao_derruba() {
    let mut s = Sorteio(5);
    for i in 0..60_000 {
        let mut b: Vec<u8> = if i % 2 == 0 { MOUSE.to_vec() } else { vec![9, 2, 0, 0, 2, 1, 0, 0, 0, 9, 4, 0, 0, 1, 3, 1, 1, 0, 7, 5, 0x81, 3, 8, 0, 10] };
        for _ in 0..1 + s.ate(6) {
            let onde = s.ate(b.len() as u64) as usize;
            b[onde] = s.proximo() as u8;
        }
        b.truncate(1 + s.ate(b.len() as u64) as usize);
        let r: Vec<u8> = (0..s.ate(12)).map(|_| s.proximo() as u8).collect();
        if let Some(f) = ponteiro::formato(&b) {
            f.ler(&r);
        }
        for v in [Velocidade::Cheia, Velocidade::Alta, Velocidade::Super] {
            for i in configuracao(&b, v).map(|c| c.1).unwrap_or_default() {
                i.pontos.iter().for_each(|p| assert!((2..32).contains(&p.numero()) && p.descricao(v, 1)[0] >> 16 < 16));
            }
        }
        teclado::Teclado::default().relatorio(&r, |c, _| assert_ne!(c, 0));
    }
}
