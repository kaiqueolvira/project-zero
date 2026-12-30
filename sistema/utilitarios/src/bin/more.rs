//! `more`: mostra textos tela por tela. Requisitos em `specs/U06/SPEC.md`, R112 em diante.
//! Quem instala dá a ele o nome `more.com`.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use utilitarios::argumentos::{branco, crus, partir_nas_barras, resto_da_linha, sem_aspas};
use utilitarios::pares::{aparelho, arquivos, pasta, tem_coringa, ultimo};
use utilitarios::texto::codificar;
use utilitarios::*;

const AJUDA_PT: &str = "\
Mostra um texto uma tela por vez.\n\n\
comando | MORE [/C] [/P] [/S] [/Tn] [+n]\n\
MORE [/C] [/P] [/S] [/Tn] [+n] arquivo ...\n\n    \
/C    Limpa a tela antes de cada página.\n    \
/P    O avanço de página (FF) pula para a próxima tela.\n    \
/S    Junta as linhas vazias seguidas em uma.\n    \
/Tn   Largura da tabulação (8 se não for dita).\n    \
/E    Aceito por costume; não muda nada.\n    \
+n    Pula as n primeiras linhas do primeiro arquivo.\n\n\
A variável de ambiente MORE pode trazer opções.\n\n\
Teclas enquanto espera:\n    \
espaço   próxima página\n    \
ENTER    próxima linha\n    \
P n      próximas n linhas\n    \
F        próximo arquivo\n    \
=        número da linha\n    \
?        lembra as teclas\n    \
Q        sai\n";
const AJUDA_EN: &str = "\
Shows a text one screen at a time.\n\n\
command | MORE [/C] [/P] [/S] [/Tn] [+n]\n\
MORE [/C] [/P] [/S] [/Tn] [+n] file ...\n\n    \
/C    Clears the screen before each page.\n    \
/P    A form feed (FF) skips to the next screen.\n    \
/S    Joins consecutive empty lines into one.\n    \
/Tn   Tab width (8 if not given).\n    \
/E    Accepted out of habit; changes nothing.\n    \
+n    Skips the first n lines of the first file.\n\n\
The MORE environment variable may hold options.\n\n\
Keys while it waits:\n    \
space    next page\n    \
ENTER    next line\n    \
P n      next n lines\n    \
F        next file\n    \
=        line number\n    \
?        reminds the keys\n    \
Q        quits\n";

const NOVA: u16 = 10;
const VOLTA: u16 = 13;
const AVANCO: u8 = 12;
const TAB: u8 = 9;
/// Fora de um terminal, a "tela" tem este tamanho.
const SEM_FIM: u32 = 65535;

#[repr(C)]
#[derive(Default)]
struct Tecla {
    tipo: u16,
    _vago: u16,
    baixou: i32,
    _vezes: u16,
    _codigo: u16,
    _lugar: u16,
    letra: u16,
    _estado: u32,
}
#[repr(C)]
#[derive(Default)]
struct Janela {
    tamanho: [i16; 2],
    cursor: [i16; 2],
    _cor: u16,
    janela: [i16; 4],
    _maior: [i16; 2],
}

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn ReadConsoleInputW(h: Handle, para: *mut Tecla, cabe: u32, lidos: *mut u32) -> i32;
    fn GetConsoleScreenBufferInfo(h: Handle, para: *mut Janela) -> i32;
    fn SetConsoleCursorPosition(h: Handle, onde: u32) -> i32;
    fn FillConsoleOutputCharacterW(h: Handle, c: u16, n: u32, onde: u32, feitos: *mut u32) -> i32;
    fn GetFileSizeEx(h: Handle, para: *mut u64) -> i32;
}

/// O que se pede numa linha de comando ou na variável `MORE`.
#[derive(Default)]
struct Pedido {
    limpa: bool,
    avanca: bool,
    junta: bool,
    estende: bool,
    ajuda: bool,
    tabulacao: Option<u32>,
    pular: Option<u32>,
    arquivos: Vec<Vec<u16>>,
}

/// Observado: só pode haver algarismos e sinais, mas o que vem depois do primeiro número é ignorado.
fn numero(t: &[u16]) -> Option<u32> {
    let vale = |&c: &u16| (48..58).contains(&c) || matches!(c, 43 | 45);
    if t.is_empty() || !t.iter().all(vale) {
        return None;
    }
    let sinal = matches!(t[0], 43 | 45);
    let n = t[sinal as usize..]
        .iter()
        .take_while(|c| **c >= 48)
        .try_fold(0u32, |n, &c| n.checked_mul(10)?.checked_add(c as u32 - 48))?;
    Some(if t[0] == 45 && n > 0 { u32::MAX } else { n })
}

fn partir(mut t: &[u16]) -> Vec<&[u16]> {
    let mut lista = Vec::new();
    while !t.is_empty() {
        let (um, resto) = partir_nas_barras(t, false);
        lista.push(um);
        t = resto
    }
    lista
}

impl Pedido {
    /// `Err` traz a parte que não se entendeu.
    fn opcao(&mut self, t: &[u16]) -> Result<(), Vec<u16>> {
        let mut resto = &t[1..];
        if resto.is_empty() {
            return Err(t.to_vec());
        }
        while let [c, r @ ..] = resto {
            resto = r;
            let vista = match u8::try_from(*c).unwrap_or(0).to_ascii_lowercase() {
                b'c' => &mut self.limpa,
                b'e' => &mut self.estende,
                b'p' => &mut self.avanca,
                b's' => &mut self.junta,
                b'?' | b'h' if r.is_empty() => {
                    self.ajuda = true;
                    return Ok(());
                }
                b't' if resto.as_ptr() == t[2..].as_ptr() => match numero(r) {
                    Some(n) if self.tabulacao.is_none() => {
                        self.tabulacao = Some(n);
                        return Ok(());
                    }
                    _ => return Err(t.to_vec()),
                },
                _ => return Err(t.to_vec()),
            };
            if core::mem::replace(vista, true) {
                return Err([47, *c].into());
            }
        }
        Ok(())
    }

    fn entender(texto: &[u16], da_variavel: bool) -> Result<Self, Vec<u16>> {
        let Some(partes) = crus(texto) else {
            reclamar(fala("Falta fechar as aspas", "Missing closing quote"), None);
            sair(1)
        };
        let mut p = Self::default();
        for t in partes.into_iter().flat_map(partir) {
            let nu = sem_aspas(t);
            if t[0] == 47 {
                p.opcao(t)?;
                continue;
            }
            if t[0] == 43 && p.pular.is_none() {
                p.pular = numero(&t[1..]);
                if p.pular.is_some() {
                    continue;
                }
            }
            if da_variavel || nu.is_empty() || nu[0] == 47 {
                return Err(t.to_vec());
            }
            p.arquivos.push(nu)
        }
        Ok(p)
    }
}

/// De onde vem o texto, linha por linha.
/// Bytes da primeira leitura de um cano.
const PRIMEIRA: usize = 4094;
/// Tipo de canal: arquivo em disco.
const DISCO: u32 = 1;

struct Fonte {
    h: Handle,
    /// A entrada padrão que não é um arquivo: tem outro fim (R116).
    padrao: bool,
    largas: Option<u32>,
    lido: Vec<u8>,
    de: usize,
    acabou: bool,
    /// Há uma linha começada, ainda que vazia.
    aberta: bool,
    tamanho: u64,
    passou: u64,
    linhas: u32,
}
impl Fonte {
    fn nova(h: Handle, entrada: bool, pagina: u32) -> Self {
        // Observado: um arquivo desviado para a entrada é lido como qualquer arquivo.
        // SAFETY: o canal está aberto.
        let padrao = entrada && unsafe { GetFileType(h) } != DISCO;
        let mut tamanho = 0;
        if !padrao {
            // SAFETY: `tamanho` recebe o tamanho.
            unsafe { GetFileSizeEx(h, &mut tamanho) };
        }
        let mut f = Self {
            h,
            padrao,
            largas: None,
            lido: Vec::new(),
            de: 0,
            acabou: false,
            aberta: padrao,
            tamanho: if entrada { 0 } else { tamanho },
            passou: 0,
            linhas: 0,
        };
        f.mais();
        // Num cano só vale o que a primeira leitura traz; num arquivo, a paridade é a do todo.
        let mut n = f.lido.len();
        if padrao {
            n = n.min(PRIMEIRA)
        } else if n as u64 != tamanho && n as u64 % 2 != tamanho % 2 {
            n = n.saturating_sub(1)
        }
        let marcas = palpite::testar(&f.lido[..n]);
        if f.lido[..n].starts_with(&[0xff, 0xfe]) {
            f.largas = Some(pagina);
            f.de = 2;
            f.passou = 2;
            f.aberta = true;
            if padrao {
                // Observado: o que a primeira leitura traz ganha no fim um zero, ou só a metade que falta.
                let zeros = [0; 2];
                f.lido.splice(n..n, zeros[n % 2..].iter().copied());
            }
        } else if palpite::e_utf16(marcas, palpite::ESTATISTICA | palpite::CONTROLES)
            && !(padrao && marcas & palpite::ZERO != 0)
        {
            f.largas = Some(pagina)
        }
        f
    }

    fn mais(&mut self) -> bool {
        if self.acabou {
            return false;
        }
        let n = self.lido.len();
        self.lido.resize(n + 0x4000, 0);
        let k = ler(self.h, &mut self.lido[n..]);
        self.lido.truncate(n + k);
        if k == 0 {
            self.acabou = true
        }
        k > 0
    }

    /// A próxima linha, já na página de código do terminal e sem o fim dela.
    fn linha(&mut self) -> Option<Vec<u8>> {
        let passo = if self.largas.is_some() { 2 } else { 1 };
        if self.de > 0x8000 {
            self.lido.drain(..self.de);
            self.de = 0
        }
        let mut i = self.de;
        let achou = loop {
            while i + passo <= self.lido.len() {
                let c = self.letra(i);
                i += passo;
                if c == NOVA || c == 0 {
                    break;
                }
            }
            if i > self.de && matches!(self.letra(i - passo), NOVA | 0) {
                break true;
            }
            if !self.mais() && i + passo > self.lido.len() {
                break false;
            }
        };
        let (de, mut ate) = (self.de, if achou { i - passo } else { i });
        if !achou && !self.aberta && de == self.lido.len() {
            return None;
        }
        self.aberta = achou && self.padrao;
        self.de = if achou { i } else { self.lido.len() };
        if ate > de && self.letra(ate - passo) == VOLTA {
            ate -= passo
        }
        self.passou += (self.de - de) as u64;
        self.linhas += 1;
        let b = &self.lido[de..ate];
        Some(match self.largas {
            None => b.to_vec(),
            Some(pagina) => {
                let t: Vec<u16> = b
                    .chunks_exact(2)
                    .map(|p| u16::from_le_bytes([p[0], p[1]]))
                    .collect();
                codificar(pagina, &t)
            }
        })
    }

    fn letra(&self, i: usize) -> u16 {
        let alto = if self.largas.is_some() {
            self.lido[i + 1]
        } else {
            0
        };
        u16::from_le_bytes([self.lido[i], alto])
    }
}

/// Algarismos que cabem na resposta.
const MUITOS: usize = 255;

/// O que a pessoa mandou no aviso.
enum Ordem {
    Linhas(u32),
    Outro,
}

struct Tela {
    s: Saida,
    pagina: u32,
    /// O terminal, se a saída é um.
    terminal: Option<Handle>,
    teclado: Handle,
    largura: usize,
    altura: u32,
    faltam: u32,
    limpa: bool,
    /// Saiu-se de um arquivo com `f`: o próximo começa uma página.
    pulou: bool,
}
impl Tela {
    fn nova(pagina: u32, limpa: bool) -> Self {
        // SAFETY: valor documentado.
        let h = unsafe { GetStdHandle(-11i32 as u32) };
        let mut j = Janela::default();
        // SAFETY: `j` recebe os dados.
        let terminal = unsafe { GetConsoleScreenBufferInfo(h, &mut j) } != 0;
        let (largura, altura) = if terminal {
            (j.tamanho[0] as u32, (j.janela[3] - j.janela[1] + 1) as u32)
        } else {
            (SEM_FIM, SEM_FIM)
        };
        let nome: Vec<u16> = "CONIN$\0".encode_utf16().collect();
        let mut t = Self {
            s: Saida::padrao(),
            pagina,
            terminal: terminal.then_some(h),
            // SAFETY: o nome termina em zero; lê e grava, com partilha, e tem de existir.
            teclado: unsafe { CreateFileW(nome.as_ptr(), 0xc000_0000, 3, 0, 3, 0, 0) },
            largura: largura.max(2) as usize,
            altura: altura.max(2) - 1,
            faltam: 0,
            limpa,
            pulou: false,
        };
        t.recomecar();
        t
    }

    /// Começa uma página inteira.
    fn recomecar(&mut self) {
        self.faltam = self.altura;
        if self.limpa {
            self.s.gravar();
            self.apagar_desde(0)
        }
    }

    fn janela(&self) -> Janela {
        let mut j = Janela::default();
        if let Some(h) = self.terminal {
            // SAFETY: `j` recebe os dados.
            unsafe { GetConsoleScreenBufferInfo(h, &mut j) };
        }
        j
    }

    /// Apaga da linha `y` até o cursor (ou tudo, se `y` é 0) e põe o cursor lá.
    fn apagar_desde(&mut self, y: i16) {
        let Some(h) = self.terminal else { return };
        let j = self.janela();
        let linhas = if y == 0 {
            j.tamanho[1]
        } else {
            j.cursor[1] - y + 1
        };
        let onde = (y as u16 as u32) << 16;
        let n = linhas.max(0) as u32 * j.tamanho[0] as u32;
        // SAFETY: a posição está dentro da tela.
        unsafe {
            FillConsoleOutputCharacterW(h, 32, n, onde, &mut 0);
            SetConsoleCursorPosition(h, onde);
        }
    }

    fn texto(&mut self, t: &str) {
        let t: Vec<u16> = t.encode_utf16().collect();
        self.s.por(&codificar(self.pagina, &t));
    }

    /// A próxima letra do teclado; sem teclado, faz de conta que veio um espaço.
    fn tecla(&mut self) -> u16 {
        self.s.gravar();
        loop {
            let (mut t, mut n) = (Tecla::default(), 0);
            // SAFETY: há espaço para um evento.
            if unsafe { ReadConsoleInputW(self.teclado, &mut t, 1, &mut n) } == 0 || n == 0 {
                return 32;
            }
            // Observado: ESC e CTRL+ENTER não fazem nada.
            if t.tipo == 1 && t.baixou != 0 && !matches!(t.letra, 0 | 10 | 27) {
                return t.letra;
            }
        }
    }

    /// Para, mostra o aviso e espera uma ordem.
    fn parar(&mut self, porcento: Option<u64>, linha: u32) -> Ordem {
        let onde = porcento.map_or(String::new(), |n| format!("({n}%)"));
        let mut nota = String::new();
        loop {
            let aviso = format!("-- {}{onde}{nota} -- ", fala("Siga ", "Next "));
            nota.clear();
            self.texto(&aviso);
            let c = u8::try_from(self.tecla()).unwrap_or(0).to_ascii_lowercase();
            let mut ordem = None;
            match c {
                b' ' => ordem = Some(Ordem::Linhas(self.altura)),
                b'\r' => ordem = Some(Ordem::Linhas(1)),
                b'f' => ordem = Some(Ordem::Outro),
                b'q' | 3 => {
                    self.apagar_aviso();
                    sair(0)
                }
                b'=' => nota = format!("[{}{linha}]", fala("linha= ", "line= ")),
                b'?' | b'h' => {
                    nota = fala(
                        "[Teclas: espaço ENTER P F Q =]",
                        "[Keys: space ENTER P F Q =]",
                    )
                    .into()
                }
                b'p' => {
                    // Observado: o aviso aparece de novo antes da pergunta.
                    self.apagar_aviso();
                    let aviso = format!("-- {}{onde} -- ", fala("Siga ", "Next "));
                    self.texto(&aviso);
                    let pergunta = fala("Quanto: ", "Count: ");
                    self.texto(pergunta);
                    let n = self.quantas();
                    ordem = (n > 0).then_some(Ordem::Linhas(n))
                }
                _ => (),
            }
            self.apagar_aviso();
            if let Some(o) = ordem {
                return o;
            }
        }
    }

    /// Um número digitado, com eco. Só valem algarismos.
    fn quantas(&mut self) -> u32 {
        let mut n = Vec::new();
        loop {
            match self.tecla() {
                13 => break,
                3 => sair(0),
                8 if n.pop().is_some() => self.s.por(b"\x08 \x08"),
                c @ 48..=57 if n.len() < MUITOS => {
                    n.push(c);
                    self.s.por(&[c as u8])
                }
                _ => (),
            }
        }
        numero(&n).unwrap_or(0)
    }

    /// Observado: só sai a linha do cursor; o começo de um aviso que não coube nela fica.
    fn apagar_aviso(&mut self) {
        self.s.gravar();
        let y = self.janela().cursor[1];
        self.apagar_desde(y)
    }
}

/// Um arquivo sendo mostrado.
struct Mostra<'a> {
    tela: &'a mut Tela,
    fonte: Fonte,
    /// Até onde vai a última linha mostrada: bytes e linhas do texto.
    vista: (u64, u32),
    mostrou: bool,
}
impl Mostra<'_> {
    fn porcento(&self) -> Option<u64> {
        let n = self.vista.0 * 100 / self.fonte.tamanho.max(1);
        (self.fonte.tamanho > 0).then_some(n)
    }

    /// Põe uma linha de tela; `false` se a pessoa passou para o próximo arquivo.
    fn por(&mut self, b: &[u8]) -> bool {
        if self.tela.faltam == 0 {
            match self.tela.parar(self.porcento(), self.vista.1) {
                Ordem::Outro => return false,
                Ordem::Linhas(n) if n == self.tela.altura => self.tela.recomecar(),
                Ordem::Linhas(n) => self.tela.faltam = n,
            }
        }
        self.tela.faltam -= 1;
        self.mostrou = true;
        self.vista = (self.fonte.passou, self.fonte.linhas);
        self.tela.s.por(b);
        // No terminal, uma linha que enche a tela já deixa o cursor na próxima.
        if b.len() < self.tela.largura || self.tela.terminal.is_none() {
            self.tela.s.por(b"\r\n")
        }
        true
    }

    fn linha(&mut self, linha: &[u8], tabulacao: usize, avanca: bool) -> bool {
        let largura = self.tela.largura;
        let mut pedaco: Vec<u8> = Vec::new();
        let mut falta_por = true;
        let mut coluna = 0;
        for &c in linha {
            let vezes = match c {
                AVANCO if avanca => {
                    if (falta_por || !pedaco.is_empty()) && !self.por(&pedaco) {
                        return false;
                    }
                    pedaco.clear();
                    while self.tela.faltam > 0 {
                        self.por(b"");
                    }
                    // Observado: o resto da linha aparece mesmo que vazio.
                    falta_por = true;
                    continue;
                }
                TAB => {
                    // A coluna conta desde o começo da linha do texto, e não da tela.
                    let n = coluna % tabulacao.max(1);
                    if tabulacao > 0 {
                        tabulacao - n
                    } else {
                        0
                    }
                }
                _ => 1,
            };
            coluna += vezes;
            for _ in 0..vezes {
                pedaco.push(if c == TAB { 32 } else { c });
                falta_por = true;
                if pedaco.len() == largura {
                    if !self.por(&pedaco) {
                        return false;
                    }
                    pedaco.clear();
                    falta_por = false
                }
            }
        }
        !falta_por || self.por(&pedaco)
    }

    fn tudo(&mut self, p: &Pedido, pular: u32) {
        let tabulacao = (p.tabulacao.unwrap_or(8) as usize).min(self.tela.largura - 1);
        for _ in 0..pular {
            if self.fonte.linha().is_none() {
                return;
            }
        }
        let mut vazias = false;
        loop {
            // Quem alimenta a entrada pode demorar: o que já veio aparece antes.
            if self.fonte.padrao {
                self.tela.s.gravar()
            }
            let Some(mut l) = self.fonte.linha() else {
                return;
            };
            if p.junta {
                let vazia = l.iter().all(|&c| branco(c as u16));
                if vazia && core::mem::replace(&mut vazias, vazia) {
                    continue;
                }
                vazias = vazia;
                if vazia {
                    l.clear()
                }
            }
            if !self.linha(&l, tabulacao, p.avanca) {
                // Observado: `f` já responde pelo aviso entre dois arquivos.
                self.mostrou = false;
                self.tela.pulou = true;
                return;
            }
        }
    }
}

/// Mostra tudo. Devolve o que o aviso antes do próximo arquivo conta, se algo apareceu.
fn mostrar(tela: &mut Tela, fonte: Fonte, p: &Pedido, pular: u32) -> Option<(Option<u64>, u32)> {
    let mut m = Mostra {
        tela,
        fonte,
        vista: (0, 0),
        mostrou: false,
    };
    m.tudo(p, pular);
    m.tela.s.gravar();
    m.mostrou.then_some((Some(100), m.vista.1))
}

fn negar(nome: &[u16]) -> ! {
    let nome = if tem_coringa(nome) {
        nome.to_vec()
    } else {
        completo(nome)
    };
    reclamar(fala("Não consigo ler", "Cannot read"), Some(&nome));
    sair(1)
}

fn principal() {
    let pagina = pagina_do_terminal(true);
    let recusar = |t: Vec<u16>| -> ! {
        let mut m: Vec<u16> = fala("Opção desconhecida - ", "Unknown option - ")
            .encode_utf16()
            .collect();
        m.extend_from_slice(&t);
        m.extend([13, 10]);
        let mut s = Saida::padrao();
        s.por(&codificar(pagina, &m));
        s.gravar();
        sair(0)
    };
    let nome: Vec<u16> = "MORE".encode_utf16().collect();
    let v = Pedido::entender(&variavel(&nome).unwrap_or_default(), true);
    let v = v.unwrap_or_else(|t| recusar(t));
    let mut p = Pedido::entender(resto_da_linha(), false).unwrap_or_else(|t| recusar(t));
    if p.ajuda || v.ajuda {
        ajudar(fala(AJUDA_PT, AJUDA_EN));
        return;
    }
    p.limpa |= v.limpa;
    p.avanca |= v.avanca;
    p.junta |= v.junta;
    p.tabulacao = p.tabulacao.or(v.tabulacao);
    let mut pular = p.pular.or(v.pular).unwrap_or(0);
    if p.arquivos.is_empty() {
        let fonte = Fonte::nova(entrada_padrao(), true, pagina);
        mostrar(&mut Tela::nova(pagina, p.limpa), fonte, &p, pular);
        return;
    }
    let mut nomes = Vec::new();
    for modelo in &p.arquivos {
        if !tem_coringa(modelo) {
            nomes.push(modelo.clone());
            continue;
        }
        let achados = arquivos(modelo);
        if achados.is_empty() {
            nomes.push(modelo.clone())
        }
        for a in achados {
            nomes.push([&modelo[..ultimo(modelo)], &a].concat())
        }
    }
    let mut tela: Option<Tela> = None;
    let mut antes = None;
    for nome in nomes {
        if let (Some(t), Some((onde, linha))) = (&mut tela, antes) {
            t.parar(onde, linha);
            t.recomecar()
        }
        if let Some(t) = tela.as_mut().filter(|t| t.pulou) {
            t.pulou = false;
            t.recomecar()
        }
        if tem_coringa(&nome) || pasta(&nome) || aparelho(&nome) {
            negar(&nome)
        }
        let Ok(h) = abrir(&nome) else { negar(&nome) };
        let t = tela.get_or_insert_with(|| Tela::nova(pagina, p.limpa));
        antes = mostrar(t, Fonte::nova(h, false, pagina), &p, pular);
        pular = 0;
        // SAFETY: aberto por nós.
        unsafe { CloseHandle(h) };
    }
}

#[no_mangle]
extern "C" fn entrada() -> ! {
    principal();
    sair(0)
}
