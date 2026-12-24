//! Modelos de caixa de diálogo, comuns e estendidos (tipo 5).

use super::{texto_ate_zero, Identificador};
use crate::leitor::{Erro, Leitor};

/// Estilo que põe a fonte no cabeçalho.
const COM_FONTE: u32 = 0x40;
const ESTENDIDO: u16 = 0xFFFF;

/// Posição e tamanho em unidades de diálogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Retangulo {
    pub x: i16,
    pub y: i16,
    pub largura: i16,
    pub altura: i16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fonte {
    pub pontos: u16,
    /// Peso, itálico e conjunto de caracteres só existem no modelo estendido.
    pub detalhes: Option<(u16, u8, u8)>,
    pub nome: Vec<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialogo {
    pub estendido: bool,
    pub ajuda: u32,
    pub estilo: u32,
    pub estilo_estendido: u32,
    pub area: Retangulo,
    pub menu: Option<Identificador>,
    /// `None`: classe padrão de diálogo.
    pub classe: Option<Identificador>,
    pub titulo: Vec<u16>,
    pub fonte: Option<Fonte>,
    pub controles: Vec<Controle>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Controle {
    pub ajuda: u32,
    pub estilo: u32,
    pub estilo_estendido: u32,
    pub area: Retangulo,
    pub numero: u32,
    /// Número: 0x80 botão, 0x81 edição, 0x82 estático, 0x83 lista, 0x84 rolagem, 0x85 combinação.
    pub classe: Identificador,
    /// Texto inicial, ou o número de um recurso.
    pub titulo: Identificador,
    /// Dados entregues ao controle na criação, sem o tamanho.
    pub dados: Vec<u8>,
}

pub fn ler(dados: &[u8]) -> Result<Dialogo, Erro> {
    let mut l = Leitor::em(dados, 0);
    let versao = l.u16()?;
    let estendido = l.u16()? == ESTENDIDO;
    let (ajuda, estilo, estilo_estendido);
    if estendido {
        if versao != 1 {
            return Err(Erro {
                posicao: 0,
                motivo: "versão de diálogo desconhecida",
            });
        }
        ajuda = l.u32()?;
        estilo_estendido = l.u32()?;
        estilo = l.u32()?;
    } else {
        l.voltar_para(0);
        ajuda = 0;
        estilo = l.u32()?;
        estilo_estendido = l.u32()?;
    }
    let quantidade = l.u16()?;
    let area = retangulo(&mut l)?;
    let menu = presente(identificador(&mut l)?);
    let classe = presente(identificador(&mut l)?);
    let titulo = texto_ate_zero(&mut l)?;
    let fonte = if estilo & COM_FONTE != 0 {
        let pontos = l.u16()?;
        let detalhes = if estendido {
            let peso = l.u16()?;
            let [italico, conjunto] = l.u16()?.to_le_bytes();
            Some((peso, italico, conjunto))
        } else {
            None
        };
        let nome = texto_ate_zero(&mut l)?;
        Some(Fonte {
            pontos,
            detalhes,
            nome,
        })
    } else {
        None
    };
    let mut controles = Vec::new();
    for _ in 0..quantidade {
        controles.push(controle(&mut l, estendido)?);
    }
    Ok(Dialogo {
        estendido,
        ajuda,
        estilo,
        estilo_estendido,
        area,
        menu,
        classe,
        titulo,
        fonte,
        controles,
    })
}

fn controle(l: &mut Leitor, estendido: bool) -> Result<Controle, Erro> {
    l.voltar_para(l.posicao().next_multiple_of(4));
    let (ajuda, estilo, estilo_estendido);
    if estendido {
        ajuda = l.u32()?;
        estilo_estendido = l.u32()?;
        estilo = l.u32()?;
    } else {
        ajuda = 0;
        estilo = l.u32()?;
        estilo_estendido = l.u32()?;
    }
    let area = retangulo(l)?;
    let numero = if estendido { l.u32()? } else { l.u16()?.into() };
    let classe = identificador(l)?;
    let titulo = identificador(l)?;
    // O tamanho não conta a si mesmo em nenhum dos modelos (F03, E6).
    let tamanho = l.u16()?.into();
    Ok(Controle {
        ajuda,
        estilo,
        estilo_estendido,
        area,
        numero,
        classe,
        titulo,
        dados: l.bytes(tamanho)?.to_vec(),
    })
}

fn retangulo(l: &mut Leitor) -> Result<Retangulo, Erro> {
    Ok(Retangulo {
        x: l.u16()? as i16,
        y: l.u16()? as i16,
        largura: l.u16()? as i16,
        altura: l.u16()? as i16,
    })
}

/// 0xFFFF seguido de um número, ou texto terminado em zero.
fn identificador(l: &mut Leitor) -> Result<Identificador, Erro> {
    let inicio = l.posicao();
    if l.u16()? == 0xFFFF {
        return Ok(Identificador::Numero(l.u16()?));
    }
    l.voltar_para(inicio);
    texto_ate_zero(l).map(Identificador::Texto)
}

fn presente(i: Identificador) -> Option<Identificador> {
    Some(i).filter(|i| *i != Identificador::Texto(Vec::new()))
}
