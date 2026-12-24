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
    pub opcoes: &'a str,
    pub teste: bool,
    pub falha: bool,
    /// Tamanho pedido para a tela; sem ele, fica o que o firmware escolheu.
    pub tela: Option<Tamanho>,
    texto_da_tela: &'a str,
}

/// Largura e altura da tela, em pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tamanho {
    pub largura: u32,
    pub altura: u32,
}

impl Tamanho {
    /// Texto como `1280x720`.
    pub fn ler(t: &str) -> Option<Self> {
        let (l, a) = t.split_once('x')?;
        let numero = |t: &str| t.parse().ok().filter(|n| (1..=16384).contains(n));
        Some(Tamanho { largura: numero(l)?, altura: numero(a)? })
    }

    fn area(self) -> u64 {
        u64::from(self.largura) * u64::from(self.altura)
    }
}

/// O modo de vídeo que melhor atende ao pedido: o exato ou, sem ele, o maior que cabe nele.
pub fn escolher_modo(pedido: Tamanho, modos: impl Iterator<Item = (u32, Tamanho)>) -> Option<u32> {
    modos
        .filter(|(_, m)| m.largura <= pedido.largura && m.altura <= pedido.altura)
        // Entre iguais, o primeiro que o firmware ofereceu.
        .max_by_key(|(n, m)| (m.area(), core::cmp::Reverse(*n)))
        .map(|(n, _)| n)
}

impl<'a> Entrada<'a> {
    /// As chaves de uma entrada, na ordem em que o menu as mostra para editar.
    pub const CHAVES: [&'static str; 4] = ["kernel", "modulos", "opcoes", "tela"];

    /// Texto atual de uma chave; vazio se ela falta.
    pub fn valor(&self, chave: &str) -> &'a str {
        match chave {
            "nome" => self.nome,
            "kernel" => self.kernel,
            "modulos" => self.modulos,
            "opcoes" => self.opcoes,
            _ => self.texto_da_tela,
        }
    }

    /// Troca o valor de uma chave. Vazio apaga, menos em `kernel`. Se falhar, nada muda.
    pub fn mudar(&mut self, chave: &str, valor: &'a str) -> Result<(), Motivo> {
        match chave {
            "nome" => self.nome = valor,
            "kernel" if valor.is_empty() => return Err(Motivo::SemKernel),
            "kernel" => self.kernel = valor,
            "modulos" if valor.split_whitespace().count() > MAXIMO_MODULOS => {
                return Err(Motivo::ValorInvalido)
            }
            "modulos" => self.modulos = valor,
            "opcoes" => {
                let (mut teste, mut falha) = (false, false);
                for o in valor.split_whitespace() {
                    match o {
                        "teste" => teste = true,
                        "falha" => falha = true,
                        _ => return Err(Motivo::ValorInvalido),
                    }
                }
                (self.opcoes, self.teste, self.falha) = (valor, teste, falha);
            }
            "tela" => {
                let tela = if valor.is_empty() { None } else { Some(Tamanho::ler(valor).ok_or(Motivo::ValorInvalido)?) };
                (self.tela, self.texto_da_tela) = (tela, valor);
            }
            _ => return Err(Motivo::ChaveDesconhecida),
        }
        Ok(())
    }
}

/// Linha que a pessoa edita no menu, sempre pelo fim.
pub struct Linha {
    texto: [u8; Self::MAXIMO],
    n: usize,
}

impl Linha {
    pub const MAXIMO: usize = 1024;

    /// O que passar do máximo é cortado em uma letra inteira.
    pub fn nova(texto: &str) -> Self {
        let mut l = Linha { texto: [0; Self::MAXIMO], n: 0 };
        texto.chars().all(|c| l.por(c));
        l
    }

    pub fn texto(&self) -> &str {
        core::str::from_utf8(&self.texto[..self.n]).unwrap_or("")
    }

    /// Falso se a letra não serve ou não cabe.
    pub fn por(&mut self, c: char) -> bool {
        if c.is_control() || self.n + c.len_utf8() > Self::MAXIMO {
            return false;
        }
        self.n += c.encode_utf8(&mut self.texto[self.n..]).len();
        true
    }

    /// Apaga a última letra. Falso se não havia.
    pub fn apagar(&mut self) -> bool {
        let ultima = self.texto().chars().next_back();
        self.n -= ultima.map_or(0, char::len_utf8);
        ultima.is_some()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Config<'a> {
    entradas: [Entrada<'a>; MAXIMO_ENTRADAS],
    total: usize,
    pub padrao: usize,
    /// Segundos de menu; zero inicia direto.
    pub espera: u32,
    /// A última escolha vale como padrão na próxima vez.
    pub lembrar: bool,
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
            lembrar: false,
        };
        let mut padrao: Option<(usize, &str)> = None;
        let mut espera_vista = false;
        let mut lembrar_visto = false;
        // Chaves já vistas na entrada atual, um bit por posição.
        let mut vistas = 0u32;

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
                vistas = 0;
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
                    "lembrar" if lembrar_visto => return erro(Motivo::ChaveRepetida),
                    "lembrar" => {
                        c.lembrar = match valor {
                            "sim" => true,
                            "nao" | "não" => false,
                            _ => return erro(Motivo::ValorInvalido),
                        };
                        lembrar_visto = true;
                    }
                    _ => return erro(Motivo::ChaveDesconhecida),
                }
                continue;
            }
            // `nome` não se edita no menu, então fica no último bit.
            let bit = 1 << Entrada::CHAVES.iter().position(|k| *k == chave).unwrap_or(31);
            if vistas & bit != 0 {
                return erro(Motivo::ChaveRepetida);
            }
            if let Err(m) = c.entradas[c.total - 1].mudar(chave, valor) {
                return erro(m);
            }
            vistas |= bit;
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
