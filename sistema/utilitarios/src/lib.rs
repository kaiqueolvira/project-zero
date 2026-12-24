//! O que os utilitários de linha de comando têm em comum. Requisitos em `specs/U06/SPEC.md`.
//!
//! Cada utilitário é um `.exe` de verdade que só usa a `kernel32`; por isso roda também no Windows,
//! onde é comparado com o original. As mensagens têm texto nosso, em português e inglês.
#![no_std]
// Sem isto, o compilador trocaria os laços de `memcpy` e parentes por chamadas a eles mesmos.
#![no_builtins]

extern crate alloc;

pub mod argumentos;
pub mod memoria;
pub mod ordem;
pub mod palpite;
pub mod pares;
pub mod perguntas;
pub mod texto;

use alloc::vec::Vec;

pub type Handle = usize;
pub const INVALIDO: Handle = usize::MAX;

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    pub fn GetLastError() -> u32;
    pub fn GetStdHandle(n: u32) -> Handle;
    pub fn GetCommandLineW() -> *const u16;
    pub fn ExitProcess(codigo: u32) -> !;
    pub fn GetConsoleCP() -> u32;
    pub fn GetConsoleOutputCP() -> u32;
    pub fn GetOEMCP() -> u32;
    fn GetACP() -> u32;
    pub fn GetUserDefaultUILanguage() -> u16;
    pub fn GetFileType(h: Handle) -> u32;
    pub fn CreateFileW(
        nome: *const u16,
        acesso: u32,
        partilha: u32,
        seguranca: usize,
        como: u32,
        opcoes: u32,
        modelo: Handle,
    ) -> Handle;
    pub fn CloseHandle(h: Handle) -> i32;
    pub fn FindFirstFileW(nome: *const u16, achado: *mut Achado) -> Handle;
    pub fn FindNextFileW(h: Handle, achado: *mut Achado) -> i32;
    pub fn GetFileAttributesW(nome: *const u16) -> u32;
    fn GetLongPathNameW(nome: *const u16, para: *mut u16, cabe: u32) -> u32;
    fn GetFullPathNameW(nome: *const u16, cabe: u32, para: *mut u16, fim: usize) -> u32;
    fn GetEnvironmentVariableW(nome: *const u16, para: *mut u16, cabe: u32) -> u32;
    pub fn FindClose(h: Handle) -> i32;
    fn ReadFile(h: Handle, p: *mut u8, n: u32, lido: *mut u32, x: usize) -> i32;
    fn WriteFile(h: Handle, p: *const u8, n: u32, escrito: *mut u32, x: usize) -> i32;
}

/// O que `FindFirstFileW` conta de um arquivo.
#[repr(C)]
#[derive(Clone)]
pub struct Achado {
    pub atributos: u32,
    pub datas: [u32; 6],
    pub tamanho: [u32; 2],
    pub reservado: [u32; 2],
    pub nome: [u16; 260],
    pub curto: [u16; 14],
}
impl Achado {
    pub const fn novo() -> Self {
        Self {
            atributos: 0,
            datas: [0; 6],
            tamanho: [0; 2],
            reservado: [0; 2],
            nome: [0; 260],
            curto: [0; 14],
        }
    }
    pub fn nome(&self) -> &[u16] {
        let n = self.nome.iter().position(|&c| c == 0);
        &self.nome[..n.unwrap_or(self.nome.len())]
    }
    /// É `.` ou `..`, que toda pasta tem.
    pub fn so_pontos(&self) -> bool {
        matches!(self.nome(), [46] | [46, 46])
    }
}

pub const OCULTO: u32 = 2;
pub const SISTEMA: u32 = 4;
pub const PASTA: u32 = 0x10;
pub const DESVIO: u32 = 0x400;
pub const FORA_DO_AR: u32 = 0x1000;

pub fn ultimo_erro() -> u32 {
    // SAFETY: sem argumentos.
    unsafe { GetLastError() }
}

pub fn entrada_padrao() -> Handle {
    // SAFETY: valor documentado.
    unsafe { GetStdHandle(-10i32 as u32) }
}

pub fn sair(codigo: u32) -> ! {
    // SAFETY: não volta.
    unsafe { ExitProcess(codigo) }
}

/// O texto com o zero final que as funções pedem.
pub fn com_zero(t: &[u16]) -> Vec<u16> {
    let mut v = Vec::with_capacity(t.len() + 1);
    v.extend_from_slice(t);
    v.push(0);
    v
}

/// Junta o que `f` escreve num espaço que cresce até caber. `f` devolve o tamanho sem o zero ou, se
/// não coube, o necessário.
fn colher(mut f: impl FnMut(*mut u16, u32) -> u32) -> Vec<u16> {
    let mut v = alloc::vec![0; 300];
    loop {
        let n = f(v.as_mut_ptr(), v.len() as u32) as usize;
        if n < v.len() {
            v.truncate(n);
            return v;
        }
        v.resize(n + 1, 0)
    }
}

/// Valor de uma variável de ambiente.
pub fn variavel(nome: &[u16]) -> Option<Vec<u16>> {
    let nome = com_zero(nome);
    // SAFETY: o nome termina em zero, e o destino tem o tamanho dito.
    let v = colher(|p, n| unsafe { GetEnvironmentVariableW(nome.as_ptr(), p, n) });
    (!v.is_empty()).then_some(v)
}

/// O caminho com os nomes gravados no disco, ou vazio se não existe.
pub fn verdadeiro(nome: &[u16]) -> Vec<u16> {
    let nome = com_zero(nome);
    // SAFETY: o nome termina em zero, e o destino tem o tamanho dito.
    colher(|p, n| unsafe { GetLongPathNameW(nome.as_ptr(), p, n) })
}

/// Caminho completo.
pub fn completo(nome: &[u16]) -> Vec<u16> {
    let nome = com_zero(nome);
    // SAFETY: o nome termina em zero, e o destino tem o tamanho dito.
    colher(|p, n| unsafe { GetFullPathNameW(nome.as_ptr(), n, p, 0) })
}

pub fn com_barra(mut pasta: Vec<u16>) -> Vec<u16> {
    if pasta.last() != Some(&92) {
        pasta.push(92)
    }
    pasta
}

/// Chama `f` para cada item que combina com o caminho, que pode ter `*` e `?` no último trecho.
pub fn listar(modelo: &[u16], mut f: impl FnMut(&Achado)) {
    let mut a = Achado::novo();
    // SAFETY: o nome termina em zero, e `a` recebe o achado.
    let h = unsafe { FindFirstFileW(com_zero(modelo).as_ptr(), &mut a) };
    if h == INVALIDO {
        return;
    }
    loop {
        f(&a);
        // SAFETY: busca aberta por nós.
        if unsafe { FindNextFileW(h, &mut a) } == 0 {
            break;
        }
    }
    // SAFETY: busca aberta por nós.
    unsafe { FindClose(h) };
}

/// Lê até `v.len()` bytes. No fim da entrada, ou num pipe que se fechou, devolve 0.
pub fn ler(h: Handle, v: &mut [u8]) -> usize {
    let mut n = 0;
    // SAFETY: o espaço é de `v`.
    unsafe { ReadFile(h, v.as_mut_ptr(), v.len() as u32, &mut n, 0) };
    n as usize
}

pub fn ler_tudo(h: Handle) -> Vec<u8> {
    let mut tudo = Vec::new();
    let mut fim = 0;
    loop {
        if tudo.len() - fim < 0x8000 {
            tudo.resize((tudo.len() * 2).max(0x10000), 0)
        }
        let n = ler(h, &mut tudo[fim..]);
        if n == 0 {
            tudo.truncate(fim);
            return tudo;
        }
        fim += n
    }
}

/// Abre para leitura; `Err` traz o erro da `kernel32`.
pub fn abrir(nome: &[u16]) -> Result<Handle, u32> {
    let nome = com_zero(nome);
    // SAFETY: o nome termina em zero. Lê; os outros podem ler e gravar; tem de existir.
    match unsafe { CreateFileW(nome.as_ptr(), 0x8000_0000, 3, 0, 3, 0x80, 0) } {
        INVALIDO => Err(ultimo_erro()),
        h => Ok(h),
    }
}

/// Saída com memória, gravada de uma vez.
pub struct Saida {
    h: Handle,
    guardado: Vec<u8>,
}
impl Saida {
    pub fn em(h: Handle) -> Self {
        Self {
            h,
            guardado: Vec::new(),
        }
    }
    pub fn padrao() -> Self {
        // SAFETY: valor documentado.
        Self::em(unsafe { GetStdHandle(-11i32 as u32) })
    }
    pub fn erro() -> Self {
        // SAFETY: valor documentado.
        Self::em(unsafe { GetStdHandle(-12i32 as u32) })
    }
    pub fn por(&mut self, b: &[u8]) {
        self.guardado.extend_from_slice(b);
        if self.guardado.len() >= 0x10000 {
            self.gravar()
        }
    }
    pub fn gravar(&mut self) {
        let mut resto = &self.guardado[..];
        while !resto.is_empty() {
            let mut n = 0;
            // SAFETY: o trecho é de `resto`.
            let deu = unsafe { WriteFile(self.h, resto.as_ptr(), resto.len() as u32, &mut n, 0) };
            if deu == 0 || n == 0 {
                break;
            }
            resto = &resto[n as usize..]
        }
        self.guardado.clear()
    }
}

/// Escolhe o texto pela língua da tela.
pub fn fala(portugues: &'static str, ingles: &'static str) -> &'static str {
    // SAFETY: sem argumentos.
    if unsafe { GetUserDefaultUILanguage() } & 0x3ff == 0x16 {
        portugues
    } else {
        ingles
    }
}

/// Página dos programas que escrevem letras largas: a do terminal ou, fora dele, a do sistema.
pub fn pagina_da_saida() -> u32 {
    const DE_LETRAS: u32 = 2;
    // SAFETY: valores documentados.
    unsafe {
        if GetFileType(GetStdHandle(-11i32 as u32)) == DE_LETRAS {
            pagina_do_terminal(true)
        } else {
            GetACP()
        }
    }
}

/// Página do terminal; sem terminal, a antiga do sistema.
pub fn pagina_do_terminal(da_saida: bool) -> u32 {
    // SAFETY: sem argumentos.
    unsafe {
        match if da_saida {
            GetConsoleOutputCP()
        } else {
            GetConsoleCP()
        } {
            0 => GetOEMCP(),
            p => p,
        }
    }
}

/// Escreve uma mensagem, seguida de um nome, no canal de erro.
pub fn reclamar(mensagem: &str, nome: Option<&[u16]>) {
    let mut t: Vec<u16> = mensagem.encode_utf16().collect();
    if let Some(n) = nome {
        t.extend(" - ".encode_utf16());
        t.extend_from_slice(n);
    }
    t.extend([13, 10]);
    let mut s = Saida::erro();
    s.por(&texto::codificar(pagina_do_terminal(true), &t));
    s.gravar()
}

/// Escreve a ajuda na saída.
pub fn ajudar(t: &str) {
    ajudar_na(pagina_do_terminal(true), t)
}

pub fn ajudar_na(pagina: u32, t: &str) {
    let t: Vec<u16> = t.replace('\n', "\r\n").encode_utf16().collect();
    let mut s = Saida::padrao();
    s.por(&texto::codificar(pagina, &t));
    s.gravar()
}

/// Mensagem curta para um erro da `kernel32` ao abrir um arquivo.
pub fn motivo(e: u32) -> &'static str {
    match e {
        2 => fala("Arquivo não encontrado", "File not found"),
        3 => fala("Pasta não encontrada", "Folder not found"),
        5 => fala("Acesso negado", "Access denied"),
        32 => fala("Arquivo em uso por outro programa", "File in use"),
        123 => fala("Nome de arquivo inválido", "Invalid file name"),
        _ => fala("Não foi possível abrir", "Cannot open"),
    }
}
