//! Compara as disposições do teclado com as do Windows. Só usa as que este computador já tem
//! carregadas, para não mudar nada nele, e só pergunta que letra cada tecla daria.

use basculante_comum::entrada::{Disposicao, Teclado};
use std::ffi::c_void;

type H = *mut c_void;

#[link(name = "user32")]
extern "system" {
    fn GetKeyboardLayoutList(n: i32, l: *mut H) -> i32;
    fn MapVirtualKeyExW(codigo: u32, tipo: u32, d: H) -> u32;
    fn ToUnicodeEx(tecla: u32, codigo: u32, estado: *const u8, b: *mut u16, n: i32, opcoes: u32, d: H) -> i32;
}

const SHIFT: u8 = 1;
const TRAVA: u8 = 2;
const ALTGR: u8 = 4;
const NUMERICA: u8 = 8;

/// O que aparece ao apertar uma tecla: letras, e se é um acento que ficou esperando.
type Visto = (String, bool);

/// `opcoes` 4 não mexe no acento que o Windows guarda.
fn deles(d: H, codigo: u16, juntas: u8, opcoes: u32) -> Visto {
    let mut e = [0u8; 256];
    if juntas & SHIFT != 0 { e[0x10] = 0x80 }
    if juntas & TRAVA != 0 { e[0x14] = 1 }
    // Para o Windows, AltGr é Control com Alt.
    if juntas & ALTGR != 0 { (e[0x11], e[0x12]) = (0x80, 0x80) }
    let mut b = [0u16; 8];
    // SAFETY: vetores vivos, com os tamanhos informados, e uma disposição que o Windows listou.
    let n = unsafe {
        // Com a trava numérica, o Windows troca a tecla antes de procurar a letra.
        const NUMEROS: [u32; 13] = [0x67, 0x68, 0x69, 0x6d, 0x64, 0x65, 0x66, 0x6b, 0x61, 0x62, 0x63, 0x60, 0x6e];
        let tecla = match codigo {
            0x47..=0x53 if juntas & NUMERICA != 0 => NUMEROS[usize::from(codigo) - 0x47],
            _ => MapVirtualKeyExW(codigo.into(), 3, d),
        };
        ToUnicodeEx(tecla, (codigo & 0xff).into(), e.as_ptr(), b.as_mut_ptr(), 8, opcoes, d)
    };
    let t = String::from_utf16_lossy(&b[..if n < 0 { 1 } else { n as usize }]);
    // Enter: o Windows dá a volta do carro; nós, a linha nova.
    (t.replace('\r', "\n"), n < 0)
}

fn apertar(t: &mut Teclado, codigo: u16) -> String {
    if codigo > 0xff {
        t.byte(0xe0);
    }
    let k = t.byte(codigo as u8).expect("tecla");
    k.acento.into_iter().chain(k.letra).collect()
}

fn novo(d: Disposicao, juntas: u8) -> Teclado {
    let mut t = Teclado::default();
    t.mudar_disposicao(d);
    let mut bytes = Vec::new();
    if juntas & SHIFT != 0 { bytes.push(0x2a) }
    if juntas & TRAVA != 0 { bytes.push(0x3a) }
    if juntas & NUMERICA != 0 { bytes.push(0x45) }
    if juntas & ALTGR != 0 { bytes.extend([0xe0, 0x38]) }
    bytes.into_iter().for_each(|b| _ = t.byte(b));
    t
}

/// O mesmo que `deles`. O espaço mostra o acento que ficou esperando.
fn nossas(d: Disposicao, codigo: u16, juntas: u8) -> Visto {
    let mut t = novo(d, juntas);
    let v = apertar(&mut t, codigo);
    if !v.is_empty() {
        return (v, false);
    }
    let v = apertar(&mut t, 0x39);
    if v == " " { (String::new(), false) } else { (v, !apertar(&mut t, 0x39).is_empty()) }
}

pub fn rodar() -> bool {
    let mut l = [std::ptr::null_mut(); 32];
    // SAFETY: vetor vivo, com o tamanho informado.
    let n = unsafe { GetKeyboardLayoutList(32, l.as_mut_ptr()) }.clamp(0, 32) as usize;
    // Fora as de Control, que dão códigos de controle, e os números do teclado numérico, à parte.
    let codigos: Vec<u16> = (1..0x3a).filter(|c| ![0x1d, 0x2a, 0x36, 0x37, 0x38].contains(c))
        .chain([0x4a, 0x4e, 0x56, 0x73, 0x7e, 0xe01c, 0xe035]).collect();
    let mut diferentes = 0;
    let mut conferir = |o_que: String, nosso: Visto, deles: Visto| {
        if nosso != deles {
            diferentes += 1;
            println!("DIFERENÇA em {o_que}: nosso {nosso:?}, Windows {deles:?}");
        }
    };
    let mut achadas = 0;
    for (numero, d, nome) in [(0x0409_0409u32, Disposicao::Americana, "americana"), (0xf010_0416, Disposicao::Brasileira, "brasileira")] {
        let Some(&h) = l[..n].iter().find(|h| **h as usize as u32 == numero) else {
            println!("a disposição {nome} não está carregada neste computador; não foi comparada");
            continue;
        };
        achadas += 1;
        let mut teclas = 0;
        let mut mortas = Vec::new();
        for juntas in 0..8 {
            // Na americana, o Alt da direita não é AltGr.
            if juntas & ALTGR != 0 && d == Disposicao::Americana {
                continue;
            }
            for &c in &codigos {
                let v = deles(h, c, juntas, 4);
                if v.1 && juntas & TRAVA == 0 {
                    mortas.push((c, juntas));
                }
                conferir(format!("{nome}, tecla {c:#x} com {juntas}"), nossas(d, c, juntas), v);
                teclas += 1;
            }
        }
        // O teclado numérico, com a trava dele ligada e desligada. Com Shift, o Windows decide antes
        // desta função, que por isso não serve para comparar.
        for juntas in (0..16).filter(|j| j & SHIFT == 0 && (j & ALTGR == 0 || d == Disposicao::Brasileira)) {
            for c in 0x47..=0x53 {
                conferir(format!("{nome}, tecla {c:#x} com {juntas}"), nossas(d, c, juntas), deles(h, c, juntas, 4));
                teclas += 1;
            }
        }
        // Cada acento seguido de cada tecla, inclusive de outro acento.
        for &(a, ja) in &mortas {
            for juntas in [0, SHIFT] {
                for &c in &codigos {
                    let mut t = novo(d, 0);
                    let com = |t: &mut Teclado, c: u16, j: u8| {
                        if j & SHIFT != 0 { t.byte(0x2a); }
                        let v = apertar(t, c);
                        if j & SHIFT != 0 { t.byte(0xaa); }
                        v
                    };
                    com(&mut t, a, ja);
                    let nosso = com(&mut t, c, juntas) + &com(&mut t, 0x39, 0);
                    deles(h, a, ja, 0);
                    // O espaço no fim também esvazia o acento guardado pelo Windows.
                    let windows = deles(h, c, juntas, 0).0 + &deles(h, 0x39, 0, 0).0;
                    conferir(format!("{nome}, acento {a:#x}/{ja} e tecla {c:#x}/{juntas}"), (nosso, false), (windows, false));
                    teclas += 1;
                }
            }
        }
        println!("{nome}: {teclas} apertos comparados, {} acentos", mortas.len());
    }
    println!("{diferentes} diferentes");
    diferentes == 0 && achadas > 0
}
