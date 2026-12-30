//! Lê tudo o que há em um volume NTFS e depois grava nele (specs D06 e D07).
#![no_std]
#![no_main]

use basculante_usuario::*;

const MIB: usize = 1 << 20;

fn memoria(n: usize) -> &'static mut [u8] {
    let e = alocar(n as u64);
    assert!(e > 0, "sem memória");
    // SAFETY: memória nova, só nossa e já zerada.
    unsafe { core::slice::from_raw_parts_mut(e as *mut u8, n) }
}

/// Soma FNV-1a, fácil de refazer no computador.
fn somar(s: u64, b: &[u8]) -> u64 {
    b.iter().fold(s, |s, x| (s ^ u64::from(*x)).wrapping_mul(0x100_0000_01b3))
}

#[derive(Default)]
struct Contas {
    arquivos: u64,
    pastas: u64,
    bytes: u64,
    /// Soma das somas: não depende da ordem.
    soma: u64,
}

struct Leitor {
    caminho: [u8; 1024],
    b: &'static mut [u8],
    c: Contas,
}

impl Leitor {
    fn arquivo(&mut self, n: usize) {
        let caminho = core::str::from_utf8(&self.caminho[..n]).expect("texto");
        // Sem a letra, que muda de uma prova para outra.
        let mut s = somar(0xcbf2_9ce4_8422_2325, &caminho.as_bytes()[2..]);
        let h = abrir_arquivo(caminho, LEITURA, COMPARTILHA_TUDO, ABRIR_EXISTENTE, 0);
        assert!(h >= 0, "{caminho}: erro {}", erro_de_arquivo(h));
        let h = h & 0xffff_ffff;
        let mut p = 0;
        loop {
            let r = ler_arquivo(h, self.b, p);
            if r < 0 {
                assert_eq!(erro_de_arquivo(r), 38, "{caminho} em {p}");
                break;
            }
            s = somar(s, &self.b[..r as usize]);
            p += r as u64;
        }
        fechar(h);
        self.c.arquivos += 1;
        self.c.bytes += p;
        self.c.soma = self.c.soma.wrapping_add(s);
    }

    fn pasta(&mut self, n: usize) {
        let lista = memoria(MIB);
        let onde = self.caminho;
        let r = listar(core::str::from_utf8(&onde[..n]).expect("texto"), lista, |nome, atributos, _| {
            let fim = n + 1 + nome.len();
            self.caminho[n] = b'\\';
            self.caminho[n + 1..fim].copy_from_slice(nome.as_bytes());
            if atributos & 0x400 != 0 {
                let c = core::str::from_utf8(&self.caminho[..fim]).expect("texto");
                assert_eq!(erro_de_arquivo(no_caminho(3, c, 0)), 1920, "{c}");
            } else if atributos & 0x10 != 0 {
                self.c.pastas += 1;
                self.pasta(fim);
            } else {
                self.arquivo(fim);
            }
        });
        assert!(r >= 0, "erro {} ao listar", erro_de_arquivo(r));
        liberar(lista.as_ptr() as u64, 0, 0x8000);
    }
}

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    // O disco USB demora um pouco a aparecer; sem ele, o volume é o do sistema.
    let fim = agora() + 5000;
    while sistema(15) & 8 == 0 && agora() < fim {
        dormir(50);
    }
    let letra = if sistema(15) & 8 != 0 { b'D' } else { b'C' };
    let mut l = Leitor { caminho: [0; 1024], b: memoria(100_003), c: Contas::default() };
    l.caminho[..2].copy_from_slice(&[letra, b':']);
    l.pasta(2);
    diga!("[ntfs] {} arquivos, {} pastas, {} bytes, soma {:016x}", l.c.arquivos, l.c.pastas, l.c.bytes, l.c.soma);

    let mut c = [letra, b':', b'\\', b'P', b'E', b'Q', b'U', b'E', b'N', b'O', b'.', b't', b'x', b't'];
    let pequeno = core::str::from_utf8(&c).expect("texto");
    let abrir = |c: &str, acesso, d| {
        let r = abrir_arquivo(c, acesso, COMPARTILHA_TUDO, d, 0);
        if r < 0 { erro_de_arquivo(r) } else { 0 }
    };
    assert_eq!(abrir(pequeno, LEITURA, ABRIR_EXISTENTE), 0, "maiúsculas e minúsculas");
    assert_eq!(abrir(pequeno, LEITURA | ESCRITA, ABRIR_EXISTENTE), 0);
    assert_eq!(abrir(pequeno, LEITURA, CRIAR_NOVO), 80);
    c[3] = b'X';
    let novo = core::str::from_utf8(&c).expect("texto");
    assert_eq!(abrir(novo, LEITURA, ABRIR_EXISTENTE), 2);
    c[3..7].copy_from_slice(b"$MFT");
    assert_eq!(abrir(core::str::from_utf8(&c[..7]).expect("texto"), LEITURA, ABRIR_EXISTENTE), 5);
    gravar(letra, l.b);
    diga!("[ntfs] gravação certa");
    sair(0)
}

/// Deixa no volume o que `caso_ntfs` espera achar: `nova\fica 000.txt` a `nova\fica 299.txt`, com o
/// nome dentro, e `nova\grande.bin`, de 1 MB.
fn gravar(letra: u8, b: &mut [u8]) {
    let mut texto = [0u8; 64];
    let mut nome = |resto: &str, n: Option<usize>| -> &'static str {
        // Um por vez basta, e a memória do programa acaba com ele.
        texto[0] = letra;
        texto[1] = b':';
        let mut t = 2 + resto.len();
        texto[2..t].copy_from_slice(resto.as_bytes());
        if let Some(n) = n {
            for d in [n / 100, n / 10 % 10, n % 10] {
                texto[t] = b'0' + d as u8;
                t += 1;
            }
            texto[t..t + 4].copy_from_slice(b".txt");
            t += 4;
        }
        let lugar = &mut memoria(4096)[..t];
        lugar.copy_from_slice(&texto[..t]);
        core::str::from_utf8(lugar).expect("texto")
    };
    let certo = |r: i64, o: &str| assert!(r >= 0, "{o}: erro {}", erro_de_arquivo(r));
    let pasta = nome("\\nova", None);
    certo(no_caminho(2, pasta, 0), pasta);
    assert_eq!(erro_de_arquivo(no_caminho(2, pasta, 0)), 183);
    for i in 0..300 {
        let c = nome("\\nova\\sai ", Some(i));
        let h = abrir_arquivo(c, LEITURA | ESCRITA, 0, CRIAR_NOVO, 0);
        certo(h, c);
        let h = h & 0xffff_ffff;
        assert_eq!(gravar_arquivo(h, c.as_bytes(), 0), c.len() as i64);
        let mut volta = [0u8; 64];
        let n = ler_arquivo(h, &mut volta, 0);
        assert_eq!(&volta[..n as usize], c.as_bytes());
        fechar(h);
        let fica = nome("\\nova\\fica ", Some(i));
        certo(mover(c, fica, false), c);
        assert_eq!(abrir_arquivo(c, LEITURA, 0, ABRIR_EXISTENTE, 0), -1002);
        // Um que nasce e some, para os lugares serem usados de novo.
        let h = abrir_arquivo(c, ESCRITA, 0, CRIAR_NOVO, 0) & 0xffff_ffff;
        assert_eq!(gravar_arquivo(h, &b[..3000], 0), 3000);
        fechar(h);
        certo(no_caminho(0, c, 0), c);
    }
    assert_eq!(erro_de_arquivo(no_caminho(1, pasta, 0)), 145, "a pasta tem arquivos");
    let c = nome("\\nova\\grande.bin", None);
    let h = abrir_arquivo(c, ESCRITA, 0, CRIAR_NOVO, 0);
    certo(h, c);
    for i in 0..10u8 {
        b[..100_000].fill(i + 1);
        assert_eq!(gravar_arquivo(h & 0xffff_ffff, &b[..100_000], u64::from(i) * 100_000), 100_000);
    }
    // Só este arquivo: `descarregar` é do C:, que pode nem existir.
    certo(no_arquivo(h & 0xffff_ffff, 2, 0), c);
    fechar(h & 0xffff_ffff);
}
