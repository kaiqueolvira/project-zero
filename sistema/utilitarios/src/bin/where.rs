//! `where`: em que pastas estão os arquivos de um nome. Requisitos em `specs/U06/SPEC.md`, R43 a R56.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;
use utilitarios::argumentos::{como_em_c, resto_da_linha};
use utilitarios::texto::{codificar, maiusculas};
use utilitarios::*;

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn FileTimeToLocalFileTime(de: *const u32, para: *mut u32) -> i32;
    fn FileTimeToSystemTime(de: *const u32, para: *mut u16) -> i32;
    fn GetDateFormatW(l: u32, op: u32, t: *const u16, m: usize, p: *mut u16, n: i32) -> i32;
    fn GetTimeFormatW(l: u32, op: u32, t: *const u16, m: usize, p: *mut u16, n: i32) -> i32;
}

const AJUDA_PT: &str = "\nWHERE [/R pasta] [/Q] [/F] [/T] nome ...\n\n\
Mostra onde estão os arquivos com esses nomes. Procura na pasta atual e nas do PATH.\n\n  \
/R pasta     Procura nessa pasta e em todas dentro dela.\n  \
/Q           Não mostra nada; só o código de término diz se achou.\n  \
/F           Cada caminho entre aspas.\n  \
/T           Mostra também tamanho, data e hora.\n  \
nome         Pode ter * e ?. Sem extensão, tenta também as do PATHEXT.\n  \
$VAR:nome    Procura nas pastas da variável VAR.\n  \
p1;p2:nome   Procura nessas pastas.\n\n\
Código: 0 se achou, 1 se não achou, 2 se houve erro.\n";
const AJUDA_EN: &str = "\nWHERE [/R folder] [/Q] [/F] [/T] name ...\n\n\
Shows where files with these names are. Looks in the current folder and in those of PATH.\n\n  \
/R folder    Looks in this folder and in all folders inside it.\n  \
/Q           Shows nothing; only the exit code tells if something was found.\n  \
/F           Each path in quotes.\n  \
/T           Also shows size, date and time.\n  \
name         May have * and ?. With no extension, those of PATHEXT are tried too.\n  \
$VAR:name    Looks in the folders of variable VAR.\n  \
p1;p2:name   Looks in these folders.\n\n\
Exit code: 0 if found, 1 if not found, 2 on error.\n";

fn aparar(t: &[u16]) -> &[u16] {
    let vale = |c: &u16| !matches!(c, 32 | 9);
    match (t.iter().position(vale), t.iter().rposition(vale)) {
        (Some(a), Some(b)) => &t[a..=b],
        _ => &[],
    }
}

fn falhar(m: &str, nome: Option<&[u16]>) -> ! {
    reclamar(m, nome);
    sair(2)
}

#[derive(Default)]
struct Pedido {
    raiz: Option<Vec<u16>>,
    calado: bool,
    aspas: bool,
    detalhes: bool,
    nomes: Vec<Vec<u16>>,
}

fn entender() -> Pedido {
    let lista = como_em_c(resto_da_linha());
    // Observado: espaços nas pontas não contam.
    let cruas = lista;
    let lista: Vec<Vec<u16>> = cruas.iter().map(|a| aparar(a).to_vec()).collect();
    if lista.is_empty() {
        ajudar(fala(AJUDA_PT, AJUDA_EN));
        sair(2)
    }
    let mut p = Pedido::default();
    let mut ajuda = false;
    let mut i = 0;
    let repetida = || {
        falhar(
            fala("WHERE: opção repetida", "WHERE: repeated option"),
            None,
        )
    };
    while i < lista.len() {
        let um = &lista[i];
        i += 1;
        if um.is_empty() {
            falhar(fala("WHERE: nome vazio", "WHERE: empty name"), None)
        }
        if !matches!(um[0], 47 | 45) {
            p.nomes.push(um.clone());
            continue;
        }
        let dois_pontos = um.iter().position(|&c| c == 58);
        let letra = match um[1..dois_pontos.unwrap_or(um.len())] {
            // Um espaço antes da barra ou do traço já não faz uma opção.
            _ if cruas[i - 1][0] != um[0] => 0,
            [c] if c < 128 => (c as u8).to_ascii_uppercase(),
            _ => 0,
        };
        let onde = match letra {
            b'?' => &mut ajuda,
            b'Q' => &mut p.calado,
            b'F' => &mut p.aspas,
            b'T' => &mut p.detalhes,
            b'R' => {
                let pasta = match dois_pontos {
                    Some(d) => Some(&um[d + 1..]),
                    None => lista.get(i).map(|v| &v[..]),
                };
                i += dois_pontos.is_none() as usize;
                match pasta {
                    Some(v) if !v.is_empty() && !matches!(v[0], 47 | 45) => {
                        if p.raiz.replace(v.to_vec()).is_some() {
                            repetida()
                        }
                    }
                    _ => falhar(
                        fala("WHERE: /R pede uma pasta", "WHERE: /R needs a folder"),
                        None,
                    ),
                }
                continue;
            }
            // Só a barra faz uma opção desconhecida; com traço, é um nome.
            _ if um[0] == 45 => {
                p.nomes.push(um.clone());
                continue;
            }
            _ => falhar(
                fala("WHERE: opção desconhecida", "WHERE: unknown option"),
                Some(um),
            ),
        };
        if dois_pontos.is_some() {
            falhar(
                fala(
                    "WHERE: a opção não tem valor",
                    "WHERE: the option takes no value",
                ),
                Some(um),
            )
        }
        if core::mem::replace(onde, true) {
            repetida()
        }
    }
    if ajuda {
        if lista.len() > 1 {
            falhar(fala("WHERE: /? vai sozinha", "WHERE: /? goes alone"), None)
        }
        ajudar(fala(AJUDA_PT, AJUDA_EN));
        sair(0)
    }
    if p.nomes.is_empty() {
        falhar(
            fala("WHERE: falta o nome", "WHERE: a name is missing"),
            None,
        )
    }
    p
}

/// Maiúsculas só de A a Z. Observado: ao comparar nomes de arquivo, letra com acento não muda.
fn simples(t: &[u16]) -> Vec<u16> {
    let troca = |&c: &u16| if matches!(c, 97..=122) { c - 32 } else { c };
    t.iter().map(troca).collect()
}

/// `*` vale por qualquer trecho, e `?`, por uma letra. Tudo em maiúsculas.
fn combina(modelo: &[u16], nome: &[u16]) -> bool {
    let (mut m, mut n) = (0, 0);
    let mut volta = None;
    while n < nome.len() {
        match modelo.get(m) {
            Some(42) => {
                volta = Some((m + 1, n));
                m += 1
            }
            Some(&c) if c == 63 || c == nome[n] => {
                m += 1;
                n += 1
            }
            _ => match &mut volta {
                Some((a, b)) => {
                    *b += 1;
                    (m, n) = (*a, *b)
                }
                None => return false,
            },
        }
    }
    modelo[m..].iter().all(|&c| c == 42)
}

/// Um nome procurado: ele mesmo e ele com cada extensão do `PATHEXT`.
struct Modelo {
    formas: Vec<Vec<u16>>,
    achou: bool,
}
impl Modelo {
    fn novo(nome: &[u16], extensoes: &[Vec<u16>]) -> Self {
        let nome = simples(nome);
        let mut formas = Vec::with_capacity(1 + extensoes.len());
        for e in extensoes {
            formas.push([&nome[..], e].concat())
        }
        formas.insert(0, nome);
        Self {
            formas,
            achou: false,
        }
    }
    /// Quantas vezes o arquivo é mostrado: uma se o nome combina; senão, uma por extensão.
    fn vezes(&self, nome: &[u16]) -> usize {
        let nome = simples(nome);
        let sem_ponto = !nome.contains(&46);
        let mut com = nome.clone();
        com.push(46);
        // Só um ponto do modelo vale pelo ponto que falta no nome.
        let vale =
            |f: &[u16]| combina(f, &nome) || sem_ponto && f.contains(&46) && combina(f, &com);
        if vale(&self.formas[0]) {
            return 1;
        }
        self.formas[1..].iter().filter(|f| vale(f)).count()
    }
}

struct Mostra {
    saida: Saida,
    pagina: u32,
    calado: bool,
    aspas: bool,
    detalhes: bool,
}
impl Mostra {
    fn arquivo(&mut self, pasta: &[u16], a: &Achado) {
        if self.calado {
            return;
        }
        let mut t = Vec::new();
        if self.detalhes {
            let tamanho = (a.tamanho[0] as u64) << 32 | a.tamanho[1] as u64;
            let [data, hora] = quando(&a.datas[4..]);
            t.extend(alloc::format!("{tamanho:>10}   ").encode_utf16());
            t.extend(data);
            t.extend([32; 6]);
            t.extend(hora);
            t.extend([32; 2])
        }
        let aspas = &[34][..self.aspas as usize];
        for parte in [aspas, pasta, a.nome(), aspas, &[13, 10]] {
            t.extend_from_slice(parte)
        }
        self.saida.por(&codificar(self.pagina, &t))
    }
}

/// Data e hora locais, na forma curta da pessoa.
fn quando(gravado: &[u32]) -> [Vec<u16>; 2] {
    const DA_PESSOA: u32 = 0x400;
    let (mut local, mut partes) = ([0u32; 2], [0u16; 8]);
    let mostrar =
        |f: unsafe extern "system" fn(u32, u32, *const u16, usize, *mut u16, i32) -> i32,
         partes: &[u16; 8]| {
            let mut v = alloc::vec![0; 100];
            // SAFETY: a data tem as oito partes, e o destino, o tamanho dito.
            let n = unsafe { f(DA_PESSOA, 0, partes.as_ptr(), 0, v.as_mut_ptr(), 100) };
            v.truncate((n - 1).max(0) as usize);
            v
        };
    // SAFETY: os três têm o tamanho que as funções pedem.
    unsafe {
        FileTimeToLocalFileTime(gravado.as_ptr(), local.as_mut_ptr());
        FileTimeToSystemTime(local.as_ptr(), partes.as_mut_ptr());
    }
    [
        mostrar(GetDateFormatW, &partes),
        mostrar(GetTimeFormatW, &partes),
    ]
}

/// Chama `f` para cada item da pasta, que termina em `\`.
fn listar(pasta: &[u16], mut f: impl FnMut(&Achado)) {
    let mut a = Achado::novo();
    let tudo = com_zero(&[pasta, &[42]].concat());
    // SAFETY: o nome termina em zero, e `a` recebe o achado.
    let h = unsafe { FindFirstFileW(tudo.as_ptr(), &mut a) };
    if h == INVALIDO {
        return;
    }
    loop {
        f(&a);
        // SAFETY: busca aberta por nós.
        if unsafe { FindNextFileW(h, &mut a) } == 0 {
            break;
        }
    }
    // SAFETY: busca aberta por nós.
    unsafe { FindClose(h) };
}

fn com_barra(mut pasta: Vec<u16>) -> Vec<u16> {
    if pasta.last() != Some(&92) {
        pasta.push(92)
    }
    pasta
}

/// Os arquivos de uma pasta e depois, uma a uma, as pastas dentro dela.
fn descer(pasta: &[u16], modelos: &mut [Modelo], mostra: &mut Mostra) {
    let mut dentro = Vec::new();
    listar(pasta, |a| {
        if a.atributos & PASTA == 0 {
            // Observado: vale o primeiro nome que combina.
            for m in modelos.iter_mut() {
                let n = m.vezes(a.nome());
                m.achou |= n > 0;
                (0..n).for_each(|_| mostra.arquivo(pasta, a))
            }
        } else if !matches!(a.nome(), [46] | [46, 46]) {
            dentro.push(com_barra([pasta, a.nome()].concat()))
        }
    });
    mostra.saida.gravar();
    for d in dentro {
        descer(&d, modelos, mostra)
    }
}

/// As pastas de uma lista separada por `;`, completas e sem repetir.
fn pastas(lista: &[u16], tem: &mut Vec<Vec<u16>>) {
    for p in lista.split(|&c| c == 59).filter(|p| !p.is_empty()) {
        let p = verdadeiro(&completo(p));
        if p.is_empty() {
            continue;
        }
        let p = com_barra(p);
        let grande = maiusculas(&p);
        if !tem.iter().any(|t| maiusculas(t) == grande) {
            tem.push(p)
        }
    }
}

#[no_mangle]
extern "C" fn entrada() -> ! {
    let mut p = entender();
    let mut vistos: Vec<Vec<u16>> = Vec::new();
    p.nomes.retain(|n| {
        let g = maiusculas(n);
        let novo = !vistos.contains(&g);
        if novo {
            vistos.push(g)
        }
        novo
    });
    // Observado: asteriscos seguidos viram um só, depois de sair o que se repete.
    for n in &mut p.nomes {
        n.dedup_by(|a, b| *a == 42 && *b == 42)
    }
    let extensoes = variavel(&[80, 65, 84, 72, 69, 88, 84]).unwrap_or_default();
    let extensoes: Vec<Vec<u16>> = extensoes
        .split(|&c| c == 59)
        .filter(|e| !e.is_empty())
        .map(simples)
        .collect();
    let mut mostra = Mostra {
        saida: Saida::padrao(),
        pagina: pagina_do_terminal(true),
        calado: p.calado,
        aspas: p.aspas,
        detalhes: p.detalhes,
    };
    let mut faltam: Vec<&[u16]> = Vec::new();
    let mut achou = false;
    let separar = |n: &[u16]| n.iter().rposition(|&c| c == 58);
    if let Some(raiz) = &p.raiz {
        if let Some(n) = p.nomes.iter().find(|n| separar(n).is_some()) {
            falhar(
                fala("WHERE: com /R, só o nome", "WHERE: with /R, only the name"),
                Some(n),
            )
        }
        // SAFETY: o nome termina em zero.
        let a = unsafe { GetFileAttributesW(com_zero(raiz).as_ptr()) };
        if a == u32::MAX || a & PASTA == 0 || raiz.iter().any(|&c| matches!(c, 47 | 63)) {
            falhar(
                fala("WHERE: pasta inválida", "WHERE: invalid folder"),
                Some(raiz),
            )
        }
        let mut modelos: Vec<Modelo> = p
            .nomes
            .iter()
            .map(|n| Modelo::novo(n, &extensoes))
            .collect();
        descer(
            &com_barra(verdadeiro(&completo(raiz))),
            &mut modelos,
            &mut mostra,
        );
        for (m, n) in modelos.iter().zip(&p.nomes) {
            achou |= m.achou;
            if !m.achou {
                faltam.push(n)
            }
        }
    } else {
        for n in &p.nomes {
            let mut onde = Vec::new();
            let mut nome = &n[..];
            let mut lista = Some(Vec::new());
            let mut variavel_pedida: &[u16] = &[];
            if let Some(i) = separar(n) {
                nome = aparar(&n[i + 1..]);
                if nome.is_empty() || matches!(nome[0], 92 | 47) {
                    falhar(
                        fala("WHERE: falta o nome", "WHERE: a name is missing"),
                        Some(n),
                    )
                }
                if n[0] == 36 {
                    variavel_pedida = &n[1..i];
                    lista = variavel(variavel_pedida)
                } else {
                    // Observado: a lista que começa com `\` não vale.
                    lista = Some(n[..if n[0] == 92 { 0 } else { i }].to_vec())
                }
            } else {
                pastas(&[46], &mut onde);
                variavel_pedida = &[80, 65, 84, 72];
                lista = lista.and_then(|_| variavel(variavel_pedida))
            }
            let Some(lista) = lista else {
                if !p.calado {
                    mostra.saida.gravar();
                    let v = [&[34], variavel_pedida, &[34]].concat();
                    reclamar(
                        fala(
                            "WHERE: variável não existe",
                            "WHERE: variable does not exist",
                        ),
                        Some(&v),
                    )
                }
                continue;
            };
            pastas(&lista, &mut onde);
            let mut m = Modelo::novo(nome, &extensoes);
            for pasta in onde {
                listar(&pasta, |a| {
                    if a.atributos & PASTA == 0 {
                        let n = m.vezes(a.nome());
                        m.achou |= n > 0;
                        (0..n).for_each(|_| mostra.arquivo(&pasta, a))
                    }
                })
            }
            achou |= m.achou;
            if !m.achou {
                faltam.push(n)
            }
        }
    }
    mostra.saida.gravar();
    if !p.calado {
        let m = fala("WHERE: não achei", "WHERE: not found");
        if achou {
            for n in faltam {
                reclamar(m, Some(&[&[34], n, &[34]].concat()))
            }
        } else {
            reclamar(fala("WHERE: nada encontrado", "WHERE: nothing found"), None)
        }
    }
    sair(!achou as u32)
}
