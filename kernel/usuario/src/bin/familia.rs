//! Repete operações com processos, jobs e prioridades gravadas no Windows, com processos de
//! verdade que criam outros, e exige as mesmas respostas.
//!
//! O arquivo é feito por `basculante-diferencial <sorteios> <semente> gravar-processos <arquivo>`.
#![no_std]
#![no_main]

use basculante_usuario::*;

static DADOS: &[u8] = include_bytes!("../processos.bin");
const MAXIMO: usize = 100;

fn ler(i: &mut usize) -> u64 {
    let (mut v, mut d) = (0, 0);
    loop {
        let b = DADOS[*i];
        *i += 1;
        v |= u64::from(b & 127) << d;
        d += 7;
        if b < 128 {
            return v;
        }
    }
}

/// Número do erro no Windows.
fn erro(e: i64) -> u64 {
    match e {
        -1 | -2 => 6,
        -3 => 87,
        -8 => 2,
        -11 | -13 => 5,
        -12 => 1816,
        e => panic!("erro inesperado {e}"),
    }
}

/// Nome curto com o número do processo de teste.
fn com_numero(letra: u8, n: u64, f: impl FnOnce(&str) -> i64) -> i64 {
    let b = [letra, b'0' + (n / 100) as u8, b'0' + (n / 10 % 10) as u8, b'0' + (n % 10) as u8];
    let h = f(core::str::from_utf8(&b).unwrap());
    assert!(h > 0, "conversa: {h}");
    h & 0xffff_ffff
}

/// Como o programa principal pede a outro processo que crie um filho.
struct Conversa {
    vai: i64,
    volta: i64,
    secao: i64,
    dados: *mut i64,
}

impl Conversa {
    /// Os dois lados usam a mesma função: quem chega depois abre o que já existe.
    fn nova(n: u64) -> Self {
        let secao = com_numero(b's', n, |t| criar_secao(t, 4096, 4));
        Conversa {
            vai: com_numero(b'v', n, |t| criar_evento(t, false, false)),
            volta: com_numero(b'r', n, |t| criar_evento(t, false, false)),
            secao,
            dados: mapear(secao, 6, 0, 0, 0) as *mut i64,
        }
    }
    fn por(&self, i: usize, v: i64) {
        // SAFETY: a página é nossa e dos dois lados; os eventos dão a vez a um por vez.
        unsafe { self.dados.add(i).write_volatile(v) }
    }
    fn ver(&self, i: usize) -> i64 {
        // SAFETY: como em `por`.
        unsafe { self.dados.add(i).read_volatile() }
    }
    fn pedir(&self) {
        mudar_evento(self.vai, true);
        assert_eq!(esperar_um(self.volta, 20_000), 0, "o agente não respondeu");
    }
    fn fechar(self) {
        assert_eq!(desmapear(self.dados as u64), 0);
        [self.vai, self.volta, self.secao].iter().for_each(|h| assert_eq!(fechar(*h), 0));
    }
}

/// Processo de teste: cria filhos a pedido até ser encerrado.
fn agente(n: u64) -> ! {
    let c = Conversa::nova(n);
    mudar_evento(c.volta, true);
    loop {
        esperar_um(c.vai, SEM_LIMITE);
        match criar_processo_com("familia", c.ver(0) as u64, c.ver(1) as u64) {
            Ok((p, t)) => {
                c.por(0, 0);
                c.por(1, p);
                c.por(2, t);
                mudar_evento(c.volta, true);
                // O principal copia os handles e deixa fechar os daqui.
                esperar_um(c.vai, SEM_LIMITE);
                fechar(p);
                fechar(t);
            }
            Err(e) => c.por(0, e),
        }
        mudar_evento(c.volta, true);
    }
}

struct Mundo {
    /// Processo, thread, número e conversa.
    p: [Option<(i64, i64, i64, Conversa)>; MAXIMO],
    np: usize,
    j: [i64; MAXIMO],
    nj: usize,
}

impl Mundo {
    fn criar(&mut self, pai: u64, sair: bool) -> i64 {
        let n = self.np as u64 + 1;
        let opcoes = if sair { SAIR_DO_JOB } else { 0 };
        let nova = Conversa::nova(n);
        let r = if pai == 0 {
            criar_processo_com("familia", n, opcoes)
        } else {
            let (p, _, _, c) = self.p[pai as usize - 1].as_ref().expect("pai vivo");
            c.por(0, n as i64);
            c.por(1, opcoes as i64);
            c.pedir();
            if c.ver(0) < 0 {
                Err(c.ver(0))
            } else {
                let trazer = |h: i64| {
                    let h = chamar(31, *p as u64, h as u64, ESTE_PROCESSO as u64, u64::MAX);
                    assert!(h > 0, "duplicar do agente: {h}");
                    h
                };
                let r = (trazer(c.ver(1)), trazer(c.ver(2)));
                c.pedir();
                Ok(r)
            }
        };
        self.np += 1;
        match r {
            Ok((p, t)) => {
                assert_eq!(esperar_um(nova.volta, 20_000), 0, "o agente não nasceu");
                self.p[self.np - 1] = Some((p, t, propriedade(p, 7), nova));
                0
            }
            Err(e) => {
                nova.fechar();
                e
            }
        }
    }

    fn fazer(&mut self, op: u64, a: u64, b: u64) -> i64 {
        let processo = |i: u64| self.p.get(i as usize).and_then(|p| p.as_ref()).map_or(0, |p| p.0);
        let thread = |i: u64| self.p.get(i as usize).and_then(|p| p.as_ref()).map_or(0, |p| p.1);
        let job = |i: u64| self.j[i as usize];
        let nome = |n: u64| ["", "j1", "j2"][n as usize];
        match op {
            0 => self.criar(a, b != 0),
            1 | 2 => {
                let r = if op == 1 {
                    chamar(39, nome(a).as_ptr() as u64, nome(a).len() as u64, 0, 0)
                } else {
                    abrir(nome(a), 3, 0x1f_ffff)
                };
                self.j[self.nj] = r.max(0) & 0xffff_ffff;
                self.nj += 1;
                r.min(0)
            }
            3 => chamar(40, job(a) as u64, processo(b) as u64, 0, 0),
            4 => chamar(41, job(a) as u64, b, 0, 0),
            5 => chamar(42, job(a) as u64, b, 0, 0),
            // Zero quer dizer "algum job", então um job que não existe precisa de outro número.
            6 => chamar(44, processo(a) as u64, if b == 0 { 0 } else { job(b - 1).max(1) as u64 }, 0, 0),
            7 => chamar(43, job(a) as u64, 0, 0, 0),
            8 => {
                let mut ids = [0u64; MAXIMO];
                let n = chamar(45, job(a) as u64, ids.as_mut_ptr() as u64, MAXIMO as u64, 0);
                if n < 0 {
                    return n;
                }
                // SAFETY: vetor nosso, que o kernel acabou de preencher.
                let ids = unsafe { (&raw const ids).read_volatile() };
                let achado = |p: &Option<(i64, i64, i64, Conversa)>| {
                    p.as_ref().is_some_and(|p| ids[..n as usize].contains(&(p.2 as u64)))
                };
                (0..self.np).filter(|i| achado(&self.p[*i])).map(|i| 1i64 << i).sum()
            }
            9 => fechar(core::mem::take(&mut self.j[a as usize])),
            10 => encerrar(processo(a), b as u32),
            11 => codigo(processo(a)),
            12 => codigo(thread(a)),
            13 => match esperar_um(processo(a), 0) {
                TEMPO_ESGOTADO => 0,
                0 => 1,
                e => e,
            },
            14 => mudar_propriedade(processo(a), 0, b),
            15 => propriedade(processo(a), 0),
            16 => mudar_propriedade(thread(a), 1, b),
            17 => propriedade(thread(a), 1),
            // No Windows, isto vem da lista de threads do computador: sem thread, zero.
            18 if thread(a) == 0 => 0,
            18 => propriedade(thread(a), 8),
            _ => panic!("arquivo estragado"),
        }
    }
}

#[no_mangle]
extern "C" fn inicio(n: u64) -> ! {
    if n > 0 {
        agente(n);
    }
    let mut i = 0;
    // No Windows, o comparador já rodava dentro de um job com estes limites.
    let fora = ler(&mut i);
    if fora != 0 {
        let j = chamar(39, 0, 0, 0, 0) as u64;
        assert_eq!(chamar(42, j, fora & 0xf_ffff_ffff, 0, 0), 0);
        assert_eq!(chamar(40, j, ESTE_PROCESSO as u64, 0, 0), 0);
    }
    let antes = (sistema(0), sistema(1));
    let (mut sequencias, mut ops, mut nasceram) = (0, 0, 0);
    while i < DADOS.len() {
        assert_eq!(ler(&mut i), 255);
        sequencias += 1;
        let mut m = Mundo { p: [const { None }; MAXIMO], np: 0, j: [0; MAXIMO], nj: 0 };
        while i < DADOS.len() && DADOS[i] != 255 {
            let (op, a, b) = (ler(&mut i), ler(&mut i), ler(&mut i));
            let dele = (ler(&mut i), ler(&mut i));
            let r = m.fazer(op, a, b);
            let nosso = if r < 0 { (1, erro(r)) } else { (0, r as u64) };
            ops += 1;
            assert!(
                nosso == dele,
                "sequência {sequencias}, operação {ops}: {op} {a} {b:#x}\n  nosso:   {nosso:x?}\n  Windows: {dele:x?}"
            );
        }
        nasceram += m.np;
        for (p, t, _, c) in m.p.into_iter().flatten() {
            encerrar(p, 0);
            assert_eq!(esperar_um(p, 5000), 0);
            fechar(p);
            fechar(t);
            c.fechar();
        }
        m.j.iter().filter(|h| **h != 0).for_each(|h| assert_eq!(fechar(*h), 0));
    }
    dormir(50);
    let depois = (sistema(0), sistema(1));
    assert!(antes.1 == depois.1 && depois.0 + 200 >= antes.0, "sumiu memória: {antes:?} {depois:?}");
    diga!("[familia] {ops} respostas iguais às do Windows, em {sequencias} sequências com {nasceram} processos");
    sair(0)
}
