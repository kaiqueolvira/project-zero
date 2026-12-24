//! Idiomas: nomes, códigos, listas e os dados de cada um. Requisitos em `specs/A06/SPEC.md`.

use crate::texto::{entregar, tamanho, wide_char_to_multi_byte};
use crate::*;
use basculante_formatos::nls::idiomas::{self, idiomas, Idioma, Tela, GENITIVO, SEM_CODIGO};
use std::sync::OnceLock;

const INGLES: u32 = 0x409;
const PORTUGUES: u32 = 0x416;
/// O da pessoa, quando ele não tem código próprio.
const DA_PESSOA_SEM_CODIGO: u32 = 0xc00;
/// Nos códigos e nos nomes: não trocar uma língua sozinha pelo lugar mais comum.
const ACEITAR_NEUTRO: u32 = 0x800_0000;
const COMO_NUMERO: u32 = 0x2000_0000;
const PAGINA_DO_SISTEMA: u32 = 0x4000_0000;
/// Bits altos do tipo que a função aceita; metade deles não faz nada.
const DO_PEDIDO: u32 = 0xf0ff_0000;
/// O limite dos nomes, contando o zero do fim.
const MAIOR_NOME: usize = 85;
const ERRO_DO_BUFFER_DA_PESSOA: u32 = 266;

thread_local! {
    static DA_THREAD: Cell<Option<u32>> = const { Cell::new(None) };
    static TELA_DA_THREAD: Cell<Option<u32>> = const { Cell::new(None) };
}
/// O primeiro nome sem código que o programa usou: é dele que fala o código que quer dizer "sem código".
static PRIMEIRO_SEM_CODIGO: OnceLock<Idioma> = OnceLock::new();

/// O idioma do hospedeiro, da primeira destas variáveis que tiver algum.
fn do_hospedeiro(variaveis: [&str; 3]) -> &'static str {
    let valor = |n| std::env::var(n).ok().filter(|v: &String| !v.is_empty());
    let texto = variaveis.into_iter().find_map(valor).unwrap_or_default();
    let nome = texto.split(['.', '@']).next().unwrap_or_default();
    match idiomas().resolver(nome) {
        "" => "en-US",
        achado => achado,
    }
}

/// Nome do idioma da pessoa, o dos formatos.
pub fn da_pessoa() -> &'static str {
    static NOME: OnceLock<&str> = OnceLock::new();
    NOME.get_or_init(|| do_hospedeiro(["LC_ALL", "LC_TIME", "LANG"]))
}

/// Código do idioma da pessoa.
pub fn codigo_da_pessoa() -> u32 {
    com_codigo(&idiomas().do_nome(da_pessoa()))
}

fn com_codigo(idioma: &Idioma) -> u32 {
    match idioma.codigo(false) {
        SEM_CODIGO => DA_PESSOA_SEM_CODIGO,
        c => c,
    }
}

/// Código da língua em que a pessoa vê o sistema.
pub fn da_tela() -> u16 {
    static CODIGO: OnceLock<u16> = OnceLock::new();
    *CODIGO.get_or_init(|| {
        let nome = do_hospedeiro(["LC_ALL", "LC_MESSAGES", "LANG"]);
        let codigo = idiomas().do_nome(nome).codigo(false);
        let codigo = if codigo == SEM_CODIGO { INGLES } else { codigo };
        codigo as u16
    })
}

/// Só há textos em português do Brasil e em inglês; em outra língua, valem os da pessoa.
fn tela() -> Tela {
    match TELA_DA_THREAD.get() {
        Some(PORTUGUES) => Tela::Portugues,
        Some(INGLES) => Tela::Ingles,
        _ if u32::from(da_tela()) & 0x3ff == PORTUGUES & 0x3ff => Tela::Portugues,
        _ => Tela::Ingles,
    }
}

/// Os códigos que querem dizer "o da pessoa" ou "o do sistema".
fn e_da_pessoa(codigo: u32) -> bool {
    let livres = matches!(codigo, SEM_CODIGO | 0x1800 | 0x1c00);
    codigo < 0x5000 && codigo & 0x3ff == 0 && !livres
}

pub fn do_codigo(codigo: u32, neutro: bool) -> Option<Idioma> {
    if e_da_pessoa(codigo) || codigo == SEM_CODIGO && PRIMEIRO_SEM_CODIGO.get().is_none() {
        return Some(idiomas().do_nome(da_pessoa()));
    }
    if codigo == SEM_CODIGO {
        let primeiro = PRIMEIRO_SEM_CODIGO.get()?;
        return Some(if neutro {
            primeiro.clone()
        } else {
            primeiro.com_lugar()
        });
    }
    idiomas().do_codigo(codigo, neutro)
}

/// Texto de um nome; nada se for longo demais ou tiver algo fora do ASCII.
///
/// # Safety
/// `nome` terminado em zero.
unsafe fn ler_nome(nome: *const u16) -> Option<String> {
    // SAFETY: garantido por quem chama.
    let nome = unsafe { std::slice::from_raw_parts(nome, tamanho(nome)) };
    let nome = String::from_utf16(nome).ok()?;
    (nome.len() < MAIOR_NOME && nome.is_ascii()).then_some(nome)
}

fn quer_o_do_sistema(nome: &str) -> bool {
    nome.eq_ignore_ascii_case("!x-sys-default-locale")
}

/// O idioma de um nome. Nulo é o da pessoa. Nada, se o nome é mal escrito.
///
/// # Safety
/// `nome` nulo ou terminado em zero.
pub unsafe fn do_nome(nome: *const u16) -> Option<Idioma> {
    if nome.is_null() {
        return Some(idiomas().do_nome(da_pessoa()));
    }
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) }?;
    if quer_o_do_sistema(&nome) {
        return Some(idiomas().do_nome(da_pessoa()));
    }
    let achado = idiomas().procurar(&nome)?;
    if achado.codigo(true) == SEM_CODIGO {
        PRIMEIRO_SEM_CODIGO.get_or_init(|| achado.clone());
    }
    Some(achado)
}

fn largo(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain([0]).collect()
}

/// Entrega um nome; se não couber, vai o começo dele, com o zero, e o erro.
///
/// # Safety
/// `para` com `cabe` letras.
unsafe fn entregar_nome(nome: &str, para: *mut u16, cabe: usize) -> i32 {
    let mut texto = largo(nome);
    let total = texto.len();
    if cabe == 0 {
        return total as i32;
    }
    if total > cabe {
        texto.truncate(cabe - 1);
        texto.push(0);
    }
    // SAFETY: garantido por quem chama; não passa de `cabe`.
    unsafe { para.copy_from_nonoverlapping(texto.as_ptr(), texto.len()) };
    if total > cabe {
        return falhar(ERRO_BUFFER_PEQUENO, 0);
    }
    total as i32
}

/// O dado pedido, como texto, número ou bytes, já em unidades de 16 bits.
fn dado(idioma: &Idioma, pedido: u32) -> Result<Vec<u16>, u32> {
    let tipo = pedido & !DO_PEDIDO;
    if pedido & COMO_NUMERO != 0 {
        let numero = idioma.numero(tipo).ok_or(ERRO_OPCOES_INVALIDAS)?;
        return Ok(vec![numero as u16, (numero >> 16) as u16]);
    }
    let achado = idioma.dado(tipo, pedido & GENITIVO != 0, tela());
    let mut texto = achado.ok_or(ERRO_OPCOES_INVALIDAS)?;
    if tipo != idiomas::ASSINATURA {
        texto.push(0);
    }
    Ok(texto)
}

/// # Safety
/// `para` com `cabe` letras.
unsafe fn informar(idioma: Option<Idioma>, pedido: u32, para: *mut u16, cabe: i32) -> i32 {
    let Some(idioma) = idioma.filter(|_| cabe == 0 || cabe > 0 && !para.is_null()) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    match dado(&idioma, pedido) {
        Err(e) => falhar(e, 0),
        // Aqui, o que não cabe não é gravado nem em parte.
        Ok(t) if cabe != 0 && t.len() > cabe as usize => falhar(ERRO_BUFFER_PEQUENO, 0),
        // SAFETY: garantido por quem chama.
        Ok(t) => unsafe { entregar(&t, para, cabe) },
    }
}

/// # Safety
/// `nome` nulo ou terminado em zero; `para` com `cabe` letras.
pub unsafe extern "win64" fn get_locale_info_ex(
    nome: *const u16,
    pedido: u32,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { informar(do_nome(nome), pedido, para, cabe) }
}

/// # Safety
/// `para` com `cabe` letras.
pub unsafe extern "win64" fn get_locale_info_w(
    codigo: u32,
    pedido: u32,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { informar(do_codigo(codigo, false), pedido, para, cabe) }
}

/// # Safety
/// `para` com `cabe` bytes.
pub unsafe extern "win64" fn get_locale_info_a(
    codigo: u32,
    pedido: u32,
    para: *mut u8,
    cabe: i32,
) -> i32 {
    let idioma = do_codigo(codigo, false).filter(|_| cabe == 0 || cabe > 0 && !para.is_null());
    let Some(idioma) = idioma else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    // Medido: a versão de bytes não conhece os tipos mais novos, menos os de 0x1001 em diante.
    let tipo = pedido & !DO_PEDIDO;
    let novo = (0x70..=0x1000).contains(&tipo);
    let achado = if novo {
        Err(ERRO_OPCOES_INVALIDAS)
    } else {
        dado(&idioma, pedido)
    };
    let dado = match achado {
        Ok(d) => d,
        Err(e) => return falhar(e, 0),
    };
    if pedido & COMO_NUMERO != 0 || tipo == idiomas::ASSINATURA {
        let bytes: Vec<u8> = dado.into_iter().flat_map(u16::to_le_bytes).collect();
        if cabe != 0 && bytes.len() > cabe as usize {
            return falhar(ERRO_BUFFER_PEQUENO, 0);
        }
        // SAFETY: garantido por quem chama.
        return unsafe { entregar(&bytes, para, cabe) };
    }
    const NOME_TRADUZIDO: u32 = 2;
    // O nome traduzido é texto da tela, e não do idioma: vai na página do sistema.
    let pagina = if tipo == NOME_TRADUZIDO {
        0
    } else {
        pagina(&idioma, pedido)
    };
    // SAFETY: garantido por quem chama.
    unsafe { entregar_em_bytes(pagina, &dado, para, cabe) }
}

/// A página dos bytes: a do idioma ou, se o pedido disser, a do sistema. Zero também é a do sistema.
pub fn pagina(idioma: &Idioma, pedido: u32) -> u32 {
    const PAGINA: u32 = 0x1004;
    let do_sistema = pedido & PAGINA_DO_SISTEMA != 0;
    let da_lingua = idioma.numero(PAGINA).filter(|_| !do_sistema);
    da_lingua.unwrap_or(0)
}

/// # Safety
/// `para` com `cabe` bytes.
pub unsafe fn entregar_em_bytes(pagina: u32, texto: &[u16], para: *mut u8, cabe: i32) -> i32 {
    let (de, n) = (texto.as_ptr(), texto.len() as i32);
    let nulo = std::ptr::null_mut();
    // SAFETY: o texto é nosso, e o destino é garantido por quem chama.
    unsafe { wide_char_to_multi_byte(pagina, 0, de, n, para, cabe, nulo, nulo.cast()) }
}

/// # Safety
/// `nome` nulo ou terminado em zero.
pub unsafe extern "win64" fn locale_name_to_lcid(nome: *const u16, opcoes: u32) -> u32 {
    // SAFETY: garantido por quem chama.
    let idioma = unsafe { do_nome(nome) }.filter(|_| opcoes & !ACEITAR_NEUTRO == 0);
    match idioma {
        Some(i) => i.codigo(opcoes != 0),
        None => falhar(ERRO_PARAMETRO_INVALIDO, 0),
    }
}

/// # Safety
/// `para` com `cabe` letras.
pub unsafe extern "win64" fn lcid_to_locale_name(
    codigo: u32,
    para: *mut u16,
    cabe: i32,
    opcoes: u32,
) -> i32 {
    let certo = opcoes & !ACEITAR_NEUTRO == 0 && (cabe == 0 || cabe > 0 && !para.is_null());
    match do_codigo(codigo, opcoes != 0).filter(|_| certo) {
        // SAFETY: garantido por quem chama.
        Some(i) => unsafe { entregar_nome(i.nome(), para, cabe as usize) },
        None => falhar(ERRO_PARAMETRO_INVALIDO, 0),
    }
}

/// O idioma com lugar que melhor atende a um nome, que nem precisa ser bem escrito.
///
/// # Safety
/// `nome` nulo ou terminado em zero; `para` com `cabe` letras.
pub unsafe extern "win64" fn resolve_locale_name(
    nome: *const u16,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    let achado = if nome.is_null() {
        Some(da_pessoa())
    } else {
        // SAFETY: garantido por quem chama.
        let nome = unsafe { ler_nome(nome) };
        let letra = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_');
        match nome {
            Some(n) if quer_o_do_sistema(&n) => Some(da_pessoa()),
            Some(n) if n.bytes().all(letra) => Some(idiomas().resolver(&n)),
            _ => None,
        }
    };
    let Some(achado) = achado.filter(|_| cabe == 0 || !para.is_null()) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    if cabe < 0 {
        // Medido: o tamanho negativo só rende o zero do fim.
        // SAFETY: garantido por quem chama.
        unsafe { para.write(0) };
        return falhar(ERRO_BUFFER_PEQUENO, 0);
    }
    // SAFETY: garantido por quem chama.
    unsafe { entregar_nome(achado, para, cabe as usize) }
}

/// # Safety
/// `nome` nulo ou terminado em zero.
pub unsafe extern "win64" fn is_valid_locale_name(nome: *const u16) -> i32 {
    // SAFETY: o nulo sai antes; o resto é garantido por quem chama.
    let texto = (!nome.is_null())
        .then(|| unsafe { ler_nome(nome) })
        .flatten();
    match texto {
        // SAFETY: não é nulo.
        Some(n) if !quer_o_do_sistema(&n) => unsafe { do_nome(nome) }.is_some().into(),
        _ => FALSO,
    }
}

pub extern "win64" fn is_valid_locale(codigo: u32, opcoes: u32) -> i32 {
    let da_pessoa = e_da_pessoa(codigo) && !matches!(codigo, 0 | 0x400 | 0x800);
    let vale = da_pessoa || codigo == SEM_CODIGO || idiomas().codigo_valido(codigo);
    i32::from(opcoes < 3 && vale)
}

pub extern "win64" fn convert_default_locale(codigo: u32) -> u32 {
    if codigo == SEM_CODIGO {
        return DA_PESSOA_SEM_CODIGO;
    }
    do_codigo(codigo, false).map_or(codigo, |i| com_codigo(&i))
}

pub extern "win64" fn get_default_lcid() -> u32 {
    codigo_da_pessoa()
}

pub extern "win64" fn get_default_langid() -> u16 {
    codigo_da_pessoa() as u16
}

pub extern "win64" fn get_default_ui_language() -> u16 {
    da_tela()
}

/// # Safety
/// `para` com `cabe` letras.
pub unsafe extern "win64" fn get_user_default_locale_name(para: *mut u16, cabe: i32) -> i32 {
    if cabe < 0 || cabe > 0 && para.is_null() {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    if cabe == 0 {
        return falhar(ERRO_DO_BUFFER_DA_PESSOA, 0);
    }
    // SAFETY: garantido por quem chama.
    match unsafe { entregar_nome(da_pessoa(), para, cabe as usize) } {
        0 => falhar(ERRO_DO_BUFFER_DA_PESSOA, 0),
        n => n,
    }
}

/// # Safety
/// `para` com `cabe` letras.
pub unsafe extern "win64" fn get_system_default_locale_name(para: *mut u16, cabe: i32) -> i32 {
    if cabe < 0 || cabe > 0 && para.is_null() {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    // Medido: se só falta o lugar do zero, vai o começo; se falta mais, nada.
    if (cabe as usize) < da_pessoa().len() {
        return falhar(ERRO_BUFFER_PEQUENO, 0);
    }
    // SAFETY: garantido por quem chama.
    unsafe { entregar_nome(da_pessoa(), para, cabe as usize) }
}

pub extern "win64" fn get_thread_locale() -> u32 {
    DA_THREAD.get().unwrap_or_else(codigo_da_pessoa)
}

pub extern "win64" fn set_thread_locale(codigo: u32) -> i32 {
    let novo = if e_da_pessoa(codigo) {
        codigo_da_pessoa()
    } else if codigo == SEM_CODIGO {
        DA_PESSOA_SEM_CODIGO
    } else if idiomas().do_codigo(codigo, true).is_some() {
        codigo
    } else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    DA_THREAD.set(Some(novo));
    VERDADEIRO
}

pub extern "win64" fn get_thread_ui_language() -> u16 {
    TELA_DA_THREAD.get().map_or(da_tela(), |c| c as u16)
}

/// Devolve o idioma pedido. Se ele não se escreve num terminal comum, fica valendo o da pessoa.
pub extern "win64" fn set_thread_ui_language(codigo: u16) -> u16 {
    let largo = u32::from(codigo);
    let erro = match largo {
        0 => return get_thread_ui_language(),
        0x7f | 0x400 | 0x800 | 0xc00 | SEM_CODIGO | 0x1400 => ERRO_PEDIDO_SEM_SUPORTE,
        c if e_da_pessoa(c) => ERRO_FALHA_GERAL,
        _ => ERRO_ARQUIVO_NAO_ACHADO,
    };
    if erro != ERRO_ARQUIVO_NAO_ACHADO {
        return falhar(erro, get_thread_ui_language());
    }
    let Some(idioma) = idiomas().do_codigo(largo, false) else {
        return falhar(erro, get_thread_ui_language());
    };
    TELA_DA_THREAD.set(serve_no_terminal(&idioma).then_some(largo));
    codigo
}

/// Medido: só letras latinas, e com página de código antiga que não seja a do vietnamita.
fn serve_no_terminal(idioma: &Idioma) -> bool {
    const ESCRITAS: u32 = 0x6c;
    const PAGINA_ANTIGA: u32 = 0xb;
    let escritas = idioma.dado(ESCRITAS, false, Tela::Ingles);
    let latinas = escritas.is_some_and(|e| String::from_utf16_lossy(&e) == "Latn;");
    latinas && !matches!(idioma.numero(PAGINA_ANTIGA), Some(1 | 1258))
}

type AvisoDoNome = unsafe extern "win64" fn(*const u16, u32, isize) -> i32;

/// # Safety
/// `aviso` nulo ou uma função com a forma documentada.
pub unsafe extern "win64" fn enum_system_locales_ex(
    aviso: Option<AvisoDoNome>,
    quais: u32,
    extra: isize,
    reservado: usize,
) -> i32 {
    const TODAS_AS_OPCOES: u32 = 0x37;
    let Some(aviso) = aviso.filter(|_| reservado == 0) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    if quais & !TODAS_AS_OPCOES != 0 {
        return falhar(ERRO_OPCOES_INVALIDAS, FALSO);
    }
    for (nome, jeito) in idiomas().listados() {
        // O sem idioma se diz com lugar, mas entra na lista com os que não têm.
        let conta = if nome.is_empty() { 0x11 } else { jeito };
        if quais != 0 && conta & quais == 0 {
            continue;
        }
        // SAFETY: a função é garantida por quem chama.
        if unsafe { aviso(largo(nome).as_ptr(), jeito, extra) } == 0 {
            break;
        }
    }
    VERDADEIRO
}

/// Chama `aviso` com cada código em oito algarismos, até ele pedir para parar.
fn listar_codigos(quais: u32, mut aviso: impl FnMut(&str) -> bool) -> i32 {
    let alternativa = |c: &u32| *c >= 0x1_0000;
    let quer = match quais {
        0..=2 => |a: bool| !a,
        4 => |a: bool| a,
        5 | 6 => |_: bool| true,
        _ => return falhar(ERRO_OPCOES_INVALIDAS, FALSO),
    };
    let listados = idiomas().listados_por_codigo.iter();
    let mut todos = listados.filter(|c| quer(alternativa(c)));
    todos.all(|c| aviso(&format!("{c:08x}")));
    VERDADEIRO
}

/// # Safety
/// `aviso` nulo ou uma função com a forma documentada.
pub unsafe extern "win64" fn enum_system_locales_w(
    aviso: Option<unsafe extern "win64" fn(*const u16) -> i32>,
    quais: u32,
) -> i32 {
    let Some(aviso) = aviso else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    // SAFETY: a função é garantida por quem chama.
    listar_codigos(quais, |c| unsafe { aviso(largo(c).as_ptr()) } != 0)
}

/// # Safety
/// `aviso` nulo ou uma função com a forma documentada.
pub unsafe extern "win64" fn enum_system_locales_a(
    aviso: Option<unsafe extern "win64" fn(*const u8) -> i32>,
    quais: u32,
) -> i32 {
    let Some(aviso) = aviso else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    // SAFETY: a função é garantida por quem chama.
    listar_codigos(quais, |c| unsafe { aviso(format!("{c}\0").as_ptr()) } != 0)
}
