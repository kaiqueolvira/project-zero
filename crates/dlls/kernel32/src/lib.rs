//! Nossa implementação de `kernel32`, pelo comportamento documentado e observado.
//! Requisitos em `specs/N01/SPEC.md` (R8 a R24), `specs/N02` a `specs/N04`, `specs/A01` a
//! `specs/A04` e `specs/A08`.
//!
//! As funções recebem ponteiros do programa. Como no Windows, ponteiro inválido derruba o processo.
#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

mod ambiente;
mod arquivos;
mod blocos;
mod busca;
mod caminhos;
mod canais;
mod computador;
mod console;
mod copia;
mod criacao;
mod desenrolar;
mod excecoes;
mod fusos;
mod globais;
mod heap;
mod idiomas;
mod imagem;
mod letras;
mod linguas;
mod lugares;
mod mapas;
mod memoria;
mod modulos;
mod moldes;
mod objetos;
mod ordem;
mod por_thread;
mod processo;
mod recursos;
mod registro;
mod sincronia;
mod teclado;
mod tela;
mod tempo;
mod texto;
mod thread;
mod vidro;
mod vizinhos;

pub use criacao::{receber, Recebido};
pub use modulos::Erro;
pub use processo::{executar, Programa};

use thread::Tls;

use std::cell::Cell;

const VERDADEIRO: i32 = 1;
const FALSO: i32 = 0;

const ERRO_FUNCAO_INVALIDA: u32 = 1;
const ERRO_ARQUIVO_NAO_ACHADO: u32 = 2;
const ERRO_CAMINHO_NAO_ACHADO: u32 = 3;
const ERRO_NEGADO: u32 = 5;
const ERRO_HANDLE_INVALIDO: u32 = 6;
const ERRO_SEM_MEMORIA: u32 = 8;
const ERRO_OUTRO_VOLUME: u32 = 17;
const ERRO_ACABARAM_OS_ARQUIVOS: u32 = 18;
const ERRO_TAMANHO_ERRADO: u32 = 24;
const ERRO_FALHA_GERAL: u32 = 31;
const ERRO_PARTILHA: u32 = 32;
const ERRO_PEDIDO_SEM_SUPORTE: u32 = 50;
const ERRO_REDE_NAO_ACHADA: u32 = 53;
const ERRO_ARQUIVO_EXISTE: u32 = 80;
const ERRO_PARAMETRO_INVALIDO: u32 = 87;
const ERRO_CANAL_ACABOU: u32 = 109;
const ERRO_DISCO_CHEIO: u32 = 112;
const ERRO_BUFFER_PEQUENO: u32 = 122;
const ERRO_NOME_INVALIDO: u32 = 123;
const ERRO_MODULO_NAO_ACHADO: u32 = 126;
const ERRO_FUNCAO_NAO_ACHADA: u32 = 127;
const ERRO_SEM_SUPORTE: u32 = 120;
const ERRO_POSICAO_NEGATIVA: u32 = 131;
const ERRO_PASTA_NAO_VAZIA: u32 = 145;
const ERRO_CAMINHO_RUIM: u32 = 161;
const ERRO_OCUPADO: u32 = 170;
const ERRO_ORDINAL_INVALIDO: u32 = 182;
const ERRO_JA_EXISTE: u32 = 183;
const ERRO_NAO_E_PROGRAMA: u32 = 193;
const ERRO_VARIAVEL_NAO_ACHADA: u32 = 203;
const ERRO_NOME_LONGO: u32 = 206;
const ERRO_PROGRAMA_DE_OUTRO_TIPO: u32 = 216;
const ERRO_CANAL_FECHANDO: u32 = 232;
const ERRO_PASTA_INVALIDA: u32 = 267;
const ERRO_NAO_E_O_DONO: u32 = 288;
const ERRO_SEMAFORO_CHEIO: u32 = 298;
const ERRO_COPIA_PARCIAL: u32 = 299;
const ERRO_ENDERECO_INVALIDO: u32 = 487;
const ERRO_ACESSO_A_MEMORIA: u32 = 998;
const ERRO_OPCOES_INVALIDAS: u32 = 1004;
const ERRO_ARQUIVO_VAZIO: u32 = 1006;
const ERRO_TEXTO_INVALIDO: u32 = 1113;
const ERRO_ENTRADA_FALHOU: u32 = 1114;
const ERRO_MAL_ALINHADO: u32 = 1132;
const ERRO_ARQUIVO_MAPEADO: u32 = 1224;
const ERRO_SEM_PRIVILEGIO: u32 = 1314;
const ERRO_SEM_RECURSOS: u32 = 1450;
const ERRO_SEM_LIMITE: u32 = 1455;
const ERRO_PRAZO_ACABOU: u32 = 1460;
const ERRO_PEDIDO_INVALIDO: u32 = 15700;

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

/// Transforma o resultado em verdadeiro ou falso, anotando o erro.
fn verdade(r: Result<(), u32>) -> i32 {
    match r {
        Ok(()) => VERDADEIRO,
        Err(e) => falhar(e, FALSO),
    }
}

/// `SECURITY_ATTRIBUTES`. Só a herança é usada: o hospedeiro cuida das permissões.
#[repr(C)]
pub struct Seguranca {
    tamanho: u32,
    descritor: usize,
    herda: i32,
}

/// Se o handle a criar pode passar para outros processos.
///
/// # Safety
/// `s` precisa ser nulo ou apontar para a estrutura.
unsafe fn herdavel(s: *const Seguranca) -> bool {
    // SAFETY: garantido por quem chama.
    unsafe { s.as_ref() }.is_some_and(|s| s.herda != 0)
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
    b"AcquireSRWLockExclusive" => sincronia::acquire_srw_lock_exclusive,
    b"AcquireSRWLockShared" => sincronia::acquire_srw_lock_shared,
    b"AddDllDirectory" => modulos::add_dll_directory,
    b"AddVectoredContinueHandler" => excecoes::add_vectored_continue_handler,
    b"AddVectoredExceptionHandler" => excecoes::add_vectored_exception_handler,
    b"AllocConsole" => console::alloc_console,
    b"AttachConsole" => console::attach_console,
    b"CancelWaitableTimer" => objetos::cancel_waitable_timer,
    b"CloseHandle" => canais::close_handle,
    b"CompareFileTime" => tempo::compare_file_time,
    b"CompareStringA" => ordem::compare_string_a,
    b"CompareStringEx" => ordem::compare_string_ex,
    b"CompareStringOrdinal" => ordem::compare_string_ordinal,
    b"CompareStringW" => ordem::compare_string_w,
    b"ConvertDefaultLocale" => idiomas::convert_default_locale,
    b"CopyFileA" => copia::copy_file_a,
    b"CopyFileExA" => copia::copy_file_ex_a,
    b"CopyFileExW" => copia::copy_file_ex_w,
    b"CopyFileW" => copia::copy_file_w,
    b"CreateConsoleScreenBuffer" => console::create_screen_buffer,
    b"CreateDirectoryW" => arquivos::create_directory,
    b"CreateEventA" => objetos::create_event_a,
    b"CreateEventExA" => objetos::create_event_ex_a,
    b"CreateEventExW" => objetos::create_event_ex_w,
    b"CreateEventW" => objetos::create_event_w,
    b"CreateFileMappingA" => mapas::create_file_mapping_a,
    b"CreateFileMappingW" => mapas::create_file_mapping_w,
    b"CreateFileW" => arquivos::create_file,
    b"CreateMutexA" => objetos::create_mutex_a,
    b"CreateMutexExA" => objetos::create_mutex_ex_a,
    b"CreateMutexExW" => objetos::create_mutex_ex_w,
    b"CreateMutexW" => objetos::create_mutex_w,
    b"CreatePipe" => canais::create_pipe,
    b"CreateProcessA" => criacao::create_process_a,
    b"CreateProcessW" => criacao::create_process_w,
    b"CreateSemaphoreA" => objetos::create_semaphore_a,
    b"CreateSemaphoreExA" => objetos::create_semaphore_ex_a,
    b"CreateSemaphoreExW" => objetos::create_semaphore_ex_w,
    b"CreateSemaphoreW" => objetos::create_semaphore_w,
    b"CreateThread" => thread::create_thread,
    b"CreateWaitableTimerA" => objetos::create_waitable_timer_a,
    b"CreateWaitableTimerExA" => objetos::create_waitable_timer_ex_a,
    b"CreateWaitableTimerExW" => objetos::create_waitable_timer_ex_w,
    b"CreateWaitableTimerW" => objetos::create_waitable_timer_w,
    b"DecodePointer" => processo::encode_pointer,
    b"DeleteCriticalSection" => sincronia::delete_critical_section,
    b"DeleteFileW" => arquivos::delete_file,
    b"DeleteProcThreadAttributeList" => criacao::delete_attribute_list,
    b"DeleteSynchronizationBarrier" => sincronia::delete_barrier,
    b"DisableThreadLibraryCalls" => modulos::disable_thread_library_calls,
    b"DosDateTimeToFileTime" => tempo::dos_date_time_to_file_time,
    b"DuplicateHandle" => canais::duplicate_handle,
    b"EncodePointer" => processo::encode_pointer,
    b"EnterCriticalSection" => sincronia::enter_critical_section,
    b"EnterSynchronizationBarrier" => sincronia::enter_barrier,
    b"EnumCalendarInfoA" => moldes::enum_calendar_info_a,
    b"EnumCalendarInfoExA" => moldes::enum_calendar_info_ex_a,
    b"EnumCalendarInfoExEx" => moldes::enum_calendar_info_ex_ex,
    b"EnumCalendarInfoExW" => moldes::enum_calendar_info_ex_w,
    b"EnumCalendarInfoW" => moldes::enum_calendar_info_w,
    b"EnumDateFormatsA" => moldes::enum_date_formats_a,
    b"EnumDateFormatsExA" => moldes::enum_date_formats_ex_a,
    b"EnumDateFormatsExEx" => moldes::enum_date_formats_ex_ex,
    b"EnumDateFormatsExW" => moldes::enum_date_formats_ex_w,
    b"EnumDateFormatsW" => moldes::enum_date_formats_w,
    b"EnumResourceLanguagesA" => recursos::enum_resource_languages_a,
    b"EnumResourceLanguagesExA" => recursos::enum_resource_languages_ex_a,
    b"EnumResourceLanguagesExW" => recursos::enum_resource_languages_ex_w,
    b"EnumResourceLanguagesW" => recursos::enum_resource_languages_w,
    b"EnumResourceNamesA" => recursos::enum_resource_names_a,
    b"EnumResourceNamesExA" => recursos::enum_resource_names_ex_a,
    b"EnumResourceNamesExW" => recursos::enum_resource_names_ex_w,
    b"EnumResourceNamesW" => recursos::enum_resource_names_w,
    b"EnumResourceTypesA" => recursos::enum_resource_types_a,
    b"EnumResourceTypesExA" => recursos::enum_resource_types_ex_a,
    b"EnumResourceTypesExW" => recursos::enum_resource_types_ex_w,
    b"EnumResourceTypesW" => recursos::enum_resource_types_w,
    b"EnumSystemGeoID" => lugares::enum_system_geo_id,
    b"EnumSystemGeoNames" => lugares::enum_system_geo_names,
    b"EnumSystemLocalesA" => idiomas::enum_system_locales_a,
    b"EnumSystemLocalesEx" => idiomas::enum_system_locales_ex,
    b"EnumSystemLocalesW" => idiomas::enum_system_locales_w,
    b"EnumTimeFormatsA" => moldes::enum_time_formats_a,
    b"EnumTimeFormatsEx" => moldes::enum_time_formats_ex,
    b"EnumTimeFormatsW" => moldes::enum_time_formats_w,
    b"EnumUILanguagesA" => linguas::enum_ui_languages_a,
    b"EnumUILanguagesW" => linguas::enum_ui_languages_w,
    b"ExitProcess" => processo::exit_process,
    b"ExitThread" => thread::exit_thread,
    b"ExpandEnvironmentStringsW" => ambiente::expand_environment_strings,
    b"FileTimeToDosDateTime" => tempo::file_time_to_dos_date_time,
    b"FileTimeToLocalFileTime" => tempo::file_time_to_local_file_time,
    b"FileTimeToSystemTime" => tempo::file_time_to_system_time,
    b"FillConsoleOutputAttribute" => console::fill_output_attribute,
    b"FillConsoleOutputCharacterA" => console::fill_output_character_a,
    b"FillConsoleOutputCharacterW" => console::fill_output_character_w,
    b"FindClose" => busca::find_close,
    b"FindFirstFileExW" => busca::find_first_file_ex,
    b"FindFirstFileW" => busca::find_first_file,
    b"FindNLSString" => ordem::find_nls_string,
    b"FindNLSStringEx" => ordem::find_nls_string_ex,
    b"FindNextFileW" => busca::find_next_file,
    b"FindResourceA" => recursos::find_resource_a,
    b"FindResourceExA" => recursos::find_resource_ex_a,
    b"FindResourceExW" => recursos::find_resource_ex_w,
    b"FindResourceW" => recursos::find_resource_w,
    b"FindStringOrdinal" => ordem::find_string_ordinal,
    b"FlsAlloc" => por_thread::fls_alloc,
    b"FlsFree" => por_thread::fls_free,
    b"FlsGetValue" => por_thread::fls_get_value,
    b"FlsSetValue" => por_thread::fls_set_value,
    b"FlushConsoleInputBuffer" => console::flush_input_buffer,
    b"FlushFileBuffers" => canais::flush_file_buffers,
    b"FlushInstructionCache" => memoria::flush_instruction_cache,
    b"FlushViewOfFile" => mapas::flush_view_of_file,
    b"FoldStringW" => letras::fold_string_w,
    b"FreeConsole" => console::free_console,
    b"FreeEnvironmentStringsW" => ambiente::free_environment_strings,
    b"FreeLibrary" => modulos::free_library,
    b"FreeLibraryAndExitThread" => modulos::free_library_and_exit_thread,
    b"FreeResource" => recursos::free_resource,
    b"GenerateConsoleCtrlEvent" => console::generate_ctrl_event,
    b"GetACP" => texto::get_acp,
    b"GetCPInfo" => texto::get_cp_info,
    b"GetCPInfoExW" => texto::get_cp_info_ex,
    b"IsDBCSLeadByte" => texto::is_dbcs_lead_byte,
    b"IsDBCSLeadByteEx" => texto::is_dbcs_lead_byte_ex,
    b"GetCalendarInfoA" => moldes::get_calendar_info_a,
    b"GetCalendarInfoEx" => moldes::get_calendar_info_ex,
    b"GetCalendarInfoW" => moldes::get_calendar_info_w,
    b"GetCommandLineA" => processo::get_command_line_a,
    b"GetCommandLineW" => processo::get_command_line_w,
    b"GetComputerNameA" => computador::get_computer_name_a,
    b"GetComputerNameExA" => computador::get_computer_name_ex_a,
    b"GetComputerNameExW" => computador::get_computer_name_ex_w,
    b"GetComputerNameW" => computador::get_computer_name_w,
    b"GetConsoleCP" => console::get_console_cp,
    b"GetConsoleCursorInfo" => console::get_cursor_info,
    b"GetConsoleMode" => console::get_console_mode,
    b"GetConsoleOutputCP" => console::get_console_output_cp,
    b"GetConsoleProcessList" => console::get_process_list,
    b"GetConsoleScreenBufferInfo" => console::get_screen_buffer_info,
    b"GetConsoleTitleA" => console::get_title_a,
    b"GetConsoleTitleW" => console::get_title_w,
    b"GetConsoleWindow" => console::get_window,
    b"GetCurrencyFormatA" => moldes::get_currency_format_a,
    b"GetCurrencyFormatEx" => moldes::get_currency_format_ex,
    b"GetCurrencyFormatW" => moldes::get_currency_format_w,
    b"GetCurrentDirectoryW" => caminhos::get_current_directory,
    b"GetCurrentProcess" => processo::get_current_process,
    b"GetCurrentProcessId" => processo::get_current_process_id,
    b"GetCurrentThread" => thread::get_current_thread,
    b"GetCurrentThreadId" => processo::get_current_thread_id,
    b"GetDateFormatA" => moldes::get_date_format_a,
    b"GetDateFormatEx" => moldes::get_date_format_ex,
    b"GetDateFormatW" => moldes::get_date_format_w,
    b"GetDllDirectoryW" => modulos::get_dll_directory,
    b"GetDurationFormat" => moldes::get_duration_format,
    b"GetDurationFormatEx" => moldes::get_duration_format_ex,
    b"GetDynamicTimeZoneInformation" => tempo::get_dynamic_time_zone_information,
    b"GetEnvironmentStringsW" => ambiente::get_environment_strings,
    b"GetEnvironmentVariableA" => ambiente::get_environment_variable_a,
    b"GetEnvironmentVariableW" => ambiente::get_environment_variable_w,
    b"GetExitCodeProcess" => criacao::get_exit_code_process,
    b"GetExitCodeThread" => thread::get_exit_code_thread,
    b"GetFileAttributesExW" => arquivos::get_file_attributes_ex,
    b"GetFileAttributesW" => arquivos::get_file_attributes,
    b"GetFileInformationByHandle" => canais::get_file_information,
    b"GetFileSize" => canais::get_file_size,
    b"GetFileSizeEx" => canais::get_file_size_ex,
    b"GetFileTime" => canais::get_file_time,
    b"GetFileType" => canais::get_file_type,
    b"GetFullPathNameW" => caminhos::get_full_path_name,
    b"GetGeoInfoA" => lugares::get_geo_info_a,
    b"GetGeoInfoEx" => lugares::get_geo_info_ex,
    b"GetGeoInfoW" => lugares::get_geo_info_w,
    b"GetHandleInformation" => canais::get_handle_information,
    b"GetLargePageMinimum" => vizinhos::get_large_page_minimum,
    b"GetLargestConsoleWindowSize" => console::get_largest_window_size,
    b"GetLastError" => get_last_error,
    b"GetLocalTime" => tempo::get_local_time,
    b"GetLocaleInfoA" => idiomas::get_locale_info_a,
    b"GetLocaleInfoEx" => idiomas::get_locale_info_ex,
    b"GetLocaleInfoW" => idiomas::get_locale_info_w,
    b"GetLogicalDrives" => caminhos::get_logical_drives,
    b"GetModuleFileNameA" => modulos::get_module_file_name_a,
    b"GetLongPathNameA" => caminhos::get_long_path_name_a,
    b"GetLongPathNameW" => caminhos::get_long_path_name_w,
    b"GetModuleFileNameW" => modulos::get_module_file_name_w,
    b"GetModuleHandleA" => modulos::get_module_handle_a,
    b"GetModuleHandleExA" => modulos::get_module_handle_ex_a,
    b"GetModuleHandleExW" => modulos::get_module_handle_ex_w,
    b"GetModuleHandleW" => modulos::get_module_handle_w,
    b"GetNLSVersion" => ordem::get_nls_version,
    b"GetNLSVersionEx" => ordem::get_nls_version_ex,
    b"GetNativeSystemInfo" => memoria::get_system_info,
    b"GetNumberFormatA" => moldes::get_number_format_a,
    b"GetNumberFormatEx" => moldes::get_number_format_ex,
    b"GetNumberFormatW" => moldes::get_number_format_w,
    b"GetNumberOfConsoleInputEvents" => console::get_number_of_input_events,
    b"GetNumberOfConsoleMouseButtons" => console::get_number_of_mouse_buttons,
    b"GetOEMCP" => texto::get_acp,
    b"GetPhysicallyInstalledSystemMemory" => vizinhos::get_physically_installed_memory,
    b"GetProcAddress" => modulos::get_proc_address,
    b"GetProcessHeap" => heap::get_process_heap,
    b"GetProcessHeaps" => heap::get_process_heaps,
    b"GetProcessId" => criacao::get_process_id,
    b"GetProcessPreferredUILanguages" => linguas::get_process_preferred_ui_languages,
    b"GetProcessTimes" => tempo::get_process_times,
    b"GetStartupInfoW" => criacao::get_startup_info,
    b"GetStdHandle" => canais::get_std_handle,
    b"GetStringTypeExW" => letras::get_string_type_ex_w,
    b"GetStringTypeW" => letras::get_string_type_w,
    b"GetSystemDefaultLCID" => idiomas::get_default_lcid,
    b"GetSystemDefaultLangID" => idiomas::get_default_langid,
    b"GetSystemDefaultLocaleName" => idiomas::get_system_default_locale_name,
    b"GetSystemDefaultUILanguage" => idiomas::get_default_ui_language,
    b"GetSystemInfo" => memoria::get_system_info,
    b"GetSystemPreferredUILanguages" => linguas::get_system_preferred_ui_languages,
    b"GetSystemTime" => tempo::get_system_time,
    b"GetSystemTimeAdjustment" => tempo::get_system_time_adjustment,
    b"GetSystemTimeAsFileTime" => tempo::get_system_time_as_file_time,
    b"GetSystemTimePreciseAsFileTime" => tempo::get_system_time_as_file_time,
    b"GetSystemTimes" => tempo::get_system_times,
    b"GetTempPathW" => caminhos::get_temp_path,
    b"GetThreadId" => thread::get_thread_id,
    b"GetThreadLocale" => idiomas::get_thread_locale,
    b"GetThreadPreferredUILanguages" => linguas::get_thread_preferred_ui_languages,
    b"GetThreadPriority" => thread::get_thread_priority,
    b"GetThreadTimes" => tempo::get_thread_times,
    b"GetThreadUILanguage" => linguas::get_thread_ui_language,
    b"GetTickCount" => tempo::get_tick_count,
    b"GetTickCount64" => tempo::get_tick_count64,
    b"GetTimeFormatA" => moldes::get_time_format_a,
    b"GetTimeFormatEx" => moldes::get_time_format_ex,
    b"GetTimeFormatW" => moldes::get_time_format_w,
    b"GetTimeZoneInformation" => tempo::get_time_zone_information,
    b"GetTimeZoneInformationForYear" => tempo::get_time_zone_information_for_year,
    b"GetUILanguageInfo" => linguas::get_ui_language_info,
    b"GetUserDefaultGeoName" => lugares::get_user_default_geo_name,
    b"GetUserDefaultLCID" => idiomas::get_default_lcid,
    b"GetUserDefaultLangID" => idiomas::get_default_langid,
    b"GetUserDefaultLocaleName" => idiomas::get_user_default_locale_name,
    b"GetUserDefaultUILanguage" => idiomas::get_default_ui_language,
    b"GetUserGeoID" => lugares::get_user_geo_id,
    b"GetUserPreferredUILanguages" => linguas::get_user_preferred_ui_languages,
    b"GetVolumeInformationW" => caminhos::get_volume_information,
    b"GlobalAlloc" => globais::global_alloc,
    b"GlobalFlags" => globais::global_flags,
    b"GlobalFree" => globais::global_free,
    b"GlobalHandle" => globais::global_handle,
    b"GlobalLock" => globais::global_lock,
    b"GlobalMemoryStatusEx" => vizinhos::global_memory_status_ex,
    b"GlobalReAlloc" => globais::global_realloc,
    b"GlobalSize" => globais::global_size,
    b"GlobalUnlock" => globais::global_unlock,
    b"HeapAlloc" => heap::heap_alloc,
    b"HeapCompact" => heap::heap_compact,
    b"HeapCreate" => heap::heap_create,
    b"HeapDestroy" => heap::heap_destroy,
    b"HeapFree" => heap::heap_free,
    b"HeapLock" => heap::heap_lock,
    b"HeapQueryInformation" => heap::heap_query_information,
    b"HeapReAlloc" => heap::heap_realloc,
    b"HeapSetInformation" => heap::heap_set_information,
    b"HeapSize" => heap::heap_size,
    b"HeapUnlock" => heap::heap_unlock,
    b"HeapValidate" => heap::heap_validate,
    b"HeapWalk" => heap::heap_walk,
    b"InitOnceBeginInitialize" => sincronia::init_once_begin_initialize,
    b"InitOnceComplete" => sincronia::init_once_complete,
    b"InitOnceExecuteOnce" => sincronia::init_once_execute_once,
    b"InitOnceInitialize" => sincronia::initialize_srw_lock,
    b"InitializeConditionVariable" => sincronia::initialize_srw_lock,
    b"InitializeCriticalSection" => sincronia::initialize_critical_section,
    b"InitializeCriticalSectionAndSpinCount" => sincronia::initialize_critical_section_and_spin_count,
    b"InitializeCriticalSectionEx" => sincronia::initialize_critical_section_ex,
    b"InitializeProcThreadAttributeList" => criacao::initialize_attribute_list,
    b"InitializeSListHead" => sincronia::initialize_slist_head,
    b"InitializeSRWLock" => sincronia::initialize_srw_lock,
    b"InitializeSynchronizationBarrier" => sincronia::initialize_barrier,
    b"InterlockedFlushSList" => sincronia::flush_slist,
    b"InterlockedPopEntrySList" => sincronia::pop_entry_slist,
    b"InterlockedPushEntrySList" => sincronia::push_entry_slist,
    b"InterlockedPushListSListEx" => sincronia::push_list_slist,
    b"IsBadCodePtr" => vizinhos::is_bad_code_ptr,
    b"IsBadHugeReadPtr" => vizinhos::is_bad_read_ptr,
    b"IsBadHugeWritePtr" => vizinhos::is_bad_write_ptr,
    b"IsBadReadPtr" => vizinhos::is_bad_read_ptr,
    b"IsBadStringPtrA" => vizinhos::is_bad_string_ptr_a,
    b"IsBadStringPtrW" => vizinhos::is_bad_string_ptr_w,
    b"IsBadWritePtr" => vizinhos::is_bad_write_ptr,
    b"IsDebuggerPresent" => processo::is_debugger_present,
    b"IsNLSDefinedString" => ordem::is_nls_defined_string,
    b"IsProcessorFeaturePresent" => processo::is_processor_feature_present,
    b"IsValidCodePage" => texto::is_valid_code_page,
    b"IsValidLocale" => idiomas::is_valid_locale,
    b"IsValidLocaleName" => idiomas::is_valid_locale_name,
    b"IsValidNLSVersion" => ordem::is_valid_nls_version,
    b"K32EnumProcessModules" => modulos::enum_process_modules,
    b"K32EnumProcessModulesEx" => modulos::enum_process_modules_ex,
    b"K32GetModuleBaseNameA" => modulos::get_module_base_name_a,
    b"K32GetModuleBaseNameW" => modulos::get_module_base_name_w,
    b"K32GetModuleFileNameExA" => modulos::get_module_file_name_ex_a,
    b"K32GetModuleFileNameExW" => modulos::get_module_file_name_ex_w,
    b"K32GetModuleInformation" => modulos::get_module_information,
    b"LCIDToLocaleName" => idiomas::lcid_to_locale_name,
    b"LCMapStringEx" => letras::lc_map_string_ex,
    b"LCMapStringW" => letras::lc_map_string_w,
    b"LeaveCriticalSection" => sincronia::leave_critical_section,
    b"LoadLibraryA" => modulos::load_library_a,
    b"LoadLibraryExA" => modulos::load_library_ex_a,
    b"LoadLibraryExW" => modulos::load_library_ex_w,
    b"LoadLibraryW" => modulos::load_library_w,
    b"LoadResource" => recursos::load_resource,
    b"LocalAlloc" => globais::local_alloc,
    b"LocalFileTimeToFileTime" => tempo::local_file_time_to_file_time,
    b"LocalFlags" => globais::local_flags,
    b"LocalFree" => globais::global_free,
    b"LocalHandle" => globais::local_handle,
    b"LocalLock" => globais::global_lock,
    b"LocalReAlloc" => globais::local_realloc,
    b"LocalSize" => globais::global_size,
    b"LocalUnlock" => globais::local_unlock,
    b"LocaleNameToLCID" => idiomas::locale_name_to_lcid,
    b"LockResource" => recursos::lock_resource,
    b"MapViewOfFile" => mapas::map_view_of_file,
    b"MapViewOfFileEx" => mapas::map_view_of_file_ex,
    b"MoveFileExW" => arquivos::move_file_ex,
    b"MoveFileW" => arquivos::move_file,
    b"MultiByteToWideChar" => texto::multi_byte_to_wide_char,
    b"OpenEventA" => objetos::open_event_a,
    b"OpenEventW" => objetos::open_event_w,
    b"OpenFileMappingA" => mapas::open_file_mapping_a,
    b"OpenFileMappingW" => mapas::open_file_mapping_w,
    b"OpenMutexA" => objetos::open_mutex_a,
    b"OpenMutexW" => objetos::open_mutex_w,
    b"OpenProcess" => criacao::open_process,
    b"OpenSemaphoreA" => objetos::open_semaphore_a,
    b"OpenSemaphoreW" => objetos::open_semaphore_w,
    b"OpenThread" => thread::open_thread,
    b"OpenWaitableTimerA" => objetos::open_waitable_timer_a,
    b"OpenWaitableTimerW" => objetos::open_waitable_timer_w,
    b"PeekConsoleInputA" => console::peek_input_a,
    b"PeekConsoleInputW" => console::peek_input_w,
    b"PeekNamedPipe" => canais::peek_named_pipe,
    b"PulseEvent" => objetos::pulse_event,
    b"QueryDepthSList" => sincronia::query_depth_slist,
    b"QueryPerformanceCounter" => tempo::query_performance_counter,
    b"QueryPerformanceFrequency" => tempo::query_performance_frequency,
    b"QueryProcessCycleTime" => tempo::query_process_cycle_time,
    b"QueryThreadCycleTime" => tempo::query_thread_cycle_time,
    b"QueryUnbiasedInterruptTime" => tempo::query_unbiased_interrupt_time,
    b"QueueUserAPC" => objetos::queue_user_apc,
    b"RaiseException" => excecoes::raise_exception,
    b"ReadConsoleA" => console::read_console_a,
    b"ReadConsoleInputA" => console::read_input_a,
    b"ReadConsoleInputW" => console::read_input_w,
    b"ReadConsoleOutputA" => console::read_output_a,
    b"ReadConsoleOutputAttribute" => console::read_output_attribute,
    b"ReadConsoleOutputCharacterA" => console::read_output_character_a,
    b"ReadConsoleOutputCharacterW" => console::read_output_character_w,
    b"ReadConsoleOutputW" => console::read_output_w,
    b"ReadConsoleW" => console::read_console_w,
    b"ReadFile" => canais::read_file,
    b"ReadProcessMemory" => vizinhos::read_process_memory,
    b"RegCloseKey" => registro::reg_close_key,
    b"RegCopyTreeW" => registro::reg_copy_tree_w,
    b"RegCreateKeyExA" => registro::curtas::reg_create_key_ex_a,
    b"RegCreateKeyExW" => registro::reg_create_key_ex_w,
    b"RegDeleteKeyExA" => registro::curtas::reg_delete_key_ex_a,
    b"RegDeleteKeyExW" => registro::reg_delete_key_ex_w,
    b"RegDeleteTreeA" => registro::curtas::reg_delete_tree_a,
    b"RegDeleteTreeW" => registro::reg_delete_tree_w,
    b"RegDeleteValueA" => registro::curtas::reg_delete_value_a,
    b"RegDeleteValueW" => registro::reg_delete_value_w,
    b"RegEnumKeyExA" => registro::curtas::reg_enum_key_ex_a,
    b"RegEnumKeyExW" => registro::reg_enum_key_ex_w,
    b"RegEnumValueA" => registro::curtas::reg_enum_value_a,
    b"RegEnumValueW" => registro::reg_enum_value_w,
    b"RegFlushKey" => registro::reg_flush_key,
    b"RegGetValueA" => registro::curtas::reg_get_value_a,
    b"RegGetValueW" => registro::reg_get_value_w,
    b"RegNotifyChangeKeyValue" => registro::reg_notify_change_key_value,
    b"RegOpenCurrentUser" => registro::reg_open_current_user,
    b"RegOpenKeyExA" => registro::curtas::reg_open_key_ex_a,
    b"RegOpenKeyExW" => registro::reg_open_key_ex_w,
    b"RegQueryInfoKeyA" => registro::curtas::reg_query_info_key_a,
    b"RegQueryInfoKeyW" => registro::reg_query_info_key_w,
    b"RegQueryValueExA" => registro::curtas::reg_query_value_ex_a,
    b"RegQueryValueExW" => registro::reg_query_value_ex_w,
    b"RegSetValueExA" => registro::curtas::reg_set_value_ex_a,
    b"RegSetValueExW" => registro::reg_set_value_ex_w,
    b"ReleaseMutex" => objetos::release_mutex,
    b"ReleaseSRWLockExclusive" => sincronia::release_srw_lock_exclusive,
    b"ReleaseSRWLockShared" => sincronia::release_srw_lock_shared,
    b"ReleaseSemaphore" => objetos::release_semaphore,
    b"RemoveDirectoryW" => arquivos::remove_directory,
    b"RemoveDllDirectory" => modulos::remove_dll_directory,
    b"RemoveVectoredContinueHandler" => excecoes::remove_vectored_continue_handler,
    b"RemoveVectoredExceptionHandler" => excecoes::remove_vectored_exception_handler,
    b"ResetEvent" => objetos::reset_event,
    b"ResolveLocaleName" => idiomas::resolve_locale_name,
    b"ResumeThread" => thread::resume_thread,
    b"RtlCaptureContext" => excecoes::capture_context,
    b"RtlLookupFunctionEntry" => excecoes::lookup_function_entry,
    b"RtlPcToFileHeader" => excecoes::pc_to_file_header,
    b"RtlRestoreContext" => excecoes::restore_context,
    b"RtlUnwind" => excecoes::rtl_unwind,
    b"RtlUnwindEx" => excecoes::rtl_unwind_ex,
    b"RtlVirtualUnwind" => excecoes::virtual_unwind,
    b"ScrollConsoleScreenBufferA" => console::scroll_screen_buffer_a,
    b"ScrollConsoleScreenBufferW" => console::scroll_screen_buffer_w,
    b"SetConsoleActiveScreenBuffer" => console::set_active_screen_buffer,
    b"SetConsoleCP" => console::set_console_cp,
    b"SetConsoleCtrlHandler" => console::set_ctrl_handler,
    b"SetConsoleCursorInfo" => console::set_cursor_info,
    b"SetConsoleCursorPosition" => console::set_cursor_position,
    b"SetConsoleMode" => console::set_console_mode,
    b"SetConsoleOutputCP" => console::set_console_output_cp,
    b"SetConsoleScreenBufferSize" => console::set_screen_buffer_size,
    b"SetConsoleTextAttribute" => console::set_text_attribute,
    b"SetConsoleTitleA" => console::set_title_a,
    b"SetConsoleTitleW" => console::set_title_w,
    b"SetConsoleWindowInfo" => console::set_window_info,
    b"SetCriticalSectionSpinCount" => sincronia::set_critical_section_spin_count,
    b"SetCurrentDirectoryW" => caminhos::set_current_directory,
    b"SetDefaultDllDirectories" => modulos::set_default_dll_directories,
    b"SetDllDirectoryW" => modulos::set_dll_directory,
    b"SetDynamicTimeZoneInformation" => tempo::set_time_zone_information,
    b"SetEndOfFile" => canais::set_end_of_file,
    b"SetEnvironmentVariableA" => ambiente::set_environment_variable_a,
    b"SetEnvironmentVariableW" => ambiente::set_environment_variable_w,
    b"SetEvent" => objetos::set_event,
    b"SetFileAttributesW" => arquivos::set_file_attributes,
    b"SetFileInformationByHandle" => canais::set_file_information_by_handle,
    b"SetFilePointer" => canais::set_file_pointer,
    b"SetFilePointerEx" => canais::set_file_pointer_ex,
    b"SetFileTime" => canais::set_file_time,
    b"SetHandleInformation" => canais::set_handle_information,
    b"SetLastError" => set_last_error,
    b"SetLocalTime" => tempo::set_system_time,
    b"SetProcessPreferredUILanguages" => linguas::set_process_preferred_ui_languages,
    b"SetStdHandle" => canais::set_std_handle,
    b"SetSystemTime" => tempo::set_system_time,
    b"SetThreadLocale" => idiomas::set_thread_locale,
    b"SetThreadPreferredUILanguages" => linguas::set_thread_preferred_ui_languages,
    b"SetThreadPriority" => thread::set_thread_priority,
    b"SetThreadUILanguage" => linguas::set_thread_ui_language,
    b"SetTimeZoneInformation" => tempo::set_time_zone_information,
    b"SetUnhandledExceptionFilter" => excecoes::set_unhandled_exception_filter,
    b"SetWaitableTimer" => objetos::set_waitable_timer,
    b"SetWaitableTimerEx" => objetos::set_waitable_timer_ex,
    b"SignalObjectAndWait" => objetos::signal_object_and_wait,
    b"SizeofResource" => recursos::sizeof_resource,
    b"Sleep" => thread::sleep,
    b"SleepConditionVariableCS" => sincronia::sleep_condition_variable_cs,
    b"SleepConditionVariableSRW" => sincronia::sleep_condition_variable_srw,
    b"SleepEx" => thread::sleep_ex,
    b"SuspendThread" => thread::suspend_thread,
    b"SwitchToThread" => thread::switch_to_thread,
    b"SystemTimeToFileTime" => tempo::system_time_to_file_time,
    b"SystemTimeToTzSpecificLocalTime" => tempo::system_time_to_tz_specific_local_time,
    b"SystemTimeToTzSpecificLocalTimeEx" => tempo::system_time_to_tz_specific_local_time_ex,
    b"TerminateProcess" => criacao::terminate_process,
    b"TlsAlloc" => por_thread::tls_alloc,
    b"TlsFree" => por_thread::tls_free,
    b"TlsGetValue" => por_thread::tls_get_value,
    b"TlsSetValue" => por_thread::tls_set_value,
    b"TryAcquireSRWLockExclusive" => sincronia::try_acquire_srw_lock_exclusive,
    b"TryAcquireSRWLockShared" => sincronia::try_acquire_srw_lock_shared,
    b"TryEnterCriticalSection" => sincronia::try_enter_critical_section,
    b"TzSpecificLocalTimeToSystemTime" => tempo::tz_specific_local_time_to_system_time,
    b"TzSpecificLocalTimeToSystemTimeEx" => tempo::tz_specific_local_time_to_system_time_ex,
    b"UnhandledExceptionFilter" => excecoes::unhandled_exception_filter,
    b"UnmapViewOfFile" => mapas::unmap_view_of_file,
    b"UpdateProcThreadAttribute" => criacao::update_attribute,
    b"VerLanguageNameA" => lugares::ver_language_name_a,
    b"VerLanguageNameW" => lugares::ver_language_name_w,
    b"VirtualAlloc" => memoria::virtual_alloc,
    b"VirtualAllocEx" => memoria::virtual_alloc_ex,
    b"VirtualFree" => memoria::virtual_free,
    b"VirtualFreeEx" => memoria::virtual_free_ex,
    b"VirtualLock" => memoria::virtual_lock,
    b"VirtualProtect" => memoria::virtual_protect,
    b"VirtualProtectEx" => memoria::virtual_protect_ex,
    b"VirtualQuery" => memoria::virtual_query,
    b"VirtualQueryEx" => memoria::virtual_query_ex,
    b"VirtualUnlock" => memoria::virtual_unlock,
    b"WaitForMultipleObjects" => objetos::wait_for_multiple_objects,
    b"WaitForMultipleObjectsEx" => objetos::wait_for_multiple_objects_ex,
    b"WaitForSingleObject" => objetos::wait_for_single_object,
    b"WaitForSingleObjectEx" => objetos::wait_for_single_object_ex,
    b"WaitOnAddress" => sincronia::wait_on_address,
    b"WakeAllConditionVariable" => sincronia::wake_all_condition_variable,
    b"WakeByAddressAll" => sincronia::wake_by_address,
    b"WakeByAddressSingle" => sincronia::wake_by_address,
    b"WakeConditionVariable" => sincronia::wake_condition_variable,
    b"WideCharToMultiByte" => texto::wide_char_to_multi_byte,
    b"WriteConsoleA" => console::write_console_a,
    b"WriteConsoleInputA" => console::write_input_a,
    b"WriteConsoleInputW" => console::write_input_w,
    b"WriteConsoleOutputA" => console::write_output_a,
    b"WriteConsoleOutputAttribute" => console::write_output_attribute,
    b"WriteConsoleOutputCharacterA" => console::write_output_character_a,
    b"WriteConsoleOutputCharacterW" => console::write_output_character_w,
    b"WriteConsoleOutputW" => console::write_output_w,
    b"WriteConsoleW" => console::write_console_w,
    b"WriteFile" => canais::write_file,
    b"WriteProcessMemory" => vizinhos::write_process_memory,
    b"lstrcmp" => ordem::lstrcmp_a,
    b"lstrcmpA" => ordem::lstrcmp_a,
    b"lstrcmpW" => ordem::lstrcmp_w,
    b"lstrcmpi" => ordem::lstrcmpi_a,
    b"lstrcmpiA" => ordem::lstrcmpi_a,
    b"lstrcmpiW" => ordem::lstrcmpi_w,
}

/// Funções da `advapi32`. As do registro também existem, em parte, na `kernel32`.
pub mod advapi32 {
    use crate::registro;

    funcoes! {
        b"RegCloseKey" => registro::reg_close_key,
        b"RegConnectRegistryW" => registro::reg_connect_registry_w,
        b"RegCopyTreeW" => registro::reg_copy_tree_w,
        b"RegCreateKeyA" => registro::curtas::reg_create_key_a,
        b"RegCreateKeyExA" => registro::curtas::reg_create_key_ex_a,
        b"RegCreateKeyExW" => registro::reg_create_key_ex_w,
        b"RegCreateKeyW" => registro::reg_create_key_w,
        b"RegDeleteKeyA" => registro::curtas::reg_delete_key_a,
        b"RegDeleteKeyExA" => registro::curtas::reg_delete_key_ex_a,
        b"RegDeleteKeyExW" => registro::reg_delete_key_ex_w,
        b"RegDeleteKeyValueA" => registro::curtas::reg_delete_key_value_a,
        b"RegDeleteKeyValueW" => registro::reg_delete_key_value_w,
        b"RegDeleteKeyW" => registro::reg_delete_key_w,
        b"RegDeleteTreeA" => registro::curtas::reg_delete_tree_a,
        b"RegDeleteTreeW" => registro::reg_delete_tree_w,
        b"RegDeleteValueA" => registro::curtas::reg_delete_value_a,
        b"RegDeleteValueW" => registro::reg_delete_value_w,
        b"RegDisablePredefinedCache" => registro::reg_disable_predefined_cache,
        b"RegEnumKeyA" => registro::curtas::reg_enum_key_a,
        b"RegEnumKeyExA" => registro::curtas::reg_enum_key_ex_a,
        b"RegEnumKeyExW" => registro::reg_enum_key_ex_w,
        b"RegEnumKeyW" => registro::reg_enum_key_w,
        b"RegEnumValueA" => registro::curtas::reg_enum_value_a,
        b"RegEnumValueW" => registro::reg_enum_value_w,
        b"RegFlushKey" => registro::reg_flush_key,
        b"RegGetValueA" => registro::curtas::reg_get_value_a,
        b"RegGetValueW" => registro::reg_get_value_w,
        b"RegLoadAppKeyA" => registro::curtas::reg_load_app_key_a,
        b"RegLoadAppKeyW" => registro::reg_load_app_key_w,
        b"RegNotifyChangeKeyValue" => registro::reg_notify_change_key_value,
        b"RegOpenCurrentUser" => registro::reg_open_current_user,
        b"RegOpenKeyA" => registro::curtas::reg_open_key_a,
        b"RegOpenKeyExA" => registro::curtas::reg_open_key_ex_a,
        b"RegOpenKeyExW" => registro::reg_open_key_ex_w,
        b"RegOpenKeyW" => registro::reg_open_key_w,
        b"RegOverridePredefKey" => registro::reg_override_predef_key,
        b"RegQueryInfoKeyA" => registro::curtas::reg_query_info_key_a,
        b"RegQueryInfoKeyW" => registro::reg_query_info_key_w,
        b"RegQueryMultipleValuesA" => registro::curtas::reg_query_multiple_values_a,
        b"RegQueryMultipleValuesW" => registro::reg_query_multiple_values_w,
        b"RegQueryValueA" => registro::curtas::reg_query_value_a,
        b"RegQueryValueExA" => registro::curtas::reg_query_value_ex_a,
        b"RegQueryValueExW" => registro::reg_query_value_ex_w,
        b"RegQueryValueW" => registro::reg_query_value_w,
        b"RegRenameKey" => registro::reg_rename_key,
        b"RegSetKeyValueA" => registro::curtas::reg_set_key_value_a,
        b"RegSetKeyValueW" => registro::reg_set_key_value_w,
        b"RegSetValueA" => registro::curtas::reg_set_value_a,
        b"RegSetValueExA" => registro::curtas::reg_set_value_ex_a,
        b"RegSetValueExW" => registro::reg_set_value_ex_w,
        b"RegSetValueW" => registro::reg_set_value_w,
    }

    pendentes! {
        "AdjustTokenPrivileges" "AllocateAndInitializeSid" "CheckTokenMembership"
        "CloseServiceHandle" "ConvertSidToStringSidW" "CryptAcquireContextW" "CryptGenRandom"
        "CryptReleaseContext" "DeregisterEventSource" "FreeSid" "GetTokenInformation"
        "GetUserNameA" "GetUserNameW" "InitializeSecurityDescriptor" "LookupPrivilegeValueW"
        "OpenProcessToken" "OpenSCManagerW" "OpenServiceW" "OpenThreadToken" "RegGetKeySecurity"
        "RegLoadKeyW" "RegOpenKeyTransactedW" "RegReplaceKeyW" "RegRestoreKeyW" "RegSaveKeyExW"
        "RegSaveKeyW" "RegSetKeySecurity" "RegUnLoadKeyW" "RegisterEventSourceW" "ReportEventW"
        "SetSecurityDescriptorDacl"
    }
}
