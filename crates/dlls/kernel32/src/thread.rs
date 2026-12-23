//! Threads do programa: bloco de dados, pilha e começo da execução.

use crate::canais::{objeto, por_na_tabela, Coisa, ESTA_THREAD};
use crate::excecoes::{entrar, sair_para, trancar_reserva, RESERVA_DA_PILHA};
use crate::objetos::{Estado, Objeto};
use crate::*;
use basculante_plataforma::espera::{acordar, esperar};
use basculante_plataforma::relogio;
use basculante_plataforma::{
    definir_gs, faltas, id_da_thread, limites_da_pilha, processos, Memoria, PAGINA,
};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

/// Variáveis por thread declaradas pelo programa.
pub struct Tls {
    /// Valores iniciais, já com o trecho zerado no fim.
    pub modelo: Vec<u8>,
    pub alinhamento: usize,
    /// Funções avisadas no começo e no fim do processo e das threads.
    pub avisos: Vec<usize>,
}

thread_local! {
    /// Começo, fim da parte utilizável da pilha e se a reserva já foi aberta.
    static PILHA: Cell<(u64, u64, bool)> = const { Cell::new((0, 0, true)) };
    /// Página mais baixa que a pilha já pareceu usar.
    static MENOR_USO: Cell<usize> = const { Cell::new(usize::MAX) };
    /// Memória que precisa durar tanto quanto a thread.
    static BLOCOS: RefCell<Vec<Memoria>> = const { RefCell::new(Vec::new()) };
}

/// Limites entre os quais fica a pilha desta thread.
pub fn pilha() -> (u64, u64) {
    let (baixo, alto, _) = PILHA.get();
    (baixo, alto)
}

/// Como o endereço aparece em `VirtualQuery`, se for da pilha desta thread: começo da pilha, fim
/// do trecho e proteção. No Windows a pilha cresce aos poucos, com três páginas de guarda antes da
/// parte em uso; aqui ela já nasce inteira, e a divisão é calculada pelo que a thread já usou.
pub fn trecho_da_pilha(endereco: usize) -> Option<(usize, usize, u32)> {
    const FOLGA: usize = 4 * PAGINA;
    const COM_GUARDA: usize = 3 * PAGINA;
    let aqui = 0u8;
    let (baixo, alto) = pilha();
    let (baixo, alto) = (baixo as usize, (alto as usize).next_multiple_of(PAGINA));
    if !(baixo..alto).contains(&endereco) {
        return None;
    }
    let topo = &raw const aqui as usize / PAGINA * PAGINA;
    let usada = topo.saturating_sub(FOLGA).min(MENOR_USO.get());
    let usada = usada.max(baixo + PAGINA + COM_GUARDA);
    MENOR_USO.set(usada);
    let guarda = usada - COM_GUARDA;
    Some(match endereco {
        e if e >= usada => (baixo, alto, 4),
        e if e >= guarda => (baixo, usada, 4 | memoria::GUARDA),
        _ => (baixo, guarda, memoria::VAZIA),
    })
}

/// Se o endereço está na reserva trancada, abre a reserva. Chamada dentro de sinal.
pub fn abrir_reserva(endereco: u64) -> bool {
    let (baixo, alto, aberta) = PILHA.get();
    if aberta || !(baixo..baixo + RESERVA_DA_PILHA as u64).contains(&endereco) {
        return false;
    }
    PILHA.set((baixo, alto, true));
    trancar_reserva(baixo as usize, false)
}

/// Quantos módulos podem ter variáveis por thread ao mesmo tempo: o vetor ocupa uma página.
pub const TLS_DE_MODULOS: usize = PAGINA / 8;

/// Variáveis dos módulos em uma thread.
struct TlsDaThread {
    thread: u32,
    /// Endereço do vetor que o programa acha pelo GS.
    vetor: usize,
    dados: Vec<(u32, Memoria)>,
}
static TLS_DAS_THREADS: Mutex<Vec<TlsDaThread>> = Mutex::new(Vec::new());

fn tls_das_threads() -> MutexGuard<'static, Vec<TlsDaThread>> {
    TLS_DAS_THREADS.lock().unwrap_or_else(|e| e.into_inner())
}

impl TlsDaThread {
    fn anotar(&self, indice: u32, endereco: usize) {
        let onde = self.vetor + indice as usize * 8;
        // SAFETY: o vetor dura mais que este registro, e o índice é menor que `TLS_DE_MODULOS`.
        unsafe { (onde as *mut usize).write_volatile(endereco) };
    }

    fn dar(&mut self, indice: u32, tls: &Tls) -> Option<()> {
        if self.dados.iter().any(|(i, _)| *i == indice) {
            return Some(());
        }
        let mut dados = Memoria::reservar(None, (tls.modelo.len() + tls.alinhamento).max(1))?;
        let desvio = dados.endereco().next_multiple_of(tls.alinhamento) - dados.endereco();
        dados.bytes()[desvio..desvio + tls.modelo.len()].copy_from_slice(&tls.modelo);
        self.anotar(indice, dados.endereco() + desvio);
        self.dados.push((indice, dados));
        Some(())
    }
}

/// Dá as variáveis de um módulo novo às threads que já existem. Falso se faltar memória.
pub fn dar_tls(indice: u32, tls: &Tls) -> bool {
    tls_das_threads()
        .iter_mut()
        .all(|t| t.dar(indice, tls).is_some())
}

/// O módulo saiu.
pub fn tirar_tls(indice: u32) {
    for t in tls_das_threads().iter_mut() {
        t.anotar(indice, 0);
        t.dados.retain(|(i, _)| *i != indice);
    }
}

/// Bloco do processo, igual para todas as threads.
fn bloco_do_processo() -> Option<usize> {
    const BASE: usize = 0x10;
    const PARAMETROS: usize = 0x20;
    static BLOCO: OnceLock<Option<usize>> = OnceLock::new();
    *BLOCO.get_or_init(|| {
        let mut m = Memoria::reservar(None, 2 * PAGINA)?;
        let inicio = m.endereco();
        let base = processo::dados().base;
        let bytes = m.bytes();
        bytes[BASE..BASE + 8].copy_from_slice(&base.to_le_bytes());
        // Bloco de parâmetros zerado, na segunda página.
        bytes[PARAMETROS..PARAMETROS + 8].copy_from_slice(&(inicio + PAGINA).to_le_bytes());
        std::mem::forget(m);
        Some(inicio)
    })
}

/// Monta o bloco que o programa acha pelo registrador GS e as variáveis dele nesta thread.
fn preparar() -> Option<()> {
    const FIM_DA_PILHA: usize = 0x08;
    const LIMITE_DA_PILHA: usize = 0x10;
    const PROPRIO: usize = 0x30;
    const VETOR_TLS: usize = 0x58;
    const PROCESSO: usize = 0x60;
    const POSICAO_VETOR: usize = 2 * PAGINA;

    let (baixo, alto) = limites_da_pilha()?;
    let baixo = baixo.next_multiple_of(PAGINA);
    let mut bloco = Memoria::reservar(None, 3 * PAGINA)?;
    let inicio = bloco.endereco();
    let bytes = bloco.bytes();
    let mut escrever =
        |posicao: usize, v: usize| bytes[posicao..posicao + 8].copy_from_slice(&v.to_le_bytes());
    escrever(FIM_DA_PILHA, alto);
    escrever(LIMITE_DA_PILHA, baixo + RESERVA_DA_PILHA);
    escrever(PROPRIO, inicio);
    escrever(VETOR_TLS, inicio + POSICAO_VETOR);
    escrever(PROCESSO, bloco_do_processo()?);
    let mut blocos = Vec::new();
    {
        // Com a trava, uma DLL que chega agora ou já está na lista ou nos acha registrados.
        let mut todas = tls_das_threads();
        let mut desta = TlsDaThread {
            thread: id_da_thread(),
            vetor: inicio + POSICAO_VETOR,
            dados: Vec::new(),
        };
        for m in modulos::lista() {
            if let Some((i, tls)) = m.tls() {
                desta.dar(*i, tls)?;
            }
        }
        todas.push(desta);
    }
    blocos.push(bloco);
    blocos.push(faltas::pilha_de_sinais()?);
    BLOCOS.set(blocos);
    PILHA.set((baixo as u64, alto as u64, !trancar_reserva(baixo, true)));
    // SAFETY: o bloco fica guardado até o fim da thread.
    unsafe { definir_gs(inicio) }.ok()
}

/// O que só as threads têm, além do estado comum aos objetos.
pub struct Dados {
    id: AtomicU32,
    prioridade: AtomicI32,
    /// Quantas vezes foi suspensa. Só vale antes de começar ou para a própria thread.
    suspensoes: AtomicU32,
    executando: AtomicBool,
}

thread_local! {
    static ATUAL: RefCell<Option<Arc<Objeto>>> = const { RefCell::new(None) };
    /// Ponto para onde `ExitThread` volta.
    static SAIDA: Cell<u64> = const { Cell::new(0) };
    static ATENDIDAS: Cell<bool> = const { Cell::new(false) };
}
/// Threads que ainda não terminaram.
static VIVAS: Mutex<Vec<Arc<Objeto>>> = Mutex::new(Vec::new());

fn vivas() -> MutexGuard<'static, Vec<Arc<Objeto>>> {
    VIVAS.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn atual() -> Arc<Objeto> {
    ATUAL.with_borrow(|a| {
        a.clone()
            .expect("só threads do programa chamam estas funções")
    })
}

/// Cria a thread e espera ela ficar pronta para executar `entrada`.
pub fn criar(
    entrada: usize,
    dado: usize,
    pilha: usize,
    motivo: u32,
    suspensa: bool,
) -> Option<Arc<Objeto>> {
    let dados = Dados {
        id: AtomicU32::new(0),
        prioridade: AtomicI32::new(0),
        suspensoes: AtomicU32::new(suspensa.into()),
        executando: AtomicBool::new(false),
    };
    let o = Objeto::novo(Estado::Thread { codigo: None }, Some(dados));
    let (avisar, pronta) = std::sync::mpsc::sync_channel(1);
    let minha = o.clone();
    let corpo = move || {
        let t = dados_de(&minha);
        t.id.store(id_da_thread(), SeqCst);
        ATUAL.set(Some(minha.clone()));
        let certo = preparar().is_some();
        if certo {
            vivas().push(minha.clone());
        }
        let _ = avisar.send(certo);
        drop(avisar);
        if certo {
            esperar_retomada(t);
            if motivo == 1 {
                processos::comecar(id_da_thread());
            }
            t.executando.store(true, SeqCst);
            match motivo {
                1 => modulos::comecar(),
                _ => modulos::avisar_thread(motivo),
            }
            // SAFETY: a entrada é código do programa, com os mesmos poderes deste processo.
            let entrar = |f, dado| unsafe { entrar(f, dado, SAIDA.with(Cell::as_ptr)) };
            let mut codigo = entrar(antes_da_entrada as *const () as usize, 0);
            if ATENDIDAS.get() {
                codigo = entrar(entrada, dado);
            }
            terminar(&minha, codigo);
        }
        let eu = id_da_thread();
        tls_das_threads().retain(|t| t.thread != eu);
        faltas::soltar_pilha_de_sinais();
    };
    std::thread::Builder::new()
        .stack_size(pilha + 2 * RESERVA_DA_PILHA)
        .spawn(corpo)
        .ok()?;
    pronta.recv().ok()?.then_some(o)
}

/// Executa as chamadas pedidas antes de a thread começar. Uma delas pode encerrar a thread, e aí
/// `ATENDIDAS` continua falso.
extern "win64" fn antes_da_entrada(_: usize) -> u32 {
    objetos::atender_chamadas();
    ATENDIDAS.set(true);
    0
}

/// Número da thread.
pub fn numero(o: &Objeto) -> u32 {
    dados_de(o).id.load(SeqCst)
}

fn dados_de(o: &Objeto) -> &Dados {
    o.thread.as_ref().expect("objeto de thread")
}

fn esperar_retomada(t: &Dados) {
    loop {
        match t.suspensoes.load(SeqCst) {
            0 => return,
            n => esperar(&t.suspensoes, n, None),
        };
    }
}

/// Fim da thread. A última encerra o processo com o código dela.
fn terminar(o: &Arc<Objeto>, codigo: u32) {
    modulos::soltar_tranca();
    let ultima = {
        let mut v = vivas();
        if v.len() == 1 {
            true
        } else {
            v.retain(|x| !Arc::ptr_eq(x, o));
            false
        }
    };
    if ultima {
        processo::encerrar(codigo);
    }
    por_thread::encerrar();
    modulos::avisar_thread(3);
    processos::thread_terminou(id_da_thread(), codigo);
    tempo::terminou([o], relogio::de_outro(id_da_thread(), true));
    objetos::terminou(o, codigo);
}

/// Executa o programa, já descrito em `processo::dados()`.
pub fn principal() -> Result<std::convert::Infallible, modulos::Erro> {
    let p = processo::dados();
    faltas::capturar(excecoes::receber_falta);
    criar(p.entrada, 0, p.pilha, 1, false).ok_or_else(modulos::Erro::memoria)?;
    loop {
        std::thread::park();
    }
}

/// # Safety
/// `id` precisa ser nulo ou gravável; `seguranca`, nulo ou legível.
pub unsafe extern "win64" fn create_thread(
    seguranca: *const Seguranca,
    pilha: usize,
    entrada: usize,
    dado: usize,
    opcoes: u32,
    id: *mut u32,
) -> usize {
    const SUSPENSA: u32 = 4;
    const SO_RESERVA: u32 = 0x1_0000;
    if opcoes & !(SUSPENSA | SO_RESERVA) != 0 {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    let padrao = processo::dados().pilha;
    let pilha = match pilha {
        0 => padrao,
        n if opcoes & SO_RESERVA != 0 => n.next_multiple_of(64 << 10),
        n => padrao.max(n.saturating_add(1 << 20) & !0xf_ffff),
    };
    if pilha > 1 << 40 {
        return falhar(ERRO_SEM_MEMORIA, 0);
    }
    let Some(o) = criar(entrada, dado, pilha, 2, opcoes & SUSPENSA != 0) else {
        return falhar(ERRO_SEM_MEMORIA, 0);
    };
    if !id.is_null() {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { id.write_unaligned(dados_de(&o).id.load(SeqCst)) };
    }
    // SAFETY: garantido por quem chama.
    por_na_tabela(Coisa::Objeto(o, canais::TUDO), unsafe {
        herdavel(seguranca)
    })
}

pub extern "win64" fn exit_thread(codigo: u32) -> ! {
    // SAFETY: toda thread do programa passa por `entrar`, e aqui não há nada a soltar.
    unsafe { sair_para(SAIDA.get(), codigo) }
}

pub extern "win64" fn get_current_thread() -> usize {
    ESTA_THREAD
}

/// Thread de um handle, com um valor tirado dela; ou o valor de falha.
fn da_thread<T>(handle: usize, falha: T, f: impl FnOnce(&Dados) -> Result<T, u32>) -> T {
    let r = objeto(handle).and_then(|o| f(o.thread.as_ref().ok_or(ERRO_HANDLE_INVALIDO)?));
    r.unwrap_or_else(|e| falhar(e, falha))
}

/// # Safety
/// `codigo` precisa ser gravável.
pub unsafe extern "win64" fn get_exit_code_thread(handle: usize, codigo: *mut u32) -> i32 {
    let achado = objeto(handle).and_then(|o| o.codigo_de_saida().ok_or(ERRO_HANDLE_INVALIDO));
    // SAFETY: garantido por quem chama.
    verdade(achado.map(|c| unsafe { codigo.write_unaligned(c) }))
}

/// A thread do handle, o número dela e se é deste processo. De outro processo só se conhece a
/// principal, que o hospedeiro acha pelo número do processo.
pub fn identificar(handle: usize) -> Result<(Arc<Objeto>, u32, bool), u32> {
    let o = objeto(handle)?;
    o.codigo_de_saida().ok_or(ERRO_HANDLE_INVALIDO)?;
    let (id, daqui) = match (o.filho.get(), &o.thread) {
        (Some(f), _) => (f.id, false),
        (None, Some(t)) => (t.id.load(SeqCst), true),
        _ => return Err(ERRO_HANDLE_INVALIDO),
    };
    Ok((o, id, daqui))
}

/// Outro processo, se o handle for da thread principal dele.
fn de_outro(handle: usize) -> Option<Arc<processos::Filho>> {
    let o = objeto(handle).ok()?;
    o.codigo_de_saida()?;
    o.filho.get().cloned()
}

pub extern "win64" fn get_thread_id(handle: usize) -> u32 {
    if let Some(f) = de_outro(handle) {
        return f.thread();
    }
    da_thread(handle, 0, |t| Ok(t.id.load(SeqCst)))
}

pub extern "win64" fn open_thread(_acesso: u32, herda: i32, id: u32) -> usize {
    let achada = vivas()
        .iter()
        .find(|o| dados_de(o).id.load(SeqCst) == id)
        .cloned();
    match achada {
        Some(o) => por_na_tabela(Coisa::Objeto(o, canais::TUDO), herda != 0),
        None => falhar(ERRO_PARAMETRO_INVALIDO, 0),
    }
}

/// Devolve a quantidade anterior de suspensões.
pub extern "win64" fn resume_thread(handle: usize) -> u32 {
    if let Some(f) = de_outro(handle) {
        return f.retomar();
    }
    da_thread(handle, u32::MAX, |t| {
        let tirar = |n: u32| n.checked_sub(1);
        let antes = t.suspensoes.try_update(SeqCst, SeqCst, tirar);
        acordar(&t.suspensoes, i32::MAX);
        Ok(antes.unwrap_or(0))
    })
}

/// Provisório: não interrompe outra thread que já está executando.
pub extern "win64" fn suspend_thread(handle: usize) -> u32 {
    if let Some(f) = de_outro(handle) {
        let r = f.suspender();
        return r.unwrap_or_else(|| falhar(ERRO_SEM_SUPORTE, u32::MAX));
    }
    da_thread(handle, u32::MAX, |t| {
        let propria = t.id.load(SeqCst) == id_da_thread();
        if t.executando.load(SeqCst) && !propria {
            return Err(ERRO_SEM_SUPORTE);
        }
        let antes = t.suspensoes.fetch_add(1, SeqCst);
        if propria {
            esperar_retomada(t);
        }
        Ok(antes)
    })
}

/// Só guarda o valor: o hospedeiro continua escolhendo quem executa.
pub extern "win64" fn set_thread_priority(handle: usize, prioridade: i32) -> i32 {
    da_thread(handle, FALSO, |t| {
        if !matches!(prioridade, -15 | -2..=2 | 15) {
            return Err(ERRO_PARAMETRO_INVALIDO);
        }
        t.prioridade.store(prioridade, SeqCst);
        Ok(VERDADEIRO)
    })
}

pub extern "win64" fn get_thread_priority(handle: usize) -> i32 {
    da_thread(handle, i32::MAX, |t| Ok(t.prioridade.load(SeqCst)))
}

pub extern "win64" fn sleep(ms: u32) {
    match objetos::prazo(ms) {
        Some(p) if p.is_zero() => std::thread::yield_now(),
        Some(p) => std::thread::sleep(p),
        None => loop {
            std::thread::park();
        },
    }
}

pub extern "win64" fn sleep_ex(ms: u32, alerta: i32) -> u32 {
    if alerta != 0 {
        return objetos::dormir_com_alerta(ms);
    }
    sleep(ms);
    0
}

pub extern "win64" fn switch_to_thread() -> i32 {
    std::thread::yield_now();
    VERDADEIRO
}
