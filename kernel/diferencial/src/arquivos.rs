//! Compara abertura, compartilhamento, leitura, gravação, exclusão e troca de nome com o Windows
//! (Microsoft Learn, "File Management Functions"), em uma pasta temporária nossa.

use crate::operacoes::Sorte;
use basculante_comum::arquivos::{Arquivos, Disposicao, NO_FIM};
use basculante_comum::cache::{Disco, FalhaDeDisco};
use basculante_comum::formatar::formatar;
use basculante_comum::volume::{Falha, Formato, Volume};
use std::collections::HashMap;
use std::ffi::c_void;
use std::ptr::{null, null_mut};

type H = *mut c_void;

#[repr(C)]
#[derive(Default)]
struct Sobreposto {
    interno: [usize; 2],
    pos: u64,
    evento: usize,
}

#[repr(C)]
struct Achado {
    atributos: u32,
    datas: [u32; 6],
    tamanho: [u32; 2],
    reservado: [u32; 2],
    nome: [u16; 260],
    curto: [u16; 14],
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateFileW(n: *const u16, acesso: u32, comp: u32, s: *const c_void, d: u32, f: u32, m: H) -> H;
    fn CloseHandle(h: H) -> i32;
    fn ReadFile(h: H, b: *mut u8, n: u32, feitos: *mut u32, o: *mut Sobreposto) -> i32;
    fn WriteFile(h: H, b: *const u8, n: u32, feitos: *mut u32, o: *mut Sobreposto) -> i32;
    fn SetFileInformationByHandle(h: H, qual: u32, b: *const c_void, n: u32) -> i32;
    fn GetFileSizeEx(h: H, n: *mut i64) -> i32;
    fn GetFileTime(h: H, criado: *mut u64, acessado: *mut u64, gravado: *mut u64) -> i32;
    fn SetFileTime(h: H, criado: *const u64, acessado: *const u64, gravado: *const u64) -> i32;
    fn FlushFileBuffers(h: H) -> i32;
    fn LockFileEx(h: H, modo: u32, r: u32, n: u32, n_alto: u32, o: *mut Sobreposto) -> i32;
    fn UnlockFileEx(h: H, r: u32, n: u32, n_alto: u32, o: *mut Sobreposto) -> i32;
    fn GetFileAttributesW(n: *const u16) -> u32;
    fn SetFileAttributesW(n: *const u16, a: u32) -> i32;
    fn DeleteFileW(n: *const u16) -> i32;
    fn CreateDirectoryW(n: *const u16, s: *const c_void) -> i32;
    fn RemoveDirectoryW(n: *const u16) -> i32;
    fn MoveFileExW(a: *const u16, b: *const u16, f: u32) -> i32;
    fn FindFirstFileW(n: *const u16, r: *mut Achado) -> H;
    fn FindNextFileW(h: H, r: *mut Achado) -> i32;
    fn FindClose(h: H) -> i32;
    fn GetLastError() -> u32;
    fn SetLastError(e: u32);
}

/// Código e valor.
pub type Resposta = (u32, u32);
/// Tipo e argumentos, como vão para o rastro.
pub type Op = [u32; 6];

const NOMES: [&str; 12] =
    ["a.txt", "b", "Nome comprido.dados", "p", "p\\a.txt", "p\\q", "p\\q\\fundo.txt", "nada\\x", "r", "A.TXT", "r\\b", "a*b"];

pub const ABRIR: u32 = 0;
const FECHAR: u32 = 1;
const LER: u32 = 2;
const GRAVAR: u32 = 3;
const TAMANHO: u32 = 4;
const VER_TAMANHO: u32 = 5;
const ATRIBUTOS: u32 = 6;
const MUDAR_ATRIBUTOS: u32 = 7;
const EXCLUIR: u32 = 8;
const CRIAR_PASTA: u32 = 9;
const REMOVER_PASTA: u32 = 10;
const MOVER: u32 = 11;
const CONDENAR: u32 = 12;
const LISTAR: u32 = 13;
const DESCARREGAR: u32 = 14;
const TRAVAR: u32 = 15;
const DESTRAVAR: u32 = 16;
const VER_DATAS: u32 = 17;
const MUDAR_DATAS: u32 = 18;

/// Datas usadas nos sorteios: nenhuma, três dias de 2001, "não mude mais" e uma impossível.
const DATAS: [u64; 6] = [0, MARCO, MARCO + DIA, MARCO + 2 * DIA, u64::MAX, 1 << 63];
const DIA: u64 = 864_000_000_000;
/// 1º de janeiro de 2001.
const MARCO: u64 = 126_227_808_000_000_000;

/// Quais das datas marcadas o arquivo tem; zero é outra qualquer, como a de agora.
fn resumo_das_datas(d: [u64; 3]) -> u32 {
    d.iter().fold(0, |r, t| r << 4 | DATAS[1..4].iter().position(|m| m == t).map_or(0, |i| i as u32 + 1))
}

pub fn mostrar(o: &Op) -> String {
    const N: [&str; 19] = [
        "abrir", "fechar", "ler", "gravar", "tamanho", "ver tamanho", "atributos", "mudar atributos", "excluir",
        "criar pasta", "remover pasta", "mover", "condenar", "listar", "descarregar",
        "travar", "destravar", "ver datas", "mudar datas",
    ];
    let com_nome = matches!(o[0], ABRIR | ATRIBUTOS..=MOVER | LISTAR);
    let a = if com_nome { NOMES[o[1] as usize].to_string() } else { format!("h{}", o[1]) };
    let b = if o[0] == MOVER { NOMES[o[2] as usize].to_string() } else { format!("{:#x}", o[2]) };
    format!("{} {a} {b} {:x?}", N[o[0] as usize], &o[3..])
}

fn resumo(b: &[u8]) -> u32 {
    b.iter().fold(b.len() as u32, |r, x| r.wrapping_mul(31).wrapping_add((*x).into()))
}

/// Começos e tamanhos de trava além dos 32 bits, para os extremos.
fn longo(v: u32) -> u64 {
    match v {
        u32::MAX => u64::MAX,
        0xffff_fffe => i64::MAX as u64,
        0xffff_fffd => 1 << 63,
        v => v.into(),
    }
}

/// Resumo de uma lista de nomes, sem depender da ordem.
fn resumo_da_lista(mut v: Vec<(String, bool)>) -> u32 {
    v.sort();
    v.iter().fold(v.len() as u32, |r, (n, p)| resumo(n.as_bytes()).wrapping_add(r.wrapping_mul(33)).wrapping_add((*p).into()))
}

pub struct Ram(HashMap<u64, [u8; 512]>);
impl Disco for Ram {
    fn ler(&mut self, setor: u64, b: &mut [u8]) -> Result<(), FalhaDeDisco> {
        b.chunks_mut(512).enumerate().for_each(|(i, p)| p.copy_from_slice(self.0.get(&(setor + i as u64)).unwrap_or(&[0; 512])));
        Ok(())
    }
    fn gravar(&mut self, setor: u64, b: &[u8]) -> Result<(), FalhaDeDisco> {
        b.chunks(512).enumerate().for_each(|(i, p)| _ = self.0.insert(setor + i as u64, p.try_into().unwrap()));
        Ok(())
    }
    fn barreira(&mut self) -> Result<(), FalhaDeDisco> {
        Ok(())
    }
    fn setores(&self) -> u64 {
        300_000
    }
}

pub struct Nosso {
    pub a: Arquivos<Ram>,
    /// Aberturas; `None` já foi fechada ou nunca deu certo.
    h: Vec<Option<u32>>,
}

const HANDLE_RUIM: Resposta = (6, 0);

impl Nosso {
    pub fn novo(f: Formato) -> Self {
        let mut r = Ram(HashMap::new());
        formatar(&mut r, f, if f == Formato::Fat32 { 1 } else { 8 }).expect("formatar");
        Nosso { a: Arquivos::novo(Volume::montar(r, 256).map_err(|e| e.0).expect("montar")), h: Vec::new() }
    }

    pub fn fazer(&mut self, o: &Op) -> Resposta {
        match self.tentar(o) {
            Some(Ok(r)) => r,
            Some(Err(e)) => (e.codigo(), 0),
            None => HANDLE_RUIM,
        }
    }

    fn tentar(&mut self, &[tipo, n, x, y, z, w]: &Op) -> Option<Result<Resposta, Falha>> {
        let nome = NOMES.get(n as usize).copied().unwrap_or("");
        let h = self.h.get(n as usize).copied().flatten();
        let certo = |_| (0, 0);
        let a = &mut self.a;
        Some(match tipo {
            ABRIR => {
                let r = match Disposicao::de(z) {
                    Some(d) => a.abrir(nome, x, y, d, w),
                    None => Err(Falha::Parametro),
                };
                self.h.push(r.as_ref().ok().map(|r| r.0));
                // Só estas duas dizem que já existia.
                r.map(|(_, existia)| (if existia && matches!(z, 2 | 4) { 183 } else { 0 }, 1))
            }
            FECHAR => {
                let h = h?;
                self.h[n as usize] = None;
                a.fechar(h).map(certo)
            }
            LER => {
                let mut b = vec![0; y as usize];
                a.ler(h?, x.into(), &mut b).map(|n| (0, resumo(&b[..n])))
            }
            GRAVAR => {
                let pos = if x == u32::MAX { NO_FIM } else { x.into() };
                a.gravar(h?, pos, &vec![z as u8; y as usize]).map(|n| (0, n as u32))
            }
            TAMANHO => a.definir_tamanho(h?, x.into()).map(certo),
            VER_TAMANHO => a.tamanho(h?).map(|n| (0, n as u32)),
            ATRIBUTOS => a.atributos(nome).map(|a| (0, a.into())),
            MUDAR_ATRIBUTOS => a.mudar_atributos(nome, x as u16).map(certo),
            EXCLUIR => a.excluir(nome, false).map(certo),
            CRIAR_PASTA => a.criar_pasta(nome).map(certo),
            REMOVER_PASTA => a.excluir(nome, true).map(certo),
            MOVER => a.mover(nome, NOMES[x as usize], y != 0).map(certo),
            CONDENAR => a.condenar(h?, x != 0).map(certo),
            LISTAR => a.listar(nome).map(|v| (0, resumo_da_lista(v.iter().map(|i| (i.texto(), i.pasta())).collect()))),
            TRAVAR => a.travar(h?, longo(x), longo(y), z != 0).map(certo),
            DESTRAVAR => a.destravar(h?, longo(x), longo(y)).map(certo),
            VER_DATAS => a.datas(h?).map(|d| (0, resumo_das_datas(d))),
            MUDAR_DATAS => a.mudar_datas(h?, [x, y, z].map(|i| DATAS[i as usize])).map(certo),
            _ => a.descarregar(h?).map(certo),
        })
    }
}

#[repr(align(4096))]
struct Alinhado([u8; 4096]);

impl Alinhado {
    fn novo(v: u8) -> Box<Self> {
        Box::new(Alinhado([v; 4096]))
    }
}

pub struct Windows {
    pasta: String,
    h: Vec<H>,
}

const RUIM: H = usize::MAX as H;

impl Windows {
    pub fn novo(pasta: &str) -> Self {
        _ = std::fs::create_dir(pasta);
        Windows { pasta: pasta.into(), h: Vec::new() }
    }

    fn largo(&self, nome: &str) -> Vec<u16> {
        format!("{}\\{nome}", self.pasta).encode_utf16().chain([0]).collect()
    }

    pub fn fazer(&mut self, &[tipo, n, x, y, z, w]: &Op) -> Resposta {
        let nome = self.largo(NOMES.get(n as usize).copied().unwrap_or(""));
        let h = self.h.get(n as usize).copied().unwrap_or(RUIM);
        let (p, mut feitos) = (nome.as_ptr(), 0);
        // SAFETY: caminhos dentro da nossa pasta temporária, buffers do tamanho dito, e handles
        // nossos ou inválidos, que o Windows recusa.
        unsafe {
            SetLastError(0);
            let r = |ok: i32, v: u32| if ok != 0 { (0, v) } else { (GetLastError(), 0) };
            match tipo {
                ABRIR => {
                    let h = CreateFileW(p, x, y, null(), z, w, null_mut());
                    self.h.push(h);
                    (GetLastError(), (h != RUIM).into())
                }
                FECHAR => {
                    if let Some(h) = self.h.get_mut(n as usize) {
                        *h = RUIM;
                    }
                    if h == RUIM { HANDLE_RUIM } else { r(CloseHandle(h), 0) }
                }
                _ if h == RUIM && matches!(tipo, LER..=VER_TAMANHO | CONDENAR | DESCARREGAR..=MUDAR_DATAS) => HANDLE_RUIM,
                LER => {
                    // Começa em uma página, como a abertura sem cache pede.
                    let mut b = Alinhado::novo(0);
                    let b = &mut b.0;
                    let mut o = Sobreposto { pos: x.into(), ..Default::default() };
                    let ok = ReadFile(h, b.as_mut_ptr(), y, &mut feitos, &mut o);
                    r(ok, resumo(&b[..feitos as usize]))
                }
                GRAVAR => {
                    let b = &Alinhado::novo(z as u8).0;
                    let mut o = Sobreposto { pos: if x == u32::MAX { u64::MAX } else { x.into() }, ..Default::default() };
                    let ok = WriteFile(h, b.as_ptr(), y, &mut feitos, &mut o);
                    r(ok, feitos)
                }
                TAMANHO => r(SetFileInformationByHandle(h, 6, (&i64::from(x) as *const i64).cast(), 8), 0),
                VER_TAMANHO => {
                    let mut n = 0;
                    let ok = GetFileSizeEx(h, &mut n);
                    r(ok, n as u32)
                }
                ATRIBUTOS => match GetFileAttributesW(p) {
                    u32::MAX => r(0, 0),
                    a => (0, a & 0x37),
                },
                MUDAR_ATRIBUTOS => r(SetFileAttributesW(p, if x == 0 { 0x80 } else { x }), 0),
                EXCLUIR => r(DeleteFileW(p), 0),
                CRIAR_PASTA => r(CreateDirectoryW(p, null()), 0),
                REMOVER_PASTA => r(RemoveDirectoryW(p), 0),
                MOVER => r(MoveFileExW(p, self.largo(NOMES[x as usize]).as_ptr(), y), 0),
                CONDENAR => r(SetFileInformationByHandle(h, 4, (&u8::from(x != 0) as *const u8).cast(), 1), 0),
                LISTAR => {
                    let filtro = self.largo(&format!("{}\\*", NOMES[n as usize]));
                    let mut a: Achado = std::mem::zeroed();
                    let f = FindFirstFileW(filtro.as_ptr(), &mut a);
                    if f == RUIM {
                        return r(0, 0);
                    }
                    let mut v = Vec::new();
                    loop {
                        let n = a.nome.iter().position(|c| *c == 0).unwrap_or(260);
                        let n = String::from_utf16_lossy(&a.nome[..n]);
                        if n != "." && n != ".." {
                            v.push((n, a.atributos & 0x10 != 0));
                        }
                        if FindNextFileW(f, &mut a) == 0 {
                            break;
                        }
                    }
                    FindClose(f);
                    (0, resumo_da_lista(v))
                }
                TRAVAR | DESTRAVAR => {
                    let mut o = Sobreposto { pos: longo(x), ..Default::default() };
                    let (n, alto) = (longo(y) as u32, (longo(y) >> 32) as u32);
                    // 1: não esperar; 2: exclusiva.
                    let modo = 1 | if z != 0 { 2 } else { 0 };
                    r(if tipo == TRAVAR { LockFileEx(h, modo, 0, n, alto, &mut o) } else { UnlockFileEx(h, 0, n, alto, &mut o) }, 0)
                }
                VER_DATAS => {
                    let mut d = [0u64; 3];
                    let [a, b, c] = &mut d;
                    let ok = GetFileTime(h, a, b, c);
                    r(ok, resumo_das_datas(d))
                }
                MUDAR_DATAS => {
                    let [a, b, c] = [x, y, z].map(|i| DATAS[i as usize]);
                    r(SetFileTime(h, &a, &b, &c), 0)
                }
                _ => r(FlushFileBuffers(h), 0),
            }
        }
    }

    /// Deixa a pasta vazia de novo.
    pub fn limpar(&mut self) {
        // SAFETY: handles nossos, ou inválidos.
        self.h.drain(..).filter(|h| *h != RUIM).for_each(|h| unsafe { _ = CloseHandle(h) });
        for n in NOMES.iter().rev() {
            let p = self.largo(n);
            // SAFETY: caminhos dentro da nossa pasta temporária.
            unsafe {
                SetFileAttributesW(p.as_ptr(), 0x80);
                DeleteFileW(p.as_ptr());
            }
        }
        // Uma pasta pode ter mudado de nome com coisas dentro.
        _ = std::fs::remove_dir_all(&self.pasta);
        std::fs::create_dir(&self.pasta).expect("recriar a pasta de teste");
    }
}

pub fn sortear(s: &mut Sorte, abertos: u32) -> Op {
    let nome = |s: &mut Sorte| if s.ate(3) == 0 { s.ate(NOMES.len()) as u32 } else { [0, 1, 3, 4][s.ate(4)] };
    let h = |s: &mut Sorte| if abertos == 0 { 0 } else { abertos - 1 - (s.ate(4) as u32).min(abertos - 1) };
    let n = nome(s);
    let (g, r, w) = (h(s), 0x8000_0000u32, 0x4000_0000u32);
    // Poucos trechos, para as travas se cruzarem e as solturas acertarem.
    let trecho = |s: &mut Sorte| {
        let i = [0, 0, 1000, 1000, 2000, 500, 8000, 0xffff_fffe, 0xffff_fffd, u32::MAX][s.ate(10)];
        (i, [0, 1, 500, 1000, 1000, 1000, 3000, 0xffff_fffe, 0xffff_fffd, u32::MAX][s.ate(10)])
    };
    match s.ate(44) {
        39 | 40 => {
            let mut d = || [0, 0, 1, 2, 3, 4, 4, if s.ate(4) == 0 { 5 } else { 1 }][s.ate(8)];
            [MUDAR_DATAS, g, d(), d(), d(), 0]
        }
        41..=43 => [VER_DATAS, g, 0, 0, 0, 0],
        32..=35 => {
            let (i, n) = trecho(s);
            [TRAVAR, g, i, n, s.ate(2) as u32, 0]
        }
        36..=38 => {
            let (i, n) = trecho(s);
            [DESTRAVAR, g, i, n, 0, 0]
        }
        0..=9 => {
            let acesso = [r, w, r | w, r | w, 0, 0x1_0000, r | 0x1_0000, 4, 0x20, 0x1000_0000, 2, 1, 6][s.ate(13)];
            let comp = [7, 7, 7, 3, 1, 0, 2, 5][s.ate(8)];
            let disp = [1, 2, 3, 3, 4, 4, 5, 2, 4, 0][if s.ate(8) == 0 { 9 } else { s.ate(9) }];
            let mut f = if s.ate(3) == 0 { 0x0200_0000 } else { 0x80 };
            f |= [0, 0, 0, 0, 0, 1, 2, 4, 0x20, 0x0400_0000, 0x0400_0000, 0x0400_0001, 0x2000_0000, 0x2000_0000, 0x8000_0000, 0xa000_0000][s.ate(16)];
            [ABRIR, n, acesso, comp, disp, f]
        }
        10..=13 => [FECHAR, g, 0, 0, 0, 0],
        14 => [LER, g, s.ate(3000) as u32 * s.ate(2) as u32, s.ate(3000) as u32, 0, 0],
        // Setores inteiros, para as aberturas sem cache.
        15 => [LER, g, 512 * s.ate(8) as u32, 512 * s.ate(5) as u32, 0, 0],
        18 => [GRAVAR, g, 512 * s.ate(8) as u32, 512 * s.ate(5) as u32, 1 + s.ate(250) as u32, 0],
        16 | 17 => {
            let pos = if s.ate(4) == 0 { u32::MAX } else { s.ate(9000) as u32 };
            [GRAVAR, g, pos, s.ate(3000) as u32, 1 + s.ate(250) as u32, 0]
        }
        19 => [TAMANHO, g, s.ate(9000) as u32, 0, 0, 0],
        20 => [VER_TAMANHO, g, 0, 0, 0, 0],
        21 => [ATRIBUTOS, n, 0, 0, 0, 0],
        22 => [MUDAR_ATRIBUTOS, n, [0, 0, 1, 2, 4, 0x20, 0x21][s.ate(7)], 0, 0, 0],
        23 | 24 => [EXCLUIR, n, 0, 0, 0, 0],
        25 | 26 => [CRIAR_PASTA, [3, 5, 8, 3][s.ate(4)], 0, 0, 0, 0],
        27 => [REMOVER_PASTA, [3, 5, 8, 0][s.ate(4)], 0, 0, 0, 0],
        28 | 29 => [MOVER, n, nome(s), s.ate(2) as u32, 0, 0],
        30 => [CONDENAR, g, s.ate(3).min(1) as u32, 0, 0, 0],
        _ => {
            if s.ate(2) == 0 {
                [LISTAR, [3, 5, 8, 0][s.ate(4)], 0, 0, 0, 0]
            } else {
                [DESCARREGAR, g, 0, 0, 0, 0]
            }
        }
    }
}

/// Roda nos dois lados até a primeira diferença. Devolve as respostas do Windows e a nossa que
/// não bateu.
fn comparar(w: &mut Windows, f: Formato, ops: &[Op]) -> (Vec<Resposta>, Option<Resposta>) {
    let mut n = Nosso::novo(f);
    let mut visto = Vec::new();
    let mut ruim = None;
    for o in ops {
        let (nosso, dele) = (n.fazer(o), w.fazer(o));
        // Diferença conhecida: usar como pasta o nome de um arquivo marcado para sair dá 5 no
        // Windows, mas 183 ou 267 se ele mudou de nome depois de aberto. Damos sempre 5.
        if nosso.0 == 5 && matches!((o[0], dele.0), (CRIAR_PASTA, 183) | (LISTAR | REMOVER_PASTA, 267)) {
            break;
        }
        visto.push(dele);
        if nosso != dele {
            ruim = Some(nosso);
            break;
        }
    }
    w.limpar();
    (visto, ruim)
}

/// Compara e, com `arquivo`, grava as operações e as respostas para o nosso kernel repetir.
pub fn rodar(total: u64, semente: u64, arquivo: Option<&str>) -> bool {
    let pasta = std::env::temp_dir().join(format!("basculante-{}", std::process::id()));
    let mut w = Windows::novo(pasta.to_str().expect("caminho comum"));
    let mut saida = Vec::new();
    let mut diferentes = 0;
    for i in 0..total {
        let f = if i % 2 == 0 { Formato::Fat32 } else { Formato::ExFat };
        let mut s = Sorte(semente * 1_000_003 + i);
        let mut abertos = 0;
        let mut ops: Vec<Op> = Vec::new();
        for _ in 0..60 {
            let o = sortear(&mut s, abertos);
            abertos += u32::from(o[0] == ABRIR);
            ops.push(o);
        }
        let (visto, ruim) = comparar(&mut w, f, &ops);
        if ruim.is_none() {
            saida.push([u32::MAX; 8]);
            saida.extend(ops.iter().zip(&visto).map(|(o, v)| [o[0], o[1], o[2], o[3], o[4], o[5], v.0, v.1]));
            continue;
        }
        // Tira o que não faz falta para a diferença aparecer. Tirar uma abertura muda o número das
        // seguintes, então ela vira uma que nunca dá certo.
        ops.truncate(visto.len());
        let ultima = ops[ops.len() - 1];
        for k in (0..ops.len() - 1).rev() {
            let antes = ops.clone();
            if ops[k][0] == ABRIR {
                ops[k] = [ABRIR, 11, 0, 0, 3, 0];
            } else {
                ops.remove(k);
            }
            let (v, r) = comparar(&mut w, f, &ops);
            if r.is_none() || v.len() != ops.len() || ops[ops.len() - 1] != ultima {
                ops = antes;
            }
        }
        let (visto, ruim) = comparar(&mut w, f, &ops);
        println!("DIFERENÇA no sorteio {i} ({f:?})");
        for (o, v) in ops.iter().zip(&visto).filter(|x| x.0 != &[ABRIR, 11, 0, 0, 3, 0]) {
            println!("  {:<60} -> {v:?}", mostrar(o));
        }
        println!("  nosso: {ruim:?}");
        diferentes += 1;
        if diferentes >= 6 {
            break;
        }
    }
    _ = std::fs::remove_dir_all(&pasta);
    if let Some(a) = arquivo.filter(|_| diferentes == 0) {
        let mut b = Vec::new();
        for v in saida.iter().flatten() {
            let mut v = *v;
            while v > 127 {
                b.push(v as u8 | 128);
                v >>= 7;
            }
            b.push(v as u8);
        }
        std::fs::write(a, &b).expect("gravar o rastro");
        println!("{} operações gravadas ({} bytes)", saida.len(), b.len());
    }
    diferentes == 0
}
