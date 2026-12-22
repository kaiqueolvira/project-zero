use basculante_formatos::pe::{Executavel, Simbolo};
use basculante_kernel32::Processo;
use basculante_plataforma::{definir_gs, limites_da_pilha, Memoria, Permissao, PAGINA};
use std::convert::Infallible;

const X86_64: u16 = 0x8664;
const SEM_RELOCACOES: u16 = 0x0001;
const EXECUTAVEL: u16 = 0x0002;
const DLL: u16 = 0x2000;
const TAMANHO_MAXIMO: usize = 1 << 31;
const DIRETORIO_TLS: usize = 9;

/// Programa pronto para executar.
pub struct Imagem {
    memoria: Memoria,
    protecoes: Vec<u32>,
    entrada: usize,
    tls: Option<Tls>,
}

/// Variáveis por thread declaradas pelo programa.
struct Tls {
    /// Valores iniciais, já com o trecho zerado no fim.
    modelo: Vec<u8>,
    alinhamento: usize,
    avisos: Vec<usize>,
}

impl Imagem {
    /// `base` força um endereço, para testar a relocação.
    pub fn carregar(dados: &[u8], base: Option<usize>) -> Result<Self, String> {
        let texto = |e: basculante_formatos::Erro| e.to_string();
        let e = Executavel::ler(dados).map_err(texto)?;
        if e.maquina != X86_64 || !e.largo {
            return Err("só programas x86-64 são aceitos".into());
        }
        if e.caracteristicas & EXECUTAVEL == 0 || e.caracteristicas & DLL != 0 {
            return Err("não é um programa executável".into());
        }
        let tamanho = e.tamanho_imagem as usize;
        if tamanho == 0
            || tamanho > TAMANHO_MAXIMO
            || e.entrada == 0
            || e.entrada as usize >= tamanho
        {
            return Err("tamanho ou entrada da imagem inválidos".into());
        }
        let ligacoes = ligar(&e)?;

        let preferida = e.base as usize;
        let fixa = e.caracteristicas & SEM_RELOCACOES != 0;
        let memoria = Memoria::reservar(Some(base.unwrap_or(preferida)), tamanho)
            .or_else(|| Memoria::reservar(None, tamanho));
        let mut memoria = memoria.ok_or("sem memória para a imagem")?;
        let diferenca = memoria.endereco().wrapping_sub(preferida);
        if diferenca != 0 && fixa {
            return Err("programa sem relocações não pode sair da base preferida".into());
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
        for (posicao, endereco) in ligacoes {
            copiar(imagem, posicao, &endereco.to_le_bytes())?;
        }

        let tls = match e.diretorio(DIRETORIO_TLS) {
            Some(d) if d.endereco != 0 => Some(ler_tls(imagem, d.endereco as usize, inicio)?),
            _ => None,
        };

        let protecoes = proteger(&memoria, &e, tamanho)?;
        let entrada = memoria.endereco() + e.entrada as usize;
        Ok(Self {
            memoria,
            protecoes,
            entrada,
            tls,
        })
    }

    /// Passa o controle ao programa, que termina por `ExitProcess` ou devolvendo da entrada.
    pub fn executar(
        self,
        caminho: String,
        pasta: String,
        linha_de_comando: String,
    ) -> Result<Infallible, String> {
        let avisos_tls = preparar_thread(self.memoria.endereco(), self.tls)?;
        basculante_kernel32::iniciar(Processo {
            base: self.memoria.endereco(),
            protecoes: self.protecoes,
            caminho,
            pasta,
            linha_de_comando,
            avisos_tls,
        });
        // SAFETY: a entrada fica dentro da imagem já ligada e protegida. O programa é código
        // arbitrário escolhido pelo usuário, com os mesmos poderes deste processo.
        let entrada: extern "win64" fn(usize) -> u32 = unsafe { std::mem::transmute(self.entrada) };
        let codigo = entrada(0);
        // A imagem precisa existir até o fim: funções dela ainda podem ser chamadas.
        std::mem::forget(self.memoria);
        // Devolver da entrada encerra só a thread, e o processo fica com o código da última a
        // terminar. Aqui só existe esta.
        basculante_kernel32::encerrar(codigo)
    }
}

/// Resolve todas as importações antes de reservar memória: posição na imagem e endereço.
fn ligar(e: &Executavel) -> Result<Vec<(usize, usize)>, String> {
    let mut ligacoes = Vec::new();
    let mut faltam = Vec::new();
    for i in e.importacoes().map_err(|e| e.to_string())? {
        let nossa = i.dll.eq_ignore_ascii_case(b"kernel32.dll");
        for (n, simbolo) in i.simbolos.iter().enumerate() {
            let achado = match simbolo {
                Simbolo::Nome(nome) if nossa => basculante_kernel32::procurar(nome)
                    .or_else(|| basculante_kernel32::procurar_pendente(nome)),
                _ => None,
            };
            match achado {
                Some(endereco) => ligacoes.push((i.enderecos as usize + n * 8, endereco)),
                None => {
                    let nome = match simbolo {
                        Simbolo::Nome(nome) => nome.escape_ascii().to_string(),
                        Simbolo::Ordinal(n) => format!("#{n}"),
                    };
                    faltam.push(format!("{}!{nome}", i.dll.escape_ascii()));
                }
            }
        }
    }
    if faltam.is_empty() {
        Ok(ligacoes)
    } else {
        Err(format!(
            "funções ainda não implementadas: {}",
            faltam.join(", ")
        ))
    }
}

/// Lê o diretório TLS da imagem já relocada, onde os endereços são absolutos.
fn ler_tls(imagem: &mut [u8], posicao: usize, base: usize) -> Result<Tls, String> {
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
    // Só existe um módulo com TLS, então o índice dele é zero.
    copiar(imagem, indice.wrapping_sub(base), &[0; 4])?;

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

/// Monta o bloco que o programa acha pelo registrador GS e devolve os avisos do TLS.
fn preparar_thread(base: usize, tls: Option<Tls>) -> Result<Vec<usize>, String> {
    const SEM_MEMORIA: &str = "sem memória para a thread";
    const FIM_DA_PILHA: usize = 0x08;
    const LIMITE_DA_PILHA: usize = 0x10;
    const PROPRIO: usize = 0x30;
    const VETOR_TLS: usize = 0x58;
    const PROCESSO: usize = 0x60;
    const BASE_NO_PROCESSO: usize = 0x10;
    const PARAMETROS_NO_PROCESSO: usize = 0x20;
    // Bloco de parâmetros zerado, na metade livre da página do processo.
    const POSICAO_PARAMETROS: usize = 2 * PAGINA + PAGINA / 2;
    const POSICAO_VETOR: usize = 3 * PAGINA;

    // Duas páginas para a thread, uma para o processo e uma para o vetor de TLS.
    let mut bloco = Memoria::reservar(None, 4 * PAGINA).ok_or(SEM_MEMORIA)?;
    let inicio = bloco.endereco();
    let (limite, fim) = limites_da_pilha().ok_or("não achei os limites da pilha")?;
    let bytes = bloco.bytes();
    let mut escrever =
        |posicao: usize, v: usize| bytes[posicao..posicao + 8].copy_from_slice(&v.to_le_bytes());
    escrever(FIM_DA_PILHA, fim);
    escrever(LIMITE_DA_PILHA, limite);
    escrever(PROPRIO, inicio);
    escrever(VETOR_TLS, inicio + POSICAO_VETOR);
    escrever(PROCESSO, inicio + 2 * PAGINA);
    escrever(2 * PAGINA + BASE_NO_PROCESSO, base);
    escrever(
        2 * PAGINA + PARAMETROS_NO_PROCESSO,
        inicio + POSICAO_PARAMETROS,
    );

    let mut avisos = Vec::new();
    if let Some(tls) = tls {
        let folga = tls.modelo.len() + tls.alinhamento;
        let mut dados = Memoria::reservar(None, folga).ok_or(SEM_MEMORIA)?;
        let desvio = dados.endereco().next_multiple_of(tls.alinhamento) - dados.endereco();
        copiar(dados.bytes(), desvio, &tls.modelo)?;
        escrever(POSICAO_VETOR, dados.endereco() + desvio);
        std::mem::forget(dados);
        avisos = tls.avisos;
    }
    std::mem::forget(bloco);
    // SAFETY: o bloco foi esquecido de propósito, então dura até o fim do processo.
    unsafe { definir_gs(inicio) }.map_err(|_| "não consegui preparar a thread")?;
    Ok(avisos)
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
fn proteger(memoria: &Memoria, e: &Executavel, tamanho: usize) -> Result<Vec<u32>, String> {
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
    aplicar(
        0,
        (e.tamanho_cabecalhos as usize).min(tamanho),
        Permissao { ler: true, ..nada },
    )?;
    let mut livre = PAGINA;
    for s in &e.secoes {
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
            ler: s.opcoes & 0x4000_0000 != 0,
            gravar: s.opcoes & 0x8000_0000 != 0,
        };
        if p.gravar && p.executar {
            return Err("seção gravável e executável ao mesmo tempo".into());
        }
        aplicar(inicio, ocupado, p)?;
    }
    Ok(protecoes)
}
