//! Conversão de texto entre bytes e letras. A página padrão do sistema é a UTF-8 (65001), como o
//! Windows permite configurar; as outras saem das tabelas de `basculante_formatos::nls`.

use crate::*;
use basculante_formatos::nls::estado::{Convertido, Pagina7};
use basculante_formatos::nls::{self, Pagina};

const UTF8: u32 = 65001;
/// Página de símbolos: só soma 0xf000.
const SIMBOLOS: u32 = 42;
const SEPARAR_ACENTOS: u32 = 0x02;
const DESENHAR_CONTROLES: u32 = 0x04;
const RECUSAR_INVALIDO: u32 = 0x08;
const RECUSAR_INVALIDO_LARGO: u32 = 0x80;
const DESCARTAR_ACENTOS: u32 = 0x10;
const MANTER_ACENTOS: u32 = 0x20;
const ACENTO_VIRA_PADRAO: u32 = 0x40;
const JUNTAR_ACENTOS: u32 = 0x200;
const SO_PAR_EXATO: u32 = 0x400;

enum Conversao {
    Utf8,
    Simbolos,
    Tabela(&'static Pagina),
    Estado(Pagina7),
}

/// 0 e 1 são as páginas padrão do sistema, 2 é a do Macintosh e 3 é a da thread.
fn conversao(pagina: u32) -> Option<Conversao> {
    match pagina {
        0 | 1 | 3 | UTF8 => Some(Conversao::Utf8),
        SIMBOLOS => Some(Conversao::Simbolos),
        2 => conversao(10000),
        _ => match Pagina7::nova(pagina) {
            Some(p) => Some(Conversao::Estado(p)),
            None => nls::paginas().pagina(pagina).map(Conversao::Tabela),
        },
    }
}

pub extern "win64" fn get_acp() -> u32 {
    UTF8
}

pub extern "win64" fn is_valid_code_page(pagina: u32) -> i32 {
    i32::from(pagina > 3 && pagina != SIMBOLOS && conversao(pagina).is_some())
}

/// Lê UTF-8 trocando cada trecho inválido por U+FFFD, com o agrupamento do Windows: a continuação
/// que torna o caractere inválido (longo demais, substituto ou acima de U+10FFFF) entra no trecho.
pub fn ler_utf8(texto: &[u8]) -> (String, bool) {
    let mut saida = String::with_capacity(texto.len());
    let mut trocou = false;
    let mut resto = texto.iter().copied().peekable();
    while let Some(b) = resto.next() {
        let (faltam, segundo) = match b {
            0..=0x7f => (0, 0..=0),
            0xc2..=0xdf => (1, 0x80..=0xbf),
            0xe0 => (2, 0xa0..=0xbf),
            0xed => (2, 0x80..=0x9f),
            0xe1..=0xef => (2, 0x80..=0xbf),
            0xf0 => (3, 0x90..=0xbf),
            0xf1..=0xf3 => (3, 0x80..=0xbf),
            0xf4 => (3, 0x80..=0x8f),
            _ => {
                trocou = true;
                saida.push(char::REPLACEMENT_CHARACTER);
                continue;
            }
        };
        let mascara = if faltam == 0 { 0x7f } else { 0x3f >> faltam };
        let mut valor = Some(u32::from(b) & mascara);
        for n in 0..faltam {
            let continuacao = resto.next_if(|c| c & 0xc0 == 0x80);
            valor = match (valor, continuacao) {
                (Some(v), Some(c)) if n > 0 || segundo.contains(&c) => {
                    Some(v << 6 | u32::from(c) & 0x3f)
                }
                _ => None,
            };
            if valor.is_none() {
                break;
            }
        }
        let c = valor.and_then(char::from_u32);
        trocou |= c.is_none();
        saida.push(c.unwrap_or(char::REPLACEMENT_CHARACTER));
    }
    (saida, trocou)
}

/// Quantos bytes do fim são só o começo de um caractere.
pub fn comeco_no_fim(texto: &[u8]) -> usize {
    let e_comeco = |t: &[u8]| {
        std::str::from_utf8(t).is_err_and(|e| e.valid_up_to() == 0 && e.error_len().is_none())
    };
    let maior = texto.len().min(3);
    (1..=maior)
        .rev()
        .find(|n| e_comeco(&texto[texto.len() - n..]))
        .unwrap_or(0)
}

/// Os bytes de `CPINFO`, a letra padrão e o número da página. Só as páginas com estado, menos a
/// UTF-7, gravam os dois do fim, que não querem dizer nada.
fn dados_da_pagina(pagina: u32) -> Option<([u8; 20], u16, u32)> {
    let mut dados = [0; 20];
    match conversao(pagina)? {
        Conversao::Utf8 => {
            dados[0] = 4; // maior caractere, em bytes
            dados[4] = b'?';
            Some((dados, 0xfffd, UTF8))
        }
        Conversao::Simbolos => None,
        Conversao::Tabela(p) => {
            dados[0] = p.maior;
            dados[4..6].copy_from_slice(&p.padrao);
            dados[6..18].copy_from_slice(&p.guias);
            Some((dados, p.padrao_largo, p.numero.into()))
        }
        Conversao::Estado(p) => {
            let largo;
            (dados[0], dados[4], largo) = p.dados();
            Some((dados, largo, p.numero()))
        }
    }
}

/// # Safety
/// `info` precisa apontar para 20 bytes graváveis.
pub unsafe extern "win64" fn get_cp_info(pagina: u32, info: *mut u8) -> i32 {
    match dados_da_pagina(pagina).filter(|_| !info.is_null()) {
        // SAFETY: garantido por quem chama.
        Some((dados, _, numero)) => unsafe {
            let n = match Pagina7::nova(numero) {
                None | Some(Pagina7::Utf7) => 18,
                Some(_) => 20,
            };
            info.copy_from_nonoverlapping(dados.as_ptr(), n);
        },
        None => return falhar(ERRO_PARAMETRO_INVALIDO, FALSO),
    }
    VERDADEIRO
}

/// Se o byte começa uma letra de dois.
pub extern "win64" fn is_dbcs_lead_byte_ex(pagina: u32, byte: u8) -> i32 {
    let Some((dados, ..)) = dados_da_pagina(pagina) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    let guia = dados[6..18]
        .chunks(2)
        .any(|f| f[0] != 0 && (f[0]..=f[1]).contains(&byte));
    i32::from(guia)
}
pub extern "win64" fn is_dbcs_lead_byte(byte: u8) -> i32 {
    is_dbcs_lead_byte_ex(0, byte)
}

/// O nome é só o número da página.
///
/// # Safety
/// `info` precisa apontar para 544 bytes graváveis.
pub unsafe extern "win64" fn get_cp_info_ex(pagina: u32, opcoes: u32, info: *mut u8) -> i32 {
    let Some((dados, padrao, numero)) = dados_da_pagina(pagina).filter(|_| !info.is_null()) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    // As duas UTF não olham as opções.
    if opcoes != 0 && !matches!(numero, 65000 | UTF8) {
        return falhar(ERRO_OPCOES_INVALIDAS, FALSO);
    }
    let mut tudo = [0; 544];
    tudo[..18].copy_from_slice(&dados[..18]);
    tudo[18..20].copy_from_slice(&padrao.to_le_bytes());
    tudo[20..24].copy_from_slice(&numero.to_le_bytes());
    for (i, b) in numero.to_string().into_bytes().into_iter().enumerate() {
        tudo[24 + i * 2] = b;
    }
    // Para estas duas o Windows não acha o nome: preenche o resto e falha, sem dizer o erro.
    let sem_nome = matches!(numero, 1147 | 20949);
    let n = if sem_nome { 24 } else { tudo.len() };
    // SAFETY: garantido por quem chama.
    unsafe { info.copy_from_nonoverlapping(tudo.as_ptr(), n) };
    i32::from(!sem_nome)
}

/// Texto de entrada: tamanho negativo quer dizer "até o zero, inclusive".
///
/// # Safety
/// `de` precisa ser nulo, ou ter `n` itens, ou terminar em zero.
pub unsafe fn entrada<'a, T: Copy + PartialEq + Default>(de: *const T, n: i32) -> Option<&'a [T]> {
    if de.is_null() || n == 0 {
        return None;
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        let n = usize::try_from(n).unwrap_or_else(|_| tamanho(de) + 1);
        Some(std::slice::from_raw_parts(de, n))
    }
}

/// Itens antes do zero final.
///
/// # Safety
/// `de` precisa terminar em zero.
pub unsafe fn tamanho<T: Copy + PartialEq + Default>(de: *const T) -> usize {
    // SAFETY: para no primeiro zero, que existe.
    (0..)
        .take_while(|i| unsafe { de.add(*i).read_unaligned() } != T::default())
        .count()
}

/// Copia o que couber e devolve o total; com espaço zero, só informa o tamanho necessário.
///
/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
pub unsafe fn entregar<T: Copy>(texto: &[T], para: *mut T, cabe: i32) -> i32 {
    if cabe != 0 {
        let n = texto.len().min(cabe as usize);
        // SAFETY: garantido por quem chama; `n` não passa de nenhum dos dois lados.
        unsafe { para.copy_from_nonoverlapping(texto.as_ptr(), n) };
        if n < texto.len() {
            return falhar(ERRO_BUFFER_PEQUENO, 0);
        }
    }
    i32::try_from(texto.len()).unwrap_or_else(|_| falhar(ERRO_PARAMETRO_INVALIDO, 0))
}

/// Entrega o que coube de uma página com estado, até o último ponto em que o Windows para.
///
/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
unsafe fn entregar_convertido<T: Copy>(texto: &Convertido<T>, para: *mut T, cabe: i32) -> i32 {
    let limite = if cabe == 0 { usize::MAX } else { cabe as usize };
    let vai = &texto.tudo[..texto.cabem(limite)];
    if cabe != 0 {
        // SAFETY: garantido por quem chama; não passa de `cabe`.
        unsafe { para.copy_from_nonoverlapping(vai.as_ptr(), vai.len()) };
    }
    if texto.falta_espaco(limite) {
        return falhar(ERRO_BUFFER_PEQUENO, 0);
    }
    if texto.recusado {
        return falhar(ERRO_TEXTO_INVALIDO, 0);
    }
    i32::try_from(vai.len()).unwrap_or_else(|_| falhar(ERRO_PARAMETRO_INVALIDO, 0))
}

/// Lê bytes por uma tabela. O segundo valor é o erro que fez parar, ou zero.
fn alargar(p: &Pagina, opcoes: u32, texto: &[u8], cabe: usize) -> (Vec<u16>, u32) {
    let mut saida = Vec::with_capacity(texto.len());
    let mut resto = texto;
    while let Some((&b, depois)) = resto.split_first() {
        resto = depois;
        let mut letra = p.letra(b);
        let mut invalida = false;
        if p.guia(b) {
            // Sem o segundo byte, ou com zero no lugar dele, a letra já é a padrão.
            match resto.split_first() {
                Some((&segundo, depois)) if segundo != 0 => {
                    resto = depois;
                    letra = p.dupla(b, segundo);
                    invalida = p.invalida(letra, &[b, segundo]);
                }
                _ if opcoes & RECUSAR_INVALIDO != 0 && saida.len() < cabe => {
                    return (saida, ERRO_TEXTO_INVALIDO);
                }
                _ => {}
            }
        } else if let Some(d) = p.desenho(b).filter(|_| opcoes & DESENHAR_CONTROLES != 0) {
            letra = d;
        } else {
            invalida = p.invalida(letra, &[b]);
        }
        if saida.len() >= cabe {
            return (saida, ERRO_BUFFER_PEQUENO);
        }
        match nls::paginas().separar(letra) {
            // Se a letra couber e os acentos não, eles se perdem sem erro.
            Some(partes) if opcoes & SEPARAR_ACENTOS != 0 => {
                saida.extend(partes.iter().take(cabe - saida.len()));
            }
            _ => saida.push(letra),
        }
        if invalida && opcoes & RECUSAR_INVALIDO != 0 {
            return (saida, ERRO_TEXTO_INVALIDO);
        }
    }
    (saida, 0)
}

/// # Safety
/// Ponteiros e tamanhos como na documentação da função.
pub unsafe extern "win64" fn multi_byte_to_wide_char(
    pagina: u32,
    opcoes: u32,
    de: *const u8,
    n: i32,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let texto = unsafe { entrada(de, n) }
        .filter(|_| cabe >= 0 && (cabe == 0 || !para.is_null() && de.addr() != para.addr()));
    let (Some(texto), Some(conversao)) = (texto, conversao(pagina)) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    let aceitas = match conversao {
        Conversao::Utf8 => opcoes & !0x0f == 0,
        Conversao::Simbolos => opcoes == 0,
        // Letra pronta e letra separada ao mesmo tempo não dá.
        Conversao::Tabela(_) => opcoes & !0x0f == 0 && opcoes & 3 != 3,
        Conversao::Estado(p) => opcoes == 0 || opcoes == RECUSAR_INVALIDO && p.recusa(),
    };
    if !aceitas {
        return falhar(ERRO_OPCOES_INVALIDAS, 0);
    }
    let limite = if cabe == 0 { usize::MAX } else { cabe as usize };
    let (largo, erro) = match conversao {
        Conversao::Utf8 => {
            let (texto, trocou) = ler_utf8(texto);
            // Aqui a recusa só vem no fim, com tudo já gravado.
            let recusou = opcoes & RECUSAR_INVALIDO != 0 && trocou;
            let erro = if recusou { ERRO_TEXTO_INVALIDO } else { 0 };
            (texto.encode_utf16().collect(), erro)
        }
        Conversao::Simbolos => {
            let simbolo = |b: &u8| u16::from(*b) + if *b < 0x20 { 0 } else { 0xf000 };
            (texto.iter().map(simbolo).collect::<Vec<_>>(), 0)
        }
        Conversao::Tabela(p) => alargar(p, opcoes, texto, limite),
        Conversao::Estado(p) => {
            let largo = p.ler(texto, opcoes != 0);
            if cabe != 0 && p.marca_vazio() && largo.cabem(limite) == 0 {
                // SAFETY: há espaço para uma letra; o Windows deixa um zero quando nada saiu.
                unsafe { para.write_unaligned(0) };
            }
            // SAFETY: garantido por quem chama.
            return unsafe { entregar_convertido(&largo, para, cabe) };
        }
    };
    // SAFETY: garantido por quem chama.
    let total = unsafe { entregar(&largo, para, cabe) };
    if erro != 0 && largo.len() <= limite {
        return falhar(erro, 0);
    }
    total
}

/// Texto de uma página de código que se sabe que existe; as outras valem como a do sistema.
pub fn alargar_na_pagina(pagina: u32, texto: &[u8]) -> Vec<u16> {
    match conversao(pagina) {
        Some(Conversao::Tabela(p)) => alargar(p, 0, texto, usize::MAX).0,
        Some(Conversao::Estado(p)) => p.ler(texto, false).tudo,
        _ => ler_utf8(texto).0.encode_utf16().collect(),
    }
}

/// Bytes saindo de uma conversão por tabela.
struct Saida {
    bytes: Vec<u8>,
    lugar: usize,
    /// O que a função devolve: com letra padrão de dois bytes, passa do que foi gravado.
    total: usize,
    cabe: usize,
    /// Onde começou a última letra, no texto e na conta.
    ultima: Option<(usize, usize)>,
}

impl Saida {
    /// `anda` é menor que os bytes no caso da letra padrão de dois bytes: a letra seguinte grava
    /// por cima do segundo byte, mas a conta vale por dois. O que limita é o lugar, não a conta.
    fn por(&mut self, bytes: &[u8], anda: usize) -> bool {
        let fim = self.lugar + bytes.len();
        if fim > self.cabe {
            return false;
        }
        self.bytes.resize(self.bytes.len().max(fim), 0);
        self.bytes[self.lugar..fim].copy_from_slice(bytes);
        self.ultima = Some((self.lugar, self.total));
        self.lugar += anda;
        self.total += bytes.len();
        true
    }

    /// Volta para gravar por cima da última letra.
    fn voltar(&mut self) {
        if let Some((lugar, total)) = self.ultima {
            (self.lugar, self.total) = (lugar, total);
        }
    }
}

/// Escreve letras por uma tabela. Devolve também se usou a letra padrão e se coube tudo.
fn estreitar(
    p: &Pagina,
    opcoes: u32,
    texto: &[u16],
    padrao: &[u8],
    cabe: usize,
) -> (Saida, bool, bool) {
    let (tabelas, letras) = (nls::paginas(), nls::letras());
    let mut saida = Saida {
        bytes: Vec::with_capacity(texto.len()),
        lugar: 0,
        total: 0,
        cabe,
        ultima: None,
    };
    let certo = opcoes & JUNTAR_ACENTOS != 0;
    let anda = if certo { padrao.len() } else { 1 };
    let mut usou = false;
    let mut i = 0;
    while let Some(&primeira) = texto.get(i) {
        let mut letra = primeira;
        i += 1;
        if certo {
            let junta = |s: &u16| tabelas.juntar(letra, *s);
            if let Some(pronta) = texto.get(i).and_then(junta) {
                letra = pronta;
                i += 1;
            } else if letras.sinal(letra) {
                if opcoes & DESCARTAR_ACENTOS != 0 {
                    continue;
                }
                if opcoes & ACENTO_VIRA_PADRAO != 0 {
                    // Uma letra de dois bytes que já termina na padrão passa por trocada.
                    let ultima = saida
                        .ultima
                        .map_or(&[][..], |(l, _)| &saida.bytes[l..saida.lugar]);
                    if ultima.len() == 2 && ultima.ends_with(padrao) {
                        continue;
                    }
                    // O Windows não confere o espaço ao voltar e pode gravar além dele; nós não.
                    usou = true;
                    saida.voltar();
                    if !saida.por(padrao, anda) {
                        return (saida, usou, false);
                    }
                    continue;
                }
            }
        }
        let exata = p.volta(letra);
        if let Some(b) = exata.or_else(|| p.parecida(letra)) {
            let bytes = b.to_be_bytes();
            let bytes = &bytes[usize::from(b < 0x100)..];
            if !saida.por(bytes, bytes.len()) {
                return (saida, usou, false);
            }
            if exata.is_some() || opcoes & SO_PAR_EXATO == 0 {
                continue;
            }
            // A parecida foi gravada, e a padrão vai por cima: pode sobrar um byte dela.
            saida.voltar();
        }
        if saida.por(padrao, anda) {
            usou = true;
        } else {
            // Se só cabe um byte, vai a letra padrão da página, e aí falta espaço.
            usou |= saida.por(&p.padrao[..1], 1);
            return (saida, usou, false);
        }
    }
    (saida, usou, true)
}

/// # Safety
/// Ponteiros e tamanhos como na documentação da função.
pub unsafe extern "win64" fn wide_char_to_multi_byte(
    pagina: u32,
    opcoes: u32,
    de: *const u16,
    n: i32,
    para: *mut u8,
    cabe: i32,
    padrao: *const u8,
    usou: *mut i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let texto = unsafe { entrada(de, n) }
        .filter(|_| cabe >= 0 && (cabe == 0 || !para.is_null() && de.addr() != para.addr()));
    let (Some(texto), Some(conversao)) = (texto, conversao(pagina)) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    if matches!(conversao, Conversao::Estado(_)) && !(padrao.is_null() && usou.is_null()) {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    const ACENTOS: u32 = DESCARTAR_ACENTOS | MANTER_ACENTOS | ACENTO_VIRA_PADRAO;
    let aceitas = match conversao {
        Conversao::Utf8 => {
            opcoes & !(ACENTOS | RECUSAR_INVALIDO_LARGO | JUNTAR_ACENTOS | SO_PAR_EXATO) == 0
        }
        Conversao::Simbolos => opcoes == 0,
        Conversao::Tabela(_) => {
            let livres = if opcoes & JUNTAR_ACENTOS != 0 {
                ACENTOS
            } else {
                0
            };
            opcoes & !(livres | JUNTAR_ACENTOS | SO_PAR_EXATO) == 0
        }
        Conversao::Estado(p) => opcoes == 0 || opcoes == RECUSAR_INVALIDO_LARGO && p.recusa(),
    };
    if !aceitas {
        return falhar(ERRO_OPCOES_INVALIDAS, 0);
    }
    let gravar_usou = |valor: bool| {
        if !usou.is_null() {
            // SAFETY: não é nulo, e quem chama garante que é gravável.
            unsafe { usou.write_unaligned(i32::from(valor)) };
        }
    };
    match conversao {
        Conversao::Utf8 => {
            let mut trocou = false;
            let curto: String = char::decode_utf16(texto.iter().copied())
                .map(|c| {
                    c.unwrap_or_else(|_| {
                        trocou = true;
                        char::REPLACEMENT_CHARACTER
                    })
                })
                .collect();
            if cabe != 0 && curto.len() > cabe as usize {
                let inteiras = curto.floor_char_boundary(cabe as usize);
                // SAFETY: garantido por quem chama; não passa de `cabe`.
                unsafe { para.copy_from_nonoverlapping(curto.as_ptr(), inteiras) };
                return falhar(ERRO_BUFFER_PEQUENO, 0);
            }
            gravar_usou(trocou);
            // SAFETY: garantido por quem chama.
            let total = unsafe { entregar(curto.as_bytes(), para, cabe) };
            if trocou && opcoes & RECUSAR_INVALIDO_LARGO != 0 {
                return falhar(ERRO_TEXTO_INVALIDO, 0);
            }
            total
        }
        Conversao::Simbolos => {
            if !padrao.is_null() || !usou.is_null() {
                return falhar(ERRO_PARAMETRO_INVALIDO, 0);
            }
            let byte = |l: &u16| match l {
                0..0x20 | 0xf020..=0xf0ff => Some(*l as u8),
                _ => None,
            };
            match texto.iter().map(byte).collect::<Option<Vec<_>>>() {
                // SAFETY: garantido por quem chama.
                Some(curto) => unsafe { entregar(&curto, para, cabe) },
                None => falhar(ERRO_TEXTO_INVALIDO, 0),
            }
        }
        // SAFETY: garantido por quem chama.
        Conversao::Estado(p) => unsafe {
            entregar_convertido(&p.escrever(texto, opcoes != 0), para, cabe)
        },
        Conversao::Tabela(p) => {
            let mut letra_padrao = vec![p.padrao[0]];
            if !padrao.is_null() {
                // SAFETY: quem chama garante um caractere: o segundo byte só existe com guia.
                unsafe {
                    letra_padrao[0] = padrao.read();
                    if p.guia(letra_padrao[0]) {
                        letra_padrao.push(padrao.add(1).read());
                    }
                }
            }
            let limite = if cabe == 0 { usize::MAX } else { cabe as usize };
            let (saida, trocou, coube) = estreitar(p, opcoes, texto, &letra_padrao, limite);
            gravar_usou(trocou);
            if cabe != 0 {
                // SAFETY: garantido por quem chama; `estreitar` não passa de `cabe`.
                unsafe { para.copy_from_nonoverlapping(saida.bytes.as_ptr(), saida.bytes.len()) };
            }
            match i32::try_from(saida.total) {
                Ok(total) if coube => total,
                Ok(_) => falhar(ERRO_BUFFER_PEQUENO, 0),
                Err(_) => falhar(ERRO_PARAMETRO_INVALIDO, 0),
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::ler_utf8;

    /// Resultados observados no Windows.
    #[test]
    fn agrupa_invalidos_como_o_windows() {
        for (bytes, trechos) in [
            (&b"\xe0\x80"[..], 1),
            (b"\xed\xa0\x80", 2),
            (b"\xf4\x90\x80\x80", 3),
            (b"\xf5\x80", 2),
            (b"\xe2\x80", 1),
        ] {
            assert_eq!(ler_utf8(bytes), ("\u{fffd}".repeat(trechos), true));
        }
        let certo = "a\u{7ff}\u{800}\u{ffff}\u{10000}\u{10ffff}";
        assert_eq!(ler_utf8(certo.as_bytes()), (certo.into(), false));
    }
}
