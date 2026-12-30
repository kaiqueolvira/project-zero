//! Chamadas ao kernel e o mínimo para escrever um programa. Interface nossa e provisória.
#![no_std]

pub mod contas;

use basculante_comum::variaveis::{Bloco, Lugares};
use core::arch::asm;
use core::cell::UnsafeCell;
use core::fmt::{self, Write};
use core::net::{IpAddr, SocketAddr};
use core::sync::atomic::{AtomicBool, Ordering::{Acquire, Release}};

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
    let b = chamar(128, 0, 0, 0, 0);
    if b > 0 {
        chamar(128, 1, 0, 0, 0);
        liberar(b as u64, 0, 0x8000);
    }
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
        if t & 0x1_0000 == 0 && t >> 32 != 0 {
            return char::from_u32((t >> 32) as u32);
        }
    }
}
/// Próxima tecla que dê letra: o acento solto que veio antes, se houve, e a letra.
pub fn ler_com_acento(limite: u64) -> Option<(Option<char>, char)> {
    loop {
        let t = chamar(4, limite, 0, 0, 0);
        if t < 0 {
            return None;
        }
        if t & 0x1_0000 == 0 && t >> 32 != 0 {
            let acento = Some(char::from((t >> 24) as u8)).filter(|a| *a != '\0');
            return Some((acento, char::from_u32((t >> 32) as u32)?));
        }
    }
}
/// 0 americana, 1 brasileira. Devolve a anterior.
pub fn mudar_teclado(disposicao: u64) -> i64 {
    chamar(125, disposicao, 0, 0, 0)
}
fn com_nome(numero: u64, nome: &str, a: u64, b: u64) -> i64 {
    chamar(numero, nome.as_ptr() as u64, nome.len() as u64, a, b)
}
pub fn travas() -> i64 {
    chamar(129, 0, 0, 0, 0)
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
pub fn criar_temporizador(nome: &str, manual: bool) -> i64 {
    com_nome(120, nome, manual.into(), 0)
}
pub fn abrir_temporizador(nome: &str, acesso: u32) -> i64 {
    com_nome(123, nome, acesso.into(), 0)
}
/// `quando`, em unidades de 100 ns: negativo é a partir de agora; os outros, uma hora do relógio.
/// `periodo`, em milissegundos; zero para um sinal só.
pub fn armar(h: i64, quando: i64, periodo: u32) -> i64 {
    chamar(121, h as u64, quando as u64, periodo.into(), 0)
}
pub fn cancelar_temporizador(h: i64) -> i64 {
    chamar(122, h as u64, 0, 0, 0)
}
/// Hora do relógio, em unidades de 100 ns desde 1601.
pub fn hora() -> i64 {
    chamar(124, 0, 0, 0, 0)
}
pub fn criar_thread(f: extern "C" fn(u64) -> !, argumento: u64) -> i64 {
    chamar(13, f as *const () as u64, argumento, 0, 0)
}
pub fn criar_suspensa(f: extern "C" fn(u64) -> !, argumento: u64, pilha: u64) -> i64 {
    chamar(13, f as *const () as u64, argumento, pilha, 1)
}
/// Bytes guardados para tratar o estouro da pilha desta thread. Zero só consulta. Devolve o anterior.
pub fn garantir_pilha(n: u64) -> i64 {
    chamar(113, n, 0, 0, 0)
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
/// Páginas gravadas de um trecho reservado com vigia, até encher `lista`. Devolve quantas são.
pub fn gravadas(e: u64, tamanho: u64, lista: &mut [u64], esquecer: bool) -> i64 {
    chamar5(114, [e, tamanho, lista.as_mut_ptr() as u64, lista.len() as u64, esquecer.into()])
}
pub fn esquecer_gravadas(e: u64, tamanho: u64) -> i64 {
    chamar(115, e, tamanho, 0, 0)
}
pub fn criar_secao(nome: &str, tamanho: u64, protecao: u32) -> i64 {
    com_nome(27, nome, tamanho, protecao.into())
}
/// Seção com o conteúdo de um arquivo aberto; tamanho zero é o arquivo inteiro. Nome vazio, sem nome.
/// Handle e, no bit 32, se a seção já existia; as falhas são como as de arquivos.
pub fn secao_de_arquivo(arquivo: i64, nome: &str, tamanho: u64, protecao: u32) -> i64 {
    chamar5(116, [arquivo as u64, nome.as_ptr() as u64, tamanho, u64::from(protecao) | (nome.len() as u64) << 32, 0])
}
/// Leva ao arquivo o que foi mudado em um trecho de uma visão. Zero vai até o fim dela.
pub fn guardar_visao(e: u64, tamanho: u64) -> i64 {
    chamar(117, e, tamanho, 0, 0)
}
pub fn mapear(h: i64, acesso: u32, de: u64, tamanho: u64, e: u64) -> i64 {
    chamar5(29, [h as u64, acesso.into(), de, tamanho, e])
}
pub fn desmapear(e: u64) -> i64 {
    chamar(30, e, 0, 0, 0)
}

/// Aviso de uma porta de conclusão: a chave de quem a ligou, bytes ou mensagem do job, código de
/// erro e endereço do pedido ou número do processo.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Conclusao {
    pub chave: u64,
    pub bytes: u64,
    pub erro: u64,
    pub onde: u64,
}
/// `maximo` de threads trabalhando ao mesmo tempo; zero é uma por processador.
pub fn criar_porta_de_conclusao(maximo: u32) -> i64 {
    chamar(126, 0, maximo.into(), 0, 0)
}
pub fn postar(porta: i64, c: Conclusao) -> i64 {
    chamar5(126, [1, porta as u64, c.chave, c.bytes | c.erro << 32, c.onde])
}
/// Quantos avisos vieram; zero se o tempo acabou.
pub fn tirar_conclusoes(porta: i64, para: &mut [Conclusao], limite: u64) -> i64 {
    chamar5(126, [2, porta as u64, para.as_mut_ptr() as u64, para.len() as u64, limite])
}

pub fn criar_job() -> i64 {
    chamar(39, 0, 0, 0, 0)
}
pub fn associar(job: i64, processo: i64) -> i64 {
    chamar(40, job as u64, processo as u64, 0, 0)
}
/// Marcas dos limites que valem.
pub const MEMORIA_DO_PROCESSO: u64 = 1 << 36;
pub const MEMORIA_DO_JOB: u64 = 1 << 37;
pub const TEMPO_DO_PROCESSO: u64 = 1 << 38;
pub const TEMPO_DO_JOB: u64 = 1 << 39;
/// No fim do tempo do job, só avisar.
pub const SO_AVISAR: u64 = 1 << 40;
/// Memória de um processo e do job, em bytes; tempo de um processo e do job, em 100 ns.
pub fn limitar_job(job: i64, marcas: u64, [mp, mj, tp, tj]: [u64; 4]) -> i64 {
    let v = [marcas, mp, mj, tp, tj];
    chamar(127, 0, job as u64, v.as_ptr() as u64, 0)
}
/// Processos, ativos, encerrados por limite, tempo gasto em 100 ns, maior memória de um processo e
/// do job, em bytes.
pub fn contas_do_job(job: i64) -> [u64; 6] {
    let mut v = [0u64; 6];
    assert_eq!(chamar(127, 1, job as u64, v.as_mut_ptr() as u64, 0), 0);
    // SAFETY: vetor nosso, que o kernel acabou de preencher.
    unsafe { (&raw const v).read_volatile() }
}
/// Os avisos do job passam a ir para a porta, com esta chave.
pub fn ligar_porta(job: i64, porta: i64, chave: u64) -> i64 {
    chamar(127, 2, job as u64, porta as u64, chave)
}

// --- variáveis por thread ---

struct Variaveis {
    ocupada: AtomicBool,
    lugares: UnsafeCell<Lugares>,
}
// SAFETY: só quem liga `ocupada` toca nos lugares.
unsafe impl Sync for Variaveis {}
static VARIAVEIS: Variaveis = Variaveis { ocupada: AtomicBool::new(false), lugares: UnsafeCell::new(Lugares::novo()) };

fn com_lugares<R>(f: impl FnOnce(&mut Lugares) -> R) -> R {
    while VARIAVEIS.ocupada.swap(true, Acquire) {
        ceder();
    }
    // SAFETY: a vez é nossa até desligar `ocupada`.
    let r = f(unsafe { &mut *VARIAVEIS.lugares.get() });
    VARIAVEIS.ocupada.store(false, Release);
    r
}

/// Bloco desta thread, criado no primeiro uso.
fn bloco() -> &'static mut Bloco {
    let mut b = chamar(128, 0, 0, 0, 0);
    if b == 0 {
        b = alocar(size_of::<Bloco>() as u64);
        assert!(b > 0, "sem memória para as variáveis da thread");
        // SAFETY: memória nova, zerada e do tamanho do bloco.
        unsafe { (*(b as *mut Bloco)).eu = b as u64 };
        assert_eq!(chamar(128, 1, b as u64, 0, 0), 0);
    }
    // SAFETY: só esta thread recebe este endereço, e ele vale até ela sair.
    unsafe { &mut *(b as *mut Bloco) }
}
pub fn pegar_lugar() -> Option<usize> {
    let b = bloco();
    com_lugares(|l| l.pegar().inspect(|n| b.zerar(*n)))
}
pub fn soltar_lugar(n: usize) -> bool {
    com_lugares(|l| l.soltar(n))
}
pub fn ler_lugar(n: usize) -> Option<u64> {
    let b = bloco();
    com_lugares(|l| b.ler(l, n))
}
pub fn por_lugar(n: usize, v: u64) -> bool {
    let b = bloco();
    com_lugares(|l| b.por(l, n, v))
}
/// Endereço do bloco, lido pelo registrador GS. A thread já precisa ter usado uma variável.
pub fn bloco_por_gs() -> u64 {
    let r;
    // SAFETY: o kernel mantém a base do registrador no bloco, que começa pelo próprio endereço.
    unsafe { asm!("mov {}, gs:[0]", out(reg) r, options(nostack, readonly, preserves_flags)) };
    r
}

pub fn agora() -> u64 {
    chamar(20, 0, 0, 0, 0) as u64
}
/// Pede que o relógio acorde este programa com atraso de até `ms`; negativo se recusado.
pub fn pedir_pulso(ms: u64) -> i64 {
    chamar(110, ms, 0, 0, 0)
}
/// Desfaz um pedido do mesmo valor; negativo se não havia.
pub fn desistir_do_pulso(ms: u64) -> i64 {
    chamar(111, ms, 0, 0, 0)
}
/// Tamanho do pulso do sistema agora, em unidades de 100 ns.
pub fn pulso_atual() -> i64 {
    chamar(112, 0, 0, 0, 0)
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
/// que foram ao disco e voltaram, 4 lugares livres no disco, 5 processadores, 6 processador atual, 12 bytes que o kernel
/// tem alocados, 13 processos vivos, 17 o maior número de pedidos juntos em um disco.
pub fn sistema(qual: u64) -> i64 {
    chamar(23, qual, 0, 0, 0)
}

/// Registro que o kernel entrega ao tratador de falhas.
#[repr(C)]
pub struct Falha {
    pub codigo: u32,
    /// Com a falta de uma página de arquivo, o erro do disco.
    pub motivo: u32,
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

// --- arquivos ---

pub const LEITURA: u32 = 0x8000_0000;
pub const ESCRITA: u32 = 0x4000_0000;
pub const COMPARTILHA_TUDO: u32 = 7;
pub const CRIAR_NOVO: u32 = 1;
pub const CRIAR_SEMPRE: u32 = 2;
pub const ABRIR_EXISTENTE: u32 = 3;
pub const ABRIR_SEMPRE: u32 = 4;
pub const SEM_ESPERAR: u32 = 0x4000_0000;
/// Posições especiais: o fim do arquivo e a guardada nele.
pub const NO_FIM: u64 = u64::MAX;
pub const NA_POSICAO: u64 = u64::MAX - 1;

/// Código de erro do Windows de uma falha de arquivo; zero se deu certo.
pub fn erro_de_arquivo(r: i64) -> u32 {
    match r {
        0.. => 0,
        -1 | -2 => 6,
        -3 => 87,
        -6 => 998,
        -13 => 5,
        ..=-1000 => (-r - 1000) as u32,
        r => panic!("erro inesperado {r}"),
    }
}

/// Pedido que não faz a thread esperar. Precisa ficar no lugar até terminar.
#[repr(C)]
#[derive(Default)]
pub struct Sobreposto {
    pub situacao: u64,
    pub feitos: u64,
    pub pos: u64,
    pub evento: i64,
}
pub const PENDENTE: u32 = 997;
pub const CANCELADO: u32 = 995;

impl Sobreposto {
    /// Situação e bytes, como o kernel deixou.
    pub fn ver(&self) -> (u32, u64) {
        // SAFETY: campos nossos, que o kernel pode mudar a qualquer momento.
        unsafe { ((&raw const self.situacao).read_volatile() as u32, (&raw const self.feitos).read_volatile()) }
    }
}

/// Handle e, no bit 32, se o arquivo já existia.
pub fn abrir_arquivo(caminho: &str, acesso: u32, compartilha: u32, disposicao: u32, opcoes: u32) -> i64 {
    chamar5(49, [
        caminho.as_ptr() as u64,
        caminho.len() as u64,
        u64::from(acesso) | u64::from(compartilha) << 32,
        u64::from(opcoes) | u64::from(disposicao) << 32,
        0,
    ])
}
/// O mesmo, com as permissões do arquivo que for criado.
pub fn abrir_arquivo_com(caminho: &str, acesso: u32, disposicao: u32, g: Guarda) -> i64 {
    assert!(g.addr().is_multiple_of(2));
    chamar5(49, [
        caminho.as_ptr() as u64,
        caminho.len() as u64,
        u64::from(acesso) | u64::from(COMPARTILHA_TUDO) << 32,
        u64::from(disposicao) << 32,
        g as u64,
    ])
}
pub fn ler_arquivo(h: i64, b: &mut [u8], pos: u64) -> i64 {
    chamar5(50, [h as u64, b.as_mut_ptr() as u64, b.len() as u64, pos, 0])
}
pub fn gravar_arquivo(h: i64, b: &[u8], pos: u64) -> i64 {
    chamar5(51, [h as u64, b.as_ptr() as u64, b.len() as u64, pos, 0])
}
/// # Safety
/// `b` e `o` precisam continuar no lugar, sem outro uso, até o pedido terminar.
pub unsafe fn ler_sem_esperar(h: i64, b: *mut u8, n: usize, o: *mut Sobreposto) -> u32 {
    erro_de_arquivo(chamar5(50, [h as u64, b as u64, n as u64, 0, o as u64]))
}
/// # Safety
/// Como em `ler_sem_esperar`.
pub unsafe fn gravar_sem_esperar(h: i64, b: *const u8, n: usize, o: *mut Sobreposto) -> u32 {
    erro_de_arquivo(chamar5(51, [h as u64, b as u64, n as u64, 0, o as u64]))
}
/// Modos de `travar_parte`.
pub const SEM_AGUARDAR: u64 = 1;
pub const EXCLUSIVA: u64 = 2;
/// Trava uma parte. Se é de outro, espera a vez, a não ser com `SEM_AGUARDAR`.
pub fn travar_parte(h: i64, modo: u64, inicio: u64, n: u64) -> u32 {
    erro_de_arquivo(chamar5(130, [h as u64, modo, inicio, n, 0]))
}
/// # Safety
/// `o`, que diz o começo, precisa continuar no lugar, sem outro uso, até o pedido terminar.
pub unsafe fn travar_sem_esperar(h: i64, modo: u64, n: u64, o: *mut Sobreposto) -> u32 {
    erro_de_arquivo(chamar5(130, [h as u64, modo, 0, n, o as u64]))
}
/// O começo e o tamanho precisam ser os mesmos da trava.
pub fn destravar_parte(h: i64, inicio: u64, n: u64) -> u32 {
    erro_de_arquivo(chamar(131, h as u64, inicio, n, 0))
}
/// Espera algo mudar em uma pasta. O filtro do primeiro pedido vale para todos os do handle. Zero
/// bytes: mudou mais do que cabia.
pub fn avisos(h: i64, b: &mut [u8], arvore: bool, filtro: u32) -> i64 {
    chamar5(132, [h as u64, b.as_mut_ptr() as u64, b.len() as u64 | u64::from(arvore) << 32, filtro.into(), 0])
}
/// # Safety
/// Como em `ler_sem_esperar`.
pub unsafe fn avisos_sem_esperar(h: i64, b: *mut u8, n: usize, arvore: bool, filtro: u32, o: *mut Sobreposto) -> u32 {
    erro_de_arquivo(chamar5(132, [h as u64, b as u64, n as u64 | u64::from(arvore) << 32, filtro.into(), o as u64]))
}
/// Criação, último acesso e última gravação, em 100 ns desde 1601.
pub fn datas(h: i64) -> Result<[u64; 3], u32> {
    let mut d = [0u64; 3];
    match erro_de_arquivo(chamar(133, h as u64, d.as_mut_ptr() as u64, 0, 0)) {
        0 => Ok(d),
        e => Err(e),
    }
}
/// Zero deixa a data como está; `u64::MAX` também, e ela para de mudar ao gravar por este handle.
pub fn mudar_datas(h: i64, d: [u64; 3]) -> u32 {
    erro_de_arquivo(chamar(134, h as u64, d[0], d[1], d[2]))
}
/// Cancela um pedido, ou todos com `o` nulo.
pub fn cancelar(h: i64, o: *const Sobreposto, so_desta_thread: bool) -> u32 {
    erro_de_arquivo(chamar(52, h as u64, o as u64, so_desta_thread.into(), 0))
}
pub fn cancelar_espera(thread: i64) -> u32 {
    erro_de_arquivo(chamar(53, thread as u64, 0, 0, 0))
}
/// 0 tamanho, 1 mudar tamanho, 2 levar ao disco, 3 marcar para sair ao fechar, 4 posição, 5 mudar
/// posição, 6 atributos.
pub fn no_arquivo(h: i64, qual: u64, valor: u64) -> i64 {
    chamar(54, h as u64, qual, valor, 0)
}
/// 0 excluir, 1 remover pasta, 2 criar pasta, 3 atributos, 4 mudar atributos.
pub fn no_caminho(qual: u64, caminho: &str, valor: u64) -> i64 {
    chamar(55, qual, caminho.as_ptr() as u64, caminho.len() as u64, valor)
}
pub fn mover(de: &str, para: &str, substituir: bool) -> i64 {
    dois_textos(5, de, para, substituir.into())
}
fn dois_textos(qual: u64, a: &str, b: &str, valor: u64) -> i64 {
    let mut t = [0; 512];
    let n = a.len() + b.len();
    t[..a.len()].copy_from_slice(a.as_bytes());
    t[a.len()..n].copy_from_slice(b.as_bytes());
    chamar(55, qual, t.as_ptr() as u64, n as u64, (a.len() as u64) << 32 | valor)
}
/// Muda o nome do volume em que o caminho está.
pub fn mudar_rotulo(caminho: &str, rotulo: &str) -> i64 {
    dois_textos(9, caminho, rotulo, 0)
}
/// Descreve o volume do caminho em `b`: formato, série, total, livres e o rótulo. Devolve o tamanho.
pub fn volume(caminho: &str, b: &mut [u8]) -> i64 {
    chamar5(55, [8, caminho.as_ptr() as u64, caminho.len() as u64, b.len() as u64, b.as_mut_ptr() as u64])
}
/// Chama `f` com o nome, os atributos e o tamanho de cada item. `b` guarda a lista inteira.
pub fn listar(caminho: &str, b: &mut [u8], mut f: impl FnMut(&str, u16, u64)) -> i64 {
    let n = chamar5(55, [6, caminho.as_ptr() as u64, caminho.len() as u64, b.len() as u64, b.as_mut_ptr() as u64]);
    let mut i = 0;
    while i < n.max(0) as usize {
        let campo = |de: usize, n: usize| (0..n).fold(0u64, |v, k| v | u64::from(b[i + de + k]) << (k * 8));
        let fim = i + 16 + campo(0, 2) as usize;
        f(core::str::from_utf8(&b[i + 16..fim]).expect("nome"), campo(2, 2) as u16, campo(8, 8));
        i = fim;
    }
    n
}
/// Leva ao disco tudo o que o volume tem à espera.
pub fn descarregar() -> i64 {
    chamar(56, 0, 0, 0, 0)
}

// --- registro ---

pub const TODA_CHAVE: u32 = 0xf_003f;
pub const LER_CHAVE: u32 = 0x2_0019;
/// Opções de `chave`.
pub const CRIAR: u32 = 1;
pub const VOLATIL: u32 = 2;
pub const CRIAR_ATALHO: u32 = 8;
/// Se a última do caminho é um atalho, é ele que se quer, não o destino.
pub const NO_ATALHO: u32 = 16;

/// Texto em UTF-16, sem memória dinâmica.
pub struct Letras([u16; 300], usize);
impl Letras {
    pub fn de(t: &str) -> Self {
        let mut b = [0; 300];
        let mut n = 0;
        for c in t.encode_utf16() {
            b[n] = c;
            n += 1;
        }
        Letras(b, n)
    }
    fn args(&self) -> (u64, u64) {
        (self.0.as_ptr() as u64, self.1 as u64)
    }
}

/// Handle e, no bit 32, se já existia. `de` e `transacao` podem ser zero.
pub fn chave_com(de: i64, transacao: i64, caminho: &str, acesso: u32, opcoes: u32, guarda: Guarda) -> i64 {
    let c = Letras::de(caminho);
    let (onde, n) = c.args();
    let pedido = [de as u64 & 0xffff_ffff | (transacao as u64) << 32, onde, n | u64::from(acesso) << 32, opcoes.into(), guarda as u64];
    chamar(78, pedido.as_ptr() as u64, 0, 0, 0)
}
/// Cria ou abre dizendo a classe do que for criado. Só o handle.
pub fn chave_com_classe(de: i64, caminho: &str, opcoes: u32, classe: &str) -> i64 {
    let (c, k) = (Letras::de(caminho), Letras::de(classe));
    let (onde, n) = c.args();
    let pedido = [
        de as u64 & 0xffff_ffff, onde, n | u64::from(TODA_CHAVE) << 32, u64::from(opcoes) | k.args().1 << 32, 0, k.args().0,
    ];
    let h = chamar(78, pedido.as_ptr() as u64, 0, 0, 0);
    if h < 0 { h } else { h & 0xffff_ffff }
}
/// Põe a classe em `b` e devolve quantas letras ela tem.
pub fn classe_da_chave(h: i64, b: &mut [u16]) -> i64 {
    let mut r = [0u32; 8];
    chamar(81, h as u64, r.as_mut_ptr() as u64, b.as_mut_ptr() as u64, b.len() as u64 * 2)
}
/// Cria ou abre com todos os direitos. Só o handle.
pub fn criar_chave(de: i64, caminho: &str) -> i64 {
    let h = chave_com(de, 0, caminho, TODA_CHAVE, CRIAR, core::ptr::null());
    if h < 0 { h } else { h & 0xffff_ffff }
}
pub fn abrir_chave(de: i64, caminho: &str, acesso: u32) -> i64 {
    let h = chave_com(de, 0, caminho, acesso, 0, core::ptr::null());
    if h < 0 { h } else { h & 0xffff_ffff }
}
/// `tudo`: 0 só a chave, 1 ela e o que há dentro, 2 só o que há dentro.
pub fn excluir_chave(h: i64, caminho: &str, tudo: u64) -> u32 {
    let c = Letras::de(caminho);
    erro_de_arquivo(chamar(79, h as u64, c.args().0, c.args().1, tudo))
}
pub fn renomear_chave(h: i64, caminho: &str, nome: &str) -> u32 {
    let (c, n) = (Letras::de(caminho), Letras::de(nome));
    erro_de_arquivo(chamar(80, h as u64, c.args().0, c.args().1 | n.args().1 << 32, n.args().0))
}
/// Filhos, valores, maiores tamanhos (nome de filho, nome de valor, valor e classe) e a hora.
pub fn resumo_da_chave(h: i64, r: &mut [u32; 8]) -> u32 {
    erro_de_arquivo(chamar(81, h as u64, r.as_mut_ptr() as u64, 0, 0))
}
/// Hora, letras do nome e da classe, o nome e a classe.
pub fn filho_da_chave(h: i64, i: u32, b: &mut [u8]) -> u32 {
    erro_de_arquivo(chamar(82, h as u64, i.into(), b.as_mut_ptr() as u64, b.len() as u64))
}
/// Tipo, tamanho, letras do nome e zero, com 4 bytes cada, e os dados.
pub fn ler_valor(h: i64, nome: &str, b: &mut [u8]) -> u32 {
    let n = Letras::de(nome);
    erro_de_arquivo(chamar5(83, [h as u64, n.args().0, n.args().1, b.as_mut_ptr() as u64, b.len() as u64]))
}
/// O mesmo, com o nome antes dos dados.
pub fn valor_numero(h: i64, i: u32, b: &mut [u8]) -> u32 {
    erro_de_arquivo(chamar(84, h as u64, i.into(), b.as_mut_ptr() as u64, b.len() as u64))
}
pub fn por_valor(h: i64, nome: &str, tipo: u32, dados: &[u8]) -> u32 {
    let n = Letras::de(nome);
    erro_de_arquivo(chamar5(85, [h as u64, n.args().0, n.args().1 | u64::from(tipo) << 32, dados.as_ptr() as u64, dados.len() as u64]))
}
pub fn tirar_valor(h: i64, nome: &str) -> u32 {
    let n = Letras::de(nome);
    erro_de_arquivo(chamar(86, h as u64, n.args().0, n.args().1, 0))
}
pub fn avisar_da_chave(h: i64, evento: i64, filtro: u32, tudo: bool) -> u32 {
    erro_de_arquivo(chamar(87, h as u64, evento as u64, filtro.into(), tudo.into()))
}
pub fn transacao() -> i64 {
    chamar(88, 0, 0, 0, 0)
}
pub fn terminar_transacao(h: i64, vale: bool) -> u32 {
    erro_de_arquivo(chamar(89, h as u64, vale.into(), 0, 0))
}
/// Leva ao disco. A chave só precisa valer.
pub fn guardar_registro(h: i64) -> u32 {
    erro_de_arquivo(chamar(90, h as u64, 0, 0, 0))
}

// --- segurança ---

/// Bytes de um descritor com o tamanho na frente, como as chamadas recebem.
pub type Guarda = *const u8;

/// Faz uma ficha com os bytes que `ler_ficha` dá. Só para o sistema.
pub fn criar_ficha(b: &[u8]) -> i64 {
    chamar(57, b.as_ptr() as u64, b.len() as u64, 0, 0)
}
pub fn abrir_ficha(processo: i64, acesso: u32) -> i64 {
    chamar(58, processo as u64, acesso.into(), 0, 0)
}
pub fn ler_ficha(h: i64, b: &mut [u8]) -> i64 {
    chamar(59, h as u64, b.as_mut_ptr() as u64, b.len() as u64, 0)
}
/// `b`: sinais, quantos só negam, quantos restritos e as identidades.
pub fn enfraquecer(h: i64, b: &[u8]) -> i64 {
    chamar(60, h as u64, b.as_ptr() as u64, b.len() as u64, 0)
}
/// 0 liga privilégios, 1 desliga, 2 muda a integridade.
pub fn ajustar_ficha(h: i64, qual: u64, valor: u64) -> i64 {
    chamar(61, h as u64, qual, valor, 0)
}
/// A thread passa a agir com a ficha; zero volta à do processo.
pub fn agir_como(h: i64) -> i64 {
    chamar(62, h as u64, 0, 0, 0)
}
pub fn conferir(ficha: i64, g: Guarda, pedido: u32, mapa: &[u32; 4]) -> i64 {
    chamar(63, ficha as u64, g as u64, pedido.into(), mapa.as_ptr() as u64)
}
pub fn ler_guarda(h: i64, quais: u32, b: &mut [u8]) -> i64 {
    chamar(64, h as u64, quais.into(), b.as_mut_ptr() as u64, b.len() as u64)
}
pub fn mudar_guarda(h: i64, quais: u32, g: Guarda) -> i64 {
    chamar(65, h as u64, quais.into(), g as u64, 0)
}
pub fn abrir_processo(numero: u64, acesso: u32) -> i64 {
    chamar(66, numero, acesso.into(), 0, 0)
}
pub fn abrir_thread(numero: u64, acesso: u32) -> i64 {
    chamar(66, numero, acesso.into(), 2, 0)
}
/// Processo, pedido, 1 se foi permitido e quem pediu. Zero se não há nada.
pub fn ler_aviso(b: &mut [u8]) -> i64 {
    chamar(67, b.as_mut_ptr() as u64, b.len() as u64, 0, 0)
}
pub fn regras_dos_nomes(g: Guarda) -> i64 {
    chamar(68, g as u64, 0, 0, 0)
}
pub fn acesso_de(h: i64) -> i64 {
    chamar(69, h as u64, 0, 0, 0)
}
/// Número deste processo e desta thread.
pub fn quem_sou() -> (u64, u64) {
    let v = chamar(21, 0, 0, 0, 0) as u64;
    (v >> 32, v & 0xffff_ffff)
}

pub fn sortear() -> [u8; 8] {
    let mut b = [0; 8];
    assert_eq!(chamar(107, b.as_mut_ptr() as u64, 0, 0, 0), 0);
    b
}
/// Número de uma sessão nova. Só para o sistema.
pub fn nova_sessao() -> i64 {
    chamar(106, 0, 0, 0, 0)
}
/// Sessão do processo de número `id`.
pub fn sessao_de(id: u64) -> i64 {
    chamar(106, 1, id, 0, 0)
}
/// Encerra todos os programas da sessão. Devolve quantos eram.
pub fn encerrar_sessao(sessao: u64, codigo: u32) -> i64 {
    chamar(106, 2, sessao, codigo.into(), 0)
}

// --- mensagens entre processos ---

pub const ANONIMO: u64 = 0;
pub const IDENTIFICAR: u64 = 1;
pub const REPRESENTAR: u64 = 2;

pub fn criar_porta(nome: &str, maximo: u64, g: Guarda) -> i64 {
    com_nome(70, nome, maximo, g as u64)
}
pub fn ligar(nome: &str, confianca: u64) -> i64 {
    com_nome(71, nome, confianca, 0)
}
/// Ligação mais antiga à espera; -10 se não há nenhuma. A porta pode ser esperada como um evento.
pub fn atender(porta: i64) -> i64 {
    chamar(72, porta as u64, 0, 0, 0)
}
/// Cada anexo é um handle e os direitos que vão com ele; `u32::MAX` manda todos.
pub fn enviar(canal: i64, b: &[u8], anexos: &[(u32, u32)]) -> i64 {
    enviar_esperando(canal, b, anexos, 0)
}
/// O mesmo, esperando até `ms` por espaço se há mensagens demais ainda não recebidas.
pub fn enviar_esperando(canal: i64, b: &[u8], anexos: &[(u32, u32)], ms: u32) -> i64 {
    let mut l = [[0u32; 2]; 8];
    let Some(l) = l.get_mut(..anexos.len()) else { return -3 };
    l.iter_mut().zip(anexos).for_each(|(l, a)| *l = [a.0, a.1]);
    chamar5(73, [canal as u64, b.as_ptr() as u64, b.len() as u64, l.as_ptr() as u64, l.len() as u64 | u64::from(ms) << 32])
}
/// Bytes e número de handles recebidos, sem esperar: -10 se não há mensagem, -11 se o outro fechou.
pub fn tentar_receber(canal: i64, b: &mut [u8], h: &mut [u32]) -> Result<(usize, usize), i64> {
    let r = chamar5(74, [canal as u64, b.as_mut_ptr() as u64, b.len() as u64, h.as_mut_ptr() as u64, h.len() as u64]);
    if r < 0 { Err(r) } else { Ok((r as u32 as usize, (r >> 32) as usize)) }
}
pub fn receber(canal: i64, b: &mut [u8], h: &mut [u32]) -> Result<(usize, usize), i64> {
    loop {
        match tentar_receber(canal, b, h) {
            Err(-10) => _ = esperar_um(canal, SEM_LIMITE),
            r => return r,
        }
    }
}
/// Bytes e, na metade alta, handles da próxima mensagem.
pub fn proxima_mensagem(canal: i64) -> i64 {
    chamar(75, canal as u64, 0, 0, 0)
}
/// Número do processo do outro lado.
pub fn outro_lado(canal: i64) -> i64 {
    chamar(76, canal as u64, 0, 0, 0)
}
pub fn ficha_do_outro(canal: i64, b: &mut [u8]) -> i64 {
    chamar(76, canal as u64, b.as_mut_ptr() as u64, b.len() as u64, 0)
}
/// A thread age como quem se ligou, até `agir_como(0)`.
pub fn agir_como_outro(canal: i64) -> i64 {
    chamar(77, canal as u64, 0, 0, 0)
}

/// Anotação de um acontecimento; ver `basculante_comum::rastro`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Evento {
    pub hora: u64,
    pub tipo: u16,
    pub processador: u16,
    pub processo: u32,
    pub a: u64,
    pub b: u64,
}

/// Lê a partir do acontecimento `de`. Devolve o número do primeiro lido e quantos vieram, ou o erro.
pub fn ler_rastro(de: u64, b: &mut [Evento]) -> (u64, i64) {
    #[repr(C)]
    struct Lote(u64, [Evento; 64]);
    let mut l = Lote(0, [Evento::default(); 64]);
    let n = chamar(91, de, &raw mut l as u64, b.len().min(64) as u64, 0);
    let k = n.max(0) as usize;
    b[..k].copy_from_slice(&l.1[..k]);
    (l.0, n)
}
pub fn escolher_rastro(quais: u64) -> i64 {
    chamar(92, quais, 0, 0, 0)
}
pub fn anotar(a: u64, b: u64) -> i64 {
    chamar(93, a, b, 0, 0)
}
/// Derruba o kernel, se ele estiver em teste.
pub fn derrubar(como: u64) -> i64 {
    chamar(94, como, 0, 0, 0)
}

// --- rede ---

pub const TCP: u64 = 0;
pub const UDP: u64 = 1;
pub const ECO: u64 = 2;

fn por_endereco(a: SocketAddr) -> [u8; 20] {
    let mut b = [0; 20];
    b[2..4].copy_from_slice(&a.port().to_le_bytes());
    match a.ip() {
        IpAddr::V4(i) => {
            b[0] = 4;
            b[4..8].copy_from_slice(&i.octets());
        }
        IpAddr::V6(i) => {
            b[0] = 6;
            b[4..].copy_from_slice(&i.octets());
        }
    }
    b
}
fn tirar_endereco(b: &[u8]) -> SocketAddr {
    let mut o = [0; 16];
    o.copy_from_slice(&b[4..20]);
    let ip = if b[0] == 4 { IpAddr::from([o[0], o[1], o[2], o[3]]) } else { IpAddr::from(o) };
    SocketAddr::new(ip, u16::from_le_bytes([b[2], b[3]]))
}

pub fn soquete(especie: u64, v6: bool) -> i64 {
    chamar(97, especie, v6.into(), 0, 0)
}
/// Escolhe o endereço daqui e devolve qual ficou.
pub fn prender(h: i64, a: SocketAddr) -> Result<SocketAddr, i64> {
    let mut b = por_endereco(a);
    match chamar(98, h as u64, 0, b.as_mut_ptr() as u64, 0) {
        0 => Ok(tirar_endereco(&b)),
        e => Err(e),
    }
}
pub fn ligar_a(h: i64, a: SocketAddr, limite: u64) -> i64 {
    chamar(98, h as u64, 1, por_endereco(a).as_ptr() as u64, limite)
}
/// O endereço daqui, ou o de lá.
pub fn endereco(h: i64, de_la: bool) -> Result<SocketAddr, i64> {
    let mut b = [0; 20];
    match chamar(98, h as u64, 2 + u64::from(de_la), b.as_mut_ptr() as u64, 0) {
        0 => Ok(tirar_endereco(&b)),
        e => Err(e),
    }
}
pub fn escutar(h: i64, cabem: u64) -> i64 {
    chamar(102, h as u64, 0, cabem, 0)
}
pub fn terminar(h: i64, qual: u64) -> i64 {
    chamar(102, h as u64, 1, qual, 0)
}
pub fn aceitar(h: i64, limite: u64) -> Result<(i64, SocketAddr), i64> {
    let mut b = [0; 20];
    match chamar(99, h as u64, b.as_mut_ptr() as u64, limite, 0) {
        e @ ..0 => Err(e),
        n => Ok((n, tirar_endereco(&b))),
    }
}
pub fn mandar(h: i64, b: &[u8], limite: u64) -> i64 {
    chamar5(100, [h as u64, b.as_ptr() as u64, b.len() as u64, 0, limite])
}
pub fn mandar_para(h: i64, b: &[u8], a: SocketAddr) -> i64 {
    chamar5(100, [h as u64, b.as_ptr() as u64, b.len() as u64, por_endereco(a).as_ptr() as u64, 0])
}
pub fn receber_ate(h: i64, b: &mut [u8], limite: u64) -> i64 {
    chamar5(101, [h as u64, b.as_mut_ptr() as u64, b.len() as u64, 0, limite])
}
pub fn receber_de(h: i64, b: &mut [u8], limite: u64) -> Result<(usize, SocketAddr), i64> {
    let mut a = [0; 20];
    match chamar5(101, [h as u64, b.as_mut_ptr() as u64, b.len() as u64, a.as_mut_ptr() as u64, limite]) {
        e @ ..0 => Err(e),
        n => Ok((n as usize, tirar_endereco(&a))),
    }
}
/// Troca cada interesse (1 ler, 2 gravar) pelo que há, com 4 para falha.
pub fn esperar_soquetes(v: &mut [[u64; 2]], limite: u64) -> i64 {
    chamar(103, v.as_mut_ptr() as u64, v.len() as u64, limite, 0)
}
/// Endereços de um nome; devolve quantos há.
pub fn procurar_nome(nome: &str, v: &mut [IpAddr], limite: u64) -> i64 {
    let mut b = [0; 20 * 16];
    let cabem = v.len().min(16);
    let r = chamar5(104, [nome.as_ptr() as u64, nome.len() as u64, b.as_mut_ptr() as u64, cabem as u64, limite]);
    b.chunks(20).zip(v).take(r.max(0) as usize).for_each(|(b, v)| *v = tirar_endereco(b).ip());
    r
}
/// Itens da configuração de uma placa: o que é, bits da rede, pronto, escolhido por nós e o
/// endereço. Devolve se há cabo.
pub fn ver_placa(n: u64, mut f: impl FnMut(u8, u8, bool, bool, IpAddr)) -> bool {
    let mut b = [0; 24 * 32];
    let r = chamar(105, n, b.as_mut_ptr() as u64, 32, 0);
    if r < 0 {
        return false;
    }
    b.chunks(24).take((r as u32) as usize).for_each(|b| f(b[0], b[1], b[2] != 0, b[3] != 0, tirar_endereco(&b[4..]).ip()));
    r >> 32 != 0
}
