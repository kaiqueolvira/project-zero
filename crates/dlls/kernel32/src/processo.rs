//! Processo e encerramento.

use crate::*;
use basculante_plataforma::{arquivos::Caminho, id_da_thread};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

/// O que é preciso para abrir um programa.
pub struct Programa {
    /// No hospedeiro.
    pub arquivo: Caminho,
    /// Força o endereço, para testar a relocação.
    pub base: Option<usize>,
    /// Caminho no formato do Windows.
    pub caminho: String,
    pub linha_de_comando: String,
    /// Pasta atual, no formato do Windows.
    pub pasta: String,
}

/// O que se sabe do programa aberto.
pub struct Processo {
    pub base: usize,
    pub caminho: String,
    pub entrada: usize,
    /// Pilha de cada thread.
    pub pilha: usize,
}

struct Dados {
    processo: Processo,
    linha_larga: Vec<u16>,
    linha_curta: Vec<u8>,
    segredo: usize,
}

static DADOS: OnceLock<Dados> = OnceLock::new();

/// Abre o programa e passa o controle a ele, que termina por `ExitProcess` ou devolvendo da
/// entrada. Só volta se ele não puder começar.
///
/// # Safety
/// O programa roda com todos os poderes deste processo. Só pode ser chamada uma vez.
pub unsafe fn executar(p: Programa) -> Result<std::convert::Infallible, modulos::Erro> {
    caminhos::iniciar(&p.pasta);
    let agora = SystemTime::now().duration_since(UNIX_EPOCH);
    modulos::preparar(&p.arquivo, p.base, &p.caminho, |imagem| {
        let _ = DADOS.set(Dados {
            linha_larga: p.linha_de_comando.encode_utf16().chain([0]).collect(),
            linha_curta: [p.linha_de_comando.as_bytes(), &[0]].concat(),
            segredo: agora.map_or(0, |d| d.as_nanos() as usize).rotate_left(32) | 1,
            processo: Processo {
                base: imagem.base(),
                caminho: p.caminho.clone(),
                entrada: imagem.entrada,
                pilha: imagem.pilha,
            },
        });
    })?;
    thread::principal()
}

fn guardados() -> &'static Dados {
    DADOS.get().expect("`executar` vem antes do programa")
}

pub fn dados() -> &'static Processo {
    &guardados().processo
}

/// Fim normal do processo: avisos das fibras, das DLLs e do diretório TLS do programa.
pub fn encerrar(codigo: u32) -> ! {
    por_thread::encerrar();
    modulos::encerrar();
    registro::encerrar();
    canais::encerrar();
    console::encerrar();
    basculante_plataforma::encerrar(codigo)
}

pub extern "win64" fn exit_process(codigo: u32) -> ! {
    encerrar(codigo)
}

pub extern "win64" fn get_current_process() -> usize {
    usize::MAX
}

pub extern "win64" fn get_current_process_id() -> u32 {
    std::process::id()
}

pub extern "win64" fn get_current_thread_id() -> u32 {
    id_da_thread()
}

pub extern "win64" fn get_command_line_w() -> *const u16 {
    guardados().linha_larga.as_ptr()
}

pub extern "win64" fn get_command_line_a() -> *const u8 {
    guardados().linha_curta.as_ptr()
}

/// Embaralha e desembaralha: aplicar duas vezes devolve o valor original.
pub extern "win64" fn encode_pointer(p: usize) -> usize {
    p ^ guardados().segredo
}

pub extern "win64" fn is_debugger_present() -> i32 {
    FALSO
}

pub extern "win64" fn is_processor_feature_present(qual: u32) -> i32 {
    i32::from(match qual {
        // Presentes em todo x86-64, mais a parada rápida por erro grave (23).
        2 | 3 | 6 | 8 | 9 | 10 | 12 | 23 => true,
        13 => is_x86_feature_detected!("sse3"),
        14 => is_x86_feature_detected!("cmpxchg16b"),
        17 => is_x86_feature_detected!("xsave"),
        36 => is_x86_feature_detected!("ssse3"),
        37 => is_x86_feature_detected!("sse4.1"),
        38 => is_x86_feature_detected!("sse4.2"),
        39 => is_x86_feature_detected!("avx"),
        40 => is_x86_feature_detected!("avx2"),
        _ => false,
    })
}
