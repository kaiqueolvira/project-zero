//! Processo, módulos, relógio e encerramento.

use crate::desenrolar::Funcao;
use crate::*;
use basculante_plataforma::{id_da_thread, PAGINA};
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
    pub entrada: usize,
    /// Pilha de cada thread.
    pub pilha: usize,
    /// Tabela de funções para exceções: endereço e quantidade de itens.
    pub funcoes: (usize, usize),
    pub tls: Option<thread::Tls>,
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

/// Passa o controle ao programa, que termina por `ExitProcess` ou devolvendo da entrada.
///
/// # Safety
/// A imagem descrita precisa estar pronta e durar até o fim do processo.
pub unsafe fn executar(processo: Processo) -> Result<std::convert::Infallible, String> {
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
    thread::principal()
}

fn guardados() -> &'static Dados {
    DADOS.get().expect("`executar` vem antes do programa")
}

pub fn dados() -> &'static Processo {
    &guardados().processo
}

/// Base da imagem que contém o endereço.
pub fn imagem_em(endereco: usize) -> Option<usize> {
    let p = dados();
    (p.base..p.base + p.protecoes.len() * PAGINA)
        .contains(&endereco)
        .then_some(p.base)
}

/// Base da imagem e função que contém o endereço.
pub fn funcao_em(rip: u64) -> Option<(u64, &'static Funcao)> {
    let base = imagem_em(rip as usize)?;
    let (inicio, quantos) = dados().funcoes;
    if quantos == 0 {
        return None;
    }
    // SAFETY: o carregador conferiu que a tabela cabe na imagem, que dura até o fim.
    let tabela = unsafe { std::slice::from_raw_parts(inicio as *const Funcao, quantos) };
    let f = excecoes::na_tabela(tabela, base as u64, (rip as usize - base) as u32)?;
    Some((base as u64, f))
}

/// Fim normal do processo: avisos das fibras, depois os do diretório TLS.
pub fn encerrar(codigo: u32) -> ! {
    por_thread::encerrar();
    thread::avisar_tls(0);
    basculante_plataforma::encerrar(codigo)
}

pub extern "win64" fn exit_process(codigo: u32) -> ! {
    encerrar(codigo)
}

/// Só o próprio processo existe por enquanto. Encerra sem avisar ninguém.
pub extern "win64" fn terminate_process(processo: usize, codigo: u32) -> i32 {
    if processo == usize::MAX {
        basculante_plataforma::encerrar(codigo);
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
    guardados().linha_larga.as_ptr()
}

pub extern "win64" fn get_command_line_a() -> *const u8 {
    guardados().linha_curta.as_ptr()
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
        return Some(dados().base);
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
        imagem_em(nome as usize)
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
    let d = guardados();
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
    p ^ guardados().segredo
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
    unsafe { valor.write_unaligned((guardados().inicio.elapsed().as_nanos() / 100) as u64 + 1) };
    VERDADEIRO
}

/// # Safety
/// `valor` precisa ser gravável.
pub unsafe extern "win64" fn query_performance_frequency(valor: *mut u64) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { valor.write_unaligned(10_000_000) };
    VERDADEIRO
}

/// Nenhum evento de console chega ainda: só aceita o pedido.
pub extern "win64" fn set_console_ctrl_handler(_: usize, _: i32) -> i32 {
    VERDADEIRO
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
