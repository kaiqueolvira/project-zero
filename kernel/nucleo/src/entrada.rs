//! Teclado e mouse, PS/2 (spec D08) ou USB (spec D04). A tela de toque chega por `virtio`.

use crate::celula::Celula;
use crate::cpu::{entrar8, sair8};
use crate::interrupcoes::{VETOR_MOUSE, VETOR_TECLADO};
use crate::energia;
use crate::memoria;
use crate::processos;
use crate::relogio;
use basculante_comum::acpi::Controladores;
use basculante_comum::usb::ponteiro::{Aviso, Posicao};
use basculante_comum::entrada::{Disposicao, Luzes, Mouse, Movimento, Teclado, Tecla, Toque, Travas};

const DADOS: u16 = 0x60;
const COMANDO: u16 = 0x64;

struct Entrada {
    teclado: Teclado,
    /// Luzes do teclado PS/2; as dos teclados USB são com eles.
    luzes: Luzes,
    /// Há um teclado PS/2.
    ps2: bool,
    mouse: Mouse,
    largura: u32,
    altura: u32,
}

static ENTRADA: Celula<Option<Entrada>> = Celula::nova(None);

enum Mudanca {
    Tecla(Tecla),
    Mouse(Movimento),
}

fn estado() -> u8 {
    // SAFETY: ler o estado do controlador não tem efeito.
    unsafe { entrar8(COMANDO) }
}

/// Espera, com limite, o controlador aceitar um byte.
fn enviar(porta: u16, b: u8) -> bool {
    let livre = (0..100_000).any(|_| estado() & 2 == 0);
    if livre {
        // SAFETY: portas do controlador 8042, que está pronto para receber.
        unsafe { sair8(porta, b) };
    }
    livre
}

fn receber() -> Option<u8> {
    // SAFETY: só lê quando há um byte à espera.
    (0..100_000).any(|_| estado() & 1 != 0).then(|| unsafe { entrar8(DADOS) })
}

fn esvaziar() {
    for _ in 0..64 {
        if estado() & 1 == 0 {
            break;
        }
        receber();
    }
}

/// Manda um byte ao mouse e confere a confirmação.
fn mandar_ao_mouse(b: u8) -> bool {
    enviar(COMANDO, 0xd4) && enviar(DADOS, b) && (0..4).any(|_| receber() == Some(0xfa))
}

/// Pede o quarto byte: três ritmos nesta ordem, e o mouse que tem roda passa a dizer que é o 3.
fn pedir_roda() -> bool {
    [200, 100, 80].iter().all(|n| mandar_ao_mouse(0xf3) && mandar_ao_mouse(*n))
        && mandar_ao_mouse(0xf2)
        && receber() == Some(3)
}

/// Devolve (teclado, mouse). Chamada com interrupções desligadas.
pub fn iniciar(c: &Controladores, largura: u32, altura: u32) -> Result<(bool, bool), &'static str> {
    let entrada = |com_roda, ps2| Entrada {
        teclado: Teclado::default(),
        luzes: Luzes::default(),
        ps2,
        mouse: Mouse::novo(com_roda),
        largura: largura.max(1),
        altura: altura.max(1),
    };
    ENTRADA.com(|e| *e = Some(entrada(false, false)));
    if estado() == 0xff {
        return Ok((false, false));
    }
    // Desliga as duas portas enquanto configura.
    enviar(COMANDO, 0xad);
    enviar(COMANDO, 0xa7);
    esvaziar();
    enviar(COMANDO, 0x20);
    let config = receber().ok_or("o controlador de teclado não respondeu")?;
    // Interrupções das duas portas ligadas (bits 0 e 1), relógios ligados (4 e 5) e tradução
    // para o conjunto 1 (6).
    let nova = (config | 0x43) & !0x30;
    enviar(COMANDO, 0x60);
    enviar(DADOS, nova);
    enviar(COMANDO, 0xae);
    enviar(COMANDO, 0xa8);
    let padrao = mandar_ao_mouse(0xf6);
    let com_roda = padrao && pedir_roda();
    let mouse = padrao && mandar_ao_mouse(0xf4);
    enviar(DADOS, 0xf4);
    let teclado = receber() == Some(0xfa);
    esvaziar();
    ENTRADA.com(|e| *e = Some(entrada(com_roda, teclado)));
    ligar_linha(c, 1, VETOR_TECLADO, false)?;
    ligar_linha(c, 12, VETOR_MOUSE, false)?;
    Ok((teclado, mouse))
}

/// Encaminha um pedido ISA a este processador, pelo controlador de E/S. `da_acpi`: sem outra
/// descrição, a linha é por nível e ativa em baixo.
pub fn ligar_linha(c: &Controladores, irq: u8, vetor: u8, da_acpi: bool) -> Result<(), &'static str> {
    let (endereco, primeira) = c.entrada_saida.ok_or("sem controlador de E/S")?;
    let troca = c.trocas[..c.total_trocas].iter().find(|t| t.irq == irq);
    let entrada = troca.map_or(u32::from(irq), |t| t.entrada);
    let base = memoria::mapear_dispositivo(endereco, 0x20).map_err(|_| "não mapeou")?;
    let gravar = |r: u32, v: u32| {
        // SAFETY: seleciona o registrador em +0 e grava em +0x10, na página mapeada acima.
        unsafe {
            (base as *mut u32).write_volatile(r);
            ((base + 0x10) as *mut u32).write_volatile(v);
        }
    };
    let n = entrada.checked_sub(primeira).filter(|n| *n < 120).ok_or("linha fora da faixa")?;
    let baixo = u32::from(troca.map_or(da_acpi, |t| t.ativo_baixo)) << 13;
    let nivel = u32::from(troca.map_or(da_acpi, |t| t.por_nivel)) << 15;
    gravar(0x11 + n * 2, u32::from(relogio::identidade()) << 24);
    gravar(0x10 + n * 2, u32::from(vetor) | baixo | nivel);
    Ok(())
}

/// Lê tudo o que chegou e entrega aos programas.
pub fn atender() {
    for _ in 0..64 {
        let s = estado();
        if s & 1 == 0 {
            break;
        }
        // SAFETY: há um byte à espera.
        let b = unsafe { entrar8(DADOS) };
        let mudanca = ENTRADA.com(|e| {
            let e = e.as_mut()?;
            // O bit 5 diz que o byte veio do mouse.
            let m = if s & 0x20 != 0 {
                Mudanca::Mouse(e.mouse.byte(b)?)
            } else {
                let travas = e.teclado.travas();
                if let Some(b) = e.luzes.resposta(b, travas) {
                    enviar(DADOS, b);
                }
                Mudanca::Tecla(e.teclado.byte(b)?)
            };
            Some((m, e.largura, e.altura))
        });
        match mudanca {
            Some((Mudanca::Mouse(m), l, a)) => {
                processos::com(|x| x.ponteiro.mover(m, l, a));
            }
            Some((Mudanca::Tecla(t), ..)) => entregar_tecla(t),
            None => {}
        }
    }
    acertar_luzes();
}

/// Começa a acender ou apagar as luzes do teclado PS/2, se as travas mudaram.
fn acertar_luzes() {
    ENTRADA.com(|e| {
        let Some(e) = e.as_mut().filter(|e| e.ps2) else { return };
        if let Some(b) = e.luzes.acertar(e.teclado.travas()) {
            enviar(DADOS, b);
        }
    });
}

fn entregar_tecla(t: Tecla) {
    // A tecla que acorda o computador não vai para ninguém.
    if !t.solta && energia::acordar() {
        return;
    }
    processos::com(|x| {
        x.teclas.push_back(t);
        // Fila cheia: a tecla nova se perde, sem estragar a contagem.
        if x.estado.soltar_semaforo(x.sinal_teclas, 1).is_err() {
            x.teclas.pop_back();
        }
    });
}

/// Tecla de um teclado USB, no conjunto 1, com 0x80 nas estendidas. Todos os teclados dividem
/// Shift e as travas.
pub fn tecla(codigo: u8, solta: bool) {
    let t = ENTRADA.com(|e| {
        let t = &mut e.as_mut()?.teclado;
        if codigo & 0x80 != 0 {
            t.byte(0xe0);
        }
        t.byte(codigo & 0x7f | u8::from(solta) << 7)
    });
    t.into_iter().for_each(entregar_tecla);
    acertar_luzes();
}

/// Muda o que está impresso nas teclas, para todos os teclados. Devolve a disposição anterior.
pub fn mudar_disposicao(nova: Disposicao) -> Option<Disposicao> {
    ENTRADA.com(|e| e.as_mut().map(|e| e.teclado.mudar_disposicao(nova)))
}

pub fn travas() -> Travas {
    ENTRADA.com(|e| e.as_ref().map_or(Travas::default(), |e| e.teclado.travas()))
}

pub fn apontar(a: Aviso) {
    let Some((l, h)) = ENTRADA.com(|e| e.as_ref().map(|e| (e.largura, e.altura))) else { return };
    processos::com(|x| {
        let p = &mut x.ponteiro;
        let botoes = a.botoes.map_or(p.botoes, |b| b & 7);
        let (x, y) = match a.posicao {
            Some(Posicao::Andou(x, y)) => (x, y),
            Some(Posicao::Em(x, y)) => {
                p.por(x, y, l, h);
                (0, 0)
            }
            None => (0, 0),
        };
        p.mover(Movimento { x, y, botoes, roda: a.roda }, l, h);
    });
}

/// Entrega um toque aos programas.
pub fn toque(t: Toque) {
    processos::com(|x| {
        if x.toques.por(t) {
            x.estado.soltar_semaforo(x.sinal_toques, 1).expect("a fila cabe na contagem");
        }
    });
}
