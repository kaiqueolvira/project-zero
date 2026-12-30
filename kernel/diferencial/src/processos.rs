//! Compara processos, códigos de saída, prioridades e jobs, com processos de verdade, que só
//! esperam pedidos para criar outros.

use crate::operacoes::Sorte;
use basculante_comum::acessos::TUDO;
use basculante_comum::estado::*;
use basculante_comum::prioridade::Classe;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

type H = *mut c_void;
type Resultado = Result<u64, u32>;

/// Processos e jobs são posições em listas separadas, na ordem de criação.
#[derive(Debug, Clone)]
enum Op {
    Processo { pai: Option<usize>, sair: bool },
    Job(u8),
    AbrirJob(u8),
    Associar(usize, usize),
    TerminarJob(usize, u32),
    Limitar(usize, Limites),
    Membro(usize, Option<usize>),
    Contas(usize),
    Lista(usize),
    FecharJob(usize),
    Terminar(usize, u32),
    Codigo(usize),
    CodigoThread(usize),
    Acabou(usize),
    MudarClasse(usize, Classe),
    LerClasse(usize),
    MudarNivel(usize, i32),
    LerNivel(usize),
    Base(usize),
    Pausa(u64),
}
use Op::*;

fn numero(c: Classe) -> u32 {
    match c {
        Classe::Ociosa => 0x40,
        Classe::Abaixo => 0x4000,
        Classe::Normal => 0x20,
        Classe::Acima => 0x8000,
        Classe::Alta => 0x80,
        Classe::TempoReal => 0x100,
    }
}

fn codigo(e: Erro) -> u32 {
    match e {
        Erro::HandleInvalido | Erro::TipoErrado => 6,
        Erro::Parametro => 87,
        Erro::NaoEncontrado => 2,
        Erro::Terminou => 5,
        Erro::Cota => 1816,
        e => panic!("erro inesperado: {e:?}"),
    }
}

struct Nosso {
    e: Estado,
    eu: Id,
    /// Processo, thread e os objetos deles, que os handles mantêm vivos.
    p: Vec<(Id, Id, Id, Id)>,
    j: Vec<u32>,
}

impl Nosso {
    fn novo() -> Self {
        let mut e = Estado::default();
        let (eu, _) = e.criar_processo(None).unwrap();
        e.criar_thread(eu, 0, false).unwrap();
        // Quem já roda dentro de um job (o de um terminal, por exemplo) é representado igual.
        if let Some(l) = job_de_fora() {
            let h = e.criar(eu, None, Tipo::Job(Default::default()), TUDO, false).unwrap().0;
            let j = e.objeto(eu, h).unwrap();
            e.mudar_limites(j, l).unwrap();
            e.associar(j, eu).unwrap();
        }
        Nosso { e, eu, p: Vec::new(), j: Vec::new() }
    }

    fn fazer(&mut self, op: &Op) -> Result<u64, Erro> {
        let (e, eu) = (&mut self.e, self.eu);
        let job = |e: &Estado, i: usize| e.objeto(eu, self.j[i]);
        let feito = |r: Result<(), Erro>| r.map(|_| 0);
        // Processo que não chegou a ser criado não tem handle.
        if let Associar(_, p) | Membro(p, _) | Terminar(p, _) | Acabou(p) | MudarClasse(p, _) | LerClasse(p) | MudarNivel(p, _) | LerNivel(p) = op {
            if self.p[*p].0 == 0 {
                return Err(Erro::HandleInvalido);
            }
        }
        match op {
            Processo { pai, sair } => {
                let criador = pai.map_or(eu, |i| self.p[i].0);
                let (p, h) = e.criar_processo(Some(eu))?;
                let r = e.herdar_job(p, criador, *sair);
                if let Err(x) = r {
                    e.encerrar_processo(p, 0);
                    self.p.push((0, 0, 0, 0));
                    return Err(x);
                }
                let o = e.objeto(eu, h)?;
                let classe = e.classe(e.objeto_do_processo(criador).unwrap())?.do_filho();
                e.mudar_classe(o, classe)?;
                let (t, _) = e.criar_thread(p, 0, false)?;
                let ht = e.abrir_thread(eu, t)?;
                self.p.push((p, t, o, e.objeto(eu, ht)?));
                Ok(0)
            }
            Job(n) => {
                let r = e.criar(eu, (*n > 0).then(|| format!("j{n}")), Tipo::Job(Default::default()), TUDO, false);
                self.j.push(r.map_or(0, |r| r.0));
                r.map(|_| 0)
            }
            AbrirJob(n) => {
                let r = e.abrir_nome(eu, &format!("j{n}"), &Tipo::Job(Default::default()), TUDO, false);
                self.j.push(r.unwrap_or(0));
                r.map(|_| 0)
            }
            Associar(j, p) => { let j = job(e, *j)?; feito(e.associar(j, self.p[*p].0)) }
            TerminarJob(j, c) => { let j = job(e, *j)?; feito(e.terminar_job(j, *c)) }
            Limitar(j, l) => { let j = job(e, *j)?; feito(e.mudar_limites(j, *l)) }
            Membro(p, j) => {
                let j = j.map(|j| job(e, j)).transpose()?;
                Ok(e.no_job(self.p[*p].0, j).into())
            }
            Contas(j) => {
                let j = e.job(job(e, *j)?)?;
                Ok(u64::from(j.total) << 32 | u64::from(j.ativos) << 16 | u64::from(j.terminados))
            }
            Lista(j) => {
                let l = e.processos_do_job(job(e, *j)?);
                Ok((0..self.p.len()).filter(|i| l.contains(&self.p[*i].0)).map(|i| 1 << i).sum())
            }
            FecharJob(j) => {
                let h = std::mem::take(&mut self.j[*j]);
                feito(e.fechar(eu, h))
            }
            Terminar(p, c) => {
                if e.objeto_do_processo(self.p[*p].0).is_none() {
                    return Err(Erro::Terminou);
                }
                e.encerrar_processo(self.p[*p].0, *c);
                Ok(0)
            }
            Codigo(p) => match e.tipo(self.p[*p].2) {
                Some(Tipo::Processo { codigo, .. }) => Ok(codigo.unwrap_or(259).into()),
                _ => Err(Erro::HandleInvalido),
            },
            CodigoThread(p) => match e.tipo(self.p[*p].3) {
                Some(Tipo::Thread { codigo, .. }) => Ok(codigo.unwrap_or(259).into()),
                _ => Err(Erro::HandleInvalido),
            },
            Acabou(p) => Ok(e.objeto_do_processo(self.p[*p].0).is_none().into()),
            MudarClasse(p, c) => feito(e.mudar_classe(self.p[*p].2, *c)),
            LerClasse(p) => e.classe(self.p[*p].2).map(|c| numero(c).into()),
            MudarNivel(p, n) => feito(e.mudar_nivel(self.p[*p].3, *n)),
            LerNivel(p) => e.nivel(self.p[*p].3).map(|n| n as u32 as u64),
            Pausa(_) => Ok(0),
            Base(p) => Ok(e.prioridade(self.p[*p].1).unwrap_or(0).into()),
        }
    }
}

#[repr(C)]
#[derive(Default)]
struct InfoLimites {
    tempo: [i64; 2],
    opcoes: u32,
    memoria: [usize; 2],
    ativos: u32,
    afinidade: usize,
    classe: u32,
    escala: u32,
    es: [u64; 6],
    memorias: [usize; 4],
}
#[repr(C)]
#[derive(Default)]
struct InfoContas {
    tempos: [i64; 4],
    falhas: u32,
    total: u32,
    ativos: u32,
    terminados: u32,
}
#[repr(C)]
struct InfoLista {
    #[allow(dead_code)]
    associados: u32,
    na_lista: u32,
    ids: [usize; 64],
}
#[repr(C)]
struct InfoInicio {
    tamanho: u32,
    a: [*mut u16; 3],
    b: [u32; 8],
    c: [u16; 2],
    d: *mut u8,
    e: [H; 3],
    atributos: *mut c_void,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct InfoProcesso {
    p: H,
    t: H,
    pid: u32,
    tid: u32,
}
#[repr(C)]
#[derive(Default)]
struct InfoThread {
    tamanho: u32,
    uso: u32,
    tid: u32,
    pid: u32,
    base: i32,
    delta: i32,
    opcoes: u32,
}

#[allow(clashing_extern_declarations)]
#[link(name = "kernel32")]
extern "system" {
    fn CreateProcessW(app: *const u16, linha: *mut u16, a: *const c_void, b: *const c_void, herda: i32, opcoes: u32, amb: *const c_void, dir: *const u16, i: *const InfoInicio, r: *mut InfoProcesso) -> i32;
    fn OpenProcess(acesso: u32, herda: i32, pid: u32) -> H;
    fn OpenThread(acesso: u32, herda: i32, tid: u32) -> H;
    fn CreateEventW(a: *const c_void, manual: i32, sinal: i32, nome: *const u16) -> H;
    fn OpenEventW(acesso: u32, herda: i32, nome: *const u16) -> H;
    fn SetEvent(h: H) -> i32;
    fn WaitForMultipleObjects(n: u32, h: *const H, todos: i32, ms: u32) -> u32;
    fn CreateFileMappingW(f: H, a: *const c_void, p: u32, alto: u32, baixo: u32, nome: *const u16) -> H;
    fn OpenFileMappingW(acesso: u32, herda: i32, nome: *const u16) -> H;
    fn MapViewOfFile(h: H, acesso: u32, alto: u32, baixo: u32, n: usize) -> *mut c_void;
    fn UnmapViewOfFile(p: *const c_void) -> i32;
    fn CreateJobObjectW(a: *const c_void, nome: *const u16) -> H;
    fn OpenJobObjectW(acesso: u32, herda: i32, nome: *const u16) -> H;
    fn AssignProcessToJobObject(j: H, p: H) -> i32;
    fn TerminateJobObject(j: H, c: u32) -> i32;
    fn SetInformationJobObject(j: H, classe: i32, x: *const c_void, n: u32) -> i32;
    fn QueryInformationJobObject(j: H, classe: i32, x: *mut c_void, n: u32, r: *mut u32) -> i32;
    fn IsProcessInJob(p: H, j: H, r: *mut i32) -> i32;
    fn CloseHandle(h: H) -> i32;
    fn TerminateProcess(p: H, c: u32) -> i32;
    fn GetExitCodeProcess(p: H, c: *mut u32) -> i32;
    fn GetExitCodeThread(p: H, c: *mut u32) -> i32;
    fn WaitForSingleObject(h: H, ms: u32) -> u32;
    fn SetPriorityClass(p: H, c: u32) -> i32;
    fn GetPriorityClass(p: H) -> u32;
    fn SetThreadPriority(t: H, n: i32) -> i32;
    fn GetThreadPriority(t: H) -> i32;
    fn CreateToolhelp32Snapshot(o: u32, p: u32) -> H;
    fn Thread32First(h: H, i: *mut InfoThread) -> i32;
    fn Thread32Next(h: H, i: *mut InfoThread) -> i32;
    fn GetCurrentProcess() -> H;
    fn GetLastError() -> u32;
}

/// Limites do job em que este próprio programa está.
fn job_de_fora() -> Option<Limites> {
    // SAFETY: consultas sobre este processo, com estruturas nossas.
    unsafe {
        let mut dentro = 0;
        IsProcessInJob(GetCurrentProcess(), null_mut(), &mut dentro);
        let mut i = InfoLimites::default();
        (dentro != 0).then(|| {
            QueryInformationJobObject(null_mut(), 9, (&raw mut i).cast(), size_of::<InfoLimites>() as u32, null_mut());
            Limites {
                ativos: None,
                matar_ao_fechar: i.opcoes & 1 << 13 != 0,
                pode_sair: i.opcoes & 1 << 11 != 0,
                sempre_sai: i.opcoes & 1 << 12 != 0,
                ..Default::default()
            }
        })
    }
}

/// Eventos e memória com que um processo de teste recebe pedidos para criar filhos.
struct Conversa {
    vai: H,
    volta: H,
    memoria: H,
    dados: *mut u32,
}

impl Conversa {
    fn nomes(pid: u32) -> [Vec<u16>; 3] {
        ["memoria", "volta", "vai"].map(|n| largo(&format!("Local\\basculante-agente-{pid}-{n}")))
    }

    fn criar(pid: u32) -> Self {
        let [m, volta, vai] = Self::nomes(pid);
        // SAFETY: nomes terminados em zero; a memória tem 4096 bytes.
        unsafe {
            let memoria = CreateFileMappingW(usize::MAX as H, null(), 4, 0, 4096, m.as_ptr());
            let dados = MapViewOfFile(memoria, 6, 0, 0, 0).cast();
            let volta = CreateEventW(null(), 0, 0, volta.as_ptr());
            // O último a existir diz que o resto está pronto.
            Conversa { memoria, dados, volta, vai: CreateEventW(null(), 0, 0, vai.as_ptr()) }
        }
    }

    fn abrir(pid: u32) -> Self {
        let [m, volta, vai] = Self::nomes(pid);
        let fim = Instant::now() + Duration::from_secs(20);
        // SAFETY: como em `criar`.
        unsafe {
            loop {
                let vai = OpenEventW(0x1f_0003, 0, vai.as_ptr());
                if !vai.is_null() {
                    let memoria = OpenFileMappingW(6, 0, m.as_ptr());
                    let dados = MapViewOfFile(memoria, 6, 0, 0, 0).cast();
                    return Conversa { vai, memoria, dados, volta: OpenEventW(0x1f_0003, 0, volta.as_ptr()) };
                }
                assert!(Instant::now() < fim, "o agente não nasceu");
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }
}

impl Drop for Conversa {
    fn drop(&mut self) {
        // SAFETY: tudo foi aberto por esta conversa.
        unsafe {
            UnmapViewOfFile(self.dados.cast());
            CloseHandle(self.vai);
            CloseHandle(self.volta);
            CloseHandle(self.memoria);
        }
    }
}

/// Erro, processo e thread.
fn criar_agente(programa: &[u16], mestre: u32, sair: bool) -> (u32, u32, u32) {
    let mut linha = largo(&format!("agente {mestre} agente"));
    // SAFETY: as estruturas seguem a documentação e vivem até o fim da chamada.
    unsafe {
        let mut i: InfoInicio = std::mem::zeroed();
        i.tamanho = size_of::<InfoInicio>() as u32 - 8;
        // Sem console, que criaria outro processo no job; talvez pedindo para sair do job.
        let opcoes = 0x8 | if sair { 0x0100_0000 } else { 0 };
        let mut r: InfoProcesso = std::mem::zeroed();
        let ok = CreateProcessW(programa.as_ptr(), linha.as_mut_ptr(), null(), null(), 0, opcoes, null(), null(), &i, &mut r);
        if ok == 0 {
            return (GetLastError(), 0, 0);
        }
        CloseHandle(r.p);
        CloseHandle(r.t);
        (0, r.pid, r.tid)
    }
}

/// Processo de teste: cria filhos a pedido e acaba junto com o programa principal.
pub fn agente(mestre: u32) {
    let programa = largo(std::env::current_exe().unwrap().to_str().unwrap());
    // SAFETY: os handles são deste processo; os dados têm mais de três posições.
    unsafe {
        let dono = OpenProcess(0x10_0000, 0, mestre);
        let c = Conversa::criar(std::process::id());
        while !dono.is_null() && WaitForMultipleObjects(2, [dono, c.vai].as_ptr(), 0, u32::MAX) == 1 {
            let (e, pid, tid) = criar_agente(&programa, mestre, *c.dados != 0);
            *c.dados = e;
            *c.dados.add(1) = pid;
            *c.dados.add(2) = tid;
            SetEvent(c.volta);
        }
    }
}

struct Windows {
    p: Vec<InfoProcesso>,
    j: Vec<H>,
    prefixo: String,
    programa: Vec<u16>,
}

fn largo(t: &str) -> Vec<u16> {
    t.encode_utf16().chain([0]).collect()
}
fn erro() -> u32 {
    // SAFETY: só lê o último erro.
    unsafe { GetLastError() }
}
fn sim(v: i32) -> Resultado {
    if v != 0 { Ok(0) } else { Err(erro()) }
}

impl Windows {
    fn novo(i: u64) -> Self {
        let programa = std::env::current_exe().unwrap();
        Windows {
            p: Vec::new(),
            j: Vec::new(),
            prefixo: format!("Local\\basculante-job-{}-{i}-", std::process::id()),
            programa: largo(programa.to_str().unwrap()),
        }
    }

    fn criar(&mut self, pai: Option<usize>, sair: bool) -> Resultado {
        let (e, pid, tid) = match pai {
            None => criar_agente(&self.programa, std::process::id(), sair),
            // SAFETY: a conversa com o agente pai existe enquanto ele vive.
            Some(i) => unsafe {
                let c = Conversa::abrir(self.p[i].pid);
                *c.dados = sair.into();
                SetEvent(c.vai);
                assert_eq!(WaitForSingleObject(c.volta, 60_000), 0, "o agente não respondeu");
                (*c.dados, *c.dados.add(1), *c.dados.add(2))
            },
        };
        let mut r = InfoProcesso { p: null_mut(), t: null_mut(), pid, tid };
        if e == 0 {
            // SAFETY: abre o processo que acabou de ser criado; ele espera por nós.
            unsafe {
                r.p = OpenProcess(0x1f_ffff, 0, pid);
                r.t = OpenThread(0x1f_ffff, 0, tid);
                assert!(!r.p.is_null() && !r.t.is_null());
            }
            // Espera nascer por inteiro.
            Conversa::abrir(pid);
        }
        self.p.push(r);
        if e == 0 { Ok(0) } else { Err(e) }
    }

    fn fazer(&mut self, op: &Op) -> Resultado {
        // SAFETY: handles podem ser inválidos, e o Windows recusa; as estruturas são nossas.
        unsafe {
            let nome = |n: u8| largo(&format!("{}{n}", self.prefixo));
            match op {
                Processo { pai, sair } => self.criar(*pai, *sair),
                Job(n) => {
                    let n = (*n > 0).then(|| nome(*n));
                    let h = CreateJobObjectW(null(), n.as_ref().map_or(null(), |n| n.as_ptr()));
                    let r = sim((!h.is_null()).into());
                    self.j.push(h);
                    r
                }
                AbrirJob(n) => {
                    let h = OpenJobObjectW(0x1f_001f, 0, nome(*n).as_ptr());
                    let r = sim((!h.is_null()).into());
                    self.j.push(h);
                    r
                }
                Associar(j, p) => sim(AssignProcessToJobObject(self.j[*j], self.p[*p].p)),
                TerminarJob(j, c) => sim(TerminateJobObject(self.j[*j], *c)),
                Limitar(j, l) => {
                    let mut i = InfoLimites::default();
                    if let Some(n) = l.ativos {
                        i.opcoes |= 8;
                        i.ativos = n;
                    }
                    i.opcoes |= u32::from(l.matar_ao_fechar) << 13 | u32::from(l.pode_sair) << 11 | u32::from(l.sempre_sai) << 12;
                    sim(SetInformationJobObject(self.j[*j], 9, (&raw const i).cast(), size_of::<InfoLimites>() as u32))
                }
                Membro(p, j) => {
                    let mut r = 0;
                    let h = j.map_or(null_mut(), |j| self.j[j]);
                    if j.is_some() && h.is_null() {
                        return Err(6);
                    }
                    sim(IsProcessInJob(self.p[*p].p, h, &mut r)).map(|_| r as u64)
                }
                Contas(j) => {
                    if self.j[*j].is_null() {
                        return Err(6);
                    }
                    let mut i = InfoContas::default();
                    sim(QueryInformationJobObject(self.j[*j], 1, (&raw mut i).cast(), size_of::<InfoContas>() as u32, null_mut()))
                        .map(|_| u64::from(i.total) << 32 | u64::from(i.ativos) << 16 | u64::from(i.terminados))
                }
                Lista(j) => {
                    if self.j[*j].is_null() {
                        return Err(6);
                    }
                    let mut i = InfoLista { associados: 0, na_lista: 0, ids: [0; 64] };
                    sim(QueryInformationJobObject(self.j[*j], 3, (&raw mut i).cast(), size_of::<InfoLista>() as u32, null_mut()))
                        .map(|_| (0..self.p.len()).filter(|x| i.ids[..i.na_lista as usize].contains(&(self.p[*x].pid as usize))).map(|x| 1 << x).sum())
                }
                FecharJob(j) => sim(CloseHandle(std::mem::replace(&mut self.j[*j], null_mut()))),
                Terminar(p, c) => sim(TerminateProcess(self.p[*p].p, *c)),
                Codigo(p) => { let mut c = 0; sim(GetExitCodeProcess(self.p[*p].p, &mut c)).map(|_| c.into()) }
                CodigoThread(p) => { let mut c = 0; sim(GetExitCodeThread(self.p[*p].t, &mut c)).map(|_| c.into()) }
                Acabou(p) if self.p[*p].p.is_null() => Err(6),
                Acabou(p) => Ok((WaitForSingleObject(self.p[*p].p, 0) == 0).into()),
                MudarClasse(p, c) => sim(SetPriorityClass(self.p[*p].p, numero(*c))),
                LerClasse(p) => {
                    let c = GetPriorityClass(self.p[*p].p);
                    sim(c as i32).map(|_| c.into())
                }
                MudarNivel(p, n) => sim(SetThreadPriority(self.p[*p].t, *n)),
                LerNivel(p) => {
                    let n = GetThreadPriority(self.p[*p].t);
                    if n == i32::MAX { Err(erro()) } else { Ok(n as u32 as u64) }
                }
                Pausa(ms) => {
                    std::thread::sleep(Duration::from_millis(*ms));
                    Ok(0)
                }
                Base(p) => {
                    let h = CreateToolhelp32Snapshot(4, 0);
                    let mut i = InfoThread { tamanho: size_of::<InfoThread>() as u32, ..Default::default() };
                    let mut achou = 0;
                    let mut mais = Thread32First(h, &mut i);
                    while mais != 0 {
                        if i.tid == self.p[*p].tid && i.pid == self.p[*p].pid {
                            achou = i.base as u64;
                        }
                        mais = Thread32Next(h, &mut i);
                    }
                    CloseHandle(h);
                    Ok(achou)
                }
            }
        }
    }
}

impl Drop for Windows {
    fn drop(&mut self) {
        // SAFETY: só encerra os processos criados aqui.
        unsafe {
            for p in self.p.iter().filter(|p| !p.p.is_null()) {
                TerminateProcess(p.p, 0);
                CloseHandle(p.p);
                CloseHandle(p.t);
            }
            self.j.iter().filter(|h| !h.is_null()).for_each(|h| _ = CloseHandle(*h));
        }
    }
}

fn consulta(op: &Op) -> bool {
    matches!(op, Membro(..) | Contas(_) | Lista(_) | Codigo(_) | CodigoThread(_) | Acabou(_) | LerClasse(_) | LerNivel(_) | Base(_))
}

fn comparar(nome: &str, i: u64, ops: &[Op], passos: &mut Vec<(Op, Resultado)>) -> bool {
    let (mut n, mut w) = (Nosso::novo(), Windows::novo(i));
    let mut historia = String::new();
    for op in ops {
        // Processo morto não cria filhos.
        let op = &match op {
            Processo { pai: Some(i), sair } if n.e.objeto_do_processo(n.p[*i].0).is_none() => {
                Processo { pai: None, sair: *sair }
            }
            _ => op.clone(),
        };
        let nosso = n.fazer(op).map_err(codigo);
        let mut deles = w.fazer(op);
        // Enquanto os processos terminam de sair, o Windows recusa novos no job. Aqui o fim é
        // imediato, então vale o estado depois disso.
        if matches!(op, TerminarJob(..) | Terminar(..) | FecharJob(_)) && nosso.is_ok() {
            std::thread::sleep(Duration::from_millis(500));
        }
        // O fim de um processo leva um instante; só consultas podem ser repetidas.
        let fim = Instant::now() + Duration::from_secs(5);
        while consulta(op) && nosso != deles && Instant::now() < fim {
            std::thread::sleep(Duration::from_millis(5));
            deles = w.fazer(op);
        }
        if !consulta(op) || nosso != deles {
            historia += &format!("  {op:?} -> {nosso:x?}\n");
        }
        if std::env::var_os("MOSTRAR").is_some() {
            println!("{nome}: {op:?} -> Windows {deles:x?}{}", if nosso == deles { "" } else { " <<<" });
            continue;
        }
        if nosso != deles {
            println!("DIFERENÇA em {nome}\n{historia}  Windows: {deles:x?}");
            return false;
        }
        passos.push((op.clone(), deles));
    }
    true
}

fn roteiros() -> Vec<(&'static str, Vec<Op>)> {
    let p = || Processo { pai: None, sair: false };
    let filho = |i| Processo { pai: Some(i), sair: false };
    let l = Limites::default();
    let tudo = |j: usize| [Contas(j), Lista(j)];
    let mut prioridades = vec![p()];
    for c in [Classe::Ociosa, Classe::Abaixo, Classe::Normal, Classe::Acima, Classe::Alta] {
        prioridades.extend([MudarClasse(0, c), LerClasse(0)]);
        for n in [-99, -20, -17, -16, -15, -14, -7, -3, -2, -1, 0, 1, 2, 3, 6, 14, 15, 16, 17, 20, 99] {
            prioridades.extend([MudarNivel(0, n), LerNivel(0)]);
            // Ver a prioridade base é lento, porque lista todas as threads do computador.
            if matches!(n, -15 | -2 | 0 | 2 | 15) {
                prioridades.push(Base(0));
            }
        }
        prioridades.extend([filho(0), LerClasse(prioridades.iter().filter(|o| matches!(o, Processo { .. })).count())]);
    }
    vec![
        ("códigos", vec![p(), Codigo(0), CodigoThread(0), Acabou(0), Terminar(0, 9), Codigo(0), CodigoThread(0), Acabou(0), Terminar(0, 8), Codigo(0), LerClasse(0), LerNivel(0), MudarClasse(0, Classe::Alta), LerClasse(0), MudarNivel(0, 1), LerNivel(0), MudarNivel(0, 5), CodigoThread(0)]),
        ("job simples", [vec![p(), p(), Job(0), Membro(0, None), Associar(0, 0), Membro(0, Some(0)), Membro(0, None), Membro(1, Some(0))], tudo(0).into(), vec![Associar(0, 0), filho(0), Membro(2, Some(0)), Terminar(0, 3)], tudo(0).into(), vec![Associar(0, 0), TerminarJob(0, 5)], tudo(0).into(), vec![Codigo(0), Codigo(1), Codigo(2), TerminarJob(0, 6), Associar(0, 1), Contas(0)]].concat()),
        ("job que esvaziou", vec![p(), p(), Job(0), Associar(0, 0), Terminar(0, 1), Contas(0), Associar(0, 1), Contas(0)]),
        ("job terminado", vec![p(), p(), Job(0), Associar(0, 0), TerminarJob(0, 1), Contas(0), Associar(0, 1), Contas(0), Limitar(0, Limites { ativos: Some(4), ..l })]),
        ("terminado e pausa", vec![p(), p(), Job(0), Associar(0, 0), TerminarJob(0, 1), Associar(0, 1), Pausa(500), Associar(0, 1), Pausa(2000), Associar(0, 1)]),
        ("terminado e fechar outro handle", vec![p(), p(), Job(1), Job(1), Associar(0, 0), TerminarJob(0, 1), Associar(0, 1), FecharJob(1), Associar(0, 1)]),
        ("terminado e outra morte", vec![p(), p(), p(), Job(0), Associar(0, 0), TerminarJob(0, 1), Associar(0, 1), Terminar(2, 1), Associar(0, 1)]),
        ("terminado e limites", vec![p(), p(), Job(0), Associar(0, 0), TerminarJob(0, 1), Associar(0, 1), Limitar(0, l), Associar(0, 1)]),
        ("sair sem poder", vec![Processo { pai: None, sair: true }, p(), Processo { pai: Some(1), sair: true }]),
        ("limite de ativos", vec![p(), p(), Job(0), Limitar(0, Limites { ativos: Some(1), ..l }), Associar(0, 0), Associar(0, 1), Codigo(1), Contas(0), filho(0), Contas(0), Terminar(0, 0), Contas(0), p(), Associar(0, 3), Codigo(3), Contas(0)]),
        ("limite abaixo do atual", vec![p(), p(), Job(0), Associar(0, 0), Associar(0, 1), Limitar(0, Limites { ativos: Some(1), ..l }), Contas(0), Codigo(0), Codigo(1), Limitar(0, Limites { ativos: Some(0), ..l }), Contas(0)]),
        ("recusado pelo limite", vec![p(), p(), Job(0), Job(0), Associar(1, 0), Limitar(0, Limites { ativos: Some(0), ..l }), Associar(0, 1), Associar(0, 0), Contas(0), Limitar(0, l), Associar(0, 0), Membro(0, Some(0)), Contas(0), Contas(1)]),
        ("limite e incompatível", vec![p(), p(), p(), Job(0), Job(0), Associar(1, 0), Associar(0, 1), Associar(0, 0), Limitar(0, Limites { ativos: Some(1), ..l }), Associar(0, 0), Associar(0, 2), Contas(0), Terminar(1, 0), Associar(0, 0)]),
        ("recusado sem pai", vec![p(), Job(0), Job(0), Associar(1, 0), Limitar(0, Limites { ativos: Some(0), ..l }), Associar(0, 0), Limitar(0, l), Associar(0, 0), Contas(0)]),
        ("fechar encerra", vec![p(), Job(0), Limitar(0, Limites { matar_ao_fechar: true, ..l }), Associar(0, 0), FecharJob(0), Codigo(0), Acabou(0)]),
        ("fechar não encerra", vec![p(), Job(1), Associar(0, 0), FecharJob(0), Codigo(0), AbrirJob(1), Membro(0, None), Job(1), Contas(2)]),
        ("sair do job", vec![p(), Job(0), Associar(0, 0), Processo { pai: Some(0), sair: true }, Limitar(0, Limites { pode_sair: true, ..l }), Processo { pai: Some(0), sair: true }, Membro(2, Some(0)), filho(0), Membro(3, Some(0)), Limitar(0, Limites { sempre_sai: true, ..l }), filho(0), Membro(4, Some(0)), Contas(0)]),
        ("aninhados", vec![p(), p(), Job(0), Job(0), Associar(0, 0), Associar(1, 0), Membro(0, Some(0)), Membro(0, Some(1)), Contas(0), Contas(1), Associar(1, 1), Contas(0), Contas(1), Associar(0, 1), Contas(0), Associar(1, 1), Contas(1), filho(0), Contas(0), Contas(1), TerminarJob(1, 4), Contas(0), Contas(1), Codigo(0), Codigo(1)]),
        ("aninhado com processos", vec![p(), p(), Job(0), Job(0), Associar(0, 0), Associar(1, 1), Associar(1, 0), Associar(0, 1), Contas(0), Contas(1)]),
        ("aninhado terminar o de fora", vec![p(), p(), Job(0), Job(0), Associar(0, 0), Associar(1, 0), Associar(0, 1), TerminarJob(0, 7), Codigo(0), Codigo(1), Contas(0), Contas(1)]),
        ("três níveis e limite no de fora", vec![p(), p(), Job(0), Job(0), Job(0), Associar(0, 0), Associar(1, 0), Associar(2, 0), Limitar(0, Limites { ativos: Some(1), ..l }), filho(0), Contas(0), Contas(1), Contas(2)]),
        ("aninhado e sair", vec![p(), Job(0), Job(0), Associar(0, 0), Associar(1, 0), Limitar(1, Limites { pode_sair: true, ..l }), Processo { pai: Some(0), sair: true }, Limitar(0, Limites { pode_sair: true, ..l }), Processo { pai: Some(0), sair: true }, Membro(2, None), Limitar(0, l), Limitar(1, Limites { sempre_sai: true, ..l }), filho(0), Membro(3, Some(0)), Membro(3, Some(1))]),
        ("fechar encerra com aninhado", vec![p(), Job(0), Job(0), Limitar(0, Limites { matar_ao_fechar: true, ..l }), Associar(0, 0), Associar(1, 0), FecharJob(0), Codigo(0), Contas(1)]),
        ("job vazio terminado", vec![Job(0), TerminarJob(0, 1), Contas(0), p(), Associar(0, 0), Contas(0)]),
        ("prioridades", prioridades),
    ]
}

fn sortear(semente: u64) -> Vec<Op> {
    let mut s = Sorte(semente);
    let mut ops = vec![Processo { pai: None, sair: false }, Processo { pai: None, sair: false }, Job(0), Job(0)];
    let (mut p, mut j) = (2, 2);
    for _ in 0..30 {
        let (a, b) = (s.ate(p), s.ate(j));
        let op = match s.ate(24) {
            0 if p < 12 => Processo { pai: None, sair: false },
            1 | 2 if p < 12 => Processo { pai: Some(a), sair: s.ate(4) == 0 },
            3 => Job(s.ate(3) as u8),
            4 => AbrirJob(1 + s.ate(2) as u8),
            5..=11 => Associar(b, a),
            12 => TerminarJob(b, s.ate(9) as u32),
            13 | 14 => Limitar(b, Limites { ativos: s.moeda().then(|| s.ate(4) as u32), matar_ao_fechar: s.moeda(), pode_sair: s.moeda(), sempre_sai: s.ate(4) == 0, ..Default::default() }),
            15 => FecharJob(b),
            16 => Terminar(a, s.ate(9) as u32),
            17 => MudarClasse(a, Classe::TODAS[s.ate(5)]),
            18 => MudarNivel(a, s.ate(6) as i32 - 3),
            19 => Base(a),
            _ => LerNivel(a),
        };
        p += usize::from(matches!(op, Processo { .. }));
        j += usize::from(matches!(op, Job(_) | AbrirJob(_)));
        let mudou = matches!(op, Processo { .. } | Associar(..) | TerminarJob(..) | FecharJob(_) | Terminar(..) | Limitar(..));
        ops.push(op);
        if mudou {
            ops.extend((0..j).flat_map(|j| [Contas(j), Lista(j)]));
            ops.extend((0..p).map(Codigo));
        }
    }
    ops
}

fn em_bits(l: Limites) -> u64 {
    u64::from(l.ativos.unwrap_or(0))
        | u64::from(l.ativos.is_some()) << 32
        | u64::from(l.matar_ao_fechar) << 33
        | u64::from(l.pode_sair) << 34
        | u64::from(l.sempre_sai) << 35
}

/// Grava operações e respostas do Windows para o nosso kernel repetir. Começa com o job em que o
/// comparador já estava. Formato: `usuario/src/bin/familia.rs`.
pub fn gravar(arquivo: &str, total: u64, semente: u64) {
    let mut saida = Vec::new();
    let mut por = |v: u64| {
        let mut v = v;
        while v > 127 {
            saida.push(v as u8 | 128);
            v >>= 7;
        }
        saida.push(v as u8);
    };
    por(job_de_fora().map_or(0, |l| 1 << 40 | em_bits(l)));
    let sorteios = (0..total).map(|i| (format!("sorteio {i}"), sortear(semente * 1_000_003 + i)));
    let mut n = 0;
    for (i, (nome, ops)) in roteiros().into_iter().map(|(n, o)| (n.to_string(), o)).chain(sorteios).enumerate() {
        let mut passos = Vec::new();
        assert!(comparar(&nome, 2000 + i as u64, &ops, &mut passos), "sequência diferente do Windows");
        por(255);
        for (op, r) in passos {
            let x = |v: usize| v as u64;
            let talvez = |v: Option<usize>| v.map_or(0, |v| v as u64 + 1);
            let a = match op {
                Processo { pai, sair } => [0, talvez(pai), sair.into()],
                Job(n) => [1, n.into(), 0],
                AbrirJob(n) => [2, n.into(), 0],
                Associar(j, p) => [3, x(j), x(p)],
                TerminarJob(j, c) => [4, x(j), c.into()],
                Limitar(j, l) => [5, x(j), em_bits(l)],
                Membro(p, j) => [6, x(p), talvez(j)],
                Contas(j) => [7, x(j), 0],
                Lista(j) => [8, x(j), 0],
                FecharJob(j) => [9, x(j), 0],
                Terminar(p, c) => [10, x(p), c.into()],
                Codigo(p) => [11, x(p), 0],
                CodigoThread(p) => [12, x(p), 0],
                Acabou(p) => [13, x(p), 0],
                // A classe vai com o nosso número; o do Windows só aparece nas respostas.
                MudarClasse(p, c) => [14, x(p), c as u64],
                LerClasse(p) => [15, x(p), 0],
                MudarNivel(p, n) => [16, x(p), n as u32 as u64],
                LerNivel(p) => [17, x(p), 0],
                Base(p) => [18, x(p), 0],
                Pausa(_) => continue,
            };
            a.into_iter().for_each(&mut por);
            let r = match r {
                Ok(v) if matches!(op, LerClasse(_)) => {
                    [0, Classe::TODAS.into_iter().find(|c| u64::from(numero(*c)) == v).expect("classe") as u64]
                }
                Ok(v) => [0, v],
                Err(e) => [1, e.into()],
            };
            r.into_iter().for_each(&mut por);
            n += 1;
        }
    }
    std::fs::write(arquivo, &saida).expect("gravar o arquivo");
    println!("{n} operações gravadas em {arquivo} ({} bytes)", saida.len());
}

/// Roda só a parte `(n, m)`: uma em cada `m` sequências, a partir da `n`. Assim cada execução é curta.
pub fn rodar(total: u64, semente: u64, (n, m): (u64, u64)) -> bool {
    if let Some(l) = job_de_fora() {
        println!("aviso: este programa já está em um job, representado também no nosso lado: {l:?}");
    }
    let sorteios = (0..total).map(|i| (format!("sorteio {i}"), sortear(semente * 1_000_003 + i)));
    let todas = roteiros().into_iter().map(|(n, o)| (n.to_string(), o)).chain(sorteios);
    let (mut certas, mut diferentes) = (0, 0);
    for (i, (nome, ops)) in (0..).zip(todas).filter(|(i, _)| i % m == n) {
        let inicio = Instant::now();
        let mut passos = Vec::new();
        if comparar(&nome, i, &ops, &mut passos) {
            certas += 1;
        } else {
            diferentes += 1;
        }
        println!("{nome}: {} operações iguais em {:.1} s", passos.len(), inicio.elapsed().as_secs_f32());
        if diferentes >= 5 {
            break;
        }
    }
    println!("parte {n} de {m}: {certas} sequências iguais e {diferentes} diferentes");
    diferentes == 0 && certas > 0
}
