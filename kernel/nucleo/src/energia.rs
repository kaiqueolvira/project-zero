//! Desligar, reiniciar, suspender e o botão de energia (spec K11).
//!
//! A suspensão é a de baixo consumo dos computadores atuais: os programas param, a tela apaga e
//! os processadores dormem até uma tecla ou o botão. Não é a antiga, que corta a energia da placa.

use crate::arquivos::Op;
use crate::celula::Celula;
use crate::cpu::{entrar16, sair16, sair8};
use crate::interrupcoes::VETOR_ENERGIA;
use crate::processos::{com, Exec};
use crate::{console, cpu, diga, entrada, memoria, relogio};
use alloc::vec::Vec;
use basculante_comum::acpi::{Controladores, Energia, Lugar};
use basculante_comum::estado::{Erro, Id, Tipo};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modo {
    Desligar,
    Reiniciar,
    Suspender,
}

const PRIVILEGIO_DESLIGAR: u32 = 19;
/// Botão de energia nos registradores de aviso.
const BOTAO: u16 = 1 << 8;

struct Estado {
    e: Option<Energia>,
    /// Threads paradas pela suspensão, se ela está valendo.
    paradas: Option<Vec<Id>>,
    /// Sinalizado a cada aperto do botão, se um programa quis cuidar dele.
    botao: Id,
}

static ENERGIA: Celula<Estado> = Celula::nova(Estado { e: None, paradas: None, botao: 0 });

pub fn iniciar(e: Option<Energia>, c: &Controladores) -> Result<(), &'static str> {
    let e = e.ok_or("a ACPI não descreveu como desligar")?;
    // SAFETY: as portas vieram da tabela da ACPI, com a soma conferida.
    unsafe {
        if entrar16(e.controle[0]) & 1 == 0 && e.pedido.0 != 0 {
            // O firmware ainda cuida da energia: pede que passe para nós.
            sair8(e.pedido.0, e.pedido.1);
            if !relogio::aguardar(3000, || entrar16(e.controle[0]) & 1 != 0) {
                return Err("o firmware não passou o controle da energia");
            }
        }
    }
    ENERGIA.com(|s| s.e = Some(e));
    if e.botao {
        // SAFETY: como acima. Gravar 1 apaga um aviso antigo; depois, só o botão avisa.
        unsafe {
            for p in e.avisos.into_iter().filter(|p| *p != 0) {
                sair16(p, u16::MAX);
                sair16(p + e.metade, 0);
            }
            sair16(e.avisos[0] + e.metade, BOTAO);
        }
        entrada::ligar_linha(c, e.linha, VETOR_ENERGIA, true)?;
    }
    Ok(())
}

/// A interrupção da ACPI. Só ligamos o aviso do botão.
pub fn atender() {
    let apertou = ENERGIA.com(|s| {
        let e = s.e?;
        // SAFETY: portas da ACPI. Gravar de volta apaga os avisos vistos.
        Some(unsafe {
            let v = entrar16(e.avisos[0]);
            sair16(e.avisos[0], v);
            v & BOTAO != 0
        })
    });
    if apertou == Some(true) && !acordar() {
        let botao = ENERGIA.com(|s| s.botao);
        com(|x| {
            // Sem ninguém para perguntar o que fazer, o botão desliga, como no Windows.
            if botao == 0 || x.estado.mudar_evento(botao, true).is_err() {
                diga!("energia: botão apertado");
                pedir(x, Modo::Desligar);
            }
        });
    }
}

/// Primeiro tudo o que falta gravar vai aos discos; a dona dos volumes chama `fazer` no fim.
fn pedir(x: &mut Exec, m: Modo) {
    if x.arquivos.is_some() {
        x.mandar(Op::Energia(m), 0);
    } else {
        fazer_com(x, m);
    }
}

pub fn fazer(m: Modo) {
    com(|x| fazer_com(x, m));
}

fn fazer_com(x: &mut Exec, m: Modo) {
    match m {
        Modo::Desligar => desligar(),
        Modo::Reiniciar => reiniciar(),
        Modo::Suspender => suspender(x),
    }
}

fn desligar() -> ! {
    diga!("energia: desligando");
    if let Some(e) = ENERGIA.tentar(|s| s.e).flatten() {
        for (p, tipo) in e.controle.into_iter().zip(e.desligado) {
            if p != 0 {
                // SAFETY: portas e valores da ACPI para este estado.
                unsafe {
                    let v = entrar16(p) & !(7 << 10 | 1 << 13) | u16::from(tipo) << 10;
                    sair16(p, v);
                    sair16(p, v | 1 << 13);
                }
            }
        }
        relogio::aguardar(2000, || false);
    }
    diga!("Já pode desligar o computador.");
    cpu::parar()
}

fn reiniciar() -> ! {
    diga!("energia: reiniciando");
    if let Some((onde, valor)) = ENERGIA.tentar(|s| s.e?.reinicio).flatten() {
        match onde {
            // SAFETY: registrador que a ACPI dá para isto.
            Lugar::Porta(p) => unsafe { sair8(p, valor) },
            Lugar::Memoria(m) => {
                if let Ok(e) = memoria::mapear_dispositivo(m, 1) {
                    // SAFETY: como acima, recém-mapeado.
                    unsafe { (e as *mut u8).write_volatile(valor) };
                }
            }
        }
        relogio::aguardar(500, || false);
    }
    // SAFETY: linha de reinício do controlador de teclado antigo.
    unsafe { sair8(0x64, 0xfe) };
    relogio::aguardar(500, || false);
    cpu::parar()
}

fn suspender(x: &mut Exec) {
    let quais: Vec<Id> = x.threads_dos_programas().filter(|t| x.estado.suspender(*t).is_ok()).collect();
    diga!("energia: suspenso, com {} threads paradas", quais.len());
    ENERGIA.com(|s| s.paradas = Some(quais));
    console::apagar(true);
}

/// Volta da suspensão. Diz se estava suspenso.
pub fn acordar() -> bool {
    let Some(paradas) = ENERGIA.com(|s| s.paradas.take()) else { return false };
    console::apagar(false);
    com(|x| paradas.into_iter().for_each(|t| _ = x.estado.retomar(t)));
    diga!("energia: de volta");
    true
}

pub fn atender_chamada(numero: u64, a: u64) -> Result<u64, Erro> {
    com(|x| {
        let (_, p) = x.quem();
        x.estado.tem_privilegio(p, PRIVILEGIO_DESLIGAR)?;
        if numero == 95 {
            let m = match a {
                0 => Modo::Desligar,
                1 => Modo::Reiniciar,
                2 => Modo::Suspender,
                _ => return Err(Erro::Parametro),
            };
            pedir(x, m);
            return Ok(0);
        }
        // Evento que o botão liga. Enquanto existir, é o programa quem decide.
        let e = x.estado.criar_solto(Tipo::Evento { sinal: false, manual: false });
        let h = x.estado.abrir(p, e, basculante_comum::acessos::TUDO, false);
        // Só o handle o segura: se o programa acabar, o botão volta a desligar.
        x.estado.soltar(e);
        if h.is_ok() {
            ENERGIA.com(|s| s.botao = e);
        }
        h.map(u64::from)
    })
}
