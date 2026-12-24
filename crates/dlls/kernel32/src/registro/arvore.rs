//! O registro em memória: chaves, valores e as mudanças que se podem fazer neles.
//!
//! Toda alteração é uma `Mudanca`, que também se escreve em bytes. Aplicadas na mesma ordem sobre
//! a mesma base, dão a mesma árvore, com os mesmos números de chave, em qualquer processo.

use basculante_formatos::hive::{gravar, Chave, Hive, Nova, Valor as ValorGravado};
use basculante_formatos::maiusculas::maiuscula;
use basculante_formatos::Erro;

pub type Nome = Vec<u16>;

pub fn alto(nome: &[u16]) -> Nome {
    nome.iter().map(|u| maiuscula(*u)).collect()
}

pub struct Valor {
    pub nome: Nome,
    pub tipo: u32,
    pub dados: Vec<u8>,
}

/// Filhas de um tipo, em ordem de nome maiúsculo.
type Lista = Vec<(Nome, u32)>;

#[derive(Default)]
pub struct No {
    pub nome: Nome,
    pub classe: Nome,
    pub modificada: u64,
    pub volatil: bool,
    pub ligacao: bool,
    pub apagado: bool,
    /// O próprio número, na raiz.
    pub mae: u32,
    fixas: Lista,
    volateis: Lista,
    pub valores: Vec<Valor>,
    /// Maiores tamanhos vistos: nome e classe de filha, nome de valor e dado. Só voltam a zero
    /// quando não resta nenhum.
    pub maiores: [u32; 4],
}

impl No {
    /// As que somem ao desligar vêm depois.
    pub fn filhas(&self) -> impl Iterator<Item = u32> + '_ {
        self.fixas.iter().chain(&self.volateis).map(|(_, n)| *n)
    }

    pub fn quantas(&self) -> usize {
        self.fixas.len() + self.volateis.len()
    }

    pub fn filha(&self, nome: &[u16]) -> Option<u32> {
        let alto = alto(nome);
        let em = |l: &Lista| Some(l[l.binary_search_by(|(n, _)| n.cmp(&alto)).ok()?].1);
        em(&self.fixas).or_else(|| em(&self.volateis))
    }

    pub fn valor(&self, nome: &[u16]) -> Option<&Valor> {
        self.valores.get(self.posicao(nome)?)
    }

    fn posicao(&self, nome: &[u16]) -> Option<usize> {
        let igual = |a: &[u16]| {
            a.len() == nome.len()
                && a.iter()
                    .zip(nome)
                    .all(|(x, y)| maiuscula(*x) == maiuscula(*y))
        };
        self.valores.iter().position(|v| igual(&v.nome))
    }

    fn maior(&mut self, qual: usize, n: usize) {
        self.maiores[qual] = self.maiores[qual].max(n as u32);
    }
}

pub enum Mudanca {
    Criar {
        mae: u32,
        nome: Nome,
        classe: Nome,
        volatil: bool,
        ligacao: bool,
    },
    Gravar {
        no: u32,
        nome: Nome,
        tipo: u32,
        dados: Vec<u8>,
    },
    Tirar {
        no: u32,
        nome: Nome,
    },
    /// A chave precisa estar sem filhas.
    Apagar {
        no: u32,
    },
    Renomear {
        no: u32,
        nome: Nome,
    },
}

pub struct Arvore {
    nos: Vec<No>,
    /// Descritor de segurança, um só para todas as chaves.
    seguranca: Vec<u8>,
}

pub const RAIZ: u32 = 0;
/// Níveis possíveis, contando os que ficam acima da raiz.
pub const FUNDO: usize = 512;

/// Descritor de segurança com acesso total para todos (S-1-1-0), que é também o dono.
#[rustfmt::skip]
const PARA_TODOS: [u8; 72] = [
    1, 0, 4, 0x80, 0x14, 0, 0, 0, 0x20, 0, 0, 0, 0, 0, 0, 0, 0x2c, 0, 0, 0,
    1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0,
    1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0,
    // Lista com uma permissão, que as chaves de dentro herdam.
    2, 0, 0x1c, 0, 1, 0, 0, 0,
    0, 2, 0x14, 0, 0x3f, 0, 0x0f, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0,
];

impl Arvore {
    pub fn nova() -> Self {
        Self {
            nos: vec![No::default()],
            seguranca: PARA_TODOS.to_vec(),
        }
    }

    pub fn ler(dados: &[u8]) -> Result<Self, Erro> {
        fn trazer(a: &mut Arvore, h: &Hive, c: &Chave, no: u32, nivel: usize) -> Result<(), Erro> {
            for v in h.valores(c)? {
                a.por_valor(no, v.nome, v.tipo, v.dados.into_owned());
            }
            if nivel < FUNDO {
                for f in h.filhas(c)? {
                    let nova = a.por_filha(no, f.nome.clone(), letras(&f.classe), false);
                    a.nos[nova as usize].modificada = f.modificada;
                    trazer(a, h, &f, nova, nivel + 1)?;
                }
            }
            Ok(())
        }
        let h = Hive::abrir(dados)?;
        let raiz = h.raiz()?;
        let mut a = Self::nova();
        a.seguranca = h.seguranca(&raiz)?.to_vec();
        a.nos[0].nome = raiz.nome.clone();
        a.nos[0].classe = letras(&raiz.classe);
        a.nos[0].modificada = raiz.modificada;
        trazer(&mut a, &h, &raiz, RAIZ, 0)?;
        Ok(a)
    }

    /// Sem as chaves que somem ao desligar.
    pub fn escrever(&self, agora: u64) -> Result<Vec<u8>, Erro> {
        const VERSAO: u32 = 5;
        gravar(&self.copia(RAIZ), &[&self.seguranca], VERSAO, agora)
    }

    fn copia(&self, no: u32) -> Nova<'_> {
        let n = &self[no];
        let valor = |v: &'_ Valor| ValorGravado {
            nome: v.nome.clone(),
            tipo: v.tipo,
            dados: v.dados.clone().into(),
        };
        Nova {
            nome: n.nome.clone(),
            modificada: n.modificada,
            classe: n.classe.iter().flat_map(|u| u.to_le_bytes()).collect(),
            seguranca: 0,
            valores: n.valores.iter().map(valor).collect(),
            filhas: n.fixas.iter().map(|(_, f)| self.copia(*f)).collect(),
        }
    }

    pub fn seguranca(&self) -> &[u8] {
        &self.seguranca
    }

    pub fn tem_volateis(&self) -> bool {
        self.nos.iter().any(|n| n.volatil && !n.apagado)
    }

    /// Quantas chaves há da raiz até esta.
    pub fn nivel(&self, mut no: u32) -> usize {
        let mut n = 0;
        while no != RAIZ {
            no = self[no].mae;
            n += 1;
        }
        n
    }

    pub fn contem(&self, de_fora: u32, mut no: u32) -> bool {
        while no != de_fora && no != RAIZ {
            no = self[no].mae;
        }
        no == de_fora
    }

    fn por_valor(&mut self, no: u32, nome: Nome, tipo: u32, dados: Vec<u8>) {
        let n = &mut self.nos[no as usize];
        n.maior(2, nome.len());
        n.maior(3, dados.len());
        match n.posicao(&nome) {
            Some(i) => (n.valores[i].tipo, n.valores[i].dados) = (tipo, dados),
            None => n.valores.push(Valor { nome, tipo, dados }),
        }
    }

    fn por_filha(&mut self, mae: u32, nome: Nome, classe: Nome, volatil: bool) -> u32 {
        let numero = self.nos.len() as u32;
        self.nos.push(No {
            nome,
            classe,
            volatil,
            mae,
            ..No::default()
        });
        self.pendurar(numero);
        numero
    }

    fn pendurar(&mut self, no: u32) {
        let n = &self[no];
        let (mae, volatil) = (n.mae, n.volatil);
        let (alto, tamanho, classe) = (alto(&n.nome), n.nome.len(), n.classe.len());
        let m = &mut self.nos[mae as usize];
        m.maior(0, tamanho);
        m.maior(1, classe);
        let lista = if volatil {
            &mut m.volateis
        } else {
            &mut m.fixas
        };
        let i = lista.partition_point(|(n, _)| *n < alto);
        lista.insert(i, (alto, no));
    }

    fn despendurar(&mut self, no: u32) {
        let mae = self[no].mae;
        let m = &mut self.nos[mae as usize];
        m.fixas.retain(|(_, n)| *n != no);
        m.volateis.retain(|(_, n)| *n != no);
        if m.quantas() == 0 {
            m.maiores[..2].fill(0);
        }
    }

    /// Falso, sem mexer em nada, se a mudança não couber nesta árvore. Isso só acontece com
    /// diário estragado: quem muda confere antes.
    pub fn aplicar(&mut self, m: Mudanca, agora: u64) -> bool {
        let (Mudanca::Criar { mae: no, .. }
        | Mudanca::Gravar { no, .. }
        | Mudanca::Tirar { no, .. }
        | Mudanca::Apagar { no }
        | Mudanca::Renomear { no, .. }) = m;
        if self.nos.get(no as usize).is_none_or(|n| n.apagado) {
            return false;
        }
        let mexida = match m {
            Mudanca::Criar {
                mae,
                nome,
                classe,
                volatil,
                ligacao,
            } => {
                if self[mae].filha(&nome).is_some() {
                    return false;
                }
                let nova = self.por_filha(mae, nome, classe, volatil);
                let n = &mut self.nos[nova as usize];
                (n.modificada, n.ligacao) = (agora, ligacao);
                mae
            }
            Mudanca::Gravar {
                no,
                nome,
                tipo,
                dados,
            } => {
                self.por_valor(no, nome, tipo, dados);
                no
            }
            Mudanca::Tirar { no, nome } => {
                let n = &mut self.nos[no as usize];
                let Some(i) = n.posicao(&nome) else {
                    return false;
                };
                n.valores.remove(i);
                if n.valores.is_empty() {
                    n.maiores[2..].fill(0);
                }
                no
            }
            Mudanca::Apagar { no } => {
                if no == RAIZ || self[no].quantas() > 0 {
                    return false;
                }
                self.despendurar(no);
                let n = &mut self.nos[no as usize];
                n.apagado = true;
                n.valores.clear();
                n.mae
            }
            Mudanca::Renomear { no, nome } => {
                if no == RAIZ || self[self[no].mae].filha(&nome).is_some() {
                    return false;
                }
                self.despendurar(no);
                self.nos[no as usize].nome = nome;
                self.pendurar(no);
                self.nos[no as usize].modificada = agora;
                self[no].mae
            }
        };
        self.nos[mexida as usize].modificada = agora;
        true
    }
}

impl std::ops::Index<u32> for Arvore {
    type Output = No;
    fn index(&self, no: u32) -> &No {
        &self.nos[no as usize]
    }
}

fn letras(bytes: &[u8]) -> Nome {
    let pares = bytes.as_chunks::<2>().0.iter();
    pares.map(|p| u16::from_le_bytes(*p)).collect()
}

// Mudanças em bytes: tamanho do resto, tipo, hora e os campos.

fn por(v: &mut Vec<u8>, bytes: &[u8]) {
    v.extend((bytes.len() as u32).to_le_bytes());
    v.extend(bytes);
}

fn por_nome(v: &mut Vec<u8>, nome: &[u16]) {
    let bytes: Vec<u8> = nome.iter().flat_map(|u| u.to_le_bytes()).collect();
    por(v, &bytes);
}

impl Mudanca {
    pub fn escrever(&self, agora: u64) -> Vec<u8> {
        let mut v = Vec::new();
        let mut comeco = |tipo: u8, no: u32| {
            v.push(tipo);
            v.extend(agora.to_le_bytes());
            v.extend(no.to_le_bytes());
        };
        match self {
            Self::Criar {
                mae,
                nome,
                classe,
                volatil,
                ligacao,
            } => {
                comeco(1, *mae);
                v.push(u8::from(*volatil) | u8::from(*ligacao) << 1);
                por_nome(&mut v, nome);
                por_nome(&mut v, classe);
            }
            Self::Gravar {
                no,
                nome,
                tipo,
                dados,
            } => {
                comeco(2, *no);
                v.extend(tipo.to_le_bytes());
                por_nome(&mut v, nome);
                por(&mut v, dados);
            }
            Self::Tirar { no, nome } => {
                comeco(3, *no);
                por_nome(&mut v, nome);
            }
            Self::Apagar { no } => comeco(4, *no),
            Self::Renomear { no, nome } => {
                comeco(5, *no);
                por_nome(&mut v, nome);
            }
        }
        let mut r = Vec::with_capacity(v.len() + 4);
        por(&mut r, &v);
        r
    }

    /// Lê a primeira mudança e a hora dela, e tira de `de` o que usou. `None` se estiver incompleta.
    pub fn ler(de: &mut &[u8]) -> Option<(Self, u64)> {
        fn tirar<'a>(de: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
            let (a, b) = de.split_at_checked(n)?;
            *de = b;
            Some(a)
        }
        fn u32(de: &mut &[u8]) -> Option<u32> {
            Some(u32::from_le_bytes(tirar(de, 4)?.try_into().ok()?))
        }
        fn bytes<'a>(de: &mut &'a [u8]) -> Option<&'a [u8]> {
            let n = u32(de)?;
            tirar(de, n as usize)
        }
        let mut resto = *de;
        let mut b = bytes(&mut resto)?;
        let b = &mut b;
        let tipo = tirar(b, 1)?[0];
        let agora = u64::from_le_bytes(tirar(b, 8)?.try_into().ok()?);
        let no = u32(b)?;
        let m = match tipo {
            1 => {
                let opcoes = tirar(b, 1)?[0];
                Self::Criar {
                    mae: no,
                    volatil: opcoes & 1 != 0,
                    ligacao: opcoes & 2 != 0,
                    nome: letras(bytes(b)?),
                    classe: letras(bytes(b)?),
                }
            }
            2 => Self::Gravar {
                no,
                tipo: u32(b)?,
                nome: letras(bytes(b)?),
                dados: bytes(b)?.to_vec(),
            },
            3 => Self::Tirar {
                no,
                nome: letras(bytes(b)?),
            },
            4 => Self::Apagar { no },
            5 => Self::Renomear {
                no,
                nome: letras(bytes(b)?),
            },
            _ => return None,
        };
        *de = resto;
        Some((m, agora))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn n(t: &str) -> Nome {
        t.encode_utf16().collect()
    }

    fn criar(a: &mut Arvore, mae: u32, nome: &str, volatil: bool) -> bool {
        let (nome, classe) = (n(nome), n("classe"));
        let m = Mudanca::Criar {
            mae,
            nome,
            classe,
            volatil,
            ligacao: false,
        };
        let bytes = m.escrever(7);
        let (lida, hora) = Mudanca::ler(&mut &bytes[..]).unwrap();
        assert_eq!((lida.escrever(hora), hora), (bytes, 7));
        a.aplicar(lida, hora)
    }

    fn nomes(a: &Arvore, no: u32) -> Vec<String> {
        a[no]
            .filhas()
            .map(|f| String::from_utf16_lossy(&a[f].nome))
            .collect()
    }

    #[test]
    fn ordem_volateis_e_apagadas() {
        let mut a = Arvore::nova();
        for (nome, volatil) in [
            ("b", false),
            ("_", false),
            ("B2", true),
            ("a", true),
            ("Z", false),
        ] {
            assert!(criar(&mut a, RAIZ, nome, volatil));
        }
        assert!(!criar(&mut a, RAIZ, "A", false));
        assert_eq!(nomes(&a, RAIZ), ["b", "Z", "_", "a", "B2"]);
        let b = a[RAIZ].filha(&n("B")).unwrap();
        assert!(criar(&mut a, b, "dentro", false));
        assert!(!a.aplicar(Mudanca::Apagar { no: b }, 1));
        let dentro = a[b].filha(&n("dentro")).unwrap();
        assert!(a.contem(b, dentro) && !a.contem(dentro, b));
        assert_eq!(a.nivel(dentro), 2);
        assert!(a.aplicar(Mudanca::Apagar { no: dentro }, 1));
        assert!(a.aplicar(Mudanca::Apagar { no: b }, 1));
        assert!(!a.aplicar(Mudanca::Apagar { no: b }, 1));
        assert!(!a.aplicar(Mudanca::Apagar { no: RAIZ }, 1));
        let bytes = a.escrever(9).unwrap();
        assert_eq!(nomes(&Arvore::ler(&bytes).unwrap(), RAIZ), ["Z", "_"]);
    }

    #[test]
    fn valores_e_diario() {
        let mut a = Arvore::nova();
        let mudancas = [
            Mudanca::Gravar {
                no: 0,
                nome: n("Um"),
                tipo: 1,
                dados: vec![1; 5],
            },
            Mudanca::Gravar {
                no: 0,
                nome: n(""),
                tipo: 3,
                dados: vec![],
            },
            Mudanca::Gravar {
                no: 0,
                nome: n("UM"),
                tipo: 4,
                dados: vec![2],
            },
            Mudanca::Tirar {
                no: 0,
                nome: n("nao"),
            },
        ];
        let diario: Vec<u8> = mudancas.iter().flat_map(|m| m.escrever(3)).collect();
        for corte in 0..diario.len() {
            // Um diário cortado em qualquer lugar perde só a última mudança.
            let mut resto = &diario[..corte];
            while Mudanca::ler(&mut resto).is_some() {}
        }
        let (mut resto, mut certas) = (&diario[..], 0);
        while let Some((m, hora)) = Mudanca::ler(&mut resto) {
            certas += u32::from(a.aplicar(m, hora));
        }
        assert_eq!((certas, resto.len()), (3, 0));
        let v = &a[RAIZ].valores;
        assert_eq!((v.len(), v[0].tipo, v[0].nome.clone()), (2, 4, n("Um")));
        assert_eq!(a[RAIZ].maiores, [0, 0, 2, 5]);
    }
}
