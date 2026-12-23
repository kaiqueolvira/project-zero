//! Grava sem parar, para a energia ser cortada no meio (spec K07).
//!
//! Cada passo leva o arquivo ao disco antes de seguir. Assim, quem vê o passo N no disco sabe que
//! todos os anteriores têm de estar inteiros. Ao começar, confere o que a queda deixou.
#![no_std]
#![no_main]

use basculante_usuario::*;
use core::fmt::Write;

const TUDO: u32 = LEITURA | ESCRITA;
/// Só estes arquivos existem de cada vez; o passo seguinte apaga o mais antigo.
const GUARDADOS: u64 = 24;

struct Nome {
    b: [u8; 40],
    n: usize,
}
impl Write for Nome {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.b[self.n..self.n + s.len()].copy_from_slice(s.as_bytes());
        self.n += s.len();
        Ok(())
    }
}
impl Nome {
    fn de(passo: u64) -> Self {
        let mut n = Nome { b: [0; 40], n: 0 };
        let _ = write!(n, "\\passos\\Passo número {passo:06}.dados");
        n
    }
    fn ver(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n]).expect("nome")
    }
}

/// Tamanho e conteúdo dependem só do passo; `testes/testar.py` usa a mesma conta.
fn tamanho(passo: u64) -> usize {
    (passo * 7919 % 40_000) as usize + 1
}
fn preencher(b: &mut [u8], passo: u64) {
    for (i, x) in b.iter_mut().enumerate() {
        *x = (passo as usize * 31 + i * 7 + i / 251) as u8;
    }
}

fn gravar(nome: &str, b: &[u8]) {
    let h = abrir_arquivo(nome, TUDO, 0, CRIAR_SEMPRE, 0);
    assert!(h > 0, "criar {nome}: {h}");
    let h = h & 0xffff_ffff;
    assert_eq!(gravar_arquivo(h, b, 0), b.len() as i64);
    assert_eq!(no_arquivo(h, 2, 0), 0);
    assert_eq!(fechar(h), 0);
}

/// Lê o arquivo inteiro. `None` se ele não existe.
fn ler(nome: &str, b: &mut [u8]) -> Option<usize> {
    let h = abrir_arquivo(nome, LEITURA, 7, ABRIR_EXISTENTE, 0);
    if h < 0 {
        assert_eq!(erro_de_arquivo(h), 2, "{nome}");
        return None;
    }
    let h = h & 0xffff_ffff;
    let n = ler_arquivo(h, b, NA_POSICAO);
    fechar(h);
    assert!(n >= 0, "ler {nome}: {n}");
    Some(n as usize)
}

/// O passo que o arquivo de estado guarda. Ele é sempre trocado inteiro.
fn estado(b: &mut [u8]) -> u64 {
    let Some(n) = ler("\\estado.txt", b) else { return 0 };
    assert_eq!(n, 3000, "estado pela metade");
    assert!(b[..n].as_chunks::<8>().0.iter().all(|x| x == &b[..8]), "estado misturado");
    u64::from_le_bytes(b[..8].try_into().expect("oito bytes"))
}

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    let area = alocar(1 << 17);
    assert!(area > 0);
    // SAFETY: duas metades de uma área nossa, recém-alocada.
    let (b, certo) = unsafe { core::slice::from_raw_parts_mut(area as *mut u8, 1 << 17) }.split_at_mut(1 << 16);
    let r = no_caminho(2, "\\passos", 0);
    assert!(matches!(erro_de_arquivo(r), 0 | 183), "{r}");
    let feito = estado(b);
    for p in (feito + 1).saturating_sub(GUARDADOS).max(1)..=feito {
        let n = ler(Nome::de(p).ver(), b);
        // O mais antigo pode já ter sido apagado para o passo seguinte.
        if n.is_none() && p + GUARDADOS == feito + 1 {
            continue;
        }
        let n = n.unwrap_or_else(|| panic!("sumiu o passo {p}, e o estado é {feito}"));
        assert_eq!(n, tamanho(p), "tamanho do passo {p}");
        preencher(&mut certo[..n], p);
        assert!(b[..n] == certo[..n], "o passo {p} mudou");
    }
    diga!("[guarda] continua do passo {feito}");
    for p in feito + 1.. {
        let n = tamanho(p);
        preencher(&mut b[..n], p);
        gravar(Nome::de(p).ver(), &b[..n]);
        b[..3000].as_chunks_mut::<8>().0.iter_mut().for_each(|x| *x = p.to_le_bytes());
        gravar("\\estado novo.txt", &b[..3000]);
        assert_eq!(mover("\\estado novo.txt", "\\estado.txt", true), 0);
        // Sem isto a troca de nome chegaria ao disco em cerca de um segundo.
        assert_eq!(descarregar(), 0);
        diga!("[guarda] passo {p}");
        if p > GUARDADOS {
            assert_eq!(no_caminho(0, Nome::de(p - GUARDADOS).ver(), 0), 0);
        }
        // Lixo que ninguém pediu para guardar: pode sumir, não pode estragar o resto.
        let h = abrir_arquivo("\\rascunho.tmp", TUDO, 7, ABRIR_SEMPRE, 0) & 0xffff_ffff;
        assert!(gravar_arquivo(h, &b[..n], if p % 5 == 0 { 0 } else { NO_FIM }) > 0);
        if p % 7 == 0 {
            assert_eq!(no_arquivo(h, 1, p * 100), 0);
        }
        fechar(h);
        if ler_letra(0) == Some('q') {
            diga!("[guarda] parou no passo {p}");
            sair(0);
        }
    }
    sair(1)
}
