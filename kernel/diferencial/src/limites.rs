//! Compara limites de job por memória e tempo, e os avisos que o job manda a uma porta de
//! conclusão, com processos de verdade que alocam, gastam processador e saem a pedido.

use crate::operacoes::Sorte;
use basculante_comum::acessos::TUDO;
use basculante_comum::estado::{Erro, Estado, Id, Tipo};
use basculante_comum::pulso::de_100_ns;
use std::ffi::c_void;
use std::io::{BufRead, BufReader, Write};
use std::os::windows::io::AsRawHandle;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Duration;

type H = *mut c_void;

const PAGINA: u64 = 4096;
const MEMORIA_DO_PROCESSO: u32 = 0x100;
const MEMORIA_DO_JOB: u32 = 0x200;
const TEMPO_DO_PROCESSO: u32 = 2;
const TEMPO_DO_JOB: u32 = 4;
const ATIVOS: u32 = 8;

/// Páginas em uma parte de memória. O uso dos próprios processos de teste varia um pouco, então
/// tudo é medido em partes bem maiores, e cada limite fica no meio entre duas.
const PARTE: u64 = 2048;
/// Páginas que um processo de teste usa antes de pedir qualquer uma, mais ou menos.
const DELE: u64 = 330;

/// Limite, em páginas, em que cabem tantas partes; negativo é zero.
fn cabem(partes: i64) -> u64 {
    u64::try_from(partes).map_or(0, |n| n * PARTE + PARTE * 3 / 4)
}

/// Processos e jobs são posições em listas separadas, na ordem de criação.
#[derive(Debug, Clone)]
pub enum Op {
    Processo,
    Job,
    /// Liga o job à porta única do teste; a chave é a posição do job mais 1.
    Ligar(usize),
    Associar(usize, usize),
    /// Bits do Windows, partes de memória que cabem no processo e no job, tempo do processo e do
    /// job em ms, e processos ativos.
    Limitar(usize, u32, i64, i64, i64, i64, u32),
    /// Efetiva tantas partes de memória.
    Alocar(usize, u64),
    /// Devolve a última alocação.
    Soltar(usize),
    /// Gasta tantos ms de processador.
    Gastar(usize, u64),
    Sair(usize, u32),
    Quebrar(usize),
    Terminar(usize, u32),
    TerminarJob(usize, u32),
    FecharJob(usize),
    Codigo(usize),
    Contas(usize),
    /// Tudo o que chegou à porta: job, aviso e processo.
    Avisos,
}
use Op::*;

#[repr(C)]
#[derive(Default, Debug)]
struct Info {
    tempo: [i64; 2],
    opcoes: u32,
    conjunto: [usize; 2],
    ativos: u32,
    afinidade: usize,
    classe: u32,
    escala: u32,
    es: [u64; 6],
    memorias: [usize; 4],
}
#[repr(C)]
#[derive(Default)]
struct Contabilidade {
    tempos: [i64; 4],
    falhas: u32,
    total: u32,
    ativos: u32,
    terminados: u32,
}
#[allow(clashing_extern_declarations)]
#[link(name = "kernel32")]
extern "system" {
    fn CreateJobObjectW(a: *const c_void, nome: *const u16) -> H;
    fn AssignProcessToJobObject(j: H, p: H) -> i32;
    fn TerminateJobObject(j: H, c: u32) -> i32;
    fn SetInformationJobObject(j: H, classe: i32, x: *const c_void, n: u32) -> i32;
    fn QueryInformationJobObject(j: H, classe: i32, x: *mut c_void, n: u32, r: *mut u32) -> i32;
    fn CreateIoCompletionPort(f: H, p: H, chave: usize, n: u32) -> H;
    fn GetQueuedCompletionStatus(p: H, n: *mut u32, chave: *mut usize, o: *mut usize, ms: u32) -> i32;
    fn CloseHandle(h: H) -> i32;
    fn TerminateProcess(p: H, c: u32) -> i32;
    fn GetExitCodeProcess(p: H, c: *mut u32) -> i32;
    fn GetProcessTimes(p: H, a: *mut i64, b: *mut i64, c: *mut i64, d: *mut i64) -> i32;
    fn GetCurrentProcess() -> H;
    fn VirtualAlloc(e: *const c_void, n: usize, tipo: u32, p: u32) -> *mut c_void;
    fn VirtualFree(e: *mut c_void, n: usize, tipo: u32) -> i32;
    fn SetErrorMode(m: u32) -> u32;
    fn GetLastError() -> u32;
}

fn sim(v: i32) -> u64 {
    // SAFETY: só lê o último erro.
    if v != 0 { 0 } else { u64::from(unsafe { GetLastError() }) }
}

/// Processo de teste: obedece a uma linha por vez e responde com um número.
pub fn trabalhador() {
    let mut linha = String::with_capacity(256);
    let mut blocos: Vec<*mut c_void> = Vec::with_capacity(64);
    let (entrada, saida) = (std::io::stdin(), std::io::stdout());
    // SAFETY: chamadas documentadas sobre este processo; só libera o que alocou.
    unsafe {
        SetErrorMode(3);
        loop {
            linha.clear();
            if entrada.lock().read_line(&mut linha).unwrap_or(0) == 0 {
                return;
            }
            let (c, n) = linha.trim().split_once(' ').expect("pedido");
            let n: u64 = n.parse().expect("número");
            let r = match c {
                "a" => {
                    let p = VirtualAlloc(null(), (n * PAGINA) as usize, 0x3000, 4);
                    if p.is_null() { sim(0) } else { blocos.push(p); 0 }
                }
                "l" => blocos.pop().map_or(1, |p| sim(VirtualFree(p, 0, 0x8000))),
                "g" => {
                    let gasto = || {
                        let mut t = [0i64; 4];
                        let p = t.as_mut_ptr();
                        GetProcessTimes(GetCurrentProcess(), p, p.add(1), p.add(2), p.add(3));
                        t[3]
                    };
                    let fim = gasto() + n as i64 * 10_000;
                    while gasto() < fim {
                        (0..2_000_000u64).for_each(|i| _ = std::hint::black_box(i));
                    }
                    0
                }
                "s" => std::process::exit(n as i32),
                "q" => {
                    std::hint::black_box(std::ptr::null_mut::<u32>()).write_volatile(1);
                    0
                }
                _ => 0,
            };
            _ = writeln!(saida.lock(), "{r}");
        }
    }
}

struct Trabalhador {
    filho: Child,
    vai: ChildStdin,
    volta: BufReader<ChildStdout>,
}

impl Trabalhador {
    fn novo() -> Self {
        let mut filho = Command::new(std::env::current_exe().unwrap())
            .arg("trabalhador")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("trabalhador");
        let (vai, volta) = (filho.stdin.take().unwrap(), BufReader::new(filho.stdout.take().unwrap()));
        let mut t = Trabalhador { filho, vai, volta };
        // Aquece os caminhos, para o uso de memória não mudar depois.
        for p in ["a 16", "l 0", "g 1", "z 0", "z 0"] {
            assert_eq!(t.pedir(p), Some(0));
        }
        t
    }

    /// Sem resposta se o processo acabou.
    fn pedir(&mut self, p: &str) -> Option<u64> {
        writeln!(self.vai, "{p}").ok()?;
        let mut l = String::new();
        self.volta.read_line(&mut l).ok()?;
        l.trim().parse().ok()
    }

    fn h(&self) -> H {
        self.filho.as_raw_handle()
    }
}

struct Windows {
    p: Vec<Trabalhador>,
    j: Vec<H>,
    porta: H,
}

const MORTO: u64 = 0xdead;

impl Windows {
    fn novo() -> Self {
        // SAFETY: porta nova, sem arquivo.
        Windows { p: Vec::new(), j: Vec::new(), porta: unsafe { CreateIoCompletionPort(usize::MAX as H, null_mut(), 0, 1) } }
    }

    fn fazer(&mut self, op: &Op) -> Vec<u64> {
        // SAFETY: handles deste teste; estruturas do tamanho informado.
        unsafe {
            let um = match *op {
                Processo => {
                    self.p.push(Trabalhador::novo());
                    0
                }
                Job => {
                    self.j.push(CreateJobObjectW(null(), null()));
                    0
                }
                Ligar(j) => {
                    let x = [j + 1, self.porta as usize];
                    sim(SetInformationJobObject(self.j[j], 7, x.as_ptr().cast(), 16))
                }
                Associar(j, p) => sim(AssignProcessToJobObject(self.j[j], self.p[p].h())),
                Limitar(j, opcoes, mp, mj, tp, tj, ativos) => {
                    let bytes = |partes| (cabem(partes) * PAGINA) as usize;
                    let i = Info {
                        tempo: [tp * 10_000, tj * 10_000],
                        opcoes,
                        ativos,
                        memorias: [bytes(mp), bytes(mj), 0, 0],
                        ..Default::default()
                    };
                    sim(SetInformationJobObject(self.j[j], 9, (&raw const i).cast(), size_of::<Info>() as u32))
                }
                Alocar(p, n) => self.p[p].pedir(&format!("a {}", n * PARTE)).unwrap_or(MORTO),
                Soltar(p) => self.p[p].pedir("l 0").unwrap_or(MORTO),
                Gastar(p, ms) => self.p[p].pedir(&format!("g {ms}")).unwrap_or(MORTO),
                Sair(p, c) => self.p[p].pedir(&format!("s {c}")).unwrap_or(MORTO),
                Quebrar(p) => self.p[p].pedir("q 0").unwrap_or(MORTO),
                Terminar(p, c) => sim(TerminateProcess(self.p[p].h(), c)),
                TerminarJob(j, c) => sim(TerminateJobObject(self.j[j], c)),
                FecharJob(j) => sim(CloseHandle(std::mem::replace(&mut self.j[j], null_mut()))),
                Codigo(p) => {
                    let mut c = 0;
                    GetExitCodeProcess(self.p[p].h(), &mut c);
                    c.into()
                }
                Contas(j) => {
                    let mut i = Contabilidade::default();
                    QueryInformationJobObject(self.j[j], 1, (&raw mut i).cast(), size_of::<Contabilidade>() as u32, null_mut());
                    return vec![i.total.into(), i.ativos.into(), i.terminados.into()];
                }
                Avisos => {
                    let mut v = Vec::new();
                    let (mut n, mut chave, mut o) = (0, 0, 0);
                    while GetQueuedCompletionStatus(self.porta, &mut n, &mut chave, &mut o, 300) != 0 {
                        let quem = self.p.iter().position(|p| p.filho.id() as usize == o);
                        v.push(chave as u64 * 10_000 + u64::from(n) * 100 + quem.map_or(if o == 0 { 0 } else { 99 }, |q| q as u64 + 1));
                    }
                    return v;
                }
            };
            vec![um]
        }
    }
}

impl Drop for Windows {
    fn drop(&mut self) {
        for p in &mut self.p {
            _ = p.filho.kill();
            _ = p.filho.wait();
        }
        // SAFETY: handles deste teste.
        unsafe {
            self.j.iter().filter(|j| !j.is_null()).for_each(|j| _ = CloseHandle(*j));
            CloseHandle(self.porta);
        }
    }
}

/// O mesmo no nosso kernel.
struct Nosso {
    e: Estado,
    eu: Id,
    /// Processo, thread, objeto, páginas e as partes de cada alocação.
    p: Vec<(Id, Id, Id, u64, Vec<u64>)>,
    /// Handle e objeto.
    j: Vec<(u32, Id)>,
    porta: Id,
}

impl Nosso {
    fn novo() -> Self {
        let mut e = Estado::default();
        let eu = e.criar_processo(None).unwrap().0;
        e.criar_thread(eu, 0, false).unwrap();
        let h = e.criar(eu, None, Tipo::porta_de_conclusao(1), TUDO, false).unwrap().0;
        let porta = e.objeto(eu, h).unwrap();
        Nosso { e, eu, p: Vec::new(), j: Vec::new(), porta }
    }

    fn rodar(&mut self, thread: Id) {
        assert!((0..1000).any(|_| self.e.trocar() == Some(thread)), "a thread não roda");
    }

    fn fazer(&mut self, op: &Op) -> Vec<u64> {
        let feito = |r: Result<(), Erro>| match r {
            Ok(()) => 0,
            Err(Erro::Parametro) => 87,
            Err(Erro::Terminou) => 5,
            Err(Erro::Cota) => 1816,
            Err(Erro::SemMemoria) => 1455,
            Err(e) => panic!("erro inesperado: {e:?}"),
        };
        // Pedido a um processo que já acabou.
        if let Alocar(p, _) | Soltar(p) | Gastar(p, _) | Sair(p, _) | Quebrar(p) = *op {
            if !self.e.vivo(self.p[p].0) {
                return vec![MORTO];
            }
        }
        let e = &mut self.e;
        let um = match *op {
            Processo => {
                let (p, h) = e.criar_processo(Some(self.eu)).unwrap();
                let t = e.criar_thread(p, 0, false).unwrap().0;
                e.efetivou(p, DELE);
                self.p.push((p, t, e.objeto(self.eu, h).unwrap(), DELE, Vec::new()));
                0
            }
            Job => {
                let h = e.criar(self.eu, None, Tipo::Job(Default::default()), TUDO, false).unwrap().0;
                self.j.push((h, e.objeto(self.eu, h).unwrap()));
                0
            }
            Ligar(j) => feito(e.ligar_porta(self.j[j].1, self.porta, j as u64 + 1)),
            Associar(j, p) => feito(e.associar(self.j[j].1, self.p[p].0)),
            Limitar(j, opcoes, mp, mj, tp, tj, ativos) => {
                let se = |bit: u32, v: u64| (opcoes & bit != 0).then_some(v);
                let ms = |ms: i64| de_100_ns((ms * 10_000) as u64);
                feito(e.mudar_limites(self.j[j].1, basculante_comum::estado::Limites {
                    ativos: (opcoes & ATIVOS != 0).then_some(ativos),
                    memoria_do_processo: se(MEMORIA_DO_PROCESSO, cabem(mp)),
                    memoria_do_job: se(MEMORIA_DO_JOB, cabem(mj)),
                    tempo_do_processo: se(TEMPO_DO_PROCESSO, ms(tp)),
                    tempo_do_job: se(TEMPO_DO_JOB, ms(tj)),
                    ..Default::default()
                }))
            }
            Alocar(p, n) => {
                let x = &mut self.p[p];
                let r = e.pode_efetivar(x.0, n * PARTE);
                if r.is_ok() {
                    x.3 += n * PARTE;
                    x.4.push(n);
                    e.efetivou(x.0, x.3);
                }
                feito(r)
            }
            Soltar(p) => {
                let x = &mut self.p[p];
                match x.4.pop() {
                    Some(n) => {
                        x.3 -= n * PARTE;
                        e.efetivou(x.0, x.3);
                        0
                    }
                    None => 1,
                }
            }
            Gastar(p, ms) => {
                let (id, t, ..) = self.p[p];
                self.rodar(t);
                self.e.gastar(ms * 1024 / 1000);
                if self.e.vivo(id) { 0 } else { MORTO }
            }
            Sair(p, c) => {
                e.encerrar_processo(self.p[p].0, c);
                MORTO
            }
            Quebrar(p) => {
                e.encerrar_processo(self.p[p].0, 0xc000_0005);
                MORTO
            }
            Terminar(p, _) if !e.vivo(self.p[p].0) => 5,
            Terminar(p, c) => {
                e.encerrar_processo(self.p[p].0, c);
                0
            }
            TerminarJob(j, c) => feito(e.terminar_job(self.j[j].1, c)),
            FecharJob(j) => feito(e.fechar(self.eu, self.j[j].0)),
            Codigo(p) => match e.tipo(self.p[p].2) {
                Some(Tipo::Processo { codigo, .. }) => codigo.unwrap_or(259).into(),
                _ => unreachable!("o handle segura o processo"),
            },
            Contas(j) => {
                let j = e.job(self.j[j].1).unwrap();
                return vec![j.total.into(), j.ativos.into(), j.terminados.into()];
            }
            Avisos => {
                let eu = e.threads_do(self.eu)[0];
                self.rodar(eu);
                let mut v = Vec::new();
                while self.e.esperar_conclusoes(self.porta, 1, Some(0)) == Ok(Some(0)) {
                    let quem = |o: u64| self.p.iter().position(|p| u64::from(p.0) == o).map_or(0, |i| i as u64 + 1);
                    v.extend(self.e.pegar_conclusoes(eu).iter().map(|c| c.chave * 10_000 + u64::from(c.bytes) * 100 + quem(c.onde)));
                    // O tempo esgotado não pode deixar a thread parada.
                    self.rodar(eu);
                }
                return v;
            }
        };
        vec![um]
    }
}

const NADA: i64 = -1;
/// Tempo de sobra para o Windows notar que um limite de 300 ms passou: ele só confere de vez em
/// quando, e levou uns 3 segundos.
const DEMAIS: u64 = 15_000;

fn roteiros() -> Vec<(String, Vec<Op>)> {
    let mem = |j, n| Limitar(j, MEMORIA_DO_PROCESSO, n, NADA, 0, 0, 0);
    let memj = |j, n| Limitar(j, MEMORIA_DO_JOB, NADA, n, 0, 0, 0);
    let tp = |j, ms| Limitar(j, TEMPO_DO_PROCESSO, NADA, NADA, ms, 0, 0);
    let tj = |j, ms| Limitar(j, TEMPO_DO_JOB, NADA, NADA, 0, ms, 0);
    let ativos = |j, n| Limitar(j, ATIVOS, NADA, NADA, 0, 0, n);
    let sem = |j| Limitar(j, 0, NADA, NADA, 0, 0, 0);
    [
        ("tempo do processo", vec![Processo, Processo, Job, Ligar(0), Associar(0, 0), Associar(0, 1), tp(0, 1000), Gastar(0, 100), Codigo(0), Gastar(0, DEMAIS), Codigo(0), Codigo(1), Avisos, Contas(0)]),
        ("tempo do job", vec![Processo, Processo, Job, Ligar(0), Associar(0, 0), Associar(0, 1), tj(0, 300), Gastar(1, DEMAIS), Codigo(0), Codigo(1), Avisos, Contas(0), Processo, Associar(0, 2), Codigo(2), Avisos, tj(0, 300), Associar(0, 2), Avisos, Contas(0)]),
        ("tempo gasto antes", vec![Processo, Gastar(0, 2000), Job, Ligar(0), Associar(0, 0), tp(0, 1000), Gastar(0, DEMAIS), Codigo(0), Avisos]),
        ("aninhados e tempo", vec![Processo, Job, Job, Ligar(0), Ligar(1), Associar(0, 0), Associar(1, 0), tp(0, 300), tp(1, 20_000), Gastar(0, DEMAIS), Codigo(0), Avisos, Contas(0), Contas(1)]),
        ("aninhados e tempo no de dentro", vec![Processo, Processo, Job, Job, Ligar(0), Ligar(1), Associar(0, 0), Associar(1, 0), Associar(0, 1), tj(1, 300), Gastar(0, DEMAIS), Codigo(0), Codigo(1), Avisos, Contas(0), Contas(1), sem(1), Associar(1, 1), Avisos]),
        ("avisos comuns", vec![Processo, Processo, Job, Ligar(0), Avisos, Associar(0, 0), Associar(0, 0), Avisos, Associar(0, 1), Sair(0, 0), Avisos, Sair(1, 5), Avisos, Contas(0)]),
        ("ligar depois", vec![Processo, Processo, Job, Associar(0, 0), Associar(0, 1), Ligar(0), Avisos, Ligar(0), Avisos]),
        ("falha", vec![Processo, Processo, Job, Ligar(0), Associar(0, 0), Associar(0, 1), Quebrar(0), Codigo(0), Avisos, Terminar(1, 0xc000_0005), Avisos]),
        ("terminar o job", vec![Processo, Processo, Job, Ligar(0), Associar(0, 0), Associar(0, 1), Avisos, TerminarJob(0, 7), Codigo(1), Avisos, Contas(0)]),
        ("terminar o de dentro", vec![Processo, Processo, Job, Job, Ligar(0), Ligar(1), Associar(0, 0), Associar(1, 0), Associar(0, 1), Avisos, TerminarJob(1, 7), Avisos, Contas(0), Contas(1), TerminarJob(0, 7), Avisos]),
        ("terminar o de fora", vec![Processo, Processo, Job, Job, Ligar(0), Ligar(1), Associar(0, 0), Associar(1, 0), Associar(0, 1), Avisos, TerminarJob(0, 7), Avisos, Contas(0), Contas(1)]),
        ("fechar o job", vec![Processo, Job, Ligar(0), Associar(0, 0), Avisos, FecharJob(0), Avisos, Sair(0, 0), Avisos]),
        ("limite de ativos", vec![Processo, Processo, Job, Ligar(0), ativos(0, 1), Associar(0, 0), Avisos, Associar(0, 1), Avisos, Codigo(1), Contas(0)]),
        ("aninhados", vec![Processo, Processo, Job, Job, Ligar(0), Ligar(1), Associar(0, 0), Avisos, Associar(1, 0), Avisos, Associar(1, 1), Avisos, Sair(0, 1), Avisos, Sair(1, 1), Avisos]),
        ("memória do processo", vec![Processo, Job, Ligar(0), Associar(0, 0), mem(0, 2), Alocar(0, 1), Alocar(0, 1), Avisos, Alocar(0, 1), Avisos, Soltar(0), Alocar(0, 2), Alocar(0, 1), Avisos, Codigo(0), Contas(0)]),
        ("memória abaixo do uso", vec![Processo, Job, Ligar(0), Associar(0, 0), Alocar(0, 1), Alocar(0, 2), mem(0, 1), Avisos, Alocar(0, 1), Avisos, Soltar(0), Alocar(0, 1), Soltar(0), Alocar(0, 1)]),
        ("associar acima do limite", vec![Processo, Alocar(0, 2), Job, Ligar(0), mem(0, 1), Associar(0, 0), Avisos, Contas(0), Alocar(0, 1), Avisos]),
        ("memória do job", vec![Processo, Processo, Job, Ligar(0), Associar(0, 0), Associar(0, 1), Avisos, memj(0, 3), Alocar(0, 4), Avisos, Alocar(0, 2), Alocar(1, 2), Avisos, Alocar(1, 1), Sair(0, 0), Alocar(1, 2), Avisos]),
        ("associar acima do limite do job", vec![Processo, Processo, Alocar(0, 2), Job, Ligar(0), memj(0, 1), Associar(0, 1), Associar(0, 0), Avisos, Contas(0), Codigo(0), Alocar(1, 1), Avisos]),
        ("os dois limites", vec![Processo, Job, Ligar(0), Associar(0, 0), Limitar(0, MEMORIA_DO_JOB | MEMORIA_DO_PROCESSO, 1, 1, 0, 0, 0), Alocar(0, 2), Avisos]),
        ("aninhados e memória", vec![Processo, Processo, Job, Job, Ligar(0), Ligar(1), Associar(0, 0), Associar(1, 0), Associar(1, 1), Avisos, mem(0, 1), mem(1, 2), Alocar(0, 2), Avisos, mem(0, 2), mem(1, 1), Alocar(1, 2), Avisos]),
        ("aninhados e memória dos jobs", vec![Processo, Processo, Job, Job, Ligar(0), Ligar(1), Associar(0, 0), Associar(1, 0), Associar(1, 1), Avisos, memj(0, 1), memj(1, 1), Alocar(0, 2), Avisos, memj(0, 1), memj(1, 2), Alocar(1, 3), Avisos]),
        ("aninhados e limites diferentes", vec![Processo, Processo, Job, Job, Ligar(0), Ligar(1), Associar(0, 0), Associar(1, 0), Associar(1, 1), Avisos, memj(0, 1), mem(1, 1), Alocar(0, 2), Avisos, mem(0, 1), memj(1, 1), Alocar(1, 2), Avisos]),
        ("valores ruins", vec![Job, mem(0, NADA), memj(0, NADA), tp(0, 0), tp(0, -5), tj(0, 0), tj(0, -5), ativos(0, 0)]),
    ]
    .into_iter()
    .map(|(n, v)| (n.to_owned(), v))
    // Todos os códigos perto dos que contam como falha.
    .chain([0x4001_0000u32, 0x8000_0000, 0xc000_0000].into_iter().flat_map(|base| {
        let v: Vec<u32> = match base {
            0xc000_0000 => (0..0x140).filter(|c| matches!(c, 4..=8 | 0x17 | 0x1c..=0x1e | 0x24..=0x27 | 0x44 | 0x8b..=0x97 | 0xfc..=0xfe | 0x12d | 0x135 | 0x139..=0x13b)).collect(),
            _ => (0..7).collect(),
        };
        v.chunks(8).map(|c| {
            let mut ops = vec![Job, Ligar(0)];
            for (i, c) in c.iter().enumerate() {
                ops.extend([Processo, Associar(0, i), Terminar(i, base + c)]);
            }
            ops.push(Avisos);
            (format!("códigos a partir de {:#x}", base + c[0]), ops)
        }).collect::<Vec<_>>()
    }))
    .collect()
}

/// Sequência sem limites de tempo, que são lentos.
fn sortear(semente: u64) -> Vec<Op> {
    let mut s = Sorte(semente);
    let mut v = vec![Processo, Processo, Processo, Job, Job, Job, Ligar(0), Ligar(1), Ligar(2)];
    for _ in 0..25 {
        let (j, p) = (s.ate(3), s.ate(3));
        v.push(match s.ate(20) {
            0..=4 => Associar(j, p),
            5..=9 => Alocar(p, 1 + s.ate(3) as u64),
            10 | 11 => Soltar(p),
            12..=15 => {
                let bits = [MEMORIA_DO_PROCESSO, MEMORIA_DO_JOB, MEMORIA_DO_PROCESSO | MEMORIA_DO_JOB, ATIVOS, 0][s.ate(5)];
                Limitar(j, bits, s.ate(4) as i64, s.ate(5) as i64, 0, 0, s.ate(3) as u32)
            }
            16 if s.ate(3) == 0 => Sair(p, s.ate(3) as u32),
            17 if s.ate(3) == 0 => TerminarJob(j, 9),
            18 => Contas(j),
            _ => Avisos,
        });
    }
    v.extend([Avisos, Contas(0), Contas(1), Contas(2)]);
    v
}

/// Uma sequência nos dois lados. Devolve o que saiu diferente, com o caminho até lá.
fn comparar(nome: &str, ops: &[Op]) -> Option<String> {
    let (mut w, mut n) = (Windows::novo(), Nosso::novo());
    let mut passos = String::new();
    for op in ops {
        let deles = w.fazer(op);
        // O fim de um processo leva um instante; e quem acabou de responder ainda está rodando, e
        // morreria se um limite novo não lhe deixasse nem a pilha.
        if matches!(op, Processo | Alocar(..) | Soltar(_) | Sair(..) | Quebrar(_) | Terminar(..) | TerminarJob(..) | FecharJob(_) | Gastar(..)) {
            std::thread::sleep(Duration::from_millis(100));
        }
        let nosso = n.fazer(op);
        passos += &format!("  {op:?} -> {deles:?}\n");
        if deles != nosso {
            return Some(format!("DIFERENÇA em {nome}:\n{passos}  nosso: {nosso:?}\n"));
        }
    }
    None
}

/// Compara os roteiros e `total` sequências, algumas ao mesmo tempo: cada uma tem os próprios
/// processos, jobs e porta.
pub fn rodar(total: u64, semente: u64, filtro: Option<&str>) -> bool {
    let mut v = roteiros();
    v.retain(|(n, _)| filtro.is_none_or(|f| n.contains(f)));
    let quantos = v.len();
    v.extend((0..total).map(|i| (format!("sorteio {i}"), sortear(semente * 100_000 + i))));
    let (proximo, diferentes) = (AtomicUsize::new(0), AtomicUsize::new(0));
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                while let Some((nome, ops)) = v.get(proximo.fetch_add(1, Relaxed)) {
                    if let Some(d) = comparar(nome, ops) {
                        diferentes.fetch_add(1, Relaxed);
                        print!("{d}");
                    }
                }
            });
        }
    });
    println!("{quantos} roteiros e {total} sorteios, {} diferentes", diferentes.load(Relaxed));
    diferentes.into_inner() == 0
}
