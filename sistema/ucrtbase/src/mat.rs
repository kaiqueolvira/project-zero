//! Matemática: as contas são feitas com o dobro da precisão e arredondadas uma vez só, no fim.
//!
//! Os algoritmos são os de livro (redução do argumento e séries). O resultado é o número
//! representável mais próximo do valor exato, salvo em casos raríssimos; o Windows às vezes fica no
//! vizinho. Os casos especiais, `errno` e os sinais de exceção seguem o que foi medido.
use super::base::*;
use super::mat_tabelas::*;
use core::arch::asm;

/// Número com 106 bits: a soma dos dois, com o segundo bem menor.
#[derive(Clone, Copy)]
pub struct D(pub f64, pub f64);
const ZERO: D = D(0.0, 0.0);
const UM: D = D(1.0, 0.0);

fn soma2(a: f64, b: f64) -> D {
    let s = a + b;
    let v = s - a;
    D(s, (a - (s - v)) + (b - v))
}
fn soma_ord(a: f64, b: f64) -> D {
    let s = a + b;
    D(s, b - (s - a))
}
fn vezes2(a: f64, b: f64) -> D {
    let partir = |x: f64| {
        let t = 134_217_729.0 * x;
        let alto = t - (t - x);
        (alto, x - alto)
    };
    let p = a * b;
    let ((aa, ab), (ba, bb)) = (partir(a), partir(b));
    D(p, ((aa * ba - p) + aa * bb + ab * ba) + ab * bb)
}
impl D {
    fn de(x: f64) -> D {
        D(x, 0.0)
    }
    fn mais(self, b: D) -> D {
        let (s, t) = (soma2(self.0, b.0), soma2(self.1, b.1));
        let s = soma_ord(s.0, s.1 + t.0);
        soma_ord(s.0, s.1 + t.1)
    }
    fn menos(self, b: D) -> D {
        self.mais(b.neg())
    }
    fn neg(self) -> D {
        D(-self.0, -self.1)
    }
    fn vezes(self, b: D) -> D {
        let p = vezes2(self.0, b.0);
        soma_ord(p.0, p.1 + (self.0 * b.1 + self.1 * b.0))
    }
    /// Por uma potência de dois.
    fn escala(self, k: f64) -> D {
        D(self.0 * k, self.1 * k)
    }
    fn sobre(self, b: D) -> D {
        let q = self.0 / b.0;
        let r = self.menos(b.vezes(D::de(q)));
        let q2 = r.0 / b.0;
        let r = r.menos(b.vezes(D::de(q2)));
        soma_ord(q, q2).mais(D::de(r.0 / b.0))
    }
    fn raiz(self) -> D {
        if self.0 <= 0.0 {
            return ZERO;
        }
        let s = raiz_simples(self.0);
        let r = self.menos(vezes2(s, s));
        let d = r.0 / (2.0 * s);
        let y = soma_ord(s, d);
        let r = self.menos(y.vezes(y));
        y.mais(D::de(r.0 / (2.0 * s)))
    }
}
fn raiz_simples(x: f64) -> f64 {
    use core::arch::x86_64::*;
    // SAFETY: instrução presente em todo x86-64.
    unsafe { _mm_cvtsd_f64(_mm_sqrt_sd(_mm_setzero_pd(), _mm_set_sd(x))) }
}

/// Um valor exato o bastante para arredondar, ou o motivo de não haver um.
#[derive(Clone, Copy)]
struct R {
    v: D,
    /// Potência de dois que multiplica `v`.
    e: i32,
    erro: Erro,
}
#[derive(Clone, Copy, PartialEq)]
enum Erro {
    Nenhum,
    /// Fora do domínio.
    Dominio,
    /// Infinito exato, num polo.
    Polo,
    /// O resultado zero conta como erro de faixa.
    ZeroConta,
    /// O mesmo, mas só na versão dupla (`pow`).
    ZeroContaDupla,
    /// `tgamma`: zero conta, e a versão simples zera tudo abaixo de -38.
    Gama,
}
impl From<D> for R {
    fn from(v: D) -> R {
        R {
            v,
            e: 0,
            erro: Erro::Nenhum,
        }
    }
}
impl From<f64> for R {
    fn from(v: f64) -> R {
        D::de(v).into()
    }
}
fn vezes_2(v: D, e: i32) -> R {
    R {
        v,
        e,
        erro: Erro::Nenhum,
    }
}
const FORA: R = R {
    v: D(f64::NAN, 0.0),
    e: 0,
    erro: Erro::Dominio,
};
fn polo(s: f64) -> R {
    R {
        v: D(s * f64::INFINITY, 0.0),
        e: 0,
        erro: Erro::Polo,
    }
}

// Exceções da unidade de ponto flutuante, na ordem do registrador.
const F_INVALIDO: u32 = 1;
const F_DIVISAO: u32 = 4;
const F_EXCESSO: u32 = 8;
const F_FALTA: u32 = 0x10;
const F_INEXATO: u32 = 0x20;
const MODO_COMUM: u32 = 0x1f80;
fn ler_modo() -> u32 {
    let mut m = 0u32;
    // SAFETY: só grava na variável local.
    unsafe { asm!("stmxcsr [{}]", in(reg) &mut m, options(nostack, preserves_flags)) };
    m
}
fn por_modo(m: u32) {
    // SAFETY: só lê a variável local; quem chama restaura o modo do programa.
    unsafe { asm!("ldmxcsr [{}]", in(reg) &m, options(nostack, preserves_flags)) };
}

/// Os dois tamanhos de número real.
pub trait Real: Copy + Cru {
    fn largo(self) -> f64;
    fn e_nan(self) -> bool;
    /// Tira a sinalização de um NaN, sem levantar a exceção dele.
    fn quieto(self) -> Self;
    fn de(x: f64) -> Self;
    fn arredondar(v: D, e: i32) -> Self;
    fn e_zero(self) -> bool;
    fn e_inf(self) -> bool;
    /// Levanta "inválido" se for um NaN sinalizador.
    fn sinalizar(self) {
        if self.sinaliza() {
            por_modo(ler_modo() | F_INVALIDO);
        }
    }
    fn sinaliza(self) -> bool;
    /// Troca o sinal sem fazer conta.
    fn oposto(self) -> Self;
}
/// Arredonda para um ímpar de 53 bits, para que um segundo arredondamento não erre.
fn impar(v: D) -> f64 {
    if v.1 == 0.0 || v.0 == 0.0 {
        return v.0;
    }
    let mut b = v.0.to_bits();
    if (v.1 < 0.0) != (v.0 < 0.0) {
        b -= 1;
    }
    f64::from_bits(b | 1)
}
fn potencia_2(e: i32) -> f64 {
    f64::from_bits(((e + 1023) as u64) << 52)
}
/// Multiplica por `2^e`, arredondando no máximo uma vez.
fn escalar(mut x: f64, mut e: i32) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    e = e.clamp(-4400, 4400);
    // Primeiro traz para o intervalo comum, para a última conta ser a única que arredonda.
    let (m, k) = separar(x);
    x = m;
    e += k;
    if e > 1023 {
        return if x < 0.0 {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    if e < -1080 {
        return if x < 0.0 { -0.0 } else { 0.0 };
    }
    if e >= -1022 {
        x * potencia_2(e)
    } else {
        x * potencia_2(-1022 + 60) * potencia_2(e + 1022 - 60)
    }
}
/// `x = m * 2^k`, com `m` entre 1 e 2. Não serve para zero, infinito ou NaN.
fn separar(x: f64) -> (f64, i32) {
    let mut b = x.to_bits();
    let mut k = (b >> 52 & 0x7ff) as i32 - 1023;
    if k == -1023 {
        // Abaixo do menor normal: sobe até o bit que falta aparecer.
        let sobe = (b << 12).leading_zeros() + 1;
        b = b & 1 << 63 | b << sobe & ((1 << 52) - 1);
        k -= sobe as i32 - 1;
    }
    (f64::from_bits(b & !(0x7ff << 52) | 1023 << 52), k)
}
impl Real for f64 {
    fn oposto(self) -> Self {
        -self
    }
    fn largo(self) -> f64 {
        self
    }
    fn e_nan(self) -> bool {
        self.to_bits() & !(1 << 63) > 0x7ff << 52
    }
    fn quieto(self) -> f64 {
        f64::from_bits(self.to_bits() | 1 << 51)
    }
    fn de(x: f64) -> f64 {
        x
    }
    fn e_zero(self) -> bool {
        self.to_bits() & !(1 << 63) == 0
    }
    fn e_inf(self) -> bool {
        self.to_bits() & !(1 << 63) == 0x7ff << 52
    }
    fn sinaliza(self) -> bool {
        self.e_nan() && self.to_bits() & 1 << 51 == 0
    }
    fn arredondar(v: D, e: i32) -> f64 {
        if v.1 == 0.0 || !v.0.is_finite() {
            return escalar(v.0, e);
        }
        let (_, k) = separar(v.0);
        if k + e < -1022 {
            return escalar(impar(v), e);
        }
        // Quase no meio entre dois vizinhos: é um empate exato, que vai para o par.
        let meio = potencia_2((k - 53).max(-1022));
        let mut x = v.0;
        if (v.1.abs() - meio).abs() < meio * 5e-14 && x.to_bits() & 1 == 1 {
            x = f64::from_bits(if (v.1 < 0.0) != (x < 0.0) {
                x.to_bits() - 1
            } else {
                x.to_bits() + 1
            });
        }
        escalar(x, e)
    }
}
impl Real for f32 {
    fn oposto(self) -> Self {
        -self
    }
    fn largo(self) -> f64 {
        self as f64
    }
    fn e_nan(self) -> bool {
        self.to_bits() & !(1 << 31) > 0xff << 23
    }
    fn quieto(self) -> f32 {
        f32::from_bits(self.to_bits() | 1 << 22)
    }
    fn de(x: f64) -> f32 {
        x as f32
    }
    fn e_zero(self) -> bool {
        self.to_bits() & !(1 << 31) == 0
    }
    fn e_inf(self) -> bool {
        self.to_bits() & !(1 << 31) == 0xff << 23
    }
    fn sinaliza(self) -> bool {
        self.e_nan() && self.to_bits() & 1 << 22 == 0
    }
    fn arredondar(v: D, e: i32) -> f32 {
        let v = if v.1.abs() < v.0.abs() * 1e-29 {
            D::de(v.0)
        } else {
            v
        };
        escalar(impar(v), e) as f32
    }
}

/// Função do programa que quer saber dos erros, e o que ela recebe.
#[repr(C)]
pub struct Ocorrido {
    tipo: i32,
    nome: *const u8,
    a: f64,
    b: f64,
    volta: f64,
}
type AvisaErro = unsafe extern "C-unwind" fn(*mut Ocorrido) -> i32;
static AVISO: Global<Option<AvisaErro>> = Global::new(None);

/// O que muda de uma função para outra nos casos especiais.
#[derive(Clone, Copy)]
struct Jeito {
    nome: *const u8,
    /// Estilo antigo: NaN perde a sinalização, o NaN de erro é negativo e o programa é avisado.
    antigo: bool,
}
unsafe fn erro<T: Real>(j: Jeito, a: f64, b: f64, tipo: i32, volta: T, numero: i32) -> T {
    if let (true, Some(f)) = (j.antigo, AVISO.ler()) {
        let mut o = Ocorrido {
            tipo,
            nome: j.nome,
            a,
            b,
            volta: volta.largo(),
        };
        if f(&mut o) != 0 {
            return T::de(o.volta);
        }
        if o.volta.to_bits() != volta.largo().to_bits() {
            anotar(numero);
            return T::de(o.volta);
        }
    }
    anotar(numero);
    volta
}
/// Faz a conta no modo comum, arredonda, devolve o modo do programa e anota o erro.
unsafe fn contar<T: Real>(j: Jeito, a: f64, b: f64, f: impl FnOnce() -> R) -> T {
    let modo = ler_modo();
    por_modo(MODO_COMUM);
    let r = f();
    let mut x = T::arredondar(r.v, r.e);
    let simples = size_of::<T>() == 4;
    if r.erro == Erro::Gama && simples && a < -38.0 {
        x = T::de(if r.v.0 < 0.0 { -0.0 } else { 0.0 });
    }
    let mut sinais = if r.v.1 != 0.0 { F_INEXATO } else { 0 };
    let mut falha = None;
    if r.erro == Erro::Dominio {
        x = T::de(if j.antigo {
            f64::from_bits(0xfff8 << 48)
        } else {
            f64::from_bits(0x7ff8 << 48)
        });
        sinais = F_INVALIDO;
        falha = Some((1, 33));
    } else if r.erro == Erro::Polo {
        sinais = F_DIVISAO;
        falha = Some((2, ERANGE));
    } else if x.e_inf() && r.v.0.is_finite() {
        sinais |= F_EXCESSO | F_INEXATO;
        falha = Some((3, ERANGE));
    } else if x.e_zero() && r.v.0 != 0.0 {
        sinais |= F_FALTA | F_INEXATO;
        if matches!(r.erro, Erro::ZeroConta | Erro::Gama)
            || r.erro == Erro::ZeroContaDupla && !simples
        {
            falha = Some((4, ERANGE));
        }
    }
    por_modo(modo | sinais);
    match falha {
        Some((tipo, n)) => erro(j, a, b, tipo, x, n),
        None => x,
    }
}

// Núcleos: recebem e devolvem o dobro da precisão.

/// `e^r - 1` para `r` pequeno (até meio ln 2, mais ou menos).
fn exp_menos_1(r: D) -> D {
    let r = r.escala(1.0 / 64.0);
    let mut s = INV_FAT[12];
    for c in INV_FAT[1..12].iter().rev() {
        s = s.vezes(r).mais(*c);
    }
    let mut p = s.vezes(r);
    for _ in 0..6 {
        p = p.escala(2.0).mais(p.vezes(p));
    }
    p
}
/// Separa `x = k ln 2 + r`.
fn tirar_ln2(x: D) -> (D, i32) {
    let k = inteiro_perto(x.0 * INV_LN2.0);
    (x.menos(vezes2(k, LN2.0).mais(vezes2(k, LN2.1))), k as i32)
}
fn exp_n(x: D) -> R {
    if x.0 > 1500.0 {
        return vezes_2(D(1.0, 1e-20), 3000);
    }
    if x.0 < -1500.0 {
        return vezes_2(D(1.0, 1e-20), -3000);
    }
    if x.0 == 0.0 {
        return 1.0.into();
    }
    let (r, k) = tirar_ln2(x);
    vezes_2(UM.mais(exp_menos_1(r)), k)
}
/// `exp_n` já com a potência aplicada; só para expoentes médios.
fn exp_d(x: D) -> D {
    let r = exp_n(x);
    if r.e < -1000 {
        return ZERO;
    }
    r.v.escala(potencia_2(r.e))
}
fn expm1_n(x: D) -> R {
    if x.0.abs() < 0.35 {
        return exp_menos_1(x).into();
    }
    if x.0 > 100.0 {
        return exp_n(x);
    }
    if x.0 < -100.0 {
        return D(-1.0, 1e-20).into();
    }
    exp_d(x).menos(UM).into()
}
/// Logaritmo de `2 atanh(s)`, para `s` pequeno.
fn dobro_atanh(s: D) -> D {
    let q = s.vezes(s);
    let mut t = INV_IMPAR[22];
    for c in INV_IMPAR[..22].iter().rev() {
        t = t.vezes(q).mais(*c);
    }
    t.vezes(s).escala(2.0)
}
fn log_n(x: D) -> D {
    let (m, mut k) = separar(x.0);
    if m > core::f64::consts::SQRT_2 {
        k += 1;
    }
    // Em duas partes: a potência sozinha pode passar do limite.
    let volta = |v: f64| escalar(v, -k);
    let m = D(volta(x.0), volta(x.1));
    if m.0 == 1.0 && m.1 == 0.0 {
        return vezes2(k as f64, LN2.0).mais(vezes2(k as f64, LN2.1));
    }
    let l = dobro_atanh(m.menos(UM).sobre(m.mais(UM)));
    if k == 0 {
        return l;
    }
    let k = k as f64;
    vezes2(k, LN2.0).mais(vezes2(k, LN2.1)).mais(l)
}
/// `ln(1 + x)`.
fn log1p_n(x: D) -> D {
    if x.0.abs() < 0.25 {
        return dobro_atanh(x.sobre(x.mais(D::de(2.0))));
    }
    log_n(x.mais(UM))
}
fn inteiro_perto(x: f64) -> f64 {
    const M: f64 = 6_755_399_441_055_744.0;
    if x.abs() > 2e9 {
        return x;
    }
    (core::hint::black_box(x) + M) - M
}

/// `x = q pi/2 + r`, com `r` entre -pi/4 e pi/4. Devolve `q` módulo 4.
fn tirar_meio_pi(x: f64) -> (u32, D) {
    if x.abs() < 0.785 {
        return (0, D::de(x));
    }
    // x = m 2^e, com m inteiro. Só interessam os bits de 2/pi que não viram múltiplos de 4.
    let (f, k) = separar(x.abs());
    let m = f.to_bits() & ((1 << 52) - 1) | 1 << 52;
    let e = k - 52;
    let primeiro = (e - 2).max(0) as usize; // quantos bits pular
    let palavra = |i: usize| {
        let (p, b) = ((primeiro + 64 * i) / 64, (primeiro + 64 * i) % 64);
        let ler = |p: usize| DOIS_SOBRE_PI.get(p).copied().unwrap_or(0);
        if b == 0 {
            ler(p)
        } else {
            ler(p) << b | ler(p + 1) >> (64 - b)
        }
    };
    // Produto de m por 320 bits, da palavra mais alta para a mais baixa.
    let mut t = [0u64; 6];
    let mut vai = 0u128;
    for i in (0..5).rev() {
        let p = m as u128 * palavra(i) as u128 + vai;
        t[i + 1] = p as u64;
        vai = p >> 64;
    }
    t[0] = vai as u64;
    // O valor é t * 2^(e - primeiro - 320): a vírgula fica `virgula` bits depois do começo de t.
    let virgula = (384 - 320 + e - primeiro as i32) as usize;
    let bits = |de: usize| {
        let (p, b) = (de / 64, de % 64);
        let ler = |p: usize| t.get(p).copied().unwrap_or(0);
        if b == 0 {
            ler(p)
        } else {
            ler(p) << b | ler(p + 1) >> (64 - b)
        }
    };
    let mut q = (bits(virgula - 2) >> 62) as u32;
    let mut f = [
        bits(virgula),
        bits(virgula + 64),
        bits(virgula + 128),
        bits(virgula + 192),
    ];
    let negativo = f[0] >> 63 == 1;
    if negativo {
        q += 1;
        let mut sobe = true;
        for w in f.iter_mut().rev() {
            let (v, s) = (!*w).overflowing_add(sobe as u64);
            *w = v;
            sobe = s;
        }
    }
    // Soma as palavras de 32 em 32 bits, da menor para a maior.
    let mut r = ZERO;
    for (i, w) in f.iter().enumerate().rev() {
        let peso = potencia_2(-64 * (i as i32 + 1));
        r = r
            .mais(D::de((*w & 0xffff_ffff) as f64 * peso))
            .mais(D::de((*w >> 32) as f64 * 4_294_967_296.0 * peso));
    }
    let mut r = r.vezes(MEIO_PI);
    if negativo != (x < 0.0) {
        r = r.neg();
    }
    if x < 0.0 {
        q = 4 - q % 4;
    }
    (q % 4, r)
}
fn seno_n(r: D) -> D {
    let q = r.vezes(r).neg();
    let mut s = INV_FAT[27];
    for i in (1..27).step_by(2).rev() {
        s = s.vezes(q).mais(INV_FAT[i]);
    }
    s.vezes(r)
}
fn cosseno_n(r: D) -> D {
    let q = r.vezes(r).neg();
    let mut s = INV_FAT[28];
    for i in (0..28).step_by(2).rev() {
        s = s.vezes(q).mais(INV_FAT[i]);
    }
    s
}
/// Seno e cosseno de `q pi/2 + r`.
fn seno_cosseno((q, r): (u32, D)) -> (D, D) {
    let (s, c) = (seno_n(r), cosseno_n(r));
    match q {
        0 => (s, c),
        1 => (c, s.neg()),
        2 => (s.neg(), c.neg()),
        _ => (c.neg(), s),
    }
}
/// Ângulo do ponto, com `x` e `y` finitos e não ambos zero, de tamanhos parecidos com 1.
fn angulo(y: D, x: D) -> D {
    // Para o lado direito e o primeiro oitavo; depois desfaz.
    if y.0 < 0.0 || y.0 == 0.0 && y.0.is_sign_negative() {
        return angulo(y.neg(), x).neg();
    }
    if x.0 < 0.0 {
        return PI.menos(angulo(y, x.neg()));
    }
    if y.0 > x.0 {
        return MEIO_PI.menos(angulo(x, y));
    }
    let t = y.sobre(x);
    if t.0 < 1e-5 {
        let q = t.vezes(t).neg();
        let mut s = INV_IMPAR[4];
        for c in INV_IMPAR[..4].iter().rev() {
            s = s.vezes(q).mais(*c);
        }
        return s.vezes(t);
    }
    // Uma aproximação e uma correção: o erro ao cubo já some.
    let a = arco_rapido(t.0);
    let (s, c) = (seno_n(D::de(a)), cosseno_n(D::de(a)));
    let d = t.vezes(c).menos(s).sobre(c.mais(t.vezes(s)));
    D::de(a).mais(d.menos(d.vezes(d).vezes(d).vezes(INV_IMPAR[1])))
}
/// Arco tangente de `t` entre 0 e 1, com uns 12 algarismos.
fn arco_rapido(t: f64) -> f64 {
    let meio = |t: f64| t / (1.0 + raiz_simples(1.0 + t * t));
    let u = meio(meio(meio(t)));
    let q = u * u;
    8.0 * u * (1.0 - q * (1.0 / 3.0 - q * (0.2 - q * (1.0 / 7.0 - q * (1.0 / 9.0 - q / 11.0)))))
}
/// `raiz(1 - x²)`.
fn cateto(x: f64) -> D {
    soma2(1.0, -x).vezes(soma2(1.0, x)).raiz()
}

fn potencia_inteira(b: D, n: u32) -> D {
    let (mut r, mut b, mut n) = (UM, b, n);
    while n > 0 {
        if n & 1 == 1 {
            r = r.vezes(b);
        }
        b = b.vezes(b);
        n >>= 1;
    }
    r
}
/// `x^y` com `x` positivo e finito e `y` finito.
fn potencia_n(x: f64, y: f64) -> R {
    let (m, k) = separar(x);
    if y.abs() <= 64.0 && y == inteiro_perto(y) {
        let n = y.abs() as u32;
        let p = potencia_inteira(D::de(m), n);
        let k = k * y as i32;
        return if y < 0.0 {
            vezes_2(UM.sobre(p), k)
        } else {
            vezes_2(p, k)
        };
    }
    let l = log_n(D::de(x));
    if (l.0 * y).abs() > 1500.0 {
        return exp_n(D::de(l.0 * y));
    }
    let p = vezes2(l.0, y);
    exp_n(soma_ord(p.0, p.1 + l.1 * y))
}
fn e_inteiro(x: f64) -> bool {
    x.is_finite() && (x.abs() >= 4_503_599_627_370_496.0 || cortar(x) == x)
}
fn e_impar(x: f64) -> bool {
    e_inteiro(x) && x.abs() < 9_007_199_254_740_992.0 && (x.abs() as u64) & 1 == 1
}

/// `seno(pi x)`.
fn seno_pi(x: f64) -> D {
    let x = resto(x, 2.0);
    let q = inteiro_perto(x * 2.0);
    let r = PI.vezes(D::de(x - q * 0.5));
    seno_cosseno(((q as i32).rem_euclid(4) as u32, r)).0
}
/// `ln |Gama(x)|` para `x` positivo.
fn lgama_pos(x: f64) -> D {
    for centro in [1.0, 2.0] {
        let z = x - centro;
        if z.abs() < 0.01 {
            let mut s = ZERO;
            for c in ZETA[..16].iter().rev() {
                s = s.mais(*c).vezes(D::de(-z));
            }
            let g = s.mais(GAMA).vezes(D::de(-z));
            return if centro == 2.0 {
                g.mais(log1p_n(D::de(z)))
            } else {
                g
            };
        }
    }

    let mut produto = UM;
    let mut expoente = 0;
    let mut y = D::de(x);
    while y.0 < 32.0 {
        produto = produto.vezes(y);
        let (_, k) = separar(produto.0);
        produto = D(escalar(produto.0, -k), escalar(produto.1, -k));
        expoente += k;
        y = y.mais(UM);
    }
    let i = UM.sobre(y);
    let q = i.vezes(i);
    let mut s = STIRLING[15];
    for c in STIRLING[..15].iter().rev() {
        s = s.vezes(q).mais(*c);
    }
    let g = y
        .menos(D::de(0.5))
        .vezes(log_n(y))
        .menos(y)
        .mais(MEIO_LN_2PI)
        .mais(s.vezes(i));
    if x >= 32.0 {
        return g;
    }
    let k = expoente as f64;
    g.menos(log_n(produto))
        .menos(vezes2(k, LN2.0).mais(vezes2(k, LN2.1)))
}
fn gama_n(x: f64) -> R {
    if x == 0.0 {
        return polo(if x.is_sign_negative() { -1.0 } else { 1.0 });
    }
    if x < 0.0 && e_inteiro(x) {
        return FORA;
    }
    if x.abs() < 1e-20 {
        let (m, k) = separar(x);
        return vezes_2(
            UM.sobre(D::de(m)).menos(GAMA.vezes(D::de(escalar(m, k)))),
            -k,
        );
    }
    if x > 200.0 {
        return vezes_2(D(1.0, 1e-20), 3000);
    }
    if x > 0.0 && e_inteiro(x) {
        let mut p = UM;
        for i in 2..x as u32 {
            p = p.vezes(D::de(i as f64));
        }
        return p.into();
    }
    if x > 0.0 {
        return exp_n(lgama_pos(x));
    }
    // Medido: o Windows devolve zero já aqui, embora o valor ainda coubesse.
    if x < -174.0 {
        let s = seno_pi(x).0;
        return R {
            v: D(if s > 0.0 { 1.0 } else { -1.0 }, 1e-20),
            e: -3000,
            erro: Erro::ZeroConta,
        };
    }
    // Reflexão: Gama(x) = -pi / (x seno(pi x) Gama(-x)).
    let g = exp_n(lgama_pos(-x).neg());
    let v = PI.sobre(seno_pi(x).vezes(D::de(-x))).vezes(g.v);
    R {
        v,
        e: g.e,
        erro: Erro::Gama,
    }
}
fn lgama_n(x: f64) -> R {
    if x == 0.0 || x < 0.0 && e_inteiro(x) {
        return polo(1.0);
    }
    if x.abs() < 1e-20 {
        return log_n(D::de(x.abs())).neg().into();
    }
    if x > 1e25 {
        let (m, k) = separar(x);
        return vezes_2(log_n(D::de(x)).menos(UM).vezes(D::de(m)), k);
    }
    if x > 0.0 {
        return lgama_pos(x).into();
    }
    let s = seno_pi(x).vezes(D::de(x));
    LN_PI
        .menos(log_n(D(s.0.abs(), if s.0 < 0.0 { -s.1 } else { s.1 })))
        .menos(lgama_pos(-x))
        .into()
}

/// `erf` pela série, para valores pequenos.
fn erf_n(x: f64) -> D {
    let q = vezes2(x, x);
    let mut t = D::de(x);
    let mut s = t;
    let mut n = 1.0;
    while t.0.abs() > s.0.abs() * 1e-34 {
        t = t.vezes(q).escala(2.0).sobre(D::de(2.0 * n + 1.0));
        s = s.mais(t);
        n += 1.0;
    }
    s.vezes(exp_d(q.neg())).vezes(INV_RAIZ_PI).escala(2.0)
}
/// `1 - erf`, para `x` a partir de 2,5, por fração contínua.
fn erfc_n(x: f64) -> R {
    if x > 30.0 {
        return R {
            v: D(1.0, 1e-20),
            e: -3000,
            erro: Erro::ZeroConta,
        };
    }
    let mut n = (900.0 / (x * x)) as i32 + 20;
    let mut f = D::de(x);
    while n > 0 {
        f = D::de(x).mais(D::de(n as f64 * 0.5).sobre(f));
        n -= 1;
    }
    let e = exp_n(vezes2(x, x).neg());
    R {
        v: e.v.vezes(INV_RAIZ_PI).sobre(f),
        e: e.e,
        erro: Erro::ZeroConta,
    }
}

// Bessel

/// `J_n(x)` pela série; `x` até uns 25.
fn bessel_serie(n: u32, x: f64) -> D {
    let q = vezes2(x * 0.5, x * 0.5).neg();
    let mut t = UM;
    for i in 1..=n {
        t = t.vezes(D::de(x * 0.5)).sobre(D::de(i as f64));
    }
    let (mut s, mut k) = (t, 1.0);
    while t.0.abs() > 1e-33 * s.0.abs() && k < 400.0 || k < x {
        t = t.vezes(q).sobre(D::de(k * (k + n as f64)));
        s = s.mais(t);
        k += 1.0;
    }
    s
}
/// `J_n` e `Y_n`, com `n` 0 ou 1, para `x` grande.
fn bessel_longe(n: u32, x: f64) -> (D, D) {
    if x > 1e100 {
        // Só o ângulo e o tamanho importam; a conta do tamanho é feita mais perto de 1.
        let (_, k) = separar(x);
        let k = k & !1;
        let (s, c) = seno_cosseno(tirar_meio_pi(x));
        let (s, c) = if n == 0 { (s, c) } else { (c.neg(), s) };
        // Medido: daqui para cima o Windows devolve zero, só com o sinal certo.
        if x > f64::MAX / PI.0 {
            return (D::de(0.0 * s.mais(c).0), D::de(0.0 * s.menos(c).0));
        }
        let f = UM
            .sobre(PI.vezes(D::de(escalar(x, -k))).raiz())
            .escala(potencia_2(-k / 2));
        return (s.mais(c).vezes(f), s.menos(c).vezes(f));
    }
    let mu = 4.0 * (n * n) as f64;
    let (mut p, mut q, mut t) = (UM, ZERO, UM);
    for k in 1..60u32 {
        let impar = (2 * k - 1) as f64;
        let novo = t
            .vezes(D::de(mu - impar * impar))
            .sobre(vezes2(k as f64 * 8.0, x));
        if novo.0.abs() > t.0.abs() || novo.0.abs() < 1e-33 {
            break;
        }
        t = novo;
        match k % 4 {
            1 => q = q.mais(t),
            2 => p = p.menos(t),
            3 => q = q.menos(t),
            _ => p = p.mais(t),
        }
    }
    // Ângulo x - n pi/2 - pi/4.
    let (s, c) = seno_cosseno(tirar_meio_pi(x));
    let (s, c) = if n == 0 { (s, c) } else { (c.neg(), s) };
    let (sm, cm) = (s.menos(c), s.mais(c)); // sem dividir por raiz de 2
    let f = UM.sobre(PI.vezes(D::de(x)).raiz());
    (
        p.vezes(cm).menos(q.vezes(sm)).vezes(f),
        p.vezes(sm).mais(q.vezes(cm)).vezes(f),
    )
}
fn bessel_j(n: i32, x: f64) -> D {
    if x < 0.0 {
        let v = bessel_j(n, -x);
        return if n & 1 == 1 { v.neg() } else { v };
    }
    if n < 0 {
        let v = bessel_j(n.saturating_neg(), x);
        return if n & 1 == 1 { v.neg() } else { v };
    }
    let m = n as u32;
    if x == 0.0 {
        return if n == 0 { UM } else { ZERO };
    }
    if x < 25.0 {
        return if m > 500 { ZERO } else { bessel_serie(m, x) };
    }
    if m < 2 {
        return bessel_longe(m, x).0;
    }
    let (mut a, mut b) = (bessel_longe(0, x).0, bessel_longe(1, x).0);
    if m as f64 <= x {
        for k in 1..m {
            let c = b.vezes(D::de(2.0 * k as f64)).sobre(D::de(x)).menos(a);
            a = b;
            b = c;
        }
        return b;
    }
    // Para trás, a partir de uma ordem bem alta, e depois acerta a escala.
    let topo = m + 60 + (40.0 * m as f64) as u32 / 100 + raiz_simples(40.0 * m as f64) as u32;
    let (mut acima, mut aqui, mut achado) = (ZERO, D::de(1e-250), ZERO);
    for k in (1..=topo).rev() {
        let abaixo = aqui
            .vezes(D::de(2.0 * k as f64))
            .sobre(D::de(x))
            .menos(acima);
        acima = aqui;
        aqui = abaixo;
        if k - 1 == m {
            achado = aqui;
        }
        if aqui.0.abs() > 1e200 {
            let s = potencia_2(-800);
            aqui = aqui.escala(s);
            acima = acima.escala(s);
            achado = achado.escala(s);
        }
    }
    if a.0.abs() > b.0.abs() {
        achado.vezes(a).sobre(aqui)
    } else {
        achado.vezes(b).sobre(acima)
    }
}
fn bessel_y01(n: u32, x: f64) -> D {
    if x >= 25.0 {
        return bessel_longe(n, x).1;
    }
    // Medido: o Windows passa pelo inverso de `x`, e estoura quando ele estoura.
    if n == 1 && 1.0 / x == f64::INFINITY {
        return D::de(f64::NEG_INFINITY);
    }
    if n == 1 && x < 1e-100 {
        // Numa escala maior, para o resto da divisão não se perder.
        let e = potencia_2(340);
        return D::de(-2.0).sobre(PI).sobre(D::de(x * e)).escala(e);
    }
    let q = vezes2(x * 0.5, x * 0.5).neg();
    let l = log_n(D::de(x)).menos(LN2).mais(GAMA);
    let j = bessel_serie(n, x);
    let (mut t, mut h, mut s, mut k) = (UM, ZERO, ZERO, 1.0);
    if n == 1 {
        t = D::de(x * 0.5);
        s = t;
    }
    while k < 300.0 && (k < x + 2.0 || t.0.abs() > 1e-36 * s.0.abs()) {
        t = t.vezes(q).sobre(D::de(k * (k + n as f64)));
        h = h.mais(UM.sobre(D::de(k)));
        let peso = if n == 0 {
            h.escala(2.0)
        } else {
            h.escala(2.0).mais(UM.sobre(D::de(k + 1.0)))
        };
        s = s.mais(t.vezes(peso));
        k += 1.0;
    }
    let v = l.vezes(j).escala(2.0).menos(s);
    let v = if n == 1 {
        v.menos(D::de(2.0).sobre(D::de(x)))
    } else {
        v
    };
    v.sobre(PI)
}
fn bessel_y(n: i32, x: f64) -> D {
    if n < 0 {
        let v = bessel_y(n.saturating_neg(), x);
        return if n & 1 == 1 { v.neg() } else { v };
    }
    if n < 2 {
        return bessel_y01(n as u32, x);
    }
    // Numa escala menor, para as contas do meio não passarem do limite.
    let folga = potencia_2(-200);
    let (mut a, mut b) = (
        bessel_y01(0, x).escala(folga),
        bessel_y01(1, x).escala(folga),
    );
    for k in 1..n {
        let c = b.vezes(D::de(2.0 * k as f64)).sobre(D::de(x)).menos(a);
        a = b;
        b = c;
        if !(b.0.abs() < 1e290) {
            break;
        }
    }
    let v = b.escala(1.0 / folga);
    if v.0.abs() < 1e307 {
        return v;
    }
    let primeira = primeiro_estouro(n, x);
    if v.0.is_finite() && n < primeira {
        return v;
    }
    // Medido: a recorrência do Windows estoura e, duas ordens depois, dá infinito menos infinito.
    // `y1` infinito conta como a ordem 1.
    D::de(if n >= primeira + 2 {
        f64::NAN
    } else {
        f64::NEG_INFINITY
    })
}
/// Menor ordem, até `n`, em que `y` estoura.
fn primeiro_estouro(n: i32, x: f64) -> i32 {
    let (mut a, mut b) = (bessel_y01(0, x).0, bessel_y01(1, x).0);
    let mut k = 1;
    while b.is_finite() {
        if k == n {
            return i32::MAX - 2;
        }
        (a, b) = (b, 2.0 * k as f64 / x * b - a);
        k += 1;
    }
    k
}
/// Medido: para ordens acima de `x`, o Windows desce da ordem `n - 1` até a 0 a partir de 1. Se a
/// conta estoura no fim, o resultado é 0; se estoura antes, NaN.
fn descida(n: u32, x: f64) -> f64 {
    // Partida: a razão entre as ordens `n` e `n - 1`.
    let razao = (n..n + 60)
        .rev()
        .fold(0.0, |r, k| 1.0 / (2.0 * k as f64 / x - r));
    let (mut a, mut b) = (razao, 1.0);
    for k in (1..n).rev() {
        // A ordem das contas importa: o produto pode estourar antes da divisão.
        (a, b) = (b, 2.0 * k as f64 * b / x - a);
        if b.is_nan() {
            break;
        }
    }
    b
}

/// Recorrência que terminou em infinito menos infinito: NaN sem `errno`.
fn bessel_perdido() -> f64 {
    por_modo(ler_modo() | F_INVALIDO | F_EXCESSO | F_INEXATO);
    f64::from_bits(0xfff8 << 48)
}
/// Excesso em Bessel levanta o sinal, mas não anota erro.
fn bessel_fim(x: f64, v: f64) -> f64 {
    if x.is_finite() && x != 0.0 && !v.is_nan() && (v.is_infinite() || x.abs() > f64::MAX / PI.0) {
        por_modo(ler_modo() | F_EXCESSO | F_INEXATO);
    }
    v
}

// Funções exportadas

/// Gera as versões dupla, simples e longa de uma função de um argumento.
/// Se um NaN sinalizador levanta "inválido" na função. A maioria fica calada, e isso muda com o tamanho.
fn avisa_nan(nome: &str, tamanho: usize) -> bool {
    match nome {
        "exp2" => true,
        "pow" => tamanho == 8,
        "atan" | "sinh" | "cosh" | "log2" | "atan2" => tamanho == 4,
        _ => false,
    }
}
/// `hypot` com NaN: na versão dupla o infinito cala o sinalizador, e o quadrado do outro ainda pode estourar.
fn avisos_do_hypot<T: Real>(x: T, y: T) {
    if size_of::<T>() == 4 || !(x.e_inf() || y.e_inf()) {
        x.sinalizar();
        y.sinalizar();
    }
    let limite = potencia_2(if size_of::<T>() == 4 { 64 } else { 512 });
    let estoura =
        |v: T| !v.e_nan() && !v.e_inf() && core::hint::black_box(v).largo().abs() >= limite;
    if estoura(x) || estoura(y) {
        por_modo(ler_modo() | F_EXCESSO | F_INEXATO);
    }
}
macro_rules! um {
    ($antigo:literal: $($d:ident $f:ident $($l:ident)? = |$x:ident| $c:expr;)*) => { $(
        #[no_mangle] pub unsafe extern "C-unwind" fn $d($x: f64) -> f64 { um!(@ $antigo $d $x $c) }
        #[no_mangle] pub unsafe extern "C-unwind" fn $f($x: f32) -> f32 { um!(@ $antigo $d $x $c) }
        $(#[no_mangle] pub unsafe extern "C-unwind" fn $l(x: f64) -> f64 { $d(x) })?
    )* };
    (@ $antigo:literal $d:ident $x:ident $c:expr) => {{
        if $x.e_nan() { if avisa_nan(stringify!($d), size_of_val(&$x)) { $x.sinalizar(); } return if $antigo { $x.quieto() } else { $x }; }
        let $x = $x.largo();
        let j = Jeito { nome: concat!(stringify!($d), "\0").as_ptr(), antigo: $antigo };
        contar(j, $x, 0.0, || { let r: R = $c.into(); r })
    }};
}
fn sinal_de(x: f64, v: D) -> D {
    if x.is_sign_negative() {
        v.neg()
    } else {
        v
    }
}
um! { true:
    sin sinf = |x| if x.is_infinite() { FORA } else if x == 0.0 { x.into() } else { R::from(seno_cosseno(tirar_meio_pi(x)).0) };
    cos cosf = |x| if x.is_infinite() { FORA } else { R::from(seno_cosseno(tirar_meio_pi(x)).1) };
    tan tanf = |x| if x.is_infinite() { FORA } else if x == 0.0 { x.into() } else { let (s, c) = seno_cosseno(tirar_meio_pi(x)); R::from(s.sobre(c)) };
    asin asinf = |x| if x.abs() > 1.0 { FORA } else if x.abs() < 1e-150 { x.into() } else { R::from(angulo(D::de(x), cateto(x))) };
    acos acosf = |x| if x.abs() > 1.0 { FORA } else if x == 1.0 { 0.0.into() } else { R::from(angulo(cateto(x), D::de(x))) };
    atan atanf = |x| if x.is_infinite() || x.abs() > 1e300 { R::from(sinal_de(x, MEIO_PI)) } else if x.abs() < 1e-150 { x.into() } else { R::from(angulo(D::de(x), UM)) };
    sinh sinhf = |x| {
        let a = x.abs();
        if x.is_infinite() || a < 1e-150 { x.into() } else if a > 40.0 { let r = exp_n(D::de(a)); vezes_2(sinal_de(x, r.v), r.e - 1) }
        else { let e = expm1_n(D::de(a)).v; R::from(sinal_de(x, e.mais(e.sobre(e.mais(UM))).escala(0.5))) }
    };
    cosh coshf = |x| {
        let a = x.abs();
        if x.is_infinite() { a.into() } else if a > 40.0 { let r = exp_n(D::de(a)); vezes_2(r.v, r.e - 1) }
        else { let e = exp_d(D::de(a)); R::from(e.mais(UM.sobre(e)).escala(0.5)) }
    };
    tanh tanhf = |x| {
        let a = x.abs();
        if a > 40.0 { R::from(if x < 0.0 { -1.0 } else { 1.0 }) } else if a < 1e-150 { x.into() }
        else { let e = expm1_n(D::de(2.0 * a)).v; R::from(sinal_de(x, e.sobre(e.mais(D::de(2.0))))) }
    };
    exp expf = |x| if x.is_infinite() { (if x > 0.0 { x } else { 0.0 }).into() } else { exp_n(D::de(x)) };
    log logf = |x| if x == 0.0 { polo(-1.0) } else if x < 0.0 { FORA } else if x.is_infinite() { x.into() } else { R::from(log_n(D::de(x))) };
    log10 log10f = |x| if x == 0.0 { polo(-1.0) } else if x < 0.0 { FORA } else if x.is_infinite() { x.into() } else { R::from(log_n(D::de(x)).vezes(INV_LN10)) };
    exp2 exp2f exp2l = |x| if x.is_infinite() { (if x > 0.0 { x } else { 0.0 }).into() } else if x.abs() > 2000.0 { vezes_2(UM, if x > 0.0 { 3000 } else { -3000 }) }
        else { let k = inteiro_perto(x); vezes_2(exp_n(LN2.vezes(D::de(x - k))).v, k as i32) };
    log2 log2f log2l = |x| if x == 0.0 { polo(-1.0) } else if x < 0.0 { FORA } else if x.is_infinite() { x.into() }
        else { let (m, k) = separar(x); let (m, k) = if m > 1.5 { (m * 0.5, k + 1) } else { (m, k) }; R::from(log_n(D::de(m)).vezes(INV_LN2).mais(D::de(k as f64))) };
}
um! { false:
    asinh asinhf asinhl = |x| {
        let a = x.abs();
        if x.is_infinite() || a < 1e-150 { x.into() }
        else if a > 1e9 { R::from(sinal_de(x, log_n(D::de(a)).mais(LN2).mais(D::de(0.25 / a / a)))) }
        else { let q = vezes2(a, a); R::from(sinal_de(x, log1p_n(D::de(a).mais(q.sobre(UM.mais(q.mais(UM).raiz())))))) }
    };
    acosh acoshf acoshl = |x| {
        if x < 1.0 { FORA } else if x.is_infinite() { x.into() } else if x == 1.0 { 0.0.into() }
        else if x > 1e9 { R::from(log_n(D::de(x)).mais(LN2).menos(D::de(0.25 / x / x))) }
        else { let t = soma2(x, -1.0); R::from(log1p_n(t.mais(t.vezes(t).mais(t.escala(2.0)).raiz()))) }
    };
    atanh atanhf atanhl = |x| {
        if x.abs() > 1.0 { FORA } else if x.abs() == 1.0 { polo(x) } else if x.abs() < 1e-150 { x.into() }
        else { R::from(log1p_n(D::de(2.0 * x).sobre(soma2(1.0, -x))).escala(0.5)) }
    };
    expm1 expm1f expm1l = |x| if x.is_infinite() { (if x > 0.0 { x } else { -1.0 }).into() } else if x.abs() < 1e-150 { x.into() } else { expm1_n(D::de(x)) };
    log1p log1pf log1pl = |x| if x == -1.0 { polo(-1.0) } else if x < -1.0 { FORA } else if x.is_infinite() || x.abs() < 1e-150 { x.into() } else if x > 1e18 { R::from(log_n(D::de(x)).mais(D::de(1.0 / x))) } else { R::from(log1p_n(D::de(x))) };
    cbrt cbrtf cbrtl = |x| if x == 0.0 || x.is_infinite() { x.into() } else { let r = exp_n(log_n(D::de(x.abs())).vezes(INV_IMPAR[1])); vezes_2(sinal_de(x, r.v), r.e) };
    erf erff erfl = |x| if x == 0.0 { x.into() } else if x.abs() > 7.0 { x.signum().into() } else if x.abs() < 1e-150 { vezes_2(vezes2(escalar(x, 200), INV_RAIZ_PI.0).mais(D::de(escalar(x, 200) * INV_RAIZ_PI.1)), -199) }
        else if x.abs() < 2.5 { R::from(erf_n(x)) } else { let r = erfc_n(x.abs()); R::from(sinal_de(x, UM.menos(r.v.escala(potencia_2(r.e))))) };
    erfc erfcf erfcl = |x| if x == f64::INFINITY { 0.0.into() } else if x < -7.0 { 2.0.into() } else if x == 0.0 { 1.0.into() } else if x.abs() < 1e-150 { D(1.0, -1e-60).into() }
        else if x.abs() < 2.5 { R::from(UM.menos(erf_n(x))) } else if x > 0.0 { erfc_n(x) } else { let r = erfc_n(-x); R::from(D::de(2.0).menos(r.v.escala(potencia_2(r.e)))) };
    tgamma tgammaf tgammal = |x| if x == f64::INFINITY { x.into() } else if x.is_infinite() { FORA } else { gama_n(x) };
    lgamma lgammaf lgammal = |x| if x.is_infinite() { f64::INFINITY.into() } else { lgama_n(x) };
    logb logbf logbl = |x| if x == 0.0 { polo(-1.0) } else if x.is_infinite() { f64::INFINITY.into() } else { R::from(separar(x).1 as f64) };
}

/// Funções de dois argumentos. Os NaN são tratados pela própria função.
macro_rules! dois {
    ($antigo:literal: $($d:ident $f:ident $($l:ident)? = |$x:ident, $y:ident| nan $n:expr; $c:expr;)*) => { $(
        #[no_mangle] pub unsafe extern "C-unwind" fn $d($x: f64, $y: f64) -> f64 { dois!(@ $antigo $d $x $y $n; $c) }
        #[no_mangle] pub unsafe extern "C-unwind" fn $f($x: f32, $y: f32) -> f32 { dois!(@ $antigo $d $x $y $n; $c) }
        $(#[no_mangle] pub unsafe extern "C-unwind" fn $l(x: f64, y: f64) -> f64 { $d(x, y) })?
    )* };
    (@ $antigo:literal $d:ident $x:ident $y:ident $n:expr; $c:expr) => {{
        if $x.e_nan() || $y.e_nan() {
            let modo = ler_modo();
            let r = core::hint::black_box($n);
            por_modo(modo);
            if stringify!($d) == "hypot" { avisos_do_hypot($x, $y); }
            else if avisa_nan(stringify!($d), size_of_val(&$x)) { $x.sinalizar(); $y.sinalizar(); }
            return r;
        }
        let ($x, $y) = ($x.largo(), $y.largo());
        let j = Jeito { nome: concat!(stringify!($d), "\0").as_ptr(), antigo: $antigo };
        contar(j, $x, $y, || { let r: R = $c.into(); r })
    }};
}
/// Um dos dois é NaN: o primeiro ganha, já sem sinalização.
fn nan_de<T: Real>(x: T, y: T) -> T {
    nan_cru(x, y).quieto()
}
/// `nan_de` sem tirar a sinalização.
fn nan_cru<T: Real>(x: T, y: T) -> T {
    if x.e_nan() {
        x
    } else {
        y
    }
}
/// Expoente zero ou base um dão um, menos quando o outro é um NaN sinalizador.
fn nan_da_potencia<T: Real>(x: T, y: T) -> T {
    let dupla = size_of::<T>() == 8;
    if y.e_zero() {
        return if !e_sinalizador(x.largo_cru()) {
            T::de(1.0)
        } else if dupla || !x.largo().is_sign_negative() {
            x.quieto()
        } else {
            x.oposto().quieto()
        };
    }
    if x.largo() == 1.0 {
        if !e_sinalizador(y.largo_cru()) {
            return T::de(1.0);
        } else if !dupla {
            // O bit que tira a sinalização vai parar no número um.
            return T::de(1.5);
        }
    }
    // O NaN negativo sem conteúdo, na versão simples, dá a vez ao do expoente.
    if !dupla && y.e_nan() && x.largo_cru() == 0xfff8 << 48 {
        return y.quieto();
    }
    let r = nan_de(x, y);
    // Só na versão dupla, o expoente ímpar tira o sinal do NaN que está na base.
    if dupla && x.e_nan() && !y.e_nan() && e_impar(y.largo()) {
        cru_64(r.largo_cru() & i64::MAX as u64)
    } else {
        r
    }
}
dois! { true:
    pow powf = |x, y| nan nan_da_potencia(x, y);
        potencia(x, y);
    atan2 atan2f = |x, y| nan nan_de(y, x); arco(x, y);
}
pub trait Cru {
    fn largo_cru(self) -> u64;
}
/// Os bits de um NaN de 64 bits, sem passar por conta nenhuma.
fn cru_64<T: Real>(b: u64) -> T {
    debug_assert!(size_of::<T>() == 8);
    // SAFETY: só é chamada com `f64`, que aceita qualquer combinação de 64 bits.
    unsafe { core::mem::transmute_copy(&b) }
}
impl Cru for f64 {
    fn largo_cru(self) -> u64 {
        self.to_bits()
    }
}
impl Cru for f32 {
    fn largo_cru(self) -> u64 {
        if !self.is_nan() {
            return f64::from(self).to_bits();
        }
        // Converter tiraria a sinalização.
        let b = u64::from(self.to_bits());
        (b >> 31) << 63 | 0x7ff << 52 | (b & 0x7f_ffff) << 29
    }
}
fn e_sinalizador(b: u64) -> bool {
    b & 0x7fff << 48 >= 0x7ff0 << 48 && b & 0xf_ffff_ffff_ffff != 0 && b & 1 << 51 == 0
}
fn potencia(x: f64, y: f64) -> R {
    if y == 0.0 || x == 1.0 {
        return 1.0.into();
    }
    let negativo = x.is_sign_negative() && e_impar(y);
    let com_sinal = |v: f64| if negativo { -v } else { v };
    if x == 0.0 {
        if y > 0.0 {
            return com_sinal(0.0).into();
        }
        return if y.is_infinite() {
            f64::INFINITY.into()
        } else {
            polo(com_sinal(1.0))
        };
    }
    if y.is_infinite() {
        let a = x.abs();
        return if a == 1.0 {
            1.0
        } else if (a > 1.0) == (y > 0.0) {
            f64::INFINITY
        } else {
            0.0
        }
        .into();
    }
    if x.is_infinite() {
        return com_sinal(if y > 0.0 { f64::INFINITY } else { 0.0 }).into();
    }
    if x < 0.0 && !e_inteiro(y) {
        return FORA;
    }
    if x == -1.0 {
        return com_sinal(1.0).into();
    }
    let mut r = potencia_n(x.abs(), y);
    // Medido: abaixo de e^-1024 o zero deixa de contar como erro.
    if log_n(D::de(x.abs())).0 * y > -1024.0 {
        r.erro = Erro::ZeroContaDupla;
    }
    if negativo {
        r.v = r.v.neg();
    }
    r
}
fn arco(y: f64, x: f64) -> R {
    let vira = x.is_sign_negative();
    if y == 0.0 {
        return if vira {
            sinal_de(y, PI).into()
        } else {
            y.into()
        };
    }
    if x == 0.0 || y.is_infinite() && x.is_finite() {
        return sinal_de(y, MEIO_PI).into();
    }
    if y.is_infinite() {
        let q = MEIO_PI.escala(0.5);
        return sinal_de(y, if vira { q.mais(MEIO_PI) } else { q }).into();
    }
    if x.is_infinite() {
        return sinal_de(y, if vira { PI } else { ZERO }).into();
    }
    let ((my, ky), (mx, kx)) = (separar(y), separar(x));
    let d = ky - kx;
    if d > 110 {
        return sinal_de(y, MEIO_PI).into();
    }
    if d < -110 {
        return if vira {
            sinal_de(y, PI).into()
        } else {
            vezes_2(D::de(my).sobre(D::de(mx)), d)
        };
    }
    angulo(
        D::de(if d < 0 { my * potencia_2(d) } else { my }),
        D::de(if d > 0 { mx * potencia_2(-d) } else { mx }),
    )
    .into()
}
dois! { false:
    hypot hypotf hypotl = |x, y| nan if x.e_inf() || y.e_inf() { Real::de(f64::INFINITY) } else { nan_de(x, y) };
        hipotenusa(x, y);
    fdim fdimf fdiml = |x, y| nan nan_cru(x, y); if x > y { if x.is_infinite() || y.is_infinite() { f64::INFINITY.into() } else { soma_grande(x, -y) } } else { 0.0.into() };
}
fn soma_grande(a: f64, b: f64) -> R {
    vezes_2(soma2(a * 0.25, b * 0.25), 2)
}
fn hipotenusa(x: f64, y: f64) -> R {
    if x.is_infinite() || y.is_infinite() {
        return f64::INFINITY.into();
    }
    let (a, b) = if x.abs() > y.abs() {
        (x.abs(), y.abs())
    } else {
        (y.abs(), x.abs())
    };
    if b == 0.0 {
        return a.into();
    }
    let (_, k) = separar(a);
    let (a, b) = (escalar(a, -k), escalar(b, -k));
    vezes_2(vezes2(a, a).mais(vezes2(b, b)).raiz(), k)
}

// Restos

/// Módulos inteiros, dos bits: resto de `x` por `y` e os 31 bits baixos do quociente cortado.
fn resto_n(x: f64, y: f64) -> (f64, u32) {
    let (a, b) = (x.abs(), y.abs());
    if a < b || b.is_infinite() {
        return (a, 0);
    }
    let inteiro = |x: f64| {
        let e = (x.to_bits() >> 52) as i32;
        let m = x.to_bits() & ((1 << 52) - 1);
        if e == 0 {
            (m, 1)
        } else {
            (m | 1 << 52, e)
        }
    };
    let ((mut r, ea), (m, eb)) = (inteiro(a), inteiro(b));
    let mut q = (r / m) as u32;
    r %= m;
    let mut falta = ea - eb;
    while falta > 0 {
        let p = falta.min(11);
        r <<= p;
        q = (q << p).wrapping_add((r / m) as u32);
        r %= m;
        falta -= p;
    }
    // r * 2^(eb - 1075) é exato.
    let v = if r == 0 {
        0.0
    } else {
        escalar(r as f64, eb - 1075)
    };
    (v, q)
}
fn resto(x: f64, y: f64) -> f64 {
    let r = resto_n(x, y).0;
    if x.is_sign_negative() {
        -r
    } else {
        r
    }
}
/// Resto com o quociente mais próximo; empate vai para o par.
fn resto_perto(x: f64, y: f64) -> (f64, i32) {
    let (mut r, mut q) = resto_n(x, y);
    let b = y.abs();
    if b.is_finite() && (r > b - r || r == b - r && q & 1 == 1) {
        r -= b;
        q = q.wrapping_add(1);
    }
    let q = (q & 0x7fff_ffff) as i32;
    (
        if x.is_sign_negative() { -r } else { r },
        if x.is_sign_negative() != y.is_sign_negative() {
            -q
        } else {
            q
        },
    )
}
/// Fora do domínio nos restos: a versão simples sempre devolve o NaN negativo.
unsafe fn fora<T: Real>(x: T) -> T {
    por_modo(ler_modo() | F_INVALIDO);
    anotar(33);
    let sinal = size_of::<T>() == 4 || x.largo().is_infinite() && x.largo() < 0.0;
    T::de(f64::from_bits(if sinal {
        0xfff8 << 48
    } else {
        0x7ff8 << 48
    }))
}
/// Qual NaN sai de `fmod` e `remainder`. Em 32 bits, o primeiro, sem sinalização. Em 64 bits, o
/// segundo, como veio; `remainder` junta os bits do segundo a um NaN fixo quando algum dos dois sinaliza.
/// Só o `fmod` de 64 bits não avisa.
fn nan_do_resto<T: Real>(x: T, y: T, junta: bool) -> T {
    let simples = size_of::<T>() == 4;
    if simples || junta {
        x.sinalizar();
        y.sinalizar();
    }
    if simples {
        return nan_de(x, y);
    }
    let (a, b) = (x.largo_cru(), y.largo_cru());
    if junta && (e_sinalizador(a) || e_sinalizador(b)) {
        return cru_64(0x7ff << 52 | 1 | b);
    }
    if y.e_nan() {
        y
    } else {
        x
    }
}
unsafe fn fmod_t<T: Real>(x: T, y: T) -> T {
    if x.e_nan() || y.e_nan() {
        return if x.e_inf() && size_of::<T>() == 4 {
            fora(x)
        } else {
            nan_do_resto(x, y, false)
        };
    }
    if x.e_inf() || y.e_zero() {
        return fora(x);
    }
    T::de(resto(x.largo(), y.largo()))
}
unsafe fn remainder_t<T: Real>(x: T, y: T, q: *mut i32) -> T {
    if x.e_nan() || y.e_nan() {
        if !q.is_null() {
            *q = 0;
        } else if x.e_inf() {
            return fora(x);
        } else if size_of::<T>() == 8
            && (e_sinalizador(x.largo_cru()) || e_sinalizador(y.largo_cru()))
        {
            anotar(33);
        }
        return if q.is_null() {
            nan_do_resto(x, y, true)
        } else {
            nan_cru(x, y)
        };
    }
    if x.e_inf() || y.e_zero() {
        if q.is_null() {
            return fora(x);
        }
        *q = 0;
        fora(x);
        return T::de(f64::from_bits(0x7ff8 << 48));
    }
    let (r, n) = resto_perto(x.largo(), y.largo());
    if !q.is_null() {
        *q = n;
    }
    T::de(r)
}

// Arredondamento

fn cortar(x: f64) -> f64 {
    let e = (x.to_bits() >> 52 & 0x7ff) as i32 - 1023;
    if e >= 52 {
        return x;
    }
    if e < 0 {
        return if x.is_sign_negative() { -0.0 } else { 0.0 };
    }
    f64::from_bits(x.to_bits() & !((1u64 << (52 - e)) - 1))
}
fn chao(x: f64) -> f64 {
    let t = cortar(x);
    if t > x {
        t - 1.0
    } else {
        t
    }
}
fn teto(x: f64) -> f64 {
    let t = cortar(x);
    if t < x {
        if t == 0.0 {
            1.0
        } else {
            t + 1.0
        }
    } else {
        t
    }
}
fn perto(x: f64) -> f64 {
    let b = x.to_bits();
    let e = (b >> 52 & 0x7ff) as i32 - 1023;
    if e >= 52 {
        return x;
    }
    if e < 0 {
        return f64::from_bits(b & 1 << 63 | if e == -1 { 1f64.to_bits() } else { 0 });
    }
    cortar(f64::from_bits(b + (1 << (51 - e))))
}
/// Para inteiro, no modo de arredondamento do programa.
fn no_modo(x: f64) -> f64 {
    const M: f64 = 4_503_599_627_370_496.0;
    if x.abs() >= M || x == 0.0 {
        return x;
    }
    let m = core::hint::black_box(if x < 0.0 { -M } else { M });
    let r = core::hint::black_box(core::hint::black_box(x) + m) - m;
    if r == 0.0 {
        if x < 0.0 {
            -0.0
        } else {
            0.0
        }
    } else {
        r
    }
}
fn sem_inexato(x: f64) -> f64 {
    let m = ler_modo();
    let r = no_modo(x);
    por_modo(m);
    r
}
macro_rules! inteiras {
    ($($quieta:literal $d:ident $f:ident $($l:ident)? = $c:expr;)*) => { $(
        #[no_mangle] pub unsafe extern "C-unwind" fn $d(x: f64) -> f64 { if x.e_nan() { if $quieta { x.sinalizar(); return x.quieto(); } return x; } $c(x) }
        #[no_mangle] pub unsafe extern "C-unwind" fn $f(x: f32) -> f32 { if x.e_nan() { if $quieta { x.sinalizar(); return x.quieto(); } return x; } $c(x as f64) as f32 }
        $(#[no_mangle] pub unsafe extern "C-unwind" fn $l(x: f64) -> f64 { $d(x) })?
    )* };
}
inteiras! {
    true floor floorf = chao;
    true ceil ceilf = teto;
    true trunc truncf truncl = cortar;
    false round roundf roundl = perto;
    true rint rintf rintl = no_modo;
    true nearbyint nearbyintf nearbyintl = sem_inexato;
}
macro_rules! para_inteiro {
    ($($d:ident $f:ident $l:ident $t:ty = $c:expr;)*) => { $(
        #[no_mangle] pub unsafe extern "C-unwind" fn $d(x: f64) -> $t {
            let limite = -(<$t>::MIN as f64);
            let r = if x.is_finite() && x.abs() < 1e19 { $c(x) } else { x };
            if r >= -limite && r < limite { r as $t } else { fora(x); 0 }
        }
        #[no_mangle] pub unsafe extern "C-unwind" fn $f(x: f32) -> $t { $d(x as f64) }
        #[no_mangle] pub unsafe extern "C-unwind" fn $l(x: f64) -> $t { $d(x) }
    )* };
}
para_inteiro! {
    lround lroundf lroundl i32 = perto;
    llround llroundf llroundl i64 = perto;
    lrint lrintf lrintl i32 = no_modo;
    llrint llrintf llrintl i64 = no_modo;
}

/// `x 2^n`, com o erro de faixa.
unsafe fn escala_t<T: Real>(x: T, n: i32) -> T {
    if x.e_nan() || x.e_zero() || x.e_inf() {
        return x;
    }
    contar(
        Jeito {
            nome: c"ldexp".as_ptr().cast(),
            antigo: true,
        },
        x.largo(),
        n as f64,
        || R {
            v: D::de(x.largo()),
            e: n.clamp(-5000, 5000),
            erro: Erro::ZeroConta,
        },
    )
}
/// `ldexp` e `frexp`: o NaN sinalizador conta como erro de domínio.
unsafe fn nan_com_erro(x: f64) -> f64 {
    if x.sinaliza() {
        x.sinalizar();
        anotar(33);
    }
    x.quieto()
}
unsafe fn expoente(x: f64) -> i32 {
    if x.e_nan() {
        return i32::MAX;
    }
    if x == 0.0 {
        return i32::MIN;
    }
    if !x.is_finite() {
        return i32::MAX;
    }
    separar(x).1
}
/// Vizinho de `x` na direção de `y`.
unsafe fn vizinho<T: Real>(x: T, sobe: bool, passo: impl Fn(T, bool) -> T, minimo: f64) -> T {
    let r = passo(x, sobe);
    if r.largo().abs() < minimo {
        por_modo(ler_modo() | F_FALTA | F_INEXATO);
        anotar(ERANGE);
    } else if r.e_inf() {
        por_modo(ler_modo() | F_EXCESSO | F_INEXATO);
        anotar(ERANGE);
    }
    r
}
fn passo_64(x: f64, sobe: bool) -> f64 {
    if x == 0.0 {
        return f64::from_bits(if sobe { 1 } else { 1 << 63 | 1 });
    }
    f64::from_bits(if (x > 0.0) == sobe {
        x.to_bits() + 1
    } else {
        x.to_bits() - 1
    })
}
fn passo_32(x: f32, sobe: bool) -> f32 {
    if x == 0.0 {
        return f32::from_bits(if sobe { 1 } else { 1 << 31 | 1 });
    }
    f32::from_bits(if (x > 0.0) == sobe {
        x.to_bits() + 1
    } else {
        x.to_bits() - 1
    })
}

/// O NaN do segundo fator ganha, depois o do primeiro e o da parcela.
fn nan_do_fma<T: Real>(a: T, b: T, c: T) -> T {
    a.sinalizar();
    b.sinalizar();
    c.sinalizar();
    nan_de(b, nan_cru(a, c))
}
/// `a b + c` com um arredondamento só, no modo comum.
fn fma_n(a: f64, b: f64, c: f64) -> f64 {
    if a.e_nan() || b.e_nan() || c.e_nan() {
        return nan_do_fma(a, b, c);
    }
    let modo = ler_modo();
    por_modo(MODO_COMUM);
    let r = fma_r(a, b, c);
    let especial = !(a.is_finite() && b.is_finite() && c.is_finite());
    let sinais = if especial {
        ler_modo() & (F_INVALIDO | F_DIVISAO)
    } else if r.is_infinite() {
        F_EXCESSO | F_INEXATO
    } else {
        0
    };
    por_modo(modo | sinais);
    r
}
fn fma_r(a: f64, b: f64, c: f64) -> f64 {
    if a.is_finite() && b.is_finite() && c.is_infinite() {
        return c; // o produto pode passar do maior número, mas não é infinito
    }
    if !(a.is_finite() && b.is_finite() && c.is_finite()) || a == 0.0 || b == 0.0 {
        return core::hint::black_box(a * b) + c;
    }
    if c == 0.0 {
        let ((ma, ka), (mb, kb)) = (separar(a), separar(b));
        let p = vezes2(ma, mb);
        return f64::arredondar(p, ka + kb);
    }
    let ((ma, ka), (mb, kb), (mc, kc)) = (separar(a), separar(b), separar(c));
    let p = vezes2(ma, mb);
    let (kp, d) = (ka + kb, kc - ka - kb);
    if d > 120 {
        return f64::arredondar(D(mc, if p.0 > 0.0 { 1e-25 } else { -1e-25 }), kc);
    }
    if d < -120 {
        let s = if mc > 0.0 { 1e-40 } else { -1e-40 };
        return f64::arredondar_exato(p.0, if p.1 == 0.0 { s } else { impar(D(p.1, s)) }, kp);
    }
    // Soma exata de três parcelas, da menor para a maior, com o resto preso no último bit.
    let c = mc * potencia_2(d);
    let (u, v) = (soma2(p.1, c), p.0);
    let s = soma2(v, u.0);
    let t = soma2(s.1, u.1);
    let r = soma2(s.0, t.0);
    let baixo = impar(soma2(r.1, t.1));
    f64::arredondar_exato(r.0, baixo, kp)
}
trait Exato {
    fn arredondar_exato(alto: f64, baixo: f64, e: i32) -> f64;
}
impl Exato for f64 {
    /// `alto + baixo` com `baixo` já ímpar: uma soma comum acerta, salvo abaixo do menor normal.
    fn arredondar_exato(alto: f64, baixo: f64, e: i32) -> f64 {
        let s = soma2(alto, baixo);
        if s.0 == 0.0 {
            return s.0;
        }
        if separar(s.0).1 + e < -1022 {
            return escalar(impar(s), e);
        }
        escalar(s.0, e)
    }
}

api! {
    fn sqrt(x: f64) -> f64 {
        if x.e_nan() { return x.quieto(); }
        if x < 0.0 { por_modo(ler_modo() | F_INVALIDO); return erro(Jeito { nome: c"sqrt".as_ptr().cast(), antigo: true }, x, 0.0, 1, f64::from_bits(0xfff8 << 48), 33); }
        raiz_simples(x)
    }
    fn sqrtf(x: f32) -> f32 {
        if x.e_nan() { return x.quieto(); }
        if x < 0.0 { return sqrt(x as f64) as f32; }
        use core::arch::x86_64::*;
        _mm_cvtss_f32(_mm_sqrt_ss(_mm_set_ss(x)))
    }
    fn fabs(x: f64) -> f64 { f64::from_bits(x.to_bits() & !(1 << 63)) }
    fn fmod(x: f64, y: f64) -> f64 { fmod_t(x, y) }
    fn fmodf(x: f32, y: f32) -> f32 { fmod_t(x, y) }
    fn remainder(x: f64, y: f64) -> f64 { remainder_t(x, y, core::ptr::null_mut()) }
    fn remainderf(x: f32, y: f32) -> f32 { remainder_t(x, y, core::ptr::null_mut()) }
    fn remainderl(x: f64, y: f64) -> f64 { remainder_t(x, y, core::ptr::null_mut()) }
    fn remquo(x: f64, y: f64, q: *mut i32) -> f64 { remainder_t(x, y, q) }
    fn remquof(x: f32, y: f32, q: *mut i32) -> f32 { remainder_t(x, y, q) }
    fn remquol(x: f64, y: f64, q: *mut i32) -> f64 { remainder_t(x, y, q) }
    fn ldexp(x: f64, n: i32) -> f64 { if x.e_nan() { return nan_com_erro(x); } escala_t(x, n) }
    fn scalbn(x: f64, n: i32) -> f64 { escala_t(x, n) }
    fn scalbnf(x: f32, n: i32) -> f32 { escala_t(x, n) }
    fn scalbnl(x: f64, n: i32) -> f64 { escala_t(x, n) }
    fn scalbln(x: f64, n: i32) -> f64 { escala_t(x, n) }
    fn scalblnf(x: f32, n: i32) -> f32 { escala_t(x, n) }
    fn scalblnl(x: f64, n: i32) -> f64 { escala_t(x, n) }
    fn _scalb(x: f64, n: i32) -> f64 { escala_t(x, n) }
    fn _scalbf(x: f32, n: i32) -> f32 { escala_t(x, n) }
    fn ilogb(x: f64) -> i32 { expoente(x) }
    fn ilogbf(x: f32) -> i32 { if x.e_nan() { i32::MAX } else { expoente(core::hint::black_box(x) as f64) } }
    fn ilogbl(x: f64) -> i32 { expoente(x) }
    fn _logb(x: f64) -> f64 { if x.e_nan() { x.quieto() } else { logb(x) } }
    fn _logbf(x: f32) -> f32 { if x.e_nan() { anotar(33); x.quieto() } else { logbf(x) } }
    fn frexp(x: f64, n: *mut i32) -> f64 {
        if x.e_nan() { *n = -1; return nan_com_erro(x); }
        if x == 0.0 { *n = 0; return x; }
        if x.is_infinite() { *n = -1; return x; }
        let (m, k) = separar(x);
        *n = k + 1;
        m * 0.5
    }
    fn modf(x: f64, i: *mut f64) -> f64 {
        *i = x;
        if x.e_nan() { x.sinalizar(); return x.quieto(); }
        let t = cortar(x);
        *i = t;
        let f = if x.is_infinite() { 0.0 } else { core::hint::black_box(x) - t };
        f64::from_bits(f.to_bits() & !(1 << 63) | x.to_bits() & 1 << 63)
    }
    fn modff(x: f32, i: *mut f32) -> f32 {
        *i = x;
        if x.e_nan() { x.sinalizar(); return x.quieto(); }
        let t = cortar(x as f64) as f32;
        *i = t;
        let f = if x.is_infinite() { 0.0 } else { core::hint::black_box(x) - t };
        f32::from_bits(f.to_bits() & !(1 << 31) | x.to_bits() & 1 << 31)
    }
    fn copysign(x: f64, y: f64) -> f64 { f64::from_bits(x.to_bits() & !(1 << 63) | y.to_bits() & 1 << 63) }
    fn copysignf(x: f32, y: f32) -> f32 { f32::from_bits(x.to_bits() & !(1 << 31) | y.to_bits() & 1 << 31) }
    fn copysignl(x: f64, y: f64) -> f64 { copysign(x, y) }
    fn _copysign(x: f64, y: f64) -> f64 { copysign(x, y) }
    fn _copysignf(x: f32, y: f32) -> f32 { copysignf(x, y) }
    fn _chgsign(x: f64) -> f64 { f64::from_bits(x.to_bits() ^ 1 << 63) }
    fn _chgsignf(x: f32) -> f32 { f32::from_bits(x.to_bits() ^ 1 << 31) }
    fn fmax(x: f64, y: f64) -> f64 { if x.e_nan() || y.e_nan() { return if x.e_nan() { y } else { x }; }
        if x == y { return if x.is_sign_negative() { y } else { x }; }
        if x > y { x } else { y } }
    fn fmaxf(x: f32, y: f32) -> f32 { if x.e_nan() || y.e_nan() { return if x.e_nan() { y } else { x }; }
        if x == y { return if x.is_sign_negative() { y } else { x }; }
        if x > y { x } else { y } }
    fn fmaxl(x: f64, y: f64) -> f64 { fmax(x, y) }
    fn fmin(x: f64, y: f64) -> f64 { if x.e_nan() || y.e_nan() { return if x.e_nan() { y } else { x }; }
        if x == y { return if x.is_sign_negative() { x } else { y }; }
        if x < y { x } else { y } }
    fn fminf(x: f32, y: f32) -> f32 { if x.e_nan() || y.e_nan() { return if x.e_nan() { y } else { x }; }
        if x == y { return if x.is_sign_negative() { x } else { y }; }
        if x < y { x } else { y } }
    fn fminl(x: f64, y: f64) -> f64 { fmin(x, y) }
    fn fma(a: f64, b: f64, c: f64) -> f64 { fma_n(a, b, c) }
    fn fmal(a: f64, b: f64, c: f64) -> f64 { fma_n(a, b, c) }
    fn fmaf(a: f32, b: f32, c: f32) -> f32 { if a.e_nan() || b.e_nan() || c.e_nan() { return nan_do_fma(a, b, c); }
        let s = soma2(a as f64 * b as f64, c as f64); if s.0.is_finite() { impar(s) as f32 } else { s.0 as f32 } }
    fn nan(_t: *const u8) -> f64 { f64::from_bits(0x7ff8 << 48) }
    fn nanf(_t: *const u8) -> f32 { f32::from_bits(0x7fc0_0000) }
    fn nanl(_t: *const u8) -> f64 { f64::from_bits(0x7ff8 << 48) }
    fn nextafter(x: f64, y: f64) -> f64 { if x.e_nan() || y.e_nan() { return nan_cru(x, y); }
        // Sem isto, o compilador adianta a comparação, que avisa com NaN sinalizador.
        let (x, y) = core::hint::black_box((x, y));
        if x == y { return y; } vizinho(x, y > x, passo_64, f64::MIN_POSITIVE) }
    fn nextafterl(x: f64, y: f64) -> f64 { nextafter(x, y) }
    fn nexttoward(x: f64, y: f64) -> f64 { nextafter(x, y) }
    fn nexttowardl(x: f64, y: f64) -> f64 { nextafter(x, y) }
    fn _nextafter(x: f64, y: f64) -> f64 { nextafter(x, y) }
    fn nextafterf(x: f32, y: f32) -> f32 { if x.e_nan() || y.e_nan() { y.sinalizar(); return nan_cru(x, y.quieto()); }
        if x == y { return y; } vizinho(x, y > x, passo_32, f32::MIN_POSITIVE as f64) }
    fn _nextafterf(x: f32, y: f32) -> f32 { nextafterf(x, y) }
    fn nexttowardf(x: f32, y: f64) -> f32 { if x.e_nan() { return x; }
        if y.e_nan() { y.sinalizar(); return y.quieto() as f32; }
        if x as f64 == y { return y as f32; } vizinho(x, y > x as f64, passo_32, f32::MIN_POSITIVE as f64) }
    fn _hypot(x: f64, y: f64) -> f64 { hypot(x, y) }
    fn _hypotf(x: f32, y: f32) -> f32 { hypotf(x, y) }
    fn _cabs(z: *const [f64; 2]) -> f64 { hypot((*z)[0], (*z)[1]) }
    fn _j0(x: f64) -> f64 { _jn(0, x) }
    fn _j1(x: f64) -> f64 { _jn(1, x) }
    fn _jn(n: i32, x: f64) -> f64 { if x.e_nan() { por_modo(ler_modo() | F_INVALIDO); return x.quieto(); }
        let ordem = n.unsigned_abs();
        if x != 0.0 && ordem > 1 && x.abs() < ordem as f64 {
            let modo = ler_modo();
            por_modo(MODO_COMUM);
            let d = descida(ordem, x.abs());
            por_modo(modo);
            if d.is_nan() { return bessel_perdido(); }
            if d.is_infinite() {
                por_modo(modo | F_EXCESSO | F_INEXATO);
                // O sinal é o de `j0` dividido pelo infinito a que a conta chegou.
                let troca = n & 1 == 1 && (n < 0) != (x < 0.0);
                return if troca != ((bessel_j(0, x.abs()).0 < 0.0) != (d < 0.0)) { -0.0 } else { 0.0 };
            }
        }
        bessel_fim(x, contar(Jeito { nome: c"_jn".as_ptr().cast(), antigo: true }, x, 0.0, || if x.is_infinite() { FORA } else { bessel_j(n, x).into() })) }
    fn _y0(x: f64) -> f64 { if x.e_nan() { x.sinalizar(); x.quieto() } else { _yn(0, x) } }
    fn _y1(x: f64) -> f64 { if x.e_nan() { x.sinalizar(); x.quieto() } else { _yn(1, x) } }
    fn _yn(n: i32, x: f64) -> f64 {
        if x.e_nan() { por_modo(ler_modo() | F_INVALIDO); return x.quieto(); }
        let v: f64 = contar(Jeito { nome: c"_yn".as_ptr().cast(), antigo: true }, x, 0.0, || if x == 0.0 { polo(-1.0) } else if x < 0.0 || x.is_infinite() { FORA } else { bessel_y(n, x).into() });
        if v.is_nan() && x > 0.0 && x.is_finite() { bessel_perdido() } else { bessel_fim(x, v) }
    }

    // Classificação
    fn _isnan(x: f64) -> i32 { x.e_nan() as i32 }
    fn _isnanf(x: f32) -> i32 { x.e_nan() as i32 }
    fn _finite(x: f64) -> i32 { x.is_finite() as i32 }
    fn _finitef(x: f32) -> i32 { x.is_finite() as i32 }
    fn _fpclass(x: f64) -> i32 { if x.e_nan() { return if x.sinaliza() { 1 } else { 2 }; } classe(x.to_bits(), core::hint::black_box(x).classify()) }
    fn _fpclassf(x: f32) -> i32 { if x.e_nan() { return if x.sinaliza() { 1 } else { 2 }; } classe((x.to_bits() as u64) << 32, core::hint::black_box(x).classify()) }
    fn _dclass(x: f64) -> i16 { tipo(x.classify()) }
    fn _ldclass(x: f64) -> i16 { tipo(x.classify()) }
    fn _fdclass(x: f32) -> i16 { tipo(x.classify()) }
    fn _dtest(x: *const f64) -> i16 { tipo((*x).classify()) }
    fn _ldtest(x: *const f64) -> i16 { tipo((*x).classify()) }
    fn _fdtest(x: *const f32) -> i16 { tipo((*x).classify()) }
    fn _dsign(x: f64) -> i32 { x.is_sign_negative() as i32 }
    fn _ldsign(x: f64) -> i32 { x.is_sign_negative() as i32 }
    fn _fdsign(x: f32) -> i32 { x.is_sign_negative() as i32 }
    fn _dpcomp(x: f64, y: f64) -> i32 { ordem(x, y) }
    fn _ldpcomp(x: f64, y: f64) -> i32 { ordem(x, y) }
    fn _fdpcomp(x: f32, y: f32) -> i32 { ordem(x as f64, y as f64) }

    // Modo e exceções
    fn __setusermatherr(f: Option<AvisaErro>) { AVISO.por(f) }
    fn _control87(novo: u32, mascara: u32) -> u32 {
        let c = controle(ler_modo());
        let c = c & !mascara | novo & mascara;
        por_modo(de_controle(c) | ler_modo() & 0x3f);
        controle(ler_modo())
    }
    fn _controlfp(novo: u32, mascara: u32) -> u32 { _control87(novo, mascara & !0x80000) }
    fn _controlfp_s(antes: *mut u32, novo: u32, mascara: u32) -> i32 {
        const ACEITOS: u32 = 0x030f_031f;
        if novo & mascara & !ACEITOS != 0 {
            if !antes.is_null() { *antes = _controlfp(0, 0); }
            invalido(EINVAL);
            return EINVAL;
        }
        let c = _controlfp(novo, mascara);
        if !antes.is_null() { *antes = c; }
        0
    }
    fn _set_controlfp(novo: u32, mascara: u32) { _controlfp(novo, mascara); }
    fn _statusfp() -> u32 { let s = sinais(ler_modo()); s & 0x1f | (s & 0x20) << 14 }
    fn _clearfp() -> u32 { let s = _statusfp(); por_modo(ler_modo() & !0x3f); s }
    fn _fpreset() { asm!("fninit", options(nostack)); por_modo(MODO_COMUM); }
    fn fegetround() -> i32 { (_control87(0, 0) & 0x300) as i32 }
    fn fesetround(m: i32) -> i32 { if m & !0x300 != 0 { return 1; } _control87(m as u32, 0x300); 0 }
    fn fetestexcept(m: i32) -> i32 { sinais(ler_modo()) as i32 & m & 0x1f }
    fn feclearexcept(m: i32) -> i32 { por_modo(ler_modo() & !de_sinais(m as u32 & 0x1f)); 0 }
    fn fegetexceptflag(p: *mut u32, m: i32) -> i32 { let s = sinais(ler_modo()) & m as u32 & 0x1f; *p = s | s << 24; 0 }
    fn fesetexceptflag(p: *const u32, m: i32) -> i32 {
        let (s, m) = (*p, m as u32 & 0x1f);
        if s & 0x3f != s >> 24 & 0x3f { return 1; }
        por_modo(ler_modo() & !de_sinais(m) | de_sinais(s & m));
        0
    }
    fn fegetenv(p: *mut [u32; 2]) -> i32 {
        let (m, c) = (ler_modo(), _control87(0, 0));
        let mascaras = c & 0x1f | (c & 0x80000) >> 14;
        let s = sinais(m);
        *p = [mascaras | c & 0x300 | mascaras << 24 | (c & 0x300) << 22, s | s << 24];
        0
    }
    fn fesetenv(p: *const [u32; 2]) -> i32 {
        let [c, s] = *p;
        let c = c & 0x31f | (c & 0x20) << 14;
        por_modo(de_controle(c) | ler_modo() & 0x8040 | de_sinais(s & 0x3f));
        0
    }
    fn feholdexcept(p: *mut [u32; 2]) -> i32 { fegetenv(p); por_modo(ler_modo() & !0x3f | 0x1f80); 0 }
    fn __fpe_flt_rounds() -> i32 { match ler_modo() >> 13 & 3 { 0 => 1, 1 => 3, 2 => 2, _ => 0 } }
}
fn classe(b: u64, c: core::num::FpCategory) -> i32 {
    use core::num::FpCategory::*;
    let negativo = b >> 63 == 1;
    match (c, negativo) {
        (Nan, _) => 2,
        (Infinite, true) => 4,
        (Normal, true) => 8,
        (Subnormal, true) => 0x10,
        (Zero, true) => 0x20,
        (Zero, _) => 0x40,
        (Subnormal, _) => 0x80,
        (Normal, _) => 0x100,
        (Infinite, _) => 0x200,
    }
}
fn tipo(c: core::num::FpCategory) -> i16 {
    use core::num::FpCategory::*;
    match c {
        Nan => 2,
        Infinite => 1,
        Zero => 0,
        Normal => -1,
        Subnormal => -2,
    }
}
/// Bits 1, 2 e 4: menor, igual e maior.
fn ordem(x: f64, y: f64) -> i32 {
    (x < y) as i32 | ((x == y) as i32) << 1 | ((x > y) as i32) << 2
}

/// Sinais do registrador na ordem documentada: inexato, falta, excesso, divisão, inválido, minúsculo.
fn sinais(m: u32) -> u32 {
    m >> 5 & 1 | m >> 3 & 2 | m >> 1 & 4 | m << 1 & 8 | m << 4 & 0x10 | m << 4 & 0x20
}
fn de_sinais(s: u32) -> u32 {
    (s & 1) << 5 | (s & 2) << 3 | (s & 4) << 1 | (s & 8) >> 1 | (s & 0x10) >> 4 | (s & 0x20) >> 4
}
/// Palavra de controle documentada a partir do registrador, e o contrário.
fn controle(m: u32) -> u32 {
    let mascaras = sinais(m >> 7);
    let minusculos = match (m >> 15 & 1, m >> 6 & 1) {
        (1, 1) => 0x100_0000,
        (0, 1) => 0x200_0000,
        (1, 0) => 0x300_0000,
        _ => 0,
    };
    mascaras & 0x1f | (mascaras & 0x20) << 14 | (m >> 13 & 3) << 8 | minusculos
}
fn de_controle(c: u32) -> u32 {
    let mascaras = c & 0x1f | (c & 0x80000) >> 14;
    let minusculos = match c >> 24 & 3 {
        1 => 0x8040,
        2 => 0x40,
        3 => 0x8000,
        _ => 0,
    };
    de_sinais(mascaras) << 7 | (c >> 8 & 3) << 13 | minusculos
}
