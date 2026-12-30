//! Avisos de mudança em pasta (spec K06). As respostas são as do Windows, medidas por
//! `basculante-diferencial ... avisos`.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

// O que acompanhar, com os números públicos do Windows.
pub const NOME: u32 = 1;
pub const NOME_DE_PASTA: u32 = 2;
pub const ATRIBUTOS: u32 = 4;
pub const TAMANHO: u32 = 8;
pub const GRAVACAO: u32 = 0x10;
pub const ACESSO: u32 = 0x20;
pub const CRIACAO: u32 = 0x40;
const TODOS: u32 = 0xfff;

/// Se o filtro diz algo e só o que existe.
pub fn filtro_certo(filtro: u32) -> bool {
    filtro != 0 && filtro & !TODOS == 0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    Entrou = 1,
    Saiu,
    Mudou,
    NomeAntigo,
    NomeNovo,
}

/// O que uma abertura de pasta acompanha. O primeiro pedido decide tudo; os outros só colhem.
struct Vigia {
    no: u32,
    filtro: u32,
    arvore: bool,
    /// Quantos bytes cabem entre um pedido e outro.
    cabe: usize,
    /// No formato que o programa recebe: distância até o próximo, ação, bytes do nome e o nome.
    itens: Vec<u8>,
    ultimo: usize,
    /// Não coube: o programa só fica sabendo que perdeu algo.
    estourou: bool,
    /// A pasta foi removida.
    acabou: bool,
}

impl Vigia {
    fn anotar(&mut self, acao: Acao, nome: &[u16]) {
        if self.estourou || self.acabou {
            return;
        }
        let onde = self.itens.len().next_multiple_of(4);
        if onde + 12 + nome.len() * 2 > self.cabe {
            self.itens.clear();
            self.estourou = true;
            return;
        }
        if onde > 0 {
            let salto = (onde - self.ultimo) as u32;
            self.itens[self.ultimo..][..4].copy_from_slice(&salto.to_le_bytes());
        }
        self.itens.resize(onde, 0);
        for v in [0, acao as u32, nome.len() as u32 * 2] {
            self.itens.extend(v.to_le_bytes());
        }
        self.itens.extend(nome.iter().flat_map(|c| c.to_le_bytes()));
        self.ultimo = onde;
    }
}

/// A pasta acompanhada não existe mais.
#[derive(Debug, PartialEq, Eq)]
pub struct Removida;

/// Pela abertura da pasta.
#[derive(Default)]
pub struct Avisos(BTreeMap<u32, Vigia>);

impl Avisos {
    pub fn vazio(&self) -> bool {
        self.0.is_empty()
    }

    /// Começa a acompanhar, se esta abertura ainda não acompanhava.
    pub fn vigiar(&mut self, aberto: u32, no: u32, filtro: u32, arvore: bool, cabe: usize) {
        self.0.entry(aberto).or_insert(Vigia {
            no, filtro, arvore, cabe, itens: Vec::new(), ultimo: 0, estourou: false, acabou: false,
        });
    }

    /// Quantos bytes `colher` daria agora.
    pub fn prontos(&self, aberto: u32, cabe: usize) -> usize {
        self.0.get(&aberto).filter(|v| !v.acabou && !v.estourou).map_or(0, |v| v.itens.len()).min(cabe)
    }

    /// O que juntou, se há algo a dizer. Vazio: mudou mais do que cabia. Erro: a pasta foi removida.
    pub fn colher(&mut self, aberto: u32, cabe: usize) -> Result<Option<Vec<u8>>, Removida> {
        let Some(v) = self.0.get_mut(&aberto) else { return Ok(None) };
        if v.acabou {
            return Err(Removida);
        }
        if !v.estourou && v.itens.is_empty() {
            return Ok(None);
        }
        v.estourou = false;
        let itens = core::mem::take(&mut v.itens);
        Ok(Some(if itens.len() > cabe { Vec::new() } else { itens }))
    }

    pub fn esquecer(&mut self, aberto: u32) {
        self.0.remove(&aberto);
    }

    pub fn removida(&mut self, no: u32) {
        self.0.values_mut().filter(|v| v.no == no).for_each(|v| v.acabou = true);
    }

    /// `pasta` diz o caminho atual de um nó acompanhado; `o_que` é o motivo do aviso.
    pub fn avisar<'a>(&mut self, pasta: impl Fn(u32) -> &'a [u16], o_que: u32, acao: Acao, caminho: &[u16]) {
        const BARRA: u16 = b'\\' as u16;
        for v in self.0.values_mut().filter(|v| v.filtro & o_que != 0) {
            let p = pasta(v.no);
            let dentro = match caminho.strip_prefix(p) {
                Some(d) if p.is_empty() => d,
                Some([BARRA, d @ ..]) => d,
                _ => continue,
            };
            // A própria pasta acompanhada não conta.
            if !dentro.is_empty() && (v.arvore || !dentro.contains(&BARRA)) {
                v.anotar(acao, dentro);
            }
        }
    }
}
