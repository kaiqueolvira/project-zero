//! Máquinas virtuais (spec K13): o que o processador precisa saber de cada uma e o que fazer
//! quando ela para. Só a lógica; quem liga e desliga é o kernel.
//!
//! Fonte: "AMD64 Architecture Programmer's Manual", volume 2, capítulo 15 e apêndices B e C.

/// Registradores de uma máquina, na ordem em que os programas os leem e gravam.
pub const REGISTRADORES: usize = 56;
pub const RAX: usize = 0;
pub const RCX: usize = 1;
pub const RDX: usize = 2;
pub const RBX: usize = 3;
pub const RSP: usize = 4;
pub const RIP: usize = 16;
pub const INDICADORES: usize = 17;
pub const CR0: usize = 18;
pub const CR2: usize = 19;
pub const CR3: usize = 20;
pub const CR4: usize = 21;
pub const EFER: usize = 22;
/// ES, CS, SS, DS, FS, GS, GDTR, LDTR, IDTR e TR: seletor, atributos e limite em um, e a base no
/// seguinte.
pub const SEGMENTOS: usize = 23;
/// STAR, LSTAR, CSTAR, SFMASK, a outra base de GS, os três de SYSENTER e PAT.
pub const MODELO: usize = 43;
/// Quem interrompe pode ser atendido agora; só leitura.
pub const PODE_INTERROMPER: usize = 52;

// Motivos de parada, com os números que a documentação da Windows Hypervisor Platform usa.
pub const PAROU_MEMORIA: u32 = 1;
pub const PAROU_PORTA: u32 = 2;
/// Três falhas seguidas: a máquina só segue se for recomeçada.
pub const PAROU_PERDIDA: u32 = 4;
pub const PAROU_REGISTRADOR_INVALIDO: u32 = 5;
pub const PAROU_NAO_SUPORTADO: u32 = 6;
pub const PAROU_DORMIU: u32 = 8;
pub const PAROU_MODELO: u32 = 0x1000;
pub const PAROU_PEDIDO: u32 = 0x1005;
pub const PAROU_CANCELADA: u32 = 0x2001;

/// O que o programa recebe quando a máquina para.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Saida {
    pub motivo: u32,
    /// Memória e portas: 0 leitura, 1 gravação, 2 execução. Modelo: 0 leitura, 1 gravação.
    pub acesso: u32,
    /// Endereço na máquina, porta, número do registrador de modelo ou código do processador.
    pub onde: u64,
    /// Bytes da porta; bit 8 se é uma sequência na memória, bit 9 se repete.
    pub tamanho: u64,
    /// O que ia ser gravado na porta ou no registrador de modelo.
    pub valor: u64,
    pub rip: u64,
    /// Instrução seguinte, ou zero se o processador não a informa.
    pub seguinte: u64,
}

/// O que o kernel faz depois de uma parada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Passo {
    /// Já está resolvida; a máquina continua.
    Continua,
    /// Falta pôr a página deste endereço da máquina; o acesso é o de `Saida`.
    Pagina(u64, u32),
    Entrega(Saida),
    /// Erro de máquina do computador de verdade.
    Defeito,
}

// Lugares no bloco de controle.
const INTERCEPTA_CR: usize = 0x00;
const INTERCEPTA_DR: usize = 0x04;
const INTERCEPTA_EXCECAO: usize = 0x08;
const INTERCEPTA_1: usize = 0x0c;
const INTERCEPTA_2: usize = 0x10;
const MAPA_PORTAS: usize = 0x40;
const MAPA_MODELO: usize = 0x48;
const ATRASO: usize = 0x50;
const ESPACO: usize = 0x58;
const VIRTUAL: usize = 0x60;
const SOMBRA: usize = 0x68;
const CODIGO: usize = 0x70;
const INFO_1: usize = 0x78;
const INFO_2: usize = 0x80;
const INTERROMPIDA: usize = 0x88;
const PAGINAS_DUPLAS: usize = 0x90;
const INJETAR: usize = 0xa8;
const RAIZ: usize = 0xb0;
const SEGUINTE: usize = 0xc8;
const GUARDA: usize = 0x400;
const NIVEL: usize = 0x4cb;
const G_EFER: usize = 0x4d0;
const G_CR4: usize = 0x548;
const G_CR3: usize = 0x550;
const G_CR0: usize = 0x558;
const G_DR7: usize = 0x560;
const G_DR6: usize = 0x568;
const G_INDICADORES: usize = 0x570;
const G_RIP: usize = 0x578;
const G_RSP: usize = 0x5d8;
const G_RAX: usize = 0x5f8;
const G_STAR: usize = 0x600;
const G_OUTRA_GS: usize = 0x620;
const G_SYSENTER: usize = 0x628;
const G_CR2: usize = 0x640;
const G_PAT: usize = 0x668;

const PEDIDO: u64 = 1 << 8;
const PRIORIDADE: u64 = 0xf << 16;
const SEM_COMPARAR: u64 = 1 << 20;
const SO_VIRTUAL: u64 = 1 << 24;
/// Um evento a entregar.
const VALIDO: u64 = 1 << 31;
const COM_CODIGO: u64 = 1 << 11;
const EXCECAO: u64 = 3 << 8;
const INVALIDO: u64 = 6;
const PROTECAO: u64 = 13;

const LIGA_MAQUINAS: u64 = 1 << 12;
const LONGO_PEDIDO: u64 = 1 << 8;
const LONGO_ATIVO: u64 = 1 << 10;
const PAGINACAO: u64 = 1 << 31;
/// SYSCALL, modo longo, modo longo em uso e páginas não executáveis.
const EFER_ACEITO: u64 = 1 | LONGO_PEDIDO | LONGO_ATIVO | 1 << 11;

/// Bloco de controle de um processador virtual, como o processador o lê, e os registradores que
/// ele não guarda sozinho.
pub struct Controle<'a> {
    pub bloco: &'a mut [u8; 4096],
    /// Na ordem de `REGISTRADORES`, até R15. RAX e RSP ficam no bloco.
    pub gerais: &'a mut [u64; 16],
}

/// Os endereços de base repetem o bit 47.
fn arrumado(e: u64) -> u64 {
    ((e << 16) as i64 >> 16) as u64
}

fn canonico(e: u64) -> bool {
    arrumado(e) == e
}

impl Controle<'_> {
    fn ler(&self, onde: usize) -> u64 {
        u64::from_le_bytes(self.bloco[onde..onde + 8].try_into().expect("oito bytes"))
    }
    fn por(&mut self, onde: usize, v: u64) {
        self.bloco[onde..onde + 8].copy_from_slice(&v.to_le_bytes());
    }
    fn por32(&mut self, onde: usize, v: u32) {
        self.bloco[onde..onde + 4].copy_from_slice(&v.to_le_bytes());
    }

    /// Estado de um processador recém-ligado, no modo de 16 bits. Só o computador de verdade
    /// atende interrupções de verdade, e tudo o que alcançaria algo fora da máquina para nela.
    pub fn iniciar(&mut self, raiz: u64, portas: u64, modelo: u64, contador: u64) {
        self.bloco.fill(0);
        self.gerais.fill(0);
        // Leitura e gravação de todos os registradores de depuração: eles não são trocados.
        self.por32(INTERCEPTA_DR, u32::MAX);
        self.por32(INTERCEPTA_CR, 0);
        // Depuração e alinhamento, que poderiam repetir sem fim dentro do processador, e o erro
        // de máquina, que é do computador.
        self.por32(INTERCEPTA_EXCECAO, 1 << 1 | 1 << 17 | 1 << 18);
        // INTR, NMI, SMI, INIT, RDPMC, CPUID, RSM, INVD, HLT, INVLPGA, portas, modelo, troca de
        // tarefa, FERR e fim.
        self.por32(INTERCEPTA_1, 0xf | 1 << 15 | 1 << 18 | 1 << 19 | 1 << 22 | 1 << 24 | 0x3f << 26);
        // VMRUN, VMMCALL, VMLOAD, VMSAVE, STGI, CLGI, SKINIT, RDTSCP, WBINVD, MONITOR, MWAIT (os
        // dois), XSETBV e RDPRU. O primeiro é obrigatório.
        self.por32(INTERCEPTA_2, 0xff | 0x3f << 9);
        self.por(MAPA_PORTAS, portas);
        self.por(MAPA_MODELO, modelo);
        self.por(ATRASO, 0u64.wrapping_sub(contador));
        self.por(ESPACO, 1);
        self.por(VIRTUAL, SO_VIRTUAL);
        self.por(PAGINAS_DUPLAS, 1);
        self.por(RAIZ, raiz);
        self.por(G_EFER, LIGA_MAQUINAS);
        self.por(G_CR0, 0x6000_0010);
        self.por(G_DR6, 0xffff_0ff0);
        self.por(G_DR7, 0x400);
        self.por(G_INDICADORES, 2);
        self.por(G_RIP, 0xfff0);
        self.por(G_PAT, 0x0007_0406_0007_0406);
        for i in 0..10 {
            let atributos = match i {
                1 => 0x9b,
                0 | 2..=5 => 0x93,
                7 => 0x82,
                9 => 0x8b,
                _ => 0,
            };
            self.por(GUARDA + i * 16, atributos << 16 | 0xffff << 32);
        }
        self.por(GUARDA + 16, 0xf000 | 0x9b << 16 | 0xffff << 32);
        self.por(GUARDA + 24, 0xffff_0000);
    }

    pub fn registradores(&self) -> [u64; REGISTRADORES] {
        let mut r = [0; REGISTRADORES];
        r[..16].copy_from_slice(self.gerais);
        r[RAX] = self.ler(G_RAX);
        r[RSP] = self.ler(G_RSP);
        r[RIP] = self.ler(G_RIP);
        r[INDICADORES] = self.ler(G_INDICADORES);
        r[CR0] = self.ler(G_CR0);
        r[CR2] = self.ler(G_CR2);
        r[CR3] = self.ler(G_CR3);
        r[CR4] = self.ler(G_CR4);
        r[EFER] = self.ler(G_EFER) & !LIGA_MAQUINAS;
        for i in 0..20 {
            r[SEGMENTOS + i] = self.ler(GUARDA + i * 8);
        }
        for i in 0..5 {
            r[MODELO + i] = self.ler(G_STAR + i * 8);
        }
        for i in 0..3 {
            r[MODELO + 5 + i] = self.ler(G_SYSENTER + i * 8);
        }
        r[MODELO + 8] = self.ler(G_PAT);
        r[PODE_INTERROMPER] = (self.ler(G_INDICADORES) & 1 << 9 != 0 && self.ler(SOMBRA) & 1 == 0).into();
        r
    }

    /// Grava todos. Uma combinação que o processador não aceita só aparece ao rodar, como
    /// `PAROU_REGISTRADOR_INVALIDO`.
    pub fn mudar(&mut self, r: &[u64; REGISTRADORES]) {
        self.gerais.copy_from_slice(&r[..16]);
        self.por(G_RAX, r[RAX]);
        self.por(G_RSP, r[RSP]);
        if self.ler(G_RIP) != r[RIP] {
            self.por(SOMBRA, 0);
        }
        self.por(G_RIP, r[RIP]);
        self.por(G_INDICADORES, r[INDICADORES] & 0x3f_7fd7 | 2);
        self.por(G_CR0, r[CR0]);
        self.por(G_CR2, r[CR2]);
        self.por(G_CR3, r[CR3]);
        self.por(G_CR4, r[CR4]);
        self.por(G_EFER, r[EFER] & EFER_ACEITO | LIGA_MAQUINAS);
        for i in 0..20 {
            let v = r[SEGMENTOS + i];
            self.por(GUARDA + i * 8, if i % 2 == 1 { arrumado(v) } else { v });
        }
        // O nível de privilégio é o do segmento da pilha.
        self.bloco[NIVEL] = (r[SEGMENTOS + 4] >> 21 & 3) as u8;
        for i in 0..5 {
            let v = r[MODELO + i];
            self.por(G_STAR + i * 8, if (1..3).contains(&i) || i == 4 { arrumado(v) } else { v });
        }
        for i in 0..3 {
            self.por(G_SYSENTER + i * 8, arrumado(r[MODELO + 5 + i]));
        }
        if pat_valida(r[MODELO + 8]) {
            self.por(G_PAT, r[MODELO + 8]);
        }
    }

    /// Diz ao processador para esquecer as traduções antes de entrar.
    pub fn esquecer(&mut self, tudo: bool) {
        self.bloco[ESPACO + 4] = tudo.into();
    }

    /// Interrupção, que espera a máquina poder atendê-la, ou exceção, que vale já. Diz se coube:
    /// só uma de cada pode esperar.
    pub fn interromper(&mut self, vetor: u8) -> bool {
        let v = self.ler(VIRTUAL);
        if v & PEDIDO != 0 {
            return false;
        }
        self.por(VIRTUAL, SO_VIRTUAL | PEDIDO | PRIORIDADE | SEM_COMPARAR | u64::from(vetor) << 32 | v & 0xff);
        true
    }

    pub fn excecao(&mut self, vetor: u8, codigo: Option<u32>) -> bool {
        if vetor > 31 || vetor == 2 || self.ler(INJETAR) & VALIDO != 0 {
            return false;
        }
        self.falhar(vetor.into(), codigo);
        true
    }

    fn falhar(&mut self, vetor: u64, codigo: Option<u32>) {
        let extra = codigo.map_or(0, |c| COM_CODIGO | u64::from(c) << 32);
        self.por(INJETAR, VALIDO | EXCECAO | vetor | extra);
    }

    fn pular(&mut self, bytes: u64) {
        let seguinte = match self.ler(SEGUINTE) {
            0 => self.ler(G_RIP).wrapping_add(bytes),
            n => n,
        };
        self.por(G_RIP, seguinte);
        // A instrução pulada era a que o STI ou o MOV SS protegiam.
        self.por(SOMBRA, 0);
    }

    /// Olha por que a máquina parou. `cpuid` pergunta ao processador de verdade.
    pub fn parou(&mut self, numero: u32, cpuid: impl Fn(u32, u32) -> [u32; 4]) -> Passo {
        let codigo = self.ler(CODIGO);
        let (i1, i2) = (self.ler(INFO_1), self.ler(INFO_2));
        let rip = self.ler(G_RIP);
        let vazia = Saida { rip, seguinte: self.ler(SEGUINTE), ..Saida::default() };
        // O que estava sendo entregue quando ela parou precisa ser entregue de novo. As
        // interrupções pedidas por instrução se repetem com a própria instrução.
        let antes = self.ler(INTERROMPIDA);
        let por_instrucao = antes >> 8 & 7 == 4 || antes >> 8 & 7 == 3 && matches!(antes & 0xff, 3 | 4);
        let volta = antes & VALIDO != 0 && !por_instrucao;
        self.por(INJETAR, if volta { antes } else { 0 });
        match codigo {
            // Interrupção, NMI, SMI e INIT são do computador.
            0x60..=0x63 => Passo::Continua,
            0x41 => {
                self.falhar(1, None);
                Passo::Continua
            }
            0x51 => {
                self.falhar(17, Some(0));
                Passo::Continua
            }
            0x52 => Passo::Defeito,
            0x72 => {
                let (a, c) = (self.ler(G_RAX) as u32, self.gerais[RCX] as u32);
                let r = responder(numero, a, c, cpuid);
                self.por(G_RAX, r[0].into());
                self.gerais[RBX] = r[1].into();
                self.gerais[RCX] = r[2].into();
                self.gerais[RDX] = r[3].into();
                self.pular(2);
                Passo::Continua
            }
            // INVD e WBINVD: a memória de verdade está sempre certa.
            0x76 | 0x89 => {
                self.pular(2);
                Passo::Continua
            }
            0x78 => {
                self.pular(1);
                Passo::Entrega(Saida { motivo: PAROU_DORMIU, rip: self.ler(G_RIP), ..vazia })
            }
            0x7b => Passo::Entrega(Saida {
                motivo: PAROU_PORTA,
                acesso: u32::from(i1 & 1 == 0),
                onde: i1 >> 16 & 0xffff,
                tamanho: i1 >> 4 & 7 | (i1 >> 2 & 1) << 8 | (i1 >> 3 & 1) << 9,
                valor: self.ler(G_RAX) & 0xffff_ffff,
                rip,
                seguinte: i2,
            }),
            0x7c => self.modelo(i1 & 1 != 0, vazia),
            0x7f => Passo::Entrega(Saida { motivo: PAROU_PERDIDA, ..vazia }),
            0x81 => {
                self.pular(3);
                Passo::Entrega(Saida { motivo: PAROU_PEDIDO, valor: self.ler(G_RAX), rip: self.ler(G_RIP), ..vazia })
            }
            // Instruções que este processador virtual não tem. RSM fora do modo próprio também é uma.
            0x6f | 0x73 | 0x7a | 0x80 | 0x82..=0x88 | 0x8a..=0x8e => {
                // RDPMC existe, mas nenhum contador dele.
                let (v, c) = if codigo == 0x6f { (PROTECAO, Some(0)) } else { (INVALIDO, None) };
                self.falhar(v, c);
                Passo::Continua
            }
            0x400 => Passo::Pagina(i2, if i1 & 16 != 0 { 2 } else { (i1 >> 1 & 1) as u32 }),
            u64::MAX => Passo::Entrega(Saida { motivo: PAROU_REGISTRADOR_INVALIDO, ..vazia }),
            _ => Passo::Entrega(Saida { motivo: PAROU_NAO_SUPORTADO, onde: codigo, valor: i1, ..vazia }),
        }
    }

    fn modelo(&mut self, grava: bool, vazia: Saida) -> Passo {
        let n = self.gerais[RCX] as u32;
        let v = self.ler(G_RAX) & 0xffff_ffff | self.gerais[RDX] << 32;
        // Lugar no bloco e se o valor é um endereço.
        let (onde, endereco) = match n {
            0xc000_0080 => (G_EFER, false),
            0xc000_0081 => (G_STAR, false),
            0xc000_0082 | 0xc000_0083 => (G_STAR + 8 * (n - 0xc000_0081) as usize, true),
            0xc000_0084 => (G_STAR + 24, false),
            // Bases de FS e GS.
            0xc000_0100 => (GUARDA + 4 * 16 + 8, true),
            0xc000_0101 => (GUARDA + 5 * 16 + 8, true),
            0xc000_0102 => (G_OUTRA_GS, true),
            0x174 => (G_SYSENTER, false),
            0x175 | 0x176 => (G_SYSENTER + 8 * (n - 0x174) as usize, true),
            0x277 => (G_PAT, false),
            _ => {
                let motivo = PAROU_MODELO;
                let valor = if grava { v } else { 0 };
                return Passo::Entrega(Saida { motivo, acesso: grava.into(), onde: n.into(), valor, ..vazia });
            }
        };
        if !grava {
            let v = self.ler(onde) & if onde == G_EFER { !LIGA_MAQUINAS } else { u64::MAX };
            self.por(G_RAX, v & 0xffff_ffff);
            self.gerais[RDX] = v >> 32;
            self.pular(2);
            return Passo::Continua;
        }
        let antes = self.ler(G_EFER);
        let ruim = match n {
            0xc000_0080 => {
                let muda_modo = (v ^ antes) & LONGO_PEDIDO != 0 && self.ler(G_CR0) & PAGINACAO != 0;
                v & !EFER_ACEITO != 0 || muda_modo
            }
            0x277 => !pat_valida(v),
            _ => endereco && !canonico(v),
        };
        if ruim {
            self.falhar(PROTECAO, Some(0));
            return Passo::Continua;
        }
        // Quem diz se o modo longo está em uso é o processador.
        let v = if onde == G_EFER { v & !LONGO_ATIVO | antes & LONGO_ATIVO | LIGA_MAQUINAS } else { v };
        self.por(onde, v);
        self.pular(2);
        Passo::Continua
    }
}

fn pat_valida(v: u64) -> bool {
    v.to_le_bytes().iter().all(|b| matches!(b, 0 | 1 | 4..=7))
}

/// CPUID que a máquina vê: o do computador, sem o que ela não pode usar.
fn responder(numero: u32, a: u32, c: u32, cpuid: impl Fn(u32, u32) -> [u32; 4]) -> [u32; 4] {
    let real = cpuid(a, c);
    let [ra, rb, rc, rd] = real;
    match a {
        0 => [ra.min(7), rb, rc, rd],
        1 => {
            // Sem MONITOR, VMX, SMX, FMA, PCID, x2APIC, prazo do relógio, XSAVE, AVX, F16C; com a
            // marca de máquina virtual. Sem APIC, MTRR, erro de máquina, ACPI nem depuração.
            let c = rc & !(1 << 3 | 1 << 5 | 1 << 6 | 1 << 12 | 1 << 17 | 1 << 21 | 1 << 24 | 7 << 26 | 1 << 29);
            let d = rd & !(1 << 7 | 1 << 9 | 1 << 12 | 1 << 14 | 1 << 21 | 1 << 22 | 1 << 28 | 1 << 29);
            [ra, rb & 0xffff | 1 << 16 | numero << 24, c | 1 << 31, d]
        }
        // FSGSBASE, BMI1, SMEP, BMI2, REP rápido, RDSEED, ADX e SMAP.
        7 if c == 0 => [0, rb & (1 | 1 << 3 | 1 << 7 | 1 << 8 | 1 << 9 | 7 << 18), 0, 0],
        2 | 4 => real,
        0x4000_0000 => {
            let n = |i: usize| u32::from_le_bytes(b"BasculanteVM"[i..i + 4].try_into().expect("quatro"));
            [0x4000_0000, n(0), n(4), n(8)]
        }
        0x8000_0000 => [ra.min(0x8000_0008), rb, rc, rd],
        // Sem máquinas virtuais dentro dela, SKINIT, contadores nem RDTSCP.
        0x8000_0001 => [ra, 0, rc & (1 | 1 << 5 | 1 << 6 | 1 << 7 | 1 << 8), rd & !(1 << 7 | 1 << 9 | 1 << 12 | 1 << 14 | 1 << 27)],
        0x8000_0002..=0x8000_0006 => real,
        // Contador que não muda de passo.
        0x8000_0007 => [0, 0, 0, rd & 1 << 8],
        0x8000_0008 => [ra, 0, 0, 0],
        _ => [0; 4],
    }
}

/// Um pedaço da memória do programa que a máquina vê.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trecho {
    /// Endereço na máquina.
    pub inicio: u64,
    pub tamanho: u64,
    /// Endereço no programa.
    pub de: u64,
    /// 1 leitura, 2 gravação, 4 execução.
    pub acesso: u32,
}

/// Endereços que uma máquina pode ter.
pub const FIM_DA_MAQUINA: u64 = 1 << 40;
const MAXIMO_TRECHOS: usize = 64;

#[derive(Debug, Default)]
pub struct Trechos(alloc::vec::Vec<Trecho>);

#[derive(Debug, PartialEq, Eq)]
pub enum Recusa {
    Parametro,
    Ocupado,
    Cheio,
    NaoEncontrado,
}

impl Trechos {
    pub fn por(&mut self, t: Trecho) -> Result<(), Recusa> {
        let inteiro = |v: u64| v.is_multiple_of(crate::PAGINA);
        let cabe = |i: u64, fim: u64| i.checked_add(t.tamanho).is_some_and(|f| f <= fim);
        if t.tamanho == 0
            || !(inteiro(t.inicio) && inteiro(t.tamanho) && inteiro(t.de))
            || !cabe(t.inicio, FIM_DA_MAQUINA)
            || !cabe(t.de, 1 << 47)
            || t.acesso & 1 == 0
            || t.acesso > 7
        {
            return Err(Recusa::Parametro);
        }
        if self.0.iter().any(|x| x.inicio < t.inicio + t.tamanho && t.inicio < x.inicio + x.tamanho) {
            return Err(Recusa::Ocupado);
        }
        if self.0.len() == MAXIMO_TRECHOS {
            return Err(Recusa::Cheio);
        }
        self.0.push(t);
        Ok(())
    }

    /// Só um trecho inteiro sai.
    pub fn tirar(&mut self, inicio: u64, tamanho: u64) -> Result<(), Recusa> {
        let i = self.0.iter().position(|t| (t.inicio, t.tamanho) == (inicio, tamanho));
        self.0.swap_remove(i.ok_or(Recusa::NaoEncontrado)?);
        Ok(())
    }

    /// Endereço no programa e acesso do trecho, se ele deixa fazer isto.
    pub fn achar(&self, onde: u64, acesso: u32) -> Option<(u64, u32)> {
        let t = self.0.iter().find(|t| onde >= t.inicio && onde - t.inicio < t.tamanho)?;
        (t.acesso & 1 << acesso != 0).then_some((t.de + (onde - t.inicio), t.acesso))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn com(f: impl FnOnce(&mut Controle)) {
        let (mut b, mut g) = ([0; 4096], [0; 16]);
        let mut c = Controle { bloco: &mut b, gerais: &mut g };
        c.iniciar(0x1000, 0x2000, 0x5000, 100);
        f(&mut c);
    }

    fn sem_cpuid(_: u32, _: u32) -> [u32; 4] {
        [u32::MAX; 4]
    }

    #[test]
    fn registradores_vao_e_voltam() {
        com(|c| {
            let mut r: [u64; REGISTRADORES] = core::array::from_fn(|i| i as u64 * 8 + 0x1000);
            r[INDICADORES] = 0x202;
            r[EFER] = 0x500;
            r[MODELO + 8] = 0x0007_0406_0007_0406;
            r[PODE_INTERROMPER] = 1;
            r[53..].fill(0);
            c.mudar(&r);
            assert_eq!(c.registradores(), r);
            // A máquina não desliga nem vê o recurso que a faz rodar.
            r[EFER] = u64::MAX;
            c.mudar(&r);
            assert_eq!(c.ler(G_EFER), EFER_ACEITO | LIGA_MAQUINAS);
            assert_eq!(c.registradores()[EFER] & LIGA_MAQUINAS, 0);
        });
    }

    #[test]
    fn nada_alcanca_o_computador() {
        com(|c| {
            assert_eq!(c.ler(INTERCEPTA_DR) as u32, u32::MAX);
            assert_eq!(c.ler(INTERCEPTA_2) & 1, 1);
            for (codigo, vetor) in [(0x80, 6), (0x82, 6), (0x83, 6), (0x84, 6), (0x87, 6), (0x8d, 6), (0x6f, 13)] {
                c.por(CODIGO, codigo);
                assert_eq!(c.parou(0, sem_cpuid), Passo::Continua);
                assert_eq!(c.ler(INJETAR) & 0x8000_07ff, VALIDO | EXCECAO | vetor, "{codigo:#x}");
                assert_eq!(c.ler(G_RIP), 0xfff0, "a instrução recusada é a da falha");
            }
        });
    }

    #[test]
    fn modelo_e_conferido() {
        com(|c| {
            let mut gravar = |n: u64, v: u64| {
                c.por(CODIGO, 0x7c);
                c.por(INFO_1, 1);
                c.gerais[RCX] = n;
                c.gerais[RDX] = v >> 32;
                c.por(G_RAX, v & 0xffff_ffff);
                let p = c.parou(0, sem_cpuid);
                (p, c.ler(INJETAR) & VALIDO != 0)
            };
            assert_eq!(gravar(0xc000_0080, 0x900), (Passo::Continua, false));
            assert_eq!(gravar(0xc000_0080, 0x1900), (Passo::Continua, true), "SVME");
            assert_eq!(gravar(0xc000_0082, 1 << 47), (Passo::Continua, true), "endereço quebrado");
            assert_eq!(gravar(0x277, 2), (Passo::Continua, true));
            let (p, _) = gravar(0x1b, 7);
            let Passo::Entrega(s) = p else { panic!("{p:?}") };
            assert_eq!((s.motivo, s.acesso, s.onde, s.valor), (PAROU_MODELO, 1, 0x1b, 7));
            assert_eq!(c.registradores()[EFER], 0x900);
        });
    }

    #[test]
    fn evento_cortado_volta() {
        com(|c| {
            c.por(CODIGO, 0x400);
            c.por(INFO_1, 6);
            c.por(INFO_2, 0x7008);
            c.por(INTERROMPIDA, VALIDO | 0x30);
            assert_eq!(c.parou(0, sem_cpuid), Passo::Pagina(0x7008, 1));
            assert_eq!(c.ler(INJETAR), VALIDO | 0x30);
            assert!(!c.excecao(13, Some(0)), "já há um esperando");
            // INT n se repete sozinha.
            c.por(INTERROMPIDA, VALIDO | 4 << 8 | 0x80);
            c.parou(0, sem_cpuid);
            assert_eq!(c.ler(INJETAR), 0);
            assert!(c.interromper(0x20) && !c.interromper(0x21));
        });
    }

    #[test]
    fn cpuid_esconde_o_que_nao_ha() {
        let r = |a| responder(3, a, 0, sem_cpuid);
        assert_eq!(r(0)[0], 7);
        assert_eq!(r(1)[1] >> 24, 3);
        assert_eq!(r(1)[2] & (1 << 5 | 1 << 26 | 1 << 28), 0);
        assert_eq!(r(1)[2] >> 31, 1);
        assert_eq!(r(0x8000_0001)[2] & 4, 0);
        assert_eq!(r(0x8000_000a), [0; 4]);
    }

    #[test]
    fn trechos_conferidos() {
        let mut t = Trechos::default();
        let a = Trecho { inicio: 0x1000, tamanho: 0x2000, de: 0x7000, acesso: 5 };
        assert_eq!(t.por(a), Ok(()));
        assert_eq!(t.por(Trecho { inicio: 0x2000, ..a }), Err(Recusa::Ocupado));
        for ruim in [
            Trecho { inicio: 1, ..a },
            Trecho { tamanho: 0, ..a },
            Trecho { inicio: u64::MAX & !4095, ..a },
            Trecho { inicio: FIM_DA_MAQUINA - 4096, ..a },
            Trecho { inicio: 0x9000, de: 1 << 47, ..a },
            Trecho { inicio: 0x9000, acesso: 2, ..a },
            Trecho { inicio: 0x9000, acesso: 9, ..a },
        ] {
            assert_eq!(t.por(ruim), Err(Recusa::Parametro), "{ruim:?}");
        }
        assert_eq!(t.achar(0x2fff, 0), Some((0x8fff, 5)));
        assert_eq!(t.achar(0x2fff, 1), None);
        assert_eq!(t.achar(0x3000, 0), None);
        assert_eq!(t.achar(0xfff, 0), None);
        assert_eq!(t.tirar(0x1000, 0x1000), Err(Recusa::NaoEncontrado));
        assert_eq!(t.tirar(0x1000, 0x2000), Ok(()));
        assert_eq!(t.achar(0x1000, 0), None);
    }
}
