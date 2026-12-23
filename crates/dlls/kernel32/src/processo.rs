//! Processo, relógio e encerramento.

use crate::*;
use basculante_plataforma::{arquivos::Caminho, id_da_thread};
use std::sync::OnceLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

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
    inicio: Instant,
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
            inicio: Instant::now(),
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
    canais::encerrar();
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

/// O contrário de `tempo_de`.
pub fn tempo_para(t: u64) -> SystemTime {
    const DE_1601_A_1970: u64 = 11_644_473_600;
    let desde_1601 = Duration::new(t / 10_000_000, (t % 10_000_000) as u32 * 100);
    UNIX_EPOCH - Duration::from_secs(DE_1601_A_1970) + desde_1601
}

/// Provisório até a parte A08: a hora local é a de UTC, então serve para as duas funções.
///
/// # Safety
/// `saida` precisa apontar para 16 bytes graváveis.
pub unsafe extern "win64" fn get_system_time(saida: *mut [u16; 8]) {
    // SAFETY: garantido por quem chama.
    unsafe { saida.write_unaligned(separar_tempo(tempo_de(SystemTime::now()))) };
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
