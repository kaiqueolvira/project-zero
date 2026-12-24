//! USB sem tocar no hardware (spec D04): mensagens do controlador xHCI, descrições dos aparelhos,
//! teclado, mouse e disco. Tudo o que vem de um aparelho é tratado como dado não confiável.

use alloc::vec::Vec;

fn n16(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}

/// Mensagens de 16 bytes trocadas com o controlador. O bit 0 da última palavra fica com o anel.
pub mod mensagem {
    pub type Mensagem = [u32; 4];

    pub const EMENDA: u32 = 6;
    pub const TRANSFERIU: u32 = 32;
    pub const COMANDO_FEITO: u32 = 33;
    pub const PORTA_MUDOU: u32 = 34;

    // Resultados.
    pub const CERTO: u8 = 1;
    pub const PAROU: u8 = 6;
    pub const CURTO: u8 = 13;

    const AVISAR: u32 = 1 << 5;
    pub const SEGUE: u32 = 1 << 4;

    pub fn tipo(m: &Mensagem) -> u32 {
        m[3] >> 10 & 63
    }
    pub fn resultado(m: &Mensagem) -> u8 {
        (m[2] >> 24) as u8
    }
    /// Quantos bytes faltaram.
    pub fn resto(m: &Mensagem) -> u32 {
        m[2] & 0xff_ffff
    }
    pub fn aparelho(m: &Mensagem) -> u8 {
        (m[3] >> 24) as u8
    }
    pub fn ponto(m: &Mensagem) -> u8 {
        (m[3] >> 16 & 31) as u8
    }
    pub fn endereco(m: &Mensagem) -> u64 {
        u64::from(m[0]) | u64::from(m[1]) << 32
    }

    fn comando(tipo: u32, onde: u64, extra: u32) -> Mensagem {
        [onde as u32, (onde >> 32) as u32, 0, tipo << 10 | extra]
    }
    pub fn abrir_vaga() -> Mensagem {
        comando(9, 0, 0)
    }
    pub fn fechar_vaga(vaga: u8) -> Mensagem {
        comando(10, 0, u32::from(vaga) << 24)
    }
    pub fn dar_endereco(vaga: u8, entrada: u64) -> Mensagem {
        comando(11, entrada, u32::from(vaga) << 24)
    }
    pub fn configurar(vaga: u8, entrada: u64) -> Mensagem {
        comando(12, entrada, u32::from(vaga) << 24)
    }
    pub fn corrigir(vaga: u8, entrada: u64) -> Mensagem {
        comando(13, entrada, u32::from(vaga) << 24)
    }
    pub fn destravar(vaga: u8, ponto: u8) -> Mensagem {
        comando(14, 0, u32::from(vaga) << 24 | u32::from(ponto) << 16)
    }
    pub fn parar(vaga: u8, ponto: u8) -> Mensagem {
        comando(15, 0, u32::from(vaga) << 24 | u32::from(ponto) << 16)
    }
    /// De onde o anel do ponto continua, com o ciclo no bit 0.
    pub fn mover_anel(vaga: u8, ponto: u8, onde: u64) -> Mensagem {
        comando(16, onde, u32::from(vaga) << 24 | u32::from(ponto) << 16)
    }

    /// Um pedaço de dados. Só o último avisa que terminou.
    pub fn dados(onde: u64, bytes: u32, ultimo: bool) -> Mensagem {
        [onde as u32, (onde >> 32) as u32, bytes, 1 << 10 | if ultimo { AVISAR } else { SEGUE }]
    }

    /// Pedido de controle: as duas ou três mensagens, e quantas são.
    pub fn controle(p: [u8; 8], onde: u64) -> ([Mensagem; 3], usize) {
        let n = u32::from(u16::from_le_bytes([p[6], p[7]]));
        let entra = u32::from(p[0] >> 7);
        let sentido = if n == 0 { 0 } else { 2 + entra };
        let palavra = |i: usize| u32::from_le_bytes([p[i], p[i + 1], p[i + 2], p[i + 3]]);
        let pedido = [palavra(0), palavra(4), 8, 2 << 10 | 1 << 6 | sentido << 16];
        // A confirmação anda no sentido contrário ao dos dados.
        let fim = [0, 0, 0, 4 << 10 | AVISAR | if n > 0 && entra == 1 { 0 } else { 1 << 16 }];
        if n == 0 {
            return ([pedido, fim, [0; 4]], 2);
        }
        ([pedido, [onde as u32, (onde >> 32) as u32, n, 3 << 10 | entra << 16], fim], 3)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Velocidade {
    Cheia = 1,
    Baixa = 2,
    Alta = 3,
    Super = 4,
    Mais = 5,
}

impl Velocidade {
    pub fn de(n: u32) -> Option<Self> {
        use Velocidade::*;
        Some(match n {
            1 => Cheia,
            2 => Baixa,
            3 => Alta,
            4 => Super,
            // As de 10 e 20 Gb/s se descrevem do mesmo jeito.
            5..=7 => Mais,
            _ => return None,
        })
    }
    /// Bytes por pacote do ponto de controle, antes de ler a descrição do aparelho.
    pub fn pacote_inicial(self) -> u16 {
        match self {
            Velocidade::Cheia | Velocidade::Baixa => 8,
            Velocidade::Alta => 64,
            _ => 512,
        }
    }
    /// O campo da descrição é o tamanho, ou o expoente dele nas velocidades novas.
    pub fn pacote(self, campo: u8) -> Option<u16> {
        match self {
            Velocidade::Super | Velocidade::Mais => (campo == 9).then_some(512),
            _ => matches!(campo, 8 | 16 | 32 | 64).then_some(campo.into()),
        }
    }
}

/// Onde o aparelho está ligado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ligacao {
    /// Porta do controlador, a partir de 1.
    pub raiz: u8,
    /// Portas dos hubs no caminho, 4 bits cada, a mais próxima do controlador primeiro.
    pub rota: u32,
    pub velocidade: Velocidade,
    /// Hub rápido (vaga e porta) que traduz para um aparelho lento.
    pub tradutor: Option<(u8, u8)>,
}

impl Ligacao {
    /// A de um aparelho na `porta` do hub que está aqui, na vaga dada. Nada além de cinco hubs.
    pub fn atras(&self, vaga: u8, porta: u8, velocidade: Velocidade) -> Option<Self> {
        let nivel = (0..5).find(|i| self.rota >> (i * 4) == 0)?;
        let lento = matches!(velocidade, Velocidade::Cheia | Velocidade::Baixa);
        let tradutor = match self.velocidade {
            Velocidade::Alta if lento => Some((vaga, porta)),
            _ => self.tradutor,
        };
        // Os 4 bits só contam até 15.
        let rota = self.rota | u32::from(porta.min(15)) << (nivel * 4);
        Some(Ligacao { raiz: self.raiz, rota, velocidade, tradutor })
    }
}

/// Descrição da vaga: as quatro primeiras palavras. `hub` é o número de portas, se for um.
pub fn vaga(l: &Ligacao, maior_ponto: u8, hub: Option<u8>) -> [u32; 4] {
    let (t, p) = l.tradutor.unwrap_or_default();
    [
        l.rota | (l.velocidade as u32) << 20 | u32::from(hub.is_some()) << 26 | u32::from(maior_ponto) << 27,
        u32::from(l.raiz) << 16 | u32::from(hub.unwrap_or(0)) << 24,
        u32::from(t) | u32::from(p) << 8,
        0,
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ponto {
    /// O bit 7 diz que os dados vêm do aparelho.
    pub endereco: u8,
    /// 0 controle, 1 contínuo, 2 em massa e 3 interrupção.
    pub tipo: u8,
    pub pacote: u16,
    pub intervalo: u8,
    pub rajada: u8,
}

impl Ponto {
    pub const CONTROLE: Ponto = Ponto { endereco: 0, tipo: 0, pacote: 0, intervalo: 0, rajada: 0 };

    pub fn entra(&self) -> bool {
        self.endereco & 0x80 != 0
    }
    /// Número do ponto para o controlador.
    pub fn numero(&self) -> u8 {
        (self.endereco & 15) * 2 + u8::from(self.entra() || self.tipo == 0)
    }

    /// Descrição do ponto: cinco palavras. `anel` já traz o ciclo no bit 0.
    pub fn descricao(&self, v: Velocidade, anel: u64) -> [u32; 5] {
        let tipo = if self.tipo == 0 { 4 } else { self.tipo + if self.entra() { 4 } else { 0 } };
        let por_vez = u32::from(self.pacote) * (u32::from(self.rajada) + 1);
        let (intervalo, medio, por_periodo) = match self.tipo {
            0 => (0, 8, 0),
            3 => (self.expoente(v), por_vez, por_vez),
            _ => (0, 3072, 0),
        };
        [
            u32::from(intervalo) << 16,
            3 << 1 | u32::from(tipo) << 3 | u32::from(self.rajada) << 8 | u32::from(self.pacote) << 16,
            anel as u32,
            (anel >> 32) as u32,
            medio | por_periodo << 16,
        ]
    }

    /// De quanto em quanto tempo perguntar: 125 us vezes dois elevado a isto.
    fn expoente(&self, v: Velocidade) -> u8 {
        match v {
            Velocidade::Cheia | Velocidade::Baixa => (u32::from(self.intervalo.max(1)) * 8).ilog2().clamp(3, 10) as u8,
            _ => self.intervalo.clamp(1, 16) - 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interface {
    pub numero: u8,
    /// Classe, subclasse e protocolo.
    pub classe: [u8; 3],
    pub pontos: Vec<Ponto>,
    /// Tamanho da descrição dos relatórios, se for de entrada.
    pub relatorio: u16,
}

impl Interface {
    pub fn ponto(&self, tipo: u8, entra: bool) -> Option<Ponto> {
        self.pontos.iter().find(|p| p.tipo == tipo && p.entra() == entra).copied()
    }
}

/// Lê uma configuração inteira: o número dela e as interfaces, na forma principal de cada uma.
pub fn configuracao(b: &[u8], v: Velocidade) -> Option<(u8, Vec<Interface>)> {
    if b.len() < 9 || b[1] != 2 {
        return None;
    }
    let (mut resto, mut lista, mut serve) = (b, Vec::<Interface>::new(), false);
    while let [n, tipo, ..] = *resto {
        let n = usize::from(n);
        if n < 2 || n > resto.len() {
            break;
        }
        let d = &resto[..n];
        match tipo {
            4 if n >= 9 => {
                // As outras formas da mesma interface não são usadas.
                serve = d[3] == 0;
                if serve {
                    lista.push(Interface { numero: d[2], classe: [d[5], d[6], d[7]], pontos: Vec::new(), relatorio: 0 });
                }
            }
            5 if n >= 7 && serve => {
                let campo = n16(d, 4);
                let (pacote, tipo) = (campo & 0x7ff, d[3] & 3);
                // Nas altas, os bits 11 e 12 são os pacotes a mais por período.
                let rajada = if v == Velocidade::Alta && tipo & 1 == 1 { (campo >> 11 & 3).min(2) as u8 } else { 0 };
                let valido = d[2] & 15 != 0 && d[2] & 0x70 == 0 && (1..=1024).contains(&pacote);
                if let Some(i) = lista.last_mut().filter(|_| valido) {
                    i.pontos.push(Ponto { endereco: d[2], tipo, pacote, intervalo: d[6], rajada });
                }
            }
            0x30 if n >= 6 && serve && matches!(v, Velocidade::Super | Velocidade::Mais) => {
                if let Some(p) = lista.last_mut().and_then(|i| i.pontos.last_mut()) {
                    p.rajada = d[2].min(15);
                }
            }
            0x21 if n >= 9 && serve && d[6] == 0x22 => {
                if let Some(i) = lista.last_mut() {
                    i.relatorio = n16(d, 7);
                }
            }
            _ => {}
        }
        resto = &resto[n..];
    }
    // Dois pontos com o mesmo número fariam os dois usarem o mesmo anel.
    let mut vistos = 0u32;
    let unicos = lista.iter().flat_map(|i| &i.pontos).all(|p| {
        let bit = 1 << p.numero();
        let novo = vistos & bit == 0;
        vistos |= bit;
        novo
    });
    unicos.then_some((b[5], lista))
}

pub mod teclado {
    /// Teclas no conjunto 1; 0x80 a mais nas estendidas e zero nas que não têm código.
    const TABELA: [u8; 102] = [
        0, 0, 0, 0, 0x1e, 0x30, 0x2e, 0x20, 0x12, 0x21, 0x22, 0x23, 0x17, 0x24, 0x25, 0x26, 0x32, 0x31, 0x18, 0x19,
        0x10, 0x13, 0x1f, 0x14, 0x16, 0x2f, 0x11, 0x2d, 0x15, 0x2c, 2, 3, 4, 5, 6, 7, 8, 9, 0x0a, 0x0b, 0x1c, 1, 0x0e,
        0x0f, 0x39, 0x0c, 0x0d, 0x1a, 0x1b, 0x2b, 0x2b, 0x27, 0x28, 0x29, 0x33, 0x34, 0x35, 0x3a, 0x3b, 0x3c, 0x3d,
        0x3e, 0x3f, 0x40, 0x41, 0x42, 0x43, 0x44, 0x57, 0x58, 0xb7, 0x46, 0, 0xd2, 0xc7, 0xc9, 0xd3, 0xcf, 0xd1, 0xcd,
        0xcb, 0xd0, 0xc8, 0x45, 0xb5, 0x37, 0x4a, 0x4e, 0x9c, 0x4f, 0x50, 0x51, 0x4b, 0x4c, 0x4d, 0x47, 0x48, 0x49,
        0x52, 0x53, 0x56, 0xdd,
    ];
    /// Control, Shift, Alt e a tecla do sistema, à esquerda e à direita.
    const JUNTO: [u8; 8] = [0x1d, 0x2a, 0x38, 0xdb, 0x9d, 0x36, 0xb8, 0xdc];

    /// Teclas apertadas no último relatório simples, de 8 bytes.
    #[derive(Default)]
    pub struct Teclado {
        antes: [u8; 8],
    }

    impl Teclado {
        /// Compara com o anterior e conta cada tecla que mudou: código e se foi solta.
        pub fn relatorio(&mut self, r: &[u8], mut sai: impl FnMut(u8, bool)) {
            let Some(&r) = r.first_chunk::<8>() else { return };
            // Teclas demais ao mesmo tempo: o teclado não sabe quais são.
            if r[2..].iter().any(|u| (1..=3).contains(u)) {
                return;
            }
            let antes = core::mem::replace(&mut self.antes, r);
            let codigo = |u: &u8| match u {
                // As duas teclas a mais do teclado brasileiro.
                0x85 => Some(0x7e),
                0x87 => Some(0x73),
                _ => TABELA.get(usize::from(*u)).copied().filter(|c| *c != 0),
            };
            for (i, c) in JUNTO.iter().enumerate() {
                if (antes[0] ^ r[0]) >> i & 1 != 0 {
                    sai(*c, r[0] >> i & 1 == 0);
                }
            }
            let mudou = |de: &[u8; 8], para: &[u8; 8], solta: bool, sai: &mut dyn FnMut(u8, bool)| {
                for (i, u) in de[2..].iter().enumerate() {
                    if !para[2..].contains(u) && !de[2..2 + i].contains(u) {
                        codigo(u).into_iter().for_each(|c| sai(c, solta));
                    }
                }
            };
            mudou(&antes, &r, true, &mut sai);
            mudou(&r, &antes, false, &mut sai);
        }

        /// O teclado foi retirado: nada continua apertado.
        pub fn soltar(&mut self, sai: impl FnMut(u8, bool)) {
            self.relatorio(&[0; 8], sai);
        }
    }
}

/// Descrição dos relatórios de um mouse ou de outro aparelho que aponta.
pub mod ponteiro {
    use alloc::vec::Vec;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct Campo {
        relatorio: u8,
        /// Posição e tamanho, em bits.
        inicio: u32,
        bits: u32,
        /// Página nos 16 bits altos.
        uso: u32,
        menor: i32,
        maior: i32,
        relativo: bool,
    }

    const X: u32 = 0x1_0030;
    const Y: u32 = 0x1_0031;
    const RODA: u32 = 0x1_0038;
    const BOTAO: u32 = 0x9_0001;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Formato {
        campos: Vec<Campo>,
        com_numero: bool,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Posicao {
        /// Passos, com `y` para baixo.
        Andou(i32, i32),
        /// Lugar na tela, de 0 a 65535 em cada eixo.
        Em(u32, u32),
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Aviso {
        /// Nada se este relatório não fala deles.
        pub botoes: Option<u8>,
        pub posicao: Option<Posicao>,
        pub roda: i32,
    }

    #[derive(Clone, Copy, Default)]
    struct Geral {
        pagina: u32,
        menor: i32,
        maior: i32,
        bits: u32,
        vezes: u32,
        relatorio: u8,
    }

    /// Nada se a descrição não é de algo que aponta.
    pub fn formato(mut b: &[u8]) -> Option<Formato> {
        let (mut g, mut pilha) = (Geral::default(), Vec::new());
        let (mut usos, mut primeiro, mut ultimo) = (Vec::<u32>::new(), None, None);
        let mut campos = Vec::new();
        // Onde cada relatório está: o número e os bits já descritos.
        let mut fins = Vec::<(u8, u32)>::new();
        let mut com_numero = false;
        while let [c, resto @ ..] = b {
            // Item longo: só se pula.
            if *c == 0xfe {
                b = resto.get(2 + usize::from(*resto.first()?)..)?;
                continue;
            }
            let n = [0, 1, 2, 4][usize::from(c & 3)];
            let dado = resto.get(..n)?;
            b = &resto[n..];
            let mut v = [0; 4];
            v[..n].copy_from_slice(dado);
            let v = u32::from_le_bytes(v);
            let sinal = match n {
                1 => i32::from(v as i8),
                2 => i32::from(v as i16),
                _ => v as i32,
            };
            // Um uso curto vale na página atual.
            let uso = if n == 4 { v } else { g.pagina << 16 | v };
            match c >> 2 {
                0x01 => g.pagina = v & 0xffff,
                0x05 => g.menor = sinal,
                // Se o menor não é negativo, o maior também não.
                0x09 => g.maior = if g.menor >= 0 { v as i32 } else { sinal },
                0x1d => g.bits = v,
                0x21 => {
                    g.relatorio = v as u8;
                    com_numero = true;
                }
                0x25 => g.vezes = v,
                0x29 if pilha.len() < 16 => pilha.push(g),
                0x2d => g = pilha.pop()?,
                0x02 if usos.len() < 64 => usos.push(uso),
                0x06 => primeiro = Some(uso),
                0x0a => ultimo = Some(uso),
                0x20 => {
                    if g.bits > 32 || g.vezes > 4096 {
                        return None;
                    }
                    let i = fins.iter().position(|f| f.0 == g.relatorio).unwrap_or_else(|| {
                        fins.push((g.relatorio, 0));
                        fins.len() - 1
                    });
                    let inicio = fins[i].1;
                    fins[i].1 = inicio.checked_add(g.bits * g.vezes).filter(|f| *f <= 1 << 16)?;
                    // Os constantes só ocupam lugar.
                    for k in (0..g.vezes).take_while(|_| v & 1 == 0 && g.bits > 0) {
                        let uso = match (primeiro, ultimo) {
                            (Some(p), Some(u)) if usos.is_empty() => p.saturating_add(k).min(u),
                            _ => *usos.get(k as usize).or(usos.last()).unwrap_or(&0),
                        };
                        if matches!(uso, X | Y | RODA | BOTAO..=0x9_0008) && campos.len() < 32 {
                            campos.push(Campo {
                                relatorio: g.relatorio,
                                inicio: inicio + k * g.bits,
                                bits: g.bits,
                                uso,
                                menor: g.menor,
                                maior: g.maior,
                                relativo: v & 4 != 0,
                            });
                        }
                    }
                }
                _ => {}
            }
            // Os usos valem até o próximo item principal.
            if c >> 2 & 3 == 0 {
                usos.clear();
                (primeiro, ultimo) = (None, None);
            }
        }
        let tem = |u| campos.iter().any(|c| c.uso == u);
        (tem(X) && tem(Y)).then_some(Formato { campos, com_numero })
    }

    impl Campo {
        fn valor(&self, b: &[u8]) -> Option<i32> {
            let fim = self.inicio + self.bits;
            if fim as usize > b.len() * 8 {
                return None;
            }
            let v = (self.inicio..fim).rev().fold(0u32, |v, i| v << 1 | u32::from(b[i as usize / 8] >> (i % 8) & 1));
            let sobra = 32 - self.bits;
            Some(if self.menor < 0 { (v << sobra) as i32 >> sobra } else { v as i32 })
        }
    }

    impl Formato {
        pub fn ler(&self, b: &[u8]) -> Option<Aviso> {
            let (numero, b) = if self.com_numero { (*b.first()?, &b[1..]) } else { (0, b) };
            let mut a = Aviso { botoes: None, posicao: None, roda: 0 };
            let mut eixos = [None; 2];
            for c in self.campos.iter().filter(|c| c.relatorio == numero) {
                let Some(v) = c.valor(b) else { continue };
                match c.uso {
                    X | Y => eixos[(c.uso - X) as usize] = Some((v, *c)),
                    RODA => a.roda = v,
                    u => *a.botoes.get_or_insert(0) |= u8::from(v != 0) << (u - BOTAO),
                }
            }
            if let [Some((x, cx)), Some((y, cy))] = eixos {
                let na_tela = |v: i32, c: Campo| {
                    let (menor, maior) = (i64::from(c.menor), i64::from(c.maior));
                    // Fora da faixa quer dizer sem posição, como uma caneta longe da tela.
                    ((menor..=maior).contains(&v.into()) && maior > menor)
                        .then(|| ((i64::from(v) - menor) * 65535 / (maior - menor)) as u32)
                };
                a.posicao = if cx.relativo && cy.relativo {
                    Some(Posicao::Andou(x, y))
                } else {
                    na_tela(x, cx).zip(na_tela(y, cy)).map(|(x, y)| Posicao::Em(x, y))
                };
            }
            (a.botoes.is_some() || a.posicao.is_some() || a.roda != 0).then_some(a)
        }
    }
}

/// Disco USB: envelope de cada comando, resposta e os comandos usados.
pub mod disco {
    use crate::discos::{Pedido, SETOR};

    pub type Comando = [u8; 16];

    /// Envelope de 31 bytes.
    pub fn envelope(numero: u32, bytes: u32, entra: bool, c: &Comando) -> [u8; 31] {
        let mut b = [0; 31];
        b[..4].copy_from_slice(b"USBC");
        b[4..8].copy_from_slice(&numero.to_le_bytes());
        b[8..12].copy_from_slice(&bytes.to_le_bytes());
        b[12] = u8::from(entra) << 7;
        b[14] = tamanho(c);
        b[15..].copy_from_slice(c);
        b
    }

    /// O tamanho do comando está no primeiro byte dele.
    fn tamanho(c: &Comando) -> u8 {
        match c[0] >> 5 {
            0 => 6,
            4 => 16,
            _ => 10,
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Resposta {
        Certo,
        /// O aparelho explica o motivo se for perguntado.
        Falhou,
        /// Os dois lados não se entendem mais: é preciso recomeçar.
        Perdido,
    }

    pub fn resposta(b: &[u8; 13], numero: u32) -> Resposta {
        let resto = u32::from_le_bytes([b[8], b[9], b[10], b[11]]);
        match b[12] {
            _ if b[..4] != *b"USBS" || b[4..8] != numero.to_le_bytes() => Resposta::Perdido,
            0 if resto == 0 => Resposta::Certo,
            // Parte dos dados não veio ou não foi gravada.
            0 | 1 => Resposta::Falhou,
            _ => Resposta::Perdido,
        }
    }

    fn comando(b: &[u8]) -> Comando {
        let mut c = [0; 16];
        c[..b.len()].copy_from_slice(b);
        c
    }
    pub fn pronto() -> Comando {
        [0; 16]
    }
    /// 18 bytes com o motivo da última falha.
    pub fn motivo() -> Comando {
        comando(&[3, 0, 0, 0, 18])
    }
    /// 36 bytes; o primeiro diz o tipo de aparelho.
    pub fn identificar() -> Comando {
        comando(&[0x12, 0, 0, 0, 36])
    }
    /// 8 bytes: último setor e tamanho do setor.
    pub fn capacidade() -> Comando {
        comando(&[0x25])
    }
    /// 32 bytes, para os discos que não cabem em 32 bits.
    pub fn capacidade_grande() -> Comando {
        comando(&[0x9e, 0x10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 32])
    }

    pub fn pedir(p: Pedido) -> Comando {
        let (gravar, setor, bytes) = match p {
            Pedido::Guardar => return comando(&[0x35]),
            Pedido::Ler { setor, bytes, .. } => (2, setor, bytes),
            Pedido::Gravar { setor, bytes, .. } => (0, setor, bytes),
        };
        let n = u64::from(bytes) / SETOR;
        match (u32::try_from(setor), u16::try_from(n)) {
            (Ok(s), Ok(n)) => {
                let (s, n) = (s.to_be_bytes(), n.to_be_bytes());
                comando(&[0x2a - gravar, 0, s[0], s[1], s[2], s[3], 0, n[0], n[1]])
            }
            _ => {
                let mut c = comando(&[0x8a - gravar]);
                c[2..10].copy_from_slice(&setor.to_be_bytes());
                c[10..14].copy_from_slice(&(n as u32).to_be_bytes());
                c
            }
        }
    }

    /// Setores e bytes por setor; `None` se não cabe em 32 bits e é preciso a pergunta grande.
    pub fn tamanho_do_disco(b: &[u8; 8]) -> Option<(u64, u32)> {
        let n = |i: usize| u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        (n(0) != u32::MAX).then(|| (u64::from(n(0)) + 1, n(4)))
    }
    pub fn tamanho_grande(b: &[u8; 32]) -> (u64, u32) {
        let ultimo = u64::from_be_bytes(core::array::from_fn(|i| b[i]));
        (ultimo.saturating_add(1), u32::from_be_bytes([b[8], b[9], b[10], b[11]]))
    }

    /// Tipo do motivo: 2 não está pronto, 5 pedido sem suporte, 6 algo mudou no aparelho.
    pub fn tipo_do_motivo(b: &[u8; 18]) -> u8 {
        match b[0] & 0x7e {
            0x70 => b[2] & 15,
            0x72 => b[1] & 15,
            _ => 0,
        }
    }
}

/// Primeira partição FAT32 ou exFAT da tabela antiga: começo e tamanho, em setores.
pub fn particao(setor: &[u8; 512], total: u64) -> Option<(u64, u64)> {
    if setor[510..] != [0x55, 0xaa] {
        return None;
    }
    setor[446..510].as_chunks::<16>().0.iter().find_map(|p| {
        let n = |i: usize| u64::from(u32::from_le_bytes([p[i], p[i + 1], p[i + 2], p[i + 3]]));
        let (inicio, quantos) = (n(8), n(12));
        let valida = matches!(p[4], 0x07 | 0x0b | 0x0c) && p[0] & 0x7f == 0 && inicio > 0 && quantos > 0;
        (valida && inicio + quantos <= total).then_some((inicio, quantos))
    })
}
