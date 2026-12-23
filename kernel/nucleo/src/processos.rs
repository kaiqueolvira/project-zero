//! Processos e threads de verdade: memória, pilhas e troca de contexto (specs K02 e K05).

use crate::celula::Celula;
use crate::interrupcoes::{self, Quadro};
use crate::memoria::{self, PILHAS};
use crate::{cpu, diga};
use alloc::boxed::Box;
use alloc::collections::{BTreeMap, VecDeque};
use alloc::vec::Vec;
use basculante_comum::elf::Elf;
use basculante_comum::entrada::{Ponteiro, Tecla};
use basculante_comum::entrega::Modulo;
use basculante_comum::estado::{Erro, Estado, Id, Tipo};
use basculante_comum::paginas::{desmapear, mapear, GRAVAVEL, NAO_EXECUTAVEL};
use basculante_comum::PAGINA;
use core::arch::global_asm;

const PAGINAS_PILHA: u64 = 8;
/// Distância entre pilhas; o que sobra fica sem mapear e apanha estouros.
const PASSO_PILHA: u64 = 16 * PAGINA;
const PILHA_USUARIO: u64 = 0x7fff_fff0_0000;
const PAGINAS_PILHA_USUARIO: u64 = 16;
/// De onde saem os pedidos de memória dos programas.
const AREA_LIVRE: u64 = 0x4000_0000_0000;
pub const PRIORIDADE_NORMAL: u8 = 8;
/// Código de quem é encerrado por falha.
const CODIGO_FALHA: i64 = -1000;
const MAXIMO_TECLAS: u32 = 256;

/// O que se guarda de uma thread parada. A troca em assembly usa as duas primeiras posições.
#[repr(C, align(16))]
struct Contexto {
    sse: [u8; 512],
    pilha: u64,
    raiz: u64,
    topo: u64,
    vaga: u64,
}

const _: () = assert!(core::mem::offset_of!(Contexto, pilha) == 512);

struct Espaco {
    raiz: u64,
    proximo: u64,
    nome: [u8; 16],
}

pub struct Exec {
    pub estado: Estado,
    contextos: BTreeMap<Id, Box<Contexto>>,
    espacos: BTreeMap<Id, Espaco>,
    /// Quem está no processador; `None` é o laço ocioso.
    rodando: Option<Id>,
    ocioso: Contexto,
    vagas: Vec<u64>,
    proxima_vaga: u64,
    modulos: &'static [Modulo],
    /// Programa cujo fim encerra o teste.
    inicial: Id,
    teste: bool,
    /// Conta as teclas à espera de leitura.
    pub sinal_teclas: Id,
    pub teclas: VecDeque<Tecla>,
    pub ponteiro: Ponteiro,
}

static EXEC: Celula<Option<Exec>> = Celula::nova(None);

/// Acesso ao estado dos processos.
pub fn com<R>(f: impl FnOnce(&mut Exec) -> R) -> R {
    EXEC.com(|x| f(x.as_mut().expect("processos ainda não iniciados")))
}

fn talvez<R>(f: impl FnOnce(&mut Exec) -> R) -> Option<R> {
    EXEC.com(|x| x.as_mut().map(f))
}

// Guarda os registradores que uma chamada de função preserva, mais os de SSE, e passa para a
// outra pilha. A volta acontece quando alguém trocar de novo para `de`.
global_asm!(
    ".section .text",
    ".globl trocar_contexto",
    "trocar_contexto:",
    "push rbx", "push rbp", "push r12", "push r13", "push r14", "push r15",
    "fxsave64 [rdi]",
    "mov [rdi + 512], rsp",
    "mov rsp, [rsi + 512]",
    "fxrstor64 [rsi]",
    "pop r15", "pop r14", "pop r13", "pop r12", "pop rbp", "pop rbx",
    "ret",
);

extern "C" {
    fn trocar_contexto(de: *mut Contexto, para: *const Contexto);
    fn partida_thread();
}

/// Registradores de SSE como no início de um programa.
fn sse_inicial() -> [u8; 512] {
    let mut b = [0; 512];
    b[0..2].copy_from_slice(&0x37fu16.to_le_bytes());
    b[24..28].copy_from_slice(&0x1f80u32.to_le_bytes());
    b
}

pub fn iniciar(modulos: &'static [Modulo], teste: bool) {
    let mut estado = Estado::default();
    let sinal_teclas = estado.criar_solto(Tipo::Semaforo { atual: 0, maximo: MAXIMO_TECLAS });
    let raiz = memoria::com(|g| g.raiz);
    let ocioso = Contexto { sse: sse_inicial(), pilha: 0, raiz, topo: 0, vaga: 0 };
    EXEC.com(|x| {
        *x = Some(Exec {
            estado,
            contextos: BTreeMap::new(),
            espacos: BTreeMap::new(),
            rodando: None,
            ocioso,
            vagas: Vec::new(),
            proxima_vaga: 0,
            modulos,
            inicial: 0,
            teste,
            sinal_teclas,
            teclas: VecDeque::new(),
            ponteiro: Ponteiro::default(),
        })
    });
}

/// Inicia o primeiro programa. O fim dele encerra o teste.
pub fn iniciar_primeiro() -> Result<(), Erro> {
    com(|x| {
        let nome = x.modulos.first().ok_or(Erro::NaoEncontrado)?.nome;
        let (id, _) = x.criar_processo(&nome, 0, None)?;
        x.inicial = id;
        Ok(())
    })
}

/// Laço de quando ninguém quer o processador. Não volta.
pub fn ocioso() -> ! {
    loop {
        cpu::desligar_interrupcoes();
        trocar_se_convem();
        cpu::esperar_interrupcao();
    }
}

impl Exec {
    /// `nome` completado com zeros.
    pub fn criar_processo(
        &mut self,
        nome: &[u8; 16],
        argumento: u64,
        dono: Option<Id>,
    ) -> Result<(Id, u32), Erro> {
        let m = self.modulos.iter().find(|m| m.nome == *nome).ok_or(Erro::NaoEncontrado)?;
        // SAFETY: o boot deixou o módulo inteiro em memória que ninguém reutiliza.
        let dados = unsafe {
            core::slice::from_raw_parts(memoria::espelho(m.endereco), m.tamanho as usize)
        };
        let elf = Elf::ler(dados, 0x1_0000, AREA_LIVRE - 1).map_err(|_| Erro::Parametro)?;
        let raiz = memoria::com(|g| {
            let raiz = g.novo_espaco()?;
            if carregar(g, raiz, &elf).is_none() {
                g.liberar_espaco(raiz);
                return None;
            }
            Some(raiz)
        })
        .ok_or(Erro::SemMemoria)?;
        let (id, h) = match self.estado.criar_processo(dono) {
            Ok(x) => x,
            Err(e) => {
                memoria::com(|g| g.liberar_espaco(raiz));
                return Err(e);
            }
        };
        self.espacos.insert(id, Espaco { raiz, proximo: AREA_LIVRE, nome: *nome });
        let q = Quadro::de_usuario(elf.entrada, argumento, PILHA_USUARIO);
        if let Err(e) = self.criar_thread(id, q, PRIORIDADE_NORMAL, false) {
            self.estado.encerrar_processo(id, CODIGO_FALHA);
            if let Some(d) = dono {
                let _ = self.estado.fechar(d, h);
            }
            return Err(e);
        }
        Ok((id, h))
    }

    pub fn criar_thread(
        &mut self,
        processo: Id,
        quadro: Quadro,
        prioridade: u8,
        com_handle: bool,
    ) -> Result<u32, Erro> {
        let raiz = self.raiz(processo).ok_or(Erro::NaoEncontrado)?;
        let vaga = self.vagas.pop().unwrap_or_else(|| {
            self.proxima_vaga += 1;
            self.proxima_vaga
        });
        let topo = PILHAS + vaga * PASSO_PILHA;
        if !memoria::com(|g| mapear_pilha(g, topo)) {
            self.vagas.push(vaga);
            return Err(Erro::SemMemoria);
        }
        let (id, h) = match self.estado.criar_thread(processo, prioridade, com_handle) {
            Ok(x) => x,
            Err(e) => {
                memoria::com(|g| desmapear_pilha(g, topo));
                self.vagas.push(vaga);
                return Err(e);
            }
        };
        // Do topo para baixo: o quadro inicial, o endereço de partida e seis registradores.
        let pilha = topo - size_of::<Quadro>() as u64;
        // SAFETY: a pilha acabou de ser mapeada e ninguém mais a usa.
        unsafe {
            (pilha as *mut Quadro).write(quadro);
            ((pilha - 8) as *mut u64).write(partida_thread as *const () as u64);
        }
        self.contextos.insert(
            id,
            Box::new(Contexto { sse: sse_inicial(), pilha: pilha - 56, raiz, topo, vaga }),
        );
        Ok(h)
    }

    pub fn raiz(&self, processo: Id) -> Option<u64> {
        self.espacos.get(&processo).map(|e| e.raiz)
    }

    /// Thread e processo atuais. Só existe dentro de uma chamada de programa.
    pub fn quem(&self) -> (Id, Id) {
        let t = self.estado.atual().expect("chamada sem thread");
        (t, self.estado.processo_da(t).expect("thread sem processo"))
    }

    /// Memória nova, zerada e gravável para um programa.
    pub fn alocar(&mut self, processo: Id, tamanho: u64) -> Result<u64, Erro> {
        let e = self.espacos.get_mut(&processo).ok_or(Erro::NaoEncontrado)?;
        if tamanho == 0 || tamanho > 1 << 30 {
            return Err(Erro::Parametro);
        }
        let inicio = e.proximo;
        let fim = inicio + tamanho.next_multiple_of(PAGINA);
        if fim > PILHA_USUARIO - (1 << 30) {
            return Err(Erro::Limite);
        }
        // Se faltar memória no meio, o que já foi mapeado volta só no fim do processo.
        // Uma página vazia separa os pedidos.
        e.proximo = fim + PAGINA;
        let raiz = e.raiz;
        memoria::com(|g| {
            (inicio..fim).step_by(PAGINA as usize).try_for_each(|p| {
                g.pagina_de_usuario(raiz, p, GRAVAVEL | NAO_EXECUTAVEL).map(|_| ())
            })
        })
        .ok_or(Erro::SemMemoria)?;
        Ok(inicio)
    }
}

fn carregar(g: &mut memoria::Gerente, raiz: u64, elf: &Elf) -> Option<()> {
    for t in elf.trechos() {
        let opcoes = if t.gravavel { GRAVAVEL } else { 0 }
            | if t.executavel { 0 } else { NAO_EXECUTAVEL };
        for i in 0..t.paginas() {
            let q = g.pagina_de_usuario(raiz, t.endereco + i * PAGINA, opcoes)?;
            let de = (i * PAGINA) as usize;
            let pedaco = t.dados.get(de..).unwrap_or(&[]);
            let n = pedaco.len().min(PAGINA as usize);
            // SAFETY: quadro novo, no espelho, e `n` cabe em uma página.
            unsafe { core::ptr::copy_nonoverlapping(pedaco.as_ptr(), memoria::espelho(q), n) };
        }
    }
    for i in 1..=PAGINAS_PILHA_USUARIO {
        g.pagina_de_usuario(raiz, PILHA_USUARIO - i * PAGINA, GRAVAVEL | NAO_EXECUTAVEL)?;
    }
    Some(())
}

fn mapear_pilha(g: &mut memoria::Gerente, topo: u64) -> bool {
    for i in 1..=PAGINAS_PILHA {
        let raiz = g.raiz;
        let certo = g.quadro_de_usuario().is_some_and(|q| {
            let r = mapear(g, raiz, topo - i * PAGINA, q, GRAVAVEL | NAO_EXECUTAVEL);
            if r.is_err() {
                g.devolver(q);
            }
            r.is_ok()
        });
        if !certo {
            desmapear_pilha(g, topo);
            return false;
        }
    }
    true
}

fn desmapear_pilha(g: &mut memoria::Gerente, topo: u64) {
    for i in 1..=PAGINAS_PILHA {
        let (raiz, e) = (g.raiz, topo - i * PAGINA);
        if let Ok(q) = desmapear(g, raiz, e) {
            cpu::esquecer_pagina(e);
            g.devolver(q);
        }
    }
}

/// Passa o processador para quem o escalonador escolher. Volta quando for a vez de quem chamou.
/// Precisa de interrupções desligadas e de nenhum estado global em uso.
pub fn agendar() {
    let troca = com(|x| {
        let antes = x.rodando;
        let novo = x.estado.trocar();
        if novo == antes {
            return None;
        }
        x.rodando = novo;
        let de = match antes {
            Some(t) => &raw mut **x.contextos.get_mut(&t).expect("contexto de quem rodava"),
            None => &raw mut x.ocioso,
        };
        let para = match novo {
            Some(t) => &**x.contextos.get(&t).expect("contexto de quem vai rodar"),
            None => &x.ocioso,
        };
        Some((de, &raw const *para, para.raiz, para.topo))
    });
    if let Some((de, para, raiz, topo)) = troca {
        interrupcoes::definir_pilha(topo);
        // SAFETY: toda tabela tem o kernel e as pilhas mapeados. Os contextos ficam em lugar fixo
        // e só são liberados por `recolher`, que roda depois da troca, já em outra pilha.
        unsafe {
            cpu::trocar_tabela(raiz);
            trocar_contexto(de, para);
        }
    }
    recolher();
}

pub fn trocar_se_convem() {
    if talvez(|x| x.estado.convem_trocar()).unwrap_or(false) {
        agendar();
    }
}

pub fn pulso() {
    talvez(|x| x.estado.pulso());
}

/// Libera a memória de quem terminou, menos a de quem ainda está no processador.
pub extern "C" fn recolher() {
    let fim = com(|x| {
        let (threads, processos) = x.estado.recolher();
        let mut fim = None;
        let atual = x.rodando;
        for t in threads {
            // Só `agendar` tira do processador; antes disso, a pilha ainda está em uso.
            assert!(Some(t) != atual, "thread recolhida antes de sair do processador");
            let c = x.contextos.remove(&t).expect("contexto de thread encerrada");
            memoria::com(|g| desmapear_pilha(g, c.topo));
            x.vagas.push(c.vaga);
        }
        for (p, codigo) in processos {
            if let Some(e) = x.espacos.remove(&p) {
                memoria::com(|g| g.liberar_espaco(e.raiz));
            }
            if p == x.inicial {
                fim = Some((codigo, x.teste));
            }
        }
        fim
    });
    if let Some((codigo, teste)) = fim {
        diga!("programa inicial terminou com {codigo}");
        if teste {
            crate::encerrar(codigo == 0);
        }
    }
}

/// O programa atual fez algo proibido: encerra só ele.
pub fn falha_do_programa(nome: &str, instrucao: u64, endereco: u64) {
    let (p, programa) = com(|x| {
        let (_, p) = x.quem();
        (p, x.espacos.get(&p).map_or([0; 16], |e| e.nome))
    });
    let n = programa.iter().position(|b| *b == 0).unwrap_or(16);
    let programa = core::str::from_utf8(&programa[..n]).unwrap_or("?");
    diga!("[kernel] {programa} ({p}) encerrado: {nome} em {instrucao:#x}, endereço {endereco:#x}");
    com(|x| x.estado.encerrar_processo(p, CODIGO_FALHA));
    agendar();
}
