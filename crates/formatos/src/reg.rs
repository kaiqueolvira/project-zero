//! F04: leitura e gravação de arquivos `.reg`. Requisitos em `specs/F04/SPEC.md`.
//!
//! Textos ficam em unidades UTF-16, porque o registro aceita sequências que não
//! são Unicode válido. Linha malformada é ignorada, como faz o Windows.

use crate::{nls, Erro};

pub const TIPO_TEXTO: u32 = 1;
pub const TIPO_TEXTO_EXPANSIVEL: u32 = 2;
pub const TIPO_BINARIO: u32 = 3;
pub const TIPO_DWORD: u32 = 4;
pub const TIPO_LISTA_TEXTOS: u32 = 7;

/// Página de código do sistema, que o arquivo não informa.
pub trait PaginaCodigo {
    fn ler(&self, bytes: &[u8]) -> String;
    fn gravar(&self, texto: &[u16]) -> Vec<u8>;
}

/// Uma página de um ou dois bytes, com as mesmas conversões do Windows.
pub struct PaginaWindows(&'static nls::Pagina);

impl PaginaWindows {
    /// `None` se não houver tabela para este número. A UTF-8 e as páginas com estado não têm.
    pub fn nova(numero: u32) -> Option<Self> {
        nls::paginas().pagina(numero).map(Self)
    }
}

impl PaginaCodigo for PaginaWindows {
    fn ler(&self, bytes: &[u8]) -> String {
        let mut saida = Vec::with_capacity(bytes.len());
        let mut resto = bytes;
        while let Some((&b, depois)) = resto.split_first() {
            resto = depois;
            match depois.split_first() {
                Some((&segundo, fim)) if self.0.guia(b) && segundo != 0 => {
                    saida.push(self.0.dupla(b, segundo));
                    resto = fim;
                }
                _ => saida.push(self.0.letra(b)),
            }
        }
        String::from_utf16_lossy(&saida)
    }

    /// Letra que a página não tem vira a mais parecida; sem parecida, a letra padrão.
    fn gravar(&self, texto: &[u16]) -> Vec<u8> {
        let mut saida = Vec::with_capacity(texto.len());
        for letra in texto {
            match self.0.volta(*letra).or_else(|| self.0.parecida(*letra)) {
                Some(b) if b < 0x100 => saida.push(b as u8),
                Some(b) => saida.extend(b.to_be_bytes()),
                None => saida.push(self.0.padrao[0]),
            }
        }
        saida
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operacao {
    /// Abre ou cria a chave; os valores seguintes pertencem a ela.
    AbrirChave(Vec<u16>),
    /// Apaga a chave e tudo abaixo dela.
    ApagarChave(Vec<u16>),
    /// Nome vazio é o valor padrão da chave.
    Gravar {
        nome: Vec<u16>,
        tipo: u32,
        dados: Vec<u8>,
    },
    ApagarValor(Vec<u16>),
}

/// Converte o arquivo na sequência de operações que ele pede.
pub fn ler(dados: &[u8], pagina: &impl PaginaCodigo) -> Result<Vec<Operacao>, Erro> {
    let texto: Vec<u16> = match dados.strip_prefix(&[0xFF, 0xFE]) {
        Some(resto) => resto
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| u16::from_le_bytes(*b))
            .collect(),
        None => pagina.ler(dados).encode_utf16().collect(),
    };
    let fim = texto
        .iter()
        .position(|c| fim_de_linha(*c))
        .unwrap_or(texto.len());
    let cabecalho = String::from_utf16_lossy(&texto[..fim]);
    let cabecalho = cabecalho.trim_matches([' ', '\t']);
    let antigo = if cabecalho.starts_with("Windows Registry Editor Version 5.00") {
        false
    } else if cabecalho == "REGEDIT4" {
        true
    } else if cabecalho.starts_with("REGEDIT") {
        // Variante desconhecida do formato antigo: aceita, mas sem efeito.
        return Ok(Vec::new());
    } else {
        return Err(Erro {
            posicao: 0,
            motivo: "cabeçalho de .reg desconhecido",
        });
    };

    let mut linhas = texto.split(|c| fim_de_linha(*c)).skip(1);
    let mut operacoes = Vec::new();
    let mut chave_aberta = false;
    while let Some(linha) = linhas.next() {
        let mut c = Cursor {
            resto: linha,
            texto_aberto: false,
        };
        c.espacos();
        if c.come('[') {
            chave_aberta = false;
            if let Some(op) = ler_chave(&mut c) {
                chave_aberta = matches!(op, Operacao::AbrirChave(_));
                operacoes.push(op);
            }
        } else if !chave_aberta {
            continue;
        } else if let Some(nome) = ler_nome(&mut c) {
            let valor = ler_valor(&mut c, &mut linhas);
            if let Some(valor) = valor {
                operacoes.push(match valor {
                    None => Operacao::ApagarValor(nome),
                    Some((tipo, dados)) => {
                        let nome = if antigo && passa_pela_pagina(tipo) {
                            pagina.ler(&pagina.gravar(&nome)).encode_utf16().collect()
                        } else {
                            nome
                        };
                        let dados = ajustar(tipo, dados, antigo, pagina);
                        Operacao::Gravar {
                            nome,
                            tipo: tipo.numero(),
                            dados,
                        }
                    }
                });
            }
        }
        if c.texto_aberto {
            // Aspas sem fim engolem a quebra de linha, e a linha seguinte se perde.
            // Com CR LF, o que se perde é só o vazio entre os dois.
            linhas.next();
        }
    }
    Ok(operacoes)
}

/// Última coluna em que ainda cabe mais um byte na linha.
const COLUNA_MAXIMA: usize = 76;

/// Escreve as operações no formato 5, em UTF-16, com os mesmos bytes que o `reg export` escreve
/// para as mesmas chaves e valores.
///
/// Como nele, o valor de tipo 1 vai só até o primeiro nulo, e LF vira CR LF.
pub fn gravar(operacoes: &[Operacao]) -> Vec<u8> {
    let mut texto = Vec::new();
    let por = |t: &mut Vec<u16>, s: &str| t.extend(s.encode_utf16());
    por(
        &mut texto,
        "\u{FEFF}Windows Registry Editor Version 5.00\r\n",
    );
    for op in operacoes {
        match op {
            Operacao::AbrirChave(caminho) | Operacao::ApagarChave(caminho) => {
                let apagar = matches!(op, Operacao::ApagarChave(_));
                por(&mut texto, if apagar { "\r\n[-" } else { "\r\n[" });
                caminho.iter().for_each(|c| gravar_letra(&mut texto, *c));
                por(&mut texto, "]\r\n");
            }
            Operacao::ApagarValor(nome) => {
                gravar_nome(&mut texto, nome);
                por(&mut texto, "-\r\n");
            }
            Operacao::Gravar { nome, tipo, dados } => {
                gravar_nome(&mut texto, nome);
                match (*tipo, dados.first_chunk()) {
                    (TIPO_TEXTO, _) => {
                        let mut largos: Vec<u16> = dados
                            .chunks(2)
                            .map(|b| u16::from_le_bytes([b[0], b.get(1).copied().unwrap_or(0)]))
                            .collect();
                        largos.truncate(ate_nulo(&largos).len());
                        gravar_entre_aspas(&mut texto, &largos);
                    }
                    (TIPO_DWORD, Some(b)) if dados.len() == 4 => {
                        por(&mut texto, &format!("dword:{:08x}", u32::from_le_bytes(*b)));
                    }
                    _ => {
                        por(
                            &mut texto,
                            &match *tipo {
                                TIPO_BINARIO => "hex:".to_string(),
                                _ => format!("hex({tipo:x}):"),
                            },
                        );
                        gravar_bytes(&mut texto, dados);
                    }
                }
                por(&mut texto, "\r\n");
            }
        }
    }
    por(&mut texto, "\r\n");
    texto.iter().flat_map(|u| u.to_le_bytes()).collect()
}

fn gravar_nome(texto: &mut Vec<u16>, nome: &[u16]) {
    if nome.is_empty() {
        texto.push(u16::from(b'@'));
    } else {
        gravar_entre_aspas(texto, nome);
    }
    texto.push(u16::from(b'='));
}

fn gravar_entre_aspas(texto: &mut Vec<u16>, conteudo: &[u16]) {
    texto.push(0x22);
    for c in conteudo {
        if matches!(c, 0x22 | 0x5C) {
            texto.push(0x5C);
        }
        gravar_letra(texto, *c);
    }
    texto.push(0x22);
}

fn gravar_letra(texto: &mut Vec<u16>, letra: u16) {
    if letra == 0x0A {
        texto.push(0x0D);
    }
    texto.push(letra);
}

fn gravar_bytes(texto: &mut Vec<u16>, dados: &[u8]) {
    // A coluna conta desde o último LF, mesmo que ele esteja dentro do nome.
    let mut inicio = texto.iter().rposition(|c| *c == 0x0A).map_or(0, |i| i + 1);
    for (i, b) in dados.iter().enumerate() {
        texto.extend(format!("{b:02x}").encode_utf16());
        if i + 1 == dados.len() {
            break;
        }
        texto.push(u16::from(b','));
        if texto.len() - inicio > COLUNA_MAXIMA {
            texto.extend("\\\r\n".encode_utf16());
            inicio = texto.len();
            texto.extend("  ".encode_utf16());
        }
    }
}

fn fim_de_linha(c: u16) -> bool {
    c == u16::from(b'\r') || c == u16::from(b'\n')
}

#[derive(Clone, Copy)]
enum Tipo {
    Texto,
    Dword,
    Hex(u32),
}

impl Tipo {
    fn numero(self) -> u32 {
        match self {
            Tipo::Texto => TIPO_TEXTO,
            Tipo::Dword => TIPO_DWORD,
            Tipo::Hex(n) => n,
        }
    }
}

struct Cursor<'a> {
    resto: &'a [u16],
    /// A linha acabou dentro de aspas.
    texto_aberto: bool,
}

impl Cursor<'_> {
    fn proximo(&mut self) -> Option<u16> {
        let (c, resto) = self.resto.split_first()?;
        self.resto = resto;
        Some(*c)
    }

    fn come(&mut self, c: char) -> bool {
        self.come_texto(c.encode_utf8(&mut [0; 4]))
    }

    fn come_texto(&mut self, t: &str) -> bool {
        let n = t.encode_utf16().count();
        let igual = self.resto.len() >= n && t.encode_utf16().eq(self.resto[..n].iter().copied());
        if igual {
            self.resto = &self.resto[n..];
        }
        igual
    }

    fn espacos(&mut self) {
        while self.come(' ') || self.come('\t') {}
    }

    /// Só espaços ou um comentário até o fim da linha.
    fn terminou(&mut self) -> bool {
        self.espacos();
        self.resto.is_empty() || self.resto[0] == u16::from(b';')
    }

    /// Conteúdo entre aspas, já depois da aspa de abertura.
    fn entre_aspas(&mut self) -> Option<Vec<u16>> {
        let mut saida = Vec::new();
        self.texto_aberto = true;
        loop {
            match self.proximo()? {
                0x22 => {
                    self.texto_aberto = false;
                    return Some(saida);
                }
                0x5C => match self.proximo()? {
                    c @ (0x22 | 0x5C) => saida.push(c),
                    _ => {
                        self.texto_aberto = false;
                        return None;
                    }
                },
                c => saida.push(c),
            }
        }
    }

    fn hexadecimal(&mut self, maximo: usize) -> Option<u32> {
        let digito = |c: &u16| char::from_u32(u32::from(*c)).and_then(|c| c.to_digit(16));
        let n = self
            .resto
            .iter()
            .take_while(|c| digito(c).is_some())
            .count();
        if n == 0 || n > maximo {
            return None;
        }
        let valor = self.resto[..n]
            .iter()
            .filter_map(digito)
            .fold(0, |v, d| v << 4 | d);
        self.resto = &self.resto[n..];
        Some(valor)
    }
}

fn ler_chave(c: &mut Cursor) -> Option<Operacao> {
    let apagar = c.come('-');
    let fim = c.resto.iter().rposition(|x| *x == u16::from(b']'))?;
    let barra = u16::from(b'\\');
    // Barras repetidas ou no fim não criam níveis vazios.
    let caminho = ate_nulo(&c.resto[..fim])
        .split(|x| *x == barra)
        .enumerate()
        .filter(|(i, parte)| *i == 0 || !parte.is_empty())
        .map(|(_, parte)| parte)
        .collect::<Vec<_>>()
        .join(&barra);
    const RAIZES: [&str; 5] = [
        "HKEY_CLASSES_ROOT",
        "HKEY_CURRENT_USER",
        "HKEY_LOCAL_MACHINE",
        "HKEY_USERS",
        "HKEY_CURRENT_CONFIG",
    ];
    let raiz = caminho.split(|x| *x == u16::from(b'\\')).next()?;
    let raiz = String::from_utf16_lossy(raiz);
    if !RAIZES.iter().any(|r| raiz.eq_ignore_ascii_case(r)) {
        return None;
    }
    Some(if apagar {
        Operacao::ApagarChave(caminho)
    } else {
        Operacao::AbrirChave(caminho)
    })
}

fn ate_nulo(t: &[u16]) -> &[u16] {
    t.split(|u| *u == 0).next().unwrap_or_default()
}

fn ler_nome(c: &mut Cursor) -> Option<Vec<u16>> {
    let nome = if c.come('@') {
        Vec::new()
    } else if c.come('"') {
        let mut nome = c.entre_aspas()?;
        nome.truncate(ate_nulo(&nome).len());
        nome
    } else {
        return None;
    };
    c.espacos();
    c.come('=').then_some(nome)
}

/// `None`: linha inválida. `Some(None)`: apagar o valor.
#[allow(clippy::type_complexity)]
fn ler_valor<'a>(
    c: &mut Cursor<'a>,
    linhas: &mut impl Iterator<Item = &'a [u16]>,
) -> Option<Option<(Tipo, Vec<u8>)>> {
    c.espacos();
    let valor = if c.come('-') {
        None
    } else if c.come('"') {
        let mut texto = c.entre_aspas()?;
        texto.push(0);
        Some((
            Tipo::Texto,
            texto.iter().flat_map(|u| u.to_le_bytes()).collect(),
        ))
    } else if c.come_texto("dword:") {
        c.espacos();
        Some((Tipo::Dword, c.hexadecimal(8)?.to_le_bytes().to_vec()))
    } else if c.come_texto("hex") {
        let tipo = if c.come('(') {
            let t = c.hexadecimal(8)?;
            if !c.come(')') {
                return None;
            }
            t
        } else {
            TIPO_BINARIO
        };
        if !c.come(':') {
            return None;
        }
        return Some(Some((Tipo::Hex(tipo), ler_bytes(c, linhas)?)));
    } else {
        return None;
    };
    c.terminou().then_some(valor)
}

fn ler_bytes<'a>(
    c: &mut Cursor<'a>,
    linhas: &mut impl Iterator<Item = &'a [u16]>,
) -> Option<Vec<u8>> {
    let mut saida = Vec::new();
    loop {
        if c.terminou() {
            return Some(saida);
        }
        if c.come('\\') {
            if !c.terminou() {
                return None;
            }
            // Linhas vazias ou só com comentário não interrompem a continuação.
            c.resto = linhas
                .find(|l| {
                    !Cursor {
                        resto: l,
                        texto_aberto: false,
                    }
                    .terminou()
                })
                .unwrap_or_default();
            c.espacos();
            if c.resto.first() == Some(&u16::from(b'\\')) {
                return None;
            }
            continue;
        }
        saida.push(c.hexadecimal(2)? as u8);
        c.espacos();
        if !c.come(',') {
            return c.terminou().then_some(saida);
        }
    }
}

/// Tipos que o formato antigo grava na página de código, com o nome junto.
fn passa_pela_pagina(tipo: Tipo) -> bool {
    matches!(tipo, Tipo::Hex(TIPO_TEXTO_EXPANSIVEL | TIPO_LISTA_TEXTOS))
}

/// Completa o terminador de textos e converte os do formato antigo.
fn ajustar(tipo: Tipo, mut dados: Vec<u8>, antigo: bool, pagina: &impl PaginaCodigo) -> Vec<u8> {
    let Tipo::Hex(numero) = tipo else {
        return dados;
    };
    if antigo && passa_pela_pagina(tipo) {
        dados = pagina
            .ler(&dados)
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
    }
    if matches!(
        numero,
        TIPO_TEXTO | TIPO_TEXTO_EXPANSIVEL | TIPO_LISTA_TEXTOS
    ) && !dados.is_empty()
        && dados.len().is_multiple_of(2)
        && !dados.ends_with(&[0, 0])
    {
        dados.extend([0, 0]);
    }
    dados
}
