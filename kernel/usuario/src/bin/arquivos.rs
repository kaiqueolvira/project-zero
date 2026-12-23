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

fn esvaziar(pasta: &str, dentro: bool) {
    let (v, n) = itens(pasta).expect("listar para limpar");
    for (nome, e_pasta) in &v[..n] {
        let c = if dentro { Texto::novo(&[pasta, "\\", nome.ver()]) } else { *nome };
        no_caminho(4, c.ver(), 0);
        if *e_pasta {
            esvaziar(c.ver(), true);
        }
        let r = no_caminho((*e_pasta).into(), c.ver(), 0);
        assert_eq!(r, 0, "não saiu: {}", c.ver());
    }
}

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    let (mut i, mut operacoes, mut sequencias) = (0, 0, 0);
    let mut handles = [0i64; 64];
    let mut abertos = 0;
    let mut b = [0u8; 4096];
    loop {
        let fim = i >= DADOS.len();
        let v = if fim { [u32::MAX; 8] } else { core::array::from_fn(|_| ler(&mut i)) };
        if v[0] == u32::MAX {
            handles[..abertos].iter().filter(|h| **h != 0).for_each(|h| _ = fechar(*h));
            abertos = 0;
            esvaziar("", false);
            assert_eq!(sistema(8), 0, "sobrou arquivo aberto");
            if fim {
                break;
            }
            sequencias += 1;
            continue;
        }
        let [tipo, a, x, y, z, w, codigo, valor] = v;
        let nome = NOMES.get(a as usize).copied().unwrap_or("");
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
            11 => mover(nome, NOMES[x as usize], y != 0),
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
    sair(0)
}
