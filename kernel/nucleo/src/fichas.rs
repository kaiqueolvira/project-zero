//! Chamadas de segurança: fichas, descritores e auditoria (spec K09).

use crate::arquivos::{self, falha, DeQuem, Op as OpArquivo, Pedido};
use crate::chamadas::{aqui, com_id, curto, ler_bytes};
use crate::processos::{self, handle, Exec};
use alloc::boxed::Box;
use alloc::vec::Vec;
use basculante_comum::acessos::{Operacao as Op};
use basculante_comum::estado::{Erro, Id, Tipo};
use basculante_comum::seguranca::*;

// Direitos sobre uma ficha, com os números públicos.
pub const DAR: u32 = 1;
const COPIAR: u32 = 2;
const EMPRESTAR: u32 = 4;
pub const CONSULTAR: u32 = 8;
const MUDAR_PRIVILEGIOS: u32 = 0x20;
const MUDAR_PADROES: u32 = 0x80;

/// Descritor na memória do programa: o tamanho em 4 bytes e, depois, a forma binária pública.
pub fn ler_descritor(onde: u64) -> Result<Option<Descritor>, Erro> {
    if onde == 0 {
        return Ok(None);
    }
    let n = ler_bytes(onde, 4)?;
    let n = u32::from_le_bytes([n[0], n[1], n[2], n[3]]);
    descritor(onde + 4, n.into()).map(Some)
}

fn descritor(de: u64, n: u64) -> Result<Descritor, Erro> {
    Descritor::ler(&ler_bytes(de, n)?).ok_or(Erro::DescritorInvalido)
}

/// Entrega `b` ao programa se couber em `cabe`. Devolve o tamanho.
pub fn entregar(x: &mut Exec, p: Id, onde: u64, cabe: u64, b: &[u8]) -> Result<u64, Erro> {
    if b.len() as u64 > cabe {
        return Err(Erro::Limite);
    }
    x.copiar_ao_usuario(p, onde, b)?;
    Ok(b.len() as u64)
}

/// Põe uma ficha nova em um handle, protegida como manda a de quem a fez.
fn guardar(x: &mut Exec, p: Id, f: Ficha) -> Result<u64, Erro> {
    x.estado.criar(p, None, Tipo::Ficha(Box::new(f)), DE_FICHA.tudo, false).map(|r| r.0.into())
}

/// As permissões de um arquivo moram no volume, e só a dona dele as lê.
fn e_arquivo(h: u64) -> bool {
    aqui(|x, p| x.arquivo(p, handle(h)?, 0).map(|_| ())).is_ok()
}

pub fn atender(numero: u64, [a, b, c, d, e]: [u64; 5]) -> Result<u64, Erro> {
    match numero {
        // Fazer uma ficha do zero: só quem é o sistema.
        57 => {
            let f = Ficha::ler(&ler_bytes(a, b)?).ok_or(Erro::Parametro)?;
            aqui(|x, p| {
                x.estado.tem_privilegio(p, PRIVILEGIO_CRIAR_FICHA)?;
                guardar(x, p, f)
            })
        }
        // Abrir a ficha de um processo (ou, com `c`, a emprestada a uma thread) com o acesso `b`.
        58 => {
            let acesso = curto(b)?;
            let abrir = |x: &mut Exec, f: Option<Id>| {
                let (_, p) = x.quem();
                let f = f.ok_or(Erro::NaoEncontrado)?;
                x.estado.abrir_conferido(p, f, acesso, false).map(u64::from)
            };
            if c == 0 {
                com_id(a, Op::CodigoProcesso, |x, id| { let f = x.estado.ficha_do_processo(id); abrir(x, f) })
            } else {
                com_id(a, Op::CodigoThread, |x, id| { let f = x.estado.ficha_da_thread(id); abrir(x, f) })
            }
        }
        59 => aqui(|x, p| {
            let f = x.estado.para_ficha(p, handle(a)?, CONSULTAR)?;
            let dados = x.estado.ficha(f)?.gravar();
            entregar(x, p, b, c, &dados)
        }),
        // Cópia mais fraca: sinais, quantos só negam, quantos restritos e as identidades.
        60 => {
            let dados = ler_bytes(b, c)?;
            let n = |i: usize| dados.get(i * 4..i * 4 + 4).map(|v| u32::from_le_bytes([v[0], v[1], v[2], v[3]])).ok_or(Erro::Parametro);
            let mut i = 12;
            let mut lista = |quantos: u32| (0..quantos).map(|_| proximo(&dados, &mut i)).collect::<Option<Vec<_>>>().ok_or(Erro::Parametro);
            let (nega, restritos) = (lista(n(1)?)?, lista(n(2)?)?);
            let sinais = n(0)?;
            aqui(|x, p| {
                let f = x.estado.para_ficha(p, handle(a)?, COPIAR)?;
                let nova = x.estado.ficha(f)?.restringir(sinais, &nega, &restritos);
                guardar(x, p, nova)
            })
        }
        // Privilégios (0 liga, 1 desliga; devolve se tinha todos) e integridade (2).
        61 => aqui(|x, p| {
            let direito = if b == 2 { MUDAR_PADROES } else { MUDAR_PRIVILEGIOS };
            let f = x.estado.para_ficha(p, handle(a)?, direito)?;
            if b == 2 {
                // O privilégio que conta é o de quem pede, não o da ficha mudada.
                let nivel = curto(c)?;
                if nivel > x.estado.ficha(f)?.integridade {
                    x.estado.tem_privilegio(p, PRIVILEGIO_MUDAR_ROTULO)?;
                }
                x.estado.ficha_mut(f)?.por_integridade(nivel);
                return Ok(0);
            }
            Ok(x.estado.ficha_mut(f)?.mudar_privilegios(c, b == 0).into())
        }),
        // A thread passa a agir com uma ficha; zero volta à do processo.
        62 => aqui(|x, p| {
            let (t, _) = x.quem();
            if a == 0 {
                return x.estado.emprestar(t, None).map(|_| 0);
            }
            let f = x.estado.para_ficha(p, handle(a)?, EMPRESTAR)?;
            x.estado.pode_usar(p, f, PRIVILEGIO_REPRESENTAR)?;
            // Uma cópia, para que mudar a original depois não mude a thread.
            let copia = x.estado.ficha(f)?.clone();
            let copia = x.estado.criar_solto(Tipo::Ficha(Box::new(copia)));
            let r = x.estado.emprestar(t, Some(copia));
            x.estado.soltar(copia);
            r.map(|_| 0)
        }),
        // Decidir sem abrir nada: ficha, descritor com o tamanho antes, pedido e mapa.
        63 => {
            let g = ler_descritor(b)?.ok_or(Erro::Parametro)?;
            let m = ler_bytes(d, 16)?;
            let n = |i: usize| u32::from_le_bytes([m[i], m[i + 1], m[i + 2], m[i + 3]]);
            let m = Mapa { ler: n(0), gravar: n(4), executar: n(8), tudo: n(12) };
            aqui(|x, p| {
                let f = x.estado.para_ficha(p, handle(a)?, CONSULTAR)?;
                Ok(match x.estado.ficha(f)?.decidir(&g, curto(c)?, &m) {
                    Ok(v) => v.into(),
                    Err(r) => falha(r.codigo()),
                })
            })
        }
        // Ler e trocar partes do descritor de um objeto.
        64 if e_arquivo(a) => {
            let quais = curto(b)?;
            let (objeto, aberto) = aqui(|x, p| {
                x.estado.descritor_de(p, handle(a)?, quais, None)?;
                x.arquivo(p, handle(a)?, 0).map(|v| (v.0, v.1))
            })?;
            arquivos::pedir(Pedido { objeto, aberto, onde: c, n: d, ..Pedido::novo(OpArquivo::Permissoes { quais }) })
        }
        64 => aqui(|x, p| {
            let (h, quais) = (handle(a)?, curto(b)?);
            let dados = match x.descritor_da_chave(p, h) {
                Some(Err(e)) => return Ok(falha(e)),
                Some(Ok(d)) => x.estado.descritor_de(p, h, quais, Some(&d))?,
                None => x.estado.descritor(p, h, quais)?,
            }
            .gravar();
            entregar(x, p, c, d, &dados)
        }),
        65 if e_arquivo(a) => {
            let (quais, novo) = (curto(b)?, ler_descritor(c)?.ok_or(Erro::Parametro)?);
            // Medido: os dois sinais juntos dizem que a lista segue a herança automática.
            let automatica = ler_bytes(c + 7, 1)?[0] & 5 == 5;
            let (objeto, aberto) = aqui(|x, p| {
                x.estado.pode_trocar(p, handle(a)?, quais)?;
                x.arquivo(p, handle(a)?, 0).map(|v| (v.0, v.1))
            })?;
            let op = OpArquivo::Proteger { quais, novo, automatica, de: DeQuem::agora(None) };
            arquivos::pedir(Pedido { objeto, aberto, ..Pedido::novo(op) })
        }
        65 => {
            let novo = ler_descritor(c)?.ok_or(Erro::Parametro)?;
            aqui(|x, p| {
                let (h, quais) = (handle(a)?, curto(b)?);
                match x.descritor_da_chave(p, h) {
                    Some(Err(e)) => Ok(falha(e)),
                    Some(Ok(d)) => {
                        let d = x.estado.trocar_descritor(p, h, quais, &novo, Some(&d))?;
                        Ok(x.proteger_chave(p, h, d))
                    }
                    None => x.estado.mudar_descritor(p, h, quais, &novo).map(|_| 0),
                }
            })
        }
        // Abrir pelo número: um processo ou, com o bit 1 de `c`, uma thread.
        66 => aqui(|x, p| {
            let id = curto(a)?;
            let o = if c & 2 == 0 { x.estado.objeto_do_processo(id) } else { x.estado.objeto_da_thread(id) };
            x.estado.abrir_conferido(p, o.ok_or(Erro::Parametro)?, curto(b)?, c & 1 != 0).map(u64::from)
        }),
        // Uma tentativa anotada: processo, pedido, 1 se foi permitido e a identidade de quem pediu.
        67 => aqui(|x, p| {
            let Some(v) = x.estado.ler_aviso(p)? else { return Ok(0) };
            let mut dados = Vec::new();
            [v.processo, v.pedido, v.permitido.into()].iter().for_each(|n| dados.extend(n.to_le_bytes()));
            dados.extend(v.usuario.bytes());
            entregar(x, p, a, b, &dados)
        }),
        // Regras que os objetos com nome ganham quando ninguém diz outras.
        68 => {
            let g = ler_descritor(a)?;
            aqui(|x, p| {
                x.estado.tem_privilegio(p, PRIVILEGIO_SISTEMA)?;
                x.estado.mudar_herdadas(g.and_then(|g| g.permissoes));
                Ok(0)
            })
        }
        // Direitos de um handle.
        _ => {
            _ = e;
            processos::com(|x| { let (_, p) = x.quem(); Ok(x.estado.handle(p, handle(a)?)?.acesso.into()) })
        }
    }
}
