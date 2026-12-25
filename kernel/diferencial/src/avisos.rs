//! Avisos de mudança em pasta (Microsoft Learn, `ReadDirectoryChangesW`), em uma pasta temporária
//! nossa.

use crate::arquivos::{mostrar, sortear, Nosso, Op, Resposta, Windows, ABRIR};
use crate::operacoes::Sorte;
use basculante_comum::arquivos::{Disposicao, ACEITA_PASTA};
use basculante_comum::volume::Formato;
use std::ffi::c_void;
use std::ptr::{null, null_mut};

type H = usize;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Sobreposto {
    situacao: usize,
    feitos: usize,
    pos: u64,
    evento: H,
}

#[allow(clashing_extern_declarations, improper_ctypes)]
#[link(name = "kernel32")]
extern "system" {
    fn CreateFileW(n: *const u16, acesso: u32, comp: u32, s: *const c_void, d: u32, f: u32, m: H) -> H;
    fn CloseHandle(h: H) -> i32;
    fn WriteFile(h: H, b: *const u8, n: u32, feitos: *mut u32, o: *mut Sobreposto) -> i32;
    fn SetFileInformationByHandle(h: H, qual: u32, b: *const c_void, n: u32) -> i32;
    fn SetFileAttributesW(n: *const u16, a: u32) -> i32;
    fn DeleteFileW(n: *const u16) -> i32;
    fn CreateDirectoryW(n: *const u16, s: *const c_void) -> i32;
    fn RemoveDirectoryW(n: *const u16) -> i32;
    fn MoveFileExW(a: *const u16, b: *const u16, f: u32) -> i32;
    fn FlushFileBuffers(h: H) -> i32;
    fn ReadDirectoryChangesW(h: H, b: *mut u32, n: u32, arvore: i32, filtro: u32, feitos: *mut u32, o: *mut Sobreposto, f: usize) -> i32;
    fn GetOverlappedResult(h: H, o: *mut Sobreposto, n: *mut u32, espera: i32) -> i32;
    fn CancelIoEx(h: H, o: *mut Sobreposto) -> i32;
    fn CreateEventW(a: *const c_void, manual: i32, sinal: i32, nome: *const u16) -> H;
    fn WaitForSingleObject(h: H, ms: u32) -> u32;
    fn GetLastError() -> u32;
}

fn codigo(ok: i32) -> u32 {
    // SAFETY: só lê o último erro desta thread.
    if ok != 0 { 0 } else { unsafe { GetLastError() } }
}

/// Um handle de pasta com um pedido por vez. A memória não muda de lugar.
struct Vigia {
    h: H,
    o: Box<Sobreposto>,
    b: Box<[u32; 4096]>,
    n: u32,
    arvore: bool,
    filtro: u32,
    pendente: bool,
}

impl Vigia {
    fn novo(caminho: &[u16], arvore: bool, filtro: u32, n: u32) -> Self {
        // SAFETY: caminho com zero no fim.
        let (h, evento) = unsafe {
            (CreateFileW(caminho.as_ptr(), 1, 7, null(), 3, 0x4200_0000, 0), CreateEventW(null(), 1, 0, null()))
        };
        assert!(h != usize::MAX, "abrir a pasta");
        Vigia { h, o: Box::new(Sobreposto { evento, ..Default::default() }), b: Box::new([0; 4096]), n, arvore, filtro, pendente: false }
    }

    fn pedir(&mut self) -> u32 {
        // SAFETY: a memória e a estrutura vivem em caixas até o pedido terminar.
        let r = unsafe {
            codigo(ReadDirectoryChangesW(self.h, self.b.as_mut_ptr(), self.n, self.arvore.into(), self.filtro, null_mut(), &mut *self.o, 0))
        };
        self.pendente = r == 0;
        r
    }

    /// O resultado do pedido, se já veio: código e itens.
    fn colher(&mut self) -> Option<(u32, Vec<(u32, String)>)> {
        if !self.pendente {
            return None;
        }
        let mut n = 0;
        // SAFETY: a estrutura é a do pedido.
        let r = unsafe {
            if WaitForSingleObject(self.o.evento, 0) != 0 {
                return None;
            }
            codigo(GetOverlappedResult(self.h, &mut *self.o, &mut n, 0))
        };
        self.pendente = false;
        let mut v = Vec::new();
        if r == 0 && n > 0 {
            let mut i = 0;
            loop {
                let letras = self.b[i + 2] as usize / 2;
                let nome: Vec<u16> = (0..letras).map(|k| (self.b[i + 3 + k / 2] >> (16 * (k % 2))) as u16).collect();
                v.push((self.b[i + 1], String::from_utf16_lossy(&nome)));
                if self.b[i] == 0 {
                    break;
                }
                i += self.b[i] as usize / 4;
            }
        }
        Some((r, v))
    }

    /// Tudo o que há, pedindo de novo até ficar pendente.
    fn esvaziar(&mut self) -> Vec<(u32, String)> {
        let mut v = Vec::new();
        loop {
            if !self.pendente {
                let r = self.pedir();
                if r != 0 {
                    v.push((1000 + r, String::new()));
                    return v;
                }
            }
            match self.colher() {
                None => return v,
                Some((0, x)) if !x.is_empty() => v.extend(x),
                Some((r, _)) => {
                    v.push((2000 + r, String::new()));
                    if r != 0 {
                        return v;
                    }
                }
            }
        }
    }
}

impl Drop for Vigia {
    fn drop(&mut self) {
        // SAFETY: handles nossos; o pedido termina antes de a memória sumir.
        unsafe {
            if self.pendente {
                CancelIoEx(self.h, &mut *self.o);
                GetOverlappedResult(self.h, &mut *self.o, &mut 0, 1);
            }
            CloseHandle(self.h);
            CloseHandle(self.o.evento);
        }
    }
}

/// Lê os itens no formato do Windows.
fn itens(b: &[u8]) -> Vec<(u32, String)> {
    let v = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    let (mut r, mut i) = (Vec::new(), 0);
    while !b.is_empty() {
        let nome: Vec<u16> = b[i + 12..][..v(i + 8) as usize].chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        r.push((v(i + 4), String::from_utf16_lossy(&nome)));
        if v(i) == 0 {
            break;
        }
        i += v(i) as usize;
    }
    r
}

const MUDAR_ATRIBUTOS: u32 = 7;
const CRIAR_PASTA: u32 = 9;
const MOVER: u32 = 11;
const REMOVER_PASTA: u32 = 10;
type Lista = Vec<(u32, String)>;
/// Pasta, com subpastas ou não, e filtro.
type Quem = (&'static str, bool, u32);

/// As pastas que há, em minúsculas, só listando: perguntar por um arquivo o abre por um instante, e
/// isso já solta o aviso do tamanho dele.
fn pastas(raiz: &str, dentro: &str, v: &mut Vec<String>) {
    let Ok(lista) = std::fs::read_dir(format!("{raiz}\\{dentro}")) else { return };
    for i in lista.flatten().filter(|i| i.file_type().is_ok_and(|t| t.is_dir())) {
        let c = format!("{dentro}{}{}", if dentro.is_empty() { "" } else { "\\" }, i.file_name().to_string_lossy().to_lowercase());
        pastas(raiz, &c, v);
        v.push(c);
    }
}

/// Faz as operações nos dois lados até os avisos ou as respostas serem diferentes.
fn comparar(pasta: &str, quem: &[Quem], ops: &[Op]) -> (usize, Option<String>) {
    let (mut w, mut n) = (Windows::novo(pasta), Nosso::novo(Formato::ExFat));
    let p: Op = [CRIAR_PASTA, 3, 0, 0, 0, 0];
    w.fazer(&p);
    n.fazer(&p);
    let largo = |c: &str| -> Vec<u16> { format!("{pasta}\\{c}").encode_utf16().chain([0]).collect() };
    let mut deles: Vec<Vigia> = quem.iter().map(|q| Vigia::novo(&largo(q.0), q.1, q.2, 16384)).collect();
    deles.iter_mut().for_each(|v| assert_eq!(v.pedir(), 0));
    let nossos: Vec<u32> = quem.iter().map(|q| {
        let (a, _) = n.a.abrir(q.0, 1, 7, Disposicao::AbrirExistente, ACEITA_PASTA).expect("abrir a pasta");
        n.a.vigiar(a, 16384, q.2, q.1).expect("vigiar");
        a
    }).collect();
    let mut r = None;
    let mut feitas = 0;
    for o in ops {
        let mut eram = Vec::new();
        pastas(pasta, "", &mut eram);
        let (nosso, dele): (Resposta, Resposta) = (n.fazer(o), w.fazer(o));
        if nosso != dele {
            // As respostas são comparadas no modo `arquivos`; aqui só interessam os avisos.
            break;
        }
        feitas += 1;
        // As de antes e as de agora.
        pastas(pasta, "", &mut eram);
        for (i, q) in quem.iter().enumerate() {
            // Uma pasta em FAT32 ou exFAT não tem data nem tamanho que mudem com o que há dentro.
            let vale = |(a, c): &(u32, String)| {
                let inteiro = if q.0.is_empty() { c.clone() } else { format!("{}\\{c}", q.0) };
                // Com a data de criação no filtro, trocar de nome avisa quando o Windows devolve ao
                // arquivo a data de outro que tinha este nome há pouco.
                *a != 3 || o[0] == MUDAR_ATRIBUTOS && q.2 == 4
                    || !(o[0] == MOVER && q.2 & 0x40 != 0) && o[0] != REMOVER_PASTA && !eram.contains(&inteiro.to_lowercase())
            };
            let mut meu: Lista = Vec::new();
            loop {
                match n.a.colher_avisos(nossos[i], 16384) {
                    Ok(None) => break,
                    Ok(Some(b)) => meu.extend(itens(&b)),
                    Err(e) => {
                        meu.push((1000 + e.codigo(), String::new()));
                        break;
                    }
                }
            }
            meu.retain(vale);
            let mut visto: Lista = deles[i].esvaziar();
            visto.retain(vale);
            if visto != meu {
                std::thread::sleep(std::time::Duration::from_millis(10));
                visto.extend(deles[i].esvaziar());
                visto.retain(vale);
            }
            // Depois de removida, o Windows responde 5 no pedido pendente ou no seguinte.
            visto.iter_mut().filter(|x| x.0 == 2005).for_each(|x| x.0 = 1005);
            visto.dedup();
            if visto != meu {
                r = Some(format!("{q:x?}\n    Windows {visto:?}\n    nosso   {meu:?}"));
                break;
            }
        }
        if r.is_some() {
            break;
        }
    }
    drop(deles);
    w.limpar();
    (feitas, r)
}

pub fn rodar(total: u64, semente: u64) -> bool {
    let pasta = std::env::temp_dir().join(format!("basculante-avisos-{}", std::process::id()));
    let pasta = pasta.to_str().expect("caminho comum");
    let (mut diferentes, mut feitas) = (0, 0);
    for i in 0..total {
        let mut s = Sorte(semente * 1_000_003 + i);
        let filtro = |s: &mut Sorte| if s.ate(2) == 0 { 0x15f } else { [1, 2, 4, 8, 0x10][s.ate(5)] };
        let quem = [("", s.ate(3) > 0, filtro(&mut s)), (["", "p"][s.ate(2)], s.ate(2) == 0, filtro(&mut s))];
        let mut abertos = 0;
        let mut ops: Vec<Op> = Vec::new();
        for _ in 0..50 {
            let o = sortear(&mut s, abertos);
            abertos += u32::from(o[0] == ABRIR);
            ops.push(o);
        }
        let (n, r) = comparar(pasta, &quem, &ops);
        feitas += n;
        if r.is_none() {
            continue;
        }
        // Tira o que não faz falta; uma abertura vira uma que nunca dá certo.
        ops.truncate(n);
        for k in (0..ops.len() - 1).rev() {
            let antes = ops.clone();
            if ops[k][0] == ABRIR { ops[k] = [ABRIR, 11, 0, 0, 3, 0] } else { _ = ops.remove(k) }
            let (n, r) = comparar(pasta, &quem, &ops);
            if r.is_none() || n != ops.len() {
                ops = antes;
            }
        }
        println!("DIFERENÇA no sorteio {i}");
        ops.iter().filter(|o| **o != [ABRIR, 11, 0, 0, 3, 0]).for_each(|o| println!("  {}", mostrar(o)));
        println!("  {}", comparar(pasta, &quem, &ops).1.unwrap_or_default());
        diferentes += 1;
        if diferentes >= 10 {
            break;
        }
    }
    _ = std::fs::remove_dir_all(pasta);
    println!("{feitas} operações");
    diferentes == 0
}

/// Os avisos que vêm sozinhos, sem ninguém fazer mais nada.
fn demora(pasta: &str) {
    use std::io::{Seek, SeekFrom, Write};
    use std::os::windows::io::AsRawHandle;
    #[link(name = "kernel32")]
    #[allow(clashing_extern_declarations)]
    extern "system" {
        fn CreateFileMappingW(h: usize, s: *const c_void, p: u32, alto: u32, baixo: u32, n: *const u16) -> usize;
        fn MapViewOfFile(h: usize, a: u32, alto: u32, baixo: u32, n: usize) -> *mut u8;
        fn UnmapViewOfFile(e: *const u8) -> i32;
    }
    const CASOS: [&str; 6] = ["gravar", "com buraco", "mudar o tamanho e gravar", "pela memória, aberto", "pela memória, solto", "pela memória, sem soltar"];
    let mut guardados = Vec::new();
    let mut vigias = Vec::new();
    for (i, _) in CASOS.iter().enumerate() {
        let p = format!("{pasta}\\d{i}");
        std::fs::create_dir_all(&p).expect("pasta");
        let f = format!("{p}\\f");
        if i >= 3 {
            std::fs::write(&f, [1; 5000]).expect("arquivo");
        }
        let mut h = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&f).expect("abrir");
        let largo: Vec<u16> = p.encode_utf16().chain([0]).collect();
        let mut v: Vec<(u32, Vigia)> = [8, 0x10].map(|f| (f, Vigia::novo(&largo, false, f, 4096))).into();
        v.iter_mut().for_each(|v| assert_eq!(v.1.pedir(), 0));
        vigias.push((i, v));
        match i {
            0 => _ = h.write(&[2; 200]),
            1 => {
                h.seek(SeekFrom::Start(9000)).expect("posição");
                _ = h.write(&[2; 200]);
            }
            2 => {
                h.set_len(300).expect("tamanho");
                _ = h.write(&[2; 500]);
            }
            // SAFETY: a visão tem 5000 bytes e só é usada aqui.
            _ => unsafe {
                let s = CreateFileMappingW(h.as_raw_handle() as usize, null(), 4, 0, 0, null());
                let e = MapViewOfFile(s, 6, 0, 0, 0);
                *e.add(3) = 9;
                if i < 5 {
                    UnmapViewOfFile(e);
                    CloseHandle(s);
                }
            },
        }
        if i != 4 {
            guardados.push(h);
        }
    }
    let inicio = std::time::Instant::now();
    while inicio.elapsed().as_millis() < 8000 {
        for (i, v) in &mut vigias {
            for (f, v) in v {
                for x in v.esvaziar() {
                    println!("sozinho, {}: filtro {f:#x} em {} ms: {x:?}", CASOS[*i], inicio.elapsed().as_millis());
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    drop(guardados);
    for (i, v) in &mut vigias {
        for (f, v) in v {
            v.esvaziar().iter().for_each(|x| println!("sozinho, {}: filtro {f:#x} ao fechar: {x:?}", CASOS[*i]));
        }
    }
}

const RW: u32 = 0xc000_0000;
const R: u32 = 0x8000_0000;
const FECHA: fn(u32) -> Op = |h| [1, h, 0, 0, 0, 0];
const GRAVA: Op = [3, 0, 0, 200, 1, 0];
const AO_FECHAR: u32 = 0x0400_0080;

/// Abre "b": acesso, divisão, disposição e opções.
fn abre(a: u32, c: u32, d: u32, f: u32) -> Op {
    [ABRIR, 1, a, c, d, f]
}

/// Aberturas que dão certo ou são barradas com uma gravação ainda por avisar, e arquivos que saem.
fn de_abertura() -> Vec<(String, Vec<Op>)> {
    let mut v: Vec<(String, Vec<Op>)> = Vec::new();
    // Como o arquivo nasce, e a segunda abertura.
    for (nome, primeira, outras) in [
        ("comum", abre(RW, 7, 1, 0x80), vec![
            abre(R, 7, 3, 0x2000_0080), abre(RW, 7, 3, 0x2000_0080), abre(0x100, 7, 3, 0x2000_0080), abre(R, 7, 3, 0x8000_0080),
            abre(RW, 7, 3, 0x8000_0080), abre(R, 7, 3, AO_FECHAR), abre(0x1_0001, 1, 3, 0x80), abre(0x1_0000, 1, 3, 0x80),
            abre(0x20, 0, 3, 0x80), abre(0x100, 0, 3, 0x80), abre(1, 1, 3, AO_FECHAR), abre(R, 1, 3, 0x2000_0080), abre(0x4_0001, 1, 3, 0x80),
            abre(R, 1, 4, 0x80),
        ]),
        ("não divide exclusão", abre(RW, 3, 1, 0x80), vec![abre(0x1_0000, 7, 3, 0x80), abre(0x1_0001, 7, 3, 0x80), abre(1, 7, 3, AO_FECHAR), abre(R, 7, 3, 0x80)]),
        ("não divide leitura", abre(RW, 2, 1, 0x80), vec![abre(R, 7, 3, 0x80), abre(RW, 7, 3, 0x80)]),
        ("oculto", abre(RW, 7, 1, 0x82), vec![abre(R, 7, 2, 0x80), abre(RW, 7, 2, 0x80), abre(R, 7, 2, 0x82), abre(R, 1, 2, 0x80), abre(RW, 7, 5, 0x80)]),
        ("só leitura", abre(RW, 7, 1, 0x81), vec![
            abre(RW, 7, 3, 0x80), abre(R, 7, 3, 0x80), abre(R, 7, 2, 0x80), abre(RW, 7, 5, 0x80), abre(R, 7, 3, AO_FECHAR), abre(0x1_0000, 7, 3, 0x80),
        ]),
    ] {
        for o in outras {
            v.push((format!("{nome}, {}", mostrar(&o)), vec![primeira, GRAVA, o, FECHA(0), FECHA(1)]));
        }
    }
    let (some, le) = (abre(RW, 7, 1, AO_FECHAR), abre(R, 7, 3, 0x80));
    let (marca, desmarca): (Op, Op) = ([12, 0, 1, 0, 0, 0], [12, 0, 0, 0, 0, 0]);
    let mais: Op = [3, 0, 200, 300, 1, 0];
    let guarda: Op = [14, 0, 0, 0, 0, 0];
    let (a, b) = (abre(RW | 0x1_0000, 7, 1, 0x80), abre(R, 7, 3, AO_FECHAR));
    for (nome, ops) in [
        ("some ao fechar", vec![some, GRAVA, FECHA(0)]),
        ("some ao fechar, com outra", vec![some, le, GRAVA, FECHA(0), FECHA(1)]),
        ("some ao fechar, outra antes", vec![some, le, GRAVA, FECHA(1), FECHA(0)]),
        ("outra some, esta gravou", vec![a, b, GRAVA, FECHA(1), FECHA(0)]),
        ("outra some, esta fecha antes", vec![a, b, GRAVA, FECHA(0), FECHA(1)]),
        ("some, guarda e fecha", vec![some, GRAVA, guarda, mais, FECHA(0)]),
        ("marca, grava, fecha", vec![a, marca, GRAVA, FECHA(0)]),
        ("grava, marca, fecha", vec![a, GRAVA, marca, FECHA(0)]),
        ("grava, marca, guarda, fecha", vec![a, GRAVA, marca, guarda, FECHA(0)]),
        ("grava, marca, desmarca, fecha", vec![a, GRAVA, marca, desmarca, FECHA(0)]),
        ("grava, marca, outra fecha", vec![a, le, GRAVA, marca, FECHA(1), FECHA(0)]),
        ("grava, marca, fecha, outra fecha", vec![a, le, GRAVA, marca, FECHA(0), FECHA(1)]),
        ("marca, tamanho", vec![a, marca, [4, 0, 100, 0, 0, 0], FECHA(0)]),
        ("marca, atributos", vec![a, marca, [7, 1, 2, 0, 0, 0], FECHA(0)]),
        ("marca, datas", vec![a, marca, [18, 0, 1, 1, 1, 0], FECHA(0)]),
        ("esvazia o vazio", vec![a, FECHA(0), abre(RW, 7, 5, 0x80), FECHA(1)]),
        ("esvazia o vazio sem o bit", vec![a, FECHA(0), [7, 1, 0, 0, 0, 0], abre(RW, 7, 5, 0x80), FECHA(1)]),
        ("esvazia o cheio sem o bit", vec![a, GRAVA, FECHA(0), [7, 1, 0, 0, 0, 0], abre(RW, 7, 5, 0x80), FECHA(1)]),
    ] {
        v.push((nome.into(), ops));
    }
    v
}

/// Datas ditas, repetidas e congeladas.
fn de_datas() -> Vec<(String, Vec<Op>)> {
    let (a, b) = (abre(RW, 7, 1, 0x80), abre(RW, 7, 3, 0x80));
    let datas = |h: u32, d: [u32; 3]| -> Op { [18, h, d[0], d[1], d[2], 0] };
    let mut v = Vec::new();
    for d in [[1, 0, 0], [0, 1, 0], [0, 0, 1], [1, 1, 1], [4, 0, 0], [0, 4, 0], [0, 0, 4], [0, 0, 0], [4, 4, 4], [1, 0, 4], [1, 4, 0]] {
        v.push((format!("datas {d:?} duas vezes"), vec![a, datas(0, d), datas(0, d), FECHA(0)]));
        v.push((format!("datas {d:?} por duas aberturas"), vec![a, b, datas(0, d), datas(1, d), FECHA(0), FECHA(1)]));
        v.push((format!("datas {d:?}, grava"), vec![a, datas(0, d), GRAVA, FECHA(0)]));
        v.push((format!("grava, datas {d:?}"), vec![a, GRAVA, datas(0, d), FECHA(0)]));
        v.push((format!("datas {d:?}, grava, as mesmas"), vec![a, datas(0, d), GRAVA, datas(0, d), FECHA(0)]));
        v.push((format!("datas {d:?}, a outra grava"), vec![a, b, datas(1, d), GRAVA, FECHA(0), FECHA(1)]));
        v.push((format!("datas {d:?}, tamanho"), vec![a, datas(0, d), [4, 0, 300, 0, 0, 0], FECHA(0)]));
    }
    v
}

/// O que recebe quem acompanha uma pasta que é marcada para sair.
fn pasta_marcada(pasta: &str) {
    let largo: Vec<u16> = format!("{pasta}\\m").encode_utf16().chain([0]).collect();
    for passos in ["marca", "marca desmarca", "marca desmarca marca", "marca fecha", "com-aviso marca", "some fecha", "marca desmarca nada nada com-aviso"] {
        std::fs::create_dir_all(format!("{pasta}\\m")).expect("pasta");
        let mut v = Vigia::novo(&largo, true, 0x15f, 4096);
        assert_eq!(v.pedir(), 0);
        print!("pasta marcada:");
        // SAFETY: caminho e handle nossos.
        unsafe {
            let f = if passos.starts_with("some") { 0x0600_0000 } else { 0x0200_0000 };
            let h = CreateFileW(largo.as_ptr(), 0x1_0001, 7, null(), 3, f, 0);
            for p in passos.split(' ') {
                let r = match p {
                    "marca" | "desmarca" => codigo(SetFileInformationByHandle(h, 4, (&u8::from(p == "marca") as *const u8).cast(), 1)),
                    "fecha" => codigo(CloseHandle(h)),
                    "com-aviso" => {
                        let c = format!("{pasta}\\m\\x");
                        std::fs::write(&c, "").and_then(|()| std::fs::remove_file(&c)).expect("arquivo");
                        0
                    }
                    _ => 0,
                };
                std::thread::sleep(std::time::Duration::from_millis(5));
                print!(" {p} {r} {:?};", v.esvaziar());
            }
            let outra = CreateFileW(largo.as_ptr(), 1, 7, null(), 3, 0x4200_0000, 0);
            println!(" abrir de novo {}", if outra == usize::MAX { GetLastError() } else { 0 });
            if outra != usize::MAX {
                CloseHandle(outra);
            }
            if !passos.ends_with("fecha") {
                CloseHandle(h);
            }
        }
        drop(v);
        _ = std::fs::remove_dir_all(format!("{pasta}\\m"));
    }
}

/// Mostra os avisos de casos curtos, cada um repetido, para achar o que decide cada aviso.
pub fn casos() {
    let pasta = std::env::temp_dir().join(format!("basculante-avisos-{}", std::process::id()));
    let pasta = pasta.to_str().expect("caminho comum");
    let largo: Vec<u16> = pasta.encode_utf16().chain([0]).collect();
    let (tam, gravar, fechar): (Op, Op, Op) = ([4, 0, 300, 0, 0, 0], [3, 0, 200, 78, 1, 0], [1, 0, 0, 0, 0, 0]);
    let mut casos: Vec<(String, Vec<Op>)> = Vec::new();
    let no_comeco: Op = [3, 0, 0, 200, 1, 0];
    let antes: [(&str, Vec<Op>); 6] = [
        ("tamanho", vec![tam]),
        ("gravar no começo", vec![no_comeco]),
        ("gravar com buraco", vec![gravar]),
        ("duas vezes", vec![no_comeco, [3, 0, 200, 78, 1, 0]]),
        ("guardado, por cima", vec![no_comeco, [14, 0, 0, 0, 0, 0], [3, 0, 0, 100, 2, 0]]),
        ("guardado, e cresce", vec![no_comeco, [14, 0, 0, 0, 0, 0], [3, 0, 200, 100, 2, 0]]),
    ];
    for (nome, muda) in &antes {
        for (outra, o) in [
            ("fechar", fechar),
            ("excluir", [8, 1, 0, 0, 0, 0]),
            ("ver atributos", [6, 1, 0, 0, 0, 0]),
            ("mudar atributos", [7, 1, 2, 0, 0, 0]),
            ("abrir sem acesso", abre(0, 7, 3, 0x80)),
            ("abrir só para excluir", abre(0x1_0000, 7, 3, 0x80)),
            ("abrir para ler", abre(0x8000_0000, 7, 3, 0x80)),
            ("abrir para ler, em uso", abre(0x8000_0000, 1, 3, 0x80)),
            ("abrir rw", abre(RW, 7, 3, 0x80)),
            ("abrir rw, em uso", abre(RW, 1, 3, 0x80)),
            ("abrir w", abre(0x4000_0000, 7, 3, 0x80)),
            ("abrir para gravar dados", abre(2, 7, 3, 0x80)),
            ("abrir para acrescentar", abre(4, 7, 3, 0x80)),
            ("abrir para gravar atributos", abre(0x100, 7, 3, 0x80)),
            ("abrir sempre", abre(RW, 7, 4, 0x80)),
            ("abrir por cima", abre(RW, 7, 2, 0x80)),
            ("abrir por cima, em uso", abre(RW, 1, 2, 0x80)),
            ("abrir por cima, ler, em uso", abre(0x8000_0000, 1, 2, 0x80)),
            ("esvaziar", abre(RW, 7, 5, 0x80)),
            ("esvaziar, em uso", abre(RW, 1, 5, 0x80)),
            ("criar novo, já existe", abre(RW, 7, 1, 0x80)),
            ("mover", [MOVER, 1, 2, 0, 0, 0]),
            ("ver datas", [17, 0, 0, 0, 0, 0]),
            ("mudar datas", [18, 0, 1, 1, 1, 0]),
            ("ver tamanho", [5, 0, 0, 0, 0, 0]),
            ("ler", [2, 0, 0, 10, 0, 0]),
            ("gravar por cima", [3, 0, 0, 100, 5, 0]),
            ("gravar mais", [3, 0, 200, 200, 5, 0]),
            ("gravar mais longe", [3, 0, 600, 100, 5, 0]),
            ("gravar muito mais longe", [3, 0, 9000, 100, 5, 0]),
            ("aumentar", [4, 0, 400, 0, 0, 0]),
            ("diminuir", [4, 0, 100, 0, 0, 0]),
            ("mesmo tamanho", [4, 0, 200, 0, 0, 0]),
            ("descarregar", [14, 0, 0, 0, 0, 0]),
            ("marcar para sair", [12, 0, 1, 0, 0, 0]),
            ("listar", [13, 8, 0, 0, 0, 0]),
            ("travar", [15, 0, 0, 10, 1, 0]),
        ] {
            let mut ops = vec![abre(RW, 7, 1, 0x80)];
            ops.extend(muda);
            ops.extend([o, fechar, [1, 1, 0, 0, 0, 0]]);
            casos.push((format!("{nome}, {outra}"), ops));
        }
    }
    for (nome, ops) in de_abertura().into_iter().chain(de_datas()) {
        casos.push((nome, ops));
    }
    // O acesso é avisado ou não conforme o relógio do Windows: não serve para comparar.
    let filtros = || FILTROS.iter().filter(|f| f.1 != 0x20).map(|f| (f.0, f.1 & !0x20));
    let mut iguais = 0;
    for (nome, ops) in &casos {
        let mut vistos: Vec<(String, u32)> = Vec::new();
        for _ in 0..3 {
            let mut w = Windows::novo(pasta);
            let mut v: Vec<Vigia> = filtros().map(|f| Vigia::novo(&largo, true, f.1, 16384)).collect();
            v.iter_mut().for_each(|v| assert_eq!(v.pedir(), 0));
            let mut t = String::new();
            for o in ops {
                t += &format!(" | {}", w.fazer(o).0);
                for (f, v) in filtros().zip(&mut v) {
                    // Só interessam as mudanças: os nomes são sempre avisados.
                    if v.esvaziar().iter().any(|x| x.0 == 3) {
                        t += &format!(" {}", f.0);
                    }
                }
            }
            drop(v);
            w.limpar();
            match vistos.iter_mut().find(|x| x.0 == t) {
                Some(x) => x.1 += 1,
                None => vistos.push((t, 1)),
            }
        }
        let mut n = Nosso::novo(Formato::ExFat);
        let v: Vec<u32> = filtros().map(|f| {
            let (a, _) = n.a.abrir("", 1, 7, Disposicao::AbrirExistente, ACEITA_PASTA).expect("abrir a pasta");
            n.a.vigiar(a, 16384, f.1, true).expect("vigiar");
            a
        }).collect();
        let mut nosso = String::new();
        for o in ops {
            nosso += &format!(" | {}", n.fazer(o).0);
            for (f, v) in filtros().zip(&v) {
                let mut tem = false;
                while let Ok(Some(b)) = n.a.colher_avisos(*v, 16384) {
                    tem |= itens(&b).iter().any(|x| x.0 == 3);
                }
                if tem {
                    nosso += &format!(" {}", f.0);
                }
            }
        }
        if vistos.len() == 1 && vistos[0].0 == nosso {
            iguais += 1;
            continue;
        }
        let deles = vistos.iter().map(|(t, n)| format!("\n    Windows {n}x{t}")).collect::<String>();
        println!("{nome}{deles}\n    nosso     {nosso}");
    }
    println!("{iguais} de {} casos iguais", casos.len());
    pasta_marcada(pasta);
    demora(pasta);
    _ = std::fs::remove_dir_all(pasta);
}

const FILTROS: [(&str, u32); 9] = [
    ("nome", 1), ("pasta", 2), ("atrib", 4), ("tam", 8), ("grav", 0x10), ("aces", 0x20), ("cria", 0x40), ("seg", 0x100), ("tudo", 0x17f),
];

/// Mostra o que o Windows avisa em cada passo, por filtro.
pub fn medir() {
    let pasta = std::env::temp_dir().join(format!("basculante-avisos-{}", std::process::id()));
    std::fs::create_dir(&pasta).expect("pasta temporária");
    let largo = |n: &str| -> Vec<u16> {
        format!("{}{}{n}", pasta.to_str().expect("caminho comum"), if n.is_empty() { "" } else { "\\" }).encode_utf16().chain([0]).collect()
    };
    let mut vigias: Vec<Vigia> = FILTROS.iter().map(|f| Vigia::novo(&largo(""), true, f.1, 16384)).collect();
    vigias.push(Vigia::novo(&largo(""), false, 0x17f, 16384));
    vigias.iter_mut().for_each(|v| assert_eq!(v.pedir(), 0));
    let mut h = 0;
    // SAFETY: caminhos dentro da nossa pasta e handles nossos.
    unsafe {
        let abrir = |n: &str, acesso: u32, d: u32, f: u32| CreateFileW(largo(n).as_ptr(), acesso, 7, null(), d, f, 0);
        let gravar = |h: H, pos: u64, n: u32| WriteFile(h, [1u8; 9000].as_ptr(), n, &mut 0, &mut Sobreposto { pos, ..Default::default() });
        let tamanho = |h: H, n: i64| SetFileInformationByHandle(h, 6, (&raw const n).cast(), 8);
        let sair = |h: H, sim: u8| SetFileInformationByHandle(h, 4, (&raw const sim).cast(), 1);
        type Passo<'a> = (&'a str, Box<dyn Fn(&mut H) + 'a>);
        let (rw, x) = (0xc000_0000u32, 0x80u32);
        let passos: Vec<Passo> = vec![
            ("criar pasta p", Box::new(|_| _ = CreateDirectoryW(largo("p").as_ptr(), null()))),
            ("criar a", Box::new(|h| *h = abrir("a", rw, 1, x))),
            ("gravar 10 em 0", Box::new(|h| _ = gravar(*h, 0, 10))),
            ("gravar 10 em 0 de novo", Box::new(|h| _ = gravar(*h, 0, 10))),
            ("gravar 10 em 10", Box::new(|h| _ = gravar(*h, 10, 10))),
            ("gravar 0", Box::new(|h| _ = gravar(*h, 0, 0))),
            ("descarregar", Box::new(|h| _ = FlushFileBuffers(*h))),
            ("gravar 9000 em 100", Box::new(|h| _ = gravar(*h, 100, 9000))),
            ("fechar", Box::new(|h| _ = CloseHandle(*h))),
            ("abrir e gravar 1", Box::new(|h| { *h = abrir("a", rw, 3, x); gravar(*h, 0, 1); })),
            ("fechar", Box::new(|h| _ = CloseHandle(*h))),
            ("abrir", Box::new(|h| *h = abrir("a", rw, 3, x))),
            ("diminuir", Box::new(|h| _ = tamanho(*h, 50))),
            ("aumentar", Box::new(|h| _ = tamanho(*h, 500))),
            ("mesmo tamanho", Box::new(|h| _ = tamanho(*h, 500))),
            ("fechar", Box::new(|h| _ = CloseHandle(*h))),
            ("abrir e fechar", Box::new(|_| _ = CloseHandle(abrir("a", rw, 3, x)))),
            ("atributo oculto", Box::new(|_| _ = SetFileAttributesW(largo("a").as_ptr(), 2))),
            ("o mesmo atributo", Box::new(|_| _ = SetFileAttributesW(largo("a").as_ptr(), 2))),
            ("atributo normal", Box::new(|_| _ = SetFileAttributesW(largo("a").as_ptr(), 0x80))),
            ("criar sempre por cima", Box::new(|h| *h = abrir("a", rw, 2, x))),
            ("fechar", Box::new(|h| _ = CloseHandle(*h))),
            ("esvaziar vazio", Box::new(|h| *h = abrir("a", rw, 5, x))),
            ("fechar", Box::new(|h| _ = CloseHandle(*h))),
            ("abrir sempre", Box::new(|_| _ = CloseHandle(abrir("a", rw, 4, x)))),
            ("mudar nome a b", Box::new(|_| _ = MoveFileExW(largo("a").as_ptr(), largo("b").as_ptr(), 0))),
            ("mudar nome b B", Box::new(|_| _ = MoveFileExW(largo("b").as_ptr(), largo("B").as_ptr(), 0))),
            ("mudar nome B B", Box::new(|_| _ = MoveFileExW(largo("B").as_ptr(), largo("B").as_ptr(), 0))),
            ("mover B p\\c", Box::new(|_| _ = MoveFileExW(largo("B").as_ptr(), largo("p\\c").as_ptr(), 0))),
            ("criar d", Box::new(|_| _ = CloseHandle(abrir("d", rw, 1, x)))),
            ("mover d por cima de p\\c", Box::new(|_| _ = MoveFileExW(largo("d").as_ptr(), largo("p\\c").as_ptr(), 1))),
            ("criar p\\d", Box::new(|_| _ = CloseHandle(abrir("p\\d", rw, 1, x)))),
            ("mover p\\d por cima de p\\c", Box::new(|_| _ = MoveFileExW(largo("p\\d").as_ptr(), largo("p\\c").as_ptr(), 1))),
            ("mudar pasta p q", Box::new(|_| _ = MoveFileExW(largo("p").as_ptr(), largo("q").as_ptr(), 0))),
            ("atributo da pasta q", Box::new(|_| _ = SetFileAttributesW(largo("q").as_ptr(), 2))),
            ("listar q", Box::new(|_| _ = std::fs::read_dir(pasta.join("q")).map(|d| d.count()))),
            ("ler q\\c", Box::new(|_| _ = std::fs::read(pasta.join("q\\c")))),
            ("excluir q\\c", Box::new(|_| _ = DeleteFileW(largo("q\\c").as_ptr()))),
            ("remover q", Box::new(|_| _ = RemoveDirectoryW(largo("q").as_ptr()))),
            ("criar e com excluir ao fechar", Box::new(|h| *h = abrir("e", rw | 0x1_0000, 1, 0x0400_0000))),
            ("fechar", Box::new(|h| _ = CloseHandle(*h))),
            ("criar f e marcar para sair", Box::new(|h| { *h = abrir("f", rw | 0x1_0000, 1, x); sair(*h, 1); })),
            ("fechar", Box::new(|h| _ = CloseHandle(*h))),
            ("criar g, excluir aberto", Box::new(|h| { *h = abrir("g", rw, 1, x); DeleteFileW(largo("g").as_ptr()); })),
            ("gravar no excluído", Box::new(|h| _ = gravar(*h, 0, 10))),
            ("fechar", Box::new(|h| _ = CloseHandle(*h))),
        ];
        for (nome, f) in &passos {
            f(&mut h);
            std::thread::sleep(std::time::Duration::from_millis(15));
            print!("{nome}:");
            for (i, v) in vigias.iter_mut().enumerate() {
                let x = v.esvaziar();
                if !x.is_empty() {
                    let q = FILTROS.get(i).map_or("só aqui", |f| f.0);
                    print!(" [{q}]");
                    x.iter().for_each(|(a, n)| print!(" {a}{n}"));
                }
            }
            println!();
        }
        drop(passos);

        // Pedidos, memória e limites.
        println!("filtro 0: {}", Vigia::novo(&largo(""), true, 0, 16384).pedir());
        println!("filtro 0x80: {}", Vigia::novo(&largo(""), true, 0x80, 16384).pedir());
        println!("filtro 0x1000: {}", Vigia::novo(&largo(""), true, 0x1000, 16384).pedir());
        println!("filtro 0x201: {}", Vigia::novo(&largo(""), true, 0x201, 16384).pedir());
        println!("memória 0: {}", Vigia::novo(&largo(""), true, 1, 0).pedir());
        println!("memória 10: {}", Vigia::novo(&largo(""), true, 1, 10).pedir());
        CloseHandle(abrir("arq", rw, 1, x));
        println!("em um arquivo: {}", Vigia::novo(&largo("arq"), true, 1, 4096).pedir());
        let sem = abrir("", 0x80, 3, 0x4200_0000);
        let mut o = Sobreposto::default();
        let mut b = [0u32; 256];
        println!("sem direito de listar: {}", codigo(ReadDirectoryChangesW(sem, b.as_mut_ptr(), 1024, 1, 1, null_mut(), &mut o, 0)));
        CloseHandle(sem);
        let novo = |n: &str| CloseHandle(abrir(n, rw, 1, x));
        // Itens de 12 + 2 letras, em 4.
        for tam in [12, 16, 20, 24, 28, 36, 44] {
            let mut v = Vigia::novo(&largo(""), true, 1, tam);
            v.pedir();
            novo(&format!("x{tam}"));
            let um = v.colher();
            novo(&format!("y{tam}"));
            novo(&format!("z{tam}"));
            let r = v.pedir();
            let dois = v.colher();
            novo(&format!("w{tam}"));
            let r2 = if v.pendente { 9999 } else { v.pedir() };
            println!("memória {tam}: {um:?} | {r} {dois:?} | {r2} {:?}", v.colher());
        }
        // O segundo pedido tem mais memória que o primeiro: quanto cabe entre os dois?
        let mut v = Vigia::novo(&largo(""), true, 1, 40);
        v.pedir();
        novo("m1");
        println!("primeiro com 40: {:?}", v.colher());
        for i in 2..6 {
            novo(&format!("m{i}"));
        }
        v.n = 4096;
        println!("depois com 4096: {} {:?}", v.pedir(), v.colher());
        // O filtro do segundo pedido.
        let mut v = Vigia::novo(&largo(""), false, 1, 4096);
        v.pedir();
        novo("n1");
        v.colher();
        (v.filtro, v.arvore) = (2, true);
        v.pedir();
        novo("n2");
        println!("filtro trocado de arquivo para pasta: arquivo novo {:?}", v.colher());
        // O que um só pedido entrega de uma operação com vários avisos, e avisos repetidos.
        let mut v = Vigia::novo(&largo(""), true, 0x17f, 4096);
        v.pedir();
        MoveFileExW(largo("n1").as_ptr(), largo("n3").as_ptr(), 0);
        println!("troca de nome em um pedido: {:?}", v.colher());
        println!("e no seguinte: {} {:?}", v.pedir(), v.colher());
        v.esvaziar();
        v.pendente = false;
        CancelIoEx(v.h, &mut *v.o);
        for _ in 0..3 {
            SetFileAttributesW(largo("n3").as_ptr(), 2);
            SetFileAttributesW(largo("n3").as_ptr(), 0x80);
        }
        let h = abrir("n3", rw, 3, x);
        for _ in 0..3 {
            gravar(h, 0, 10);
            FlushFileBuffers(h);
        }
        novo("n4");
        gravar(h, 0, 10);
        CloseHandle(h);
        println!("sem pedido no ar: {} {:?}", v.pedir(), v.colher());
        // Memória do pedido menor que o que juntou.
        let mut v = Vigia::novo(&largo(""), true, 1, 4096);
        v.pedir();
        novo("k1");
        v.colher();
        novo("k2");
        novo("k3");
        v.n = 20;
        println!("pedido menor que o que juntou: {} {:?}", v.pedir(), v.colher());
        println!("e o seguinte: {} {:?}", v.pedir(), v.colher());
        v.n = 0;
        // Dois pedidos no mesmo handle.
        let mut v = Vigia::novo(&largo(""), true, 1, 4096);
        v.pedir();
        let mut o = Sobreposto { evento: CreateEventW(null(), 1, 0, null()), ..Default::default() };
        println!("segundo pedido: {}", codigo(ReadDirectoryChangesW(v.h, b.as_mut_ptr(), 1024, 1, 1, null_mut(), &mut o, 0)));
        novo("o1");
        let mut n = 0;
        println!("primeiro {:?}; segundo {}", v.colher(), codigo(GetOverlappedResult(v.h, &mut o, &mut n, 0)));
        novo("o2");
        println!("segundo depois de outra mudança: {} {n}", codigo(GetOverlappedResult(v.h, &mut o, &mut n, 0)));
        // Cancelar e mudar no meio.
        let mut v = Vigia::novo(&largo(""), true, 1, 4096);
        v.pedir();
        CancelIoEx(v.h, &mut *v.o);
        println!("cancelado: {:?}", v.colher());
        novo("r1");
        println!("mudança depois de cancelar: {} {:?}", v.pedir(), v.colher());
        // A pasta acompanhada muda de nome e sai.
        CreateDirectoryW(largo("s").as_ptr(), null());
        let mut v = Vigia::novo(&largo("s"), true, 0x17f, 4096);
        v.pedir();
        println!("mudar o nome da acompanhada: {} {:?}", codigo(MoveFileExW(largo("s").as_ptr(), largo("t").as_ptr(), 0)), v.colher());
        novo("t\\u");
        println!("e criar nela: {:?}", v.colher());
        v.pedir();
        DeleteFileW(largo("t\\u").as_ptr());
        println!("excluir dela: {:?}", v.colher());
        v.pedir();
        println!("atributo dela: {} {:?}", codigo(SetFileAttributesW(largo("t").as_ptr(), 2)), v.colher());
        println!("remover: {} {:?}", codigo(RemoveDirectoryW(largo("t").as_ptr())), v.colher());
        println!("pedir de novo: {} {:?}", v.pedir(), v.colher());
        // Fechar com pedido no ar.
        let mut v = Vigia::novo(&largo(""), true, 1, 4096);
        v.pedir();
        let copia = v.h;
        CloseHandle(copia);
        WaitForSingleObject(v.o.evento, 200);
        println!("fechar com pedido no ar: situação {:#x}, {} bytes", v.o.situacao, v.o.feitos);
        v.pendente = false;
        v.h = 0;
    }
    drop(vigias);
    std::fs::remove_dir_all(&pasta).expect("limpar");
}
