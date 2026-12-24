//! Abrir, criar, apagar, mover e atributos. Requisitos em `specs/A01/SPEC.md`.

use crate::caminhos::{ler_nome, localizar, Alvo, Local};
use crate::canais::{conferir_partilha, guardar, traduzir, Aberto, Acesso, HANDLE_INVALIDO};
use crate::*;
use basculante_plataforma::arquivos::{self as disco, Abertura, Arquivo, Dados, Tipo};

const SO_LEITURA: u32 = 0x01;
const OCULTO_E_SISTEMA: u32 = 0x06;
const PASTA: u32 = 0x10;
/// Todo arquivo novo ou mudado fica marcado para cópia de segurança.
pub const ARQUIVAR: u32 = 0x20;
const NENHUM: u32 = 0x80;
const TEMPORARIO: u32 = 0x100;
/// Os que se pode mudar. Observado: os outros são ignorados sem erro.
const MUDAVEIS: u32 = 0x1a_3127;
/// Os que valem na criação.
const NA_CRIACAO: u32 = 0x127;
const SEM_ATRIBUTOS: u32 = u32::MAX;

pub fn atributos(d: &Dados) -> u32 {
    match d.tipo {
        Tipo::Pasta => PASTA | d.marcas.unwrap_or(0),
        _ => match d.marcas.unwrap_or(ARQUIVAR) | d.so_leitura as u32 {
            0 => NENHUM,
            a => a,
        },
    }
}

/// Muda os atributos de um arquivo aberto. Zero não muda nada.
pub fn mudar_atributos(f: &Arquivo, d: &Dados, novos: u32) -> Result<(), u32> {
    if novos == 0 {
        return Ok(());
    }
    if novos & PASTA != 0 && d.tipo != Tipo::Pasta {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    definir_atributos(&f.caminho(), d, novos)
}

fn so_leitura(d: &Dados) -> bool {
    atributos(d) & SO_LEITURA != 0
}

/// Guarda os atributos que podem ser mudados.
fn definir_atributos(nome: &std::path::Path, d: &Dados, novos: u32) -> Result<(), u32> {
    let (novos, pasta) = (novos & MUDAVEIS, d.tipo == Tipo::Pasta);
    if pasta && novos & TEMPORARIO != 0 {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    if novos == atributos(d) & MUDAVEIS {
        return Ok(());
    }
    // Num arquivo, só leitura é a permissão do hospedeiro.
    let guardar = if pasta { novos } else { novos & !SO_LEITURA };
    disco::definir_atributos(nome, guardar, novos & SO_LEITURA != 0).map_err(traduzir)
}

fn traduzir_acesso(pedido: u32, partilha: u32, opcoes: u32) -> Acesso {
    const TUDO: u32 = 0x1000_0000;
    const MAXIMO: u32 = 0x0200_0000;
    const APAGAR_AO_FECHAR: u32 = 0x0400_0000;
    let gravar = pedido & (0x4000_0000 | TUDO | 0x2) != 0;
    Acesso {
        ler: pedido & (0x8000_0000 | TUDO | 0x1) != 0,
        gravar,
        acrescentar: !gravar && pedido & 0x4 != 0,
        apagar: pedido & (TUDO | 0x1_0000) != 0 || opcoes & APAGAR_AO_FECHAR != 0,
        executar: pedido & (0x2000_0000 | TUDO | 0x20) != 0,
        datar: pedido & (0x4000_0000 | TUDO | MAXIMO | 0x100) != 0,
        partilha,
    }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_file(
    nome: *const u16,
    acesso: u32,
    partilha: u32,
    seguranca: *const Seguranca,
    modo: u32,
    opcoes: u32,
    _modelo: usize,
) -> usize {
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) }.unwrap_or_default();
    if let Some(r) = console::abrir(&nome, acesso, modo) {
        return match r {
            // SAFETY: garantido por quem chama.
            Ok(p) => falhar(
                0,
                canais::por_na_tabela(canais::Coisa::Console(p), unsafe { herdavel(seguranca) }),
            ),
            Err(e) => falhar(e, HANDLE_INVALIDO),
        };
    }
    match abrir(&nome, acesso, partilha, modo, opcoes) {
        // SAFETY: garantido por quem chama.
        Ok((aberto, aviso)) => falhar(aviso, guardar(aberto, unsafe { herdavel(seguranca) })),
        Err(e) => falhar(e, HANDLE_INVALIDO),
    }
}

/// Devolve o arquivo e o "erro" que acompanha o sucesso: 183 se já existia, nos modos que criam.
pub fn abrir(
    nome: &str,
    pedido: u32,
    partilha: u32,
    modo: u32,
    opcoes: u32,
) -> Result<(Aberto, u32), u32> {
    const CRIAR_NOVO: u32 = 1;
    const CRIAR_SEMPRE: u32 = 2;
    const ABRIR: u32 = 3;
    const ABRIR_SEMPRE: u32 = 4;
    const ESVAZIAR: u32 = 5;
    const ACEITAR_PASTA: u32 = 0x0200_0000;

    let acesso = traduzir_acesso(pedido, partilha, opcoes);
    if !(CRIAR_NOVO..=ESVAZIAR).contains(&modo)
        || partilha > 7
        || modo == ESVAZIAR && !acesso.gravar
    {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    let local = match localizar(nome)? {
        Alvo::Local(l) => l,
        Alvo::Nulo => {
            let nulo = Aberto {
                arquivo: None,
                acesso,
                identidade: None,
                apagar_ao_fechar: None,
            };
            return Ok((nulo, 0));
        }
    };
    let cria = matches!(modo, CRIAR_NOVO | CRIAR_SEMPRE | ABRIR_SEMPRE);
    let pasta = local.dados.is_some_and(|d| d.tipo == Tipo::Pasta);
    let aceita = opcoes & ACEITAR_PASTA != 0 && modo == ABRIR;
    if local.barra && !(pasta && aceita) {
        return Err(match local.dados {
            _ if pasta => ERRO_CAMINHO_NAO_ACHADO,
            None if !cria => ERRO_ARQUIVO_NAO_ACHADO,
            _ => ERRO_PASTA_INVALIDA,
        });
    }
    if pasta && !aceita {
        return Err(ERRO_NEGADO);
    }
    let abertura = Abertura {
        ler: acesso.ler,
        gravar: acesso.gravar && !pasta,
        acrescentar: acesso.acrescentar && !pasta,
        criar: local.dados.is_none(),
    };
    let mut aviso = 0;
    let arquivo = match local.dados {
        None if !cria => return Err(ERRO_ARQUIVO_NAO_ACHADO),
        None => {
            let a = Arquivo::abrir(&local.caminho, abertura).map_err(traduzir)?;
            let novos = opcoes & NA_CRIACAO | ARQUIVAR;
            definir_atributos(&local.caminho, &a.dados().map_err(traduzir)?, novos)?;
            a
        }
        Some(_) if modo == CRIAR_NOVO => return Err(ERRO_ARQUIVO_EXISTE),
        Some(d) => {
            let esvazia = matches!(modo, CRIAR_SEMPRE | ESVAZIAR);
            if so_leitura(&d) && (acesso.gravar || acesso.acrescentar || acesso.apagar || esvazia) {
                return Err(ERRO_NEGADO);
            }
            // Recriar um arquivo oculto ou de sistema exige pedir os mesmos atributos.
            if modo == CRIAR_SEMPRE && atributos(&d) & OCULTO_E_SISTEMA & !opcoes != 0 {
                return Err(ERRO_NEGADO);
            }
            conferir_partilha(d.identidade, acesso)?;
            if esvazia && mapas::em_uso(d.identidade) {
                return Err(ERRO_ARQUIVO_MAPEADO);
            }
            // Esvaziar exige gravação no hospedeiro, mesmo que o programa só peça leitura.
            let abertura = Abertura {
                gravar: abertura.gravar || esvazia,
                ..abertura
            };
            let a = Arquivo::abrir(&local.caminho, abertura).map_err(traduzir)?;
            if esvazia {
                a.definir_tamanho(0).map_err(traduzir)?;
                let base = if modo == CRIAR_SEMPRE {
                    opcoes & NA_CRIACAO
                } else {
                    atributos(&d)
                };
                definir_atributos(&local.caminho, &d, base | ARQUIVAR)?;
            }
            if cria {
                aviso = ERRO_JA_EXISTE;
            }
            a
        }
    };
    let identidade = arquivo.dados().map_err(traduzir)?.identidade;
    let apagar = opcoes & 0x0400_0000 != 0 && !pasta;
    Ok((
        Aberto {
            arquivo: Some(arquivo),
            acesso,
            identidade: Some(identidade),
            apagar_ao_fechar: apagar.then_some(local.caminho),
        },
        aviso,
    ))
}

/// Localiza algo que precisa existir.
fn existente(nome: &str) -> Result<(Local, Dados), u32> {
    match localizar(nome)? {
        Alvo::Local(l) => match l.dados {
            Some(d) if l.barra && d.tipo != Tipo::Pasta => Err(ERRO_PASTA_INVALIDA),
            Some(d) => Ok((l, d)),
            None => Err(ERRO_ARQUIVO_NAO_ACHADO),
        },
        Alvo::Nulo => Err(ERRO_NEGADO),
    }
}

/// O que há num caminho, para as consultas de atributos. `None` se for um aparelho, como `nul`.
pub fn consultar(nome: &str) -> Result<Option<Dados>, u32> {
    let direto = nome.replace('/', "\\");
    if let Some(n) = direto.strip_prefix("\\\\") {
        let sem_barra = n.strip_suffix('\\').unwrap_or(n);
        if matches!(n, "" | "?\\" | ".\\") {
            return Err(ERRO_NOME_INVALIDO);
        }
        // Um aparelho pedido direto, ou um servidor sem a pasta compartilhada.
        if n.strip_prefix(['?', '.'])
            .is_some_and(|r| r.rfind('\\') == Some(0))
        {
            return Err(ERRO_PARAMETRO_INVALIDO);
        }
        if !sem_barra.contains('\\') {
            return Err(ERRO_CAMINHO_RUIM);
        }
    }
    if aparelho(nome).is_some() {
        return Ok(None);
    }
    match existente(nome) {
        // Sem fluxos à parte (`arquivo:fluxo`), nenhum é achado.
        Err(ERRO_NOME_INVALIDO) if tem_fluxo(&direto) => {
            let dono = nome.rsplit_once(':').map_or(nome, |(d, _)| d);
            Err(existente(dono).err().unwrap_or(ERRO_ARQUIVO_NAO_ACHADO))
        }
        r => r.map(|(_, d)| Some(d)),
    }
}

fn aparelho(nome: &str) -> Option<&str> {
    let do_terminal = |n: &&str| {
        ["conin$", "conout$"]
            .iter()
            .any(|t| n.eq_ignore_ascii_case(t))
    };
    caminhos::dispositivo(nome).or_else(|| Some(nome).filter(do_terminal))
}

fn tem_fluxo(nome: &str) -> bool {
    let ultimo = nome.rsplit('\\').next().unwrap_or(nome);
    ultimo.split_once(':').is_some_and(|(a, f)| {
        // Uma letra só no começo de tudo é a unidade de disco.
        let unidade = a.chars().count() <= 1 && ultimo.len() == nome.len();
        !unidade
            && !a.is_empty()
            && !f.is_empty()
            && !ultimo.contains(['*', '?', '<', '>', '|', '"'])
    })
}

/// Apagar ou mover exige que todos os que têm o arquivo aberto permitam.
fn conferir_remocao(d: &Dados) -> Result<(), u32> {
    let acesso = Acesso {
        apagar: true,
        partilha: 7,
        ..Acesso::default()
    };
    conferir_partilha(d.identidade, acesso)
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn delete_file(nome: *const u16) -> i32 {
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) }.unwrap_or_default();
    verdade((|| {
        let (l, d) = existente(&nome)?;
        if d.tipo == Tipo::Pasta || so_leitura(&d) {
            return Err(ERRO_NEGADO);
        }
        conferir_remocao(&d)?;
        disco::remover_arquivo(&l.caminho).map_err(traduzir)
    })())
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_directory(nome: *const u16, _seguranca: usize) -> i32 {
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) }.unwrap_or_default();
    verdade((|| match localizar(&nome)? {
        Alvo::Local(l) if l.dados.is_none() => disco::criar_pasta(&l.caminho).map_err(traduzir),
        _ => Err(ERRO_JA_EXISTE),
    })())
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn remove_directory(nome: *const u16) -> i32 {
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) }.unwrap_or_default();
    verdade((|| {
        let (l, d) = existente(&nome)?;
        if d.tipo != Tipo::Pasta {
            return Err(ERRO_PASTA_INVALIDA);
        }
        if so_leitura(&d) {
            return Err(ERRO_NEGADO);
        }
        conferir_remocao(&d)?;
        disco::remover_pasta(&l.caminho).map_err(traduzir)
    })())
}

/// # Safety
/// Os nomes precisam ser nulos ou terminar em zero.
pub unsafe extern "win64" fn move_file(de: *const u16, para: *const u16) -> i32 {
    const PODE_COPIAR: u32 = 2;
    // SAFETY: garantido por quem chama.
    unsafe { move_file_ex(de, para, PODE_COPIAR) }
}

/// # Safety
/// Os nomes precisam ser nulos ou terminar em zero.
pub unsafe extern "win64" fn move_file_ex(de: *const u16, para: *const u16, opcoes: u32) -> i32 {
    // SAFETY: garantido por quem chama.
    let nomes = unsafe { (ler_nome(de), ler_nome(para)) };
    verdade((|| {
        const DEPOIS_DE_REINICIAR: u32 = 4;
        let (Some(de), Some(para)) = nomes else {
            return Err(ERRO_PARAMETRO_INVALIDO);
        };
        if opcoes & DEPOIS_DE_REINICIAR != 0 {
            return Err(ERRO_FUNCAO_INVALIDA);
        }
        mover(&de, &para, opcoes)
    })())
}

fn mover(de: &str, para: &str, opcoes: u32) -> Result<(), u32> {
    const SUBSTITUIR: u32 = 1;
    const PODE_COPIAR: u32 = 2;
    let (origem, d) = existente(de)?;
    conferir_remocao(&d)?;
    let Alvo::Local(destino) = localizar(para)? else {
        return Err(ERRO_JA_EXISTE);
    };
    let de_pasta = d.tipo == Tipo::Pasta;
    if let Some(alvo) = destino.dados.filter(|a| a.identidade != d.identidade) {
        if opcoes & SUBSTITUIR == 0 {
            return Err(ERRO_JA_EXISTE);
        }
        if alvo.tipo == Tipo::Pasta || so_leitura(&alvo) {
            return Err(ERRO_NEGADO);
        }
        conferir_remocao(&alvo)?;
        if de_pasta {
            // O hospedeiro não troca arquivo por pasta de uma vez.
            disco::remover_arquivo(&destino.caminho).map_err(traduzir)?;
        } else if destino.caminho != destino.pedido {
            // Substitui de uma vez e só depois ajusta a caixa do nome.
            passar(&origem, &d, &destino.caminho, opcoes & PODE_COPIAR != 0)?;
            return disco::renomear(&destino.caminho, &destino.pedido).map_err(traduzir);
        }
    }
    passar(
        &origem,
        &d,
        &destino.pedido,
        !de_pasta && opcoes & PODE_COPIAR != 0,
    )
}

fn passar(origem: &Local, d: &Dados, para: &std::path::Path, pode_copiar: bool) -> Result<(), u32> {
    match disco::renomear(&origem.caminho, para).map_err(traduzir) {
        Err(ERRO_OUTRO_VOLUME) if pode_copiar => {
            disco::copiar(&origem.caminho, para).map_err(traduzir)?;
            disco::remover_arquivo(&origem.caminho).map_err(traduzir)
        }
        r => r,
    }?;
    // Observado: um arquivo que muda de nome fica marcado para cópia de segurança.
    if d.tipo == Tipo::Pasta || d.marcas.is_none() {
        return Ok(());
    }
    let agora = disco::dados(para).map_err(traduzir)?;
    definir_atributos(para, &agora, atributos(d) | ARQUIVAR)
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn get_file_attributes(nome: *const u16) -> u32 {
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) }.unwrap_or_default();
    match consultar(&nome) {
        Ok(Some(d)) => atributos(&d),
        Ok(None) => ARQUIVAR,
        Err(e) => falhar(e, SEM_ATRIBUTOS),
    }
}

/// Atributos, três datas e tamanho: o começo comum às estruturas de atributos e de busca.
pub fn resumo(d: &Dados) -> [u32; 9] {
    let datas = [d.criado, d.acessado, d.alterado].map(tempo::tempo_de);
    let mut r = [0; 9];
    r[0] = atributos(d);
    for (i, t) in datas.into_iter().enumerate() {
        r[1 + i * 2] = t as u32;
        r[2 + i * 2] = (t >> 32) as u32;
    }
    r[7] = (d.tamanho >> 32) as u32;
    r[8] = d.tamanho as u32;
    r
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero; `saida`, apontar para 36 bytes graváveis.
pub unsafe extern "win64" fn get_file_attributes_ex(
    nome: *const u16,
    nivel: u32,
    saida: *mut [u32; 9],
) -> i32 {
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) }.unwrap_or_default();
    if nivel != 0 || saida.is_null() {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    verdade(consultar(&nome).and_then(|d| {
        // Observado: aparelhos têm atributos só na forma simples.
        let d = d.ok_or(
            match aparelho(&nome).map(str::to_ascii_lowercase).as_deref() {
                Some("nul" | "con") => ERRO_PARAMETRO_INVALIDO,
                Some("conin$" | "conout$") => ERRO_FUNCAO_INVALIDA,
                _ => ERRO_ARQUIVO_NAO_ACHADO,
            },
        )?;
        // SAFETY: garantido por quem chama.
        unsafe { saida.write_unaligned(resumo(&d)) }
        Ok(())
    }))
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn set_file_attributes(nome: *const u16, novos: u32) -> i32 {
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) }.unwrap_or_default();
    verdade((|| {
        let (l, d) = existente(&nome)?;
        definir_atributos(&l.caminho, &d, novos)
    })())
}
