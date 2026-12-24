//! `fc`: mostra os trechos em que dois arquivos diferem. Requisitos em `specs/U06/SPEC.md`,
//! R71 a R74 e R86 a R99.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::format;
use alloc::vec::Vec;
use utilitarios::argumentos::{crus, resto_da_linha, sem_aspas};
use utilitarios::pares::*;
use utilitarios::texto::{byte_a_byte, maiusculas};
use utilitarios::*;

/// Letras que cabem numa linha; o que passa vira outra linha.
const CABE: usize = 127;
const RECUSOU: u32 = u32::MAX;

const AJUDA_PT: &str = "Compara dois arquivos, ou dois grupos deles, e mostra o que muda.\n\n\
FC [/A] [/C] [/L] [/LBn] [/N] [/OFF[LINE]] [/T] [/U] [/W] [/nnnn] arquivos1 arquivos2\n\
FC /B arquivos1 arquivos2\n\n  \
/A          De cada trecho, só a primeira e a última linha.\n  \
/B          Compara byte a byte.\n  \
/C          Maiúsculas e minúsculas são iguais.\n  \
/L          Compara como texto.\n  \
/LBn        Quantas linhas olhar adiante para se reencontrar (100).\n  \
/N          Mostra o número das linhas.\n  \
/OFF[LINE]  Compara também arquivos fora do ar.\n  \
/T          Não troca tabulações por espaços.\n  \
/U          Os arquivos são UTF-16.\n  \
/W          Vários espaços valem um; os das pontas não contam.\n  \
/nnnn       Quantas linhas iguais seguidas bastam para se reencontrar (2).\n\n";
const AJUDA_EN: &str = "Compares two files, or two groups of files, and shows what changes.\n\n\
FC [/A] [/C] [/L] [/LBn] [/N] [/OFF[LINE]] [/T] [/U] [/W] [/nnnn] files1 files2\n\
FC /B files1 files2\n\n  \
/A          Only the first and last line of each part.\n  \
/B          Compares byte by byte.\n  \
/C          Upper and lower case are the same.\n  \
/L          Compares as text.\n  \
/LBn        How many lines to look ahead to match again (100).\n  \
/N          Shows line numbers.\n  \
/OFF[LINE]  Also compares offline files.\n  \
/T          Does not turn tabs into spaces.\n  \
/U          The files are UTF-16.\n  \
/W          Many spaces count as one; those at the ends do not count.\n  \
/nnnn       How many equal lines in a row are enough to match again (2).\n\n";

#[derive(Default)]
struct Pedido {
    nomes: Vec<Vec<u16>>,
    /// Letras das opções dadas: `a`, `b`, `c`, `l`, `n`, `t`, `u`, `w`, e `o` e `O` para `/off` e
    /// `/offline`.
    dadas: Vec<u8>,
    adiante: Option<i32>,
    seguidas: Option<i32>,
    ajuda: bool,
    /// Quantas vezes dizer que há opção inválida, antes e depois das outras queixas.
    invalidas: [u32; 2],
}
impl Pedido {
    fn tem(&self, o: u8) -> bool {
        self.dadas.contains(&o)
    }
}

fn inteiro(t: &[u16]) -> Option<i32> {
    let (menos, t) = match t {
        [45, r @ ..] => (true, r),
        [43, r @ ..] => (false, r),
        _ => (false, t),
    };
    if t.is_empty() {
        return None;
    }
    let n = t.iter().try_fold(0i32, |n, &c| {
        let c = char::from_u32(c as u32)?.to_digit(10)?;
        n.checked_mul(10)?.checked_add(c as i32)
    })?;
    Some(if menos { -n } else { n })
}

/// Lê a linha. O jeito de seguir depois de um erro foi medido (R88): o primeiro erro se pula, o
/// segundo para a leitura, e um nome a mais ou um `/nnnn` já dado param no primeiro.
fn entender(partes: &[&[u16]]) -> Pedido {
    let mut p = Pedido::default();
    let mut erros = 0;
    let mut i = 0;
    while let Some(&cru) = partes.get(i) {
        i += 1;
        let mut para = false;
        let ruim = if cru[0] != 47 {
            let sobra = p.nomes.len() == 2;
            if !sobra {
                p.nomes.push(sem_aspas(cru))
            }
            para = sobra;
            sobra
        } else {
            let t: Vec<u8> = cru[1..]
                .iter()
                .map(|&c| (c.min(255) as u8).to_ascii_lowercase())
                .collect();
            match &t[..] {
                b"?" => {
                    p.ajuda = true;
                    false
                }
                [x @ (b'a' | b'b' | b'c' | b'l' | b'n' | b't' | b'u' | b'w')] => {
                    let ja = p.tem(*x);
                    p.dadas.push(*x);
                    ja
                }
                // Observado: o nome curto e o longo contam em separado.
                b"off" | b"offline" => {
                    let qual = if t.len() == 3 { b'o' } else { b'O' };
                    let ja = p.tem(qual);
                    p.dadas.push(qual);
                    ja
                }
                b"lb" => {
                    let segue = partes.get(i).copied().unwrap_or(&[32]);
                    if p.adiante.is_some() {
                        true
                    } else if let Some(n) = inteiro(segue) {
                        p.adiante = Some(n);
                        i += 1;
                        false
                    } else if segue[0] == 47 && inteiro(&segue[1..]).is_none() {
                        i += 1;
                        true
                    } else {
                        false
                    }
                }
                [b'l', b'b', ..] => match inteiro(&cru[3..]) {
                    Some(n) if p.adiante.is_none() => {
                        p.adiante = Some(n);
                        false
                    }
                    _ => true,
                },
                _ => match inteiro(&cru[1..]) {
                    Some(n) if p.seguidas.is_none() && erros == 0 => {
                        p.seguidas = Some(n);
                        false
                    }
                    _ => true,
                },
            }
        };
        if ruim {
            erros += 1;
            if erros == 2 || para || p.seguidas.is_some() {
                // O que para a leitura é dito na hora; o outro, só depois.
                p.invalidas = [1, erros - 1];
                return p;
            }
        }
    }
    p.invalidas = [0, erros];
    p
}

type Linha = Vec<u16>;

/// Um arquivo de texto e as linhas dele que estão à vista.
struct Texto {
    letras: Vec<u16>,
    lugar: usize,
    lidas: usize,
    /// Em UTF-16, o arquivo acaba em meia letra: o byte dela.
    meia: Option<u8>,
    /// Cada linha à vista com o seu número, e o que se compara dela.
    linhas: Vec<(usize, Linha)>,
    chaves: Vec<Linha>,
}
impl Texto {
    fn soltar(&mut self, n: usize) {
        self.linhas.drain(..n);
        self.chaves.drain(..n);
    }

    /// Observado, sem `/t`: quando uma linha enche, não há mais nenhum fim de linha e sobra um número ímpar de
    /// bytes, um deles se perde, e o resto é lido fora do lugar.
    fn desalinhar(&mut self) {
        // A última é o zero que a meia letra deixou.
        let resto = &self.letras[self.lugar..self.letras.len().max(self.lugar + 1) - 1];
        if resto.iter().any(|&c| c == 10 || c == 0) {
            return;
        }
        if let Some(b) = self.meia.take() {
            self.letras.pop();
            let resto = &mut self.letras[self.lugar..];
            for i in 0..resto.len() {
                let segue = resto.get(i + 1).map_or(b as u16, |c| c & 255);
                resto[i] = resto[i] >> 8 | segue << 8
            }
        }
    }

    /// Uma linha acaba em LF, em zero ou quando enche; um CR no fim dela não conta.
    fn proxima(&mut self, abrir_tabulacoes: bool) -> Option<Linha> {
        if self.lugar == self.letras.len() {
            return None;
        }
        let mut l = Vec::with_capacity(CABE);
        while let Some(&c) = self.letras.get(self.lugar) {
            if c == 10 || c == 0 {
                self.lugar += 1;
                break;
            }
            if l.len() == CABE {
                if abrir_tabulacoes {
                    self.desalinhar()
                }
                break;
            }
            self.lugar += 1;
            if c == 9 && abrir_tabulacoes {
                // O que não coube da tabulação se perde.
                l.resize(((l.len() / 8 + 1) * 8).min(CABE), 32)
            } else {
                l.push(c)
            }
        }
        if l.last() == Some(&13) {
            l.pop();
        }
        self.lidas += 1;
        Some(l)
    }
}

struct Fc {
    p: Pedido,
    tela: Escrita,
    avisos: Escrita,
}

impl Fc {
    fn avisar(&mut self, t: &str) {
        self.tela.s.gravar();
        self.avisos.texto("FC: ");
        self.avisos.texto(t);
        self.avisos.texto("\r\n\r\n");
        self.avisos.s.gravar()
    }

    fn nao_abre(&mut self, nome: &[u16]) -> u32 {
        self.tela.s.gravar();
        self.avisos.texto("FC: ");
        self.avisos
            .texto(fala("arquivo não encontrado: ", "file not found: "));
        self.avisos.letras(nome);
        self.avisos.texto("\r\n\r\n");
        self.avisos.s.gravar();
        2
    }

    fn iguais(&mut self) -> u32 {
        self.tela.texto(fala(
            "FC: sem diferenças\r\n\r\n",
            "FC: no differences\r\n\r\n",
        ));
        0
    }

    fn texto(&self, b: Vec<u8>) -> Texto {
        // A marca de UTF-16 sai mesmo quando se lê como bytes.
        // Observado: nesses tamanhos, ou se a meia letra é um fim de linha, não há desalinho.
        let inteiro = b.len() % 4096 == 4095;
        let b = b.strip_prefix(b"\xff\xfe").unwrap_or(&b);
        let mut meia = None;
        let t: Vec<u16> = if self.p.tem(b'u') {
            let t = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]));
            let mut t: Vec<u16> = t.collect();
            if let [ultimo] = b.chunks_exact(2).remainder() {
                // Meia letra só acaba a linha.
                t.push(0);
                meia = Some(*ultimo).filter(|&u| !inteiro && u != 10 && u != 0)
            }
            t
        } else {
            byte_a_byte(pagina_do_terminal(true), b)
        };
        Texto {
            letras: t,
            lugar: 0,
            lidas: 0,
            meia,
            linhas: Vec::new(),
            chaves: Vec::new(),
        }
    }

    /// Completa as `cabe` linhas à vista. Com `/w`, as em branco se perdem, mas ocupam lugar aqui.
    fn encher(&self, t: &mut Texto, cabe: usize) {
        for _ in t.linhas.len()..cabe {
            let Some(l) = t.proxima(!self.p.tem(b't')) else {
                break;
            };
            let chave = self.chave(&l);
            if !(self.p.tem(b'w') && chave.is_empty()) {
                t.chaves.push(chave);
                t.linhas.push((t.lidas, l))
            }
        }
    }

    /// O que se compara de uma linha.
    fn chave(&self, l: &[u16]) -> Vec<u16> {
        let mut v = Vec::with_capacity(l.len());
        for (i, &c) in l.iter().enumerate() {
            // De um grupo de espaços vale o último.
            let resto = &l[i + 1..];
            let vale = !self.p.tem(b'w')
                || !vazia(c)
                || !v.is_empty() && resto.first().is_some_and(|&d| !vazia(d));
            if vale {
                v.push(c)
            }
        }
        match (self.p.tem(b'c'), self.p.tem(b'u')) {
            (false, _) => v,
            (_, false) => maiusculas(&v),
            // Observado: em UTF-16, só as letras ASCII.
            _ => v
                .iter()
                .map(|&c| if (97..123).contains(&c) { c - 32 } else { c })
                .collect(),
        }
    }

    fn trecho(&mut self, nome: &[u16], linhas: &[(usize, Vec<u16>)]) {
        self.tela.texto("***** ");
        self.tela.letras(nome);
        self.tela.texto("\r\n");
        let resumir = self.p.tem(b'a') && linhas.len() > 3;
        for (i, (n, l)) in linhas.iter().enumerate() {
            if resumir && i > 0 && i + 1 < linhas.len() {
                if i == 1 {
                    self.tela.texto("...\r\n")
                }
                continue;
            }
            if self.p.tem(b'n') {
                self.tela.texto(&format!("{n:5}:  "))
            }
            self.tela.letras(l);
            self.tela.texto("\r\n")
        }
    }

    /// Os passos foram medidos (E9): olha `cabe` linhas adiante e aceita o primeiro lugar, dos mais
    /// próximos aos mais distantes, em que `seguidas` linhas batem.
    fn por_linhas(&mut self, na: &[u16], nb: &[u16], a: Vec<u8>, b: Vec<u8>) -> u32 {
        let (mut a, mut b) = (self.texto(a), self.texto(b));
        let cabe = self.p.adiante.unwrap_or(100) as usize;
        let seguidas = self.p.seguidas.unwrap_or(2).max(0) as usize;
        let mut achou = false;
        if cabe == 0 {
            return self.iguais();
        }
        loop {
            self.encher(&mut a, cabe);
            self.encher(&mut b, cabe);
            if a.linhas.is_empty() && b.linhas.is_empty() {
                return if achou { 1 } else { self.iguais() };
            }
            let pares = a.chaves.iter().zip(&b.chaves);
            let k = pares.take_while(|(x, y)| x == y).count();
            let (fim_a, fim_b) = (k == a.linhas.len(), k == b.linhas.len());
            // Uma linha igual antes, para situar.
            let volta = (k > 0 && !fim_a && !fim_b) as usize;
            a.soltar(k - volta);
            b.soltar(k - volta);
            if fim_a && fim_b {
                continue;
            }
            self.encher(&mut a, cabe);
            self.encher(&mut b, cabe);
            achou = true;
            let onde = reencontro(&a.chaves, &b.chaves, seguidas);
            let (na_vista, nb_vista) = (a.linhas.len(), b.linhas.len());
            if onde.is_none() && (na_vista == cabe || nb_vista == cabe) {
                self.tela.texto(fala(
                    "Os arquivos são diferentes demais para continuar\r\n",
                    "The files are too different to go on\r\n",
                ))
            }
            let (x, y) = onde.map_or((na_vista, nb_vista), |(x, y)| (x + 1, y + 1));
            self.trecho(na, &a.linhas[..x]);
            self.trecho(nb, &b.linhas[..y]);
            self.tela.texto("*****\r\n\r\n");
            if onde.is_none() {
                return 1;
            }
            a.soltar(x - 1);
            b.soltar(y - 1)
        }
    }

    fn por_bytes(&mut self, na: &[u16], nb: &[u16], a: &[u8], b: &[u8]) -> u32 {
        let mut codigo = 0;
        for (i, (x, y)) in a.iter().zip(b).enumerate() {
            if x != y {
                self.tela
                    .texto(&format!("{}: {x:02X} {y:02X}\r\n", hexa(i as u64, 8)));
                codigo = 1
            }
        }
        if a.len() != b.len() {
            let (maior, menor) = if a.len() > b.len() {
                (na, nb)
            } else {
                (nb, na)
            };
            self.tela.texto("FC: ");
            self.tela.letras(maior);
            self.tela.texto(fala(" é maior que ", " is longer than "));
            self.tela.letras(menor);
            self.tela.texto("\r\n\r\n\r\n");
            codigo = 1
        }
        if codigo == 0 {
            self.iguais();
        }
        codigo
    }

    fn par(&mut self, a: &[u16], b: &[u16], em_bytes: bool) -> u32 {
        let Some(ta) = conteudo(a) else {
            return self.nao_abre(a);
        };
        self.tela.texto(fala("Comparando ", "Comparing "));
        self.tela.letras(a);
        self.tela.texto(fala(" com ", " with "));
        self.tela.letras(b);
        self.tela.texto("\r\n");
        let Some(tb) = conteudo(b) else {
            return self.nao_abre(b);
        };
        if self.p.tem(b'b') || em_bytes {
            self.por_bytes(a, b, &ta, &tb)
        } else if self.p.adiante.is_some_and(|n| n < 0) {
            self.tela.s.gravar();
            self.avisos.texto(fala(
                "FC: memória insuficiente\r\n",
                "FC: not enough memory\r\n",
            ));
            self.avisos.s.gravar();
            sair(RECUSOU)
        } else {
            self.por_linhas(a, b, ta, tb)
        }
    }
}

/// O lado curto, quando o outro já passou do fim dele: a busca dá a volta nele, e cada passo do lado
/// comprido começa onde o anterior parou.
struct Volta {
    tamanho: usize,
    inicio: usize,
}
impl Volta {
    fn lugar(&self, longe: usize, perto: usize) -> usize {
        if longe < self.tamanho {
            perto
        } else {
            (self.inicio + perto - 1) % self.tamanho
        }
    }
    fn andar(&mut self, longe: usize) {
        if longe >= self.tamanho {
            self.inicio += longe
        }
    }
}

fn reencontro(a: &[Vec<u16>], b: &[Vec<u16>], seguidas: usize) -> Option<(usize, usize)> {
    if a.is_empty() || b.is_empty() {
        return None;
    }
    let bate = |x: usize, y: usize| {
        // A primeira linha de cada lado não serve.
        if x == 0 || y == 0 {
            return false;
        }
        let n = seguidas.min(a.len() - x).min(b.len() - y);
        n > 0 && a[x..x + n] == b[y..y + n]
    };
    let [mut na, mut nb] = [a.len(), b.len()].map(|tamanho| Volta { tamanho, inicio: 1 });
    for longe in 1..a.len().max(b.len()) {
        for perto in 1..=longe {
            let (x, y) = (na.lugar(longe, perto), nb.lugar(longe, perto));
            if longe < a.len() && bate(longe, y) {
                return Some((longe, y));
            }
            if longe < b.len() && bate(x, longe) {
                return Some((x, longe));
            }
        }
        na.andar(longe);
        nb.andar(longe)
    }
    None
}

fn vazia(c: u16) -> bool {
    char::from_u32(c as u32).is_some_and(char::is_whitespace)
}

/// Terminações que se comparam byte a byte mesmo sem `/b`.
fn de_programa(nome: &[u16]) -> bool {
    let nome = &nome[ultimo(nome)..];
    let Some(n) = nome.iter().rposition(|&c| c == 46) else {
        return false;
    };
    let fim: Vec<u8> = nome[n + 1..]
        .iter()
        .map(|&c| (c.min(255) as u8).to_ascii_lowercase())
        .collect();
    [&b"bin"[..], b"com", b"exe", b"lib", b"obj", b"sys"].contains(&&fim[..])
}

fn principal() {
    let mut f = Fc {
        p: Pedido::default(),
        tela: Escrita {
            s: Saida::padrao(),
            pagina: pagina_da_saida(),
        },
        avisos: Escrita {
            s: Saida::erro(),
            pagina: pagina_da_saida(),
        },
    };
    let Some(partes) = crus(resto_da_linha()) else {
        sair(RECUSOU)
    };
    f.p = entender(&partes);
    if f.p.ajuda {
        ajudar_na(f.tela.pagina, fala(AJUDA_PT, AJUDA_EN));
        sair(RECUSOU)
    }
    for _ in 0..f.p.invalidas[0] {
        f.avisar(fala("opção desconhecida", "unknown option"))
    }
    if f.p.tem(b'b') && (f.p.tem(b'l') || f.p.tem(b'n')) {
        f.avisar(fala(
            "essas opções não andam juntas",
            "those options do not go together",
        ));
        sair(RECUSOU)
    }
    if f.p.nomes.len() < 2 {
        f.avisar(fala("faltam nomes de arquivos", "missing file names"));
        sair(RECUSOU)
    }
    for _ in 0..f.p.invalidas[1] {
        f.avisar(fala("opção desconhecida", "unknown option"))
    }
    let um = maiusculas(&f.p.nomes[0]);
    let dois = maiusculas(&f.p.nomes[1]);
    for n in [&um, &dois] {
        if ultimo(n) == n.len() {
            let c = f.nao_abre(n);
            sair(c)
        }
    }
    // Observado: dizer quantas linhas olhar é pedir texto; `/l` não.
    let em_bytes = de_programa(&um) && f.p.adiante.is_none() && f.p.seguidas.is_none();
    // Observado: aqui `/` não separa pastas.
    let lista = if um.contains(&47) {
        Vec::new()
    } else {
        arquivos(&um)
    };
    let mut codigo = 0;
    if lista.is_empty() {
        codigo = f.nao_abre(&um)
    }
    for nome in lista {
        let mut a = um[..ultimo(&um)].to_vec();
        a.extend_from_slice(&nome);
        match encaixar(&nome, &dois) {
            Some(b) => codigo |= f.par(&a, &b, em_bytes),
            None => {
                f.tela.s.gravar();
                f.avisos.letras(&sem_encaixe(&nome, &dois[ultimo(&dois)..]));
                f.avisos.s.gravar();
                codigo = RECUSOU;
                break;
            }
        }
    }
    f.tela.s.gravar();
    sair(codigo)
}

#[no_mangle]
extern "C" fn entrada() -> ! {
    principal();
    sair(0)
}
