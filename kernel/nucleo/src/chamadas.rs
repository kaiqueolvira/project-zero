//! Chamadas dos programas ao kernel (spec K05). Interface nossa e provisória.
//!
//! Número em RAX; argumentos em RDI, RSI, RDX e R10. Resultado em RAX; negativo é erro.

use crate::interrupcoes::Quadro;
use crate::processos::{self, agendar};
use crate::{console, memoria, relogio};
use alloc::string::String;
use alloc::vec::Vec;
use basculante_comum::estado::{Erro, Id, Tipo, MAXIMO_ESPERA, TEMPO_ESGOTADO};

const MAXIMO_TEXTO: usize = 1024;
const MAXIMO_NOME: usize = 64;

pub fn tratar(q: &mut Quadro) {
    let r = atender(q.rax, [q.rdi, q.rsi, q.rdx, q.r10]);
    q.rax = match r {
        Ok(v) => v,
        Err(e) => e as i64 as u64,
    };
}

fn raiz() -> u64 {
    processos::com(|x| {
        let (_, p) = x.quem();
        x.raiz(p).expect("processo sem memória")
    })
}

/// Bytes de um programa em um pedaço de `b`.
fn ler(b: &mut [u8], de: u64, n: u64) -> Result<&mut [u8], Erro> {
    let n = usize::try_from(n).ok().filter(|n| *n <= b.len()).ok_or(Erro::Parametro)?;
    let b = &mut b[..n];
    memoria::copiar_do_usuario(raiz(), de, b).ok_or(Erro::MemoriaInvalida)?;
    Ok(b)
}

fn nome(de: u64, n: u64) -> Result<Option<String>, Erro> {
    if n == 0 {
        return Ok(None);
    }
    let mut b = [0; MAXIMO_NOME];
    let t = core::str::from_utf8(ler(&mut b, de, n)?).map_err(|_| Erro::Parametro)?;
    Ok(Some(t.into()))
}

/// Milissegundos para pulsos, sem encurtar a espera. Tudo ligado quer dizer "sem limite".
fn limite(ms: u64) -> Option<u64> {
    const MS: u64 = 1000 / relogio::PULSOS_POR_SEGUNDO;
    // O pulso atual já começou, então soma um.
    (ms != u64::MAX).then(|| if ms == 0 { 0 } else { ms.div_ceil(MS).saturating_add(1) })
}

/// Bloqueia a thread atual até a espera terminar. Quem chama não pode ter memória alocada
/// pendente na pilha: a thread pode ser encerrada aqui dentro.
fn esperar(objetos: Vec<Id>, todos: bool, limite: Option<u64>) -> Result<u64, Erro> {
    let (t, r) = processos::com(|x| {
        let (t, _) = x.quem();
        (t, x.estado.esperar(objetos, todos, limite))
    });
    if let Some(r) = r? {
        return Ok(r);
    }
    agendar();
    Ok(processos::com(|x| x.estado.resultado(t)))
}

/// Aplica `f` ao objeto de um handle do processo atual.
fn com_objeto<R>(
    h: u64,
    f: impl FnOnce(&mut processos::Exec, Id, Id) -> Result<R, Erro>,
) -> Result<R, Erro> {
    processos::com(|x| {
        let (t, p) = x.quem();
        let h = u32::try_from(h).map_err(|_| Erro::HandleInvalido)?;
        let o = x.estado.objeto(p, h)?;
        f(x, t, o)
    })
}

fn criar(nome: Option<String>, tipo: Tipo) -> Result<u64, Erro> {
    processos::com(|x| {
        let (_, p) = x.quem();
        // Bit 32: já existia.
        x.estado.criar(p, nome, tipo).map(|(h, e)| u64::from(h) | u64::from(e) << 32)
    })
}

fn atender(numero: u64, [a, b, c, d]: [u64; 4]) -> Result<u64, Erro> {
    match numero {
        // Encerrar o processo atual.
        0 => {
            processos::com(|x| {
                let (_, p) = x.quem();
                x.estado.encerrar_processo(p, a as i64);
            });
            agendar();
            unreachable!("a thread encerrada voltou a rodar")
        }
        // Escrever texto.
        1 => {
            let mut buf = [0; MAXIMO_TEXTO];
            let t = core::str::from_utf8(ler(&mut buf, a, b)?).map_err(|_| Erro::Parametro)?;
            console::escrever(format_args!("{t}"));
            Ok(b)
        }
        // Dar a vez.
        2 => {
            agendar();
            Ok(0)
        }
        // Dormir.
        3 => {
            // Zero só dá a vez; "sem limite" não faz sentido sem objeto.
            match limite(a).ok_or(Erro::Parametro)? {
                0 => agendar(),
                l => {
                    esperar(Vec::new(), false, Some(l))?;
                }
            }
            Ok(0)
        }
        // Ler uma tecla.
        4 => {
            let sinal = processos::com(|x| x.sinal_teclas);
            let r = esperar([sinal].into(), false, limite(a))?;
            if r == TEMPO_ESGOTADO {
                return Err(Erro::NaoTerminou);
            }
            // O semáforo garantiu uma tecla para esta thread.
            let t = processos::com(|x| x.teclas.pop_front()).expect("tecla contada");
            Ok(t.numero())
        }
        // Criar evento, mutex e semáforo.
        5 => criar(nome(a, b)?, Tipo::Evento { sinal: c & 2 != 0, manual: c & 1 != 0 }),
        6 => criar(nome(a, b)?, Tipo::Mutex { dono: None, vezes: 0, abandonado: false }),
        7 => {
            let n = |v| u32::try_from(v).map_err(|_| Erro::Parametro);
            criar(nome(a, b)?, Tipo::Semaforo { atual: n(c)?, maximo: n(d)? })
        }
        // Ligar ou desligar evento.
        8 => com_objeto(a, |x, _, o| x.estado.mudar_evento(o, b != 0)).map(|_| 0),
        9 => com_objeto(a, |x, t, o| x.estado.soltar_mutex(t, o)).map(|_| 0),
        10 => {
            let n = u32::try_from(b).map_err(|_| Erro::Limite)?;
            com_objeto(a, |x, _, o| x.estado.soltar_semaforo(o, n)).map(u64::from)
        }
        // Esperar por objetos.
        11 => {
            if b == 0 || b > MAXIMO_ESPERA as u64 {
                return Err(Erro::Parametro);
            }
            let mut buf = [0; MAXIMO_ESPERA * 4];
            let bytes = ler(&mut buf, a, b * 4)?;
            let objetos = processos::com(|x| {
                let (_, p) = x.quem();
                bytes
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|h| x.estado.objeto(p, u32::from_le_bytes(*h)))
                    .collect::<Result<Vec<_>, _>>()
            })?;
            esperar(objetos, c != 0, limite(d))
        }
        12 => processos::com(|x| {
            let (_, p) = x.quem();
            let h = u32::try_from(a).map_err(|_| Erro::HandleInvalido)?;
            x.estado.fechar(p, h).map(|_| 0)
        }),
        // Criar thread: entrada, argumento, topo da pilha, prioridade.
        13 => {
            // Endereço fora da faixa faria o retorno ao programa falhar dentro do kernel.
            if a >= memoria::FIM_DO_USUARIO || !(16..memoria::FIM_DO_USUARIO).contains(&c) {
                return Err(Erro::Parametro);
            }
            let prioridade = u8::try_from(d).map_err(|_| Erro::Parametro)?;
            processos::com(|x| {
                let (_, p) = x.quem();
                x.criar_thread(p, Quadro::de_usuario(a, b, c), prioridade, true).map(u64::from)
            })
        }
        // Criar processo a partir de um módulo.
        14 => {
            let mut n = [0; 16];
            ler(&mut n, a, b)?;
            processos::com(|x| {
                let (_, p) = x.quem();
                x.criar_processo(&n, c, Some(p)).map(|(_, h)| u64::from(h))
            })
        }
        // Código de saída, gravado no endereço dado.
        15 => {
            let codigo = com_objeto(a, |x, _, o| match x.estado.tipo(o) {
                Some(Tipo::Processo { codigo, .. } | Tipo::Thread { codigo, .. }) => {
                    codigo.ok_or(Erro::NaoTerminou)
                }
                _ => Err(Erro::TipoErrado),
            })?;
            memoria::copiar_ao_usuario(raiz(), b, &codigo.to_le_bytes())
                .ok_or(Erro::MemoriaInvalida)?;
            Ok(0)
        }
        // Encerrar outro processo, pelo handle.
        16 => {
            com_objeto(a, |x, _, o| match x.estado.tipo(o) {
                Some(&Tipo::Processo { id, .. }) => {
                    x.estado.encerrar_processo(id, b as i64);
                    Ok(())
                }
                _ => Err(Erro::TipoErrado),
            })?;
            // Pode ter sido o próprio.
            agendar();
            Ok(0)
        }
        // Encerrar a thread atual.
        17 => {
            processos::com(|x| {
                let (t, _) = x.quem();
                x.estado.encerrar_thread(t, a as i64);
            });
            agendar();
            unreachable!("a thread encerrada voltou a rodar")
        }
        18 => processos::com(|x| {
            let p = u8::try_from(a).map_err(|_| Erro::Parametro)?;
            x.estado.mudar_prioridade(p).map(|_| 0)
        }),
        19 => processos::com(|x| {
            let (_, p) = x.quem();
            x.alocar(p, a)
        }),
        // Milissegundos desde o início.
        20 => Ok(processos::com(|x| x.estado.agora()) * 1000 / relogio::PULSOS_POR_SEGUNDO),
        // Processo e thread atuais.
        21 => {
            let (t, p) = processos::com(|x| x.quem());
            Ok(u64::from(p) << 32 | u64::from(t))
        }
        // Ponteiro: x, y e botões.
        22 => Ok(processos::com(|x| {
            let p = &x.ponteiro;
            u64::from(p.x) | u64::from(p.y) << 16 | u64::from(p.botoes) << 32
        })),
        // Quadros livres, para os testes de vazamento.
        23 => Ok(memoria::com(|g| g.livres())),
        _ => Err(Erro::ChamadaInvalida),
    }
}
