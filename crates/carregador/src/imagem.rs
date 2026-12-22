use basculante_formatos::pe::{Executavel, Simbolo};
use basculante_plataforma::{Memoria, Permissao, PAGINA};

const X86_64: u16 = 0x8664;
const SEM_RELOCACOES: u16 = 0x0001;
const EXECUTAVEL: u16 = 0x0002;
const DLL: u16 = 0x2000;
const TAMANHO_MAXIMO: usize = 1 << 31;

/// Programa pronto para executar.
pub struct Imagem {
    memoria: Memoria,
    entrada: usize,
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

        proteger(&memoria, &e, tamanho)?;
        let entrada = memoria.endereco() + e.entrada as usize;
        Ok(Self { memoria, entrada })
    }

    /// Passa o controle ao programa, que termina por `ExitProcess` ou devolvendo da entrada.
    pub fn executar(self) -> ! {
        // SAFETY: a entrada fica dentro da imagem já ligada e protegida. O programa é código
        // arbitrário escolhido pelo usuário, com os mesmos poderes deste processo.
        let entrada: extern "win64" fn(usize) -> u32 = unsafe { std::mem::transmute(self.entrada) };
        let codigo = entrada(0);
        // A imagem precisa existir até o fim: funções dela ainda podem ser chamadas.
        std::mem::forget(self.memoria);
        // Devolver da entrada encerra só a thread, e o processo fica com o código da última a
        // terminar. Aqui só existe esta.
        std::process::exit(codigo as i32)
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
                Simbolo::Nome(nome) if nossa => basculante_kernel32::procurar(nome),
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

fn proteger(memoria: &Memoria, e: &Executavel, tamanho: usize) -> Result<(), String> {
    let nada = Permissao {
        ler: false,
        gravar: false,
        executar: false,
    };
    let aplicar = |posicao, tamanho, p| {
        memoria
            .proteger(posicao, tamanho, p)
            .map_err(|_| "seção mal posicionada".to_string())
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
    Ok(())
}
