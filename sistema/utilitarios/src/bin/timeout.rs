//! `timeout`: espera alguns segundos ou uma tecla. Requisitos em `specs/U06/SPEC.md`, R108 a R111.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use utilitarios::argumentos::{como_em_c, resto_da_linha};
use utilitarios::pares::Escrita;
use utilitarios::*;

const MAXIMO: i64 = 99999;

const AJUDA_PT: &str = "\nEspera alguns segundos, ou até que se aperte uma tecla.\n\n\
TIMEOUT [/T] segundos [/NOBREAK]\n\n    \
/T segundos   Quanto esperar, de -1 a 99999; -1 espera uma tecla, sem prazo.\n    \
/NOBREAK      As teclas não interrompem; só CTRL+C.\n    \
/?            Mostra esta ajuda.\n";
const AJUDA_EN: &str = "\nWaits for some seconds, or until a key is pressed.\n\n\
TIMEOUT [/T] seconds [/NOBREAK]\n\n    \
/T seconds    How long to wait, from -1 to 99999; -1 waits for a key, with no limit.\n    \
/NOBREAK      Keys do not interrupt; only CTRL+C.\n    \
/?            Shows this help.\n";

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetConsoleMode(h: Handle, modo: *mut u32) -> i32;
    fn FlushConsoleInputBuffer(h: Handle) -> i32;
    fn PeekConsoleInputW(h: Handle, para: *mut Evento, cabe: u32, lidos: *mut u32) -> i32;
    fn ReadConsoleInputW(h: Handle, para: *mut Evento, cabe: u32, lidos: *mut u32) -> i32;
    fn GetSystemTimeAsFileTime(para: *mut u64);
    fn Sleep(ms: u32);
}

#[repr(C)]
#[derive(Default)]
struct Evento {
    tipo: u16,
    _vago: u16,
    baixou: i32,
    _resto: [u32; 3],
}

struct Pedido {
    segundos: i64,
    teimoso: bool,
}

/// Os zeros das escritas cujos algarismos valem, medidos um a um.
const ZEROS: [u32; 17] = [
    0x660, 0x6f0, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xc66, 0xce6, 0xd66, 0xe50, 0xed0, 0xf20,
    0x1040, 0x17e0, 0x1810, 0xff10,
];

fn algarismo(c: char) -> char {
    let zero = ZEROS.iter().find(|&&z| (z..z + 10).contains(&(c as u32)));
    zero.map_or(c, |z| (48 + (c as u32 - z) as u8) as char)
}

/// Observado: no começo vale qualquer espaço; no fim, só o comum e a tabulação.
fn inteiro(t: &str) -> Option<i64> {
    let t = t
        .trim_start_matches(|c: char| c != '\u{85}' && (c.is_whitespace() || c == '\u{180e}'))
        .trim_end_matches([' ', '\t']);
    let n: i64 = t.chars().map(algarismo).collect::<String>().parse().ok()?;
    (-1..=MAXIMO).contains(&n).then_some(n)
}

/// `Err` traz a queixa; `Ok(None)` é o pedido de ajuda.
fn entender(partes: &[String]) -> Result<Option<Pedido>, &'static str> {
    let errada = fala("linha de comando incorreta", "bad command line");
    let (mut valor, mut teimoso) = (None, false);
    let mut i = 0;
    while let Some(p) = partes.get(i) {
        i += 1;
        let opcao = p
            .strip_prefix(['/', '-'])
            .unwrap_or("")
            .to_ascii_lowercase();
        let tempo = match &opcao[..] {
            "?" if partes.len() == 1 => return Ok(None),
            "?" => return Err(errada),
            "nobreak" if !teimoso => {
                teimoso = true;
                continue;
            }
            "nobreak" => return Err(errada),
            "t" => {
                i += 1;
                partes.get(i - 1).ok_or(errada)?.clone()
            }
            o => match o.strip_prefix("t:") {
                Some(v) => v.into(),
                None => p.clone(),
            },
        };
        if valor.replace(tempo).is_some() {
            return Err(errada);
        }
    }
    let segundos = inteiro(&valor.ok_or(errada)?).ok_or(fala(
        "o tempo vai de -1 a 99999 segundos",
        "the time goes from -1 to 99999 seconds",
    ))?;
    Ok(Some(Pedido { segundos, teimoso }))
}

fn agora() -> i64 {
    let mut t = 0;
    // SAFETY: `t` recebe a hora.
    unsafe { GetSystemTimeAsFileTime(&mut t) };
    (t / 10_000_000) as i64
}

/// Tira o que chegou do teclado e diz se havia uma tecla apertada; soltar não conta.
fn apertou(h: Handle) -> bool {
    loop {
        let (mut e, mut n) = (Evento::default(), 0);
        // SAFETY: há espaço para um evento, e o canal é um terminal.
        unsafe {
            if PeekConsoleInputW(h, &mut e, 1, &mut n) == 0 || n == 0 {
                return false;
            }
            ReadConsoleInputW(h, &mut e, 1, &mut n);
        }
        if e.tipo == 1 && e.baixou != 0 {
            return true;
        }
    }
}

fn principal() {
    let pagina = pagina_do_terminal(true);
    let reclamar = |t: &str| -> ! {
        let mut e = Escrita {
            s: Saida::erro(),
            pagina,
        };
        e.texto(fala("ERRO: ", "ERROR: "));
        e.texto(t);
        e.texto("\r\n");
        e.s.gravar();
        sair(1)
    };
    let partes = como_em_c(resto_da_linha());
    let partes: Vec<String> = partes.iter().map(|p| String::from_utf16_lossy(p)).collect();
    let p = match entender(&partes) {
        Ok(Some(p)) => p,
        Ok(None) => {
            ajudar_na(pagina, fala(AJUDA_PT, AJUDA_EN));
            sair(0)
        }
        Err(t) => reclamar(t),
    };
    let teclado = entrada_padrao();
    // SAFETY: `modo` recebe o modo; o canal é o da entrada padrão.
    if unsafe { GetConsoleMode(teclado, &mut 0) } == 0 {
        reclamar(fala(
            "a entrada precisa ser o teclado",
            "the input must be the keyboard",
        ))
    }
    let mut tela = Escrita {
        s: Saida::padrao(),
        pagina,
    };
    let como = if p.teimoso {
        fala("CTRL+C interrompe ...", "CTRL+C stops ...")
    } else {
        fala("uma tecla interrompe ...", "any key stops ...")
    };
    // SAFETY: o canal é um terminal.
    unsafe { FlushConsoleInputBuffer(teclado) };
    let fim = agora() + p.segundos;
    let largura = format!("{}", p.segundos).len();
    let mut faltam = p.segundos;
    tela.texto(&if p.segundos < 0 {
        format!("\r\n{}{como}", fala("Esperando: ", "Waiting: "))
    } else {
        format!(
            "\r\n{}{faltam}{}{como}",
            fala("Esperando ", "Waiting "),
            fala(" segundos: ", " seconds: ")
        )
    });
    tela.s.gravar();
    while p.segundos < 0 || faltam > 0 {
        if apertou(teclado) && !p.teimoso {
            break;
        }
        // SAFETY: sem ponteiros.
        unsafe { Sleep(50) };
        // Se o relógio andar para trás, a contagem não volta.
        let resto = (fim - agora()).max(0);
        if p.segundos >= 0 && resto < faltam {
            faltam = resto;
            tela.texto(&"\u{8}".repeat(largura));
            tela.texto(&format!("{faltam:largura$}"));
            tela.s.gravar()
        }
    }
    tela.texto("\r\n");
    tela.s.gravar();
    sair(0)
}

#[no_mangle]
extern "C" fn entrada() -> ! {
    principal();
    sair(0)
}
