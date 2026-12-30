//! Cria objetos com nome usando uma ficha e tenta abri-los com outra, no Windows e no modelo.
//! Os objetos são deste processo e somem ao fechar.

use crate::seguranca::{fichas, Gravador, Sorte, H};
use basculante_comum::estado::{Erro, Estado, Id, Tipo};
use basculante_comum::regioes::Secao;
use basculante_comum::seguranca::*;
use std::ptr::{null, null_mut};

#[repr(C)]
struct Atributos {
    tamanho: u32,
    descritor: *const u8,
    herda: i32,
}

#[allow(clashing_extern_declarations)]
#[link(name = "kernel32")]
extern "system" {
    fn CreateEventExW(a: *const Atributos, nome: *const u16, sinais: u32, acesso: u32) -> H;
    fn CreateMutexExW(a: *const Atributos, nome: *const u16, sinais: u32, acesso: u32) -> H;
    fn CreateSemaphoreExW(a: *const Atributos, atual: i32, maximo: i32, nome: *const u16, sinais: u32, acesso: u32) -> H;
    fn CreateJobObjectW(a: *const Atributos, nome: *const u16) -> H;
    fn CreateFileMappingW(f: H, a: *const Atributos, protecao: u32, alto: u32, baixo: u32, nome: *const u16) -> H;
    fn OpenEventW(acesso: u32, herda: i32, nome: *const u16) -> H;
    fn OpenMutexW(acesso: u32, herda: i32, nome: *const u16) -> H;
    fn OpenSemaphoreW(acesso: u32, herda: i32, nome: *const u16) -> H;
    fn OpenJobObjectW(acesso: u32, herda: i32, nome: *const u16) -> H;
    fn CreateThread(a: *const Atributos, p: usize, f: extern "system" fn(H) -> u32, x: H, o: u32, id: *mut u32) -> H;
    fn OpenProcess(acesso: u32, herda: i32, id: u32) -> H;
    fn OpenThread(acesso: u32, herda: i32, id: u32) -> H;
    fn GetCurrentThreadId() -> u32;
    fn GetCurrentProcess() -> H;
    fn GetCurrentThread() -> H;
    fn DuplicateHandle(p: H, h: H, q: H, r: *mut H, acesso: u32, herda: i32, opcoes: u32) -> i32;
    fn CloseHandle(h: H) -> i32;
    fn GetLastError() -> u32;
    fn SetLastError(e: u32);
}
#[link(name = "advapi32")]
extern "system" {
    fn SetThreadToken(t: *const H, ficha: H) -> i32;
    fn SetKernelObjectSecurity(h: H, quais: u32, d: *const u8) -> i32;
    fn GetKernelObjectSecurity(h: H, quais: u32, d: *mut u8, n: u32, r: *mut u32) -> i32;
}
#[link(name = "ntdll")]
#[allow(clashing_extern_declarations)]
extern "system" {
    // Documentada no Microsoft Learn, em winternl.h.
    fn NtQueryObject(h: H, qual: u32, d: *mut u32, n: u32, r: *mut u32) -> i32;
}

/// Evento, mutex, semáforo, job e seção, com a ordem de `especie`.
const MAPAS: [Mapa; 5] = [DE_EVENTO, DE_MUTEX, DE_SEMAFORO, DE_JOB, DE_SECAO];

type Resposta = Result<(u32, bool), u32>;

/// Acesso do handle, e se o objeto já existia.
pub fn resposta(h: H) -> (H, Resposta) {
    // SAFETY: chamadas simples sobre um handle nosso e um vetor vivo.
    unsafe {
        let e = GetLastError();
        if h.is_null() {
            return (h, Err(e));
        }
        let mut b = [0u32; 14];
        assert_eq!(NtQueryObject(h, 0, b.as_mut_ptr(), 56, null_mut()), 0);
        (h, Ok((b[1], e == 183)))
    }
}

fn criar(especie: usize, nome: &[u16], d: Option<&[u8]>) -> (H, Resposta) {
    let a = Atributos { tamanho: 24, descritor: d.map_or(null(), <[u8]>::as_ptr), herda: 0 };
    let a = if d.is_some() { &raw const a } else { null() };
    let (n, tudo) = (nome.as_ptr(), MAPAS[especie].tudo);
    // SAFETY: nome terminado em zero e descritor na forma binária, vivos durante a chamada.
    resposta(unsafe {
        SetLastError(0);
        match especie {
            0 => CreateEventExW(a, n, 0, tudo),
            1 => CreateMutexExW(a, n, 0, tudo),
            2 => CreateSemaphoreExW(a, 0, 1, n, 0, tudo),
            3 => CreateJobObjectW(a, n),
            _ => CreateFileMappingW(usize::MAX as H, a, 4, 0, 4096, n),
        }
    })
}

fn abrir(especie: usize, nome: &[u16], acesso: u32) -> (H, Resposta) {
    let n = nome.as_ptr();
    // SAFETY: nome vivo e terminado em zero.
    resposta(unsafe {
        SetLastError(0);
        match especie {
            0 => OpenEventW(acesso, 0, n),
            1 => OpenMutexW(acesso, 0, n),
            2 => OpenSemaphoreW(acesso, 0, n),
            _ => OpenJobObjectW(acesso, 0, n),
        }
    })
}

/// Dono, grupo, permissões e rótulo, como vieram.
pub fn descritor_cru(h: H) -> Result<Vec<u8>, u32> {
    let mut b = vec![0u8; 8192];
    let mut n = 0;
    // SAFETY: vetor vivo, com o tamanho informado.
    if unsafe { GetKernelObjectSecurity(h, 0x17, b.as_mut_ptr(), 8192, &mut n) } == 0 {
        // SAFETY: só lê o erro.
        return Err(unsafe { GetLastError() });
    }
    b.truncate(n as usize);
    Ok(b)
}

fn descritor(h: H) -> Descritor {
    let mut b = [0u8; 4096];
    let mut n = 0;
    // SAFETY: vetor vivo, com o tamanho informado. Dono, grupo, permissões e rótulo.
    unsafe {
        assert_ne!(GetKernelObjectSecurity(h, 0x17, b.as_mut_ptr(), 4096, &mut n), 0, "descritor: {}", GetLastError());
    }
    Descritor::ler(&b[..n as usize]).expect("descritor do Windows")
}

pub fn usar(ficha: H) {
    // SAFETY: ficha nossa, ou nula para voltar à do processo.
    assert_ne!(unsafe { SetThreadToken(null(), ficha) }, 0, "usar a ficha: {}", unsafe { GetLastError() });
}
fn fechar(h: H) {
    if !h.is_null() {
        // SAFETY: handle nosso, fechado uma vez.
        unsafe { CloseHandle(h) };
    }
}

fn codigo(e: Erro) -> u32 {
    match e {
        Erro::AcessoNegado => 5,
        Erro::FaltaPrivilegio => 1314,
        Erro::DonoInvalido => 1307,
        Erro::DescritorInvalido => 1338,
        Erro::RotuloInvalido => 1299,
        e => panic!("erro inesperado {e:?}"),
    }
}

fn tipo(especie: usize) -> Tipo {
    match especie {
        0 => Tipo::Evento { sinal: false, manual: false },
        1 => Tipo::Mutex { dono: None, vezes: 0, abandonado: false },
        2 => Tipo::Semaforo { atual: 0, maximo: 1 },
        3 => Tipo::Job(Default::default()),
        _ => Tipo::Secao(Secao::nova(4, 4096).expect("seção")),
    }
}

/// Outro handle com o acesso pedido; os handles são da mesma ficha.
fn duplicar(h: H, acesso: u32) -> (H, Resposta) {
    // SAFETY: handle nosso, no próprio processo.
    resposta(unsafe {
        SetLastError(0);
        let mut r = null_mut();
        DuplicateHandle(GetCurrentProcess(), h, GetCurrentProcess(), &mut r, acesso, 0, 0);
        r
    })
}

pub fn rodar(total: u64, semente: u64, mut gravador: Option<&mut Gravador>) -> bool {
    let mut s = Sorte((semente * 0x9e37_79b9_7f4a_7c15) | 1);
    let nome = |n: u64| -> Vec<u16> { format!("Local\\basculante-{}-{n}\0", std::process::id()).encode_utf16().collect() };
    // Só servem as fichas que alcançam a pasta de nomes da sessão.
    let livre = Descritor {
        sistema: Some(vec![Regra { tipo: ROTULO, sinais: 0, acesso: 1, quem: Sid::integridade(0) }]), ..Default::default()
    }.gravar();
    let fichas: Vec<_> = fichas(&mut s).into_iter().filter(|(h, _)| {
        let n = nome(u64::MAX);
        let (dono, r) = criar(0, &n, Some(&livre));
        r.expect("objeto aberto a todos");
        usar(*h);
        let (a, r) = abrir(0, &n, 0x1f_0003);
        let (b, c) = criar(0, &nome(u64::MAX - 1), None);
        usar(null_mut());
        [dono, a, b].into_iter().for_each(fechar);
        r.is_ok() && c.is_ok()
    }).collect();
    // Regras que a pasta de nomes da sessão passa adiante: as que o Windows dá a um job sem descritor.
    let (h, r) = criar(3, &nome(u64::MAX - 2), None);
    r.expect("job");
    let herdadas = descritor(h).permissoes.expect("lista da pasta");
    fechar(h);
    let herdadas: Vec<_> = herdadas.into_iter().map(|r| Regra { acesso: 0x1000_0000, ..r }).collect();
    let mut diferentes = 0;
    let mut contas = [0; 4];
    if let Some(g) = &mut gravador {
        g.descritor(Some(&Descritor { permissoes: Some(herdadas.clone()), ..Default::default() }));
        g.numero(total as u32);
    }
    for n in 0..total {
        let (ha, a) = &fichas[s.ate(fichas.len() as u64) as usize];
        let (hb, b) = &fichas[s.ate(fichas.len() as u64) as usize];
        let especie = s.ate(5) as usize;
        let m = &MAPAS[especie];
        let quem = |s: &mut Sorte| match s.ate(6) {
            0..=2 => a.usuario.clone(),
            3 => Sid::todos(),
            _ => a.grupos[s.ate(a.grupos.len() as u64) as usize].0.clone(),
        };
        let acesso = |s: &mut Sorte| match s.ate(8) {
            0 => m.tudo,
            1..=3 => 0x1000_0000 << s.ate(4),
            4 => O_MAXIMO,
            5 => 1 << s.ate(6),
            6 => 0x1_0000 << s.ate(5),
            _ => s.numero() as u32 & 0x1f_003f,
        };
        let um_descritor = |s: &mut Sorte| Descritor {
            dono: (s.ate(4) == 0).then(|| quem(s)),
            grupo: (s.ate(4) == 0).then(|| quem(s)),
            permissoes: (s.ate(5) != 0).then(|| (0..s.ate(4)).map(|_| Regra {
                tipo: u8::from(s.ate(4) == 0), sinais: if s.ate(6) == 0 { 8 } else { 0 }, acesso: acesso(s) & !O_MAXIMO, quem: quem(s),
            }).collect()),
            sistema: (s.ate(4) == 0).then(|| vec![Regra {
                tipo: ROTULO, sinais: 0, acesso: s.ate(8) as u32, quem: Sid::integridade([0, 0x1000, 0x2000, 0x3000][s.ate(4) as usize]),
            }]),
        };
        let dado = (s.ate(3) != 0).then(|| um_descritor(&mut s));
        let troca = um_descritor(&mut s);
        let quais = [1, 2, 4, 0x10, 7, 0x17][s.ate(6) as usize];
        let bytes = dado.as_ref().map(Descritor::gravar);
        let nome = nome(n);
        let pedido = acesso(&mut s);
        // Uma seção sem execução não pede para executar.
        let pedido_ao_criar = if especie == 4 { Secao::nova(4, 4096).expect("seção").acesso() } else { m.tudo };

        usar(*ha);
        let (h1, criado) = criar(especie, &nome, bytes.as_deref());
        usar(*hb);
        let (h2, aberto) = if especie < 4 && !h1.is_null() { abrir(especie, &nome, pedido) } else { (null_mut(), Err(0)) };
        let segundo = acesso(&mut s);
        let (h4, dobrado) = if h2.is_null() { (null_mut(), Err(0)) } else { duplicar(h2, segundo) };
        let (h3, de_novo) = if h1.is_null() { (null_mut(), Err(0)) } else { criar(especie, &nome, None) };
        let guardado = criado.is_ok().then(|| { usar(null_mut()); descritor(h1) });
        // Troca partes pelo handle de quem criou, que tem todos os direitos.
        usar(*ha);
        let bytes = troca.gravar();
        let trocado = guardado.is_some().then(|| {
            // SAFETY: descritor na forma binária, vivo durante a chamada.
            let r = unsafe { if SetKernelObjectSecurity(h1, quais, bytes.as_ptr()) != 0 { Ok(()) } else { Err(GetLastError()) } };
            usar(null_mut());
            r.map(|()| descritor(h1))
        });
        usar(null_mut());
        [h1, h2, h3, h4].into_iter().for_each(fechar);

        let mut e = Estado::default();
        e.mudar_herdadas(Some(herdadas.clone()));
        let [pa, pb] = [a, b].map(|f| {
            let p = e.criar_processo(None).expect("processo").0;
            e.dar_ficha(p, f.clone()).expect("ficha");
            p
        });
        let nome = || Some(String::from("nome"));
        let ver = |e: &Estado, p: Id, r: Result<(u32, bool), Erro>| r.map(|(h, ja)| (e.handle(p, h).expect("handle").acesso, ja)).map_err(codigo);
        let r = e.criar_guardado(pa, nome(), tipo(especie), pedido_ao_criar, false, dado.as_ref());
        let nosso_criado = ver(&e, pa, r);
        let meu = r.map(|r| r.0).ok();
        // Lê direto, porque o handle pode não ter direito de ler.
        let modelo = meu.map(|h| e.descritor(pa, h, 0x17).expect("ler"));
        let nosso_aberto = if especie < 4 && meu.is_some() { Some(e.abrir_nome(pb, "nome", &tipo(especie), pedido, false).map(|h| (h, false))) } else { None };
        let nosso_dobrado = nosso_aberto.and_then(Result::ok).map_or(Err(0), |(h, _)| {
            let r = e.duplicar(pb, h, pb, Some(segundo), false).map(|h| (h, false));
            ver(&e, pb, r)
        });
        let nosso_aberto = nosso_aberto.map_or(Err(0), |r| ver(&e, pb, r));
        let nosso_de_novo = if meu.is_some() { let r = e.criar(pb, nome(), tipo(especie), pedido_ao_criar, false); ver(&e, pb, r) } else { Err(0) };
        let nosso_trocado = meu.map(|h| e.mudar_descritor(pa, h, quais, &troca).map(|()| e.descritor(pa, h, 0x17).expect("ler")).map_err(codigo));
        if let Some(g) = &mut gravador {
            let (a, b) = (g.ficha(a), g.ficha(b));
            [a, b, especie as u32, pedido, segundo, quais].into_iter().for_each(|v| g.numero(v));
            g.descritor(dado.as_ref());
            g.descritor(Some(&troca));
            [criado, aberto, dobrado, de_novo].into_iter().for_each(|r| g.resposta(r.map(|r| r.0)));
            g.descritor(guardado.as_ref());
            let t = trocado.clone().unwrap_or(Err(0));
            g.resposta(t.as_ref().map(|_| 0).map_err(|e| *e));
            g.descritor(t.ok().as_ref());
        }
        contas[0] += u32::from(criado.is_ok());
        contas[1] += u32::from(aberto.is_ok());
        contas[2] += u32::from(de_novo.is_ok());
        let igual = trocado == nosso_trocado && criado == nosso_criado && dobrado == nosso_dobrado && guardado == modelo && aberto == nosso_aberto && de_novo == nosso_de_novo;
        if !igual {
            diferentes += 1;
            if diferentes <= 6 {
                let sid = |x: &Sid| format!("{}-{:x?}{}{}", x.bytes()[7], &x.bytes()[8..x.bytes().len().min(12)], if *x == a.usuario { "(eu)" } else { "" },
                    a.grupos.iter().find(|g| g.0 == *x).map_or(String::new(), |g| format!("({:x})", g.1)));
                let ver = |d: &Descritor| {
                    let regras = |v: &Option<Vec<Regra>>| v.as_ref().map(|v| v.iter().map(|r| format!("{}/{}/{:x} {}", r.tipo, r.sinais, r.acesso, sid(&r.quem))).collect::<Vec<_>>());
                    format!("dono {:?} grupo {:?} lista {:?} sistema {:?}", d.dono.as_ref().map(sid), d.grupo.as_ref().map(sid), regras(&d.permissoes), regras(&d.sistema))
                };
                println!("caso {n}, espécie {especie}, pedido {pedido:#x}, integridades {:#x} {:#x}, restritos {} {}", a.integridade, b.integridade, a.restritos.len(), b.restritos.len());
                println!("   dado {:?}", dado.as_ref().map(ver));
                if trocado != nosso_trocado { println!("   trocar {quais:#x} por {}:\n nosso {:?}\n Windows {:?}", ver(&troca), nosso_trocado.as_ref().map(|r| r.as_ref().map(ver)), trocado.as_ref().map(|r| r.as_ref().map(ver))); }
                if criado != nosso_criado { println!("   criar: nosso {nosso_criado:x?}, Windows {criado:x?}"); }
                if guardado != modelo { println!("   descritor: nosso {:?}\n           Windows {:?}", modelo.as_ref().map(ver), guardado.as_ref().map(ver)); }
                if aberto != nosso_aberto { println!("   abrir: nosso {nosso_aberto:x?}, Windows {aberto:x?}"); }
                if dobrado != nosso_dobrado { println!("   duplicar {aberto:x?} com {segundo:#x}: nosso {nosso_dobrado:x?}, Windows {dobrado:x?}"); }
                if de_novo != nosso_de_novo { println!("   criar de novo: nosso {nosso_de_novo:x?}, Windows {de_novo:x?}"); }
            }
        }
    }
    println!("{total} objetos, {} criados, {} abertos, {} criados de novo, {diferentes} diferentes, {} fichas", contas[0], contas[1], contas[2], fichas.len());
    diferentes == 0 && de_processos(&mut s, &fichas, total / 4)
}


extern "system" fn nada(_: H) -> u32 {
    0
}

fn de_processos(s: &mut Sorte, fichas: &[(H, Ficha)], total: u64) -> bool {
    // SAFETY: handles que valem sempre.
    let ds = unsafe { [descritor(GetCurrentProcess()), descritor(GetCurrentThread())] };
    if std::env::var("VER").is_ok() { println!("{ds:x?}"); }
    let mut diferentes = 0;
    for (h, f) in fichas {
        usar(*h);
        let (e, _) = criar(0, &[0], None);
        // SAFETY: a thread só devolve zero.
        let t = unsafe { CreateThread(null(), 0, nada, null_mut(), 0, null_mut()) };
        usar(null_mut());
        // Threads levam a integridade do processo, não a de quem as criou.
        let dona = Ficha { integridade: 0x2000, ..f.clone() };
        for (nome, h, m, nosso) in [("evento", e, &MAPAS[0], Ok(Descritor::default())), ("thread", t, &DE_THREAD, dona.novo_descritor(None, None, &DE_THREAD, Some(3)))] {
            let d = descritor(h);
            fechar(h);
            if Ok(&d) != nosso.as_ref() {
                diferentes += 1;
                if diferentes < 4 { println!("{nome} sem descritor, {m:x?}\n nosso   {nosso:x?}\n Windows {d:x?}\n lista da ficha {:x?}", f.permissoes); }
            }
        }
    }
    let mut dados = 0;
    for _ in 0..total {
        let (h, f) = &fichas[s.ate(fichas.len() as u64) as usize];
        let qual = s.ate(2) as usize;
        let pedido = match s.ate(6) {
            0 => O_MAXIMO,
            1 => 0x1000_0000 << s.ate(4),
            2 => s.numero() as u32 & 0x1f_ffff,
            _ => 1 << s.ate(21),
        };
        // SAFETY: só abre este processo e esta thread, e fecha.
        let (a, r) = unsafe {
            let (p, t) = (std::process::id(), GetCurrentThreadId());
            usar(*h);
            SetLastError(0);
            let r = resposta(if qual == 0 { OpenProcess(pedido, 0, p) } else { OpenThread(pedido, 0, t) });
            usar(null_mut());
            r
        };
        fechar(a);
        let r = r.map(|r| r.0);
        dados += u32::from(r.is_ok());
        let nosso = f.abrir(&ds[qual], pedido, &[DE_PROCESSO, DE_THREAD][qual]).map_err(Recusa::codigo)
            .map(|a| com_brindes(a, [BRINDES_PROCESSO, BRINDES_THREAD][qual]));
        if r != nosso {
            diferentes += 1;
            if diferentes < 12 {
                println!("{} pedido {pedido:#x}, integridade {:#x}, restritos {}: nosso {nosso:x?}, Windows {r:x?}", ["processo", "thread"][qual], f.integridade, f.restritos.len());
            }
        }
    }
    println!("{total} aberturas de processo e thread, {dados} concedidas, {diferentes} diferentes");
    diferentes == 0
}
