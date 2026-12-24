//! Imagens PNG dentro de ícones. Fontes: PNG (W3C, terceira edição), RFC 1950 e RFC 1951.
//!
//! As somas de conferência não são verificadas.

use super::icone::{Imagem, LADO_MAXIMO};
use crate::Erro;

pub(super) const ASSINATURA: [u8; 8] = [0x89, b'P', b'N', b'G', 13, 10, 26, 10];

/// Início e passo, em colunas e linhas, de cada uma das sete passadas entrelaçadas.
const PASSADAS: [[usize; 4]; 7] = [
    [0, 0, 8, 8],
    [4, 0, 8, 8],
    [0, 4, 4, 8],
    [2, 0, 4, 4],
    [0, 2, 2, 4],
    [1, 0, 2, 2],
    [0, 1, 1, 2],
];

pub(super) fn ler(dados: &[u8]) -> Result<Imagem, Erro> {
    let erro = |posicao, motivo| Erro { posicao, motivo };
    let mut posicao = ASSINATURA.len();
    let mut cabecalho: Option<&[u8]> = None;
    let mut paleta: &[u8] = &[];
    let mut transparencia: &[u8] = &[];
    let mut compactado = Vec::new();
    // O fim do arquivo encerra a leitura, como o bloco final.
    while let Some((inicio, resto)) = dados[posicao..].split_first_chunk::<8>() {
        let [a, b, c, d, tipo @ ..] = *inicio;
        let tamanho = u32::from_be_bytes([a, b, c, d]) as usize;
        let bloco = resto
            .get(..tamanho)
            .ok_or(erro(posicao, "bloco de PNG cortado"))?;
        match &tipo {
            b"IHDR" => cabecalho = Some(bloco),
            b"PLTE" => paleta = bloco,
            b"tRNS" => transparencia = bloco,
            b"IDAT" => compactado.extend(bloco),
            b"IEND" => break,
            _ => {}
        }
        posicao = (posicao + 12 + tamanho).min(dados.len());
    }
    let (medidas, formato) = cabecalho
        .and_then(|c| c.split_first_chunk::<8>())
        .ok_or(erro(8, "PNG sem cabeçalho"))?;
    let [a, b, c, d, e, f, g, h] = *medidas;
    let (largura, altura) = (
        u32::from_be_bytes([a, b, c, d]),
        u32::from_be_bytes([e, f, g, h]),
    );
    if largura == 0 || altura == 0 || largura > LADO_MAXIMO || altura > LADO_MAXIMO {
        return Err(erro(16, "tamanho de imagem inválido"));
    }
    let &[profundidade, cor, 0, 0, entrelacado @ (0 | 1)] = formato else {
        return Err(erro(24, "formato de PNG desconhecido"));
    };
    let canais = match (cor, profundidade) {
        (0, 1 | 2 | 4 | 8 | 16) | (3, 1 | 2 | 4 | 8) => 1,
        (2, 8 | 16) => 3,
        (4, 8 | 16) => 2,
        (6, 8 | 16) => 4,
        _ => return Err(erro(24, "formato de PNG desconhecido")),
    };
    let bits = canais * usize::from(profundidade);
    let (l, a) = (largura as usize, altura as usize);
    let passadas = if entrelacado == 1 {
        &PASSADAS[..]
    } else {
        &[[0, 0, 1, 1]][..]
    };
    // Colunas e linhas de cada passada; a vazia não ocupa bytes.
    let medidas: Vec<_> = passadas
        .iter()
        .map(|[x, y, dx, dy]| {
            let colunas = l.saturating_sub(*x).div_ceil(*dx);
            let linhas = a.saturating_sub(*y).div_ceil(*dy);
            (colunas, if colunas == 0 { 0 } else { linhas })
        })
        .collect();
    let total = medidas
        .iter()
        .map(|(c, l)| l * (1 + (c * bits).div_ceil(8)))
        .sum();
    let mut linhas = descompactar(&compactado, total)?;

    let mut pontos = vec![0; l * a];
    let mut restante = &mut linhas[..];
    for ([x0, y0, dx, dy], (colunas, quantas)) in passadas.iter().zip(medidas) {
        let largura_linha = (colunas * bits).div_ceil(8);
        let mut anterior = vec![0; largura_linha];
        for linha in 0..quantas {
            let (atual, resto) = restante.split_at_mut(1 + largura_linha);
            restante = resto;
            let (filtro, atual) = atual.split_at_mut(1);
            desfiltrar(filtro[0], atual, &anterior, bits.div_ceil(8))
                .ok_or(erro(0, "filtro de PNG desconhecido"))?;
            for coluna in 0..colunas {
                // Uma amostra crua, e a mesma levada a 8 bits.
                let amostra = |canal: usize| -> (u16, u8) {
                    let i = coluna * canais + canal;
                    match profundidade {
                        8 => (atual[i].into(), atual[i]),
                        16 => {
                            let v = u16::from_be_bytes([atual[i * 2], atual[i * 2 + 1]]);
                            // O Windows arredonda os tons de cinza e corta os coloridos.
                            let cinza = (u32::from(v) + 128) / 257;
                            (
                                v,
                                if cor == 0 {
                                    cinza as u8
                                } else {
                                    (v >> 8) as u8
                                },
                            )
                        }
                        n => {
                            let n = usize::from(n);
                            let maximo = (1u16 << n) - 1;
                            let v = u16::from(atual[i * n / 8]) >> (8 - n - i * n % 8) & maximo;
                            (v, (v * (255 / maximo)) as u8)
                        }
                    }
                };
                // Uma cor inteira pode ser marcada como transparente. Só valem os bits da amostra.
                let marcada = |quantos: usize| {
                    let maximo = u16::MAX >> (16 - profundidade);
                    (0..quantos).all(|c| {
                        transparencia.get(c * 2..c * 2 + 2).is_some_and(|t| {
                            amostra(c).0 == u16::from_be_bytes([t[0], t[1]]) & maximo
                        })
                    })
                };
                let (r, g, b, alfa) = match cor {
                    // Em tons de cinza, o ponto transparente também fica preto no Windows.
                    0 if marcada(1) => (0, 0, 0, 0),
                    0 | 4 => {
                        let v = amostra(0).1;
                        (v, v, v, if cor == 4 { amostra(1).1 } else { 255 })
                    }
                    3 => {
                        let i = usize::from(amostra(0).0);
                        let c = paleta.get(i * 3..i * 3 + 3).unwrap_or(&[0; 3]);
                        let alfa = transparencia.get(i).copied().unwrap_or(255);
                        (c[0], c[1], c[2], alfa)
                    }
                    _ => {
                        let alfa = if cor == 6 {
                            amostra(3).1
                        } else {
                            if marcada(3) {
                                0
                            } else {
                                255
                            }
                        };
                        (amostra(0).1, amostra(1).1, amostra(2).1, alfa)
                    }
                };
                pontos[(y0 + linha * dy) * l + x0 + coluna * dx] =
                    u32::from_be_bytes([alfa, r, g, b]);
            }
            anterior.copy_from_slice(atual);
        }
    }
    Ok(Imagem {
        largura,
        altura,
        bits: 32,
        foco: None,
        mascara: pontos.iter().map(|p| p >> 24 == 0).collect(),
        pontos,
    })
}

/// Desfaz a previsão de uma linha a partir do ponto à esquerda e da linha de cima.
fn desfiltrar(filtro: u8, atual: &mut [u8], acima: &[u8], por_ponto: usize) -> Option<()> {
    for i in 0..atual.len() {
        let antes = i.checked_sub(por_ponto);
        let a = antes.map_or(0, |j| atual[j]);
        let b = acima[i];
        let c = antes.map_or(0, |j| acima[j]);
        let previsto = match filtro {
            0 => 0,
            1 => a,
            2 => b,
            3 => ((u16::from(a) + u16::from(b)) / 2) as u8,
            4 => {
                let (ia, ib, ic) = (i16::from(a), i16::from(b), i16::from(c));
                let p = ia + ib - ic;
                let (pa, pb, pc) = ((p - ia).abs(), (p - ib).abs(), (p - ic).abs());
                if pa <= pb && pa <= pc {
                    a
                } else if pb <= pc {
                    b
                } else {
                    c
                }
            }
            _ => return None,
        };
        atual[i] = atual[i].wrapping_add(previsto);
    }
    Some(())
}

/// Bits lidos do menos para o mais significativo.
struct Bits<'a> {
    dados: &'a [u8],
    posicao: usize,
    guardados: u32,
    quantos: u32,
}

impl Bits<'_> {
    fn ler(&mut self, n: u32) -> Option<u32> {
        while self.quantos < n {
            self.guardados |= u32::from(*self.dados.get(self.posicao)?) << self.quantos;
            self.posicao += 1;
            self.quantos += 8;
        }
        let v = self.guardados & ((1 << n) - 1);
        self.guardados >>= n;
        self.quantos -= n;
        Some(v)
    }
}

/// Código de Huffman canônico: quantos códigos há de cada tamanho e os símbolos em ordem.
struct Codigo {
    quantos: [u16; 16],
    simbolos: Vec<u16>,
}

impl Codigo {
    fn novo(tamanhos: &[u8]) -> Self {
        let mut quantos = [0; 16];
        for t in tamanhos {
            quantos[usize::from(*t)] += 1;
        }
        quantos[0] = 0;
        let mut simbolos: Vec<u16> = (0..tamanhos.len() as u16)
            .filter(|s| tamanhos[usize::from(*s)] != 0)
            .collect();
        simbolos.sort_by_key(|s| tamanhos[usize::from(*s)]);
        Self { quantos, simbolos }
    }

    fn ler(&self, bits: &mut Bits) -> Option<u16> {
        // Os códigos de cada tamanho são seguidos e começam onde os menores acabam.
        let (mut codigo, mut primeiro, mut indice) = (0u32, 0u32, 0u32);
        for quantos in &self.quantos[1..] {
            let quantos = u32::from(*quantos);
            codigo |= bits.ler(1)?;
            if let Some(d) = codigo.checked_sub(primeiro).filter(|d| *d < quantos) {
                return self.simbolos.get((indice + d) as usize).copied();
            }
            indice += quantos;
            primeiro = (primeiro + quantos) << 1;
            codigo <<= 1;
        }
        None
    }
}

/// Expande dados zlib até exatamente `total` bytes; o que passar disso é ignorado.
fn descompactar(dados: &[u8], total: usize) -> Result<Vec<u8>, Erro> {
    let mut saida = Vec::new();
    let erro = Erro {
        posicao: 0,
        motivo: "dados compactados inválidos",
    };
    if dados.first().is_none_or(|b| b & 15 != 8) {
        return Err(erro);
    }
    expandir(dados, total, &mut saida)
        .filter(|()| saida.len() >= total)
        .ok_or(erro)?;
    saida.truncate(total);
    Ok(saida)
}

fn expandir(dados: &[u8], total: usize, saida: &mut Vec<u8>) -> Option<()> {
    let mut bits = Bits {
        dados,
        posicao: 2,
        guardados: 0,
        quantos: 0,
    };
    while saida.len() < total {
        let ultimo = bits.ler(1)? == 1;
        let (textos, distancias) = match bits.ler(2)? {
            0 => {
                // O trecho sem compactação começa no próximo byte inteiro.
                bits.ler(bits.quantos % 8)?;
                let tamanho = bits.ler(16)?;
                if bits.ler(16)? != tamanho ^ 0xFFFF {
                    return None;
                }
                for _ in 0..tamanho {
                    saida.push(bits.ler(8)? as u8);
                }
                if ultimo {
                    break;
                }
                continue;
            }
            1 => {
                let mut t = [8; 288];
                t[144..256].fill(9);
                t[256..280].fill(7);
                (Codigo::novo(&t), Codigo::novo(&[5; 30]))
            }
            2 => codigos(&mut bits)?,
            _ => return None,
        };
        loop {
            let s = textos.ler(&mut bits)?;
            if s < 256 {
                saida.push(s as u8);
            } else if s == 256 {
                break;
            } else {
                let tamanho = match s - 257 {
                    n @ 0..=7 => u32::from(n) + 3,
                    n @ 8..=27 => {
                        let extra = u32::from(n) / 4 - 1;
                        ((4 + u32::from(n) % 4) << extra) + 3 + bits.ler(extra)?
                    }
                    28 => 258,
                    _ => return None,
                };
                let distancia = match distancias.ler(&mut bits)? {
                    n @ 0..=3 => u32::from(n) + 1,
                    n @ 4..=29 => {
                        let extra = u32::from(n) / 2 - 1;
                        ((2 + u32::from(n) % 2) << extra) + 1 + bits.ler(extra)?
                    }
                    _ => return None,
                };
                let inicio = saida.len().checked_sub(distancia as usize)?;
                for i in inicio..inicio + tamanho as usize {
                    saida.push(saida[i]);
                }
            }
            if saida.len() > total {
                return Some(());
            }
        }
        if ultimo {
            break;
        }
    }
    Some(())
}

/// Os dois códigos que vêm descritos no começo do bloco.
fn codigos(bits: &mut Bits) -> Option<(Codigo, Codigo)> {
    const ORDEM: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];
    let textos = bits.ler(5)? as usize + 257;
    let total = textos + bits.ler(5)? as usize + 1;
    let quantos = bits.ler(4)? as usize + 4;
    let mut t = [0; 19];
    for i in &ORDEM[..quantos] {
        t[*i] = bits.ler(3)? as u8;
    }
    let codigo = Codigo::novo(&t);
    let mut tamanhos = Vec::with_capacity(total);
    while tamanhos.len() < total {
        let (valor, vezes) = match codigo.ler(bits)? {
            16 => (*tamanhos.last()?, 3 + bits.ler(2)?),
            17 => (0, 3 + bits.ler(3)?),
            18 => (0, 11 + bits.ler(7)?),
            n => (n as u8, 1),
        };
        tamanhos.extend((0..vezes).map(|_| valor));
    }
    if tamanhos.len() > total {
        return None;
    }
    let (a, b) = tamanhos.split_at(textos);
    Some((Codigo::novo(a), Codigo::novo(b)))
}
