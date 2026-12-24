//! Compara reservar, efetivar, proteger, consultar e tocar em memória.

use crate::operacoes::Sorte;
use crate::programas::{programa, MAIOR, RUINS};
use basculante_comum::imagem::{Defeito, Imagem, Zeradas};
use basculante_comum::regioes::*;
use std::arch::{asm, global_asm};
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};

/// Área longe do que o Windows costuma usar, igual nos dois lados.
const AQUI: u64 = 0x2000_0000_0000;
const AREA: u64 = 0x40_0000;

#[derive(Debug, Clone, Copy)]
enum Op {
    /// Endereço relativo, tamanho, tipo e proteção.
    Alocar(u64, u64, u32, u32),
    Liberar(u64, u64, u32),
    Proteger(u64, u64, u32),
    Consultar(u64),
    Tocar(u64, Acesso),
    /// Proteção e tamanho; a seção fica no próximo lugar da lista.
    Criar(u32, u64),
    /// O mesmo, de um programa inventado: proteção, tamanho e número dele.
    CriarPrograma(u32, u64, u64),
    /// Seção, acesso, posição nela, tamanho e endereço.
    Mapear(usize, u32, u64, u64, u64),
    Desmapear(u64),
    /// Páginas gravadas: endereço, tamanho, quantas cabem na lista e se as devolvidas são esquecidas.
    Gravadas(u64, u64, u64, bool),
    Esquecer(u64, u64),
}
use Op::*;
type Resultado = Result<[u64; 7], u32>;

fn um(v: u64) -> [u64; 7] {
    [v, 0, 0, 0, 0, 0, 0]
}

/// Quantas páginas e um mapa delas, para caber em uma resposta.
fn mapa(l: &[u64]) -> [u64; 7] {
    assert!(l.is_sorted() && l.iter().all(|p| p % 0x1000 == 0));
    let mut r = um(l.len() as u64);
    l.iter().map(|p| (p - AQUI) / 0x1000).for_each(|i| r[1 + i as usize / 64] |= 1 << (i % 64));
    r
}

struct Nosso {
    m: Regioes,
    s: Vec<Option<Secao>>,
    /// Seção e posição das páginas que já existem.
    existem: std::collections::HashSet<(u32, u64)>,
    /// Páginas efetivadas das seções que só reservam.
    efetivadas: std::collections::HashMap<u32, std::collections::BTreeSet<u64>>,
    /// Programas em uso, pelo número do conteúdo.
    programas: std::collections::HashMap<u32, (Imagem, Zeradas)>,
}

/// Lugar que é zero em qualquer página dos programas inventados. Executado, só toca em `toque_dado`.
const SO_ZEROS: u64 = 0x30;

/// Diferença entre o número de um programa e o do conteúdo dele.
const PROGRAMA: u32 = 0x100_0000;

/// O que o kernel faz ao abrir um programa: a imagem e os lugares a acertar, se ela pode mudar.
fn abrir_programa(b: &[u8], so_dados: bool, com_gravador: bool) -> Result<(Imagem, Option<Vec<(u64, bool)>>), u32> {
    let erro = |d| -> u32 {
        match d {
            Defeito::Ruim => 193,
            Defeito::Fora => 998,
            Defeito::Leitura(()) => unreachable!(),
        }
    };
    let i = Imagem::ler(b.len() as u64, |de, p| {
        p.copy_from_slice(&b[de as usize..de as usize + p.len()]);
        Ok(())
    }).map_err(erro)?;
    if i.assinada && !so_dados {
        return Err(577);
    }
    if !i.movel {
        return Ok((i, None));
    }
    let Some((de, n)) = i.onde_relocar().map_err(erro)? else { return Ok((i, None)) };
    let m = montar(&i, b, com_gravador);
    let Some(lista) = m.get(de as usize..de as usize + n) else { return Err(998) };
    let l = i.acertos(lista).map_err(erro)?;
    Ok((i, l))
}

/// O conteúdo na memória, antes das relocações.
fn montar(i: &Imagem, b: &[u8], com_gravador: bool) -> Vec<u8> {
    let mut m = vec![0; i.tamanho as usize];
    for t in &i.trechos {
        let n = (t.bytes as usize).min(b.len().saturating_sub(t.arquivo as usize));
        m[t.de as usize..][..n].copy_from_slice(b.get(t.arquivo as usize..).map_or(&[], |b| &b[..n]));
    }
    i.apagar(0, &mut m, com_gravador);
    m
}

/// Se o arquivo do programa fica aberto também para gravar.
fn grava(qual: u64) -> bool {
    qual % 2 == 0
}

fn bytes_do_programa(n: u64, cheio: bool) -> Vec<u8> {
    let mut b = vec![0; MAIOR];
    let k = programa(n, cheio, &mut b);
    b.truncate(k);
    b
}

fn nosso(n: &mut Nosso, op: Op) -> Resultado {
    let m = &mut n.m;
    let mut primeira = false;
    let r = match op {
        Criar(p, t) => {
            let s = Secao::nova(p, t);
            if s.is_ok_and(|s| s.reserva) {
                n.efetivadas.insert(n.s.len() as u32, Default::default());
            }
            n.s.push(s.ok());
            s.map(|_| um(0))
        }
        CriarPrograma(p, t, qual) => {
            let r = Secao::de_programa(p).map_err(|_| 87).and_then(|mut s| {
                if !grava(qual) && p & (ESCRITA | EXECUCAO_ESCRITA) != 0 {
                    return Err(5);
                }
                let (i, acertos) = abrir_programa(&bytes_do_programa(qual, false), s.imagem == Some(true), grava(qual))?;
                let conteudo = PROGRAMA + qual as u32;
                if t > i.tamanho {
                    return Err(if n.programas.contains_key(&conteudo) { 8 } else { 14 });
                }
                (s.tamanho, s.dados) = (if t == 0 { i.tamanho } else { t }, conteudo);
                let z = Zeradas::novas(&i, grava(qual), &acertos.unwrap_or_default());
                n.programas.entry(s.dados).or_insert((i, z));
                Ok(s)
            });
            n.s.push(r.ok());
            return r.map(|_| um(0));
        }
        Mapear(s, a, de, t, e) if n.s.get(s).copied().flatten().is_some_and(|s| s.imagem.is_some()) => {
            let s = n.s[s].expect("conferida");
            s.visao(s.acesso(), a, de, t).and_then(|(p, t)| {
                let r = m.mapear(Some(AQUI + e), Visao { secao: s.dados, de }, t, p)?;
                m.e_imagem(r, &n.programas[&s.dados].0.trechos, s.imagem == Some(true));
                primeira = s.imagem == Some(false);
                Ok(um(r))
            })
        }
        Mapear(s, a, de, t, e) => n.s.get(s).copied().flatten().ok_or(Falha::HandleInvalido).and_then(|x| x.visao(x.acesso(), a, de, t)).and_then(|(p, t)| {
            let r = m.mapear(Some(AQUI + e), Visao { secao: s as u32, de }, t, p)?;
            if let Some(ja) = n.efetivadas.get(&(s as u32)) {
                m.so_reservar(r, ja);
            }
            Ok(um(r))
        }),
        Desmapear(e) => m.desmapear(AQUI + e).map(|(i, f, v)| {
            if let Some(q) = n.programas.get_mut(&v.secao) {
                q.1.saiu(0, i, f);
            }
            um(0)
        }),
        Gravadas(e, n, cabem, z) => m.gravadas(AQUI + e, n, cabem, z).map(|r| mapa(&r.0)),
        Esquecer(e, n) => m.esquecer_gravadas(AQUI + e, n).map(|_| um(0)),
        Alocar(e, tamanho, t, p) => m.alocar(Some(AQUI.wrapping_add(e)), tamanho, t, p).map(|x| {
            if let Some((secao, de, ate)) = m.trecho_da_secao(x.0, x.1 - x.0).filter(|_| t == EFETIVAR) {
                if let Some(ja) = n.efetivadas.get_mut(&secao) {
                    ja.extend((de..ate).step_by(0x1000));
                    m.efetivou(secao, de, ate);
                }
            }
            um(x.0)
        }),
        Liberar(e, n, t) => m.liberar(AQUI.wrapping_add(e), n, t).map(|_| um(0)),
        Proteger(e, t, p) => m.proteger(AQUI.wrapping_add(e), t, p).map(|x| {
            for e in (x.1..x.2).step_by(0x1000) {
                if let Some((i, v)) = m.compartilhada(e).and_then(|v| Some((n.programas.get_mut(&v.secao)?, v))) {
                    i.1.protegeu(v.de, 0, e, p);
                }
            }
            um(x.0.into())
        }),
        Consultar(e) => m.consultar(AQUI + e).map(|c| {
            let s = match c.situacao {
                Situacao::Livre => 0x1_0000,
                Situacao::Reservada => 0x2000,
                Situacao::Efetivada => 0x1000,
            };
            let tipo = if s == 0x1_0000 { 0 } else if c.imagem { 0x100_0000 } else if c.visao.is_some() { 0x4_0000 } else { 0x2_0000 };
            [c.inicio, c.reserva, c.protecao_reserva.into(), c.tamanho, s, c.protecao.into(), tipo]
        }),
        Tocar(e, a) => {
            let (s, existem, programas) = (&n.s, &mut n.existem, &mut n.programas);
            let visao = m.compartilhada(AQUI + e);
            let r = m.tocar(AQUI + e, a, |v| {
                if let Some(i) = programas.get(&v.secao) {
                    return i.1.ausente(v.de);
                }
                let grava = s[v.secao as usize].is_some_and(|s| s.gravavel());
                !grava && !existem.contains(&(v.secao, v.de))
            });
            let protecao = m.consultar(AQUI + e).map_or(0, |c| c.protecao);
            // A execução proibida também chega a trazer a página.
            let trouxe = r == Toque::Certo || (r == Toque::Violacao && a == Acesso::Executar && protecao > NADA);
            if let Some((i, v)) = visao.and_then(|v| Some((programas.get_mut(&v.secao)?, v))) {
                let pagina = (AQUI + e) / 0x1000 * 0x1000;
                if m.compartilhada(AQUI + e).is_none() {
                    i.1.deixou(v.de, 0, pagina);
                } else if trouxe {
                    i.1.usou(v.de, 0, pagina);
                }
            } else if trouxe {
                existem.extend(m.compartilhada(AQUI + e).map(|v| (v.secao, v.de)));
            }
            Ok(um(match r {
                Toque::Certo | Toque::Copia => 0,
                Toque::Violacao => 0xc000_0005,
                Toque::Guarda => 0x8000_0001,
            }))
        }
    };
    if let (true, Ok(r)) = (primeira, &r) {
        // O sistema lê o começo de uma visão de programa ao criá-la.
        _ = nosso(n, Tocar(r[0] - AQUI, Acesso::Ler));
    }
    r.map_err(|f| match f {
        Falha::Parametro => 87,
        Falha::NaoSuportado => 50,
        Falha::Ocupado => 170,
        Falha::Acesso => 5,
        Falha::Alinhamento => 1132,
        Falha::HandleInvalido => 6,
        Falha::Endereco => 487,
        Falha::Mapeado => 1224,
    })
}

#[repr(C)]
#[derive(Default)]
pub struct Info {
    pub inicio: u64,
    pub reserva: u64,
    protecao_reserva: u32,
    particao: u32,
    pub tamanho: u64,
    pub situacao: u32,
    pub protecao: u32,
    tipo: u32,
    sobra: u32,
}

// As mesmas funções são declaradas em outros módulos com ponteiros no lugar dos números.
#[allow(clashing_extern_declarations)]
#[link(name = "kernel32")]
extern "system" {
    fn VirtualAlloc(e: u64, n: u64, t: u32, p: u32) -> u64;
    fn CreateFileMappingW(f: isize, a: *const c_void, p: u32, alto: u32, baixo: u32, nome: *const u16) -> isize;
    fn MapViewOfFileEx(h: isize, acesso: u32, alto: u32, baixo: u32, n: u64, e: u64) -> u64;
    fn UnmapViewOfFile(e: u64) -> i32;
    fn CloseHandle(h: isize) -> i32;
    fn GetWriteWatch(esquecer: u32, e: u64, n: u64, lista: *mut u64, quantas: *mut u64, pagina: *mut u32) -> u32;
    fn ResetWriteWatch(e: u64, n: u64) -> u32;
    fn VirtualFree(e: u64, n: u64, t: u32) -> i32;
    fn VirtualProtect(e: u64, n: u64, p: u32, antes: *mut u32) -> i32;
    pub fn VirtualQuery(e: u64, i: *mut Info, n: usize) -> usize;
    pub fn AddVectoredExceptionHandler(primeiro: u32, f: extern "system" fn(*const Excecao) -> i32) -> *mut c_void;
    fn GetLastError() -> u32;
}

#[repr(C)]
pub struct Excecao {
    registro: *const u32,
    contexto: *mut u8,
}

// Toca em um endereço (rcx) de três formas. Se der falha, o tratador continua em `toque_fim`.
global_asm!(
    ".globl toque_ler", "toque_ler:", "mov al, [rcx]", "ret",
    ".globl toque_gravar", "toque_gravar:", "mov byte ptr [rcx], 0", "ret",
    // Com o passo a passo ligado, o tratador vê o destino antes e depois da primeira instrução.
    ".globl toque_executar", "toque_executar:",
    "lea rax, [rip + toque_dado]", "pushfq", "or qword ptr [rsp], 0x100", "popfq", "jmp rcx",
    ".globl toque_fim", "toque_fim:", "ret",
    ".data", "toque_dado: .quad 0", ".text",
);
extern "C" {
    fn toque_ler();
    fn toque_gravar();
    fn toque_executar();
    fn toque_fim();
}
static VISTO: AtomicU32 = AtomicU32::new(0);
static PASSOS: AtomicU32 = AtomicU32::new(0);

pub extern "system" fn tratar(e: *const Excecao) -> i32 {
    // SAFETY: o Windows passa ponteiros válidos; as posições no contexto são as públicas do x64
    // (indicadores 0x44, RIP 0xf8).
    unsafe {
        let codigo = *(*e).registro;
        let rip = (*e).contexto.add(0xf8).cast::<u64>();
        let indicadores = (*e).contexto.add(0x44).cast::<u32>();
        let nosso = (toque_ler as *const () as u64..=toque_fim as *const () as u64).contains(&*rip)
            || (AQUI..AQUI + AREA * 2).contains(&*rip);
        if !nosso {
            return 0;
        }
        if codigo == 0x8000_0004 {
            // O primeiro aviso vem depois de `jmp`; o segundo, depois da instrução de destino.
            if PASSOS.fetch_add(1, SeqCst) == 0 {
                *indicadores |= 0x100;
                return -1;
            }
        } else {
            VISTO.store(codigo, SeqCst);
        }
        *indicadores &= !0x100;
        *rip = toque_fim as *const () as u64;
        -1
    }
}

pub fn tocar(e: u64, a: Acesso) -> u64 {
    VISTO.store(0, SeqCst);
    PASSOS.store(0, SeqCst);
    let f = match a {
        Acesso::Ler => toque_ler,
        Acesso::Gravar => toque_gravar,
        Acesso::Executar => toque_executar,
    } as *const ();
    // SAFETY: o tratador desvia de qualquer falha; a gravação só cai na área desta comparação.
    unsafe { asm!("call {}", in(reg) f, in("rcx") e, clobber_abi("system")) };
    VISTO.load(SeqCst).into()
}

/// Arquivo com o programa, só desta comparação, que some quando o último uso acabar.
fn arquivo(b: &[u8], grava: bool) -> std::fs::File {
    use std::os::windows::fs::OpenOptionsExt;
    static N: AtomicU32 = AtomicU32::new(0);
    let nome = format!("basculante-programa-{}-{}", std::process::id(), N.fetch_add(1, SeqCst));
    let onde = std::env::temp_dir().join(nome);
    std::fs::write(&onde, b).expect("arquivo temporário");
    // Ler, executar, excluir e talvez gravar; sai sozinho ao fechar.
    std::fs::OpenOptions::new().access_mode(if grava { 0xe001_0000 } else { 0xa001_0000 }).share_mode(7).custom_flags(0x0400_0000).open(onde).expect("abrir")
}

thread_local! {
    /// Arquivos dos programas de um roteiro. O seguinte começa com arquivos novos, porque o Windows
    /// guarda por um tempo o que estava na memória.
    static ABERTOS: std::cell::RefCell<std::collections::HashMap<u64, std::fs::File>> = Default::default();
}

fn windows(secoes: &mut Vec<isize>, op: Op) -> Resultado {
    // SAFETY: só mexe na área reservada para esta comparação.
    unsafe {
        let sim = |v: i32, r: u64| if v != 0 { Ok(um(r)) } else { Err(GetLastError()) };
        match op {
            Criar(p, t) => {
                let h = CreateFileMappingW(-1, std::ptr::null(), p, (t >> 32) as u32, t as u32, std::ptr::null());
                let r = sim((h != 0).into(), 0);
                secoes.push(h);
                r
            }
            CriarPrograma(p, t, qual) => {
                use std::os::windows::io::AsRawHandle;
                let f = ABERTOS.with_borrow_mut(|m| {
                    m.entry(qual).or_insert_with(|| arquivo(&bytes_do_programa(qual, false), grava(qual))).as_raw_handle() as isize
                });
                let h = CreateFileMappingW(f, std::ptr::null(), p, (t >> 32) as u32, t as u32, std::ptr::null());
                let r = sim((h != 0).into(), 0);
                secoes.push(h);
                r
            }
            Mapear(s, a, de, t, e) => {
                let r = MapViewOfFileEx(secoes.get(s).copied().unwrap_or(0), a, (de >> 32) as u32, de as u32, t, AQUI + e);
                sim((r != 0).into(), r)
            }
            Desmapear(e) => sim(UnmapViewOfFile(AQUI + e), 0),
            Alocar(e, n, t, p) => {
                let r = VirtualAlloc(AQUI.wrapping_add(e), n, t, p);
                sim((r != 0).into(), r)
            }
            Liberar(e, n, t) => sim(VirtualFree(AQUI.wrapping_add(e), n, t), 0),
            Proteger(e, n, p) => {
                let mut antes = 0;
                let r = VirtualProtect(AQUI.wrapping_add(e), n, p, &mut antes);
                sim(r, antes.into())
            }
            Consultar(e) => {
                let mut i = Info::default();
                let r = VirtualQuery(AQUI + e, &mut i, size_of::<Info>());
                sim(r as i32, 0).map(|_| {
                    // O espaço livre termina onde a área de cada lado termina.
                    let fim = (i.inicio + i.tamanho).min(AQUI + AREA * 4);
                    [i.inicio, i.reserva, i.protecao_reserva.into(), fim - i.inicio, i.situacao.into(), i.protecao.into(), i.tipo.into()]
                })
            }
            Tocar(e, a) => Ok(um(tocar(AQUI + e, a))),
            Gravadas(e, n, cabem, z) => {
                let (mut l, mut quantas, mut pagina) = ([0u64; 512], cabem, 0);
                assert!(cabem <= 512);
                let r = GetWriteWatch(z.into(), AQUI + e, n, l.as_mut_ptr(), &mut quantas, &mut pagina);
                sim((r == 0).into(), 0).map(|_| {
                    assert_eq!(pagina, 4096);
                    mapa(&l[..quantas as usize])
                })
            }
            Esquecer(e, n) => sim((ResetWriteWatch(AQUI + e, n) == 0).into(), 0),
        }
    }
}

fn limpar() {
    let mut e = AQUI;
    while e < AQUI + AREA * 4 {
        let mut i = Info::default();
        // SAFETY: consulta e solta só reservas feitas pela comparação, nesta área.
        unsafe {
            assert!(VirtualQuery(e, &mut i, size_of::<Info>()) != 0);
            if i.situacao != 0x1_0000 {
                let certo = if matches!(i.tipo, 0x4_0000 | 0x100_0000) { UnmapViewOfFile(i.reserva) } else { VirtualFree(i.reserva, 0, SOLTAR) };
                assert!(certo != 0);
                continue;
            }
        }
        e = i.inicio + i.tamanho;
    }
}

fn comparar(nome: &str, ops: &[Op]) -> bool {
    limpar();
    let mut m = Nosso { m: Regioes::nova(AQUI, AQUI + AREA * 4), s: Vec::new(), existem: Default::default(), efetivadas: Default::default(), programas: Default::default() };
    let mut secoes = Vec::new();
    let mut historia = String::new();
    let mut certo = true;
    for &op in ops {
        let (n, w) = (nosso(&mut m, op), windows(&mut secoes, op));
        if std::env::var("MOSTRAR").is_ok_and(|m| nome.contains(&m)) {
            println!("{nome}: {op:x?} -> Windows {w:x?}{}", if n == w { "" } else { " <<<" });
            continue;
        }
        if n != w {
            println!("DIFERENÇA em {nome}\n{historia}  {op:x?}\n  nosso:   {n:x?}\n  Windows: {w:x?}");
            certo = false;
            break;
        }
        if !matches!(op, Consultar(_)) {
            historia += &format!("  {op:x?} -> {n:x?}\n");
        }
    }
    limpar();
    // SAFETY: seções criadas acima.
    secoes.iter().filter(|h| **h != 0).for_each(|h| unsafe { _ = CloseHandle(*h) });
    ABERTOS.with_borrow_mut(|m| m.clear());
    certo
}

const RE: u32 = RESERVAR | EFETIVAR;
const RESERVA: u32 = SECAO_RESERVA;

fn roteiros() -> Vec<(String, Vec<Op>)> {
    let mut v: Vec<(String, Vec<Op>)> = Vec::new();
    for p in (0..=0x80).chain([0x101, 0x102, 0x104, 0x108, 0x110, 0x120, 0x140, 0x201, 0x202, 0x204, 0x220, 0x240, 0x304, 0x401, 0x404, 0x420, 0x504, 0x600, 0x604, 0x402, 0x410, 0x440, 0x802, 0x820, 0x1002, 0x1020, 0x2004, 0x2_0004, 0x4000_0020, 0x4000_0010, 0x4000_0001, 0x4000_0120, 0x4000_0002, 0x904, 0x1104, 0x801, 0x808, 0x704, 0x804, 0x1004, 0x4000_0004, 0x4000_0040, 0x8000_0004]) {
        v.push((format!("proteção {p:#x}"), vec![
            Alocar(0, 0x1000, RE, p), Consultar(0), Alocar(0x1_0000, 0x3000, RESERVAR, p), Consultar(0x1_0000),
            Alocar(0x2_0000, 0x3000, RE, ESCRITA), Proteger(0x2_1000, 0x1000, p), Consultar(0x2_0000), Consultar(0x2_1000),
            Alocar(0x2_0000, 0x1000, EFETIVAR, p), Consultar(0x2_0000),
            Tocar(0x2_1000, Acesso::Ler), Tocar(0x2_1000, Acesso::Gravar), Tocar(0x2_1000, Acesso::Executar), Consultar(0x2_1000),
        ]));
    }
    for t in [0, 1, 0x1000, 0x2000, 0x3000, 0x4000, 0x8000, 0x5000, 0x7000, 0x8_0000, 0x8_1000, 0x10_0000, 0x10_1000, 0x10_3000, 0x20_0000, 0x20_1000, 0x20_2000, 0x28_0000, 0x8_2000, 0x100_1000, 0x118_0000, 0x108_0000, 0x18_0000, 0x20_3000, 0x40_0000, 0x40_3000, 0x100_0000, 0x4000_3000] {
        v.push((format!("tipo {t:#x}"), vec![Alocar(0, 0x1000, t, ESCRITA), Consultar(0), Alocar(0x1_0000, 0x2000, RE, ESCRITA), Alocar(0x1_0000, 0x1000, t, LEITURA), Consultar(0x1_0000)]));
        v.push((format!("liberar com tipo {t:#x}"), vec![Alocar(0, 0x3000, RE, ESCRITA), Liberar(0, 0, t), Consultar(0), Alocar(0x1_0000, 0x3000, RE, ESCRITA), Liberar(0x1_1000, 0x1000, t), Consultar(0x1_0000), Consultar(0x1_1000)]));
    }
    for t in [DESCARTAR, RECUPERAR] {
        for p in [1, 2, 4, 8, 0x40, 0x80, 0x104, 0x108, 0x204, 0x404, 6] {
            let mut o = vec![Alocar(0, 0x4000, RESERVAR, 4), Alocar(0x1000, 0x1000, EFETIVAR, 2)];
            o.extend([(0, 0x1000), (0x1000, 0x1000), (0, 0x2000), (0x1000, 0x2000), (0x3000, 0x2000), (0x1_0000, 0x1000)].map(|(e, n)| Alocar(e, n, t, p)));
            o.extend([Consultar(0), Consultar(0x1000)]);
            v.push((format!("descartar com {t:#x} e proteção {p:#x}"), o));
        }
    }
    for e in [0, 1, 0xfff, 0x1000, 0x1001, 0x3fff, 0x1_0000, 0x1_8000] {
        for n in [0, 1, 0x1000, 0x1001, 0x4000, 0x1_0000, 0x2_0000] {
            let mut o = vec![Alocar(0, 0x8000, RESERVAR, LEITURA), Alocar(0x1000, 0x3000, EFETIVAR, ESCRITA), Alocar(0x1_0000, 0x1000, RE, ESCRITA)];
            let c = [0, 0x1000, 0x2000, 0x4000, 0x8000, 0x1_0000, 0x1_1000, 0x2_0000].map(Consultar);
            for x in [Proteger(e, n, LEITURA), Alocar(e, n, EFETIVAR, EXECUCAO_LEITURA), Alocar(e + 0x2_0000, n, RESERVAR, LEITURA), Liberar(e, n, DESFAZER), Liberar(e, n, SOLTAR), Liberar(e, 0, SOLTAR)] {
                o.push(x);
                o.extend(c);
            }
            v.push((format!("trecho {e:#x}+{n:#x}"), o));
        }
    }
    for p in [0, 1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80, 0x102, 0x202, 0x204, 0x404, 6] {
        v.push((format!("criar seção {p:#x}"), vec![Criar(p, 0x2_3000), Mapear(0, 4, 0, 0, 0)]));
    }
    v.push(("seções ruins".into(), vec![Criar(4, 0), Criar(4, 1), Mapear(1, 4, 0, 0, 0), Consultar(0), Mapear(0, 4, 0, 0, 0x1_0000), Mapear(9, 4, 0, 0, 0x1_0000), Mapear(1, 4, 0, 2, 0x1_0000), Mapear(1, 4, 0, 0x1000, 0x1_0000), Mapear(1, 4, 0, 0x1001, 0x1_0000)]));
    for p in [2, 4, 8, 0x20, 0x40, 0x80] {
        for i in [0x400_0000, 0x800_0000, 0xc00_0000, 0x1000_0000, 0x1400_0000, 0x1800_0000, 0x4000_0000, 0x4400_0000, 0x4800_0000, 0x5400_0000, 0x5800_0000, 0x200_0000, 0x80_0000, 0x8400_0000] {
            // As combinações que não valem e as que só mudam o cache não precisam de todos os acessos.
            let acessos: &[u32] = match i {
                0x400_0000 => &[1, 2, 4, 0x21, 0x22, 0x24, 0x20],
                0x800_0000 | 0x1400_0000 | 0x1800_0000 | 0x4400_0000 | 0x4800_0000 | 0x5800_0000 => &[2, 0x20],
                _ => &[4],
            };
            for &a in acessos {
                let c = [0, 0x1000, 0x2000, 0x3000, 0x4000, 0x1_0000, 0x1_1000, 0x1_2000, 0x1_4000].map(Consultar);
                let mut o = vec![Criar(p | i, 0x5000), Mapear(0, a, 0, 0, 0), Mapear(0, 4, 0, 0, 0x1_0000), Tocar(0x2000, Acesso::Ler)];
                o.extend(c);
                for q in [1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80, 0x104, 0x204] {
                    o.extend([Alocar(0x1000, 0x1000, EFETIVAR, q), Consultar(0x1000)]);
                }
                o.extend([Tocar(0x1000, Acesso::Gravar), Tocar(0x1_1000, Acesso::Ler), Alocar(0x1_2000, 0x2000, EFETIVAR, 2)]);
                o.extend(c);
                o.extend([Proteger(0x4000, 0x1000, 2), Proteger(0x1000, 0x2000, 2), Liberar(0x1000, 0x1000, DESFAZER), Alocar(0x4000, 0x2000, EFETIVAR, 2)]);
                o.extend([Alocar(0x1000, 0x1000, DESCARTAR, 4), Alocar(0x4000, 0x1000, DESCARTAR, 4), Alocar(0x1000, 0x1000, RESERVAR, 4)]);
                o.extend(c);
                // Outra visão nasce com o que já foi efetivado.
                o.extend([Mapear(0, 4, 0, 0, 0x2_0000), Consultar(0x2_0000), Consultar(0x2_1000), Consultar(0x2_4000), Desmapear(0), Tocar(0x1_1000, Acesso::Ler)]);
                v.push((format!("seção {p:#x} com {i:#x} acesso {a:#x}"), o));
            }
        }
    }
    for sec in [2, 4, 8, 0x20, 0x40, 0x80] {
        for a in [0, 1, 2, 3, 4, 5, 6, 7, 0x20, 0x21, 0x22, 0x24, 0x25, 0x26, 0x27, 0xf_001f, 0xf_003f, 0x8, 0x4000_0004] {
            let mut o = vec![Criar(sec, 0x2_3000), Mapear(0, a, 0, 0, 0), Consultar(0), Consultar(0x2_2000)];
            // Uma página nunca tocada para cada forma de acesso.
            for (i, t) in [Acesso::Ler, Acesso::Executar, Acesso::Gravar].into_iter().enumerate() {
                let p = 0x1000 * (i as u64 * 2 + 0x11);
                o.extend([Tocar(p, t), Consultar(p), Consultar(p + 0x1000)]);
            }
            o.extend([Acesso::Ler, Acesso::Executar, Acesso::Gravar].map(|a| Tocar(0x1000, a)));
            o.extend([Consultar(0), Consultar(0x1000)]);
            for p in [1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80, 0x102, 0x104, 0x108, 0x204] {
                o.extend([Proteger(0x3000, 0x1000, p), Consultar(0x3000)]);
            }
            o.extend([Alocar(0x4000, 0x1000, EFETIVAR, 4), Alocar(0x4000, 0x1000, EFETIVAR, 2), Alocar(0, 0x1000, RESERVAR, 4), Liberar(0, 0, SOLTAR), Liberar(0x1000, 0x1000, DESFAZER), Consultar(0), Consultar(0x4000)]);
            o.extend([Desmapear(0x1_0000), Consultar(0), Desmapear(0)]);
            v.push((format!("seção {sec:#x} acesso {a:#x}"), o));
        }
    }
    let q = |l: u64| [Consultar(l + 0x1000), Consultar(l + 0x2000)];
    v.push(("seção parada A".into(), [vec![Criar(8, 0x4000), Mapear(0, 1, 0, 0, 0), Mapear(0, 4, 0, 0, 0x1_0000), Mapear(0, 1, 0, 0, 0x2_0000), Tocar(0x1_1000, Acesso::Ler), Tocar(0x1000, Acesso::Ler)], q(0).into(), vec![Tocar(0x2000, Acesso::Ler), Tocar(0x2_2000, Acesso::Ler)], q(0).into(), q(0x2_0000).into(), vec![Tocar(0x1_2000, Acesso::Ler), Tocar(0x1000, Acesso::Gravar)], q(0).into(), vec![Desmapear(0x1_0000), Desmapear(0), Mapear(0, 1, 0, 0, 0), Tocar(0x1000, Acesso::Ler)], q(0).into(), vec![Proteger(0x3000, 0x1000, 2), Tocar(0x3000, Acesso::Ler), Consultar(0x3000), Proteger(0x3000, 0x1000, 8), Consultar(0x3000), Proteger(0x3000, 0x1000, 8), Consultar(0x3000), Proteger(0x3000, 0x1000, 2), Proteger(0x3000, 0x1000, 8), Consultar(0x3000), Tocar(0, Acesso::Ler), Consultar(0), Proteger(0, 0x1000, 2), Consultar(0), Proteger(0, 0x1000, 8), Consultar(0)]].concat()));
    for (nome, sec, a) in [("cópia", 4, 1), ("cópia executável", 0x40, 0x21)] {
        let c = |l: u64| [Consultar(l), Consultar(l + 0x1000), Consultar(l + 0x2000)];
        for (i, meio) in [
            vec![Tocar(0x1000, Acesso::Ler)],
            vec![Tocar(0x1000, Acesso::Executar)],
            vec![Tocar(0x1_1000, Acesso::Ler), Tocar(0x1000, Acesso::Ler)],
            vec![Tocar(0x1_1000, Acesso::Gravar), Tocar(0x1000, Acesso::Ler)],
            vec![Tocar(0x1_1000, Acesso::Gravar), Tocar(0x1000, Acesso::Executar)],
            vec![Tocar(0x2_1000, Acesso::Ler), Tocar(0x1000, Acesso::Ler)],
            vec![Tocar(0x3_1000, Acesso::Ler), Tocar(0x1000, Acesso::Ler)],
            vec![Tocar(0x1000, Acesso::Ler), Tocar(0x1_1000, Acesso::Gravar), Tocar(0x2_1000, Acesso::Ler)],
            vec![Tocar(0x1_1000, Acesso::Gravar), Tocar(0x1000, Acesso::Ler), Tocar(0x1000, Acesso::Gravar)],
            vec![Proteger(0x1000, 0x1000, 2), Tocar(0x1000, Acesso::Ler), Proteger(0x1000, 0x1000, 8)],
            vec![Tocar(0x1000, Acesso::Ler), Proteger(0x1000, 0x1000, 2), Proteger(0x1000, 0x1000, 8), Proteger(0x1000, 0x1000, 4)],
            vec![Tocar(0x1000, Acesso::Gravar), Proteger(0x1000, 0x1000, 2), Tocar(0x1000, Acesso::Ler), Consultar(0x1000), Proteger(0x1000, 0x1000, 4), Consultar(0x1000), Proteger(0x1000, 0x1000, 8), Consultar(0x1000), Tocar(0x1000, Acesso::Ler), Consultar(0x1000), Tocar(0x1000, Acesso::Gravar)],
            vec![Tocar(0x1000, Acesso::Gravar), Desmapear(0), Mapear(0, a, 0, 0, 0)],
            vec![Tocar(0x1_1000, Acesso::Ler), Proteger(0x1000, 0x1000, 8), Tocar(0x1000, Acesso::Ler), Tocar(0x1_2000, Acesso::Gravar), Proteger(0x1_2000, 0x1000, 8), Consultar(0x1_2000), Tocar(0x1_2000, Acesso::Ler), Consultar(0x1_2000), Tocar(0x1_2000, Acesso::Gravar), Consultar(0x1_2000), Tocar(0x2000, Acesso::Ler)],
        ].into_iter().enumerate() {
            let mut o = vec![Criar(sec, 0x3000), Mapear(0, a, 0, 0, 0), Mapear(0, 2, 0, 0, 0x1_0000), Mapear(0, a, 0, 0, 0x2_0000), Mapear(0, 4, 0, 0, 0x3_0000)];
            for m in meio {
                o.push(m);
                o.extend(c(0));
                o.extend(c(0x2_0000));
            }
            v.push((format!("{nome} {i}"), o));
        }
    }
    v.push(("lugares de visão".into(), vec![Criar(4, 0x3_1800), Mapear(0, 2, 0x1_0000, 0, 0), Consultar(0), Mapear(0, 2, 0x1000, 0, 0x10_0000), Mapear(0, 2, 0x3_0000, 0, 0x10_0000), Consultar(0x10_0000), Mapear(0, 2, 0x4_0000, 0, 0x20_0000), Mapear(0, 2, 0x3_0000, 0x1800, 0x20_0000), Mapear(0, 2, 0x3_0000, 0x1801, 0x30_0000), Mapear(0, 2, 0x3_0000, 0x2000, 0x31_0000), Mapear(0, 2, 0x3_0000, 0x2001, 0x32_0000), Mapear(0, 2, 0, 0, 0x33_1000), Mapear(0, 2, 0, 0, 0x33_0001), Mapear(0, 2, 0, 0, 0), Mapear(0, 2, 0, 1, 0x34_0000), Consultar(0x34_0000), Alocar(0x35_0000, 0x1000, RE, 4), Desmapear(0x35_0000), Mapear(0, 2, 0, 0, 0x35_0000), Mapear(0, 2, 0, 0, 0x32_0000), Desmapear(0x34_0fff), Desmapear(0x34_0000), Desmapear(0x36_0000)]));
    v.push(("trechos entre visões".into(), vec![Criar(4, 0x2_0000), Mapear(0, 2, 0, 0x1_0000, 0), Mapear(0, 2, 0x1_0000, 0x1_0000, 0x1_0000), Alocar(0x2_0000, 0x1_0000, RE, 4), Proteger(0xf000, 0x2000, 2), Proteger(0x1_f000, 0x2000, 2), Liberar(0x1_f000, 0x2000, DESFAZER), Consultar(0), Consultar(0xf000)]));
    for (i, p) in [ESCRITA, LEITURA, NADA, ESCRITA | GUARDA, LEITURA | GUARDA, EXECUCAO_ESCRITA, EXECUCAO, ESCRITA | SEM_CACHE].into_iter().enumerate() {
        let tudo = |z| Gravadas(0, 0x1_0000, 512, z);
        let mut o = vec![Alocar(0, 0x1_0000, RE | VIGIAR, p), tudo(false)];
        for (k, a) in [Acesso::Ler, Acesso::Executar, Acesso::Gravar].into_iter().enumerate() {
            let x = 0x1000 * k as u64;
            for _ in 0..3 {
                o.extend([Tocar(x, a), tudo(false)]);
            }
            o.extend([Esquecer(x, 1), tudo(false), Tocar(x, Acesso::Ler), tudo(false), Tocar(x, Acesso::Gravar), tudo(true), tudo(false)]);
            // Trocar a proteção de quem nunca foi usada, e desfazer e refazer.
            let y = x + 0x4000;
            o.extend([Proteger(y, 0x1000, LEITURA), tudo(false), Tocar(y, a), tudo(true), Proteger(y, 0x1000, ESCRITA), Tocar(y, a), tudo(false), Liberar(y, 0x1000, DESFAZER), tudo(true), Tocar(y, a), Alocar(y, 0x1000, EFETIVAR, ESCRITA), tudo(false), Tocar(y, a), tudo(true), Alocar(y, 0x1000, DESCARTAR, ESCRITA), tudo(false), Tocar(y, a), tudo(true)]);
        }
        v.push((format!("vigia {i}"), o));
    }
    v.push(("vigia com página nunca mexida".into(), vec![Alocar(0, 0x1_0000, RE | VIGIAR, NADA), Proteger(0x1000, 0x1000, ESCRITA), Esquecer(0x1000, 0x1000), Tocar(0x1000, Acesso::Gravar), Alocar(0, 0x3000, EFETIVAR, ESCRITA), Gravadas(0, 0x8000, 8, false), Liberar(0, 0x3000, DESFAZER), Gravadas(0, 0x8000, 8, false)]));
    v.push(("pedidos de vigia".into(), vec![Alocar(0, 0x8000, RESERVAR | VIGIAR, ESCRITA), Alocar(0x1_0000, 0x4000, RE, ESCRITA), Alocar(0x2_0000, 0x1000, EFETIVAR | VIGIAR, ESCRITA), Gravadas(0, 0x8000, 8, false), Gravadas(0, 0x8000, 0, false), Gravadas(0, 0, 8, false), Gravadas(0, 0x8001, 8, false), Gravadas(0x1_0000, 0x1000, 8, false), Gravadas(0x3_0000, 0x1000, 8, false), Gravadas(0, u64::MAX, 8, false), Esquecer(0, 0), Esquecer(0, 0x8000), Esquecer(0, 0x8001), Esquecer(0x1_0000, 1), Esquecer(0x3_0000, 1), Alocar(0x1000, 0x4000, EFETIVAR, ESCRITA), Tocar(0x1000, Acesso::Gravar), Tocar(0x3000, Acesso::Gravar), Tocar(0x4000, Acesso::Gravar), Gravadas(0x1fff, 0x1002, 8, false), Gravadas(0x1fff, 2, 8, false), Gravadas(0, 0x8000, 2, true), Gravadas(0, 0x8000, 2, true), Gravadas(0, 0x8000, 2, true)]));
    v.push(("enorme".into(), vec![Alocar(0, u64::MAX, RESERVAR, ESCRITA), Alocar(0, 1 << 47, RESERVAR, ESCRITA), Alocar(0, u64::MAX - 0x2000_0000_0fff, RESERVAR, ESCRITA), Alocar(0, 0x1000, RE, ESCRITA), Proteger(0, u64::MAX, ESCRITA), Proteger(0, 1 << 50, ESCRITA), Liberar(0, u64::MAX, DESFAZER), Liberar(0, 1 << 50, DESFAZER), Liberar(0, u64::MAX, SOLTAR)]));
    // Programas: cada proteção de seção, cada acesso, e o que se pode fazer com cada parte.
    for (qual, s) in (0..4).flat_map(|q| [2, 4, 8, 0x20, 0x40, 0x80].map(|s| (q, s))) {
        let mut o = vec![CriarPrograma(s | SECAO_IMAGEM, 0, qual)];
        for a in [0, 1, 2, 4, 6, 0x20, 0x21, 0x22, 0x24, 0x26, 0xf_001f, 0xf_003f, 8] {
            o.extend([Mapear(0, a, 0, 0, 0), Consultar(0), Consultar(0x1000), Desmapear(0)]);
        }
        v.push((format!("programa {qual}, seção {s:#x}"), o));
    }
    for qual in 0..4 {
        let mut o = vec![CriarPrograma(2 | SECAO_SO_DADOS, 0, qual)];
        for a in [0, 1, 2, 4, 5, 6, 0x20, 0x21, 0x22, 0x24, 0x25, 0x26, 0xf_001f, 0xf_003f, 8] {
            o.extend([Mapear(0, a, 0, 0, 0), Consultar(0), Consultar(0x1000), Desmapear(0)]);
        }
        v.push((format!("programa {qual} só de dados"), o));
    }
    for (qual, i) in (0..4).flat_map(|q| [SECAO_IMAGEM, SECAO_SO_DADOS].map(|i| (q, i))) {
        for pagina in 0..16u64 {
            let e = pagina * 0x1000;
            let mut o = vec![CriarPrograma(2 | i, 0, qual), Mapear(0, 4, 0, 0, 0), Mapear(0, 4, 0, 0, 0x4_0000), Consultar(e)];
            for a in [Acesso::Ler, Acesso::Executar, Acesso::Gravar] {
                o.extend([Tocar(e + SO_ZEROS, a), Consultar(e), Consultar(e + 0x4_0000)]);
            }
            for p in [1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80, 0x102, 0x104, 0x108, 0x120, 0x140, 0x202, 0x204, 0x404, 6] {
                o.extend([Proteger(e, 0x1000, p), Consultar(e), Alocar(e, 0x1000, EFETIVAR, p), Alocar(e, 0x1000, DESCARTAR, p)]);
                o.extend([Proteger(e + 0x4_0000, 0x1000, p), Tocar(e + 0x4_0000, Acesso::Ler), Consultar(e + 0x4_0000)]);
            }
            o.extend([Alocar(e, 0x1000, RESERVAR, 4), Alocar(e, 0x1000, RECUPERAR, 4), Liberar(e, 0x1000, DESFAZER), Liberar(0, 0, SOLTAR), Desmapear(e), Consultar(0)]);
            v.push((format!("programa {qual} com {i:#x}, página {pagina}"), o));
        }
    }
    for p in [2, 4, 0x10, 6] {
        for i in [0x100_0000, 0x1100_0000, 0x500_0000, 0x900_0000, 0x4100_0000, 0x8100_0000] {
            v.push((format!("programa com {i:#x} e proteção {p:#x}"), vec![CriarPrograma(p | i, 0, 0), Mapear(0, 4, 0, 0, 0), Consultar(0)]));
        }
    }
    let mut o = Vec::new();
    for (k, n) in [0, 1, 0x1000, 0xe000, 0xe001, 0x1_0000, 0x1_0001].into_iter().enumerate() {
        o.extend([CriarPrograma(0x100_0002, n, 0), Mapear(k, 4, 0, 0, 0), Consultar(0), Consultar(0x3000), Desmapear(0)]);
        o.extend([Mapear(k, 4, 0, n, 0), Consultar(0), Consultar(0x3000), Desmapear(0), Mapear(k, 4, 0x1000, 0, 0), Mapear(k, 4, 0x1_0000, 0, 0)]);
    }
    v.push(("tamanhos de um programa".into(), o));
    v
}

/// Programa de uma semente: um em quatro está certo, e os outros têm um campo estragado.
fn escolher(semente: u64) -> u64 {
    (semente.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 40).rem_euclid(RUINS * 4).max(1)
}

/// Um programa sorteado, talvez estragado, e o que se vê dele na memória.
fn sortear_programa(semente: u64) -> Vec<Op> {
    let mut s = Sorte(semente);
    let qual = escolher(semente);
    let mut ops = vec![CriarPrograma(2 | if s.ate(4) == 0 { SECAO_SO_DADOS } else { SECAO_IMAGEM }, 0, qual), Mapear(0, 4, 0, 0, 0), Mapear(0, 4, 0, 0, 0x4_0000)];
    ops.extend((0..24).map(|i| Consultar(i * 0x1000)));
    let n = [0, 1, 0x1000, 0x2800][s.ate(4)];
    ops.extend([Mapear(0, 4, 0x1_0000, n, 0x8_0000), Mapear(0, 4, 0x2_0000, n, 0xc_0000)]);
    ops.extend((0..8).flat_map(|i| [Consultar(0x8_0000 + i * 0x1000), Consultar(0xc_0000 + i * 0x1000)]));
    let protecoes = [NADA, LEITURA, ESCRITA, COPIA, EXECUCAO, EXECUCAO_LEITURA, EXECUCAO_ESCRITA, EXECUCAO_COPIA, LEITURA | GUARDA, ESCRITA | GUARDA];
    for _ in 0..30 {
        let e = s.ate(20) as u64 * 0x1000 + if s.ate(2) == 0 { 0x4_0000 } else { 0 };
        ops.push(match s.ate(4) {
            0 => Proteger(e, 0x1000 * (1 + s.ate(3) as u64), protecoes[s.ate(protecoes.len())]),
            x => Tocar(e + SO_ZEROS, [Acesso::Ler, Acesso::Gravar, Acesso::Executar][x - 1]),
        });
        ops.push(Consultar(e));
    }
    ops
}

/// O conteúdo inteiro de um programa sorteado, com as relocações da base que o Windows escolheu.
fn comparar_conteudo(qual: u64) -> bool {
    use std::os::windows::io::AsRawHandle;
    let b = bytes_do_programa(qual, true);
    let f = arquivo(&b, grava(qual));
    let nosso = abrir_programa(&b, false, grava(qual));
    // SAFETY: seção e visão só desta comparação; só se lê o que está efetivado e se pode ler.
    unsafe {
        let h = CreateFileMappingW(f.as_raw_handle() as isize, std::ptr::null(), 0x100_0002, 0, 0, std::ptr::null());
        let dele = if h == 0 { Err(GetLastError()) } else { Ok(()) };
        if dele != nosso.as_ref().map(|_| ()).map_err(|e| *e) {
            println!("DIFERENÇA ao abrir o programa {qual}: nosso {:?}, Windows {dele:?}", nosso.map(|_| ()));
            return false;
        }
        let Ok((i, lista)) = nosso else { return true };
        let v = MapViewOfFileEx(h, 4, 0, 0, 0, AQUI);
        assert!(v == AQUI);
        let numero = |m: &[u8], (e, longo): (u64, bool)| {
            (0..if longo { 8 } else { 4 }).rev().fold(0u64, |v, k| v << 8 | u64::from(m[e as usize + k]))
        };
        let mut m = montar(&i, &b, grava(qual));
        let campo = std::slice::from_raw_parts((v + i.campo_da_base.0) as *const u8, 8);
        let base = numero(campo, (0, i.campo_da_base.1));
        let mudanca = base.wrapping_sub(i.base);
        let pode = lista.is_some();
        for (e, longo) in lista.into_iter().flatten().chain([i.campo_da_base]).filter(|_| mudanca != 0) {
            let novo = numero(&m, (e, longo)).wrapping_add(mudanca).to_le_bytes();
            let n = if longo { 8 } else { 4 };
            for (e, b) in (e..).zip(&novo[..n]).filter(|(e, _)| i.acerta(e / 0x1000 * 0x1000, grava(qual))) {
                m[e as usize] = *b;
            }
        }
        let mut certo = mudanca == 0 || pode;
        for p in (0..i.tamanho).step_by(0x1000) {
            let mut c = Info::default();
            assert!(VirtualQuery(v + p, &mut c, size_of::<Info>()) != 0);
            if c.situacao == EFETIVAR && !matches!(c.protecao, NADA | EXECUCAO) {
                let dele = std::slice::from_raw_parts((v + p) as *const u8, 0x1000);
                if let Some(k) = (0..0x1000).find(|k| dele[*k] != m[p as usize + k]) {
                    println!("  posição {:#x}: nosso {:#x}, Windows {:#x}", p + k as u64, m[p as usize + k], dele[k]);
                    certo = false;
                }
            }
        }
        if !certo {
            println!("DIFERENÇA no conteúdo do programa {qual}: mudou {mudanca:#x}, podia {pode}");
        }
        UnmapViewOfFile(v);
        CloseHandle(h);
        certo
    }
}

/// Abre e lê inteiros os programas de um trecho de números.
pub fn programas(de: u64, quantos: u64) -> bool {
    (de..de + quantos).filter(|n| !comparar_conteudo(*n)).count() == 0
}

/// Poucas páginas de uma reserva vigiada, muito mexidas.
fn sortear_vigia(semente: u64) -> Vec<Op> {
    let mut s = Sorte(semente);
    let protecoes = [NADA, LEITURA, ESCRITA, ESCRITA, ESCRITA, EXECUCAO_LEITURA, EXECUCAO_ESCRITA, ESCRITA | GUARDA, LEITURA | GUARDA, ESCRITA | SEM_CACHE];
    let da_reserva = protecoes[s.ate(protecoes.len())];
    let mut ops = vec![Alocar(0, 0x1_0000, [RESERVAR, RE][s.ate(2)] | VIGIAR, da_reserva)];
    for _ in 0..150 {
        let (e, n) = (s.ate(5) as u64 * 0x1000, 0x1000 + s.ate(3) as u64 * 0x1000);
        let p = protecoes[s.ate(protecoes.len())];
        ops.push(match s.ate(16) {
            0 | 1 => Alocar(e, n, EFETIVAR, p),
            2 => Liberar(e, n, DESFAZER),
            3 | 4 => Proteger(e, n, p),
            5 => Esquecer(e, n),
            6 | 7 => Gravadas(e, n, 1 + s.ate(4) as u64, true),
            8 => Alocar(e, n, DESCARTAR, p),
            x => Tocar(e, [Acesso::Ler, Acesso::Gravar, Acesso::Executar][x % 3]),
        });
        ops.push(Gravadas(0, 0x8000, 512, false));
    }
    ops
}

fn sortear(semente: u64) -> Vec<Op> {
    let mut s = Sorte(semente);
    let mut ops = Vec::new();
    let protecoes = [NADA, LEITURA, ESCRITA, EXECUCAO, EXECUCAO_LEITURA, EXECUCAO_ESCRITA, ESCRITA | GUARDA, LEITURA | GUARDA, ESCRITA | SEM_CACHE];
    for _ in 0..200 {
        let e = s.ate(48) as u64 * 0x1000 + if s.ate(4) == 0 { s.ate(0x1000) as u64 } else { 0 };
        let n = s.ate(20) as u64 * 0x1000 + if s.ate(4) == 0 { s.ate(0x1000) as u64 } else { 0 };
        let p = protecoes[s.ate(protecoes.len())];
        if s.ate(5) == 0 {
            let e = e / 0x1_0000 * 0x1_0000;
            ops.push(match s.ate(5) {
                4 => CriarPrograma([2, 4, 8, 0x20, 0x40, 0x80][s.ate(6)] | SECAO_IMAGEM, 0, 1 + s.ate(11) as u64),
                0 => Criar([2, 4, 8, 0x20, 0x40, 0x80][s.ate(6)] | [0, 0, 0, RESERVA, RESERVA, RESERVA, 0x1800_0000, 0x1400_0000, 0x4400_0000, 0x5800_0000][s.ate(10)], n),
                1 | 2 => Mapear(s.ate(4), [1, 2, 4, 0x21, 0x22, 0x24][s.ate(6)], s.ate(2) as u64 * 0x1_0000, if s.ate(2) == 0 { 0 } else { n }, e),
                _ => Desmapear(e + s.ate(3) as u64 * 0x1000),
            });
        }
        let vigia = if s.ate(3) == 0 { VIGIAR } else { 0 };
        if s.ate(4) == 0 {
            ops.push(match s.ate(4) {
                0 => Esquecer(e, n),
                x => Gravadas(e, n, [512, 512, s.ate(6) as u64][x - 1], s.ate(2) == 0),
            });
        }
        ops.push(match s.ate(16) {
            0..=2 => Alocar(e, n, RESERVAR | vigia, p),
            3 | 4 => Alocar(e, n, RE | vigia, p),
            5..=7 => Alocar(e, n, EFETIVAR, p),
            8 => Liberar(e, n, DESFAZER),
            9 => Liberar(e / 0x1_0000 * 0x1_0000, 0, [DESFAZER, SOLTAR][s.ate(2)]),
            10..=12 => Proteger(e, n, [p, COPIA, EXECUCAO_COPIA][s.ate(3)]),
            // No cabeçalho de um programa, só alguns bytes são zero.
            15 => Tocar(e / 0x1000 * 0x1000 + SO_ZEROS, Acesso::Executar),
            x => Tocar(e, [Acesso::Ler, Acesso::Gravar][x - 13]),
        });
        ops.extend((0..3).map(|_| Consultar(s.ate(80) as u64 * 0x1000 + s.ate(2) as u64 * 5)));
    }
    ops
}

/// Mostra a regra inteira das visões no Windows: seção, acesso, proteção da visão e, para cada
/// proteção pedida depois, o resultado.
pub fn tabela() {
    let nova = [1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80, 0x104, 0x204, 0x404];
    for sec in [2, 4, 8, 0x20, 0x40, 0x80] {
        for a in [0, 1, 2, 3, 4, 5, 8, 0x10, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0xf_001f, 0xf_003f] {
            let mut s = Vec::new();
            limpar();
            _ = windows(&mut s, Criar(sec, 0x2_3000));
            let r = windows(&mut s, Mapear(0, a, 0, 0, 0));
            let mut l = format!("sec {sec:2x} acesso {a:5x}: ");
            match r {
                Err(e) => l += &format!("erro {e}"),
                Ok(_) => {
                    l += &format!("visão {:2x};", windows(&mut s, Consultar(0)).unwrap()[5]);
                    for p in nova {
                        l += &match windows(&mut s, Proteger(0x3000, 0x1000, p)) {
                            Ok(_) => format!(" {p:x}={:x}", windows(&mut s, Consultar(0x3000)).unwrap()[5]),
                            Err(e) => format!(" {p:x}:e{e}"),
                        };
                        _ = windows(&mut s, Proteger(0x3000, 0x1000, 1));
                    }
                }
            }
            println!("{l}");
            limpar();
            // SAFETY: seção criada acima.
            unsafe { CloseHandle(s[0]) };
        }
    }
}

/// Grava o que o Windows responde às sequências, para o nosso kernel repetir. Cada linha é uma
/// operação: tipo, cinco argumentos e a resposta (0 e sete números, ou o erro). O tipo 255 começa
/// outra sequência. Números de tamanho variável, sete bits por byte.
pub fn gravar(arquivo: &str, total: u64, semente: u64) {
    // SAFETY: o tratador só age sobre os toques desta comparação.
    unsafe { AddVectoredExceptionHandler(1, tratar) };
    let mut saida = Vec::new();
    let mut por = |v: u64| {
        let mut v = v;
        while v > 127 {
            saida.push(v as u8 | 128);
            v >>= 7;
        }
        saida.push(v as u8);
    };
    let vigias = (0..total).map(|i| sortear_vigia(semente * 1_000_003 + i));
    let programas = (0..total * 10).map(|i| sortear_programa(semente * 1_000_003 + i));
    let sorteios = (0..total).map(|i| sortear(semente * 1_000_003 + i)).chain(vigias).chain(programas);
    let mut n = 0;
    for ops in roteiros().into_iter().map(|r| r.1).chain(sorteios) {
        limpar();
        por(255);
        let mut secoes = Vec::new();
        for op in ops {
            let a = match op {
                Alocar(e, n, t, p) => [0, e, n, t.into(), p.into(), 0],
                Liberar(e, n, t) => [1, e, n, t.into(), 0, 0],
                Proteger(e, n, p) => [2, e, n, p.into(), 0, 0],
                Consultar(e) => [3, e, 0, 0, 0, 0],
                Tocar(e, a) => [4, e, a as u64, 0, 0, 0],
                Criar(p, t) => [5, p.into(), t, 0, 0, 0],
                CriarPrograma(p, t, qual) => [10, p.into(), t, qual, 0, 0],
                Mapear(s, a, de, t, e) => [6, s as u64, a.into(), de, t, e],
                Desmapear(e) => [7, e, 0, 0, 0, 0],
                Gravadas(e, n, c, z) => [8, e, n, c, z.into(), 0],
                Esquecer(e, n) => [9, e, n, 0, 0, 0],
            };
            a.into_iter().for_each(&mut por);
            match windows(&mut secoes, op) {
                Ok(r) => {
                    por(0);
                    r.into_iter().for_each(&mut por);
                }
                Err(e) => por(e.into()),
            }
            n += 1;
        }
        limpar();
        // SAFETY: seções criadas acima.
        secoes.iter().filter(|h| **h != 0).for_each(|h| unsafe { _ = CloseHandle(*h) });
    }
    std::fs::write(arquivo, &saida).expect("gravar o arquivo");
    println!("{n} operações gravadas em {arquivo} ({} bytes)", saida.len());
}

pub fn rodar(total: u64, semente: u64) -> bool {
    // SAFETY: o tratador só age sobre os toques desta comparação.
    unsafe { AddVectoredExceptionHandler(1, tratar) };
    if std::env::var_os("TABELA").is_some() {
        tabela();
        return true;
    }
    let mut ruins = 0;
    for (nome, ops) in roteiros() {
        ruins += u32::from(!comparar(&nome, &ops));
    }
    for i in 0..total {
        if ruins > 60 {
            break;
        }
        ruins += u32::from(!comparar(&format!("sorteio {i}"), &sortear(semente * 1_000_003 + i))) * 20;
        ruins += u32::from(!comparar(&format!("sorteio de vigia {i}"), &sortear_vigia(semente * 1_000_003 + i))) * 10;
        for k in 0..10 {
            let n = semente * 1_000_003 + i * 10 + k;
            ruins += u32::from(!comparar(&format!("programa sorteado {n}"), &sortear_programa(n))) * 5;
            ruins += u32::from(!comparar_conteudo(escolher(n)));
        }
    }
    ruins == 0
}
