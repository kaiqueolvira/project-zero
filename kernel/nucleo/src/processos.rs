//! Processos e threads de verdade: criação, troca de contexto e fim (specs K02 e K05).

use crate::arquivos::Fila;
use crate::registro::NoKernel;
use crate::celula::Celula;
use crate::espaco::{Espaco, Falta, Paginas};
use crate::interrupcoes::{self, indice, Quadro};
use crate::memoria::{self, FIM_DO_USUARIO, INICIO_DO_USUARIO, PILHAS};
use crate::{cpu, diga, rastro, relogio, trava};
use alloc::boxed::Box;
use alloc::collections::{BTreeMap, VecDeque};
use alloc::vec::Vec;
use basculante_comum::elf::Elf;
use basculante_comum::entrada::{FilaDeToques, Ponteiro, Tecla};
use basculante_comum::entrega::Modulo;
use basculante_comum::estado::{Erro, Estado, Id, Tipo, MAXIMO_CPUS};
use basculante_comum::paginas::{mapear, GRAVAVEL, NAO_EXECUTAVEL};
use basculante_comum::prioridade::Classe;
use basculante_comum::rastro::*;
use basculante_comum::regioes::*;
use basculante_comum::seguranca::Ficha;
use basculante_comum::PAGINA;
use core::arch::global_asm;
use core::sync::atomic::{AtomicU64, Ordering::*};

pub const PAGINAS_PILHA: u64 = 8;
/// Distância entre pilhas do kernel; o que sobra fica sem mapear e apanha estouros.
pub const PASSO_PILHA: u64 = 16 * PAGINA;
/// Avisos de tecla, e de toque, à espera de leitura.
const MAXIMO_TECLAS: u32 = 256;

/// O que se guarda de uma thread parada. A troca em assembly usa as duas primeiras posições.
#[repr(C, align(16))]
struct Contexto {
    sse: [u8; 512],
    pilha: u64,
    raiz: u64,
    /// Topo da pilha do kernel.
    topo: u64,
    /// Pilha do programa: base e topo.
    usuario: [u64; 2],
    /// Endereço que o programa alcança pelo registrador GS.
    bloco: u64,
}

const _: () = assert!(core::mem::offset_of!(Contexto, pilha) == 512);

pub struct Exec {
    pub estado: Estado,
    contextos: BTreeMap<Id, Box<Contexto>>,
    pub espacos: BTreeMap<Id, Espaco>,
    pub paginas: Paginas,
    /// O que cada processador faz quando ninguém o quer.
    /// Cada um em lugar fixo, porque a troca guarda o endereço mesmo que a lista cresça.
    #[allow(clippy::vec_box)]
    ociosos: Vec<Box<Contexto>>,
    /// Pilhas do kernel prontas para outra thread.
    vagas: Vec<u64>,
    proxima_vaga: u64,
    modulos: &'static [Modulo],
    /// Programa cujo fim encerra o teste.
    inicial: Id,
    pub teste: bool,
    /// Conta as teclas à espera de leitura.
    pub sinal_teclas: Id,
    pub teclas: VecDeque<Tecla>,
    pub ponteiro: Ponteiro,
    pub sinal_toques: Id,
    pub toques: FilaDeToques,
    /// Só existe se há um disco com volume de arquivos.
    pub arquivos: Option<Fila>,
    /// Por thread, a página de arquivo que faltou à última cópia dela.
    pub faltas: BTreeMap<Id, Falta>,
    pub registro: NoKernel,
    pub rede: crate::rede::NoKernel,
}

/// Como um processo novo começa.
#[derive(Clone, Copy, Default)]
pub struct Opcoes {
    pub suspenso: bool,
    pub sair_do_job: bool,
    pub herdar_handles: bool,
    /// Sem classe, vale a que o Windows daria ao filho.
    pub classe: Option<Classe>,
    /// Sem ela, o filho fica com uma cópia da ficha do pai.
    pub ficha: Option<Id>,
}

static EXEC: Celula<Option<Exec>> = Celula::nova(None);

/// Tabela de páginas em uso em cada processador.
static RAIZES: [AtomicU64; MAXIMO_CPUS] = [const { AtomicU64::new(0) }; MAXIMO_CPUS];
/// Tradução que o processador precisa esquecer: endereço mais 1, `TUDO_LIMPO`, ou zero.
static LIMPEZAS: [AtomicU64; MAXIMO_CPUS] = [const { AtomicU64::new(0) }; MAXIMO_CPUS];
const ESQUECER_TUDO: u64 = u64::MAX;
/// Quantas vezes as páginas de cada programa mudaram. Dois programas podem dividir uma conta, e aí
/// um só paga pelas mudanças do outro.
static MUDANCAS: [AtomicU64; 64] = [const { AtomicU64::new(0) }; 64];

/// Acesso ao estado dos processos.
pub fn com<R>(f: impl FnOnce(&mut Exec) -> R) -> R {
    EXEC.com(|x| {
        let x = x.as_mut().expect("processos ainda não iniciados");
        x.estado.no_processador(indice());
        f(x)
    })
}

/// Como `com`, mas não faz nada se o estado está em uso ou ainda não existe.
pub fn tentar(f: impl FnOnce(&mut Exec)) {
    EXEC.tentar(|x| {
        if let Some(x) = x {
            f(x);
        }
    });
}

/// Quantos processadores estão ligados, mesmo se o estado estiver em uso.
pub fn ligados() -> u8 {
    EXEC.tentar(|x| x.as_ref().map(|x| x.estado.processadores() as u8)).flatten().unwrap_or(1)
}

/// Bloqueia a thread atual até o objeto sinalizar ou o limite, em pulsos, passar.
pub fn dormir(objeto: Id, limite: Option<u64>) -> u64 {
    let (t, r) = com(|x| {
        let t = x.estado.atual().expect("só uma thread pode dormir");
        (t, x.estado.esperar([objeto].into(), false, limite).expect("objeto vivo"))
    });
    if let Some(r) = r {
        return r;
    }
    agendar();
    com(|x| x.estado.resultado(t))
}

/// Dá uma chance aos outros, no meio de um trabalho longo de uma thread do kernel.
pub fn respirar() {
    avisar_e_soltar();
    cpu::ligar_interrupcoes();
    core::hint::spin_loop();
    cpu::desligar_interrupcoes();
    trava::pegar();
    trocar_se_convem();
}

/// Avança a hora. `no_programa` é quanto a thread atual passou no código do programa.
pub fn avancar(pulsos: u64, no_programa: u64) {
    if pulsos + no_programa > 0 {
        EXEC.com(|x| {
            if let Some(x) = x {
                x.estado.no_processador(indice());
                x.estado.gastar(no_programa);
                x.estado.avancar(pulsos);
            }
        });
    }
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

fn contexto_ocioso(raiz: u64, topo: u64) -> Box<Contexto> {
    Box::new(Contexto { sse: sse_inicial(), pilha: 0, raiz, topo, usuario: [0; 2], bloco: 0 })
}

pub fn iniciar(modulos: &'static [Modulo], teste: bool) {
    let mut estado = Estado::default();
    let registro = NoKernel::novo(&mut estado);
    let sinal_toques = estado.criar_solto(Tipo::Semaforo { atual: 0, maximo: MAXIMO_TECLAS });
    let sinal_teclas = estado.criar_solto(Tipo::Semaforo { atual: 0, maximo: MAXIMO_TECLAS });
    let rede = crate::rede::NoKernel::novo(&mut estado);
    let raiz = memoria::com(|g| g.raiz);
    let paginas = Paginas::nova();
    let ociosos = alloc::vec![contexto_ocioso(raiz, 0)];
    EXEC.com(|x| {
        *x = Some(Exec {
            estado,
            contextos: BTreeMap::new(),
            espacos: BTreeMap::new(),
            paginas,
            ociosos,
            vagas: Vec::new(),
            proxima_vaga: 0,
            modulos,
            inicial: 0,
            teste,
            sinal_teclas,
            teclas: VecDeque::new(),
            ponteiro: Ponteiro::default(),
            sinal_toques,
            toques: FilaDeToques::default(),
            arquivos: None,
            faltas: BTreeMap::new(),
            registro,
            rede,
        })
    });
}

/// Inicia o primeiro programa. O fim dele encerra o teste.
pub fn iniciar_primeiro() -> Result<(), Erro> {
    com(|x| {
        let nome = x.modulos.first().ok_or(Erro::NaoEncontrado)?.nome;
        let (id, ..) = x.criar_processo(&nome, 0, None, Opcoes::default())?;
        x.inicial = id;
        Ok(())
    })
}

/// Laço de quando ninguém quer o processador. Não volta.
pub fn ocioso() -> ! {
    loop {
        cpu::desligar_interrupcoes();
        if !trava::minha() {
            trava::pegar();
        }
        trocar_se_convem();
        avisar_e_soltar();
        cpu::esperar_interrupcao();
    }
}

impl Exec {
    /// Pilha e contexto ocioso para mais um processador. Devolve o topo da pilha.
    pub fn preparar_processador(&mut self) -> Option<u64> {
        let topo = self.pegar_pilha()?;
        let raiz = memoria::com(|g| g.raiz);
        self.ociosos.push(contexto_ocioso(raiz, topo));
        Some(topo)
    }

    /// `nome` completado com zeros. Devolve o processo e os handles dele e da primeira thread,
    /// que vão para `dono`.
    pub fn criar_processo(
        &mut self,
        nome: &[u8; 16],
        argumento: u64,
        dono: Option<Id>,
        o: Opcoes,
    ) -> Result<(Id, u32, u32), Erro> {
        let m = self.modulos.iter().find(|m| m.nome == *nome).ok_or(Erro::NaoEncontrado)?;
        // SAFETY: o boot deixou o módulo inteiro em memória que ninguém reutiliza.
        let dados = unsafe {
            core::slice::from_raw_parts(memoria::espelho(m.endereco), m.tamanho as usize)
        };
        let elf = Elf::ler(dados, INICIO_DO_USUARIO, FIM_DO_USUARIO).map_err(|_| Erro::Parametro)?;
        let (id, h) = self.estado.criar_processo(dono)?;
        rastro::anotar(NASCEU_PROCESSO, id, dono.unwrap_or(0).into(), 0);
        let r = self.montar(id, dono, nome, &elf, argumento, o);
        r.map(|ht| (id, h, ht)).inspect_err(|_| {
            self.estado.encerrar_processo(id, 0);
            if let Some(d) = dono {
                let _ = self.estado.fechar(d, h);
            }
        })
    }

    /// Completa um processo recém-criado. Devolve o handle da primeira thread.
    fn montar(
        &mut self,
        id: Id,
        dono: Option<Id>,
        nome: &[u8; 16],
        elf: &Elf,
        argumento: u64,
        o: Opcoes,
    ) -> Result<u32, Erro> {
        self.novo_espaco(id, *nome)?;
        let objeto = self.estado.objeto_do_processo(id).ok_or(Erro::NaoEncontrado)?;
        // O primeiro programa é o próprio sistema.
        match o.ficha {
            Some(f) => {
                let f = self.estado.ficha(f)?.clone();
                self.estado.dar_ficha(id, f)?;
            }
            None if dono.is_none() => self.estado.dar_ficha(id, Ficha::sistema())?,
            None => {}
        }
        if let Some(d) = dono {
            self.estado.herdar_job(id, d, o.sair_do_job)?;
            let dele = self.estado.objeto_do_processo(d).ok_or(Erro::NaoEncontrado)?;
            if let Some(c) = o.classe {
                self.estado.pode_a_classe(d, c)?;
            }
            let classe = o.classe.unwrap_or(self.estado.classe(dele)?.do_filho());
            self.estado.mudar_classe(objeto, classe)?;
            if o.herdar_handles {
                self.estado.herdar_handles(d, id)?;
            }
        }
        self.carregar(id, elf)?;
        let t = self.criar_thread(id, elf.entrada, argumento, 0, o.suspenso)?;
        match dono {
            Some(d) => self.estado.abrir_thread(d, t),
            None => Ok(0),
        }
    }

    fn carregar(&mut self, p: Id, elf: &Elf) -> Result<(), Erro> {
        // A imagem inteira é uma reserva só; cada trecho tem a sua proteção.
        let inicio = elf.trechos().map(|t| t.endereco).min().ok_or(Erro::Parametro)?;
        let fim = elf.trechos().map(|t| t.endereco + t.paginas() * PAGINA).max().unwrap_or(inicio);
        let base = inicio / GRANULO * GRANULO;
        self.alocar(p, Some(base), fim - base, RESERVAR, EXECUCAO_LEITURA)?;
        for t in elf.trechos() {
            let protecao = match (t.gravavel, t.executavel) {
                (true, true) => EXECUCAO_ESCRITA,
                (true, false) => ESCRITA,
                (false, true) => EXECUCAO_LEITURA,
                (false, false) => LEITURA,
            };
            self.alocar(p, Some(t.endereco), t.paginas() * PAGINA, EFETIVAR, protecao)?;
            self.preencher(p, t.endereco, t.dados).ok_or(Erro::SemMemoria)?;
        }
        Ok(())
    }

    /// Thread nova em um processo. O handle fica a cargo de quem chama.
    pub fn criar_thread(
        &mut self,
        processo: Id,
        entrada: u64,
        argumento: u64,
        tamanho: u64,
        suspensa: bool,
    ) -> Result<Id, Erro> {
        let raiz = self.espacos.get(&processo).ok_or(Erro::NaoEncontrado)?.raiz;
        let usuario = self.nova_pilha(processo, tamanho)?;
        let pronta = self.pegar_pilha().ok_or(Erro::SemMemoria).and_then(|topo| {
            let r = self.estado.criar_thread(processo, 0, false);
            if r.is_err() {
                self.vagas.push(topo);
            }
            Ok((topo, r?.0))
        });
        let (topo, id) = match pronta {
            Ok(x) => x,
            Err(e) => {
                let _ = self.liberar(processo, usuario.0, 0, SOLTAR);
                return Err(e);
            }
        };
        if suspensa {
            self.estado.suspender(id)?;
        }
        rastro::anotar(NASCEU_THREAD, processo, id.into(), entrada);
        // Do topo para baixo: o quadro inicial, o endereço de partida e seis registradores.
        let pilha = topo - size_of::<Quadro>() as u64;
        // SAFETY: a pilha está mapeada e ninguém mais a usa.
        unsafe {
            (pilha as *mut Quadro).write(Quadro::de_usuario(entrada, argumento, usuario.1));
            ((pilha - 8) as *mut u64).write(partida_thread as *const () as u64);
        }
        self.contextos.insert(
            id,
            Box::new(Contexto { sse: sse_inicial(), pilha: pilha - 56, raiz, topo, usuario: usuario.into(), bloco: 0 }),
        );
        Ok(id)
    }

    /// Todas menos as do kernel, que não têm memória própria.
    pub fn threads_dos_programas(&self) -> impl Iterator<Item = Id> {
        let t: Vec<Id> = self.contextos.keys().copied().collect();
        let dela = |t: &Id| self.estado.processo_da(*t).is_some_and(|p| self.espacos.contains_key(&p));
        t.into_iter().filter(dela).collect::<Vec<_>>().into_iter()
    }

    /// Thread que só roda código do kernel, em um processo sem memória própria. Começa com a trava.
    pub fn criar_thread_do_kernel(&mut self, f: extern "C" fn() -> !) -> Result<(), Erro> {
        let topo = self.pegar_pilha().ok_or(Erro::SemMemoria)?;
        let (p, _) = self.estado.criar_processo(None)?;
        // Um pouco acima dos programas comuns: quase sempre só dorme e entrega respostas.
        let id = self.estado.criar_thread(p, 1, false)?.0;
        // Endereço de partida, com a pilha alinhada como depois de uma chamada, e seis registradores.
        // SAFETY: a pilha está mapeada e ninguém mais a usa.
        unsafe { ((topo - 16) as *mut u64).write(f as *const () as u64) };
        let raiz = memoria::com(|g| g.raiz);
        self.contextos.insert(id, Box::new(Contexto { sse: sse_inicial(), pilha: topo - 64, raiz, topo, usuario: [0; 2], bloco: 0 }));
        Ok(())
    }

    /// Topo de uma pilha do kernel livre, nova se preciso.
    fn pegar_pilha(&mut self) -> Option<u64> {
        if let Some(t) = self.vagas.pop() {
            return Some(t);
        }
        let topo = PILHAS + (self.proxima_vaga + 1) * PASSO_PILHA;
        memoria::com(|g| {
            if g.livres() < memoria::RESERVA / 2 {
                return None;
            }
            for i in 1..=PAGINAS_PILHA {
                let (raiz, q) = (g.raiz, g.quadro()?);
                mapear(g, raiz, topo - i * PAGINA, q, GRAVAVEL | NAO_EXECUTAVEL).ok()?;
            }
            Some(())
        })?;
        self.proxima_vaga += 1;
        Some(topo)
    }

    /// Thread e processo atuais. Só existe dentro de uma chamada de programa.
    pub fn quem(&self) -> (Id, Id) {
        let t = self.estado.atual().expect("chamada sem thread");
        (t, self.estado.processo_da(t).expect("thread sem processo"))
    }

    /// Bloco de variáveis da thread atual.
    pub fn bloco(&self) -> u64 {
        let (t, _) = self.quem();
        self.contextos[&t].bloco
    }

    pub fn mudar_bloco(&mut self, bloco: u64) {
        let (t, _) = self.quem();
        self.contextos.get_mut(&t).expect("thread atual").bloco = bloco;
        apontar_bloco(bloco);
    }

    pub fn pilha_atual(&self) -> Option<(u64, u64)> {
        self.contextos.get(&self.estado.atual()?).map(|c| c.usuario.into())
    }

    /// Informa e encerra quem fez algo proibido.
    pub fn encerrar_por_falha(&mut self, codigo: u32, onde: u64, endereco: u64) {
        let (_, p) = self.quem();
        rastro::anotar(FALHA_DE_PROGRAMA, p, codigo.into(), onde);
        let nome = self.espacos.get(&p).map_or([0; 16], |e| e.nome);
        let n = nome.iter().position(|b| *b == 0).unwrap_or(16);
        let nome = core::str::from_utf8(&nome[..n]).unwrap_or("?");
        diga!("[kernel] {nome} ({p}) encerrado: {codigo:#010x} em {onde:#x}, endereço {endereco:#x}");
        self.estado.encerrar_processo(p, codigo);
    }
}

/// Passa o processador para quem o escalonador escolher. Volta quando for a vez de quem chamou.
/// Precisa da trava e de nenhum estado global em uso.
pub fn agendar() {
    let troca = com(|x| {
        let eu = indice();
        let antes = x.estado.fisica();
        let novo = x.estado.trocar();
        if novo == antes {
            return None;
        }
        let de = match antes {
            Some(t) => &raw mut **x.contextos.get_mut(&t).expect("contexto de quem rodava"),
            None => &raw mut *x.ociosos[eu],
        };
        let para = match novo {
            Some(t) => &**x.contextos.get(&t).expect("contexto de quem vai rodar"),
            None => &x.ociosos[eu],
        };
        if rastro::quer(TROCA_DE_THREAD) {
            rastro::anotar(TROCA_DE_THREAD, 0, antes.unwrap_or(0).into(), novo.unwrap_or(0).into());
        }
        Some((de, &raw const *para, para.raiz, para.topo, para.bloco))
    });
    if let Some((de, para, raiz, topo, bloco)) = troca {
        interrupcoes::definir_pilha(topo);
        apontar_bloco(bloco);
        RAIZES[indice()].store(raiz, SeqCst);
        // SAFETY: toda tabela tem o kernel e as pilhas mapeados. Os contextos ficam em lugar fixo
        // e só são liberados por `recolher`, que roda depois da troca, já em outra pilha.
        unsafe {
            cpu::trocar_tabela(raiz);
            trocar_contexto(de, para);
        }
    }
    recolher();
}

/// Põe no registrador GS o bloco da thread. O kernel não usa esse registrador.
fn apontar_bloco(bloco: u64) {
    const BASE_DE_GS: u32 = 0xc000_0101;
    // SAFETY: o registrador existe em todo x86-64, e o endereço é sempre do programa.
    unsafe { cpu::gravar_msr(BASE_DE_GS, bloco) };
}

pub fn trocar_se_convem() {
    if com(|x| x.estado.convem_trocar()) {
        agendar();
    }
}

/// Só volta quando a thread atual puder continuar. Se outro processador a encerrou, nunca volta.
pub fn seguir_se_pode() {
    while !com(|x| x.estado.pode_seguir()) {
        agendar();
    }
}

/// Primeira vez de uma thread, logo antes de ela ir para o programa.
pub extern "C" fn comecar() {
    recolher();
    avisar_e_soltar();
}

/// Fim do trabalho no kernel: chama os processadores que têm algo novo a fazer e solta a trava.
pub fn avisar_e_soltar() {
    let mut avisos = com(|x| x.estado.avisos());
    while avisos != 0 {
        relogio::avisar(avisos.trailing_zeros() as usize);
        avisos &= avisos - 1;
    }
    trava::soltar();
}

/// Libera a memória de quem terminou, menos a de quem ainda está em algum processador.
pub fn recolher() {
    let fim = com(|x| {
        let (threads, processos) = x.estado.recolher();
        let mut fim = None;
        for (t, p) in threads {
            rastro::anotar(ACABOU_THREAD, p, t.into(), 0);
            x.cancelar_da_thread(t);
            x.no_registro(|r| r.thread_acabou(t));
            x.faltas.remove(&t);
            crate::drivers::thread_acabou(t);
            let c = x.contextos.remove(&t).expect("contexto de thread encerrada");
            x.vagas.push(c.topo);
            // Se o processo também acabou, a pilha vai junto com o resto.
            if x.estado.vivo(p) {
                let _ = x.liberar(p, c.usuario[0], 0, SOLTAR);
            }
        }
        for (p, codigo) in processos {
            rastro::anotar(ACABOU_PROCESSO, p, codigo.into(), 0);
            x.liberar_espaco(p);
            if x.arquivos.is_some() {
                x.mandar(crate::arquivos::Op::FimDoProcesso(p), 0);
            }
            if p == x.inicial {
                fim = Some((codigo, x.teste));
            }
        }
        x.recolher_secoes();
        fim
    });
    if let Some((codigo, teste)) = fim {
        diga!("programa inicial terminou com {codigo}");
        if teste {
            // Com um volume, o fim espera tudo chegar ao disco.
            let adiar = com(|x| x.arquivos.is_some().then(|| x.desligar(codigo)).is_some());
            if !adiar {
                crate::encerrar(codigo == 0);
            }
        }
    }
}

/// Faz todos os processadores que usam a tabela esquecerem o endereço, ou tudo. Só volta quando
/// nenhum pode mais usar a tradução antiga.
pub fn limpar(raiz: u64, endereco: Option<u64>) {
    conta(raiz).fetch_add(1, SeqCst);
    let eu = indice();
    let pedido = endereco.map_or(ESQUECER_TUDO, |e| e | 1);
    for n in 0..MAXIMO_CPUS {
        if RAIZES[n].load(SeqCst) != raiz {
            continue;
        }
        LIMPEZAS[n].store(pedido, SeqCst);
        if n == eu {
            atender_limpeza();
        } else {
            relogio::avisar(n);
        }
    }
    // Quem já trocou de tabela não teria o que esquecer, mas só troca com a trava, que é nossa.
    for l in &LIMPEZAS {
        while l.load(SeqCst) != 0 {
            core::hint::spin_loop();
        }
    }
}

fn conta(raiz: u64) -> &'static AtomicU64 {
    &MUDANCAS[(raiz / PAGINA % 64) as usize]
}

/// Muda toda vez que `limpar` é usada com esta tabela.
pub fn mudancas(raiz: u64) -> u64 {
    conta(raiz).load(SeqCst)
}

/// Atende um pedido de `limpar`. Não precisa da trava.
pub fn atender_limpeza() {
    let meu = &LIMPEZAS[indice()];
    match meu.load(SeqCst) {
        0 => return,
        // SAFETY: a mesma tabela de antes.
        ESQUECER_TUDO => unsafe { cpu::trocar_tabela(cpu::tabela_de_paginas()) },
        e => cpu::esquecer_pagina(e & !1),
    }
    meu.store(0, SeqCst);
}

/// Handle de número grande demais não existe.
pub fn handle(h: u64) -> Result<u32, Erro> {
    u32::try_from(h).map_err(|_| Erro::HandleInvalido)
}

