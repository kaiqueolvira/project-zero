//! Executa as operações na lógica do nosso kernel.

use crate::operacoes::{Op, Resultado, THREADS};
use basculante_comum::acessos::{Operacao, TUDO};
use basculante_comum::estado::*;

/// Código público do Windows para cada erro nosso.
fn codigo(e: Erro) -> u32 {
    match e {
        Erro::HandleInvalido | Erro::TipoErrado => 6,
        Erro::Parametro => 87,
        Erro::NaoEDono => 288,
        Erro::NaoEncontrado => 2,
        Erro::Terminou | Erro::AcessoNegado => 5,
        Erro::Limite => 298,
        e => panic!("erro inesperado: {e:?}"),
    }
}

pub struct Nosso {
    e: Estado,
    p: Id,
    t: [Id; THREADS],
    handles: Vec<u32>,
    /// Resultado pronto, ainda não colhido.
    pronto: [Option<Resultado>; THREADS],
    bloqueada: [bool; THREADS],
    /// Resultado já decidido de quem se suspendeu.
    suspensa: [u32; THREADS],
    morta: [bool; THREADS],
}

impl Nosso {
    pub fn novo() -> Self {
        let mut e = Estado::default();
        let (p, _) = e.criar_processo(None).unwrap();
        // Uma thread a mais mantém o processo vivo, como a que controla a comparação no Windows.
        e.criar_thread(p, 0, false).unwrap();
        // O relógio daqui não anda, e sem ele o aumento por acordar não passaria.
        e.mudar_aumento_do_processo(p, true).unwrap();
        let v: [(Id, u32); THREADS] = std::array::from_fn(|_| e.criar_thread(p, 0, true).unwrap());
        Self {
            e, p,
            t: v.map(|x| x.0),
            handles: v.map(|x| x.1).to_vec(),
            pronto: [None; THREADS],
            bloqueada: [false; THREADS],
            suspensa: [0; THREADS],
            morta: [false; THREADS],
        }
    }

    pub fn livre(&self, t: usize) -> bool {
        !self.bloqueada[t] && self.suspensa[t] == 0 && !self.morta[t]
    }

    pub fn executar(&mut self, quem: usize, op: &Op) {
        while self.e.trocar() != Some(self.t[quem]) {}
        let r = self.chamar(quem, op);
        if op.cria() {
            self.handles.push(*r.as_ref().ok().and_then(|r| r.as_ref()).unwrap_or(&0));
        }
        let r = r.map(|v| v.map(|v| if op.cria() { 0 } else { v })).map_err(codigo);
        match r {
            _ if self.morta[quem] => {}
            Ok(None) => self.bloqueada[quem] = true,
            Ok(Some(v)) => self.pronto[quem] = Some(Ok(v)),
            Err(e) => self.pronto[quem] = Some(Err(e)),
        }
    }

    /// `None` quer dizer que bloqueou. Criar devolve o handle.
    fn chamar(&mut self, quem: usize, op: &Op) -> Result<Option<u32>, Erro> {
        let (e, p, eu) = (&mut self.e, self.p, self.t[quem]);
        let nome = |n: u8| (n > 0).then(|| format!("n{n}"));
        let h = |i: usize| self.handles.get(i).copied().unwrap_or(0);
        let limite = |sempre| if sempre { None } else { Some(0) };
        let numero = |v: i32| u32::try_from(v).map_err(|_| Erro::Parametro);
        let evento = Tipo::Evento { sinal: false, manual: false };
        let mutex = |dono: bool| Tipo::Mutex { dono: dono.then_some(eu), vezes: dono.into(), abandonado: false };
        let vivo = |e: &Estado, i: usize, op| match e.tipo(e.para(p, h(i), op)?) {
            Some(Tipo::Thread { id, .. }) => Ok(*id),
            _ => Err(Erro::TipoErrado),
        };
        Ok(Some(match op {
            Op::Evento { nome: n, manual, sinal } => e.criar(p, nome(*n), Tipo::Evento { sinal: *sinal, manual: *manual }, TUDO, false)?.0,
            Op::Mutex { nome: n, dono } => e.criar(p, nome(*n), mutex(*dono), TUDO, false)?.0,
            Op::Semaforo { nome: n, atual, maximo } => {
                e.criar(p, nome(*n), Tipo::Semaforo { atual: numero(*atual)?, maximo: numero(*maximo)? }, TUDO, false)?.0
            }
            Op::AbrirEvento(n) => e.abrir_nome(p, &format!("n{n}"), &evento, TUDO, false)?,
            Op::AbrirMutex(n) => e.abrir_nome(p, &format!("n{n}"), &mutex(false), TUDO, false)?,
            Op::AbrirSemaforo(n) => e.abrir_nome(p, &format!("n{n}"), &Tipo::Semaforo { atual: 0, maximo: 1 }, TUDO, false)?,
            Op::Duplicar(o) => e.duplicar(p, h(*o), p, None, false)?,
            Op::DuplicarCom(o, a) => e.duplicar(p, h(*o), p, Some(*a), false)?,
            Op::Marcar(o, x, y) => {
                e.marcar_handle(p, h(*o), *x, *y)?;
                0
            }
            Op::LerMarca(o) => {
                let x = e.handle(p, h(*o))?;
                u32::from(x.herda) | u32::from(x.protegido) << 1
            }
            Op::Fechar(o) => {
                let r = e.fechar(p, h(*o));
                if let Some(x) = self.handles.get_mut(*o) {
                    *x = 0;
                }
                r?;
                0
            }
            Op::Ligar(o) => { e.mudar_evento(e.para(p, h(*o), Operacao::MudarEvento)?, true)?; 0 }
            Op::Desligar(o) => { e.mudar_evento(e.para(p, h(*o), Operacao::LimparEvento)?, false)?; 0 }
            Op::Pulsar(o) => { e.pulsar_evento(e.para(p, h(*o), Operacao::PulsarEvento)?)?; 0 }
            Op::SoltarMutex(o) => { e.soltar_mutex(eu, e.para(p, h(*o), Operacao::SoltarMutex)?)?; 0 }
            Op::SoltarSemaforo(o, n) => {
                let n = numero(*n)?;
                if n == 0 {
                    return Err(Erro::Parametro);
                }
                e.soltar_semaforo(e.para(p, h(*o), Operacao::SoltarSemaforo)?, n)?
            }
            Op::Esperar { em, todos, sempre } => {
                if em.is_empty() {
                    return Err(Erro::Parametro);
                }
                let o = em.iter().map(|&i| e.para(p, h(i), Operacao::Esperar)).collect::<Result<Vec<_>, _>>()?;
                return Ok(e.esperar(o, *todos, limite(*sempre))?.map(|r| r as u32));
            }
            Op::SinalizarEEsperar { sinal, em, sempre } => {
                e.handle(p, h(*sinal))?;
                let b = e.para(p, h(*em), Operacao::Esperar)?;
                let a = e.para_sinalizar(p, h(*sinal))?;
                return Ok(e.sinalizar_e_esperar(a, b, limite(*sempre))?.map(|r| r as u32));
            }
            Op::Suspender(o) => {
                let t = vivo(e, *o, Operacao::Suspender)?;
                let r = e.suspender(t)?;
                let i = self.t.iter().position(|x| *x == t).unwrap();
                self.suspensa[i] += 1;
                r
            }
            Op::Retomar(o) => {
                let t = vivo(e, *o, Operacao::Retomar)?;
                let r = e.retomar(t)?;
                let i = self.t.iter().position(|x| *x == t).unwrap();
                self.suspensa[i] = self.suspensa[i].saturating_sub(1);
                r
            }
            Op::Sair(c) => {
                e.encerrar_thread(eu, *c);
                self.morta[quem] = true;
                0
            }
            Op::Encerrar(o, c) => {
                let t = vivo(e, *o, Operacao::EncerrarThread)?;
                e.encerrar_thread(t, *c);
                self.morta[self.t.iter().position(|x| *x == t).unwrap()] = true;
                0
            }
            Op::Codigo(o) => match e.tipo(e.para(p, h(*o), Operacao::CodigoThread)?) {
                Some(Tipo::Thread { codigo, .. }) => codigo.unwrap_or(259),
                _ => return Err(Erro::TipoErrado),
            },
        }))
    }

    /// Resultado que a thread acabou de receber.
    pub fn colher(&mut self, t: usize) -> Option<Resultado> {
        if self.morta[t] || self.suspensa[t] > 0 {
            return None;
        }
        if self.bloqueada[t] && !self.e.esperando(self.t[t]) {
            self.bloqueada[t] = false;
            self.pronto[t] = Some(Ok(self.e.resultado(self.t[t]) as u32));
        }
        self.pronto[t].take()
    }
}
