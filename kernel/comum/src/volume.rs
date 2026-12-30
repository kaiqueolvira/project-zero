//! Volumes FAT32 e exFAT: leitura, gravação e conserto depois de uma queda (spec D05). Os de NTFS
//! passam por aqui só para leitura (spec D06).
//!
//! Escrito a partir das especificações publicadas pela Microsoft: "FAT32 File System Specification"
//! (fatgen103) e "exFAT file system specification" (Microsoft Learn).

use crate::cache::{Cache, Classe, Contas, Disco, FalhaDeDisco};
use crate::ntfs::{self, diario::Pendente, gravar::{Escrita, Estado}};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

const SLOT: usize = 32;
pub const SO_LEITURA: u16 = 1;
pub const OCULTO: u16 = 2;
pub const SISTEMA: u16 = 4;
pub const PASTA: u16 = 0x10;
pub const ARQUIVO: u16 = 0x20;
/// Bit sem uso nos dois formatos: este nome está saindo, e o conteúdo já é de quem ele substitui.
/// Só existe no disco durante a troca, para o conserto saber qual dos dois nomes fica.
const SAINDO: u16 = 0x80;
const ROTULO: u16 = 8;
/// Letras no nome de um volume.
const MAXIMO_ROTULO: usize = 11;
const NOME_LONGO: u8 = 0x0f;
const MAXIMO_NOME: usize = 255;
/// Lugares livres a olhar depois do fim: a maior descrição e o que se pula para ela não ficar
/// dividida entre dois setores.
const FOLGA_NA_PASTA: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Falha {
    Disco,
    /// Não é FAT32 nem exFAT, ou usa algo que não aceitamos.
    NaoReconhecido,
    Corrompido,
    NaoExiste,
    /// Uma das pastas do caminho não existe.
    CaminhoInexistente,
    JaExiste,
    Cheio,
    NomeInvalido,
    NaoVazia,
    /// É pasta onde precisava ser arquivo, ou o contrário.
    EPasta,
    NaoEPasta,
    /// Passa do maior arquivo que o formato aceita.
    Grande,
    /// Outro programa está com ele aberto.
    EmUso,
    /// Parte do arquivo está travada.
    ParteTravada,
    NaoTravada,
    /// O trecho passa do último byte que um arquivo poderia ter.
    TrechoImpossivel,
    RotuloComprido,
    /// Uma pasta não pode ir para dentro dela mesma.
    DentroDeSi,
    AcessoNegado,
    Parametro,
    /// `CriarNovo` achou algo com o nome.
    ArquivoExiste,
    /// Leitura ou gravação do conteúdo de uma pasta.
    SoArquivo,
    /// Leitura depois do fim.
    Fim,
    /// Um arquivo sem nada não pode ser mapeado.
    Vazio,
    /// Um arquivo mapeado não encolhe.
    Mapeado,
    /// Não é um programa que se possa pôr na memória.
    NaoEPrograma,
    /// Programa que exige assinatura conferida.
    SemAssinatura,
    /// As relocações de um programa saem dele.
    ForaDaImagem,
    /// A seção pedida é maior que o programa.
    PassaDaImagem,
    SemMemoria,
    /// O volume não aceita gravações.
    SoLeitura,
    /// Aponta para outro lugar de um jeito que não seguimos.
    SemAcesso,
}

impl Falha {
    /// Código de erro público do Windows.
    pub fn codigo(self) -> u32 {
        match self {
            Falha::SoArquivo => 1,
            Falha::NaoExiste => 2,
            Falha::CaminhoInexistente => 3,
            Falha::AcessoNegado | Falha::EPasta => 5,
            Falha::SoLeitura => 19,
            Falha::SemAcesso => 1920,
            Falha::EmUso => 32,
            Falha::ParteTravada => 33,
            Falha::NaoTravada => 158,
            Falha::TrechoImpossivel => 307,
            Falha::RotuloComprido => 154,
            Falha::SemMemoria => 8,
            Falha::Fim => 38,
            Falha::Vazio => 1006,
            Falha::Mapeado => 1224,
            Falha::NaoEPrograma => 193,
            Falha::SemAssinatura => 577,
            Falha::ForaDaImagem => 998,
            Falha::PassaDaImagem => 14,
            Falha::ArquivoExiste => 80,
            Falha::Parametro | Falha::DentroDeSi => 87,
            Falha::Cheio => 112,
            Falha::NomeInvalido => 123,
            Falha::NaoVazia => 145,
            Falha::JaExiste => 183,
            Falha::Grande => 223,
            Falha::NaoEPasta => 267,
            Falha::NaoReconhecido => 1005,
            Falha::Disco => 1117,
            Falha::Corrompido => 1392,
        }
    }
}

impl From<FalhaDeDisco> for Falha {
    fn from(_: FalhaDeDisco) -> Self {
        Falha::Disco
    }
}

type R<T> = Result<T, Falha>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Formato {
    Fat32,
    ExFat,
    Ntfs,
}

impl Formato {
    pub fn nome(self) -> &'static str {
        match self {
            Formato::Fat32 => "FAT32",
            Formato::ExFat => "exFAT",
            Formato::Ntfs => "NTFS",
        }
    }
}

/// Data e hora local.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hora {
    pub ano: u16,
    pub mes: u8,
    pub dia: u8,
    pub hora: u8,
    pub minuto: u8,
    pub segundo: u8,
}

impl Hora {
    /// Unidades de 100 ns desde 1601, como o Windows conta.
    pub fn desde_1601(&self) -> u64 {
        // Ano que começa em março, para o dia a mais ficar no fim.
        let (a, m) = if self.mes < 3 { (u64::from(self.ano) - 1, self.mes + 9) } else { (u64::from(self.ano), self.mes - 3) };
        let dias = a * 365 + a / 4 - a / 100 + a / 400 + (153 * u64::from(m) + 2) / 5 + u64::from(self.dia);
        // Contado da mesma forma, 1 de janeiro de 1601 é o dia 584 695.
        let s = (dias - 584_695) * 86_400 + u64::from(self.hora) * 3600 + u64::from(self.minuto) * 60 + u64::from(self.segundo);
        s * 10_000_000
    }

    /// O contrário de `desde_1601`.
    pub fn de_1601(t: u64) -> Self {
        let s = t / 10_000_000;
        // Dias desde 1º de março do ano zero, de 400 em 400 anos.
        let d = s / 86_400 + 584_694;
        let era = d / 146_097;
        let no_ciclo = d % 146_097;
        let a = (no_ciclo - no_ciclo / 1460 + no_ciclo / 36_524 - no_ciclo / 146_096) / 365;
        let no_ano = no_ciclo - (365 * a + a / 4 - a / 100);
        let m = (5 * no_ano + 2) / 153;
        let (mes, passou) = if m < 10 { (m + 3, 0) } else { (m - 9, 1) };
        Hora {
            ano: (era * 400 + a + passou) as u16, mes: mes as u8, dia: (no_ano - (153 * m + 2) / 5 + 1) as u8,
            hora: (s / 3600 % 24) as u8, minuto: (s / 60 % 60) as u8, segundo: (s % 60) as u8,
        }
    }
}

impl Default for Hora {
    fn default() -> Self {
        Hora { ano: 1980, mes: 1, dia: 1, hora: 0, minuto: 0, segundo: 0 }
    }
}

/// O começo de 1980 e o fim de 2107: o que os dois formatos sabem escrever.
const PRIMEIRA_DATA: u64 = 119_600_064_000_000_000;
const DEPOIS_DA_ULTIMA: u64 = 159_992_928_000_000_000;
/// Unidades de 100 ns em um centésimo de segundo.
const CENTESIMO: u64 = 100_000;

/// Uma data como os discos a guardam, em 100 ns, com os centésimos à parte. Zero é "nenhuma".
fn data_de(numero: u32, centesimos: u8) -> u64 {
    if numero >> 16 == 0 {
        return 0;
    }
    let h = Hora {
        ano: 1980 + (numero >> 25) as u16, mes: (numero >> 21 & 15) as u8, dia: (numero >> 16 & 31) as u8,
        hora: (numero >> 11 & 31) as u8, minuto: (numero >> 5 & 63) as u8, segundo: (numero as u8 & 31) * 2,
    };
    h.desde_1601() + u64::from(centesimos.min(199)) * CENTESIMO
}

/// O contrário: data e hora em um número, e os centésimos desde o último segundo par.
fn numero_de(t: u64) -> (u32, u8) {
    if t == 0 { (0, 0) } else { (Hora::de_1601(t).numero(), (t / CENTESIMO % 200) as u8) }
}

impl Hora {
    /// Data na metade alta e hora na baixa, como nos dois formatos.
    fn numero(self) -> u32 {
        let data = u32::from(self.ano.clamp(1980, 2107) - 1980) << 9 | u32::from(self.mes) << 5 | u32::from(self.dia);
        let hora = u32::from(self.hora) << 11 | u32::from(self.minuto) << 5 | u32::from(self.segundo / 2);
        data << 16 | hora
    }
}

#[derive(Debug, Clone, Copy)]
struct Geometria {
    formato: Formato,
    /// Em bytes, a partir do começo do disco.
    fat: u64,
    tamanho_fat: u64,
    /// Cópias da tabela a gravar; a que se lê é a primeira.
    fats: u64,
    dados: u64,
    grupo: u64,
    /// Quantos grupos existem; o primeiro é o de número 2.
    grupos: u32,
    raiz: u32,
    /// Setor com a conta de espaço livre (só no FAT32).
    resumo: u64,
}

/// Um arquivo ou uma pasta, como está na pasta de cima.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub nome: Vec<u16>,
    curto: [u8; 11],
    /// Partes do nome curto que são minúsculas: 8 para a base, 0x10 para a extensão.
    caixa: u8,
    /// Onde está cada pedaço de 32 bytes da descrição. Vazio na raiz.
    lugares: Vec<u64>,
    pub atributos: u16,
    pub primeiro: u32,
    pub tamanho: u64,
    /// Até onde o conteúdo foi gravado; o resto vale zero (só difere do tamanho no exFAT).
    valido: u64,
    /// Os grupos são seguidos e não estão na tabela (só no exFAT).
    contiguo: bool,
    /// Criação, último acesso e última gravação, em 100 ns desde 1601; zero é "não se sabe".
    pub datas: [u64; 3],
    /// Espaço que pedaços desconhecidos da descrição dizem ser do item (só no exFAT).
    extras: Vec<Extra>,
}

/// Grupos citados por um pedaço que não conhecemos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Extra {
    primeiro: u32,
    tamanho: u64,
    contiguo: bool,
}

impl Extra {
    /// De um pedaço do exFAT; `sinais` diz se ele pode ter grupos (bit 0) e se são seguidos (bit 1).
    fn de(s: &[u8; SLOT], sinais: u8) -> Option<Self> {
        let e = Extra { primeiro: u32_em(s, 20), tamanho: u64_em(s, 24), contiguo: sinais & 2 != 0 };
        (sinais & 1 != 0 && e.primeiro != 0 && e.tamanho != 0).then_some(e)
    }
}

/// Lugares em `Item::datas`.
pub const CRIADO: usize = 0;
pub const ACESSADO: usize = 1;
pub const GRAVADO: usize = 2;

impl Item {
    pub fn pasta(&self) -> bool {
        self.atributos & PASTA != 0
    }

    /// Data da última gravação na metade alta e hora na baixa, como no FAT.
    pub fn mudado(&self) -> u32 {
        numero_de(self.datas[GRAVADO]).0
    }

    pub fn texto(&self) -> String {
        String::from_utf16_lossy(&self.nome)
    }

    /// `onde` é o registro da pasta e o do próprio item, que também o identifica.
    pub(crate) fn do_ntfs(nome: Vec<u16>, atributos: u16, onde: (u32, u32), tamanho: u64, datas: [u64; 3]) -> Self {
        let (pasta, numero) = onde;
        let lugares = vec![pasta.into(), numero.into()];
        Item {
            nome, curto: [b' '; 11], caixa: 0, lugares, atributos, primeiro: numero, tamanho,
            valido: tamanho, contiguo: false, datas, extras: Vec::new(),
        }
    }
    pub(crate) fn por_tamanho(&mut self, n: u64) {
        (self.tamanho, self.valido) = (n, n);
    }

    /// O que identifica o item enquanto ele não muda de nome.
    pub(crate) fn chave(&self) -> u64 {
        self.lugares.last().copied().unwrap_or(0)
    }
}

struct No {
    item: Item,
    /// Da raiz até ele, com as letras como estão no disco. Vazio na raiz.
    caminho: Vec<u16>,
    /// O conteúdo, em um volume NTFS.
    dados: Option<ntfs::Dados>,
    grupos: Vec<u32>,
    aberturas: u32,
    /// Tamanho ou data ainda não foram para a pasta.
    mudou: bool,
    /// Sai do disco quando for fechado.
    apagado: bool,
    /// Alguém pediu que saia ao ser fechado por todos. Até lá ninguém mais entra.
    condenado: bool,
    /// Quantas das aberturas são só do conteúdo mapeado na memória.
    na_memoria: u8,
    /// Está na memória como programa, e por isso não pode ser excluído.
    programa: bool,
}

/// Um nome que saiu de uma pasta. Quem o ganhar logo depois fica com a data de criação e o nome
/// curto do antigo: é como os programas que gravam em um arquivo novo e trocam os nomes não
/// mudam a data do documento.
struct Saida {
    /// Começo da pasta no disco.
    pasta: u32,
    nome: Vec<u16>,
    criado: u64,
    curto: [u8; 11],
    quando: u64,
}

/// Por quanto tempo uma saída vale, em 100 ns, e quantas são lembradas.
const VALE_A_SAIDA: u64 = 15 * 10_000_000;
const MAXIMO_SAIDAS: usize = 256;

/// O que há em uma pasta.
#[derive(Default)]
struct Conteudo {
    itens: Vec<Item>,
    /// Pedaços em uso que não formam uma descrição inteira.
    orfaos: Vec<u64>,
    /// Lugar de cada pedaço e se está livre. Depois do fim vão só alguns.
    lugares: Vec<(u64, bool)>,
    /// Espaço de itens de tipos que não conhecemos.
    alheios: Vec<Extra>,
}

/// O que `montar` consertou em um volume que não foi desligado direito.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Conserto {
    pub feito: bool,
    pub grupos_soltos: u32,
    pub itens_ruins: u32,
    pub tamanhos: u32,
}

pub struct Volume<D> {
    c: Cache<Pendente<D>>,
    ntfs: Option<Estado>,
    g: Geometria,
    ocupados: Vec<u64>,
    livres: u32,
    proximo: u32,
    /// Grupos que ninguém mais usa, mas que o disco ainda acha que são de alguém. Só podem ser
    /// reusados depois que as pastas forem gravadas.
    a_soltar: Vec<u32>,
    /// Grupos que passaram a ser o último de um arquivo encurtado.
    cortes: BTreeSet<u32>,
    /// O disco já sabe que o volume está em uso.
    marcado: bool,
    maiusculas: Vec<u16>,
    /// Grupos do mapa de uso (só no exFAT).
    mapa: Vec<u32>,
    nos: BTreeMap<u32, No>,
    proximo_no: u32,
    pub agora: Hora,
    saidas: Vec<Saida>,
    /// Distância do relógio ao horário universal, em quartos de hora, se é conhecida.
    pub fuso: Option<i8>,
    pub conserto: Conserto,
}

fn u16_em(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}
fn u32_em(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}
fn u64_em(b: &[u8], i: usize) -> u64 {
    u64::from(u32_em(b, i)) | u64::from(u32_em(b, i + 4)) << 32
}
fn por(b: &mut [u8], i: usize, v: &[u8]) {
    b[i..i + v.len()].copy_from_slice(v);
}

/// Soma que protege a região de boot do exFAT e a tabela de maiúsculas.
fn soma32(s: u32, b: impl Iterator<Item = u8>) -> u32 {
    b.fold(s, |s, x| s.rotate_right(1).wrapping_add(x.into()))
}

/// Soma de uma descrição do exFAT; os bytes da própria soma ficam de fora.
fn soma_da_descricao(s: &[[u8; SLOT]]) -> u16 {
    let bytes = s.iter().flatten().enumerate().filter(|(i, _)| !matches!(i, 2 | 3));
    bytes.fold(0u16, |s, (_, x)| s.rotate_right(1).wrapping_add((*x).into()))
}

/// Soma do nome curto, guardada em cada pedaço do nome longo.
fn soma_do_curto(n: &[u8; 11]) -> u8 {
    n.iter().fold(0u8, |s, x| s.rotate_right(1).wrapping_add(*x))
}

fn curto_em_texto(n: &[u8; 11], minusculas: u8) -> Vec<u16> {
    let parte = |b: &[u8], baixa: bool| -> Vec<u16> {
        let fim = b.iter().rposition(|x| *x != b' ').map_or(0, |i| i + 1);
        b[..fim].iter().map(|x| if baixa { x.to_ascii_lowercase() } else { *x }.into()).collect()
    };
    let mut n = *n;
    // 0xe5 quer dizer "livre", então um nome que comece assim é guardado com 5.
    if n[0] == 5 {
        n[0] = 0xe5;
    }
    let mut v = parte(&n[..8], minusculas & 8 != 0);
    let e = parte(&n[8..], minusculas & 0x10 != 0);
    if !e.is_empty() {
        v.push(b'.'.into());
        v.extend(e);
    }
    v
}

const POSICOES_LONGO: [usize; 13] = [1, 3, 5, 7, 9, 14, 16, 18, 20, 22, 24, 28, 30];

impl<D: Disco> Volume<D> {
    // --- montar ---

    /// Lê a descrição do volume e, se ele não foi desligado direito, conserta. Na falha, devolve
    /// também o disco.
    pub fn montar(disco: D, blocos: usize) -> Result<Self, (Falha, D)> {
        let mut c = Cache::novo(Pendente::novo(disco), blocos);
        let g = match Self::reconhecer(&mut c) {
            Ok(g) => g,
            Err(e) => return Err((e, c.largar().disco)),
        };
        let ntfs = match Self::ver_ntfs(&mut c, g.formato) {
            Ok(n) => n,
            Err(e) => return Err((e, c.largar().disco)),
        };
        let g = ntfs.as_ref().map_or(g, |e| Geometria { grupo: e.n.grupo, grupos: e.n.grupos, ..g });
        let mut v = Volume {
            c, ntfs, g, ocupados: vec![0; (g.grupos as usize).div_ceil(64)], livres: 0, proximo: 0,
            a_soltar: Vec::new(), cortes: BTreeSet::new(), marcado: false, maiusculas: Vec::new(),
            mapa: Vec::new(), nos: BTreeMap::new(), proximo_no: 0, agora: Hora::default(), saidas: Vec::new(), fuso: None,
            conserto: Conserto::default(),
        };
        if let Some(e) = &v.ntfs {
            (v.maiusculas, v.ocupados) = (e.n.maiusculas.clone(), Vec::new());
            v.conserto.feito = e.recuperado;
            return Ok(v);
        }
        match v.preparar() {
            Ok(()) => Ok(v),
            Err(e) => Err((e, v.c.largar().disco)),
        }
    }

    fn ver_ntfs(c: &mut Cache<Pendente<D>>, f: Formato) -> R<Option<Estado>> {
        if f != Formato::Ntfs {
            return Ok(None);
        }
        let mut b = [0; 512];
        c.ler(0, &mut b)?;
        Estado::montar(c, &b).map(Some)
    }

    fn reconhecer(c: &mut Cache<Pendente<D>>) -> R<Geometria> {
        let mut b = [0; 512];
        c.ler(0, &mut b)?;
        if b[510..] != [0x55, 0xaa] {
            return Err(Falha::NaoReconhecido);
        }
        if &b[3..11] == b"NTFS    " {
            return Ok(Geometria {
                formato: Formato::Ntfs, fat: 0, tamanho_fat: 0, fats: 0, dados: 0, grupo: 512, grupos: 0,
                raiz: ntfs::RAIZ, resumo: 0,
            });
        }
        let g = if &b[3..11] == b"EXFAT   " { Self::exfat(c, &b)? } else { Self::fat32(&b)? };
        let fim = g.dados + u64::from(g.grupos) * g.grupo;
        let certo = fim <= c.setores() * 512
            && g.tamanho_fat >= (u64::from(g.grupos) + 2) * 4
            && (2..g.grupos + 2).contains(&g.raiz);
        if certo { Ok(g) } else { Err(Falha::Corrompido) }
    }

    fn fat32(b: &[u8; 512]) -> R<Geometria> {
        let setor = u64::from(u16_em(b, 11));
        let (por_grupo, reservados, fats) = (u64::from(b[13]), u64::from(u16_em(b, 14)), u64::from(b[16]));
        let tamanho_fat = u64::from(u32_em(b, 36));
        let (total, estilo) = (u64::from(u32_em(b, 32)), u16_em(b, 40));
        let certo = matches!(setor, 512 | 1024 | 2048 | 4096)
            && por_grupo.is_power_of_two()
            && reservados > 0
            && (1..=4).contains(&fats)
            // No FAT12 e no FAT16 estes não são zero.
            && u16_em(b, 17) == 0 && u16_em(b, 19) == 0 && u16_em(b, 22) == 0
            && tamanho_fat > 0
            && u16_em(b, 42) == 0;
        let antes = reservados + fats * tamanho_fat;
        if !certo || total <= antes {
            return Err(Falha::NaoReconhecido);
        }
        let grupos = (total - antes) / por_grupo;
        // Com menos grupos que isto o volume é FAT16, mesmo que o resto pareça FAT32.
        if !(65525..0x0fff_fff5).contains(&grupos) {
            return Err(Falha::NaoReconhecido);
        }
        // Com o espelhamento desligado, só uma das tabelas vale.
        let (ativa, copias) = if estilo & 0x80 != 0 { (u64::from(estilo & 15), 1) } else { (0, fats) };
        if ativa >= fats {
            return Err(Falha::Corrompido);
        }
        let resumo = u64::from(u16_em(b, 48));
        Ok(Geometria {
            formato: Formato::Fat32,
            fat: (reservados + ativa * tamanho_fat) * setor,
            tamanho_fat: tamanho_fat * setor,
            fats: copias,
            dados: antes * setor,
            grupo: por_grupo * setor,
            grupos: grupos as u32,
            raiz: u32_em(b, 44),
            resumo: if (1..reservados).contains(&resumo) { resumo * setor } else { 0 },
        })
    }

    fn exfat(c: &mut Cache<Pendente<D>>, b: &[u8; 512]) -> R<Geometria> {
        let (setor, por_grupo) = (b[108], b[109]);
        let certo = b[11..64].iter().all(|x| *x == 0)
            && (9..=12).contains(&setor)
            && por_grupo <= 25 - setor
            && b[110] == 1
            && b[105] == 1;
        if !certo {
            return Err(Falha::NaoReconhecido);
        }
        let n = 1usize << setor;
        let mut regiao = vec![0; n * 12];
        c.ler(0, &mut regiao)?;
        let bytes = regiao[..n * 11].iter().enumerate().filter(|(i, _)| !matches!(i, 106 | 107 | 112));
        let soma = soma32(0, bytes.map(|x| *x.1));
        if regiao[n * 11..].chunks(4).any(|x| u32_em(x, 0) != soma) {
            return Err(Falha::Corrompido);
        }
        let grupos = u32_em(b, 92);
        if grupos > 0xffff_fff5 {
            return Err(Falha::Corrompido);
        }
        Ok(Geometria {
            formato: Formato::ExFat,
            fat: u64::from(u32_em(b, 80)) << setor,
            tamanho_fat: u64::from(u32_em(b, 84)) << setor,
            fats: 1,
            dados: u64::from(u32_em(b, 88)) << setor,
            grupo: 1 << (setor + por_grupo),
            grupos,
            raiz: u32_em(b, 96),
            resumo: 0,
        })
    }

    fn exfat_e(&self) -> bool {
        self.g.formato == Formato::ExFat
    }

    fn preparar(&mut self) -> R<()> {
        let mut limpo = true;
        if self.exfat_e() {
            self.achar_mapas()?;
            let mut b = [0; 2];
            self.c.ler(106, &mut b)?;
            limpo = b[0] & 2 == 0;
        }
        // Bit ligado = grupo em uso. O que passa do fim nunca está livre.
        let n = self.g.grupos;
        if !n.is_multiple_of(64) {
            *self.ocupados.last_mut().expect("há grupos") = u64::MAX << (n % 64);
        }
        let mut b = vec![0; 32 * 1024];
        let mut i = 0;
        while i < n {
            match self.g.formato {
                Formato::Fat32 => {
                    let m = (n - i).min(b.len() as u32 / 4);
                    let b = &mut b[..m as usize * 4];
                    self.c.ler(self.g.fat + u64::from(i + 2) * 4, b)?;
                    for (j, x) in b.chunks(4).enumerate() {
                        if u32_em(x, 0) & 0x0fff_ffff != 0 {
                            self.marcar(i + 2 + j as u32, true);
                        }
                    }
                    i += m;
                }
                Formato::ExFat => {
                    let grupo = *self.mapa.get((u64::from(i / 8) / self.g.grupo) as usize).ok_or(Falha::Corrompido)?;
                    let dentro = u64::from(i / 8) % self.g.grupo;
                    let m = u64::from((n - i).div_ceil(8)).min(b.len() as u64).min(self.g.grupo - dentro);
                    let b = &mut b[..m as usize];
                    self.c.ler(self.posicao(grupo) + dentro, b)?;
                    for j in 0..(m as u32 * 8).min(n - i) {
                        if b[(j / 8) as usize] & 1 << (j % 8) != 0 {
                            self.marcar(i + 2 + j, true);
                        }
                    }
                    i += m as u32 * 8;
                }
                // Este se prepara no próprio módulo.
                Formato::Ntfs => return Err(Falha::NaoReconhecido),
            }
        }
        self.contar();
        if self.g.formato == Formato::Fat32 {
            let mut b = [0; 4];
            // Uma queda ao gravar o aviso pode ter mudado só uma das cópias.
            limpo = true;
            for i in 0..self.g.fats {
                self.c.ler(self.g.fat + 4 + i * self.g.tamanho_fat, &mut b)?;
                limpo &= u32_em(&b, 0) & 1 << 27 != 0;
            }
        }
        self.marcado = !limpo;
        if !limpo {
            self.consertar()?;
        }
        Ok(())
    }

    fn contar(&mut self) {
        self.livres = self.ocupados.iter().map(|x| x.count_zeros()).sum();
    }

    /// Mapa de uso e tabela de maiúsculas do exFAT, que ficam na pasta principal.
    fn achar_mapas(&mut self) -> R<()> {
        let grupos = self.cadeia(self.g.raiz, false, 0)?;
        let mut tabela = None;
        'busca: for g in grupos {
            let mut b = vec![0; self.g.grupo as usize];
            self.c.ler(self.posicao(g), &mut b)?;
            for s in b.chunks(SLOT) {
                match s[0] {
                    0 => break 'busca,
                    0x81 if s[1] & 1 == 0 => {
                        let n = u64_em(s, 24);
                        if n < u64::from(self.g.grupos).div_ceil(8) {
                            return Err(Falha::Corrompido);
                        }
                        self.mapa = self.cadeia(u32_em(s, 20), false, n)?;
                    }
                    0x82 => tabela = Some((u32_em(s, 4), u32_em(s, 20), u64_em(s, 24))),
                    _ => {}
                }
            }
        }
        let (soma, primeiro, n) = tabela.ok_or(Falha::Corrompido)?;
        if self.mapa.is_empty() || n == 0 || n > 0x2_0000 || n % 2 != 0 {
            return Err(Falha::Corrompido);
        }
        let mut b = vec![0; n as usize];
        for (i, g) in self.cadeia(primeiro, false, n)?.into_iter().enumerate() {
            let de = i * self.g.grupo as usize;
            if de >= b.len() {
                break;
            }
            let fim = b.len().min(de + self.g.grupo as usize);
            self.c.ler(self.posicao(g), &mut b[de..fim])?;
        }
        if soma32(0, b.iter().copied()) != soma {
            return Err(Falha::Corrompido);
        }
        // 0xffff seguido de N quer dizer "os próximos N não mudam".
        let mut t = Vec::with_capacity(0x1_0000);
        let mut v = b.chunks(2).map(|x| u16_em(x, 0));
        while let Some(x) = v.next().filter(|_| t.len() < 0x1_0000) {
            match (x, if x == 0xffff { v.next() } else { None }) {
                (0xffff, Some(n)) => (0..n).for_each(|_| t.push(t.len() as u16)),
                _ => t.push(x),
            }
        }
        t.truncate(0x1_0000);
        while t.len() < 0x1_0000 {
            t.push(t.len() as u16);
        }
        self.maiusculas = t;
        Ok(())
    }

    // --- grupos ---

    fn posicao(&self, grupo: u32) -> u64 {
        self.g.dados + u64::from(grupo - 2) * self.g.grupo
    }

    fn existe(&self, grupo: u32) -> bool {
        (2..self.g.grupos + 2).contains(&grupo)
    }

    fn ocupado(&self, grupo: u32) -> bool {
        self.ocupados[(grupo - 2) as usize / 64] & 1 << ((grupo - 2) % 64) != 0
    }

    fn marcar(&mut self, grupo: u32, em_uso: bool) {
        let (p, bit) = ((grupo - 2) as usize / 64, 1 << ((grupo - 2) % 64));
        if em_uso {
            self.ocupados[p] |= bit;
        } else {
            self.ocupados[p] &= !bit;
        }
    }

    fn fim(&self) -> u32 {
        if self.exfat_e() { u32::MAX } else { 0x0fff_ffff }
    }

    fn valor(&mut self, grupo: u32) -> R<u32> {
        let mut b = [0; 4];
        self.c.ler(self.g.fat + u64::from(grupo) * 4, &mut b)?;
        Ok(u32_em(&b, 0) & self.fim())
    }

    /// Grupo que vem depois deste no arquivo; `None` se é o último.
    fn seguinte(&mut self, grupo: u32) -> R<Option<u32>> {
        if self.cortes.contains(&grupo) {
            return Ok(None);
        }
        match self.valor(grupo)? {
            v if v >= self.fim() - 7 => Ok(None),
            v if self.existe(v) => Ok(Some(v)),
            _ => Err(Falha::Corrompido),
        }
    }

    fn ligar(&mut self, grupo: u32, v: u32) -> R<()> {
        let onde = self.g.fat + u64::from(grupo) * 4;
        let mut b = [0; 4];
        self.c.ler(onde, &mut b)?;
        // Os quatro bits altos do FAT32 são reservados e ficam como estavam.
        let v = v & self.fim() | u32_em(&b, 0) & !self.fim();
        for i in 0..self.g.fats {
            self.c.gravar(onde + i * self.g.tamanho_fat, &v.to_le_bytes(), Classe::Mapa)?;
        }
        Ok(())
    }

    /// Marca o grupo no mapa de uso do disco.
    fn anotar_uso(&mut self, grupo: u32, em_uso: bool) -> R<()> {
        self.marcar(grupo, em_uso);
        if self.exfat_e() {
            let i = grupo - 2;
            let g = self.mapa[(u64::from(i / 8) / self.g.grupo) as usize];
            let onde = self.posicao(g) + u64::from(i / 8) % self.g.grupo;
            let mut b = [0; 1];
            self.c.ler(onde, &mut b)?;
            let bit = 1 << (i % 8);
            b[0] = if em_uso { b[0] | bit } else { b[0] & !bit };
            self.c.gravar(onde, &b, Classe::Mapa)?;
        }
        Ok(())
    }

    /// Todos os grupos de um arquivo, em ordem.
    fn cadeia(&mut self, primeiro: u32, contiguo: bool, tamanho: u64) -> R<Vec<u32>> {
        if primeiro == 0 {
            return if tamanho == 0 { Ok(Vec::new()) } else { Err(Falha::Corrompido) };
        }
        if !self.existe(primeiro) {
            return Err(Falha::Corrompido);
        }
        if contiguo {
            let n = tamanho.div_ceil(self.g.grupo);
            if u64::from(primeiro) + n > u64::from(self.g.grupos) + 2 {
                return Err(Falha::Corrompido);
            }
            return Ok((primeiro..primeiro + n as u32).collect());
        }
        let mut v = vec![primeiro];
        while let Some(g) = self.seguinte(v[v.len() - 1])? {
            // Mais grupos do que existem: a sequência dá voltas.
            if v.len() >= self.g.grupos as usize {
                return Err(Falha::Corrompido);
            }
            v.push(g);
        }
        Ok(v)
    }

    fn pegar_grupo(&mut self, depois: u32) -> R<u32> {
        let n = self.g.grupos;
        let inicio = if depois >= 2 { depois - 1 } else { self.proximo } % n;
        let palavras = self.ocupados.len() as u32;
        let (p, bit) = (inicio / 64, inicio % 64);
        let achado = (0..=palavras).find_map(|k| {
            let i = (p + k) % palavras;
            // Na primeira palavra, só do bit em diante; na última volta, ela inteira.
            let livres = !self.ocupados[i as usize] & if k == 0 { u64::MAX << bit } else { u64::MAX };
            (livres != 0).then(|| i * 64 + livres.trailing_zeros())
        });
        let g = achado.ok_or(Falha::Cheio)? + 2;
        self.anotar_uso(g, true)?;
        self.livres -= 1;
        self.proximo = g - 1;
        Ok(g)
    }

    /// Garante espaço antes de começar, para não deixar nada pela metade.
    fn cabe(&mut self, grupos: u64) -> R<()> {
        if grupos > self.livres.into() && !self.a_soltar.is_empty() {
            self.levar()?;
        }
        if grupos > self.livres.into() { Err(Falha::Cheio) } else { Ok(()) }
    }

    /// Acrescenta `n` grupos ao fim de uma sequência.
    fn esticar(&mut self, grupos: &mut Vec<u32>, n: u64) -> R<()> {
        self.cabe(n)?;
        for _ in 0..n {
            let ultimo = grupos.last().copied().unwrap_or(0);
            let novo = self.pegar_grupo(ultimo)?;
            self.ligar(novo, self.fim())?;
            if ultimo != 0 {
                self.ligar(ultimo, novo)?;
                self.cortes.remove(&ultimo);
            }
            grupos.push(novo);
        }
        Ok(())
    }

    fn largar_grupos(&mut self, grupos: &[u32]) {
        self.a_soltar.extend_from_slice(grupos);
        for g in grupos {
            self.cortes.remove(g);
        }
    }

    /// Solta o espaço dos pedaços desconhecidos de um item que saiu.
    fn largar_extras(&mut self, i: &Item) {
        for e in &i.extras {
            // Uma sequência quebrada fica para o conserto.
            if let Ok(g) = self.cadeia(e.primeiro, e.contiguo, e.tamanho) {
                self.largar_grupos(&g);
            }
        }
    }

    // --- pastas ---

    fn raiz(&self) -> Item {
        Item {
            nome: Vec::new(), curto: [b' '; 11], caixa: 0, lugares: Vec::new(), atributos: PASTA,
            primeiro: self.g.raiz, tamanho: 0, valido: 0, contiguo: false, datas: [0; 3], extras: Vec::new(),
        }
    }

    fn maiuscula(&self, c: u16) -> u16 {
        if let Some(m) = self.maiusculas.get(usize::from(c)) {
            return *m;
        }
        let Some(x) = char::from_u32(c.into()) else { return c };
        let mut m = x.to_uppercase();
        match (m.next(), m.next()) {
            (Some(m), None) if u32::from(m) < 0x1_0000 => u32::from(m) as u16,
            _ => c,
        }
    }

    pub(crate) fn mesmo_nome(&self, a: &[u16], b: &[u16]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| self.maiuscula(*a) == self.maiuscula(*b))
    }

    fn resumo_do_nome(&self, nome: &[u16]) -> u16 {
        let bytes = nome.iter().flat_map(|c| self.maiuscula(*c).to_le_bytes());
        bytes.fold(0, |s: u16, b| s.rotate_right(1).wrapping_add(b.into()))
    }

    fn grupos_da_pasta(&mut self, p: &Item) -> R<Vec<u32>> {
        if p.primeiro == 0 {
            // O FAT32 usa zero para a raiz no "..".
            return Err(Falha::Corrompido);
        }
        self.cadeia(p.primeiro, p.contiguo, p.tamanho)
    }

    fn ler_pasta(&mut self, grupos: &[u32]) -> R<Conteudo> {
        let mut r = Conteudo::default();
        let mut parte: Vec<(u64, [u8; SLOT])> = Vec::new();
        let mut depois_do_fim = None;
        let mut b = vec![0; self.g.grupo.min(4096) as usize];
        'tudo: for g in grupos {
            let inicio = self.posicao(*g);
            for de in (0..self.g.grupo).step_by(b.len()) {
                self.c.ler(inicio + de, &mut b)?;
                for (i, s) in b.as_chunks::<SLOT>().0.iter().enumerate() {
                    let onde = inicio + de + (i * SLOT) as u64;
                    if let Some(n) = &mut depois_do_fim {
                        r.lugares.push((onde, true));
                        *n += 1;
                        if *n > FOLGA_NA_PASTA {
                            break 'tudo;
                        }
                        continue;
                    }
                    let livre = if self.exfat_e() { s[0] & 0x80 == 0 } else { matches!(s[0], 0 | 0xe5) };
                    r.lugares.push((onde, livre));
                    if s[0] == 0 {
                        depois_do_fim = Some(0);
                    }
                    if self.exfat_e() {
                        self.juntar_exfat(&mut r, &mut parte, onde, s, livre);
                    } else {
                        Self::juntar_fat(&mut r, &mut parte, onde, s, livre);
                    }
                }
            }
        }
        r.orfaos.extend(parte.iter().map(|p| p.0));
        Ok(r)
    }

    fn juntar_fat(r: &mut Conteudo, parte: &mut Vec<(u64, [u8; SLOT])>, onde: u64, s: &[u8; SLOT], livre: bool) {
        if !livre && s[11] & 0x3f == NOME_LONGO {
            // O pedaço com o fim do nome vem primeiro e tem o bit 6.
            let segue = parte.last().is_some_and(|p| p.1[0] & 0x3f == s[0] + 1 && p.1[13] == s[13]);
            if s[0] & 0x40 != 0 || !segue {
                r.orfaos.extend(parte.drain(..).map(|p| p.0));
            }
            parte.push((onde, *s));
            return;
        }
        let nomes = core::mem::take(parte);
        let curto: [u8; 11] = s[..11].try_into().expect("onze bytes");
        let inteiro = !livre
            && nomes.first().is_some_and(|p| p.1[0] & 0x40 != 0)
            && nomes.last().is_some_and(|p| p.1[0] & 0x3f == 1)
            && nomes.iter().all(|p| p.1[13] == soma_do_curto(&curto));
        if !inteiro {
            r.orfaos.extend(nomes.iter().map(|p| p.0));
        }
        let atributos = u16::from(s[11] & 0xbf);
        if livre || atributos & ROTULO != 0 || s[0] == b'.' {
            return;
        }
        let nome = if inteiro {
            let letras = nomes.iter().rev().flat_map(|p| POSICOES_LONGO.map(|i| u16_em(&p.1, i)));
            letras.take_while(|c| *c != 0).collect()
        } else {
            curto_em_texto(&curto, s[12])
        };
        let mut lugares: Vec<u64> = if inteiro { nomes.iter().map(|p| p.0).collect() } else { Vec::new() };
        lugares.push(onde);
        let tamanho = if atributos & PASTA != 0 { 0 } else { u32_em(s, 28).into() };
        r.itens.push(Item {
            nome, curto, caixa: s[12], lugares, atributos,
            primeiro: u32::from(u16_em(s, 20)) << 16 | u32::from(u16_em(s, 26)),
            tamanho, valido: tamanho, contiguo: false,
            datas: [
                data_de(u32::from(u16_em(s, 16)) << 16 | u32::from(u16_em(s, 14)), s[13]),
                data_de(u32::from(u16_em(s, 18)) << 16, 0),
                data_de(u32::from(u16_em(s, 24)) << 16 | u32::from(u16_em(s, 22)), 0),
            ],
            extras: Vec::new(),
        });
    }

    fn juntar_exfat(&self, r: &mut Conteudo, parte: &mut Vec<(u64, [u8; SLOT])>, onde: u64, s: &[u8; SLOT], livre: bool) {
        // Os secundários têm o bit 6; qualquer outra coisa interrompe a descrição.
        let secundario = !livre && s[0] & 0x40 != 0;
        // Principal que não conhecemos e que podemos ignorar, com os secundários dele.
        let alheio = |s: &[u8; SLOT]| s[0] & 0xe0 == 0xa0;
        if !secundario {
            let velho = core::mem::take(parte);
            if !velho.first().is_some_and(|p| alheio(&p.1)) {
                r.orfaos.extend(velho.iter().map(|p| p.0));
            }
            if !livre && alheio(s) {
                r.alheios.extend(Extra::de(s, s[4]));
            }
            if !livre && (s[0] == 0x85 || alheio(s) && s[1] > 0) {
                parte.push((onde, *s));
            }
            return;
        }
        if parte.is_empty() {
            return r.orfaos.push(onde);
        }
        parte.push((onde, *s));
        if parte.len() <= usize::from(parte[0].1[1]) {
            return;
        }
        let parte = core::mem::take(parte);
        if alheio(&parte[0].1) {
            return r.alheios.extend(parte[1..].iter().filter_map(|p| Extra::de(&p.1, p.1[1])));
        }
        let slots: Vec<[u8; SLOT]> = parte.iter().map(|p| p.1).collect();
        let lugares: Vec<u64> = parte.iter().map(|p| p.0).collect();
        let n = usize::from(slots[1][3]);
        let certo = slots[1][0] == 0xc0
            && (1..=MAXIMO_NOME).contains(&n)
            && slots.len() >= 2 + n.div_ceil(15)
            && slots[2..2 + n.div_ceil(15)].iter().all(|s| s[0] == 0xc1);
        if !certo {
            return r.orfaos.extend(lugares);
        }
        let nome: Vec<u16> =
            slots[2..].iter().filter(|s| s[0] == 0xc1).flat_map(|s| s[2..].chunks(2)).take(n).map(|x| u16_em(x, 0)).collect();
        // Uma descrição dividida entre dois setores pode ter sido gravada só em parte. O nome
        // certo basta para confiar nela.
        if soma_da_descricao(&slots) != u16_em(&slots[0], 2) && self.resumo_do_nome(&nome) != u16_em(&slots[1], 4) {
            return r.orfaos.extend(lugares);
        }
        let tamanho = u64_em(&slots[1], 24);
        r.itens.push(Item {
            nome, curto: [b' '; 11], caixa: 0, lugares,
            atributos: u16_em(&slots[0], 4),
            primeiro: u32_em(&slots[1], 20),
            tamanho,
            valido: u64_em(&slots[1], 8).min(tamanho),
            contiguo: slots[1][1] & 2 != 0,
            datas: [(8, slots[0][20], 22), (16, 0, 24), (12, slots[0][21], 23)]
                .map(|(onde, centesimos, fuso)| self.no_meu_fuso(data_de(u32_em(&slots[0], onde), centesimos), slots[0][fuso])),
            // Os dispensáveis têm também o bit 5.
            extras: slots[2..].iter().filter(|s| s[0] & 0x20 != 0).filter_map(|s| Extra::de(s, s[1])).collect(),
        });
    }

    fn itens_de(&mut self, pasta: &Item) -> R<Vec<Item>> {
        if let Some(n) = &self.ntfs {
            return n.n.listar(&mut self.c, pasta.primeiro);
        }
        let g = self.grupos_da_pasta(pasta)?;
        Ok(self.ler_pasta(&g)?.itens)
    }

    fn achar(&mut self, pasta: &Item, nome: &[u16]) -> R<Option<Item>> {
        if let Some(n) = &self.ntfs {
            return n.n.achar(&mut self.c, pasta.primeiro, nome);
        }
        let itens = self.itens_de(pasta)?;
        let fat = !self.exfat_e();
        let i = itens.into_iter().find(|i| {
            self.mesmo_nome(&i.nome, nome) || fat && self.mesmo_nome(&curto_em_texto(&i.curto, 0), nome)
        });
        Ok(i.map(|i| self.atual(i)))
    }

    /// O item como está na memória, se alguém o tem aberto.
    fn atual(&self, i: Item) -> Item {
        let no = self.nos.values().find(|n| n.item.chave() == i.chave() && !n.apagado);
        no.map_or(i, |n| n.item.clone())
    }

    fn partes(caminho: &str) -> impl Iterator<Item = &str> {
        caminho.split(['\\', '/']).filter(|p| !p.is_empty())
    }

    /// Pastas do caminho, da raiz até a de cima, e o último nome (vazio para a própria raiz).
    fn seguir(&mut self, caminho: &str) -> R<(Vec<Item>, Vec<u16>)> {
        let mut nomes: Vec<Vec<u16>> = Self::partes(caminho).map(|p| p.encode_utf16().collect()).collect();
        let ultimo = nomes.pop().unwrap_or_default();
        let mut pastas = vec![self.raiz()];
        for n in nomes {
            let p = self.achar(&pastas[pastas.len() - 1].clone(), &n)?;
            if p.as_ref().is_some_and(|p| self.nos.values().any(|x| x.condenado && !x.apagado && x.item.chave() == p.chave())) {
                return Err(Falha::AcessoNegado);
            }
            let p = p.filter(Item::pasta).ok_or(Falha::CaminhoInexistente)?;
            if p.atributos & ntfs::REDIRECIONADO != 0 && self.ntfs.is_some() {
                return Err(Falha::SemAcesso);
            }
            pastas.push(p);
        }
        Ok((pastas, ultimo))
    }

    /// Caminho de um item, dadas as pastas da raiz até a de cima.
    fn juntar(pastas: &[Item], item: &Item) -> Vec<u16> {
        let nomes: Vec<&[u16]> = pastas.iter().skip(1).chain([item]).map(|p| &p.nome[..]).collect();
        nomes.join(&u16::from(b'\\'))
    }

    /// Caminho de um item aberto, com as letras como estão no disco.
    pub fn caminho(&self, n: u32) -> &[u16] {
        &self.no(n).caminho
    }

    fn conferir_nome(n: &[u16]) -> R<()> {
        let ruim = |c: &u16| *c < 32 || u8::try_from(*c).is_ok_and(|c| b"\"*/:<>?\\|".contains(&c));
        let pontos = n.iter().all(|c| *c == u16::from(b'.'));
        if n.is_empty() || n.len() > MAXIMO_NOME || pontos || n.iter().any(ruim) {
            return Err(Falha::NomeInvalido);
        }
        Ok(())
    }

    /// Nome curto que ainda não existe na pasta e, se ele basta sem nome longo, quais partes são
    /// minúsculas.
    fn nome_curto(&self, nome: &[u16], itens: &[Item]) -> R<([u8; 11], Option<u8>)> {
        const ACEITOS: &[u8] = b"$%'-_@~`!(){}^#&";
        let ponto = nome.iter().rposition(|c| *c == u16::from(b'.')).filter(|p| *p > 0);
        let (base, extensao) = nome.split_at(ponto.unwrap_or(nome.len()));
        let mut mudou = false;
        let mut limpar = |v: &[u16], n: usize| -> Vec<u8> {
            let mut r = Vec::new();
            for c in v {
                let b = u8::try_from(*c).unwrap_or(0);
                let maiuscula = b.to_ascii_uppercase();
                if b == b' ' || b == b'.' {
                    mudou = true;
                } else if maiuscula.is_ascii_alphanumeric() || ACEITOS.contains(&b) {
                    r.push(maiuscula);
                } else {
                    mudou = true;
                    r.push(b'_');
                }
            }
            mudou |= r.len() > n;
            r.truncate(n);
            r
        };
        let depois = extensao.get(1..).unwrap_or(&[]);
        let mut caixa = 0;
        let mut misturado = false;
        for (parte, bit) in [(base, 8), (depois, 0x10)] {
            let tem = |f: fn(&u8) -> bool| parte.iter().any(|c| u8::try_from(*c).is_ok_and(|c| f(&c)));
            if tem(u8::is_ascii_lowercase) {
                caixa |= bit;
                misturado |= tem(u8::is_ascii_uppercase);
            }
        }
        let base = limpar(base, 8);
        let extensao = limpar(depois, 3);
        let montar = |base: &[u8]| {
            let mut c = [b' '; 11];
            c[..base.len()].copy_from_slice(base);
            c[8..8 + extensao.len()].copy_from_slice(&extensao);
            c
        };
        let usado = |c: &[u8; 11]| itens.iter().any(|i| i.curto == *c);
        let simples = montar(&base);
        if !mudou && !base.is_empty() && !usado(&simples) {
            return Ok((simples, (!misturado).then_some(caixa)));
        }
        for n in 1..1_000_000u32 {
            let mut cauda = Vec::new();
            let mut m = n;
            while m > 0 {
                cauda.insert(0, b'0' + (m % 10) as u8);
                m /= 10;
            }
            cauda.insert(0, b'~');
            let mut b = base[..base.len().min(8 - cauda.len())].to_vec();
            b.extend(cauda);
            let c = montar(&b);
            if !usado(&c) {
                return Ok((c, None));
            }
        }
        Err(Falha::Cheio)
    }

    /// Pedaços de 32 bytes que descrevem um item novo.
    fn descrever(&self, i: &Item, so_curto: bool) -> Vec<[u8; SLOT]> {
        let mut v = Vec::new();
        if self.exfat_e() {
            let mut a = [0; SLOT];
            a[0] = 0x85;
            a[1] = 1 + i.nome.len().div_ceil(15) as u8;
            let mut b = [0; SLOT];
            (b[0], b[3]) = (0xc0, i.nome.len() as u8);
            por(&mut b, 4, &self.resumo_do_nome(&i.nome).to_le_bytes());
            v.extend([a, b]);
            for parte in i.nome.chunks(15) {
                let mut s = [0; SLOT];
                s[0] = 0xc1;
                parte.iter().enumerate().for_each(|(k, c)| por(&mut s, 2 + k * 2, &c.to_le_bytes()));
                v.push(s);
            }
        } else {
            let n = if so_curto { 0 } else { i.nome.len().div_ceil(13) };
            for k in (1..=n).rev() {
                let mut s = [0; SLOT];
                (s[0], s[11], s[13]) = (k as u8 | if k == n { 0x40 } else { 0 }, NOME_LONGO, soma_do_curto(&i.curto));
                for (j, onde) in POSICOES_LONGO.into_iter().enumerate() {
                    let p = (k - 1) * 13 + j;
                    // Um zero depois do fim e o resto com tudo ligado.
                    let c = i.nome.get(p).copied().unwrap_or(if p == i.nome.len() { 0 } else { 0xffff });
                    por(&mut s, onde, &c.to_le_bytes());
                }
                v.push(s);
            }
            let mut s = [0; SLOT];
            por(&mut s, 0, &i.curto);
            s[12] = if so_curto { i.caixa } else { 0 };
            v.push(s);
        }
        self.completar(&mut v, i);
        v
    }

    /// Escreve na descrição o que pode mudar em um item.
    fn completar(&self, v: &mut [[u8; SLOT]], i: &Item) {
        let datas = i.datas.map(numero_de);
        if self.exfat_e() {
            por(&mut v[0], 4, &i.atributos.to_le_bytes());
            for (d, onde) in datas.iter().zip([8, 16, 12]) {
                por(&mut v[0], onde, &d.0.to_le_bytes());
            }
            (v[0][20], v[0][21]) = (datas[CRIADO].1, datas[GRAVADO].1);
            v[0][22..25].fill(self.fuso.map_or(0, |f| 0x80 | f as u8 & 0x7f));
            // Bit 0: pode ter grupos; bit 1: são seguidos.
            v[1][1] = 1 | if i.contiguo { 2 } else { 0 };
            por(&mut v[1], 8, &i.valido.to_le_bytes());
            por(&mut v[1], 20, &i.primeiro.to_le_bytes());
            por(&mut v[1], 24, &i.tamanho.to_le_bytes());
            let soma = soma_da_descricao(v);
            por(&mut v[0], 2, &soma.to_le_bytes());
        } else {
            let s = v.last_mut().expect("tem o nome curto");
            s[11] = i.atributos as u8;
            let metades = |d: u32| (((d >> 16) as u16).to_le_bytes(), (d as u16).to_le_bytes());
            let ((criado, criado_h), (gravado, gravado_h)) = (metades(datas[CRIADO].0), metades(datas[GRAVADO].0));
            s[13] = datas[CRIADO].1;
            por(s, 14, &criado_h);
            por(s, 16, &criado);
            por(s, 18, &metades(datas[ACESSADO].0).0);
            por(s, 20, &((i.primeiro >> 16) as u16).to_le_bytes());
            por(s, 22, &gravado_h);
            por(s, 24, &gravado);
            por(s, 26, &(i.primeiro as u16).to_le_bytes());
            let n = if i.pasta() { 0 } else { i.tamanho as u32 };
            por(s, 28, &n.to_le_bytes());
        }
    }

    /// Leva à pasta o que mudou em um item que já existe.
    fn atualizar(&mut self, i: &Item) -> R<()> {
        if i.lugares.is_empty() {
            return Ok(());
        }
        // No FAT32 só muda o último pedaço, então a troca é sempre inteira.
        let lugares = if self.exfat_e() { &i.lugares[..] } else { &i.lugares[i.lugares.len() - 1..] };
        let mut v = vec![[0; SLOT]; lugares.len()];
        for (s, onde) in v.iter_mut().zip(lugares) {
            self.c.ler(*onde, s)?;
        }
        self.completar(&mut v, i);
        for (s, onde) in v.iter().zip(lugares) {
            self.c.gravar(*onde, s, Classe::Pasta)?;
        }
        Ok(())
    }

    fn zerar_grupo(&mut self, grupo: u32) -> R<()> {
        let zeros = [0; 4096];
        let inicio = self.posicao(grupo);
        for de in (0..self.g.grupo).step_by(zeros.len()) {
            let n = (self.g.grupo - de).min(zeros.len() as u64) as usize;
            self.c.gravar(inicio + de, &zeros[..n], Classe::Dado)?;
        }
        Ok(())
    }

    /// Grava a descrição de `i` em lugares livres da pasta, que cresce se preciso.
    fn guardar(&mut self, pasta: &Item, i: &mut Item, so_curto: bool) -> R<()> {
        let v = self.descrever(i, so_curto);
        i.lugares = self.por_pedacos(pasta, &v)?;
        Ok(())
    }

    /// Grava pedaços seguidos na pasta e diz onde ficaram.
    fn por_pedacos(&mut self, pasta: &Item, v: &[[u8; SLOT]]) -> R<Vec<u64>> {
        let mut grupos = self.grupos_da_pasta(pasta)?;
        let mut lugares = self.ler_pasta(&grupos)?.lugares;
        let mut pasta = pasta.clone();
        // Uma descrição inteira no mesmo setor chega ao disco toda ou nada.
        let por_setor = 512 / SLOT;
        let seguidos = |l: &[(u64, bool)]| {
            let mut n = 0;
            l.iter().position(|x| {
                let inicio = v.len() <= por_setor && x.0 % 512 / SLOT as u64 + (v.len() as u64) > por_setor as u64;
                n = match (x.1, n) {
                    (false, _) => 0,
                    (true, 0) if inicio => 0,
                    (true, n) => n + 1,
                };
                n == v.len()
            })
        };
        let fim = loop {
            if let Some(f) = seguidos(&lugares) {
                break f;
            }
            if self.exfat_e() && !pasta.lugares.is_empty() && pasta.tamanho + self.g.grupo > 256 << 20 {
                return Err(Falha::Cheio);
            }
            self.cabe(1)?;
            self.desfazer_contiguo(&mut pasta, &grupos)?;
            self.esticar(&mut grupos, 1)?;
            let novo = grupos[grupos.len() - 1];
            self.zerar_grupo(novo)?;
            if self.exfat_e() && !pasta.lugares.is_empty() {
                pasta.tamanho += self.g.grupo;
                pasta.valido = pasta.tamanho;
                self.atualizar(&pasta)?;
            }
            for n in self.nos.values_mut().filter(|n| n.item.chave() == pasta.chave() && !n.apagado) {
                n.item = pasta.clone();
                n.grupos = grupos.clone();
            }
            let inicio = self.posicao(novo);
            let novos = (self.g.grupo / SLOT as u64).min(FOLGA_NA_PASTA as u64);
            lugares.extend((0..novos).map(|k| (inicio + k * SLOT as u64, true)));
        };
        let onde: Vec<u64> = lugares[fim + 1 - v.len()..=fim].iter().map(|l| l.0).collect();
        // O que se pulou deixa de marcar o fim, e o pedaço seguinte passa a marcar.
        let mut era_o_fim = false;
        for (e, _) in &lugares[..=fim] {
            let mut b = [0; 1];
            self.c.ler(*e, &mut b)?;
            if b[0] == 0 {
                era_o_fim = true;
                if !onde.contains(e) {
                    let livre = if self.exfat_e() { 5 } else { 0xe5 };
                    self.c.gravar(*e, &[livre], Classe::Pasta)?;
                }
            }
        }
        if let Some((e, true)) = lugares.get(fim + 1).filter(|_| era_o_fim) {
            self.c.gravar(*e, &[0; SLOT], Classe::Pasta)?;
        }
        // Nome de mais de um setor no FAT32: o pedaço que faz o arquivo existir vai por último.
        let ultimo_setor = onde[onde.len() - 1] / 512;
        let dividido = !self.exfat_e() && onde[0] / 512 != ultimo_setor;
        if dividido {
            self.levar()?;
        }
        for (s, e) in v.iter().zip(&onde).filter(|x| x.1 / 512 != ultimo_setor) {
            self.c.gravar(*e, s, Classe::Pasta)?;
        }
        if dividido {
            self.c.escrever(Classe::Pasta)?;
            self.c.barreira()?;
        }
        for (s, e) in v.iter().zip(&onde).filter(|x| x.1 / 512 == ultimo_setor) {
            self.c.gravar(*e, s, Classe::Pasta)?;
        }
        Ok(onde)
    }

    fn apagar_descricao(&mut self, lugares: &[u64]) -> R<()> {
        let Some(ultimo) = lugares.last().map(|e| e / 512) else { return Ok(()) };
        // No FAT32, o pedaço que faz o arquivo existir sai primeiro; sem o resto, ele voltaria com
        // o nome curto.
        let dividido = !self.exfat_e() && lugares[0] / 512 != ultimo;
        if dividido {
            self.levar()?;
        }
        for do_ultimo in [true, false] {
            for e in lugares.iter().filter(|e| (*e / 512 == ultimo) == do_ultimo) {
                let mut b = [0; 1];
                self.c.ler(*e, &mut b)?;
                b[0] = if self.exfat_e() { b[0] & 0x7f } else { 0xe5 };
                self.c.gravar(*e, &b, Classe::Pasta)?;
            }
            if do_ultimo && dividido {
                self.c.escrever(Classe::Pasta)?;
                self.c.barreira()?;
            }
        }
        Ok(())
    }

    /// Põe na tabela os grupos que só eram seguidos, para o arquivo poder crescer.
    fn desfazer_contiguo(&mut self, i: &mut Item, grupos: &[u32]) -> R<()> {
        if core::mem::take(&mut i.contiguo) {
            for (k, g) in grupos.iter().enumerate() {
                self.ligar(*g, grupos.get(k + 1).copied().unwrap_or(self.fim()))?;
            }
        }
        Ok(())
    }

    // --- o que os programas usam ---

    pub fn so_leitura(&mut self) -> bool {
        // Se nem isso se consegue ler, também não se grava.
        self.ntfs.as_mut().is_some_and(|e| !e.aceita(&mut self.c).unwrap_or(false))
    }

    /// As mudanças em NTFS passam por aqui; o resto deste arquivo trata do FAT32 e do exFAT.
    fn no_ntfs(&mut self) -> Option<Escrita<'_, D>> {
        let agora = self.agora.desde_1601();
        self.ntfs.as_mut().map(|e| Escrita { c: &mut self.c, e, agora })
    }

    /// Relê o que uma mudança em NTFS trocou em um arquivo aberto.
    fn reler(&mut self, n: u32) -> R<()> {
        let (Some(e), Some(no)) = (&self.ntfs, self.nos.get_mut(&n)) else { return Ok(()) };
        no.dados = e.n.abrir_item(&mut self.c, &mut no.item)?;
        Ok(())
    }

    pub fn formato(&self) -> Formato {
        self.g.formato
    }

    /// Bytes livres e o total.
    pub fn espaco(&self) -> (u64, u64) {
        let livres = self.ntfs.as_ref().map_or(self.livres, |e| e.n.livres);
        let livres = u64::from(livres) + self.a_soltar.len() as u64;
        (livres * self.g.grupo, u64::from(self.g.grupos) * self.g.grupo)
    }

    /// Blocos de 4 KiB que o cache ocupa.
    pub fn blocos(&self) -> usize {
        self.c.blocos()
    }

    /// Deixa o cache com até cerca de tantos blocos.
    pub fn mudar_cache(&mut self, maximo: usize) {
        self.c.mudar_maximo(maximo);
    }

    pub fn contas(&self) -> Contas {
        self.c.contas
    }

    pub fn disco(&mut self) -> &mut D {
        &mut self.c.disco().disco
    }

    /// O volume fica como estiver no disco, sem gravar o que falta.
    pub fn largar(self) -> D {
        self.c.largar().disco
    }

    /// Lembra um nome que saiu de uma pasta, e esquece os que ela tinha se ela mesma saiu.
    fn saiu(&mut self, pasta: u32, item: &Item) {
        let agora = self.agora.desde_1601();
        self.saidas.retain(|s| {
            agora.abs_diff(s.quando) < VALE_A_SAIDA && !(item.pasta() && s.pasta == item.primeiro)
        });
        if self.saidas.len() >= MAXIMO_SAIDAS {
            self.saidas.remove(0);
        }
        self.saidas.push(Saida { pasta, nome: item.nome.clone(), criado: item.datas[CRIADO], curto: item.curto, quando: agora });
    }

    /// O que um nome recém-posto na pasta recebe de quem o tinha há pouco.
    fn herdado(&mut self, pasta: u32, nome: &[u16]) -> Option<Saida> {
        let agora = self.agora.desde_1601();
        let i = self.saidas.iter().rposition(|s| {
            s.pasta == pasta && agora.abs_diff(s.quando) < VALE_A_SAIDA && self.mesmo_nome(&s.nome, nome)
        })?;
        Some(self.saidas.remove(i))
    }

    fn novo_no(&mut self, mut item: Item, caminho: Vec<u16>) -> R<u32> {
        let mut dados = None;
        let grupos = if let Some(n) = &self.ntfs {
            dados = n.n.abrir_item(&mut self.c, &mut item)?;
            Vec::new()
        } else {
            self.cadeia(item.primeiro, item.contiguo, if item.pasta() && !self.exfat_e() { 0 } else { item.tamanho })?
        };
        self.proximo_no += 1;
        self.nos.insert(self.proximo_no, No { item, caminho, dados, grupos, aberturas: 1, mudou: false, apagado: false, condenado: false, na_memoria: 0, programa: false });
        Ok(self.proximo_no)
    }

    fn no(&self, n: u32) -> &No {
        self.nos.get(&n).expect("nó aberto")
    }

    pub fn abrir(&mut self, caminho: &str) -> R<u32> {
        let (pastas, nome) = self.seguir(caminho)?;
        let pasta = pastas.last().expect("tem a raiz").clone();
        let pastas_do_caminho = if nome.is_empty() { Vec::new() } else { pastas };
        let item = if nome.is_empty() { pasta } else {
            // Um nome que não poderia existir é outro erro.
            let falta = |_| Self::conferir_nome(&nome).err().unwrap_or(Falha::NaoExiste);
            self.achar(&pasta, &nome)?.ok_or(()).map_err(falta)?
        };
        let chave = item.chave();
        if let Some((n, no)) = self.nos.iter_mut().find(|n| n.1.item.chave() == chave && !n.1.apagado) {
            // Outro nome do mesmo arquivo: apagar ou mover por um mexeria no outro.
            if self.ntfs.is_some() && (no.item.lugares != item.lugares || no.item.nome != item.nome) {
                return Err(Falha::EmUso);
            }
            no.aberturas += 1;
            return Ok(*n);
        }
        let caminho = Self::juntar(&pastas_do_caminho, &item);
        self.novo_no(item, caminho)
    }

    /// Cria e abre. O nome não pode existir.
    pub fn criar(&mut self, caminho: &str, atributos: u16) -> R<u32> {
        self.criar_com(caminho, atributos, None)
    }

    /// O mesmo, com as permissões na forma binária, que só o NTFS guarda.
    pub fn criar_com(&mut self, caminho: &str, atributos: u16, descritor: Option<&[u8]>) -> R<u32> {
        if self.ntfs.is_none() {
            self.folga()?;
        }
        let (pastas, nome) = self.seguir(caminho)?;
        let pasta = pastas.last().expect("tem a raiz").clone();
        if nome.is_empty() {
            return Err(Falha::JaExiste);
        }
        Self::conferir_nome(&nome)?;
        if self.achar(&pasta, &nome)?.is_some() {
            return Err(Falha::JaExiste);
        }
        if let Some(mut e) = self.no_ntfs() {
            let numero = e.criar(pasta.primeiro, &nome, atributos, descritor)?;
            let hora = self.agora.desde_1601();
            let item = Item::do_ntfs(nome, atributos, (pasta.primeiro, numero), 0, [hora; 3]);
            let caminho = Self::juntar(&pastas, &item);
            return self.novo_no(item, caminho);
        }
        self.sujar()?;
        let agora = self.agora.desde_1601();
        let mut item = Item {
            nome, curto: [b' '; 11], caixa: 0, lugares: Vec::new(), atributos, primeiro: 0, tamanho: 0,
            valido: 0, contiguo: false, datas: [CRIADO, ACESSADO, GRAVADO].map(|q| self.guardavel(q, agora)), extras: Vec::new(),
        };
        let mut grupos = Vec::new();
        if item.pasta() {
            // Um para ela e talvez outro para a de cima.
            self.cabe(2)?;
            self.esticar(&mut grupos, 1)?;
            item.primeiro = grupos[0];
            self.zerar_grupo(grupos[0])?;
            if self.exfat_e() {
                (item.tamanho, item.valido) = (self.g.grupo, self.g.grupo);
            } else {
                let cima = if pasta.lugares.is_empty() { 0 } else { pasta.primeiro };
                for (k, (nome, g)) in [(b".          ", grupos[0]), (b"..         ", cima)].into_iter().enumerate() {
                    let i = Item { curto: *nome, caixa: 0, primeiro: g, atributos: PASTA, ..item.clone() };
                    let s = self.descrever(&i, true)[0];
                    self.c.gravar(self.posicao(grupos[0]) + (k * SLOT) as u64, &s, Classe::Dado)?;
                }
            }
        }
        let antigo = if item.pasta() { None } else { self.herdado(pasta.primeiro, &item.nome) };
        if let Some(s) = &antigo {
            item.datas[CRIADO] = s.criado;
        }
        let r = self.por_na_pasta(&pasta, &mut item, 0, antigo.map(|s| s.curto));
        if let Err(e) = r {
            self.largar_grupos(&grupos);
            return Err(e);
        }
        self.proximo_no += 1;
        let caminho = Self::juntar(&pastas, &item);
        self.nos.insert(self.proximo_no, No { item, caminho, dados: None, grupos, aberturas: 1, mudou: false, apagado: false, condenado: false, na_memoria: 0, programa: false });
        Ok(self.proximo_no)
    }

    /// `sai` é a chave do item que está mudando de nome, cujo nome curto fica livre.
    fn por_na_pasta(&mut self, pasta: &Item, item: &mut Item, sai: u64, preferido: Option<[u8; 11]>) -> R<()> {
        let mut so_curto = false;
        if !self.exfat_e() {
            let g = self.grupos_da_pasta(pasta)?;
            let mut itens = self.ler_pasta(&g)?.itens;
            itens.retain(|i| i.chave() != sai);
            let (curto, caixa) = self.nome_curto(&item.nome, &itens)?;
            (item.curto, item.caixa, so_curto) = (curto, caixa.unwrap_or(0), caixa.is_some());
            // Só quando já haveria um nome curto à parte.
            if let Some(p) = preferido.filter(|p| !so_curto && p[0] != b' ' && !itens.iter().any(|i| i.curto == *p)) {
                item.curto = p;
            }
        }
        self.guardar(pasta, item, so_curto)
    }

    /// O conteúdo de um arquivo já aberto passa a ser usado pela memória.
    pub fn segurar(&mut self, n: u32, programa: bool) {
        let no = self.nos.get_mut(&n).expect("nó aberto");
        no.na_memoria += 1;
        no.programa |= programa;
        no.aberturas += 1;
    }

    /// Desfaz `segurar`. Quem chama ainda precisa fechar.
    pub fn desligar_da_memoria(&mut self, n: u32, programa: bool) {
        let no = self.nos.get_mut(&n).expect("nó aberto");
        no.na_memoria -= 1;
        no.programa &= !programa;
    }

    pub fn fechar(&mut self, n: u32) -> R<()> {
        let no = self.nos.get_mut(&n).expect("nó aberto");
        no.aberturas -= 1;
        if no.aberturas > 0 {
            return Ok(());
        }
        let no = self.nos.remove(&n).expect("conferido");
        if let Some(mut e) = self.no_ntfs() {
            return if no.apagado { e.soltar(no.item.primeiro) } else { Ok(()) };
        }
        if no.apagado {
            self.largar_grupos(&no.grupos);
            self.largar_extras(&no.item);
        } else if no.mudou {
            self.atualizar(&no.item)?;
        }
        Ok(())
    }

    pub fn item(&self, n: u32) -> &Item {
        &self.no(n).item
    }

    pub fn condenar(&mut self, n: u32, sim: bool) {
        self.nos.get_mut(&n).expect("nó aberto").condenado = sim;
    }

    /// Já não tem nome; existe só para quem o tem aberto.
    pub fn apagado(&self, n: u32) -> bool {
        self.no(n).apagado
    }

    pub fn condenado(&self, n: u32) -> bool {
        self.no(n).condenado
    }

    /// Quantas vezes o arquivo está aberto.
    pub fn aberturas(&self, n: u32) -> u32 {
        self.no(n).aberturas
    }

    /// Se algo dentro desta pasta, em qualquer nível, está aberto.
    pub fn abertos_dentro(&mut self, n: u32) -> R<bool> {
        let abertos: Vec<u64> = self.nos.values().filter(|x| !x.apagado).map(|x| x.item.chave()).collect();
        let mut fila = vec![self.no(n).item.clone()];
        while let Some(p) = fila.pop() {
            for i in self.itens_de(&p)? {
                if abertos.contains(&i.chave()) {
                    return Ok(true);
                }
                if i.pasta() {
                    fila.push(i);
                }
            }
        }
        Ok(false)
    }

    pub fn listar(&mut self, n: u32) -> R<Vec<Item>> {
        if !self.no(n).item.pasta() {
            return Err(Falha::NaoEPasta);
        }
        if self.ntfs.is_some() {
            return self.itens_de(&self.no(n).item.clone());
        }
        let g = self.no(n).grupos.clone();
        Ok(self.ler_pasta(&g)?.itens.into_iter().map(|i| self.atual(i)).collect())
    }

    /// Trechos seguidos do disco que guardam `n` bytes a partir de `pos`.
    fn trechos(&self, grupos: &[u32], pos: u64, n: u64) -> Vec<(u64, u64)> {
        let mut v: Vec<(u64, u64)> = Vec::new();
        let (mut p, fim) = (pos, pos + n);
        while p < fim {
            let dentro = p % self.g.grupo;
            let onde = self.posicao(grupos[(p / self.g.grupo) as usize]) + dentro;
            let m = (self.g.grupo - dentro).min(fim - p);
            match v.last_mut() {
                Some(u) if u.0 + u.1 == onde => u.1 += m,
                _ => v.push((onde, m)),
            }
            p += m;
        }
        v
    }

    /// Devolve quantos bytes leu; menos que o pedido só no fim do arquivo.
    pub fn ler(&mut self, n: u32, pos: u64, b: &mut [u8]) -> R<usize> {
        let no = self.no(n);
        if no.item.pasta() {
            return Err(Falha::EPasta);
        }
        let total = no.item.tamanho.saturating_sub(pos).min(b.len() as u64);
        if let Some(x) = &self.ntfs {
            let d = self.nos.get_mut(&n).and_then(|n| n.dados.as_mut()).ok_or(Falha::Corrompido)?;
            x.n.ler(&mut self.c, d, pos, &mut b[..total as usize])?;
            return Ok(total as usize);
        }
        let gravados = no.item.valido.saturating_sub(pos).min(total);
        if (no.grupos.len() as u64) * self.g.grupo < pos.saturating_add(gravados) && gravados > 0 {
            return Err(Falha::Corrompido);
        }
        let mut feito = 0;
        for (onde, m) in self.trechos(&no.grupos, pos, gravados) {
            self.c.ler(onde, &mut b[feito..feito + m as usize])?;
            feito += m as usize;
        }
        b[feito..total as usize].fill(0);
        Ok(total as usize)
    }

    /// Traz para o cache o que provavelmente será lido em seguida.
    pub fn adiantar(&mut self, n: u32, pos: u64, quanto: u64) -> R<()> {
        let Some(no) = self.nos.get(&n) else { return Ok(()) };
        if let Some(x) = &self.ntfs {
            return no.dados.as_ref().map_or(Ok(()), |d| x.n.adiantar(&mut self.c, d, pos, quanto));
        }
        let quanto = no.item.valido.saturating_sub(pos).min(quanto);
        if no.item.pasta() || quanto == 0 || (no.grupos.len() as u64) * self.g.grupo < pos + quanto {
            return Ok(());
        }
        for (onde, m) in self.trechos(&no.grupos, pos, quanto) {
            self.c.trazer(onde / 512, (onde + m).div_ceil(512) - onde / 512)?;
        }
        Ok(())
    }

    fn maior(&self) -> u64 {
        if self.exfat_e() || self.ntfs.is_some() { i64::MAX as u64 } else { u32::MAX.into() }
    }

    /// Diz se dá para o arquivo chegar a `total` bytes.
    pub fn caber(&mut self, n: u32, total: u64) -> R<()> {
        if self.no(n).item.pasta() {
            return Err(Falha::SoArquivo);
        }
        if self.so_leitura() {
            return Err(Falha::SoLeitura);
        }
        if total > self.maior() {
            return Err(Falha::Grande);
        }
        if self.ntfs.is_some() {
            // Um arquivo com buracos pode ocupar menos, mas o que será gravado precisa caber.
            let faltam = total.saturating_sub(self.no(n).item.tamanho);
            return if faltam > self.espaco().0 { Err(Falha::Cheio) } else { Ok(()) };
        }
        self.cabe(total.div_ceil(self.g.grupo).saturating_sub(self.no(n).grupos.len() as u64))
    }

    /// Garante grupos para `total` bytes.
    fn garantir(&mut self, n: u32, total: u64) -> R<()> {
        let faltam = total.div_ceil(self.g.grupo).saturating_sub(self.no(n).grupos.len() as u64);
        if faltam == 0 {
            return Ok(());
        }
        self.cabe(faltam)?;
        let no = self.nos.get_mut(&n).expect("nó aberto");
        let (mut grupos, mut item) = (core::mem::take(&mut no.grupos), no.item.clone());
        let r = self.desfazer_contiguo(&mut item, &grupos).and_then(|_| self.esticar(&mut grupos, faltam));
        item.primeiro = grupos.first().copied().unwrap_or(0);
        let no = self.nos.get_mut(&n).expect("nó aberto");
        (no.grupos, no.item, no.mudou) = (grupos, item, true);
        r
    }

    fn escrever_em(&mut self, n: u32, pos: u64, b: &[u8]) -> R<()> {
        let mut feito = 0;
        for (onde, m) in self.trechos(&self.no(n).grupos, pos, b.len() as u64) {
            self.c.gravar(onde, &b[feito..feito + m as usize], Classe::Dado)?;
            feito += m as usize;
        }
        Ok(())
    }

    /// Zera do fim do que já foi gravado até `ate`.
    fn preencher(&mut self, n: u32, ate: u64) -> R<()> {
        let zeros = [0; 4096];
        while self.no(n).item.valido < ate {
            self.folga()?;
            let de = self.no(n).item.valido;
            let m = (4096 - de % 4096).min(ate - de);
            self.escrever_em(n, de, &zeros[..m as usize])?;
            let i = &mut self.nos.get_mut(&n).expect("nó aberto").item;
            i.valido = de + m;
            i.tamanho = i.tamanho.max(i.valido);
        }
        Ok(())
    }

    pub fn gravar(&mut self, n: u32, pos: u64, b: &[u8]) -> R<()> {
        if self.no(n).item.pasta() {
            return Err(Falha::EPasta);
        }
        if b.is_empty() {
            return Ok(());
        }
        let fim = pos.checked_add(b.len() as u64).filter(|f| *f <= self.maior()).ok_or(Falha::Grande)?;
        let numero = self.no(n).item.primeiro;
        if let Some(mut e) = self.no_ntfs() {
            e.gravar(numero, pos, b)?;
            return self.reler(n);
        }
        self.folga()?;
        self.sujar()?;
        self.garantir(n, fim)?;
        self.preencher(n, pos)?;
        self.escrever_em(n, pos, b)?;
        self.gravado_agora(n);
        let no = self.nos.get_mut(&n).expect("nó aberto");
        no.item.valido = no.item.valido.max(fim);
        no.item.tamanho = no.item.tamanho.max(fim);
        Ok(())
    }

    pub fn definir_tamanho(&mut self, n: u32, total: u64) -> R<()> {
        if self.no(n).item.pasta() {
            return Err(Falha::EPasta);
        }
        if total > self.maior() {
            return Err(Falha::Grande);
        }
        let antes = self.no(n).item.tamanho;
        let numero = self.no(n).item.primeiro;
        if let Some(mut e) = self.no_ntfs() {
            if total == antes { e.tocar(numero)? } else { e.redimensionar(numero, total)? }
            return self.reler(n);
        }
        if total == antes {
            return Ok(());
        }
        self.folga()?;
        self.sujar()?;
        if total > antes {
            self.garantir(n, total)?;
            // Só o exFAT sabe dizer "daqui em diante é zero".
            if !self.exfat_e() {
                self.preencher(n, total)?;
            }
        } else {
            let manter = total.div_ceil(self.g.grupo) as usize;
            let no = self.nos.get_mut(&n).expect("nó aberto");
            if manter < no.grupos.len() {
                let fora = no.grupos.split_off(manter);
                let contiguo = no.item.contiguo;
                let ultimo = no.grupos.last().copied();
                if ultimo.is_none() {
                    (no.item.primeiro, no.item.contiguo) = (0, false);
                }
                self.largar_grupos(&fora);
                if let Some(u) = ultimo.filter(|_| !contiguo) {
                    self.cortes.insert(u);
                }
            }
        }
        self.gravado_agora(n);
        let no = self.nos.get_mut(&n).expect("nó aberto");
        no.item.tamanho = total;
        no.item.valido = no.item.valido.min(total);
        Ok(())
    }

    pub fn gravado_agora(&mut self, n: u32) {
        let agora = self.agora.desde_1601();
        let datas = [ACESSADO, GRAVADO].map(|q| self.guardavel(q, agora));
        let no = self.nos.get_mut(&n).expect("nó aberto");
        ([no.item.datas[ACESSADO], no.item.datas[GRAVADO]], no.mudou) = (datas, true);
    }

    /// A data como o formato consegue guardar. No FAT32 o acesso só tem o dia, e a gravação vai de
    /// dois em dois segundos; no exFAT só o acesso perde os centésimos.
    fn guardavel(&self, qual: usize, t: u64) -> u64 {
        let segundo = 100 * CENTESIMO;
        let passo = match (qual, self.g.formato) {
            (_, Formato::Ntfs) => 1,
            (ACESSADO, Formato::Fat32) => 86_400 * segundo,
            (GRAVADO, Formato::Fat32) | (ACESSADO, _) => 2 * segundo,
            _ => CENTESIMO,
        };
        t - t % passo
    }

    /// Uma data do exFAT que diz de que fuso é, no fuso deste computador, se ele é conhecido.
    fn no_meu_fuso(&self, t: u64, dela: u8) -> u64 {
        const QUARTO: i64 = 15 * 60 * 10_000_000;
        // Sete bits com sinal, em quartos de hora; o oitavo diz se valem.
        let quartos = |f: u8| i64::from((f << 1) as i8 >> 1);
        match self.fuso {
            Some(f) if dela & 0x80 != 0 && t != 0 => t.saturating_add_signed((i64::from(f) - quartos(dela)) * QUARTO),
            _ => t,
        }
    }

    /// Troca as datas dadas; as outras ficam. O FAT32 e o exFAT só guardam de 1980 a 2107.
    pub fn mudar_datas(&mut self, n: u32, novas: [Option<u64>; 3]) -> R<()> {
        let numero = self.no(n).item.primeiro;
        if self.ntfs.is_some() && !self.no(n).item.lugares.is_empty() {
            self.no_ntfs().expect("conferido").datas(numero, novas)?;
            return self.reler(n);
        }
        if novas.iter().flatten().any(|t| !(PRIMEIRA_DATA..DEPOIS_DA_ULTIMA).contains(t)) {
            return Err(Falha::Parametro);
        }
        if self.no(n).item.lugares.is_empty() {
            return Err(Falha::AcessoNegado);
        }
        self.sujar()?;
        for (q, t) in novas.into_iter().enumerate().filter_map(|(q, t)| Some((q, t?))) {
            let t = self.guardavel(q, t);
            self.nos.get_mut(&n).expect("nó aberto").item.datas[q] = t;
        }
        self.nos.get_mut(&n).expect("nó aberto").mudou = true;
        Ok(())
    }

    pub fn mudar_atributos(&mut self, n: u32, atributos: u16) -> R<()> {
        let podem = SO_LEITURA | OCULTO | SISTEMA | ARQUIVO;
        let antes = &self.no(n).item;
        let (numero, iguais) = (antes.primeiro, antes.atributos & podem == atributos & podem);
        if let Some(mut e) = self.no_ntfs() {
            if iguais {
                return Ok(());
            }
            e.mudar_atributos(numero, atributos & podem)?;
            return self.reler(n);
        }
        self.sujar()?;
        let no = self.nos.get_mut(&n).expect("nó aberto");
        no.item.atributos = atributos & podem | no.item.atributos & !podem;
        no.mudou = true;
        Ok(())
    }

    /// Se o volume guarda permissões.
    pub fn tem_permissoes(&self) -> bool {
        self.ntfs.is_some()
    }

    /// As permissões na forma binária, se o arquivo tem alguma.
    pub fn seguranca(&mut self, n: u32) -> R<Option<Vec<u8>>> {
        let numero = self.no(n).item.primeiro;
        self.ntfs.as_ref().map_or(Ok(None), |e| e.n.seguranca(&mut self.c, numero))
    }

    pub fn proteger(&mut self, n: u32, descritor: &[u8]) -> R<()> {
        let numero = self.no(n).item.primeiro;
        self.no_ntfs().ok_or(Falha::Parametro)?.proteger(numero, descritor)
    }

    /// Só no NTFS: o arquivo passa a aceitar buracos ou a ser dos comprimidos.
    pub fn especial(&mut self, n: u32, qual: u16) -> R<()> {
        let numero = self.no(n).item.primeiro;
        self.no_ntfs().ok_or(Falha::Parametro)?.especial(numero, qual)?;
        self.reler(n)
    }

    /// Diz se `apagar` daria certo.
    pub fn pode_apagar(&mut self, n: u32) -> R<()> {
        let i = &self.no(n).item;
        if i.lugares.is_empty() {
            return Err(Falha::EmUso);
        }
        if self.no(n).programa {
            return Err(Falha::AcessoNegado);
        }
        let i = &self.no(n).item;
        if i.pasta() && !self.listar(n)?.is_empty() {
            return Err(Falha::NaoVazia);
        }
        Ok(())
    }

    /// Tira o nome da pasta já; o conteúdo continua valendo até o último `fechar`.
    pub fn apagar(&mut self, n: u32) -> R<()> {
        if self.no(n).apagado {
            return Ok(());
        }
        self.pode_apagar(n)?;
        let i = self.no(n).item.clone();
        if let Some(mut e) = self.no_ntfs() {
            e.tirar(i.primeiro, i.lugares[0] as u32, &i.nome)?;
            self.nos.get_mut(&n).expect("nó aberto").apagado = true;
            return Ok(());
        }
        self.sujar()?;
        let lugares = self.no(n).item.lugares.clone();
        let caminho = String::from_utf16_lossy(&self.no(n).caminho);
        let pasta = self.seguir(&caminho).ok().and_then(|p| p.0.last().map(|p| p.primeiro));
        self.apagar_descricao(&lugares)?;
        self.nos.get_mut(&n).expect("nó aberto").apagado = true;
        if let Some(p) = pasta {
            let item = self.no(n).item.clone();
            self.saiu(p, &item);
        }
        Ok(())
    }

    /// Se o caminho é, letra por letra, o nome atual do item.
    pub fn mesmo_lugar(&mut self, n: u32, caminho: &str) -> R<bool> {
        let (pastas, nome) = self.seguir(caminho)?;
        let achado = self.achar(&pastas[pastas.len() - 1], &nome)?;
        let eu = &self.no(n).item;
        Ok(achado.is_some_and(|a| a.chave() == eu.chave() && a.nome == nome))
    }

    /// Muda o nome ou a pasta. Se a energia faltar no meio, sobra o nome antigo ou o novo, nunca
    /// nenhum.
    pub fn renomear(&mut self, n: u32, novo: &str, substituir: bool) -> R<()> {
        let antigo = self.no(n).item.clone();
        if antigo.lugares.is_empty() {
            return Err(Falha::EmUso);
        }
        let (pastas, nome) = self.seguir(novo)?;
        if antigo.pasta() && pastas.iter().any(|p| p.primeiro == antigo.primeiro) {
            return Err(Falha::DentroDeSi);
        }
        if nome.is_empty() {
            return Err(Falha::JaExiste);
        }
        Self::conferir_nome(&nome)?;
        let pasta = pastas.last().expect("tem a raiz").clone();
        let alvo = self.achar(&pasta, &nome)?.filter(|a| a.chave() != antigo.chave());
        // Quem só está na memória perde o nome, e as visões ficam com o conteúdo antigo.
        let mut na_memoria = None;
        if let Some(a) = &alvo {
            if !substituir {
                return Err(Falha::JaExiste);
            }
            if a.pasta() {
                return Err(Falha::EPasta);
            }
            if let Some((k, x)) = self.nos.iter().find(|(_, x)| x.item.chave() == a.chave() && !x.apagado) {
                if x.programa {
                    return Err(Falha::AcessoNegado);
                }
                if x.aberturas > u32::from(x.na_memoria) {
                    return Err(Falha::EmUso);
                }
                na_memoria = Some(*k);
            }
        }
        if let Some(mut e) = self.no_ntfs() {
            let sai = alvo.as_ref().map(|a| (a.primeiro, &a.nome[..], na_memoria.is_some()));
            // Aqui vale a grafia pedida; nos outros formatos, fica a de quem deu lugar.
            e.renomear(antigo.primeiro, (antigo.lugares[0] as u32, &antigo.nome), (pasta.primeiro, &nome), sai)?;
            let no = self.nos.get_mut(&n).expect("nó aberto");
            (no.item.nome, no.item.lugares[0]) = (nome, pasta.primeiro.into());
            no.caminho = Self::juntar(&pastas, &no.item);
            if let Some(k) = na_memoria {
                self.nos.get_mut(&k).expect("nó aberto").apagado = true;
            }
            return Ok(());
        }
        self.sujar()?;
        let mut item = antigo.clone();
        let mut sobra = Vec::new();
        let de = String::from_utf16_lossy(&self.no(n).caminho);
        let pasta_antiga = self.seguir(&de)?.0.last().map_or(0, |p| p.primeiro);
        self.saiu(pasta_antiga, &antigo);
        if let Some(a) = alvo {
            // A descrição do outro passa a apontar para este conteúdo, de uma vez só.
            if na_memoria.is_none() {
                sobra = self.cadeia(a.primeiro, a.contiguo, a.tamanho)?;
            }
            (item.nome, item.curto, item.caixa, item.lugares, item.extras) = (a.nome, a.curto, a.caixa, a.lugares, a.extras);
            self.no_saindo(n, true);
            let foi = self.levar();
            self.no_saindo(n, false);
            foi?;
            self.atualizar(&item)?;
            if let Some(k) = na_memoria {
                // O espaço dele volta quando a memória o largar.
                // Os pedaços que não conhecemos foram para quem tomou o nome.
                let velho = self.nos.get_mut(&k).expect("nó aberto");
                velho.apagado = true;
                velho.item.extras.clear();
            }
        } else {
            self.levar()?;
            // A descrição nova não leva os pedaços que não conhecemos.
            item.nome = nome;
            item.extras.clear();
            let herdado = if item.pasta() { None } else { self.herdado(pasta.primeiro, &item.nome) };
            if let Some(s) = &herdado {
                item.datas[CRIADO] = s.criado;
            }
            self.por_na_pasta(&pasta, &mut item, antigo.chave(), herdado.map(|s| s.curto))?;
        }
        if item.pasta() && !self.exfat_e() {
            // O ".." de uma pasta que mudou de lugar.
            let onde = self.posicao(item.primeiro) + SLOT as u64;
            let cima = if pasta.lugares.is_empty() { 0 } else { pasta.primeiro };
            self.c.gravar(onde + 20, &((cima >> 16) as u16).to_le_bytes(), Classe::Pasta)?;
            self.c.gravar(onde + 26, &(cima as u16).to_le_bytes(), Classe::Pasta)?;
        }
        let caminho = Self::juntar(&pastas, &item);
        let no = self.nos.get_mut(&n).expect("nó aberto");
        (no.item, no.caminho) = (item, caminho);
        self.gravar_grupos()?;
        self.apagar_descricao(&antigo.lugares)?;
        self.largar_grupos(&sobra);
        self.largar_extras(&antigo);
        Ok(())
    }

    fn no_saindo(&mut self, n: u32, sim: bool) {
        let no = self.nos.get_mut(&n).expect("nó aberto");
        no.item.atributos = no.item.atributos & !SAINDO | if sim { SAINDO } else { 0 };
        no.mudou = true;
    }

    // --- rótulo ---

    /// O pedaço da pasta principal que guarda o nome do volume.
    fn achar_rotulo(&mut self) -> R<Option<(u64, [u8; SLOT])>> {
        for g in self.cadeia(self.g.raiz, false, 0)? {
            let inicio = self.posicao(g);
            for onde in (inicio..inicio + self.g.grupo).step_by(SLOT) {
                let mut s = [0; SLOT];
                self.c.ler(onde, &mut s)?;
                let e_ele = if self.exfat_e() { s[0] & 0x7f == 3 } else { s[0] != 0xe5 && s[11] & 0x3f == ROTULO as u8 };
                match s[0] {
                    0 => return Ok(None),
                    _ if e_ele => return Ok(Some((onde, s))),
                    _ => {}
                }
            }
        }
        Ok(None)
    }

    /// Nome do volume; vazio se não tem.
    pub fn rotulo(&mut self) -> R<Vec<u16>> {
        if self.ntfs.is_some() {
            return Err(Falha::SoLeitura);
        }
        Ok(match self.achar_rotulo()? {
            None => Vec::new(),
            Some((_, s)) if self.exfat_e() => {
                let n = if s[0] & 0x80 != 0 { usize::from(s[1]).min(MAXIMO_ROTULO) } else { 0 };
                (0..n).map(|i| u16_em(&s, 2 + i * 2)).collect()
            }
            Some((_, s)) => {
                let n = s[..11].iter().rposition(|c| *c != b' ').map_or(0, |i| i + 1);
                s[..n].iter().map(|c| if c.is_ascii() { (*c).into() } else { b'_'.into() }).collect()
            }
        })
    }

    /// Troca o nome do volume. No FAT32 ele é guardado em maiúsculas e só com letras simples.
    pub fn mudar_rotulo(&mut self, nome: &[u16]) -> R<()> {
        if nome.len() > MAXIMO_ROTULO {
            return Err(Falha::RotuloComprido);
        }
        let ruim = |c: &u16| *c < 32 || u8::try_from(*c).is_ok_and(|c| b"\"*/:<>?\\|".contains(&c));
        let ruim_no_fat = |c: &u16| *c > 126 || u8::try_from(*c).is_ok_and(|c| b"+,.;=[]".contains(&c));
        if nome.iter().any(ruim) || !self.exfat_e() && nome.iter().any(ruim_no_fat) {
            return Err(Falha::NomeInvalido);
        }
        self.sujar()?;
        let mut s = [0; SLOT];
        if self.exfat_e() {
            (s[0], s[1]) = (if nome.is_empty() { 3 } else { 0x83 }, nome.len() as u8);
            nome.iter().enumerate().for_each(|(i, c)| por(&mut s, 2 + i * 2, &c.to_le_bytes()));
        } else {
            s[..11].fill(b' ');
            s.iter_mut().zip(nome).for_each(|(s, c)| *s = (*c as u8).to_ascii_uppercase());
            s[11] = ROTULO as u8;
            let agora = self.agora.numero();
            por(&mut s, 22, &(agora as u16).to_le_bytes());
            por(&mut s, 24, &((agora >> 16) as u16).to_le_bytes());
            if nome.is_empty() {
                s[0] = 0xe5;
            }
        }
        match self.achar_rotulo()? {
            Some((onde, _)) => self.c.gravar(onde, &s, Classe::Pasta)?,
            None if nome.is_empty() => {}
            None => _ = self.por_pedacos(&self.raiz(), &[s])?,
        }
        self.gravar_grupos()
    }

    /// Número de série dado ao formatar.
    pub fn serie(&mut self) -> R<u32> {
        let mut b = [0; 4];
        let onde = match self.g.formato {
            Formato::Fat32 => 67,
            Formato::ExFat => 100,
            Formato::Ntfs => 72,
        };
        self.c.ler(onde, &mut b)?;
        Ok(u32_em(&b, 0))
    }

    // --- ordem das gravações ---

    /// Avisa o disco, antes da primeira mudança, que o volume está em uso.
    fn sujar(&mut self) -> R<()> {
        if self.marcado {
            return Ok(());
        }
        self.por_marca(true)?;
        self.marcado = true;
        Ok(())
    }

    fn por_marca(&mut self, em_uso: bool) -> R<()> {
        if self.exfat_e() {
            let mut b = [0; 1];
            self.c.ler(106, &mut b)?;
            b[0] = if em_uso { b[0] | 2 } else { b[0] & !2 };
            self.c.gravar(106, &b, Classe::Mapa)?;
        } else {
            let mut b = [0; 4];
            self.c.ler(self.g.fat + 4, &mut b)?;
            let bit = 1 << 27;
            let v = if em_uso { u32_em(&b, 0) & !bit } else { u32_em(&b, 0) | bit };
            for i in 0..self.g.fats {
                self.c.gravar(self.g.fat + 4 + i * self.g.tamanho_fat, &v.to_le_bytes(), Classe::Mapa)?;
            }
        }
        self.c.escrever(Classe::Mapa)?;
        Ok(self.c.barreira()?)
    }

    pub fn pendente(&self) -> bool {
        self.marcado || self.ntfs.as_ref().is_some_and(Estado::pendente)
    }

    fn folga(&mut self) -> R<()> {
        if self.c.cheio() {
            // O conteúdo pode ir a qualquer hora. Só o resto precisa da sequência inteira.
            self.c.escrever(Classe::Dado)?;
            if self.c.cheio() {
                self.levar()?;
            }
        }
        Ok(())
    }

    /// Os três grupos, cada um só depois de o anterior estar guardado.
    fn gravar_grupos(&mut self) -> R<()> {
        let mudados: Vec<u32> = self.nos.iter().filter(|n| n.1.mudou && !n.1.apagado).map(|n| *n.0).collect();
        for n in mudados {
            let i = self.no(n).item.clone();
            self.atualizar(&i)?;
            self.nos.get_mut(&n).expect("nó aberto").mudou = false;
        }
        for classe in [Classe::Dado, Classe::Mapa, Classe::Pasta] {
            self.c.escrever(classe)?;
            self.c.barreira()?;
        }
        Ok(())
    }

    /// Leva as mudanças ao disco e libera os grupos soltos. O volume continua marcado como em uso.
    fn levar(&mut self) -> R<()> {
        self.gravar_grupos()?;
        // Agora nenhuma pasta do disco leva aos grupos soltos.
        if !self.a_soltar.is_empty() || !self.cortes.is_empty() {
            for g in self.cortes.clone() {
                self.ligar(g, self.fim())?;
            }
            for g in self.a_soltar.clone() {
                if !self.exfat_e() {
                    self.ligar(g, 0)?;
                }
                self.anotar_uso(g, false)?;
            }
            self.c.escrever(Classe::Mapa)?;
            self.c.barreira()?;
            self.livres += self.a_soltar.len() as u32;
            self.a_soltar.clear();
            self.cortes.clear();
        }
        Ok(())
    }

    /// Leva tudo ao disco. Quando volta sem falha, nada do que foi feito antes se perde.
    pub fn descarregar(&mut self) -> R<()> {
        if let Some(mut e) = self.no_ntfs() {
            return e.descarregar();
        }
        if !self.marcado {
            return Ok(());
        }
        self.levar()?;
        if self.g.resumo != 0 {
            let mut b = [0; 4];
            self.c.ler(self.g.resumo, &mut b)?;
            if &b == b"RRaA" {
                let proximo = self.proximo % self.g.grupos + 2;
                self.c.gravar(self.g.resumo + 488, &self.livres.to_le_bytes(), Classe::Mapa)?;
                self.c.gravar(self.g.resumo + 492, &proximo.to_le_bytes(), Classe::Mapa)?;
                // Um volume com o aviso limpo não é conferido: a contagem precisa chegar antes.
                self.c.escrever(Classe::Mapa)?;
                self.c.barreira()?;
            }
        }
        self.por_marca(false)?;
        self.marcado = false;
        Ok(())
    }

    // --- conserto ---

    /// Percorre todas as pastas, tira o que ficou pela metade e solta os grupos sem dono.
    fn consertar(&mut self) -> R<()> {
        let mut r = Conserto { feito: true, ..Conserto::default() };
        let mut vistos = vec![0u64; self.ocupados.len()];
        let raiz = self.raiz();
        let grupos = self.seguir_grupos(&raiz, &mut vistos, u64::MAX, true)?;
        if grupos.is_empty() {
            return Err(Falha::Corrompido);
        }
        for g in self.mapa.clone() {
            vistos[(g - 2) as usize / 64] |= 1 << ((g - 2) % 64);
        }
        if self.exfat_e() {
            self.ver_tabela(&grupos, &mut vistos)?;
        }
        let mut pastas = vec![grupos];
        // Nomes que estavam saindo ficam para o fim: se outro já tem o conteúdo, são eles que sobram.
        let mut saindo: Vec<Item> = Vec::new();
        loop {
            let itens = match pastas.pop() {
                Some(grupos) => self.itens_bons(&grupos, &mut r, &mut vistos)?,
                None if saindo.is_empty() => break,
                None => core::mem::take(&mut saindo).into_iter().map(|i| Item { atributos: i.atributos & !SAINDO, ..i }).collect(),
            };
            for mut i in itens {
                if i.atributos & SAINDO != 0 {
                    saindo.push(i);
                    continue;
                }
                let precisa = if i.pasta() && !self.exfat_e() { u64::MAX } else { i.tamanho.div_ceil(self.g.grupo) };
                let repetido = i.primeiro != 0
                    && self.existe(i.primeiro)
                    && vistos[(i.primeiro - 2) as usize / 64] & 1 << ((i.primeiro - 2) % 64) != 0;
                let g = if repetido { Vec::new() } else { self.seguir_grupos(&i, &mut vistos, precisa, false)? };
                // Uma pasta sem conteúdo, ou um segundo nome para o mesmo conteúdo, não vale nada.
                if repetido || i.pasta() && g.is_empty() {
                    self.apagar_descricao(&i.lugares)?;
                    r.itens_ruins += 1;
                    continue;
                }
                if i.pasta() {
                    if self.exfat_e() && (g.len() as u64) < precisa {
                        i.tamanho = g.len() as u64 * self.g.grupo;
                        i.valido = i.tamanho;
                        r.tamanhos += 1;
                    }
                    self.atualizar(&i)?;
                    pastas.push(g);
                    continue;
                }
                let cabem = g.len() as u64 * self.g.grupo;
                let primeiro = g.first().copied().unwrap_or(0);
                if i.tamanho > cabem || i.primeiro != primeiro {
                    i.tamanho = i.tamanho.min(cabem);
                    i.valido = i.valido.min(cabem);
                    i.primeiro = primeiro;
                    i.contiguo &= primeiro != 0;
                    r.tamanhos += 1;
                }
                // Também acerta a soma de uma descrição gravada só em parte.
                self.atualizar(&i)?;
            }
        }
        for g in 2..self.g.grupos + 2 {
            let visto = vistos[(g - 2) as usize / 64] & 1 << ((g - 2) % 64) != 0;
            if self.ocupado(g) == visto {
                continue;
            }
            if !visto {
                // Defeito físico marcado pelo formatador não é espaço perdido.
                if self.valor(g)? == self.fim() - 8 {
                    continue;
                }
                r.grupos_soltos += 1;
                if !self.exfat_e() {
                    self.ligar(g, 0)?;
                }
            }
            self.anotar_uso(g, visto)?;
        }
        self.contar();
        // As cópias da tabela podem ter parado em pontos diferentes.
        let mut b = vec![0; 32 * 1024];
        let usado = (u64::from(self.g.grupos) + 2) * 4;
        for k in 1..self.g.fats {
            for de in (0..usado).step_by(b.len()) {
                let n = (usado - de).min(b.len() as u64) as usize;
                self.c.ler(self.g.fat + de, &mut b[..n])?;
                let mut outra = vec![0; n];
                self.c.ler(self.g.fat + k * self.g.tamanho_fat + de, &mut outra)?;
                if outra != b[..n] {
                    self.c.gravar(self.g.fat + k * self.g.tamanho_fat + de, &b[..n], Classe::Mapa)?;
                }
            }
        }
        self.conserto = r;
        self.descarregar()
    }

    /// O que há em uma pasta, já sem o que ficou pela metade.
    fn itens_bons(&mut self, grupos: &[u32], r: &mut Conserto, vistos: &mut [u64]) -> R<Vec<Item>> {
        self.zerar_sobras(grupos)?;
        let mut c = self.ler_pasta(grupos)?;
        r.itens_ruins += c.orfaos.len() as u32;
        self.apagar_descricao(&c.orfaos)?;
        // Apagar um e criar outro com o mesmo nome pode ter chegado pela metade: vale o novo.
        for i in self.repetidos(&c.itens) {
            self.apagar_descricao(&c.itens[i].lugares)?;
            c.itens[i].lugares.clear();
            r.itens_ruins += 1;
        }
        c.itens.retain(|i| !i.lugares.is_empty());
        for e in c.itens.iter().flat_map(|i| &i.extras).chain(&c.alheios) {
            let i = Item { primeiro: e.primeiro, tamanho: e.tamanho, contiguo: e.contiguo, ..self.raiz() };
            self.seguir_grupos(&i, vistos, e.tamanho.div_ceil(self.g.grupo), false)?;
        }
        Ok(c.itens)
    }

    /// Depois do fim de uma pasta não vale nada, mas uma queda pode ter deixado itens lá. Eles
    /// voltariam a valer quando a pasta crescesse.
    fn zerar_sobras(&mut self, grupos: &[u32]) -> R<()> {
        let mut acabou = false;
        let mut b = [0; 512];
        for g in grupos {
            let inicio = self.posicao(*g);
            for onde in (inicio..inicio + self.g.grupo).step_by(b.len()) {
                self.c.ler(onde, &mut b)?;
                let mut mudou = false;
                for s in b.as_chunks_mut::<SLOT>().0 {
                    acabou |= s[0] == 0;
                    if acabou && *s != [0; SLOT] {
                        *s = [0; SLOT];
                        mudou = true;
                    }
                }
                if mudou {
                    self.c.gravar(onde, &b, Classe::Pasta)?;
                }
            }
        }
        Ok(())
    }

    /// Posições dos itens cujo nome outro mais novo também tem.
    fn repetidos(&self, itens: &[Item]) -> BTreeSet<usize> {
        let mut nomes: BTreeMap<Vec<u16>, usize> = BTreeMap::new();
        let mut fora = BTreeSet::new();
        for (i, item) in itens.iter().enumerate() {
            let mut dele = vec![item.nome.iter().map(|c| self.maiuscula(*c)).collect::<Vec<u16>>()];
            if !self.exfat_e() {
                dele.push(curto_em_texto(&item.curto, 0));
            }
            for n in dele {
                match nomes.get(&n).copied().filter(|j| *j != i && !fora.contains(j)) {
                    Some(j) if itens[j].datas[GRAVADO] > item.datas[GRAVADO] => _ = fora.insert(i),
                    outro => {
                        fora.extend(outro);
                        nomes.insert(n, i);
                    }
                }
            }
        }
        fora
    }

    /// Marca como vistos os grupos da tabela de maiúsculas.
    fn ver_tabela(&mut self, raiz: &[u32], vistos: &mut [u64]) -> R<()> {
        for g in raiz {
            let mut b = vec![0; self.g.grupo as usize];
            self.c.ler(self.posicao(*g), &mut b)?;
            for s in b.chunks(SLOT).take_while(|s| s[0] != 0) {
                if s[0] == 0x82 || s[0] == 0x81 {
                    for g in self.cadeia(u32_em(s, 20), false, u64_em(s, 24))? {
                        vistos[(g - 2) as usize / 64] |= 1 << ((g - 2) % 64);
                    }
                }
            }
        }
        Ok(())
    }

    /// Grupos de um item até o primeiro problema, ou até `precisa`. Corta a sequência onde parar.
    fn seguir_grupos(&mut self, i: &Item, vistos: &mut [u64], precisa: u64, raiz: bool) -> R<Vec<u32>> {
        let mut v = Vec::new();
        let mut g = i.primeiro;
        let mut cortar = false;
        while (v.len() as u64) < precisa && g != 0 {
            let ver = |v: &[u64]| v[(g - 2) as usize / 64] & 1 << ((g - 2) % 64) != 0;
            // Um grupo que o disco diz livre não chegou a ser de ninguém.
            if !self.existe(g) || ver(vistos) || !self.ocupado(g) && !raiz {
                cortar = true;
                break;
            }
            vistos[(g - 2) as usize / 64] |= 1 << ((g - 2) % 64);
            v.push(g);
            if i.contiguo {
                g += 1;
                continue;
            }
            match self.valor(g)? {
                x if x >= self.fim() - 7 => g = 0,
                x => {
                    g = x;
                    cortar = x == 0;
                }
            }
        }
        cortar |= g != 0;
        if let Some(u) = v.last().filter(|_| cortar && !i.contiguo) {
            self.ligar(*u, self.fim())?;
        }
        Ok(v)
    }
}
