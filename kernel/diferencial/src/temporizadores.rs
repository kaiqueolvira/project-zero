//! Compara temporizadores com o Windows, com tempo de verdade. Tudo é marcado para cair no meio
//! entre duas operações; se o computador atrasa mais do que isso permite, a sequência é repetida.

use crate::donos::resposta;
use crate::operacoes::Sorte;
use basculante_comum::acessos::{Operacao, TUDO};
use basculante_comum::estado::{Erro, Estado, Id, Tipo};
use basculante_comum::pulso::{em_100_ns, POR_SEGUNDO};
use basculante_comum::seguranca::DE_TEMPORIZADOR;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::{Duration, Instant};

type H = *mut c_void;

#[allow(clashing_extern_declarations)]
#[link(name = "kernel32")]
extern "system" {
    fn CreateWaitableTimerW(a: *const c_void, manual: i32, nome: *const u16) -> H;
    fn OpenWaitableTimerW(acesso: u32, herda: i32, nome: *const u16) -> H;
    fn SetWaitableTimer(h: H, quando: *const i64, periodo: i32, f: *const c_void, x: *const c_void, acordar: i32) -> i32;
    fn CancelWaitableTimer(h: H) -> i32;
    fn CreateEventW(a: *const c_void, manual: i32, sinal: i32, nome: *const u16) -> H;
    fn WaitForSingleObject(h: H, ms: u32) -> u32;
    fn WaitForMultipleObjects(n: u32, h: *const H, todos: i32, ms: u32) -> u32;
    fn SignalObjectAndWait(a: H, b: H, ms: u32, alerta: i32) -> u32;
    fn DuplicateHandle(p: H, h: H, q: H, r: *mut H, acesso: u32, herda: i32, opcoes: u32) -> i32;
    fn GetCurrentProcess() -> H;
    fn GetCurrentThread() -> H;
    fn SetThreadPriority(t: H, nivel: i32) -> i32;
    fn GetSystemTimeAsFileTime(t: *mut i64);
    fn CloseHandle(h: H) -> i32;
    fn GetLastError() -> u32;
    fn SetLastError(e: u32);
}

/// Partes de tempo entre um passo e outro: 250 ms.
const PASSO: u64 = POR_SEGUNDO / 4;
/// Atraso que ainda não muda nenhuma resposta, porque os sinais caem 125 ms depois de um passo.
const FOLGA: Duration = Duration::from_millis(110);

#[derive(Debug, Clone, Copy)]
enum Quando {
    Daqui(u32),
    /// Hora do relógio, este tanto à frente.
    Hora(u32),
    Passado,
}
use Quando::*;

/// Objetos são posições em uma lista, na ordem em que foram pedidos.
#[derive(Debug, Clone, Copy)]
enum Op {
    Criar { nome: u8, manual: bool },
    Abrir(u8),
    Evento { nome: u8, sinal: bool },
    DuplicarCom(usize, u32),
    Armar(usize, Quando, i32),
    Cancelar(usize),
    Testar(usize),
    Todos(usize, usize),
    Esperar(usize, u32),
    Sinalizar(usize, usize),
    Fechar(usize),
    Passar,
}
use Op::*;

fn codigo(e: Erro) -> u32 {
    match e {
        Erro::HandleInvalido | Erro::TipoErrado => 6,
        Erro::Parametro => 87,
        Erro::NaoEncontrado => 2,
        Erro::AcessoNegado => 5,
        e => panic!("erro inesperado: {e:?}"),
    }
}

struct Nosso {
    e: Estado,
    p: Id,
    h: Vec<u32>,
}

impl Nosso {
    fn novo() -> Self {
        let mut e = Estado::default();
        let (p, _) = e.criar_processo(None).unwrap();
        e.criar_thread(p, 0, false).unwrap();
        e.trocar();
        Nosso { e, p, h: Vec::new() }
    }

    fn fazer(&mut self, op: Op) -> Result<u64, Erro> {
        let (e, p) = (&mut self.e, self.p);
        let nome = |n: u8| (n > 0).then(|| format!("n{n}"));
        let guardar = |h: &mut Vec<u32>, r: Result<(u32, bool), Erro>| {
            h.push(r.map_or(0, |r| r.0));
            r.map(|r| r.1.into())
        };
        let h = |i: usize| self.h[i];
        match op {
            Criar { nome: n, manual } => { let r = e.criar(p, nome(n), Tipo::temporizador(manual), TUDO, false); guardar(&mut self.h, r) }
            Evento { nome: n, sinal } => { let r = e.criar(p, nome(n), Tipo::Evento { sinal, manual: false }, TUDO, false); guardar(&mut self.h, r) }
            Abrir(n) => { let r = e.abrir_nome(p, &format!("n{n}"), &Tipo::temporizador(false), TUDO, false); guardar(&mut self.h, r.map(|h| (h, false))) }
            DuplicarCom(i, a) => { let r = e.duplicar(p, h(i), p, Some(a), false); guardar(&mut self.h, r.map(|h| (h, false))) }
            Armar(i, quando, periodo) => {
                let ms = match quando { Daqui(ms) | Hora(ms) => ms, Passado => 0 };
                // O Windows confere o período antes do handle.
                if periodo < 0 {
                    return Err(Erro::Parametro);
                }
                let o = e.para(p, h(i), Operacao::ArmarTemporizador)?;
                e.armar(o, u64::from(ms) * 10_000, periodo as u32).map(|_| 0)
            }
            Cancelar(i) => { let o = e.para(p, h(i), Operacao::CancelarTemporizador)?; e.cancelar_temporizador(o).map(|_| 0) }
            Testar(i) | Esperar(i, _) | Todos(i, _) => {
                let mut lista = vec![e.para(p, h(i), Operacao::Esperar)?];
                let mut ate = 0;
                match op {
                    Todos(_, j) => lista.push(e.para(p, h(j), Operacao::Esperar)?),
                    Esperar(_, ms) => ate = u64::from(ms) * POR_SEGUNDO / 1000,
                    _ => {}
                }
                let todos = lista.len() > 1;
                if let Some(r) = e.esperar(lista, todos, Some(ate))? {
                    return Ok(r);
                }
                let t = e.atual().unwrap();
                while e.esperando(t) {
                    e.avancar(1);
                }
                e.trocar();
                Ok(e.resultado(t))
            }
            Sinalizar(i, j) => {
                e.handle(p, h(i))?;
                let o = e.para(p, h(j), Operacao::Esperar)?;
                let s = e.para_sinalizar(p, h(i))?;
                Ok(e.sinalizar_e_esperar(s, o, Some(0))?.unwrap())
            }
            Fechar(i) => { let x = std::mem::take(&mut self.h[i]); e.fechar(p, x).map(|_| 0) }
            Passar => { let falta = PASSO - e.agora() % PASSO; e.avancar(falta); Ok(0) }
        }
    }
}

struct Windows {
    h: Vec<H>,
    prefixo: String,
}

impl Windows {
    fn fazer(&mut self, op: Op) -> Result<u64, u32> {
        let nome = |n: u8| -> Vec<u16> { format!("{}{n}\0", self.prefixo).encode_utf16().collect() };
        // SAFETY: nomes terminados em zero e vivos; handles podem ser inválidos, e o Windows recusa.
        unsafe {
            SetLastError(0);
            let erro = || GetLastError();
            let sim = |v: i32| if v != 0 { Ok(0) } else { Err(erro()) };
            let espera = |v: u32| if v != u32::MAX { Ok(v.into()) } else { Err(erro()) };
            let h = |i: usize| self.h[i];
            let novo = match op {
                Criar { nome: n, manual } => { let t = nome(n); CreateWaitableTimerW(null(), manual.into(), if n > 0 { t.as_ptr() } else { null() }) }
                Evento { nome: n, sinal } => { let t = nome(n); CreateEventW(null(), 0, sinal.into(), if n > 0 { t.as_ptr() } else { null() }) }
                Abrir(n) => OpenWaitableTimerW(0x1f_0003, 0, nome(n).as_ptr()),
                DuplicarCom(i, a) => {
                    let mut r = null_mut();
                    DuplicateHandle(GetCurrentProcess(), h(i), GetCurrentProcess(), &mut r, a, 0, 0);
                    r
                }
                Armar(i, quando, periodo) => {
                    let mut agora = 0;
                    GetSystemTimeAsFileTime(&mut agora);
                    let q = match quando { Daqui(ms) => -i64::from(ms) * 10_000, Hora(ms) => agora + i64::from(ms) * 10_000, Passado => 1 };
                    return sim(SetWaitableTimer(h(i), &q, periodo, null(), null(), 0));
                }
                Cancelar(i) => return sim(CancelWaitableTimer(h(i))),
                Testar(i) => return espera(WaitForSingleObject(h(i), 0)),
                Todos(i, j) => return espera(WaitForMultipleObjects(2, [h(i), h(j)].as_ptr(), 1, 0)),
                Esperar(i, ms) => return espera(WaitForSingleObject(h(i), ms)),
                Sinalizar(i, j) => return espera(SignalObjectAndWait(h(i), h(j), 0, 0)),
                Fechar(i) => return sim(CloseHandle(std::mem::replace(&mut self.h[i], null_mut()))),
                Passar => return Ok(0),
            };
            let e = erro();
            self.h.push(novo);
            if novo.is_null() { Err(e) } else { Ok((e == 183).into()) }
        }
    }
}

impl Drop for Windows {
    fn drop(&mut self) {
        // SAFETY: handles desta sequência, fechados uma vez.
        self.h.iter().filter(|h| !h.is_null()).for_each(|h| unsafe { _ = CloseHandle(*h) });
    }
}

enum Falha {
    Atraso,
    Diferenca(String),
}

fn tentar(prefixo: String, ops: &[Op]) -> Result<(), Falha> {
    let (mut n, mut w) = (Nosso::novo(), Windows { h: Vec::new(), prefixo });
    let mut historia = String::new();
    let inicio = Instant::now();
    let hora = |n: &Nosso| Duration::from_nanos(em_100_ns(n.e.agora()) * 100);
    for &op in ops {
        if inicio.elapsed() > hora(&n) + FOLGA {
            return Err(Falha::Atraso);
        }
        let nosso = n.fazer(op).map_err(codigo);
        let deles = w.fazer(op);
        historia += &format!("  {op:?} -> nosso {nosso:x?}, Windows {deles:x?}\n");
        if nosso != deles {
            // Uma parada do computador no meio da operação também muda a resposta.
            return Err(if inicio.elapsed() > hora(&n) + FOLGA { Falha::Atraso } else { Falha::Diferenca(historia) });
        }
        if matches!(op, Esperar(..)) {
            let (deles, nosso) = (inicio.elapsed(), hora(&n));
            if deles + FOLGA < nosso {
                return Err(Falha::Diferenca(format!("{historia}  acordou aos {deles:?}, e não aos {nosso:?}")));
            }
            if deles > nosso + FOLGA {
                return Err(Falha::Atraso);
            }
        }
        std::thread::sleep(hora(&n).saturating_sub(inicio.elapsed()));
    }
    Ok(())
}

fn roteiros() -> Vec<(&'static str, Vec<Op>)> {
    let c = |manual| Criar { nome: 0, manual };
    vec![
        ("automático", vec![c(false), Testar(0), Armar(0, Daqui(125), 0), Testar(0), Passar, Testar(0), Testar(0), Passar, Testar(0)]),
        ("manual", vec![c(true), Armar(0, Daqui(125), 0), Passar, Testar(0), Testar(0), Passar, Testar(0), Armar(0, Daqui(125), 0), Testar(0), Passar, Testar(0)]),
        ("periódico", vec![c(false), Armar(0, Daqui(125), 250), Testar(0), Passar, Testar(0), Testar(0), Passar, Passar, Testar(0), Testar(0), Passar, Testar(0), Cancelar(0), Passar, Testar(0)]),
        // Cancelado antes de ser testado: com um período tão curto, venceria de novo entre dois testes.
        ("período menor que o pulso", vec![c(false), Armar(0, Daqui(0), 1), Testar(0), Passar, Cancelar(0), Testar(0), Testar(0), Passar, Testar(0)]),
        ("cancelar guarda o sinal", vec![c(true), Armar(0, Daqui(0), 0), Testar(0), Cancelar(0), Testar(0), Cancelar(0), Armar(0, Daqui(125), 0), Cancelar(0), Passar, Testar(0)]),
        ("horas", vec![c(false), Armar(0, Passado, 0), Testar(0), Testar(0), Armar(0, Hora(125), 0), Testar(0), Passar, Testar(0), Armar(0, Passado, 250), Testar(0), Testar(0), Passar, Passar, Testar(0)]),
        ("período ruim", vec![c(false), Armar(0, Daqui(125), -1), Armar(0, Daqui(125), i32::MIN), Passar, Testar(0), Fechar(0), Armar(0, Daqui(125), -1), Armar(0, Daqui(125), 0), Cancelar(0)]),
        ("período ruim em outra espécie", vec![Evento { nome: 0, sinal: true }, Armar(0, Daqui(125), -1), Armar(0, Daqui(125), 0), Cancelar(0)]),
        ("período ruim não desarma", vec![c(false), Armar(0, Daqui(125), 0), Armar(0, Daqui(125), -1), Passar, Testar(0)]),
        ("acordar", vec![c(false), Armar(0, Daqui(625), 0), Esperar(0, 250), Esperar(0, 2000), Passar, Esperar(0, 250)]),
        ("acordar por período", vec![c(false), Armar(0, Daqui(125), 500), Esperar(0, 2000), Esperar(0, 2000), Esperar(0, 2000), Cancelar(0), Esperar(0, 750)]),
        ("nomes", vec![Criar { nome: 1, manual: true }, Criar { nome: 1, manual: false }, Abrir(1), Abrir(2), Armar(1, Daqui(0), 0), Testar(0), Testar(2), Testar(2), Evento { nome: 1, sinal: false }, Evento { nome: 2, sinal: false }, Criar { nome: 2, manual: true }, Abrir(2)]),
        ("permissões", vec![c(true), DuplicarCom(0, 1), DuplicarCom(0, 2), DuplicarCom(0, 0x10_0000), Armar(1, Daqui(0), 0), Armar(3, Daqui(0), 0), Armar(2, Daqui(0), 0), Testar(1), Testar(2), Testar(3), Cancelar(1), Cancelar(3), Cancelar(2), Armar(1, Daqui(0), -1)]),
        ("todos", vec![c(false), Evento { nome: 0, sinal: true }, Todos(0, 1), Armar(0, Daqui(125), 0), Todos(1, 0), Passar, Todos(0, 1), Testar(0), Testar(1), Todos(0, 0)]),
        ("sinalizar temporizador", vec![c(false), Evento { nome: 0, sinal: true }, Sinalizar(0, 1), Testar(1), Sinalizar(1, 0), Testar(1), DuplicarCom(0, 1), Sinalizar(2, 1)]),
        ("fechar armado", vec![Criar { nome: 1, manual: true }, Armar(0, Daqui(125), 250), Fechar(0), Passar, Criar { nome: 1, manual: true }, Passar, Testar(1)]),
    ]
}

fn sortear(semente: u64) -> Vec<Op> {
    let mut s = Sorte(semente);
    let mut ops = vec![Criar { nome: 0, manual: true }, Criar { nome: 1, manual: false }, Evento { nome: 0, sinal: true }];
    let mut n = 3;
    let mut passos = 0;
    while passos < 10 {
        let a = s.ate(n);
        let op = match s.ate(20) {
            0 if n < 9 => Criar { nome: s.ate(3) as u8, manual: s.moeda() },
            1 if n < 9 => Abrir(1 + s.ate(2) as u8),
            2 if n < 9 => Evento { nome: s.ate(3) as u8, sinal: s.moeda() },
            3 if n < 9 => DuplicarCom(a, [1, 2, 0x10_0000, 0x10_0002, 0x1f_0003][s.ate(5)]),
            4..=8 => {
                let ms = 125 + 250 * s.ate(4) as u32;
                let quando = match s.ate(6) { 0 => Passado, 1 => Daqui(0), 2 => Hora(ms), _ => Daqui(ms) };
                Armar(a, quando, if s.ate(12) == 0 { -1 } else { [0, 0, 250, 500, 750][s.ate(5)] })
            }
            9 => Cancelar(a),
            10 => Fechar(a),
            11 => Todos(a, s.ate(n)),
            12 => Sinalizar(a, s.ate(n)),
            13..=15 => Passar,
            _ => Testar(a),
        };
        // Quem é armado em cima da hora com período venceria junto com os passos.
        if let Armar(i, Passado | Daqui(0), p) = op {
            if p > 0 {
                ops.push(Armar(i, Daqui(125), p));
                continue;
            }
        }
        n += usize::from(matches!(op, Criar { .. } | Abrir(_) | Evento { .. } | DuplicarCom(..)));
        passos += usize::from(matches!(op, Passar));
        ops.push(op);
    }
    ops
}

/// Permissões que cada pedido genérico vira.
fn mapa() -> bool {
    let nome: Vec<u16> = format!("Local\\basculante-mapa-{}\0", std::process::id()).encode_utf16().collect();
    // SAFETY: nome vivo e terminado em zero; handles nossos, fechados uma vez.
    unsafe {
        let dono = CreateWaitableTimerW(null(), 0, nome.as_ptr());
        let m = DE_TEMPORIZADOR;
        let certo = [(1u32 << 31, m.ler), (1 << 30, m.gravar), (1 << 29, m.executar), (1 << 28, m.tudo)].iter().all(|(pedido, nosso)| {
            let (h, r) = resposta(OpenWaitableTimerW(*pedido, 0, nome.as_ptr()));
            CloseHandle(h);
            let r = r.map(|r| r.0);
            if r != Ok(*nosso) {
                println!("DIFERENÇA no pedido {pedido:#x}: nosso {nosso:#x}, Windows {r:x?}");
            }
            r == Ok(*nosso)
        });
        CloseHandle(dono);
        certo
    }
}

pub fn rodar(total: u64, semente: u64) -> bool {
    let mut todas: Vec<(String, Vec<Op>)> = roteiros().into_iter().map(|(n, o)| (n.into(), o)).collect();
    todas.extend((0..total).map(|i| (format!("sorteio {i}"), sortear(semente * 1_000_003 + i))));
    let (vez, repetidas, atrasadas, diferentes) = (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), Mutex::new(0));
    // Quase todo o tempo é espera; várias sequências correm juntas.
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                // Prioridade 15, a maior fora do tempo real: outros programas atrasam menos o teste.
                // SAFETY: muda só esta thread, que passa quase todo o tempo dormindo.
                unsafe { SetThreadPriority(GetCurrentThread(), 15) };
                while let Some((nome, ops)) = todas.get(vez.fetch_add(1, Relaxed) as usize) {
                    let prefixo = |v| format!("Local\\basculante-temporizador-{}-{nome}-{v}-", std::process::id());
                    let mut r = Err(Falha::Atraso);
                    for v in 0..40 {
                        r = tentar(prefixo(v), ops);
                        if !matches!(r, Err(Falha::Atraso)) {
                            break;
                        }
                        repetidas.fetch_add(1, Relaxed);
                    }
                    if matches!(r, Err(Falha::Atraso)) {
                        atrasadas.fetch_add(1, Relaxed);
                        println!("SEM RESPOSTA, por atraso, em {nome}");
                    }
                    if let Err(Falha::Diferenca(h)) = r {
                        let mut d = diferentes.lock().unwrap();
                        *d += 1;
                        if *d <= 5 {
                            println!("DIFERENÇA em {nome}\n{h}");
                        }
                    }
                }
            });
        }
    });
    let diferentes = diferentes.into_inner().unwrap();
    let atrasadas = atrasadas.into_inner();
    println!("{} sequências, {diferentes} diferentes, {atrasadas} sem resposta, {} repetidas por atraso do computador", todas.len(), repetidas.into_inner());
    mapa() && diferentes == 0 && atrasadas == 0
}
