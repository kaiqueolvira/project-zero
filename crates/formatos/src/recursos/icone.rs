//! Ícones e cursores: o grupo (tipos 14 e 12) e cada imagem (tipos 3 e 1).

use super::png;
use crate::composto::numeros;
use crate::leitor::{Erro, Leitor};

/// Teto nosso de lado de imagem, contra tamanhos hostis.
pub(super) const LADO_MAXIMO: u32 = 2048;

/// Uma das imagens de um grupo, como o grupo a descreve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opcao {
    /// Zero já convertido para 256.
    pub largura: u16,
    pub altura: u16,
    /// Só em ícones; zero quer dizer que `planos` e `bits` decidem.
    pub cores: u8,
    pub planos: u16,
    pub bits: u16,
    pub tamanho: u32,
    /// Número do recurso do tipo 3 ou 1 que tem a imagem.
    pub numero: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grupo {
    pub cursor: bool,
    pub opcoes: Vec<Opcao>,
}

/// Entradas que não cabem no recurso são deixadas de fora.
pub fn grupo(dados: &[u8]) -> Result<Grupo, Erro> {
    let mut l = Leitor::em(dados, 0);
    let _reservado = l.u16()?;
    let cursor = match l.u16()? {
        1 => false,
        2 => true,
        _ => {
            return Err(Erro {
                posicao: 2,
                motivo: "tipo de grupo de imagens desconhecido",
            })
        }
    };
    let quantidade = usize::from(l.u16()?).min((dados.len() - 6) / 14);
    let mut opcoes = Vec::with_capacity(quantidade);
    let lado = |n: u16| if n == 0 { 256 } else { n };
    for _ in 0..quantidade {
        let (a, b) = (l.u16()?, l.u16()?);
        let (largura, altura, cores) = if cursor {
            (a, b, 0)
        } else {
            let [largura, altura] = a.to_le_bytes();
            (largura.into(), altura.into(), b as u8)
        };
        opcoes.push(Opcao {
            largura: lado(largura),
            altura: lado(altura),
            cores,
            planos: l.u16()?,
            bits: l.u16()?,
            tamanho: l.u32()?,
            numero: l.u16()?,
        });
    }
    Ok(Grupo { cursor, opcoes })
}

/// Imagem pronta para desenhar, de cima para baixo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imagem {
    pub largura: u32,
    pub altura: u32,
    /// Bits por ponto no arquivo.
    pub bits: u16,
    /// Ponto do cursor que indica o alvo.
    pub foco: Option<(i16, i16)>,
    /// 0xAARRGGBB. Só tem opacidade quando `bits` é 32.
    pub pontos: Vec<u32>,
    /// `true` mantém o fundo; com ponto não preto, inverte o fundo.
    pub mascara: Vec<bool>,
}

/// Lê um recurso do tipo 3, ou do tipo 1 quando `cursor`.
pub fn imagem(dados: &[u8], cursor: bool) -> Result<Imagem, Erro> {
    let mut l = Leitor::em(dados, 0);
    let foco = if cursor {
        Some((l.u16()? as i16, l.u16()? as i16))
    } else {
        None
    };
    let resto = l.bytes(dados.len() - l.posicao())?;
    let mut imagem = if resto.starts_with(&png::ASSINATURA) {
        png::ler(resto)?
    } else {
        mapa_de_bits(resto)?
    };
    imagem.foco = foco;
    Ok(imagem)
}

fn mapa_de_bits(dados: &[u8]) -> Result<Imagem, Erro> {
    let erro = |posicao, motivo| Erro { posicao, motivo };
    let mut l = Leitor::em(dados, 0);
    let cabecalho = l.u32()? as usize;
    if cabecalho < 40 {
        return Err(erro(0, "cabeçalho de imagem desconhecido"));
    }
    let largura = l.u32()?;
    // A altura conta a imagem e a máscara, uma em cima da outra.
    let altura = l.u32()? / 2;
    let _planos = l.u16()?;
    let bits = l.u16()?;
    if l.u32()? != 0 {
        return Err(erro(16, "imagem compactada"));
    }
    l.bytes(12)?;
    let usadas = l.u32()? as usize;
    if largura == 0 || altura == 0 || largura > LADO_MAXIMO || altura > LADO_MAXIMO {
        return Err(erro(4, "tamanho de imagem inválido"));
    }
    if !matches!(bits, 1 | 4 | 8 | 16 | 24 | 32) {
        return Err(erro(14, "bits por ponto desconhecidos"));
    }
    let cores = match (bits, usadas) {
        (1..=8, 0) => 1 << bits,
        (1..=8, n) if n > 1 << bits => return Err(erro(32, "cores demais na paleta")),
        (_, n) => n.min(256),
    };
    l.voltar_para(cabecalho);
    let paleta: Vec<u32> = numeros(l.bytes(cores * 4)?)
        .map(|c| c & 0xFF_FFFF)
        .collect();

    let (largura, altura) = (largura as usize, altura as usize);
    let linha = (largura * usize::from(bits)).div_ceil(32) * 4;
    let linha_mascara = largura.div_ceil(32) * 4;
    let cor = l.bytes(linha * altura)?;
    // Há arquivos em que a máscara falta ou está cortada: o que falta é opaco.
    let mascara = &dados[l.posicao()..];
    let mut saida = Imagem {
        largura: largura as u32,
        altura: altura as u32,
        bits,
        foco: None,
        pontos: Vec::with_capacity(largura * altura),
        mascara: Vec::with_capacity(largura * altura),
    };
    // As linhas são guardadas de baixo para cima.
    for y in (0..altura).rev() {
        let cor = &cor[y * linha..][..linha];
        for x in 0..largura {
            let indice = |n: u8| paleta.get(usize::from(n)).copied().unwrap_or(0);
            let ponto = match bits {
                1 => indice(cor[x / 8] >> (7 - x % 8) & 1),
                4 => indice(cor[x / 2] >> (4 - x % 2 * 4) & 15),
                8 => indice(cor[x]),
                16 => {
                    let v = u32::from(u16::from_le_bytes([cor[x * 2], cor[x * 2 + 1]]));
                    let canal = |desvio: u32| {
                        let c = v >> desvio & 31;
                        c << 3 | c >> 2
                    };
                    canal(10) << 16 | canal(5) << 8 | canal(0)
                }
                24 => u32::from_le_bytes([cor[x * 3], cor[x * 3 + 1], cor[x * 3 + 2], 0]),
                _ => {
                    u32::from_le_bytes([cor[x * 4], cor[x * 4 + 1], cor[x * 4 + 2], cor[x * 4 + 3]])
                }
            };
            saida.pontos.push(ponto);
            let byte = mascara.get(y * linha_mascara + x / 8).copied();
            // Com uma cor só, o Windows não tem o segundo valor da máscara (F03, E5).
            let fora = usadas != 1 && byte.unwrap_or(0) >> (7 - x % 8) & 1 != 0;
            saida.mascara.push(fora);
        }
    }
    Ok(saida)
}
