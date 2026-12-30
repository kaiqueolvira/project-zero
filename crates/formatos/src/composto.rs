//! F06: arquivo composto OLE. Requisitos em `specs/F06/SPEC.md`.
//!
//! O Windows confere pouco ao abrir e só percebe uma tabela ou árvore quebrada quando passa por ela.
//! Este leitor faz o mesmo, nos mesmos pontos.

mod gravar;

use crate::leitor::{Erro, Leitor};
use gravar::{chave, proibida, Chave};
pub use gravar::{gravar, Novo, Versao};
use std::cell::Cell;

const ASSINATURA: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
const FIM_DA_CADEIA: u32 = 0xFFFF_FFFE;
const AUSENTE: u32 = 0xFFFF_FFFF;
const TAMANHO_ENTRADA: usize = 128;
const TAMANHO_MINI: usize = 64;
const LIMITE_MINI: u64 = 4096;
const INDICE_NO_CABECALHO: usize = 109;
/// Teto nosso: caminhos sem limite custariam memória ao quadrado.
const PROFUNDIDADE_MAXIMA: usize = 256;
/// Quantos trechos seguidos o Windows lembra durante uma leitura.
const TRECHOS_LEMBRADOS: usize = 32;
/// Teto nosso de entradas visitadas ao listar, além de quatro por entrada do arquivo.
const VISITAS_EXTRAS: usize = 1 << 22;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Pasta,
    Fluxo,
}

/// Pasta ou fluxo, com o caminho a partir da raiz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub caminho: Vec<Vec<u16>>,
    pub tipo: Tipo,
    pub classe: [u8; 16],
    pub estado: u32,
    /// Datas em FILETIME; zero = ausente.
    pub criacao: u64,
    pub alteracao: u64,
    /// Tamanho declarado; o conteúdo pode ser menor num arquivo cortado.
    pub tamanho: u64,
    /// Primeiro setor e tamanho do que se acha abrindo pelo nome.
    aberto: Result<(u32, u64), Erro>,
}

/// Lista interrompida: o que veio antes vale, e o resto da pasta não pôde ser lido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Falha {
    pub pasta: Vec<Vec<u16>>,
    /// Quantos itens já tinham sido listados.
    pub depois_de: usize,
    pub erro: Erro,
}

#[derive(Clone)]
struct Entrada {
    numero: u32,
    nome: [u8; 64],
    tamanho_nome: u16,
    tipo: u8,
    esquerda: u32,
    direita: u32,
    filha: u32,
    classe: [u8; 16],
    estado: u32,
    criacao: u64,
    alteracao: u64,
    primeiro: u32,
    tamanho: u64,
}

pub struct Composto<'a> {
    dados: &'a [u8],
    setor: usize,
    /// Setores da tabela, da minitabela e das entradas, até onde deu para ler.
    tabela: Vec<u32>,
    minitabela: Vec<u32>,
    entradas: Vec<u32>,
    /// Setores do fluxo da raiz, onde moram os fluxos pequenos.
    mini: Vec<u32>,
    tamanho_mini: u64,
    visitas: Cell<usize>,
    pub classe_raiz: [u8; 16],
    pub estado_raiz: u32,
    itens: Vec<Item>,
    falhas: Vec<Falha>,
}

fn erro(posicao: u32, motivo: &'static str) -> Erro {
    Erro {
        posicao: posicao as usize,
        motivo,
    }
}

impl<'a> Composto<'a> {
    pub fn ler(dados: &'a [u8]) -> Result<Self, Erro> {
        let mut c = Self::abrir(dados)?;
        let teto = c.quantas_entradas() + PROFUNDIDADE_MAXIMA;
        (c.itens, c.falhas) = c.listar(PROFUNDIDADE_MAXIMA, teto);
        Ok(c)
    }

    /// Itens abaixo da raiz, em ordem de nome. Uma pasta sempre vem logo antes do que ela contém.
    pub fn itens(&self) -> &[Item] {
        &self.itens
    }

    /// Pastas que só puderam ser listadas em parte.
    pub fn falhas(&self) -> &[Falha] {
        &self.falhas
    }

    /// O fluxo inteiro, lido de uma vez. Vem menor que o declarado se o arquivo acabar antes.
    pub fn conteudo(&self, item: &Item) -> Result<Vec<u8>, Erro> {
        self.ler_fluxo(item, u64::MAX, self.dados.len())
    }

    /// Uma leitura de até `quantos` bytes a partir do início do fluxo.
    pub fn ler_parte(&self, item: &Item, quantos: usize) -> Result<Vec<u8>, Erro> {
        self.ler_fluxo(item, quantos as u64, quantos)
    }

    fn ler_fluxo(&self, item: &Item, n: u64, teto: usize) -> Result<Vec<u8>, Erro> {
        let (primeiro, tamanho) = item.aberto.clone()?;
        let n = n.min(tamanho);
        if item.tipo == Tipo::Pasta || n == 0 {
            return Ok(Vec::new());
        }
        let mut saida = Vec::new();
        if tamanho >= LIMITE_MINI {
            let trechos = self.trechos(primeiro, 0, n, self.setor, teto, &|x| self.seguinte(x))?;
            // O pedaço que falta no arquivo é pulado, e o seguinte vem emendado.
            for (posicao, tamanho) in trechos {
                saida.extend(self.fatia(posicao, tamanho));
            }
            return Ok(saida);
        }
        // Fluxo pequeno: cada trecho seguido é uma leitura do fluxo da raiz.
        let seguinte = |x| self.seguinte_mini(x);
        for (posicao, tamanho) in self.trechos(primeiro, 0, n, TAMANHO_MINI, teto, &seguinte)? {
            let cabe = tamanho.min(self.tamanho_mini.saturating_sub(posicao));
            if cabe > 0 {
                let setor = self.setor as u64;
                let x = self.setor_da_raiz(posicao / setor)?;
                let tabela = |x| self.seguinte(x);
                for (p, t) in self.trechos(x, posicao % setor, cabe, self.setor, teto, &tabela)? {
                    saida.extend(self.fatia(p, t));
                }
            }
        }
        Ok(saida)
    }

    /// Trechos seguidos (posição e tamanho) de uma leitura. A cadeia toda é conferida antes de ler, e
    /// a marca de fim no meio dela vale como "o próximo setor".
    fn trechos(
        &self,
        primeiro: u32,
        inicio: u64,
        n: u64,
        setor: usize,
        teto: usize,
        seguinte: &dyn Fn(u32) -> Result<u32, Erro>,
    ) -> Result<Vec<(u64, u64)>, Erro> {
        let tamanho_setor = setor as u64;
        let mut atual = pular(primeiro, inicio / tamanho_setor, seguinte)?;
        let mut trechos: Vec<(u64, u64)> = Vec::new();
        let mut dentro = inicio % tamanho_setor;
        let mut falta = n;
        let mut marca = None;
        // Mais passos que a tabela é ciclo.
        let mut passos = if n > teto as u64 {
            self.tabela.len() * self.setor / 4 + 2
        } else {
            usize::MAX
        };
        loop {
            let proximo = seguinte(atual)?;
            let posicao = u64::from(atual) * tamanho_setor + dentro;
            let cabe = falta.min(tamanho_setor - dentro);
            match trechos.last_mut() {
                Some((p, t)) if *p + *t == posicao => *t += cabe,
                _ => trechos.push((posicao, cabe)),
            }
            // Depois de uma marca de fim no meio, ele se perde quando ela sai da memória.
            if marca.is_some_and(|m| trechos.len() > m + TRECHOS_LEMBRADOS) {
                return Err(erro(atual, "cadeia continua muito depois da marca de fim"));
            }
            falta -= cabe;
            dentro = 0;
            passos -= 1;
            if passos == 0 {
                return Err(erro(primeiro, "fluxo em ciclo, maior que o arquivo"));
            }
            if falta == 0 {
                self.conferir_resto(atual, proximo, seguinte)?;
                return Ok(trechos);
            }
            atual = if proximo == FIM_DA_CADEIA {
                marca = Some(trechos.len() - 1);
                atual.saturating_add(1)
            } else {
                proximo
            };
        }
    }

    /// O trecho seguido em que a leitura termina é conferido até o fim, mesmo além do pedido.
    fn conferir_resto(
        &self,
        ultimo: u32,
        proximo: u32,
        seguinte: &dyn Fn(u32) -> Result<u32, Erro>,
    ) -> Result<(), Erro> {
        let (mut ultimo, mut proximo) = (ultimo, proximo);
        while ultimo.checked_add(1) == Some(proximo) {
            ultimo = proximo;
            proximo = seguinte(ultimo)?;
        }
        Ok(())
    }

    /// Setor número `k` do fluxo da raiz.
    fn setor_da_raiz(&self, k: u64) -> Result<u32, Erro> {
        let feitos = k.min(self.mini.len() as u64 - 1);
        pular(self.mini[feitos as usize], k - feitos, &|x| {
            self.seguinte(x)
        })
    }

    /// Parte dos dados depois do cabeçalho, cortada no fim do arquivo.
    fn fatia(&self, posicao: u64, tamanho: u64) -> &'a [u8] {
        let total = self.dados.len();
        let limitar = |p: u64| usize::try_from(p).unwrap_or(total).min(total);
        let inicio = posicao.saturating_add(self.setor as u64);
        &self.dados[limitar(inicio)..limitar(inicio.saturating_add(tamanho))]
    }

    /// Setor de tabela ou de entradas, que não pode estar cortado. O número 0xFFFFFFFF dá a volta e
    /// cai no cabeçalho, como no Windows.
    fn setor_inteiro(&self, numero: u32) -> Result<&'a [u8], Erro> {
        let inicio = (numero.wrapping_add(1) as usize).saturating_mul(self.setor);
        let resto = self.dados.get(inicio..).unwrap_or_default();
        let bytes = &resto[..resto.len().min(self.setor)];
        if bytes.len() < self.setor {
            return Err(erro(numero, "setor fora do arquivo"));
        }
        Ok(bytes)
    }

    fn valor(&self, setores: &[u32], x: u32) -> Result<u32, Erro> {
        let por_setor = self.setor / 4;
        let setor = setores.get(x as usize / por_setor);
        let setor = setor.ok_or(erro(x, "setor fora da tabela de alocação"))?;
        Leitor::em(self.setor_inteiro(*setor)?, x as usize % por_setor * 4).u32()
    }

    fn seguinte(&self, x: u32) -> Result<u32, Erro> {
        self.valor(&self.tabela, x)
    }

    fn seguinte_mini(&self, x: u32) -> Result<u32, Erro> {
        self.valor(&self.minitabela, x)
    }

    /// Até `quantos` setores de uma cadeia de tabela ou de entradas, parando antes no primeiro erro.
    /// Um trecho seguido que sai da tabela não vale desde o começo, pois é conferido até o fim.
    fn cadeia(&self, primeiro: u32, quantos: usize) -> Vec<u32> {
        let mut saida = Vec::new();
        let mut trecho = 0;
        let mut atual = primeiro;
        while saida.len() < quantos {
            saida.push(atual);
            let Ok(proximo) = self.seguinte(atual) else {
                saida.truncate(trecho);
                return saida;
            };
            let seguido = atual.checked_add(1) == Some(proximo);
            if saida.len() == quantos
                && self
                    .conferir_resto(atual, proximo, &|x| self.seguinte(x))
                    .is_err()
            {
                saida.truncate(trecho);
            }
            if !seguido {
                trecho = saida.len();
            }
            atual = if proximo == FIM_DA_CADEIA {
                atual.saturating_add(1)
            } else {
                proximo
            };
        }
        saida
    }

    fn abrir(dados: &'a [u8]) -> Result<Self, Erro> {
        let u16_em = |posicao| Leitor::em(dados, posicao).u16();
        let u32_em = |posicao| Leitor::em(dados, posicao).u32();
        let exigir =
            |certo: bool, posicao, motivo| certo.then_some(()).ok_or(Erro { posicao, motivo });
        let assinatura = Leitor::em(dados, 0).bytes(8)? == ASSINATURA;
        exigir(assinatura, 0, "não é um arquivo composto")?;
        let mut indice: Vec<u32> =
            numeros(Leitor::em(dados, 0x4C).bytes(INDICE_NO_CABECALHO * 4)?).collect();
        // O expoente do setor decide o formato; a versão só não pode ser maior que 4.
        exigir(
            u16_em(0x1A)? <= 4,
            0x1A,
            "versão de arquivo composto desconhecida",
        )?;
        let expoente = u16_em(0x1E)?;
        exigir(
            matches!(expoente, 9 | 12),
            0x1E,
            "tamanho de setor desconhecido",
        )?;
        exigir(
            u16_em(0x20)? == 6,
            0x20,
            "tamanho de minissetor desconhecido",
        )?;
        let setor = 1usize << expoente;
        let grande = setor == 4096;
        let limite = u64::from(u32_em(0x38)?);
        exigir(
            !grande || limite == LIMITE_MINI,
            0x38,
            "limite de fluxo pequeno inválido",
        )?;

        let setores = (dados.len() / setor).saturating_sub(1);
        let existe = |x: u32| (x as usize) < setores;
        let na_tabela = u32_em(0x2C)? as usize;
        exigir(
            (1..=setores).contains(&na_tabela),
            0x2C,
            "quantidade de setores da tabela inválida",
        )?;
        let entradas = u32_em(0x30)?;
        exigir(existe(entradas), 0x30, "lista de entradas fora do arquivo")?;
        for posicao in [0x3C, 0x44] {
            let (primeiro, quantos) = (u32_em(posicao)?, u32_em(posicao + 4)?);
            let certo = match quantos {
                0 => primeiro >= FIM_DA_CADEIA,
                q => q as usize <= setores && existe(primeiro),
            };
            exigir(certo, posicao, "minitabela ou extensão do índice inválida")?;
        }
        for (i, x) in indice.iter().enumerate() {
            let certo = if i < na_tabela {
                existe(*x)
            } else {
                *x == AUSENTE
            };
            exigir(certo, 0x4C + i * 4, "índice da tabela inválido")?;
        }
        let declaradas = u32_em(0x28)? as usize;
        let certo = if grande {
            (1..=setores).contains(&declaradas)
        } else {
            declaradas == 0
        };
        exigir(certo, 0x28, "quantidade de setores de entradas inválida")?;

        indice.truncate(na_tabela);
        let mut c = Self {
            dados,
            setor,
            tabela: indice,
            minitabela: Vec::new(),
            entradas: Vec::new(),
            mini: Vec::new(),
            tamanho_mini: 0,
            visitas: Cell::new(0),
            classe_raiz: [0; 16],
            estado_raiz: 0,
            itens: Vec::new(),
            falhas: Vec::new(),
        };
        c.estender_indice(u32_em(0x44)?, na_tabela);
        let quantas = if grande {
            declaradas
        } else {
            c.contar_cadeia(entradas)?
        };
        c.entradas = c.cadeia(entradas, quantas);
        c.minitabela = c.cadeia(u32_em(0x3C)?, u32_em(0x40)? as usize);
        let raiz = c.entrada(0)?;
        exigir(raiz.tipo == 5, 0x30, "arquivo composto sem raiz")?;
        c.classe_raiz = raiz.classe;
        c.estado_raiz = raiz.estado;
        c.tamanho_mini = raiz.tamanho;
        c.mini.push(raiz.primeiro);
        let teto = c.tabela.len() * setor / 4;
        while let Some(ultimo) = c.mini.last().filter(|_| c.mini.len() < teto) {
            match c.seguinte(*ultimo) {
                Ok(x) if x != FIM_DA_CADEIA => c.mini.push(x),
                _ => break,
            }
        }
        Ok(c)
    }

    /// Setores da tabela além dos 109 do cabeçalho. Para no primeiro que não dá para ler.
    fn estender_indice(&mut self, primeiro: u32, quantos: usize) {
        let mut proximo = primeiro;
        while self.tabela.len() < quantos {
            let Ok(setor) = self.setor_inteiro(proximo) else {
                return;
            };
            let mut lote: Vec<u32> = numeros(setor).collect();
            proximo = lote.pop().unwrap_or(AUSENTE);
            lote.truncate(quantos - self.tabela.len());
            self.tabela.extend(lote);
        }
    }

    /// Com setores de 512 bytes, a lista de entradas tem de chegar à marca de fim já na abertura.
    fn contar_cadeia(&self, primeiro: u32) -> Result<usize, Erro> {
        let teto = self.tabela.len() * self.setor / 4;
        let mut atual = primeiro;
        for quantos in 0..=teto {
            if atual == FIM_DA_CADEIA {
                return Ok(quantos);
            }
            atual = self.seguinte(atual)?;
        }
        Err(erro(primeiro, "lista de entradas em ciclo"))
    }

    fn quantas_entradas(&self) -> usize {
        self.entradas.len() * self.setor / TAMANHO_ENTRADA
    }

    fn entrada(&self, numero: u32) -> Result<Entrada, Erro> {
        let por_setor = self.setor / TAMANHO_ENTRADA;
        let setor = self.entradas.get(numero as usize / por_setor);
        let setor = self.setor_inteiro(*setor.ok_or(erro(numero, "entrada inexistente"))?)?;
        let mut l = Leitor::em(setor, numero as usize % por_setor * TAMANHO_ENTRADA);
        let mut nome = [0; 64];
        nome.copy_from_slice(l.bytes(64)?);
        let tamanho_nome = l.u16()?;
        if tamanho_nome == 0 && numero != 0 {
            return Err(erro(numero, "entrada sem nome"));
        }
        let tipo = l.bytes(2)?[0];
        let (esquerda, direita, filha) = (l.u32()?, l.u32()?, l.u32()?);
        let mut classe = [0; 16];
        classe.copy_from_slice(l.bytes(16)?);
        let estado = l.u32()?;
        let (criacao, alteracao, primeiro, tamanho) = (l.u64()?, l.u64()?, l.u32()?, l.u64()?);
        Ok(Entrada {
            numero,
            nome,
            tamanho_nome,
            tipo,
            esquerda,
            direita,
            filha,
            classe,
            estado,
            criacao,
            alteracao,
            primeiro,
            tamanho: if self.setor == 512 {
                tamanho & 0xFFFF_FFFF
            } else {
                tamanho
            },
        })
    }

    /// Entrada da árvore de irmãs, contada no teto de visitas.
    fn visitar(&self, numero: u32) -> Result<Entrada, Erro> {
        let visitas = self.visitas.get();
        if visitas > self.quantas_entradas() * 4 + VISITAS_EXTRAS {
            return Err(erro(numero, "árvore de entradas repetitiva demais"));
        }
        self.visitas.set(visitas + 1);
        self.entrada(numero)
    }

    /// Irmã à esquerda ou à direita. A ordem só é conferida entre as duas.
    fn irma(&self, mae: &Entrada, esquerda: bool) -> Result<Option<Entrada>, Erro> {
        let numero = if esquerda { mae.esquerda } else { mae.direita };
        if numero == AUSENTE {
            return Ok(None);
        }
        let e = self.visitar(numero)?;
        let certo = if esquerda {
            e.chave() < mae.chave()
        } else {
            e.chave() > mae.chave()
        };
        certo
            .then_some(Some(e))
            .ok_or(erro(numero, "irmãs fora de ordem"))
    }

    /// Todas as filhas, se a árvore estiver perfeita; é o mesmo que procurar uma a uma, sem repetir a descida.
    fn filhas_em_ordem(&self, topo: u32) -> Option<Vec<Entrada>> {
        let mut saida: Vec<Entrada> = Vec::new();
        let mut maes: Vec<Entrada> = Vec::new();
        let mut atual = topo;
        loop {
            while atual != AUSENTE {
                if maes.len() + saida.len() >= self.quantas_entradas() {
                    return None;
                }
                let e = self.visitar(atual).ok()?;
                atual = e.esquerda;
                maes.push(e);
            }
            let Some(e) = maes.pop() else {
                return Some(saida);
            };
            let maior = saida.last().is_none_or(|u| u.chave() < e.chave());
            if !maior || e.conferir().is_err() {
                return None;
            }
            atual = e.direita;
            saida.push(e);
        }
    }

    /// Procura, desde o topo, a filha com o menor nome depois de `ultima`.
    fn filha_seguinte(&self, topo: u32, ultima: Option<&Chave>) -> Result<Option<Entrada>, Erro> {
        let mut no = Some(self.visitar(topo)?);
        let mut achada: Option<Entrada> = None;
        let mut menor: Option<Chave> = None;
        let mut passos = 0;
        while let Some(e) = no {
            passos += 1;
            if passos > self.quantas_entradas() {
                return Err(erro(e.numero, "irmãs em ciclo"));
            }
            let depois = ultima.is_none_or(|u| e.chave() > *u);
            no = self.irma(&e, depois)?;
            if depois {
                if let Some(a) = achada.replace(e) {
                    let chave = a.chave();
                    menor = Some(menor.map_or(chave.clone(), |m| m.min(chave)));
                }
            }
        }
        if let Some(a) = &achada {
            if menor.is_some_and(|m| a.chave() >= m) {
                return Err(erro(a.numero, "irmãs fora de ordem"));
            }
            a.conferir()?;
        }
        Ok(achada)
    }

    fn abrir_pelo_nome(&self, pasta: u32, topo: u32, procurada: &Entrada) -> Result<Entrada, Erro> {
        if topo == pasta {
            return Err(erro(pasta, "pasta que é filha dela mesma"));
        }
        let quer = procurada.chave();
        let mut no = Some(self.visitar(topo)?);
        for _ in 0..self.quantas_entradas() {
            let Some(e) = no else { break };
            let chave = e.chave();
            if chave == quer {
                let certo = e.tipo == procurada.tipo;
                return certo
                    .then_some(e)
                    .ok_or(erro(pasta, "o nome leva a outro tipo de item"));
            }
            no = self.irma(&e, quer < chave)?;
        }
        Err(erro(
            procurada.numero,
            "item listado que não se acha pelo nome",
        ))
    }

    /// Lista até `fundo` pastas aninhadas e `teto` itens. Sem recursão, pois a profundidade vem do
    /// arquivo; um arquivo estragado pode ter pasta dentro dela mesma.
    pub fn listar(&self, fundo: usize, teto: usize) -> (Vec<Item>, Vec<Falha>) {
        struct Aberta {
            numero: u32,
            topo: u32,
            ultima: Option<Chave>,
            /// Filhas já conhecidas, da última para a primeira, quando a árvore está perfeita.
            prontas: Option<Vec<Entrada>>,
        }
        let abrir = |numero, topo| {
            let prontas = self.filhas_em_ordem(topo).map(|mut p| {
                p.reverse();
                p
            });
            Aberta {
                numero,
                topo,
                ultima: None,
                prontas,
            }
        };
        self.visitas.set(0);
        let (mut itens, mut falhas) = (Vec::new(), Vec::new());
        let mut caminho: Vec<Vec<u16>> = Vec::new();
        let topo = self.entrada(0).map_or(AUSENTE, |r| r.filha);
        let mut abertas = vec![abrir(0, topo)];
        while let Some(pasta) = abertas.last_mut() {
            let seguinte = match &mut pasta.prontas {
                Some(p) => Ok(p.pop()),
                None => self.filha_seguinte(pasta.topo, pasta.ultima.as_ref()),
            };
            let seguinte = match seguinte {
                Ok(Some(_)) if itens.len() == teto => Err(erro(pasta.numero, "itens demais")),
                Ok(Some(_)) if caminho.len() == fundo => {
                    Err(erro(pasta.numero, "pastas fundas demais"))
                }
                outro => outro,
            };
            let e = match seguinte {
                Ok(Some(e)) => e,
                fim => {
                    if let Err(erro) = fim {
                        falhas.push(Falha {
                            pasta: caminho.clone(),
                            depois_de: itens.len(),
                            erro,
                        });
                    }
                    abertas.pop();
                    caminho.pop();
                    continue;
                }
            };
            pasta.ultima = Some(e.chave());
            let nome = e.nome();
            let aberta = if nome.iter().any(proibida) {
                Err(erro(e.numero, "nome que não se pode abrir"))
            } else if pasta.prontas.is_some() && pasta.topo != pasta.numero {
                Ok(e.clone())
            } else {
                self.abrir_pelo_nome(pasta.numero, pasta.topo, &e)
            };
            caminho.push(nome);
            let tipo = if e.tipo == 1 {
                Tipo::Pasta
            } else {
                Tipo::Fluxo
            };
            itens.push(Item {
                caminho: caminho.clone(),
                tipo,
                classe: e.classe,
                estado: e.estado,
                criacao: e.criacao,
                alteracao: e.alteracao,
                tamanho: if tipo == Tipo::Fluxo { e.tamanho } else { 0 },
                aberto: aberta
                    .as_ref()
                    .map(|a| (a.primeiro, a.tamanho))
                    .map_err(Erro::clone),
            });
            match aberta {
                Ok(a) if tipo == Tipo::Pasta => abertas.push(abrir(a.numero, a.filha)),
                _ => {
                    caminho.pop();
                }
            }
        }
        (itens, falhas)
    }
}

impl Entrada {
    fn nome(&self) -> Vec<u16> {
        let usados = usize::from(self.tamanho_nome).saturating_sub(2).min(64);
        let letras = self.nome[..usados].as_chunks::<2>().0;
        letras.iter().map(|b| u16::from_le_bytes(*b)).collect()
    }

    /// A ordem usa o tamanho declarado, mesmo quando ele está errado.
    fn chave(&self) -> Chave {
        (usize::from(self.tamanho_nome), chave(&self.nome()).1)
    }

    /// O que só é conferido na entrada que vai ser devolvida.
    fn conferir(&self) -> Result<(), Erro> {
        if !matches!(self.tipo, 1 | 2) {
            return Err(erro(self.numero, "tipo de entrada inválido"));
        }
        let letras = usize::from(self.tamanho_nome / 2);
        let nulo = self
            .nome
            .as_chunks::<2>()
            .0
            .iter()
            .position(|l| *l == [0, 0]);
        let certo = self.tamanho_nome.is_multiple_of(2) && letras >= 2 && nulo == Some(letras - 1);
        certo
            .then_some(())
            .ok_or(erro(self.numero, "nome de entrada inválido"))
    }
}

/// Avança `quantos` setores. A marca de fim no caminho faz o resto ser contado em sequência.
fn pular(
    primeiro: u32,
    quantos: u64,
    seguinte: &dyn Fn(u32) -> Result<u32, Erro>,
) -> Result<u32, Erro> {
    let mut atual = primeiro;
    for feitos in 0..quantos {
        match seguinte(atual)? {
            FIM_DA_CADEIA => {
                let resto = u32::try_from(quantos - feitos).unwrap_or(u32::MAX);
                return Ok(atual.saturating_add(resto));
            }
            x => atual = x,
        }
    }
    Ok(atual)
}

pub(crate) fn numeros(bytes: &[u8]) -> impl Iterator<Item = u32> + '_ {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b))
}
