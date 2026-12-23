//! Espaço de endereços: reservas, arquivos vistos na memória e cópias que toleram endereço ruim.

use crate::arquivos::Arquivo;
use crate::{mmap, munmap, Falha, Permissao, PAGINA};
use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void};
use std::fs::File;
use std::ops::Range;
use std::os::fd::{FromRawFd, OwnedFd};
use std::os::unix::fs::FileExt;

extern "C" {
    fn memfd_create(nome: *const c_char, opcoes: c_uint) -> c_int;
    fn msync(onde: *mut c_void, tamanho: usize, opcoes: c_int) -> c_int;
    fn process_vm_readv(
        processo: c_int,
        aqui: *const Trecho,
        quantos_aqui: c_ulong,
        la: *const Trecho,
        quantos_la: c_ulong,
        opcoes: c_ulong,
    ) -> isize;
}

#[repr(C)]
struct Trecho {
    inicio: usize,
    tamanho: usize,
}

const COMPARTILHADA: c_int = 0x01;
const PRIVADA: c_int = 0x02;
const NO_LUGAR: c_int = 0x10;
const ANONIMA: c_int = 0x20;
/// Não conta como memória prometida.
const SEM_CONTAR: c_int = 0x4000;
const SEM_SUBSTITUIR: c_int = 0x10_0000;

fn numero(p: Permissao) -> c_int {
    c_int::from(p.ler) | c_int::from(p.gravar) << 1 | c_int::from(p.executar) << 2
}

/// Separa endereços sem dar acesso a eles. `onde`, se dado, só serve se estiver todo livre;
/// sem ele, o começo é múltiplo de `alinhamento`, que é potência de dois.
pub fn reservar_espaco(onde: Option<usize>, tamanho: usize, alinhamento: usize) -> Option<usize> {
    let opcoes = PRIVADA | ANONIMA | SEM_CONTAR;
    let pedir = |onde: usize, tamanho: usize, opcoes: c_int| {
        // SAFETY: pede páginas novas; as opções usadas nunca substituem um mapeamento.
        let r = unsafe { mmap(onde as *mut c_void, tamanho, 0, opcoes, -1, 0) };
        (r as isize != -1).then_some(r as usize)
    };
    if let Some(onde) = onde {
        let r = pedir(onde, tamanho, opcoes | SEM_SUBSTITUIR)?;
        if r != onde {
            // SAFETY: acabou de ser reservado aqui e ninguém usa.
            unsafe { soltar(r, tamanho) };
            return None;
        }
        return Some(r);
    }
    let sobra = alinhamento.saturating_sub(PAGINA);
    let bruto = pedir(0, tamanho.checked_add(sobra)?, opcoes)?;
    let inicio = bruto.next_multiple_of(alinhamento);
    let (fim, fim_bruto) = (inicio + tamanho, bruto + tamanho + sobra);
    // SAFETY: as pontas são desta mesma reserva e ninguém as usa.
    unsafe {
        soltar(bruto, inicio - bruto);
        soltar(fim, fim_bruto - fim);
    }
    Some(inicio)
}

/// Devolve os endereços ao sistema.
///
/// # Safety
/// O trecho precisa ser de quem chama e não ser mais usado.
pub unsafe fn soltar(inicio: usize, tamanho: usize) {
    if tamanho > 0 {
        // SAFETY: garantido por quem chama.
        unsafe { munmap(inicio as *mut c_void, tamanho) };
    }
}

/// Volta o trecho ao estado de só reservado. O conteúdo se perde.
///
/// # Safety
/// O trecho precisa ter vindo de `reservar_espaco` e não ser mais usado.
pub unsafe fn esvaziar(inicio: usize, tamanho: usize) -> Result<(), Falha> {
    let opcoes = PRIVADA | ANONIMA | SEM_CONTAR | NO_LUGAR;
    // SAFETY: garantido por quem chama; a troca é feita no mesmo lugar.
    let r = unsafe { mmap(inicio as *mut c_void, tamanho, 0, opcoes, -1, 0) };
    if r as isize == -1 {
        return Err(crate::ultima_falha());
    }
    Ok(())
}

/// Arquivo sem nome que só existe na memória.
pub fn arquivo_de_memoria(tamanho: u64) -> Result<Arquivo, Falha> {
    const FECHAR_AO_TROCAR: c_uint = 1;
    // SAFETY: o nome é uma constante terminada em zero.
    let fd = unsafe { memfd_create(c"basculante".as_ptr(), FECHAR_AO_TROCAR) };
    if fd < 0 {
        return Err(crate::ultima_falha());
    }
    // SAFETY: o descritor acabou de ser criado e só é usado aqui.
    let f = File::from(unsafe { OwnedFd::from_raw_fd(fd) });
    f.set_len(tamanho)?;
    Ok(Arquivo(f))
}

/// Põe um trecho do arquivo na memória, no lugar do que houver em `onde`. Com `copia`, o que for
/// gravado fica só nestas páginas; sem, vai para o arquivo.
///
/// # Safety
/// O trecho de memória precisa ser de quem chama, e nada pode depender do conteúdo antigo.
pub unsafe fn ver_arquivo(
    onde: usize,
    tamanho: usize,
    arquivo: &Arquivo,
    posicao: u64,
    copia: bool,
    p: Permissao,
) -> Result<(), Falha> {
    let opcoes = NO_LUGAR | SEM_CONTAR | if copia { PRIVADA } else { COMPARTILHADA };
    let posicao = c_long::try_from(posicao).map_err(|_| Falha::Invalido)?;
    // SAFETY: garantido por quem chama.
    let r = unsafe {
        mmap(
            onde as *mut c_void,
            tamanho,
            numero(p),
            opcoes,
            arquivo.numero(),
            posicao,
        )
    };
    if r as isize == -1 {
        return Err(crate::ultima_falha());
    }
    Ok(())
}

/// Troca memória comum por uma cópia sob demanda do mesmo conteúdo, para depois saber quais
/// páginas foram escritas. Se falhar, a memória continua como estava.
///
/// # Safety
/// O trecho precisa ser de quem chama, legível, e ninguém pode usá-lo durante a troca.
pub unsafe fn tornar_copia(onde: usize, tamanho: usize) -> Result<(), Falha> {
    let arquivo = arquivo_de_memoria(tamanho as u64)?;
    // SAFETY: garantido por quem chama.
    let conteudo = unsafe { std::slice::from_raw_parts(onde as *const u8, tamanho) };
    arquivo.0.write_all_at(conteudo, 0)?;
    let p = Permissao {
        ler: true,
        gravar: true,
        executar: false,
    };
    // SAFETY: garantido por quem chama; o conteúdo novo é igual ao antigo.
    unsafe { ver_arquivo(onde, tamanho, &arquivo, 0, true, p) }
}

/// Quais páginas do trecho já têm cópia própria, ou seja, foram gravadas numa vista com cópia.
pub fn copiadas(enderecos: Range<usize>) -> Vec<bool> {
    const PRESENTE_OU_EM_DISCO: u64 = 3 << 62;
    const DE_ARQUIVO: u64 = 1 << 61;
    let mut bytes = vec![0; enderecos.len() / PAGINA * 8];
    let lido = File::open("/proc/self/pagemap")
        .and_then(|f| f.read_exact_at(&mut bytes, (enderecos.start / PAGINA * 8) as u64));
    if lido.is_err() {
        bytes.fill(0);
    }
    let copiada = |b: &[u8; 8]| {
        let v = u64::from_le_bytes(*b);
        v & PRESENTE_OU_EM_DISCO != 0 && v & DE_ARQUIVO == 0
    };
    bytes.as_chunks::<8>().0.iter().map(copiada).collect()
}

/// Leva ao arquivo o que foi gravado no trecho, que começa no começo de uma página.
pub fn descarregar(inicio: usize, tamanho: usize) -> Result<(), Falha> {
    const ESPERAR: c_int = 4;
    // SAFETY: não muda o conteúdo; endereço ruim é recusado pelo sistema.
    if unsafe { msync(inicio as *mut c_void, tamanho, ESPERAR) } != 0 {
        return Err(crate::ultima_falha());
    }
    Ok(())
}

/// Copia dentro do processo sem cair se algum endereço for ruim. Falso se não copiou tudo.
///
/// # Safety
/// O destino precisa ser de quem chama.
pub unsafe fn copiar(de: usize, para: usize, tamanho: usize) -> bool {
    // O sistema copia no máximo isto por vez.
    const LOTE: usize = 1 << 30;
    let mut feito = 0;
    while feito < tamanho {
        let trecho = |inicio: usize| Trecho {
            inicio: inicio.wrapping_add(feito),
            tamanho: (tamanho - feito).min(LOTE),
        };
        let (la, aqui) = (trecho(de), trecho(para));
        // SAFETY: o sistema confere os dois lados; o destino é garantido por quem chama.
        let n = unsafe { process_vm_readv(std::process::id() as c_int, &aqui, 1, &la, 1, 0) };
        if n <= 0 {
            return false;
        }
        feito += n as usize;
    }
    true
}

/// Memória da máquina, em bytes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Quantidades {
    pub total: u64,
    pub livre: u64,
    pub troca: u64,
    pub troca_livre: u64,
}

/// Lista `/proc/meminfo`: `Nome:   número kB`.
fn quantidades_na_lista(lista: &str) -> Quantidades {
    let campo = |nome: &str| {
        let resto = lista.lines().find_map(|l| l.strip_prefix(nome));
        let numero = resto.and_then(|r| r.split_whitespace().next()?.parse::<u64>().ok());
        numero.unwrap_or(0) * 1024
    };
    Quantidades {
        total: campo("MemTotal:"),
        livre: campo("MemAvailable:"),
        troca: campo("SwapTotal:"),
        troca_livre: campo("SwapFree:"),
    }
}

pub fn quantidades() -> Quantidades {
    quantidades_na_lista(&std::fs::read_to_string("/proc/meminfo").unwrap_or_default())
}

/// Quanto do espaço de endereços este processo ocupa.
pub fn espaco_usado() -> u64 {
    let lista = std::fs::read_to_string("/proc/self/statm").unwrap_or_default();
    let paginas = lista.split(' ').next().and_then(|n| n.parse::<u64>().ok());
    paginas.unwrap_or(0) * PAGINA as u64
}

#[cfg(test)]
mod testes {
    use super::*;

    const LER_GRAVAR: Permissao = Permissao {
        ler: true,
        gravar: true,
        executar: false,
    };

    #[test]
    fn le_quantidades() {
        let q = quantidades_na_lista("MemTotal:   8 kB\nMemFree: 1 kB\nMemAvailable:  4 kB\n");
        assert_eq!((q.total, q.livre, q.troca), (8192, 4096, 0));
        let agora = quantidades();
        assert!(agora.total > agora.livre && agora.livre > 0);
        assert!(espaco_usado() > 0);
    }

    #[test]
    fn sabe_o_que_foi_copiado() {
        let tamanho = 3 * PAGINA;
        let inicio = reservar_espaco(None, tamanho, 0x1_0000).expect("há espaço");
        assert!(inicio.is_multiple_of(0x1_0000));
        assert!(reservar_espaco(Some(inicio), PAGINA, PAGINA).is_none());
        let arquivo = arquivo_de_memoria(tamanho as u64).expect("cria arquivo");
        // SAFETY: a reserva é deste teste e só ele a usa.
        unsafe {
            ver_arquivo(inicio, tamanho, &arquivo, 0, true, LER_GRAVAR).expect("mapeia");
            let p = inicio as *mut u8;
            assert_eq!(p.add(2 * PAGINA).read_volatile(), 0);
            p.add(PAGINA).write_volatile(1);
            let quais = copiadas(inicio..inicio + tamanho);
            assert_eq!(quais, [false, true, false]);
            esvaziar(inicio, tamanho).expect("volta a só reservado");
            let mut destino = 0u64;
            assert!(!copiar(inicio, &raw mut destino as usize, 8));
            soltar(inicio, tamanho);
        }
    }
}
