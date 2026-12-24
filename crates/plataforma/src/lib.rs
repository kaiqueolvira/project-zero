//! Única camada que fala com o sistema hospedeiro. Hoje, Linux; depois, o nosso kernel.
//!
//! Nada acima daqui pode chamar o hospedeiro direto.
#![cfg(target_os = "linux")]

pub mod arquivos;
pub mod diario;
pub mod espera;
pub mod faltas;
pub mod paginas;
pub mod processos;
pub mod relogio;
pub mod terminal;

use std::ffi::{c_int, c_long, c_void};

pub const PAGINA: usize = 4096;

extern "C" {
    fn mmap(
        onde: *mut c_void,
        tamanho: usize,
        prot: c_int,
        opcoes: c_int,
        fd: c_int,
        pos: c_long,
    ) -> *mut c_void;
    fn mprotect(onde: *mut c_void, tamanho: usize, prot: c_int) -> c_int;
    fn munmap(onde: *mut c_void, tamanho: usize) -> c_int;
    fn mremap(onde: *mut c_void, antes: usize, depois: usize, opcoes: c_int, ...) -> *mut c_void;
    fn syscall(numero: c_long, ...) -> c_long;
    fn pthread_self() -> *mut c_void;
    fn pthread_getattr_np(thread: *mut c_void, atributos: *mut c_void) -> c_int;
    fn pthread_attr_getstack(
        atributos: *const c_void,
        inicio: *mut *mut c_void,
        tamanho: *mut usize,
    ) -> c_int;
    fn pthread_attr_destroy(atributos: *mut c_void) -> c_int;
}

/// Falhas do hospedeiro, sem expor os números dele.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Falha {
    DescritorInvalido,
    MemoriaInvalida,
    SemEspaco,
    CanalFechado,
    NaoAchado,
    JaExiste,
    Negado,
    NaoEPasta,
    EPasta,
    NaoVazia,
    OutroVolume,
    NomeLongo,
    Invalido,
    Outra,
}

fn ultima_falha() -> Falha {
    std::io::Error::last_os_error().into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Permissao {
    pub ler: bool,
    pub gravar: bool,
    pub executar: bool,
}

/// Região de memória zerada, devolvida ao sistema quando descartada.
#[derive(Debug)]
pub struct Memoria {
    inicio: *mut u8,
    tamanho: usize,
}

// SAFETY: a região tem um só dono e não depende da thread que a criou.
unsafe impl Send for Memoria {}
// SAFETY: por referência comum só se lê o endereço e se troca a permissão, e o conteúdo exige
// acesso único.
unsafe impl Sync for Memoria {}

impl Memoria {
    /// Reserva para leitura e gravação. Só fica em `onde` se o lugar estiver livre.
    pub fn reservar(onde: Option<usize>, tamanho: usize) -> Option<Self> {
        const LER_GRAVAR: c_int = 1 | 2;
        const PRIVADA_ANONIMA: c_int = 0x02 | 0x20;
        const EXATA_SEM_SUBSTITUIR: c_int = 0x10_0000;
        let opcoes = PRIVADA_ANONIMA
            | if onde.is_some() {
                EXATA_SEM_SUBSTITUIR
            } else {
                0
            };
        let pedido = onde.unwrap_or(0) as *mut c_void;
        // SAFETY: pede páginas novas; a opção usada nunca substitui um mapeamento existente.
        let inicio = unsafe { mmap(pedido, tamanho, LER_GRAVAR, opcoes, -1, 0) };
        if inicio as isize == -1 {
            return None;
        }
        let memoria = Self {
            inicio: inicio.cast(),
            tamanho,
        };
        // Sistemas antigos tratam o endereço só como sugestão.
        (onde.is_none() || onde == Some(memoria.endereco())).then_some(memoria)
    }

    pub fn tamanho(&self) -> usize {
        self.tamanho
    }

    pub fn endereco(&self) -> usize {
        self.inicio as usize
    }

    /// Conteúdo gravável. Não usar depois de `proteger`.
    pub fn bytes(&mut self) -> &mut [u8] {
        // SAFETY: a região é nossa, zerada, do tamanho dado, e `&mut self` garante acesso único.
        unsafe { std::slice::from_raw_parts_mut(self.inicio, self.tamanho) }
    }

    /// Troca a permissão das páginas inteiras que cobrem o trecho.
    pub fn proteger(&self, posicao: usize, tamanho: usize, p: Permissao) -> Result<(), Falha> {
        let fim = posicao.checked_add(tamanho).filter(|f| *f <= self.tamanho);
        if fim.is_none() || !posicao.is_multiple_of(PAGINA) {
            return Err(Falha::MemoriaInvalida);
        }
        // SAFETY: o trecho foi conferido e está todo dentro da nossa região.
        unsafe { proteger(self.endereco() + posicao, tamanho, p) }
    }
}

impl Drop for Memoria {
    fn drop(&mut self) {
        // SAFETY: a região veio de `mmap` com este tamanho e ninguém mais a possui.
        unsafe { munmap(self.inicio.cast(), self.tamanho) };
    }
}

/// Reserva páginas zeradas em um endereço múltiplo de `alinhamento`, que é potência de dois.
/// Só ocupam memória quando usadas.
pub fn reservar_paginas(tamanho: usize, alinhamento: usize) -> Option<usize> {
    const LER_GRAVAR: c_int = 1 | 2;
    const PRIVADA_ANONIMA: c_int = 0x02 | 0x20;
    let sobra = alinhamento.saturating_sub(PAGINA);
    let total = tamanho
        .checked_next_multiple_of(PAGINA)?
        .checked_add(sobra)?;
    // SAFETY: pede páginas novas, em lugar escolhido pelo sistema.
    let r = unsafe {
        mmap(
            std::ptr::null_mut(),
            total,
            LER_GRAVAR,
            PRIVADA_ANONIMA,
            -1,
            0,
        )
    };
    if r as isize == -1 {
        return None;
    }
    let (bruto, inicio) = (r as usize, (r as usize).next_multiple_of(alinhamento));
    let fim = inicio + (total - sobra);
    // SAFETY: as pontas são desta mesma reserva e ninguém as usa.
    unsafe {
        devolver_paginas(bruto, inicio - bruto);
        devolver_paginas(fim, bruto + total - fim);
    }
    Some(inicio)
}

/// # Safety
/// O trecho precisa ter vindo de `reservar_paginas` e não ser mais usado.
pub unsafe fn devolver_paginas(inicio: usize, tamanho: usize) {
    if tamanho > 0 {
        // SAFETY: garantido por quem chama.
        unsafe { munmap(inicio as *mut c_void, tamanho) };
    }
}

/// Leva o conteúdo para outro lugar, com outro tamanho, sem copiar. O lugar antigo deixa de existir.
///
/// # Safety
/// O trecho antigo precisa ter vindo inteiro de `reservar_paginas`, com `antes` bytes.
pub unsafe fn mudar_paginas(
    inicio: usize,
    antes: usize,
    depois: usize,
    alinhamento: usize,
) -> Option<usize> {
    const MOVER_PARA_LUGAR_DADO: c_int = 1 | 2;
    let novo = reservar_paginas(depois, alinhamento)?;
    let depois = depois.next_multiple_of(PAGINA);
    // SAFETY: a origem é garantida por quem chama; o destino acabou de ser reservado.
    let r = unsafe {
        let (de, para) = (inicio as *mut c_void, novo as *mut c_void);
        mremap(de, antes, depois, MOVER_PARA_LUGAR_DADO, para)
    };
    if r as usize == novo {
        return Some(novo);
    }
    // SAFETY: o destino é nosso e continua sem uso.
    unsafe { devolver_paginas(novo, depois) };
    None
}

/// Entrada, saída e erro do processo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Padrao {
    Entrada = 0,
    Saida = 1,
    Erro = 2,
}

/// Troca a permissão das páginas inteiras que cobrem o trecho.
///
/// # Safety
/// O trecho precisa ser de quem chama, e nenhuma referência ativa pode depender da permissão antiga.
pub unsafe fn proteger(endereco: usize, tamanho: usize, p: Permissao) -> Result<(), Falha> {
    let prot = c_int::from(p.ler) | c_int::from(p.gravar) << 1 | c_int::from(p.executar) << 2;
    // SAFETY: garantido por quem chama.
    if unsafe { mprotect(endereco as *mut c_void, tamanho, prot) } == 0 {
        Ok(())
    } else {
        Err(ultima_falha())
    }
}

/// Trecho do espaço de endereços com o mesmo uso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Regiao {
    pub inicio: usize,
    pub fim: usize,
    /// `None` se o trecho estiver livre.
    pub permissao: Option<Permissao>,
}

/// Trecho que contém o endereço, na lista `/proc/self/maps`: `inicio-fim rwxp ...`, em ordem.
fn regiao_na_lista(lista: &str, endereco: usize) -> Regiao {
    let mut livre = 0;
    for linha in lista.lines() {
        let mut campos = linha.split(' ');
        let faixa = campos.next().and_then(|f| f.split_once('-'));
        let numero = |t| usize::from_str_radix(t, 16).ok();
        let Some((inicio, fim)) = faixa.and_then(|(i, f)| Some((numero(i)?, numero(f)?))) else {
            continue;
        };
        if endereco < inicio {
            return Regiao {
                inicio: livre,
                fim: inicio,
                permissao: None,
            };
        }
        if endereco < fim {
            let letras = campos.next().unwrap_or("");
            return Regiao {
                inicio,
                fim,
                permissao: Some(Permissao {
                    ler: letras.contains('r'),
                    gravar: letras.contains('w'),
                    executar: letras.contains('x'),
                }),
            };
        }
        livre = fim;
    }
    Regiao {
        inicio: livre,
        fim: usize::MAX,
        permissao: None,
    }
}

pub fn regiao(endereco: usize) -> Option<Regiao> {
    let lista = std::fs::read_to_string("/proc/self/maps").ok()?;
    Some(regiao_na_lista(&lista, endereco))
}

/// Quantos processadores este processo pode usar.
pub fn processadores() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}

/// Encerra o processo na hora, com todas as threads.
pub fn encerrar(codigo: u32) -> ! {
    processos::anotar_fim(codigo);
    terminal::restaurar();
    extern "C" {
        fn _exit(codigo: c_int) -> !;
    }
    // SAFETY: não devolve o controle; nada mais é executado.
    unsafe { _exit(codigo as c_int) }
}

pub fn id_da_thread() -> u32 {
    const GETTID: c_long = 186;
    // SAFETY: a chamada não recebe nada e nunca falha.
    unsafe { syscall(GETTID) as u32 }
}

/// Aponta o registrador GS desta thread, que programas Win64 usam para achar seus dados.
///
/// # Safety
/// `endereco` precisa continuar válido até o fim da thread.
pub unsafe fn definir_gs(endereco: usize) -> Result<(), Falha> {
    const ARCH_PRCTL: c_long = 158;
    const DEFINIR_GS: c_long = 0x1001;
    // SAFETY: no Linux x86-64 nada além do programa carregado usa o GS.
    if unsafe { syscall(ARCH_PRCTL, DEFINIR_GS, endereco) } == 0 {
        Ok(())
    } else {
        Err(ultima_falha())
    }
}

/// Menor endereço e fim da pilha desta thread.
pub fn limites_da_pilha() -> Option<(usize, usize)> {
    // Maior que o `pthread_attr_t` de 56 bytes do x86-64.
    let mut atributos = [0u64; 16];
    let a = atributos.as_mut_ptr().cast();
    let (mut inicio, mut tamanho) = (std::ptr::null_mut(), 0usize);
    // SAFETY: os três ponteiros são de variáveis locais; os atributos só são lidos se preenchidos.
    unsafe {
        if pthread_getattr_np(pthread_self(), a) != 0 {
            return None;
        }
        let r = pthread_attr_getstack(a, &mut inicio, &mut tamanho);
        pthread_attr_destroy(a);
        (r == 0).then_some((inicio as usize, inicio as usize + tamanho))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acha_regiao_na_lista() {
        let lista = "1000-3000 r-xp 00000000 08:01 1 /x\n5000-6000 rw-p 00000000 00:00 0\n";
        let ver = |e| {
            let r = regiao_na_lista(lista, e);
            let p = r.permissao.map(|p| (p.ler, p.gravar, p.executar));
            (r.inicio, r.fim, p)
        };
        assert_eq!(ver(0), (0, 0x1000, None));
        assert_eq!(ver(0x2fff), (0x1000, 0x3000, Some((true, false, true))));
        assert_eq!(ver(0x3000), (0x3000, 0x5000, None));
        assert_eq!(ver(0x5000), (0x5000, 0x6000, Some((true, true, false))));
        assert_eq!(ver(0x6000), (0x6000, usize::MAX, None));
    }
}

/// Nome do computador, com o domínio se o hospedeiro o inclui.
pub fn nome_do_computador() -> String {
    let texto = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
    match texto.trim() {
        "" => "localhost".into(),
        t => t.into(),
    }
}
