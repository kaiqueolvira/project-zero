//! Lugares do mundo e os nomes de língua mais antigos. Requisitos em `specs/A06/SPEC.md`.
//!
//! A tabela sai de `ferramentas/lugares.py`. Todos os números são do menor para o maior byte, e cada lista começa com a
//! quantidade em dois bytes: textos; lugares em ordem (número, tipo e um texto por dado); línguas em ordem (código e o
//! nome em português e em inglês).

use super::idiomas::Tela;
use super::Tabela;
use std::sync::OnceLock;

/// Dados de um lugar.
pub const NUMERO: u32 = 1;
/// O nome do idioma pedido com a sigla do lugar.
pub const IDIOMA_COM_LUGAR: u32 = 6;
/// O código do idioma pedido.
pub const CODIGO_DO_IDIOMA: u32 = 7;
/// O Windows nunca respondeu nada a estes dois.
pub const FUSOS: u32 = 10;
pub const LINGUAS_OFICIAIS: u32 = 11;
pub const PAI: u32 = 13;
pub const NOME: u32 = 17;
pub const NUMERO_POR_NOME: u32 = 18;
const SIGLA: u32 = 4;
const NOME_COMUM: u32 = 8;
const NOME_OFICIAL: u32 = 9;
/// Os que a tabela guarda, na ordem dela; depois vêm os dois nomes, em português e em inglês.
const FIXOS: [u32; 10] = [2, 3, SIGLA, 5, 12, PAI, 14, 15, 16, NOME];
const MUNDO: u32 = 39070;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tipo {
    Nacao,
    Regiao,
    /// Vale, mas não aparece nas listas.
    Escondido,
}

pub struct Lugar {
    pub numero: u32,
    pub tipo: Tipo,
    dados: [u16; 14],
}

struct Lugares {
    textos: Vec<&'static [u8]>,
    lugares: Vec<Lugar>,
    linguas: Vec<(u16, [u16; 2])>,
}

fn tabela() -> &'static Lugares {
    static TABELA: OnceLock<Lugares> = OnceLock::new();
    TABELA.get_or_init(|| {
        let t = &mut Tabela(include_bytes!("lugares.bin"));
        Lugares {
            textos: t.lista(|t| {
                let n = usize::from(t.u16());
                t.pegar(n * 2)
            }),
            lugares: t.lista(|t| Lugar {
                numero: t.u32(),
                tipo: match t.u8() {
                    0 => Tipo::Nacao,
                    1 => Tipo::Regiao,
                    _ => Tipo::Escondido,
                },
                dados: std::array::from_fn(|_| t.u16()),
            }),
            linguas: t.lista(|t| (t.u16(), [t.u16(), t.u16()])),
        }
    })
}

fn texto(i: u16) -> Vec<u16> {
    let (pares, _) = tabela().textos[usize::from(i)].as_chunks();
    pares.iter().map(|p| u16::from_le_bytes(*p)).collect()
}

/// Os que aparecem nas listas, por número.
pub fn listados() -> impl Iterator<Item = &'static Lugar> {
    let todos = tabela().lugares.iter();
    todos.filter(|l| l.tipo != Tipo::Escondido)
}

pub fn do_numero(numero: u32) -> Option<&'static Lugar> {
    let lugares = &tabela().lugares;
    let i = lugares.binary_search_by_key(&numero, |l| l.numero).ok()?;
    Some(&lugares[i])
}

/// O lugar de um nome: sigla de duas letras ou número de três algarismos. Um nome repetido é do último, e `XX`, do
/// mundo.
pub fn do_nome(nome: &str) -> Option<&'static Lugar> {
    let nome = nome.to_ascii_uppercase();
    if nome == "XX" {
        return do_numero(MUNDO);
    }
    tabela().lugares.iter().rev().find(|l| l.nome() == nome)
}

/// Os nomes das listas, em ordem.
pub fn nomes(serve: impl Fn(Tipo) -> bool) -> Vec<String> {
    let mut nomes: Vec<String> = listados()
        .filter(|l| serve(l.tipo))
        .map(Lugar::nome)
        .collect();
    if serve(Tipo::Regiao) {
        nomes.push("XX".into());
    }
    nomes.sort();
    nomes.dedup();
    nomes
}

impl Lugar {
    fn nome(&self) -> String {
        let nome = self.dado(NOME, Tela::Ingles).unwrap_or_default();
        String::from_utf16_lossy(&nome)
    }

    /// Medido: a Ilha Christmas é filha de duas partes.
    pub fn e_filho_de(&self, pai: u32) -> bool {
        const CHRISTMAS: u32 = 309;
        const AUSTRALIA: u32 = 12;
        self.pai() == pai || self.numero == CHRISTMAS && pai == AUSTRALIA
    }

    fn pai(&self) -> u32 {
        let pai = self.dado(PAI, Tela::Ingles).unwrap_or_default();
        String::from_utf16_lossy(&pai).parse().unwrap_or(MUNDO)
    }

    /// O nome do lugar em que este está.
    pub fn nome_do_pai(&self) -> Option<Vec<u16>> {
        do_numero(self.pai())?.dado(NOME, Tela::Ingles)
    }

    /// Um dado que não depende do idioma pedido. Os dois nomes saem na língua da tela.
    pub fn dado(&self, tipo: u32, tela: Tela) -> Option<Vec<u16>> {
        let coluna = match tipo {
            NUMERO | NUMERO_POR_NOME => {
                return Some(self.numero.to_string().encode_utf16().collect())
            }
            NOME_COMUM | NOME_OFICIAL => {
                let ingles = usize::from(tela == Tela::Ingles) * 2;
                FIXOS.len() + ingles + usize::from(tipo == NOME_OFICIAL)
            }
            _ => FIXOS.iter().position(|t| *t == tipo)?,
        };
        Some(texto(self.dados[coluna]))
    }
}

/// O nome de uma língua como as informações de versão o escrevem. Código desconhecido é a língua neutra.
pub fn lingua(codigo: u16, tela: Tela) -> Vec<u16> {
    let linguas = &tabela().linguas;
    let i = linguas.binary_search_by_key(&codigo, |l| l.0);
    let (_, [portugues, ingles]) = linguas[i.unwrap_or(0)];
    texto(if tela == Tela::Portugues {
        portugues
    } else {
        ingles
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn dados() {
        let dado = |l: &Lugar, t, tela| String::from_utf16(&l.dado(t, tela).unwrap()).unwrap();
        let brasil = do_nome("br").unwrap();
        assert_eq!(brasil.numero, 32);
        assert_eq!(dado(brasil, 5, Tela::Ingles), "BRA");
        assert_eq!(dado(brasil, 8, Tela::Portugues), "Brasil");
        assert_eq!(dado(brasil, 8, Tela::Ingles), "Brazil");
        assert_eq!(brasil.nome_do_pai().unwrap(), [0x30, 0x30, 0x35]);
        assert_eq!(do_nome("SJ").unwrap().numero, 220);
        assert_eq!(do_nome("xx").unwrap().numero, MUNDO);
        assert!(do_nome("ZZ").is_none() && do_numero(1).is_none());
        assert_eq!(nomes(|_| true).len(), listados().count());
        let lingua = |c| String::from_utf16(&lingua(c, Tela::Ingles)).unwrap();
        assert_eq!(lingua(9), "English");
        assert_eq!(lingua(0x9999), lingua(0));
    }
}
