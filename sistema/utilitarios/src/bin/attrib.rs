//! `attrib`: mostra e muda atributos. Requisitos em `specs/U06/SPEC.md`, R56 a R64.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;
use utilitarios::argumentos::{crus, letra_da_opcao, resto_da_linha, sem_aspas};
use utilitarios::texto::codificar;
use utilitarios::*;

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn SetFileAttributesW(nome: *const u16, novos: u32) -> i32;
    fn GetFileInformationByHandle(h: Handle, ficha: *mut [u32; 13]) -> i32;
    fn SetFileInformationByHandle(h: Handle, classe: i32, dados: *const [u64; 5], n: u32) -> i32;
}

const AJUDA_PT: &str = "\nATTRIB [+letra | -letra ...] [arquivo] [/S [/D]] [/L]\n\n\
Mostra os atributos dos arquivos ou, com + e -, liga e desliga.\n\n  \
R  só leitura           A  a arquivar        S  de sistema\n  \
H  oculto               O  fora do ar        I  fora do índice\n  \
X  sem verificação      P  sempre aqui       U  só na nuvem\n\n  \
/S  Também nas pastas de dentro.\n  \
/D  Também as pastas.\n  \
/L  No atalho, e não no alvo dele.\n";
const AJUDA_EN: &str = "\nATTRIB [+letter | -letter ...] [file] [/S [/D]] [/L]\n\n\
Shows the attributes of files or, with + and -, turns them on and off.\n\n  \
R  read only            A  to be archived    S  system\n  \
H  hidden               O  offline           I  not indexed\n  \
X  not scrubbed         P  always here       U  cloud only\n\n  \
/S  Also in the folders inside.\n  \
/D  Also the folders.\n  \
/L  On the link, not on its target.\n";

/// Letra, atributo e coluna em que aparece.
const LETRAS: [(u8, u32, usize); 9] = [
    (b'A', 0x20, 0),
    (b'S', SISTEMA, 3),
    (b'H', OCULTO, 4),
    (b'R', 1, 5),
    (b'O', 0x1000, 7),
    (b'I', 0x2000, 8),
    (b'X', 0x2_0000, 11),
    (b'P', 0x8_0000, 13),
    (b'U', 0x10_0000, 14),
];

struct Falador {
    saida: Saida,
    pagina: u32,
}
impl Falador {
    fn linha(&mut self, partes: &[&[u16]]) {
        self.saida.por(&codificar(
            self.pagina,
            &[&partes.concat()[..], &[13, 10]].concat(),
        ))
    }
    fn aviso(&mut self, texto: &str, nome: &[u16]) {
        let texto: Vec<u16> = texto.encode_utf16().chain([32, 45]).collect();
        let espaco: &[u16] = if nome.is_empty() { &[] } else { &[32] };
        self.linha(&[&texto, espaco, nome])
    }
    /// Observado: até os erros saem pela saída comum, com código 0.
    fn acabar(&mut self) -> ! {
        self.saida.gravar();
        sair(0)
    }
}

/// Abre o alvo de um atalho para ver ou mudar os atributos.
fn alvo<T>(nome: &[u16], acesso: u32, f: impl FnOnce(Handle) -> Option<T>) -> Option<T> {
    const TODOS: u32 = 7;
    const EXISTENTE: u32 = 3;
    const ACEITAR_PASTA: u32 = 0x0200_0000;
    // SAFETY: o nome termina em zero, e o punho é fechado uma vez.
    unsafe {
        let nome = com_zero(nome);
        let h = CreateFileW(nome.as_ptr(), acesso, TODOS, 0, EXISTENTE, ACEITAR_PASTA, 0);
        if h == INVALIDO {
            return None;
        }
        let r = f(h);
        CloseHandle(h);
        r
    }
}

fn atributos_do_alvo(nome: &[u16]) -> Option<u32> {
    alvo(nome, 0x80, |h| {
        let mut ficha = [0; 13];
        // SAFETY: punho aberto e destino do tamanho certo.
        (unsafe { GetFileInformationByHandle(h, &mut ficha) } != 0).then_some(ficha[0])
    })
}

fn mudar(nome: &[u16], novos: u32, no_alvo: bool) -> bool {
    if !no_alvo {
        // SAFETY: o nome termina em zero.
        return unsafe { SetFileAttributesW(com_zero(nome).as_ptr(), novos) } != 0;
    }
    alvo(nome, 0x100, |h| {
        let dados = [0, 0, 0, 0, novos as u64];
        // SAFETY: punho aberto e origem do tamanho dito.
        (unsafe { SetFileInformationByHandle(h, 0, &dados, 40) } != 0).then_some(())
    })
    .is_some()
}

struct Pedido {
    ligar: u32,
    desligar: u32,
    dentro: bool,
    pastas: bool,
    no_atalho: bool,
    modelo: Vec<u16>,
    curinga: bool,
    achou: bool,
}

fn cuidar(f: &mut Falador, p: &Pedido, pasta: &[u16], a: &Achado) {
    let nome = [pasta, a.nome()].concat();
    let no_alvo = a.atributos & DESVIO != 0 && !p.no_atalho;
    let do_alvo = no_alvo.then(|| atributos_do_alvo(&nome)).flatten();
    let atributos = do_alvo.unwrap_or(a.atributos);
    if p.ligar | p.desligar == 0 {
        let mut colunas = [32u16; 21];
        for (letra, atributo, lugar) in LETRAS {
            if atributos & atributo != 0 {
                colunas[lugar] = letra as u16
            }
        }
        return f.linha(&[&colunas, &nome]);
    }
    // Um arquivo oculto ou de sistema só muda se o pedido fala desse atributo.
    let falta = atributos & !(p.ligar | p.desligar);
    if falta & OCULTO != 0 {
        return f.aviso(
            fala("Arquivo oculto, não mudado", "Hidden file, not changed"),
            &nome,
        );
    }
    if falta & SISTEMA != 0 {
        return f.aviso(
            fala("Arquivo de sistema, não mudado", "System file, not changed"),
            &nome,
        );
    }
    let novos = (atributos | p.ligar) & !p.desligar & !PASTA;
    let novos = if novos == 0 { 0x80 } else { novos };
    if !mudar(&nome, novos, no_alvo) {
        let m = motivo(ultimo_erro());
        f.aviso(m, &nome)
    }
}

/// Primeiro as pastas de dentro; depois o que combina nesta.
fn percorrer(f: &mut Falador, p: &mut Pedido, pasta: &[u16]) {
    if p.dentro {
        let mut dentro = Vec::new();
        listar(&[pasta, &[42]].concat(), |a| {
            if a.atributos & PASTA != 0 && !a.so_pontos() {
                dentro.push([pasta, a.nome(), &[92]].concat())
            }
        });
        for d in dentro {
            percorrer(f, p, &d)
        }
    }
    let aceita_pasta = p.pastas || !p.dentro && !p.curinga;
    let modelo = [pasta, &p.modelo].concat();
    listar(&modelo, |a| {
        if a.atributos & PASTA == 0 || aceita_pasta && !a.so_pontos() {
            p.achou = true;
            cuidar(f, p, pasta, a)
        }
    })
}

#[no_mangle]
extern "C" fn entrada() -> ! {
    let mut f = Falador {
        saida: Saida::padrao(),
        pagina: pagina_da_saida(),
    };
    let forma = fala("Parâmetros errados", "Wrong parameters");
    let opcao = fala("Opção inválida", "Invalid option");
    let Some(lista) = crus(resto_da_linha()) else {
        f.aviso(forma, &[]);
        f.acabar()
    };
    let (mut p, mut ajuda, mut nome) = (
        Pedido {
            ligar: 0,
            desligar: 0,
            dentro: false,
            pastas: false,
            no_atalho: false,
            modelo: Vec::new(),
            curinga: false,
            achou: false,
        },
        false,
        None,
    );
    // O que não serve ou se repete: opções com `/`, com `+` e com `-`.
    let mut sobras: [Vec<&[u16]>; 3] = Default::default();
    let mut nomes = 0;
    for a in &lista {
        let repetida = match a[0] {
            43 | 45 => {
                let letra = letra_da_opcao(a);
                match LETRAS.iter().find(|(l, ..)| Some(*l) == letra) {
                    Some(&(_, v, _)) => {
                        let qual = if a[0] == 43 {
                            &mut p.ligar
                        } else {
                            &mut p.desligar
                        };
                        let tinha = *qual & v != 0;
                        *qual |= v;
                        tinha
                    }
                    None => true,
                }
            }
            47 => match letra_da_opcao(a) {
                Some(b'S') => core::mem::replace(&mut p.dentro, true),
                Some(b'D') => core::mem::replace(&mut p.pastas, true),
                Some(b'L') => core::mem::replace(&mut p.no_atalho, true),
                Some(b'?') => core::mem::replace(&mut ajuda, true),
                _ => true,
            },
            _ => {
                nomes += 1;
                nome = Some(sem_aspas(a));
                false
            }
        };
        if repetida {
            let qual = match a[0] {
                47 => 0,
                43 => 1,
                _ => 2,
            };
            sobras[qual].push(a)
        }
    }
    let [barras, mais, menos] = &sobras;
    if nomes > 1 || barras.len() > 1 || mais.len().max(menos.len()) + nomes > 2 {
        f.aviso(forma, &[]);
        f.acabar()
    }
    if let Some(a) = sobras.iter().flatten().next() {
        f.aviso(opcao, a);
        f.acabar()
    }
    if p.ligar & p.desligar != 0 {
        f.aviso(forma, &[]);
        f.acabar()
    }
    if ajuda {
        ajudar_na(f.pagina, fala(AJUDA_PT, AJUDA_EN));
        sair(0)
    }
    let nome = nome.unwrap_or_else(|| alloc::vec![42]);
    if nome.is_empty() {
        sair(0)
    }
    let inteiro = completo(&nome);
    let corte = inteiro.iter().rposition(|&c| c == 92).map_or(0, |i| i + 1);
    let pasta = &inteiro[..corte];
    p.modelo = inteiro[corte..].to_vec();
    p.curinga = p.modelo.iter().any(|c| matches!(c, 42 | 63));
    // SAFETY: o nome termina em zero.
    if unsafe { GetFileAttributesW(com_zero(pasta).as_ptr()) } == u32::MAX {
        // Um dispositivo é tratado como se fosse uma pasta.
        let certo = if pasta == [92, 92, 46, 92] {
            [&inteiro[..], &[92]].concat()
        } else {
            pasta[..pasta.len() - (pasta.len() > 3) as usize].to_vec()
        };
        f.aviso(fala("Caminho não encontrado", "Path not found"), &certo);
        f.acabar()
    }
    if !p.modelo.is_empty() && !p.modelo.iter().any(|c| matches!(c, 60 | 62 | 34 | 124)) {
        percorrer(&mut f, &mut p, pasta)
    }
    if !p.achou {
        f.aviso(fala("Arquivo não encontrado", "File not found"), &nome)
    }
    f.acabar()
}
