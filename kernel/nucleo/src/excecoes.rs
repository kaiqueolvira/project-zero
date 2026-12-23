//! Falhas dos programas (spec K05): resolvidas em silêncio, entregues ao programa ou fatais.

use crate::cpu;
use crate::interrupcoes::{Quadro, CODIGO_USUARIO, DADOS_USUARIO, VETOR_PARADA};
use crate::memoria::FIM_DO_USUARIO;
use crate::processos::{self, agendar, Exec};
use basculante_comum::estado::Erro;
use basculante_comum::falhas::{self, da_excecao, Registradores};
use basculante_comum::regioes::Acesso;

/// O que o programa recebe na pilha quando tem um tratador. Ele pode mudar os registradores e
/// pedir para continuar.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registro {
    codigo: u32,
    _reservado: u32,
    /// Instrução que falhou.
    instrucao: u64,
    /// Só para falhas de acesso: 0 leitura, 1 gravação, 8 execução; e o endereço.
    acesso: u64,
    endereco: u64,
    quadro: Quadro,
}

const TAMANHO: usize = size_of::<Registro>();
/// Abaixo do ponteiro da pilha, programas podem guardar dados sem avisar.
const ZONA_LIVRE: u64 = 128;

pub fn tratar(q: &mut Quadro) {
    let vetor = q.vetor as u8;
    let endereco = if vetor == 14 { cpu::endereco_da_falha() } else { u64::MAX };
    let (sse, x87) = if matches!(vetor, 16 | 19) { cpu::erros_de_conta() } else { (0, 0) };
    let sobrou = processos::com(|x| resolver(x, q, vetor, endereco, sse, x87));
    if !sobrou {
        agendar();
        unreachable!("a thread encerrada voltou a rodar");
    }
}

/// Falso se o processo foi encerrado.
fn resolver(x: &mut Exec, q: &mut Quadro, vetor: u8, endereco: u64, sse: u32, x87: u32) -> bool {
    let (_, p) = x.quem();
    let acesso = match q.erro {
        e if vetor == 14 && e & 16 != 0 => Acesso::Executar,
        e if vetor == 14 && e & 2 != 0 => Acesso::Gravar,
        _ => Acesso::Ler,
    };
    let codigo = match vetor {
        14 => match x.tocar(p, x.pilha_atual(), endereco, acesso) {
            Ok(()) => return true,
            Err(c) => c,
        },
        VETOR_PARADA => falhas::PARADA_PEDIDA,
        _ => {
            let mut b = [0; 15];
            // Os últimos bytes podem estar em uma página que o programa não tem.
            let n = (1..=b.len()).rev().find(|n| x.copiar_do_usuario(p, q.rip, &mut b[..*n]).is_ok());
            let r = Registradores {
                gerais: [
                    q.rax, q.rcx, q.rdx, q.rbx, q.rsp, q.rbp, q.rsi, q.rdi, q.r8, q.r9, q.r10,
                    q.r11, q.r12, q.r13, q.r14, q.r15,
                ],
                rip: q.rip,
            };
            let x = core::cell::RefCell::new(&mut *x);
            let ler = |e, n: usize| {
                let mut b = [0; 8];
                x.borrow_mut().copiar_do_usuario(p, e, &mut b[..n]).ok()?;
                Some(u64::from_le_bytes(b))
            };
            da_excecao(vetor, &b[..n.unwrap_or(0)], &r, ler, sse, x87)
        }
    };
    // O aviso de parada aponta para a própria instrução, como no Windows.
    if vetor == 3 {
        q.rip -= 1;
    }
    let tratador = x.espacos.get(&p).map_or(0, |e| e.tratador);
    // Falta de memória e parada pedida não têm conversa.
    let fatal = matches!(codigo, falhas::PARADA_PEDIDA | falhas::SEM_MEMORIA);
    if fatal || tratador == 0 || entregar(x, q, tratador, codigo, acesso, endereco).is_err() {
        x.encerrar_por_falha(codigo, q.rip, if vetor == 14 { endereco } else { 0 });
        return false;
    }
    true
}

fn entregar(x: &mut Exec, q: &mut Quadro, tratador: u64, codigo: u32, acesso: Acesso, endereco: u64) -> Result<(), Erro> {
    let (_, p) = x.quem();
    let r = Registro {
        codigo,
        _reservado: 0,
        instrucao: q.rip,
        acesso: match acesso {
            Acesso::Ler => 0,
            Acesso::Gravar => 1,
            Acesso::Executar => 8,
        },
        endereco,
        quadro: *q,
    };
    let onde = q.rsp.checked_sub(ZONA_LIVRE + TAMANHO as u64).ok_or(Erro::MemoriaInvalida)? & !15;
    // SAFETY: a estrutura só tem números e não tem espaço sem uso entre eles.
    let b = unsafe { core::slice::from_raw_parts((&raw const r).cast::<u8>(), TAMANHO) };
    x.copiar_ao_usuario(p, onde, b)?;
    *q = Quadro::de_usuario(tratador, onde, onde);
    Ok(())
}

/// Volta ao ponto descrito por um registro que o programa pode ter mudado.
pub fn continuar(q: &mut Quadro, de: u64) -> Result<(), Erro> {
    let mut b = [0u8; TAMANHO];
    processos::com(|x| {
        let (_, p) = x.quem();
        x.copiar_do_usuario(p, de, &mut b)
    })?;
    // SAFETY: a estrutura só tem números, e qualquer valor serve; os perigosos são trocados abaixo.
    let novo = unsafe { b.as_ptr().cast::<Registro>().read_unaligned() }.quadro;
    if novo.rip >= FIM_DO_USUARIO {
        return Err(Erro::Parametro);
    }
    *q = Quadro {
        cs: CODIGO_USUARIO.into(),
        ss: DADOS_USUARIO.into(),
        // Só os indicadores de contas, o passo a passo e a direção; interrupções sempre ligadas.
        indicadores: novo.indicadores & 0xdd5 | 0x202,
        ..novo
    };
    Ok(())
}
