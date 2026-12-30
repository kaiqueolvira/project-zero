//! O pouco da UEFI que usamos, descrito a partir da especificação UEFI 2.10.
//!
//! Campos que não usamos viram espaço reservado, na mesma posição.

use core::ffi::c_void;

pub type Handle = *mut c_void;
pub type Status = usize;
pub const ERRO: Status = 1 << 63;
pub const NAO_ENCONTRADO: Status = ERRO | 14;
pub const PARAMETRO_INVALIDO: Status = ERRO | 2;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Guid(pub u32, pub u16, pub u16, pub [u8; 8]);

pub const IMAGEM_CARREGADA: Guid =
    Guid(0x5b1b31a1, 0x9562, 0x11d2, [0x8e, 0x3f, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b]);
pub const SISTEMA_DE_ARQUIVOS: Guid =
    Guid(0x964e5b22, 0x6459, 0x11d2, [0x8e, 0x39, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b]);
pub const SAIDA_GRAFICA: Guid =
    Guid(0x9042a9de, 0x23dc, 0x4a38, [0x96, 0xfb, 0x7a, 0xde, 0xd0, 0x80, 0x51, 0x6a]);
pub const ACPI_2: Guid =
    Guid(0x8868e871, 0xe4f1, 0x11d3, [0xbc, 0x22, 0x00, 0x80, 0xc7, 0x3c, 0x88, 0x81]);

/// Seção 4.3.
#[repr(C)]
pub struct TabelaSistema {
    _cabecalho: [u64; 3],
    _fabricante: usize,
    _revisao: usize,
    _handle_entrada: Handle,
    pub entrada: *mut Teclado,
    _handle_saida: Handle,
    pub saida: *mut Texto,
    _handle_erro: Handle,
    _erro: usize,
    pub execucao: *const Execucao,
    pub boot: *mut Servicos,
    pub total_tabelas: usize,
    pub tabelas: *const TabelaExtra,
}

#[repr(C)]
pub struct TabelaExtra {
    pub guid: Guid,
    pub endereco: u64,
}

/// Seção 12.3.
#[repr(C)]
pub struct Teclado {
    _reiniciar: usize,
    pub ler: unsafe extern "efiapi" fn(*mut Teclado, *mut Tecla) -> Status,
}

#[repr(C)]
#[derive(Default)]
pub struct Tecla {
    pub codigo: u16,
    pub letra: u16,
}

/// Seção 12.4.
#[repr(C)]
pub struct Texto {
    _reiniciar: usize,
    pub escrever: unsafe extern "efiapi" fn(*mut Texto, *const u16) -> Status,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Descritor {
    pub tipo: u32,
    _espaco: u32,
    pub inicio: u64,
    _virtual: u64,
    pub paginas: u64,
    _atributos: u64,
}

pub const TIPO_BOOT_DADOS: u32 = 2;

/// Seção 7: serviços de boot.
#[repr(C)]
pub struct Servicos {
    _cabecalho: [u64; 3],
    _prioridade: [usize; 2],
    /// Forma (0 = qualquer endereço), tipo, páginas, endereço.
    pub alocar_paginas: unsafe extern "efiapi" fn(u32, u32, usize, *mut u64) -> Status,
    _liberar_paginas: usize,
    /// Tamanho, mapa, chave, tamanho do descritor, versão.
    pub mapa_memoria: unsafe extern "efiapi" fn(
        *mut usize,
        *mut c_void,
        *mut usize,
        *mut usize,
        *mut u32,
    ) -> Status,
    _memoria: [usize; 2],
    _eventos: [usize; 6],
    _interfaces: [usize; 3],
    pub protocolo_de: unsafe extern "efiapi" fn(Handle, *const Guid, *mut *mut c_void) -> Status,
    _localizar: [usize; 5],
    _imagens: [usize; 4],
    pub sair: unsafe extern "efiapi" fn(Handle, usize) -> Status,
    _contador: usize,
    /// Microssegundos.
    pub esperar: unsafe extern "efiapi" fn(usize) -> Status,
    pub vigia: unsafe extern "efiapi" fn(usize, u64, usize, *const u16) -> Status,
    _controladores: [usize; 2],
    _abrir: [usize; 3],
    _listar: [usize; 2],
    pub localizar_protocolo:
        unsafe extern "efiapi" fn(*const Guid, *mut c_void, *mut *mut c_void) -> Status,
}

// Posições conferidas com a especificação; se um campo sair do lugar, não compila.
const _: () = {
    assert!(core::mem::offset_of!(TabelaSistema, boot) == 96);
    assert!(core::mem::offset_of!(TabelaSistema, tabelas) == 112);
    assert!(core::mem::offset_of!(Servicos, alocar_paginas) == 40);
    assert!(core::mem::offset_of!(Servicos, mapa_memoria) == 56);
    assert!(core::mem::offset_of!(Servicos, protocolo_de) == 152);
    assert!(core::mem::offset_of!(Servicos, sair) == 232);
    assert!(core::mem::offset_of!(Servicos, esperar) == 248);
    assert!(core::mem::offset_of!(Servicos, vigia) == 256);
    assert!(core::mem::offset_of!(Servicos, localizar_protocolo) == 320);
    assert!(core::mem::size_of::<Descritor>() == 40);
    assert!(core::mem::offset_of!(ModoTela, endereco) == 24);
    assert!(core::mem::offset_of!(InfoTela, passo) == 32);
};

/// Seção 8: serviços que continuam depois do boot. Só os usamos antes.
#[repr(C)]
pub struct Execucao {
    _cabecalho: [u64; 3],
    _horas: [usize; 4],
    _enderecos: [usize; 2],
    /// Nome, de quem, atributos, tamanho, valor.
    pub ler_variavel: unsafe extern "efiapi" fn(
        *const u16,
        *const Guid,
        *mut u32,
        *mut usize,
        *mut c_void,
    ) -> Status,
    _proxima: usize,
    pub gravar_variavel:
        unsafe extern "efiapi" fn(*const u16, *const Guid, u32, usize, *const c_void) -> Status,
    _contador: usize,
    /// Tipo, situação, tamanho e dados.
    pub reiniciar: unsafe extern "efiapi" fn(u32, Status, usize, *mut c_void) -> !,
}

const _: () = {
    assert!(core::mem::offset_of!(Execucao, ler_variavel) == 72);
    assert!(core::mem::offset_of!(Execucao, gravar_variavel) == 88);
    assert!(core::mem::offset_of!(Execucao, reiniciar) == 104);
};

/// Variáveis do próprio firmware (seção 3.3) e listas do que ele aceita iniciar (32.4.1).
pub const GLOBAL: Guid =
    Guid(0x8be4df61, 0x93ca, 0x11d2, [0xaa, 0x0d, 0x00, 0xe0, 0x98, 0x03, 0x2b, 0x8c]);
pub const BANCO_DE_IMAGENS: Guid =
    Guid(0xd719b2cb, 0x3d3a, 0x4596, [0xa3, 0xbc, 0xda, 0xd0, 0x0e, 0x67, 0x65, 0x6f]);

/// Seção 9.1.
#[repr(C)]
pub struct ImagemCarregada {
    _inicio: [usize; 3],
    pub dispositivo: Handle,
}

/// Seção 13.4.
#[repr(C)]
pub struct SistemaDeArquivos {
    _revisao: u64,
    pub abrir_volume:
        unsafe extern "efiapi" fn(*mut SistemaDeArquivos, *mut *mut Arquivo) -> Status,
}

/// Seção 13.5.
#[repr(C)]
pub struct Arquivo {
    _revisao: u64,
    pub abrir: unsafe extern "efiapi" fn(
        *mut Arquivo,
        *mut *mut Arquivo,
        *const u16,
        u64,
        u64,
    ) -> Status,
    pub fechar: unsafe extern "efiapi" fn(*mut Arquivo) -> Status,
    /// Apaga e fecha.
    pub apagar: unsafe extern "efiapi" fn(*mut Arquivo) -> Status,
    pub ler: unsafe extern "efiapi" fn(*mut Arquivo, *mut usize, *mut c_void) -> Status,
    pub gravar: unsafe extern "efiapi" fn(*mut Arquivo, *mut usize, *const c_void) -> Status,
    pub posicao: unsafe extern "efiapi" fn(*mut Arquivo, *mut u64) -> Status,
    pub ir_para: unsafe extern "efiapi" fn(*mut Arquivo, u64) -> Status,
}

/// Seção 12.9.
#[repr(C)]
pub struct SaidaGrafica {
    /// Número do modo, tamanho da descrição e descrição.
    pub descrever:
        unsafe extern "efiapi" fn(*mut SaidaGrafica, u32, *mut usize, *mut *const InfoTela) -> Status,
    pub usar: unsafe extern "efiapi" fn(*mut SaidaGrafica, u32) -> Status,
    _desenhar: usize,
    pub modo: *const ModoTela,
}

#[repr(C)]
pub struct ModoTela {
    /// Quantos modos existem e qual está em uso.
    pub total: u32,
    pub atual: u32,
    pub info: *const InfoTela,
    _tamanho_info: usize,
    pub endereco: u64,
    pub tamanho: usize,
}

#[repr(C)]
pub struct InfoTela {
    _versao: u32,
    pub largura: u32,
    pub altura: u32,
    /// 0 = vermelho primeiro; 1 = azul primeiro.
    pub formato: u32,
    _mascaras: [u32; 4],
    pub passo: u32,
}
