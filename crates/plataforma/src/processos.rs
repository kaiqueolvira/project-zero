//! Abrir outros processos deste mesmo carregador e conversar com eles por uma página comum.
//!
//! O hospedeiro só guarda 8 bits do código de saída; o código inteiro passa por essa página.

use crate::arquivos::Arquivo;
use crate::espera::{acordar_comum, esperar_comum};
use crate::relogio::Tempos;
use crate::{ultima_falha, Falha, Memoria, PAGINA};
use std::ffi::{c_char, c_int, c_long, c_uint, c_void};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicPtr, AtomicU32, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard};

extern "C" {
    fn memfd_create(nome: *const c_char, opcoes: c_uint) -> c_int;
    fn mmap(
        onde: *mut c_void,
        tamanho: usize,
        prot: c_int,
        opcoes: c_int,
        fd: c_int,
        pos: c_long,
    ) -> *mut c_void;
    fn fcntl(fd: c_int, pedido: c_int, ...) -> c_int;
    fn waitid(tipo: c_int, id: c_uint, info: *mut c_void, opcoes: c_int) -> c_int;
}

/// Página que os dois processos veem. Só tem campos atômicos, e zero é o começo de todos.
#[repr(C)]
struct Controle {
    estado: AtomicU32,
    /// Quantas vezes a thread principal foi suspensa antes de começar.
    suspensoes: AtomicU32,
    /// 1 depois que alguém decidiu o código de saída. Vale o primeiro.
    terminou: AtomicU32,
    codigo: AtomicU32,
    thread: AtomicU32,
    thread_saiu: AtomicU32,
    thread_codigo: AtomicU32,
}
const ABRINDO: u32 = 0;
const PRONTO: u32 = 1;
const MORREU: u32 = 2;

impl Controle {
    fn terminar(&self, codigo: u32) -> bool {
        let primeiro = self.terminou.swap(1, SeqCst) == 0;
        if primeiro {
            self.codigo.store(codigo, SeqCst);
        }
        primeiro
    }

    fn mudar_estado(&self, novo: u32) {
        let _ = self.estado.compare_exchange(ABRINDO, novo, SeqCst, SeqCst);
        acordar_comum(&self.estado, i32::MAX);
    }
}

/// A página em que este processo conta o próprio fim, se outro o abriu.
static MEU: AtomicPtr<Controle> = AtomicPtr::new(std::ptr::null_mut());

fn meu() -> Option<&'static Controle> {
    // SAFETY: nulo, ou a página mapeada em `receber`, que nunca é devolvida.
    unsafe { MEU.load(SeqCst).as_ref() }
}

pub(crate) fn anotar_fim(codigo: u32) {
    if let Some(c) = meu() {
        c.terminar(codigo);
    }
}

fn mapear(arquivo: &File) -> Option<Memoria> {
    const LER_GRAVAR: c_int = 1 | 2;
    const COMUM: c_int = 1;
    // SAFETY: pede páginas novas, em lugar escolhido pelo sistema.
    let inicio = unsafe {
        mmap(
            std::ptr::null_mut(),
            PAGINA,
            LER_GRAVAR,
            COMUM,
            arquivo.as_raw_fd(),
            0,
        )
    };
    (inicio as isize != -1).then(|| Memoria {
        inicio: inicio.cast(),
        tamanho: PAGINA,
    })
}

/// Processo aberto por este.
pub struct Filho {
    pagina: Memoria,
    pub id: u32,
    /// `None` depois que o sistema esqueceu o processo e o número pode ser de outro.
    vivo: Mutex<Option<Child>>,
}
// SAFETY: a página só tem campos atômicos.
unsafe impl Send for Filho {}
// SAFETY: a página só tem campos atômicos.
unsafe impl Sync for Filho {}

impl Filho {
    fn controle(&self) -> &Controle {
        // SAFETY: a página dura tanto quanto `self`, cabe a estrutura, e zeros são válidos.
        unsafe { &*self.pagina.inicio.cast::<Controle>() }
    }

    fn vivo(&self) -> MutexGuard<'_, Option<Child>> {
        self.vivo.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Identificador da thread principal.
    pub fn thread(&self) -> u32 {
        self.controle().thread.load(SeqCst)
    }

    /// Encerra à força. Falso se já tinha terminado.
    pub fn encerrar(&self, codigo: u32) -> bool {
        let mut vivo = self.vivo();
        match vivo.as_mut() {
            Some(f) if self.controle().terminar(codigo) => f.kill().is_ok(),
            _ => false,
        }
    }

    /// Devolve quantas suspensões havia.
    pub fn retomar(&self) -> u32 {
        let s = &self.controle().suspensoes;
        let antes = s.try_update(SeqCst, SeqCst, |n| n.checked_sub(1));
        acordar_comum(s, i32::MAX);
        antes.unwrap_or(0)
    }

    /// Só antes de começar. `None` se a thread já executa.
    pub fn suspender(&self) -> Option<u32> {
        let s = &self.controle().suspensoes;
        s.try_update(SeqCst, SeqCst, |n| (n > 0).then_some(n + 1))
            .ok()
    }

    /// Espera o processo sumir e devolve os códigos dele e da thread principal, e os tempos.
    fn aguardar(&self) -> (u32, u32, Option<Tempos>) {
        const POR_ID: c_int = 1;
        const TERMINADO: c_int = 4;
        const SEM_RECOLHER: c_int = 0x0100_0000;
        let mut info = [0u64; 16];
        // SAFETY: `info` tem os 128 bytes que o sistema preenche. Sinais só repetem a espera.
        while unsafe {
            waitid(
                POR_ID,
                self.id,
                info.as_mut_ptr().cast(),
                TERMINADO | SEM_RECOLHER,
            )
        } != 0
            && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted
        {}
        // Só dá para ler antes de recolher.
        let tempos = crate::relogio::de_outro(self.id, false);
        let status = self.vivo().take().and_then(|mut f| f.wait().ok());
        let c = self.controle();
        c.terminar(match status.map(|s| (s.code(), s.signal())) {
            Some((Some(codigo), _)) => codigo as u32,
            // Falha de memória ou de instrução dentro do nosso código.
            Some((_, Some(4 | 7 | 8 | 11))) => 0xc000_0005,
            _ => 1,
        });
        c.mudar_estado(MORREU);
        let codigo = c.codigo.load(SeqCst);
        match c.thread_saiu.load(SeqCst) {
            0 => (codigo, codigo, tempos),
            _ => (codigo, c.thread_codigo.load(SeqCst), tempos),
        }
    }
}

/// Abre outro processo do carregador e espera ele preparar o programa. `ao_terminar` recebe os
/// códigos do processo e da thread principal e os tempos do processo, em outra thread.
///
/// `herdados` ficam abertos no filho com os mesmos números.
pub fn abrir(
    pacote: &[u8],
    herdados: &[Arquivo],
    erro: Option<Arquivo>,
    suspenso: bool,
    ao_terminar: impl FnOnce(u32, u32, Option<Tempos>) + Send + 'static,
) -> Result<Arc<Filho>, Falha> {
    const FECHAR_AO_TROCAR: c_uint = 1;
    // SAFETY: o nome é um texto constante.
    let fd = unsafe { memfd_create(c"basculante".as_ptr(), FECHAR_AO_TROCAR) };
    if fd < 0 {
        return Err(ultima_falha());
    }
    // SAFETY: o descritor acabou de ser criado e só é usado aqui.
    let baixo = Arquivo(unsafe { File::from_raw_fd(fd) });
    // Os três primeiros números são dos canais padrão do filho.
    let comum = baixo.duplicar()?;
    comum.0.set_len(PAGINA as u64)?;
    (&comum.0).seek(SeekFrom::Start(PAGINA as u64))?;
    (&comum.0).write_all(pacote)?;
    let pagina = mapear(&comum.0).ok_or(Falha::SemEspaco)?;

    let numeros: Vec<c_int> = herdados
        .iter()
        .chain([&comum])
        .map(|a| a.0.as_raw_fd())
        .collect();
    let mut comando = Command::new("/proc/self/exe");
    comando
        .arg0("basculante")
        .args(["--filho", &comum.numero().to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(erro.map_or_else(Stdio::null, |a| a.0.into()));
    let manter = move || {
        const DEFINIR: c_int = 2;
        for n in &numeros {
            // SAFETY: só muda uma opção de um descritor; pode ser chamada depois do `fork`.
            if unsafe { fcntl(*n, DEFINIR, 0) } < 0 {
                return Err(std::io::Error::last_os_error());
            }
        }
        Ok(())
    };
    // SAFETY: `manter` não aloca nem usa travas.
    unsafe { comando.pre_exec(manter) };

    // SAFETY: a página acabou de ser mapeada, zerada, e só tem campos atômicos.
    let controle = unsafe { &*pagina.inicio.cast::<Controle>() };
    controle.suspensoes.store(suspenso.into(), SeqCst);
    let processo = comando.spawn()?;
    let filho = Arc::new(Filho {
        pagina,
        id: processo.id(),
        vivo: Mutex::new(Some(processo)),
    });
    let vigiado = filho.clone();
    let vigia = move || {
        let (codigo, thread, tempos) = vigiado.aguardar();
        ao_terminar(codigo, thread, tempos);
    };
    if let Err(e) = std::thread::Builder::new()
        .stack_size(128 << 10)
        .spawn(vigia)
    {
        filho.encerrar(1);
        return Err(e.into());
    }
    let estado = &filho.controle().estado;
    while estado.load(SeqCst) == ABRINDO {
        esperar_comum(estado, ABRINDO);
    }
    Ok(filho)
}

/// No processo aberto: recebe o que `abrir` mandou.
///
/// # Safety
/// `fd` precisa ser o número recebido na linha de comando, usado só aqui, uma vez.
pub unsafe fn receber(fd: i32) -> Option<Vec<u8>> {
    // SAFETY: garantido por quem chama.
    let mut arquivo = unsafe { File::from_raw_fd(fd) };
    let pagina = mapear(&arquivo)?;
    arquivo.seek(SeekFrom::Start(PAGINA as u64)).ok()?;
    let mut pacote = Vec::new();
    arquivo.read_to_end(&mut pacote).ok()?;
    MEU.store(pagina.inicio.cast(), SeqCst);
    std::mem::forget(pagina);
    Some(pacote)
}

/// Na thread principal: avisa que o programa está pronto e espera a permissão para começar.
pub fn comecar(thread: u32) {
    let Some(c) = meu() else {
        return;
    };
    c.thread.store(thread, SeqCst);
    c.mudar_estado(PRONTO);
    loop {
        match c.suspensoes.load(SeqCst) {
            0 => return,
            n => esperar_comum(&c.suspensoes, n),
        }
    }
}

/// Guarda o código da thread principal, que pode acabar antes do processo.
pub fn thread_terminou(thread: u32, codigo: u32) {
    if let Some(c) = meu().filter(|c| c.thread.load(SeqCst) == thread) {
        c.thread_codigo.store(codigo, SeqCst);
        c.thread_saiu.store(1, SeqCst);
    }
}
