//! `sort`: põe linhas em ordem. Requisitos em `specs/U06/SPEC.md`, R25 a R38.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;
use utilitarios::argumentos::{abrevia, como_em_c, numero, resto_da_linha};
use utilitarios::ordem::ordenar;
use utilitarios::texto::{codificar, comparar, decodificar};
use utilitarios::*;

const AJUDA_PT: &str = "Põe as linhas de um texto em ordem.\n\n\
SORT [/R] [/+n] [/UNIQUE] [/C] [/L C] [/REC tamanho] [/M memória] [/T pasta] [arquivo] [/O saída]\n\n  \
/R         Da última para a primeira.\n  \
/+n        Compara a partir da letra n.\n  \
/UNIQUE    Deixa só uma de cada linha igual.\n  \
/C         Maiúsculas e minúsculas são diferentes.\n  \
/L C       Compara pelos números dos bytes, sem idioma.\n  \
/REC n     Tamanho máximo de uma linha: 128 a 65535 (4096 se não disser).\n  \
/O saída   Grava no arquivo em vez da saída padrão.\n  \
/M, /T     Aceitos, mas sem efeito.\n";
const AJUDA_EN: &str = "Puts the lines of a text in order.\n\n\
SORT [/R] [/+n] [/UNIQUE] [/C] [/L C] [/REC size] [/M memory] [/T folder] [file] [/O output]\n\n  \
/R         From last to first.\n  \
/+n        Compares from character n on.\n  \
/UNIQUE    Keeps only one of each equal line.\n  \
/C         Upper and lower case are different.\n  \
/L C       Compares byte values, with no language.\n  \
/REC n     Longest line allowed: 128 to 65535 (4096 if not given).\n  \
/O output  Writes to a file instead of standard output.\n  \
/M, /T     Accepted, with no effect.\n";

struct Pedido {
    ao_contrario: bool,
    unicas: bool,
    exata: bool,
    por_bytes: bool,
    utf16: bool,
    /// Letra em que a comparação começa, contada de 0.
    desde: usize,
    maior: usize,
    entrada: Option<Vec<u16>>,
    saida: Option<Vec<u16>>,
}

/// Hífen e apóstrofo pesam como as outras letras.
const HIFEN_CONTA: u32 = 0x1000;

fn falhar(m: &str) -> ! {
    reclamar(m, None);
    sair(1)
}
fn opcao_ruim() -> ! {
    falhar(fala("Opção desconhecida.", "Unknown option."))
}

fn entender() -> Pedido {
    let mut p = Pedido {
        ao_contrario: false,
        unicas: false,
        exata: false,
        por_bytes: false,
        utf16: false,
        desde: 0,
        maior: 4096,
        entrada: None,
        saida: None,
    };
    let mut memoria = 0;
    let mut lista = como_em_c(resto_da_linha()).into_iter();
    while let Some(um) = lista.next() {
        if um.first() != Some(&47) {
            if p.entrada.replace(um).is_some() {
                falhar(fala(
                    "Só pode haver um arquivo de entrada.",
                    "Only one input file is allowed.",
                ))
            }
            continue;
        }
        let o = &um[1..];
        let mut valor = || lista.next().unwrap_or_else(|| opcao_ruim());
        if o.first() == Some(&43) {
            let n = numero(&o[1..]);
            if n < 1 {
                falhar(fala(
                    "A posição tem de ser 1 ou mais.",
                    "The position must be 1 or more.",
                ))
            }
            p.desde = n as usize - 1
        } else if o == [63] {
            ajudar(fala(AJUDA_PT, AJUDA_EN));
            sair(0)
        } else if abrevia(o, "reverse", 1) {
            p.ao_contrario = true
        } else if abrevia(o, "case_sensitive", 0) {
            p.exata = true
        } else if abrevia(o, "unique", 4) {
            p.unicas = true
        } else if abrevia(o, "uni", 1) {
            p.utf16 = true
        } else if abrevia(o, "locale", 1) {
            if valor() != [67] {
                falhar(fala(
                    "Só existe a ordem \"C\".",
                    "Only the \"C\" order exists.",
                ))
            }
            p.por_bytes = true
        } else if abrevia(o, "memory", 1) {
            memoria = numero(&valor())
        } else if abrevia(o, "record_maximum", 3) {
            let n = numero(&valor());
            if n > 65535 {
                falhar(fala(
                    "O tamanho da linha não pode passar de 65535.",
                    "The line size cannot exceed 65535.",
                ))
            }
            p.maior = n.max(128) as usize
        } else if abrevia(o, "temporary", 1) {
            valor();
        } else if abrevia(o, "output", 1) {
            p.saida = Some(valor())
        } else {
            opcao_ruim()
        }
    }
    if (1..160).contains(&memoria) || memoria < 0 {
        reclamar(
            fala(
                "Aviso: memória pedida ignorada.",
                "Warning: memory size ignored.",
            ),
            None,
        )
    }
    p
}

/// Compara os números das letras, com as maiúsculas de ASCII iguais às minúsculas se `exata` não foi pedida.
fn por_numero(a: &[u16], b: &[u16], exata: bool) -> i32 {
    let f = |c: &u16| match *c {
        c @ 65..=90 if !exata => c + 32,
        c => c,
    };
    a.iter().map(f).cmp(b.iter().map(f)) as i32
}

fn reclamar_do_arquivo(nome: &[u16], e: u32) -> ! {
    reclamar(motivo(e), Some(nome));
    sair(1)
}

#[no_mangle]
extern "C" fn entrada() -> ! {
    let p = entender();
    let bruto = match &p.entrada {
        None => ler_tudo(entrada_padrao()),
        Some(nome) => match abrir(nome) {
            Err(e) => reclamar_do_arquivo(nome, e),
            Ok(h) => {
                let b = ler_tudo(h);
                // SAFETY: aberto por nós.
                unsafe { CloseHandle(h) };
                b
            }
        },
    };
    // SAFETY: sem argumentos.
    let pagina = unsafe { GetOEMCP() };
    let marcas = palpite::testar(&bruto);
    let pedidas = palpite::ESTATISTICA | palpite::CONTROLES | palpite::ZERO;
    // Um caractere proibido vale mais que a marca.
    let utf16 = marcas & palpite::PROIBIDO == 0 && palpite::e_utf16(marcas, pedidas);
    let texto = if utf16 {
        let b = &bruto[if marcas & palpite::MARCA != 0 { 2 } else { 0 }..];
        b.chunks(2)
            .map(|c| c[0] as u16 | (*c.get(1).unwrap_or(&0) as u16) << 8)
            .collect()
    } else {
        decodificar(pagina, &bruto)
    };
    // Um Ctrl+Z termina o texto.
    let fim = texto.iter().position(|&c| c == 26).unwrap_or(texto.len());
    let mut linhas: Vec<&[u16]> = Vec::new();
    let mut resto = &texto[..fim];
    while !resto.is_empty() {
        let n = resto.iter().position(|&c| c == 10 || c == 0);
        let ate = n.unwrap_or(resto.len());
        if ate + 1 > p.maior {
            falhar(fala(
                "Há uma linha maior que o permitido; aumente com /REC.",
                "A line is longer than allowed; raise it with /REC.",
            ))
        }
        let l = &resto[..ate];
        linhas.push(l.strip_suffix(&[13]).unwrap_or(l));
        resto = &resto[(ate + 1).min(resto.len())..]
    }
    // Sem idioma valem os números da página de origem.
    let numeros: Vec<Vec<u16>> = if p.por_bytes && !utf16 {
        linhas
            .iter()
            .map(|l| codificar(pagina, l).iter().map(|&b| b as u16).collect())
            .collect()
    } else {
        Vec::new()
    };
    let compara = |a: &usize, b: &usize| {
        let parte = |desde: usize| {
            if p.por_bytes {
                let f = |i: usize| {
                    let l = numeros.get(i).map_or(linhas[i], |n| n);
                    l.get(desde..).unwrap_or(&[])
                };
                por_numero(f(*a), f(*b), p.exata)
            } else {
                let f = |i: usize| linhas[i].get(desde..).unwrap_or(&[]);
                comparar(f(*a), f(*b), HIFEN_CONTA | !p.exata as u32)
            }
        };
        let r = match parte(p.desde) {
            0 if p.desde > 0 => parte(0),
            r => r,
        };
        if p.ao_contrario {
            -r
        } else {
            r
        }
    };
    // Linhas que acabam antes da letra pedida formam um grupo à parte, que vem antes. Quando uma
    // chega, troca de lugar com a primeira das outras. A ordem dos iguais depende disso, e de tudo
    // entrar na ordenação de trás para a frente.
    let mut ordem: Vec<usize> = Vec::with_capacity(linhas.len());
    let mut curtas = 0;
    for (i, l) in linhas.iter().enumerate() {
        ordem.push(i);
        if l.len() <= p.desde {
            ordem.swap(curtas, i);
            curtas += 1
        }
    }
    ordem.reverse();
    let (outras, grupo) = ordem.split_at_mut(linhas.len() - curtas);
    ordenar(outras, &compara);
    ordenar(grupo, &compara);
    if !p.ao_contrario {
        ordem.rotate_right(curtas)
    }
    // Sem idioma e com saída em UTF-16, o texto de um byte por letra é escrito como se tivesse dois:
    // cada linha vai do seu começo até um zero de dois bytes, passando por cima das seguintes.
    let mut juntas = Vec::new();
    let mut comecos = Vec::new();
    if p.utf16 {
        for n in &numeros {
            comecos.push(juntas.len());
            juntas.extend(n.iter().map(|&c| c as u8));
            juntas.push(0)
        }
    }
    let escrita = |i: usize| -> Vec<u16> {
        match comecos.get(i) {
            Some(&c) => juntas[c..]
                .chunks(2)
                .map(|c| c[0] as u16 | (*c.get(1).unwrap_or(&0) as u16) << 8)
                .take_while(|&c| c != 0)
                .collect(),
            None => linhas[i].to_vec(),
        }
    };
    if p.unicas {
        // As iguais são procuradas no texto que vai ser escrito.
        let mut antes: Option<Vec<u16>> = None;
        ordem.retain(|&i| {
            let l = if p.utf16 {
                escrita(i)
            } else {
                decodificar(pagina, &codificar(pagina, linhas[i]))
            };
            let igual = antes.as_ref().is_some_and(|a| {
                (if p.por_bytes {
                    por_numero(a, &l, p.exata)
                } else {
                    comparar(a, &l, HIFEN_CONTA | !p.exata as u32)
                }) == 0
            });
            if !igual {
                antes = Some(l)
            }
            !igual
        })
    }
    let mut saida = match &p.saida {
        None => Saida::padrao(),
        Some(nome) => {
            let z = com_zero(nome);
            // SAFETY: o nome termina em zero. Grava; cria ou esvazia.
            match unsafe { CreateFileW(z.as_ptr(), 0x4000_0000, 1, 0, 2, 0x80, 0) } {
                INVALIDO => reclamar_do_arquivo(nome, ultimo_erro()),
                h => Saida::em(h),
            }
        }
    };
    for i in ordem {
        let l = [escrita(i), [13, 10].to_vec()].concat();
        if p.utf16 {
            for c in l {
                saida.por(&c.to_le_bytes())
            }
        } else {
            saida.por(&codificar(pagina, &l))
        }
    }
    saida.gravar();
    sair(0)
}
