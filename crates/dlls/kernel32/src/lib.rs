//! Nossa implementação de `kernel32`, pelo comportamento documentado e observado.
//! Requisitos R8 a R22 em `specs/N01/SPEC.md`.
//!
//! As funções recebem ponteiros do programa. Como no Windows, ponteiro inválido derruba o processo.
#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

mod canais;
mod heap;
mod memoria;
mod por_thread;
mod processo;
mod sincronia;
mod texto;

pub use processo::{encerrar, iniciar, Processo};

use std::cell::Cell;

const VERDADEIRO: i32 = 1;
const FALSO: i32 = 0;

const ERRO_HANDLE_INVALIDO: u32 = 6;
const ERRO_SEM_MEMORIA: u32 = 8;
const ERRO_FALHA_GERAL: u32 = 31;
const ERRO_PARAMETRO_INVALIDO: u32 = 87;
const ERRO_DISCO_CHEIO: u32 = 112;
const ERRO_BUFFER_PEQUENO: u32 = 122;
const ERRO_MODULO_NAO_ACHADO: u32 = 126;
const ERRO_FUNCAO_NAO_ACHADA: u32 = 127;
const ERRO_CANAL_FECHANDO: u32 = 232;
const ERRO_ACESSO_A_MEMORIA: u32 = 998;
const ERRO_OPCOES_INVALIDAS: u32 = 1004;
const ERRO_TEXTO_INVALIDO: u32 = 1113;

thread_local! {
    static ULTIMO_ERRO: Cell<u32> = const { Cell::new(0) };
}

extern "win64" fn get_last_error() -> u32 {
    ULTIMO_ERRO.get()
}

extern "win64" fn set_last_error(erro: u32) {
    ULTIMO_ERRO.set(erro);
}

/// Anota o erro e devolve o valor que indica falha.
fn falhar<T>(erro: u32, valor: T) -> T {
    set_last_error(erro);
    valor
}

macro_rules! funcoes {
    ($($nome:literal => $funcao:path,)*) => {
        /// Endereço da função com este nome, se já existir.
        pub fn procurar(nome: &[u8]) -> Option<usize> {
            $(if nome == $nome { return Some($funcao as *const () as usize); })*
            None
        }
    };
}

macro_rules! pendentes {
    ($($nome:literal)*) => {
        /// Funções conhecidas que ainda não existem. O programa carrega; se chamar uma, para com
        /// uma mensagem. `GetProcAddress` não as mostra, para o programa poder usar alternativas.
        pub fn procurar_pendente(nome: &[u8]) -> Option<usize> {
            $(if nome == $nome.as_bytes() {
                extern "win64" fn faltou() -> ! {
                    eprintln!("basculante: o programa chamou {}, que ainda não existe", $nome);
                    std::process::exit(127)
                }
                return Some(faltou as *const () as usize);
            })*
            None
        }
    };
}

funcoes! {
    b"CloseHandle" => canais::close_handle,
    b"DecodePointer" => processo::encode_pointer,
    b"DeleteCriticalSection" => sincronia::delete_critical_section,
    b"EncodePointer" => processo::encode_pointer,
    b"EnterCriticalSection" => sincronia::enter_critical_section,
    b"ExitProcess" => processo::exit_process,
    b"FlsAlloc" => por_thread::fls_alloc,
    b"FlsFree" => por_thread::fls_free,
    b"FlsGetValue" => por_thread::fls_get_value,
    b"FlsSetValue" => por_thread::fls_set_value,
    b"FreeEnvironmentStringsW" => processo::free_environment_strings,
    b"FreeLibrary" => processo::free_library,
    b"GetACP" => texto::get_acp,
    b"GetCPInfo" => texto::get_cp_info,
    b"GetCommandLineA" => processo::get_command_line_a,
    b"GetCommandLineW" => processo::get_command_line_w,
    b"GetConsoleMode" => canais::get_console_mode,
    b"GetConsoleOutputCP" => texto::get_acp,
    b"GetCurrentProcess" => processo::get_current_process,
    b"GetCurrentProcessId" => processo::get_current_process_id,
    b"GetCurrentThreadId" => processo::get_current_thread_id,
    b"GetEnvironmentStringsW" => processo::get_environment_strings,
    b"GetFileType" => canais::get_file_type,
    b"GetLastError" => get_last_error,
    b"GetModuleFileNameW" => processo::get_module_file_name,
    b"GetModuleHandleExW" => processo::get_module_handle_ex,
    b"GetModuleHandleW" => processo::get_module_handle,
    b"GetOEMCP" => texto::get_acp,
    b"GetProcAddress" => processo::get_proc_address,
    b"GetProcessHeap" => heap::get_process_heap,
    b"GetStartupInfoW" => processo::get_startup_info,
    b"GetStdHandle" => canais::get_std_handle,
    b"GetSystemTimeAsFileTime" => processo::get_system_time_as_file_time,
    b"HeapAlloc" => heap::heap_alloc,
    b"HeapFree" => heap::heap_free,
    b"HeapReAlloc" => heap::heap_realloc,
    b"HeapSize" => heap::heap_size,
    b"InitializeCriticalSection" => sincronia::initialize_critical_section,
    b"InitializeCriticalSectionAndSpinCount" => sincronia::initialize_critical_section,
    b"InitializeCriticalSectionEx" => sincronia::initialize_critical_section,
    b"InitializeSListHead" => sincronia::initialize_slist_head,
    b"IsDebuggerPresent" => processo::is_debugger_present,
    b"IsProcessorFeaturePresent" => processo::is_processor_feature_present,
    b"IsValidCodePage" => texto::is_valid_code_page,
    b"LeaveCriticalSection" => sincronia::leave_critical_section,
    b"LoadLibraryExW" => processo::load_library_ex,
    b"MultiByteToWideChar" => texto::multi_byte_to_wide_char,
    b"QueryPerformanceCounter" => processo::query_performance_counter,
    b"QueryPerformanceFrequency" => processo::query_performance_frequency,
    b"SetLastError" => set_last_error,
    b"SetUnhandledExceptionFilter" => processo::set_unhandled_exception_filter,
    b"TerminateProcess" => processo::terminate_process,
    b"TlsAlloc" => por_thread::tls_alloc,
    b"TlsFree" => por_thread::tls_free,
    b"TlsGetValue" => por_thread::tls_get_value,
    b"TlsSetValue" => por_thread::tls_set_value,
    b"VirtualProtect" => memoria::virtual_protect,
    b"WideCharToMultiByte" => texto::wide_char_to_multi_byte,
    b"WriteFile" => canais::write_file,
}

pendentes! {
    "CompareStringW" "CreateFileW" "EnumSystemLocalesW" "FindClose" "FindFirstFileExW" "FindNextFileW"
    "FlushFileBuffers" "GetDateFormatW" "GetFileSizeEx" "GetLocaleInfoW" "GetStringTypeW" "GetTimeFormatW"
    "GetTimeZoneInformation" "GetUserDefaultLCID" "IsValidLocale" "LCMapStringW" "RaiseException" "ReadConsoleW"
    "ReadFile" "RtlCaptureContext" "RtlLookupFunctionEntry" "RtlPcToFileHeader" "RtlUnwind" "RtlUnwindEx"
    "RtlVirtualUnwind" "SetEnvironmentVariableW" "SetFilePointerEx" "SetStdHandle"
    "UnhandledExceptionFilter" "WriteConsoleW"
}
