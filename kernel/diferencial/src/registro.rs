//! Compara o motor do registro com o do Windows.
//!
//! O Windows trabalha em um registro particular, em um arquivo temporário (`RegLoadAppKeyW`): nada
//! do registro de verdade é lido nem alterado.

use basculante_comum::registro::{maiuscula, Registro};
use std::ffi::c_void;
use std::ptr::{null, null_mut};

type H = *mut c_void;

#[link(name = "advapi32")]
extern "system" {
    fn RegLoadAppKeyW(arquivo: *const u16, r: *mut H, acesso: u32, opcoes: u32, x: u32) -> u32;
    fn RegCreateKeyExW(h: H, n: *const u16, x: u32, classe: *const u16, opcoes: u32, acesso: u32, a: *const c_void, r: *mut H, d: *mut u32) -> u32;
    fn RegOpenKeyExW(h: H, n: *const u16, opcoes: u32, acesso: u32, r: *mut H) -> u32;
    fn RegCloseKey(h: H) -> u32;
    fn RegDeleteKeyExW(h: H, n: *const u16, acesso: u32, x: u32) -> u32;
    fn RegDeleteTreeW(h: H, n: *const u16) -> u32;
    fn RegRenameKey(h: H, n: *const u16, novo: *const u16) -> u32;
    fn RegSetValueExW(h: H, n: *const u16, x: u32, tipo: u32, d: *const u8, t: u32) -> u32;
    fn RegQueryValueExW(h: H, n: *const u16, x: *const u32, tipo: *mut u32, d: *mut u8, t: *mut u32) -> u32;
    fn RegDeleteValueW(h: H, n: *const u16) -> u32;
    fn RegEnumKeyExW(h: H, i: u32, n: *mut u16, t: *mut u32, x: *const u32, c: *mut u16, tc: *mut u32, hora: *mut u64) -> u32;
    fn RegEnumValueW(h: H, i: u32, n: *mut u16, t: *mut u32, x: *const u32, tipo: *mut u32, d: *mut u8, td: *mut u32) -> u32;
    fn RegQueryInfoKeyW(h: H, c: *mut u16, tc: *mut u32, x: *const u32, filhos: *mut u32, maior: *mut u32, classe: *mut u32, valores: *mut u32, nome: *mut u32, dados: *mut u32, g: *mut u32, hora: *mut u64) -> u32;
    fn RegNotifyChangeKeyValue(h: H, arvore: i32, filtro: u32, e: H, sem_esperar: i32) -> u32;
}
#[link(name = "kernel32")]
extern "system" {
    fn CreateEventW(a: *const c_void, manual: i32, sinal: i32, n: *const u16) -> H;
    fn WaitForSingleObject(h: H, ms: u32) -> u32;
    fn CloseHandle(h: H) -> i32;
    fn LCMapStringEx(local: *const u16, o: u32, a: *const u16, na: i32, b: *mut u16, nb: i32, v: *const c_void, r: *const c_void, x: isize) -> i32;
    fn CompareStringOrdinal(a: *const u16, na: i32, b: *const u16, nb: i32, sem_caixa: i32) -> i32;
}

const TUDO: u32 = 0xf_003f;
const EVENTOS: usize = 6;

#[derive(Debug, Clone)]
enum Op {
    /// Lugar de uma operação tirada da sequência.
    Nada,
    Criar(usize, Vec<u16>, bool),
    Abrir(usize, Vec<u16>),
    Fechar(usize),
    Excluir(usize, Vec<u16>),
    ExcluirArvore(usize, Option<Vec<u16>>),
    Renomear(usize, Vec<u16>, Vec<u16>),
    Por(usize, Vec<u16>, u32, Vec<u8>),
    Ler(usize, Vec<u16>),
    Tirar(usize, Vec<u16>),
    Avisar(usize, bool, u32, usize),
}

/// Erro, números e a lista completa de uma chave.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Resposta {
    erro: u32,
    extra: Vec<u8>,
    /// Da chave usada, depois da operação.
    filhos: Vec<Vec<u16>>,
    valores: Vec<(Vec<u16>, u32, Vec<u8>)>,
    resumo: [u32; 5],
    sinais: [bool; EVENTOS],
}

struct Sorte(u64);
impl Sorte {
    fn ate(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as usize % n
    }
    fn um<T: Clone>(&mut self, v: &[T]) -> T {
        v[self.ate(v.len())].clone()
    }
    fn nome(&mut self) -> String {
        match self.ate(24) {
            0 => "x".repeat(254 + self.ate(4)),
            1 => self.um(&["\u{e9}", "\u{c9}", "\u{df}", "\u{131}", "I\u{307}", "\u{3c2}", "\u{3a3}"]).into(),
            2 => self.um(&["a b", " ", ".", "..", "a/b", "*", "a_b", "a-b", "a["]).into(),
            _ => self.um(&["a", "A", "b", "B", "c", "comprido"]).into(),
        }
    }
    fn caminho(&mut self) -> Vec<u16> {
        let mut t = String::new();
        if self.ate(40) == 0 {
            t.push('\\');
        }
        for i in 0..[0, 1, 1, 1, 1, 2, 2, 3][self.ate(8)] {
            if i > 0 {
                t.push_str(if self.ate(12) == 0 { "\\\\" } else { "\\" });
            }
            t.push_str(&self.nome());
        }
        if self.ate(25) == 0 {
            t.push('\\');
        }
        t.encode_utf16().collect()
    }
    fn valor(&mut self) -> Vec<u16> {
        match self.ate(20) {
            0 => vec![b'v'.into(); 16381 + self.ate(4)],
            1 => vec![0xd800, 97],
            2 => "a\\b".encode_utf16().collect(),
            3 | 4 => vec![],
            _ => self.nome().encode_utf16().collect(),
        }
    }
    fn op(&mut self, abertas: usize) -> Op {
        // As últimas têm mais chance, para haver o que fazer nelas.
        let h = if self.ate(3) == 0 { self.ate(abertas) } else { abertas - 1 - self.ate(abertas.min(5)) };
        match self.ate(26) {
            0..=6 => Op::Criar(h, self.caminho(), self.ate(6) == 0),
            7..=9 => Op::Abrir(h, self.caminho()),
            10 if abertas > 1 => Op::Fechar(h.max(1)),
            10 => Op::Abrir(h, self.caminho()),
            11..=13 => Op::Excluir(h, self.caminho()),
            14 => {
                let c = self.caminho();
                // Vazio e nenhum dizem a mesma coisa a quem usa a função.
                Op::ExcluirArvore(h, (self.ate(2) == 0).then_some(c))
            }
            15 | 16 => {
                let novo = if self.ate(8) == 0 { self.caminho() } else { self.nome().encode_utf16().collect() };
                Op::Renomear(h, self.caminho(), novo)
            }
            17..=20 => {
                let n = self.um(&[0, 1, 2, 3, 4, 8, 100]);
                let d = vec![self.ate(3) as u8; n];
                Op::Por(h, self.valor(), self.um(&[0, 1, 2, 3, 4, 7, 99]), d)
            }
            21 => Op::Ler(h, self.valor()),
            22 | 23 => Op::Tirar(h, self.valor()),
            _ => Op::Avisar(h, self.ate(2) == 0, self.um(&[1, 4, 5, 0, 15, 16]), self.ate(EVENTOS)),
        }
    }
}

fn z(t: &[u16]) -> Vec<u16> {
    t.iter().copied().chain([0]).collect()
}

struct Windows {
    h: Vec<H>,
    e: [H; EVENTOS],
}

impl Windows {
    fn fazer(&mut self, op: &Op) -> Resposta {
        let mut r = Resposta::default();
        let mut novo = null_mut();
        // SAFETY: textos terminados em zero e variáveis locais; os handles são nossos, abertos ou
        // nulos, e o Windows confere cada um.
        unsafe {
            let h = |i: &usize| self.h[*i];
            r.erro = match op {
                Op::Nada => 0,
                Op::Criar(i, c, v) => {
                    let mut d = 0;
                    let e = RegCreateKeyExW(h(i), z(c).as_ptr(), 0, null(), (*v).into(), TUDO, null(), &mut novo, &mut d);
                    if e == 0 {
                        r.extra = vec![d as u8 - 1];
                    }
                    e
                }
                Op::Abrir(i, c) => RegOpenKeyExW(h(i), z(c).as_ptr(), 0, TUDO, &mut novo),
                Op::Fechar(i) => RegCloseKey(h(i)),
                Op::Excluir(i, c) => RegDeleteKeyExW(h(i), z(c).as_ptr(), 0, 0),
                Op::ExcluirArvore(i, c) => {
                    let c = c.as_ref().map(|c| z(c));
                    RegDeleteTreeW(h(i), c.as_ref().map_or(null(), |c| c.as_ptr()))
                }
                Op::Renomear(i, c, n) => RegRenameKey(h(i), z(c).as_ptr(), z(n).as_ptr()),
                Op::Por(i, n, t, d) => {
                    // A função do Windows olha além do fim: se depois de um texto sem zero final vier
                    // um zero, leva ele junto. Isso é da função, não do motor.
                    let com_guarda = [&d[..], &[0xff; 4]].concat();
                    RegSetValueExW(h(i), z(n).as_ptr(), 0, *t, com_guarda.as_ptr(), d.len() as u32)
                }
                Op::Ler(i, n) => {
                    let (mut t, mut d, mut q) = (0, [0; 110], 110);
                    let e = RegQueryValueExW(h(i), z(n).as_ptr(), null(), &mut t, d.as_mut_ptr(), &mut q);
                    if e == 0 {
                        r.extra = [&[t as u8], &d[..q as usize]].concat();
                    }
                    e
                }
                Op::Tirar(i, n) => RegDeleteValueW(h(i), z(n).as_ptr()),
                Op::Avisar(i, a, f, e) => RegNotifyChangeKeyValue(h(i), (*a).into(), *f, self.e[*e], 1),
            };
        }
        if let Op::Fechar(i) = op {
            self.h[*i] = null_mut();
        }
        if matches!(op, Op::Criar(..) | Op::Abrir(..)) {
            self.h.push(novo);
        }
        // SAFETY: eventos nossos, abertos até o fim.
        r.sinais = self.e.map(|e| unsafe { WaitForSingleObject(e, 0) } == 0);
        self.olhar(self.h[qual(op, self.h.len())], &mut r);
        r
    }

    fn olhar(&self, h: H, r: &mut Resposta) {
        let mut v = [0u32; 7];
        // SAFETY: vetores com os tamanhos informados.
        unsafe {
            let e = RegQueryInfoKeyW(
                h, null_mut(), null_mut(), null(), &mut v[0], &mut v[1], &mut v[2], &mut v[3], &mut v[4], &mut v[5], &mut v[6], null_mut(),
            );
            if e != 0 {
                r.resumo[0] = 1 << 31 | e;
                return;
            }
            r.resumo = [v[0], v[1], v[3], v[4], v[5]];
            let mut n = vec![0u16; 16400];
            let mut d = [0u8; 110];
            for i in 0.. {
                let mut t = n.len() as u32;
                if RegEnumKeyExW(h, i, n.as_mut_ptr(), &mut t, null(), null_mut(), null_mut(), null_mut()) != 0 {
                    break;
                }
                r.filhos.push(n[..t as usize].to_vec());
            }
            for i in 0.. {
                let (mut t, mut tipo, mut q) = (n.len() as u32, 0, 110);
                if RegEnumValueW(h, i, n.as_mut_ptr(), &mut t, null(), &mut tipo, d.as_mut_ptr(), &mut q) != 0 {
                    break;
                }
                r.valores.push((n[..t as usize].to_vec(), tipo, d[..q as usize].to_vec()));
            }
        }
    }
}

/// A função de leitura do Windows zera o último byte de um texto de tamanho ímpar; o que está
/// guardado continua como veio (conferido com `NtQueryValueKey`).
fn como_a_funcao(tipo: u32, dados: &[u8]) -> Vec<u8> {
    let mut d = dados.to_vec();
    if matches!(tipo, 1 | 2 | 7) && d.len() % 2 == 1 && d.len() > 1 {
        *d.last_mut().expect("tem bytes") = 0;
    }
    d
}

/// Chave olhada depois da operação: a usada ou, ao fechar, a raiz.
fn qual(op: &Op, abertas: usize) -> usize {
    match op {
        Op::Criar(..) | Op::Abrir(..) if abertas.is_multiple_of(2) => abertas - 1,
        Op::Criar(i, ..) | Op::Abrir(i, _) | Op::Excluir(i, _) | Op::ExcluirArvore(i, _) | Op::Renomear(i, ..) => *i,
        Op::Por(i, ..) | Op::Ler(i, _) | Op::Tirar(i, _) | Op::Avisar(i, ..) => *i,
        Op::Fechar(_) | Op::Nada => 0,
    }
}

struct Nosso {
    r: Registro,
    h: Vec<u32>,
    sinais: [bool; EVENTOS],
}

impl Nosso {
    fn fazer(&mut self, op: &Op) -> Resposta {
        let mut r = Resposta::default();
        let mut novo = 0;
        let x = &mut self.r;
        let h = |i: &usize| self.h[*i];
        let feito = match op {
            Op::Nada => Ok(()),
            Op::Criar(i, c, v) => x.criar(h(i), c, *v).map(|(n, havia)| {
                novo = n;
                r.extra = vec![havia.into()];
            }),
            Op::Abrir(i, c) => x.abrir(h(i), c).map(|n| novo = n),
            Op::Fechar(i) => x.fechar(h(i)),
            Op::Excluir(i, c) => x.excluir(h(i), c),
            Op::ExcluirArvore(i, c) => x.excluir_arvore(h(i), c.as_deref()),
            Op::Renomear(i, c, n) => x.renomear(h(i), c, n),
            Op::Por(i, n, t, d) => x.por_valor(h(i), n, *t, d),
            Op::Ler(i, n) => x.valor(h(i), n).map(|v| r.extra = [&[v.tipo as u8], &como_a_funcao(v.tipo, &v.dados)[..]].concat()),
            Op::Tirar(i, n) => x.tirar_valor(h(i), n),
            Op::Avisar(i, a, f, e) => {
                let feito = x.avisar(h(i), *a, *f, *e as u32);
                // O Windows desliga o evento de todo pedido bem formado, mesmo em chave excluída.
                if matches!(feito, Ok(()) | Err(1018)) {
                    self.sinais[*e] = false;
                }
                feito
            }
        };
        r.erro = feito.err().unwrap_or(0);
        if let Op::Fechar(i) = op {
            self.h[*i] = 0;
        }
        if matches!(op, Op::Criar(..) | Op::Abrir(..)) {
            self.h.push(novo);
        }
        x.recolher_sinais().into_iter().for_each(|e| self.sinais[e as usize] = true);
        r.sinais = self.sinais;
        let h = self.h[qual(op, self.h.len())];
        match x.resumo(h) {
            Err(e) => r.resumo[0] = 1 << 31 | e,
            Ok(s) => {
                r.resumo = [s.filhos, s.maiores.nome_de_filho, s.valores, s.maiores.nome_de_valor, s.maiores.valor];
                r.filhos = (0..).map_while(|i| x.filho(h, i).ok()).map(|f| f.0.to_vec()).collect();
                r.valores = (0..).map_while(|i| x.valor_numero(h, i).ok()).map(|v| (v.nome.clone(), v.tipo, como_a_funcao(v.tipo, &v.dados))).collect();
            }
        }
        r
    }
}

/// Letras que o Windows iguala de outro jeito.
fn letras() -> Vec<(u16, u16)> {
    let mut v = Vec::new();
    for c in 1..=u16::MAX {
        let m = maiuscula(c);
        // SAFETY: uma letra de cada lado.
        let igual = |a: u16, b: u16| unsafe { CompareStringOrdinal(&a, 1, &b, 1, 1) } == 2;
        // Candidata do Windows, para achar também as que só ele iguala.
        let mut dele = c;
        // SAFETY: uma letra de cada lado e local vazio, que é o neutro.
        unsafe { LCMapStringEx(&0, 0x200, &c, 1, &mut dele, 1, null(), null(), 0) };
        if m != c && !igual(m, c) || dele != m && igual(dele, c) {
            v.push((c, m));
        }
    }
    v
}

/// Uma sequência nos dois lados. Devolve a primeira diferença.
fn sequencia(pasta: &std::path::Path, conta: &mut [u64; 3], mut proxima: impl FnMut(usize, usize) -> Option<Op>) -> (Vec<Op>, Option<(Resposta, Resposta)>) {
    // Nome novo a cada vez: o Windows larga o arquivo quando quer.
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let arquivo: Vec<u16> = pasta.join(format!("{n}.hiv")).to_str().expect("caminho").encode_utf16().chain([0]).collect();
    let mut raiz = null_mut();
    // SAFETY: caminho terminado em zero, em uma pasta que acabamos de criar.
    assert_eq!(unsafe { RegLoadAppKeyW(arquivo.as_ptr(), &mut raiz, TUDO, 1, 0) }, 0, "registro particular");
    // SAFETY: eventos sem nome.
    let e = [(); EVENTOS].map(|_| unsafe { CreateEventW(null(), 1, 0, null()) });
    let mut w = Windows { h: vec![raiz], e };
    let mut r = Registro::sem_disco();
    let raiz = r.raiz(None).expect("raiz");
    let mut m = Nosso { r, h: vec![raiz], sinais: [false; EVENTOS] };
    let mut feitas = Vec::new();
    let mut diferenca = None;
    while let Some(op) = proxima(feitas.len(), w.h.len()) {
        let (a, b) = (w.fazer(&op), m.fazer(&op));
        conta[0] += 1;
        conta[1] += u64::from(a.erro == 0);
        conta[2] += u64::from(a.sinais.contains(&true));
        feitas.push(op);
        if a != b {
            diferenca = Some((a, b));
            break;
        }
    }
    // SAFETY: cada handle é nosso e fecha uma vez.
    unsafe {
        w.h.iter().rev().filter(|h| !h.is_null()).for_each(|h| _ = RegCloseKey(*h));
        w.e.iter().for_each(|e| _ = CloseHandle(*e));
    }
    (feitas, diferenca)
}

pub fn rodar(total: u64, semente: u64) -> bool {
    let l = letras();
    println!("letras em que discordamos do Windows: {} {:x?}", l.len(), &l[..l.len().min(200)]);
    let pasta = std::env::temp_dir().join(format!("basculante-registro-{}", std::process::id()));
    std::fs::create_dir(&pasta).expect("pasta temporária");
    let mut s = Sorte((semente * 0x9e37_79b9_7f4a_7c15) | 1);
    let mut conta = [0; 3];
    let mut diferentes = 0;
    for n in 0..total {
        let (mut ops, mut d) = sequencia(&pasta, &mut conta, |i, abertas| (i < 80).then(|| s.op(abertas)));
        if d.is_none() {
            continue;
        }
        diferentes += 1;
        if diferentes > 4 {
            continue;
        }
        // Tira o que não faz falta para a diferença aparecer.
        for i in (0..ops.len() - 1).rev() {
            if i >= ops.len() {
                continue;
            }
            let mut menos = ops.clone();
            // Abrir ocupa um número; sem ele, os outros mudariam.
            menos[i] = match &ops[i] {
                Op::Criar(..) | Op::Abrir(..) => Op::Abrir(0, vec![120; 300]),
                _ => Op::Nada,
            };
            let (feitas, outra) = sequencia(&pasta, &mut [0; 3], |i, _| menos.get(i).cloned());
            if outra.is_some() {
                (ops, d) = (feitas, outra);
            }
        }
        let (a, b) = d.expect("tem diferença");
        let curta = |r: &Resposta| {
            let t = |v: &[u16]| { let mut t = String::from_utf16_lossy(v); t.truncate(t.floor_char_boundary(12)); t };
            format!("erro {} extra {:?} resumo {:x?} sinais {:?}\n     filhos {:?}\n     valores {:?}", r.erro, &r.extra, r.resumo, r.sinais.map(u8::from),
                r.filhos.iter().map(|f| t(f)).collect::<Vec<_>>(), r.valores.iter().map(|v| (t(&v.0), v.1, v.2.len(), v.2.iter().rev().take(4).copied().collect::<Vec<_>>())).collect::<Vec<_>>())
        };
        println!("sequência {n}:");
        let mut abertas = 1;
        for o in &ops {
            let abre = matches!(o, Op::Criar(..) | Op::Abrir(..));
            if !matches!(o, Op::Nada) && !matches!(o, Op::Abrir(_, c) if c.len() == 300) {
                println!("   {}{}", mostrar(o), if abre { format!(" = {abertas}") } else { String::new() });
            }
            abertas += usize::from(abre);
        }
        println!("  Windows: {}\n  nosso:   {}", curta(&a), curta(&b));
    }
    // O Windows pode demorar um pouco para largar os arquivos.
    for _ in 0..50 {
        if std::fs::remove_dir_all(&pasta).is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let [ops, certas, avisos] = conta;
    println!("{ops} operações em {total} registros, {certas} aceitas, {avisos} com aviso dado, {diferentes} sequências diferentes");
    diferentes == 0
}

fn mostrar(o: &Op) -> String {
    let t = |v: &[u16]| if v.len() > 20 { format!("<{} letras>", v.len()) } else { format!("{:?}", String::from_utf16_lossy(v)) };
    match o {
        Op::Nada => String::new(),
        Op::Criar(i, c, v) => format!("criar {i} {} volátil {v}", t(c)),
        Op::Abrir(i, c) => format!("abrir {i} {}", t(c)),
        Op::Fechar(i) => format!("fechar {i}"),
        Op::Excluir(i, c) => format!("excluir {i} {}", t(c)),
        Op::ExcluirArvore(i, c) => format!("excluir árvore {i} {:?}", c.as_ref().map(|c| t(c))),
        Op::Renomear(i, c, n) => format!("renomear {i} {} para {}", t(c), t(n)),
        Op::Por(i, n, p, d) => format!("pôr {i} {} tipo {p}, {} bytes de {:?}", t(n), d.len(), d.first()),
        Op::Ler(i, n) => format!("ler {i} {}", t(n)),
        Op::Tirar(i, n) => format!("tirar {i} {}", t(n)),
        Op::Avisar(i, a, f, e) => format!("avisar {i} árvore {a} filtro {f} evento {e}"),
    }
}
