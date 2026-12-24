//! Destino pela lista de IDs. O conteúdo de cada item não tem documento público, fora um exemplo:
//! as regras daqui vêm de experimentos (F01, E5).

use super::{juntar, texto_ate_zero, utf16};

/// Identificadores públicos de pastas, na ordem em que aparecem no arquivo.
const ESTE_COMPUTADOR: [u8; 16] = [
    0xE0, 0x4F, 0xD0, 0x20, 0xEA, 0x3A, 0x69, 0x10, 0xA2, 0xD8, 8, 0, 0x2B, 0x30, 0x30, 0x9D,
];
const REDE: [u8; 16] = [
    0x0D, 0x1A, 0x2C, 0xF0, 0x21, 0xBE, 0x50, 0x43, 0x88, 0xB0, 0x73, 0x67, 0xFC, 0x96, 0xEF, 0x3C,
];
/// Pasta do usuário: só aceita itens emprestados.
const PERFIL: [u8; 16] = [
    0x47, 0x1A, 0x03, 0x59, 0x72, 0x3F, 0xA7, 0x44, 0x89, 0xC5, 0x55, 0x95, 0xFE, 0x6B, 0x30, 0xEE,
];
/// Os dois identificadores que acompanham um item de arquivo dentro de outra pasta.
const EMPRESTADO: [u8; 32] = [
    0x74, 0x1A, 0x59, 0x5E, 0x96, 0xDF, 0xD3, 0x48, 0x8D, 0x67, 0x17, 0x33, 0xBC, 0xEE, 0x28, 0xBA,
    0xC5, 0xCD, 0xFA, 0xDF, 0x9F, 0x67, 0x56, 0x41, 0x89, 0x47, 0xC5, 0xC7, 0x6B, 0xC0, 0xB6, 0x7F,
];
/// Bloco com o nome longo, em UTF-16.
const NOME_LONGO: u32 = 0xBEEF_0004;

/// De onde parte o caminho de uma lista.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Raiz {
    /// O caminho já é completo: começa por unidade ou por servidor.
    Nenhuma,
    AreaDeTrabalho,
    /// A área de trabalho de todos os usuários.
    AreaDeTrabalhoComum,
    /// Pasta conhecida pelo identificador, na ordem de bytes do arquivo.
    Pasta([u8; 16]),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DestinoIds {
    pub raiz: Raiz,
    /// Vazio quando o destino é a própria raiz.
    pub caminho: String,
}

impl DestinoIds {
    pub(super) fn completo(&self, pasta: impl Fn(&Raiz) -> Option<String>) -> Option<String> {
        if self.raiz == Raiz::Nenhuma {
            return Some(self.caminho.clone());
        }
        Some(juntar(&pasta(&self.raiz)?, &self.caminho))
    }
}

/// O que veio antes decide o que pode vir depois.
#[derive(Clone, Copy, PartialEq)]
enum Lugar {
    Computador,
    Rede,
    Servidor,
    Perfil,
    Pasta,
    Arquivo,
}

pub(super) fn ler(lista: &[u8], ansi: &impl Fn(&[u8]) -> String) -> Option<DestinoIds> {
    let mut destino = DestinoIds {
        raiz: Raiz::AreaDeTrabalho,
        caminho: String::new(),
    };
    let (mut anterior, mut lugar) = (Lugar::Pasta, Lugar::Pasta);
    let mut resto = lista;
    let (mut primeiro, mut conferir, mut recusar) = (true, false, false);
    while let Some(tamanho) = u16_em(resto, 0).filter(|t| *t != 0) {
        let item = resto.get(..tamanho).filter(|i| i.len() > 2)?;
        resto = &resto[tamanho..];
        let tipo = item[2];
        anterior = lugar;
        lugar = match (lugar, tipo) {
            (_, 0x1F) if primeiro => {
                let guid = item.get(4..20)?.try_into().ok()?;
                destino.raiz = Raiz::Pasta(guid);
                match guid {
                    ESTE_COMPUTADOR => Lugar::Computador,
                    REDE => Lugar::Rede,
                    PERFIL => Lugar::Perfil,
                    _ => Lugar::Pasta,
                }
            }
            (Lugar::Computador, _) if tipo & 0x70 == 0x20 && !matches!(tipo, 0x21 | 0x2E) => {
                let nome = texto_ate_zero(item.get(..25)?, 3, 1).ok()?;
                if !(1..=3).contains(&nome.len()) {
                    return None;
                }
                destino.raiz = Raiz::Nenhuma;
                destino.caminho = ansi(nome);
                Lugar::Pasta
            }
            // O servidor só repete o que o item da pasta compartilhada diz.
            (Lugar::Rede, _) if item.get(6..10)? == [0xBB, 0xAF, 0x93, 0x3B] => Lugar::Servidor,
            (Lugar::Servidor, _) if tipo & 0x70 == 0x40 && !matches!(tipo, 0x47 | 0x4E) => {
                destino.raiz = Raiz::Nenhuma;
                // Sem as barras, o servidor viria das propriedades do item anterior, que não são lidas.
                destino.caminho = compartilhamento(item, ansi).filter(|c| c.starts_with("\\\\"))?;
                Lugar::Pasta
            }
            (Lugar::Pasta | Lugar::Arquivo, _) | (Lugar::Perfil, 0x74) => {
                let nome = arquivo(item, ansi)?;
                if recusar {
                    return None;
                }
                // Numa lista que parte da área de trabalho, o Windows confere cada pasta até passar
                // por um item com o bit 0x80.
                conferir |= primeiro && destino.raiz == Raiz::AreaDeTrabalho;
                recusar = conferir && (tipo != 0x74 && e_arquivo(tipo) || !nome_valido(&nome));
                conferir &= tipo & 0x80 == 0;
                if primeiro && tipo != 0x74 && tipo & 8 != 0 {
                    destino.raiz = Raiz::AreaDeTrabalhoComum;
                }
                destino.caminho = juntar(&destino.caminho, &nome);
                match tipo {
                    // Só o item emprestado é recusado aqui mesmo longe do fim da lista.
                    0x74 if !resto.starts_with(&[0, 0]) => {
                        let tipo = *interno(item)?.get(2)?;
                        if tipo & 0x30 != 0x30 || e_arquivo(tipo) {
                            return None;
                        }
                        Lugar::Pasta
                    }
                    0x74 => Lugar::Pasta,
                    _ if e_arquivo(tipo) => Lugar::Arquivo,
                    _ => Lugar::Pasta,
                }
            }
            _ => return None,
        };
        primeiro = false;
    }
    // Servidor sozinho não é caminho, e o último item precisa estar numa pasta. Mais acima, um
    // arquivo no lugar de pasta costuma passar.
    (lugar != Lugar::Servidor && anterior != Lugar::Arquivo).then_some(destino)
}

/// `\\servidor\pasta`. As opções dizem se há descrição (0x80), comentário (0x40) e cópias em
/// UTF-16 de todos os textos (0x10).
fn compartilhamento(item: &[u8], ansi: &impl Fn(&[u8]) -> String) -> Option<String> {
    // Os textos precisam terminar antes dos 2 últimos bytes.
    let item = &item[..item.len() - 2];
    let opcoes = *item.get(4)?;
    let estreito = texto_ate_zero(item, 5, 1).ok()?;
    let extras = [0x80, 0x40].iter().filter(|o| opcoes & **o != 0).count();
    let mut posicao = 5 + estreito.len() + 1;
    for _ in 0..extras {
        posicao += texto_ate_zero(item, posicao, 1).ok()?.len() + 1;
    }
    if opcoes & 0x10 == 0 {
        return Some(ansi(estreito));
    }
    let largo = texto_ate_zero(item, posicao, 2).ok()?;
    posicao += largo.len() + 2;
    // As outras cópias não são usadas, mas precisam ter fim.
    for _ in 0..extras {
        posicao += texto_ate_zero(item, posicao, 2).ok()?.len() + 2;
    }
    Some(utf16(largo))
}

fn e_arquivo(tipo: u8) -> bool {
    tipo & 2 != 0 || tipo & 7 == 4
}

/// Se uma pasta com este nome pode ter algo dentro, numa lista que parte da área de trabalho.
fn nome_valido(nome: &str) -> bool {
    !matches!(nome, "." | "..") && !nome.contains(|c| c < ' ' || "\"*/<>?|".contains(c))
}

/// O item emprestado guarda outro item dentro, com um zero no fim, seguido dos identificadores.
fn interno(item: &[u8]) -> Option<&[u8]> {
    let fim = 10 + u16_em(item, 10)?;
    let certo = item.get(6..10)? == b"CFSF"
        && 6 + u16_em(item, 4)? == fim + 2
        && u16_em(item, fim)? == 0
        && item.get(fim + 2..fim + 34)? == EMPRESTADO;
    item.get(10..fim).filter(|_| certo)
}

/// Nome de um item de arquivo ou pasta: o longo, se houver, ou o curto.
fn arquivo(item: &[u8], ansi: &impl Fn(&[u8]) -> String) -> Option<String> {
    let tipo = item[2];
    let (tipo, curto) = if tipo == 0x74 {
        let interno = interno(item)?;
        (*interno.get(2)?, interno.get(14..)?)
    } else if tipo & 0x70 == 0x30 {
        (tipo, item.get(14..)?)
    } else {
        return None;
    };
    nome_longo(item).or_else(|| {
        Some(if tipo & 4 != 0 {
            utf16(texto_ate_zero(curto, 0, 2).ok()?)
        } else {
            ansi(texto_ate_zero(curto, 0, 1).ok()?)
        })
    })
}

/// Procura o nome longo nos blocos do fim do item. Os 2 últimos bytes dizem onde eles começam.
fn nome_longo(item: &[u8]) -> Option<String> {
    let mut resto = item.get(u16_em(item, item.len() - 2)?..)?;
    loop {
        let tamanho = u16_em(resto, 0).filter(|t| *t >= 8)?;
        let bloco = resto.get(..tamanho)?;
        let assinatura = u32::from_le_bytes(*bloco[4..].first_chunk()?);
        let versao = u16_em(bloco, 2)?;
        if assinatura == NOME_LONGO && versao >= 3 {
            let onde = u16_em(bloco, 16)?;
            let minimo = if versao < 7 { 0x14 } else { 0x26 };
            // Há posições de outros textos, opcionais. Se uma não serve, o bloco inteiro não vale.
            let outras: &[usize] = if versao < 7 { &[18] } else { &[18, 36] };
            for outra in outras {
                match u16_em(bloco, *outra)? {
                    0 => {}
                    p if p < minimo => return None,
                    p => drop(texto_ate_zero(bloco, p, 2).ok()?),
                }
            }
            if onde != 0 && onde < minimo {
                return None;
            }
            let nome = texto_ate_zero(bloco, onde, 2).ok()?;
            return Some(utf16(nome));
        }
        // Blocos de outros tipos são saltados, desde que a assinatura seja da mesma família.
        if assinatura >> 16 != NOME_LONGO >> 16 {
            return None;
        }
        resto = &resto[tamanho..];
    }
}

fn u16_em(b: &[u8], posicao: usize) -> Option<usize> {
    let par = b.get(posicao..)?.first_chunk()?;
    Some(u16::from_le_bytes(*par).into())
}
