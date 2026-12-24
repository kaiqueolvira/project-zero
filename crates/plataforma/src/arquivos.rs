//! Arquivos e pastas do hospedeiro.

use crate::{Falha, Padrao};
use std::ffi::{c_char, c_int, c_short, c_uint, c_ulong, c_void, CStr, CString};
use std::fs::{self, File, FileTimes, Metadata, OpenOptions, Permissions};
use std::io::{Error, ErrorKind, Seek, SeekFrom};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::path::Path;
use std::time::SystemTime;

pub use std::path::PathBuf as Caminho;

/// O que existe do outro lado de um arquivo aberto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Arquivo,
    Pasta,
    Terminal,
    Canal,
    Outro,
}

#[derive(Debug, Clone, Copy)]
pub struct Dados {
    pub tipo: Tipo,
    pub tamanho: u64,
    pub so_leitura: bool,
    /// Atributos do Windows guardados com o arquivo, se alguém já os mudou.
    pub marcas: Option<u32>,
    /// Identifica o arquivo, qualquer que seja o nome usado para chegar a ele.
    pub identidade: (u64, u64),
    /// Quantos nomes o arquivo tem.
    pub ligacoes: u64,
    pub criado: SystemTime,
    pub acessado: SystemTime,
    pub alterado: SystemTime,
}

fn dados_de(m: &Metadata) -> Dados {
    let t = m.file_type();
    let alterado = m.modified().unwrap_or(SystemTime::UNIX_EPOCH);
    Dados {
        tipo: if t.is_file() {
            Tipo::Arquivo
        } else if t.is_dir() {
            Tipo::Pasta
        } else if t.is_char_device() {
            Tipo::Terminal
        } else if t.is_fifo() || t.is_socket() {
            Tipo::Canal
        } else {
            Tipo::Outro
        },
        tamanho: if t.is_file() { m.len() } else { 0 },
        so_leitura: !t.is_dir() && m.mode() & 0o222 == 0,
        marcas: None,
        identidade: (m.dev(), m.ino()),
        ligacoes: m.nlink(),
        criado: m.created().unwrap_or(alterado),
        acessado: m.accessed().unwrap_or(alterado),
        alterado,
    }
}

impl From<Error> for Falha {
    fn from(e: Error) -> Self {
        match e.raw_os_error() {
            Some(1 | 13 | 30) => Falha::Negado,
            Some(2) => Falha::NaoAchado,
            Some(9) => Falha::DescritorInvalido,
            Some(14) => Falha::MemoriaInvalida,
            Some(17) => Falha::JaExiste,
            Some(18) => Falha::OutroVolume,
            Some(20) => Falha::NaoEPasta,
            Some(21) => Falha::EPasta,
            Some(22) => Falha::Invalido,
            Some(28) => Falha::SemEspaco,
            Some(32) => Falha::CanalFechado,
            Some(36) => Falha::NomeLongo,
            Some(39) => Falha::NaoVazia,
            _ => Falha::Outra,
        }
    }
}

extern "C" {
    fn write(fd: i32, dados: *const c_void, tamanho: usize) -> isize;
    fn read(fd: i32, dados: *mut c_void, tamanho: usize) -> isize;
    fn fcntl(fd: c_int, pedido: c_int, ...) -> c_int;
    fn ioctl(fd: c_int, pedido: c_ulong, ...) -> c_int;
    fn tee(de: c_int, para: c_int, tamanho: usize, opcoes: c_uint) -> isize;
    fn getxattr(nome: *const c_char, qual: *const c_char, v: *mut c_void, n: usize) -> isize;
    fn fgetxattr(fd: c_int, qual: *const c_char, v: *mut c_void, n: usize) -> isize;
    fn setxattr(
        nome: *const c_char,
        qual: *const c_char,
        v: *const c_void,
        n: usize,
        op: c_int,
    ) -> c_int;
    fn fsetxattr(fd: c_int, qual: *const c_char, v: *const c_void, n: usize, op: c_int) -> c_int;
    fn poll(lista: *mut Vigiado, quantos: c_ulong, prazo: c_int) -> c_int;
}

#[repr(C)]
struct Vigiado {
    fd: c_int,
    pedido: c_short,
    visto: c_short,
}
/// Com esta opção, o descritor some quando o processo vira outro programa.
const FECHAR_AO_TROCAR: c_int = 1;

/// Atributo estendido em que os atributos do Windows ficam, em quatro bytes.
const MARCAS: &CStr = c"user.basculante.atributos";

fn ler_marcas(f: impl FnOnce(*mut c_void, usize) -> isize) -> Option<u32> {
    let mut v = [0u8; 4];
    (f(v.as_mut_ptr().cast(), 4) == 4).then_some(u32::from_le_bytes(v))
}

/// Arquivo, pasta ou canal aberto. Fecha quando descartado.
#[derive(Debug)]
pub struct Arquivo(pub(crate) File);

#[derive(Debug, Clone, Copy, Default)]
pub struct Abertura {
    pub ler: bool,
    pub gravar: bool,
    /// Toda gravação vai para o fim.
    pub acrescentar: bool,
    /// Falha se já existir.
    pub criar: bool,
}

impl Arquivo {
    pub fn abrir(nome: &Path, a: Abertura) -> Result<Self, Falha> {
        let mut o = OpenOptions::new();
        // O hospedeiro exige algum acesso; quem chama controla o que o programa pode fazer.
        o.read(a.ler || !(a.gravar || a.acrescentar));
        o.write(a.gravar).append(a.acrescentar && !a.gravar);
        if a.criar {
            o.write(true).create_new(true);
        }
        Ok(Self(o.open(nome)?))
    }

    /// Entrada, saída ou erro do processo. Chamar no máximo uma vez para cada.
    ///
    /// # Safety
    /// Ninguém mais pode fechar esse descritor.
    pub unsafe fn padrao(p: Padrao) -> Self {
        // SAFETY: garantido por quem chama. Se estiver fechado, os usos devolvem erro.
        Self(unsafe { File::from_raw_fd(p as i32) })
    }

    /// Descritor que outro processo do carregador deixou aberto para este.
    ///
    /// # Safety
    /// O número precisa ter vindo do outro processo e ser usado uma vez só.
    pub unsafe fn herdado(fd: i32) -> Self {
        const DEFINIR: c_int = 2;
        // SAFETY: garantido por quem chama. Descritor inválido só devolve erro.
        unsafe {
            fcntl(fd, DEFINIR, FECHAR_AO_TROCAR);
            Self(File::from_raw_fd(fd))
        }
    }

    pub fn e_terminal(&self) -> bool {
        crate::terminal::e_terminal(self.numero())
    }

    pub fn numero(&self) -> i32 {
        self.0.as_raw_fd()
    }

    /// Outro descritor para o mesmo arquivo aberto, fora dos números dos canais padrão.
    pub fn duplicar(&self) -> Result<Self, Falha> {
        const DUPLICAR_E_FECHAR_AO_TROCAR: c_int = 1030;
        const PRIMEIRO: c_int = 10;
        // SAFETY: a chamada só cria um descritor.
        let fd = unsafe { fcntl(self.numero(), DUPLICAR_E_FECHAR_AO_TROCAR, PRIMEIRO) };
        if fd < 0 {
            return Err(Error::last_os_error().into());
        }
        // SAFETY: o descritor acabou de ser criado e só é usado aqui.
        Ok(Self(unsafe { File::from_raw_fd(fd) }))
    }

    /// Canal novo: ponta de leitura e ponta de gravação.
    pub fn canal() -> Result<(Self, Self), Falha> {
        let (ler, gravar) = std::io::pipe()?;
        let novo = |fd: OwnedFd| Self(fd.into());
        Ok((novo(ler.into()), novo(gravar.into())))
    }

    /// Copia o começo do que espera leitura num canal, sem tirar nada. Devolve quanto copiou e
    /// quanto há. `CanalFechado` se não há nada e ninguém mais pode gravar.
    ///
    /// # Safety
    /// `dados` precisa ter `tamanho` bytes graváveis.
    pub unsafe fn espiar(&self, dados: *mut u8, tamanho: usize) -> Result<(usize, u32), Falha> {
        const QUANTOS_HA: c_ulong = 0x541b;
        const SEM_ESPERAR: c_uint = 2;
        const SEM_GRAVADOR: c_short = 0x10;
        let fd = self.numero();
        let mut ha: c_int = 0;
        let mut v = Vigiado {
            fd,
            pedido: 1,
            visto: 0,
        };
        // SAFETY: os dois destinos são variáveis locais.
        unsafe {
            // A ordem importa: depois que o gravador saiu, a quantidade não cresce mais.
            poll(&mut v, 1, 0);
            if ioctl(fd, QUANTOS_HA, &mut ha) < 0 {
                return Err(Error::last_os_error().into());
            }
        }
        if ha == 0 && v.visto & SEM_GRAVADOR != 0 {
            return Err(Falha::CanalFechado);
        }
        if ha == 0 || tamanho == 0 {
            return Ok((0, ha as u32));
        }
        let (ler, gravar) = Self::canal()?;
        // SAFETY: os dois descritores são canais abertos.
        let n = unsafe { tee(fd, gravar.numero(), tamanho, SEM_ESPERAR) };
        if n <= 0 {
            return Ok((0, ha as u32));
        }
        // SAFETY: garantido por quem chama; `n` não passa de `tamanho`.
        let n = unsafe { ler.ler(dados, n as usize) }?;
        Ok((n, ha as u32))
    }

    pub fn dados(&self) -> Result<Dados, Falha> {
        let mut d = dados_de(&self.0.metadata()?);
        d.marcas = self.marcas();
        Ok(d)
    }

    /// Um caminho que chega ao arquivo aberto, mesmo que ele tenha mudado de nome.
    pub fn caminho(&self) -> Caminho {
        format!("/proc/self/fd/{}", self.numero()).into()
    }

    fn marcas(&self) -> Option<u32> {
        // SAFETY: o destino tem o tamanho dito.
        ler_marcas(|v, n| unsafe { fgetxattr(self.numero(), MARCAS.as_ptr(), v, n) })
    }

    /// Acrescenta um atributo às marcas, se o arquivo as tem e ele falta. É o melhor possível: não
    /// há a quem avisar de uma falha.
    pub fn marcar(&self, atributo: u32) {
        if let Some(m) = self.marcas().filter(|m| m & atributo == 0) {
            let v = (m | atributo).to_le_bytes();
            // SAFETY: a origem tem o tamanho dito.
            unsafe {
                fsetxattr(
                    self.numero(),
                    MARCAS.as_ptr(),
                    v.as_ptr().cast(),
                    v.len(),
                    0,
                )
            };
        }
    }

    /// Grava tudo, ou devolve quanto gravou antes da falha.
    ///
    /// O endereço vem do programa e pode ser inválido: nesse caso o sistema recusa.
    pub fn gravar(&self, dados: *const u8, tamanho: usize) -> Result<(), (usize, Falha)> {
        let mut feito = 0;
        while feito < tamanho {
            let resto = dados.wrapping_add(feito).cast();
            // SAFETY: o sistema confere o endereço; nada é lido por este código.
            let n = unsafe { write(self.0.as_raw_fd(), resto, tamanho - feito) };
            if n >= 0 {
                feito += n as usize;
            } else {
                let e = Error::last_os_error();
                if e.kind() != ErrorKind::Interrupted {
                    return Err((feito, e.into()));
                }
            }
        }
        Ok(())
    }

    /// Lê o que houver, até `tamanho`. Zero quer dizer fim.
    ///
    /// # Safety
    /// `dados` recebe até `tamanho` bytes; o trecho precisa ser de quem chama.
    pub unsafe fn ler(&self, dados: *mut u8, tamanho: usize) -> Result<usize, Falha> {
        loop {
            // SAFETY: garantido por quem chama; endereço inválido é recusado pelo sistema.
            let n = unsafe { read(self.0.as_raw_fd(), dados.cast(), tamanho) };
            if n >= 0 {
                return Ok(n as usize);
            }
            let e = Error::last_os_error();
            if e.kind() != ErrorKind::Interrupted {
                return Err(e.into());
            }
        }
    }

    pub fn posicao(&self) -> Result<u64, Falha> {
        Ok((&self.0).stream_position()?)
    }

    pub fn ir_para(&self, posicao: u64) -> Result<(), Falha> {
        (&self.0).seek(SeekFrom::Start(posicao))?;
        Ok(())
    }

    pub fn definir_tamanho(&self, tamanho: u64) -> Result<(), Falha> {
        Ok(self.0.set_len(tamanho)?)
    }

    /// Muda as datas pedidas. A de criação o hospedeiro não deixa mudar.
    pub fn datar(
        &self,
        acessado: Option<SystemTime>,
        alterado: Option<SystemTime>,
    ) -> Result<(), Falha> {
        let mut t = FileTimes::new();
        if let Some(a) = acessado {
            t = t.set_accessed(a);
        }
        if let Some(a) = alterado {
            t = t.set_modified(a);
        }
        Ok(self.0.set_times(t)?)
    }

    /// Canais e terminais não têm o que descarregar.
    pub fn descarregar(&self) -> Result<(), Falha> {
        match self.0.sync_all().map_err(Falha::from) {
            Err(Falha::Invalido) => Ok(()),
            r => r,
        }
    }
}

pub fn dados(nome: &Path) -> Result<Dados, Falha> {
    // Um atalho quebrado ainda é um nome ocupado.
    let m = fs::metadata(nome).or_else(|_| fs::symlink_metadata(nome))?;
    let mut d = dados_de(&m);
    if matches!(d.tipo, Tipo::Arquivo | Tipo::Pasta) {
        let nome = em_c(nome)?;
        // SAFETY: o nome termina em zero, e o destino tem o tamanho dito.
        d.marcas = ler_marcas(|v, n| unsafe { getxattr(nome.as_ptr(), MARCAS.as_ptr(), v, n) });
    }
    Ok(d)
}

fn em_c(nome: &Path) -> Result<CString, Falha> {
    CString::new(nome.as_os_str().as_bytes()).map_err(|_| Falha::Invalido)
}

/// Guarda as marcas e, num arquivo, tira ou devolve a permissão de gravar.
pub fn definir_atributos(nome: &Path, marcas: u32, so_leitura: bool) -> Result<(), Falha> {
    let m = fs::metadata(nome)?;
    let (antes, com_gravacao) = (m.mode(), m.mode() | 0o200);
    let mudar = |modo| fs::set_permissions(nome, Permissions::from_mode(modo));
    if !m.is_dir() && antes != com_gravacao {
        // O hospedeiro só deixa mudar as marcas de um arquivo que pode ser gravado.
        mudar(com_gravacao)?;
    }
    let (em_c, v) = (em_c(nome)?, marcas.to_le_bytes());
    // SAFETY: os textos terminam em zero, e a origem tem o tamanho dito.
    if unsafe {
        setxattr(
            em_c.as_ptr(),
            MARCAS.as_ptr(),
            v.as_ptr().cast(),
            v.len(),
            0,
        )
    } < 0
    {
        return Err(Error::last_os_error().into());
    }
    if so_leitura && !m.is_dir() {
        mudar(antes & !0o222)?;
    }
    Ok(())
}

/// Nomes dentro da pasta, sem ordem definida.
pub fn listar(pasta: &Path) -> Result<Vec<String>, Falha> {
    let itens = fs::read_dir(pasta)?;
    Ok(itens
        .flatten()
        .filter_map(|i| i.file_name().into_string().ok())
        .collect())
}

pub fn criar_pasta(nome: &Path) -> Result<(), Falha> {
    Ok(fs::create_dir(nome)?)
}

pub fn remover_pasta(nome: &Path) -> Result<(), Falha> {
    Ok(fs::remove_dir(nome)?)
}

pub fn remover_arquivo(nome: &Path) -> Result<(), Falha> {
    Ok(fs::remove_file(nome)?)
}

pub fn renomear(de: &Path, para: &Path) -> Result<(), Falha> {
    Ok(fs::rename(de, para)?)
}

pub fn copiar(de: &Path, para: &Path) -> Result<(), Falha> {
    fs::copy(de, para)?;
    Ok(())
}

/// Conteúdo inteiro de um arquivo.
pub fn ler_tudo(caminho: &Caminho) -> Result<Vec<u8>, Falha> {
    Ok(std::fs::read(caminho)?)
}
