//! F02: leitura de executáveis e DLLs (PE/COFF). Requisitos em `specs/F02/SPEC.md`.

use crate::leitor::{Erro, Leitor};

/// Ordinais têm 16 bits, então não pode haver mais exportações que isso.
const MAXIMO_EXPORTACOES: u32 = 0x1_0000;
/// Tetos contra arquivos que reaproveitam a mesma tabela para multiplicar o trabalho.
const MAXIMO_NOMES: u32 = 0x10_0000;
const MAXIMO_IMPORTACOES: usize = 0x10_0000;
const MAXIMO_TEXTO: usize = 0x1000;

const PAGINA: u32 = 0x1000;
const SETOR: u32 = 0x200;

pub const DIRETORIO_EXPORTACOES: usize = 0;
pub const DIRETORIO_IMPORTACOES: usize = 1;
pub const DIRETORIO_RECURSOS: usize = 2;
pub const DIRETORIO_EXCECOES: usize = 3;
pub const DIRETORIO_RELOCACOES: usize = 5;
pub const DIRETORIO_IMPORTACOES_TARDIAS: usize = 13;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Secao {
    pub nome: [u8; 8],
    pub endereco: u32,
    pub tamanho_memoria: u32,
    pub posicao_arquivo: u32,
    pub tamanho_arquivo: u32,
    pub opcoes: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Diretorio {
    pub endereco: u32,
    pub tamanho: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Destino {
    Endereco(u32),
    /// Encaminhada para outra DLL, no formato `DLL.Nome` ou `DLL.#ordinal`.
    Encaminhada(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exportacao {
    pub ordinal: u32,
    pub nome: Option<Vec<u8>>,
    pub destino: Destino,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Simbolo {
    Nome(Vec<u8>),
    Ordinal(u16),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Importacao {
    pub dll: Vec<u8>,
    /// Onde o carregador escreve os endereços, um por símbolo.
    pub enderecos: u32,
    pub simbolos: Vec<Simbolo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Relocacao {
    pub endereco: u32,
    pub tipo: u8,
}

/// Pedaço do arquivo que aparece na memória. O que não vem do arquivo é zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trecho {
    pub endereco: u32,
    pub posicao: u32,
    pub tamanho: u32,
}

/// Cabeçalhos já conferidos de um arquivo PE. As tabelas são lidas sob demanda.
#[derive(Debug, Clone)]
pub struct Executavel<'a> {
    dados: &'a [u8],
    /// Onde o cabeçalho opcional começa e o tamanho que ele declara.
    opcional: (usize, usize),
    pub maquina: u16,
    pub caracteristicas: u16,
    /// PE32+, com endereços de 64 bits.
    pub largo: bool,
    pub entrada: u32,
    pub base: u64,
    pub alinhamento_memoria: u32,
    pub alinhamento_arquivo: u32,
    pub tamanho_imagem: u32,
    pub tamanho_cabecalhos: u32,
    pub subsistema: u16,
    /// Pilha pedida para cada thread.
    pub pilha: u64,
    pub opcoes_dll: u16,
    pub diretorios: Vec<Diretorio>,
    pub secoes: Vec<Secao>,
}

impl Secao {
    /// Tamanho na memória; zero quer dizer o mesmo do arquivo.
    fn na_memoria(&self) -> u32 {
        match self.tamanho_memoria {
            0 => self.tamanho_arquivo,
            t => t,
        }
    }

    fn fim_no_arquivo(&self) -> u64 {
        u64::from(self.posicao_arquivo) + u64::from(self.tamanho_arquivo)
    }

    /// O arquivo é lido em setores inteiros, e só até a última página da seção.
    fn trecho(&self, alinhamento: u32) -> Option<Trecho> {
        if self.posicao_arquivo == 0 || self.tamanho_arquivo == 0 {
            return None;
        }
        let posicao = self.posicao_arquivo & !(SETOR - 1);
        let lido = self
            .fim_no_arquivo()
            .next_multiple_of(alinhamento.max(SETOR).into())
            - u64::from(posicao);
        let cabe = u64::from(self.na_memoria()).next_multiple_of(PAGINA.into());
        Some(Trecho {
            endereco: self.endereco,
            posicao,
            tamanho: lido.min(cabe).try_into().unwrap_or(u32::MAX),
        })
    }
}

impl<'a> Executavel<'a> {
    pub fn ler(dados: &'a [u8]) -> Result<Self, Erro> {
        let mut l = Leitor::em(dados, 0);
        if l.bytes(2)? != b"MZ" {
            return Err(Erro {
                posicao: 0,
                motivo: "não é um executável",
            });
        }
        let inicio = Leitor::em(dados, 0x3C).u32()? as usize;
        let mut l = Leitor::em(dados, inicio);
        if l.bytes(4)? != b"PE\0\0" {
            return Err(Erro {
                posicao: inicio,
                motivo: "assinatura PE ausente",
            });
        }
        let maquina = l.u16()?;
        let quantidade_secoes = l.u16()?;
        l.bytes(12)?;
        let tamanho_opcional = usize::from(l.u16()?);
        let caracteristicas = l.u16()?;

        let inicio_opcional = l.posicao();
        // O tamanho declarado só diz onde começam as seções; pode ser menor que os campos.
        l.bytes(tamanho_opcional)?;
        let campo = |posicao| Leitor::em(dados, inicio_opcional + posicao);
        let largo = match campo(0).u16()? {
            0x10B => false,
            0x20B => true,
            _ => {
                return Err(Erro {
                    posicao: inicio_opcional,
                    motivo: "tipo de executável desconhecido",
                })
            }
        };
        let base = if largo {
            campo(24).u64()?
        } else {
            campo(28).u32()?.into()
        };
        let tabela = if largo { 108 } else { 92 };
        let quantidade = campo(tabela).u32()?.min(16) as usize;
        let mut l_dir = campo(tabela + 4);
        let mut diretorios = Vec::with_capacity(quantidade);
        for _ in 0..quantidade {
            diretorios.push(Diretorio {
                endereco: l_dir.u32()?,
                tamanho: l_dir.u32()?,
            });
        }

        let mut secoes = Vec::with_capacity(quantidade_secoes.into());
        for _ in 0..quantidade_secoes {
            let mut nome = [0; 8];
            nome.copy_from_slice(l.bytes(8)?);
            let tamanho_memoria = l.u32()?;
            let endereco = l.u32()?;
            let tamanho_arquivo = l.u32()?;
            let posicao_arquivo = l.u32()?;
            l.bytes(12)?;
            let opcoes = l.u32()?;
            secoes.push(Secao {
                nome,
                endereco,
                tamanho_memoria,
                posicao_arquivo,
                tamanho_arquivo,
                opcoes,
            });
        }

        Ok(Self {
            dados,
            opcional: (inicio_opcional, tamanho_opcional),
            maquina,
            caracteristicas,
            largo,
            entrada: campo(16).u32()?,
            base,
            alinhamento_memoria: campo(32).u32()?,
            alinhamento_arquivo: campo(36).u32()?,
            tamanho_imagem: campo(56).u32()?,
            tamanho_cabecalhos: campo(60).u32()?,
            subsistema: campo(68).u16()?,
            pilha: if largo {
                campo(72).u64()?
            } else {
                campo(72).u32()?.into()
            },
            opcoes_dll: campo(70).u16()?,
            diretorios,
            secoes,
        })
    }

    pub fn diretorio(&self, indice: usize) -> Option<Diretorio> {
        self.diretorios
            .get(indice)
            .copied()
            .filter(|d| d.endereco != 0)
    }

    /// Como o Windows põe o arquivo na memória, ou por que ele o recusa.
    pub fn mapa(&self) -> Result<Vec<Trecho>, Erro> {
        let exigir = |certo: bool, motivo| {
            if certo {
                Ok(())
            } else {
                Err(Erro { posicao: 0, motivo })
            }
        };
        let par = matches!(
            (self.maquina, self.largo),
            (0x14C | 0x1C4, false) | (0x8664 | 0xAA64, true)
        );
        exigir(par, "máquina não combina com o tipo de executável")?;
        exigir(
            self.caracteristicas & 2 != 0,
            "arquivo não marcado como executável",
        )?;
        exigir(
            self.base.is_multiple_of(0x1_0000),
            "base fora do alinhamento de 64 KB",
        )?;
        let (inicio, tamanho) = self.opcional;
        exigir(
            inicio.is_multiple_of(4) && tamanho >= 64 && tamanho.is_multiple_of(8),
            "cabeçalho opcional desalinhado ou curto",
        )?;
        let (memoria, arquivo) = (self.alinhamento_memoria, self.alinhamento_arquivo);
        exigir(
            memoria.is_power_of_two()
                && arquivo.is_power_of_two()
                && arquivo <= memoria
                && (arquivo >= SETOR || arquivo == memoria && memoria < PAGINA),
            "alinhamentos inválidos",
        )?;
        exigir(
            self.tamanho_cabecalhos < self.tamanho_imagem,
            "tamanho dos cabeçalhos inválido",
        )?;
        exigir(self.secoes.len() <= 96, "seções demais")?;
        let trechos = if self.alinhamento_baixo() {
            let arm = matches!(self.maquina, 0x1C4 | 0xAA64);
            exigir(!arm, "alinhamento pequeno em executável ARM")?;
            for s in &self.secoes {
                exigir(
                    s.posicao_arquivo == s.endereco && s.tamanho_memoria <= s.tamanho_arquivo,
                    "seção em outro lugar com alinhamento pequeno",
                )?;
                exigir(s.fim_no_arquivo() < 1 << 32, "seção passa de 4 GB")?;
            }
            vec![self.trecho_dos_cabecalhos()]
        } else {
            exigir(
                self.tamanho_cabecalhos > 0,
                "tamanho dos cabeçalhos inválido",
            )?;
            let imagem = u64::from(self.tamanho_imagem).next_multiple_of(PAGINA.into());
            let arredondar = |v: u64| v.next_multiple_of(memoria.into());
            let mut esperado = arredondar(self.tamanho_cabecalhos.into());
            for s in &self.secoes {
                exigir(
                    u64::from(s.endereco) == esperado && s.na_memoria() > 0,
                    "seções fora de ordem ou com buracos",
                )?;
                let fim = s.fim_no_arquivo().next_multiple_of(arquivo.into());
                exigir(
                    s.tamanho_arquivo == 0 || fim < 1 << 32,
                    "seção passa de 4 GB",
                )?;
                esperado = arredondar(esperado + u64::from(s.na_memoria()));
                exigir(esperado <= imagem, "seção passa do fim da imagem")?;
            }
            // O Windows só olha a última; nas outras, o que falta no arquivo vira zero.
            let ultima = self.secoes.last().ok_or(Erro {
                posicao: 0,
                motivo: "executável sem seções",
            })?;
            exigir(
                ultima.tamanho_arquivo == 0 || ultima.fim_no_arquivo() <= self.dados.len() as u64,
                "última seção passa do fim do arquivo",
            )?;
            std::iter::once(self.trecho_dos_cabecalhos())
                .chain(self.secoes.iter().filter_map(|s| s.trecho(arquivo)))
                .collect()
        };
        let no_arquivo = |mut t: Trecho| {
            let resto = self.dados.len().saturating_sub(t.posicao as usize);
            t.tamanho = t.tamanho.min(resto.try_into().unwrap_or(u32::MAX));
            t
        };
        Ok(trechos.into_iter().map(no_arquivo).collect())
    }

    /// Com seções menores que uma página, a memória é uma cópia direta do arquivo.
    fn alinhamento_baixo(&self) -> bool {
        self.alinhamento_memoria < PAGINA
    }

    fn trecho_dos_cabecalhos(&self) -> Trecho {
        Trecho {
            endereco: 0,
            posicao: 0,
            tamanho: if self.alinhamento_baixo() {
                self.tamanho_imagem.max(PAGINA)
            } else {
                self.tamanho_cabecalhos
            },
        }
    }

    /// Bytes do arquivo que ficam a partir de um endereço relativo à base.
    pub(crate) fn a_partir_de(&self, endereco: u32) -> Result<&'a [u8], Erro> {
        let fora = Erro {
            posicao: endereco as usize,
            motivo: "endereço sem dados no arquivo",
        };
        let contem = |t: &Trecho| {
            endereco
                .checked_sub(t.endereco)
                .is_some_and(|d| d < t.tamanho)
        };
        let trecho = Some(self.trecho_dos_cabecalhos())
            .filter(contem)
            .or_else(|| {
                let trechos = self
                    .secoes
                    .iter()
                    .filter_map(|s| s.trecho(self.alinhamento_arquivo));
                trechos.into_iter().find(contem)
            })
            .ok_or(fora.clone())?;
        let inicio = trecho.posicao as usize;
        let fim = inicio.saturating_add(trecho.tamanho as usize);
        self.dados
            .get(inicio + (endereco - trecho.endereco) as usize..fim.min(self.dados.len()))
            .ok_or(fora)
    }

    fn leitor(&self, endereco: u32) -> Result<Leitor<'a>, Erro> {
        Ok(Leitor::em(self.a_partir_de(endereco)?, 0))
    }

    /// Texto terminado em zero.
    fn texto(&self, endereco: u32) -> Result<Vec<u8>, Erro> {
        let dados = self.a_partir_de(endereco)?;
        let fim = dados.iter().take(MAXIMO_TEXTO).position(|b| *b == 0);
        let fim = fim.ok_or(Erro {
            posicao: endereco as usize,
            motivo: "texto sem fim",
        })?;
        Ok(dados[..fim].to_vec())
    }

    /// Exportações em ordem de ordinal. Um ordinal com vários nomes aparece uma vez por nome.
    pub fn exportacoes(&self) -> Result<Vec<Exportacao>, Erro> {
        let Some(d) = self.diretorio(DIRETORIO_EXPORTACOES) else {
            return Ok(Vec::new());
        };
        let mut l = self.leitor(d.endereco)?;
        l.bytes(16)?;
        let primeiro_ordinal = l.u32()?;
        let funcoes = l.u32()?;
        let quantidade_nomes = l.u32()?;
        let tabela_funcoes = l.u32()?;
        let tabela_nomes = l.u32()?;
        let tabela_ordinais = l.u32()?;
        if funcoes > MAXIMO_EXPORTACOES || quantidade_nomes > MAXIMO_NOMES {
            return Err(Erro {
                posicao: d.endereco as usize,
                motivo: "exportações demais",
            });
        }

        let mut nomes = vec![Vec::new(); funcoes as usize];
        if quantidade_nomes > 0 {
            let mut enderecos = self.leitor(tabela_nomes)?;
            let mut indices = self.leitor(tabela_ordinais)?;
            for _ in 0..quantidade_nomes {
                let nome = self.texto(enderecos.u32()?)?;
                if let Some(lista) = nomes.get_mut(usize::from(indices.u16()?)) {
                    lista.push(nome);
                }
            }
        }

        let mut saida = Vec::new();
        if funcoes == 0 {
            return Ok(saida);
        }
        let mut l = self.leitor(tabela_funcoes)?;
        for (indice, nomes) in (0..funcoes).zip(nomes) {
            let endereco = l.u32()?;
            if endereco == 0 {
                continue;
            }
            let ordinal = primeiro_ordinal.wrapping_add(indice);
            let dentro = endereco
                .checked_sub(d.endereco)
                .is_some_and(|x| x < d.tamanho);
            let destino = if dentro {
                Destino::Encaminhada(self.texto(endereco)?)
            } else {
                Destino::Endereco(endereco)
            };
            if nomes.is_empty() {
                saida.push(Exportacao {
                    ordinal,
                    nome: None,
                    destino,
                });
            } else {
                saida.extend(nomes.into_iter().map(|nome| Exportacao {
                    ordinal,
                    nome: Some(nome),
                    destino: destino.clone(),
                }));
            }
        }
        Ok(saida)
    }

    pub fn importacoes(&self) -> Result<Vec<Importacao>, Erro> {
        self.ler_importacoes(DIRETORIO_IMPORTACOES, |l| {
            let nomes = l.u32()?;
            l.bytes(8)?;
            let dll = l.u32()?;
            let enderecos = l.u32()?;
            // Sem uma lista utilizável, a tabela de endereços ainda traz os mesmos itens.
            let lista = if nomes == 0 || nomes > self.tamanho_imagem {
                enderecos
            } else {
                nomes
            };
            // O Windows encerra no descritor sem tabela de endereços, mesmo com lista.
            Ok((dll, if enderecos == 0 { 0 } else { lista }, enderecos))
        })
    }

    /// DLLs carregadas só no primeiro uso.
    pub fn importacoes_tardias(&self) -> Result<Vec<Importacao>, Erro> {
        let base = self.base;
        self.ler_importacoes(DIRETORIO_IMPORTACOES_TARDIAS, |l| {
            let relativo = l.u32()? & 1 != 0;
            let dll = l.u32()?;
            l.bytes(4)?;
            let enderecos = l.u32()?;
            let nomes = l.u32()?;
            l.bytes(12)?;
            // Formato antigo de 32 bits guarda endereços absolutos.
            let ajuste = |e: u32| {
                if relativo || e == 0 {
                    e
                } else {
                    e.wrapping_sub(base as u32)
                }
            };
            Ok((ajuste(dll), ajuste(nomes), ajuste(enderecos)))
        })
    }

    /// `descritor` devolve onde estão o nome da DLL, a lista de símbolos e a tabela de endereços.
    fn ler_importacoes(
        &self,
        diretorio: usize,
        descritor: impl Fn(&mut Leitor) -> Result<(u32, u32, u32), Erro>,
    ) -> Result<Vec<Importacao>, Erro> {
        let mut saida = Vec::new();
        let Some(d) = self.diretorio(diretorio) else {
            return Ok(saida);
        };
        let mut l = self.leitor(d.endereco)?;
        let mut total = 0;
        loop {
            let (dll, lista, enderecos) = descritor(&mut l)?;
            if dll == 0 || lista == 0 {
                return Ok(saida);
            }
            let mut entradas = self.leitor(lista)?;
            let mut simbolos = Vec::new();
            loop {
                let (valor, por_ordinal) = if self.largo {
                    let v = entradas.u64()?;
                    (v, v >> 63 != 0)
                } else {
                    let v = entradas.u32()?;
                    (v.into(), v >> 31 != 0)
                };
                if valor == 0 {
                    break;
                }
                total += 1;
                if total > MAXIMO_IMPORTACOES {
                    return Err(l.erro("importações demais"));
                }
                simbolos.push(if por_ordinal {
                    Simbolo::Ordinal(valor as u16)
                } else {
                    // Os 2 bytes antes do nome são só uma dica de busca.
                    Simbolo::Nome(self.texto((valor as u32 & 0x7FFF_FFFF).wrapping_add(2))?)
                });
            }
            saida.push(Importacao {
                dll: self.texto(dll)?,
                enderecos,
                simbolos,
            });
        }
    }

    /// Pontos a corrigir quando a imagem não fica na base preferida.
    pub fn relocacoes(&self) -> Result<Vec<Relocacao>, Erro> {
        let mut saida = Vec::new();
        let Some(d) = self.diretorio(DIRETORIO_RELOCACOES) else {
            return Ok(saida);
        };
        let mut l = self.leitor(d.endereco)?;
        let bloco = l.bytes(d.tamanho as usize)?;
        let mut l = Leitor::em(bloco, 0);
        while !l.acabou() {
            let pagina = l.u32()?;
            let tamanho = l.u32()? as usize;
            let entradas = tamanho
                .checked_sub(8)
                .ok_or_else(|| l.erro("bloco de relocação inválido"))?;
            for par in l.bytes(entradas)?.as_chunks::<2>().0 {
                let v = u16::from_le_bytes(*par);
                // Tipo 0 é só preenchimento.
                if v >> 12 != 0 {
                    let endereco = pagina.wrapping_add(u32::from(v & 0xFFF));
                    saida.push(Relocacao {
                        endereco,
                        tipo: (v >> 12) as u8,
                    });
                }
            }
        }
        Ok(saida)
    }
}
