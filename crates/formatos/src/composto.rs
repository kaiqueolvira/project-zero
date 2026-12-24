//! F06: arquivo composto OLE. Requisitos em `specs/F06/SPEC.md`.

mod gravar;

use crate::leitor::{Erro, Leitor};
pub use gravar::{gravar, Novo, Versao};

const ASSINATURA: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
const FIM_DA_CADEIA: u32 = 0xFFFF_FFFE;
const AUSENTE: u32 = 0xFFFF_FFFF;
const TAMANHO_ENTRADA: usize = 128;
const TAMANHO_MINI: usize = 64;
const LIMITE_MINI: u64 = 4096;
/// Teto nosso: caminhos sem limite custariam memória ao quadrado.
const PROFUNDIDADE_MAXIMA: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Pasta,
    Fluxo,
}

/// Pasta ou fluxo, com o caminho a partir da raiz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub caminho: Vec<Vec<u16>>,
    pub tipo: Tipo,
    pub classe: [u8; 16],
    pub estado: u32,
    /// Datas em FILETIME; zero = ausente.
    pub criacao: u64,
    pub alteracao: u64,
    pub tamanho: u64,
    primeiro: u32,
}

struct Entrada {
    nome: Vec<u16>,
    tipo: u8,
    esquerda: u32,
    direita: u32,
    filha: u32,
    classe: [u8; 16],
    estado: u32,
    criacao: u64,
    alteracao: u64,
    primeiro: u32,
    tamanho: u64,
}

pub struct Composto<'a> {
    dados: &'a [u8],
    setor: usize,
    tabela: Vec<u32>,
    minitabela: Vec<u32>,
    /// Setores do fluxo da raiz, onde moram os fluxos pequenos.
    mini: Vec<u32>,
    pub classe_raiz: [u8; 16],
    pub estado_raiz: u32,
    itens: Vec<Item>,
}

impl<'a> Composto<'a> {
    pub fn ler(dados: &'a [u8]) -> Result<Self, Erro> {
        let campo = |posicao| Leitor::em(dados, posicao);
        let exigir = |certo: bool, posicao, motivo| {
            if certo {
                Ok(())
            } else {
                Err(Erro { posicao, motivo })
            }
        };
        exigir(
            campo(0).bytes(8)? == ASSINATURA,
            0,
            "não é um arquivo composto",
        )?;
        let versao = campo(0x1A).u16()?;
        let expoentes = (campo(0x1E).u16()?, campo(0x20).u16()?);
        let suportado = matches!((versao, expoentes), (3, (9, 6)) | (4, (12, 6)));
        exigir(suportado, 0x1A, "versão de arquivo composto desconhecida")?;
        exigir(
            campo(0x1C).u16()? == 0xFFFE,
            0x1C,
            "ordem de bytes desconhecida",
        )?;
        exigir(
            u64::from(campo(0x38).u32()?) == LIMITE_MINI,
            0x38,
            "limite de fluxo pequeno inválido",
        )?;

        let mut c = Self {
            dados,
            setor: 1 << expoentes.0,
            tabela: Vec::new(),
            minitabela: Vec::new(),
            mini: Vec::new(),
            classe_raiz: [0; 16],
            estado_raiz: 0,
            itens: Vec::new(),
        };
        c.ler_tabela()?;
        for s in c.cadeia(&c.tabela, campo(0x3C).u32()?)? {
            c.minitabela.extend(numeros(c.ler_setor(s)?));
        }

        let mut entradas = Vec::new();
        for s in c.cadeia(&c.tabela, campo(0x30).u32()?)? {
            for bytes in c.ler_setor(s)?.as_chunks::<TAMANHO_ENTRADA>().0 {
                entradas.push(ler_entrada(bytes, versao)?);
            }
        }
        let raiz = entradas.first().filter(|e| e.tipo == 5);
        let raiz = raiz.ok_or(Erro {
            posicao: 0x30,
            motivo: "arquivo composto sem raiz",
        })?;
        c.classe_raiz = raiz.classe;
        c.estado_raiz = raiz.estado;
        if raiz.tamanho > 0 {
            c.mini = c.cadeia(&c.tabela, raiz.primeiro)?;
        }
        c.itens = percorrer(&entradas)?;
        Ok(c)
    }

    /// Todos os itens abaixo da raiz. Uma pasta sempre vem antes do que ela contém.
    pub fn itens(&self) -> &[Item] {
        &self.itens
    }

    pub fn conteudo(&self, item: &Item) -> Result<Vec<u8>, Erro> {
        let curto = Erro {
            posicao: item.primeiro as usize,
            motivo: "fluxo menor que o declarado",
        };
        if item.tipo == Tipo::Pasta || item.tamanho == 0 {
            return Ok(Vec::new());
        }
        // Nenhum fluxo pode ser maior que o arquivo.
        let tamanho = usize::try_from(item.tamanho)
            .ok()
            .filter(|t| *t <= self.dados.len());
        let tamanho = tamanho.ok_or(curto.clone())?;
        let mut saida = Vec::with_capacity(tamanho);
        let pequeno = item.tamanho < LIMITE_MINI;
        let tabela = if pequeno {
            &self.minitabela
        } else {
            &self.tabela
        };
        let mut atual = item.primeiro;
        while saida.len() < tamanho {
            let pedaco = if pequeno {
                self.ler_mini(atual)?
            } else {
                self.ler_setor(atual)?
            };
            saida.extend(&pedaco[..pedaco.len().min(tamanho - saida.len())]);
            if saida.len() < tamanho {
                atual = *tabela.get(atual as usize).ok_or(curto.clone())?;
            }
        }
        Ok(saida)
    }

    fn ler_tabela(&mut self) -> Result<(), Erro> {
        let quantidade = Leitor::em(self.dados, 0x2C).u32()? as usize;
        let excesso = Erro {
            posicao: 0x2C,
            motivo: "tabela de alocação maior que o arquivo",
        };
        if quantidade > self.dados.len() / self.setor {
            return Err(excesso);
        }
        let mut indice: Vec<u32> = numeros(Leitor::em(self.dados, 0x4C).bytes(109 * 4)?).collect();
        let mut proximo = Leitor::em(self.dados, 0x44).u32()?;
        // Cada volta acrescenta entradas ao índice, então um ciclo também termina.
        while indice.len() < quantidade {
            let mut lote: Vec<u32> = numeros(self.ler_setor(proximo)?).collect();
            proximo = lote.pop().unwrap_or(FIM_DA_CADEIA);
            indice.extend(lote);
        }
        for s in indice.into_iter().take(quantidade) {
            let lote = numeros(self.ler_setor(s)?);
            self.tabela.extend(lote);
        }
        Ok(())
    }

    fn cadeia(&self, tabela: &[u32], primeiro: u32) -> Result<Vec<u32>, Erro> {
        let mut saida = Vec::new();
        let mut atual = primeiro;
        while atual != FIM_DA_CADEIA && !(atual == AUSENTE && saida.is_empty()) {
            let seguinte = tabela.get(atual as usize).copied();
            match seguinte {
                Some(s) if saida.len() < tabela.len() => {
                    saida.push(atual);
                    atual = s;
                }
                _ => {
                    let motivo = "cadeia de setores inválida";
                    return Err(Erro {
                        posicao: atual as usize,
                        motivo,
                    });
                }
            }
        }
        Ok(saida)
    }

    fn ler_setor(&self, numero: u32) -> Result<&'a [u8], Erro> {
        let posicao = (numero as usize)
            .saturating_add(1)
            .saturating_mul(self.setor);
        // O último setor pode estar cortado no fim do arquivo.
        let resto = self.dados.get(posicao..).filter(|r| !r.is_empty());
        let resto = resto.ok_or(Erro {
            posicao,
            motivo: "setor fora do arquivo",
        })?;
        Ok(&resto[..resto.len().min(self.setor)])
    }

    fn ler_mini(&self, numero: u32) -> Result<&'a [u8], Erro> {
        let erro = Erro {
            posicao: numero as usize,
            motivo: "minissetor fora do fluxo da raiz",
        };
        let por_setor = self.setor / TAMANHO_MINI;
        let setor = self
            .mini
            .get(numero as usize / por_setor)
            .ok_or(erro.clone())?;
        let inicio = numero as usize % por_setor * TAMANHO_MINI;
        self.ler_setor(*setor)?
            .get(inicio..inicio + TAMANHO_MINI)
            .ok_or(erro)
    }
}

pub(crate) fn numeros(bytes: &[u8]) -> impl Iterator<Item = u32> + '_ {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b))
}

fn ler_entrada(bytes: &[u8], versao: u16) -> Result<Entrada, Erro> {
    let mut l = Leitor::em(bytes, 0);
    let nome = l.bytes(64)?;
    let tamanho_nome = usize::from(l.u16()?).min(64);
    let nome = nome[..tamanho_nome.saturating_sub(2)].as_chunks::<2>().0;
    let tipo = l.bytes(2)?[0];
    let (esquerda, direita, filha) = (l.u32()?, l.u32()?, l.u32()?);
    let mut classe = [0; 16];
    classe.copy_from_slice(l.bytes(16)?);
    let estado = l.u32()?;
    let (criacao, alteracao, primeiro, mut tamanho) = (l.u64()?, l.u64()?, l.u32()?, l.u64()?);
    if versao == 3 {
        tamanho &= 0xFFFF_FFFF;
    }
    let nome = nome.iter().map(|b| u16::from_le_bytes(*b)).collect();
    Ok(Entrada {
        nome,
        tipo,
        esquerda,
        direita,
        filha,
        classe,
        estado,
        criacao,
        alteracao,
        primeiro,
        tamanho,
    })
}

/// Percorre a árvore sem recursão, pois a profundidade vem do arquivo.
fn percorrer(entradas: &[Entrada]) -> Result<Vec<Item>, Erro> {
    let mut itens = Vec::new();
    let mut vista = vec![false; entradas.len()];
    let mut pendentes = vec![(entradas[0].filha, Vec::new())];
    while let Some((numero, pasta)) = pendentes.pop() {
        if numero == AUSENTE {
            continue;
        }
        let erro = |motivo| Erro {
            posicao: numero as usize,
            motivo,
        };
        let e = entradas
            .get(numero as usize)
            .ok_or(erro("entrada inexistente"))?;
        if std::mem::replace(&mut vista[numero as usize], true) {
            return Err(erro("entrada repetida na árvore"));
        }
        let tipo = match e.tipo {
            1 => Tipo::Pasta,
            2 => Tipo::Fluxo,
            _ => return Err(erro("tipo de entrada inválido")),
        };
        if pasta.len() == PROFUNDIDADE_MAXIMA {
            return Err(erro("pastas fundas demais"));
        }
        let mut caminho = pasta.clone();
        caminho.push(e.nome.clone());
        pendentes.push((e.direita, pasta.clone()));
        pendentes.push((e.esquerda, pasta));
        if tipo == Tipo::Pasta {
            pendentes.push((e.filha, caminho.clone()));
        }
        itens.push(Item {
            caminho,
            tipo,
            classe: e.classe,
            estado: e.estado,
            criacao: e.criacao,
            alteracao: e.alteracao,
            tamanho: if tipo == Tipo::Fluxo { e.tamanho } else { 0 },
            primeiro: e.primeiro,
        });
    }
    Ok(itens)
}
