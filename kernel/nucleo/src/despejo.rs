//! Relatório de quando o próprio kernel falha (spec K12).
//!
//! Na falha, vai para uma parte do disco de troca que ninguém mais usa, sem pedir memória nem
//! esperar interrupção. Na partida seguinte, a dona do volume o copia para `\despejo.dmp`.

use crate::arquivos::Arq;
use crate::celula::Celula;
use crate::disco::{Disco, Pedido};
use crate::dispositivo::{Resultado, Troca};
use crate::interrupcoes::Quadro;
use crate::memoria::PILHAS;
use crate::{console, diga, processos, rastro, relogio, troca};
use alloc::vec::Vec;
use basculante_comum::arquivos::{Disposicao, GRAVAR_DADOS};
use basculante_comum::despejo::{self as formato, Falha, Registradores};
use basculante_comum::entrega::{ESPELHO, KERNEL};
use basculante_comum::rastro::FALHA_DO_KERNEL;
use basculante_comum::volume::Falha as DeArquivo;
use basculante_comum::PAGINA;
use core::sync::atomic::{AtomicBool, Ordering::SeqCst};

const TAMANHO: usize = 256 << 10;
/// Páginas da troca, a partir da 1, que são nossas: a cabeça e o relatório.
pub const RESERVADAS: u64 = 1 + TAMANHO as u64 / PAGINA;
const SETORES: u64 = PAGINA / 512;
/// Maior pedido ao disco.
const PEDACO: usize = 64 << 10;
/// O kernel parou por conta própria. O bit 29 marca códigos que não são do Windows.
const PANICO: u32 = 0xe042_4153;

struct Area {
    m: Troca,
    /// Há um relatório no disco que ainda não virou arquivo.
    achado: Option<(usize, u64)>,
}

static AREA: Celula<Option<Area>> = Celula::nova(None);
static FALHOU: AtomicBool = AtomicBool::new(false);

fn em_partes(d: &mut Disco, gravar: bool, m: &Troca, n: usize) -> Resultado<()> {
    for i in (0..n).step_by(PEDACO) {
        let bytes = (n - i).min(PEDACO).next_multiple_of(512) as u32;
        let (setor, onde) = (2 * SETORES + i as u64 / 512, m.fisico + i as u64);
        d.pedir(if gravar { Pedido::Gravar { setor, onde, bytes } } else { Pedido::Ler { setor, onde, bytes } }, false)?;
    }
    Ok(())
}

fn cabeca(d: &mut Disco, gravar: bool, m: &Troca) -> Resultado<()> {
    let (setor, onde, bytes) = (SETORES, m.fisico, 512);
    d.pedir(if gravar { Pedido::Gravar { setor, onde, bytes } } else { Pedido::Ler { setor, onde, bytes } }, false)?;
    if gravar { d.pedir(Pedido::Guardar, false) } else { Ok(()) }
}

/// Separa a memória e vê se há um relatório da vez anterior.
pub fn preparar(d: &mut Disco) -> Resultado<()> {
    let m = Troca::nova(TAMANHO)?;
    cabeca(d, false, &m)?;
    let achado = formato::ler_cabeca(&core::array::from_fn(|i| m.ler(i)), TAMANHO);
    AREA.com(|a| *a = Some(Area { m, achado }));
    Ok(())
}

/// Copia para o volume o relatório que houver. Só sai do disco de troca depois de guardado.
pub fn recolher(a: &mut Arq) {
    // Fora da `Celula`, porque gravar no volume dorme.
    let Some((n, soma)) = AREA.com(|a| a.as_ref()?.achado) else { return };
    let lido = AREA.com(|a| {
        let m = &a.as_ref()?.m;
        troca::no_disco(|d| em_partes(d, false, m, n)).ok()?;
        let mut b = Vec::new();
        b.try_reserve_exact(n).ok()?;
        b.extend((0..n).map(|i| m.ler::<u8>(i)));
        (formato::soma(&b) == soma).then_some(b)
    });
    let Some(b) = lido else {
        diga!("despejo: o relatório da falha anterior não se lê");
        esquecer();
        return;
    };
    let gravar = |a: &mut Arq| -> Result<(), DeArquivo> {
        let (f, _) = a.abrir("\\despejo.dmp", GRAVAR_DADOS, 0, Disposicao::CriarSempre, 0)?;
        let r = a.gravar(f, 0, &b).and_then(|_| a.descarregar(f));
        a.fechar(f)?;
        r?;
        a.v.descarregar()
    };
    match gravar(a) {
        Ok(()) => {
            esquecer();
            diga!("despejo: o relatório da falha anterior está em \\despejo.dmp, com {n} bytes");
        }
        Err(e) => diga!("despejo: o relatório continua no disco de troca: {e:?}"),
    }
}

fn esquecer() {
    AREA.com(|a| {
        let Some(a) = a else { return };
        a.m.por(0, &[0; 512]);
        if troca::no_disco(|d| cabeca(d, true, &a.m)).is_ok() {
            a.achado = None;
        }
    });
}

/// Fim da pilha em uso, para nunca ler onde não há memória.
fn topo(p: u64) -> u64 {
    match p {
        PILHAS..=0xffff_dfff_ffff_ffff => {
            let fim = p.next_multiple_of(processos::PASSO_PILHA);
            // Estourou: o ponteiro está na parte vazia, abaixo da pilha.
            if p < fim - processos::PAGINAS_PILHA * PAGINA { p } else { fim }
        }
        // As primeiras pilhas ficam no espelho ou no próprio kernel.
        ESPELHO..PILHAS | KERNEL.. => (p + 1).next_multiple_of(PAGINA),
        _ => p,
    }
}

/// Endereços de volta, do mais recente ao mais antigo, seguindo a corrente que começa em RBP.
fn caminho(q: &Quadro, fim: u64) -> impl Iterator<Item = u64> {
    let (mut base, mut piso) = (q.rbp, q.rsp);
    let voltas = core::iter::from_fn(move || {
        if base < piso || base % 8 != 0 || base.checked_add(16)? > fim {
            return None;
        }
        // SAFETY: os 16 bytes estão entre o ponteiro da pilha e o fim dela, que está mapeado.
        let (proxima, volta) = unsafe { ((base as *const u64).read(), (base as *const u64).add(1).read()) };
        (piso, base) = (base + 16, proxima);
        (volta >= KERNEL).then_some(volta)
    });
    core::iter::once(q.rip).chain(voltas).take(24)
}

/// O kernel falhou: conta por onde passou, guarda o relatório e para.
pub fn falhar(codigo: Option<u32>, q: &Quadro, acesso: Option<(u64, u64)>) -> ! {
    if FALHOU.swap(true, SeqCst) {
        diga!("outra falha enquanto o relatório era feito");
        crate::encerrar(false)
    }
    let codigo = codigo.unwrap_or(PANICO);
    let fim = topo(q.rsp);
    for e in caminho(q, fim) {
        diga!("  veio de {e:#x}");
    }
    let mut quem = (0, 0);
    processos::tentar(|x| {
        if let Some(t) = x.estado.atual() {
            quem = (t, x.estado.processo_da(t).unwrap_or(0));
        }
    });
    rastro::anotar(FALHA_DO_KERNEL, quem.1, codigo.into(), q.rip);
    diga!("  thread {}, processo {}", quem.0, quem.1);
    match guardar(codigo, q, acesso, fim, quem.0) {
        Some(Ok(n)) => diga!("relatório da falha guardado, com {n} bytes"),
        Some(Err(m)) => diga!("o relatório da falha não foi guardado: {m}"),
        None => diga!("sem disco de troca para guardar o relatório da falha"),
    }
    crate::encerrar(false)
}

fn guardar(codigo: u32, q: &Quadro, acesso: Option<(u64, u64)>, fim: u64, thread: u32) -> Option<Resultado<usize>> {
    extern "C" {
        static fim_do_nucleo: u8;
    }
    let registradores = Registradores {
        gerais: [
            q.rax, q.rcx, q.rdx, q.rbx, q.rsp, q.rbp, q.rsi, q.rdi, q.r8, q.r9, q.r10, q.r11, q.r12, q.r13,
            q.r14, q.r15,
        ],
        rip: q.rip,
        indicadores: q.indicadores,
        cs: q.cs as u16,
        ss: q.ss as u16,
    };
    // SAFETY: `topo` garantiu que tudo isto está mapeado; ninguém mais usa esta pilha.
    let pilha = unsafe { core::slice::from_raw_parts(q.rsp as *const u8, (fim - q.rsp) as usize) };
    // A hora do relatório é em segundos desde 1970.
    let hora = (relogio::hora().desde_1601() / 10_000_000).saturating_sub(11_644_473_600) as u32;
    AREA.tentar(|a| {
        let m = &a.as_mut()?.m;
        // SAFETY: a memória é só da área, tem este tamanho, e nenhum pedido ao disco está em andamento.
        let b = unsafe { core::slice::from_raw_parts_mut(m.lugar::<u8>(0), TAMANHO) };
        let n = console::diario(|texto| {
            let f = Falha {
                codigo, acesso, registradores, thread, processadores: processos::ligados(), hora,
                // SAFETY: só o endereço importa.
                modulo: ("basculante-nucleo", KERNEL, (&raw const fim_do_nucleo as u64 - KERNEL) as u32),
                pilha: (q.rsp, pilha), texto,
            };
            formato::escrever(b, &f, rastro::copiar)
        });
        let Some(n) = n.flatten() else { return Some(Err("não coube")) };
        let cabecalho = formato::cabeca(&b[..n]);
        Some(troca::no_disco(|d| {
            em_partes(d, true, m, n)?;
            d.pedir(Pedido::Guardar, false)?;
            m.por(0, &[0; 512]);
            m.por(0, &cabecalho);
            cabeca(d, true, m)?;
            Ok(n)
        }))
    })
    .flatten()
}

/// Provoca uma falha, para os testes.
pub fn provocar(qual: u64) -> Result<u64, basculante_comum::estado::Erro> {
    #[inline(never)]
    fn sem_fim(n: u64) -> u64 {
        let v = core::hint::black_box([n; 64]);
        if v[(n % 64) as usize] == u64::MAX { 0 } else { sem_fim(core::hint::black_box(n + 1)) + v[1] }
    }
    match qual {
        0 => panic!("falha proposital"),
        // SAFETY: não é seguro, de propósito: a falha é o que se quer.
        1 => unsafe { (0xffff_ffff_0000_0000 as *mut u64).write_volatile(1) },
        2 => _ = core::hint::black_box(sem_fim(0)),
        // Com o estado dos processos em uso.
        3 => processos::com(|_| panic!("falha proposital com o estado em uso")),
        // SAFETY: como acima.
        4 => unsafe { core::arch::asm!("ud2") },
        _ => {}
    }
    Err(basculante_comum::estado::Erro::Parametro)
}
