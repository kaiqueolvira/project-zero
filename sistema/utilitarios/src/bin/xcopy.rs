//! `xcopy`: copia arquivos e árvores de pastas. Requisitos em `specs/U06/SPEC.md`.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::format;
use alloc::vec::Vec;
use utilitarios::argumentos::{crus, partir_nas_barras, resto_da_linha, sem_aspas};
use utilitarios::pares::*;
use utilitarios::perguntas::Teclas;
use utilitarios::texto::{decodificar, maiusculas};
use utilitarios::*;

const SO_LEITURA: u32 = 1;
const ARQUIVAR: u32 = 0x20;
const NORMAL: u32 = 0x80;
const BARRA: u16 = 47;
const DOIS_PONTOS: u16 = 58;
/// `CopyFileExW` copia o atalho, e não o que ele aponta.
const O_ATALHO: u32 = 0x800;

const AJUDA_PT: &str = "Copia arquivos e árvores de pastas.\n\n\
XCOPY origem [destino] [opções]\n\n  \
origem     O que copiar; aceita * e ?.\n  \
destino    Para onde; sem ele, a pasta atual.\n\n\
O que entra na cópia:\n  \
/A         Só arquivos com o atributo de arquivamento.\n  \
/M         Como /A, e tira o atributo da origem.\n  \
/D[:m-d-a] Só os alterados desde a data; sem ela, só os mais novos que os do destino.\n  \
/U         Só os que já existem no destino.\n  \
/H         Também os ocultos e os do sistema.\n  \
/S         Também as subpastas, menos as vazias.\n  \
/E         Também as subpastas, mesmo vazias.\n  \
/T         Só cria as pastas, sem os arquivos.\n  \
/EXCLUDE:lista[+lista]  Deixa de fora caminhos que contêm um dos textos das listas.\n\n\
Como copiar:\n  \
/I         Havendo mais de um arquivo, um destino que não existe é uma pasta.\n  \
/-I        Copiando um arquivo só, um destino que não existe é um arquivo.\n  \
/K         Mantém o atributo de só leitura.\n  \
/R         Troca também arquivos de só leitura.\n  \
/N         Usa os nomes curtos.\n  \
/B         Copia o atalho, e não o alvo dele.\n  \
/C         Continua depois de um erro.\n\n\
O que perguntar e mostrar:\n  \
/P         Pergunta antes de cada arquivo.\n  \
/Y, /-Y    Troca arquivos sem perguntar, ou perguntando.\n  \
/W         Espera uma tecla antes de começar.\n  \
/Q         Não mostra os nomes.\n  \
/F         Mostra os caminhos completos, de origem e destino.\n  \
/L         Só mostra o que seria copiado.\n\n\
/G /J /V /Z /COMPRESS /SPARSE /-SPARSE /NOCLONE são aceitas, sem efeito.\n\
A variável COPYCMD pode trazer /Y.\n";
const AJUDA_EN: &str = "Copies files and folder trees.\n\n\
XCOPY source [target] [options]\n\n  \
source     What to copy; * and ? are accepted.\n  \
target     Where to; the current folder if not given.\n\n\
What gets copied:\n  \
/A         Only files with the archive attribute.\n  \
/M         Like /A, and clears the attribute on the source.\n  \
/D[:m-d-y] Only those changed since the date; without it, only those newer than the target.\n  \
/U         Only those already in the target.\n  \
/H         Hidden and system files too.\n  \
/S         Subfolders too, except empty ones.\n  \
/E         Subfolders too, even empty.\n  \
/T         Only creates the folders, without the files.\n  \
/EXCLUDE:list[+list]  Leaves out paths containing one of the texts in the lists.\n\n\
How to copy:\n  \
/I         With more than one file, a missing target is a folder.\n  \
/-I        With a single file, a missing target is a file.\n  \
/K         Keeps the read-only attribute.\n  \
/R         Replaces read-only files too.\n  \
/N         Uses the short names.\n  \
/B         Copies the link itself, not its target.\n  \
/C         Goes on after an error.\n\n\
What to ask and show:\n  \
/P         Asks before each file.\n  \
/Y, /-Y    Replaces files without asking, or asking.\n  \
/W         Waits for a key before starting.\n  \
/Q         Does not show the names.\n  \
/F         Shows full paths, of source and target.\n  \
/L         Only shows what would be copied.\n\n\
/G /J /V /Z /COMPRESS /SPARSE /-SPARSE /NOCLONE are accepted, with no effect.\n\
The COPYCMD variable may hold /Y.\n";

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn CopyFileExW(
        de: *const u16,
        para: *const u16,
        aviso: usize,
        dado: usize,
        cancela: usize,
        opcoes: u32,
    ) -> i32;
    fn SetFileAttributesW(nome: *const u16, atributos: u32) -> i32;
    fn CreateDirectoryW(nome: *const u16, seguranca: usize) -> i32;
    fn RemoveDirectoryW(nome: *const u16) -> i32;
    fn DeleteFileW(nome: *const u16) -> i32;
    fn SystemTimeToFileTime(de: *const [u16; 8], para: *mut u64) -> i32;
    fn FileTimeToLocalFileTime(de: *const u64, para: *mut u64) -> i32;
}

#[derive(Default)]
struct Pedido {
    /// Letras pedidas, em minúscula.
    letras: Vec<u8>,
    /// Trocar sem perguntar: `/y` ou `/-y`, o último.
    troca: Option<bool>,
    /// O destino é uma pasta, com `/i`, ou um arquivo, com `/-i`.
    pasta: Option<bool>,
    desde: Option<u64>,
    listas: Option<Vec<u16>>,
    nomes: Vec<Vec<u16>>,
}
impl Pedido {
    fn tem(&self, c: u8) -> bool {
        self.letras.contains(&c)
    }
}

/// `m-d-a` do começo do texto, na hora local; devolve também o que sobra.
fn data(t: &[u16]) -> Option<(u64, &[u16])> {
    let mut resto = t;
    let mut n = [0u32; 3];
    for (i, n) in n.iter_mut().enumerate() {
        if i > 0 {
            if !matches!(resto.first(), Some(45 | 47)) {
                return None;
            }
            resto = &resto[1..]
        }
        let k = resto
            .iter()
            .take_while(|c| (48..58).contains(*c))
            .count()
            .min(5);
        if k == 0 {
            return None;
        }
        *n = resto[..k].iter().fold(0, |n, &c| n * 10 + c as u32 - 48);
        resto = &resto[k..]
    }
    let ano = match n[2] {
        a @ 80..=99 => a + 1900,
        a @ 0..=79 => a + 2000,
        a => a,
    };
    let (mut hora, mut quando) = ([0; 8], 0);
    hora[0] = u16::try_from(ano).ok()?;
    hora[1] = n[0] as u16;
    hora[3] = n[1] as u16;
    // SAFETY: os dois ponteiros são de variáveis nossas.
    (unsafe { SystemTimeToFileTime(&hora, &mut quando) } != 0).then_some((quando, resto))
}

fn igual(t: &[u16], nome: &str) -> bool {
    t.len() == nome.len()
        && t.iter()
            .zip(nome.bytes())
            .all(|(&a, b)| a < 128 && (a as u8).eq_ignore_ascii_case(&b))
}

/// `Err` traz a opção que não se entendeu.
fn entender(partes: &[&[u16]]) -> Result<Pedido, Vec<u16>> {
    let mut p = Pedido::default();
    for (i, parte) in partes.iter().enumerate() {
        let mut resto = *parte;
        while !resto.is_empty() {
            let (um, segue) = if resto.len() > 3 && igual(&resto[..3], "/d:") {
                let (desde, segue) = data(&resto[3..]).ok_or(resto)?;
                if !matches!(segue.first(), None | Some(47)) || p.desde.is_some() {
                    return Err(resto.to_vec());
                }
                p.desde = Some(desde);
                resto = segue;
                continue;
            } else {
                partir_nas_barras(resto, i + 1 == partes.len())
            };
            resto = segue;
            if um[0] != BARRA {
                p.nomes.push(sem_aspas(um));
                continue;
            }
            let o = &um[1..];
            if igual(o, "-y") || igual(o, "-i") {
                let qual = if igual(o, "-y") {
                    &mut p.troca
                } else {
                    &mut p.pasta
                };
                *qual = Some(false)
            } else if o.len() >= 8 && igual(&o[..8], "exclude:") {
                if p.listas.replace(o[8..].to_vec()).is_some() {
                    return Err(um.to_vec());
                }
            } else if ["compress", "sparse", "-sparse", "noclone"]
                .iter()
                .any(|n| igual(o, n))
            {
                continue;
            } else {
                if o.is_empty() {
                    return Err(um.to_vec());
                }
                for &c in o {
                    let l = u8::try_from(c).unwrap_or(0).to_ascii_lowercase();
                    if !b"abcdefghijklmnopqrstuvwxyz?".contains(&l) {
                        return Err(um.to_vec());
                    }
                    if !b"abcdefghijklmnopqrstuvwxyz?".contains(&l) || p.tem(l) {
                        return Err([BARRA, c].into());
                    }
                    p.letras.push(l);
                    match l {
                        b'y' => p.troca = Some(true),
                        b'i' => p.pasta = Some(true),
                        _ => (),
                    }
                }
            }
        }
    }
    Ok(p)
}

/// Para onde vão os arquivos.
enum Destino {
    Pasta(Vec<u16>),
    /// Numa pasta, com o nome mudado por um modelo.
    Modelo(Vec<u16>, Vec<u16>),
    /// Todos para o mesmo arquivo.
    Arquivo(Vec<u16>),
}

/// Uma pasta sendo copiada.
struct Onde<'a> {
    /// A pasta da origem de onde tudo parte.
    raiz: &'a [u16],
    de: &'a [u16],
    /// O caminho a partir da origem, já com os nomes que terá no destino.
    dentro: &'a [u16],
    /// A pasta de destino, se é para criar uma.
    aqui: Option<Vec<u16>>,
    existia: bool,
    /// Leva os atributos da origem, e não só os arquivos.
    marcada: bool,
}

struct Copia {
    p: Pedido,
    tela: Escrita,
    avisos: Escrita,
    teclas: Teclas,
    fora: Vec<Vec<u16>>,
    destino: Destino,
    feitos: u32,
    /// Já se respondeu "todos".
    todos: bool,
    /// Algum nome combinou com o modelo da origem.
    combinou: bool,
    /// A mais alta das pastas que criamos.
    criada: Option<Vec<u16>>,
    /// A origem é uma pasta inteira: a de destino leva os atributos dela.
    inteira: bool,
}

fn junta(pasta: &[u16], nome: &[u16]) -> Vec<u16> {
    let mut v = pasta.to_vec();
    if !matches!(v.last(), None | Some(92 | 47 | 58)) {
        v.push(92)
    }
    v.extend_from_slice(nome);
    v
}

fn atributos(nome: &[u16]) -> Option<u32> {
    // SAFETY: o nome termina em zero.
    let a = unsafe { GetFileAttributesW(com_zero(nome).as_ptr()) };
    (a != u32::MAX).then_some(a)
}

fn marcar(nome: &[u16], a: u32) {
    let a = if a == 0 { NORMAL } else { a };
    // SAFETY: o nome termina em zero.
    unsafe { SetFileAttributesW(com_zero(nome).as_ptr(), a) };
}

/// Tudo antes do último trecho, sem a barra.
fn acima(nome: &[u16]) -> &[u16] {
    let fim = nome.iter().rposition(|&c| c == 92).unwrap_or(0);
    if fim > 2 {
        &nome[..fim]
    } else {
        &[]
    }
}

fn criar_uma(nome: &[u16]) -> bool {
    // SAFETY: o nome termina em zero.
    unsafe { CreateDirectoryW(com_zero(nome).as_ptr(), 0) != 0 }
}

fn apagar_pasta(nome: &[u16]) {
    // SAFETY: o nome termina em zero. Uma pasta com algo dentro não sai.
    unsafe { RemoveDirectoryW(com_zero(nome).as_ptr()) };
}

fn e_arquivo(nome: &[u16]) -> bool {
    atributos(nome).is_some_and(|a| a & PASTA == 0)
}

/// O caminho inteiro, mas com os `.` e `..` como foram escritos.
fn escrito(nome: &[u16]) -> Vec<u16> {
    let (unidade, resto) = if nome.get(1) == Some(&DOIS_PONTOS) {
        nome.split_at(2)
    } else {
        (&[][..], nome)
    };
    if resto.first() == Some(&92) {
        let unidade = if unidade.is_empty() {
            completo(&[46])[..2].to_vec()
        } else {
            unidade.to_vec()
        };
        return [&unidade, resto].concat();
    }
    junta(&completo(&[unidade, &[46]].concat()), resto)
}

/// Uma das pastas antes da última não pode existir.
fn sem_caminho(nome: &[u16]) -> bool {
    let mut p = acima(nome);
    while !p.is_empty() {
        let ruim = |c: &u16| matches!(c, 34 | 42 | 58 | 60 | 62 | 63 | 124);
        if e_arquivo(p) || p[2..].iter().any(ruim) {
            return true;
        }
        p = acima(p)
    }
    false
}

/// Onde começa o último trecho; `:` só separa a unidade.
fn depois_da_pasta(t: &[u16]) -> usize {
    match t.iter().rposition(|&c| c == 92) {
        Some(n) => n + 1,
        None if t.get(1) == Some(&DOIS_PONTOS) => 2,
        None => 0,
    }
}

fn quando(a: &Achado) -> u64 {
    (a.datas[5] as u64) << 32 | a.datas[4] as u64
}

impl Copia {
    /// Diz quantos foram; `/t` só conta com `/l`.
    fn contar(&mut self) {
        let n = self.feitos;
        if self.p.tem(b'l') {
            self.tela.texto(&format!(
                "{n}{}\r\n",
                fala(" seriam copiados", " would be copied")
            ))
        } else if !self.p.tem(b't') {
            self.tela
                .texto(&format!("{n}{}\r\n", fala(" copiados", " copied")))
        }
        self.tela.s.gravar()
    }

    fn queixa(&mut self, t: &str, nome: &[u16]) {
        self.tela.s.gravar();
        self.avisos.texto(t);
        self.avisos.letras(nome);
        self.avisos.texto("\r\n");
        self.avisos.s.gravar()
    }

    /// Diz quantos foram, a queixa e termina.
    fn parar(&mut self, t: &str, nome: &[u16]) -> ! {
        self.contar();
        self.queixa(t, nome);
        sair(4)
    }

    /// Pergunta até vir uma das letras; `None` se a entrada acabou.
    fn perguntar(&mut self, pergunta: &[u16], valem: &[u8]) -> Option<u8> {
        self.teclas.esquecer();
        loop {
            self.tela.letras(pergunta);
            self.tela.s.gravar();
            let c = self.teclas.uma(&mut self.tela)?;
            let c = u8::try_from(c).unwrap_or(0).to_ascii_lowercase();
            if valem.contains(&c) {
                return Some(c);
            }
        }
    }

    /// O caminho contém um dos textos das listas?
    fn fora(&self, origem: &[u16]) -> bool {
        if self.fora.is_empty() {
            return false;
        }
        // Observado: só com `/f` e `/u` os `..` já saíram do caminho.
        let m = maiusculas(&if self.p.tem(b'f') || self.p.tem(b'u') {
            completo(origem)
        } else {
            escrito(origem)
        });
        self.fora
            .iter()
            .any(|f| m.windows(f.len()).any(|w| w == &f[..]))
    }

    /// O caminho de destino de um arquivo que está `dentro` da pasta de origem.
    fn alvo(&mut self, dentro: &[u16], nome: &[u16]) -> Vec<u16> {
        match &self.destino {
            Destino::Arquivo(a) => a.clone(),
            Destino::Pasta(p) => junta(&junta(p, dentro), nome),
            Destino::Modelo(p, m) => {
                let novo = encaixar(nome, m).unwrap_or(nome.to_vec());
                junta(&junta(p, dentro), &novo)
            }
        }
    }

    /// O nome de um achado: o curto, com `/n`, se houver.
    fn nome<'a>(&self, a: &'a Achado) -> &'a [u16] {
        let curto = &a.curto[..a.curto.iter().position(|&c| c == 0).unwrap_or(0)];
        if self.p.tem(b'n') && !curto.is_empty() {
            curto
        } else {
            a.nome()
        }
    }

    /// Trata um arquivo; `true` se ele entra na cópia.
    fn um(&mut self, a: &Achado, onde: &Onde, abriu: &mut bool) -> bool {
        let nome = self.nome(a);
        let origem = &junta(onde.de, nome)[..];
        let inteiro = completo(origem);
        let (oculto, arquivar) = (a.atributos & 6 != 0, a.atributos & ARQUIVAR != 0);
        if oculto && !self.p.tem(b'h') || (self.p.tem(b'a') || self.p.tem(b'm')) && !arquivar {
            return false;
        }
        if let Some(desde) = self.p.desde {
            let mut local = 0;
            // SAFETY: os dois ponteiros são de variáveis nossas.
            unsafe { FileTimeToLocalFileTime(&quando(a), &mut local) };
            if local < desde {
                return false;
            }
        }
        let alvo = self.alvo(onde.dentro, nome);
        let mut velho = None;
        listar(&alvo, |b| velho = Some((b.atributos, quando(b))));
        // Observado: `/u` procura também o nome de origem na pasta do destino.
        let falta = velho.is_none()
            || matches!(self.destino, Destino::Arquivo(_))
                && atributos(&junta(&junta(acima(&alvo), onde.dentro), nome)).is_none();
        if falta && self.p.tem(b'u') || self.p.tem(b'd') && velho.is_some_and(|v| v.1 >= quando(a))
        {
            return false;
        }
        if !core::mem::replace(abriu, true) {
            self.abrir(onde, false)
        }
        // Observado: a pasta já foi aberta quando se olham as listas.
        if self.fora(origem) {
            return false;
        }
        let mostrado = if self.p.tem(b'f') {
            [&inteiro[..], &[32, 45, 62, 32], &alvo].concat()
        } else if self.p.tem(b'u') {
            inteiro.clone()
        } else {
            origem.to_vec()
        };
        if self.p.tem(b'p') {
            let mut t = mostrado.clone();
            t.extend(fala(" (S/N)? ", " (Y/N)? ").encode_utf16());
            if self.perguntar(&t, b"yn") != Some(b'y') {
                return false;
            }
        }
        if velho.is_some() && !self.todos && maiusculas(&inteiro) != maiusculas(&alvo) {
            let mut t: Vec<u16> = fala("Trocar ", "Replace ").encode_utf16().collect();
            t.extend_from_slice(&alvo);
            t.extend(fala("? (sim/não/todos): ", "? (yes/no/all): ").encode_utf16());
            match self.perguntar(&t, fala("ynt", "yna").as_bytes()) {
                None => sair(2),
                Some(b'n') => return false,
                Some(b'y') => (),
                _ => self.todos = true,
            }
        }
        if !self.p.tem(b'q') && !self.p.tem(b'p') && !self.p.tem(b't') {
            self.tela.letras(&mostrado);
            self.tela.texto("\r\n")
        }
        if maiusculas(&inteiro) == maiusculas(&alvo) {
            self.parar(
                fala(
                    "Origem e destino são o mesmo arquivo",
                    "Source and target are the same file",
                ),
                &[],
            )
        }
        if self.p.tem(b'l') || self.p.tem(b't') {
            self.feitos += 1;
            return true;
        }
        if let Some((v, _)) = velho.filter(|v| v.0 & SO_LEITURA != 0 && self.p.tem(b'r')) {
            marcar(&alvo, v & !SO_LEITURA)
        }
        let opcoes = if self.p.tem(b'b') { O_ATALHO } else { 0 };
        let (de, para) = (com_zero(origem), com_zero(&alvo));
        // SAFETY: os nomes terminam em zero; sem aviso nem cancelamento.
        if unsafe { CopyFileExW(de.as_ptr(), para.as_ptr(), 0, 0, 0, opcoes) } == 0 {
            self.queixa(motivo(ultimo_erro()), &[]);
            if !self.p.tem(b'c') {
                sair(4)
            }
            return true;
        }
        let so_leitura = if self.p.tem(b'k') { 0 } else { SO_LEITURA };
        marcar(&alvo, (a.atributos | ARQUIVAR) & !(so_leitura | NORMAL));
        if self.p.tem(b'm') {
            marcar(origem, a.atributos & !(ARQUIVAR | NORMAL))
        }
        self.feitos += 1;
        true
    }

    fn sem_pasta(&mut self, p: &[u16]) -> ! {
        self.parar(
            fala(
                "Não consigo criar a pasta - ",
                "Cannot create the folder - ",
            ),
            p,
        )
    }

    /// Cria uma pasta e as que faltam antes dela.
    fn criar(&mut self, p: &[u16]) -> bool {
        if pasta(p) {
            return true;
        }
        let antes = acima(p);
        if !antes.is_empty() {
            self.criar(antes);
        }
        if !criar_uma(p) {
            return false;
        }
        if self.criada.as_ref().is_none_or(|c| c.len() > p.len()) {
            self.criada = Some(p.to_vec())
        }
        true
    }

    /// Cria a pasta de destino, se preciso, e põe nela os atributos da de origem.
    fn abrir(&mut self, onde: &Onde, so_ela: bool) {
        let Some(p) = &onde.aqui else {
            if let Destino::Arquivo(a) = &self.destino {
                let p = acima(a).to_vec();
                if !p.is_empty() && !self.p.tem(b'l') {
                    self.criar(&p);
                }
            }
            return;
        };
        // Observado: com `/u` nenhuma pasta nasce, e a que já existia fica como estava.
        if self.p.tem(b'u') {
            return;
        }
        // As pastas da origem que faltam no destino nascem como as de lá.
        let degraus =
            onde.dentro.iter().filter(|&&c| c == 92).count() + usize::from(!onde.dentro.is_empty());
        let (mut de, mut para) = (onde.de, &p[..]);
        let mut faltam = Vec::new();
        for _ in 0..=degraus {
            if pasta(para) {
                break;
            }
            faltam.push((de, para));
            let sobe = de.iter().rposition(|&c| c == 92).unwrap_or(0);
            (de, para) = (&de[..sobe.max(onde.raiz.len())], acima(para));
        }
        for &(de, para) in faltam.iter().rev() {
            if !(if so_ela {
                criar_uma(para)
            } else {
                self.criar(para)
            }) {
                if so_ela {
                    return;
                }
                self.sem_pasta(para)
            }
            if so_ela {
                self.criada = Some(para.to_vec())
            }
            self.vestir(de, para)
        }
        if faltam.is_empty() && onde.marcada {
            self.vestir(onde.de, p)
        }
    }

    /// Observado: basta ver um arquivo para as pastas que já existiam, até a primeira, levarem
    /// os atributos das de origem.
    fn vestir_as_que_ha(&self, onde: &Onde) {
        let Some(para) = &onde.aqui else { return };
        let (mut de, mut para) = (onde.de, &para[..]);
        loop {
            let primeira = de.len() <= onde.raiz.len();
            if pasta(para) && (!primeira || self.inteira) {
                self.vestir(de, para)
            }
            if primeira {
                return;
            }
            let sobe = de.iter().rposition(|&c| c == 92).unwrap_or(0);
            (de, para) = (&de[..sobe.max(onde.raiz.len())], acima(para))
        }
    }

    /// Dá à pasta os atributos da outra.
    fn vestir(&self, de: &[u16], para: &[u16]) {
        let extra = if self.p.tem(b'k') { 0 } else { ARQUIVAR };
        if let Some(a) = atributos(de) {
            marcar(para, (a | extra) & !(PASTA | DESVIO))
        }
    }

    /// Copia uma pasta. `dentro` é o caminho dela a partir da origem. Devolve se viu algum
    /// arquivo e se copiou algum.
    fn numa_pasta(
        &mut self,
        raiz: &[u16],
        de: &[u16],
        modelo: &[u16],
        dentro: &[u16],
        marcada: bool,
    ) -> (bool, bool) {
        let so_mostra = self.p.tem(b'l');
        let so_pastas = self.p.tem(b't');
        let (mut achados, mut pastas) = (Vec::new(), Vec::new());
        listar(&junta(de, modelo), |a| {
            self.combinou |= dentro.is_empty();
            if a.atributos & PASTA == 0 {
                achados.push(a.clone())
            }
        });
        let mut viu = !achados.is_empty();
        if self.desce() {
            listar(&junta(de, &[42]), |a| {
                if a.atributos & PASTA == 0 {
                    // Observado: com `/t` a pasta aparece mesmo que nenhum arquivo combine.
                    viu |= so_pastas
                } else if !a.so_pontos() {
                    pastas.push((self.nome(a).to_vec(), a.atributos))
                }
            })
        }
        let aqui = match &self.destino {
            Destino::Arquivo(_) => None,
            Destino::Pasta(p) | Destino::Modelo(p, _) => Some(junta(p, dentro)),
        };
        let aqui = aqui.map(|mut p| {
            while p.len() > 3 && p.last() == Some(&92) {
                p.pop();
            }
            p
        });
        let quieto = so_mostra || self.p.tem(b'u');
        let onde = Onde {
            raiz,
            de,
            dentro,
            existia: aqui.as_ref().is_none_or(|p| pasta(p)),
            aqui: aqui.filter(|_| !so_mostra),
            marcada,
        };
        if viu && !quieto {
            self.vestir_as_que_ha(&onde)
        }
        // Observado: uma pasta toma o lugar do arquivo de mesmo nome.
        if let Some(p) = onde
            .aqui
            .as_ref()
            .filter(|p| viu && !quieto && e_arquivo(p))
        {
            // SAFETY: o nome termina em zero.
            if !marcada || unsafe { DeleteFileW(com_zero(p).as_ptr()) } == 0 {
                self.sem_pasta(p)
            }
        }
        let mut abriu = false;
        if self.p.tem(b'e') {
            self.abrir(&onde, dentro.is_empty());
        }
        if so_pastas && viu {
            abriu = true;
            self.abrir(&onde, false)
        }
        let mut algum = false;
        for a in &achados {
            algum |= self.um(a, &onde, &mut abriu)
        }
        for (nome, atributos) in pastas {
            if atributos & 6 != 0 && !self.p.tem(b'h') {
                continue;
            }
            let caminho = junta(de, &nome);
            if !self.fora(&junta(&caminho, &[92])) {
                let r = self.numa_pasta(raiz, &caminho, modelo, &junta(dentro, &nome), true);
                (viu, algum) = (viu | r.0, algum | r.1);
                abriu |= r.0
            }
        }
        // Observado: um nome que só combina numa subpasta conta se foi copiado.
        self.combinou |= algum;
        if quieto || so_pastas || algum || self.p.tem(b'e') {
            return (viu, algum);
        }
        let Some(p) = onde.aqui else {
            return (viu, algum);
        };
        // Observado: a pasta em que nada entrou sai, mesmo se já existia vazia.
        if viu && (marcada || !onde.existia) {
            apagar_pasta(&p)
        }
        // Observado: numa em que nada se tentou, saem também as que criamos acima dela.
        if !abriu {
            if let Some(c) = &self.criada {
                let mut p = &p[..];
                while p.len() >= c.len() && p.starts_with(c) {
                    apagar_pasta(p);
                    p = acima(p)
                }
            }
        }
        (viu, algum)
    }

    /// Entra nas subpastas?
    fn desce(&self) -> bool {
        self.p.tem(b's') || self.p.tem(b'e') || self.p.tem(b't')
    }
}

fn principal() {
    let pagina = pagina_da_saida();
    let tela = Escrita {
        s: Saida::padrao(),
        pagina,
    };
    let avisos = Escrita {
        s: Saida::erro(),
        pagina,
    };
    let mut c = Copia {
        p: Pedido::default(),
        tela,
        avisos,
        teclas: Teclas::padrao(),
        fora: Vec::new(),
        destino: Destino::Pasta(Vec::new()),
        feitos: 0,
        todos: false,
        combinou: false,
        criada: None,
        inteira: false,
    };
    let Some(partes) = crus(resto_da_linha()) else {
        c.queixa(fala("Falta fechar as aspas", "Missing closing quote"), &[]);
        sair(4)
    };
    c.p = match entender(&partes) {
        Ok(p) => p,
        Err(o) => {
            c.queixa(fala("Opção desconhecida - ", "Unknown option - "), &o);
            sair(4)
        }
    };
    let quantos = fala(
        "É preciso uma origem e no máximo um destino",
        "One source and at most one target are needed",
    );
    let vago = |n: &Vec<u16>| n.iter().all(|&c| c == 32);
    if c.p.nomes.get(2).is_some_and(vago) {
        c.parar(quantos, &[])
    }
    if c.p.nomes.len() > 2 {
        c.queixa(quantos, &[]);
        sair(4)
    }
    if c.p.tem(b'?') {
        ajudar_na(pagina, fala(AJUDA_PT, AJUDA_EN));
        sair(0)
    }
    if c.p.nomes.is_empty() {
        c.parar(quantos, &[])
    }
    let origem = c.p.nomes[0].clone();
    let mut destino = c.p.nomes.get(1).cloned().unwrap_or(alloc::vec![46]);
    // Observado: um `:` no último trecho encerra o nome.
    let corte = depois_da_pasta(&destino);
    if let Some(n) = destino[corte..].iter().position(|&c| c == DOIS_PONTOS) {
        if corte + n > 1 {
            destino.truncate(corte + n)
        }
    }
    let unidade = completo(&destino);
    let sem_unidade = unidade.get(1) == Some(&DOIS_PONTOS) && atributos(&unidade[..3]).is_none();
    let nome: Vec<u16> = "COPYCMD".encode_utf16().collect();
    let sempre = crus(&variavel(&nome).unwrap_or_default())
        .is_some_and(|v| v.iter().any(|o| igual(o, "/y")));
    c.todos = c.p.troca.unwrap_or(sempre);
    for n in [&origem, &destino] {
        if vago(n) || aparelho(n) || sem_unidade {
            c.parar(fala("Lugar inválido", "Invalid place"), &[])
        }
    }
    let listas = c.p.listas.take().unwrap_or_default();
    for lista in listas.split(|&c| c == 43).filter(|l| !l.is_empty()) {
        let Some(b) = conteudo(lista) else {
            c.parar(fala("Não consigo ler: ", "Cannot read: "), lista)
        };
        let t = maiusculas(&decodificar(pagina_do_terminal(false), &b));
        c.fora.extend(
            t.split(|&c| c == 10 || c == 13)
                .filter(|l| !l.is_empty())
                .map(<[u16]>::to_vec),
        )
    }
    // A origem: a pasta e o modelo dos nomes.
    let e_pasta = !tem_coringa(&origem) && pasta(&origem) && origem.last() != Some(&92);
    let corte = depois_da_pasta(&origem);
    let (mut de, modelo) = if e_pasta {
        (origem.clone(), alloc::vec![42])
    } else {
        (origem[..corte].to_vec(), origem[corte..].to_vec())
    };
    let modelo = if modelo.is_empty() {
        alloc::vec![42]
    } else {
        modelo
    };
    // Observado: as barras do fim aparecem como uma, e a unidade, em maiúscula.
    while de.len() > 2 && de.ends_with(&[92, 92]) {
        de.pop();
    }
    if de.get(1) == Some(&DOIS_PONTOS) {
        de[0] = maiusculas(&de[..1])[0]
    }
    if de.is_empty() {
        // Observado: sem pasta, o nome aparece com a unidade.
        de = completo(&[46])[..2].to_vec();
        debug_assert_eq!(de[1], DOIS_PONTOS)
    }
    let achou = if tem_coringa(&modelo) {
        pasta(&junta(&de, &[46]))
    } else {
        let mut algum = false;
        listar(&junta(&de, &modelo), |_| algum = true);
        algum
    };
    if !achou {
        c.parar(
            fala("Arquivo não encontrado - ", "File not found - "),
            &modelo,
        )
    }

    // O destino: uma pasta, um modelo ou um arquivo.
    let muitos = e_pasta || tem_coringa(&modelo);
    let corte = depois_da_pasta(&destino);
    let onde = completo(if corte == 0 { &[46] } else { &destino[..corte] });
    if c.desce() {
        let raiz = com_barra(maiusculas(&completo(&junta(&de, &[46]))));
        let raiz = raiz.strip_suffix(&[46, 92]).unwrap_or(&raiz);
        let p = if tem_coringa(&destino[corte..]) {
            onde.clone()
        } else {
            completo(&destino)
        };
        if com_barra(maiusculas(&p)).starts_with(raiz) {
            c.parar(
                fala(
                    "O destino fica dentro da origem",
                    "The target is inside the source",
                ),
                &[],
            )
        }
    }
    if c.p.tem(b'w') {
        c.tela.texto(fala(
            "Aperte uma tecla para começar",
            "Press a key to start",
        ));
        c.tela.s.gravar();
        if c.teclas.esperar(&mut c.tela).is_none() {
            sair(2)
        }
    }
    c.destino = if tem_coringa(&destino[corte..]) {
        Destino::Modelo(onde, destino[corte..].to_vec())
    } else if pasta(&destino) && destino.last() != Some(&BARRA) || destino.last() == Some(&92) {
        Destino::Pasta(completo(&destino))
    } else if atributos(&destino).is_some() && !pasta(&destino) {
        Destino::Arquivo(completo(&destino))
    } else {
        let em_pasta = match (c.p.pasta, muitos) {
            (Some(true), true) => true,
            (Some(false), false) => false,
            _ => {
                let mut t = if c.p.tem(b'f') {
                    completo(&destino)
                } else {
                    destino.clone()
                };
                t.extend(
                    fala(
                        " não existe. É um arquivo ou uma pasta\r\n(F = arquivo, D = pasta)? ",
                        " does not exist. Is it a file or a folder\r\n(F = file, D = folder)? ",
                    )
                    .encode_utf16(),
                );
                match c.perguntar(&t, b"fd") {
                    None => sair(2),
                    r => r == Some(b'd'),
                }
            }
        };
        if em_pasta {
            Destino::Pasta(completo(&destino))
        } else {
            Destino::Arquivo(completo(&destino))
        }
    };
    let (Destino::Pasta(p) | Destino::Modelo(p, _) | Destino::Arquivo(p)) = &c.destino;
    let p = p.strip_suffix(&[92]).unwrap_or(p);
    if !c.p.tem(b'l') && sem_caminho(p) {
        c.parar(
            fala("Esse caminho não serve", "That path cannot be used"),
            &[],
        )
    }
    // Mudar o dono pede um privilégio que ainda não temos.
    if c.p.tem(b'o') || c.p.tem(b'x') {
        // Observado: a pasta de cima do destino já foi criada.
        let p = acima(p).to_vec();
        if !p.is_empty() && !c.p.tem(b'l') {
            c.criar(&p);
        }
        c.parar(motivo(5), &[])
    }
    c.inteira = e_pasta;
    c.numa_pasta(&de, &de, &modelo, &[], e_pasta);
    c.contar();
    if !c.combinou && !c.p.tem(b'e') && !c.p.tem(b'l') {
        c.queixa(
            fala("Arquivo não encontrado - ", "File not found - "),
            &modelo,
        )
    }
    c.tela.s.gravar();
    sair(0)
}

#[no_mangle]
extern "C" fn entrada() -> ! {
    principal();
    sair(0)
}
