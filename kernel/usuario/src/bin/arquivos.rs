//! Repete operações com arquivos gravadas no Windows e exige as mesmas respostas.
//!
//! O arquivo é feito por `basculante-diferencial <sorteios> <semente> arquivos <arquivo>`.
#![no_std]
#![no_main]

use basculante_usuario::*;

static DADOS: &[u8] = include_bytes!("../arquivos.bin");
/// Os mesmos nomes, na mesma ordem, de `diferencial/src/arquivos.rs`.
const NOMES: [&str; 12] =
    ["a.txt", "b", "Nome comprido.dados", "p", "p\\a.txt", "p\\q", "p\\q\\fundo.txt", "nada\\x", "r", "A.TXT", "r\\b", "a*b"];
const PASTA: u16 = 0x10;
/// Cada sequência tem uma pasta só dela, como no comparador: um nome novo recebe a data de quem o
/// tinha há pouco na mesma pasta, e assim nada passa de uma sequência para a outra.
const RAIZ: &str = "s";

fn ler(i: &mut usize) -> u32 {
    let (mut v, mut d) = (0, 0);
    loop {
        let b = DADOS[*i];
        *i += 1;
        v |= u32::from(b & 127) << d;
        d += 7;
        if b < 128 {
            return v;
        }
    }
}

/// Começos e tamanhos de trava além dos 32 bits, como em `diferencial/src/arquivos.rs`.
fn longo(v: u32) -> u64 {
    match v {
        u32::MAX => u64::MAX,
        0xffff_fffe => i64::MAX as u64,
        0xffff_fffd => 1 << 63,
        v => v.into(),
    }
}

const DIA: u64 = 864_000_000_000;
const MARCO: u64 = 126_227_808_000_000_000;
const DATAS: [u64; 6] = [0, MARCO, MARCO + DIA, MARCO + 2 * DIA, u64::MAX, 1 << 63];

fn resumo_das_datas(d: [u64; 3]) -> u32 {
    d.iter().fold(0, |r, t| r << 4 | DATAS[1..4].iter().position(|m| m == t).map_or(0, |i| i as u32 + 1))
}

/// Um código do Windows como as chamadas o devolvem.
fn falha(e: u32) -> i64 {
    if e == 0 { 0 } else { -1000 - i64::from(e) }
}

fn resumo(b: &[u8]) -> u32 {
    b.iter().fold(b.len() as u32, |r, x| r.wrapping_mul(31).wrapping_add((*x).into()))
}

/// Um texto de tamanho limitado, para não precisar de memória dinâmica.
#[derive(Clone, Copy)]
struct Texto {
    b: [u8; 64],
    n: usize,
}

impl Texto {
    fn novo(partes: &[&str]) -> Self {
        let mut t = Texto { b: [0; 64], n: 0 };
        for p in partes {
            t.b[t.n..t.n + p.len()].copy_from_slice(p.as_bytes());
            t.n += p.len();
        }
        t
    }
    fn ver(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n]).expect("texto")
    }
}

/// Os itens de uma pasta, em ordem de nome, e quantos são.
fn itens(pasta: &str) -> Result<([(Texto, bool); 16], usize), i64> {
    let mut v = [(Texto::novo(&[]), false); 16];
    let mut n = 0;
    let mut b = [0; 2048];
    let r = listar(pasta, &mut b, |nome, a, _| {
        v[n] = (Texto::novo(&[nome]), a & PASTA != 0);
        n += 1;
    });
    if r < 0 {
        return Err(r);
    }
    v[..n].sort_unstable_by(|a, b| a.0.ver().cmp(b.0.ver()));
    Ok((v, n))
}

fn esvaziar(pasta: &str) {
    let (v, n) = itens(pasta).expect("listar para limpar");
    for (nome, e_pasta) in &v[..n] {
        let c = Texto::novo(&[pasta, "\\", nome.ver()]);
        no_caminho(4, c.ver(), 0);
        if *e_pasta {
            esvaziar(c.ver());
        }
        let r = no_caminho((*e_pasta).into(), c.ver(), 0);
        assert_eq!(r, 0, "não saiu: {}", c.ver());
    }
}

/// O nome do volume muda, tem limite e volta igual (spec D05).
fn rotulo() {
    let mut b = [0u8; 80];
    let ler = |b: &mut [u8; 80]| {
        let n = volume("", b);
        assert!(n >= 24, "volume: {n}");
        n as usize
    };
    ler(&mut b);
    let exfat = b[0] == 64;
    let comeco: [u8; 16] = b[..16].try_into().expect("16");
    assert!(b[16..24] != [0; 8] && volume("", &mut b[..20]) < 0, "não cabe");
    assert_eq!(erro_de_arquivo(mudar_rotulo("", "doze letras!")), 154);
    assert_eq!(erro_de_arquivo(mudar_rotulo("", "a*b")), 123);
    for (pede, fica) in [("Meu disco", if exfat { "Meu disco" } else { "MEU DISCO" }), ("", ""), ("DADOS 2", "DADOS 2")] {
        assert_eq!(mudar_rotulo("", pede), 0);
        let n = ler(&mut b);
        assert_eq!((&b[..16], &b[24..n]), (&comeco[..], fica.as_bytes()));
    }
    // O nome do volume não é um arquivo.
    assert!(itens("").is_ok_and(|v| v.1 == 0));
    diga!("[arquivos] rótulo do volume certo");
}

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    let (mut i, mut operacoes, mut sequencias) = (0, 0, 0);
    let mut handles = [0i64; 64];
    let mut abertos = 0;
    let dentro = |a: u32| NOMES.get(a as usize).map_or(Texto::novo(&[RAIZ]), |n| Texto::novo(&[RAIZ, "\\", n]));
    // O disco vem com coisas de quem o criou e do firmware.
    esvaziar("");
    assert_eq!(no_caminho(2, RAIZ, 0), 0);
    let mut b = [0u8; 4096];
    loop {
        let fim = i >= DADOS.len();
        let v = if fim { [u32::MAX; 8] } else { core::array::from_fn(|_| ler(&mut i)) };
        if v[0] == u32::MAX {
            handles[..abertos].iter().filter(|h| **h != 0).for_each(|h| _ = fechar(*h));
            abertos = 0;
            esvaziar(RAIZ);
            assert_eq!(no_caminho(1, RAIZ, 0), 0);
            assert_eq!(sistema(8), 0, "sobrou arquivo aberto");
            if fim {
                break;
            }
            assert_eq!(no_caminho(2, RAIZ, 0), 0);
            sequencias += 1;
            continue;
        }
        let [tipo, a, x, y, z, w, codigo, valor] = v;
        let nome = dentro(a);
        let nome = nome.ver();
        let h = handles.get(a as usize).copied().unwrap_or(0);
        let r = match tipo {
            0 => {
                let r = abrir_arquivo(nome, x, y, z, w);
                handles[abertos] = r.max(0) & 0xffff_ffff;
                abertos += 1;
                r
            }
            1 => {
                handles[a as usize % 64] = 0;
                fechar(h)
            }
            2 => ler_arquivo(h, &mut b[..y as usize], x.into()),
            3 => {
                b[..y as usize].fill(z as u8);
                gravar_arquivo(h, &b[..y as usize], if x == u32::MAX { NO_FIM } else { x.into() })
            }
            4 => no_arquivo(h, 1, x.into()),
            5 => no_arquivo(h, 0, 0),
            6 => no_caminho(3, nome, 0),
            7 => no_caminho(4, nome, x.into()),
            8 => no_caminho(0, nome, 0),
            9 => no_caminho(2, nome, 0),
            10 => no_caminho(1, nome, 0),
            11 => mover(nome, dentro(x).ver(), y != 0),
            12 => no_arquivo(h, 3, u64::from(x != 0)),
            13 => match itens(nome) {
                Err(e) => e,
                Ok((v, n)) => v[..n]
                    .iter()
                    .fold(n as u32, |r, (t, p)| {
                        resumo(t.ver().as_bytes()).wrapping_add(r.wrapping_mul(33)).wrapping_add((*p).into())
                    })
                    .into(),
            },
            14 => no_arquivo(h, 2, 0),
            15 => falha(travar_parte(h, SEM_AGUARDAR | if z != 0 { EXCLUSIVA } else { 0 }, longo(x), longo(y))),
            16 => falha(destravar_parte(h, longo(x), longo(y))),
            17 => match datas(h) {
                Ok(d) => resumo_das_datas(d).into(),
                Err(e) => falha(e),
            },
            18 => falha(mudar_datas(h, [x, y, z].map(|i| DATAS[i as usize]))),
            t => panic!("arquivo estragado: {t}"),
        };
        let nosso = match (tipo, erro_de_arquivo(r)) {
            (_, e @ 1..) => (e, 0),
            // Só ao criar sempre e ao abrir sempre o Windows diz que já existia.
            (0, _) => (if r >> 32 != 0 && matches!(z, 2 | 4) { 183 } else { 0 }, 1),
            (2, _) => (0, resumo(&b[..r as usize])),
            _ => (0, r as u32),
        };
        assert_eq!(nosso, (codigo, valor), "sequência {sequencias}, operação {operacoes}: {v:?}");
        operacoes += 1;
    }
    diga!("[arquivos] {operacoes} operações em {sequencias} sequências com as respostas do Windows");
    rotulo();
    sair(0)
}
