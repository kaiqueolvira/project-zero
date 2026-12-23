//! Funções `Global*` e `Local*`, herdadas do Windows de 16 bits: blocos do heap do processo, fixos ou
//! com um handle por cima, que deixa o bloco mudar de lugar enquanto não estiver travado.
//! Requisitos em `specs/N03/SPEC.md`.

use crate::blocos::{Aberto, Falha};
use crate::excecoes::{com_excecao, Pedido};
use crate::heap::{abrir_do_processo, pedir};
use crate::*;
use basculante_plataforma::reservar_paginas;
use std::sync::OnceLock;

const MOVEL: u32 = 2;
const ZERADO: u32 = 0x40;
const MUDAR_OPCOES: u32 = 0x80;
const DESCARTAVEL: u32 = 0x100;
/// `Local*` mostra as quatro juntas, se o bloco for descartável.
const TODAS_DESCARTAVEIS: u32 = 0xf00;
const COMPARTILHADO: u32 = 0x2000;
const DESCARTADO: u32 = 0x4000;
const HANDLE_RUIM: u32 = 0x8000;
const ERRO_NAO_TRAVADO: u32 = 158;
const ERRO_DESCARTADO: u32 = 157;

const LIVRE: u8 = 0;
const EM_USO: u8 = 1;

/// O handle é o endereço do campo `bloco`, por isso termina em 8.
#[repr(C)]
struct Movel {
    travas: u8,
    estado: u8,
    opcoes: u16,
    /// Um a mais que o número do próximo livre; zero no último.
    proximo: u32,
    /// Endereço dos dados; zero se foi descartado.
    bloco: usize,
}
/// Medido: o Windows também para em 65.536 handles por processo.
const MAXIMO: usize = 0x1_0000;

/// Começo da tabela. Só pode ser usada com o heap do processo aberto.
fn tabela() -> Option<*mut Movel> {
    static TABELA: OnceLock<Option<usize>> = OnceLock::new();
    let t = TABELA.get_or_init(|| reservar_paginas((MAXIMO + 1) * size_of::<Movel>(), 4096));
    t.map(|t| t as *mut Movel)
}

/// Handle do móvel de número `i`.
pub fn handle(i: u16) -> usize {
    tabela().map_or(0, |t| t as usize + i as usize * size_of::<Movel>() + 8)
}

/// Tira um lugar da lista de livres. O item depois do último guarda a cabeça da lista em `proximo`
/// e, em `bloco`, quantos já foram usados.
fn novo(t: *mut Movel) -> Option<u16> {
    // SAFETY: tabela com `MAXIMO + 1` itens, e o heap está aberto.
    unsafe {
        let geral = &mut *t.add(MAXIMO);
        if geral.proximo != 0 {
            let i = geral.proximo - 1;
            geral.proximo = (*t.add(i as usize)).proximo;
            return Some(i as u16);
        }
        if geral.bloco == MAXIMO {
            return None;
        }
        geral.bloco += 1;
        Some((geral.bloco - 1) as u16)
    }
}
fn soltar(t: *mut Movel, i: u16) {
    // SAFETY: como em `novo`.
    unsafe {
        let geral = &raw mut (*t.add(MAXIMO)).proximo;
        t.add(i as usize).write(Movel {
            travas: 0,
            estado: LIVRE,
            opcoes: 0,
            proximo: *geral,
            bloco: 0,
        });
        *geral = u32::from(i) + 1;
    }
}

enum Alvo<'a> {
    Movel(u16, &'a mut Movel),
    Fixo(usize),
    /// Parece handle, mas não é de nenhum bloco vivo.
    Nenhum,
}

/// De quem é este handle ou endereço. O endereço dos dados de um móvel vale pelo handle dele.
fn achar<'a>(h: &Aberto, alvo: usize) -> Result<Alvo<'a>, Falha> {
    let Some(t) = tabela() else {
        return Err(Falha::SemMemoria);
    };
    // SAFETY: número dentro da tabela, e o heap está aberto.
    let movel = |i: u16| unsafe { &mut *t.add(i as usize) };
    if alvo & 8 != 0 {
        let i = alvo.wrapping_sub(t as usize) / size_of::<Movel>();
        let vivo = (i < MAXIMO).then(|| movel(i as u16));
        return Ok(match vivo.filter(|m| m.estado == EM_USO && alvo & 7 == 0) {
            Some(m) => Alvo::Movel(i as u16, m),
            None => Alvo::Nenhum,
        });
    }
    Ok(match h.dono(alvo)? {
        Some(i) => Alvo::Movel(i, movel(i)),
        None => Alvo::Fixo(alvo),
    })
}

/// O que muda entre as duas famílias.
#[derive(Clone, Copy, PartialEq)]
enum Familia {
    Global,
    Local,
}
use Familia::*;
impl Familia {
    fn opcoes_validas(self) -> u32 {
        match self {
            Global => 0x7f72,
            Local => 0x0f72,
        }
    }
    /// Opções que marcam o bloco como descartável.
    fn descartavel(self) -> u32 {
        match self {
            Global => DESCARTAVEL,
            Local => TODAS_DESCARTAVEIS,
        }
    }
    /// Opções que o handle lembra.
    fn lembradas(self, opcoes: u32) -> u16 {
        let d = if opcoes & self.descartavel() != 0 {
            DESCARTAVEL
        } else {
            0
        };
        (d | opcoes & self.opcoes_validas() & COMPARTILHADO) as u16
    }
}

fn alocar(f: Familia, opcoes: u32, n: usize) -> usize {
    if opcoes & !f.opcoes_validas() != 0 {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    let mut h = abrir_do_processo();
    let zerar = opcoes & ZERADO != 0;
    let r = if opcoes & MOVEL == 0 {
        // Medido: um bloco `Global` fixo de tamanho zero tem um byte.
        h.alocar(if f == Global { n.max(1) } else { n }, zerar)
    } else {
        criar_movel(
            &mut h,
            f,
            opcoes,
            if n == 0 { None } else { Some((n, zerar)) },
        )
    };
    r.unwrap_or_else(|_| falhar(ERRO_SEM_MEMORIA, 0))
}

fn criar_movel(
    h: &mut Aberto,
    f: Familia,
    opcoes: u32,
    bloco: Option<(usize, bool)>,
) -> Result<usize, Falha> {
    let t = tabela().ok_or(Falha::SemMemoria)?;
    let i = novo(t).ok_or(Falha::SemMemoria)?;
    let dados = match bloco {
        None => 0,
        Some((n, zerar)) => match h.alocar(n, zerar) {
            Ok(b) => {
                h.por_dono(b, Some(i))?;
                b
            }
            Err(e) => {
                soltar(t, i);
                return Err(e);
            }
        },
    };
    // SAFETY: número dentro da tabela, e o heap está aberto.
    unsafe {
        t.add(i as usize).write(Movel {
            travas: 0,
            estado: EM_USO,
            opcoes: f.lembradas(opcoes),
            proximo: 0,
            bloco: dados,
        });
    }
    Ok(handle(i))
}

/// Executa com o heap aberto. `ruim` é a resposta para handle morto ou bloco que derruba.
fn operar<T: Copy>(
    alvo: usize,
    p: &mut Pedido,
    ruim: T,
    f: impl FnOnce(&mut Aberto, Alvo) -> Result<T, Falha>,
) -> T {
    let mut h = abrir_do_processo();
    let r = achar(&h, alvo).and_then(|a| match a {
        Alvo::Nenhum => Ok(falhar(ERRO_HANDLE_INVALIDO, ruim)),
        a => f(&mut h, a),
    });
    drop(h);
    r.unwrap_or_else(|e| {
        pedir(e, p);
        ruim
    })
}

fn realocar(f: Familia, alvo: usize, n: usize, opcoes: u32, p: &mut Pedido) -> usize {
    let mudar = opcoes & MUDAR_OPCOES != 0;
    // Medido: só quem muda as opções pode dizer que o bloco é descartável.
    let validas = if mudar {
        f.opcoes_validas() | MUDAR_OPCOES
    } else {
        f.opcoes_validas() & !f.descartavel()
    };
    if opcoes & !validas != 0 {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    if alvo == 0 {
        return falhar(ERRO_SEM_MEMORIA, 0);
    }
    let (zerar, movel) = (opcoes & ZERADO != 0, opcoes & MOVEL != 0);
    operar(alvo, p, 0, |h, a| match a {
        Alvo::Fixo(b) if mudar && f == Global && movel => {
            // O bloco fica onde está e ganha um handle.
            let novo = criar_movel(h, f, opcoes, None)?;
            if let Alvo::Movel(i, m) = achar(h, novo)? {
                m.bloco = b;
                h.por_dono(b, Some(i))?;
            }
            Ok(novo)
        }
        Alvo::Fixo(b) if mudar => Ok(b),
        Alvo::Fixo(b) => h.realocar(b, n, zerar, movel),
        Alvo::Movel(_, m) if mudar => {
            let compartilhado = m.opcoes & COMPARTILHADO as u16;
            m.opcoes = f.lembradas(opcoes & !COMPARTILHADO) | compartilhado;
            Ok(alvo)
        }
        // Pedir tamanho zero é descartar. Medido: se não puder, devolve nulo sem anotar erro.
        Alvo::Movel(_, m) if n == 0 => {
            if m.bloco == 0 {
                return Ok(alvo);
            }
            if m.travas > 0 || !movel {
                return Ok(0);
            }
            h.liberar(m.bloco)?;
            m.bloco = 0;
            Ok(alvo)
        }
        Alvo::Movel(i, m) => {
            if m.bloco == 0 {
                m.bloco = h.alocar(n, zerar)?;
                h.por_dono(m.bloco, Some(i))?;
            } else {
                m.bloco = h.realocar(m.bloco, n, zerar, movel || m.travas == 0)?;
            }
            Ok(alvo)
        }
        Alvo::Nenhum => Ok(0),
    })
}

fn liberar(alvo: usize, p: &mut Pedido) -> usize {
    if alvo == 0 {
        return 0;
    }
    operar(alvo, p, alvo, |h, a| {
        match a {
            Alvo::Fixo(b) => h.liberar(b)?,
            Alvo::Movel(i, m) => {
                if m.bloco != 0 {
                    h.liberar(m.bloco)?;
                }
                if let Some(t) = tabela() {
                    soltar(t, i);
                }
            }
            Alvo::Nenhum => {}
        }
        Ok(0)
    })
}

extern "win64" fn travar(alvo: usize, _: usize, _: usize, _: usize, p: &mut Pedido) -> usize {
    if alvo & 8 == 0 {
        return alvo;
    }
    operar(alvo, p, 0, |_, a| {
        Ok(match a {
            Alvo::Movel(_, m) if m.bloco == 0 => falhar(ERRO_DESCARTADO, 0),
            Alvo::Movel(_, m) => {
                m.travas = m.travas.saturating_add(1);
                m.bloco
            }
            _ => 0,
        })
    })
}

fn destravar(f: Familia, alvo: usize, _: usize, _: u32, p: &mut Pedido) -> i32 {
    let fixo = i32::from(f == Global);
    if alvo & 8 == 0 {
        return if f == Global {
            fixo
        } else {
            falhar(ERRO_NAO_TRAVADO, fixo)
        };
    }
    operar(alvo, p, fixo, |_, a| {
        Ok(match a {
            Alvo::Movel(_, m) if m.travas == 0 => falhar(ERRO_NAO_TRAVADO, FALSO),
            Alvo::Movel(_, m) => {
                m.travas -= 1;
                if m.travas == 0 {
                    falhar(0, FALSO)
                } else {
                    VERDADEIRO
                }
            }
            _ => fixo,
        })
    })
}

extern "win64" fn medir(alvo: usize, _: usize, _: usize, _: usize, p: &mut Pedido) -> usize {
    if alvo == 0 {
        return falhar(ERRO_HANDLE_INVALIDO, 0);
    }
    operar(alvo, p, 0, |h, a| match a {
        Alvo::Fixo(b) => h.tamanho(b),
        Alvo::Movel(_, m) if m.bloco != 0 => h.tamanho(m.bloco),
        _ => Ok(0),
    })
}

fn opcoes(f: Familia, alvo: usize, _: usize, _: u32, p: &mut Pedido) -> u32 {
    if alvo == 0 {
        return falhar(erro_do_nulo(f), HANDLE_RUIM);
    }
    operar(alvo, p, HANDLE_RUIM, |_, a| {
        Ok(match a {
            Alvo::Movel(_, m) => {
                let descartado = if m.bloco == 0 { DESCARTADO } else { 0 };
                let mut opcoes = u32::from(m.opcoes);
                if f == Local {
                    opcoes &= !COMPARTILHADO;
                    if opcoes & DESCARTAVEL != 0 {
                        opcoes = TODAS_DESCARTAVEIS;
                    }
                }
                u32::from(m.travas) | opcoes | descartado
            }
            _ => 0,
        })
    })
}
fn erro_do_nulo(f: Familia) -> u32 {
    match f {
        Global => ERRO_HANDLE_INVALIDO,
        Local => ERRO_ACESSO_A_MEMORIA,
    }
}

fn handle_de(f: Familia, alvo: usize, _: usize, _: u32, p: &mut Pedido) -> usize {
    if alvo == 0 {
        return falhar(erro_do_nulo(f), 0);
    }
    // Medido: aqui só vale o endereço dos dados; o próprio handle móvel derruba o programa.
    if alvo & 8 != 0 {
        pedir(Falha::Estragado(alvo), p);
        return 0;
    }
    operar(alvo, p, 0, |_, a| {
        Ok(match a {
            Alvo::Movel(i, _) => handle(i),
            _ => alvo,
        })
    })
}

pub extern "win64" fn global_alloc(opcoes: u32, n: usize) -> usize {
    alocar(Global, opcoes, n)
}
pub extern "win64" fn local_alloc(opcoes: u32, n: usize) -> usize {
    alocar(Local, opcoes, n)
}

/// Funções com o endereço ou handle na frente. O último argumento é o pedido de exceção.
macro_rules! das_familias {
    ($($global:ident $local:ident = $f:ident -> $r:ty;)*) => { $(
        extern "win64" fn $global(h: usize, a: usize, b: u32, _: usize, p: &mut Pedido) -> $r {
            $f(Global, h, a, b, p)
        }
        extern "win64" fn $local(h: usize, a: usize, b: u32, _: usize, p: &mut Pedido) -> $r {
            $f(Local, h, a, b, p)
        }
    )* };
}
das_familias! {
    destravar_global destravar_local = destravar -> i32;
    opcoes_global opcoes_local = opcoes -> u32;
    handle_global handle_local = handle_de -> usize;
    realocar_global realocar_local = realocar -> usize;
}
extern "win64" fn soltar_bloco(alvo: usize, _: usize, _: usize, _: usize, p: &mut Pedido) -> usize {
    liberar(alvo, p)
}

com_excecao! {
    global_free => soltar_bloco,
    global_flags => opcoes_global,
    global_handle => handle_global,
    global_lock => travar,
    global_realloc => realocar_global,
    global_size => medir,
    global_unlock => destravar_global,
    local_flags => opcoes_local,
    local_handle => handle_local,
    local_realloc => realocar_local,
    local_unlock => destravar_local,
}
