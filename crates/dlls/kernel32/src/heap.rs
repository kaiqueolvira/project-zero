//! Funções `Heap*`. Requisitos em `specs/N03/SPEC.md`; os blocos ficam em `blocos.rs`.

use crate::blocos::{Aberto, Cofre, Falha, Item};
use crate::excecoes::{com_excecao, Pedido};
use crate::*;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Mutex, MutexGuard, OnceLock};

const SEM_TRAVA: u32 = 1;
const LANCAR: u32 = 4;
const ZERAR: u32 = 8;
const SO_NO_LUGAR: u32 = 0x10;

/// Handles dos heaps, por ordem de criação; o do processo é o primeiro.
static TODOS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

fn todos() -> MutexGuard<'static, Vec<usize>> {
    TODOS.lock().unwrap_or_else(|e| e.into_inner())
}

fn do_processo() -> &'static Cofre {
    static HANDLE: OnceLock<usize> = OnceLock::new();
    let h = HANDLE.get_or_init(|| {
        let h = Cofre::criar(0, 0, 0).unwrap_or_else(|_| {
            eprintln!("basculante: sem memória para o heap do processo");
            std::process::exit(8)
        });
        if let Ok(c) = Cofre::de(h) {
            c.modo.store(POUCA_FRAGMENTACAO, Relaxed);
        }
        todos().insert(0, h);
        h
    });
    // O heap do processo nunca é destruído.
    Cofre::de(*h).unwrap_or_else(|_| unreachable!())
}

/// O heap do processo, com a trava tomada.
pub fn abrir_do_processo() -> Aberto {
    do_processo().abrir(false)
}

pub fn alocar(tamanho: usize, zerar: bool) -> *mut u8 {
    match abrir_do_processo().alocar(tamanho, zerar) {
        Ok(p) => p as *mut u8,
        Err(_) => falhar(ERRO_SEM_MEMORIA, std::ptr::null_mut()),
    }
}

/// Anota no pedido a exceção desta falha.
pub fn pedir(f: Falha, p: &mut Pedido) {
    *p = match f {
        Falha::SemMemoria => return set_last_error(ERRO_SEM_MEMORIA),
        Falha::Estragado(b) => {
            // Só se vê se um tratador mandar seguir.
            set_last_error(ERRO_PARAMETRO_INVALIDO);
            Pedido::heap_estragado(b)
        }
        Falha::SemAcesso(e) => Pedido::acesso(e),
    };
}

/// Abre o heap e faz a operação. As opções valem juntas com as da criação do heap.
fn operar<T: Default>(
    h: usize,
    opcoes: u32,
    pedido: &mut Pedido,
    f: impl FnOnce(&mut Aberto) -> Result<T, Falha>,
) -> Result<T, bool> {
    let r = Cofre::de(h).and_then(|c| f(&mut c.abrir((opcoes | c.opcoes) & SEM_TRAVA != 0)));
    r.map_err(|e| {
        let sem_memoria = matches!(e, Falha::SemMemoria);
        pedir(e, pedido);
        sem_memoria
    })
}

/// Falta de memória vira exceção se o heap ou a chamada pedirem.
fn faltou(h: usize, opcoes: u32, tamanho: usize, pedido: &mut Pedido) -> usize {
    if Cofre::de(h).is_ok_and(|c| (c.opcoes | opcoes) & LANCAR != 0) {
        *pedido = Pedido::sem_memoria(tamanho.saturating_add(31) & !15);
    }
    0
}

pub extern "win64" fn get_process_heap() -> usize {
    do_processo() as *const Cofre as usize
}

/// # Safety
/// `saida` precisa ter espaço para `cabem` handles.
pub unsafe extern "win64" fn get_process_heaps(cabem: u32, saida: *mut usize) -> u32 {
    get_process_heap();
    let todos = todos();
    for (i, h) in todos.iter().take(cabem as usize).enumerate() {
        // SAFETY: garantido por quem chama.
        unsafe { saida.add(i).write_unaligned(*h) };
    }
    todos.len() as u32
}

pub extern "win64" fn heap_create(opcoes: u32, inicial: usize, maximo: usize) -> usize {
    get_process_heap();
    match Cofre::criar(opcoes & (SEM_TRAVA | LANCAR), inicial, maximo) {
        Ok(h) => {
            todos().push(h);
            h
        }
        Err(_) => falhar(ERRO_SEM_MEMORIA, 0),
    }
}

extern "win64" fn destruir(h: usize, _: usize, _: usize, _: usize, p: &mut Pedido) -> i32 {
    // Medido: destruir o nulo dá certo.
    if h == 0 {
        return VERDADEIRO;
    }
    if h == get_process_heap() {
        return falhar(ERRO_HANDLE_INVALIDO, FALSO);
    }
    if let Err(f) = Cofre::de(h) {
        pedir(f, p);
        return FALSO;
    }
    todos().retain(|t| *t != h);
    // SAFETY: o programa responde por ninguém mais usar o heap.
    unsafe { Cofre::destruir(h) };
    VERDADEIRO
}

extern "win64" fn alocar_em(h: usize, op: u32, n: usize, _: usize, p: &mut Pedido) -> usize {
    match operar(h, op, p, |h| h.alocar(n, op & ZERAR != 0)) {
        Ok(b) => b,
        Err(true) => faltou(h, op, n, p),
        Err(false) => 0,
    }
}

extern "win64" fn realocar(h: usize, op: u32, b: usize, n: usize, p: &mut Pedido) -> usize {
    if b == 0 && Cofre::de(h).is_ok() {
        return falhar(0, 0);
    }
    let r = operar(h, op, p, |h| {
        h.realocar(b, n, op & ZERAR != 0, op & SO_NO_LUGAR == 0)
    });
    match r {
        Ok(b) => b,
        Err(true) => faltou(h, op, n, p),
        Err(false) => 0,
    }
}

extern "win64" fn liberar(h: usize, op: u32, b: usize, _: usize, p: &mut Pedido) -> i32 {
    let r = operar(h, op, p, |h| if b == 0 { Ok(()) } else { h.liberar(b) });
    r.is_ok().into()
}

extern "win64" fn tamanho(h: usize, op: u32, b: usize, _: usize, p: &mut Pedido) -> usize {
    operar(h, op, p, |h| h.tamanho(b)).unwrap_or(0)
}

extern "win64" fn validar(h: usize, op: u32, b: usize, _: usize, p: &mut Pedido) -> i32 {
    let r = operar(h, op, p, |h| {
        if b == 0 {
            return Ok(h.todos_validos());
        }
        Ok(match h.valido(b) {
            Err(Falha::SemAcesso(_)) => falhar(ERRO_ACESSO_A_MEMORIA, false),
            r => r.is_ok(),
        })
    });
    r.unwrap_or(false).into()
}

extern "win64" fn compactar(h: usize, op: u32, _: usize, _: usize, p: &mut Pedido) -> usize {
    operar(h, op, p, |h| Ok(h.maior_livre())).unwrap_or(0)
}

extern "win64" fn trancar(h: usize, _: usize, _: usize, _: usize, p: &mut Pedido) -> i32 {
    let r = Cofre::de(h).map(Cofre::trancar);
    r.map_err(|f| pedir(f, p)).is_ok().into()
}

extern "win64" fn destrancar(h: usize, _: usize, _: usize, _: usize, p: &mut Pedido) -> i32 {
    let r = Cofre::de(h).map(Cofre::destrancar);
    r.map_err(|f| pedir(f, p)).is_ok().into()
}

/// `PROCESS_HEAP_ENTRY`. A segunda metade depende das marcas: o handle móvel ou os dados do trecho.
#[repr(C)]
pub struct Entrada {
    dado: usize,
    tamanho: u32,
    custo: u8,
    regiao: u8,
    marcas: u16,
    fim: Resto,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Limites {
    usado: u32,
    livre: u32,
    primeiro: usize,
    fim: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
union Resto {
    movel: usize,
    trecho: Limites,
}

extern "win64" fn andar(h: usize, e: *mut Entrada, _: usize, _: usize, p: &mut Pedido) -> i32 {
    const DE_TRECHO: u16 = 1;
    const EM_USO: u16 = 4;
    const DE_MOVEL: u16 = 0x10;
    const ACABOU: u32 = 259;
    if e.is_null() && Cofre::de(h).is_ok() {
        *p = Pedido::acesso(0);
        return FALSO;
    }
    // SAFETY: não é nulo, e o programa responde por ser gravável.
    let atual = operar(h, 0, p, |h| h.seguinte(unsafe { (*e).dado }));
    let nova = match atual {
        Ok(Some(i)) => match i {
            Item::Trecho {
                inicio,
                cabeca,
                tamanho,
                primeiro,
                fim,
            } => Entrada {
                dado: inicio,
                tamanho: cabeca as u32,
                custo: 0,
                regiao: 0,
                marcas: DE_TRECHO,
                fim: Resto {
                    trecho: Limites {
                        usado: tamanho as u32,
                        livre: 0,
                        primeiro,
                        fim,
                    },
                },
            },
            Item::Bloco {
                dados,
                tamanho,
                custo,
                trecho,
                usado,
                dono,
            } => Entrada {
                dado: dados,
                tamanho: tamanho as u32,
                custo: custo as u8,
                regiao: trecho as u8,
                marcas: match (usado, dono) {
                    (false, _) => 0,
                    (_, None) => EM_USO,
                    _ => EM_USO | DE_MOVEL,
                },
                fim: Resto {
                    movel: dono.map_or(0, globais::handle),
                },
            },
        },
        Ok(None) => return falhar(ACABOU, FALSO),
        Err(_) => return FALSO,
    };
    // SAFETY: como acima.
    unsafe { e.write_unaligned(nova) };
    VERDADEIRO
}

const MODO: i32 = 0;
const CAIR_SE_ESTRAGAR: i32 = 1;
const ECONOMIZAR: i32 = 3;
/// O único valor de `MODO` que o Windows ainda aceita.
const POUCA_FRAGMENTACAO: u32 = 2;

extern "win64" fn configurar(
    h: usize,
    classe: i32,
    dado: *const u32,
    tamanho: usize,
    p: &mut Pedido,
) -> i32 {
    let falha = |e| falhar(e, FALSO);
    match classe {
        MODO if tamanho < 4 => return falha(ERRO_BUFFER_PEQUENO),
        ECONOMIZAR if tamanho < 8 => return falha(ERRO_PARAMETRO_INVALIDO),
        MODO | ECONOMIZAR if dado.is_null() => *p = Pedido::acesso(0),
        MODO => match Cofre::de(h) {
            Err(f) => pedir(f, p),
            Ok(c) => {
                // SAFETY: não é nulo, e o programa responde por ser legível.
                if unsafe { dado.read_unaligned() } != POUCA_FRAGMENTACAO {
                    return falha(ERRO_FALHA_GERAL);
                }
                if c.fixo || c.opcoes & SEM_TRAVA != 0 {
                    return falha(ERRO_PARAMETRO_INVALIDO);
                }
                c.modo.store(POUCA_FRAGMENTACAO, Relaxed);
            }
        },
        // SAFETY: como acima.
        ECONOMIZAR if unsafe { dado.read_unaligned() } != 1 => {
            return falha(ERRO_PARAMETRO_INVALIDO)
        }
        // Já caímos sempre que há estrago, e as outras classes não mudam nada que se veja.
        CAIR_SE_ESTRAGAR | ECONOMIZAR => {}
        _ => {}
    }
    VERDADEIRO
}

/// # Safety
/// `dado` precisa ter `cabe` bytes; `usado`, ser nulo ou gravável.
pub unsafe extern "win64" fn heap_query_information(
    h: usize,
    classe: i32,
    dado: *mut u32,
    cabe: usize,
    usado: *mut usize,
) -> i32 {
    let valor = match classe {
        MODO => match Cofre::de(h) {
            Ok(c) => c.modo.load(Relaxed),
            Err(_) => return falhar(ERRO_ACESSO_A_MEMORIA, FALSO),
        },
        CAIR_SE_ESTRAGAR => 1,
        _ => return falhar(ERRO_PARAMETRO_INVALIDO, FALSO),
    };
    // SAFETY: garantido por quem chama.
    unsafe {
        if !usado.is_null() {
            usado.write_unaligned(4);
        }
        if cabe < 4 {
            return falhar(ERRO_BUFFER_PEQUENO, FALSO);
        }
        if dado.is_null() {
            return falhar(ERRO_ACESSO_A_MEMORIA, FALSO);
        }
        dado.write_unaligned(valor);
    }
    VERDADEIRO
}

com_excecao! {
    heap_alloc => alocar_em,
    heap_compact => compactar,
    heap_destroy => destruir,
    heap_free => liberar,
    heap_lock => trancar,
    heap_realloc => realocar,
    heap_set_information => configurar,
    heap_size => tamanho,
    heap_unlock => destrancar,
    heap_validate => validar,
    heap_walk => andar,
}

/// # Safety
/// `bloco` precisa ser nulo ou ter vindo de `alocar`.
pub unsafe fn liberar_do_processo(bloco: *mut u8) -> i32 {
    let certo = bloco.is_null() || abrir_do_processo().liberar(bloco as usize).is_ok();
    verdade(if certo {
        Ok(())
    } else {
        Err(ERRO_PARAMETRO_INVALIDO)
    })
}
