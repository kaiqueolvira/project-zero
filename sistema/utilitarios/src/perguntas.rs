//! Perguntas respondidas pela entrada padrão, com a resposta repetida na saída quando ela não vem do
//! teclado. Requisitos em `specs/U06/SPEC.md`, R85.

use crate::pares::Escrita;
use crate::texto::decodificar;
use crate::*;

const DISCO: u32 = 1;
const TECLADO: u32 = 2;

pub struct Respostas {
    entrada: Handle,
    tipo: u32,
    lido: Vec<u8>,
    acabou: bool,
}
impl Respostas {
    pub fn padrao() -> Self {
        let entrada = entrada_padrao();
        Self {
            entrada,
            // SAFETY: o canal é o da entrada padrão.
            tipo: unsafe { GetFileType(entrada) },
            lido: Vec::new(),
            acabou: false,
        }
    }

    fn ler_mais(&mut self) {
        let mut mais = [0; 512];
        let n = ler(self.entrada, &mut mais);
        self.acabou = n == 0;
        self.lido.extend_from_slice(&mais[..n])
    }

    /// Uma linha da entrada, ou `None` se ela já tinha acabado.
    pub fn linha(&mut self, tela: &mut Escrita) -> Option<Vec<u16>> {
        // O fim de um arquivo se vê antes de ler; o de um pipe, só depois.
        if self.tipo == DISCO && self.lido.is_empty() {
            self.ler_mais()
        }
        if self.acabou && (self.tipo != DISCO || self.lido.is_empty()) {
            return None;
        }
        let fim = loop {
            if let Some(n) = self.lido.iter().position(|&c| c == 10) {
                break n;
            }
            if self.acabou {
                break self.lido.len();
            }
            self.ler_mais()
        };
        let resto = self.lido.split_off((fim + 1).min(self.lido.len()));
        let mut linha = core::mem::replace(&mut self.lido, resto);
        let inteira = linha.len() > fim;
        linha.truncate(fim);
        if linha.last() == Some(&13) {
            linha.pop();
        }
        let linha = decodificar(pagina_do_terminal(false), &linha);
        if inteira {
            self.repetir(tela, &linha)
        }
        Some(linha)
    }

    /// Uma letra só, sem esperar o fim da linha; `None` se a entrada acabou.
    pub fn letra(&mut self, tela: &mut Escrita) -> Option<()> {
        if self.lido.is_empty() {
            self.ler_mais()
        }
        if self.lido.is_empty() {
            return None;
        }
        let c = self.lido.remove(0);
        self.repetir(tela, &decodificar(pagina_do_terminal(false), &[c]));
        Some(())
    }

    fn repetir(&self, tela: &mut Escrita, t: &[u16]) {
        if self.tipo != TECLADO {
            tela.letras(t);
            tela.texto("\r\n")
        }
    }
}

/// Perguntas de uma tecla só. Requisitos do `xcopy` em `specs/U06/SPEC.md`.
pub struct Teclas {
    entrada: Handle,
    terminal: bool,
    /// Um arquivo em disco, em que o fim se vê de primeira.
    arquivo: bool,
    ultima: u16,
    acabou: bool,
}
impl Teclas {
    pub fn padrao() -> Self {
        let entrada = entrada_padrao();
        Self {
            entrada,
            // SAFETY: o canal é o da entrada padrão.
            terminal: unsafe { GetFileType(entrada) } == TECLADO,
            // SAFETY: como acima.
            arquivo: unsafe { GetFileType(entrada) } == 1,
            ultima: 0,
            acabou: false,
        }
    }

    /// Uma pergunta nova esquece a última tecla.
    pub fn esquecer(&mut self) {
        self.ultima = 0
    }

    /// Espera uma tecla qualquer; `None` se a entrada já tinha acabado.
    pub fn esperar(&mut self, tela: &mut Escrita) -> Option<()> {
        let mut b = [0];
        if ler(self.entrada, &mut b) == 0 {
            // Observado: o fim de um arquivo vale por um espaço.
            if !self.arquivo {
                return None;
            }
            b = [32]
        }
        self.ecoar(tela, &decodificar(pagina_do_terminal(false), &b));
        Some(())
    }

    fn ecoar(&self, tela: &mut Escrita, t: &[u16]) {
        if !self.terminal {
            tela.letras(t);
            tela.texto("\r\n");
            tela.s.gravar()
        }
    }

    /// Uma tecla, com eco e fim de linha. Observado: quando um cano acaba, a última tecla vale mais
    /// uma vez, em maiúscula; depois disso, `None`. Num arquivo, `None` de primeira.
    pub fn uma(&mut self, tela: &mut Escrita) -> Option<u16> {
        let mut b = [0];
        if ler(self.entrada, &mut b) == 1 {
            self.ultima = decodificar(pagina_do_terminal(false), &b)
                .first()
                .copied()
                .unwrap_or(0)
        } else if self.arquivo || core::mem::replace(&mut self.acabou, true) {
            return None;
        } else if (97..=122).contains(&self.ultima) {
            self.ultima -= 32
        }
        self.ecoar(tela, &[self.ultima]);
        Some(self.ultima)
    }
}
