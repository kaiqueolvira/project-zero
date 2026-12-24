//! Línguas da tela: as que a pessoa, o processo e a thread preferem. Requisitos em `specs/A06/SPEC.md`.

use crate::idiomas::{e_da_pessoa, nome_da_tela};
use crate::texto::tamanho;
use crate::*;
use basculante_formatos::nls::idiomas::Tela;
use basculante_formatos::nls::linguas::{self, Filtro, Linguas, Quais, Tirar, INGLES};
use std::cell::{Cell, RefCell};
use std::sync::RwLock;

const POR_CODIGO: u32 = 4;
const POR_NOME: u32 = 8;
const COM_AS_DE_CIMA: u32 = 0x10;
const COM_A_DO_SISTEMA: u32 = 0x20;
const SO_DA_THREAD: u32 = 0x40;
const SEM_CODIGO: u16 = 0x1000;
/// Não documentada, mas o Windows a aceita: a lista sem os pedidos do programa.
const SO_DA_PESSOA: u32 = 0x1_0000;
const TIRAR_FILTRO: u32 = 1;
const FILTRO_DO_TERMINAL: u32 = 0x100;
const FILTRO_DE_COMPLEXAS: u32 = 0x200;

thread_local! {
    static DA_THREAD: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    static FILTRO: Cell<Filtro> = const {
        Cell::new(Filtro {
            tirar: Tirar::Nenhuma,
            pagina: None,
        })
    };
}
static DO_PROCESSO: RwLock<Vec<&'static str>> = RwLock::new(Vec::new());

fn do_processo() -> Vec<&'static str> {
    match DO_PROCESSO.read() {
        Ok(l) => l.clone(),
        Err(l) => l.into_inner().clone(),
    }
}

fn com_linguas<R>(usar: impl FnOnce(&Linguas) -> R) -> R {
    let (thread, processo) = (DA_THREAD.with_borrow(Clone::clone), do_processo());
    usar(&Linguas {
        thread: &thread,
        processo: &processo,
        pessoa: nome_da_tela(),
        filtro: FILTRO.get(),
    })
}

/// Medido: a página do terminal é a do momento em que o filtro foi ligado; sem terminal, fica a de antes.
fn filtrar(tirar: Tirar, ler_a_pagina: bool) {
    let antes = FILTRO.get().pagina;
    let agora = || Some(console::get_console_output_cp()).filter(|p| *p != 0);
    let pagina = if ler_a_pagina { agora() } else { None };
    FILTRO.set(Filtro {
        tirar,
        pagina: pagina.or(antes),
    });
}

/// A língua dos nossos textos nesta thread.
pub fn tela() -> Tela {
    com_linguas(|l| l.tela())
}

/// Os códigos em que se procura um recurso, na ordem.
pub fn preferidas() -> Vec<u16> {
    let quais = Quais {
        com_as_de_cima: true,
        com_a_do_sistema: true,
        ..Quais::default()
    };
    let lista = com_linguas(|l| l.lista(quais));
    lista.into_iter().map(linguas::codigo).collect()
}

pub extern "win64" fn get_thread_ui_language() -> u16 {
    let lista = com_linguas(|l| l.lista(Quais::default()));
    linguas::codigo(lista[0])
}

/// Devolve o idioma pedido, ou o atual, se ele não vale. Zero liga o filtro do terminal; antes, a lista da thread fica
/// como o filtro anterior a mostra.
pub extern "win64" fn set_thread_ui_language(codigo: u16) -> u16 {
    let largo = u32::from(codigo);
    let erro = match largo {
        0 => {
            let quais = Quais {
                so_da_thread: true,
                ..Quais::default()
            };
            DA_THREAD.set(com_linguas(|l| l.lista(quais)));
            filtrar(Tirar::Todas, true);
            return get_thread_ui_language();
        }
        _ if sem_lingua(codigo) => ERRO_PEDIDO_SEM_SUPORTE,
        c if e_da_pessoa(c) => ERRO_FALHA_GERAL,
        _ => ERRO_ARQUIVO_NAO_ACHADO,
    };
    match linguas::do_codigo(codigo) {
        Some(l) if erro == ERRO_ARQUIVO_NAO_ACHADO => {
            DA_THREAD.set(vec![l]);
            codigo
        }
        _ => falhar(erro, get_thread_ui_language()),
    }
}

/// Códigos que existem, mas não dizem uma língua.
fn sem_lingua(codigo: u16) -> bool {
    matches!(codigo, 0x7f | 0x400 | 0x800 | 0xc00 | 0x1000 | 0x1400)
}

/// O número em base 16 no começo de um texto, como as funções de C o leem.
fn ler_codigo(texto: &str) -> u16 {
    let texto = texto.trim_start();
    let (menos, texto) = match texto.strip_prefix('-') {
        Some(t) => (true, t),
        None => (false, texto.strip_prefix('+').unwrap_or(texto)),
    };
    let algarismos = texto.chars().map_while(|c| c.to_digit(16));
    let valor = algarismos.fold(0u32, |v, d| v.saturating_mul(16).saturating_add(d));
    (if menos { valor.wrapping_neg() } else { valor }) as u16
}

/// Lê uma lista de textos que acaba num texto vazio.
///
/// # Safety
/// `lista` como descrito.
unsafe fn ler_lista(mut lista: *const u16) -> Vec<String> {
    let mut textos = Vec::new();
    loop {
        // SAFETY: garantido por quem chama; só passa de um texto para o seguinte.
        let texto = unsafe {
            let n = tamanho(lista);
            let texto = std::slice::from_raw_parts(lista, n);
            lista = lista.add(n + 1);
            texto
        };
        if texto.is_empty() {
            return textos;
        }
        textos.push(String::from_utf16_lossy(texto));
    }
}

/// As línguas pedidas que valem. Falha se havia pedidos e nenhum vale.
fn entender(pedidas: &[String], por_codigo: bool) -> Result<Vec<&'static str>, u32> {
    let mut achadas = Vec::new();
    for texto in pedidas {
        let achada = if por_codigo {
            let codigo = ler_codigo(texto);
            if sem_lingua(codigo) {
                return Err(ERRO_PEDIDO_SEM_SUPORTE);
            }
            let vale = codigo != 0 && !e_da_pessoa(u32::from(codigo));
            vale.then(|| linguas::do_codigo(codigo)).flatten()
        } else {
            linguas::do_nome(texto)
        };
        achadas.extend(achada);
    }
    if achadas.is_empty() && !pedidas.is_empty() {
        return Err(ERRO_FALHA_GERAL);
    }
    Ok(linguas::arrumar(achadas.into_iter()))
}

/// # Safety
/// `lista` nula ou como em `ler_lista`; `quantas` nulo ou com quatro bytes.
unsafe fn definir(
    por_codigo: bool,
    lista: *const u16,
    quantas: *mut u32,
    guardar: impl FnOnce(Vec<&'static str>),
) -> i32 {
    let pedidas = if lista.is_null() {
        Vec::new()
    } else {
        // SAFETY: garantido por quem chama.
        unsafe { ler_lista(lista) }
    };
    let novas = match entender(&pedidas, por_codigo) {
        Ok(n) => n,
        Err(e) => return falhar(e, FALSO),
    };
    // Medido: quem só limpa a lista não recebe a quantidade.
    if !pedidas.is_empty() && !quantas.is_null() {
        // SAFETY: garantido por quem chama.
        unsafe { quantas.write_unaligned(novas.len() as u32) };
    }
    guardar(novas);
    VERDADEIRO
}

/// # Safety
/// Como em `definir`.
pub unsafe extern "win64" fn set_thread_preferred_ui_languages(
    opcoes: u32,
    lista: *const u16,
    quantas: *mut u32,
) -> i32 {
    let jeito = opcoes & (POR_CODIGO | POR_NOME);
    let filtro = match opcoes & !jeito {
        0 => None,
        TIRAR_FILTRO => Some(Tirar::Nenhuma),
        FILTRO_DO_TERMINAL => Some(Tirar::Todas),
        FILTRO_DE_COMPLEXAS => Some(Tirar::Complexas),
        _ => return falhar(ERRO_PARAMETRO_INVALIDO, FALSO),
    };
    // O filtro se troca sozinho, sem lista.
    if jeito == POR_CODIGO | POR_NOME || filtro.is_some() && !lista.is_null() {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    if let Some(f) = filtro {
        // Medido: quem passa onde pôr a quantidade não muda a página.
        filtrar(f, quantas.is_null() && f != Tirar::Nenhuma);
        return VERDADEIRO;
    }
    // SAFETY: garantido por quem chama.
    unsafe { definir(jeito == POR_CODIGO, lista, quantas, |l| DA_THREAD.set(l)) }
}

/// # Safety
/// Como em `definir`.
pub unsafe extern "win64" fn set_process_preferred_ui_languages(
    opcoes: u32,
    lista: *const u16,
    quantas: *mut u32,
) -> i32 {
    if !matches!(opcoes, 0 | POR_CODIGO | POR_NOME) {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    let guardar = |l| match DO_PROCESSO.write() {
        Ok(mut g) => *g = l,
        Err(g) => *g.into_inner() = l,
    };
    // SAFETY: garantido por quem chama.
    unsafe { definir(opcoes == POR_CODIGO, lista, quantas, guardar) }
}

/// Os textos que cabem, cada um com o seu zero. O tamanho pedido conta mais um zero no fim, e o de uma lista vazia, dois.
struct Colados {
    texto: Vec<u16>,
    pedido: usize,
}

fn colar(lista: &[&'static str], por_codigo: bool, cabe: usize) -> Colados {
    let (mut texto, mut pedido) = (Vec::new(), 1);
    for l in lista {
        let este = if por_codigo {
            format!("{:04X}", linguas::codigo(l))
        } else {
            (*l).to_owned()
        };
        pedido += este.len() + 1;
        if pedido <= cabe {
            texto.extend(este.encode_utf16().chain([0]));
        }
    }
    let pedido = pedido.max(2);
    if pedido <= cabe {
        texto.resize(pedido, 0);
    }
    Colados { texto, pedido }
}

/// Onde uma função entrega a lista: a quantidade, o lugar e o tamanho dele, que ela troca pelo usado.
struct Destino {
    quantas: *mut u32,
    para: *mut u16,
    cabe: *mut u32,
}

impl Destino {
    /// # Safety
    /// `cabe` nulo ou com quatro bytes.
    unsafe fn vale(&self) -> bool {
        // SAFETY: garantido por quem chama.
        !self.cabe.is_null() && (!self.para.is_null() || unsafe { self.cabe.read_unaligned() } == 0)
    }

    /// Medido: se falta espaço, vai o que couber. Fora a do processo, as funções apagam depois os dois primeiros lugares,
    /// e só a da thread conta as línguas.
    ///
    /// # Safety
    /// Os campos nulos ou com o tamanho documentado, e já conferidos por `vale`.
    unsafe fn entregar(self, lista: &[&'static str], por_codigo: bool, de: De) -> i32 {
        // SAFETY: garantido por quem chama.
        unsafe {
            let cabe = self.cabe.read_unaligned() as usize;
            let mut colados = colar(lista, por_codigo, cabe);
            self.cabe.write_unaligned(colados.pedido as u32);
            let falta = !self.para.is_null() && cabe < colados.pedido;
            if !self.quantas.is_null() && !(falta && de == De::Maquina) {
                self.quantas.write_unaligned(lista.len() as u32);
            }
            if falta && de != De::Processo {
                apagar_o_comeco(&mut colados.texto, cabe);
            }
            if !self.para.is_null() {
                let texto = &colados.texto;
                self.para
                    .copy_from_nonoverlapping(texto.as_ptr(), texto.len());
            }
            if falta {
                return falhar(ERRO_BUFFER_PEQUENO, FALSO);
            }
        }
        VERDADEIRO
    }
}

fn apagar_o_comeco(texto: &mut Vec<u16>, cabe: usize) {
    let n = cabe.min(2);
    texto.resize(texto.len().max(n), 0);
    texto[..n].fill(0);
}

/// De quem é a lista pedida.
#[derive(Clone, Copy, PartialEq)]
enum De {
    Thread,
    Processo,
    Maquina,
}

/// # Safety
/// `quantas` e `cabe` nulos ou com quatro bytes; `para` nulo ou com `cabe` letras.
pub unsafe extern "win64" fn get_thread_preferred_ui_languages(
    opcoes: u32,
    quantas: *mut u32,
    para: *mut u16,
    cabe: *mut u32,
) -> i32 {
    const FILTROS: u32 = FILTRO_DO_TERMINAL | FILTRO_DE_COMPLEXAS;
    const JUNTAR: u32 = COM_AS_DE_CIMA | COM_A_DO_SISTEMA;
    let todas = POR_CODIGO | POR_NOME | FILTROS;
    let so_da_pessoa = opcoes & SO_DA_PESSOA != 0;
    let todas = if so_da_pessoa {
        todas | SO_DA_PESSOA
    } else {
        todas | SO_DA_THREAD | JUNTAR
    };
    let tem = |o| opcoes & o == o;
    let certas = opcoes & !todas == 0
        && !tem(POR_CODIGO | POR_NOME)
        && !tem(FILTROS)
        && !(tem(SO_DA_THREAD) && opcoes & JUNTAR != 0);
    let destino = Destino {
        quantas,
        para,
        cabe,
    };
    // SAFETY: garantido por quem chama.
    if !certas || !unsafe { destino.vale() } {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    let quais = Quais {
        so_da_thread: tem(SO_DA_THREAD),
        com_as_de_cima: tem(COM_AS_DE_CIMA) || so_da_pessoa,
        com_a_do_sistema: tem(COM_A_DO_SISTEMA) || opcoes & JUNTAR == 0,
    };
    let lista = com_linguas(|l| {
        if !so_da_pessoa {
            return l.lista(quais);
        }
        let sem_pedidos = Linguas {
            thread: &[],
            processo: &[],
            ..*l
        };
        sem_pedidos.lista(quais)
    });
    // SAFETY: garantido por quem chama.
    unsafe { destino.entregar(&lista, tem(POR_CODIGO), De::Thread) }
}

/// # Safety
/// `quantas` e `cabe` com quatro bytes; `para` nulo ou com `cabe` letras.
pub unsafe extern "win64" fn get_process_preferred_ui_languages(
    opcoes: u32,
    quantas: *mut u32,
    para: *mut u16,
    cabe: *mut u32,
) -> i32 {
    let lista = do_processo();
    // Medido: sem lista, a quantidade não é escrita.
    let certas = matches!(opcoes, 0 | POR_CODIGO | POR_NOME) && !quantas.is_null();
    let destino = Destino {
        quantas: if lista.is_empty() {
            std::ptr::null_mut()
        } else {
            quantas
        },
        para,
        cabe,
    };
    // SAFETY: garantido por quem chama.
    unsafe {
        if !certas || !destino.vale() {
            return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
        }
        destino.entregar(&lista, opcoes == POR_CODIGO, De::Processo)
    }
}

/// As instaladas, para a pessoa e para o sistema. `so_dela` é a opção a mais de cada função.
///
/// # Safety
/// `quantas` e `cabe` com quatro bytes; `para` nulo ou com `cabe` letras.
unsafe fn da_maquina(opcoes: u32, certas: bool, destino: Destino) -> i32 {
    let certas = certas && opcoes & 0xc != 0xc && !destino.quantas.is_null();
    // SAFETY: garantido por quem chama.
    unsafe {
        if !certas || !destino.vale() {
            return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
        }
        let lista = linguas::instaladas(nome_da_tela());
        destino.entregar(&lista, opcoes & POR_CODIGO != 0, De::Maquina)
    }
}

/// # Safety
/// Como em `da_maquina`.
pub unsafe extern "win64" fn get_user_preferred_ui_languages(
    opcoes: u32,
    quantas: *mut u32,
    para: *mut u16,
    cabe: *mut u32,
) -> i32 {
    let destino = Destino {
        quantas,
        para,
        cabe,
    };
    // SAFETY: garantido por quem chama.
    unsafe { da_maquina(opcoes, opcoes & !0xe == 0, destino) }
}

/// # Safety
/// Como em `da_maquina`.
pub unsafe extern "win64" fn get_system_preferred_ui_languages(
    opcoes: u32,
    quantas: *mut u32,
    para: *mut u16,
    cabe: *mut u32,
) -> i32 {
    let destino = Destino {
        quantas,
        para,
        cabe,
    };
    // SAFETY: garantido por quem chama.
    unsafe { da_maquina(opcoes, opcoes & !0x40c == 0, destino) }
}

/// O que se sabe de uma língua: as em que ela se apoia e os atributos.
struct Instalada {
    apoios: &'static [&'static str],
    atributos: u32,
}

/// Medido: vão a língua e, se quiser, uma em que ela se apoia, que quase não é conferida. O inglês é completo; a outra é
/// parcial e se apoia nele.
fn instalada(pedidas: &[String], por_codigo: bool) -> Result<Instalada, u32> {
    const COMPLETA: u32 = 0x61;
    const PARCIAL: u32 = 0x62;
    let [lingua, apoio @ ..] = pedidas else {
        return Err(ERRO_PARAMETRO_INVALIDO);
    };
    let lingua = if !por_codigo {
        linguas::do_nome(lingua)
    } else {
        // Medido: aqui, só de um a quatro algarismos.
        let certo = lingua.len() <= 4 && lingua.chars().all(|c| c.is_ascii_hexdigit());
        match if certo { ler_codigo(lingua) } else { 0 } {
            0 | SEM_CODIGO => None,
            0x400 | 0x800 | 0xc00 | 0x1400 => Some(nome_da_tela()),
            c => linguas::do_codigo(c),
        }
    };
    let lingua = lingua.filter(|_| apoio.len() < 2);
    let lingua = lingua.ok_or(ERRO_PARAMETRO_INVALIDO)?;
    let apoio_vale = apoio.iter().all(|a| {
        if por_codigo {
            return ler_codigo(a) != 0;
        }
        linguas::do_nome(a).is_some_and(|l| l.is_empty() || linguas::codigo(l) != SEM_CODIGO)
    });
    let completa = lingua == INGLES;
    if !linguas::instaladas(nome_da_tela()).contains(&lingua)
        || !apoio_vale
        || completa && !apoio.is_empty()
    {
        return Err(ERRO_ARQUIVO_NAO_ACHADO);
    }
    Ok(Instalada {
        apoios: if completa || !apoio.is_empty() {
            &[]
        } else {
            &[INGLES]
        },
        atributos: if completa { COMPLETA } else { PARCIAL },
    })
}

/// # Safety
/// `lista` nula ou como em `ler_lista`; `para` nulo ou com `cabe` letras; os outros nulos ou com quatro bytes.
pub unsafe extern "win64" fn get_ui_language_info(
    opcoes: u32,
    lista: *const u16,
    para: *mut u16,
    cabe: *mut u32,
    atributos: *mut u32,
) -> i32 {
    let por_codigo = opcoes == POR_CODIGO;
    // SAFETY: garantido por quem chama.
    unsafe {
        let sem_lugar = !cabe.is_null() && para.is_null() && cabe.read_unaligned() != 0;
        let certas = matches!(opcoes, 0 | POR_CODIGO | POR_NOME) && !sem_lugar;
        if !certas || lista.is_null() || *lista == 0 {
            return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
        }
        let achada = instalada(&ler_lista(lista), por_codigo);
        if !cabe.is_null() {
            let tinha = cabe.read_unaligned() as usize;
            let apoios = achada.as_ref().map_or(&[][..], |a| a.apoios);
            let mut colados = colar(apoios, por_codigo, tinha);
            let falta = !para.is_null() && tinha < colados.pedido;
            if falta {
                apagar_o_comeco(&mut colados.texto, tinha);
            }
            if !para.is_null() {
                para.copy_from_nonoverlapping(colados.texto.as_ptr(), colados.texto.len());
            }
            // Medido: com apoios que não cabem, o tamanho necessário não é dito.
            if !falta || apoios.is_empty() {
                cabe.write_unaligned(colados.pedido as u32);
            }
            if falta && achada.is_ok() {
                return falhar(ERRO_BUFFER_PEQUENO, FALSO);
            }
        }
        match achada {
            Err(e) => falhar(e, FALSO),
            Ok(a) => {
                if !atributos.is_null() {
                    atributos.write_unaligned(a.atributos);
                }
                VERDADEIRO
            }
        }
    }
}

fn listar(opcoes: u32, avisar: Option<impl FnMut(&str) -> i32>) -> i32 {
    let Some(mut avisar) = avisar else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    let jeito = opcoes & (POR_CODIGO | POR_NOME);
    // Medido: qual conjunto de línguas; com só duas instaladas, dão todos no mesmo.
    let certas =
        jeito != POR_CODIGO | POR_NOME && matches!(opcoes & !jeito & !0x80, 0 | 0x10 | 0x20 | 0x40);
    if !certas {
        return falhar(ERRO_OPCOES_INVALIDAS, FALSO);
    }
    for l in linguas::instaladas(nome_da_tela()) {
        let codigo = format!("{:04X}", linguas::codigo(l));
        if avisar(if jeito == POR_NOME { l } else { &codigo }) == FALSO {
            break;
        }
    }
    VERDADEIRO
}

/// # Safety
/// `aviso` nulo ou como documentado.
pub unsafe extern "win64" fn enum_ui_languages_w(
    aviso: Option<unsafe extern "win64" fn(*const u16, isize) -> i32>,
    opcoes: u32,
    extra: isize,
) -> i32 {
    let avisar = aviso.map(|f| {
        move |l: &str| {
            let texto: Vec<u16> = l.encode_utf16().chain([0]).collect();
            // SAFETY: a função é garantida por quem chama.
            unsafe { f(texto.as_ptr(), extra) }
        }
    });
    listar(opcoes, avisar)
}

/// # Safety
/// `aviso` nulo ou como documentado.
pub unsafe extern "win64" fn enum_ui_languages_a(
    aviso: Option<unsafe extern "win64" fn(*const u8, isize) -> i32>,
    opcoes: u32,
    extra: isize,
) -> i32 {
    let avisar = aviso.map(|f| {
        move |l: &str| {
            let texto = [l.as_bytes(), &[0]].concat();
            // SAFETY: a função é garantida por quem chama.
            unsafe { f(texto.as_ptr(), extra) }
        }
    });
    listar(opcoes, avisar)
}
