//! Gravação de arquivos compostos (F06, R10 a R16).

use super::{
    Tipo, ASSINATURA, AUSENTE, FIM_DA_CADEIA, LIMITE_MINI, PROFUNDIDADE_MAXIMA, TAMANHO_ENTRADA,
    TAMANHO_MINI,
};
use crate::leitor::Erro;
use crate::maiusculas::maiuscula;
use std::collections::BTreeMap;

const SETOR_DA_TABELA: u32 = 0xFFFF_FFFD;
const SETOR_DO_INDICE: u32 = 0xFFFF_FFFC;
/// Setores da tabela de alocação que o próprio cabeçalho cita.
const NO_CABECALHO: usize = 109;
/// Dali em diante fica a trava de intervalo, que não gravamos.
const TAMANHO_MAXIMO: usize = 0x7FFF_FF00;
const VERMELHO: u8 = 0;
const PRETO: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Versao {
    /// Setores de 512 bytes.
    Tres,
    /// Setores de 4096 bytes.
    Quatro,
}

/// Pasta ou fluxo a gravar. Num fluxo, só valem o caminho e o conteúdo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Novo {
    pub caminho: Vec<Vec<u16>>,
    pub tipo: Tipo,
    pub classe: [u8; 16],
    pub estado: u32,
    pub criacao: u64,
    pub alteracao: u64,
    pub conteudo: Vec<u8>,
}

/// Monta o arquivo inteiro. O `posicao` do erro é o número do item.
pub fn gravar(
    versao: Versao,
    classe_raiz: &[u8; 16],
    estado_raiz: u32,
    itens: &[Novo],
) -> Result<Vec<u8>, Erro> {
    let filhos = agrupar(itens)?;
    let mut entradas = vec![Entrada::vazia(); itens.len() + 1];
    for (pasta, nomes) in &filhos {
        let numeros: Vec<u32> = nomes.values().map(|i| *i as u32 + 1).collect();
        entradas[*pasta].filha = montar_arvore(&mut entradas, &numeros);
    }

    let setor = match versao {
        Versao::Tres => 512,
        Versao::Quatro => 4096,
    };
    let mut a = Arquivo {
        setor,
        dados: vec![0; setor],
        tabela: Vec::new(),
    };
    let (mut mini, mut minitabela) = (Vec::new(), Vec::new());
    for (i, novo) in itens.iter().enumerate() {
        let e = &mut entradas[i + 1];
        e.nome = novo.caminho.last().cloned().unwrap_or_default();
        if novo.tipo == Tipo::Pasta {
            e.tipo = 1;
            e.classe = novo.classe;
            e.estado = novo.estado;
            e.datas = (novo.criacao, novo.alteracao);
            continue;
        }
        e.tipo = 2;
        e.tamanho = novo.conteudo.len() as u64;
        e.primeiro = if novo.conteudo.is_empty() {
            FIM_DA_CADEIA
        } else if e.tamanho < LIMITE_MINI {
            let primeiro = minitabela.len() as u32;
            encadear(&mut minitabela, novo.conteudo.len().div_ceil(TAMANHO_MINI));
            mini.extend(&novo.conteudo);
            mini.resize(minitabela.len() * TAMANHO_MINI, 0);
            primeiro
        } else {
            a.por(&novo.conteudo, i)?
        };
    }

    let raiz = &mut entradas[0];
    raiz.nome = "Root Entry".encode_utf16().collect();
    raiz.tipo = 5;
    raiz.cor = PRETO;
    raiz.classe = *classe_raiz;
    raiz.estado = estado_raiz;
    raiz.tamanho = mini.len() as u64;
    raiz.primeiro = a.por(&mini, 0)?;
    let por_setor = setor / 4;
    let setores_mini = minitabela.len().div_ceil(por_setor);
    minitabela.resize(setores_mini * por_setor, AUSENTE);
    let primeiro_mini = a.por(&em_bytes(&minitabela), 0)?;
    entradas.resize(
        entradas.len().next_multiple_of(setor / TAMANHO_ENTRADA),
        Entrada::vazia(),
    );
    let bytes: Vec<u8> = entradas.iter().flat_map(Entrada::em_bytes).collect();
    let setores_entradas = bytes.len() / setor;
    let primeira_entrada = a.por(&bytes, 0)?;

    let indice = a.fechar()?;
    let mut c = Vec::with_capacity(512);
    c.extend(ASSINATURA);
    c.extend([0; 16]);
    let (numero, expoente) = match versao {
        Versao::Tres => (3u16, 9u16),
        Versao::Quatro => (4, 12),
    };
    for campo in [0x3E, numero, 0xFFFE, expoente, 6, 0, 0, 0] {
        c.extend(campo.to_le_bytes());
    }
    let setores_entradas = match versao {
        Versao::Tres => 0,
        Versao::Quatro => setores_entradas as u32,
    };
    c.extend(em_bytes(&[
        setores_entradas,
        indice.da_tabela.len() as u32,
        primeira_entrada,
        0,
        LIMITE_MINI as u32,
        primeiro_mini,
        setores_mini as u32,
        indice.extensao,
        indice.setores_extensao,
    ]));
    let mut citados = indice.da_tabela;
    citados.resize(citados.len().max(NO_CABECALHO), AUSENTE);
    c.extend(em_bytes(&citados[..NO_CABECALHO]));
    a.dados[..c.len()].copy_from_slice(&c);
    Ok(a.dados)
}

#[derive(Clone)]
struct Entrada {
    nome: Vec<u16>,
    tipo: u8,
    cor: u8,
    esquerda: u32,
    direita: u32,
    filha: u32,
    classe: [u8; 16],
    estado: u32,
    datas: (u64, u64),
    primeiro: u32,
    tamanho: u64,
}

impl Entrada {
    fn vazia() -> Self {
        Self {
            nome: Vec::new(),
            tipo: 0,
            cor: 0,
            esquerda: AUSENTE,
            direita: AUSENTE,
            filha: AUSENTE,
            classe: [0; 16],
            estado: 0,
            datas: (0, 0),
            primeiro: 0,
            tamanho: 0,
        }
    }

    fn em_bytes(&self) -> Vec<u8> {
        let mut b: Vec<u8> = self.nome.iter().flat_map(|u| u.to_le_bytes()).collect();
        b.resize(64, 0);
        let tamanho_nome = match self.tipo {
            0 => 0,
            _ => self.nome.len() as u16 * 2 + 2,
        };
        b.extend(tamanho_nome.to_le_bytes());
        b.extend([self.tipo, self.cor]);
        b.extend(em_bytes(&[self.esquerda, self.direita, self.filha]));
        b.extend(self.classe);
        b.extend(self.estado.to_le_bytes());
        b.extend(self.datas.0.to_le_bytes());
        b.extend(self.datas.1.to_le_bytes());
        b.extend(self.primeiro.to_le_bytes());
        b.extend(self.tamanho.to_le_bytes());
        b
    }
}

/// Os nomes de cada pasta, já na ordem da árvore, com o número do item. A pasta 0 é a raiz.
type Filhos = BTreeMap<usize, BTreeMap<Chave, usize>>;
/// Nome mais curto vem antes; com o mesmo tamanho, decidem as maiúsculas.
pub(super) type Chave = (usize, Vec<u16>);

pub(super) fn chave(nome: &[u16]) -> Chave {
    (
        nome.len(),
        nome.iter().map(|u| maiuscula_no_composto(*u)).collect(),
    )
}

/// Nulo e `!`, `/`, `:`, `\`: nem o Windows abre um item com elas no nome.
pub(super) fn proibida(letra: &u16) -> bool {
    [0, 0x21, 0x2F, 0x3A, 0x5C].contains(letra)
}

fn agrupar(itens: &[Novo]) -> Result<Filhos, Erro> {
    let mut pastas: BTreeMap<Vec<Chave>, usize> = BTreeMap::from([(Vec::new(), 0)]);
    let caminhos: Vec<Vec<Chave>> = itens
        .iter()
        .map(|i| i.caminho.iter().map(|n| chave(n)).collect())
        .collect();
    for (i, novo) in itens.iter().enumerate() {
        if novo.tipo == Tipo::Pasta {
            pastas.insert(caminhos[i].clone(), i + 1);
        }
    }
    let mut filhos = Filhos::new();
    for (i, (novo, mut caminho)) in itens.iter().zip(caminhos).enumerate() {
        let erro = |motivo| Erro { posicao: i, motivo };
        let nome = novo.caminho.last().ok_or(erro("item sem nome"))?;
        if nome.is_empty() || nome.len() > 31 || nome.iter().any(proibida) {
            return Err(erro("nome inválido"));
        }
        if caminho.len() > PROFUNDIDADE_MAXIMA {
            return Err(erro("pastas fundas demais"));
        }
        let ultimo = caminho.pop().ok_or(erro("item sem nome"))?;
        let pasta = pastas.get(&caminho).ok_or(erro("a pasta não existe"))?;
        let irmaos = filhos.entry(*pasta).or_default();
        if irmaos.insert(ultimo, i).is_some() {
            return Err(erro("nome repetido"));
        }
    }
    Ok(filhos)
}

/// Letra maiúscula na comparação de nomes. A tabela é mais antiga que a dos nomes de arquivo.
fn maiuscula_no_composto(letra: u16) -> u16 {
    match letra {
        0x03C2 => 0x03A3,
        0x023A => 0x2C65,
        0x023E => 0x2C66,
        0x1FCC => 0x1FC3,
        0x1FFC => 0x1FF3,
        0x0250 | 0x0251 | 0x0271 | 0x0371 | 0x0373 | 0x0377 | 0x03D7 => letra,
        0x0515..=0x0523 | 0x1D79 | 0x1EFB..=0x1EFF | 0x1FC3 | 0x1FF3 => letra,
        0x2C65 | 0x2C66 | 0x2C73 | 0xA641..=0xA697 | 0xA723..=0xA78C => letra,
        _ => maiuscula(letra),
    }
}

/// Liga irmãs já ordenadas numa árvore equilibrada e devolve o topo. Só o nível mais fundo, quando
/// incompleto, é vermelho: assim todo caminho tem a mesma quantidade de pretas.
fn montar_arvore(entradas: &mut [Entrada], ordenadas: &[u32]) -> u32 {
    let completos = (ordenadas.len() + 1).ilog2();
    // Trecho das irmãs, nível, e onde anotar o topo dele: dona e se é o lado direito.
    let mut pendentes = vec![(ordenadas, 0, None)];
    let mut topo = AUSENTE;
    while let Some((trecho, nivel, dona)) = pendentes.pop() {
        let Some(&meio) = trecho.get(trecho.len() / 2) else {
            continue;
        };
        match dona {
            None => topo = meio,
            Some((dona, true)) => entradas[dona as usize].direita = meio,
            Some((dona, false)) => entradas[dona as usize].esquerda = meio,
        }
        let vermelha = nivel == completos;
        entradas[meio as usize].cor = if vermelha { VERMELHO } else { PRETO };
        let (antes, depois) = trecho.split_at(trecho.len() / 2);
        pendentes.push((antes, nivel + 1, Some((meio, false))));
        pendentes.push((&depois[1..], nivel + 1, Some((meio, true))));
    }
    topo
}

struct Indice {
    da_tabela: Vec<u32>,
    extensao: u32,
    setores_extensao: u32,
}

struct Arquivo {
    setor: usize,
    /// O cabeçalho, ainda zerado, e os setores já usados.
    dados: Vec<u8>,
    tabela: Vec<u32>,
}

impl Arquivo {
    /// Grava em setores novos e devolve o primeiro. Sem bytes, não há cadeia.
    fn por(&mut self, bytes: &[u8], item: usize) -> Result<u32, Erro> {
        if bytes.is_empty() {
            return Ok(FIM_DA_CADEIA);
        }
        if bytes.len() > TAMANHO_MAXIMO - self.dados.len() {
            return Err(grande_demais(item));
        }
        let primeiro = self.tabela.len() as u32;
        encadear(&mut self.tabela, bytes.len().div_ceil(self.setor));
        self.dados.extend(bytes);
        self.dados.resize((self.tabela.len() + 1) * self.setor, 0);
        Ok(primeiro)
    }

    /// Grava a extensão do índice e a tabela de alocação, que também descreve a si mesma.
    fn fechar(&mut self) -> Result<Indice, Erro> {
        let por_setor = self.setor / 4;
        let usados = self.tabela.len();
        let (mut da_tabela, mut da_extensao) = (0, 0);
        loop {
            let precisa = (usados + da_tabela + da_extensao).div_ceil(por_setor);
            if precisa == da_tabela {
                break;
            }
            da_tabela = precisa;
            da_extensao = precisa.saturating_sub(NO_CABECALHO).div_ceil(por_setor - 1);
        }
        let total = usados + da_tabela + da_extensao;
        if (total + 1) * self.setor > TAMANHO_MAXIMO {
            return Err(grande_demais(0));
        }
        let extensao = usados as u32;
        let primeiro = (usados + da_extensao) as u32;
        let setores: Vec<u32> = (primeiro..total as u32).collect();
        let fora = setores.get(NO_CABECALHO..).unwrap_or_default();
        for (i, lote) in fora.chunks(por_setor - 1).enumerate() {
            let mut lote = lote.to_vec();
            lote.resize(por_setor - 1, AUSENTE);
            let ultimo = i + 1 == da_extensao;
            lote.push(if ultimo {
                FIM_DA_CADEIA
            } else {
                extensao + i as u32 + 1
            });
            self.dados.extend(em_bytes(&lote));
        }
        self.tabela.resize(usados + da_extensao, SETOR_DO_INDICE);
        self.tabela.resize(total, SETOR_DA_TABELA);
        self.tabela.resize(da_tabela * por_setor, AUSENTE);
        self.dados.extend(em_bytes(&self.tabela));
        Ok(Indice {
            da_tabela: setores,
            extensao: if da_extensao == 0 {
                FIM_DA_CADEIA
            } else {
                extensao
            },
            setores_extensao: da_extensao as u32,
        })
    }
}

fn grande_demais(posicao: usize) -> Erro {
    Erro {
        posicao,
        motivo: "arquivo composto maior que 2 GB",
    }
}

/// Acrescenta uma cadeia de `quantos` setores seguidos.
fn encadear(tabela: &mut Vec<u32>, quantos: usize) {
    let inicio = tabela.len() as u32;
    tabela.extend((1..quantos as u32).map(|i| inicio + i));
    tabela.push(FIM_DA_CADEIA);
}

fn em_bytes(numeros: &[u32]) -> Vec<u8> {
    numeros.iter().flat_map(|n| n.to_le_bytes()).collect()
}
