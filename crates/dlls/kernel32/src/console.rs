//! Funções do console. Requisitos em `specs/A04/SPEC.md`.
//!
//! O console é um modelo em memória (`tela.rs`); depois de cada chamada, `vidro.rs` manda ao
//! terminal só o que mudou. O teclado só é lido quando o programa pede.

use crate::canais::{Coisa, HANDLE_INVALIDO};
use crate::objetos::{Estado, Objeto};
use crate::teclado::{ler_terminal, texto_de, Editor, Evento, Historia, TECLA};
use crate::tela::{largura, Tela, Tinta, DIREITA, PROCESSAR};
use crate::vidro::Vidro;
use crate::*;
use basculante_plataforma::terminal::{self, Terminal};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, Once, OnceLock};
use std::time::Duration;

/// Bits do modo de entrada.
const POR_LINHA: u32 = 2;
const ECO: u32 = 4;
const ENTRADA_EM_SEQUENCIAS: u32 = 0x200;

/// O que um handle de console representa e permite.
#[derive(Clone)]
pub struct Ponta {
    /// `None` é a entrada; senão, qual tela.
    pub tela: Option<Arc<u32>>,
    pub ler: bool,
    pub gravar: bool,
}

impl Ponta {
    pub fn entrada(&self) -> bool {
        self.tela.is_none()
    }
}

struct Console {
    terminal: Terminal,
    vidro: Vidro,
    /// A primeira é a que já existia; as outras duram enquanto houver handle.
    telas: Vec<(Arc<u32>, Tela)>,
    ativa: u32,
    criadas: u32,
    modo: u32,
    paginas: [u32; 2],
    fila: VecDeque<Evento>,
    /// Bytes do terminal que ainda não formam uma tecla.
    resto: Vec<u8>,
    /// Texto já lido que não coube no pedido anterior.
    sobra: Vec<u16>,
    sobra_em_bytes: Vec<u8>,
    /// Começo de um caractere UTF-8 gravado em partes.
    metade: Vec<u8>,
    historia: Historia,
    titulo: Vec<u16>,
    entrada_preparada: bool,
    teve_filho: bool,
}

static CONSOLE: Mutex<Option<Console>> = Mutex::new(None);
/// O programa abriu mão do console.
static SOLTO: AtomicBool = AtomicBool::new(false);
/// Quantas vezes Ctrl+C interrompeu quem lia.
static INTERROMPIDAS: AtomicU32 = AtomicU32::new(0);

fn travar() -> MutexGuard<'static, Option<Console>> {
    CONSOLE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Aceso enquanto houver eventos na fila.
fn com_eventos() -> &'static Arc<Objeto> {
    static O: OnceLock<Arc<Objeto>> = OnceLock::new();
    O.get_or_init(|| {
        let e = Estado::Evento {
            manual: true,
            aceso: false,
        };
        Objeto::novo(e, None)
    })
}

/// Executa `f` com o console aberto e depois mostra o que mudou.
fn com<T>(f: impl FnOnce(&mut Console) -> Result<T, u32>) -> Result<T, u32> {
    if SOLTO.load(SeqCst) {
        return Err(ERRO_HANDLE_INVALIDO);
    }
    let mut g = travar();
    if g.is_none() {
        *g = Some(Console::novo().ok_or(ERRO_HANDLE_INVALIDO)?);
    }
    let c = g.as_mut().ok_or(ERRO_HANDLE_INVALIDO)?;
    c.atualizar();
    let r = f(c);
    c.mostrar();
    r
}

/// Confere o acesso e o tipo do handle, nesta ordem.
fn ponta(handle: usize, entrada: bool, gravar: bool) -> Result<Ponta, u32> {
    let p = canais::console(handle)?;
    if SOLTO.load(SeqCst) {
        Err(ERRO_HANDLE_INVALIDO)
    } else if !(if gravar { p.gravar } else { p.ler }) {
        Err(ERRO_NEGADO)
    } else if p.entrada() != entrada {
        Err(ERRO_HANDLE_INVALIDO)
    } else {
        Ok(p)
    }
}

fn na_tela<T>(
    handle: usize,
    gravar: bool,
    f: impl FnOnce(&mut Tela) -> Result<T, u32>,
) -> Result<T, u32> {
    let p = ponta(handle, false, gravar)?;
    com(|c| f(c.tela(p.tela.as_deref().copied())))
}

fn na_entrada<T>(
    handle: usize,
    gravar: bool,
    f: impl FnOnce(&mut Console) -> Result<T, u32>,
) -> Result<T, u32> {
    ponta(handle, true, gravar)?;
    com(|c| {
        c.puxar();
        f(c)
    })
}

/// Existe um terminal para ser o console?
pub fn existe() -> bool {
    // Fica aberto: alguns terminais fecham quando ninguém mais os usa, mesmo por um instante.
    static ABERTO: OnceLock<Option<Terminal>> = OnceLock::new();
    !SOLTO.load(SeqCst) && ABERTO.get_or_init(Terminal::abrir).is_some()
}

/// Ponta do console para um canal padrão ligado ao terminal.
pub fn padrao(entrada: bool) -> Ponta {
    vigiar();
    let tela = (!entrada).then(ativa);
    Ponta {
        tela,
        ler: true,
        gravar: true,
    }
}

fn ativa() -> Arc<u32> {
    let g = travar();
    let ativa = g.as_ref().and_then(|c| {
        let t = c.telas.iter().find(|(i, _)| **i == c.ativa)?;
        Some(t.0.clone())
    });
    ativa.unwrap_or_else(primeira)
}

/// Abre `CONIN$`, `CONOUT$` ou `CON`, se for um deles.
pub fn abrir(nome: &str, acesso: u32, modo: u32) -> Option<Result<Ponta, u32>> {
    let nome = nome
        .strip_prefix("\\\\.\\")
        .unwrap_or(nome)
        .trim_end_matches([' ', ':']);
    let e = |n: &str| nome.eq_ignore_ascii_case(n);
    let ler = acesso & 0x9000_0000 != 0;
    let gravar = acesso & 0x5000_0000 != 0;
    let entrada = match (e("CON"), ler, gravar) {
        (true, true, false) => true,
        (true, false, true) => false,
        (true, ..) => return Some(Err(ERRO_PARAMETRO_INVALIDO)),
        _ if e("CONIN$") => true,
        _ if e("CONOUT$") => false,
        _ => return None,
    };
    Some(match modo {
        _ if !existe() => Err(ERRO_HANDLE_INVALIDO),
        1..=4 => Ok(Ponta {
            ler,
            gravar,
            ..padrao(entrada)
        }),
        5 => Err(ERRO_FUNCAO_INVALIDA),
        _ => Err(ERRO_PARAMETRO_INVALIDO),
    })
}

/// Terminal para o filho que herda um handle de console.
pub fn arquivo() -> Option<basculante_plataforma::arquivos::Arquivo> {
    Terminal::abrir()?.arquivo().ok()
}

/// Um filho vai usar o mesmo terminal.
pub fn abriu_filho() {
    if let Some(c) = travar().as_mut() {
        c.teve_filho = true;
    }
}

/// Fim do processo: não deixa cor nem cursor escondido no terminal.
pub fn encerrar() {
    if let Ok(mut g) = CONSOLE.try_lock() {
        if let Some(c) = &mut *g {
            let fim = c.vidro.encerrar();
            c.terminal.gravar(fim.as_bytes());
        }
    }
}

impl Console {
    fn novo() -> Option<Self> {
        let terminal = Terminal::abrir()?;
        let (l, a) = terminal.tamanho();
        let mut tela = Tela::nova(l, a);
        tela.guardar_saida = true;
        // Nada mudou ainda: o que já está no terminal fica como está.
        tela.linhas.iter_mut().for_each(|l| l.suja = None);
        let mut c = Self {
            vidro: Vidro::novo((l, a)),
            terminal,
            telas: vec![(primeira(), tela)],
            ativa: 0,
            criadas: 0,
            modo: 0x1f7,
            paginas: [65001; 2],
            fila: VecDeque::new(),
            resto: Vec::new(),
            sobra: Vec::new(),
            sobra_em_bytes: Vec::new(),
            metade: Vec::new(),
            historia: Historia::default(),
            titulo: criacao::titulo(),
            entrada_preparada: false,
            teve_filho: false,
        };
        c.achar_cursor();
        Some(c)
    }

    /// Pergunta ao terminal onde está o cursor. O que já foi digitado não se perde.
    fn achar_cursor(&mut self) {
        if !self.terminal.na_frente() {
            return;
        }
        self.terminal.cru(self.modo & PROCESSAR != 0);
        self.terminal.gravar(b"\x1b[6n");
        let mut lugar = None;
        for _ in 0..20 {
            self.resto.extend(self.terminal.ler(10));
            if let Some((de, ate, y, x)) = resposta_do_cursor(&self.resto) {
                self.resto.drain(de..ate);
                lugar = Some((x, y));
                break;
            }
        }
        if !self.entrada_preparada {
            terminal::restaurar();
        }
        let t = self.tela(None);
        if let Some((x, y)) = lugar {
            let y = t.topo + y.clamp(1, t.janela.1) - 1;
            t.ir_para(x.clamp(1, t.largura) - 1, y);
        }
    }

    /// Acompanha o que mudou fora do programa: tamanho da janela, filhos e telas fechadas.
    fn atualizar(&mut self) {
        let agora = self.terminal.tamanho();
        if agora != self.vidro.tamanho() {
            self.vidro.redimensionar(agora);
            self.mudar_janela(agora, 1);
        }
        if self.teve_filho && criacao::filhos_vivos().is_empty() {
            self.teve_filho = false;
            self.vidro.esquecer();
            self.entrada_preparada = false;
            self.achar_cursor();
        }
        self.telas
            .retain(|(i, _)| **i == 0 || Arc::strong_count(i) > 1);
        if !self.telas.iter().any(|(i, _)| **i == self.ativa) {
            self.ativar(0);
        }
    }

    fn mudar_janela(&mut self, (l, a): (usize, usize), vezes: usize) {
        let t = self.tela(None);
        if t.janela != (l, a) {
            t.redimensionar(l, a);
            self.por_na_fila(&vec![Evento::janela(l, a); vezes]);
        }
    }

    fn ativar(&mut self, qual: u32) {
        self.ativa = qual;
        self.tela(None).sujar_tudo();
    }

    /// A tela pedida ou, sem número, a ativa.
    fn tela(&mut self, qual: Option<u32>) -> &mut Tela {
        let qual = qual.unwrap_or(self.ativa);
        let i = self.telas.iter().position(|(i, _)| **i == qual);
        &mut self.telas[i.unwrap_or(0)].1
    }

    fn mostrar(&mut self) {
        for (i, t) in &mut self.telas {
            if **i != self.ativa {
                t.sairam.clear();
                t.mudou_para = None;
                if let Some(((l, a), _)) = t.novo_tamanho.take() {
                    t.redimensionar(l, a);
                }
            }
        }
        let t = self.tela(None);
        let respostas = std::mem::take(&mut t.respostas);
        let titulo = t.titulo.take();
        let tamanho = t.novo_tamanho.take();
        let mudou = t.mudou_para.take();
        if !respostas.is_empty() {
            let teclas = respostas.iter().map(|c| Evento::tecla(true, 0, 0, *c, 0));
            self.por_na_fila(&teclas.collect::<Vec<_>>());
        }
        if let Some((l, a)) = mudou {
            self.por_na_fila(&[Evento::janela(l, a)]);
        }
        if let Some(titulo) = titulo {
            self.vidro.titulo(&titulo);
            self.titulo = titulo;
        }
        if let Some((t, vezes)) = tamanho {
            self.vidro.pedir_tamanho(t);
            self.mudar_janela(t, vezes);
        }
        let ativa = self.ativa;
        let i = self
            .telas
            .iter()
            .position(|(i, _)| **i == ativa)
            .unwrap_or(0);
        // A primeira tela é sempre a principal; ela mesma pode estar com a alternativa aberta.
        let (linhas, alternativa) = self.telas[0].1.principais();
        self.vidro.trocar(ativa != 0 || alternativa, linhas);
        let desenho = self.vidro.pintar(&mut self.telas[i].1);
        if !desenho.is_empty() {
            self.terminal.gravar(desenho.as_bytes());
        }
        objetos::acender(com_eventos(), !self.fila.is_empty());
    }

    fn por_na_fila(&mut self, eventos: &[Evento]) {
        self.fila.extend(eventos);
    }

    /// Traz para a fila o que já foi digitado.
    fn puxar(&mut self) {
        if !self.terminal.na_frente() {
            return;
        }
        if !self.entrada_preparada {
            self.terminal.cru(self.modo & PROCESSAR != 0);
            self.entrada_preparada = true;
        }
        self.resto.extend(self.terminal.ler(0));
        if !self.resto.is_empty() {
            let aplicacao = self.tela(None).setas_de_aplicacao;
            let mut novos = Vec::new();
            let sequencias = self.modo & ENTRADA_EM_SEQUENCIAS != 0;
            ler_terminal(&mut self.resto, sequencias, aplicacao, &mut novos);
            self.por_na_fila(&novos);
        }
    }
}

fn primeira() -> Arc<u32> {
    static ZERO: OnceLock<Arc<u32>> = OnceLock::new();
    ZERO.get_or_init(|| Arc::new(0)).clone()
}

/// Começo, fim, linha e coluna da resposta `ESC [ linha ; coluna R`.
fn resposta_do_cursor(b: &[u8]) -> Option<(usize, usize, usize, usize)> {
    (0..b.len()).find_map(|de| {
        let dentro = b[de..].strip_prefix(b"\x1b[")?;
        let fim = dentro
            .iter()
            .position(|c| !matches!(c, b'0'..=b'9' | b';'))?;
        let (y, x) = std::str::from_utf8(&dentro[..fim]).ok()?.split_once(';')?;
        let lugar = (y.parse().ok()?, x.parse().ok()?);
        (dentro[fim] == b'R').then_some((de, de + 3 + fim, lugar.0, lugar.1))
    })
}

// ---- Páginas de código ----

const DO_437: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}";
const DO_850: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜø£Ø×ƒáíóúñÑªº¿®¬½¼¡«»░▒▓│┤ÁÂÀ©╣║╗╝¢¥┐└┴┬├─┼ãÃ╚╔╩╦╠═╬¤ðÐÊËÈıÍÎÏ┘┌█▄¦Ì▀ÓßÔÒõÕµþÞÚÛÙýÝ¯´\u{ad}±‗¾¶§÷¸°¨·¹³²■\u{a0}";
/// Só de 0x80 a 0x9f: o resto é igual ao Unicode.
const DO_1252: &str = "€\u{81}‚ƒ„…†‡ˆ‰Š‹Œ\u{8d}Ž\u{8f}\u{90}‘’“”•–—˜™š›œ\u{9d}žŸ";

fn letra_da_pagina(pagina: u32, b: u8) -> Option<char> {
    let i = usize::from(b).checked_sub(128);
    match (pagina, i) {
        (_, None) => Some(b.into()),
        (437, Some(i)) => DO_437.chars().nth(i),
        (850, Some(i)) => DO_850.chars().nth(i),
        (1252, Some(i @ 0..=31)) => DO_1252.chars().nth(i),
        (1252 | 28591, _) => Some(b.into()),
        _ => None,
    }
}

/// `metade` guarda o começo de um caractere que continua na próxima gravação.
fn de_bytes(pagina: u32, bytes: &[u8], metade: &mut Vec<u8>) -> Vec<u16> {
    if pagina != 65001 {
        metade.clear();
        let letra = |b: &u8| letra_da_pagina(pagina, *b).unwrap_or('?') as u16;
        return bytes.iter().map(letra).collect();
    }
    let mut tudo = std::mem::take(metade);
    tudo.extend(bytes);
    let n = texto::comeco_no_fim(&tudo);
    *metade = tudo.split_off(tudo.len() - n);
    texto::ler_utf8(&tudo).0.encode_utf16().collect()
}

fn para_bytes(pagina: u32, texto: &[u16]) -> Vec<u8> {
    if pagina == 65001 {
        return String::from_utf16_lossy(texto).into_bytes();
    }
    let byte = |c: char| {
        let achado = (0..=255).find(|b| letra_da_pagina(pagina, *b) == Some(c));
        achado.unwrap_or(b'?')
    };
    char::decode_utf16(texto.iter().copied())
        .map(|c| byte(c.unwrap_or('?')))
        .collect()
}

/// Páginas que o Windows traz instaladas e o console aceita.
#[rustfmt::skip]
const PAGINAS: &[u32] = &[
    37, 437, 500, 708, 720, 737, 775, 850, 852, 855, 857, 858, 860, 861, 862, 863, 864, 865, 866,
    869, 874, 875, 932, 936, 949, 950, 1026, 1047, 1140, 1141, 1142, 1143, 1144, 1145, 1146, 1147,
    1148, 1149, 1250, 1251, 1252, 1253, 1254, 1255, 1256, 1257, 1258, 1361, 10000, 10001, 10002,
    10003, 10004, 10005, 10006, 10007, 10008, 10010, 10017, 10021, 10029, 10079, 10081, 10082,
    20127, 20866, 21866, 28591, 28592, 28593, 28594, 28595, 28596, 28597, 28598, 28599, 28603,
    28605, 65000, 65001,
];

fn pagina(qual: usize) -> u32 {
    com(|c| Ok(c.paginas[qual])).unwrap_or_else(|e| falhar(e, 0))
}

fn trocar_pagina(qual: usize, nova: u32) -> i32 {
    verdade(com(|c| {
        if !PAGINAS.contains(&nova) {
            return Err(ERRO_PARAMETRO_INVALIDO);
        }
        c.paginas[qual] = nova;
        Ok(())
    }))
}

pub extern "win64" fn get_console_cp() -> u32 {
    pagina(0)
}

pub extern "win64" fn get_console_output_cp() -> u32 {
    pagina(1)
}

pub extern "win64" fn set_console_cp(nova: u32) -> i32 {
    trocar_pagina(0, nova)
}

pub extern "win64" fn set_console_output_cp(nova: u32) -> i32 {
    trocar_pagina(1, nova)
}

// ---- Modos, tamanho, cursor e cores ----

/// Grava em `onde`, se não for nulo.
///
/// # Safety
/// `onde` precisa ser nulo ou gravável.
unsafe fn anotar<T>(onde: *mut T, valor: T) {
    if !onde.is_null() {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { onde.write_unaligned(valor) };
    }
}

/// # Safety
/// `modo` precisa ser gravável.
pub unsafe extern "win64" fn get_console_mode(handle: usize, modo: *mut u32) -> i32 {
    let r = canais::console(handle).and_then(|p| match p.entrada() {
        true => ponta(handle, true, false).and_then(|_| com(|c| Ok(c.modo))),
        false => na_tela(handle, false, |t| Ok(t.modo)),
    });
    // SAFETY: garantido por quem chama. Como no Windows, nulo derruba o programa.
    verdade(r.map(|m| unsafe { modo.write_unaligned(m) }))
}

pub extern "win64" fn set_console_mode(handle: usize, modo: u32) -> i32 {
    const TODOS_DA_SAIDA: u32 = 0x1f;
    const TODOS_DA_ENTRADA: u32 = 0x3ff;
    const ESTENDIDOS: u32 = 0x80;
    const PEDEM_ESTENDIDOS: u32 = 0x160;
    verdade(canais::console(handle).and_then(|p| {
        if !p.entrada() {
            return na_tela(handle, true, |t| {
                if modo & !TODOS_DA_SAIDA != 0 {
                    return Err(ERRO_PARAMETRO_INVALIDO);
                }
                t.modo = modo;
                Ok(())
            });
        }
        ponta(handle, true, true)?;
        com(|c| {
            let mais = if modo & PEDEM_ESTENDIDOS != 0 {
                ESTENDIDOS
            } else {
                0
            };
            if (c.modo ^ modo) & PROCESSAR != 0 {
                // Quem trata Ctrl+C mudou.
                c.puxar();
                c.entrada_preparada = false;
            }
            // Observado: o modo recusado fica valendo mesmo assim.
            c.modo = modo | mais;
            c.puxar();
            if modo & !TODOS_DA_ENTRADA != 0 || modo & (ECO | POR_LINHA) == ECO {
                return Err(ERRO_PARAMETRO_INVALIDO);
            }
            Ok(())
        })
    }))
}

/// `COORD`: coluna nos 16 bits de baixo.
type Lugar = u32;

fn separar(l: Lugar) -> (i32, i32) {
    (i32::from(l as i16), i32::from((l >> 16) as i16))
}

/// # Safety
/// `info` precisa ser gravável.
pub unsafe extern "win64" fn get_screen_buffer_info(handle: usize, info: *mut [u16; 11]) -> i32 {
    let r = na_tela(handle, false, |t| {
        let (l, a) = (t.largura as u16, t.altura() as u16);
        let (jl, ja) = (t.janela.0 as u16, t.janela.1 as u16);
        let topo = t.topo as u16;
        let cor = t.tinta.atributos();
        Ok([
            l,
            a,
            t.x as u16,
            t.y as u16,
            cor,
            0,
            topo,
            jl - 1,
            topo + ja - 1,
            l,
            a,
        ])
    });
    // SAFETY: garantido por quem chama.
    verdade(r.map(|i| unsafe { info.write_unaligned(i) }))
}

pub extern "win64" fn set_screen_buffer_size(handle: usize, tamanho: Lugar) -> i32 {
    verdade(na_tela(handle, true, |t| {
        let (l, a) = separar(tamanho);
        if l < t.janela.0 as i32 || a < t.janela.1 as i32 {
            return Err(ERRO_PARAMETRO_INVALIDO);
        }
        t.cortar(l as usize, a as usize);
        Ok(())
    }))
}

/// Como num terminal de verdade, a memória da tela muda junto com a janela.
///
/// # Safety
/// `janela` precisa ser legível.
pub unsafe extern "win64" fn set_window_info(
    handle: usize,
    absoluta: i32,
    janela: *const [i16; 4],
) -> i32 {
    // SAFETY: garantido por quem chama.
    let j = unsafe { janela.read_unaligned() }.map(i32::from);
    let r = na_tela(handle, true, |t| {
        let (l, a) = (t.janela.0 as i32, t.janela.1 as i32);
        let base = if absoluta == 0 {
            [0, 0, l - 1, a - 1]
        } else {
            [0; 4]
        };
        let (l, a) = (
            j[2] + base[2] - j[0] - base[0] + 1,
            j[3] + base[3] - j[1] - base[1] + 1,
        );
        if l < 1 || a < 1 {
            return Err(ERRO_PARAMETRO_INVALIDO);
        }
        let novo = (l as usize, a as usize);
        if novo != t.janela {
            t.novo_tamanho = Some((novo, 1));
        }
        Ok(())
    });
    verdade(r)
}

pub extern "win64" fn get_largest_window_size(handle: usize) -> Lugar {
    match na_tela(handle, false, |t| {
        Ok(t.janela.0 as u32 | (t.janela.1 as u32) << 16)
    }) {
        Ok(t) => t,
        Err(e) => falhar(e, 0),
    }
}

pub extern "win64" fn set_cursor_position(handle: usize, lugar: Lugar) -> i32 {
    verdade(na_tela(handle, true, |t| {
        let (x, y) = dentro(t, lugar).ok_or(ERRO_PARAMETRO_INVALIDO)?;
        t.ir_para(x, y);
        Ok(())
    }))
}

pub extern "win64" fn set_text_attribute(handle: usize, cor: u16) -> i32 {
    verdade(na_tela(handle, true, |t| {
        if cor & 0x2000 != 0 {
            return Err(ERRO_PARAMETRO_INVALIDO);
        }
        t.tinta = Tinta::antiga(cor);
        Ok(())
    }))
}

/// # Safety
/// `cursor` precisa ser gravável.
pub unsafe extern "win64" fn get_cursor_info(handle: usize, cursor: *mut [u32; 2]) -> i32 {
    let r = na_tela(handle, false, |t| {
        Ok([t.tamanho_do_cursor, t.visivel.into()])
    });
    // SAFETY: garantido por quem chama.
    verdade(r.map(|c| unsafe { cursor.write_unaligned(c) }))
}

/// # Safety
/// `cursor` precisa ser legível.
pub unsafe extern "win64" fn set_cursor_info(handle: usize, cursor: *const [u32; 2]) -> i32 {
    // SAFETY: garantido por quem chama.
    let [tamanho, visivel] = unsafe { cursor.read_unaligned() };
    verdade(na_tela(handle, true, |t| {
        if !(1..=100).contains(&tamanho) {
            return Err(ERRO_PARAMETRO_INVALIDO);
        }
        t.tamanho_do_cursor = tamanho;
        t.visivel = visivel != 0;
        Ok(())
    }))
}

// ---- Texto ----

/// Como `ponta`, mas o que não é console dá outro erro nas funções de texto.
fn ponta_de_texto(handle: usize, entrada: bool) -> Result<Ponta, u32> {
    if canais::console(handle).is_err() && !SOLTO.load(SeqCst) {
        return Err(ERRO_FUNCAO_INVALIDA);
    }
    ponta(handle, entrada, !entrada)
}

fn escrever(handle: usize, texto: impl FnOnce(&mut Console) -> Vec<u16>) -> Result<(), u32> {
    let p = ponta_de_texto(handle, false)?;
    com(|c| {
        let t = texto(c);
        c.tela(p.tela.as_deref().copied()).escrever(&t);
        Ok(())
    })
}

/// # Safety
/// `texto` precisa ter `n` itens; `feitos`, ser nulo ou gravável.
pub unsafe extern "win64" fn write_console_w(
    handle: usize,
    texto: *const u16,
    n: u32,
    feitos: *mut u32,
    _: usize,
) -> i32 {
    let r = (|| {
        if texto.is_null() && n > 0 {
            ponta_de_texto(handle, false)?;
            return Err(ERRO_ACESSO_A_MEMORIA);
        }
        // SAFETY: garantido por quem chama.
        let t = (0..n as usize).map(|i| unsafe { texto.add(i).read_unaligned() });
        escrever(handle, |_| t.collect())
    })();
    // SAFETY: garantido por quem chama.
    unsafe { anotar(feitos, if r.is_ok() { n } else { 0 }) };
    verdade(r)
}

/// # Safety
/// `texto` precisa ter `n` bytes; `feitos`, ser nulo ou gravável.
pub unsafe extern "win64" fn write_console_a(
    handle: usize,
    texto: *const u8,
    n: u32,
    feitos: *mut u32,
    _: usize,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let r = unsafe { gravar(handle, texto, n) };
    // SAFETY: garantido por quem chama.
    unsafe { anotar(feitos, if r.is_ok() { n } else { 0 }) };
    verdade(r)
}

/// `WriteFile` e `WriteConsoleA`.
///
/// # Safety
/// `texto` precisa ter `n` bytes.
pub unsafe fn gravar(handle: usize, texto: *const u8, n: u32) -> Result<(), u32> {
    if texto.is_null() && n > 0 {
        ponta_de_texto(handle, false)?;
        return Err(ERRO_ACESSO_A_MEMORIA);
    }
    escrever(handle, |c| {
        if n == 0 {
            return Vec::new();
        }
        // SAFETY: garantido por quem chama.
        let bytes = unsafe { std::slice::from_raw_parts(texto, n as usize) };
        de_bytes(c.paginas[1], bytes, &mut c.metade)
    })
}

/// Quem está lendo.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Leitura {
    Larga,
    Bytes,
    Arquivo,
}

/// Espera e devolve até `cabe` itens: caracteres ou bytes, conforme quem lê.
fn ler(handle: usize, cabe: usize, qual: Leitura) -> Result<(Vec<u16>, Vec<u8>), u32> {
    const ESPERA: Duration = Duration::from_millis(5);
    ponta_de_texto(handle, true)?;
    let antes = INTERROMPIDAS.load(SeqCst);
    let mut editor: Option<Editor> = None;
    loop {
        // Visto antes de ler as teclas, para não perder as que vieram antes do Ctrl+C.
        let interrompida = INTERROMPIDAS.load(SeqCst) != antes;
        let pronto = com(|c| {
            if editor.is_none() {
                if let Some(r) = c.entregar_sobra(cabe, qual) {
                    return Ok(Some(r));
                }
            }
            c.puxar();
            let texto = c.montar(&mut editor, cabe);
            Ok(texto.map(|t| c.repartir(t, cabe, qual)))
        })?;
        if let Some(r) = pronto {
            return Ok(r);
        }
        if interrompida {
            const INTERROMPIDO: u32 = 995;
            set_last_error(INTERROMPIDO);
            return Ok(Default::default());
        }
        std::thread::sleep(ESPERA);
    }
}

impl Console {
    fn entregar_sobra(&mut self, cabe: usize, qual: Leitura) -> Option<(Vec<u16>, Vec<u8>)> {
        let pagina = self.paginas[0];
        if qual == Leitura::Larga {
            if self.sobra.is_empty() && !self.sobra_em_bytes.is_empty() {
                let b = std::mem::take(&mut self.sobra_em_bytes);
                self.sobra = de_bytes(pagina, &b, &mut Vec::new());
            }
            let n = cabe.min(self.sobra.len());
            return (n > 0).then(|| (self.sobra.drain(..n).collect(), Vec::new()));
        }
        if self.sobra_em_bytes.is_empty() && !self.sobra.is_empty() {
            self.sobra_em_bytes = para_bytes(pagina, &std::mem::take(&mut self.sobra));
        }
        let n = cabe.min(self.sobra_em_bytes.len());
        (n > 0).then(|| (Vec::new(), self.sobra_em_bytes.drain(..n).collect()))
    }

    /// Texto pronto, se já houver: uma linha ou, sem edição de linha, o que foi digitado.
    fn montar(&mut self, editor: &mut Option<Editor>, cabe: usize) -> Option<Vec<u16>> {
        let sequencias = self.modo & ENTRADA_EM_SEQUENCIAS != 0;
        if self.modo & POR_LINHA == 0 {
            let aplicacao = self.tela(None).setas_de_aplicacao;
            let mut texto = Vec::new();
            while texto.len() < cabe {
                let Some(e) = self.fila.pop_front() else {
                    break;
                };
                texto.extend(texto_de(&e, sequencias, aplicacao));
            }
            return (!texto.is_empty()).then_some(texto);
        }
        let ativa = self.ativa;
        let i = self
            .telas
            .iter()
            .position(|(i, _)| **i == ativa)
            .unwrap_or(0);
        let tela = &mut self.telas[i].1;
        let ed = editor.get_or_insert_with(|| Editor::novo(self.modo, &self.historia, tela));
        while let Some(e) = self.fila.pop_front() {
            let e = match e.c() {
                8 if sequencias && e.tipo == TECLA => e.com_c(0x7f),
                0x7f if sequencias && e.tipo == TECLA => e.com_c(8),
                _ => e,
            };
            if let Some(linha) = ed.usar(&e, &mut self.historia, tela) {
                return Some(linha);
            }
        }
        None
    }

    fn repartir(&mut self, mut texto: Vec<u16>, cabe: usize, qual: Leitura) -> (Vec<u16>, Vec<u8>) {
        const CTRL_Z: u8 = 0x1a;
        if qual == Leitura::Larga {
            self.sobra = texto.split_off(cabe.min(texto.len()));
            return (texto, Vec::new());
        }
        let mut bytes = para_bytes(self.paginas[0], &texto);
        // Ctrl+Z no começo da linha: fim do arquivo.
        if qual == Leitura::Arquivo
            && self.modo & (PROCESSAR | POR_LINHA) == 3
            && bytes[0] == CTRL_Z
        {
            return Default::default();
        }
        self.sobra_em_bytes = bytes.split_off(cabe.min(bytes.len()));
        (Vec::new(), bytes)
    }
}

const ERRO_LEITURA_VAZIA: u32 = 35;

/// # Safety
/// `texto` precisa ter espaço para `n` itens; `lidos`, ser gravável.
pub unsafe extern "win64" fn read_console_w(
    handle: usize,
    texto: *mut u16,
    n: u32,
    lidos: *mut u32,
    _: usize,
) -> i32 {
    let r = ponta_de_texto(handle, true).and_then(|_| match n {
        0 => Err(ERRO_LEITURA_VAZIA),
        _ => ler(handle, n as usize, Leitura::Larga),
    });
    verdade(r.map(|(t, _)| {
        // SAFETY: garantido por quem chama; não vem mais do que foi pedido.
        unsafe {
            texto.copy_from_nonoverlapping(t.as_ptr(), t.len());
            anotar(lidos, t.len() as u32);
        }
    }))
}

/// # Safety
/// `texto` precisa ter espaço para `n` bytes; `lidos`, ser gravável.
pub unsafe extern "win64" fn read_console_a(
    handle: usize,
    texto: *mut u8,
    n: u32,
    lidos: *mut u32,
    _: usize,
) -> i32 {
    let r = ponta_de_texto(handle, true).and_then(|_| match n {
        0 => Err(ERRO_LEITURA_VAZIA),
        _ => ler(handle, n as usize, Leitura::Bytes),
    });
    verdade(r.map(|(_, b)| {
        // SAFETY: garantido por quem chama; não vem mais do que foi pedido.
        unsafe {
            texto.copy_from_nonoverlapping(b.as_ptr(), b.len());
            anotar(lidos, b.len() as u32);
        }
    }))
}

/// `ReadFile` num handle de console.
pub fn ler_como_arquivo(handle: usize, cabe: usize) -> Result<Vec<u8>, u32> {
    if cabe == 0 {
        return ponta(handle, true, false).map(|_| Vec::new());
    }
    Ok(ler(handle, cabe, Leitura::Arquivo)?.1)
}

// ---- Blocos de células ----

fn dentro(t: &Tela, l: Lugar) -> Option<(usize, usize)> {
    let (x, y) = separar(l);
    let cabe = (0..t.largura as i32).contains(&x) && (0..t.altura() as i32).contains(&y);
    cabe.then_some((x as usize, y as usize))
}

/// Posições a partir de `lugar`, até o fim da tela. Vazio se ele estiver fora.
fn corrida(t: &Tela, lugar: Lugar) -> std::ops::Range<usize> {
    let de = dentro(t, lugar).map(|(x, y)| y * t.largura + x);
    let fim = t.largura * t.altura();
    de.unwrap_or(fim)..fim
}

/// Põe os caracteres como estão, sem tratar os de controle. Devolve quantos couberam.
fn por_letras(t: &mut Tela, lugar: Lugar, letras: impl Iterator<Item = u16>) -> usize {
    let faixa = corrida(t, lugar);
    let mut i = faixa.start;
    let mut n = 0;
    for c in letras {
        if i >= faixa.end {
            break;
        }
        i += t.por(i % t.largura, i / t.largura, c.into(), None);
        n += 1;
    }
    n
}

fn ler_letras(t: &Tela, lugar: Lugar, n: usize) -> Vec<u16> {
    let celulas = corrida(t, lugar).take(n);
    let celulas = celulas.map(|i| t.celula(i % t.largura, i / t.largura));
    let inteiras = celulas.filter(|c| c.meia != DIREITA);
    inteiras.map(|c| c.letra()).collect()
}

/// # Safety
/// `texto` precisa ter espaço para `n` itens; `lidos`, ser nulo ou gravável.
pub unsafe extern "win64" fn read_output_character_w(
    handle: usize,
    texto: *mut u16,
    n: u32,
    lugar: Lugar,
    lidos: *mut u32,
) -> i32 {
    let r = na_tela(handle, false, |t| Ok(ler_letras(t, lugar, n as usize)));
    // SAFETY: garantido por quem chama.
    unsafe { entregar(r, texto, n, lidos) }
}

/// Copia a lista, zera o resto do espaço e anota quantos foram.
///
/// # Safety
/// `para` precisa ter espaço para `n` itens; `feitos`, ser nulo ou gravável.
unsafe fn entregar<T: Copy + Default>(
    r: Result<Vec<T>, u32>,
    para: *mut T,
    n: u32,
    feitos: *mut u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { anotar(feitos, r.as_ref().map_or(0, |l| l.len() as u32)) };
    verdade(r.map(|l| {
        for i in 0..n as usize {
            // SAFETY: garantido por quem chama.
            unsafe {
                para.add(i)
                    .write_unaligned(l.get(i).copied().unwrap_or_default())
            };
        }
    }))
}

/// Se os bytes não couberem, devolve nada.
///
/// # Safety
/// `texto` precisa ter espaço para `n` bytes; `lidos`, ser nulo ou gravável.
pub unsafe extern "win64" fn read_output_character_a(
    handle: usize,
    texto: *mut u8,
    n: u32,
    lugar: Lugar,
    lidos: *mut u32,
) -> i32 {
    let p = pagina(1);
    let r = na_tela(handle, false, |t| {
        Ok(para_bytes(p, &ler_letras(t, lugar, n as usize)))
    });
    let r = r.map(|b| if b.len() > n as usize { Vec::new() } else { b });
    // SAFETY: garantido por quem chama.
    unsafe { entregar(r, texto, n, lidos) }
}

/// # Safety
/// `cores` precisa ter espaço para `n` itens; `lidos`, ser nulo ou gravável.
pub unsafe extern "win64" fn read_output_attribute(
    handle: usize,
    cores: *mut u16,
    n: u32,
    lugar: Lugar,
    lidos: *mut u32,
) -> i32 {
    let r = na_tela(handle, false, |t| {
        let faixa = corrida(t, lugar).take(n as usize);
        Ok(faixa
            .map(|i| t.celula(i % t.largura, i / t.largura).atributos())
            .collect())
    });
    // SAFETY: garantido por quem chama.
    unsafe { entregar(r, cores, n, lidos) }
}

/// Executa `f`, que devolve quantos itens fez, e anota o número.
///
/// # Safety
/// `feitos` precisa ser nulo ou gravável.
unsafe fn contar(
    handle: usize,
    feitos: *mut u32,
    f: impl FnOnce(&mut Tela) -> Result<usize, u32>,
) -> i32 {
    let r = na_tela(handle, true, f);
    // SAFETY: garantido por quem chama.
    unsafe { anotar(feitos, r.map_or(0, |n| n as u32)) };
    verdade(r.map(drop))
}

/// # Safety
/// `texto` precisa ter `n` itens; `feitos`, ser nulo ou gravável.
pub unsafe extern "win64" fn write_output_character_w(
    handle: usize,
    texto: *const u16,
    n: u32,
    lugar: Lugar,
    feitos: *mut u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let letras = (0..n as usize).map(|i| unsafe { texto.add(i).read_unaligned() });
    // SAFETY: garantido por quem chama.
    unsafe {
        contar(handle, feitos, |t| {
            dentro(t, lugar).ok_or(ERRO_PARAMETRO_INVALIDO)?;
            Ok(por_letras(t, lugar, letras))
        })
    }
}

/// # Safety
/// `texto` precisa ter `n` bytes; `feitos`, ser nulo ou gravável.
pub unsafe extern "win64" fn write_output_character_a(
    handle: usize,
    texto: *const u8,
    n: u32,
    lugar: Lugar,
    feitos: *mut u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let bytes: Vec<u8> = (0..n as usize)
        .map(|i| unsafe { texto.add(i).read() })
        .collect();
    let p = pagina(1);
    let letras = de_bytes(p, &bytes, &mut Vec::new());
    // SAFETY: garantido por quem chama.
    unsafe {
        contar(handle, feitos, |t| {
            dentro(t, lugar).ok_or(ERRO_PARAMETRO_INVALIDO)?;
            let total = letras.len();
            let feitas = por_letras(t, lugar, letras.iter().copied());
            Ok(if feitas == total {
                bytes.len()
            } else {
                para_bytes(p, &letras[..feitas]).len()
            })
        })
    }
}

/// # Safety
/// `cores` precisa ter `n` itens; `feitos`, ser nulo ou gravável.
pub unsafe extern "win64" fn write_output_attribute(
    handle: usize,
    cores: *const u16,
    n: u32,
    lugar: Lugar,
    feitos: *mut u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        contar(handle, feitos, |t| {
            dentro(t, lugar).ok_or(ERRO_PARAMETRO_INVALIDO)?;
            let faixa = corrida(t, lugar).take(n as usize);
            let total = faixa.len();
            for (j, i) in faixa.enumerate() {
                let cor = Tinta::antiga(cores.add(j).read_unaligned());
                t.pintar(i % t.largura, i / t.largura, cor);
            }
            Ok(total)
        })
    }
}

/// # Safety
/// `feitos` precisa ser nulo ou gravável.
pub unsafe extern "win64" fn fill_output_character_w(
    handle: usize,
    c: u16,
    n: u32,
    lugar: Lugar,
    feitos: *mut u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        contar(handle, feitos, |t| {
            let feitas = por_letras(t, lugar, std::iter::repeat_n(c, n as usize));
            let l = t.largura;
            let celulas = corrida(t, lugar).take(feitas * largura(c.into()));
            celulas
                .filter(|i| i % l == l - 1)
                .for_each(|i| t.soltar_linha(i / l));
            Ok(feitas)
        })
    }
}

/// # Safety
/// `feitos` precisa ser nulo ou gravável.
pub unsafe extern "win64" fn fill_output_character_a(
    handle: usize,
    c: u8,
    n: u32,
    lugar: Lugar,
    feitos: *mut u32,
) -> i32 {
    let c = letra_da_pagina(pagina(1), c).map_or(0xfffd, |c| c as u16);
    // SAFETY: garantido por quem chama.
    unsafe { fill_output_character_w(handle, c, n, lugar, feitos) }
}

/// # Safety
/// `feitos` precisa ser nulo ou gravável.
pub unsafe extern "win64" fn fill_output_attribute(
    handle: usize,
    cor: u16,
    n: u32,
    lugar: Lugar,
    feitos: *mut u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        contar(handle, feitos, |t| {
            let faixa = corrida(t, lugar).take(n as usize);
            let total = faixa.len();
            let tinta = Tinta::antiga(cor);
            faixa.for_each(|i| t.pintar(i % t.largura, i / t.largura, tinta));
            Ok(total)
        })
    }
}

/// `SMALL_RECT`: esquerda, topo, direita e base, inclusive.
type Quadro = [i16; 4];

/// Lê ou grava um retângulo de células na memória do programa.
///
/// # Safety
/// `celulas` precisa ter o tamanho dito; `quadro` precisa ser gravável.
unsafe fn bloco(
    handle: usize,
    celulas: *mut u32,
    tamanho: Lugar,
    canto: Lugar,
    quadro: *mut Quadro,
    gravar: bool,
    mut usar: impl FnMut(&mut Tela, usize, usize, *mut u32),
) -> i32 {
    // SAFETY: garantido por quem chama.
    let pedido = unsafe { quadro.read_unaligned() }.map(i32::from);
    let ((tl, ta), (cx, cy)) = (separar(tamanho), separar(canto));
    let r = na_tela(handle, gravar, |t| {
        let [e, topo, d, b] = pedido;
        let vazio = Some([e, topo, e - 1, topo - 1]);
        let invalido = Err((ERRO_PARAMETRO_INVALIDO, None));
        if cx < 0 || cy < 0 {
            return Ok(invalido);
        }
        if d < e || b < topo {
            return Ok(if gravar {
                invalido
            } else {
                Err((ERRO_FUNCAO_INVALIDA, None))
            });
        }
        if tl <= cx || ta <= cy {
            return Ok(if gravar {
                invalido
            } else {
                Err((ERRO_FUNCAO_INVALIDA, vazio))
            });
        }
        let (d, b) = (d.min(e + tl - cx - 1), b.min(topo + ta - cy - 1));
        let (l, a) = (t.largura as i32, t.altura() as i32);
        if e >= l || topo >= a {
            return Ok(if gravar {
                Ok([e, topo, d, b])
            } else {
                Err((ERRO_PARAMETRO_INVALIDO, vazio))
            });
        }
        let (d, b) = (d.min(l - 1), b.min(a - 1));
        for y in topo.max(0)..=b {
            for x in e.max(0)..=d {
                let i = (cy + y - topo) * tl + cx + x - e;
                // SAFETY: a posição está dentro do tamanho que quem chama garantiu.
                usar(t, x as usize, y as usize, unsafe {
                    celulas.add(i as usize)
                });
            }
        }
        Ok(Ok([e.max(0), topo.max(0), d, b]))
    });
    let (novo, r) = match r {
        Ok(Ok(q)) => (Some(q), Ok(())),
        Ok(Err((e, q))) => (q, Err(e)),
        Err(e) => (None, Err(e)),
    };
    if let Some(q) = novo {
        // SAFETY: garantido por quem chama.
        unsafe { quadro.write_unaligned(q.map(|n| n as i16)) };
    }
    verdade(r)
}

/// # Safety
/// Como em `bloco`.
pub unsafe extern "win64" fn read_output_w(
    handle: usize,
    celulas: *mut u32,
    tamanho: Lugar,
    canto: Lugar,
    quadro: *mut Quadro,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        bloco(
            handle,
            celulas,
            tamanho,
            canto,
            quadro,
            false,
            |t, x, y, para| {
                let c = t.celula(x, y);
                para.write_unaligned(u32::from(c.letra()) | u32::from(c.atributos()) << 16);
            },
        )
    }
}

/// # Safety
/// Como em `bloco`.
pub unsafe extern "win64" fn read_output_a(
    handle: usize,
    celulas: *mut u32,
    tamanho: Lugar,
    canto: Lugar,
    quadro: *mut Quadro,
) -> i32 {
    let p = pagina(1);
    // SAFETY: garantido por quem chama.
    unsafe {
        bloco(
            handle,
            celulas,
            tamanho,
            canto,
            quadro,
            false,
            |t, x, y, para| {
                let c = t.celula(x, y);
                let b = para_bytes(p, &[c.letra()]);
                let b = if b.len() == 1 { b[0] } else { b'?' };
                para.write_unaligned(u32::from(b) | u32::from(c.atributos()) << 16);
            },
        )
    }
}

/// # Safety
/// Como em `bloco`.
pub unsafe extern "win64" fn write_output_w(
    handle: usize,
    celulas: *mut u32,
    tamanho: Lugar,
    canto: Lugar,
    quadro: *mut Quadro,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        bloco(
            handle,
            celulas,
            tamanho,
            canto,
            quadro,
            true,
            |t, x, y, de| {
                por_celula(t, x, y, de.read_unaligned());
            },
        )
    }
}

/// `CHAR_INFO`: caractere e, nos 16 bits de cima, a cor.
fn por_celula(t: &mut Tela, x: usize, y: usize, celula: u32) {
    if celula >> 16 & u32::from(DIREITA) != 0 {
        // A metade direita já veio junto com a esquerda.
        return;
    }
    t.por(
        x,
        y,
        celula & 0xffff,
        Some(Tinta::antiga((celula >> 16) as u16)),
    );
}

/// # Safety
/// Como em `bloco`.
pub unsafe extern "win64" fn write_output_a(
    handle: usize,
    celulas: *mut u32,
    tamanho: Lugar,
    canto: Lugar,
    quadro: *mut Quadro,
) -> i32 {
    let p = pagina(1);
    // SAFETY: garantido por quem chama.
    unsafe {
        bloco(
            handle,
            celulas,
            tamanho,
            canto,
            quadro,
            true,
            |t, x, y, de| {
                let v = de.read_unaligned();
                let c = letra_da_pagina(p, v as u8).map_or(0xfffd, |c| c as u32);
                por_celula(t, x, y, c | v & 0xffff_0000);
            },
        )
    }
}

/// # Safety
/// `origem` e `nova` precisam ser legíveis; `corte`, nulo ou legível.
pub unsafe extern "win64" fn scroll_screen_buffer_w(
    handle: usize,
    origem: *const Quadro,
    corte: *const Quadro,
    para: Lugar,
    nova: *const u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let (o, corte, nova) = unsafe {
        let corte = (!corte.is_null()).then(|| corte.read_unaligned().map(i32::from));
        (
            origem.read_unaligned().map(i32::from),
            corte,
            nova.read_unaligned(),
        )
    };
    verdade(na_tela(handle, true, |t| {
        let (l, a) = (t.largura as i32, t.altura() as i32);
        let cortar = |q: [i32; 4], c: [i32; 4]| {
            [
                q[0].max(c[0]),
                q[1].max(c[1]),
                q[2].min(c[2]),
                q[3].min(c[3]),
            ]
        };
        let toda = [0, 0, l - 1, a - 1];
        let corte = cortar(corte.unwrap_or(toda), toda);
        let (px, py) = separar(para);
        let (dx, dy) = (px - o[0], py - o[1]);
        let o = cortar(o, toda);
        let copiadas: Vec<_> = (o[1]..=o[3])
            .flat_map(|y| (o[0]..=o[2]).map(move |x| (x, y)))
            .map(|(x, y)| (x, y, t.celula(x as usize, y as usize)))
            .collect();
        let vale = |x: i32, y: i32| {
            (corte[0]..=corte[2]).contains(&x) && (corte[1]..=corte[3]).contains(&y)
        };
        for (x, y, _) in copiadas.iter().filter(|(x, y, _)| vale(*x, *y)) {
            por_celula(t, *x as usize, *y as usize, nova);
            if *x == l - 1 {
                t.soltar_linha(*y as usize);
            }
        }
        for (x, y, c) in &copiadas {
            if vale(x + dx, y + dy) {
                t.trocar_celula((x + dx) as usize, (y + dy) as usize, *c);
            }
        }
        Ok(())
    }))
}

/// # Safety
/// Como em `scroll_screen_buffer_w`.
pub unsafe extern "win64" fn scroll_screen_buffer_a(
    handle: usize,
    origem: *const Quadro,
    corte: *const Quadro,
    para: Lugar,
    nova: *const u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let v = unsafe { nova.read_unaligned() };
    let c = letra_da_pagina(pagina(1), v as u8).map_or(0xfffd, |c| c as u32);
    let nova = c | v & 0xffff_0000;
    // SAFETY: garantido por quem chama; a célula é local.
    unsafe { scroll_screen_buffer_w(handle, origem, corte, para, &nova) }
}

// ---- Eventos ----

/// # Safety
/// `n` precisa ser gravável.
pub unsafe extern "win64" fn get_number_of_input_events(handle: usize, n: *mut u32) -> i32 {
    let r = na_entrada(handle, false, |c| Ok(c.fila.len() as u32));
    // SAFETY: garantido por quem chama.
    verdade(r.map(|t| unsafe { n.write_unaligned(t) }))
}

/// Eventos prontos para entregar, tirados da fila se `tirar`.
fn colher(c: &mut Console, cabe: usize, tirar: bool, em_bytes: bool) -> Vec<Evento> {
    let pagina = c.paginas[0];
    let mut saida: Vec<Evento> = Vec::new();
    let mut usados = 0;
    for e in &c.fila {
        let mut partes = vec![*e];
        if em_bytes && e.tipo == TECLA && e.c() > 0x7f {
            let bytes = para_bytes(pagina, &[e.c()]);
            partes = bytes.iter().map(|b| e.com_c((*b).into())).collect();
        }
        if saida.len() + partes.len() > cabe {
            break;
        }
        saida.extend(partes);
        usados += 1;
    }
    if tirar {
        c.fila.drain(..usados);
    }
    saida
}

/// # Safety
/// `para` precisa ter espaço para `cabe` eventos; `n`, ser gravável.
unsafe fn ler_eventos(
    handle: usize,
    para: *mut Evento,
    cabe: u32,
    n: *mut u32,
    tirar: bool,
    em_bytes: bool,
) -> i32 {
    const ESPERA: Duration = Duration::from_millis(5);
    let r = loop {
        let r = na_entrada(handle, false, |c| {
            Ok(colher(c, cabe as usize, tirar, em_bytes))
        });
        match r {
            Ok(v) if v.is_empty() && tirar && cabe > 0 => std::thread::sleep(ESPERA),
            r => break r,
        }
    };
    verdade(r.map(|v| {
        // SAFETY: garantido por quem chama; não vem mais do que cabe.
        unsafe {
            std::ptr::copy_nonoverlapping(
                v.as_ptr().cast::<u8>(),
                para.cast::<u8>(),
                size_of_val(&v[..]),
            );
            n.write_unaligned(v.len() as u32);
        }
    }))
}

/// # Safety
/// Como em `ler_eventos`.
pub unsafe extern "win64" fn read_input_w(
    handle: usize,
    para: *mut Evento,
    cabe: u32,
    n: *mut u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { ler_eventos(handle, para, cabe, n, true, false) }
}

/// # Safety
/// Como em `ler_eventos`.
pub unsafe extern "win64" fn read_input_a(
    handle: usize,
    para: *mut Evento,
    cabe: u32,
    n: *mut u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { ler_eventos(handle, para, cabe, n, true, true) }
}

/// # Safety
/// Como em `ler_eventos`.
pub unsafe extern "win64" fn peek_input_w(
    handle: usize,
    para: *mut Evento,
    cabe: u32,
    n: *mut u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { ler_eventos(handle, para, cabe, n, false, false) }
}

/// # Safety
/// Como em `ler_eventos`.
pub unsafe extern "win64" fn peek_input_a(
    handle: usize,
    para: *mut Evento,
    cabe: u32,
    n: *mut u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { ler_eventos(handle, para, cabe, n, false, true) }
}

/// # Safety
/// `de` precisa ter `quantos` eventos; `n`, ser gravável.
unsafe fn por_eventos(
    handle: usize,
    de: *const Evento,
    quantos: u32,
    n: *mut u32,
    em_bytes: bool,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let novos = (0..quantos as usize).map(|i| unsafe { de.add(i).read_unaligned() });
    let mut novos: Vec<Evento> = novos.collect();
    let r = na_entrada(handle, true, |c| {
        if em_bytes {
            let p = c.paginas[0];
            for e in novos.iter_mut().filter(|e| e.tipo == TECLA && e.c() > 0x7f) {
                let c = letra_da_pagina(p, e.c() as u8).map_or(0xfffd, |c| c as u16);
                *e = e.com_c(c);
            }
        }
        // Uma tecla igual à última da fila só aumenta a contagem dela.
        if let ([e], Some(u)) = (&novos[..], c.fila.back_mut()) {
            let mesma = |a: &Evento, b: &Evento| {
                (a.vk(), a.dados[2], a.dados[3]) == (b.vk(), b.dados[2], b.dados[3])
            };
            if e.tipo == TECLA && u.tipo == TECLA && e.baixo() && u.baixo() && mesma(e, u) {
                u.dados[1] += e.vezes();
                return Ok(());
            }
        }
        c.por_na_fila(&novos);
        Ok(())
    });
    verdade(r.map(|()| {
        // SAFETY: garantido por quem chama.
        unsafe { n.write_unaligned(quantos) }
    }))
}

/// # Safety
/// Como em `por_eventos`.
pub unsafe extern "win64" fn write_input_w(
    handle: usize,
    de: *const Evento,
    quantos: u32,
    n: *mut u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { por_eventos(handle, de, quantos, n, false) }
}

/// # Safety
/// Como em `por_eventos`.
pub unsafe extern "win64" fn write_input_a(
    handle: usize,
    de: *const Evento,
    quantos: u32,
    n: *mut u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { por_eventos(handle, de, quantos, n, true) }
}

pub extern "win64" fn flush_input_buffer(handle: usize) -> i32 {
    verdade(na_entrada(handle, true, |c| {
        c.fila.clear();
        Ok(())
    }))
}

/// Objeto em que se espera por um handle de console.
pub fn para_esperar() -> Arc<Objeto> {
    com_eventos().clone()
}

/// Enquanto alguém espera pela entrada, é preciso ir buscar as teclas.
pub fn buscar_teclas(objetos: &[Arc<Objeto>]) -> bool {
    let espera = objetos.iter().any(|o| Arc::ptr_eq(o, com_eventos()));
    if espera {
        let _ = com(|c| {
            c.puxar();
            Ok(())
        });
    }
    espera
}

// ---- Título, telas e processos ----

/// Devolve o tamanho todo, mesmo quando não cabe.
///
/// # Safety
/// `para` precisa ter espaço para `cabe` itens.
pub unsafe extern "win64" fn get_title_w(para: *mut u16, cabe: u32) -> u32 {
    match com(|c| Ok(c.titulo.clone())) {
        Err(e) => falhar(e, 0),
        Ok(_) if cabe == 0 => 0,
        Ok(t) => {
            let n = t.len().min(cabe as usize - 1);
            // SAFETY: garantido por quem chama.
            unsafe {
                para.copy_from_nonoverlapping(t.as_ptr(), n);
                para.add(n).write_unaligned(0);
            }
            t.len() as u32
        }
    }
}

/// O que não cabe inteiro vira texto vazio.
///
/// # Safety
/// `para` precisa ter espaço para `cabe` bytes.
pub unsafe extern "win64" fn get_title_a(para: *mut u8, cabe: u32) -> u32 {
    match com(|c| Ok(para_bytes(c.paginas[1], &c.titulo))) {
        Err(e) => falhar(e, 0),
        Ok(_) if cabe == 0 => 0,
        Ok(mut t) => {
            if t.len() > cabe as usize {
                t.clear();
            }
            // SAFETY: garantido por quem chama.
            unsafe {
                para.copy_from_nonoverlapping(t.as_ptr(), t.len());
                if t.len() < cabe as usize {
                    para.add(t.len()).write(0);
                }
            }
            t.len() as u32
        }
    }
}

fn trocar_titulo(novo: Vec<u16>) -> i32 {
    verdade(com(|c| {
        c.vidro.titulo(&novo);
        c.titulo = novo;
        Ok(())
    }))
}

/// # Safety
/// `titulo` precisa terminar em zero.
pub unsafe extern "win64" fn set_title_w(titulo: *const u16) -> i32 {
    // SAFETY: garantido por quem chama.
    let n = unsafe { texto::tamanho(titulo) };
    // SAFETY: a contagem parou antes do zero final.
    let t = (0..n).map(|i| unsafe { titulo.add(i).read_unaligned() });
    trocar_titulo(t.collect())
}

/// # Safety
/// `titulo` precisa terminar em zero.
pub unsafe extern "win64" fn set_title_a(titulo: *const u8) -> i32 {
    // SAFETY: garantido por quem chama.
    let b = unsafe { std::slice::from_raw_parts(titulo, texto::tamanho(titulo)) };
    trocar_titulo(de_bytes(pagina(1), b, &mut Vec::new()))
}

/// # Safety
/// `seguranca` precisa ser nulo ou legível.
pub unsafe extern "win64" fn create_screen_buffer(
    acesso: u32,
    _partilha: u32,
    seguranca: *const Seguranca,
    _opcoes: u32,
    _: usize,
) -> usize {
    let nova = com(|c| {
        let (l, a) = c.tela(None).janela;
        c.criadas += 1;
        let i = Arc::new(c.criadas);
        c.telas.push((i.clone(), Tela::nova(l, a)));
        Ok(i)
    });
    match nova {
        Ok(tela) => {
            let p = Ponta {
                tela: Some(tela),
                ler: acesso & 0x9000_0000 != 0,
                gravar: acesso & 0x5000_0000 != 0,
            };
            // SAFETY: garantido por quem chama.
            canais::por_na_tabela(Coisa::Console(p), unsafe { herdavel(seguranca) })
        }
        Err(e) => falhar(e, HANDLE_INVALIDO),
    }
}

pub extern "win64" fn set_active_screen_buffer(handle: usize) -> i32 {
    verdade(ponta(handle, false, true).and_then(|p| {
        com(|c| {
            let qual = p.tela.as_deref().copied().unwrap_or(0);
            if qual != c.ativa {
                c.ativar(qual);
            }
            Ok(())
        })
    }))
}

/// Cada processo só conhece a si mesmo no console.
///
/// # Safety
/// `ids` precisa ter espaço para `cabe` números.
pub unsafe extern "win64" fn get_process_list(ids: *mut u32, cabe: u32) -> u32 {
    let r = com(|_| Ok(())).and_then(|()| {
        let certo = !ids.is_null() && cabe > 0;
        certo.then_some(()).ok_or(ERRO_PARAMETRO_INVALIDO)
    });
    match r {
        Ok(()) => {
            // SAFETY: garantido por quem chama.
            unsafe { ids.write_unaligned(processo::get_current_process_id()) };
            1
        }
        Err(e) => falhar(e, 0),
    }
}

/// # Safety
/// `n` precisa ser gravável.
pub unsafe extern "win64" fn get_number_of_mouse_buttons(n: *mut u32) -> i32 {
    // SAFETY: garantido por quem chama.
    verdade(com(|_| Ok(())).map(|()| unsafe { n.write_unaligned(3) }))
}

/// Não há janela própria: quem desenha é o terminal.
pub extern "win64" fn get_window() -> usize {
    0
}

pub extern "win64" fn alloc_console() -> i32 {
    attach_console(0)
}

pub extern "win64" fn attach_console(_: u32) -> i32 {
    if !SOLTO.load(SeqCst) && existe() {
        return falhar(ERRO_NEGADO, FALSO);
    }
    SOLTO.store(false, SeqCst);
    verdade(existe().then_some(()).ok_or(ERRO_HANDLE_INVALIDO))
}

pub extern "win64" fn free_console() -> i32 {
    if !SOLTO.load(SeqCst) {
        encerrar();
        *travar() = None;
        terminal::restaurar();
        SOLTO.store(true, SeqCst);
        // Observado: a função dá certo e deixa este erro.
        return falhar(ERRO_HANDLE_INVALIDO, VERDADEIRO);
    }
    VERDADEIRO
}

// ---- Ctrl+C e Ctrl+Break ----

static TRATADORES: Mutex<Vec<usize>> = Mutex::new(Vec::new());
static IGNORAR_CTRL_C: AtomicBool = AtomicBool::new(false);

fn tratadores() -> MutexGuard<'static, Vec<usize>> {
    TRATADORES.lock().unwrap_or_else(|e| e.into_inner())
}

/// Começa a receber Ctrl+C do terminal.
fn vigiar() {
    static UMA_VEZ: Once = Once::new();
    UMA_VEZ.call_once(|| {
        let vigia = || loop {
            let qual = terminal::esperar_aviso();
            if qual == 0 {
                // Observado: o "descer" vira o aviso, e só o "subir" chega à fila.
                if let Some(c) = travar().as_mut() {
                    c.por_na_fila(&[Evento::tecla(false, 0x43, 0, 3, 8)]);
                    objetos::acender(com_eventos(), true);
                }
            }
            avisar(qual);
        };
        let t = std::thread::Builder::new()
            .stack_size(128 << 10)
            .spawn(vigia);
        if t.is_ok() {
            terminal::receber_avisos();
        }
    });
}

/// Chama os tratadores numa thread nova do programa.
fn avisar(qual: u32) {
    if qual == 0 && IGNORAR_CTRL_C.load(SeqCst) {
        return;
    }
    INTERROMPIDAS.fetch_add(1, SeqCst);
    let entrada = chamar_tratadores as *const () as usize;
    if thread::criar(entrada, qual as usize, 1 << 20, 2, false).is_none() {
        processo::encerrar(FIM_POR_CTRL_C);
    }
}

const FIM_POR_CTRL_C: u32 = 0xc000_013a;

/// Do último registrado para o primeiro, até um dizer que tratou.
extern "win64" fn chamar_tratadores(qual: usize) -> u32 {
    let lista = tratadores().clone();
    for t in lista.into_iter().rev() {
        // SAFETY: o programa registrou o endereço de uma função com este formato.
        let f: extern "win64" fn(u32) -> i32 = unsafe { std::mem::transmute(t) };
        if f(qual as u32) != 0 {
            return 0;
        }
    }
    processo::encerrar(FIM_POR_CTRL_C)
}

pub extern "win64" fn set_ctrl_handler(tratador: usize, por: i32) -> i32 {
    vigiar();
    if tratador == 0 {
        IGNORAR_CTRL_C.store(por != 0, SeqCst);
        return VERDADEIRO;
    }
    let mut t = tratadores();
    if por != 0 {
        t.push(tratador);
        return VERDADEIRO;
    }
    let achado = t.iter().rposition(|x| *x == tratador).map(|i| {
        t.remove(i);
    });
    verdade(achado.ok_or(ERRO_PARAMETRO_INVALIDO))
}

pub extern "win64" fn generate_ctrl_event(qual: u32, grupo: u32) -> i32 {
    let filhos = criacao::filhos_vivos();
    let eu = processo::get_current_process_id();
    let r = match grupo {
        _ if qual > 1 => Err(ERRO_PARAMETRO_INVALIDO),
        _ if !existe() => Err(ERRO_HANDLE_INVALIDO),
        0 => Ok((true, filhos)),
        g if g == eu => Ok((true, Vec::new())),
        g if filhos.contains(&g) => Ok((false, vec![g])),
        _ => Err(ERRO_PARAMETRO_INVALIDO),
    };
    verdade(r.map(|(meu, filhos)| {
        filhos.iter().for_each(|f| terminal::avisar(*f, qual));
        if meu {
            avisar(qual);
        }
    }))
}
