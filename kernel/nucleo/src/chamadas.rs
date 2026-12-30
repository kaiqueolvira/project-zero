//! Chamadas dos programas ao kernel (spec K05). Interface nossa e provisória.
//!
//! Número em RAX; argumentos em RDI, RSI, RDX, R10 e R8. Resultado em RAX; negativo é erro.

use crate::interrupcoes::Quadro;
use crate::memoria::FIM_DO_USUARIO;
use crate::processos::{self, agendar, handle, Exec, Opcoes};
use crate::arquivos::{self, falha, DeQuem, Op as OpArquivo, Pedido};
use crate::{canais, console, despejo, energia, entrada, excecoes, fichas, mapeados, memoria, rastro, rede, registro, relogio, troca};
use alloc::string::String;
use alloc::vec::Vec;
use basculante_comum::acessos::{Operacao as Op, TUDO};
use basculante_comum::avisos::filtro_certo;
use basculante_comum::arquivos::{Disposicao, ACRESCENTAR, EXCLUIR, GRAVAR_ATRIBUTOS, GRAVAR_DADOS, LER_DADOS};
use basculante_comum::entrada::Disposicao as Impressas;
use basculante_comum::estado::{Conclusao, Erro, Id, Limites, Tipo, MAXIMO_CONCLUSOES, MAXIMO_ESPERA, TEMPO_ESGOTADO};
use basculante_comum::PAGINA;
use basculante_comum::prioridade::Classe;
use basculante_comum::pulso::{de_100_ns, em_100_ns};
use basculante_comum::seguranca::PRIVILEGIO_DAR_FICHA;
use basculante_comum::regioes::{acesso_aberto, Secao, Situacao, LEITURA};

const MAXIMO_TEXTO: usize = 1024;
const MAXIMO_NOME: usize = 64;
/// Código, dado pelo Windows, de quem ainda não terminou.
const RODANDO: u64 = 259;
/// Handles que valem sempre: o processo e a thread de quem chama.
const ESTE_PROCESSO: u64 = u64::MAX;
const ESTA_THREAD: u64 = u64::MAX - 1;

pub fn tratar(q: &mut Quadro) {
    rastro::chamada(q);
    let r = loop {
        let r = if q.rax == 47 {
            // Se der certo, todos os registradores mudaram, inclusive o do resultado.
            match excecoes::continuar(q, q.rdi) {
                Ok(()) => return,
                Err(e) => Err(e),
            }
        } else if q.rax == 113 {
            // Garantia de pilha: depende de onde o programa está nela agora.
            let (pedido, atual) = (q.rdi, q.rsp);
            aqui(|x, p| x.garantir_pilha(p, atual, curto(pedido)?))
        } else {
            atender(q.rax, [q.rdi, q.rsi, q.rdx, q.r10, q.r8])
        };
        // Nenhuma chamada muda algo antes de uma cópia que ainda pode falhar. Se só faltou uma
        // página de arquivo, ela é trazida e a chamada recomeça.
        if r.is_ok_and(|v| v as i64 >= 0) || !mapeados::supriu() {
            break r;
        }
    };
    crate::drivers::atender_fechados();
    q.rax = match r {
        Ok(v) => v,
        Err(e) => e as i64 as u64,
    };
}

/// Bytes de um programa em um pedaço de `b`.
fn ler(b: &mut [u8], de: u64, n: u64) -> Result<&mut [u8], Erro> {
    let n = usize::try_from(n).ok().filter(|n| *n <= b.len()).ok_or(Erro::Parametro)?;
    let b = &mut b[..n];
    processos::com(|x| {
        let (_, p) = x.quem();
        x.copiar_do_usuario(p, de, b)
    })?;
    Ok(b)
}

pub fn nome(de: u64, n: u64) -> Result<Option<String>, Erro> {
    if n == 0 {
        return Ok(None);
    }
    let mut b = [0; MAXIMO_NOME];
    let t = core::str::from_utf8(ler(&mut b, de, n)?).map_err(|_| Erro::Parametro)?;
    Ok(Some(t.into()))
}

/// O mesmo, na memória do kernel, para o que tem tamanho variado.
pub fn ler_bytes(de: u64, n: u64) -> Result<Vec<u8>, Erro> {
    const MAXIMO: u64 = 16 << 10;
    if n > MAXIMO {
        return Err(Erro::Parametro);
    }
    let mut b = alloc::vec![0; n as usize];
    ler(&mut b, de, n)?;
    Ok(b)
}

pub fn curto(v: u64) -> Result<u32, Erro> {
    u32::try_from(v).map_err(|_| Erro::Parametro)
}

/// Milissegundos para partes de tempo, sem encurtar a espera do processo `p`. Tudo ligado quer
/// dizer "sem limite".
pub fn limite(p: Id, ms: u64) -> Option<u64> {
    (ms != u64::MAX).then(|| if ms == 0 { 0 } else { relogio::espera_de(p, ms) })
}

/// Bloqueia a thread atual até a espera que `f` começou terminar. Quem chama não pode ter
/// memória alocada pendente na pilha: a thread pode ser encerrada aqui dentro.
pub fn esperar(f: impl FnOnce(&mut Exec, Id) -> Result<Option<u64>, Erro>) -> Result<u64, Erro> {
    let (t, r) = processos::com(|x| {
        let (t, p) = x.quem();
        (t, f(x, p))
    });
    if let Some(r) = r? {
        return Ok(r);
    }
    agendar();
    Ok(processos::com(|x| x.estado.resultado(t)))
}

/// Objeto de um handle do processo atual, conferido para a operação.
fn objeto(x: &Exec, h: u64, op: Op) -> Result<Id, Erro> {
    let (t, p) = x.quem();
    let sem_handle = match h {
        ESTE_PROCESSO => x.estado.objeto_do_processo(p),
        ESTA_THREAD => x.estado.objeto_da_thread(t),
        _ => return x.estado.para(p, handle(h)?, op),
    };
    x.estado.conferir(sem_handle.ok_or(Erro::HandleInvalido)?, TUDO, op)
}

/// Aplica `f` ao objeto de um handle.
fn com<R>(h: u64, op: Op, f: impl FnOnce(&mut Exec, Id) -> Result<R, Erro>) -> Result<R, Erro> {
    processos::com(|x| {
        let o = objeto(x, h, op)?;
        f(x, o)
    })
}

/// O mesmo, com o número da thread ou do processo que o objeto representa.
pub fn com_id<R>(h: u64, op: Op, f: impl FnOnce(&mut Exec, Id) -> Result<R, Erro>) -> Result<R, Erro> {
    com(h, op, |x, o| match x.estado.tipo(o) {
        Some(&Tipo::Processo { id, .. } | &Tipo::Thread { id, .. }) => f(x, id),
        _ => Err(Erro::TipoErrado),
    })
}

/// Aplica `f` ao processo atual.
pub fn aqui<R>(f: impl FnOnce(&mut Exec, Id) -> Result<R, Erro>) -> Result<R, Erro> {
    processos::com(|x| {
        let (_, p) = x.quem();
        f(x, p)
    })
}

/// Handle e, no bit 32, se o objeto já existia.
fn novo((h, existia): (u32, bool)) -> u64 {
    u64::from(h) | u64::from(existia) << 32
}

/// `opcoes`, bit 8: o handle pode ser herdado.
/// `guarda` aponta para o descritor de segurança, ou é zero.
fn criar(nome: Option<String>, tipo: Tipo, opcoes: u64, guarda: u64) -> Result<u64, Erro> {
    let d = fichas::ler_descritor(guarda)?;
    let acesso = tipo.mapa().tudo;
    aqui(|x, p| x.estado.criar_guardado(p, nome, tipo, acesso, opcoes & 0x100 != 0, d.as_ref()).map(novo))
}

/// Uma thread que se suspendeu ou se encerrou só segue quando puder.
fn talvez_parar(r: Result<u64, Erro>) -> Result<u64, Erro> {
    processos::seguir_se_pode();
    r
}

fn classe(n: u64) -> Result<Classe, Erro> {
    Classe::TODAS.into_iter().find(|c| *c as u64 == n).ok_or(Erro::Parametro)
}

/// Limites de job que cabem em um número só.
fn limites_simples(b: u64) -> Limites {
    let bit = |n: u32| b & 1 << n != 0;
    Limites {
        ativos: bit(32).then_some(b as u32),
        matar_ao_fechar: bit(33),
        pode_sair: bit(34),
        sempre_sai: bit(35),
        avisar_no_fim: bit(40),
        ..Limites::default()
    }
}

/// Portas de conclusão: criar (0) com o máximo de threads trabalhando; pôr um aviso (1): chave,
/// bytes com o erro na metade alta, e endereço; tirar avisos (2): onde gravar, quantos e limite.
fn conclusoes([a, b, c, d, e]: [u64; 5]) -> Result<u64, Erro> {
    /// Números por aviso: chave, bytes, erro e endereço.
    const NUMEROS: usize = 4;
    match a {
        0 => criar(None, Tipo::porta_de_conclusao(curto(b)?), 0, 0),
        1 => aqui(|x, p| {
            let porta = x.estado.para_porta(p, handle(b)?)?;
            let aviso = Conclusao { chave: c, bytes: d as u32, erro: (d >> 32) as u32, onde: e };
            x.estado.postar(porta, aviso).map(|_| 0)
        }),
        2 => {
            let quantas = usize::try_from(d).unwrap_or(usize::MAX).min(MAXIMO_CONCLUSOES);
            let r = esperar(|x, p| {
                let porta = x.estado.para_porta(p, handle(b)?)?;
                x.estado.esperar_conclusoes(porta, quantas, limite(p, e))
            })?;
            match r {
                TEMPO_ESGOTADO => return Ok(0),
                0 => {}
                _ => return Err(Erro::Terminou),
            }
            aqui(|x, p| {
                let t = x.quem().0;
                let v = x.estado.pegar_conclusoes(t);
                for (i, a) in v.iter().enumerate() {
                    let n = [a.chave, a.bytes.into(), a.erro.into(), a.onde];
                    for (k, n) in n.into_iter().enumerate() {
                        let onde = c.checked_add(((i * NUMEROS + k) * 8) as u64).ok_or(Erro::MemoriaInvalida)?;
                        x.copiar_ao_usuario(p, onde, &n.to_le_bytes())?;
                    }
                }
                Ok(v.len() as u64)
            })
        }
        _ => Err(Erro::Parametro),
    }
}

/// O que cabe só em mais de um número: mudar os limites do job (0), ler (1) e ligar a porta (2).
fn job_por_inteiro(a: u64, b: u64, c: u64, d: u64) -> Result<u64, Erro> {
    match a {
        // Marcas da chamada 42, mais 36 a 39 para memória do processo e do job, em bytes, e tempo
        // do processo e do job, em 100 ns, nesta ordem; 40 só avisa no fim do tempo do job.
        0 => {
            let mut v = [0u8; 40];
            ler(&mut v, c, 40)?;
            let n: [u64; 5] = core::array::from_fn(|i| u64::from_le_bytes(v[i * 8..][..8].try_into().expect("oito bytes")));
            let se = |i: usize| (n[0] & 1 << (35 + i) != 0).then_some(n[i]);
            com(b, Op::MudarLimites, |x, j| {
                let l = Limites {
                    memoria_do_processo: se(1).map(|v| v / PAGINA),
                    memoria_do_job: se(2).map(|v| v / PAGINA),
                    tempo_do_processo: se(3).map(de_100_ns),
                    tempo_do_job: se(4).map(de_100_ns),
                    ..limites_simples(n[0])
                };
                x.estado.mudar_limites(j, l).map(|_| 0)
            })
        }
        // Processos, ativos, encerrados por limite, tempo gasto em 100 ns, e os maiores usos de
        // memória de um processo e do job, em bytes.
        1 => {
            let n = com(b, Op::ConsultarJob, |x, j| {
                let j = x.estado.job(j)?;
                let [p, t] = j.picos;
                Ok([j.total.into(), j.ativos.into(), j.terminados.into(), em_100_ns(j.tempo), p * PAGINA, t * PAGINA])
            })?;
            aqui(|x, p| {
                n.iter().enumerate().try_for_each(|(i, v)| {
                    let onde = c.checked_add(i as u64 * 8).ok_or(Erro::MemoriaInvalida)?;
                    x.copiar_ao_usuario(p, onde, &v.to_le_bytes())
                })?;
                Ok(0)
            })
        }
        2 => com(b, Op::MudarLimites, |x, j| {
            let p = x.quem().1;
            let porta = x.estado.para_porta(p, handle(c)?)?;
            x.estado.ligar_porta(j, porta, d).map(|_| 0)
        }),
        _ => Err(Erro::Parametro),
    }
}

fn atender(numero: u64, [a, b, c, d, e]: [u64; 5]) -> Result<u64, Erro> {
    match numero {
        // Encerrar o processo atual.
        0 => {
            aqui(|x, p| {
                x.estado.encerrar_processo(p, a as u32);
                Ok(0)
            })?;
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
        // Dormir. Zero só dá a vez; "sem limite" não faz sentido sem objeto.
        3 => {
            match limite(processos::com(|x| x.quem().1), a).ok_or(Erro::Parametro)? {
                0 => agendar(),
                l => {
                    esperar(|x, _| x.estado.esperar(Vec::new(), false, Some(l)))?;
                }
            }
            Ok(0)
        }
        // Ler uma tecla.
        4 => {
            let r = esperar(|x, p| x.estado.esperar([x.sinal_teclas].into(), false, limite(p, a)))?;
            if r == TEMPO_ESGOTADO {
                return Err(Erro::NaoTerminou);
            }
            // O semáforo garantiu uma tecla para esta thread.
            let t = processos::com(|x| x.teclas.pop_front()).expect("tecla contada");
            Ok(t.numero())
        }
        // Ler um toque: x, y, dedo e fase.
        48 => {
            let r = esperar(|x, p| x.estado.esperar([x.sinal_toques].into(), false, limite(p, a)))?;
            if r == TEMPO_ESGOTADO {
                return Err(Erro::NaoTerminou);
            }
            // O semáforo garantiu um toque para esta thread.
            let t = processos::com(|x| x.toques.tirar()).expect("toque contado");
            Ok(t.numero())
        }
        // Criar evento, mutex e semáforo.
        5 => criar(nome(a, b)?, Tipo::Evento { sinal: c & 2 != 0, manual: c & 1 != 0 }, c, e),
        6 => {
            let dono = (c & 1 != 0).then(|| processos::com(|x| x.quem().0));
            criar(nome(a, b)?, Tipo::Mutex { dono, vezes: dono.is_some().into(), abandonado: false }, c, e)
        }
        7 => criar(nome(a, b)?, Tipo::Semaforo { atual: curto(c)?, maximo: curto(d)? }, 0, e),
        // Evento: 0 desliga, 1 liga, 2 pulsa.
        8 => match b {
            0 => com(a, Op::LimparEvento, |x, o| x.estado.mudar_evento(o, false)),
            1 => com(a, Op::MudarEvento, |x, o| x.estado.mudar_evento(o, true)),
            2 => com(a, Op::PulsarEvento, |x, o| x.estado.pulsar_evento(o)),
            _ => Err(Erro::Parametro),
        }
        .map(|_| 0),
        9 => com(a, Op::SoltarMutex, |x, o| {
            let (t, _) = x.quem();
            x.estado.soltar_mutex(t, o).map(|_| 0)
        }),
        10 => {
            let n = curto(b).ok().filter(|n| *n > 0).ok_or(Erro::Parametro)?;
            com(a, Op::SoltarSemaforo, |x, o| x.estado.soltar_semaforo(o, n)).map(u64::from)
        }
        // Esperar por objetos: lista de handles de 8 bytes, quantos, todos, limite.
        11 => {
            if b == 0 || b > MAXIMO_ESPERA as u64 {
                return Err(Erro::Parametro);
            }
            let mut buf = [0; MAXIMO_ESPERA * 8];
            let bytes = ler(&mut buf, a, b * 8)?;
            esperar(|x, p| {
                let lista = bytes.as_chunks::<8>().0.iter();
                let objetos = lista
                    .map(|h| objeto(x, u64::from_le_bytes(*h), Op::Esperar))
                    .collect::<Result<Vec<_>, _>>()?;
                x.estado.esperar(objetos, c != 0, limite(p, d))
            })
        }
        12 => aqui(|x, p| {
            // Fechar os que valem sempre não faz nada.
            if a < ESTA_THREAD {
                let h = handle(a)?;
                let o = x.estado.handle(p, h)?.objeto;
                x.estado.fechar(p, h)?;
                // Outro processo pode continuar com o arquivo, mas não com o que este travou nele.
                if let Some(&Tipo::Arquivo { aberto, .. }) = x.estado.tipo(o) {
                    if !x.estado.tem_handle(p, o) {
                        x.mandar(arquivos::Op::Largou(p), aberto);
                    }
                }
                x.recolher_secoes();
            }
            Ok(0)
        }),
        // Criar thread: entrada, argumento, tamanho da pilha, 1 para nascer suspensa.
        13 => {
            // Endereço fora da faixa faria o retorno ao programa falhar dentro do kernel.
            if a >= FIM_DO_USUARIO {
                return Err(Erro::Parametro);
            }
            aqui(|x, p| {
                let t = x.criar_thread(p, a, b, c, d & 1 != 0)?;
                x.estado.abrir_thread(p, t).map(u64::from).inspect_err(|_| x.estado.encerrar_thread(t, 0))
            })
        }
        // Criar processo a partir de um módulo. Opções: 1 suspenso, 2 sair do job, 4 herdar
        // handles; a classe, se houver, no segundo byte. Devolve os handles dele e da thread.
        14 => {
            let mut n = [0; 16];
            ler(&mut n, a, b)?;
            let o = Opcoes {
                suspenso: d & 1 != 0,
                sair_do_job: d & 2 != 0,
                herdar_handles: d & 4 != 0,
                classe: if d >> 8 == 0 { None } else { Some(classe(d >> 8)?) },
                ficha: None,
            };
            aqui(|x, p| {
                // Uma ficha no lugar da do pai: outra que ele possa dar ou uma versão mais fraca da dele.
                let ficha = if e == 0 { None } else { Some(x.estado.para_ficha(p, handle(e)?, fichas::DAR | fichas::CONSULTAR)?) };
                if let Some(f) = ficha {
                    x.estado.pode_usar(p, f, PRIVILEGIO_DAR_FICHA)?;
                }
                let o = Opcoes { ficha, ..o };
                let (_, h, t) = x.criar_processo(&n, c, Some(p), o)?;
                Ok(u64::from(h) | u64::from(t) << 32)
            })
        }
        // Código de saída de processo ou thread.
        15 => {
            let codigo = |x: &mut Exec, o| match x.estado.tipo(o) {
                Some(Tipo::Processo { codigo, .. } | Tipo::Thread { codigo, .. }) => {
                    Ok(codigo.map_or(RODANDO, u64::from))
                }
                _ => Err(Erro::TipoErrado),
            };
            match com(a, Op::CodigoProcesso, codigo) {
                Err(Erro::TipoErrado) => com(a, Op::CodigoThread, codigo),
                r => r,
            }
        }
        16 => talvez_parar(com_id(a, Op::EncerrarProcesso, |x, id| {
            if !x.estado.vivo(id) {
                return Err(Erro::Terminou);
            }
            x.estado.encerrar_processo(id, b as u32);
            Ok(0)
        })),
        // Encerrar a thread atual.
        17 => {
            processos::com(|x| {
                let (t, _) = x.quem();
                x.estado.encerrar_thread(t, a as u32);
            });
            agendar();
            unreachable!("a thread encerrada voltou a rodar")
        }
        // Encerrar outra thread.
        18 => talvez_parar(com_id(a, Op::EncerrarThread, |x, id| {
            x.estado.encerrar_thread(id, b as u32);
            Ok(0)
        })),
        // Memória: endereço (zero deixa escolher), tamanho, tipo e proteção.
        19 => aqui(|x, p| x.alocar(p, (a != 0).then_some(a), b, curto(c)?, curto(d)?)),
        // Milissegundos desde o início.
        20 => Ok(processos::com(|x| x.estado.agora()) * 1000 / relogio::PULSOS_POR_SEGUNDO),
        // Processo e thread atuais.
        21 => {
            let (t, p) = processos::com(|x| x.quem());
            Ok(u64::from(p) << 32 | u64::from(t))
        }
        // Ponteiro: x, y, botões e soma da roda.
        22 => Ok(processos::com(|x| {
            let p = &x.ponteiro;
            u64::from(p.x) | u64::from(p.y) << 16 | u64::from(p.botoes) << 32 | u64::from(p.roda as u16) << 48
        })),
        // Números do sistema, para os testes.
        23 => Ok(match a {
            0 => memoria::com(|g| g.livres()),
            1 => processos::com(|x| x.paginas.limite - x.paginas.efetivadas.min(x.paginas.limite)),
            2 => processos::com(|x| x.paginas.saidas),
            3 => processos::com(|x| x.paginas.entradas),
            4 => troca::livres(),
            5 => processos::com(|x| x.estado.processadores()) as u64,
            6 => crate::interrupcoes::indice() as u64,
            // Pedidos de arquivo em andamento; arquivos abertos, leituras e gravações no disco e
            // blocos no cache; bytes que o kernel tem alocados.
            7 => processos::com(|x| x.arquivos.as_ref().map_or(0, |f| f.total() as u64)),
            8..=11 => processos::com(|x| x.arquivos.as_ref().map_or(0, |f| f.contas[a as usize - 8])),
            12 => crate::monte::em_uso(),
            13 => processos::com(|x| x.estado.processos_vivos()) as u64,
            // Chaves e transações abertas.
            14 => processos::com(|x| x.registro.abertas()) as u64,
            // Volumes que existem, um bit por letra.
            15 => processos::com(|x| x.arquivos.as_ref().map_or(0, |f| f.letras.into())),
            // Soquetes que algum programa ainda usa.
            16 => processos::com(|x| x.rede.r.em_uso()) as u64,
            17 => crate::disco::mais_juntos() as u64,
            _ => return Err(Erro::Parametro),
        }),
        24 => aqui(|x, p| x.liberar(p, a, b, curto(c)?).map(|_| 0)),
        25 => aqui(|x, p| x.proteger(p, a, b, curto(c)?).map(u64::from)),
        // Consultar memória: grava sete números em `b`.
        26 => aqui(|x, p| {
            let c = x.espacos[&p].regioes.consultar(a).map_err(crate::espaco::erro)?;
            let situacao = match c.situacao {
                Situacao::Livre => 0x1_0000,
                Situacao::Reservada => 0x2000,
                Situacao::Efetivada => 0x1000,
            };
            let tipo = match c.situacao {
                Situacao::Livre => 0,
                _ if c.imagem => 0x100_0000,
                _ if c.visao.is_some() => 0x4_0000,
                _ => 0x2_0000,
            };
            let v = [c.inicio, c.reserva, c.protecao_reserva.into(), c.tamanho, situacao, c.protecao.into(), tipo];
            let mut bytes = [0; 56];
            v.iter().zip(bytes.chunks_mut(8)).for_each(|(v, b)| b.copy_from_slice(&v.to_le_bytes()));
            x.copiar_ao_usuario(p, b, &bytes).map(|_| 0)
        }),
        // Seção: nome, tamanho e proteção.
        27 => {
            let n = nome(a, b)?;
            let g = fichas::ler_descritor(e)?;
            aqui(|x, p| x.criar_secao(p, n, c, curto(d)?, g.as_ref()).map(novo))
        }
        // Abrir pelo nome: nome, espécie e acesso.
        28 => {
            let n = nome(a, b)?.ok_or(Erro::Parametro)?;
            let mut acesso = curto(d)?;
            let especie = match c {
                0 => Tipo::Evento { sinal: false, manual: false },
                1 => Tipo::Mutex { dono: None, vezes: 0, abandonado: false },
                2 => Tipo::Semaforo { atual: 0, maximo: 1 },
                3 => Tipo::Job(Default::default()),
                4 => {
                    acesso = acesso_aberto(acesso);
                    Tipo::Secao(Secao { tamanho: 0, protecao: LEITURA, dados: 0, reserva: false, cache: 0, imagem: None })
                }
                _ => return Err(Erro::Parametro),
            };
            aqui(|x, p| x.estado.abrir_nome(p, &n, &especie, acesso, e & 1 != 0).map(u64::from))
        }
        // Pôr uma seção na memória: seção, acesso, posição, tamanho e endereço.
        29 => {
            let h = handle(a)?;
            aqui(|x, p| x.mapear(p, h, curto(b)?, c, d, (e != 0).then_some(e)))
        }
        // Seção de um arquivo: arquivo, nome (o tamanho dele nos 32 bits altos da proteção),
        // tamanho da seção, proteção e descritor.
        116 => {
            let nome = nome(b, d >> 32)?;
            let guarda = fichas::ler_descritor(e)?;
            let (objeto, aberto, _) = aqui(|x, p| x.arquivo(p, handle(a)?, 0))?;
            let op = mapeados::Op::Criar { nome, tamanho: c, protecao: d as u32, guarda };
            arquivos::pedir(Pedido { objeto, aberto, ..Pedido::novo(OpArquivo::Mapa(op)) })
        }
        // Levar ao arquivo o que foi mudado em uma visão: endereço e tamanho; zero vai até o fim.
        117 => match aqui(|x, p| x.mudado_na_visao(p, a, b))? {
            Some((objeto, op)) => arquivos::pedir(Pedido { objeto, ..Pedido::novo(OpArquivo::Mapa(op)) }),
            None => Ok(0),
        },
        30 => aqui(|x, p| x.desmapear(p, a).map(|_| 0)),
        // Duplicar: processo e handle de origem, processo de destino, acesso (todo ligado mantém)
        // e 1 para poder ser herdado.
        31 => {
            let de = com_id(a, Op::CodigoProcesso, |_, id| Ok(id))?;
            let para = com_id(c, Op::CodigoProcesso, |_, id| Ok(id))?;
            processos::com(|x| {
                let acesso = (d != u64::MAX).then_some(d as u32);
                let herda = e & 1 != 0;
                let r = match b {
                    ESTE_PROCESSO | ESTA_THREAD => {
                        let o = objeto(x, b, Op::Esperar)?;
                        x.estado.abrir(para, o, acesso.unwrap_or(TUDO), herda)
                    }
                    _ => x.estado.duplicar(de, handle(b)?, para, acesso, herda),
                };
                r.map(u64::from)
            })
        }
        // Marcas do handle: quais mudar e o valor; 1 herdado, 2 protegido.
        32 => aqui(|x, p| {
            let m = |bit| (b & bit != 0).then_some(c & bit != 0);
            x.estado.marcar_handle(p, handle(a)?, m(1), m(2)).map(|_| 0)
        }),
        33 => aqui(|x, p| {
            let h = x.estado.handle(p, handle(a)?)?;
            Ok(u64::from(h.herda) | u64::from(h.protegido) << 1)
        }),
        // Sinalizar um objeto e esperar outro.
        34 => esperar(|x, p| {
            // Ordem medida no Windows: os dois existem, o segundo pode ser esperado, e só então o
            // primeiro é conferido.
            x.estado.handle(p, handle(a)?)?;
            let o = objeto(x, b, Op::Esperar)?;
            let s = x.estado.para_sinalizar(p, handle(a)?)?;
            x.estado.sinalizar_e_esperar(s, o, limite(p, c))
        }),
        35 => talvez_parar(com_id(a, Op::Suspender, |x, id| x.estado.suspender(id).map(u64::from))),
        36 => com_id(a, Op::Retomar, |x, id| x.estado.retomar(id).map(u64::from)),
        37 => propriedade(a, b),
        38 => mudar_propriedade(a, b, c),
        // Jobs.
        39 => criar(nome(a, b)?, Tipo::Job(Default::default()), c, e),
        40 => aqui(|x, _| {
            let j = objeto(x, a, Op::AssociarJob)?;
            let o = objeto(x, b, Op::AssociarProcesso)?;
            let Some(&Tipo::Processo { id, .. }) = x.estado.tipo(o) else { return Err(Erro::TipoErrado) };
            x.estado.associar(j, id).map(|_| 0)
        }),
        41 => talvez_parar(com(a, Op::TerminarJob, |x, j| x.estado.terminar_job(j, b as u32).map(|_| 0))),
        // Limites: máximo de processos no número baixo; bit 32 liga esse limite, 33 encerra tudo
        // ao fechar, 34 deixa sair, 35 deixa os filhos sempre de fora.
        42 => com(a, Op::MudarLimites, |x, j| {
            x.estado.mudar_limites(j, limites_simples(b)).map(|_| 0)
        }),
        // Processos encerrados pelo job, ativos (bit 16) e quantos já passaram (bit 32).
        43 => com(a, Op::ConsultarJob, |x, j| {
            x.estado.job(j).map(|j| u64::from(j.total) << 32 | u64::from(j.ativos) << 16 | u64::from(j.terminados))
        }),
        // Se o processo está no job, ou em algum quando `b` é zero.
        44 => processos::com(|x| {
            let o = objeto(x, a, Op::ProcessoNoJob)?;
            let j = if b == 0 { None } else { Some(objeto(x, b, Op::JobTemProcesso)?) };
            let Some(&Tipo::Processo { id, .. }) = x.estado.tipo(o) else { return Err(Erro::TipoErrado) };
            Ok(x.estado.no_job(id, j).into())
        }),
        // Números dos processos do job, 8 bytes cada: job, onde gravar, quantos cabem.
        45 => {
            let lista = com(a, Op::ConsultarJob, |x, j| Ok(x.estado.processos_do_job(j)))?;
            aqui(|x, p| {
                for (i, id) in lista.iter().enumerate().take(c as usize) {
                    let onde = b.checked_add(i as u64 * 8).ok_or(Erro::MemoriaInvalida)?;
                    x.copiar_ao_usuario(p, onde, &u64::from(*id).to_le_bytes())?;
                }
                Ok(lista.len() as u64)
            })
        }
        // Quem recebe as falhas deste programa; zero desliga.
        46 => aqui(|x, p| {
            if a >= FIM_DO_USUARIO {
                return Err(Erro::Parametro);
            }
            x.espacos.get_mut(&p).ok_or(Erro::NaoEncontrado)?.tratador = a;
            Ok(0)
        }),
        49..=56 | 130..=134 => arquivo(numero, [a, b, c, d, e]),
        57..=69 => fichas::atender(numero, [a, b, c, d, e]),
        70..=77 => canais::atender(numero, [a, b, c, d, e]),
        78..=90 => registro::atender(numero, [a, b, c, d, e]),
        97..=105 => rede::atender_chamada(numero, [a, b, c, d, e]),
        // Páginas gravadas do trecho `a`, de `b` bytes: até `d` endereços em `c`. `e` diz se as
        // devolvidas deixam de contar. Devolve quantas são.
        114 => aqui(|x, p| {
            if e > 1 {
                return Err(Erro::Parametro);
            }
            let v = x.gravadas(p, a, b, d, false)?;
            let bytes: Vec<u8> = v.iter().flat_map(|e| e.to_le_bytes()).collect();
            // O destino pode estar no próprio trecho: a lista já está pronta e só depois esquece.
            x.copiar_ao_usuario(p, c, &bytes)?;
            if e == 1 {
                x.gravadas(p, a, b, d, true)?;
            }
            Ok(v.len() as u64)
        }),
        115 => aqui(|x, p| x.esquecer_gravadas(p, a, b).map(|_| 0)),
        // Pedir um pulso de até tantos milissegundos, desistir dele e ler o atual, em 100 ns.
        110 => aqui(|_, p| relogio::pedir(p, curto(a)?)),
        111 => aqui(|_, p| relogio::desistir(p, curto(a)?)),
        112 => Ok(basculante_comum::pulso::em_100_ns(relogio::pulso_atual())),
        95 | 96 => energia::atender_chamada(numero, a),
        // Sessões: nova (0), a do processo de número `b` (1) e encerrar a `b` (2).
        106 => {
            let r = aqui(|x, p| match a {
                0 => x.estado.nova_sessao(p).map(u64::from),
                1 => {
                    let id = curto(b)?;
                    x.estado.objeto_do_processo(id).ok_or(Erro::Parametro)?;
                    Ok(x.estado.sessao(id).into())
                }
                2 => {
                    let s = u16::try_from(b).map_err(|_| Erro::Parametro)?;
                    x.estado.encerrar_sessao(p, s, curto(c)?).map(|n| n as u64)
                }
                _ => Err(Erro::Parametro),
            });
            talvez_parar(r)
        }
        // Oito bytes sorteados.
        107 => {
            let v = crate::cpu::sortear().to_le_bytes();
            aqui(|x, p| x.copiar_ao_usuario(p, a, &v).map(|_| 0))
        }
        91..=93 => rastro::atender(numero, [a, b, c, d, e]),
        // Falha proposital do kernel; só existe com a opção de teste.
        94 if processos::com(|x| x.teste) => despejo::provocar(a),
        // Criar temporizador: nome, opções (1 manual) e descritor.
        120 => criar(nome(a, b)?, Tipo::temporizador(c & 1 != 0), c, e),
        // Armar: quando, em unidades de 100 ns (negativo é a partir de agora; os outros são uma
        // hora do relógio), e período em milissegundos.
        121 => {
            // Período ruim é recusado antes do handle, como no Windows.
            let periodo = curto(c).ok().filter(|p| *p <= i32::MAX as u32).ok_or(Erro::Parametro)?;
            com(a, Op::ArmarTemporizador, |x, o| {
                let quando = b as i64;
                let atraso = if quando < 0 {
                    // O pulso atual já começou; sem somar o que passou dele, venceria antes.
                    quando.unsigned_abs().saturating_add(relogio::passou_do_pulso())
                } else {
                    b.saturating_sub(relogio::desde_1601(x.estado.agora()))
                };
                x.estado.armar(o, atraso, periodo).map(|_| 0)
            })
        }
        122 => com(a, Op::CancelarTemporizador, |x, o| x.estado.cancelar_temporizador(o).map(|_| 0)),
        // Abrir temporizador: nome, acesso e 1 para poder ser herdado.
        123 => {
            let n = nome(a, b)?.ok_or(Erro::Parametro)?;
            let acesso = curto(c)?;
            aqui(|x, p| x.estado.abrir_nome(p, &n, &Tipo::temporizador(false), acesso, d & 1 != 0).map(u64::from))
        }
        // Hora do relógio, em unidades de 100 ns desde 1601.
        124 => Ok(processos::com(|x| relogio::desde_1601(x.estado.agora()))),
        // Disposição do teclado: 0 americana, 1 brasileira. Devolve a anterior.
        125 => {
            let nova = match a {
                0 => Impressas::Americana,
                1 => Impressas::Brasileira,
                _ => return Err(Erro::Parametro),
            };
            entrada::mudar_disposicao(nova).map(|d| d as u64).ok_or(Erro::NaoSuportado)
        }
        126 => conclusoes([a, b, c, d, e]),
        127 => job_por_inteiro(a, b, c, d),
        // Bloco de variáveis da thread, que o registrador GS alcança: ler (0) e mudar (1).
        128 => aqui(|x, _| match a {
            0 => Ok(x.bloco()),
            1 if b < FIM_DO_USUARIO => {
                x.mudar_bloco(b);
                Ok(0)
            }
            _ => Err(Erro::Parametro),
        }),
        // Travas do teclado: 1 rolagem, 2 numérica, 4 maiúsculas.
        129 => Ok(entrada::travas().bits().into()),
        140..=146 => crate::maquinas::atender(numero, [a, b, c, d, e]),
        147..=149 => crate::drivers::atender(numero, [a, b, c, d, e]),
        _ => Err(Erro::ChamadaInvalida),
    }
}

pub fn caminho(de: u64, n: u64) -> Result<String, Erro> {
    let mut b = [0; MAXIMO_TEXTO];
    let t = core::str::from_utf8(ler(&mut b, de, n)?).map_err(|_| Erro::Parametro)?;
    Ok(t.into())
}

/// Chamadas de arquivos (spec K06). Falhas do volume vêm como -(1000 + código do Windows).
fn arquivo(numero: u64, [a, b, c, d, e]: [u64; 5]) -> Result<u64, Erro> {
    let aqui = |h: u64, acesso: u32| aqui(|x, p| x.arquivo(p, handle(h)?, acesso));
    match numero {
        // Abrir: caminho, tamanho, acesso e compartilhamento, disposição e opções, 1 para herdar.
        // No último vai junto o endereço das permissões do arquivo novo, que é par, ou zero.
        49 => {
            let Some(disposicao) = Disposicao::de((d >> 32) as u32) else { return Ok(falha(87)) };
            arquivos::pedir(Pedido::novo(OpArquivo::Abrir {
                caminho: caminho(a, b)?,
                acesso: c as u32,
                compartilha: (c >> 32) as u32,
                disposicao,
                opcoes: d as u32,
                herda: e & 1 != 0,
                de: DeQuem::agora(fichas::ler_descritor(e & !1)?),
            }))
        }
        // Ler e gravar: arquivo, memória, quantos bytes, posição, estrutura do pedido sem espera.
        50 | 51 => {
            let (op, acesso) = if numero == 50 { (OpArquivo::Ler, LER_DADOS) } else { (OpArquivo::Gravar, GRAVAR_DADOS | ACRESCENTAR) };
            let (objeto, aberto, assincrono) = aqui(a, acesso)?;
            let n = curto(c)?.into();
            let p = Pedido { objeto, aberto, onde: b, n, pos: d, sobreposto: e, ..Pedido::novo(op) };
            match (assincrono, e) {
                (true, 0) => Ok(falha(87)),
                (true, _) => arquivos::pedir_sem_esperar(p),
                (false, 0) if !arquivos::posicao_certa(d) => Ok(falha(87)),
                (false, _) => arquivos::pedir(p),
            }
        }
        // Cancelar: arquivo, um pedido ou zero para todos, 1 para só os desta thread.
        52 => {
            let (objeto, ..) = aqui(a, 0)?;
            let n = processos::com(|x| {
                let (t, p) = x.quem();
                x.cancelar_do_arquivo(p, objeto, b, (c != 0).then_some(t))
            });
            // Pedir só pela própria thread não falha quando não há nada.
            Ok(if n == 0 && c == 0 { falha(arquivos::NADA_A_CANCELAR) } else { 0 })
        }
        // Cancelar a leitura ou gravação pela qual uma thread espera.
        53 => {
            let n = com_id(a, Op::EncerrarThread, |x, t| Ok(x.cancelar_espera(t)))?;
            Ok(if n == 0 { falha(arquivos::NADA_A_CANCELAR) } else { 0 })
        }
        // Coisas de um arquivo aberto; os números estão em `arquivos::atender`.
        54 => {
            let acesso = match b {
                1 => GRAVAR_DADOS,
                2 => GRAVAR_DADOS | ACRESCENTAR,
                3 => EXCLUIR,
                0 | 4..=6 => 0,
                _ => return Err(Erro::Parametro),
            };
            if b == 5 && c > i64::MAX as u64 {
                return Ok(falha(131));
            }
            let (objeto, aberto, _) = aqui(a, acesso)?;
            arquivos::pedir(Pedido { objeto, aberto, ..Pedido::novo(OpArquivo::NoAberto { qual: b, valor: c }) })
        }
        // Coisas de um caminho: qual, texto, tamanho, valor e onde gravar a lista. Ao mover, o texto
        // tem os dois caminhos, e o tamanho do primeiro vai nos 32 bits altos do valor.
        55 => {
            // O 7 prepara o disco da letra para ser retirado; 8 descreve o volume e 9 muda o rótulo,
            // que vem depois do caminho.
            if a > 9 {
                return Err(Erro::Parametro);
            }
            let mut t = caminho(b, c)?;
            let segundo = if matches!(a, 5 | 9) {
                let n = (d >> 32) as usize;
                if !t.is_char_boundary(n) {
                    return Err(Erro::Parametro);
                }
                t.split_off(n)
            } else {
                String::new()
            };
            // Ao criar uma pasta, o valor é o endereço das permissões dela, ou zero.
            let de = DeQuem::agora(if a == 2 { fichas::ler_descritor(d)? } else { None });
            let op = OpArquivo::NoCaminho { qual: a, a: t, b: segundo, valor: d & 0xffff_ffff, de };
            arquivos::pedir(Pedido { onde: e, n: if matches!(a, 6 | 8) { d } else { 0 }, ..Pedido::novo(op) })
        }
        // Travar uma parte: arquivo, 1 para não esperar e 2 para exclusiva, começo, tamanho e estrutura
        // do pedido sem espera, de onde vem então o começo.
        130 => {
            let (objeto, aberto, assincrono) = aqui(a, LER_DADOS | GRAVAR_DADOS)?;
            if b > 3 {
                return Err(Erro::Parametro);
            }
            let op = OpArquivo::Travar { exclusiva: b & 2 != 0, espera: b & 1 == 0 };
            let p = Pedido { objeto, aberto, n: d, pos: c, sobreposto: e, ..Pedido::novo(op) };
            match (assincrono, e) {
                (true, 0) => Ok(falha(87)),
                (true, _) => arquivos::pedir_sem_esperar(p),
                (false, _) => arquivos::pedir(p),
            }
        }
        // Destravar: arquivo, começo e tamanho.
        131 => {
            let (objeto, aberto, _) = aqui(a, LER_DADOS | GRAVAR_DADOS)?;
            arquivos::pedir(Pedido { objeto, aberto, pos: b, n: c, ..Pedido::novo(OpArquivo::Destravar) })
        }
        // Avisos de mudança: pasta, memória, tamanho e 1 no bit 32 para as de dentro, filtro e estrutura.
        132 => {
            let (objeto, aberto, assincrono) = aqui(a, LER_DADOS)?;
            if !filtro_certo(d as u32) {
                return Ok(falha(87));
            }
            let op = OpArquivo::Avisos { arvore: c >> 32 & 1 != 0, filtro: curto(d)? };
            let p = Pedido { objeto, aberto, onde: b, n: c & 0xffff_ffff, sobreposto: e, ..Pedido::novo(op) };
            match (assincrono, e) {
                (true, 0) => Ok(falha(87)),
                (true, _) => arquivos::pedir_sem_esperar(p),
                (false, _) => arquivos::pedir(p),
            }
        }
        // Datas de criação, acesso e gravação: arquivo e onde pôr as três; ou arquivo e as três novas.
        133 => {
            let (objeto, aberto, _) = aqui(a, 0)?;
            arquivos::pedir(Pedido { objeto, aberto, onde: b, ..Pedido::novo(OpArquivo::Datas(None)) })
        }
        134 => {
            let (objeto, aberto, _) = aqui(a, GRAVAR_ATRIBUTOS)?;
            arquivos::pedir(Pedido { objeto, aberto, ..Pedido::novo(OpArquivo::Datas(Some([b, c, d]))) })
        }
        // Levar ao disco tudo o que espera.
        _ => arquivos::pedir(Pedido::novo(OpArquivo::Descarregar)),
    }
}

/// Lê uma propriedade: 0 classe, 1 nível, 2 afinidade do processo e 3 a do sistema, 4 e 5 se o
/// aumento está desligado no processo ou na thread.
fn propriedade(h: u64, qual: u64) -> Result<u64, Erro> {
    match qual {
        0 => com(h, Op::LerClasse, |x, o| x.estado.classe(o).map(|c| c as u64)),
        // Pode ser negativo, então vai em 32 bits.
        1 => com(h, Op::LerNivel, |x, o| x.estado.nivel(o).map(|n| u64::from(n as u32))),
        2 => com_id(h, Op::LerAfinidade, |x, p| x.estado.afinidade(p).map(|a| a.0)),
        3 => com_id(h, Op::LerAfinidade, |x, p| x.estado.afinidade(p).map(|a| a.1)),
        4 => com_id(h, Op::LerAumentoProcesso, |x, p| x.estado.processo_sem_aumento(p).map(u64::from)),
        5 => com_id(h, Op::LerAumentoThread, |x, t| x.estado.sem_aumento(t).map(u64::from)),
        // Para os testes: se a thread não pode rodar agora.
        7 => com_id(h, Op::CodigoProcesso, |_, p| Ok(p.into())),
        8 => com_id(h, Op::CodigoThread, |x, t| Ok(x.estado.prioridade(t).unwrap_or(0).into())),
        6 => com_id(h, Op::CodigoThread, |x, t| Ok((!x.estado.rodavel(t)).into())),
        _ => Err(Erro::Parametro),
    }
}

/// Muda uma propriedade, com os mesmos números; 3 é a afinidade da thread e devolve a anterior.
fn mudar_propriedade(h: u64, qual: u64, v: u64) -> Result<u64, Erro> {
    match qual {
        0 => {
            let c = classe(v)?;
            aqui(|x, p| {
                let o = objeto(x, h, Op::MudarClasse)?;
                x.estado.pode_a_classe(p, c)?;
                x.estado.mudar_classe(o, c).map(|_| 0)
            })
        }
        1 => com(h, Op::MudarNivel, |x, o| x.estado.mudar_nivel(o, v as i32)).map(|_| 0),
        2 => com_id(h, Op::MudarAfinidade, |x, p| x.estado.mudar_afinidade(p, v)).map(|_| 0),
        3 => com_id(h, Op::AfinidadeThread, |x, t| x.estado.mudar_afinidade_da_thread(t, v)),
        4 => com_id(h, Op::MudarAumentoProcesso, |x, p| x.estado.mudar_aumento_do_processo(p, v != 0)).map(|_| 0),
        5 => com_id(h, Op::MudarAumentoThread, |x, t| x.estado.mudar_aumento(t, v != 0)).map(|_| 0),
        _ => Err(Erro::Parametro),
    }
}
