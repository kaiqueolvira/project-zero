//! O que o boot entrega ao kernel (spec B01). Formato nosso, em memória física.

/// "BASCULA1" em bytes.
pub const MAGICA: u64 = u64::from_le_bytes(*b"BASCULA1");
/// Muda sempre que o formato mudar.
pub const VERSAO: u32 = 2;

/// Início do espelho de toda a memória física.
pub const ESPELHO: u64 = 0xffff_8000_0000_0000;
/// Endereço mais baixo permitido para o kernel.
pub const KERNEL: u64 = 0xffff_ffff_8000_0000;

/// Rodar os testes internos e desligar a máquina virtual.
pub const OPCAO_TESTE: u32 = 1;
/// Provocar uma falha de propósito, para provar que o teste a percebe.
pub const OPCAO_FALHA: u32 = 2;

pub const MAXIMO_REGIOES: usize = 512;
pub const MAXIMO_MODULOS: usize = 12;

/// Arquivo que o boot já deixou na memória: um programa, enquanto não há leitor de disco.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Modulo {
    /// Nome sem pasta nem extensão, completado com zeros.
    pub nome: [u8; 16],
    pub endereco: u64,
    pub tamanho: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Tela {
    /// Zero quando não há tela.
    pub endereco: u64,
    pub largura: u32,
    pub altura: u32,
    /// Pixels por linha na memória; pode ser maior que a largura.
    pub passo: u32,
    /// 1 se a ordem dos bytes é vermelho, verde, azul; 0 se é azul, verde, vermelho.
    pub vermelho_primeiro: u32,
}

/// Uso de um trecho de memória.
pub const REGIAO_RESERVADA: u32 = 0;
pub const REGIAO_LIVRE: u32 = 1;
/// Carregado pelo boot: kernel, tabelas, pilha e esta estrutura.
pub const REGIAO_BOOT: u32 = 2;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Regiao {
    pub inicio: u64,
    pub paginas: u64,
    pub tipo: u32,
    pub reservado: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Entrega {
    pub magica: u64,
    pub versao: u32,
    pub opcoes: u32,
    pub tela: Tela,
    /// Endereço físico da raiz da ACPI, ou zero.
    pub rsdp: u64,
    /// Quanto da memória física o espelho cobre.
    pub limite_espelho: u64,
    pub total_modulos: u64,
    pub modulos: [Modulo; MAXIMO_MODULOS],
    pub total_regioes: u64,
    pub regioes: [Regiao; MAXIMO_REGIOES],
}
