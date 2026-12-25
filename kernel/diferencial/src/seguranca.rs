//! Sorteia descritores e pedidos e compara nossa decisão com a de `AccessCheck`.
//!
//! As fichas são cópias enfraquecidas da ficha deste processo, feitas com funções que qualquer
//! usuário pode chamar. Nada do sistema é alterado.

use basculante_comum::seguranca::*;
use std::ffi::c_void;
use std::ptr::{null, null_mut};

pub type H = *mut c_void;

#[repr(C)]
struct SidComAtributos {
    sid: *const u8,
    atributos: u32,
}

#[link(name = "advapi32")]
extern "system" {
    fn OpenProcessToken(p: H, acesso: u32, t: *mut H) -> i32;
    fn DuplicateTokenEx(t: H, acesso: u32, a: *const c_void, nivel: u32, tipo: u32, r: *mut H) -> i32;
    fn GetTokenInformation(t: H, qual: u32, d: *mut c_void, n: u32, r: *mut u32) -> i32;
    fn SetTokenInformation(t: H, qual: u32, d: *const c_void, n: u32) -> i32;
    fn CreateRestrictedToken(
        t: H, sinais: u32, n: u32, nega: *const SidComAtributos, m: u32, p: *const c_void, k: u32,
        restritos: *const SidComAtributos, r: *mut H,
    ) -> i32;
    fn AdjustTokenPrivileges(t: H, desliga: i32, novo: *const u32, n: u32, a: *mut c_void, r: *mut u32) -> i32;
    fn AccessCheck(
        d: *const u8, t: H, pedido: u32, mapa: *const [u32; 4], usados: *mut c_void, n: *mut u32,
        dado: *mut u32, certo: *mut i32,
    ) -> i32;
    fn GetLengthSid(s: *const u8) -> u32;
}
#[allow(clashing_extern_declarations)]
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> H;
    fn GetLastError() -> u32;
}

fn informacao(t: H, qual: u32) -> Vec<u64> {
    let mut n = 0;
    let mut b = vec![0u64; 4096];
    // SAFETY: vetor nosso, com o tamanho informado e alinhado para ponteiros.
    assert_ne!(unsafe { GetTokenInformation(t, qual, b.as_mut_ptr().cast(), b.len() as u32 * 8, &mut n) }, 0, "ficha: {qual}");
    b
}

/// SAFETY: `p` precisa apontar para um SID vivo.
unsafe fn sid(p: *const u8) -> Sid {
    // SAFETY: garantido por quem chama; o próprio Windows diz o tamanho.
    Sid::ler(unsafe { std::slice::from_raw_parts(p, GetLengthSid(p) as usize) }).expect("SID do Windows")
}

fn grupos(t: H, qual: u32) -> Vec<(Sid, u32)> {
    let b = informacao(t, qual);
    // SAFETY: a resposta começa com a quantidade, seguida de pares de ponteiro e atributos.
    unsafe {
        let n = *b.as_ptr().cast::<u32>() as usize;
        let lista = std::slice::from_raw_parts(b.as_ptr().add(1).cast::<SidComAtributos>(), n);
        lista.iter().map(|g| (sid(g.sid), g.atributos)).collect()
    }
}

/// SAFETY: `p` precisa ser nulo ou apontar para uma lista viva.
unsafe fn lista(p: *const u8) -> Option<Vec<Regra>> {
    if p.is_null() {
        return None;
    }
    // SAFETY: o tamanho da lista está nos bytes 2 e 3. Um descritor em volta permite usar o leitor.
    let l = unsafe { std::slice::from_raw_parts(p, usize::from(p.add(2).cast::<u16>().read())) };
    let mut d = vec![1, 0, 4, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0];
    d.extend(l);
    Descritor::ler(&d).expect("lista do Windows").permissoes
}

/// A ficha como o Windows a descreve.
fn ler_ficha(t: H, restringe_so_gravar: bool) -> Ficha {
    let u = informacao(t, 1);
    // SAFETY: ponteiro e atributos do usuário; o SID fica no mesmo vetor.
    let (usuario, atributos) = unsafe { (sid(u[0] as *const u8), u[1] as u32) };
    let p = informacao(t, 3);
    // SAFETY: quantidade e, depois, grupos de três números de 32 bits.
    let p = unsafe {
        let p = p.as_ptr().cast::<u32>();
        std::slice::from_raw_parts(p.add(1), *p as usize * 3)
    };
    let privilegios_que_tem = p.chunks(3).fold(0, |v, x| v | 1 << x[0]);
    let privilegios = p.chunks(3).filter(|x| x[2] & 2 != 0).fold(0, |v, x| v | 1 << x[0]);
    let i = informacao(t, 25);
    // SAFETY: ponteiro para o rótulo, no mesmo vetor.
    let integridade = unsafe { sid(i[0] as *const u8) }.ultimo().expect("nível");
    Ficha {
        usuario, usuario_so_nega: atributos & SO_PARA_NEGAR != 0, grupos: grupos(t, 2),
        restritos: grupos(t, 11).into_iter().map(|g| g.0).collect(), restringe_so_gravar, privilegios, privilegios_que_tem, integridade,
        obedece_integridade: informacao(t, 27)[0] & 1 != 0, so_identifica: false, sessao: 0,
        // SAFETY: ponteiros para SIDs e para uma lista, todos no vetor da resposta.
        dono: unsafe { let b = informacao(t, 4); sid(b[0] as *const u8) },
        // SAFETY: o bloco começa com um ponteiro para dentro dele mesmo.
        grupo: unsafe { let b = informacao(t, 5); sid(b[0] as *const u8) },
        // SAFETY: como acima; a lista pode ser nula.
        permissoes: unsafe { let b = informacao(t, 6); lista(b[0] as *const u8) },
    }
}

pub fn fichas(sorte: &mut Sorte) -> Vec<(H, Ficha)> {
    let mut v = Vec::new();
    // SAFETY: cada chamada recebe vetores vivos com a quantidade certa, e as fichas criadas são
    // nossas; o processo termina com elas abertas.
    unsafe {
        let mut minha = null_mut();
        assert_ne!(OpenProcessToken(GetCurrentProcess(), 0xf01ff, &mut minha), 0, "abrir a ficha: {}", GetLastError());
        let base = ler_ficha(minha, false);
        for k in 0..40u32 {
            let todos: Vec<&Sid> = base.grupos.iter().map(|g| &g.0).chain([&base.usuario]).collect();
            let par = |s: &Sid| SidComAtributos { sid: s.bytes().as_ptr(), atributos: 0 };
            let mut nega: Vec<_> = Vec::new();
            let mut restritos: Vec<_> = Vec::new();
            for s in &todos {
                // O rótulo de integridade está entre os grupos, mas não é um deles.
                if s.bytes()[7] == 16 {
                    continue;
                }
                if k % 3 != 0 && sorte.ate(4) == 0 {
                    nega.push(par(s));
                }
                if k % 4 >= 2 && sorte.ate(3) == 0 {
                    restritos.push(par(s));
                }
            }
            let outro = Sid::novo(5, &[21, 1, 2, 3, 1000]);
            if k % 4 >= 2 {
                restritos.push(par(&outro));
            }
            let so_gravar = k % 8 >= 6;
            let (mut nova, mut copia) = (null_mut(), null_mut());
            let lista = |v: &[SidComAtributos]| v.iter().map(|s| sid(s.sid)).collect::<Vec<_>>();
            let sinais = if so_gravar { 8 } else { 0 } | u32::from(k % 5 == 4);
            assert_ne!(
                CreateRestrictedToken(
                    minha, sinais, nega.len() as u32, nega.as_ptr(), 0, null(), restritos.len() as u32, restritos.as_ptr(), &mut nova,
                ),
                0, "ficha restrita: {}", GetLastError()
            );
            assert_ne!(DuplicateTokenEx(nova, 0xf01ff, null(), 2, 2, &mut copia), 0, "cópia: {}", GetLastError());
            let mut esperada = base.restringir(sinais, &lista(&nega), &lista(&restritos));
            let mudar = |esperada: &mut Ficha, ligar: bool| {
                // Todos os privilégios que esta ficha tem.
                esperada.mudar_privilegios(u64::MAX, ligar);
                let p = informacao(copia, 3);
                let mut p: Vec<u32> = std::slice::from_raw_parts(p.as_ptr().cast::<u32>(), 1 + 3 * *p.as_ptr().cast::<u32>() as usize).to_vec();
                p[1..].chunks_mut(3).for_each(|x| x[2] = if ligar { 2 } else { 0 });
                assert_ne!(AdjustTokenPrivileges(copia, 0, p.as_ptr(), 0, null_mut(), null_mut()), 0);
                if std::env::var("VER").is_ok() { println!("ligar {ligar}: erro {}", GetLastError()); }
            };
            if k % 5 == 1 {
                mudar(&mut esperada, true);
            }
            if k % 3 == 1 {
                let nivel = [0, 0x1000, 0x1500][sorte.ate(3) as usize];
                esperada.mudar_integridade(nivel).expect("baixar");
                let nivel = Sid::integridade(nivel);
                let r = SidComAtributos { sid: nivel.bytes().as_ptr(), atributos: 0x20 };
                assert_ne!(SetTokenInformation(copia, 25, (&raw const r).cast(), 16), 0, "integridade: {}", GetLastError());
            }
            if k % 7 == 1 {
                mudar(&mut esperada, false);
                mudar(&mut esperada, true);
            }
            let nova = ler_ficha(copia, so_gravar);
            assert!(nova == esperada, "ficha enfraquecida diferente da do Windows: privilégios {:#x} e {:#x}, integridade {:#x}, resto igual {}",
                nova.privilegios, esperada.privilegios, nova.integridade, nova == Ficha { privilegios: nova.privilegios, ..esperada.clone() });
            v.push((copia, nova));
        }
    }
    v
}

pub struct Sorte(pub u64);
impl Sorte {
    pub fn numero(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn ate(&mut self, n: u64) -> u64 {
        (self.numero() >> 20) % n
    }
}

const MAPAS: [Mapa; 3] = [
    Mapa { ler: 0x12_0089, gravar: 0x12_0116, executar: 0x12_00a0, tudo: 0x1f_01ff },
    Mapa { ler: 0x2_0019, gravar: 0x2_0006, executar: 0x2_0019, tudo: 0xf_003f },
    Mapa { ler: 0x2_0001, gravar: 0x2_0002, executar: 0x12_0000, tudo: 0x1f_0003 },
];

fn acesso(s: &mut Sorte, m: &Mapa) -> u32 {
    match s.ate(9) {
        0 => m.ler,
        1 => m.gravar,
        2 => m.executar,
        3 => m.tudo,
        4 => 1 << s.ate(9),
        5 => 0x1_0000 << s.ate(5),
        _ => (s.numero() as u32) & 0x1f_01ff,
    }
}

/// Guarda casos para o nosso kernel repetir. As identidades deste computador viram fictícias: só
/// importa quais são iguais entre si. Formato: `usuario/src/bin/quem.rs`.
#[derive(Default)]
pub struct Gravador {
    pub b: Vec<u8>,
    pub fichas: Vec<Ficha>,
    trocados: std::collections::BTreeMap<Sid, Sid>,
}

impl Gravador {
    fn sid(&mut self, s: &Sid) -> Sid {
        let b = s.bytes();
        let pessoal = b[7] > 10 && b[7] != 16 || b[7] == 5 && matches!(b.get(8), Some(5 | 21));
        if !pessoal {
            return s.clone();
        }
        let n = self.trocados.len() as u32;
        let mut partes = vec![0; b[1].into()];
        partes[0] = b[8].into();
        *partes.last_mut().expect("partes") = 1000 + n;
        self.trocados.entry(s.clone()).or_insert_with(|| Sid::novo(b[7], &partes)).clone()
    }
    fn regras(&mut self, v: &Option<Vec<Regra>>) -> Option<Vec<Regra>> {
        v.as_ref().map(|v| v.iter().map(|r| Regra { quem: self.sid(&r.quem), ..r.clone() }).collect())
    }
    pub fn numero(&mut self, n: u32) {
        self.b.extend(n.to_le_bytes());
    }
    fn bloco(&mut self, b: Vec<u8>) {
        self.numero(b.len() as u32);
        self.b.extend(b);
    }
    pub fn descritor(&mut self, d: Option<&Descritor>) {
        let Some(d) = d else { return self.numero(0) };
        let d = Descritor {
            dono: d.dono.as_ref().map(|s| self.sid(s)), grupo: d.grupo.as_ref().map(|s| self.sid(s)),
            permissoes: self.regras(&d.permissoes), sistema: self.regras(&d.sistema),
        };
        self.bloco(d.gravar());
    }
    pub fn ficha(&mut self, f: &Ficha) -> u32 {
        let nova = Ficha {
            usuario: self.sid(&f.usuario), dono: self.sid(&f.dono), grupo: self.sid(&f.grupo),
            grupos: f.grupos.iter().map(|(s, a)| (self.sid(s), *a)).collect(),
            restritos: f.restritos.iter().map(|s| self.sid(s)).collect(), permissoes: self.regras(&f.permissoes), ..f.clone()
        };
        let i = self.fichas.iter().position(|x| *x == nova).unwrap_or_else(|| {
            self.fichas.push(nova);
            self.fichas.len() - 1
        });
        i as u32
    }
    /// Erro e valor.
    pub fn resposta(&mut self, r: Result<u32, u32>) {
        self.numero(r.err().unwrap_or(0));
        self.numero(r.unwrap_or(0));
    }
    pub fn salvar(mut self, arquivo: &str) {
        let casos = std::mem::take(&mut self.b);
        self.numero(self.fichas.len() as u32);
        for f in std::mem::take(&mut self.fichas) {
            self.bloco(f.gravar());
        }
        self.b.extend(casos);
        std::fs::write(arquivo, &self.b).expect("gravar o arquivo");
        println!("{arquivo}: {} bytes", self.b.len());
    }
}

pub fn rodar(total: u64, semente: u64, mut gravador: Option<&mut Gravador>) -> bool {
    if let Some(g) = &mut gravador {
        g.numero(total as u32);
    }
    let mut s = Sorte((semente * 0x9e37_79b9_7f4a_7c15) | 1);
    let fichas = fichas(&mut s);
    let (mut diferentes, mut dados) = (0, 0);
    for n in 0..total {
        let (h, f) = &fichas[s.ate(fichas.len() as u64) as usize];
        let m = MAPAS[s.ate(3) as usize];
        let quem = |s: &mut Sorte| match s.ate(10) {
            0 | 1 => f.usuario.clone(),
            2 => Sid::todos(),
            3 => Sid::direitos_do_dono(),
            4 => Sid::novo(5, &[21, 1, 2, 3, 1000]),
            5 if !f.restritos.is_empty() => f.restritos[s.ate(f.restritos.len() as u64) as usize].clone(),
            _ => f.grupos[s.ate(f.grupos.len() as u64) as usize].0.clone(),
        };
        let d = Descritor {
            dono: (s.ate(40) != 0).then(|| quem(&mut s)),
            grupo: (s.ate(40) != 0).then(|| quem(&mut s)),
            permissoes: (s.ate(12) != 0).then(|| {
                (0..s.ate(6)).map(|_| Regra {
                    tipo: [0, 0, 0, 1, 1, 0][s.ate(6) as usize],
                    sinais: if s.ate(8) == 0 { 8 } else { s.ate(4) as u8 },
                    acesso: if s.ate(5) == 0 { 0x1000_0000 << s.ate(4) } else { acesso(&mut s, &m) },
                    quem: quem(&mut s),
                }).collect()
            }),
            sistema: (s.ate(3) == 0).then(|| {
                (0..s.ate(3)).map(|_| Regra {
                    tipo: ROTULO, sinais: if s.ate(6) == 0 { 8 } else { 0 }, acesso: s.ate(8) as u32,
                    quem: Sid::integridade([0, 0x1000, 0x2000, 0x2100, 0x3000, 0x4000][s.ate(6) as usize]),
                }).collect()
            }),
        };
        let mut pedido = acesso(&mut s, &m);
        match s.ate(12) {
            0..=2 => pedido = O_MAXIMO,
            3 => pedido |= O_MAXIMO,
            4 => pedido |= LISTA_DE_AUDITORIA,
            5 => pedido = 0,
            6 if s.ate(6) == 0 => pedido |= 0x8000_0000,
            _ => {}
        }
        let b = d.gravar();
        assert_eq!(Descritor::ler(&b).as_ref(), Some(&d), "ler o que gravamos");
        let (mut usados, mut quanto, mut dado, mut certo) = ([0u64; 64], 512, 0, 0);
        let mapa = [m.ler, m.gravar, m.executar, m.tudo];
        // SAFETY: todos os ponteiros são de variáveis vivas, e o descritor está na forma binária.
        let windows = unsafe {
            let r = AccessCheck(b.as_ptr(), *h, pedido, &mapa, usados.as_mut_ptr().cast(), &mut quanto, &mut dado, &mut certo);
            if r != 0 && certo != 0 { Ok(dado) } else { Err(GetLastError()) }
        };
        let nosso = f.decidir(&d, pedido, &m).map_err(Recusa::codigo);
        dados += u32::from(windows.is_ok());
        if let Some(g) = &mut gravador {
            let i = g.ficha(f);
            [i, pedido, m.ler, m.gravar, m.executar, m.tudo].into_iter().for_each(|v| g.numero(v));
            g.resposta(windows);
            g.descritor(Some(&d));
        }
        if nosso != windows {
            diferentes += 1;
            if diferentes <= 6 {
                let nome = |x: &Sid| {
                    let mut t = format!("{}-{:x?}", x.bytes()[7], &x.bytes()[8..x.bytes().len().min(16)]);
                    if *x == f.usuario {
                        t += if f.usuario_so_nega { "(eu,nega)" } else { "(eu)" };
                    }
                    if let Some(g) = f.grupos.iter().find(|g| g.0 == *x) {
                        t += &format!("(grupo {:x})", g.1);
                    }
                    t + if f.restritos.contains(x) { "(restrito)" } else { "" }
                };
                println!("caso {n}: pedido {pedido:#x}, mapa {m:x?}, dono {:?}", d.dono.as_ref().map(nome));
                for r in d.sistema.iter().flatten().chain(d.permissoes.iter().flatten()) {
                    println!("   tipo {:x} sinais {} acesso {:#x} {}", r.tipo, r.sinais, r.acesso, nome(&r.quem));
                }
                println!("   livre {}, restritos {}, só gravar {}, privilégios {:#x}, integridade {:#x} {}; nosso {nosso:x?}, Windows {windows:x?}",
                    d.permissoes.is_none(), f.restritos.len(), f.restringe_so_gravar, f.privilegios, f.integridade, f.obedece_integridade);
            }
        }
    }
    println!("{total} decisões, {dados} concedidas, {diferentes} diferentes, {} fichas", fichas.len());
    diferentes == 0
}
