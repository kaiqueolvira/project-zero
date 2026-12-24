//! `comp`: mostra onde dois arquivos diferem, byte a byte. Requisitos em `specs/U06/SPEC.md`,
//! R71 a R85.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use utilitarios::argumentos::{crus, resto_da_linha, sem_aspas};
use utilitarios::pares::*;
use utilitarios::texto::{byte_a_byte, decodificar};
use utilitarios::*;

const MAXIMO: u32 = 10;
const BARRA: u16 = 47;
const TRACO: u16 = 45;
/// `/n` sem `=`: vale como outra opção.
const SEM_NUMERO: u8 = b'#';

const AJUDA_PT: &str = "Compara o conteúdo de dois arquivos, ou de dois grupos deles.\n\n\
COMP [arquivos1] [arquivos2] [/D] [/A] [/L] [/N=número] [/C] [/OFF[LINE]] [/M]\n\n  \
arquivos1    O primeiro arquivo; aceita * e ?.\n  \
arquivos2    O segundo; * e ? tomam as letras do primeiro nome.\n  \
/D           Mostra os bytes em decimal.\n  \
/A           Mostra os bytes como letras.\n  \
/L           Conta linhas em vez de bytes.\n  \
/N=número    Só as primeiras linhas, mesmo com tamanhos diferentes.\n  \
/C           Maiúsculas e minúsculas ASCII são iguais.\n  \
/OFF[LINE]   Compara também arquivos fora do ar.\n  \
/M           Não pergunta por mais arquivos no fim.\n\n";
const AJUDA_EN: &str = "Compares the contents of two files, or of two groups of files.\n\n\
COMP [files1] [files2] [/D] [/A] [/L] [/N=number] [/C] [/OFF[LINE]] [/M]\n\n  \
files1       The first file; * and ? are accepted.\n  \
files2       The second; * and ? take the letters of the first name.\n  \
/D           Shows the bytes in decimal.\n  \
/A           Shows the bytes as letters.\n  \
/L           Counts lines instead of bytes.\n  \
/N=number    Only the first lines, even if the sizes differ.\n  \
/C           ASCII upper and lower case are the same.\n  \
/OFF[LINE]   Also compares offline files.\n  \
/M           Does not ask for more files at the end.\n\n";

#[derive(Clone, Copy, PartialEq)]
enum Mostra {
    Hexa,
    Decimal,
    Letra,
}

struct Comp {
    mostra: Mostra,
    linhas: bool,
    /// Só as primeiras linhas.
    ate: Option<u32>,
    iguala: bool,
    sem_perguntar: bool,
    /// Alguma opção veio na linha de comando: na primeira vez não pergunta por elas.
    tem_opcoes: bool,
    codigo: u32,
    tela: Escrita,
    perguntas: Escrita,
    entrada: Handle,
    lido: Vec<u8>,
    acabou: bool,
}

impl Comp {
    fn fim(&mut self, mensagem: &str) -> ! {
        self.tela.texto(mensagem);
        self.tela.texto("\r\n\r\n");
        self.tela.s.gravar();
        sair(2)
    }

    fn sintaxe(&mut self) -> ! {
        self.fim(fala("Linha de comando incorreta", "Bad command line"))
    }

    fn invalida(&mut self, o: &[u16]) -> ! {
        self.tela
            .texto(fala("Opção desconhecida - ", "Unknown option - "));
        self.tela.letras(o);
        self.fim("")
    }

    fn numero_ruim(&mut self, o: &[u16]) -> ! {
        self.tela
            .texto(fala("Número incorreto:\r\n", "Bad number:\r\n"));
        self.tela.letras(o);
        self.fim("")
    }

    fn formato_do_n(&mut self) {
        self.tela
            .texto(fala("Use /n=número\r\n", "Use /n=number\r\n"))
    }

    fn nao_achei(&mut self, nome: &[u16]) {
        self.tela
            .texto(fala("Arquivo não encontrado: ", "File not found: "));
        self.tela.letras(nome);
        self.tela.texto("\r\n\r\n");
        self.codigo = 2
    }

    fn ler_mais(&mut self) {
        let mut mais = [0; 512];
        let n = ler(self.entrada, &mut mais);
        self.acabou = n == 0;
        self.lido.extend_from_slice(&mais[..n])
    }

    /// Uma linha da entrada, ou `None` se ela já tinha acabado.
    fn perguntar(&mut self, pergunta: &str) -> Option<Vec<u16>> {
        self.tela.s.gravar();
        self.perguntas.texto(pergunta);
        self.perguntas.s.gravar();
        // O fim de um arquivo se vê antes de ler; o de um pipe, só depois.
        // SAFETY: o canal é o da entrada padrão.
        let arquivo = unsafe { GetFileType(self.entrada) } == 1;
        if arquivo && self.lido.is_empty() {
            self.ler_mais()
        }
        if self.acabou && (!arquivo || self.lido.is_empty()) {
            return None;
        }
        let fim = loop {
            if let Some(n) = self.lido.iter().position(|&c| c == 10) {
                break n;
            }
            if self.acabou {
                break self.lido.len();
            }
            self.ler_mais()
        };
        let resto = self.lido.split_off((fim + 1).min(self.lido.len()));
        let mut linha = core::mem::replace(&mut self.lido, resto);
        let inteira = linha.len() > fim;
        linha.truncate(fim);
        if linha.last() == Some(&13) {
            linha.pop();
        }
        let linha = decodificar(pagina_do_terminal(false), &linha);
        // SAFETY: o canal é o da entrada padrão.
        if inteira && unsafe { GetFileType(self.entrada) } != 2 {
            self.tela.letras(&linha);
            self.tela.texto("\r\n")
        }
        Some(linha)
    }

    fn exigir(&mut self, pergunta: &str) -> Vec<u16> {
        match self.perguntar(pergunta) {
            Some(l) => l,
            None => self.fim(fala("A entrada acabou antes da hora", "Input ended early")),
        }
    }

    fn pedir_opcoes(&mut self) {
        loop {
            let l = self.exigir(fala("Opção: ", "Option: "));
            if l.is_empty() {
                return;
            }
            // O traço também vale, mas só aqui.
            if l[0] != BARRA && l[0] != TRACO {
                self.sintaxe()
            }
            // Coladas, valem todas; depois de qualquer outra coisa, o resto da linha não conta.
            let mut l = &l[..];
            while matches!(l.first(), Some(&(BARRA | TRACO))) {
                l = self.opcao(l)
            }
        }
    }

    /// Cumpre a opção do começo de `l` e devolve o que vem depois dela.
    fn opcao<'a>(&mut self, l: &'a [u16]) -> &'a [u16] {
        match l.get(1).map_or(0, |&c| (c as u8).to_ascii_lowercase()) {
            b'a' => self.mostra = Mostra::Letra,
            b'd' => self.mostra = Mostra::Decimal,
            b'l' => self.linhas = true,
            b'c' => self.iguala = true,
            b'm' => self.sem_perguntar = true,
            b'o' if minusculo(&l[1..]).starts_with(b"off") => return &[],
            b'o' => self.invalida(&l[1..]),
            b'n' if l.get(2) == Some(&61) => {
                let n = &l[3..];
                let fim = n.iter().position(|&c| c == BARRA || c == TRACO);
                let (n, resto) = n.split_at(fim.unwrap_or(n.len()));
                match so_numero(n.strip_prefix(&[43]).unwrap_or(n)) {
                    Some(v) => self.ate = Some(v),
                    None if n.is_empty() && !resto.is_empty() => self.invalida(resto),
                    None => self.numero_ruim(n),
                }
                self.linhas = true;
                return resto;
            }
            b'n' => self.formato_do_n(),
            _ => self.invalida(l),
        }
        &l[2..]
    }

    fn valor(&self, b: u8) -> Vec<u16> {
        match self.mostra {
            Mostra::Hexa => format!("{b:X}").encode_utf16().collect(),
            Mostra::Decimal => format!("{b}").encode_utf16().collect(),
            Mostra::Letra if b == 0 => Vec::new(),
            Mostra::Letra => byte_a_byte(pagina_do_terminal(true), &[b]),
        }
    }

    fn comparar(&mut self, a: &[u16], b: &[u16]) {
        let Some(ta) = conteudo(a) else {
            return self.nao_achei(a);
        };
        self.tela.texto(fala("Comparando ", "Comparing "));
        self.tela.letras(a);
        self.tela.texto(fala(" com ", " with "));
        self.tela.letras(b);
        self.tela.texto(":\r\n");
        let Some(tb) = conteudo(b) else {
            return self.nao_achei(b);
        };
        if self.ate.is_none() && ta.len() != tb.len() {
            self.tela.texto(fala(
                "Os tamanhos são diferentes.\r\n\r\n",
                "The sizes are different.\r\n\r\n",
            ));
            self.codigo = 1;
            return;
        }
        let (mut linha, mut erros) = (1u32, 0);
        let comum = ta.len().min(tb.len());
        let ate = self.ate.unwrap_or(u32::MAX);
        for (i, (&x, &y)) in ta.iter().zip(&tb).enumerate() {
            if linha > ate {
                break;
            }
            if x != y && !(self.iguala && x.eq_ignore_ascii_case(&y)) {
                let onde = if self.linhas {
                    format!("LINE {linha}")
                } else {
                    format!("OFFSET {}", hexa(i as u64, 1))
                };
                self.tela.texto(fala("Diferença em ", "Difference at "));
                self.tela.texto(&onde);
                for (n, v) in [("1 = ", x), ("2 = ", y)] {
                    self.tela.texto(fala("\r\narquivo", "\r\nfile"));
                    self.tela.texto(n);
                    let v = self.valor(v);
                    self.tela.letras(&v)
                }
                self.tela.texto("\r\n");
                erros += 1;
                if erros == MAXIMO {
                    self.tela.texto(fala(
                        "10 diferenças: basta\r\n\r\n",
                        "10 differences: stopping\r\n\r\n",
                    ));
                    self.codigo = self.codigo.max(1);
                    return;
                }
            }
            linha += (x == 13) as u32
        }
        if erros > 0 {
            self.codigo = self.codigo.max(1)
        }
        if ta.len() != tb.len() && linha <= ate {
            let curto = if ta.len() == comum { 1 } else { 2 };
            let t: String = if fala("p", "i") == "p" {
                format!("\r\nArquivo{curto} só tem {} linhas\r\n\r\n", linha - 1)
            } else {
                format!("\r\nFile{curto} only has {} lines\r\n\r\n", linha - 1)
            };
            self.tela.texto(&t);
            self.codigo = 2
        } else if erros == 0 {
            self.tela
                .texto(fala("Conteúdo igual\r\n\r\n", "Same contents\r\n\r\n"))
        }
    }

    fn grupo(&mut self, a: &[u16], b: &[u16]) {
        let com_tudo = |t: &[u16]| {
            let mut t = t.to_vec();
            if t.last() != Some(&58) {
                t = com_barra(t)
            }
            t.extend([42, 46, 42]);
            t
        };
        let (a, b) = (&arrumar(a, true)[..], &arrumar(b, false)[..]);
        let a = if !a.is_empty() && pasta(a) {
            com_tudo(a)
        } else {
            a.to_vec()
        };
        let b = if !b.is_empty() && pasta(b) {
            com_tudo(b)
        } else {
            b.to_vec()
        };
        if b.is_empty() {
            return self.nao_achei(&b);
        }
        let lista = arquivos(&a);
        if lista.is_empty() {
            return self.nao_achei(&a);
        }
        let mut ultimo_par = None;
        for nome in lista {
            // Sem coringas, valem as letras digitadas, e não as do disco.
            let mut um = a.clone();
            if tem_coringa(&a) {
                um.truncate(ultimo(&a));
                um.extend_from_slice(&nome)
            }
            match encaixar(&um[ultimo(&um)..], &b) {
                Some(dois) => {
                    self.comparar(&um, &dois);
                    ultimo_par = Some(dois)
                }
                None => {
                    self.tela
                        .letras(&sem_encaixe(&um, &ultimo_par.unwrap_or(b)));
                    self.codigo = 2;
                    return;
                }
            }
        }
    }
}

fn minusculo(t: &[u16]) -> Vec<u8> {
    t.iter()
        .map(|&c| (c.min(255) as u8).to_ascii_lowercase())
        .collect()
}

/// A unidade em maiúscula e, no primeiro nome ou com coringas, sem pontos e espaços no fim.
fn arrumar(t: &[u16], primeiro: bool) -> Vec<u16> {
    let mut t = t.to_vec();
    // `.` e `..` são pastas.
    let nome = &t[ultimo(&t)..];
    if (primeiro || tem_coringa(nome)) && nome.iter().any(|&c| c != 32 && c != 46) {
        while matches!(t.last(), Some(32 | 46)) {
            t.pop();
        }
    }
    if let [c @ 97..=122, 58, ..] = &mut t[..] {
        *c -= 32
    }
    t
}

fn so_numero(t: &[u16]) -> Option<u32> {
    if t.is_empty() {
        return None;
    }
    t.iter().try_fold(0u32, |n, &c| {
        let c = char::from_u32(c as u32)?.to_digit(10)?;
        n.checked_mul(10)?
            .checked_add(c)
            .filter(|&n| n <= i32::MAX as u32)
    })
}

/// Separa os nomes e as opções, na ordem: `/` começa uma opção em qualquer lugar.
fn separar(t: Vec<Vec<u16>>) -> Vec<Vec<u16>> {
    let mut lista = Vec::new();
    for a in t {
        let mut partes = a.split(|&c| c == BARRA);
        let nome = partes.next().unwrap_or(&[]).to_vec();
        if !nome.is_empty() || a.is_empty() {
            lista.push(nome)
        }
        for p in partes {
            let mut o = alloc::vec![BARRA];
            o.extend_from_slice(p);
            lista.push(o)
        }
    }
    lista
}

fn principal() {
    let mut c = Comp {
        mostra: Mostra::Hexa,
        linhas: false,
        ate: None,
        iguala: false,
        sem_perguntar: false,
        tem_opcoes: false,
        codigo: 0,
        tela: Escrita {
            s: Saida::padrao(),
            pagina: pagina_da_saida(),
        },
        perguntas: Escrita {
            s: Saida::erro(),
            pagina: pagina_da_saida(),
        },
        entrada: entrada_padrao(),
        lido: Vec::new(),
        acabou: false,
    };
    let Some(partes) = crus(resto_da_linha()) else {
        sair(2)
    };
    let mut nomes = Vec::new();
    let mut vistas: Vec<u8> = Vec::new();
    for o in separar(partes.iter().map(|a| sem_aspas(a)).collect()) {
        if o.first() != Some(&BARRA) {
            if nomes.len() == 2 {
                c.sintaxe()
            }
            nomes.push(o);
            continue;
        }
        let t = minusculo(&o[1..]);
        let qual = match &t[..] {
            [x @ (b'a' | b'd' | b'l' | b'c' | b'm' | b'?')] => *x,
            // Observado: o nome curto e o longo contam em separado.
            b"off" => b'o',
            b"offline" => b'O',
            b"n" => SEM_NUMERO,
            [b'n', b'=', b'-' | b'+', ..] => c.numero_ruim(&o),
            [b'n', b'=', ..] => match so_numero(&o[3..]) {
                Some(n) => {
                    c.ate = Some(n).filter(|&n| n > 0);
                    b'n'
                }
                None => c.invalida(&o),
            },
            _ => c.invalida(&o),
        };
        if vistas.contains(&qual) {
            c.invalida(&o)
        }
        vistas.push(qual)
    }
    if vistas.contains(&SEM_NUMERO) {
        c.formato_do_n()
    }
    // Observado: `/n=0` desliga também o `/l`.
    c.linhas = c.ate.is_some() || vistas.contains(&b'l') && !vistas.contains(&b'n');
    c.iguala = vistas.contains(&b'c');
    c.sem_perguntar = vistas.contains(&b'm');
    if vistas.contains(&b'?') {
        ajudar_na(c.tela.pagina, fala(AJUDA_PT, AJUDA_EN));
        sair(2)
    }
    if vistas.contains(&b'a') {
        c.mostra = Mostra::Letra
    } else if vistas.contains(&b'd') {
        c.mostra = Mostra::Decimal
    }
    c.tem_opcoes = vistas.iter().any(|&o| o != SEM_NUMERO);
    loop {
        let falta = nomes.len() < 2;
        if nomes.is_empty() {
            nomes.push(c.exigir(fala("Primeiro arquivo: ", "First file: ")))
        }
        if nomes.len() < 2 {
            nomes.push(c.exigir(fala("Segundo arquivo: ", "Second file: ")))
        }
        if falta && !c.tem_opcoes {
            c.pedir_opcoes()
        }
        c.tem_opcoes = false;
        c.grupo(&nomes[0], &nomes[1]);
        nomes.clear();
        if c.sem_perguntar {
            break;
        }
        let mais = loop {
            let l = c.perguntar(fala(
                "Comparar mais arquivos (S/N)? ",
                "Compare more files (Y/N)? ",
            ));
            let Some(l) = l else { break true };
            let sim = fala("s", "y").as_bytes()[0];
            match l.first().map_or(0, |&c| (c as u8).to_ascii_lowercase()) {
                b'n' => break false,
                x if x == sim => break true,
                _ => {}
            }
        };
        if !mais {
            break;
        }
    }
    c.tela.s.gravar();
    sair(c.codigo)
}

#[no_mangle]
extern "C" fn entrada() -> ! {
    principal();
    sair(0)
}
