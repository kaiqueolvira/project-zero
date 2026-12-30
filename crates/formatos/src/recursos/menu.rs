//! Modelos de menu, comuns e estendidos (tipo 4).

use super::texto_ate_zero;
use crate::leitor::{Erro, Leitor};

const ABRE_SUBMENU: u16 = 0x10;
const ULTIMO: u16 = 0x80;
const ESTENDIDO_SUBMENU: u16 = 1;

pub const TIPO_SEPARADOR: u32 = 0x800;
const TIPO_IMAGEM: u32 = 4;
const TIPO_DESENHO_PROPRIO: u32 = 0x100;
const TIPO_DIREITA_PARA_ESQUERDA: u32 = 0x2000;
const TIPO_ENCOSTADO_A_DIREITA: u32 = 0x4000;
/// Estado de quem não pode ser escolhido, como todo separador.
const DESLIGADO: u32 = 3;
const PADRAO: u32 = 0x1000;

/// Opções do modelo comum que descrevem o tipo; as outras descrevem o estado.
const OPCOES_DE_TIPO: u32 = 0x6B64;
const OPCOES_DE_ESTADO: u32 = 0xB;
/// O modelo estendido recusa tipos e estados que não conhece.
const TIPOS_ACEITOS: u32 = 0x3_6B64;
const ESTADOS_ACEITOS: u32 = 0x108B;

/// Teto nosso, contra modelos hostis.
const PROFUNDIDADE_MAXIMA: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Menu {
    pub ajuda: u32,
    pub itens: Vec<Item>,
}

/// Tipo e estado usam os números de `MENUITEMINFO` nos dois modelos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub tipo: u32,
    pub estado: u32,
    /// O modelo comum não guarda número para item que abre submenu: fica zero.
    pub numero: u32,
    pub texto: Vec<u16>,
    pub submenu: Option<Menu>,
}

pub fn ler(dados: &[u8]) -> Result<Menu, Erro> {
    let mut l = Leitor::em(dados, 0);
    let versao = l.u16()?;
    let salto = usize::from(l.u16()?);
    let (estendido, ajuda) = match versao {
        0 => (false, 0),
        1 => (true, l.u32()?),
        _ => {
            return Err(Erro {
                posicao: 0,
                motivo: "versão de menu desconhecida",
            })
        }
    };
    l.voltar_para(4 + salto);
    let itens = lista(&mut l, estendido, 0, false)?;
    Ok(Menu { ajuda, itens })
}

fn alinhar(l: &mut Leitor) {
    l.voltar_para(l.posicao().next_multiple_of(4));
}

/// `invertido`: o menu de cima já corre da direita para a esquerda, e este herda.
fn lista(
    l: &mut Leitor,
    estendido: bool,
    nivel: usize,
    mut invertido: bool,
) -> Result<Vec<Item>, Erro> {
    if nivel == PROFUNDIDADE_MAXIMA {
        return Err(l.erro("menu fundo demais"));
    }
    let mut itens: Vec<Item> = Vec::new();
    let mut tem_padrao = false;
    loop {
        let (mut item, abre, ultimo) = if estendido {
            item_estendido(l)?
        } else {
            item_comum(l)?
        };
        if estendido && item.estado & PADRAO != 0 && std::mem::replace(&mut tem_padrao, true) {
            return Err(l.erro("menu com dois itens padrão"));
        }
        // No modelo comum, inverter um item só alcança o submenu dele. No estendido, vira o menu
        // todo, que encosta à direita desse item em diante.
        let inverte = invertido || item.tipo & TIPO_DIREITA_PARA_ESQUERDA != 0;
        if inverte {
            item.tipo |= TIPO_DIREITA_PARA_ESQUERDA | TIPO_ENCOSTADO_A_DIREITA;
        }
        invertido |= inverte && estendido;
        if abre {
            let ajuda = if estendido {
                alinhar(l);
                l.u32()?
            } else {
                0
            };
            let itens = lista(l, estendido, nivel + 1, inverte)?;
            item.submenu = Some(Menu { ajuda, itens });
        }
        itens.push(item);
        if ultimo {
            break;
        }
    }
    if invertido {
        for i in &mut itens {
            i.tipo |= TIPO_DIREITA_PARA_ESQUERDA;
        }
    }
    Ok(itens)
}

/// Monta o item com tipo e estado como o Windows os mostra depois de criar o menu.
///
/// Item sem texto vira separador e perde o tipo que tinha, menos os bits de `conserva`.
fn montar(mut tipo: u32, mut estado: u32, numero: u32, texto: Vec<u16>, conserva: u32) -> Item {
    if tipo & TIPO_IMAGEM != 0 {
        tipo = tipo & !TIPO_IMAGEM | TIPO_ENCOSTADO_A_DIREITA;
    }
    if texto.is_empty() && tipo & (TIPO_SEPARADOR | TIPO_DESENHO_PROPRIO) == 0 {
        tipo = TIPO_SEPARADOR | tipo & conserva;
    }
    if tipo & TIPO_SEPARADOR != 0 {
        estado |= DESLIGADO;
    }
    Item {
        tipo,
        estado,
        numero,
        texto,
        submenu: None,
    }
}

/// O item, se ele abre um submenu e se é o último da lista.
fn item_comum(l: &mut Leitor) -> Result<(Item, bool, bool), Erro> {
    let opcoes = l.u16()?;
    let abre = opcoes & ABRE_SUBMENU != 0;
    let numero = if abre { 0 } else { l.u16()?.into() };
    let texto = texto_ate_zero(l)?;
    let bits = u32::from(opcoes);
    let item = montar(
        bits & OPCOES_DE_TIPO,
        bits & OPCOES_DE_ESTADO,
        numero,
        texto,
        0,
    );
    Ok((item, abre, opcoes & ULTIMO != 0))
}

fn item_estendido(l: &mut Leitor) -> Result<(Item, bool, bool), Erro> {
    alinhar(l);
    let (tipo, estado, numero) = (l.u32()?, l.u32()?, l.u32()?);
    if tipo & !TIPOS_ACEITOS != 0 || estado & !ESTADOS_ACEITOS != 0 {
        return Err(l.erro("tipo ou estado de item desconhecido"));
    }
    let opcoes = l.u16()?;
    if opcoes & !(ULTIMO | ESTENDIDO_SUBMENU) != 0 {
        return Err(l.erro("opções de item desconhecidas"));
    }
    let texto = texto_ate_zero(l)?;
    Ok((
        montar(tipo, estado, numero, texto, TIPO_DIREITA_PARA_ESQUERDA),
        opcoes & ESTENDIDO_SUBMENU != 0,
        opcoes & ULTIMO != 0,
    ))
}
