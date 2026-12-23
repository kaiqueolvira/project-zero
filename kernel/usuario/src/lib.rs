//! Chamadas ao kernel e o mínimo para escrever um programa. Interface nossa e provisória.
#![no_std]

use core::arch::asm;
use core::fmt::{self, Write};

pub const SEM_LIMITE: u64 = u64::MAX;
pub const TEMPO_ESGOTADO: i64 = 0x102;
pub const ABANDONADO: i64 = 0x80;

/// Handles que valem sempre.
pub const ESTE_PROCESSO: i64 = -1;
pub const ESTA_THREAD: i64 = -2;
/// Código de quem ainda não terminou.
pub const RODANDO: i64 = 259;

/// Chamada crua. Negativo é erro.
pub fn chamar(numero: u64, a: u64, b: u64, c: u64, d: u64) -> i64 {
    chamar5(numero, [a, b, c, d, 0])
}

pub fn chamar5(numero: u64, [a, b, c, d, e]: [u64; 5]) -> i64 {
    let r: i64;
    // SAFETY: o kernel confere todo endereço recebido e preserva os outros registradores.
    unsafe {
        asm!(
            "int 0x80",
            inlateout("rax") numero => r,
            in("rdi") a, in("rsi") b, in("rdx") c, in("r10") d, in("r8") e,
        )
    }
    r
}

pub fn sair(codigo: u32) -> ! {
    chamar(0, codigo.into(), 0, 0, 0);
    unreachable!()
}
pub fn sair_da_thread(codigo: u32) -> ! {
    chamar(17, codigo.into(), 0, 0, 0);
    unreachable!()
}
pub fn ceder() {
    chamar(2, 0, 0, 0, 0);
}
pub fn dormir(ms: u64) {
    chamar(3, ms, 0, 0, 0);
}
/// Letra da próxima tecla apertada que tenha uma.
pub fn ler_letra(limite: u64) -> Option<char> {
    loop {
        let t = chamar(4, limite, 0, 0, 0);
        if t < 0 {
            return None;
        }
        if t & 0x1_0000 == 0 && t & 0xff != 0 {
            return Some(char::from(t as u8));
        }
    }
}
fn com_nome(numero: u64, nome: &str, a: u64, b: u64) -> i64 {
    chamar(numero, nome.as_ptr() as u64, nome.len() as u64, a, b)
}
pub fn criar_evento(nome: &str, manual: bool, ligado: bool) -> i64 {
    com_nome(5, nome, u64::from(manual) | u64::from(ligado) << 1, 0)
}
pub fn criar_mutex(nome: &str, dono: bool) -> i64 {
    com_nome(6, nome, dono.into(), 0)
}
pub fn criar_semaforo(nome: &str, atual: u64, maximo: u64) -> i64 {
    com_nome(7, nome, atual, maximo)
}
/// Espécies: 0 evento, 1 mutex, 2 semáforo, 3 job, 4 seção.
pub fn abrir(nome: &str, especie: u64, acesso: u64) -> i64 {
    com_nome(28, nome, especie, acesso)
}
pub fn mudar_evento(h: i64, ligado: bool) -> i64 {
    chamar(8, h as u64, u64::from(ligado), 0, 0)
}
pub fn pulsar_evento(h: i64) -> i64 {
    chamar(8, h as u64, 2, 0, 0)
}
pub fn soltar_mutex(h: i64) -> i64 {
    chamar(9, h as u64, 0, 0, 0)
}
pub fn soltar_semaforo(h: i64, n: u64) -> i64 {
    chamar(10, h as u64, n, 0, 0)
}
/// Posição do objeto pronto (com `ABANDONADO`, se for o caso) ou `TEMPO_ESGOTADO`.
pub fn esperar(h: &[i64], todos: bool, limite: u64) -> i64 {
    chamar(11, h.as_ptr() as u64, h.len() as u64, todos.into(), limite)
}
pub fn esperar_um(h: i64, limite: u64) -> i64 {
    esperar(&[h], false, limite)
}
pub fn fechar(h: i64) -> i64 {
    chamar(12, h as u64, 0, 0, 0)
}
/// Outro handle, no mesmo processo; sem `acesso`, com as mesmas permissões.
pub fn duplicar(h: i64, acesso: Option<u32>) -> i64 {
    let acesso = acesso.map_or(u64::MAX, u64::from);
    chamar(31, ESTE_PROCESSO as u64, h as u64, ESTE_PROCESSO as u64, acesso)
}
pub fn criar_thread(f: extern "C" fn(u64) -> !, argumento: u64) -> i64 {
    chamar(13, f as *const () as u64, argumento, 0, 0)
}
pub fn criar_suspensa(f: extern "C" fn(u64) -> !, argumento: u64, pilha: u64) -> i64 {
    chamar(13, f as *const () as u64, argumento, pilha, 1)
}
pub fn suspender(h: i64) -> i64 {
    chamar(35, h as u64, 0, 0, 0)
}
pub fn retomar(h: i64) -> i64 {
    chamar(36, h as u64, 0, 0, 0)
}
pub fn encerrar_thread(h: i64, codigo: u32) -> i64 {
    chamar(18, h as u64, codigo.into(), 0, 0)
}

pub const SUSPENSO: u64 = 1;
pub const SAIR_DO_JOB: u64 = 2;
pub const HERDAR: u64 = 4;
/// Handles do processo e da primeira thread, ou o erro.
pub fn criar_processo_com(nome: &str, argumento: u64, opcoes: u64) -> Result<(i64, i64), i64> {
    let r = com_nome(14, nome, argumento, opcoes);
    if r < 0 { Err(r) } else { Ok((r & 0xffff_ffff, r >> 32)) }
}
/// Só o handle do processo.
pub fn criar_processo(nome: &str, argumento: u64) -> i64 {
    criar_processo_com(nome, argumento, 0).map_or_else(|e| e, |(p, t)| {
        fechar(t);
        p
    })
}
/// Código de saída de um processo ou thread; `RODANDO` se ainda não terminou.
pub fn codigo(h: i64) -> i64 {
    chamar(15, h as u64, 0, 0, 0)
}
pub fn encerrar(h: i64, codigo: u32) -> i64 {
    chamar(16, h as u64, codigo.into(), 0, 0)
}

/// Propriedades: 0 classe, 1 nível, 2 afinidade do processo, 3 do sistema (ou, ao mudar, da
/// thread), 4 e 5 aumento desligado no processo ou na thread; 6 se a thread está parada, 7 número
/// do processo, 8 prioridade base da thread.
pub fn propriedade(h: i64, qual: u64) -> i64 {
    chamar(37, h as u64, qual, 0, 0)
}
pub fn mudar_propriedade(h: i64, qual: u64, v: u64) -> i64 {
    chamar(38, h as u64, qual, v, 0)
}
pub fn mudar_nivel(h: i64, nivel: i32) -> i64 {
    mudar_propriedade(h, 1, nivel as u32 as u64)
}

/// Memória nova, zerada e gravável.
pub fn alocar(tamanho: u64) -> i64 {
    alocar_em(0, tamanho, 0x3000, 4)
}
pub fn alocar_em(e: u64, tamanho: u64, tipo: u32, protecao: u32) -> i64 {
    chamar(19, e, tamanho, tipo.into(), protecao.into())
}
pub fn liberar(e: u64, tamanho: u64, tipo: u32) -> i64 {
    chamar(24, e, tamanho, tipo.into(), 0)
}
pub fn proteger(e: u64, tamanho: u64, protecao: u32) -> i64 {
    chamar(25, e, tamanho, protecao.into(), 0)
}
/// Início, reserva, proteção da reserva, tamanho, situação, proteção e tipo.
pub fn consultar(e: u64) -> Result<[u64; 7], i64> {
    let mut v = [0u64; 7];
    match chamar(26, e, v.as_mut_ptr() as u64, 0, 0) {
        // SAFETY: vetor nosso, que o kernel acabou de preencher.
        0 => Ok(unsafe { (&raw const v).read_volatile() }),
        e => Err(e),
    }
}
pub fn criar_secao(nome: &str, tamanho: u64, protecao: u32) -> i64 {
    com_nome(27, nome, tamanho, protecao.into())
}
pub fn mapear(h: i64, acesso: u32, de: u64, tamanho: u64, e: u64) -> i64 {
    chamar5(29, [h as u64, acesso.into(), de, tamanho, e])
}
pub fn desmapear(e: u64) -> i64 {
    chamar(30, e, 0, 0, 0)
}

pub fn agora() -> u64 {
    chamar(20, 0, 0, 0, 0) as u64
}
/// (x, y, botões, soma dos passos da roda).
pub fn ponteiro() -> (u32, u32, u8, i16) {
    let v = chamar(22, 0, 0, 0, 0);
    (v as u32 & 0xffff, (v >> 16) as u32 & 0xffff, (v >> 32) as u8, (v >> 48) as i16)
}
/// Próximo toque: (dedo, fase, x, y). Fases: 0 baixou, 1 moveu, 2 subiu.
pub fn ler_toque(limite: u64) -> Option<(u8, u8, u32, u32)> {
    let v = chamar(48, limite, 0, 0, 0);
    (v >= 0).then_some(((v >> 32) as u8, (v >> 40) as u8, v as u32 & 0xffff, (v >> 16) as u32 & 0xffff))
}
/// Números do kernel: 0 quadros livres, 1 páginas que ainda podem ser prometidas, 2 e 3 páginas
/// que foram ao disco e voltaram, 4 lugares livres no disco, 5 processadores, 6 processador atual.
pub fn sistema(qual: u64) -> i64 {
    chamar(23, qual, 0, 0, 0)
}

/// Registro que o kernel entrega ao tratador de falhas.
#[repr(C)]
pub struct Falha {
    pub codigo: u32,
    _reservado: u32,
    pub instrucao: u64,
    /// 0 leitura, 1 gravação, 8 execução.
    pub acesso: u64,
    pub endereco: u64,
    /// De r15 a rax, na ordem inversa do comum; depois vetor, erro, rip, cs, indicadores, rsp, ss.
    pub r: [u64; 22],
}
pub const R11: usize = 4;
pub const RIP: usize = 17;
pub const INDICADORES: usize = 19;

/// Escolhe quem recebe as falhas deste processo.
pub fn tratar_falhas(f: extern "C" fn(&mut Falha) -> !) {
    assert_eq!(chamar(46, f as *const () as u64, 0, 0, 0), 0);
}
/// Volta ao ponto da falha, com os registradores que estão no registro.
pub fn continuar(f: &Falha) -> ! {
    chamar(47, f as *const Falha as u64, 0, 0, 0);
    unreachable!()
}

/// Junta o texto para a linha sair inteira, sem se misturar com a de outro programa.
pub struct Linha {
    b: [u8; 256],
    n: usize,
}

impl Write for Linha {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            let mut t = [0; 4];
            let t = c.encode_utf8(&mut t).as_bytes();
            if self.n + t.len() > self.b.len() {
                self.enviar();
            }
            self.b[self.n..self.n + t.len()].copy_from_slice(t);
            self.n += t.len();
        }
        Ok(())
    }
}

impl Linha {
    fn enviar(&mut self) {
        chamar(1, self.b.as_ptr() as u64, self.n as u64, 0, 0);
        self.n = 0;
    }
}

pub fn escrever(a: fmt::Arguments) {
    let mut l = Linha { b: [0; 256], n: 0 };
    let _ = l.write_fmt(a);
    l.enviar();
}

#[macro_export]
macro_rules! diga {
    ($($a:tt)*) => { $crate::escrever(format_args!("{}\n", format_args!($($a)*))) };
}

#[panic_handler]
fn panico(i: &core::panic::PanicInfo) -> ! {
    diga!("PÂNICO no programa: {i}");
    sair(101)
}
