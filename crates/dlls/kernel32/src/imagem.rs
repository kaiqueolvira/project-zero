//! Imagem de um `.exe` ou `.dll` na memória. Requisitos em `specs/N01/SPEC.md`.

use crate::modulos::Erro;
use crate::Tls;
use basculante_formatos::pe::{
    Destino, Executavel, Exportacao, Importacao, Secao, DIRETORIO_EXCECOES,
};
use basculante_plataforma::{paginas, Memoria, Permissao, PAGINA};

const X86_64: u16 = 0x8664;
const SEM_RELOCACOES: u16 = 0x0001;
const EXECUTAVEL: u16 = 0x0002;
const DLL: u16 = 0x2000;
const TAMANHO_MAXIMO: usize = 1 << 31;
const DIRETORIO_TLS: usize = 9;

/// Para que a imagem serve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Papel {
    Programa,
    /// Ligada e avisada.
    Dll,
    /// Só fica na memória: programa aberto como DLL, ou DLL aberta sem ligar.
    SoMapear,
}

/// Imagem relocada, ainda sem os endereços das funções importadas.
pub struct Imagem {
    memoria: Memoria,
    tamanho: usize,
    cabecalhos: usize,
    secoes: Vec<Secao>,
    pub papel: Papel,
    /// Zero se não houver.
    pub entrada: usize,
    pub pilha: usize,
    pub funcoes: (usize, usize),
    /// Índice e variáveis por thread.
    pub tls: Option<(u32, Tls)>,
    pub importacoes: Vec<Importacao>,
    pub exportacoes: Vec<Exportacao>,
}

impl Imagem {
    /// Cabeçalhos de um arquivo que sabemos usar.
    pub fn conferir(dados: &[u8]) -> Result<Executavel<'_>, Erro> {
        let e = Executavel::ler(dados).map_err(|e| Erro::formato(e.to_string()))?;
        if e.maquina != X86_64 || !e.largo {
            return Err(Erro::formato("só programas x86-64 são aceitos"));
        }
        Ok(e)
    }

    /// `base` força um endereço, para testar a relocação.
    pub fn carregar(
        dados: &[u8],
        base: Option<usize>,
        papel: Papel,
        indice_tls: u32,
    ) -> Result<Self, Erro> {
        let e = Self::conferir(dados)?;
        Self::montar(&e, dados, base, papel, indice_tls)
    }

    fn montar(
        e: &Executavel,
        dados: &[u8],
        base: Option<usize>,
        papel: Papel,
        indice_tls: u32,
    ) -> Result<Self, Erro> {
        let texto = |e: basculante_formatos::Erro| Erro::formato(e.to_string());
        let dll = e.caracteristicas & DLL != 0;
        if e.caracteristicas & EXECUTAVEL == 0 || papel == Papel::Programa && dll {
            return Err(Erro::formato("não é um programa executável"));
        }
        let papel = match papel {
            Papel::Dll if !dll => Papel::SoMapear,
            p => p,
        };
        let tamanho = e.tamanho_imagem as usize;
        if tamanho == 0
            || tamanho > TAMANHO_MAXIMO
            || e.entrada == 0 && papel == Papel::Programa
            || e.entrada as usize >= tamanho
        {
            return Err(Erro::formato("tamanho ou entrada da imagem inválidos"));
        }

        let preferida = e.base as usize;
        let fixa = e.caracteristicas & SEM_RELOCACOES != 0;
        let memoria = Memoria::reservar(Some(base.unwrap_or(preferida)), tamanho)
            .or_else(|| Memoria::reservar(None, tamanho));
        let mut memoria = memoria.ok_or_else(Erro::memoria)?;
        let diferenca = memoria.endereco().wrapping_sub(preferida);
        if diferenca != 0 && fixa {
            return Err(Erro::formato(
                "programa sem relocações não pode sair da base preferida",
            ));
        }

        let inicio = memoria.endereco();
        let imagem = memoria.bytes();
        let cabecalhos = (e.tamanho_cabecalhos as usize).min(dados.len());
        copiar(imagem, 0, &dados[..cabecalhos])?;
        for s in &e.secoes {
            let inicio = s.posicao_arquivo as usize;
            let mut quantidade = s.tamanho_arquivo as usize;
            if s.tamanho_memoria != 0 {
                quantidade = quantidade.min(s.tamanho_memoria as usize);
            }
            if quantidade > 0 {
                let fim = inicio.saturating_add(quantidade);
                let conteudo = dados
                    .get(inicio..fim)
                    .ok_or("seção passa do fim do arquivo")?;
                copiar(imagem, s.endereco as usize, conteudo)?;
            }
        }
        if diferenca != 0 {
            for r in e.relocacoes().map_err(texto)? {
                relocar(imagem, r.endereco as usize, r.tipo, diferenca)?;
            }
        }
        let tls = match e.diretorio(DIRETORIO_TLS) {
            Some(d) if d.endereco != 0 && papel != Papel::SoMapear => {
                let tls = ler_tls(imagem, d.endereco as usize, inicio, indice_tls)?;
                Some((indice_tls, tls))
            }
            _ => None,
        };

        // Tabela de funções para exceções, com 12 bytes por item.
        let funcoes = match e.diretorio(DIRETORIO_EXCECOES) {
            Some(d) if d.tamanho >= 12 => {
                let fim = d.endereco as usize + d.tamanho as usize;
                if fim > tamanho || !d.endereco.is_multiple_of(4) {
                    return Err(Erro::formato("tabela de exceções fora da imagem"));
                }
                (inicio + d.endereco as usize, d.tamanho as usize / 12)
            }
            _ => (0, 0),
        };
        // Um pedido absurdo não pode impedir o programa de abrir.
        let pilha = (e.pilha as usize).clamp(256 << 10, 1 << 30);

        let entrada = match e.entrada {
            0 => 0,
            e => inicio + e as usize,
        };
        let importacoes = match papel {
            Papel::SoMapear => Vec::new(),
            _ => e.importacoes().map_err(texto)?,
        };
        let exportacoes = e.exportacoes().map_err(texto)?;
        let fora =
            |x: &Exportacao| matches!(x.destino, Destino::Endereco(p) if p as usize >= tamanho);
        if exportacoes.iter().any(fora) {
            return Err(Erro::formato("exportação fora da imagem"));
        }
        Ok(Self {
            memoria,
            tamanho,
            cabecalhos: e.tamanho_cabecalhos as usize,
            secoes: e.secoes.clone(),
            papel,
            entrada,
            pilha,
            funcoes,
            tls,
            importacoes,
            exportacoes,
        })
    }

    pub fn base(&self) -> usize {
        self.memoria.endereco()
    }

    pub fn tamanho(&self) -> usize {
        self.tamanho
    }

    /// Grava um endereço na imagem, antes de `proteger`. Falso se cair fora.
    pub fn escrever(&self, posicao: usize, valor: usize) -> bool {
        let cabe = posicao.checked_add(8).is_some_and(|f| f <= self.tamanho);
        if cabe {
            // SAFETY: a posição foi conferida; antes de `proteger`, tudo é gravável e só a carga,
            // que é feita por uma thread de cada vez, usa a imagem.
            unsafe { ((self.base() + posicao) as *mut usize).write_unaligned(valor) };
        }
        cabe
    }

    /// Dá a cada seção só as permissões que ela declara. Devolve a proteção de cada página.
    ///
    /// O segundo valor diz se dá para saber depois quais páginas foram escritas; nesse caso, as de
    /// dados começam como cópia (8 em vez de 4), como no Windows.
    pub fn proteger(&self) -> Result<(Vec<u32>, bool), Erro> {
        // SAFETY: a imagem está toda legível e ninguém a usa antes de ser protegida.
        let conta = unsafe { paginas::tornar_copia(self.memoria.endereco(), self.tamanho) }.is_ok();
        let r = proteger(&self.memoria, &self.secoes, self.cabecalhos, self.tamanho);
        let mut protecoes = r.map_err(Erro::formato)?;
        if conta {
            for p in protecoes.iter_mut().filter(|p| matches!(p, 4 | 0x40)) {
                *p *= 2;
            }
        }
        Ok((protecoes, conta))
    }

    /// Só a memória, sem permissão de gravar nem executar.
    pub fn so_leitura(self) -> Result<Memoria, Erro> {
        let ler = Permissao {
            ler: true,
            gravar: false,
            executar: false,
        };
        let r = self.memoria.proteger(0, self.tamanho, ler);
        r.map_err(|_| Erro::memoria())?;
        Ok(self.memoria)
    }
}

/// Lê o diretório TLS da imagem já relocada, onde os endereços são absolutos.
fn ler_tls(imagem: &mut [u8], posicao: usize, base: usize, numero: u32) -> Result<Tls, String> {
    const FORA: &str = "diretório TLS fora da imagem";
    let ler = |imagem: &[u8], posicao: usize| -> Result<usize, String> {
        let b = imagem.get(posicao..posicao.saturating_add(8)).ok_or(FORA)?;
        Ok(b.iter().rev().fold(0, |v, b| v << 8 | *b as usize))
    };
    let campo = |imagem: &[u8], n: usize| ler(imagem, posicao.saturating_add(n * 8));
    let [comeco, fim, indice, avisos, resto] =
        [0, 1, 2, 3, 4].map(|n| campo(imagem, n).unwrap_or(usize::MAX));
    if resto == usize::MAX {
        return Err(FORA.into());
    }
    let zeros = resto & 0xffff_ffff;
    if zeros > TAMANHO_MAXIMO {
        return Err("diretório TLS grande demais".into());
    }
    let mut modelo = if fim > comeco {
        let faixa = comeco.wrapping_sub(base)..fim.wrapping_sub(base);
        imagem.get(faixa).ok_or(FORA)?.to_vec()
    } else {
        Vec::new()
    };
    modelo.resize(modelo.len() + zeros, 0);
    copiar(imagem, indice.wrapping_sub(base), &numero.to_le_bytes())?;

    let mut lista = Vec::new();
    if avisos != 0 {
        let mut p = avisos.wrapping_sub(base);
        loop {
            let aviso = ler(imagem, p)?;
            if aviso == 0 {
                break;
            }
            if !(base..base + imagem.len()).contains(&aviso) {
                return Err(FORA.into());
            }
            lista.push(aviso);
            p += 8;
        }
    }
    // Bits 20 a 23: 1 quer dizer 1 byte, 2 quer dizer 2, 3 quer dizer 4...
    let alinhamento = match resto >> 52 & 15 {
        0 => 16,
        n => (1 << (n - 1)).max(16),
    };
    Ok(Tls {
        modelo,
        alinhamento,
        avisos: lista,
    })
}

fn copiar(imagem: &mut [u8], posicao: usize, dados: &[u8]) -> Result<(), String> {
    let fim = posicao.saturating_add(dados.len());
    let destino = imagem.get_mut(posicao..fim).ok_or("dados fora da imagem")?;
    destino.copy_from_slice(dados);
    Ok(())
}

fn relocar(imagem: &mut [u8], posicao: usize, tipo: u8, diferenca: usize) -> Result<(), String> {
    let tamanho = match tipo {
        3 => 4,
        10 => 8,
        _ => return Err(format!("tipo de relocação {tipo} não suportado")),
    };
    let alvo = imagem
        .get_mut(posicao..posicao + tamanho)
        .ok_or("relocação fora da imagem")?;
    let mut valor = [0; 8];
    valor[..tamanho].copy_from_slice(alvo);
    let novo = usize::from_le_bytes(valor)
        .wrapping_add(diferenca)
        .to_le_bytes();
    alvo.copy_from_slice(&novo[..tamanho]);
    Ok(())
}

/// Devolve a proteção de cada página, com os números do Windows.
fn proteger(
    memoria: &Memoria,
    secoes: &[Secao],
    cabecalhos: usize,
    tamanho: usize,
) -> Result<Vec<u32>, String> {
    let nada = Permissao {
        ler: false,
        gravar: false,
        executar: false,
    };
    let mut protecoes = vec![1; tamanho.div_ceil(PAGINA)];
    let mut aplicar = |posicao: usize, tamanho: usize, p: Permissao| {
        let numero = match (p.executar, p.gravar, p.ler) {
            (false, false, false) => 1,
            (false, false, true) => 2,
            (false, true, _) => 4,
            (true, _, false) => 0x10,
            (true, true, _) => 0x40,
            (true, _, true) => 0x20,
        };
        let r = memoria.proteger(posicao, tamanho, p);
        let paginas = posicao / PAGINA..(posicao + tamanho).div_ceil(PAGINA);
        match (r, protecoes.get_mut(paginas)) {
            (Ok(()), Some(paginas)) => {
                paginas.fill(numero);
                Ok(())
            }
            _ => Err("seção mal posicionada".to_string()),
        }
    };
    aplicar(0, tamanho, nada)?;
    aplicar(0, cabecalhos.min(tamanho), Permissao { ler: true, ..nada })?;
    let mut livre = PAGINA;
    for s in secoes {
        let ocupado = if s.tamanho_memoria != 0 {
            s.tamanho_memoria
        } else {
            s.tamanho_arquivo
        } as usize;
        let inicio = s.endereco as usize;
        if ocupado == 0 {
            continue;
        }
        // Duas seções na mesma página teriam permissões em conflito.
        if inicio < livre {
            return Err("seções sobrepostas".into());
        }
        livre = inicio.saturating_add(ocupado);
        let p = Permissao {
            executar: s.opcoes & 0x2000_0000 != 0,
            // Página só de execução também pode ser lida, como no Windows.
            ler: s.opcoes & 0x6000_0000 != 0,
            gravar: s.opcoes & 0x8000_0000 != 0,
        };
        if p.gravar && p.executar {
            return Err("seção gravável e executável ao mesmo tempo".into());
        }
        aplicar(inicio, ocupado, p)?;
    }
    Ok(protecoes)
}
