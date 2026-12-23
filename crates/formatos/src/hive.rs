//! Arquivo binário do registro (hive): leitura e gravação. Requisitos em `specs/F05/SPEC.md`.
//!
//! O arquivo tem um cabeçalho de 4096 bytes e, depois dele, blocos cheios de células. Cada célula
//! começa pelo tamanho, negativo quando está em uso, e é citada pela distância até o fim do
//! cabeçalho.

use crate::leitor::Leitor;
use crate::maiusculas::maiuscula;
use crate::Erro;
use std::borrow::Cow;

const CABECALHO: usize = 4096;
const NENHUMA: u32 = u32::MAX;
/// A partir da versão 1.4, dados maiores que isto são divididos em pedaços deste tamanho.
const PEDACO: usize = 16344;

/// Um arquivo aberto, com o cabeçalho já conferido.
pub struct Hive<'a> {
    dados: &'a [u8],
    raiz: u32,
    /// Segundo número da versão; o primeiro é sempre 1.
    pub versao: u32,
    /// Falso se a última gravação não terminou: falta aplicar o que está nos arquivos de log.
    pub completo: bool,
}

/// Uma chave. Os nomes são UTF-16, que pode ser malformado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chave {
    pub nome: Vec<u16>,
    /// Intervalos de 100 ns desde 1601.
    pub modificada: u64,
    pub classe: Vec<u8>,
    quantas_filhas: u32,
    filhas: u32,
    quantos_valores: u32,
    valores: u32,
    seguranca: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Valor<'a> {
    /// Vazio no valor padrão.
    pub nome: Vec<u16>,
    pub tipo: u32,
    pub dados: Cow<'a, [u8]>,
}

/// Ou exclusivo das 127 primeiras palavras. Zero e tudo ligado não são usados.
fn soma(cabecalho: &[u8]) -> u32 {
    let palavras = cabecalho[..508].as_chunks::<4>().0.iter();
    let x = palavras.fold(0, |s, p| s ^ u32::from_le_bytes(*p));
    match x {
        0 => 1,
        u32::MAX => u32::MAX - 1,
        x => x,
    }
}

/// Nome guardado com um byte por letra ou em UTF-16.
fn ler_nome(bytes: &[u8], curto: bool) -> Vec<u16> {
    if curto {
        return bytes.iter().map(|b| u16::from(*b)).collect();
    }
    let pares = bytes.as_chunks::<2>().0.iter();
    pares.map(|p| u16::from_le_bytes(*p)).collect()
}

impl<'a> Hive<'a> {
    pub fn abrir(dados: &'a [u8]) -> Result<Self, Erro> {
        let mut l = Leitor::em(dados, 0);
        if l.bytes(4)? != b"regf" {
            return Err(Leitor::em(dados, 0).erro("não é um arquivo de registro"));
        }
        let (primeira, segunda) = (l.u32()?, l.u32()?);
        l.voltar_para(0x14);
        let (maior, menor) = (l.u32()?, l.u32()?);
        if maior != 1 || !(3..=6).contains(&menor) {
            return Err(l.erro("versão desconhecida"));
        }
        let (tipo, formato, raiz) = (l.u32()?, l.u32()?, l.u32()?);
        if tipo != 0 || formato != 1 {
            return Err(l.erro("tipo de arquivo desconhecido"));
        }
        let blocos = l.u32()? as usize;
        l.voltar_para(508);
        let anotada = l.u32()?;
        if anotada != soma(dados) {
            return Err(Leitor::em(dados, 508).erro("a soma de verificação não confere"));
        }
        l.voltar_para(CABECALHO);
        let dados = &dados[..CABECALHO + l.bytes(blocos)?.len()];
        Ok(Self {
            dados,
            raiz,
            versao: menor,
            completo: primeira == segunda,
        })
    }

    /// Conteúdo de uma célula em uso.
    fn celula(&self, onde: u32) -> Result<Leitor<'a>, Erro> {
        let inicio = CABECALHO.saturating_add(onde as usize);
        let mut l = Leitor::em(self.dados, inicio);
        let tamanho = l.u32()? as i32;
        if tamanho >= 0 || !onde.is_multiple_of(8) {
            return Err(Leitor::em(self.dados, inicio).erro("célula que não está em uso"));
        }
        let tamanho = tamanho.unsigned_abs() as usize;
        if tamanho < 8 {
            return Err(l.erro("célula pequena demais"));
        }
        let conteudo = l.bytes(tamanho - 4)?;
        Ok(Leitor::em(
            &self.dados[..inicio + 4 + conteudo.len()],
            inicio + 4,
        ))
    }

    fn com_marca(&self, onde: u32, marca: &[u8; 2]) -> Result<Leitor<'a>, Erro> {
        let mut l = self.celula(onde)?;
        let posicao = l.posicao();
        if l.bytes(2)? != marca {
            return Err(Leitor::em(self.dados, posicao).erro("célula de outro tipo"));
        }
        Ok(l)
    }

    pub fn raiz(&self) -> Result<Chave, Erro> {
        self.chave(self.raiz)
    }

    fn chave(&self, onde: u32) -> Result<Chave, Erro> {
        const NOME_CURTO: u16 = 0x20;
        let mut l = self.com_marca(onde, b"nk")?;
        let inicio = l.posicao() - 2;
        let opcoes = l.u16()?;
        let modificada = l.u64()?;
        l.voltar_para(inicio + 0x14);
        let quantas_filhas = l.u32()?;
        l.voltar_para(inicio + 0x1c);
        let filhas = l.u32()?;
        l.voltar_para(inicio + 0x24);
        let (quantos_valores, valores) = (l.u32()?, l.u32()?);
        let (seguranca, classe) = (l.u32()?, l.u32()?);
        l.voltar_para(inicio + 0x48);
        let (nome, tamanho_da_classe) = (l.u16()?, l.u16()?);
        let nome = ler_nome(l.bytes(nome.into())?, opcoes & NOME_CURTO != 0);
        let classe = match tamanho_da_classe {
            0 => Vec::new(),
            n => self.celula(classe)?.bytes(n.into())?.to_vec(),
        };
        Ok(Chave {
            nome,
            modificada,
            classe,
            quantas_filhas,
            filhas,
            quantos_valores,
            valores,
            seguranca,
        })
    }

    /// Chaves dentro de `c`, na ordem do arquivo.
    pub fn filhas(&self, c: &Chave) -> Result<Vec<Chave>, Erro> {
        if c.quantas_filhas == 0 || c.filhas == NENHUMA {
            return Ok(Vec::new());
        }
        let mut achadas = Vec::new();
        self.lista(c.filhas, true, &mut achadas)?;
        if achadas.len() != c.quantas_filhas as usize {
            let l = self.celula(c.filhas)?;
            return Err(l.erro("a lista de chaves não tem a quantidade anotada"));
        }
        achadas.into_iter().map(|onde| self.chave(onde)).collect()
    }

    /// Junta as posições de uma lista de chaves, que pode ser uma lista de listas.
    fn lista(&self, onde: u32, aceita_listas: bool, saida: &mut Vec<u32>) -> Result<(), Erro> {
        let mut l = self.celula(onde)?;
        let marca = [l.bytes(1)?[0], l.bytes(1)?[0]];
        let quantas = l.u16()?;
        for _ in 0..quantas {
            let item = l.u32()?;
            match &marca {
                b"li" => saida.push(item),
                // Junto vem o começo do nome ou um resumo dele, que só servem para procurar.
                b"lf" | b"lh" => {
                    l.u32()?;
                    saida.push(item);
                }
                b"ri" if aceita_listas => self.lista(item, false, saida)?,
                _ => return Err(l.erro("lista de chaves de tipo desconhecido")),
            }
        }
        Ok(())
    }

    /// Valores de `c`, na ordem do arquivo.
    pub fn valores(&self, c: &Chave) -> Result<Vec<Valor<'a>>, Erro> {
        if c.quantos_valores == 0 {
            return Ok(Vec::new());
        }
        let mut l = self.celula(c.valores)?;
        let mut valores = Vec::new();
        for _ in 0..c.quantos_valores {
            valores.push(self.valor(l.u32()?)?);
        }
        Ok(valores)
    }

    fn valor(&self, onde: u32) -> Result<Valor<'a>, Erro> {
        /// Os dados ocupam o lugar da posição.
        const NA_PROPRIA_CELULA: u32 = 0x8000_0000;
        const NOME_CURTO: u16 = 1;
        let mut l = self.com_marca(onde, b"vk")?;
        let nome = l.u16()?;
        let tamanho = l.u32()?;
        let posicao = l.posicao();
        let (dados, tipo) = (l.u32()?, l.u32()?);
        let opcoes = l.u16()?;
        l.u16()?;
        let nome = ler_nome(l.bytes(nome.into())?, opcoes & NOME_CURTO != 0);
        let dados = if tamanho & NA_PROPRIA_CELULA != 0 {
            let tamanho = (tamanho & !NA_PROPRIA_CELULA) as usize;
            if tamanho > 4 {
                return Err(l.erro("valor pequeno com tamanho grande"));
            }
            Cow::Borrowed(Leitor::em(self.dados, posicao).bytes(tamanho)?)
        } else if tamanho == 0 {
            Cow::Borrowed(&[][..])
        } else {
            self.dados_de(dados, tamanho as usize)?
        };
        Ok(Valor { nome, tipo, dados })
    }

    fn dados_de(&self, onde: u32, tamanho: usize) -> Result<Cow<'a, [u8]>, Erro> {
        if self.versao < 4 || tamanho <= PEDACO {
            return Ok(Cow::Borrowed(self.celula(onde)?.bytes(tamanho)?));
        }
        let mut l = self.com_marca(onde, b"db")?;
        let pedacos = usize::from(l.u16()?);
        if pedacos != tamanho.div_ceil(PEDACO) {
            return Err(l.erro("quantidade de pedaços não combina com o tamanho"));
        }
        let mut lista = self.celula(l.u32()?)?;
        let mut dados = Vec::with_capacity(tamanho.min(self.dados.len()));
        while dados.len() < tamanho {
            let falta = (tamanho - dados.len()).min(PEDACO);
            dados.extend_from_slice(self.celula(lista.u32()?)?.bytes(falta)?);
        }
        Ok(Cow::Owned(dados))
    }

    /// Descritor de segurança da chave, no formato que a API entrega.
    pub fn seguranca(&self, c: &Chave) -> Result<&'a [u8], Erro> {
        let mut l = self.com_marca(c.seguranca, b"sk")?;
        l.voltar_para(l.posicao() + 14);
        let tamanho = l.u32()? as usize;
        l.bytes(tamanho)
    }
}

/// Chave a gravar, com tudo o que há dentro dela.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Nova<'a> {
    pub nome: Vec<u16>,
    pub modificada: u64,
    pub classe: Vec<u8>,
    /// Posição na lista de descritores dada a `gravar`.
    pub seguranca: usize,
    pub valores: Vec<Valor<'a>>,
    /// Em qualquer ordem, sem nomes repetidos.
    pub filhas: Vec<Nova<'a>>,
}

/// Monta um arquivo novo. `versao` vai de 3 a 6, e `agora` é a hora da gravação.
pub fn gravar(raiz: &Nova, segurancas: &[&[u8]], versao: u32, agora: u64) -> Result<Vec<u8>, Erro> {
    let mut g = Gravador {
        blocos: Vec::new(),
        livre: 0,
        versao,
        segurancas: Vec::new(),
        agora,
    };
    if !(3..=6).contains(&versao) {
        return Err(Leitor::em(&[], 0).erro("versão desconhecida"));
    }
    for s in segurancas {
        let onde = g.celula(20 + s.len())?;
        g.por(onde, 0, b"sk\0\0");
        g.por(onde, 16, &tamanho(s.len())?.to_le_bytes());
        g.por(onde, 20, s);
        g.segurancas.push((onde, 0));
    }
    let raiz = g.chave(raiz, NENHUMA)?;
    for (i, (onde, usos)) in g.segurancas.clone().into_iter().enumerate() {
        // Os descritores formam uma roda: cada um cita o seguinte e o anterior.
        let n = g.segurancas.len();
        let (seguinte, anterior) = (g.segurancas[(i + 1) % n].0, g.segurancas[(i + n - 1) % n].0);
        for (p, v) in [(4, seguinte), (8, anterior), (12, usos)] {
            g.por(onde, p, &v.to_le_bytes());
        }
    }
    g.fechar_bloco();
    let mut c = vec![0; CABECALHO];
    c[..4].copy_from_slice(b"regf");
    c[12..20].copy_from_slice(&agora.to_le_bytes());
    let palavras = [
        (4, 1),
        (8, 1),
        (0x14, 1),
        (0x18, versao),
        (0x20, 1),
        (0x24, raiz),
        (0x28, tamanho(g.blocos.len())?),
        (0x2c, 1),
    ];
    for (p, v) in palavras {
        c[p..p + 4].copy_from_slice(&u32::to_le_bytes(v));
    }
    let soma = soma(&c);
    c[508..512].copy_from_slice(&soma.to_le_bytes());
    c.append(&mut g.blocos);
    Ok(c)
}

/// Os tamanhos e as posições têm 31 bits.
fn tamanho(n: usize) -> Result<u32, Erro> {
    let grande = Leitor::em(&[], 0).erro("grande demais para um arquivo de registro");
    u32::try_from(n).ok().filter(|n| *n < 1 << 31).ok_or(grande)
}

/// Nome com um byte por letra, se couber, e se coube.
fn guardar_nome(nome: &[u16]) -> (Vec<u8>, bool) {
    let curto: Option<Vec<u8>> = nome.iter().map(|u| u8::try_from(*u).ok()).collect();
    match curto {
        Some(c) => (c, true),
        None => (nome.iter().flat_map(|u| u.to_le_bytes()).collect(), false),
    }
}

struct Gravador {
    blocos: Vec<u8>,
    /// Bytes que sobram no fim do último bloco.
    livre: usize,
    versao: u32,
    /// Posição de cada descritor e quantas chaves o usam.
    segurancas: Vec<(u32, u32)>,
    agora: u64,
}

impl Gravador {
    /// O que sobrou no bloco vira uma célula livre.
    fn fechar_bloco(&mut self) {
        if self.livre > 0 {
            let onde = self.blocos.len() - self.livre;
            let sobra = self.livre as u32;
            self.blocos[onde..onde + 4].copy_from_slice(&sobra.to_le_bytes());
            self.livre = 0;
        }
    }

    /// Reserva uma célula zerada em que caibam `n` bytes.
    fn celula(&mut self, n: usize) -> Result<u32, Erro> {
        const INICIO: usize = 32;
        let n = (n + 4).next_multiple_of(8);
        if n > self.livre {
            self.fechar_bloco();
            let bloco = (n + INICIO).next_multiple_of(4096);
            let onde = self.blocos.len();
            tamanho(onde + bloco)?;
            self.blocos.resize(onde + bloco, 0);
            let b = &mut self.blocos[onde..];
            b[..4].copy_from_slice(b"hbin");
            b[4..8].copy_from_slice(&(onde as u32).to_le_bytes());
            b[8..12].copy_from_slice(&(bloco as u32).to_le_bytes());
            if onde == 0 {
                b[20..28].copy_from_slice(&self.agora.to_le_bytes());
            }
            self.livre = bloco - INICIO;
        }
        let onde = self.blocos.len() - self.livre;
        self.livre -= n;
        self.blocos[onde..onde + 4].copy_from_slice(&(-(n as i32)).to_le_bytes());
        Ok(onde as u32)
    }

    fn por(&mut self, celula: u32, posicao: usize, bytes: &[u8]) {
        let p = celula as usize + 4 + posicao;
        self.blocos[p..p + bytes.len()].copy_from_slice(bytes);
    }

    fn com(&mut self, bytes: &[u8]) -> Result<u32, Erro> {
        let onde = self.celula(bytes.len())?;
        self.por(onde, 0, bytes);
        Ok(onde)
    }

    fn chave(&mut self, c: &Nova, mae: u32) -> Result<u32, Erro> {
        const RAIZ: u16 = 0x0c;
        const NOME_CURTO: u16 = 0x20;
        let invalida = |motivo| Leitor::em(&[], 0).erro(motivo);
        let (nome, curto) = guardar_nome(&c.nome);
        let tamanho_do_nome = u16::try_from(nome.len());
        let tamanho_do_nome = tamanho_do_nome.map_err(|_| invalida("nome longo demais"))?;
        let tamanho_da_classe = u16::try_from(c.classe.len());
        let tamanho_da_classe = tamanho_da_classe.map_err(|_| invalida("classe longa demais"))?;
        let seguranca = self.segurancas.get_mut(c.seguranca);
        let seguranca = seguranca.ok_or_else(|| invalida("descritor que não existe"))?;
        seguranca.1 += 1;
        let seguranca = seguranca.0;

        let onde = self.celula(0x4c + nome.len())?;
        let classe = match c.classe.len() {
            0 => NENHUMA,
            _ => self.com(&c.classe)?,
        };
        let mut valores = Vec::new();
        for v in &c.valores {
            valores.extend(self.valor(v)?.to_le_bytes());
        }
        let valores = match valores.len() {
            0 => NENHUMA,
            _ => self.com(&valores)?,
        };
        let mut filhas: Vec<(Vec<u16>, &Nova)> = Vec::new();
        for f in &c.filhas {
            filhas.push((f.nome.iter().map(|u| maiuscula(*u)).collect(), f));
        }
        filhas.sort_by(|a, b| a.0.cmp(&b.0));
        let mut itens = Vec::new();
        for (alto, f) in &filhas {
            itens.push((self.chave(f, onde)?, self.resumo(alto, &f.nome)));
        }
        let lista = self.lista(&itens)?;

        let letras = |n: &Vec<u16>| n.len() * 2;
        let maior_filha = c.filhas.iter().map(|f| letras(&f.nome)).max();
        let maior_classe = c.filhas.iter().map(|f| f.classe.len()).max();
        let maior_nome = c.valores.iter().map(|v| letras(&v.nome)).max();
        let maior_dado = c.valores.iter().map(|v| v.dados.len()).max();
        let opcoes = if mae == NENHUMA { RAIZ } else { 0 } | if curto { NOME_CURTO } else { 0 };
        self.por(onde, 0, b"nk");
        self.por(onde, 2, &opcoes.to_le_bytes());
        self.por(onde, 4, &c.modificada.to_le_bytes());
        let palavras = [
            (0x10, if mae == NENHUMA { 0 } else { mae }),
            (0x14, tamanho(filhas.len())?),
            (0x1c, lista),
            (0x20, NENHUMA),
            (0x24, tamanho(c.valores.len())?),
            (0x28, valores),
            (0x2c, seguranca),
            (0x30, classe),
            (0x34, tamanho(maior_filha.unwrap_or(0))?),
            (0x38, tamanho(maior_classe.unwrap_or(0))?),
            (0x3c, tamanho(maior_nome.unwrap_or(0))?),
            (0x40, tamanho(maior_dado.unwrap_or(0))?),
        ];
        for (p, v) in palavras {
            self.por(onde, p, &v.to_le_bytes());
        }
        self.por(onde, 0x48, &tamanho_do_nome.to_le_bytes());
        self.por(onde, 0x4a, &tamanho_da_classe.to_le_bytes());
        self.por(onde, 0x4c, &nome);
        Ok(onde)
    }

    /// O que acompanha cada chave na lista, para acelerar a procura.
    fn resumo(&self, alto: &[u16], nome: &[u16]) -> [u8; 4] {
        if self.versao >= 5 {
            let soma = |s: u32, u: &u16| s.wrapping_mul(37).wrapping_add((*u).into());
            return alto.iter().fold(0, soma).to_le_bytes();
        }
        // As quatro primeiras letras, se todas couberem em um byte.
        let mut r = [0; 4];
        for (r, u) in r.iter_mut().zip(nome) {
            match u8::try_from(*u) {
                Ok(b) => *r = b,
                Err(_) => return [0; 4],
            }
        }
        r
    }

    fn lista(&mut self, itens: &[(u32, [u8; 4])]) -> Result<u32, Erro> {
        /// Quantas chaves cabem numa célula de um bloco comum.
        const POR_LISTA: usize = 500;
        if itens.is_empty() {
            return Ok(NENHUMA);
        }
        let marca = if self.versao >= 5 { b"lh" } else { b"lf" };
        let mut listas = Vec::new();
        for parte in itens.chunks(POR_LISTA) {
            let mut l = marca.to_vec();
            l.extend((parte.len() as u16).to_le_bytes());
            for (onde, resumo) in parte {
                l.extend(onde.to_le_bytes());
                l.extend(resumo);
            }
            listas.push(self.com(&l)?);
        }
        if let [unica] = listas[..] {
            return Ok(unica);
        }
        let quantas = u16::try_from(listas.len());
        let quantas = quantas.map_err(|_| Leitor::em(&[], 0).erro("chaves demais"))?;
        let mut l = b"ri".to_vec();
        l.extend(quantas.to_le_bytes());
        l.extend(listas.iter().flat_map(|l| l.to_le_bytes()));
        self.com(&l)
    }

    fn valor(&mut self, v: &Valor) -> Result<u32, Erro> {
        const NA_PROPRIA_CELULA: u32 = 0x8000_0000;
        let (nome, curto) = guardar_nome(&v.nome);
        let tamanho_do_nome = u16::try_from(nome.len());
        let longo = |_| Leitor::em(&[], 0).erro("nome longo demais");
        let tamanho_do_nome = tamanho_do_nome.map_err(longo)?;
        let mut anotado = tamanho(v.dados.len())?;
        let mut dados = [0; 4];
        if v.dados.len() <= 4 {
            anotado |= NA_PROPRIA_CELULA;
            dados[..v.dados.len()].copy_from_slice(&v.dados);
        } else if self.versao < 4 || v.dados.len() <= PEDACO {
            dados = self.com(&v.dados)?.to_le_bytes();
        } else {
            let mut pedacos = Vec::new();
            for p in v.dados.chunks(PEDACO) {
                // Todos ocupam o tamanho cheio, até o último.
                let onde = self.celula(PEDACO)?;
                self.por(onde, 0, p);
                pedacos.extend(onde.to_le_bytes());
            }
            let quantos = u16::try_from(pedacos.len() / 4);
            let quantos = quantos.map_err(|_| Leitor::em(&[], 0).erro("valor grande demais"))?;
            let mut d = b"db".to_vec();
            d.extend(quantos.to_le_bytes());
            d.extend(self.com(&pedacos)?.to_le_bytes());
            d.extend([0; 4]);
            dados = self.com(&d)?.to_le_bytes();
        }
        let onde = self.celula(0x14 + nome.len())?;
        self.por(onde, 0, b"vk");
        self.por(onde, 2, &tamanho_do_nome.to_le_bytes());
        self.por(onde, 4, &anotado.to_le_bytes());
        self.por(onde, 8, &dados);
        self.por(onde, 12, &v.tipo.to_le_bytes());
        self.por(
            onde,
            16,
            &u16::from(curto && !nome.is_empty()).to_le_bytes(),
        );
        self.por(onde, 20, &nome);
        Ok(onde)
    }
}
