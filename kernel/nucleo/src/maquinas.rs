//! Máquinas virtuais (spec K13), pelo recurso SVM dos processadores AMD.
//!
//! A máquina roda no lugar do programa que a pediu: na thread dele, sem a trava do kernel e com
//! as interrupções do computador chegando como sempre. A memória dela é a do programa, por uma
//! segunda tabela de páginas feita aos poucos, que é esquecida sempre que a do programa muda.

use crate::celula::Celula;
use crate::memoria::{self, espelho};
use crate::processos::{self, handle, Exec};
use crate::{cpu, diga, interrupcoes, relogio};
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use basculante_comum::estado::{Erro, Id, Tipo, MAXIMO_CPUS};
use basculante_comum::maquina::*;
use basculante_comum::paginas::{ENDERECO, GRAVAVEL, NAO_EXECUTAVEL, PRESENTE, USUARIO};
use basculante_comum::regioes::Acesso;
use basculante_comum::PAGINA;
use core::arch::x86_64::{__cpuid, __cpuid_count, _rdtsc};
use core::arch::global_asm;
use core::mem::offset_of;

const MAXIMO_MAQUINAS: usize = 16;
const MAXIMO_VIRTUAIS: u32 = 8;

const MSR_EFER: u32 = 0xc000_0080;
const MSR_TRAVA: u32 = 0xc001_0114;
const MSR_GUARDA: u32 = 0xc001_0117;

/// Lido e gravado pela troca em assembly, nesta ordem.
#[repr(C, align(16))]
struct Troca {
    sse: [u8; 512],
    sse_do_programa: [u8; 512],
    gerais: [u64; 16],
    /// Endereços físicos do bloco da máquina e do que guarda o resto do computador.
    bloco: u64,
    computador: u64,
}

struct Virtual {
    troca: Box<Troca>,
    /// Muda a cada processador virtual criado, para as traduções de um não servirem a outro.
    marca: u64,
    /// Em que processador rodou por último.
    ultimo: usize,
    /// Mudança das páginas que ele já conhece.
    vista: u64,
    rodando: bool,
    cancelar: bool,
}

struct Maquina {
    /// Só o processo que a criou pode usá-la.
    processo: Id,
    raiz_do_programa: u64,
    raiz: u64,
    trechos: Trechos,
    virtuais: BTreeMap<u32, Virtual>,
    /// Quantas vezes a tabela dela foi esquecida.
    mudanca: u64,
    /// Contador do kernel quando a tabela foi conferida.
    conferida: u64,
    fechada: bool,
}

#[derive(Clone, Copy, Default)]
struct Daqui {
    /// Página em que ele guarda o próprio estado e a que guarda o que falta; zero se ainda não há.
    guarda: u64,
    computador: u64,
    /// Marca e mudança do último processador virtual.
    marca: u64,
}

struct Todas {
    maquinas: BTreeMap<u32, Maquina>,
    proxima: u32,
    marca: u64,
    /// Mapas que fazem toda porta e todo registrador de modelo parar a máquina.
    portas: u64,
    modelo: u64,
    daqui: [Daqui; MAXIMO_CPUS],
}

static TODAS: Celula<Todas> = Celula::nova(Todas {
    maquinas: BTreeMap::new(),
    proxima: 1,
    marca: 0,
    portas: 0,
    modelo: 0,
    daqui: [Daqui { guarda: 0, computador: 0, marca: 0 }; MAXIMO_CPUS],
});

// Entra na máquina e volta quando ela para. Entre CLGI e STGI nada interrompe; com IF ligado, uma
// interrupção à espera para a máquina na hora e é atendida logo depois do STGI.
global_asm!(
    ".section .text",
    ".globl entrar_na_maquina",
    "entrar_na_maquina:",
    "push rbx", "push rbp", "push r12", "push r13", "push r14", "push r15",
    "push rdi",
    "fxsave64 [rdi + {programa}]",
    "fxrstor64 [rdi + {sse}]",
    "clgi",
    "mov rax, [rdi + {computador}]",
    "vmsave rax",
    "mov rax, [rdi + {bloco}]",
    "vmload rax",
    "mov rcx, [rdi + {g} + 8]", "mov rdx, [rdi + {g} + 16]", "mov rbx, [rdi + {g} + 24]",
    "mov rbp, [rdi + {g} + 40]", "mov rsi, [rdi + {g} + 48]",
    "mov r8, [rdi + {g} + 64]", "mov r9, [rdi + {g} + 72]", "mov r10, [rdi + {g} + 80]",
    "mov r11, [rdi + {g} + 88]", "mov r12, [rdi + {g} + 96]", "mov r13, [rdi + {g} + 104]",
    "mov r14, [rdi + {g} + 112]", "mov r15, [rdi + {g} + 120]",
    "mov rdi, [rdi + {g} + 56]",
    "sti",
    "vmrun rax",
    "vmsave rax",
    // O RDI da máquina fica na pilha enquanto o nosso volta.
    "xchg rdi, [rsp]",
    "mov [rdi + {g} + 8], rcx", "mov [rdi + {g} + 16], rdx", "mov [rdi + {g} + 24], rbx",
    "mov [rdi + {g} + 40], rbp", "mov [rdi + {g} + 48], rsi",
    "mov [rdi + {g} + 64], r8", "mov [rdi + {g} + 72], r9", "mov [rdi + {g} + 80], r10",
    "mov [rdi + {g} + 88], r11", "mov [rdi + {g} + 96], r12", "mov [rdi + {g} + 104], r13",
    "mov [rdi + {g} + 112], r14", "mov [rdi + {g} + 120], r15",
    "pop rcx",
    "mov [rdi + {g} + 56], rcx",
    "mov rax, [rdi + {computador}]",
    "vmload rax",
    "fxsave64 [rdi + {sse}]",
    "fxrstor64 [rdi + {programa}]",
    "stgi",
    "nop",
    "cli",
    "cld",
    "pop r15", "pop r14", "pop r13", "pop r12", "pop rbp", "pop rbx",
    "ret",
    programa = const offset_of!(Troca, sse_do_programa),
    sse = const offset_of!(Troca, sse),
    g = const offset_of!(Troca, gerais),
    bloco = const offset_of!(Troca, bloco),
    computador = const offset_of!(Troca, computador),
);

extern "C" {
    fn entrar_na_maquina(t: *mut Troca);
}

impl Virtual {
    fn controle(&mut self) -> Controle<'_> {
        // SAFETY: o quadro é deste processador virtual desde que ele nasceu, está no espelho, e
        // ele não está rodando, porque quem roda não é alcançado por aqui.
        let bloco = unsafe { &mut *espelho(self.troca.bloco).cast::<[u8; PAGINA as usize]>() };
        Controle { bloco, gerais: &mut self.troca.gerais }
    }
}

fn recusa(r: Recusa) -> Erro {
    match r {
        Recusa::Parametro => Erro::Parametro,
        Recusa::Ocupado => Erro::Ocupado,
        Recusa::Cheio => Erro::Limite,
        Recusa::NaoEncontrado => Erro::NaoEncontrado,
    }
}

fn cpuid(a: u32, c: u32) -> [u32; 4] {
    let r = __cpuid_count(a, c);
    [r.eax, r.ebx, r.ecx, r.edx]
}

/// O processador tem SVM com tabela dupla, e o firmware não o travou.
fn existe() -> bool {
    if __cpuid(0x8000_0000).eax < 0x8000_000a || __cpuid(0x8000_0001).ecx & 1 << 2 == 0 {
        return false;
    }
    // SAFETY: o registrador existe em todo processador com SVM; ler não tem efeito.
    let travada = unsafe { cpu::ler_msr(MSR_TRAVA) } & 1 << 4 != 0;
    __cpuid(0x8000_000a).edx & 1 != 0 && !travada
}

/// Liga o recurso neste processador, uma vez. Devolve a página do que o VMRUN não guarda.
fn ligar(t: &mut Todas, n: usize) -> Option<u64> {
    if t.daqui[n].guarda == 0 {
        let (guarda, computador) = memoria::com(|g| {
            let a = g.quadro()?;
            let Some(b) = g.quadro() else {
                g.devolver(a);
                return None;
            };
            Some((a, b))
        })?;
        // SAFETY: `existe` conferiu o recurso; a página é só para isto e nunca é devolvida.
        unsafe {
            cpu::gravar_msr(MSR_EFER, cpu::ler_msr(MSR_EFER) | 1 << 12);
            cpu::gravar_msr(MSR_GUARDA, guarda);
        }
        t.daqui[n] = Daqui { guarda, computador, marca: 0 };
    }
    Some(t.daqui[n].computador)
}

/// Esquece tudo o que a tabela da máquina traduz.
fn esvaziar(m: &mut Maquina) {
    m.mudanca += 1;
    memoria::com(|g| g.percorrer(m.raiz, 0, FIM_DA_MAQUINA, &mut |_, _, _| 0));
}

fn desfazer(mut m: Maquina) {
    esvaziar(&mut m);
    memoria::com(|g| {
        g.liberar_tabelas(m.raiz);
        for v in m.virtuais.values() {
            g.devolver(v.troca.bloco);
        }
    });
}

/// O último handle se foi.
pub fn fechar(numero: u32) {
    let m = TODAS.com(|t| {
        let m = t.maquinas.get_mut(&numero)?;
        m.fechada = true;
        for v in m.virtuais.values().filter(|v| v.rodando) {
            relogio::avisar(v.ultimo);
        }
        // Se está rodando, quem a roda termina o serviço.
        if m.virtuais.values().any(|v| v.rodando) { None } else { t.maquinas.remove(&numero) }
    });
    m.into_iter().for_each(desfazer);
}

/// O processo acabou, mas outro ainda pode ter um handle.
pub fn acabou(p: Id) {
    let delas: Vec<u32> =
        TODAS.com(|t| t.maquinas.iter().filter(|(_, m)| m.processo == p).map(|(n, _)| *n).collect());
    delas.into_iter().for_each(fechar);
}

impl Exec {
    fn maquina(&self, h: u64) -> Result<(Id, u32), Erro> {
        let (_, p) = self.quem();
        let o = self.estado.handle(p, handle(h)?)?.objeto;
        match self.estado.tipo(o) {
            Some(&Tipo::Maquina(n)) => Ok((p, n)),
            _ => Err(Erro::TipoErrado),
        }
    }

    /// Prepara a entrada neste processador. `None` se alguém pediu para parar.
    fn preparar_maquina(&mut self, h: u64, i: u32) -> Result<Option<*mut Troca>, Erro> {
        let (p, n) = self.maquina(h)?;
        let eu = interrupcoes::indice();
        com_virtual(p, n, i, |t, m, v| {
            if core::mem::take(&mut v.cancelar) {
                return Ok(None);
            }
            let computador = ligar(t, eu).ok_or(Erro::SemMemoria)?;
            // A conta é lida com a trava: quem mudar as páginas depois disto interrompe este
            // processador e só segue quando a máquina tiver parado.
            let agora = processos::mudancas(m.raiz_do_programa);
            if m.conferida != agora {
                m.conferida = agora;
                esvaziar(m);
            }
            let trocou = v.ultimo != eu || t.daqui[eu].marca != v.marca || v.vista != m.mudanca;
            (v.ultimo, v.vista, v.rodando) = (eu, m.mudanca, true);
            t.daqui[eu].marca = v.marca;
            v.controle().esquecer(trocou);
            v.troca.computador = computador;
            Ok(Some(&raw mut *v.troca))
        })
    }

    /// `None` se a máquina deve continuar.
    fn maquina_parou(&mut self, h: u64, i: u32) -> Result<Option<Saida>, Erro> {
        // O handle pode ter sido fechado enquanto ela rodava, e o número continua valendo aqui.
        let (_, p) = self.quem();
        let achada = self.maquina(h).ok();
        let onde = TODAS.com(|t| {
            let eu = interrupcoes::indice();
            let marca = t.daqui[eu].marca;
            let (n, m) = t.maquinas.iter_mut().find(|(_, m)| m.virtuais.values().any(|v| v.marca == marca))?;
            let v = m.virtuais.values_mut().find(|v| v.marca == marca)?;
            v.rodando = false;
            let ficou = !m.fechada || m.virtuais.values().any(|v| v.rodando);
            Some((*n, ficou))
        });
        let (n, ficou) = onde.expect("a máquina que rodava existe");
        if !ficou {
            fechar(n);
        }
        if achada != Some((p, n)) {
            return Err(Erro::HandleInvalido);
        }
        let passo = com_virtual(p, n, i, |_, _, v| Ok(v.controle().parou(i, cpuid)))?;
        match passo {
            Passo::Continua => Ok(None),
            Passo::Entrega(s) => Ok(Some(s)),
            Passo::Defeito => panic!("erro de máquina enquanto um programa rodava a dele"),
            Passo::Pagina(onde, acesso) => {
                if self.trazer_para_maquina(p, n, onde, acesso)? {
                    return Ok(None);
                }
                let rip = com_virtual(p, n, i, |_, _, v| Ok(v.controle().registradores()[RIP]))?;
                Ok(Some(Saida { motivo: PAROU_MEMORIA, acesso, onde, rip, ..Saida::default() }))
            }
        }
    }

    /// Falso se o endereço não é da máquina, ou se o programa não pode usar o que há nele.
    fn trazer_para_maquina(&mut self, p: Id, n: u32, onde: u64, acesso: u32) -> Result<bool, Erro> {
        let achado = TODAS.com(|t| t.maquinas.get(&n).and_then(|m| m.trechos.achar(onde, acesso)));
        let Some((e, permitido)) = achado else { return Ok(false) };
        // Executar na máquina não pede execução ao programa, que só lê o que está lá.
        let toque = if acesso == 1 { Acesso::Gravar } else { Acesso::Ler };
        if self.tocar(p, None, e, toque).is_err() {
            return Ok(false);
        }
        let Some(raiz) = self.espacos.get(&p).map(|x| x.raiz) else { return Ok(false) };
        let item = memoria::com(|g| g.item(raiz, e / PAGINA * PAGINA));
        if item & PRESENTE == 0 || acesso == 1 && item & GRAVAVEL == 0 {
            return Ok(false);
        }
        let novo = item & ENDERECO
            | PRESENTE
            | USUARIO
            | if permitido & 2 != 0 { item & GRAVAVEL } else { 0 }
            | if permitido & 4 == 0 { NAO_EXECUTAVEL } else { 0 };
        TODAS.com(|t| {
            let m = t.maquinas.get_mut(&n).ok_or(Erro::HandleInvalido)?;
            // Trazer esta página pode ter mandado outra ao disco.
            let agora = processos::mudancas(m.raiz_do_programa);
            if m.conferida != agora {
                m.conferida = agora;
                esvaziar(m);
            }
            let coube = memoria::com(|g| g.por_item(m.raiz, onde / PAGINA * PAGINA, novo));
            if coube { Ok(true) } else { Err(Erro::SemMemoria) }
        })
    }
}

/// Um processador virtual parado, fora da lista enquanto `f` mexe nele.
fn com_virtual<R>(
    p: Id,
    n: u32,
    i: u32,
    f: impl FnOnce(&mut Todas, &mut Maquina, &mut Virtual) -> Result<R, Erro>,
) -> Result<R, Erro> {
    TODAS.com(|t| {
        let mut m = t.maquinas.remove(&n).ok_or(Erro::HandleInvalido)?;
        let r = if m.processo != p {
            Err(Erro::AcessoNegado)
        } else {
            match m.virtuais.remove(&i) {
                None => Err(Erro::NaoEncontrado),
                Some(mut v) => {
                    let r = if v.rodando { Err(Erro::Ocupado) } else { f(t, &mut m, &mut v) };
                    m.virtuais.insert(i, v);
                    r
                }
            }
        };
        t.maquinas.insert(n, m);
        r
    })
}

fn rodar(h: u64, i: u32) -> Result<Saida, Erro> {
    loop {
        let Some(t) = processos::com(|x| x.preparar_maquina(h, i))? else {
            return Ok(Saida { motivo: PAROU_CANCELADA, ..Saida::default() });
        };
        processos::avisar_e_soltar();
        // SAFETY: `preparar_maquina` ligou o recurso neste processador e marcou a máquina como
        // rodando, o que mantém vivos a troca, o bloco e as tabelas. As interrupções estão
        // desligadas e a trava, solta, como quando um programa roda.
        unsafe { entrar_na_maquina(t) };
        crate::trava::pegar();
        let r = processos::com(|x| x.maquina_parou(h, i));
        // Esta thread pode ter sido encerrada, e outras também querem o processador.
        processos::seguir_se_pode();
        processos::trocar_se_convem();
        if let Some(s) = r? {
            return Ok(s);
        }
    }
}

fn criar(x: &mut Exec, p: Id) -> Result<u64, Erro> {
    if !existe() {
        return Err(Erro::NaoSuportado);
    }
    let raiz_do_programa = x.espacos.get(&p).ok_or(Erro::NaoEncontrado)?.raiz;
    let n = TODAS.com(|t| {
        if t.maquinas.len() >= MAXIMO_MAQUINAS {
            return Err(Erro::Limite);
        }
        if t.portas == 0 {
            let q = memoria::com(|g| g.seguidos(5)).ok_or(Erro::SemMemoria)?;
            // SAFETY: cinco quadros nossos, no espelho.
            unsafe { espelho(q).write_bytes(0xff, 5 * PAGINA as usize) };
            (t.portas, t.modelo) = (q, q + 3 * PAGINA);
        }
        let raiz = memoria::com(|g| g.quadro_de_usuario()).ok_or(Erro::SemMemoria)?;
        let n = t.proxima;
        t.proxima += 1;
        let m = Maquina {
            processo: p,
            raiz_do_programa,
            raiz,
            trechos: Trechos::default(),
            virtuais: BTreeMap::new(),
            mudanca: 0,
            conferida: processos::mudancas(raiz_do_programa),
            fechada: false,
        };
        t.maquinas.insert(n, m);
        Ok(n)
    })?;
    let o = x.estado.criar_solto(Tipo::Maquina(n));
    let r = x.estado.abrir(p, o, Tipo::Maquina(n).mapa().tudo, false);
    x.estado.soltar(o);
    if r.is_err() {
        fechar(n);
    }
    r.map(u64::from)
}

fn novo_virtual(p: Id, n: u32, i: u32) -> Result<(), Erro> {
    TODAS.com(|t| {
        let (portas, modelo) = (t.portas, t.modelo);
        let m = t.maquinas.get_mut(&n).filter(|m| m.processo == p).ok_or(Erro::AcessoNegado)?;
        if i >= MAXIMO_VIRTUAIS {
            return Err(Erro::Parametro);
        }
        if m.virtuais.contains_key(&i) {
            return Err(Erro::Ocupado);
        }
        let bloco = memoria::com(|g| g.quadro_de_usuario()).ok_or(Erro::SemMemoria)?;
        t.marca += 1;
        let mut troca = Box::new(Troca {
            sse: [0; 512],
            sse_do_programa: [0; 512],
            gerais: [0; 16],
            bloco,
            computador: 0,
        });
        // Como depois de FNINIT, e sem avisos de erro de SSE.
        troca.sse[..2].copy_from_slice(&0x37fu16.to_le_bytes());
        troca.sse[24..28].copy_from_slice(&0x1f80u32.to_le_bytes());
        let mut v =
            Virtual { troca, marca: t.marca, ultimo: 0, vista: 0, rodando: false, cancelar: false };
        // SAFETY: ler o contador não tem efeito.
        v.controle().iniciar(m.raiz, portas, modelo, unsafe { _rdtsc() });
        m.virtuais.insert(i, v);
        Ok(())
    })
}

/// Mudança dos trechos: quem estiver rodando para antes de qualquer página ser esquecida.
fn mudar_trechos(p: Id, n: u32, f: impl FnOnce(&mut Trechos) -> Result<(), Recusa>) -> Result<u64, Erro> {
    let raiz = TODAS.com(|t| {
        let m = t.maquinas.get_mut(&n).filter(|m| m.processo == p).ok_or(Erro::AcessoNegado)?;
        f(&mut m.trechos).map_err(recusa)?;
        Ok::<_, Erro>(m.raiz_do_programa)
    })?;
    processos::limpar(raiz, None);
    Ok(0)
}

const TAMANHO: usize = REGISTRADORES * 8;

/// Chamadas 140 a 146. O primeiro argumento de todas menos a 140 é o handle da máquina.
pub fn atender(numero: u64, [a, b, c, d, e]: [u64; 5]) -> Result<u64, Erro> {
    let qual = |v: u64| u32::try_from(v).map_err(|_| Erro::Parametro);
    match numero {
        140 => processos::com(|x| {
            let (_, p) = x.quem();
            criar(x, p)
        }),
        // Dar memória: endereço na máquina, tamanho, endereço no programa e acesso; sem acesso, tira.
        141 => processos::com(|x| {
            let (p, n) = x.maquina(a)?;
            if e == 0 {
                return mudar_trechos(p, n, |t| t.tirar(b, c));
            }
            let t = Trecho { inicio: b, tamanho: c, de: d, acesso: qual(e)? };
            mudar_trechos(p, n, |l| l.por(t))
        }),
        // Novo processador virtual, com este número.
        142 => processos::com(|x| {
            let (p, n) = x.maquina(a)?;
            novo_virtual(p, n, qual(b)?).map(|()| 0)
        }),
        // Rodar até parar; `c` recebe a `Saida`.
        143 => {
            let s = rodar(a, qual(b)?)?;
            let v = [s.motivo.into(), s.acesso.into(), s.onde, s.tamanho, s.valor, s.rip, s.seguinte];
            let mut t = [0; 56];
            t.chunks_exact_mut(8).zip(v).for_each(|(t, v): (_, u64)| t.copy_from_slice(&v.to_le_bytes()));
            processos::com(|x| {
                let (_, p) = x.quem();
                x.copiar_ao_usuario(p, c, &t)
            })?;
            Ok(s.motivo.into())
        }
        // Ler (0) ou gravar (1) os registradores em `c`.
        144 => processos::com(|x| {
            let (p, n) = x.maquina(a)?;
            let i = qual(b)?;
            let mut t = [0; TAMANHO];
            if d == 0 {
                let r = com_virtual(p, n, i, |_, _, v| Ok(v.controle().registradores()))?;
                t.chunks_exact_mut(8).zip(r).for_each(|(t, v)| t.copy_from_slice(&v.to_le_bytes()));
                x.copiar_ao_usuario(p, c, &t)?;
            } else {
                x.copiar_do_usuario(p, c, &mut t)?;
                let r = core::array::from_fn(|i| u64::from_le_bytes(t[i * 8..i * 8 + 8].try_into().expect("oito")));
                com_virtual(p, n, i, |_, _, v| {
                    v.controle().mudar(&r);
                    Ok(())
                })?;
            }
            Ok(0)
        }),
        // Interrupção (vetor), ou exceção (bit 8; bit 9 se leva o código em `d`).
        145 => processos::com(|x| {
            let (p, n) = x.maquina(a)?;
            let vetor = c as u8;
            if c >> 10 != 0 {
                return Err(Erro::Parametro);
            }
            com_virtual(p, n, qual(b)?, |_, _, v| {
                let coube = if c & 1 << 8 == 0 {
                    v.controle().interromper(vetor)
                } else {
                    v.controle().excecao(vetor, (c & 1 << 9 != 0).then_some(d as u32))
                };
                if coube { Ok(0) } else { Err(Erro::Ocupado) }
            })
        }),
        // Parar um processador virtual, ou a próxima vez que ele rodar.
        146 => processos::com(|x| {
            let (p, n) = x.maquina(a)?;
            let i = qual(b)?;
            TODAS.com(|t| {
                let m = t.maquinas.get_mut(&n).filter(|m| m.processo == p).ok_or(Erro::AcessoNegado)?;
                let v = m.virtuais.get_mut(&i).ok_or(Erro::NaoEncontrado)?;
                v.cancelar = true;
                if v.rodando {
                    relogio::avisar(v.ultimo);
                }
                Ok(0)
            })
        }),
        _ => Err(Erro::ChamadaInvalida),
    }
}

pub fn iniciar() {
    diga!("máquinas virtuais: {}", if existe() { "sim" } else { "não" });
}
