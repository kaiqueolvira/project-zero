//! F03: recursos guardados em executáveis. Requisitos em `specs/F03/SPEC.md`.

use crate::leitor::{Erro, Leitor};
use crate::pe::{Executavel, DIRETORIO_RECURSOS};

pub mod aceleradores;
pub mod dialogo;
pub mod icone;
pub mod menu;
pub mod png;

pub const TIPO_CURSOR: u16 = 1;
pub const TIPO_ICONE: u16 = 3;
pub const TIPO_MENU: u16 = 4;
pub const TIPO_DIALOGO: u16 = 5;
pub const TIPO_TABELA_TEXTOS: u16 = 6;
pub const TIPO_ACELERADORES: u16 = 9;
pub const TIPO_GRUPO_CURSORES: u16 = 12;
pub const TIPO_GRUPO_ICONES: u16 = 14;
pub const TIPO_VERSAO: u16 = 16;

/// Teto de trabalho contra árvores que apontam várias vezes para o mesmo galho.
const MAXIMO_TRABALHO: usize = 0x40_0000;
const PROFUNDIDADE_VERSAO: usize = 8;

/// Tipos e nomes de recurso podem ser números ou textos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Identificador {
    Numero(u16),
    Texto(Vec<u16>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recurso<'a> {
    pub tipo: Identificador,
    pub nome: Identificador,
    pub idioma: u16,
    pub dados: &'a [u8],
}

/// Lista todos os recursos, na ordem do arquivo.
pub fn listar<'a>(e: &Executavel<'a>) -> Result<Vec<Recurso<'a>>, Erro> {
    let mut saida = Vec::new();
    let Some(d) = e.diretorio(DIRETORIO_RECURSOS) else {
        return Ok(saida);
    };
    let area = e.a_partir_de(d.endereco)?;
    let mut trabalho = 0;
    for (tipo, nomes) in galho(area, 0, &mut trabalho)? {
        for (nome, idiomas) in galho(area, descer(nomes)?, &mut trabalho)? {
            for (idioma, folha) in galho(area, descer(idiomas)?, &mut trabalho)? {
                let erro = |motivo| Erro {
                    posicao: folha as usize,
                    motivo,
                };
                let Identificador::Numero(idioma) = idioma else {
                    return Err(erro("idioma de recurso não numérico"));
                };
                if folha & SUBGALHO != 0 {
                    return Err(erro("árvore de recursos funda demais"));
                }
                let mut l = Leitor::em(area, folha as usize);
                let (endereco, tamanho) = (l.u32()?, l.u32()? as usize);
                let dados = if tamanho == 0 {
                    &[][..]
                } else {
                    let resto = e.a_partir_de(endereco)?;
                    resto
                        .get(..tamanho)
                        .ok_or(erro("recurso passa do fim da seção"))?
                };
                saida.push(Recurso {
                    tipo: tipo.clone(),
                    nome: nome.clone(),
                    idioma,
                    dados,
                });
            }
        }
    }
    Ok(saida)
}

/// Bit que diferencia galho de folha, e nome em texto de número.
const SUBGALHO: u32 = 1 << 31;

fn descer(destino: u32) -> Result<usize, Erro> {
    if destino & SUBGALHO == 0 {
        return Err(Erro {
            posicao: destino as usize,
            motivo: "árvore de recursos rasa demais",
        });
    }
    Ok((destino & !SUBGALHO) as usize)
}

/// Entradas de um nível da árvore: identificador e destino.
fn galho(
    area: &[u8],
    posicao: usize,
    trabalho: &mut usize,
) -> Result<Vec<(Identificador, u32)>, Erro> {
    let mut l = Leitor::em(area, posicao);
    l.bytes(12)?;
    let quantidade = u32::from(l.u16()?) + u32::from(l.u16()?);
    let mut saida = Vec::new();
    *trabalho += 1;
    for _ in 0..quantidade {
        *trabalho += 1;
        if *trabalho > MAXIMO_TRABALHO {
            return Err(l.erro("recursos demais"));
        }
        let id = l.u32()?;
        let destino = l.u32()?;
        let id = if id & SUBGALHO != 0 {
            let mut t = Leitor::em(area, (id & !SUBGALHO) as usize);
            let tamanho = usize::from(t.u16()?) * 2;
            *trabalho += tamanho / 64;
            Identificador::Texto(unidades(t.bytes(tamanho)?))
        } else {
            Identificador::Numero(id as u16)
        };
        saida.push((id, destino));
    }
    Ok(saida)
}

fn unidades(bytes: &[u8]) -> Vec<u16> {
    bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| u16::from_le_bytes(*b))
        .collect()
}

/// Texto UTF-16 terminado em zero; o terminador é consumido e não volta.
fn texto_ate_zero(l: &mut Leitor) -> Result<Vec<u16>, Erro> {
    let mut texto = Vec::new();
    loop {
        match l.u16()? {
            0 => return Ok(texto),
            u => texto.push(u),
        }
    }
}

/// Textos de um bloco do tipo 6, com seus números. Posições vazias são omitidas.
pub fn textos(numero_bloco: u16, dados: &[u8]) -> Result<Vec<(u16, Vec<u16>)>, Erro> {
    let mut l = Leitor::em(dados, 0);
    let primeiro = numero_bloco.wrapping_sub(1).wrapping_mul(16);
    let mut saida = Vec::new();
    for i in 0..16 {
        let tamanho = usize::from(l.u16()?) * 2;
        if tamanho > 0 {
            saida.push((primeiro.wrapping_add(i), unidades(l.bytes(tamanho)?)));
        }
    }
    Ok(saida)
}

/// Informação de versão (tipo 16).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Versao {
    /// Versões numéricas do arquivo e do produto, da parte mais para a menos importante.
    pub arquivo: [u16; 4],
    pub produto: [u16; 4],
    pub textos: Vec<TextoVersao>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextoVersao {
    /// Idioma e página de código em hexadecimal, como `040904B0`.
    pub tabela: Vec<u16>,
    pub nome: Vec<u16>,
    pub valor: Vec<u16>,
}

pub fn versao(dados: &[u8]) -> Result<Versao, Erro> {
    let mut saida = Versao::default();
    bloco_versao(dados, 0, dados.len(), &mut Vec::new(), &mut saida)?;
    Ok(saida)
}

/// Lê um bloco e seus filhos; devolve onde ele termina.
fn bloco_versao(
    dados: &[u8],
    inicio: usize,
    limite: usize,
    caminho: &mut Vec<Vec<u16>>,
    saida: &mut Versao,
) -> Result<usize, Erro> {
    let erro = |motivo| Erro {
        posicao: inicio,
        motivo,
    };
    let mut l = Leitor::em(dados, inicio);
    let tamanho = usize::from(l.u16()?);
    let tamanho_valor = usize::from(l.u16()?);
    let em_texto = l.u16()? == 1;
    let fim = inicio + tamanho;
    if tamanho < 6 || fim > limite {
        return Err(erro("bloco de versão inválido"));
    }
    if caminho.len() == PROFUNDIDADE_VERSAO {
        return Err(erro("informação de versão funda demais"));
    }
    let mut l = Leitor::em(&dados[..fim], inicio + 6);
    let chave = texto_ate_zero(&mut l)?;
    let valor = alinhar(l.posicao());
    // O tamanho do valor conta caracteres quando ele é texto.
    let bytes_valor = if em_texto {
        tamanho_valor * 2
    } else {
        tamanho_valor
    };
    let fim_valor = (valor + bytes_valor).min(fim).max(valor);
    let conteudo = dados.get(valor..fim_valor).unwrap_or_default();

    match caminho.len() {
        0 if conteudo.len() >= 24 => {
            let mut v = Leitor::em(conteudo, 8);
            for destino in [&mut saida.arquivo, &mut saida.produto] {
                let (alta, baixa) = (v.u32()?, v.u32()?);
                *destino = [
                    (alta >> 16) as u16,
                    alta as u16,
                    (baixa >> 16) as u16,
                    baixa as u16,
                ];
            }
        }
        3 if caminho[1]
            .iter()
            .copied()
            .eq("StringFileInfo".encode_utf16()) =>
        {
            let texto = unidades(conteudo);
            let valor = texto.split(|u| *u == 0).next().unwrap_or_default().to_vec();
            let tabela = caminho[2].clone();
            saida.textos.push(TextoVersao {
                tabela,
                nome: chave.clone(),
                valor,
            });
        }
        _ => {}
    }

    if caminho.len() < 3 {
        caminho.push(chave);
        let mut posicao = alinhar(fim_valor);
        while posicao + 6 <= fim {
            posicao = alinhar(bloco_versao(dados, posicao, fim, caminho, saida)?);
        }
        caminho.pop();
    }
    Ok(fim)
}

fn alinhar(posicao: usize) -> usize {
    posicao.next_multiple_of(4)
}
