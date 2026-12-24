//! Funções do registro. Requisitos em `specs/A05/SPEC.md`.
//!
//! As de texto curto, que convertem antes ou depois, ficam em `curtas`.

mod arvore;
pub mod curtas;
mod loja;
mod padrao;

use crate::canais::{por_na_tabela, Coisa};
use crate::*;
use arvore::{Arvore, Mudanca, Nome, FUNDO, RAIZ};
use loja::{andar, sistema, Lote, MUDOU_FILHA, MUDOU_VALOR};
pub use loja::{encerrar, ChaveAberta};
use std::ptr::null_mut;
use std::sync::{Arc, Mutex, OnceLock};

const ERRO_TIPO_ERRADO: u32 = 13;
const ERRO_CAMINHO_INVALIDO: u32 = 161;
const ERRO_HA_MAIS: u32 = 234;
const ERRO_ACABOU: u32 = 259;
const ERRO_CHAVE_ERRADA: u32 = 1010;
const ERRO_REGISTRO_ESTRAGADO: u32 = 1015;
const ERRO_CHAVE_APAGADA: u32 = 1018;
const ERRO_DENTRO_DE_VOLATIL: u32 = 1021;
const ERRO_TAMANHO_DO_VALOR: u32 = 1629;
const ERRO_TIPO_DO_VALOR: u32 = 1630;

const LER_VALOR: u32 = 1;
const GRAVAR_VALOR: u32 = 2;
const LISTAR: u32 = 8;
const AVISAR: u32 = 0x10;
const LEITURA: u32 = 0x2_0019;
const GRAVACAO: u32 = 0x2_0006;
const TUDO: u32 = 0xf_003f;
const MAXIMO: u32 = 0x200_0000;
/// Escolha entre as visões de 32 e de 64 bits, que aqui são a mesma.
const VISOES: u32 = 0x300;

const TEXTO: u32 = 1;
const EXPANDIR: u32 = 2;
const LIGACAO: u32 = 6;
const VARIOS: u32 = 7;

/// Nome do valor que diz aonde uma ligação leva.
const ALVO_DA_LIGACAO: &str = "SymbolicLinkValue";

const COMPONENTE_MAXIMO: usize = 256;
const NOME_MAXIMO: usize = 32767;
const NOME_DE_VALOR_MAXIMO: usize = 16383;
const DADOS_MAXIMO: usize = 1_048_572;

pub type Handle = usize;
type Aberta = Arc<ChaveAberta>;

fn codigo(r: Result<(), u32>) -> u32 {
    r.err().unwrap_or(0)
}

fn exigir(sim: bool, erro: u32) -> Result<(), u32> {
    sim.then_some(()).ok_or(erro)
}

/// Escreve, se houver onde.
///
/// # Safety
/// `para` precisa ser nulo ou gravável.
unsafe fn por<T>(para: *mut T, valor: T) {
    if !para.is_null() {
        // SAFETY: não é nulo, e quem chama garante o resto.
        unsafe { para.write_unaligned(valor) };
    }
}

/// # Safety
/// `de` precisa ser nulo ou legível.
unsafe fn tirar(de: *const u32) -> usize {
    if de.is_null() {
        return 0;
    }
    // SAFETY: não é nulo, e quem chama garante o resto.
    unsafe { de.read_unaligned() as usize }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
unsafe fn largo(nome: *const u16) -> Option<Nome> {
    // SAFETY: garantido por quem chama.
    unsafe {
        (!nome.is_null()).then(|| std::slice::from_raw_parts(nome, texto::tamanho(nome)).to_vec())
    }
}

/// # Safety
/// `para` precisa ter espaço para os itens.
unsafe fn copiar<T: Copy>(de: &[T], para: *mut T) {
    // SAFETY: garantido por quem chama.
    unsafe {
        para.cast::<u8>()
            .copy_from_nonoverlapping(de.as_ptr().cast(), size_of_val(de))
    };
}

fn bytes(texto: &[u16]) -> Vec<u8> {
    texto.iter().flat_map(|u| u.to_le_bytes()).collect()
}

fn letras(bytes: &[u8]) -> Nome {
    let pares = bytes.as_chunks::<2>().0.iter();
    pares.map(|p| u16::from_le_bytes(*p)).collect()
}

fn de_texto(tipo: u32) -> bool {
    matches!(tipo, TEXTO | EXPANDIR | VARIOS)
}

/// O último par de bytes é zero.
fn terminado(dados: &[u8]) -> bool {
    dados.as_chunks::<2>().0.last() == Some(&[0, 0])
}

// Chaves abertas

/// O que o programa pôs no lugar de cada raiz.
static TROCADAS: Mutex<[Option<Aberta>; 8]> = Mutex::new([const { None }; 8]);
/// Depois de `RegDisablePredefinedCache`, a raiz do usuário não pode mais ser trocada.
static SEM_TROCA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const DO_USUARIO: usize = 1;

fn trocadas() -> std::sync::MutexGuard<'static, [Option<Aberta>; 8]> {
    TROCADAS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Número da raiz predefinida, com o sinal estendido ou não.
fn raiz(h: Handle) -> Option<usize> {
    let estendido = h as i32 as isize as usize == h || h >> 32 == 0;
    (estendido && h & 0x8000_0000 != 0).then_some(h & 0x7fff_ffff)
}

/// Raízes do sistema, na ordem dos números delas.
fn do_sistema(qual: usize) -> Result<Aberta, u32> {
    static ABERTAS: OnceLock<Vec<Option<Aberta>>> = OnceLock::new();
    let caminhos = [
        Some("Machine\\SOFTWARE\\Classes".into()),
        Some(padrao::USUARIO.into()),
        Some(padrao::MAQUINA.into()),
        Some(padrao::USUARIOS.into()),
        None,
        Some(padrao::CONFIGURACAO.into()),
        None,
        Some(format!(
            "{}\\Software\\Classes\\Local Settings",
            padrao::USUARIO
        )),
    ];
    let abrir = |c: Option<String>| {
        let partes = padrao::partes(&c?);
        let no = sistema().ver(|a| andar(a, RAIZ, &partes, true))?;
        let acesso = if protegida(sistema(), no) {
            LEITURA
        } else {
            TUDO
        };
        Some(ChaveAberta::nova(sistema().clone(), no, acesso))
    };
    match qual {
        6 => Err(ERRO_SEM_SUPORTE),
        0..8 => ABERTAS.get_or_init(|| caminhos.into_iter().map(abrir).collect())[qual]
            .clone()
            .ok_or(ERRO_HANDLE_INVALIDO),
        _ => Err(ERRO_HANDLE_INVALIDO),
    }
}

/// O programa roda como usuário comum: fora do que é dele, o registro do sistema só se lê.
fn protegida(c: &loja::Colmeia, no: u32) -> bool {
    static ADMINISTRADOR: OnceLock<bool> = OnceLock::new();
    let livre = || std::env::var_os("BASCULANTE_ADMINISTRADOR").is_some_and(|v| v == "1");
    c.do_sistema && !*ADMINISTRADOR.get_or_init(livre) && {
        let dele = c.ver(|a| {
            andar(a, RAIZ, &padrao::partes(padrao::USUARIO), true).is_some_and(|u| a.contem(u, no))
        });
        !dele
    }
}

fn aberta(h: Handle) -> Result<Aberta, u32> {
    match raiz(h) {
        Some(q) => {
            let trocada = trocadas().get(q).cloned().flatten();
            trocada.map_or_else(|| do_sistema(q), Ok)
        }
        None => canais::chave(h),
    }
}

/// A chave, se ela ainda existir e o handle permitir.
fn com_acesso(h: Handle, acesso: u32) -> Result<Aberta, u32> {
    let c = aberta(h)?;
    exigir(c.acesso & acesso == acesso, ERRO_NEGADO)?;
    viva(&c)?;
    Ok(c)
}

fn viva(c: &ChaveAberta) -> Result<(), u32> {
    exigir(!c.colmeia.ver(|a| a[c.no].apagado), ERRO_CHAVE_APAGADA)
}

/// Onde procurar um caminho. Na raiz das classes, as do usuário vêm antes.
fn origens(h: Handle) -> Result<Vec<Aberta>, u32> {
    let c = aberta(h)?;
    let mut v = Vec::new();
    if raiz(h) == Some(0) && trocadas()[0].is_none() {
        let caminho = padrao::partes(&format!("{}\\Software\\Classes", padrao::USUARIO));
        let dele = sistema().ver(|a| andar(a, RAIZ, &caminho, true));
        v.extend(dele.map(|no| ChaveAberta::nova(sistema().clone(), no, TUDO)));
    }
    v.push(c);
    Ok(v)
}

const BARRA: u16 = b'\\' as u16;

/// Separa um caminho. Barras repetidas ou no fim não contam.
fn partes(caminho: &[u16]) -> Result<Vec<Nome>, u32> {
    exigir(caminho.len() < NOME_MAXIMO, ERRO_NOME_LONGO)?;
    exigir(caminho.first() != Some(&BARRA), ERRO_CAMINHO_INVALIDO)?;
    let partes = caminho.split(|u| *u == BARRA).filter(|p| !p.is_empty());
    let partes: Vec<Nome> = partes.map(<[u16]>::to_vec).collect();
    let cabem = partes.iter().all(|p| p.len() <= COMPONENTE_MAXIMO);
    exigir(cabem, ERRO_PARAMETRO_INVALIDO)?;
    Ok(partes)
}

/// O que um pedido de acesso dá, sem olhar a chave. O segundo diz se sobrou algo desconhecido.
fn mapear(pedido: u32) -> (u32, bool) {
    let mut a = pedido & !(VISOES | 0xf000_0000 | MAXIMO);
    if pedido & 0xa000_0000 != 0 {
        a |= LEITURA;
    }
    if pedido & 0x4000_0000 != 0 {
        a |= GRAVACAO;
    }
    if pedido & (0x1000_0000 | MAXIMO) != 0 {
        a |= TUDO;
    }
    (a & TUDO, a & !TUDO != 0)
}

fn conferir_visoes(pedido: u32) -> Result<(), u32> {
    exigir(pedido & VISOES != VISOES, ERRO_PARAMETRO_INVALIDO)
}

fn dar_acesso(pedido: u32, protegida: bool) -> Result<u32, u32> {
    let (mut acesso, estranho) = mapear(pedido);
    if protegida {
        if pedido & MAXIMO != 0 {
            acesso &= LEITURA;
        }
        exigir(acesso & !(LEITURA | 0x20) == 0, ERRO_NEGADO)?;
    }
    exigir(acesso != 0 && !estranho, ERRO_NEGADO)?;
    Ok(acesso)
}

/// Copia de um handle com outro acesso.
pub fn copia(c: &ChaveAberta, pedido: u32) -> Aberta {
    ChaveAberta::nova(c.colmeia.clone(), c.no, mapear(pedido).0 & c.acesso)
}

fn entregar(c: Aberta) -> Handle {
    por_na_tabela(Coisa::Chave(c), false)
}

/// Opções de abertura: a última recusa quem não tem o privilégio de cópia de segurança.
const COMO_COPIA: u32 = 4;

fn abrir(h: Handle, nome: &[u16], opcoes: u32, pedido: u32) -> Result<Handle, u32> {
    let origens = origens(h)?;
    let partes = partes(nome)?;
    conferir_visoes(pedido)?;
    if partes.is_empty() && raiz(h).is_some() {
        return Ok(h);
    }
    for c in &origens {
        viva(c)?;
        let achada = c
            .colmeia
            .ver(|a| andar(a, c.no, &partes, opcoes & ABRIR_LIGACAO == 0));
        if let Some(no) = achada {
            exigir(opcoes & COMO_COPIA == 0, ERRO_NEGADO)?;
            let acesso = dar_acesso(pedido, protegida(&c.colmeia, no))?;
            return Ok(entregar(ChaveAberta::nova(c.colmeia.clone(), no, acesso)));
        }
    }
    Err(ERRO_ARQUIVO_NAO_ACHADO)
}

const VOLATIL: u32 = 1;
const CRIAR_LIGACAO: u32 = 2;
const ABRIR_LIGACAO: u32 = 8;

struct Pedido<'a> {
    classe: &'a [u16],
    opcoes: u32,
    acesso: u32,
}

/// Cria o que faltar do caminho. Devolve a chave e quantas são novas.
fn criar_partes(c: &ChaveAberta, partes: &[Nome], p: &Pedido) -> Result<(u32, usize), u32> {
    let protegida = |no| protegida(&c.colmeia, no);
    // A proteção só depende de estar ou não dentro do usuário, o que criar não muda.
    let fundo = c.colmeia.ver(|a| {
        partes
            .iter()
            .try_fold(c.no, |no, q| a[no].filha(q).ok_or(no))
            .unwrap_or_else(|no| no)
    });
    let proibido = protegida(fundo);
    c.colmeia.mudar(|l| {
        exigir(!l.arvore[c.no].apagado, ERRO_CHAVE_APAGADA)?;
        let (mut no, mut novas) = (c.no, 0);
        for (i, q) in partes.iter().enumerate() {
            if l.arvore[no].filha(q).is_some() {
                let seguir =
                    i + 1 < partes.len() || p.opcoes & (ABRIR_LIGACAO | CRIAR_LIGACAO) == 0;
                let f = andar(l.arvore, no, std::slice::from_ref(q), seguir);
                no = f.ok_or(ERRO_ARQUIVO_NAO_ACHADO)?;
                continue;
            }
            exigir(!proibido, ERRO_NEGADO)?;
            exigir(
                p.opcoes & (COMO_COPIA | 0x10) != 0x10,
                ERRO_ARQUIVO_NAO_ACHADO,
            )?;
            exigir(p.opcoes & COMO_COPIA == 0, ERRO_ARQUIVO_NAO_ACHADO)?;
            let volatil = p.opcoes & VOLATIL != 0;
            exigir(volatil || !l.arvore[no].volatil, ERRO_DENTRO_DE_VOLATIL)?;
            let nivel = c.colmeia.acima + l.arvore.nivel(no) + 1;
            exigir(nivel <= FUNDO, ERRO_PARAMETRO_INVALIDO)?;
            let ultima = i + 1 == partes.len();
            l.fazer(Mudanca::Criar {
                mae: no,
                nome: q.clone(),
                classe: p.classe.to_vec(),
                volatil,
                ligacao: ultima && p.opcoes & CRIAR_LIGACAO != 0,
            });
            no = l.arvore[no].filha(q).ok_or(ERRO_SEM_RECURSOS)?;
            novas += 1;
        }
        Ok((no, novas))
    })
}

/// A primeira chave de um caminho com mais de uma já existe?
fn comeca(h: Handle, nome: &[u16]) -> bool {
    let partes = partes(nome).unwrap_or_default();
    let [primeira, _, ..] = &partes[..] else {
        return false;
    };
    let existe = |c: &Aberta| c.colmeia.ver(|a| a[c.no].filha(primeira).is_some());
    origens(h).is_ok_and(|o| o.iter().any(existe))
}

fn criar(h: Handle, nome: &[u16], p: &Pedido) -> Result<(Handle, bool), u32> {
    exigir(p.opcoes < 0x20, ERRO_PARAMETRO_INVALIDO)?;
    let origens = origens(h)?;
    let partes = partes(nome)?;
    conferir_visoes(p.acesso)?;
    let ja = |c: &&Aberta| c.colmeia.ver(|a| andar(a, c.no, &partes, true)).is_some();
    let c = origens
        .iter()
        .find(ja)
        .or(origens.last())
        .ok_or(ERRO_HANDLE_INVALIDO)?;
    let (no, novas) = criar_partes(c, &partes, p)?;
    // Medido: com barra no fim e mais de uma chave a criar, a última já conta como existente.
    let nova = novas == 1 || novas > 1 && nome.last() != Some(&BARRA);
    let acesso = if nova {
        const AUDITORIA: u32 = 0x100_0000;
        exigir(p.acesso & AUDITORIA == 0, ERRO_NEGADO)?;
        mapear(p.acesso).0
    } else {
        exigir(p.opcoes & CRIAR_LIGACAO == 0, ERRO_JA_EXISTE)?;
        exigir(p.opcoes & COMO_COPIA == 0, ERRO_NEGADO)?;
        dar_acesso(p.acesso, protegida(&c.colmeia, no))?
    };
    Ok((
        entregar(ChaveAberta::nova(c.colmeia.clone(), no, acesso)),
        nova,
    ))
}

/// # Safety
/// `saida` precisa ser nulo ou gravável.
unsafe fn devolver(r: Result<Handle, u32>, saida: *mut Handle) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe { por(saida, r.unwrap_or(0)) };
    r.err().unwrap_or(0)
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero; `saida`, nulo ou gravável.
pub unsafe extern "win64" fn reg_open_key_ex_w(
    h: Handle,
    nome: *const u16,
    opcoes: u32,
    acesso: u32,
    saida: *mut Handle,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe { abrir_para(h, largo(nome), opcoes, acesso, saida) }
}

/// # Safety
/// `saida` precisa ser nulo ou gravável.
unsafe fn abrir_para(
    h: Handle,
    nome: Option<Nome>,
    opcoes: u32,
    acesso: u32,
    saida: *mut Handle,
) -> u32 {
    if saida.is_null() {
        return ERRO_PARAMETRO_INVALIDO;
    }
    const DESEMPENHO: usize = 4;
    if raiz(h) == Some(DESEMPENHO) && trocadas()[DESEMPENHO].is_none() {
        return ERRO_HANDLE_INVALIDO;
    }
    // SAFETY: garantido por quem chama.
    unsafe { devolver(abrir(h, &nome.unwrap_or_default(), opcoes, acesso), saida) }
}

/// # Safety
/// Como `RegOpenKeyExW`.
pub unsafe extern "win64" fn reg_open_key_w(
    h: Handle,
    nome: *const u16,
    saida: *mut Handle,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe { abrir_simples(h, largo(nome), saida) }
}

/// # Safety
/// `saida` precisa ser nulo ou gravável.
unsafe fn abrir_simples(h: Handle, nome: Option<Nome>, saida: *mut Handle) -> u32 {
    if saida.is_null() {
        return ERRO_PARAMETRO_INVALIDO;
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        if nome.as_ref().is_none_or(Vec::is_empty) {
            // Medido: sem nome, volta o mesmo handle.
            return devolver(aberta(h).map(|_| h), saida);
        }
        abrir_para(h, nome, 0, MAXIMO, saida)
    }
}

/// # Safety
/// `saida` e `nova` precisam ser nulos ou graváveis.
unsafe fn criar_para(
    h: Handle,
    nome: Option<Nome>,
    p: &Pedido,
    saida: *mut Handle,
    nova: *mut u32,
) -> u32 {
    let Some(nome) = nome.filter(|_| !saida.is_null()) else {
        return ERRO_CHAVE_ERRADA;
    };
    let r = criar(h, &nome, p);
    // Medido: quando a falha vem depois de andar por uma chave que já existia, ela é que é contada.
    let andou = r.as_ref().err() == Some(&ERRO_DENTRO_DE_VOLATIL) && comeca(h, &nome);
    // SAFETY: garantido por quem chama.
    unsafe {
        match r {
            Ok((_, true)) => por(nova, 1),
            Ok((_, false)) => por(nova, 2),
            Err(_) if andou => por(nova, 2),
            Err(_) => {}
        }
        devolver(r.map(|(h, _)| h), saida)
    }
}

/// # Safety
/// Textos precisam ser nulos ou terminar em zero; `saida` e `nova`, nulos ou graváveis.
pub unsafe extern "win64" fn reg_create_key_ex_w(
    h: Handle,
    nome: *const u16,
    reservado: u32,
    classe: *const u16,
    opcoes: u32,
    acesso: u32,
    _seguranca: *const Seguranca,
    saida: *mut Handle,
    nova: *mut u32,
) -> u32 {
    if reservado != 0 {
        return ERRO_PARAMETRO_INVALIDO;
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        let classe = &largo(classe).unwrap_or_default();
        let p = Pedido {
            classe,
            opcoes,
            acesso,
        };
        criar_para(h, largo(nome), &p, saida, nova)
    }
}

/// # Safety
/// Como `RegCreateKeyExW`.
pub unsafe extern "win64" fn reg_create_key_w(
    h: Handle,
    nome: *const u16,
    saida: *mut Handle,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe { criar_simples(h, largo(nome), saida) }
}

/// # Safety
/// `saida` precisa ser nulo ou gravável.
unsafe fn criar_simples(h: Handle, nome: Option<Nome>, saida: *mut Handle) -> u32 {
    if saida.is_null() {
        return ERRO_PARAMETRO_INVALIDO;
    }
    let p = Pedido {
        classe: &[],
        opcoes: 0,
        acesso: MAXIMO,
    };
    // SAFETY: garantido por quem chama.
    unsafe { criar_para(h, nome.filter(|n| !n.is_empty()), &p, saida, null_mut()) }
}

pub extern "win64" fn reg_close_key(h: Handle) -> u32 {
    match raiz(h) {
        Some(q) if q < 8 && h >> 32 != 0 => {
            // Medido: também desfaz a troca feita por `RegOverridePredefKey`.
            let trocada = trocadas()[q].take();
            drop(trocada);
            0
        }
        Some(_) => ERRO_HANDLE_INVALIDO,
        None if canais::fechar(h) => 0,
        None => ERRO_HANDLE_INVALIDO,
    }
}

pub extern "win64" fn reg_flush_key(h: Handle) -> u32 {
    codigo(com_acesso(h, 0).and_then(|c| c.colmeia.despejar()))
}

pub extern "win64" fn reg_override_predef_key(h: Handle, nova: Handle) -> u32 {
    let Some(q) = raiz(h).filter(|q| *q < 8) else {
        return ERRO_HANDLE_INVALIDO;
    };
    if q == DO_USUARIO && nova != 0 && SEM_TROCA.load(std::sync::atomic::Ordering::SeqCst) {
        return ERRO_HANDLE_INVALIDO;
    }
    let nova = match nova {
        0 => None,
        n => match aberta(n) {
            Ok(c) => Some(c),
            Err(e) => return e,
        },
    };
    let velha = std::mem::replace(&mut trocadas()[q], nova);
    drop(velha);
    0
}

pub extern "win64" fn reg_disable_predefined_cache() -> u32 {
    SEM_TROCA.store(true, std::sync::atomic::Ordering::SeqCst);
    0
}

/// # Safety
/// `saida` precisa ser nulo ou gravável.
pub unsafe extern "win64" fn reg_open_current_user(acesso: u32, saida: *mut Handle) -> u32 {
    if saida.is_null() {
        return ERRO_PARAMETRO_INVALIDO;
    }
    let r = do_sistema(DO_USUARIO).and_then(|c| {
        let acesso = dar_acesso(acesso, false)?;
        Ok(entregar(ChaveAberta::nova(c.colmeia.clone(), c.no, acesso)))
    });
    // SAFETY: garantido por quem chama.
    unsafe { devolver(r, saida) }
}

/// Só a própria máquina: não há rede.
///
/// # Safety
/// `maquina` precisa ser nulo ou terminar em zero; `saida`, nulo ou gravável.
pub unsafe extern "win64" fn reg_connect_registry_w(
    maquina: *const u16,
    h: Handle,
    saida: *mut Handle,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        if largo(maquina).is_some_and(|m| !m.is_empty()) {
            return ERRO_REDE_NAO_ACHADA;
        }
        if saida.is_null() || raiz(h).is_none() {
            return ERRO_PARAMETRO_INVALIDO;
        }
        let nova = |c: Aberta| entregar(ChaveAberta::nova(c.colmeia.clone(), c.no, c.acesso));
        devolver(aberta(h).map(nova), saida)
    }
}

/// # Safety
/// `arquivo` precisa ser nulo ou terminar em zero; `saida`, nulo ou gravável.
pub unsafe extern "win64" fn reg_load_app_key_w(
    arquivo: *const u16,
    saida: *mut Handle,
    acesso: u32,
    opcoes: u32,
    reservado: u32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe { abrir_arquivo(largo(arquivo), saida, acesso, opcoes, reservado) }
}

/// # Safety
/// `saida` precisa ser nulo ou gravável.
unsafe fn abrir_arquivo(
    arquivo: Option<Nome>,
    saida: *mut Handle,
    acesso: u32,
    opcoes: u32,
    reservado: u32,
) -> u32 {
    const EXCLUSIVO: u32 = 1;
    let r = (|| {
        let nome = arquivo.filter(|a| !a.is_empty() && reservado == 0 && !saida.is_null());
        let nome = String::from_utf16_lossy(&nome.ok_or(ERRO_PARAMETRO_INVALIDO)?);
        let caminhos::Alvo::Local(l) = caminhos::localizar(&nome)? else {
            return Err(ERRO_NEGADO);
        };
        let pasta = l
            .dados
            .is_some_and(|d| d.tipo == basculante_plataforma::arquivos::Tipo::Pasta);
        exigir(!pasta, ERRO_PARTILHA)?;
        let c = loja::abrir_arquivo(&l.caminho, opcoes & EXCLUSIVO != 0)?;
        let acesso = dar_acesso(acesso, false)?;
        Ok(entregar(ChaveAberta::nova(c, RAIZ, acesso)))
    })();
    // SAFETY: garantido por quem chama.
    unsafe { devolver(r, saida) }
}

// Valores

type Conteudo = (u32, Vec<u8>);

fn consultar(h: Handle, nome: &[u16]) -> Result<Conteudo, u32> {
    let c = com_acesso(h, LER_VALOR)?;
    exigir(nome.len() < NOME_MAXIMO, ERRO_NOME_LONGO)?;
    let v = c
        .colmeia
        .ver(|a| a[c.no].valor(nome).map(|v| (v.tipo, v.dados.clone())));
    v.ok_or(ERRO_ARQUIVO_NAO_ACHADO)
}

/// Texto gravado sem o zero final ganha um, se sobrar espaço. O tamanho informado não muda.
///
/// # Safety
/// `para` precisa ter `cabe` bytes graváveis.
unsafe fn terminar(tipo: u32, dados: &[u8], para: *mut u8, cabe: usize) {
    let n = dados.len();
    if de_texto(tipo) && n > 2 && cabe >= n + 2 && !terminado(dados) {
        // SAFETY: cabe, pela conta acima.
        unsafe { copiar(&[0u8; 2], para.add(n & !1)) };
    }
}

/// # Safety
/// Ponteiros nulos ou válidos; `dados` com o espaço que `tamanho` diz.
pub unsafe extern "win64" fn reg_query_value_ex_w(
    h: Handle,
    nome: *const u16,
    reservado: *const u32,
    tipo: *mut u32,
    dados: *mut u8,
    tamanho: *mut u32,
) -> u32 {
    if !reservado.is_null() || !dados.is_null() && tamanho.is_null() {
        return ERRO_PARAMETRO_INVALIDO;
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        match consultar(h, &largo(nome).unwrap_or_default()) {
            Ok((t, v)) => {
                let cabe = tirar(tamanho);
                por(tipo, t);
                por(tamanho, v.len() as u32);
                if dados.is_null() {
                    return 0;
                }
                if cabe < v.len() {
                    return ERRO_HA_MAIS;
                }
                copiar(&v, dados);
                terminar(t, &v, dados, cabe);
                0
            }
            Err(e) => nao_achado(e, tipo, dados, tamanho),
        }
    }
}

/// # Safety
/// `tipo` e `tamanho` precisam ser nulos ou graváveis.
unsafe fn nao_achado(e: u32, tipo: *mut u32, dados: *const u8, tamanho: *mut u32) -> u32 {
    if matches!(
        e,
        ERRO_ARQUIVO_NAO_ACHADO | ERRO_ACABOU | ERRO_CHAVE_APAGADA
    ) {
        // SAFETY: garantido por quem chama.
        unsafe {
            por(tipo, 0);
            if dados.is_null() {
                por(tamanho, 0);
            }
        }
    }
    e
}

fn gravar(h: Handle, nome: &[u16], tipo: u32, dados: Vec<u8>) -> Result<(), u32> {
    let c = com_acesso(h, GRAVAR_VALOR)?;
    gravar_em(&c, c.no, nome, tipo, dados)
}

fn gravar_em(c: &ChaveAberta, no: u32, nome: &[u16], tipo: u32, dados: Vec<u8>) -> Result<(), u32> {
    exigir(nome.len() != NOME_MAXIMO, ERRO_NOME_LONGO)?;
    exigir(nome.len() <= NOME_DE_VALOR_MAXIMO, ERRO_PARAMETRO_INVALIDO)?;
    exigir(dados.len() <= DADOS_MAXIMO, ERRO_SEM_RECURSOS)?;
    c.colmeia.mudar(|l| {
        exigir(!l.arvore[no].apagado, ERRO_CHAVE_APAGADA)?;
        let alvo = ALVO_DA_LIGACAO.encode_utf16();
        let serve = !l.arvore[no].ligacao || tipo == LIGACAO && nome.iter().copied().eq(alvo);
        exigir(serve, ERRO_NEGADO)?;
        let igual = |v: &arvore::Valor| v.tipo == tipo && v.dados == dados;
        if !l.arvore[no].valor(nome).is_some_and(igual) {
            l.fazer(Mudanca::Gravar {
                no,
                nome: nome.to_vec(),
                tipo,
                dados,
            });
        }
        Ok(())
    })
}

/// Lê os dados a gravar. Se o texto não terminar em zero, mas houver um zero logo depois, ele
/// também vai: medido no Windows.
///
/// # Safety
/// `dados` precisa ser nulo ou ter `n` bytes.
unsafe fn a_gravar<T: Copy + Default + PartialEq>(
    tipo: u32,
    dados: *const u8,
    n: u32,
) -> Result<Vec<u8>, u32> {
    let (n, letra) = (n as usize, size_of::<T>());
    exigir(!dados.is_null() || n == 0, ERRO_ACESSO_A_MEMORIA)?;
    if n == 0 {
        return Ok(Vec::new());
    }
    // SAFETY: garantido por quem chama. O que vem depois pode não existir, e o sistema confere.
    unsafe {
        let mut v = std::slice::from_raw_parts(dados, n).to_vec();
        if de_texto(tipo) && n.is_multiple_of(letra) {
            let ultima = dados.add(n - letra).cast::<T>().read_unaligned();
            let mut seguinte = T::default();
            let depois = dados as usize + n;
            let para = &raw mut seguinte as usize;
            if ultima != T::default()
                && basculante_plataforma::paginas::copiar(depois, para, letra)
                && seguinte == T::default()
            {
                v.resize(n + letra, 0);
            }
        }
        Ok(v)
    }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero; `dados`, nulo ou com `n` bytes.
pub unsafe extern "win64" fn reg_set_value_ex_w(
    h: Handle,
    nome: *const u16,
    reservado: u32,
    tipo: u32,
    dados: *const u8,
    n: u32,
) -> u32 {
    if reservado != 0 {
        return ERRO_PARAMETRO_INVALIDO;
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        let nome = largo(nome).unwrap_or_default();
        codigo(a_gravar::<u16>(tipo, dados, n).and_then(|d| gravar(h, &nome, tipo, d)))
    }
}

fn tirar_valor(c: &ChaveAberta, no: u32, nome: &[u16]) -> Result<(), u32> {
    exigir(nome.len() < NOME_MAXIMO, ERRO_NOME_LONGO)?;
    c.colmeia.mudar(|l| {
        exigir(!l.arvore[no].apagado, ERRO_CHAVE_APAGADA)?;
        exigir(l.arvore[no].valor(nome).is_some(), ERRO_ARQUIVO_NAO_ACHADO)?;
        l.fazer(Mudanca::Tirar {
            no,
            nome: nome.to_vec(),
        });
        Ok(())
    })
}

fn apagar_valor(h: Handle, nome: &[u16]) -> Result<(), u32> {
    let c = com_acesso(h, GRAVAR_VALOR)?;
    tirar_valor(&c, c.no, nome)
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn reg_delete_value_w(h: Handle, nome: *const u16) -> u32 {
    // SAFETY: garantido por quem chama.
    codigo(apagar_valor(h, &unsafe { largo(nome) }.unwrap_or_default()))
}

/// Subchave de um handle, conferindo o acesso à subchave e não ao handle.
fn dentro(h: Handle, sub: Option<Nome>, acesso: u32) -> Result<Aberta, u32> {
    let Some(sub) = sub.filter(|s| !s.is_empty()) else {
        return com_acesso(h, acesso);
    };
    let nova = abrir(h, &sub, 0, acesso)?;
    let c = canais::chave(nova);
    canais::fechar(nova);
    c
}

fn apagar_valor_de(h: Handle, sub: Option<Nome>, nome: &[u16]) -> Result<(), u32> {
    let c = dentro(h, sub, GRAVAR_VALOR)?;
    tirar_valor(&c, c.no, nome)
}

/// # Safety
/// Os textos precisam ser nulos ou terminar em zero.
pub unsafe extern "win64" fn reg_delete_key_value_w(
    h: Handle,
    sub: *const u16,
    nome: *const u16,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        codigo(apagar_valor_de(
            h,
            largo(sub),
            &largo(nome).unwrap_or_default(),
        ))
    }
}

/// Grava um valor numa subchave, que é criada se faltar.
fn gravar_dentro(
    h: Handle,
    sub: Option<Nome>,
    nome: &[u16],
    tipo: u32,
    dados: Result<Vec<u8>, u32>,
) -> Result<(), u32> {
    let Some(sub) = sub.filter(|s| !s.is_empty()) else {
        return gravar(h, nome, tipo, dados?);
    };
    let p = Pedido {
        classe: &[],
        opcoes: 0,
        acesso: GRAVAR_VALOR,
    };
    let (nova, _) = criar(h, &sub, &p)?;
    let r = dados.and_then(|d| gravar(nova, nome, tipo, d));
    canais::fechar(nova);
    r
}

/// # Safety
/// Os textos precisam ser nulos ou terminar em zero; `dados`, nulo ou com `n` bytes.
pub unsafe extern "win64" fn reg_set_key_value_w(
    h: Handle,
    sub: *const u16,
    nome: *const u16,
    tipo: u32,
    dados: *const u8,
    n: u32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        let nome = largo(nome).unwrap_or_default();
        let dados = a_gravar::<u16>(tipo, dados, n);
        codigo(gravar_dentro(h, largo(sub), &nome, tipo, dados))
    }
}

/// O tamanho informado não é usado: vale o texto até o zero.
///
/// # Safety
/// Os textos precisam ser nulos ou terminar em zero.
pub unsafe extern "win64" fn reg_set_value_w(
    h: Handle,
    sub: *const u16,
    tipo: u32,
    dados: *const u16,
    _n: u32,
) -> u32 {
    if tipo != TEXTO || dados.is_null() {
        return ERRO_PARAMETRO_INVALIDO;
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        let texto = largo(dados).unwrap_or_default();
        codigo(gravar_dentro(
            h,
            largo(sub),
            &[],
            TEXTO,
            Ok(bytes(&[&texto[..], &[0]].concat())),
        ))
    }
}

/// Valor padrão de uma subchave.
fn padrao_de(h: Handle, sub: Option<Nome>) -> Result<Option<Conteudo>, u32> {
    let c = dentro(h, sub, LER_VALOR)?;
    Ok(c.colmeia
        .ver(|a| a[c.no].valor(&[]).map(|v| (v.tipo, v.dados.clone()))))
}

/// # Safety
/// `sub` precisa ser nulo ou terminar em zero; `dados`, nulo ou com o espaço que `tamanho` diz.
pub unsafe extern "win64" fn reg_query_value_w(
    h: Handle,
    sub: *const u16,
    dados: *mut u8,
    tamanho: *mut i32,
) -> u32 {
    if !dados.is_null() && tamanho.is_null() {
        return ERRO_PARAMETRO_INVALIDO;
    }
    let tamanho = tamanho.cast::<u32>();
    // SAFETY: garantido por quem chama.
    unsafe {
        let (tipo, v) = match padrao_de(h, largo(sub)) {
            Err(e) => return e,
            Ok(v) => v.unwrap_or((TEXTO, vec![0; 2])),
        };
        let cabe = tirar(tamanho);
        if v.len() % 2 == 0 && terminado(&v) || !de_texto(tipo) {
            if matches!(tipo, TEXTO | EXPANDIR) {
                por(tamanho, v.len() as u32);
            }
        } else if v.is_empty() {
            return 0;
        }
        if !dados.is_null() {
            if cabe < v.len() {
                return ERRO_HA_MAIS;
            }
            copiar(&v, dados);
            terminar(TEXTO, &v, dados, cabe);
        }
        match tipo {
            TEXTO => 0,
            EXPANDIR => {
                let inteiro = expandido(&v);
                if !dados.is_null() && inteiro.len() * 2 <= cabe {
                    copiar(&inteiro, dados.cast());
                }
                // Medido: aqui o tamanho vem em letras.
                por(tamanho, inteiro.len() as u32);
                0
            }
            _ => ERRO_TIPO_ERRADO,
        }
    }
}

/// Texto com as variáveis trocadas e um zero no fim.
fn expandido(dados: &[u8]) -> Nome {
    let letras = letras(dados);
    let texto = letras.split(|u| *u == 0).next().unwrap_or_default();
    let texto = ambiente::expandir(&String::from_utf16_lossy(texto), ambiente::valor);
    texto.encode_utf16().chain([0]).collect()
}

// `RegGetValue`

const SEM_EXPANDIR: u32 = 0x1000_0000;
const ZERAR: u32 = 0x2000_0000;
/// Tipos aceitos, na ordem dos bits do pedido.
const TIPOS: [(u32, u32); 7] = [
    (1, 0),
    (2, 1),
    (4, 2),
    (8, 3),
    (0x10, 4),
    (0x20, 7),
    (0x40, 11),
];

/// O que `RegGetValue` responde, nas duas larguras de letra.
struct Obtido {
    resultado: u32,
    tipo: u32,
    tamanho: usize,
    /// O que fica no destino, mesmo que falhe.
    escrito: Vec<u8>,
}

/// Bytes para guardar `dados` com os `zeros` finais que o tipo pede.
fn com_zeros(dados: &[u8], letra: usize, zeros: usize) -> Vec<u8> {
    let mut v = dados[..dados.len() / letra * letra].to_vec();
    let faltam = |v: &[u8]| {
        let fim = v
            .rchunks_exact(letra)
            .take_while(|l| l.iter().all(|b| *b == 0));
        zeros.saturating_sub(fim.count())
    };
    while faltam(&v) > 0 {
        v.resize(v.len() + letra, 0);
    }
    v
}

/// `cru` são os dados na largura do pedido; `cabe`, o espaço, ou `None` se só se quer o tamanho.
fn obter(
    opcoes: u32,
    (tipo, cru): (u32, &[u8]),
    cabe: Option<usize>,
    letra: usize,
    expandido: impl FnOnce() -> Vec<u8>,
) -> Obtido {
    let n = cru.len();
    let expande = tipo == EXPANDIR && opcoes & SEM_EXPANDIR == 0;
    let zeros = match tipo {
        VARIOS => 2,
        TEXTO | EXPANDIR => 1,
        _ => 0,
    };
    let certo = com_zeros(cru, letra, zeros);
    let mut o = Obtido {
        resultado: 0,
        tipo: if expande { TEXTO } else { tipo },
        tamanho: 0,
        escrito: Vec::new(),
    };
    if expande {
        let inteiro = expandido();
        // Medido: a versão curta sempre conta uma letra a mais.
        let pede = inteiro.len() + if letra == 1 { 1 } else { 0 };
        o.tamanho = certo.len().max(pede);
        if let Some(cabe) = cabe {
            if cabe < certo.len() || cabe < n {
                o.resultado = ERRO_HA_MAIS;
            } else if cabe < pede {
                o.resultado = ERRO_HA_MAIS;
                o.escrito = certo;
                o.escrito[..letra].fill(0);
            } else {
                o.tamanho = certo.len().max(inteiro.len());
                o.escrito = certo;
                o.escrito.resize(o.tamanho, 0);
                o.escrito[..inteiro.len()].copy_from_slice(&inteiro);
            }
        }
    } else {
        o.tamanho = n + zeros * letra;
        if let Some(cabe) = cabe {
            if cabe < n {
                o.resultado = ERRO_HA_MAIS;
            } else if zeros > 0 && cabe < certo.len() {
                o.resultado = ERRO_HA_MAIS;
                o.tamanho = if letra == 1 { o.tamanho } else { certo.len() };
                // Medido: dos zeros que faltam, entram os que couberem.
                o.escrito = cru.to_vec();
                let certos = cabe / letra * letra;
                o.escrito.resize(n.max(certos), 0);
                o.escrito[..certos].copy_from_slice(&certo[..certos]);
            } else {
                o.escrito = if zeros > 0 { certo } else { cru.to_vec() };
                o.tamanho = o.escrito.len();
            }
        }
    }
    let aceito = |(bit, t): &(u32, u32)| opcoes & bit != 0 && *t == o.tipo;
    if opcoes & 0xffff != 0xffff && !TIPOS.iter().any(aceito) {
        o.resultado = ERRO_TIPO_DO_VALOR;
    } else if o.tipo == 3 && (opcoes & 0xffff == 0x18 && n > 4 || opcoes & 0xffff == 0x48 && n > 8)
    {
        o.resultado = ERRO_TAMANHO_DO_VALOR;
    }
    o
}

fn conferir_opcoes(opcoes: u32) -> Result<(), u32> {
    const VISAO: u32 = 0x3_0000;
    exigir(
        opcoes & 0xffff != 0 && opcoes & VISAO != VISAO,
        ERRO_PARAMETRO_INVALIDO,
    )
}

/// # Safety
/// Os textos precisam ser nulos ou terminar em zero; `dados`, nulo ou com o espaço que `tamanho`
/// diz; `tipo`, nulo ou gravável.
pub unsafe extern "win64" fn reg_get_value_w(
    h: Handle,
    sub: *const u16,
    nome: *const u16,
    opcoes: u32,
    tipo: *mut u32,
    dados: *mut u8,
    tamanho: *mut u32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        let obtido =
            |v: &Conteudo, cabe| obter(opcoes, (v.0, &v.1), cabe, 2, || bytes(&expandido(&v.1)));
        obter_para(
            h,
            largo(sub),
            largo(nome),
            opcoes,
            (tipo, dados, tamanho),
            obtido,
        )
    }
}

type Saidas = (*mut u32, *mut u8, *mut u32);

/// # Safety
/// As saídas precisam ser como em `RegGetValueW`.
unsafe fn obter_para(
    h: Handle,
    sub: Option<Nome>,
    nome: Option<Nome>,
    opcoes: u32,
    (tipo, dados, tamanho): Saidas,
    obtido: impl FnOnce(&Conteudo, Option<usize>) -> Obtido,
) -> u32 {
    let nome = nome.unwrap_or_default();
    // SAFETY: garantido por quem chama.
    unsafe {
        let cabe = tirar(tamanho);
        let r = (|| {
            exigir(
                dados.is_null() || !tamanho.is_null(),
                ERRO_PARAMETRO_INVALIDO,
            )?;
            conferir_opcoes(opcoes)?;
            // Medido: sem subchave, só a leitura falha, e ela já responde pelo tipo.
            let na_propria = sub.as_ref().is_none_or(Vec::is_empty);
            let c = match dentro(h, sub, LER_VALOR) {
                Err(ERRO_CHAVE_APAGADA) if na_propria => {
                    return Err(nao_achado(ERRO_CHAVE_APAGADA, tipo, dados, tamanho));
                }
                c => c?,
            };
            let v = c
                .colmeia
                .ver(|a| a[c.no].valor(&nome).map(|v| (v.tipo, v.dados.clone())));
            let Some(v) = v else {
                // Só quando a chave existe e o valor não.
                return Err(nao_achado(ERRO_ARQUIVO_NAO_ACHADO, tipo, dados, tamanho));
            };
            Ok(obtido(&v, (!dados.is_null()).then_some(cabe)))
        })();
        let erro = match r {
            Ok(o) => {
                por(tipo, o.tipo);
                por(tamanho, o.tamanho as u32);
                if !dados.is_null() {
                    copiar(&o.escrito[..o.escrito.len().min(cabe)], dados);
                }
                o.resultado
            }
            Err(e) => e,
        };
        if erro != 0 && opcoes & ZERAR != 0 && !dados.is_null() {
            dados.write_bytes(0, cabe);
        }
        erro
    }
}

// Listas

/// Nome e classe da filha número `i`, e quando mudou.
fn filha(h: Handle, i: u32) -> Result<(Nome, Nome, u64), u32> {
    let c = com_acesso(h, LISTAR)?;
    let f = c.colmeia.ver(|a| {
        let f = &a[a[c.no].filhas().nth(i as usize)?];
        Some((f.nome.clone(), f.classe.clone(), f.modificada))
    });
    f.ok_or(ERRO_ACABOU)
}

/// # Safety
/// Destinos nulos ou com o espaço que os tamanhos dizem, em letras.
pub unsafe extern "win64" fn reg_enum_key_ex_w(
    h: Handle,
    i: u32,
    nome: *mut u16,
    tamanho: *mut u32,
    reservado: *const u32,
    classe: *mut u16,
    tamanho_da_classe: *mut u32,
    quando: *mut u64,
) -> u32 {
    let sem_tamanho = !classe.is_null() && tamanho_da_classe.is_null();
    if tamanho.is_null() || !reservado.is_null() || sem_tamanho {
        return ERRO_PARAMETRO_INVALIDO;
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        let (n, c, t) = match filha(h, i) {
            Ok(f) => f,
            Err(e) => {
                por(tamanho_da_classe, 0);
                return e;
            }
        };
        let cabe = if nome.is_null() { 0 } else { tirar(tamanho) };
        if cabe <= n.len() || !classe.is_null() && tirar(tamanho_da_classe) <= c.len() {
            por(tamanho_da_classe, 0);
            return ERRO_HA_MAIS;
        }
        copiar(&[&n[..], &[0]].concat(), nome);
        por(tamanho, n.len() as u32);
        if !classe.is_null() {
            copiar(&[&c[..], &[0]].concat(), classe);
        }
        por(
            tamanho_da_classe,
            if classe.is_null() { 0 } else { c.len() as u32 },
        );
        por(quando, t);
        0
    }
}

/// # Safety
/// `nome` precisa ser nulo ou ter `cabe` letras.
pub unsafe extern "win64" fn reg_enum_key_w(h: Handle, i: u32, nome: *mut u16, cabe: u32) -> u32 {
    let mut cabe = cabe;
    let sem = null_mut::<u32>();
    // SAFETY: garantido por quem chama.
    unsafe { reg_enum_key_ex_w(h, i, nome, &mut cabe, sem, null_mut(), sem, null_mut()) }
}

fn valor_numero(h: Handle, i: u32) -> Result<(Nome, Conteudo), u32> {
    let c = com_acesso(h, LER_VALOR)?;
    let v = c.colmeia.ver(|a| {
        let v = a[c.no].valores.get(i as usize)?;
        Some((v.nome.clone(), (v.tipo, v.dados.clone())))
    });
    v.ok_or(ERRO_ACABOU)
}

/// Quando os dados não cabem, o nome ainda é entregue se os dois couberem na área de passagem.
/// As medidas dela foram tiradas do Windows.
fn nome_cabe_junto(nome: &[u16], dados: &[u8], letras: usize, bytes: usize) -> bool {
    const CABECALHO: usize = 20;
    const MENOR_AREA: usize = 220;
    let pedido = letras * 2 + bytes;
    let area = if pedido + CABECALHO < MENOR_AREA {
        MENOR_AREA
    } else {
        pedido
    };
    (CABECALHO + nome.len() * 2).next_multiple_of(8) + dados.len() <= area
}

/// # Safety
/// Destinos nulos ou com o espaço que os tamanhos dizem: em letras o nome, em bytes os dados.
pub unsafe extern "win64" fn reg_enum_value_w(
    h: Handle,
    i: u32,
    nome: *mut u16,
    tamanho: *mut u32,
    reservado: *const u32,
    tipo: *mut u32,
    dados: *mut u8,
    tamanho_dos_dados: *mut u32,
) -> u32 {
    let sem_nome = nome.is_null() || tamanho.is_null();
    if sem_nome || !reservado.is_null() || !dados.is_null() && tamanho_dos_dados.is_null() {
        return ERRO_PARAMETRO_INVALIDO;
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        let (n, (t, v)) = match valor_numero(h, i) {
            Ok(v) => v,
            Err(e) => return nao_achado(e, tipo, dados, tamanho_dos_dados),
        };
        let cabe = tirar(tamanho_dos_dados);
        por(tipo, t);
        por(tamanho_dos_dados, v.len() as u32);
        let falta = !dados.is_null() && cabe < v.len();
        if tirar(tamanho) <= n.len() || falta && !nome_cabe_junto(&n, &v, tirar(tamanho), cabe) {
            return ERRO_HA_MAIS;
        }
        copiar(&[&n[..], &[0]].concat(), nome);
        por(tamanho, n.len() as u32);
        if dados.is_null() {
            return 0;
        }
        if cabe < v.len() {
            return ERRO_HA_MAIS;
        }
        copiar(&v, dados);
        terminar(t, &v, dados, cabe);
        0
    }
}

/// O que `RegQueryInfoKey` conta, menos a classe.
struct Contagem {
    classe: Nome,
    numeros: [u32; 7],
    quando: u64,
}

fn contar(h: Handle) -> Result<Contagem, u32> {
    let c = com_acesso(h, LER_VALOR)?;
    Ok(c.colmeia.ver(|a| {
        let n = &a[c.no];
        let [nome, classe, valor, dados] = n.maiores;
        let (filhas, valores) = (n.quantas() as u32, n.valores.len() as u32);
        let seguranca = a.seguranca().len() as u32;
        Contagem {
            classe: n.classe.clone(),
            numeros: [filhas, nome, classe, valores, valor, dados, seguranca],
            quando: n.modificada,
        }
    }))
}

/// # Safety
/// `classe` precisa ser nulo ou ter o espaço que `tamanho` diz; os outros, nulos ou graváveis.
pub unsafe extern "win64" fn reg_query_info_key_w(
    h: Handle,
    classe: *mut u16,
    tamanho: *mut u32,
    reservado: *const u32,
    filhas: *mut u32,
    maior_filha: *mut u32,
    maior_classe: *mut u32,
    valores: *mut u32,
    maior_valor: *mut u32,
    maior_dado: *mut u32,
    seguranca: *mut u32,
    quando: *mut u64,
) -> u32 {
    let para = [
        filhas,
        maior_filha,
        maior_classe,
        valores,
        maior_valor,
        maior_dado,
        seguranca,
    ];
    // SAFETY: garantido por quem chama.
    unsafe {
        informar(
            h,
            classe.is_null(),
            tamanho,
            reservado,
            para,
            quando,
            |c, cabe| {
                let n = c.len();
                if cabe > n {
                    copiar(&[&c[..], &[0]].concat(), classe);
                }
                match cabe {
                    _ if cabe > n => (0, n, true),
                    // Medido: quando só falta o zero, o erro é outro.
                    _ if cabe == n => (ERRO_BUFFER_PEQUENO, n - 1, true),
                    _ => (ERRO_HA_MAIS, n, false),
                }
            },
        )
    }
}

/// Entrega os números e a classe, que `escrever` copia para um espaço que não é zero. Ela devolve o
/// resultado, o tamanho a informar e se os números também vão.
///
/// # Safety
/// Os ponteiros precisam ser nulos ou graváveis.
unsafe fn informar(
    h: Handle,
    sem_classe: bool,
    tamanho: *mut u32,
    reservado: *const u32,
    para: [*mut u32; 7],
    quando: *mut u64,
    escrever: impl FnOnce(Nome, usize) -> (u32, usize, bool),
) -> u32 {
    if !reservado.is_null() || !sem_classe && tamanho.is_null() {
        return ERRO_PARAMETRO_INVALIDO;
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        let cabe = if sem_classe { 0 } else { tirar(tamanho) };
        let (r, n, c) = match contar(h) {
            Err(e) => (e, 0, None),
            Ok(c) if cabe == 0 => {
                // Medido: sem espaço, o tamanho só vem junto com o da maior classe.
                let n = if para[2].is_null() { 0 } else { c.classe.len() };
                (0, n, Some(c))
            }
            Ok(mut c) => {
                let (r, n, vao) = escrever(std::mem::take(&mut c.classe), cabe);
                (r, n, vao.then_some(c))
            }
        };
        por(tamanho, n as u32);
        let (numeros, t) = c.map_or(([0; 7], 0), |c| (c.numeros, c.quando));
        para.into_iter().zip(numeros).for_each(|(p, n)| por(p, n));
        por(quando, t);
        r
    }
}

/// Um dos valores pedidos a `RegQueryMultipleValues`.
#[repr(C)]
pub struct Pedida<T> {
    nome: *const T,
    tamanho: u32,
    onde: usize,
    tipo: u32,
}

/// # Safety
/// `pedidas` precisa ter `n` itens com nomes válidos; `dados`, nulo ou com o espaço de `tamanho`.
pub unsafe extern "win64" fn reg_query_multiple_values_w(
    h: Handle,
    pedidas: *mut Pedida<u16>,
    n: u32,
    dados: *mut u8,
    tamanho: *mut u32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe { varios(h, pedidas, n, dados, tamanho, |p| largo(p), |(_, v)| v) }
}

/// # Safety
/// Como `RegQueryMultipleValuesW`.
unsafe fn varios<T>(
    h: Handle,
    pedidas: *mut Pedida<T>,
    n: u32,
    dados: *mut u8,
    tamanho: *mut u32,
    nome: impl Fn(*const T) -> Option<Nome>,
    converter: impl Fn(Conteudo) -> Vec<u8>,
) -> u32 {
    const ALINHAR: usize = 4;
    if tamanho.is_null() {
        return ERRO_PARAMETRO_INVALIDO;
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        let mut achados = Vec::new();
        let mut fim = 0usize;
        for i in 0..n as usize {
            let p = (&raw const (*pedidas.add(i)).nome).read_unaligned();
            match consultar(h, &nome(p).unwrap_or_default()) {
                Ok(v) => {
                    let (tipo, v) = (v.0, converter(v));
                    let onde = fim.next_multiple_of(ALINHAR);
                    fim = onde + v.len();
                    achados.push((tipo, onde, v));
                }
                Err(e) => {
                    por(tamanho, 0);
                    return e;
                }
            }
        }
        let cabe = if dados.is_null() { 0 } else { tirar(tamanho) };
        por(tamanho, fim as u32);
        let mut anterior = 0;
        for (_, onde, v) in &achados {
            if onde + v.len() <= cabe {
                dados.add(anterior).write_bytes(0, onde - anterior);
                copiar(v, dados.add(*onde));
                anterior = onde + v.len();
            }
        }
        if cabe < fim {
            return ERRO_HA_MAIS;
        }
        for (i, (tipo, onde, v)) in achados.iter().enumerate() {
            let p = pedidas.add(i);
            por(&raw mut (*p).tamanho, v.len() as u32);
            por(&raw mut (*p).onde, dados as usize + onde);
            por(&raw mut (*p).tipo, *tipo);
        }
        0
    }
}

// Apagar, renomear e copiar

/// Localiza a chave a mexer. O acesso do handle não importa.
fn alvo(h: Handle, nome: &[u16]) -> Result<Aberta, u32> {
    let partes = partes(nome)?;
    for c in origens(h)? {
        viva(&c)?;
        let achada = c.colmeia.ver(|a| andar(a, c.no, &partes, true));
        if let Some(no) = achada {
            exigir(!protegida(&c.colmeia, no), ERRO_NEGADO)?;
            return Ok(ChaveAberta::nova(c.colmeia.clone(), no, TUDO));
        }
    }
    Err(ERRO_ARQUIVO_NAO_ACHADO)
}

fn apagar_chave(h: Handle, nome: Option<Nome>, visao: u32, reservado: u32) -> Result<(), u32> {
    aberta(h)?;
    let nome = nome.ok_or(ERRO_PARAMETRO_INVALIDO)?;
    exigir(reservado == 0, ERRO_PARAMETRO_INVALIDO)?;
    conferir_visoes(visao)?;
    let c = alvo(h, &nome)?;
    c.colmeia.mudar(|l| {
        exigir(!l.arvore[c.no].apagado, ERRO_ARQUIVO_NAO_ACHADO)?;
        exigir(c.no != RAIZ && l.arvore[c.no].quantas() == 0, ERRO_NEGADO)?;
        l.fazer(Mudanca::Apagar { no: c.no });
        Ok(())
    })
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn reg_delete_key_ex_w(
    h: Handle,
    nome: *const u16,
    visao: u32,
    reservado: u32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    codigo(apagar_chave(h, unsafe { largo(nome) }, visao, reservado))
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn reg_delete_key_w(h: Handle, nome: *const u16) -> u32 {
    // SAFETY: garantido por quem chama.
    codigo(apagar_chave(h, unsafe { largo(nome) }, 0, 0))
}

/// Apaga tudo o que há dentro da chave, das mais fundas para fora.
fn esvaziar(l: &mut Lote, no: u32) {
    let filhas: Vec<u32> = l.arvore[no].filhas().collect();
    for f in filhas {
        esvaziar(l, f);
        l.fazer(Mudanca::Apagar { no: f });
    }
}

fn apagar_arvore(h: Handle, nome: Option<Nome>) -> Result<(), u32> {
    let nome = nome.unwrap_or_default();
    let handle = aberta(h)?;
    let c = alvo(h, &nome)?;
    c.colmeia.mudar(|l| {
        esvaziar(l, c.no);
        if !nome.is_empty() {
            exigir(c.no != RAIZ, ERRO_NEGADO)?;
            l.fazer(Mudanca::Apagar { no: c.no });
            return Ok(());
        }
        let nomes: Vec<Nome> = l.arvore[c.no]
            .valores
            .iter()
            .map(|v| v.nome.clone())
            .collect();
        // Medido: as filhas vão embora com qualquer acesso; os valores dependem do que o handle pode.
        let precisa = if nomes.is_empty() {
            LER_VALOR
        } else {
            LER_VALOR | GRAVAR_VALOR
        };
        exigir(handle.acesso & precisa == precisa, ERRO_NEGADO)?;
        for nome in nomes {
            l.fazer(Mudanca::Tirar { no: c.no, nome });
        }
        Ok(())
    })
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn reg_delete_tree_w(h: Handle, nome: *const u16) -> u32 {
    // SAFETY: garantido por quem chama.
    codigo(apagar_arvore(h, unsafe { largo(nome) }))
}

/// # Safety
/// Os textos precisam ser nulos ou terminar em zero.
pub unsafe extern "win64" fn reg_rename_key(h: Handle, sub: *const u16, novo: *const u16) -> u32 {
    // SAFETY: garantido por quem chama.
    let (sub, novo) = unsafe { (largo(sub), largo(novo).unwrap_or_default()) };
    codigo((|| {
        let handle = aberta(h)?;
        let c = alvo(h, sub.as_deref().unwrap_or_default())?;
        let bom = !novo.is_empty() && !novo.contains(&BARRA);
        exigir(
            bom && novo.len() <= COMPONENTE_MAXIMO,
            ERRO_PARAMETRO_INVALIDO,
        )?;
        // Medido: com nome, mesmo vazio, a chave é aberta de novo e o acesso do handle não conta.
        const ESCREVER: u32 = 0x2_0006;
        let mexe = sub.is_some() || handle.acesso & ESCREVER == ESCREVER;
        exigir(mexe, ERRO_NEGADO)?;
        exigir(c.no != RAIZ, ERRO_NEGADO)?;
        c.colmeia.mudar(|l| {
            exigir(!l.arvore[c.no].apagado, ERRO_CHAVE_APAGADA)?;
            let mae = l.arvore[c.no].mae;
            exigir(l.arvore[mae].filha(&novo).is_none(), ERRO_NEGADO)?;
            l.fazer(Mudanca::Renomear {
                no: c.no,
                nome: novo,
            });
            Ok(())
        })
    })())
}

/// Cópia de uma chave com tudo o que há dentro, tirada antes de começar a gravar.
struct Copia {
    nome: Nome,
    classe: Nome,
    valores: Vec<(Nome, Conteudo)>,
    filhas: Vec<Copia>,
}

fn copiar_de(a: &Arvore, no: u32) -> Copia {
    let n = &a[no];
    Copia {
        nome: n.nome.clone(),
        classe: n.classe.clone(),
        valores: n
            .valores
            .iter()
            .map(|v| (v.nome.clone(), (v.tipo, v.dados.clone())))
            .collect(),
        filhas: n.filhas().map(|f| copiar_de(a, f)).collect(),
    }
}

fn copiar_para(para: &ChaveAberta, no: u32, c: Copia) -> Result<(), u32> {
    for (nome, (tipo, dados)) in c.valores {
        gravar_em(para, no, &nome, tipo, dados)?;
    }
    for f in c.filhas {
        let base = ChaveAberta::nova(para.colmeia.clone(), no, TUDO);
        let p = Pedido {
            classe: &f.classe,
            opcoes: 0,
            acesso: TUDO,
        };
        let (nova, _) = criar_partes(&base, std::slice::from_ref(&f.nome), &p)?;
        copiar_para(para, nova, f)?;
    }
    Ok(())
}

/// # Safety
/// `sub` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn reg_copy_tree_w(h: Handle, sub: *const u16, para: Handle) -> u32 {
    // SAFETY: garantido por quem chama.
    let sub = unsafe { largo(sub) };
    codigo((|| {
        let para = aberta(para)?;
        let de = dentro(h, sub, LER_VALOR | LISTAR)?;
        viva(&para)?;
        // Medido: não copia para dentro de um arquivo aberto por `RegLoadAppKey`, e o erro muda se a
        // chave de origem tem classe.
        if !para.colmeia.do_sistema || !de.colmeia.do_sistema {
            let com_classe = de.colmeia.ver(|a| !a[de.no].classe.is_empty());
            return Err(if com_classe {
                ERRO_PARAMETRO_INVALIDO
            } else {
                ERRO_NEGADO
            });
        }
        exigir(para.acesso & GRAVACAO == GRAVACAO, ERRO_NEGADO)?;
        let copia = de.colmeia.ver(|a| copiar_de(a, de.no));
        copiar_para(&para, para.no, copia)
    })())
}

/// Avisa só mudanças feitas por este processo, ou vistas por ele numa consulta.
pub extern "win64" fn reg_notify_change_key_value(
    h: Handle,
    com_filhas: i32,
    filtro: u32,
    evento: Handle,
    depois: i32,
) -> u32 {
    const CONHECIDOS: u32 = 0x1000_000f;
    codigo((|| {
        aberta(h).map_or_else(|e| exigir(e != ERRO_HANDLE_INVALIDO, e), |_| Ok(()))?;
        let certo = (depois == 0 || evento != 0) && filtro & !CONHECIDOS == 0;
        exigir(certo, ERRO_PARAMETRO_INVALIDO)?;
        let c = com_acesso(h, AVISAR)?;
        let conhecidos = MUDOU_FILHA | MUDOU_VALOR;
        if depois != 0 {
            let o = canais::objeto(evento)?;
            objetos::acender(&o, false);
            c.vigiar(filtro & conhecidos, com_filhas != 0, o);
            return Ok(());
        }
        let o = objetos::evento_solto();
        let h = por_na_tabela(Coisa::Objeto(o.clone(), canais::TUDO), false);
        c.vigiar(filtro & conhecidos, com_filhas != 0, o);
        objetos::wait_for_single_object(h, u32::MAX);
        canais::fechar(h);
        Ok(())
    })())
}
