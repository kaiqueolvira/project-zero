//! Drivers no formato do Windows (spec D09): carga, as funções que eles usam e os pedidos que os
//! programas lhes fazem.
//!
//! Um driver roda como parte do kernel: com a trava, sem interrupções e podendo tudo. Um driver
//! com defeito derruba o sistema, como no Windows; por isso só quem tem o privilégio carrega um.
//! As estruturas seguem a documentação pública do WDM, com as posições que a linguagem C dá em 64
//! bits.

use crate::celula::Celula;
use crate::memoria::{self, espelho, FIM_DO_USUARIO, PILHAS};
use crate::processos::{self, handle, Exec};
use crate::{cpu, diga};
use alloc::alloc::{alloc_zeroed, dealloc};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use basculante_comum::estado::{Erro, Id, Tipo};
use basculante_comum::paginas::{desmapear, mapear, GRAVAVEL, NAO_EXECUTAVEL};
use basculante_comum::pe::{self, Imagem, Texto};
use basculante_comum::PAGINA;
use core::alloc::Layout;
use core::arch::{asm, global_asm};
use core::mem::{offset_of, size_of};
use core::ptr::null_mut;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// Endereços das imagens: a segunda metade do trecho de 512 GiB das pilhas, cuja tabela todo
/// programa já tem.
const IMAGENS: u64 = PILHAS + (256 << 30);
const MAXIMO_DRIVERS: usize = 32;
/// Maior pedido de um programa a um driver.
const MAIOR_PEDIDO: u64 = 1 << 20;
const PRIVILEGIO_CARREGAR: u32 = 10;

type Situacao = u32;
const CERTO: Situacao = 0;
const PENDENTE: Situacao = 0x103;
const NAO_ATENDIDO: Situacao = 0xc000_0010;
const PARAMETRO: Situacao = 0xc000_000d;
const NAO_ACHADO: Situacao = 0xc000_0034;
const REPETIDO: Situacao = 0xc000_0035;
const SEM_MEMORIA: Situacao = 0xc000_009a;

// Tipos de pedido.
const CRIAR: u8 = 0;
const FECHAR: u8 = 2;
const LER: u8 = 3;
const GRAVAR: u8 = 4;
const CONTROLE: u8 = 14;
const LIMPAR: u8 = 18;

/// Marcas do dispositivo: cópia por um lugar do kernel, e ainda sendo montado.
const COM_COPIA: u32 = 4;
const DIRETO: u32 = 16;
const MONTANDO: u32 = 0x80;

#[repr(C)]
#[derive(Clone, Copy)]
struct TextoLargo {
    bytes: u16,
    lugar: u16,
    letras: *const u16,
}

#[repr(C)]
struct Driver {
    tipo: i16,
    tamanho: i16,
    dispositivos: *mut Dispositivo,
    marcas: u32,
    inicio: u64,
    bytes: u32,
    secao: u64,
    extensao: u64,
    nome: TextoLargo,
    registro: u64,
    rapidas: u64,
    iniciar: u64,
    comecar_io: u64,
    descarregar: Option<unsafe extern "win64" fn(*mut Driver)>,
    funcoes: [Option<unsafe extern "win64" fn(*mut Dispositivo, *mut Pedido) -> Situacao>; 28],
}

#[repr(C)]
struct Dispositivo {
    tipo: i16,
    tamanho: u16,
    referencias: i32,
    driver: *mut Driver,
    seguinte: *mut Dispositivo,
    _ligados: [u64; 3],
    marcas: u32,
    caracteristicas: u32,
    _volume: u64,
    extensao: *mut u8,
    especie: u32,
    andares: i8,
    _fila: [u64; 9],
    alinhamento: u32,
    _resto: [u64; 22],
}

#[repr(C)]
struct Pedido {
    tipo: i16,
    tamanho: u16,
    lista: u64,
    marcas: u32,
    copia: *mut u8,
    _da_thread: [u64; 2],
    situacao: u64,
    informacao: u64,
    /// 1 se veio de um programa.
    de_quem: i8,
    pendente: u8,
    andares: i8,
    andar: i8,
    cancelado: u8,
    _nivel: [u8; 3],
    _do_programa: [u64; 4],
    cancelar: u64,
    do_programa: *mut u8,
    do_driver: [u64; 4],
    thread: u64,
    _extra: u64,
    _lista: [u64; 2],
    atual: *mut Andar,
    arquivo: *mut ArquivoAberto,
    _fim: u64,
}

#[repr(C)]
struct Andar {
    funcao: u8,
    _menor: u8,
    _marcas: u8,
    controle: u8,
    /// Leitura e gravação: tamanho, chave e posição. Controle: saída, entrada e código.
    parametros: [u64; 4],
    dispositivo: *mut Dispositivo,
    arquivo: *mut ArquivoAberto,
    ao_terminar: u64,
    contexto: u64,
}

/// O que o driver pode guardar de cada abertura.
#[repr(C)]
struct ArquivoAberto {
    tipo: i16,
    tamanho: i16,
    dispositivo: *mut Dispositivo,
    _volume: u64,
    contexto: [u64; 2],
    _resto: [u64; 22],
}

const _: () = {
    assert!(size_of::<Driver>() == 0x150);
    assert!(offset_of!(Driver, descarregar) == 0x68 && offset_of!(Driver, funcoes) == 0x70);
    assert!(size_of::<Dispositivo>() == 0x150);
    assert!(offset_of!(Dispositivo, marcas) == 0x30 && offset_of!(Dispositivo, extensao) == 0x40);
    assert!(offset_of!(Dispositivo, andares) == 0x4c && offset_of!(Dispositivo, alinhamento) == 0x98);
    assert!(size_of::<Pedido>() == 0xd0);
    assert!(offset_of!(Pedido, copia) == 0x18 && offset_of!(Pedido, situacao) == 0x30);
    assert!(offset_of!(Pedido, de_quem) == 0x40 && offset_of!(Pedido, do_programa) == 0x70);
    assert!(offset_of!(Pedido, atual) == 0xb8 && offset_of!(Pedido, arquivo) == 0xc0);
    assert!(size_of::<Andar>() == 0x48 && offset_of!(Andar, dispositivo) == 0x28);
    assert!(size_of::<ArquivoAberto>() == 0xd8 && offset_of!(ArquivoAberto, contexto) == 0x18);
};

struct Carregado {
    objeto: *mut Driver,
    nome: Vec<u16>,
    base: u64,
    paginas: u64,
}

struct Aberto {
    dispositivo: *mut Dispositivo,
    arquivo: *mut ArquivoAberto,
    /// Pedidos ainda no driver. O fechamento espera por eles.
    pedidos: u32,
    /// O driver já sabe que o último handle se foi.
    limpo: bool,
}

/// Um pedido que o driver ainda não terminou, ou acabou de terminar.
struct EmCurso {
    evento: Id,
    /// Thread que espera e, se for o caso, a abertura usada.
    thread: Id,
    aberto: Option<u32>,
    /// Situação e informação, quando termina.
    fim: Option<(Situacao, u64)>,
    /// Quem pediu já foi embora.
    largado: bool,
    copia: usize,
}

struct Todos {
    drivers: BTreeMap<String, Carregado>,
    /// Nomes de dispositivos e de atalhos, em minúsculas.
    dispositivos: BTreeMap<String, *mut Dispositivo>,
    atalhos: BTreeMap<String, String>,
    abertos: BTreeMap<u32, Aberto>,
    em_curso: BTreeMap<usize, EmCurso>,
    /// Cada bloco de memória dado a um driver, com o tamanho.
    blocos: BTreeMap<usize, usize>,
    fechados: Vec<u32>,
    mortas: Vec<Id>,
    proximo: u32,
    proxima_imagem: u64,
}

// SAFETY: os ponteiros são de memória do kernel, que não muda de dono com o processador.
unsafe impl Send for Todos {}

static TODOS: Celula<Todos> = Celula::nova(Todos {
    drivers: BTreeMap::new(),
    dispositivos: BTreeMap::new(),
    atalhos: BTreeMap::new(),
    abertos: BTreeMap::new(),
    em_curso: BTreeMap::new(),
    blocos: BTreeMap::new(),
    fechados: Vec::new(),
    mortas: Vec::new(),
    proximo: 1,
    proxima_imagem: IMAGENS,
});

#[repr(C, align(16))]
struct Sse([u8; 512]);

/// Roda código de driver, que pode usar SSE, sem estragar o que o programa tinha.
fn no_driver<R>(f: impl FnOnce() -> R) -> R {
    let mut antes = Sse([0; 512]);
    let controle = 0x1f80u32;
    // SAFETY: guarda em memória nossa e alinhada; o controle é o comum, sem avisos de erro.
    unsafe { asm!("fxsave64 [{}]", "fninit", "ldmxcsr [{}]", in(reg) &mut antes, in(reg) &controle) };
    let r = f();
    // SAFETY: o que foi guardado acima.
    unsafe { asm!("fxrstor64 [{}]", in(reg) &antes) };
    r
}

fn disposicao(n: usize) -> Option<Layout> {
    Layout::from_size_align(n.max(16), 16).ok()
}

fn dar_memoria(n: usize) -> *mut u8 {
    // O Windows alinha a uma página os pedidos deste tamanho para cima, e os nossos também.
    let Some(l) = disposicao(n).filter(|l| l.size() <= 64 << 20) else { return null_mut() };
    // SAFETY: tamanho maior que zero.
    let p = unsafe { alloc_zeroed(l) };
    if !p.is_null() {
        TODOS.com(|t| t.blocos.insert(p as usize, l.size()));
    }
    p
}

fn tomar_memoria(p: *mut u8) {
    let Some(n) = TODOS.com(|t| t.blocos.remove(&(p as usize))) else {
        panic!("um driver devolveu memória que não era dele: {p:?}");
    };
    // SAFETY: veio de `dar_memoria`, com esta disposição, e acabou de sair da lista.
    unsafe { dealloc(p, disposicao(n).expect("a mesma de antes")) }
}

fn novo<T>() -> *mut T {
    dar_memoria(size_of::<T>()).cast()
}

/// # Safety
/// `t` é nulo ou aponta para um texto contado válido.
unsafe fn ler_largo(t: *const TextoLargo) -> Option<String> {
    // SAFETY: garantido por quem chama.
    unsafe {
        let t = t.as_ref()?;
        if t.letras.is_null() {
            return None;
        }
        String::from_utf16(core::slice::from_raw_parts(t.letras, usize::from(t.bytes / 2))).ok()
    }
}

// --- funções que os drivers importam ---

unsafe extern "win64" fn io_create_device(
    driver: *mut Driver, extra: u32, nome: *const TextoLargo, especie: u32, caracteristicas: u32, _so_um: u8, saida: *mut *mut Dispositivo,
) -> Situacao {
    // SAFETY: o driver passa o texto, ou nulo.
    let nome = unsafe { ler_largo(nome) }.map(|n| n.to_lowercase());
    if nome.as_ref().is_some_and(|n| TODOS.com(|t| t.dispositivos.contains_key(n))) {
        return REPETIDO;
    }
    let d: *mut Dispositivo = dar_memoria(size_of::<Dispositivo>() + extra as usize).cast();
    if d.is_null() {
        return SEM_MEMORIA;
    }
    // SAFETY: memória nova e zerada, do tamanho certo; `driver` e `saida` vêm do driver, que roda
    // como parte do kernel.
    unsafe {
        (*d).tipo = 3;
        (*d).tamanho = (size_of::<Dispositivo>() + extra as usize) as u16;
        (*d).driver = driver;
        (*d).seguinte = (*driver).dispositivos;
        (*d).marcas = MONTANDO;
        (*d).caracteristicas = caracteristicas;
        (*d).especie = especie;
        (*d).andares = 1;
        if extra != 0 {
            (*d).extensao = d.add(1).cast();
        }
        (*driver).dispositivos = d;
        *saida = d;
    }
    if let Some(n) = nome {
        TODOS.com(|t| t.dispositivos.insert(n, d));
    }
    CERTO
}

unsafe extern "win64" fn io_delete_device(d: *mut Dispositivo) {
    // SAFETY: dispositivo criado acima; a lista do driver é percorrida até ele.
    let em_uso = unsafe {
        let mut p = &raw mut (*(*d).driver).dispositivos;
        while !(*p).is_null() && *p != d {
            p = &raw mut (**p).seguinte;
        }
        if *p == d {
            *p = (*d).seguinte;
        }
        (*d).referencias != 0
    };
    TODOS.com(|t| t.dispositivos.retain(|_, x| *x != d));
    // Quem ainda o tem aberto o solta ao fechar.
    if !em_uso {
        tomar_memoria(d.cast());
    }
}

/// `\DosDevices\X` e `\??\X` são o mesmo lugar.
fn arrumar_nome(n: &str) -> String {
    let n = n.to_lowercase();
    match n.strip_prefix("\\dosdevices\\") {
        Some(r) => alloc::format!("\\??\\{r}"),
        None => n,
    }
}

unsafe extern "win64" fn io_create_symbolic_link(de: *const TextoLargo, para: *const TextoLargo) -> Situacao {
    // SAFETY: textos do driver.
    let (Some(de), Some(para)) = (unsafe { ler_largo(de) }, unsafe { ler_largo(para) }) else { return PARAMETRO };
    let de = arrumar_nome(&de);
    TODOS.com(|t| {
        if t.atalhos.contains_key(&de) {
            return REPETIDO;
        }
        t.atalhos.insert(de, para.to_lowercase());
        CERTO
    })
}

unsafe extern "win64" fn io_delete_symbolic_link(de: *const TextoLargo) -> Situacao {
    // SAFETY: texto do driver.
    let Some(de) = (unsafe { ler_largo(de) }) else { return PARAMETRO };
    if TODOS.com(|t| t.atalhos.remove(&arrumar_nome(&de))).is_some() { CERTO } else { NAO_ACHADO }
}

unsafe extern "win64" fn iof_complete_request(p: *mut Pedido, _ajuda: i8) {
    // SAFETY: o pedido é nosso até este ponto; depois dele, o driver não o usa mais.
    let fim = unsafe { ((*p).situacao as Situacao, (*p).informacao) };
    let largado = TODOS.com(|t| {
        let c = t.em_curso.get_mut(&(p as usize)).expect("pedido que não existe, ou terminado duas vezes");
        assert!(c.fim.is_none(), "um driver terminou o mesmo pedido duas vezes");
        c.fim = Some(fim);
        c.largado
    });
    if largado {
        soltar_pedido(p);
        return;
    }
    let evento = TODOS.com(|t| t.em_curso[&(p as usize)].evento);
    processos::com(|x| x.estado.mudar_evento(evento, true)).expect("evento do pedido");
}

unsafe extern "win64" fn nao_atender(_: *mut Dispositivo, p: *mut Pedido) -> Situacao {
    // SAFETY: pedido em curso.
    unsafe {
        (*p).situacao = NAO_ATENDIDO.into();
        (*p).informacao = 0;
        iof_complete_request(p, 0);
    }
    NAO_ATENDIDO
}

unsafe extern "win64" fn rtl_init_unicode_string(t: *mut TextoLargo, letras: *const u16) {
    let mut n = 0u16;
    // SAFETY: `letras` termina em zero, ou é nulo, e `t` é do driver.
    unsafe {
        if !letras.is_null() {
            while n < 0x7ffe && *letras.add(n.into()) != 0 {
                n += 1;
            }
        }
        let lugar = if letras.is_null() { 0 } else { n * 2 + 2 };
        t.write(TextoLargo { bytes: n * 2, lugar, letras });
    }
}

unsafe extern "win64" fn ex_allocate_pool_2(_: u64, n: u64, _: u32) -> *mut u8 {
    dar_memoria(n as usize)
}
unsafe extern "win64" fn ex_allocate_pool_with_tag(_: u32, n: u64, _: u32) -> *mut u8 {
    dar_memoria(n as usize)
}
unsafe extern "win64" fn ex_free_pool_with_tag(p: *mut u8, _: u32) {
    tomar_memoria(p);
}

// Os drivers já rodam sozinhos e sem interrupções; a trava deles só guarda que foi pega.
unsafe extern "win64" fn ke_initialize_spin_lock(t: *mut u64) {
    // SAFETY: trava do driver.
    unsafe { t.write(0) }
}
unsafe extern "win64" fn ke_acquire_spin_lock(t: *mut u64) -> u8 {
    // SAFETY: trava do driver.
    unsafe {
        assert!(t.read() == 0, "um driver pegou duas vezes a mesma trava");
        t.write(1);
    }
    0
}
unsafe extern "win64" fn ke_release_spin_lock(t: *mut u64, _: u8) {
    // SAFETY: trava do driver.
    unsafe { t.write(0) }
}

unsafe extern "win64" fn ps_get_current_process_id() -> u64 {
    processos::com(|x| x.quem().1).into()
}
unsafe extern "win64" fn ps_get_current_thread_id() -> u64 {
    processos::com(|x| x.quem().0).into()
}

unsafe extern "win64" fn ke_bug_check_ex(codigo: u32, a: u64, b: u64, c: u64, d: u64) -> ! {
    panic!("um driver parou o sistema: {codigo:#x} ({a:#x}, {b:#x}, {c:#x}, {d:#x})")
}

unsafe extern "win64" fn copiar(para: *mut u8, de: *const u8, n: usize) -> *mut u8 {
    // SAFETY: o driver garante os dois trechos.
    unsafe { core::ptr::copy(de, para, n) };
    para
}
unsafe extern "win64" fn encher(para: *mut u8, v: i32, n: usize) -> *mut u8 {
    // SAFETY: o driver garante o trecho.
    unsafe { core::ptr::write_bytes(para, v as u8, n) };
    para
}
/// Quantos bytes são iguais no começo.
unsafe extern "win64" fn iguais(a: *const u8, b: *const u8, n: usize) -> usize {
    // SAFETY: o driver garante os dois trechos.
    unsafe { (0..n).find(|i| *a.add(*i) != *b.add(*i)).unwrap_or(n) }
}

// Quantidade variável de argumentos: os quatro primeiros vão para o lugar que a convenção de
// chamada do Windows reserva na pilha, e assim todos ficam em seguida.
global_asm!(
    ".section .text",
    ".globl dbg_print",
    "dbg_print:",
    "mov [rsp + 8], rcx", "mov [rsp + 16], rdx", "mov [rsp + 24], r8", "mov [rsp + 32], r9",
    "lea rcx, [rsp + 8]",
    "sub rsp, 40",
    "call {}",
    "add rsp, 40",
    "ret",
    // O mesmo, com o componente e o nível antes do modelo.
    ".globl dbg_print_ex",
    "dbg_print_ex:",
    "mov [rsp + 8], rcx", "mov [rsp + 16], rdx", "mov [rsp + 24], r8", "mov [rsp + 32], r9",
    "lea rcx, [rsp + 24]",
    "sub rsp, 40",
    "call {}",
    "add rsp, 40",
    "ret",
    sym mostrar,
    sym mostrar,
);

extern "C" {
    fn dbg_print();
    fn dbg_print_ex();
}

/// # Safety
/// `e` é o endereço de um texto do driver, da espécie dada.
unsafe fn ler_texto(qual: Texto, e: u64, maximo: usize) -> String {
    // SAFETY: garantido pelo driver, que escreveu o modelo.
    unsafe {
        let largo = |p: *const u16, n: usize| {
            char::decode_utf16((0..n).map(|i| *p.add(i))).map(|c| c.unwrap_or('?')).collect()
        };
        let curto = |p: *const u8, n: usize| String::from_utf8_lossy(core::slice::from_raw_parts(p, n)).into_owned();
        match qual {
            Texto::Curto => {
                let p = e as *const u8;
                curto(p, (0..maximo).find(|i| *p.add(*i) == 0).unwrap_or(maximo))
            }
            Texto::Largo => {
                let p = e as *const u16;
                largo(p, (0..maximo).find(|i| *p.add(*i) == 0).unwrap_or(maximo))
            }
            Texto::ContadoCurto | Texto::ContadoLargo => {
                let t = &*(e as *const TextoLargo);
                if qual == Texto::ContadoLargo {
                    largo(t.letras, usize::from(t.bytes / 2).min(maximo))
                } else {
                    curto(t.letras.cast(), usize::from(t.bytes).min(maximo))
                }
            }
        }
    }
}

unsafe extern "win64" fn mostrar(argumentos: *const u64) -> Situacao {
    let mut i = 0;
    // SAFETY: o modelo termina em zero e diz quantos argumentos há depois dele.
    let t = unsafe {
        let modelo = *argumentos as *const u8;
        let n = (0..4096).find(|i| *modelo.add(*i) == 0).unwrap_or(4096);
        let proximo = || {
            i += 1;
            *argumentos.add(i)
        };
        pe::formatar(core::slice::from_raw_parts(modelo, n), proximo, |q, e, m| ler_texto(q, e, m))
    };
    for linha in t.lines() {
        diga!("[driver] {linha}");
    }
    CERTO
}

/// Endereço de uma função do kernel do Windows que sabemos imitar.
fn funcao(nome: &str) -> Option<u64> {
    let f: *const () = match nome {
        "IoCreateDevice" => io_create_device as *const (),
        "IoDeleteDevice" => io_delete_device as *const (),
        "IoCreateSymbolicLink" => io_create_symbolic_link as *const (),
        "IoDeleteSymbolicLink" => io_delete_symbolic_link as *const (),
        "IofCompleteRequest" | "IoCompleteRequest" => iof_complete_request as *const (),
        "RtlInitUnicodeString" => rtl_init_unicode_string as *const (),
        "ExAllocatePool2" => ex_allocate_pool_2 as *const (),
        "ExAllocatePoolWithTag" => ex_allocate_pool_with_tag as *const (),
        "ExFreePoolWithTag" => ex_free_pool_with_tag as *const (),
        "ExFreePool" => ex_free_pool_with_tag as *const (),
        "KeInitializeSpinLock" => ke_initialize_spin_lock as *const (),
        "KeAcquireSpinLockRaiseToDpc" => ke_acquire_spin_lock as *const (),
        "KeReleaseSpinLock" => ke_release_spin_lock as *const (),
        "PsGetCurrentProcessId" => ps_get_current_process_id as *const (),
        "PsGetCurrentThreadId" => ps_get_current_thread_id as *const (),
        "KeBugCheckEx" => ke_bug_check_ex as *const (),
        "memcpy" | "memmove" | "RtlCopyMemory" | "RtlMoveMemory" => copiar as *const (),
        "memset" => encher as *const (),
        "RtlCompareMemory" => iguais as *const (),
        "DbgPrint" => dbg_print as *const (),
        "DbgPrintEx" => dbg_print_ex as *const (),
        _ => return None,
    };
    Some(f as u64)
}

// --- carga ---

fn mapear_imagem(i: &Imagem, base: u64) -> Result<(), Erro> {
    let paginas = i.bytes.len() as u64 / PAGINA;
    for n in 0..paginas {
        let secao = i.secoes.iter().find(|s| (s.inicio as u64 / PAGINA..s.inicio as u64 / PAGINA + u64::from(s.paginas)).contains(&n));
        // Os cabeçalhos e os vãos só se leem.
        let bits = match secao {
            Some(s) => (if s.gravavel { GRAVAVEL } else { 0 }) | (if s.executavel { 0 } else { NAO_EXECUTAVEL }),
            None => NAO_EXECUTAVEL,
        };
        let de = &i.bytes[(n * PAGINA) as usize..((n + 1) * PAGINA) as usize];
        let coube = memoria::com(|g| {
            let q = g.quadro_de_usuario()?;
            // SAFETY: quadro novo, no espelho, e uma página inteira de dados.
            unsafe { core::ptr::copy_nonoverlapping(de.as_ptr(), espelho(q), PAGINA as usize) };
            let raiz = g.raiz;
            if mapear(g, raiz, base + n * PAGINA, q, bits).is_err() {
                g.devolver(q);
                return None;
            }
            Some(())
        });
        if coube.is_none() {
            desmapear_imagem(base, n);
            return Err(Erro::SemMemoria);
        }
    }
    Ok(())
}

/// Os endereços não são usados de novo, então uma tradução esquecida em outro processador não
/// alcança a imagem de ninguém.
fn desmapear_imagem(base: u64, paginas: u64) {
    memoria::com(|g| {
        for e in (0..paginas).map(|n| base + n * PAGINA) {
            let raiz = g.raiz;
            let q = desmapear(g, raiz, e).expect("página da imagem");
            cpu::esquecer_pagina(e);
            g.devolver(q);
        }
    });
}

/// Carrega e inicia. `Ok(Err)` traz a situação com que o próprio driver recusou.
fn carregar(nome: String, bytes: &[u8]) -> Result<Result<(), Situacao>, Erro> {
    let recusado = |e| {
        diga!("[kernel] driver {nome} recusado: {e:?}");
        Erro::NaoSuportado
    };
    let mut i = Imagem::ler(bytes).map_err(recusado)?;
    for f in core::mem::take(&mut i.importadas) {
        let conhecida = matches!(&*f.modulo, "ntoskrnl.exe" | "hal.dll").then(|| funcao(&f.nome)).flatten();
        let Some(e) = conhecida else {
            diga!("[kernel] driver {nome} recusado: falta {} de {}", f.nome, f.modulo);
            return Err(Erro::NaoEncontrado);
        };
        i.ligar(f.onde, e);
    }
    let paginas = i.bytes.len() as u64 / PAGINA;
    let base = TODOS.com(|t| {
        if t.drivers.contains_key(&nome) {
            return Err(Erro::Ocupado);
        }
        if t.drivers.len() == MAXIMO_DRIVERS {
            return Err(Erro::Limite);
        }
        let base = t.proxima_imagem;
        // Uma página vazia entre as imagens.
        t.proxima_imagem += (paginas + 1) * PAGINA;
        Ok(base)
    })?;
    i.mudar_para(base).map_err(recusado)?;
    mapear_imagem(&i, base)?;
    let objeto: *mut Driver = novo();
    if objeto.is_null() {
        desmapear_imagem(base, paginas);
        return Err(Erro::SemMemoria);
    }
    let largo: Vec<u16> = alloc::format!("\\Driver\\{nome}").encode_utf16().collect();
    let chave: Vec<u16> =
        alloc::format!("\\Registry\\Machine\\System\\CurrentControlSet\\Services\\{nome}").encode_utf16().collect();
    let contado = |v: &Vec<u16>| {
        let n = v.len() as u16 * 2;
        TextoLargo { bytes: n, lugar: n, letras: v.as_ptr() }
    };
    let onde = contado(&chave);
    let entrada = base + u64::from(i.entrada);
    // SAFETY: memória nova e zerada; os textos ficam vivos enquanto o driver existir.
    unsafe {
        (*objeto).tipo = 4;
        (*objeto).tamanho = size_of::<Driver>() as i16;
        (*objeto).inicio = base;
        (*objeto).bytes = i.bytes.len() as u32;
        (*objeto).nome = contado(&largo);
        (*objeto).iniciar = entrada;
        (*objeto).funcoes = [Some(nao_atender); 28];
    }
    TODOS.com(|t| t.drivers.insert(nome.clone(), Carregado { objeto, nome: largo, base, paginas }));
    // SAFETY: a entrada foi conferida: fica em um trecho executável da imagem que montamos. O que
    // o driver faz daí em diante é por conta de quem tinha o privilégio de o carregar.
    let r = no_driver(|| unsafe {
        let f: unsafe extern "win64" fn(*mut Driver, *const TextoLargo) -> Situacao =
            core::mem::transmute::<u64, _>(entrada);
        f(objeto, &onde)
    });
    // SAFETY: a lista é do driver que acabou de rodar.
    unsafe {
        let mut d = (*objeto).dispositivos;
        while !d.is_null() {
            (*d).marcas &= !MONTANDO;
            d = (*d).seguinte;
        }
    }
    // Só o bit mais alto diz que falhou.
    if r >> 31 != 0 {
        largar(&nome);
        return Ok(Err(r));
    }
    diga!("[kernel] driver {nome} carregado");
    Ok(Ok(()))
}

fn largar(nome: &str) {
    let Some(c) = TODOS.com(|t| t.drivers.remove(nome)) else { return };
    // SAFETY: driver fora da lista e sem dispositivos abertos; os que sobraram são desfeitos.
    unsafe {
        while !(*c.objeto).dispositivos.is_null() {
            io_delete_device((*c.objeto).dispositivos);
        }
    }
    tomar_memoria(c.objeto.cast());
    desmapear_imagem(c.base, c.paginas);
    drop(c.nome);
}

fn descarregar(nome: &str) -> Result<(), Erro> {
    let objeto = TODOS.com(|t| t.drivers.get(nome).map(|c| c.objeto)).ok_or(Erro::NaoEncontrado)?;
    let em_uso = TODOS.com(|t| {
        // SAFETY: dispositivos abertos existem até fechar.
        t.abertos.values().any(|a| unsafe { (*a.dispositivo).driver } == objeto)
    });
    if em_uso {
        return Err(Erro::Ocupado);
    }
    // SAFETY: driver carregado; sem esta função ele não aceita sair.
    let f = unsafe { (*objeto).descarregar }.ok_or(Erro::NaoSuportado)?;
    // SAFETY: função do driver, que ainda está inteiro.
    no_driver(|| unsafe { f(objeto) });
    largar(nome);
    diga!("[kernel] driver {nome} descarregado");
    Ok(())
}

// --- pedidos ---

fn novo_pedido(d: *mut Dispositivo, arquivo: *mut ArquivoAberto, funcao: u8, parametros: [u64; 4], copia: usize, aberto: Option<u32>) -> Option<*mut Pedido> {
    // SAFETY: dispositivo aberto, ou ainda não fechado.
    let andares = unsafe { (*d).andares }.clamp(1, 32);
    let p: *mut Pedido = dar_memoria(size_of::<Pedido>() + (andares as usize + 1) * size_of::<Andar>()).cast();
    if p.is_null() {
        return None;
    }
    let b = if copia == 0 { null_mut() } else { dar_memoria(copia) };
    if copia != 0 && b.is_null() {
        tomar_memoria(p.cast());
        return None;
    }
    // SAFETY: memória nova e zerada, com lugar para os andares e mais um.
    unsafe {
        let andar = p.add(1).cast::<Andar>().add(andares as usize - 1);
        (*andar).funcao = funcao;
        (*andar).parametros = parametros;
        (*andar).dispositivo = d;
        (*andar).arquivo = arquivo;
        (*p).tipo = 6;
        (*p).tamanho = (size_of::<Pedido>() + andares as usize * size_of::<Andar>()) as u16;
        (*p).copia = b;
        (*p).de_quem = 1;
        (*p).andares = andares;
        (*p).andar = andares;
        (*p).atual = andar;
        (*p).arquivo = arquivo;
    }
    let (evento, thread) =
        processos::com(|x| (x.estado.criar_solto(Tipo::Evento { sinal: false, manual: true }), x.quem().0));
    TODOS.com(|t| {
        if let Some(a) = aberto.and_then(|n| t.abertos.get_mut(&n)) {
            a.pedidos += 1;
        }
        t.em_curso.insert(p as usize, EmCurso { evento, thread, aberto, fim: None, largado: false, copia })
    });
    Some(p)
}

fn soltar_pedido(p: *mut Pedido) {
    let c = TODOS.com(|t| {
        let c = t.em_curso.remove(&(p as usize)).expect("pedido em curso");
        if let Some(a) = c.aberto.and_then(|n| t.abertos.get_mut(&n)) {
            a.pedidos -= 1;
            TEM.store(true, Relaxed);
        }
        c
    });
    processos::com(|x| x.estado.soltar(c.evento));
    if c.copia != 0 {
        // SAFETY: a cópia foi posta por `novo_pedido` e o driver não a troca.
        tomar_memoria(unsafe { (*p).copia });
    }
    tomar_memoria(p.cast());
}

/// Entrega ao driver e espera o fim. Com `ate`, devolve só depois; sem, larga o que demorar.
fn entregar(d: *mut Dispositivo, p: *mut Pedido, espera: bool) -> Option<(Situacao, u64)> {
    // SAFETY: dispositivo e pedido vivos; toda função da tabela é válida desde a carga.
    let r = no_driver(|| unsafe {
        let f = (*(*d).driver).funcoes[usize::from((*(*p).atual).funcao)];
        f.expect("toda função tem um valor")(d, p)
    });
    let (fim, evento) = TODOS.com(|t| {
        let c = t.em_curso.get_mut(&(p as usize)).expect("pedido em curso");
        if c.fim.is_none() && !espera {
            c.largado = true;
        }
        (c.fim, c.evento)
    });
    assert!(fim.is_some() || r == PENDENTE, "um driver devolveu {r:#x} sem terminar o pedido");
    if fim.is_some() || !espera {
        return fim;
    }
    // Se esta thread for encerrada aqui, `thread_acabou` cuida do pedido.
    processos::dormir(evento, None);
    TODOS.com(|t| t.em_curso[&(p as usize)].fim)
}

/// Pedido sem dados: abrir, limpar e fechar.
fn avisar(d: *mut Dispositivo, a: *mut ArquivoAberto, funcao: u8) -> Situacao {
    let Some(p) = novo_pedido(d, a, funcao, [0; 4], 0, None) else { return SEM_MEMORIA };
    match entregar(d, p, funcao == CRIAR) {
        Some((s, _)) => {
            soltar_pedido(p);
            s
        }
        None => PENDENTE,
    }
}

fn abrir(p: Id, nome: String) -> Result<Result<u64, Situacao>, Erro> {
    let n = arrumar_nome(&nome);
    drop(nome);
    let d = TODOS.com(|t| {
        let n = t.atalhos.get(&n).unwrap_or(&n);
        t.dispositivos.get(n).copied()
    });
    // Nada pode ficar na pilha: a thread pode ser encerrada enquanto o driver pensa.
    drop(n);
    let d = d.ok_or(Erro::NaoEncontrado)?;
    let a: *mut ArquivoAberto = novo();
    if a.is_null() {
        return Err(Erro::SemMemoria);
    }
    // SAFETY: memória nova; o dispositivo está na lista.
    unsafe {
        (*a).tipo = 5;
        (*a).tamanho = size_of::<ArquivoAberto>() as i16;
        (*a).dispositivo = d;
        (*d).referencias += 1;
    }
    let s = avisar(d, a, CRIAR);
    if s >> 31 != 0 {
        soltar_aberto(d, a);
        return Ok(Err(s));
    }
    let numero = TODOS.com(|t| {
        let n = t.proximo;
        t.proximo += 1;
        t.abertos.insert(n, Aberto { dispositivo: d, arquivo: a, pedidos: 0, limpo: false });
        n
    });
    let r = processos::com(|x| {
        let o = x.estado.criar_solto(Tipo::Dispositivo(numero));
        let r = x.estado.abrir(p, o, Tipo::Dispositivo(numero).mapa().tudo, false);
        x.estado.soltar(o);
        r
    });
    if r.is_err() {
        fechou(numero);
        atender_fechados();
    }
    r.map(|h| Ok(h.into()))
}

fn soltar_aberto(d: *mut Dispositivo, a: *mut ArquivoAberto) {
    tomar_memoria(a.cast());
    // SAFETY: a conta mantém o dispositivo vivo até aqui.
    let sobrou = unsafe {
        (*d).referencias -= 1;
        (*d).referencias == 0 && !na_lista(d)
    };
    if sobrou {
        tomar_memoria(d.cast());
    }
}

/// # Safety
/// `d` é um dispositivo de um driver carregado.
unsafe fn na_lista(d: *mut Dispositivo) -> bool {
    // SAFETY: garantido por quem chama.
    unsafe {
        let mut p = (*(*d).driver).dispositivos;
        while !p.is_null() && p != d {
            p = (*p).seguinte;
        }
        p == d
    }
}

/// Algo para `atender_fechados` fazer.
static TEM: AtomicBool = AtomicBool::new(false);

/// O último handle se foi. O driver só fica sabendo quando o kernel não estiver no meio de nada.
pub fn fechou(numero: u32) {
    TODOS.com(|t| t.fechados.push(numero));
    TEM.store(true, Relaxed);
}

/// Ninguém mais espera os pedidos dela.
pub fn thread_acabou(t: Id) {
    TODOS.com(|x| {
        if x.em_curso.values().any(|c| c.thread == t) {
            x.mortas.push(t);
            TEM.store(true, Relaxed);
        }
    });
}

/// Chamada no fim de cada chamada de programa.
pub fn atender_fechados() {
    if !TEM.swap(false, Relaxed) {
        return;
    }
    let mortas = TODOS.com(|t| core::mem::take(&mut t.mortas));
    for m in mortas {
        let prontos: Vec<usize> = TODOS.com(|t| {
            let dela = t.em_curso.iter_mut().filter(|(_, c)| c.thread == m);
            dela.filter_map(|(p, c)| {
                c.largado = true;
                c.fim.is_some().then_some(*p)
            })
            .collect()
        });
        prontos.into_iter().for_each(|p| soltar_pedido(p as *mut Pedido));
    }
    // Primeiro o driver sabe que ninguém mais usa a abertura; só quando devolver os pedidos dela
    // é que ela acaba.
    while let Some((d, a)) = TODOS.com(|t| {
        let sujo = t.fechados.iter().find(|n| t.abertos.get(n).is_some_and(|a| !a.limpo))?;
        let a = t.abertos.get_mut(sujo)?;
        a.limpo = true;
        Some((a.dispositivo, a.arquivo))
    }) {
        avisar(d, a, LIMPAR);
    }
    while let Some(a) = TODOS.com(|t| {
        let i = t.fechados.iter().position(|n| t.abertos.get(n).is_some_and(|a| a.pedidos == 0))?;
        let n = t.fechados.swap_remove(i);
        t.abertos.remove(&n)
    }) {
        avisar(a.dispositivo, a.arquivo, FECHAR);
        soltar_aberto(a.dispositivo, a.arquivo);
    }
}

/// O que um programa pede a um driver.
struct Operacao {
    funcao: u8,
    codigo: u32,
    entrada: (u64, u64),
    saida: (u64, u64),
    posicao: u64,
}

fn operar(h: u64, o: Operacao) -> Result<Result<u64, Situacao>, Erro> {
    if o.entrada.1 > MAIOR_PEDIDO || o.saida.1 > MAIOR_PEDIDO {
        return Err(Erro::Parametro);
    }
    let (quem, numero, dados) = processos::com(|x| {
        let (_, p) = x.quem();
        let ob = x.estado.handle(p, handle(h)?)?.objeto;
        let Some(&Tipo::Dispositivo(n)) = x.estado.tipo(ob) else { return Err(Erro::TipoErrado) };
        let mut v = alloc::vec![0; o.entrada.1 as usize];
        x.copiar_do_usuario(p, o.entrada.0, &mut v)?;
        // O lugar da resposta é conferido antes, para o driver não trabalhar à toa.
        conferir_saida(x, p, o.saida)?;
        Ok((p, n, v))
    })?;
    let (d, a) = TODOS.com(|t| {
        let a = t.abertos.get(&numero).ok_or(Erro::HandleInvalido)?;
        Ok::<_, Erro>((a.dispositivo, a.arquivo))
    })?;
    // SAFETY: a abertura mantém o dispositivo vivo.
    let marcas = unsafe { (*d).marcas };
    // Só a cópia pelo kernel está pronta: nos pedidos de controle, o método é o fim do código.
    let com_copia = if o.funcao == CONTROLE { o.codigo & 3 == 0 } else { marcas & COM_COPIA != 0 && marcas & DIRETO == 0 };
    if !com_copia {
        return Err(Erro::NaoSuportado);
    }
    let parametros = match o.funcao {
        CONTROLE => [o.saida.1, o.entrada.1, o.codigo.into(), 0],
        GRAVAR => [o.entrada.1, 0, o.posicao, 0],
        _ => [o.saida.1, 0, o.posicao, 0],
    };
    let lugar = o.entrada.1.max(o.saida.1) as usize;
    let p = novo_pedido(d, a, o.funcao, parametros, lugar, Some(numero)).ok_or(Erro::SemMemoria)?;
    if lugar != 0 {
        // SAFETY: a cópia tem lugar para a entrada inteira.
        unsafe { core::ptr::copy_nonoverlapping(dados.as_ptr(), (*p).copia, dados.len()) };
    }
    drop(dados);
    let (s, n) = entregar(d, p, true).expect("esperou o fim");
    // A resposta volta também com um aviso, que tem os dois bits de cima em 10.
    let mut r = Ok(());
    if s >> 30 != 3 && o.saida.1 != 0 {
        let n = n.min(o.saida.1) as usize;
        // SAFETY: a cópia tem lugar para a saída inteira e é zerada antes do uso.
        let b = unsafe { core::slice::from_raw_parts((*p).copia, n) };
        r = processos::com(|x| x.copiar_ao_usuario(quem, o.saida.0, b));
    }
    soltar_pedido(p);
    r?;
    Ok(if s >> 31 != 0 { Err(s) } else { Ok(n) })
}

fn conferir_saida(x: &mut Exec, p: Id, (e, n): (u64, u64)) -> Result<(), Erro> {
    if n == 0 {
        return Ok(());
    }
    let fim = e.checked_add(n).filter(|f| *f <= FIM_DO_USUARIO).ok_or(Erro::MemoriaInvalida)?;
    let paginas = (e / PAGINA..=(fim - 1) / PAGINA).map(|i| (i * PAGINA).max(e));
    for i in paginas {
        x.tocar(p, x.pilha_atual(), i, basculante_comum::regioes::Acesso::Gravar).map_err(|_| Erro::MemoriaInvalida)?;
    }
    Ok(())
}

/// Situação do driver no bit 62 em diante: o programa separa a dele dos erros do kernel.
fn resultado(r: Result<u64, Situacao>) -> u64 {
    match r {
        Ok(v) => v,
        Err(s) => 1 << 62 | u64::from(s),
    }
}

/// Chamadas 147 (carregar), 148 (descarregar) e 149 (abrir e usar).
pub fn atender(numero: u64, [a, b, c, d, _]: [u64; 5]) -> Result<u64, Erro> {
    if numero != 149 {
        processos::com(|x| {
            let (_, p) = x.quem();
            x.estado.tem_privilegio(p, PRIVILEGIO_CARREGAR)
        })?;
        let nome = crate::chamadas::nome(a, b)?.ok_or(Erro::Parametro)?.to_lowercase();
        if !nome.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-') {
            return Err(Erro::Parametro);
        }
        if numero == 148 {
            return descarregar(&nome).map(|()| 0);
        }
        if d > 16 << 20 {
            return Err(Erro::Parametro);
        }
        let mut v = alloc::vec![0; d as usize];
        processos::com(|x| {
            let (_, p) = x.quem();
            x.copiar_do_usuario(p, c, &mut v)
        })?;
        return carregar(nome, &v).map(|r| resultado(r.map(|()| 0)));
    }
    let r = if a == 0 {
        // Abrir: nome e tamanho.
        let nome = crate::chamadas::nome(b, c)?.ok_or(Erro::Parametro)?;
        let p = processos::com(|x| x.quem().1);
        abrir(p, nome)?
    } else {
        // Usar: handle, função, código ou posição, e onde estão a entrada e a saída.
        let v = crate::chamadas::ler_bytes(d, 32)?;
        let n = |i: usize| u64::from_le_bytes(v[i * 8..i * 8 + 8].try_into().expect("oito"));
        let funcao = match a {
            1 => CONTROLE,
            2 => LER,
            3 => GRAVAR,
            _ => return Err(Erro::Parametro),
        };
        let (entrada, saida) = ((n(0), n(1)), (n(2), n(3)));
        drop(v);
        operar(b, Operacao { funcao, codigo: c as u32, entrada, saida, posicao: c })?
    };
    Ok(resultado(r))
}
