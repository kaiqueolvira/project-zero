//! Processo, módulos, relógio e encerramento.

use crate::*;
use basculante_plataforma::{id_da_thread, PAGINA};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::OnceLock;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// O que o carregador informa sobre o programa.
pub struct Processo {
    pub base: usize,
    /// Proteção de cada página da imagem, com os números do Windows.
    pub protecoes: Vec<u32>,
    /// Caminho no formato do Windows.
    pub caminho: String,
    pub linha_de_comando: String,
    /// Pasta atual, no formato do Windows.
    pub pasta: String,
    /// Funções do diretório TLS, chamadas também no fim do processo.
    pub avisos_tls: Vec<usize>,
}

struct Dados {
    processo: Processo,
    caminho: Vec<u16>,
    linha_larga: Vec<u16>,
    linha_curta: Vec<u8>,
    inicio: Instant,
    segredo: usize,
}

static DADOS: OnceLock<Dados> = OnceLock::new();
/// O endereço desta variável representa a `kernel32` como módulo.
static KERNEL32: usize = 0;
static FILTRO: AtomicUsize = AtomicUsize::new(0);

/// Precisa ser chamada antes de o programa executar qualquer instrução.
pub fn iniciar(processo: Processo) {
    caminhos::iniciar(&processo.pasta);
    memoria::iniciar(processo.base, processo.protecoes.clone());
    let largo = |t: &str| t.encode_utf16().chain([0]).collect();
    let agora = SystemTime::now().duration_since(UNIX_EPOCH);
    let _ = DADOS.set(Dados {
        caminho: largo(&processo.caminho),
        linha_larga: largo(&processo.linha_de_comando),
        linha_curta: [processo.linha_de_comando.as_bytes(), &[0]].concat(),
        inicio: Instant::now(),
        segredo: agora.map_or(0, |d| d.as_nanos() as usize).rotate_left(32) | 1,
        processo,
    });
    chamar_avisos_tls(1);
}

fn dados() -> &'static Dados {
    DADOS.get().expect("`iniciar` vem antes do programa")
}

fn chamar_avisos_tls(motivo: u32) {
    let p = &dados().processo;
    for aviso in &p.avisos_tls {
        // SAFETY: endereço de código do programa, lido do diretório TLS pelo carregador.
        let f: extern "win64" fn(usize, u32, usize) = unsafe { std::mem::transmute(*aviso) };
        f(p.base, motivo, 0);
    }
}

/// Fim normal do processo: avisos das fibras, depois os do diretório TLS.
pub fn encerrar(codigo: u32) -> ! {
    por_thread::encerrar();
    chamar_avisos_tls(0);
    std::process::exit(codigo as i32)
}

pub extern "win64" fn exit_process(codigo: u32) -> ! {
    encerrar(codigo)
}

/// Só o próprio processo existe por enquanto. Encerra sem avisar ninguém.
pub extern "win64" fn terminate_process(processo: usize, codigo: u32) -> i32 {
    if processo == usize::MAX {
        std::process::exit(codigo as i32);
    }
    falhar(ERRO_HANDLE_INVALIDO, FALSO)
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
    dados().linha_larga.as_ptr()
}

pub extern "win64" fn get_command_line_a() -> *const u8 {
    dados().linha_curta.as_ptr()
}

/// # Safety
/// `info` precisa apontar para 104 bytes graváveis.
pub unsafe extern "win64" fn get_startup_info(info: *mut [u32; 26]) {
    let mut dados = [0; 26];
    dados[0] = 104;
    // SAFETY: garantido por quem chama.
    unsafe { info.write_unaligned(dados) };
}

/// Pares `nome=valor`, cada um terminado em zero, e mais um zero no fim.
pub extern "win64" fn get_environment_strings() -> *mut u16 {
    let mut texto: Vec<u16> = Vec::new();
    for (nome, valor) in std::env::vars_os() {
        let par = format!("{}={}", nome.to_string_lossy(), valor.to_string_lossy());
        texto.extend(par.encode_utf16().chain([0]));
    }
    texto.push(0);
    if texto.len() == 1 {
        texto.push(0);
    }
    let bloco = heap::alocar(texto.len() * 2, false).cast::<u16>();
    if !bloco.is_null() {
        // SAFETY: o bloco acabou de ser criado com este tamanho.
        unsafe { bloco.copy_from_nonoverlapping(texto.as_ptr(), texto.len()) };
    }
    bloco
}

/// # Safety
/// `bloco` precisa ter vindo de `GetEnvironmentStringsW`.
pub unsafe extern "win64" fn free_environment_strings(bloco: *mut u8) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { heap::liberar(bloco) }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
unsafe fn modulo(nome: *const u16) -> Option<usize> {
    if nome.is_null() {
        return Some(dados().processo.base);
    }
    // SAFETY: garantido por quem chama.
    let nome = unsafe { std::slice::from_raw_parts(nome, texto::tamanho(nome)) };
    let nome = String::from_utf16_lossy(nome).to_ascii_lowercase();
    matches!(&*nome, "kernel32" | "kernel32.dll").then_some(&raw const KERNEL32 as usize)
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn get_module_handle(nome: *const u16) -> usize {
    // SAFETY: garantido por quem chama.
    unsafe { modulo(nome) }.unwrap_or_else(|| falhar(ERRO_MODULO_NAO_ACHADO, 0))
}

/// # Safety
/// `nome` como na documentação; `saida` nulo ou gravável.
pub unsafe extern "win64" fn get_module_handle_ex(
    opcoes: u32,
    nome: *const u16,
    saida: *mut usize,
) -> i32 {
    const FIXAR: u32 = 1;
    const SEM_CONTAR: u32 = 2;
    const POR_ENDERECO: u32 = 4;
    let conflito = opcoes & (FIXAR | SEM_CONTAR) == FIXAR | SEM_CONTAR;
    if saida.is_null() || conflito || opcoes > 7 {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    let achado = if opcoes & POR_ENDERECO != 0 {
        let p = &dados().processo;
        (p.base..p.base + p.protecoes.len() * PAGINA)
            .contains(&(nome as usize))
            .then_some(p.base)
    } else {
        // SAFETY: garantido por quem chama.
        unsafe { modulo(nome) }
    };
    // SAFETY: não é nulo, e quem chama garante que é gravável.
    unsafe { saida.write_unaligned(achado.unwrap_or(0)) };
    match achado {
        Some(_) => VERDADEIRO,
        None => falhar(ERRO_MODULO_NAO_ACHADO, FALSO),
    }
}

/// Ainda não carrega nada: só devolve o que já existe.
///
/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn load_library_ex(nome: *const u16, _: usize, _: u32) -> usize {
    if nome.is_null() {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    // SAFETY: garantido por quem chama.
    unsafe { get_module_handle(nome) }
}

pub extern "win64" fn free_library(_: usize) -> i32 {
    VERDADEIRO
}

/// # Safety
/// `nome` precisa ser um número de 16 bits ou texto terminado em zero.
pub unsafe extern "win64" fn get_proc_address(modulo: usize, nome: *const u8) -> usize {
    let achado = if modulo == &raw const KERNEL32 as usize && nome as usize > 0xffff {
        // SAFETY: garantido por quem chama.
        procurar(unsafe { std::slice::from_raw_parts(nome, texto::tamanho(nome)) })
    } else {
        None
    };
    achado.unwrap_or_else(|| falhar(ERRO_FUNCAO_NAO_ACHADA, 0))
}

/// Por enquanto só conhece o caminho do programa.
///
/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
pub unsafe extern "win64" fn get_module_file_name(modulo: usize, para: *mut u16, cabe: u32) -> u32 {
    let d = dados();
    if modulo != 0 && modulo != d.processo.base {
        return falhar(ERRO_MODULO_NAO_ACHADO, 0);
    }
    let cabe = cabe as usize;
    let n = d.caminho.len().min(cabe);
    if n > 0 {
        // SAFETY: garantido por quem chama; o último item é sempre zero.
        unsafe {
            para.copy_from_nonoverlapping(d.caminho.as_ptr(), n - 1);
            para.add(n - 1).write_unaligned(0);
        }
    }
    if n < d.caminho.len() {
        return falhar(ERRO_BUFFER_PEQUENO, cabe as u32);
    }
    n as u32 - 1
}

/// Embaralha e desembaralha: aplicar duas vezes devolve o valor original.
pub extern "win64" fn encode_pointer(p: usize) -> usize {
    p ^ dados().segredo
}

/// Intervalos de 100 ns desde 1601.
///
/// # Safety
/// `quando` precisa ser gravável.
pub unsafe extern "win64" fn get_system_time_as_file_time(quando: *mut u64) {
    // SAFETY: garantido por quem chama.
    unsafe { quando.write_unaligned(tempo_de(SystemTime::now())) };
}

/// Intervalos de 100 ns desde 1601.
pub fn tempo_de(t: SystemTime) -> u64 {
    const DE_1601_A_1970: i128 = 116_444_736_000_000_000;
    let desde_1970 = match t.duration_since(UNIX_EPOCH) {
        Ok(d) => (d.as_nanos() / 100) as i128,
        Err(e) => -((e.duration().as_nanos() / 100) as i128),
    };
    (DE_1601_A_1970 + desde_1970).max(0) as u64
}

/// Ano, mês, dia da semana, dia, hora, minuto, segundo e milissegundo.
fn separar_tempo(tempo: u64) -> [u16; 8] {
    let ms = tempo / 10_000;
    let dias = ms / 86_400_000;
    let no_dia = ms % 86_400_000;
    // Dias desde 1/3/0000, em ciclos de 400 anos; o ano começa em março.
    let d = dias + 584_694;
    let ciclo = d / 146_097;
    let d = d % 146_097;
    let ano = (d - d / 1_460 + d / 36_524 - d / 146_096) / 365;
    let d = d - (365 * ano + ano / 4 - ano / 100);
    let m = (5 * d + 2) / 153;
    let dia = d - (153 * m + 2) / 5 + 1;
    let mes = if m < 10 { m + 3 } else { m - 9 };
    let ano = ano + ciclo * 400 + u64::from(mes <= 2);
    // 1/1/1601 foi segunda-feira.
    [
        ano,
        mes,
        (dias + 1) % 7,
        dia,
        no_dia / 3_600_000,
        no_dia / 60_000 % 60,
        no_dia / 1_000 % 60,
        no_dia % 1_000,
    ]
    .map(|v| v as u16)
}

/// # Safety
/// `tempo` precisa apontar para 8 bytes e `saida` para 16 graváveis.
pub unsafe extern "win64" fn file_time_to_system_time(
    tempo: *const u64,
    saida: *mut [u16; 8],
) -> i32 {
    // SAFETY: garantido por quem chama.
    let tempo = unsafe { tempo.read_unaligned() };
    if tempo > i64::MAX as u64 {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    // SAFETY: garantido por quem chama.
    unsafe { saida.write_unaligned(separar_tempo(tempo)) };
    VERDADEIRO
}

/// Provisório até a parte A08: o fuso é sempre UTC, sem horário de verão.
///
/// # Safety
/// `info` precisa apontar para 172 bytes graváveis.
pub unsafe extern "win64" fn get_time_zone_information(info: *mut [u16; 86]) -> u32 {
    let mut dados = [0; 86];
    // Nomes do horário padrão e do de verão, nas posições 4 e 88 da estrutura.
    for (i, c) in "UTC".encode_utf16().enumerate() {
        dados[2 + i] = c;
        dados[44 + i] = c;
    }
    // SAFETY: garantido por quem chama.
    unsafe { info.write_unaligned(dados) };
    0
}

/// Provisório até a parte A08: a hora local é tratada como UTC.
///
/// # Safety
/// `de` e `para` precisam apontar para 16 bytes.
pub unsafe extern "win64" fn system_time_to_tz_specific_local_time(
    _fuso: usize,
    de: *const [u16; 8],
    para: *mut [u16; 8],
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { para.write_unaligned(de.read_unaligned()) };
    VERDADEIRO
}

/// # Safety
/// `valor` precisa ser gravável.
pub unsafe extern "win64" fn query_performance_counter(valor: *mut u64) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { valor.write_unaligned((dados().inicio.elapsed().as_nanos() / 100) as u64 + 1) };
    VERDADEIRO
}

/// # Safety
/// `valor` precisa ser gravável.
pub unsafe extern "win64" fn query_performance_frequency(valor: *mut u64) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { valor.write_unaligned(10_000_000) };
    VERDADEIRO
}

/// Guarda o filtro, mas ele só será chamado quando existirem exceções (parte N04).
pub extern "win64" fn set_unhandled_exception_filter(filtro: usize) -> usize {
    FILTRO.swap(filtro, SeqCst)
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

#[cfg(test)]
mod testes {
    use super::separar_tempo;

    #[test]
    fn separa_datas() {
        const DIA: u64 = 864_000_000_000;
        assert_eq!(separar_tempo(0), [1601, 1, 1, 1, 0, 0, 0, 0]);
        // 1/1/1970, quinta-feira
        assert_eq!(separar_tempo(134_774 * DIA), [1970, 1, 4, 1, 0, 0, 0, 0]);
        // 29/2/2000, terça-feira, 23:59:59,999
        assert_eq!(
            separar_tempo(145_790 * DIA + DIA - 10_000),
            [2000, 2, 2, 29, 23, 59, 59, 999]
        );
    }
}
