//! Conversão de texto. Por enquanto a única página de código é a UTF-8 (65001), que também é a
//! padrão do sistema, como o Windows permite configurar.

use crate::*;

const UTF8: u32 = 65001;
const RECUSAR_INVALIDO: u32 = 0x08;
const RECUSAR_INVALIDO_LARGO: u32 = 0x80;

pub extern "win64" fn get_acp() -> u32 {
    UTF8
}

pub extern "win64" fn is_valid_code_page(pagina: u32) -> i32 {
    i32::from(pagina == UTF8)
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

/// 0 e 1 são as páginas padrão do sistema; 3 é a da thread.
fn e_utf8(pagina: u32) -> bool {
    matches!(pagina, 0 | 1 | 3 | UTF8)
}

/// # Safety
/// `info` precisa apontar para 20 bytes graváveis.
pub unsafe extern "win64" fn get_cp_info(pagina: u32, info: *mut u8) -> i32 {
    if !e_utf8(pagina) || info.is_null() {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    let mut dados = [0; 18];
    dados[0] = 4; // maior caractere, em bytes
    dados[4] = b'?';
    // SAFETY: garantido por quem chama.
    unsafe { info.copy_from_nonoverlapping(dados.as_ptr(), dados.len()) };
    VERDADEIRO
}

/// Texto de entrada: tamanho negativo quer dizer "até o zero, inclusive".
///
/// # Safety
/// `de` precisa ser nulo, ou ter `n` itens, ou terminar em zero.
unsafe fn entrada<'a, T: Copy + PartialEq + Default>(de: *const T, n: i32) -> Option<&'a [T]> {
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
unsafe fn entregar<T: Copy>(texto: &[T], para: *mut T, cabe: i32) -> i32 {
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
    let texto = unsafe { entrada(de, n) };
    let Some(texto) =
        texto.filter(|_| e_utf8(pagina) && cabe >= 0 && (cabe == 0 || !para.is_null()))
    else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    if opcoes & !0x0f != 0 {
        return falhar(ERRO_OPCOES_INVALIDAS, 0);
    }
    let (texto, trocou) = ler_utf8(texto);
    if opcoes & RECUSAR_INVALIDO != 0 && trocou {
        return falhar(ERRO_TEXTO_INVALIDO, 0);
    }
    let largo: Vec<u16> = texto.encode_utf16().collect();
    // SAFETY: garantido por quem chama.
    unsafe { entregar(&largo, para, cabe) }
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
    _padrao: *const u8,
    usou: *mut i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let texto = unsafe { entrada(de, n) };
    let Some(texto) =
        texto.filter(|_| e_utf8(pagina) && cabe >= 0 && (cabe == 0 || !para.is_null()))
    else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    let mut trocou = false;
    let curto: String = char::decode_utf16(texto.iter().copied())
        .map(|c| {
            c.unwrap_or_else(|_| {
                trocou = true;
                char::REPLACEMENT_CHARACTER
            })
        })
        .collect();
    if trocou && opcoes & RECUSAR_INVALIDO_LARGO != 0 {
        return falhar(ERRO_TEXTO_INVALIDO, 0);
    }
    if !usou.is_null() {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { usou.write_unaligned(i32::from(trocou)) };
    }
    // SAFETY: garantido por quem chama.
    unsafe { entregar(curto.as_bytes(), para, cabe) }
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
