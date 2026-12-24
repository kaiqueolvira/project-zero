//! Arquivos mapeados em memória (Microsoft Learn, `CreateFileMapping` e `MapViewOfFile`), em uma
//! pasta temporária nossa. Só mostra o que o Windows faz.

use std::ffi::c_void;
use std::ptr::{null, null_mut};

type H = usize;
const RUIM: H = usize::MAX;

#[repr(C)]
#[derive(Default)]
struct Sobreposto {
    situacao: usize,
    feitos: usize,
    pos: u64,
    evento: H,
}

#[allow(clashing_extern_declarations)]
#[link(name = "kernel32")]
extern "system" {
    fn CreateFileW(n: *const u16, acesso: u32, comp: u32, s: *const c_void, d: u32, f: u32, m: H) -> H;
    fn CloseHandle(h: H) -> i32;
    fn CreateFileMappingW(h: H, s: *const c_void, protecao: u32, alto: u32, baixo: u32, nome: *const u16) -> H;
    fn MapViewOfFile(h: H, acesso: u32, alto: u32, baixo: u32, n: usize) -> *mut u8;
    fn UnmapViewOfFile(p: *const u8) -> i32;
    fn FlushViewOfFile(p: *const u8, n: usize) -> i32;
    fn ReadFile(h: H, b: *mut u8, n: u32, feitos: *mut u32, o: *mut Sobreposto) -> i32;
    fn WriteFile(h: H, b: *const u8, n: u32, feitos: *mut u32, o: *mut Sobreposto) -> i32;
    fn GetFileSizeEx(h: H, n: *mut i64) -> i32;
    fn SetFileInformationByHandle(h: H, qual: u32, b: *const c_void, n: u32) -> i32;
    fn DeleteFileW(n: *const u16) -> i32;
    fn MoveFileExW(a: *const u16, b: *const u16, f: u32) -> i32;
    fn GetFileTime(h: H, a: *mut u64, b: *mut u64, c: *mut u64) -> i32;
    fn GetLastError() -> u32;
    fn SetLastError(e: u32);
}

fn erro(ok: bool) -> u32 {
    // SAFETY: só lê o último erro desta thread.
    if ok { 0 } else { unsafe { GetLastError() } }
}

const R: u32 = 0x8000_0000;
const W: u32 = 0x4000_0000;

pub fn medir() {
    let pasta = std::env::temp_dir().join(format!("basculante-mapas-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).expect("pasta temporária");
    let largo = |n: &str| -> Vec<u16> { pasta.join(n).to_string_lossy().encode_utf16().chain([0]).collect() };
    // SAFETY: caminhos dentro da nossa pasta; handles e visões nossos, usados só dentro do tamanho.
    unsafe {
        let abrir = |n: &str, a: u32, c: u32, d: u32| CreateFileW(largo(n).as_ptr(), a, c, null(), d, 0x80, 0);
        let ler = |h: H, pos: u64, b: &mut [u8]| {
            let mut n = 0;
            let ok = ReadFile(h, b.as_mut_ptr(), b.len() as u32, &mut n, &mut Sobreposto { pos, ..Default::default() });
            (erro(ok != 0), n)
        };
        let gravar = |h: H, pos: u64, b: &[u8]| {
            erro(WriteFile(h, b.as_ptr(), b.len() as u32, &mut 0, &mut Sobreposto { pos, ..Default::default() }) != 0)
        };
        let tamanho = |h: H| {
            let mut n = 0;
            GetFileSizeEx(h, &mut n);
            n
        };
        let mudar_tamanho = |h: H, n: i64| erro(SetFileInformationByHandle(h, 6, (&raw const n).cast(), 8) != 0);
        let secao = |h: H, p: u32, n: u64| {
            SetLastError(0);
            let s = CreateFileMappingW(h, null(), p, (n >> 32) as u32, n as u32, null());
            (GetLastError(), s)
        };

        println!("criar a seção: proteção (2 ler, 4 gravar, 8 copiar, 0x20 executar e ler, 0x40, 0x80), por acesso do arquivo");
        std::fs::write(pasta.join("a"), [7u8; 5000]).unwrap();
        for a in [R, W, R | W, 0, R | 0x2000_0000, R | W | 0x2000_0000] {
            let h = abrir("a", a, 7, 3);
            let v: Vec<String> = [2, 4, 8, 0x20, 0x40, 0x80].iter().map(|p| {
                let (e, s) = secao(h, *p, 0);
                CloseHandle(s);
                format!("{p:#x}: {e}")
            }).collect();
            println!("  acesso {a:#x}: {}", v.join(", "));
            CloseHandle(h);
        }

        let h = abrir("vazio", R | W, 7, 1);
        println!("arquivo vazio, tamanho 0: {}", secao(h, 4, 0).0);
        println!("  só leitura, tamanho 100: {}", secao(h, 2, 100).0);
        println!("  gravável, tamanho 100: {} e o arquivo fica com {}", secao(h, 4, 100).0, tamanho(h));
        println!("  cópia, tamanho 200: {} e o arquivo fica com {}", secao(h, 8, 200).0, tamanho(h));
        println!("  gravável, enorme: {}", secao(h, 4, 1 << 62).0);
        let mut b = [9u8; 4];
        println!("  o que foi acrescentado: {:?} {b:?}", ler(h, 50, &mut b));
        CloseHandle(h);
        println!("handle ruim: {}", secao(0x1234, 4, 100).0);

        // Coerência entre visões, leituras e gravações.
        let h = abrir("a", R | W, 7, 3);
        let mut antes = [0u64; 3];
        let [x, y, z] = &mut antes;
        GetFileTime(h, x, y, z);
        let (_, s) = secao(h, 4, 0);
        let (_, s2) = secao(h, 4, 3000);
        let (p, p2) = (MapViewOfFile(s, 6, 0, 0, 0), MapViewOfFile(s2, 6, 0, 0, 0));
        println!("depois do fim, na mesma página: {:?}", std::slice::from_raw_parts(p.add(4998), 4));
        p.write_volatile(1);
        println!("outra seção do mesmo arquivo vê: {}", p2.read_volatile());
        println!("ler vê: {:?} {}", ler(h, 0, &mut b), b[0]);
        println!("gravar: {} e a visão vê {}", gravar(h, 1, &[2]), p.add(1).read_volatile());
        println!("gravar além da seção: {} e o arquivo tem {}", gravar(h, 9000, &[3]), tamanho(h));
        println!("a visão vê o que ficou na página: {:?}", std::slice::from_raw_parts(p.add(4998), 4));
        p.add(8000).write_volatile(5);
        println!("escrever depois do fim da seção, dentro da página: ler vê {:?} {}", ler(h, 8000, &mut b), b[0]);
        let (_, s3) = secao(h, 8, 0);
        let p3 = MapViewOfFile(s3, 1, 0, 0, 0);
        p3.add(10).write_volatile(77);
        println!("cópia ao gravar: ela vê {}, a outra {}", p3.add(10).read_volatile(), p.add(10).read_volatile());
        p.add(11).write_volatile(78);
        println!("  gravação de fora numa página já copiada: {}", p3.add(11).read_volatile());
        println!("diminuir com visão: {}; ao mesmo tamanho {}; dentro da última página {}; aumentar {}", mudar_tamanho(h, 100), mudar_tamanho(h, tamanho(h)), mudar_tamanho(h, 8990), mudar_tamanho(h, 20_000));
        for (n, d) in [("criar por cima", 2), ("esvaziar", 5)] {
            SetLastError(0);
            let k = abrir("a", R | W, 7, d);
            println!("{n} com visão: {} {}", GetLastError(), k != RUIM);
            CloseHandle(k);
        }
        let mut depois = [0u64; 3];
        println!("descarregar visão: {}", erro(FlushViewOfFile(p, 0) != 0));
        let [x, y, z] = &mut depois;
        GetFileTime(h, x, y, z);
        println!("a data de gravação mudou: {}", antes[2] != depois[2]);
        println!("descarregar endereço errado: {}", erro(FlushViewOfFile(8 as *const u8, 0) != 0));

        // Sem handles: a visão segura o arquivo.
        [h, s, s2, s3].iter().for_each(|h| _ = CloseHandle(*h));
        UnmapViewOfFile(p2);
        UnmapViewOfFile(p3);
        p.add(2).write_volatile(44);
        SetLastError(0);
        let k = abrir("a", R | W, 0, 3);
        println!("abrir sem dividir, só com a visão: {}", GetLastError());
        println!("  ler vê {:?} {}", ler(k, 2, &mut b), b[0]);
        println!("  diminuir: {}", mudar_tamanho(k, 10));
        CloseHandle(k);
        println!("mudar o nome só com a visão: {}", erro(MoveFileExW(largo("a").as_ptr(), largo("b").as_ptr(), 0) != 0));
        std::fs::write(pasta.join("c"), "c").unwrap();
        println!("pôr outro por cima: {}", erro(MoveFileExW(largo("c").as_ptr(), largo("b").as_ptr(), 1) != 0));
        println!("excluir: {}", erro(DeleteFileW(largo("b").as_ptr()) != 0));
        println!("ainda existe: {}", pasta.join("b").exists());
        println!("a visão ainda lê {}", p.add(2).read_volatile());
        UnmapViewOfFile(p);

        // Só a visão ou só a seção: com que divisão se abre.
        std::fs::write(pasta.join("e"), [1u8; 9000]).unwrap();
        for (nome, protecao, acesso, com_visao) in [("gravável", 4, 6, true), ("só de leitura", 2, 4, true), ("de cópia", 8, 1, true), ("gravável, vista para ler", 4, 4, true), ("gravável, sem visão", 4, 0, false)] {
            let h = abrir("e", R | W, 7, 3);
            let (_, s) = secao(h, protecao, 0);
            let p = if com_visao { MapViewOfFile(s, acesso, 0, 0, 0) } else { null_mut() };
            CloseHandle(h);
            if com_visao {
                CloseHandle(s);
            }
            let tentar = |a: u32, c: u32, d: u32| {
                SetLastError(0);
                let k = abrir("e", a, c, d);
                let e = GetLastError();
                CloseHandle(k);
                e
            };
            let v: Vec<String> = [(R, 0), (R, 1), (R, 2), (R, 3), (R, 7), (W, 1), (W, 2), (0, 0), (0x1_0000, 1), (R | W, 5)].iter()
                .map(|(a, c)| format!("{a:#x}/{c}: {}", tentar(*a, *c, 3))).collect();
            println!("seção {nome}: abrir por acesso/divisão: {}", v.join(", "));
            println!("  refazer: por cima {}, esvaziar {}", tentar(R | W, 7, 2), tentar(R | W, 7, 5));
            UnmapViewOfFile(p);
            if !com_visao {
                CloseHandle(s);
            }
        }

        // Uma seção sem visão, e o que fica depois de tudo solto.
        std::fs::write(pasta.join("d"), [1u8; 9000]).unwrap();
        let h = abrir("d", R | W, 7, 3);
        let (_, s) = secao(h, 4, 0);
        println!("diminuir com seção sem visão: {}", mudar_tamanho(h, 100));
        CloseHandle(s);
        let (_, s) = secao(h, 4, 0);
        let p = MapViewOfFile(s, 2, 0, 0, 0);
        p.write_volatile(200);
        UnmapViewOfFile(p);
        CloseHandle(s);
        println!("depois de soltar a visão, diminuir: {}; ler vê {:?} {}", mudar_tamanho(h, 50), ler(h, 0, &mut b), b[0]);
        CloseHandle(h);
    }
    let _ = std::fs::remove_dir_all(&pasta);
}
