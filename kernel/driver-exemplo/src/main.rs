//! Um driver pequeno e completo, só com funções e estruturas da documentação pública do WDM.
//! Guarda o que lhe escrevem, devolve textos ao contrário e segura um pedido até outro o soltar.
#![no_std]
#![no_main]
#![allow(non_snake_case, clippy::missing_safety_doc)]

use core::ffi::c_void;
use core::ptr::{null_mut, read_volatile};

type NtStatus = i32;
const STATUS_SUCCESS: NtStatus = 0;
const STATUS_PENDING: NtStatus = 0x103;
const STATUS_INVALID_DEVICE_REQUEST: NtStatus = 0xc000_0010u32 as i32;
const STATUS_BUFFER_TOO_SMALL: NtStatus = 0xc000_0023u32 as i32;
const STATUS_DEVICE_BUSY: NtStatus = 0x8000_0011u32 as i32;
const DO_BUFFERED_IO: u32 = 4;
const POOL_FLAG_NON_PAGED: u64 = 0x40;

/// CTL_CODE(FILE_DEVICE_UNKNOWN, 0x800 + n, METHOD_BUFFERED, FILE_ANY_ACCESS).
const AO_CONTRARIO: u32 = 0x22_2000;
const ESPERAR: u32 = 0x22_2004;
const SOLTAR: u32 = 0x22_2008;

#[repr(C)]
struct UnicodeString {
    length: u16,
    maximum: u16,
    buffer: *const u16,
}

/// Campos fora do que usamos ficam como espaço.
#[repr(C)]
struct DriverObject {
    _inicio: [u64; 13],
    unload: Option<unsafe extern "system" fn(*mut DriverObject)>,
    major: [Option<unsafe extern "system" fn(*mut DeviceObject, *mut Irp) -> NtStatus>; 28],
}

#[repr(C)]
struct DeviceObject {
    _inicio: [u64; 6],
    flags: u32,
    _caracteristicas: u32,
    _vpb: u64,
    extension: *mut Extensao,
}

#[repr(C)]
struct Irp {
    _inicio: [u64; 3],
    system_buffer: *mut u8,
    _lista: [u64; 2],
    status: NtStatus,
    _espaco: u32,
    information: u64,
    _meio: [u64; 15],
    stack: *mut IoStackLocation,
}

#[repr(C)]
struct IoStackLocation {
    major: u8,
    minor: u8,
    flags: u8,
    control: u8,
    _espaco: u32,
    /// Leitura e gravação: tamanho. Controle: tamanho da saída.
    tamanho: u32,
    _p1: u32,
    entrada: u32,
    _p2: u32,
    codigo: u32,
    _p3: u32,
}

#[link(name = "ntoskrnl.exe", kind = "raw-dylib", modifiers = "+verbatim")]
extern "system" {
    fn IoCreateDevice(d: *mut DriverObject, extra: u32, nome: *const UnicodeString, tipo: u32, marcas: u32, so_um: u8, saida: *mut *mut DeviceObject) -> NtStatus;
    fn IoDeleteDevice(d: *mut DeviceObject);
    fn IoCreateSymbolicLink(de: *const UnicodeString, para: *const UnicodeString) -> NtStatus;
    fn IoDeleteSymbolicLink(de: *const UnicodeString) -> NtStatus;
    fn IofCompleteRequest(p: *mut Irp, ajuda: i8);
    fn RtlInitUnicodeString(t: *mut UnicodeString, de: *const u16);
    fn ExAllocatePool2(marcas: u64, n: usize, etiqueta: u32) -> *mut c_void;
    fn ExFreePoolWithTag(p: *mut c_void, etiqueta: u32);
}
#[link(name = "ntoskrnl.exe", kind = "raw-dylib", modifiers = "+verbatim")]
extern "C" {
    fn DbgPrint(modelo: *const u8, ...) -> u32;
    // O compilador as chama por conta própria; todo driver as tem do kernel.
    #[allow(dead_code)]
    fn memcpy(para: *mut c_void, de: *const c_void, n: usize) -> *mut c_void;
    #[allow(dead_code)]
    fn memmove(para: *mut c_void, de: *const c_void, n: usize) -> *mut c_void;
    #[allow(dead_code)]
    fn memset(para: *mut c_void, v: i32, n: usize) -> *mut c_void;
    fn KeBugCheckEx(codigo: u32, a: usize, b: usize, c: usize, d: usize) -> !;
}

const ETIQUETA: u32 = u32::from_le_bytes(*b"ocE ");
const LUGAR: usize = 256;

#[repr(C)]
struct Extensao {
    guardado: *mut u8,
    tamanho: usize,
    esperando: *mut Irp,
    aberturas: u32,
}

const fn largo<const N: usize>(t: &[u8; N]) -> [u16; N] {
    let mut r = [0; N];
    let mut i = 0;
    while i < N {
        r[i] = t[i] as u16;
        i += 1;
    }
    r
}
static NOME: [u16; 12] = largo(b"\\Device\\Eco\0");
static ATALHO: [u16; 16] = largo(b"\\DosDevices\\Eco\0");
/// Um ponteiro na área de dados, para a realocação ter o que acertar.
static MENSAGEM: &[u8] = b"eco: %s de %wZ, %d abertura(s), 0x%08X\n\0";

unsafe fn contado(t: &'static [u16]) -> UnicodeString {
    let mut u = UnicodeString { length: 0, maximum: 0, buffer: null_mut() };
    unsafe { RtlInitUnicodeString(&mut u, t.as_ptr()) };
    u
}

unsafe fn terminar(p: *mut Irp, status: NtStatus, n: usize) -> NtStatus {
    unsafe {
        (*p).status = status;
        (*p).information = n as u64;
        IofCompleteRequest(p, 0);
    }
    status
}

unsafe extern "system" fn abrir_e_fechar(d: *mut DeviceObject, p: *mut Irp) -> NtStatus {
    unsafe {
        let e = &mut *(*d).extension;
        match (*(*p).stack).major {
            0 => e.aberturas += 1,
            // Quem esperava não pode ficar preso depois que o programa se foi.
            _ if !e.esperando.is_null() => {
                terminar(core::mem::replace(&mut e.esperando, null_mut()), STATUS_SUCCESS, 0);
            }
            _ => {}
        }
        terminar(p, STATUS_SUCCESS, 0)
    }
}

unsafe extern "system" fn gravar(d: *mut DeviceObject, p: *mut Irp) -> NtStatus {
    unsafe {
        let e = &mut *(*d).extension;
        let n = (*(*p).stack).tamanho as usize;
        if n > LUGAR {
            return terminar(p, STATUS_BUFFER_TOO_SMALL, 0);
        }
        core::ptr::copy_nonoverlapping((*p).system_buffer, e.guardado, n);
        e.tamanho = n;
        terminar(p, STATUS_SUCCESS, n)
    }
}

unsafe extern "system" fn ler(d: *mut DeviceObject, p: *mut Irp) -> NtStatus {
    unsafe {
        let e = &mut *(*d).extension;
        let n = e.tamanho.min((*(*p).stack).tamanho as usize);
        core::ptr::copy_nonoverlapping(e.guardado, (*p).system_buffer, n);
        terminar(p, STATUS_SUCCESS, n)
    }
}

unsafe extern "system" fn controlar(d: *mut DeviceObject, p: *mut Irp) -> NtStatus {
    unsafe {
        let e = &mut *(*d).extension;
        let s = &mut *(*p).stack;
        let (n, saida) = (s.entrada as usize, s.tamanho as usize);
        match s.codigo {
            AO_CONTRARIO if saida < n => terminar(p, STATUS_BUFFER_TOO_SMALL, 0),
            AO_CONTRARIO => {
                core::slice::from_raw_parts_mut((*p).system_buffer, n).reverse();
                terminar(p, STATUS_SUCCESS, n)
            }
            ESPERAR if !e.esperando.is_null() => terminar(p, STATUS_DEVICE_BUSY, 0),
            ESPERAR => {
                // IoMarkIrpPending.
                s.control |= 1;
                e.esperando = p;
                STATUS_PENDING
            }
            SOLTAR => {
                let outro = core::mem::replace(&mut e.esperando, null_mut());
                if outro.is_null() {
                    return terminar(p, STATUS_INVALID_DEVICE_REQUEST, 0);
                }
                let cabe = n.min((*(*outro).stack).tamanho as usize);
                core::ptr::copy_nonoverlapping((*p).system_buffer, (*outro).system_buffer, cabe);
                terminar(outro, STATUS_SUCCESS, cabe);
                terminar(p, STATUS_SUCCESS, 0)
            }
            _ => terminar(p, STATUS_INVALID_DEVICE_REQUEST, 0),
        }
    }
}

unsafe extern "system" fn sair(driver: *mut DriverObject) {
    unsafe {
        let d = (*driver)._inicio[1] as *mut DeviceObject;
        let _ = IoDeleteSymbolicLink(&contado(&ATALHO));
        let nome = contado(&NOME);
        DbgPrint(MENSAGEM.as_ptr(), b"adeus\0".as_ptr(), &raw const nome, (*(*d).extension).aberturas, 0xbeefu32);
        ExFreePoolWithTag((*(*d).extension).guardado.cast(), ETIQUETA);
        IoDeleteDevice(d);
    }
}

#[no_mangle]
unsafe extern "system" fn DriverEntry(driver: *mut DriverObject, registro: *const UnicodeString) -> NtStatus {
    unsafe {
        DbgPrint(b"eco: chave %wZ\n\0".as_ptr(), registro);
        let nome = contado(&NOME);
        let mut d = null_mut();
        let r = IoCreateDevice(driver, size_of::<Extensao>() as u32, &nome, 0x22, 0, 0, &mut d);
        if r < 0 {
            return r;
        }
        let r = IoCreateSymbolicLink(&contado(&ATALHO), &nome);
        if r < 0 {
            IoDeleteDevice(d);
            return r;
        }
        (*(*d).extension).guardado = ExAllocatePool2(POOL_FLAG_NON_PAGED, LUGAR, ETIQUETA).cast();
        (*d).flags |= DO_BUFFERED_IO;
        (*driver).unload = Some(sair);
        for i in [0, 2, 18] {
            (*driver).major[i] = Some(abrir_e_fechar);
        }
        (*driver).major[3] = Some(ler);
        (*driver).major[4] = Some(gravar);
        (*driver).major[14] = Some(controlar);
        DbgPrint(read_volatile(&MENSAGEM).as_ptr(), b"ola\0".as_ptr(), &raw const nome, 0u32, 0x22u32);
        STATUS_SUCCESS
    }
}

#[panic_handler]
fn panico(_: &core::panic::PanicInfo) -> ! {
    // MANUALLY_INITIATED_CRASH.
    unsafe { KeBugCheckEx(0xe2, 0, 0, 0, 0) }
}
