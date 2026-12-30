//! Permissões guardadas em cada handle e o que cada operação exige (spec K04).
//!
//! Os valores são os públicos do Microsoft Learn ("Synchronization Object Security and Access
//! Rights", "Process/Thread/Job Object Security and Access Rights"). O mínimo que cada operação
//! aceita foi medido no Windows; o comparador repete a medida.

pub const SINCRONIZAR: u32 = 0x10_0000;
/// O que tem quem cria o objeto.
pub const TUDO: u32 = 0x1f_ffff;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operacao {
    Esperar,
    MudarEvento,
    LimparEvento,
    PulsarEvento,
    SoltarMutex,
    SoltarSemaforo,
    ArmarTemporizador,
    CancelarTemporizador,
    EncerrarProcesso,
    CodigoProcesso,
    LerClasse,
    MudarClasse,
    LerAfinidade,
    MudarAfinidade,
    LerAumentoProcesso,
    MudarAumentoProcesso,
    AssociarProcesso,
    ProcessoNoJob,
    EncerrarThread,
    CodigoThread,
    Suspender,
    Retomar,
    LerNivel,
    MudarNivel,
    AfinidadeThread,
    LerAumentoThread,
    MudarAumentoThread,
    AssociarJob,
    JobTemProcesso,
    TerminarJob,
    MudarLimites,
    ConsultarJob,
}

use Operacao::*;

pub const OPERACOES: [Operacao; 32] = [
    Esperar, MudarEvento, LimparEvento, PulsarEvento, SoltarMutex, SoltarSemaforo,
    ArmarTemporizador, CancelarTemporizador,
    EncerrarProcesso, CodigoProcesso, LerClasse, MudarClasse, LerAfinidade, MudarAfinidade,
    LerAumentoProcesso, MudarAumentoProcesso, AssociarProcesso, ProcessoNoJob, EncerrarThread,
    CodigoThread, Suspender, Retomar, LerNivel, MudarNivel, AfinidadeThread, LerAumentoThread,
    MudarAumentoThread, AssociarJob, JobTemProcesso, TerminarJob, MudarLimites, ConsultarJob,
];

impl Operacao {
    /// Combinações que bastam; é preciso ter todos os bits de pelo menos uma.
    fn bastam(self) -> &'static [u32] {
        match self {
            Esperar => &[SINCRONIZAR],
            // Ser o dono é o que vale.
            SoltarMutex => &[0],
            MudarEvento | LimparEvento | PulsarEvento | SoltarSemaforo | ArmarTemporizador | CancelarTemporizador
            | Suspender | MudarLimites => &[2],
            EncerrarProcesso | EncerrarThread | AssociarJob => &[1],
            CodigoProcesso | LerClasse | LerAfinidade | LerAumentoProcesso | ProcessoNoJob => {
                &[0x400, 0x1000]
            }
            MudarClasse | MudarAfinidade | MudarAumentoProcesso => &[0x200],
            AssociarProcesso => &[0x101],
            CodigoThread | LerNivel | LerAumentoThread => &[0x40, 0x800],
            Retomar => &[2, 0x1000],
            MudarNivel | MudarAumentoThread => &[0x20, 0x400],
            AfinidadeThread => &[0x60, 0x820, 0x440, 0xc00],
            JobTemProcesso | ConsultarJob => &[4],
            TerminarJob => &[8],
        }
    }

    pub fn permite(self, acesso: u32) -> bool {
        self.bastam().iter().any(|b| acesso & b == *b)
    }
}
