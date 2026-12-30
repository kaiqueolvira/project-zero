//! O que é comparado: roteiros escolhidos e sequências sorteadas.

pub const THREADS: usize = 4;

/// `Ok` é o valor devolvido; `Err`, o código de erro público do Windows.
pub type Resultado = Result<u32, u32>;

/// Objetos são posições em uma lista: as primeiras são as threads; as outras, na ordem em que as
/// operações de criar rodaram, mesmo as que falharam.
#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    Evento { nome: u8, manual: bool, sinal: bool },
    Mutex { nome: u8, dono: bool },
    Semaforo { nome: u8, atual: i32, maximo: i32 },
    AbrirEvento(u8),
    AbrirMutex(u8),
    AbrirSemaforo(u8),
    Duplicar(usize),
    /// Com só estas permissões.
    DuplicarCom(usize, u32),
    /// Muda se é herdado e se é protegido contra fechar.
    Marcar(usize, Option<bool>, Option<bool>),
    LerMarca(usize),
    Fechar(usize),
    Ligar(usize),
    Desligar(usize),
    Pulsar(usize),
    SoltarMutex(usize),
    SoltarSemaforo(usize, i32),
    /// Sem limite de tempo se `sempre`; senão, só consulta.
    Esperar { em: Vec<usize>, todos: bool, sempre: bool },
    SinalizarEEsperar { sinal: usize, em: usize, sempre: bool },
    Suspender(usize),
    Retomar(usize),
    Sair(u32),
    Encerrar(usize, u32),
    Codigo(usize),
}
use Op::*;

impl Op {
    pub fn cria(&self) -> bool {
        matches!(
            self,
            Evento { .. } | Mutex { .. } | Semaforo { .. } | AbrirEvento(_) | AbrirMutex(_)
                | AbrirSemaforo(_) | Duplicar(_) | DuplicarCom(..)
        )
    }
}

fn um(em: usize, sempre: bool) -> Op {
    Esperar { em: vec![em], todos: false, sempre }
}
fn varios(em: &[usize], todos: bool, sempre: bool) -> Op {
    Esperar { em: em.to_vec(), todos, sempre }
}

pub fn roteiros() -> Vec<(String, Vec<(usize, Op)>)> {
    const T: usize = THREADS;
    let ev = |manual, sinal| Evento { nome: 0, manual, sinal };
    let mx = |dono| Mutex { nome: 0, dono };
    let casos: Vec<(&str, Vec<(usize, Op)>)> = vec![
        ("evento repetido em qualquer", vec![(0, ev(false, true)), (0, varios(&[T, T], false, false)), (0, um(T, false))]),
        ("evento repetido em todos", vec![(0, ev(false, true)), (0, varios(&[T, T], true, false)), (0, um(T, false))]),
        ("handles diferentes do mesmo evento em todos", vec![(0, ev(false, true)), (0, Duplicar(T)), (0, varios(&[T, T + 1], true, false)), (0, um(T, false))]),
        ("handles diferentes do mesmo semáforo em todos", vec![(0, Semaforo { nome: 0, atual: 1, maximo: 3 }), (0, Duplicar(T)), (0, varios(&[T, T + 1], true, false)), (0, um(T, false))]),
        ("mutex abandonado em todos", vec![(0, mx(false)), (0, ev(true, true)), (1, mx(true)), (1, Sair(3)), (0, varios(&[T, T + 1, T + 2], true, false)), (0, SoltarMutex(T + 2)), (0, um(1, false)), (0, Codigo(1))]),
        ("mutex abandonado, dois em todos", vec![(1, mx(true)), (1, mx(true)), (0, ev(true, true)), (1, Sair(3)), (0, varios(&[T + 2, T, T + 1], true, false))]),
        ("mutex abandonado em qualquer", vec![(1, mx(true)), (0, ev(false, false)), (1, Sair(0)), (0, varios(&[T + 1, T], false, false)), (0, um(T, false))]),
        ("abandonado para quem já esperava", vec![(1, mx(true)), (0, um(T, true)), (2, um(T, true)), (1, Sair(0)), (0, SoltarMutex(T))]),
        ("encerrar o dono", vec![(1, mx(true)), (0, um(T, true)), (2, Encerrar(1, 77)), (2, Codigo(1)), (2, Encerrar(1, 5)), (2, Codigo(1))]),
        ("soltar abandonado", vec![(1, mx(true)), (1, Sair(0)), (0, SoltarMutex(T)), (0, SoltarMutex(T)), (0, um(T, false)), (0, SoltarMutex(T)), (0, SoltarMutex(T)), (0, um(T, false))]),
        ("soltar abandonado repetido", vec![(1, mx(true)), (1, um(T, false)), (1, um(T, false)), (1, Sair(0)), (0, SoltarMutex(T)), (2, SoltarMutex(T)), (2, SoltarMutex(T)), (2, um(T, false)), (0, um(T, false)), (2, SoltarMutex(T)), (2, SoltarMutex(T))]),
        ("abandonado visto e solto", vec![(1, mx(true)), (1, Sair(0)), (0, um(T, false)), (2, SoltarMutex(T)), (0, SoltarMutex(T)), (2, SoltarMutex(T)), (2, um(T, false))]),
        ("soltar abandonado e esperar", vec![(1, mx(true)), (0, ev(false, true)), (0, ev(false, false)), (1, Sair(0)), (0, SinalizarEEsperar { sinal: T, em: T + 1, sempre: true }), (0, um(T + 1, false)), (0, SinalizarEEsperar { sinal: T, em: T + 2, sempre: true }), (0, SinalizarEEsperar { sinal: T, em: T, sempre: true }), (0, um(T, false)), (0, SoltarMutex(T)), (0, SoltarMutex(T))]),
        ("fila mista", vec![(0, mx(true)), (0, ev(true, true)), (1, varios(&[T, T + 1], true, true)), (2, um(T, true)), (3, varios(&[T, T + 1], true, true)), (0, SoltarMutex(T)), (2, SoltarMutex(T)), (1, SoltarMutex(T)), (3, SoltarMutex(T))]),
        ("fila de todos depois de tentar", vec![(0, ev(false, false)), (0, ev(false, false)), (1, varios(&[T, T + 1], true, true)), (2, varios(&[T, T + 1], true, true)), (0, Ligar(T)), (0, Ligar(T + 1)), (0, Ligar(T + 1)), (0, Ligar(T))]),
        ("mutex repetido", vec![(0, mx(true)), (0, um(T, false)), (0, SoltarMutex(T)), (1, um(T, false)), (0, SoltarMutex(T)), (0, SoltarMutex(T)), (1, um(T, false)), (0, SoltarMutex(T))]),
        ("todos não toma parte", vec![(0, ev(false, true)), (0, ev(false, false)), (1, varios(&[T, T + 1], true, true)), (0, um(T, false)), (0, Ligar(T + 1)), (0, Ligar(T))]),
        ("suspensa sai da fila", vec![(0, ev(false, false)), (1, um(T, true)), (2, um(T, true)), (0, Suspender(1)), (0, Ligar(T)), (0, Ligar(T)), (0, um(T, false)), (0, Ligar(T)), (0, Retomar(1)), (0, um(T, false))]),
        ("suspensa volta ao fim", vec![(0, ev(false, false)), (1, um(T, true)), (2, um(T, true)), (0, Suspender(1)), (0, Retomar(1)), (0, Ligar(T)), (0, Ligar(T))]),
        ("pulso com thread suspensa", vec![(0, ev(true, false)), (1, um(T, true)), (2, um(T, true)), (0, Suspender(1)), (0, Pulsar(T)), (0, Retomar(1)), (0, Pulsar(T))]),
        ("contagem de suspensões", vec![(0, Suspender(1)), (0, Suspender(1)), (0, Retomar(1)), (0, Retomar(1)), (0, Retomar(1)), (1, Suspender(1)), (0, Retomar(1))]),
        ("thread encerrada", vec![(1, Sair(9)), (0, Suspender(1)), (0, Retomar(1)), (0, um(1, false)), (0, Codigo(1)), (0, Codigo(2))]),
        ("encerrar suspensa", vec![(0, mx(false)), (1, um(T, false)), (0, Suspender(1)), (0, Encerrar(1, 4)), (0, um(1, false)), (0, um(T, false))]),
        ("semáforo ruim", vec![(0, Semaforo { nome: 0, atual: 2, maximo: 1 }), (0, Semaforo { nome: 0, atual: 0, maximo: 0 }), (0, Semaforo { nome: 0, atual: -1, maximo: 1 }), (0, Semaforo { nome: 0, atual: 1, maximo: 2 }), (0, SoltarSemaforo(T + 3, 0)), (0, SoltarSemaforo(T + 3, -1)), (0, SoltarSemaforo(T + 3, 2)), (0, SoltarSemaforo(T + 3, 1))]),
        ("nomes", vec![(0, AbrirEvento(1)), (0, Evento { nome: 1, manual: true, sinal: true }), (0, Mutex { nome: 1, dono: true }), (0, Evento { nome: 1, manual: false, sinal: false }), (0, um(T + 3, false)), (0, um(T + 3, false)), (0, AbrirMutex(1)), (0, AbrirEvento(1)), (0, Fechar(T + 1)), (0, Fechar(T + 3)), (0, AbrirEvento(1)), (0, Fechar(T + 5)), (0, Fechar(T + 6)), (0, AbrirEvento(1))]),
        ("nome invalido e semáforo existente", vec![(0, Semaforo { nome: 1, atual: 1, maximo: 1 }), (0, Semaforo { nome: 1, atual: 5, maximo: 1 }), (0, Semaforo { nome: 1, atual: 0, maximo: 9 }), (0, SoltarSemaforo(T, 1))]),
        ("mutex já existente não é tomado", vec![(0, Mutex { nome: 1, dono: false }), (1, Mutex { nome: 1, dono: true }), (0, um(T, false)), (1, SoltarMutex(T + 1))]),
        ("nome morre com o último handle, mesmo em espera", vec![(0, Evento { nome: 1, manual: false, sinal: false }), (1, um(T, true)), (0, Fechar(T)), (0, AbrirEvento(1)), (0, Evento { nome: 1, manual: false, sinal: true }), (0, um(T + 2, false)), (0, Ligar(T + 2))]),
        ("sinalizar e esperar", vec![(0, ev(false, false)), (0, mx(true)), (0, Semaforo { nome: 0, atual: 1, maximo: 1 }), (1, um(T, true)), (0, SinalizarEEsperar { sinal: T, em: T + 2, sempre: false }), (0, SinalizarEEsperar { sinal: T + 1, em: T + 1, sempre: false }), (1, SinalizarEEsperar { sinal: T + 1, em: T, sempre: false }), (0, SinalizarEEsperar { sinal: T + 2, em: T + 2, sempre: false }), (1, SoltarSemaforo(T + 2, 1)), (0, SinalizarEEsperar { sinal: T + 2, em: T + 2, sempre: false }), (0, SinalizarEEsperar { sinal: 1, em: T, sempre: false }), (0, Fechar(T + 2)), (0, SinalizarEEsperar { sinal: T, em: T + 2, sempre: false }), (0, um(T, false))]),
        ("evento ligado que se espera a si mesmo", vec![(0, ev(false, false)), (0, SinalizarEEsperar { sinal: T, em: T, sempre: false }), (0, um(T, false))]),
        ("tipo errado", vec![(0, ev(false, true)), (0, mx(false)), (0, SoltarMutex(T)), (0, Ligar(T + 1)), (0, Pulsar(1)), (0, SoltarSemaforo(T, 1)), (0, SoltarSemaforo(T, 0)), (0, Codigo(T)), (0, Suspender(T)), (0, Retomar(T)), (0, Encerrar(T, 0))]),
        ("handle fechado", vec![(0, ev(false, true)), (0, Fechar(T)), (0, Fechar(T)), (0, um(T, false)), (0, varios(&[0, T], false, false)), (0, Ligar(T)), (0, Duplicar(T))]),
        ("permissões", vec![(0, ev(true, false)), (0, DuplicarCom(T, 2)), (0, DuplicarCom(T, 0x10_0000)), (0, DuplicarCom(T, 0)), (0, Ligar(T + 1)), (0, um(T + 1, false)), (0, Ligar(T + 2)), (0, um(T + 2, false)), (0, Ligar(T + 3)), (0, um(T + 3, false)), (0, DuplicarCom(T + 3, 0x1f_ffff)), (0, um(T + 4, false)), (0, varios(&[T, T + 1], false, false)), (0, varios(&[T + 1, 99], false, false)), (0, SinalizarEEsperar { sinal: T + 1, em: T + 2, sempre: false }), (0, SinalizarEEsperar { sinal: T + 2, em: T + 2, sempre: false }), (0, SinalizarEEsperar { sinal: T + 1, em: T + 1, sempre: false }), (0, Duplicar(T + 1)), (0, um(T + 5, false))]),
        ("permissões de thread", vec![(0, DuplicarCom(1, 2)), (0, Suspender(T)), (0, Retomar(T)), (0, Codigo(T)), (0, um(T, false)), (0, Encerrar(T, 3)), (0, DuplicarCom(1, 0x1000)), (0, Suspender(T + 1)), (0, Retomar(T + 1)), (0, DuplicarCom(1, 1)), (0, Encerrar(T + 2, 3)), (0, Codigo(1))]),
        ("marcas", vec![(0, ev(true, true)), (0, LerMarca(T)), (0, Marcar(T, None, Some(true))), (0, LerMarca(T)), (0, Duplicar(T)), (0, LerMarca(T + 1)), (0, Marcar(T, Some(true), None)), (0, LerMarca(T)), (0, Marcar(T, None, Some(false))), (0, LerMarca(T)), (0, Fechar(T)), (0, LerMarca(T)), (0, Marcar(T, Some(true), None))]),
        // Cada jeito de o primeiro handle falhar com cada jeito de o segundo falhar, vendo depois se
        // o primeiro chegou a ser sinalizado.
        ("sinalizar e esperar com erros nos dois", {
            let mut v = vec![
                (0, ev(true, false)), (0, DuplicarCom(T, 0)), (0, DuplicarCom(T, 0x10_0000)), (0, DuplicarCom(T, 2)),
                (1, mx(true)), (0, Semaforo { nome: 0, atual: 1, maximo: 1 }), (0, ev(true, true)), (0, mx(false)),
                (0, DuplicarCom(T + 4, 0)), (0, DuplicarCom(T + 5, 0)), (0, DuplicarCom(1, 0)),
            ];
            for sinal in [T, T + 1, T + 2, T + 3, T + 4, T + 5, T + 7, T + 8, T + 9, T + 10, 1, 99] {
                for em in [T + 6, T + 1, T + 3, T + 10, 99] {
                    v.extend([(0, SinalizarEEsperar { sinal, em, sempre: false }), (0, um(T, false)), (0, Desligar(T))]);
                }
            }
            v
        }),
        ("esperar em nada", vec![(0, varios(&[], false, false)), (0, varios(&[], true, false))]),
        ("evento manual com vários", vec![(0, ev(true, false)), (1, um(T, true)), (2, um(T, true)), (3, varios(&[0, T], false, true)), (0, Ligar(T)), (0, Desligar(T)), (0, um(T, false))]),
        ("semáforo solta vários", vec![(0, Semaforo { nome: 0, atual: 0, maximo: 5 }), (1, um(T, true)), (2, um(T, true)), (3, um(T, true)), (0, SoltarSemaforo(T, 2)), (0, SoltarSemaforo(T, 5)), (0, um(T, false))]),
        ("sair esperado por outra", vec![(0, um(1, true)), (2, varios(&[3, 1], false, true)), (1, Sair(259))  , (0, Codigo(1))]),
    ];
    casos.into_iter().map(|(n, o)| (n.to_string(), o)).collect()
}

/// Gerador simples e repetível (SplitMix64, de domínio público).
pub struct Sorte(pub u64);
impl Sorte {
    pub fn ate(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
    pub fn moeda(&mut self) -> bool {
        self.ate(2) == 0
    }
}

pub fn sortear(semente: u64) -> Vec<(usize, Op)> {
    let mut s = Sorte(semente);
    let mut objetos = THREADS;
    (0..60)
        .map(|i| {
            let quem = s.ate(THREADS);
            let nome = if s.ate(3) == 0 { 1 + s.ate(3) as u8 } else { 0 };
            let o = |s: &mut Sorte| {
                // Os de sincronização interessam mais que as threads.
                if objetos == THREADS || s.ate(8) == 0 { s.ate(objetos) } else { THREADS + s.ate(objetos - THREADS) }
            };
            let op = match if i < 5 { s.ate(3) } else { s.ate(40) } {
                0 => Evento { nome, manual: s.moeda(), sinal: s.moeda() },
                1 => Mutex { nome, dono: s.moeda() },
                2 => Semaforo { nome, atual: s.ate(3) as i32, maximo: s.ate(4) as i32 },
                3 => AbrirEvento(1 + s.ate(3) as u8),
                4 => AbrirMutex(1 + s.ate(3) as u8),
                5 => AbrirSemaforo(1 + s.ate(3) as u8),
                6 if s.moeda() => DuplicarCom(o(&mut s), [0, 1, 2, 3, 0x10_0000, 0x10_0002, 0x1000][s.ate(7)]),
                6 => Duplicar(o(&mut s)),
                7 => Fechar(THREADS + s.ate(objetos - THREADS)),
                8..=12 => Ligar(o(&mut s)),
                13 => Desligar(o(&mut s)),
                14 | 15 => Pulsar(o(&mut s)),
                16..=20 => SoltarMutex(o(&mut s)),
                21..=23 => SoltarSemaforo(o(&mut s), s.ate(3) as i32),
                24..=33 => {
                    let n = [1, 1, 1, 2, 2, 3][s.ate(6)];
                    Esperar { em: (0..n).map(|_| o(&mut s)).collect(), todos: s.moeda(), sempre: s.ate(3) > 0 }
                }
                34 | 35 => SinalizarEEsperar { sinal: o(&mut s), em: o(&mut s), sempre: s.moeda() },
                36 => Suspender(s.ate(THREADS)),
                37 => Retomar(s.ate(THREADS)),
                38 => Codigo(o(&mut s)),
                _ if s.ate(3) == 0 => Encerrar(s.ate(THREADS), s.ate(9) as u32),
                _ if s.ate(3) == 0 => Sair(s.ate(9) as u32),
                _ => Retomar(s.ate(THREADS)),
            };
            objetos += usize::from(op.cria());
            (quem, op)
        })
        .collect()
}
