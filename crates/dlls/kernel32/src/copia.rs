//! Cópia de arquivos: `CopyFile` e `CopyFileEx`. Requisitos em `specs/A01/SPEC.md`, R28 a R32.

use crate::arquivos::{abrir, atributos};
use crate::caminhos::{ler_nome, localizar, Alvo};
use crate::canais::{achar, fechar, guardar, traduzir, Aberto};
use crate::objetos::ler_nome_curto;
use crate::*;
use basculante_plataforma::arquivos as disco;
use std::sync::Arc;

type Andamento = unsafe extern "win64" fn(i64, i64, i64, i64, u32, u32, usize, usize, usize) -> u32;

const NAO_TROCAR: u32 = 1;
const LER: u32 = 0x8000_0000;
const GRAVAR: u32 = 0x4000_0000;
/// Observado: as outras dão erro 87.
const OPCOES: u32 = 0x16e4_b88f;
const CRIAR_NOVO: u32 = 1;
const CRIAR_SEMPRE: u32 = 2;
const ABRIR: u32 = 3;

/// Quem chamou, com o que quer saber e como pode interromper.
struct Chamador {
    aviso: Option<Andamento>,
    dado: usize,
    parar: *const i32,
}
impl Chamador {
    fn ninguem() -> Self {
        Self {
            aviso: None,
            dado: 0,
            parar: std::ptr::null(),
        }
    }
}

/// Um arquivo aberto que se fecha sozinho. Fica na tabela, para valer no controle de partilha.
struct Punho(usize, Arc<Aberto>);
impl Drop for Punho {
    fn drop(&mut self) {
        fechar(self.0);
    }
}

/// Abre com a primeira partilha ou, se o arquivo está em uso, com a segunda.
fn abrir_para(
    nome: &str,
    acesso: u32,
    [antes, depois]: [u32; 2],
    modo: u32,
    opcoes: u32,
) -> Result<Punho, u32> {
    let (aberto, _) = match abrir(nome, acesso, antes, modo, opcoes) {
        Err(ERRO_PARTILHA) => abrir(nome, acesso, depois, modo, opcoes),
        r => r,
    }?;
    let handle = guardar(aberto, false);
    Ok(Punho(handle, achar(handle)?))
}

fn copiar(de: &str, para: &str, opcoes: u32, quem: Chamador) -> Result<(), u32> {
    if opcoes & !OPCOES != 0 {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    let origem = abrir_para(de, LER, [5, 7], ABRIR, 0)?;
    let entrada = origem.1.arquivo.as_ref().ok_or(ERRO_PARAMETRO_INVALIDO)?;
    let dados = entrada.dados().map_err(traduzir)?;
    let modo = if opcoes & NAO_TROCAR != 0 {
        CRIAR_NOVO
    } else {
        CRIAR_SEMPRE
    };
    let destino = abrir_para(para, GRAVAR, [0, 3], modo, atributos(&dados))?;
    // O dispositivo nulo aceita tudo.
    let Some(saida) = destino.1.arquivo.as_ref() else {
        return Ok(());
    };
    let r = passar(entrada, saida, dados.tamanho, quem, [origem.0, destino.0]);
    if let Err((e, apaga)) = r {
        if apaga {
            if let Ok(Alvo::Local(l)) = localizar(para) {
                let _ = disco::remover_arquivo(&l.caminho);
            }
        }
        return Err(e);
    }
    let _ = saida.datar(None, Some(dados.alterado));
    Ok(())
}

/// Em caso de erro, diz também se o destino deve sumir.
fn passar(
    entrada: &disco::Arquivo,
    saida: &disco::Arquivo,
    total: u64,
    quem: Chamador,
    punhos: [usize; 2],
) -> Result<(), (u32, bool)> {
    const ERRO_CANCELADO: u32 = 1235;
    const PEDACO: usize = 1 << 20;
    const CONTINUAR: u32 = 0;
    const CANCELAR: u32 = 1;
    const PARAR: u32 = 2;
    const CALAR: u32 = 3;
    let mut aviso = quem.aviso;
    let mut avisar = |feito: u64, comeco: bool| {
        let (t, f) = (total as i64, feito as i64);
        let resposta = aviso.map_or(CONTINUAR, |a| {
            // SAFETY: quem chamou deu uma função com essa forma.
            unsafe {
                a(
                    t,
                    f,
                    t,
                    f,
                    1,
                    comeco as u32,
                    punhos[0],
                    punhos[1],
                    quem.dado,
                )
            }
        });
        // SAFETY: não é nulo, e quem chamou garante que é legível.
        let mandou = !quem.parar.is_null() && unsafe { quem.parar.read_volatile() } != 0;
        match resposta {
            CANCELAR => return Err((ERRO_CANCELADO, true)),
            // Observado: só deixa o destino, com o tamanho final, se parou antes de copiar.
            PARAR => return Err((ERRO_CANCELADO, !comeco)),
            CALAR => aviso = None,
            _ => {}
        }
        if mandou {
            Err((ERRO_CANCELADO, true))
        } else {
            Ok(())
        }
    };
    let falha = |f| (traduzir(f), true);
    saida.definir_tamanho(total).map_err(falha)?;
    avisar(0, true)?;
    let mut espaco = vec![0u8; PEDACO.min(total as usize).max(1)];
    let mut feito = 0;
    loop {
        // SAFETY: o destino é de `espaco`.
        let n = unsafe { entrada.ler(espaco.as_mut_ptr(), espaco.len()) }.map_err(falha)?;
        if n == 0 {
            break;
        }
        saida
            .gravar(espaco.as_ptr(), n)
            .map_err(|(_, f)| falha(f))?;
        feito += n as u64;
        avisar(feito, false)?
    }
    if feito < total {
        saida.definir_tamanho(feito).map_err(falha)?
    }
    Ok(())
}

/// # Safety
/// Os nomes precisam ser nulos ou terminar em zero; `parar`, ser nulo ou legível.
pub unsafe extern "win64" fn copy_file_ex_w(
    de: *const u16,
    para: *const u16,
    aviso: Option<Andamento>,
    dado: usize,
    parar: *const i32,
    opcoes: u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let nomes = [de, para].map(|n| unsafe { ler_nome(n) });
    comecar(nomes, opcoes, Chamador { aviso, dado, parar })
}

/// # Safety
/// Como em `copy_file_ex_w`.
pub unsafe extern "win64" fn copy_file_ex_a(
    de: *const u8,
    para: *const u8,
    aviso: Option<Andamento>,
    dado: usize,
    parar: *const i32,
    opcoes: u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let nomes = [de, para].map(|n| unsafe { ler_nome_curto(n) });
    comecar(nomes, opcoes, Chamador { aviso, dado, parar })
}

/// # Safety
/// Os nomes precisam ser nulos ou terminar em zero.
pub unsafe extern "win64" fn copy_file_w(de: *const u16, para: *const u16, novo: i32) -> i32 {
    // SAFETY: garantido por quem chama.
    let nomes = [de, para].map(|n| unsafe { ler_nome(n) });
    comecar(nomes, (novo != 0) as u32, Chamador::ninguem())
}

/// # Safety
/// Os nomes precisam ser nulos ou terminar em zero.
pub unsafe extern "win64" fn copy_file_a(de: *const u8, para: *const u8, novo: i32) -> i32 {
    // SAFETY: garantido por quem chama.
    let nomes = [de, para].map(|n| unsafe { ler_nome_curto(n) });
    comecar(nomes, (novo != 0) as u32, Chamador::ninguem())
}

fn comecar(nomes: [Option<String>; 2], opcoes: u32, quem: Chamador) -> i32 {
    let [de, para] = nomes.map(Option::unwrap_or_default);
    verdade(copiar(&de, &para, opcoes, quem))
}
