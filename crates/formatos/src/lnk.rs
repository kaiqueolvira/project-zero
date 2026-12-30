//! F01: leitura de atalhos `.lnk`. Requisitos em `specs/F01/SPEC.md`.

use crate::leitor::{Erro, Leitor};

mod ids;
pub use ids::{DestinoIds, Raiz};

const TAMANHO_CABECALHO: u32 = 0x4C;
/// 00021401-0000-0000-C000-000000000046 na ordem em que aparece no arquivo.
const IDENTIFICADOR: [u8; 16] = [1, 0x14, 2, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46];

const TEM_LISTA_IDS: u32 = 1 << 0;
const TEM_LOCAL: u32 = 1 << 1;
const TEM_NOME: u32 = 1 << 2;
const TEM_RELATIVO: u32 = 1 << 3;
const TEM_PASTA: u32 = 1 << 4;
const TEM_ARGUMENTOS: u32 = 1 << 5;
const TEM_ICONE: u32 = 1 << 6;
const TEXTO_UTF16: u32 = 1 << 7;
const IGNORAR_LOCAL: u32 = 1 << 8;
const TEM_AMBIENTE: u32 = 1 << 9;

const BLOCO_AMBIENTE: u32 = 0xA000_0001;
/// Texto na página da máquina, com 260 bytes, e depois em UTF-16, com 260 letras.
const TAMANHO_AMBIENTE: usize = 260 + 520;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Janela {
    Normal,
    Maximizada,
    Minimizada,
}

/// Bloco extra preservado sem interpretação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlocoExtra {
    pub assinatura: u32,
    pub dados: Vec<u8>,
}

/// Destino numa pasta compartilhada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rede {
    /// `\\\\servidor\\pasta`.
    pub compartilhamento: String,
    /// Letra a que a pasta estava ligada, como `Z:`.
    pub unidade: Option<String>,
    /// Número do provedor de rede, se o arquivo informa.
    pub provedor: Option<u32>,
    /// Caminho completo.
    pub destino: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Atalho {
    pub opcoes: u32,
    pub atributos: u32,
    /// Datas em FILETIME: intervalos de 100 ns desde 1601, em UTC. Zero = ausente.
    pub criacao: u64,
    pub acesso: u64,
    pub escrita: u64,
    /// Só os 32 bits baixos do tamanho do destino.
    pub tamanho_destino: u32,
    pub indice_icone: i32,
    pub janela: Janela,
    /// Byte baixo: tecla. Byte alto: 1 Shift, 2 Ctrl, 4 Alt.
    pub tecla: u16,
    pub lista_ids: Option<Vec<u8>>,
    /// Destino que a lista de IDs descreve. `None` se ela falta ou tem item desconhecido.
    pub destino_ids: Option<DestinoIds>,
    /// Destino em unidade local. `None` para destino de rede ou virtual.
    pub destino_local: Option<String>,
    pub destino_rede: Option<Rede>,
    /// Destino com variáveis de ambiente, como `%windir%\\notepad.exe`, ou fora do alcance da lista.
    pub destino_ambiente: Option<String>,
    pub nome: Option<String>,
    pub caminho_relativo: Option<String>,
    pub pasta_trabalho: Option<String>,
    pub argumentos: Option<String>,
    pub local_icone: Option<String>,
    pub extras: Vec<BlocoExtra>,
}

impl Atalho {
    /// Destino como o Windows o informa ao abrir o arquivo: o texto com variáveis, se houver, ou a
    /// lista de IDs. `pasta` diz onde fica nesta máquina a pasta de onde a lista parte.
    ///
    /// Destino local e de rede ficam de fora: servem para achar um destino que mudou de lugar.
    pub fn destino(&self, pasta: impl Fn(&Raiz) -> Option<String>) -> Option<String> {
        if let Some(d) = &self.destino_ambiente {
            return Some(d.clone()).filter(|d| !d.is_empty());
        }
        self.destino_ids.as_ref()?.completo(pasta)
    }
}

/// Lê um atalho. `ansi` converte textos antigos, gravados na página de código
/// da máquina de origem, que o arquivo não informa.
pub fn ler(dados: &[u8], ansi: impl Fn(&[u8]) -> String) -> Result<Atalho, Erro> {
    let mut l = Leitor::em(dados, 0);
    if l.u32()? != TAMANHO_CABECALHO {
        return Err(Erro {
            posicao: 0,
            motivo: "tamanho de cabeçalho inválido",
        });
    }
    if l.bytes(16)? != IDENTIFICADOR {
        return Err(Erro {
            posicao: 4,
            motivo: "não é um atalho",
        });
    }
    let opcoes = l.u32()?;
    let tem = |bit| opcoes & bit != 0;
    let atributos = l.u32()?;
    let criacao = l.u64()?;
    let acesso = l.u64()?;
    let escrita = l.u64()?;
    let tamanho_destino = l.u32()?;
    let indice_icone = l.u32()? as i32;
    let janela = match l.u32()? {
        3 => Janela::Maximizada,
        7 => Janela::Minimizada,
        _ => Janela::Normal,
    };
    let tecla = l.u16()?;
    l.bytes(10)?;

    let lista_ids = if tem(TEM_LISTA_IDS) {
        let tamanho = l.u16()?;
        Some(l.bytes(tamanho.into())?.to_vec())
    } else {
        None
    };

    let destino_ids = lista_ids.as_deref().and_then(|b| ids::ler(b, &ansi));

    let (mut destino_local, mut destino_rede) = (None, None);
    if tem(TEM_LOCAL) {
        let bloco = bloco_com_tamanho(&mut l)?;
        if !tem(IGNORAR_LOCAL) {
            (destino_local, destino_rede) = ler_local(bloco, &ansi)?;
        }
    }

    let mut texto = |bit| -> Result<Option<String>, Erro> {
        if !tem(bit) {
            return Ok(None);
        }
        let caracteres = usize::from(l.u16()?);
        Ok(Some(if tem(TEXTO_UTF16) {
            utf16(l.bytes(caracteres * 2)?)
        } else {
            ansi(l.bytes(caracteres)?)
        }))
    };
    let nome = texto(TEM_NOME)?;
    let caminho_relativo = texto(TEM_RELATIVO)?;
    let pasta_trabalho = texto(TEM_PASTA)?;
    let argumentos = texto(TEM_ARGUMENTOS)?;
    let local_icone = texto(TEM_ICONE)?;

    let mut extras = Vec::new();
    // Alguns arquivos terminam sem o bloco final; o fim dos dados também encerra.
    while !l.acabou() {
        let tamanho = l.u32()?;
        if tamanho < 4 {
            break;
        }
        if tamanho < 8 {
            return Err(l.erro("bloco extra sem assinatura"));
        }
        let assinatura = l.u32()?;
        let dados = l.bytes(tamanho as usize - 8)?.to_vec();
        extras.push(BlocoExtra { assinatura, dados });
    }

    let destino_ambiente = extras
        .iter()
        .find(|e| e.assinatura == BLOCO_AMBIENTE)
        .filter(|e| tem(TEM_AMBIENTE) && e.dados.len() == TAMANHO_AMBIENTE)
        .map(|e| {
            let texto = utf16(&e.dados[260..]);
            texto.split('\0').next().unwrap_or_default().to_owned()
        });

    Ok(Atalho {
        opcoes,
        atributos,
        criacao,
        acesso,
        escrita,
        tamanho_destino,
        indice_icone,
        janela,
        tecla,
        lista_ids,
        destino_ids,
        destino_local,
        destino_rede,
        destino_ambiente,
        nome,
        caminho_relativo,
        pasta_trabalho,
        argumentos,
        local_icone,
        extras,
    })
}

/// Bloco cujo tamanho inicial de 4 bytes conta a si mesmo. Devolve o bloco inteiro.
fn bloco_com_tamanho<'a>(l: &mut Leitor<'a>) -> Result<&'a [u8], Erro> {
    let inicio = l.posicao();
    let tamanho = l.u32()? as usize;
    if tamanho < 4 {
        return Err(Erro {
            posicao: inicio,
            motivo: "tamanho de bloco inválido",
        });
    }
    l.voltar_para(inicio);
    l.bytes(tamanho)
}

/// Texto na página da máquina ou, se a posição larga não é zero, em UTF-16.
fn texto_em(
    bloco: &[u8],
    larga: usize,
    estreita: usize,
    ansi: &impl Fn(&[u8]) -> String,
) -> Result<String, Erro> {
    if larga != 0 {
        texto_ate_zero(bloco, larga, 2).map(utf16)
    } else {
        texto_ate_zero(bloco, estreita, 1).map(ansi)
    }
}

/// Junta com exatamente uma barra, como o Windows ao procurar o destino.
fn juntar(base: &str, resto: &str) -> String {
    let resto = resto.strip_prefix('\\').unwrap_or(resto);
    if resto.is_empty() || base.is_empty() || base.ends_with('\\') {
        format!("{base}{resto}")
    } else {
        format!("{base}\\{resto}")
    }
}

/// Extrai os caminhos local e de rede. Posições são relativas ao início do bloco.
fn ler_local(
    bloco: &[u8],
    ansi: &impl Fn(&[u8]) -> String,
) -> Result<(Option<String>, Option<Rede>), Erro> {
    let mut l = Leitor::em(bloco, 4);
    let cabecalho = l.u32()?;
    let opcoes = l.u32()?;
    let _volume = l.u32()?;
    let base = l.u32()? as usize;
    let rede = l.u32()? as usize;
    let sufixo = l.u32()? as usize;
    let (base16, sufixo16) = if cabecalho >= 0x24 {
        (l.u32()? as usize, l.u32()? as usize)
    } else {
        (0, 0)
    };
    if opcoes & 3 == 0 {
        return Ok((None, None));
    }
    let sufixo = texto_em(bloco, sufixo16, sufixo, ansi)?;
    let local = if opcoes & 1 != 0 {
        Some(juntar(&texto_em(bloco, base16, base, ansi)?, &sufixo))
    } else {
        None
    };
    let rede = if opcoes & 2 != 0 {
        Some(ler_rede(bloco, rede, &sufixo, ansi)?)
    } else {
        None
    };
    Ok((local, rede))
}

fn ler_rede(
    bloco: &[u8],
    inicio: usize,
    sufixo: &str,
    ansi: &impl Fn(&[u8]) -> String,
) -> Result<Rede, Erro> {
    let mut l = Leitor::em(bloco, inicio);
    let parte = bloco_com_tamanho(&mut l)?;
    let mut l = Leitor::em(parte, 4);
    let opcoes = l.u32()?;
    let nome = l.u32()? as usize;
    let unidade = l.u32()? as usize;
    let provedor = l.u32()?;
    // As posições dos textos em UTF-16 só existem se o primeiro texto começa depois delas.
    let (nome16, unidade16) = if nome > 0x14 {
        (l.u32()? as usize, l.u32()? as usize)
    } else {
        (0, 0)
    };
    let compartilhamento = texto_em(parte, nome16, nome, ansi)?;
    Ok(Rede {
        unidade: if opcoes & 1 != 0 {
            Some(texto_em(parte, unidade16, unidade, ansi)?)
        } else {
            None
        },
        provedor: (opcoes & 2 != 0).then_some(provedor),
        destino: juntar(&compartilhamento, sufixo),
        compartilhamento,
    })
}

fn texto_ate_zero(bloco: &[u8], inicio: usize, largura: usize) -> Result<&[u8], Erro> {
    let erro = Erro {
        posicao: inicio,
        motivo: "texto inválido no bloco de local",
    };
    let resto = bloco.get(inicio..).ok_or(erro.clone())?;
    let unidades = resto
        .chunks_exact(largura)
        .position(|u| u.iter().all(|b| *b == 0))
        .ok_or(erro)?;
    Ok(&resto[..unidades * largura])
}

fn utf16(bytes: &[u8]) -> String {
    let (pares, _) = bytes.as_chunks::<2>();
    let unidades: Vec<u16> = pares.iter().map(|b| u16::from_le_bytes(*b)).collect();
    String::from_utf16_lossy(&unidades)
}
