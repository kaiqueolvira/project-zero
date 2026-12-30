//! Saída de texto: porta serial COM1 e tela.

use crate::celula::Celula;
use crate::cpu::{entrar8, sair8};
use crate::fonte;
use basculante_comum::entrega::Tela;
use core::fmt::{self, Write};

const COM1: u16 = 0x3f8;
const COLUNAS: usize = 240;
const LINHAS: usize = 100;
const FUNDO: u32 = 0x10_1c_2c;
const LETRA: u32 = 0xe8_ee_f4;

struct Saida {
    serial: bool,
    /// Fica no lugar definitivo: é grande demais para passar pela pilha.
    tela: Quadro,
    tela_ligada: bool,
}

struct Quadro {
    memoria: *mut u32,
    tela: Tela,
    escala: usize,
    colunas: usize,
    linhas: usize,
    x: usize,
    y: usize,
    texto: [[char; COLUNAS]; LINHAS],
    /// Durante a suspensão, o texto é guardado mas não aparece.
    apagada: bool,
}

// SAFETY: o ponteiro é a memória da tela, usada só através da `Celula`.
unsafe impl Send for Quadro {}

static SAIDA: Celula<Saida> = Celula::nova(Saida {
    serial: false,
    tela: Quadro {
        memoria: core::ptr::null_mut(),
        tela: Tela { endereco: 0, largura: 0, altura: 0, passo: 0, vermelho_primeiro: 0 },
        escala: 1,
        colunas: 0,
        linhas: 0,
        x: 0,
        y: 0,
        texto: [[' '; COLUNAS]; LINHAS],
        apagada: false,
    },
    tela_ligada: false,
});

/// Configura 115200 bps, 8 bits, sem paridade, com fila. Funciona antes de tudo.
pub fn iniciar_serial() {
    // SAFETY: sequência usual do 16550 na porta padrão; sem o chip, as escritas se perdem.
    let existe = unsafe {
        sair8(COM1 + 1, 0);
        sair8(COM1 + 3, 0x80);
        sair8(COM1, 1);
        sair8(COM1 + 1, 0);
        sair8(COM1 + 3, 3);
        sair8(COM1 + 2, 0xc7);
        sair8(COM1 + 4, 3);
        // Sem o chip, o barramento devolve tudo ligado.
        entrar8(COM1 + 5) != 0xff
    };
    SAIDA.com(|s| s.serial = existe);
}

/// # Safety
/// `memoria` precisa apontar para `passo * altura` pixels mapeados para sempre.
pub unsafe fn iniciar_tela(memoria: *mut u32, tela: Tela) {
    let escala = if tela.largura >= 1200 { 2 } else { 1 };
    SAIDA.com(|s| {
        let q = &mut s.tela;
        q.memoria = memoria;
        q.tela = tela;
        q.escala = escala;
        q.colunas = (tela.largura as usize / (fonte::LARGURA * escala)).min(COLUNAS);
        q.linhas = (tela.altura as usize / (fonte::ALTURA * escala)).min(LINHAS);
        s.tela_ligada = q.colunas > 0 && q.linhas > 0;
        q.limpar(FUNDO);
    });
}

impl Quadro {
    fn pixel(&mut self, x: usize, y: usize, cor: u32) {
        let cor = if self.tela.vermelho_primeiro != 0 { cor.swap_bytes() >> 8 } else { cor };
        if x < self.tela.largura as usize && y < self.tela.altura as usize {
            // SAFETY: dentro da tela, cuja memória foi garantida em `iniciar_tela`.
            unsafe { self.memoria.add(y * self.tela.passo as usize + x).write_volatile(cor) }
        }
    }

    fn limpar(&mut self, cor: u32) {
        for y in 0..self.tela.altura as usize {
            for x in 0..self.tela.largura as usize {
                self.pixel(x, y, cor);
            }
        }
    }

    fn desenhar(&mut self, coluna: usize, linha: usize, c: char) {
        if self.texto[linha][coluna] == c {
            return;
        }
        self.texto[linha][coluna] = c;
        if self.apagada {
            return;
        }
        let desenho = fonte::desenho(c);
        let e = self.escala;
        for y in 0..fonte::ALTURA * e {
            for x in 0..fonte::LARGURA * e {
                let aceso = desenho[y / e] & (0x20 >> (x / e)) != 0;
                self.pixel(
                    coluna * fonte::LARGURA * e + x,
                    linha * fonte::ALTURA * e + y,
                    if aceso { LETRA } else { FUNDO },
                );
            }
        }
    }

    fn letra(&mut self, c: char) {
        match c {
            '\n' => {
                self.x = 0;
                self.y += 1;
            }
            '\r' => self.x = 0,
            _ => {
                if self.x == self.colunas {
                    self.letra('\n');
                }
                self.desenhar(self.x, self.y, c);
                self.x += 1;
            }
        }
        if self.y == self.linhas {
            self.y -= 1;
            for l in 0..self.linhas {
                for col in 0..self.colunas {
                    let c = if l + 1 < self.linhas { self.texto[l + 1][col] } else { ' ' };
                    self.desenhar(col, l, c);
                }
            }
        }
    }
}

/// Apaga a tela, ou volta a mostrar o que há nela.
pub fn apagar(sim: bool) {
    SAIDA.com(|s| {
        if !s.tela_ligada || s.tela.apagada == sim {
            return;
        }
        let q = &mut s.tela;
        q.apagada = sim;
        q.limpar(if sim { 0 } else { FUNDO });
        for l in (0..q.linhas).filter(|_| !sim) {
            for c in 0..q.colunas {
                // Espaços já estão desenhados: são o fundo.
                let letra = core::mem::replace(&mut q.texto[l][c], ' ');
                q.desenhar(c, l, letra);
            }
        }
    });
}

fn enviar_serial(b: u8) {
    // SAFETY: consulta e escreve no 16550. A espera tem limite, para uma porta com defeito não
    // prender o kernel.
    unsafe {
        for _ in 0..100_000 {
            if entrar8(COM1 + 5) & 0x20 != 0 {
                break;
            }
        }
        sair8(COM1, b);
    }
}

impl Write for Saida {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        if self.serial {
            for b in s.bytes() {
                if b == b'\n' {
                    enviar_serial(b'\r');
                }
                enviar_serial(b);
            }
        }
        if self.tela_ligada {
            s.chars().for_each(|c| self.tela.letra(c));
        }
        Ok(())
    }
}

/// Só pela serial e sem depender do estado: usado quando o kernel já falhou.
struct Emergencia;
impl Write for Emergencia {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        s.bytes().for_each(enviar_serial);
        Ok(())
    }
}

/// As últimas mensagens, para o relatório de uma falha.
struct Diario {
    b: [u8; 8192],
    total: usize,
}

static DIARIO: Celula<Diario> = Celula::nova(Diario { b: [0; 8192], total: 0 });

impl Write for Diario {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.bytes() {
            self.b[self.total % self.b.len()] = c;
            self.total += 1;
        }
        Ok(())
    }
}

/// Dá a `f` o que há no diário, do mais antigo ao mais novo.
pub fn diario<R>(f: impl FnOnce([&[u8]; 2]) -> R) -> Option<R> {
    DIARIO.tentar(|d| {
        let (novos, velhos) = d.b.split_at(d.total % d.b.len());
        f([if d.total > d.b.len() { velhos } else { &[] }, novos])
    })
}

pub fn escrever(a: fmt::Arguments) {
    DIARIO.tentar(|d| { let _ = d.write_fmt(a); });
    if SAIDA.tentar(|s| { let _ = s.write_fmt(a); }).is_none() {
        let _ = Emergencia.write_fmt(a);
    }
}

#[macro_export]
macro_rules! diga {
    ($($a:tt)*) => { $crate::console::escrever(format_args!("{}\n", format_args!($($a)*))) };
}
