//! Chamadas do registro (spec K08).
//!
//! Tudo acontece na memória, com a trava dos objetos. Quem leva as mudanças ao disco é a thread
//! dona do volume (`arquivos.rs`), pouco depois ou quando um programa pede.
//!
//! As falhas voltam como nos arquivos: um número negativo com o código do Windows.

use crate::arquivos::{self, falha, Op, Pedido};
use crate::chamadas::{curto, ler_bytes};
use crate::fichas::ler_descritor;
use crate::processos::{self, com, handle, Exec};
use crate::relogio;
use alloc::vec::Vec;
use basculante_comum::acessos::Operacao;
use basculante_comum::estado::{Erro, Estado, Id, Tipo};
use basculante_comum::registro::disco::Trabalho;
use basculante_comum::registro::{Jeito, Registro, Valor, CLASSE_COMPRIDA, MAXIMO_CLASSE, MAXIMO_VALOR, NEGADO, PARAMETRO, SEM_RECURSOS};
use basculante_comum::seguranca::{Descritor, Ficha, Recusa, DE_CHAVE, LISTA_DE_AUDITORIA, O_MAXIMO, PRIVILEGIO_AUDITORIA};

// Direitos sobre uma chave, com os números públicos.
const LER_VALOR: u32 = 1;
const MUDAR_VALOR: u32 = 2;
const CRIAR_FILHA: u32 = 4;
const LISTAR: u32 = 8;
const CRIAR_ATALHO: u32 = 0x20;
const ACOMPANHAR: u32 = 0x10;
const GRAVAR: u32 = 0x2_0006;
const EXCLUIR: u32 = 0x1_0000;
// Sobre uma transação.
const USAR: u32 = 4;
const CONFIRMAR: u32 = 8;
const DESISTIR: u32 = 0x10;

const HANDLE_INVALIDO: u32 = 6;
const MEMORIA_INVALIDA: u32 = 998;
const HA_MAIS: u32 = 234;
/// Letras de um caminho; o Windows guarda o tamanho dele em 16 bits.
const MAXIMO_CAMINHO: u64 = 32767;

type R = Result<u64, u32>;

/// O registro no kernel. Até o volume ser lido não há nada nele, e quem pede espera.
pub struct NoKernel {
    r: Option<Registro>,
    pronto: Id,
    /// A dona do volume já sabe que há o que guardar.
    avisada: bool,
    /// Hora de 1601 menos a do kernel, em unidades de 100 ns.
    base: u64,
}

impl NoKernel {
    pub fn novo(estado: &mut Estado) -> Self {
        NoKernel { r: None, pronto: estado.criar_solto(Tipo::Evento { sinal: false, manual: true }), avisada: false, base: 0 }
    }

    pub fn entregar(&mut self, estado: &mut Estado, mut r: Registro) {
        r.raiz_padrao(Descritor::da_raiz());
        self.base = relogio::partida_em_1601(estado.agora());
        self.r = Some(r);
        let _ = estado.mudar_evento(self.pronto, true);
    }

    pub fn trabalho(&mut self, quer_foto: bool) -> Trabalho {
        self.avisada = false;
        self.r.as_mut().map_or(Trabalho::Nada, |r| r.trabalho(quer_foto))
    }

    pub fn devolver(&mut self, t: Trabalho) {
        if let Some(r) = &mut self.r {
            r.devolver(t);
        }
    }

    pub fn falta_guardar(&self) -> bool {
        self.r.as_ref().is_some_and(Registro::falta_guardar)
    }

    pub fn abertas(&self) -> usize {
        self.r.as_ref().map_or(0, Registro::abertas)
    }
}

/// Tempo desde que o kernel ligou, em unidades de 100 ns.
fn decorrido(estado: &Estado) -> u64 {
    basculante_comum::pulso::em_100_ns(estado.agora())
}

pub fn codigo(e: Erro) -> u32 {
    match e {
        Erro::HandleInvalido | Erro::TipoErrado => HANDLE_INVALIDO,
        Erro::AcessoNegado => NEGADO,
        Erro::MemoriaInvalida => MEMORIA_INVALIDA,
        // Não cabe mais nada no processo.
        Erro::Limite => 1816,
        Erro::FaltaPrivilegio => 1314,
        Erro::SoIdentifica => 1346,
        Erro::DescritorInvalido => 1338,
        _ => PARAMETRO,
    }
}

impl Exec {
    /// Aplica `f` ao registro, sinaliza os avisos e lembra a dona do volume do que há a guardar.
    pub fn no_registro<T: Default>(&mut self, f: impl FnOnce(&mut Registro) -> T) -> T {
        self.com_registro(|_, r| f(r))
    }

    fn com_registro<T: Default>(&mut self, f: impl FnOnce(&mut Exec, &mut Registro) -> T) -> T {
        let Some(mut r) = self.registro.r.take() else { return T::default() };
        r.agora = self.registro.base + decorrido(&self.estado);
        let v = f(self, &mut r);
        for e in r.recolher_sinais() {
            let _ = self.estado.mudar_evento(e, true);
            self.estado.soltar(e);
        }
        let falta = r.falta_guardar();
        self.registro.r = Some(r);
        if falta && !self.registro.avisada && self.arquivos.is_some() {
            self.registro.avisada = true;
            self.mandar(Op::Registro, 0);
        }
        v
    }

    /// Fecha no registro as chaves e transações cujo último handle se foi.
    pub fn recolher_chaves(&mut self) {
        let (lista, outros): (Vec<_>, Vec<_>) = self
            .estado
            .recolher_chaves()
            .into_iter()
            .partition(|t| matches!(t, Tipo::Chave { .. } | Tipo::Transacao(_)));
        for o in outros {
            match o {
                Tipo::Soquete(n) => self.fechar_soquete(n),
                Tipo::Maquina(n) => crate::maquinas::fechar(n),
                Tipo::Dispositivo(n) => crate::drivers::fechou(n),
                _ => {}
            }
        }
        if lista.is_empty() {
            return;
        }
        self.no_registro(|r| {
            for t in lista {
                // Uma transação já terminada não está mais lá.
                let _ = match t {
                    Tipo::Chave { aberta } => r.fechar(aberta),
                    Tipo::Transacao(t) => r.desistir(t),
                    _ => Ok(()),
                };
            }
        });
    }

    /// Descritor da chave de um handle; `None` se ele não é de chave.
    pub fn descritor_da_chave(&mut self, p: Id, h: u32) -> Option<Result<Descritor, u32>> {
        let o = self.estado.handle(p, h).ok()?.objeto;
        let Some(&Tipo::Chave { aberta }) = self.estado.tipo(o) else { return None };
        self.registro.r.as_ref().map(|r| r.seguranca(aberta).cloned())
    }

    pub fn proteger_chave(&mut self, p: Id, h: u32, d: Descritor) -> u64 {
        let r = self.com_registro(|x, r| {
            let a = x.chave(p, h.into(), 0);
            Some(a.and_then(|a| r.proteger(a, d)))
        });
        responder(r.unwrap_or(Err(PARAMETRO)).map(|_| 0))
    }

    /// Número da abertura, se o handle tem estes direitos.
    fn chave(&self, p: Id, h: u64, direitos: u32) -> Result<u32, u32> {
        let h = self.estado.handle(p, handle(h).map_err(codigo)?).map_err(codigo)?;
        let Some(&Tipo::Chave { aberta }) = self.estado.tipo(h.objeto) else { return Err(HANDLE_INVALIDO) };
        if h.acesso & direitos == direitos { Ok(aberta) } else { Err(NEGADO) }
    }

    fn transacao(&self, p: Id, h: u64, direitos: u32) -> Result<u32, u32> {
        let h = self.estado.handle(p, handle(h).map_err(codigo)?).map_err(codigo)?;
        let Some(&Tipo::Transacao(t)) = self.estado.tipo(h.objeto) else { return Err(HANDLE_INVALIDO) };
        if h.acesso & direitos == direitos { Ok(t) } else { Err(NEGADO) }
    }
}

fn responder(r: R) -> u64 {
    r.unwrap_or_else(falha)
}

/// Faz `f` com o registro, em nome do processo atual.
fn fazer(f: impl FnOnce(&mut Exec, Id, &mut Registro) -> R) -> R {
    com(|x| {
        let (_, p) = x.quem();
        x.com_registro(|x, r| Some(f(x, p, r))).unwrap_or(Err(PARAMETRO))
    })
}

/// Bytes do programa. Sem lugar para eles, 1450 em vez de derrubar o kernel.
fn ler(de: u64, n: u64) -> Result<Vec<u8>, u32> {
    let mut b = Vec::new();
    b.try_reserve_exact(n as usize).map_err(|_| SEM_RECURSOS)?;
    b.resize(n as usize, 0);
    com(|x| {
        let (_, p) = x.quem();
        x.copiar_do_usuario(p, de, &mut b)
    })
    .map_err(codigo)?;
    Ok(b)
}

fn letras(de: u64, n: u64) -> Result<Vec<u16>, u32> {
    if n > MAXIMO_CAMINHO {
        return Err(PARAMETRO);
    }
    Ok(ler(de, n * 2)?.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect())
}

fn bytes(t: &[u16]) -> Vec<u8> {
    t.iter().flat_map(|c| c.to_le_bytes()).collect()
}

pub fn atender(numero: u64, args: [u64; 5]) -> Result<u64, Erro> {
    // O volume pode ainda não ter sido lido.
    if let Some(e) = com(|x| x.registro.r.is_none().then_some(x.registro.pronto)) {
        processos::dormir(e, None);
    }
    if numero == 90 {
        // Levar ao disco. Não exige direito nenhum do handle, mas ele precisa valer.
        let r = fazer(|x, p, _| x.chave(p, args[0], 0).map(u64::from));
        if r.is_err() || com(|x| x.arquivos.is_none()) {
            return Ok(responder(r.map(|_| 0)));
        }
        return arquivos::pedir(Pedido::novo(Op::Descarregar));
    }
    Ok(responder(chamada(numero, args)))
}

fn chamada(numero: u64, [a, b, c, d, e]: [u64; 5]) -> R {
    match numero {
        78 => abrir(a),
        // Excluir: chave, caminho e se vai tudo o que há dentro (2: só o que há dentro).
        79 => {
            let caminho = letras(b, c)?;
            fazer(|x, p, r| {
                let base = x.chave(p, a, if d == 2 && caminho.is_empty() { LER_VALOR } else { 0 })?;
                let alvo = r.abrir(base, &caminho)?;
                let f = x.estado.valendo(p);
                let pode = |d: &Descritor, pedido| f.is_none_or(|f| f.abrir(d, pedido, &DE_CHAVE).is_ok());
                // Ou tudo pode sair, ou não sai nada.
                let feito = (|| {
                    let dela = match d {
                        0 => EXCLUIR,
                        1 => EXCLUIR | LISTAR,
                        _ => LISTAR | MUDAR_VALOR,
                    };
                    if !pode(r.seguranca(alvo)?, dela) || d != 0 && !r.todas_abaixo(alvo, |d| pode(d, EXCLUIR | LISTAR))? {
                        return Err(NEGADO);
                    }
                    match d {
                        0 => r.excluir(alvo, &[]),
                        1 => r.excluir_arvore(base, Some(&caminho)),
                        _ => r.excluir_arvore(alvo, None),
                    }
                })();
                r.fechar(alvo)?;
                feito.map(|_| 0)
            })
        }
        // Renomear: chave, caminho e nome novo. Com caminho, o que conta é o descritor da chave.
        80 => {
            let (caminho, tamanho) = (letras(b, c & 0xffff_ffff)?, c >> 32);
            let nome = letras(d, tamanho)?;
            fazer(|x, p, r| {
                let base = x.chave(p, a, if caminho.is_empty() { GRAVAR } else { 0 })?;
                if !caminho.is_empty() {
                    let alvo = r.abrir(base, &caminho)?;
                    let pode = r.seguranca(alvo).map(|d| x.estado.valendo(p).is_none_or(|f| f.abrir(d, GRAVAR, &DE_CHAVE).is_ok()));
                    r.fechar(alvo)?;
                    if !pode? {
                        return Err(NEGADO);
                    }
                }
                r.renomear(base, &caminho, &nome).map(|_| 0)
            })
        }
        // Contas da chave: filhos, valores, maiores tamanhos e hora.
        81 => fazer(|x, p, r| {
            let v = r.resumo(x.chave(p, a, LER_VALOR)?)?;
            let m = v.maiores;
            let mut s = Vec::with_capacity(32);
            [v.filhos, v.valores, m.nome_de_filho, m.nome_de_valor, m.valor, m.classe].iter().for_each(|n| s.extend(n.to_le_bytes()));
            s.extend(v.hora.to_le_bytes());
            x.copiar_ao_usuario(p, b, &s).map_err(codigo)?;
            // A classe, se cabe em `d` bytes no endereço `c`. Devolve quantas letras ela tem.
            let classe = r.classe(x.chave(p, a, LER_VALOR)?)?;
            if !classe.is_empty() && classe.len() as u64 * 2 <= d {
                x.copiar_ao_usuario(p, c, &bytes(classe)).map_err(codigo)?;
            }
            Ok(classe.len() as u64)
        }),
        // Filho número `b`: hora, letras do nome e da classe, 4 bytes cada, o nome e a classe.
        82 => fazer(|x, p, r| {
            let (nome, classe, hora) = r.filho_com_classe(x.chave(p, a, LISTAR)?, curto(b).map_err(codigo)?)?;
            let mut s = hora.to_le_bytes().to_vec();
            s.extend((nome.len() as u64 | (classe.len() as u64) << 32).to_le_bytes());
            s.extend(bytes(nome));
            s.extend(bytes(classe));
            entregar(x, p, c, d, &s, &[], 16)
        }),
        // Valor pelo nome: tipo, tamanho e os dados.
        83 => {
            let nome = letras(b, c)?;
            fazer(|x, p, r| {
                let v = r.valor(x.chave(p, a, LER_VALOR)?, &nome)?;
                entregar(x, p, d, e, &medidas(v), &v.dados, 16)
            })
        }
        // Valor número `b`: o mesmo, com o nome antes dos dados.
        84 => fazer(|x, p, r| {
            let v = r.valor_numero(x.chave(p, a, LER_VALOR)?, curto(b).map_err(codigo)?)?;
            let mut s = medidas(v);
            s.extend(bytes(&v.nome));
            entregar(x, p, c, d, &s, &v.dados, 16)
        }),
        // Pôr um valor: nome, letras dele e, na metade alta, o tipo; dados e tamanho deles.
        85 => {
            let nome = letras(b, c & 0xffff_ffff)?;
            if e > MAXIMO_VALOR as u64 {
                fazer(|x, p, _| x.chave(p, a, MUDAR_VALOR).map(u64::from))?;
                return Err(SEM_RECURSOS);
            }
            let dados = ler(d, e)?;
            // O registro guarda uma cópia e o diário, outra: o lugar precisa existir antes.
            Vec::<u8>::new().try_reserve_exact(dados.len() * 4).map_err(|_| SEM_RECURSOS)?;
            fazer(|x, p, r| r.por_valor(x.chave(p, a, MUDAR_VALOR)?, &nome, (c >> 32) as u32, &dados).map(|_| 0))
        }
        86 => {
            let nome = letras(b, c)?;
            fazer(|x, p, r| r.tirar_valor(x.chave(p, a, MUDAR_VALOR)?, &nome).map(|_| 0))
        }
        // Avisar: chave, evento, filtro e se vale para tudo o que há dentro.
        87 => fazer(|x, p, r| {
            let chave = x.chave(p, a, ACOMPANHAR)?;
            let evento = x.estado.para(p, handle(b).map_err(codigo)?, Operacao::MudarEvento).map_err(codigo)?;
            let (filtro, thread) = (curto(c).map_err(codigo)?, x.quem().0);
            let v = r.avisar_thread(chave, d != 0, filtro, evento, Some(thread));
            // Medido: o evento é desligado até quando a chave já foi excluída.
            if v != Err(PARAMETRO) {
                x.estado.mudar_evento(evento, false).map_err(codigo)?;
            }
            v?;
            // Fica vivo até ser sinalizado.
            x.estado.segurar(evento);
            Ok(0)
        }),
        88 => fazer(|x, p, r| {
            let t = r.comecar()?;
            let v = x.estado.criar(p, None, Tipo::Transacao(t), 0x1f_003f, a & 1 != 0);
            if v.is_err() {
                r.desistir(t)?;
            }
            v.map(|h| h.0.into()).map_err(codigo)
        }),
        // Terminar uma transação: 1 faz valer e 0 desiste.
        89 => fazer(|x, p, r| {
            let t = x.transacao(p, a, if b != 0 { CONFIRMAR } else { DESISTIR })?;
            if b != 0 { r.confirmar(t)? } else { r.desistir(t)? }
            Ok(0)
        }),
        _ => Err(PARAMETRO),
    }
}

/// Tipo, tamanho dos dados e letras do nome.
fn medidas(v: &Valor) -> Vec<u8> {
    let mut s = Vec::with_capacity(16);
    [v.tipo, v.dados.len() as u32, v.nome.len() as u32, 0].iter().for_each(|n| s.extend(n.to_le_bytes()));
    s
}

/// Entrega as duas partes se couberem. Se não, só o começo, que diz os tamanhos, e o erro 234.
fn entregar(x: &mut Exec, p: Id, onde: u64, cabe: u64, a: &[u8], b: &[u8], comeco: usize) -> R {
    let total = (a.len() + b.len()) as u64;
    if cabe < comeco as u64 {
        return Err(HA_MAIS);
    }
    x.copiar_ao_usuario(p, onde, if total > cabe { &a[..comeco] } else { a }).map_err(codigo)?;
    if total > cabe {
        return Err(HA_MAIS);
    }
    x.copiar_ao_usuario(p, onde + a.len() as u64, b).map_err(codigo)?;
    Ok(total)
}

/// Medido: com uma ficha que só diz quem é, uma chave responde 5, e não 1346.
fn recusa(r: Recusa) -> u32 {
    if r == Recusa::SoIdentifica { NEGADO } else { r.codigo() }
}

/// Direitos do handle de uma chave que acabou de ser criada: os pedidos, sem conferir.
fn direitos_da_nova(f: &Ficha, pedido: u32) -> Result<u32, u32> {
    if pedido & LISTA_DE_AUDITORIA != 0 && !f.tem(PRIVILEGIO_AUDITORIA) {
        return Err(Recusa::FaltaPrivilegio.codigo());
    }
    let maximo = if pedido & O_MAXIMO != 0 { DE_CHAVE.tudo } else { 0 };
    Ok((DE_CHAVE.traduzir(pedido) | maximo) & (DE_CHAVE.tudo | LISTA_DE_AUDITORIA))
}

/// Abrir ou criar. O pedido na memória do programa tem 40 bytes: chave de partida (zero é a raiz),
/// transação (ou zero), endereço e letras do caminho, acesso, opções (1 cria, 2 some ao desligar,
/// 4 handle herdável, 8 cria um atalho, 16 abre o próprio atalho), letras da classe e descritor. Se há
/// classe, o endereço dela vem depois dos 40 bytes. Devolve o handle e, no bit 32, se a chave já existia.
fn abrir(pedido: u64) -> R {
    let b = ler_bytes(pedido, 40).map_err(codigo)?;
    let n = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let longo = |i: usize| u64::from(n(i)) | u64::from(n(i + 4)) << 32;
    let (raiz, transacao, acesso, opcoes) = (n(0), n(4), n(20), n(24));
    let caminho = letras(longo(8), n(16).into())?;
    let classe = match n(28) {
        0 => Vec::new(),
        n if n as usize > MAXIMO_CLASSE => return Err(CLASSE_COMPRIDA),
        n => {
            let onde = ler_bytes(pedido + 40, 8).map_err(codigo)?;
            letras(u64::from_le_bytes(onde[..].try_into().expect("pedidos 8")), n.into())?
        }
    };
    let dado = ler_descritor(longo(32)).map_err(codigo)?;
    fazer(|x, p, r| {
        let t = if transacao != 0 { Some(x.transacao(p, transacao.into(), USAR)?) } else { None };
        let base = match (raiz, t) {
            (0, t) => r.raiz(t)?,
            (h, None) => {
                let a = x.chave(p, h.into(), 0)?;
                r.abrir(a, &[])?
            }
            (h, Some(t)) => {
                let a = x.chave(p, h.into(), 0)?;
                r.em(a, t)?
            }
        };
        let f = x.estado.valendo(p);
        let achada = if opcoes & 1 == 0 {
            if opcoes & 16 != 0 { r.abrir_atalho(base, &caminho) } else { r.abrir(base, &caminho) }.map(|a| (a, true))
        } else {
            let atalho = opcoes & 8 != 0;
            let jeito = Jeito { volatil: opcoes & 2 != 0, classe: &classe, atalho, no_atalho: opcoes & 16 != 0 };
            r.criar_com(base, &caminho, jeito, |mae, ultima| {
                let dado = dado.as_ref().filter(|_| ultima);
                let Some(f) = f else { return Ok(dado.unwrap_or(mae).clone()) };
                f.abrir(mae, CRIAR_FILHA | if atalho && ultima { CRIAR_ATALHO } else { 0 }, &DE_CHAVE).and_then(|_| f.nova_chave(mae, dado)).map_err(recusa)
            })
        };
        r.fechar(base)?;
        let (aberta, existia) = achada?;
        let direitos = match f {
            None => Ok(acesso),
            Some(f) if existia => r.seguranca(aberta).and_then(|d| f.abrir(d, acesso, &DE_CHAVE).map_err(recusa)),
            Some(f) => direitos_da_nova(f, acesso),
        };
        let h = direitos.and_then(|direitos| {
            let o = x.estado.criar_solto(Tipo::Chave { aberta });
            let h = x.estado.abrir(p, o, direitos, opcoes & 4 != 0);
            x.estado.soltar(o);
            h.map_err(codigo)
        });
        if h.is_err() {
            r.fechar(aberta)?;
        }
        h.map(|h| u64::from(h) | u64::from(existia) << 32)
    })
}
