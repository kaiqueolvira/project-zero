//! Configuração de boot (spec B02).

use crate::entrega::MAXIMO_MODULOS;

pub const MAXIMO_ENTRADAS: usize = 9;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Entrada<'a> {
    pub id: &'a str,
    pub nome: &'a str,
    pub kernel: &'a str,
    /// Caminhos separados por espaço; o primeiro é o programa inicial.
    pub modulos: &'a str,
    pub teste: bool,
    pub falha: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Config<'a> {
    entradas: [Entrada<'a>; MAXIMO_ENTRADAS],
    total: usize,
    pub padrao: usize,
    /// Segundos de menu; zero inicia direto.
    pub espera: u32,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Motivo {
    NaoEUtf8,
    LinhaSemIgual,
    ChaveDesconhecida,
    ChaveRepetida,
    ValorInvalido,
    EntradaRepetida,
    EntradasDemais,
    SemEntradas,
    SemKernel,
    PadraoInexistente,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Erro {
    /// Zero quando o problema é do arquivo inteiro.
    pub linha: usize,
    pub motivo: Motivo,
}

impl<'a> Config<'a> {
    pub fn entradas(&self) -> &[Entrada<'a>] {
        &self.entradas[..self.total]
    }

    pub fn ler(bytes: &'a [u8]) -> Result<Self, Erro> {
        let texto = core::str::from_utf8(bytes)
            .map_err(|_| Erro { linha: 0, motivo: Motivo::NaoEUtf8 })?;
        let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
        let mut c = Config {
            entradas: [Entrada::default(); MAXIMO_ENTRADAS],
            total: 0,
            padrao: 0,
            espera: 0,
        };
        let mut padrao: Option<(usize, &str)> = None;
        let mut espera_vista = false;
        let mut opcoes_vistas = false;

        for (i, linha) in texto.lines().enumerate() {
            let erro = |motivo| Err(Erro { linha: i + 1, motivo });
            let linha = linha.trim();
            if linha.is_empty() || linha.starts_with('#') {
                continue;
            }
            if let Some(id) = linha.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                let id = id.trim();
                if id.is_empty() {
                    return erro(Motivo::ValorInvalido);
                }
                if c.entradas().iter().any(|e| e.id == id) {
                    return erro(Motivo::EntradaRepetida);
                }
                if c.total == MAXIMO_ENTRADAS {
                    return erro(Motivo::EntradasDemais);
                }
                c.entradas[c.total].id = id;
                c.total += 1;
                opcoes_vistas = false;
                continue;
            }
            let Some((chave, valor)) = linha.split_once('=') else {
                return erro(Motivo::LinhaSemIgual);
            };
            let (chave, valor) = (chave.trim(), valor.trim());
            if valor.is_empty() {
                return erro(Motivo::ValorInvalido);
            }
            if c.total == 0 {
                match chave {
                    "padrao" if padrao.is_some() => return erro(Motivo::ChaveRepetida),
                    "padrao" => padrao = Some((i + 1, valor)),
                    "espera" if espera_vista => return erro(Motivo::ChaveRepetida),
                    "espera" => match valor.parse() {
                        Ok(v) if v <= 3600 => {
                            c.espera = v;
                            espera_vista = true;
                        }
                        _ => return erro(Motivo::ValorInvalido),
                    },
                    _ => return erro(Motivo::ChaveDesconhecida),
                }
                continue;
            }
            let e = &mut c.entradas[c.total - 1];
            match chave {
                "nome" if !e.nome.is_empty() => return erro(Motivo::ChaveRepetida),
                "nome" => e.nome = valor,
                "kernel" if !e.kernel.is_empty() => return erro(Motivo::ChaveRepetida),
                "kernel" => e.kernel = valor,
                "modulos" if !e.modulos.is_empty() => return erro(Motivo::ChaveRepetida),
                "modulos" if valor.split_whitespace().count() > MAXIMO_MODULOS => {
                    return erro(Motivo::ValorInvalido)
                }
                "modulos" => e.modulos = valor,
                "opcoes" if opcoes_vistas => return erro(Motivo::ChaveRepetida),
                "opcoes" => {
                    opcoes_vistas = true;
                    for o in valor.split_whitespace() {
                        match o {
                            "teste" => e.teste = true,
                            "falha" => e.falha = true,
                            _ => return erro(Motivo::ValorInvalido),
                        }
                    }
                }
                _ => return erro(Motivo::ChaveDesconhecida),
            }
        }

        if c.total == 0 {
            return Err(Erro { linha: 0, motivo: Motivo::SemEntradas });
        }
        for e in &mut c.entradas[..c.total] {
            if e.kernel.is_empty() {
                return Err(Erro { linha: 0, motivo: Motivo::SemKernel });
            }
            if e.nome.is_empty() {
                e.nome = e.id;
            }
        }
        if let Some((linha, id)) = padrao {
            c.padrao = c
                .entradas()
                .iter()
                .position(|e| e.id == id)
                .ok_or(Erro { linha, motivo: Motivo::PadraoInexistente })?;
        }
        Ok(c)
    }
}
