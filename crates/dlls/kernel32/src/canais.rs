//! Handles abertos, leitura, gravação e posição. O console fica para a parte A04.

use crate::objetos::Objeto;
use crate::*;
use basculante_plataforma::arquivos::{remover_arquivo, Arquivo, Caminho, Tipo};
use basculante_plataforma::{Falha, Padrao};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard};

pub const HANDLE_INVALIDO: usize = usize::MAX;
const PRIMEIRO: usize = 0x10;

/// O que um handle permite e o que ele deixa os outros fazerem.
#[derive(Clone, Copy, Default)]
pub struct Acesso {
    pub ler: bool,
    pub gravar: bool,
    pub acrescentar: bool,
    pub apagar: bool,
    pub partilha: u32,
}

pub struct Aberto {
    /// `None` é o dispositivo nulo.
    pub arquivo: Option<Arquivo>,
    pub acesso: Acesso,
    /// Só arquivos abertos pelo nome entram no controle de partilha.
    pub identidade: Option<(u64, u64)>,
    pub apagar_ao_fechar: Option<Caminho>,
}

impl Drop for Aberto {
    fn drop(&mut self) {
        if let Some(c) = &self.apagar_ao_fechar {
            let _ = remover_arquivo(c);
        }
    }
}

/// O que um handle representa.
#[derive(Clone)]
pub enum Coisa {
    Canal(Arc<Aberto>),
    Objeto(Arc<Objeto>),
}

type Tabela = Vec<Option<Coisa>>;
static TABELA: Mutex<Tabela> = Mutex::new(Vec::new());
static PADROES: [AtomicUsize; 3] = [
    AtomicUsize::new(PRIMEIRO),
    AtomicUsize::new(PRIMEIRO + 4),
    AtomicUsize::new(PRIMEIRO + 8),
];

/// Tabela de handles. Os três primeiros são os canais padrão do processo.
fn tabela() -> MutexGuard<'static, Tabela> {
    let mut t = TABELA.lock().unwrap_or_else(|e| e.into_inner());
    if t.is_empty() {
        for (p, ler) in [
            (Padrao::Entrada, true),
            (Padrao::Saida, false),
            (Padrao::Erro, false),
        ] {
            t.push(Some(Coisa::Canal(Arc::new(Aberto {
                // SAFETY: a tabela só é preenchida uma vez e nunca volta a ficar vazia.
                arquivo: Some(unsafe { Arquivo::padrao(p) }),
                acesso: Acesso {
                    ler,
                    gravar: !ler,
                    ..Acesso::default()
                },
                identidade: None,
                apagar_ao_fechar: None,
            }))));
        }
    }
    t
}

pub fn guardar(aberto: Aberto) -> usize {
    por_na_tabela(Coisa::Canal(Arc::new(aberto)))
}

pub fn por_na_tabela(coisa: Coisa) -> usize {
    let mut t = tabela();
    let i = t.iter().position(Option::is_none).unwrap_or(t.len());
    if i == t.len() {
        t.push(None);
    }
    t[i] = Some(coisa);
    PRIMEIRO + i * 4
}

fn posicao(handle: usize) -> Option<usize> {
    let i = handle.checked_sub(PRIMEIRO)?;
    i.is_multiple_of(4).then_some(i / 4)
}

fn procurar(handle: usize) -> Result<Coisa, u32> {
    posicao(handle)
        .and_then(|i| tabela().get(i).cloned().flatten())
        .ok_or(ERRO_HANDLE_INVALIDO)
}

fn achar(handle: usize) -> Result<Arc<Aberto>, u32> {
    match procurar(handle)? {
        Coisa::Canal(a) => Ok(a),
        Coisa::Objeto(_) => Err(ERRO_HANDLE_INVALIDO),
    }
}

/// Representa sempre a thread que o usa.
pub const ESTA_THREAD: usize = usize::MAX - 1;
const ESTE_PROCESSO: usize = usize::MAX;

/// Objeto em que se pode esperar.
pub fn objeto(handle: usize) -> Result<Arc<Objeto>, u32> {
    if handle == ESTA_THREAD {
        return Ok(thread::atual());
    }
    match procurar(handle)? {
        Coisa::Objeto(o) => Ok(o),
        Coisa::Canal(_) => Err(ERRO_HANDLE_INVALIDO),
    }
}

/// Só entre handles deste processo, por enquanto o único.
///
/// # Safety
/// `novo` precisa ser nulo ou gravável.
pub unsafe extern "win64" fn duplicate_handle(
    de: usize,
    handle: usize,
    para: usize,
    novo: *mut usize,
    _acesso: u32,
    _herda: i32,
    opcoes: u32,
) -> i32 {
    const FECHAR_ORIGEM: u32 = 1;
    let coisa = match handle {
        _ if de != ESTE_PROCESSO || para != ESTE_PROCESSO => Err(ERRO_HANDLE_INVALIDO),
        ESTA_THREAD => Ok(Coisa::Objeto(thread::atual())),
        _ => procurar(handle),
    };
    if opcoes & FECHAR_ORIGEM != 0 {
        close_handle(handle);
    }
    verdade(coisa.map(|c| {
        if !novo.is_null() {
            // SAFETY: não é nulo, e quem chama garante que é gravável.
            unsafe { novo.write_unaligned(por_na_tabela(c)) };
        }
    }))
}

/// Recusa se algum handle aberto conflitar com o acesso pedido.
pub fn conferir_partilha(identidade: (u64, u64), novo: Acesso) -> Result<(), u32> {
    /// `a` permite, pela partilha, tudo o que `b` faz?
    fn permite(a: Acesso, b: Acesso) -> bool {
        (a.partilha & 1 != 0 || !b.ler)
            && (a.partilha & 2 != 0 || !(b.gravar || b.acrescentar))
            && (a.partilha & 4 != 0 || !b.apagar)
    }
    let usa = |a: Acesso| a.ler || a.gravar || a.acrescentar || a.apagar;
    let conflito = tabela().iter().flatten().any(|c| {
        let Coisa::Canal(a) = c else {
            return false;
        };
        a.identidade == Some(identidade)
            && usa(a.acesso)
            && usa(novo)
            && !(permite(a.acesso, novo) && permite(novo, a.acesso))
    });
    if conflito {
        Err(ERRO_PARTILHA)
    } else {
        Ok(())
    }
}

fn qual_padrao(qual: u32) -> Option<&'static AtomicUsize> {
    // -10 é a entrada, -11 a saída e -12 o erro.
    PADROES.get((-10i32 as u32).checked_sub(qual)? as usize)
}

pub extern "win64" fn get_std_handle(qual: u32) -> usize {
    match qual_padrao(qual) {
        Some(p) => p.load(SeqCst),
        None => falhar(ERRO_HANDLE_INVALIDO, HANDLE_INVALIDO),
    }
}

pub extern "win64" fn set_std_handle(qual: u32, handle: usize) -> i32 {
    match qual_padrao(qual) {
        Some(p) => {
            p.store(handle, SeqCst);
            VERDADEIRO
        }
        None => falhar(ERRO_HANDLE_INVALIDO, FALSO),
    }
}

pub extern "win64" fn close_handle(handle: usize) -> i32 {
    let tirado = posicao(handle).and_then(|i| tabela().get_mut(i).and_then(Option::take));
    // A trava já foi solta: descartar pode apagar o arquivo.
    verdade(tirado.map(drop).ok_or(ERRO_HANDLE_INVALIDO))
}

/// # Safety
/// `gravados` precisa ser nulo ou apontar para 4 bytes graváveis, como no Windows.
pub unsafe extern "win64" fn write_file(
    handle: usize,
    dados: *const u8,
    tamanho: u32,
    gravados: *mut u32,
    sobreposto: usize,
) -> i32 {
    let resultado = (|| {
        if sobreposto != 0 {
            return Err((0, ERRO_PARAMETRO_INVALIDO));
        }
        let a = achar(handle).map_err(|e| (0, e))?;
        if !(a.acesso.gravar || a.acesso.acrescentar) {
            return Err((0, ERRO_NEGADO));
        }
        match &a.arquivo {
            Some(f) => f
                .gravar(dados, tamanho as usize)
                .map_err(|(n, f)| (n, traduzir(f))),
            None => Ok(()),
        }
    })();
    let feito = match resultado {
        Ok(()) => tamanho,
        Err((n, _)) => n as u32,
    };
    if !gravados.is_null() {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { gravados.write_unaligned(feito) };
    }
    verdade(resultado.map_err(|(_, e)| e))
}

/// # Safety
/// `dados` precisa ter `tamanho` bytes graváveis; `lidos`, nulo ou gravável.
pub unsafe extern "win64" fn read_file(
    handle: usize,
    dados: *mut u8,
    tamanho: u32,
    lidos: *mut u32,
    sobreposto: usize,
) -> i32 {
    let resultado = (|| {
        if sobreposto != 0 {
            return Err(ERRO_PARAMETRO_INVALIDO);
        }
        let a = achar(handle)?;
        if !a.acesso.ler {
            return Err(ERRO_NEGADO);
        }
        let Some(f) = &a.arquivo else {
            return Ok(0);
        };
        // SAFETY: garantido por quem chama.
        let n = unsafe { f.ler(dados, tamanho as usize) }.map_err(traduzir)?;
        let canal = || f.dados().is_ok_and(|d| d.tipo == Tipo::Canal);
        if n == 0 && tamanho > 0 && canal() {
            return Err(ERRO_CANAL_ACABOU);
        }
        Ok(n as u32)
    })();
    if !lidos.is_null() {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { lidos.write_unaligned(resultado.unwrap_or(0)) };
    }
    verdade(resultado.map(drop))
}

pub extern "win64" fn get_file_type(handle: usize) -> u32 {
    let tipo = achar(handle).and_then(|a| match &a.arquivo {
        Some(f) => f.dados().map(|d| d.tipo).map_err(traduzir),
        None => Ok(Tipo::Terminal),
    });
    match tipo {
        Ok(Tipo::Arquivo | Tipo::Pasta) => 1,
        Ok(Tipo::Terminal) => 2,
        Ok(Tipo::Canal) => 3,
        Ok(Tipo::Outro) => falhar(0, 0),
        Err(e) => falhar(e, 0),
    }
}

/// Executa `f` só se o handle tiver posição e tamanho.
fn com_arquivo<T>(
    handle: usize,
    f: impl Fn(&Aberto, &Arquivo) -> Result<T, u32>,
) -> Result<T, u32> {
    let a = achar(handle)?;
    match &a.arquivo {
        Some(arq) if arq.dados().map_err(traduzir)?.tipo == Tipo::Arquivo => f(&a, arq),
        _ => Err(ERRO_FUNCAO_INVALIDA),
    }
}

/// # Safety
/// `tamanho` precisa apontar para 8 bytes graváveis.
pub unsafe extern "win64" fn get_file_size_ex(handle: usize, tamanho: *mut u64) -> i32 {
    let r = com_arquivo(handle, |_, f| Ok(f.dados().map_err(traduzir)?.tamanho));
    if let (Ok(n), false) = (r, tamanho.is_null()) {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { tamanho.write_unaligned(n) };
    }
    verdade(r.map(drop))
}

/// # Safety
/// `nova` precisa ser nulo ou apontar para 8 bytes graváveis.
pub unsafe extern "win64" fn set_file_pointer_ex(
    handle: usize,
    distancia: i64,
    nova: *mut u64,
    origem: u32,
) -> i32 {
    let r = com_arquivo(handle, |_, f| {
        let inicio = match origem {
            0 => 0,
            1 => f.posicao().map_err(traduzir)?,
            2 => f.dados().map_err(traduzir)?.tamanho,
            _ => return Err(ERRO_PARAMETRO_INVALIDO),
        };
        let posicao = i128::from(inicio) + i128::from(distancia);
        let posicao = i64::try_from(posicao).unwrap_or(-1);
        let posicao = u64::try_from(posicao).map_err(|_| ERRO_POSICAO_NEGATIVA)?;
        f.ir_para(posicao).map_err(traduzir)?;
        Ok(posicao)
    });
    if let (Ok(p), false) = (r, nova.is_null()) {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { nova.write_unaligned(p) };
    }
    verdade(r.map(drop))
}

pub extern "win64" fn set_end_of_file(handle: usize) -> i32 {
    verdade(com_arquivo(handle, |a, f| {
        if !a.acesso.gravar {
            return Err(ERRO_NEGADO);
        }
        let posicao = f.posicao().map_err(traduzir)?;
        f.definir_tamanho(posicao).map_err(traduzir)
    }))
}

pub extern "win64" fn flush_file_buffers(handle: usize) -> i32 {
    verdade(achar(handle).and_then(|a| match &a.arquivo {
        _ if !(a.acesso.gravar || a.acesso.acrescentar) => Err(ERRO_NEGADO),
        Some(f) => f.descarregar().map_err(traduzir),
        None => Ok(()),
    }))
}

/// Nenhum canal é console ainda: o programa cai no caminho de `WriteFile`.
pub extern "win64" fn get_console_mode(_: usize, _: *mut u32) -> i32 {
    falhar(ERRO_HANDLE_INVALIDO, FALSO)
}

pub fn traduzir(falha: Falha) -> u32 {
    match falha {
        Falha::DescritorInvalido => ERRO_HANDLE_INVALIDO,
        Falha::MemoriaInvalida => ERRO_ACESSO_A_MEMORIA,
        Falha::SemEspaco => ERRO_DISCO_CHEIO,
        Falha::CanalFechado => ERRO_CANAL_FECHANDO,
        Falha::NaoAchado => ERRO_ARQUIVO_NAO_ACHADO,
        Falha::JaExiste => ERRO_JA_EXISTE,
        Falha::Negado | Falha::EPasta => ERRO_NEGADO,
        Falha::NaoEPasta => ERRO_PASTA_INVALIDA,
        Falha::NaoVazia => ERRO_PASTA_NAO_VAZIA,
        Falha::OutroVolume => ERRO_OUTRO_VOLUME,
        Falha::NomeLongo => ERRO_NOME_LONGO,
        Falha::Invalido => ERRO_PARAMETRO_INVALIDO,
        Falha::Outra => ERRO_FALHA_GERAL,
    }
}
