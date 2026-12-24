//! Abrir outros programas. Requisitos em `specs/A02/SPEC.md`.
//!
//! O filho é outro processo do carregador. Tudo que ele precisa saber vai num pacote: programa,
//! linha de comando, pasta, ambiente, dados de início e handles herdados, com os mesmos números.

use crate::caminhos::{completar, ler_nome, localizar, Alvo};
use crate::canais::{self, por_na_tabela, Acesso, Coisa};
use crate::objetos::{ler_nome_curto, Estado, Objeto};
use crate::*;
use basculante_plataforma::arquivos::{Abertura, Arquivo, Caminho, Tipo};
use basculante_plataforma::processos;
use std::sync::{Arc, Mutex, OnceLock, Weak};

/// `STARTUPINFOW`, com os endereços e handles como números.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Inicio {
    tamanho: u32,
    folga: u32,
    reservado: usize,
    mesa: usize,
    titulo: usize,
    /// Posição, tamanho, colunas, linhas e cor.
    janela: [u32; 7],
    opcoes: u32,
    mostrar: u16,
    extra_tamanho: u16,
    folga2: u32,
    /// Bytes que a biblioteca C usa para passar os arquivos abertos.
    extra: usize,
    padroes: [usize; 3],
}
const _: () = assert!(size_of::<Inicio>() == 104);
const USA_PADROES: u32 = 0x100;

/// `PROCESS_INFORMATION`
#[repr(C)]
pub struct Criado {
    processo: usize,
    thread: usize,
    id: u32,
    id_da_thread: u32,
}

#[derive(Default)]
struct Pacote(Vec<u8>);

impl Pacote {
    fn numero(&mut self, n: u64) {
        self.0.extend(n.to_le_bytes());
    }
    fn bytes(&mut self, b: &[u8]) {
        self.numero(b.len() as u64);
        self.0.extend(b);
    }
}

struct Leitor<'a>(&'a [u8]);

impl<'a> Leitor<'a> {
    fn tirar(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn numero(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.tirar(8)?.try_into().ok()?))
    }
    fn bytes(&mut self) -> Option<&'a [u8]> {
        let n = self.numero()?;
        self.tirar(n as usize)
    }
    fn texto(&mut self) -> Option<String> {
        String::from_utf8(self.bytes()?.to_vec()).ok()
    }
}

/// O que o carregador precisa para abrir o programa pedido por outro processo.
pub struct Recebido {
    /// No hospedeiro.
    pub programa: Caminho,
    pub caminho: String,
    pub linha: String,
    pub pasta: String,
}

static INICIO: OnceLock<Inicio> = OnceLock::new();

/// Endereço de uma cópia que dura até o fim do processo.
fn fixar<T>(dados: Vec<T>) -> usize {
    Box::leak(dados.into_boxed_slice()).as_ptr() as usize
}

/// Lê o pacote do pai e já adota o ambiente, os handles e os dados de início.
///
/// # Safety
/// `fd` precisa ser o número recebido na linha de comando, usado só aqui, uma vez.
pub unsafe fn receber(fd: i32) -> Option<Recebido> {
    // SAFETY: garantido por quem chama.
    let pacote = unsafe { processos::receber(fd) }?;
    let mut p = Leitor(&pacote);
    let recebido = Recebido {
        programa: p.texto()?.into(),
        caminho: p.texto()?,
        linha: p.texto()?,
        pasta: p.texto()?,
    };
    let mut variaveis = Vec::new();
    for _ in 0..p.numero()? {
        variaveis.push((p.texto()?, p.texto()?));
    }
    ambiente::iniciar(variaveis);

    let largo = |t: String| fixar(t.encode_utf16().chain([0]).collect());
    let mut inicio = Inicio {
        tamanho: 104,
        reservado: largo(String::new()),
        mesa: largo(String::new()),
        titulo: largo(p.texto()?),
        opcoes: p.numero()? as u32,
        mostrar: p.numero()? as u16,
        ..Inicio::default()
    };
    for j in &mut inicio.janela {
        *j = p.numero()? as u32;
    }
    let extra = p.bytes()?.to_vec();
    inicio.extra_tamanho = extra.len() as u16;
    if !extra.is_empty() {
        inicio.extra = fixar(extra);
    }
    let mut padroes = [0; 3];
    for h in &mut padroes {
        *h = p.numero()? as usize;
    }
    if inicio.opcoes & USA_PADROES != 0 {
        inicio.padroes = padroes;
    }
    let _ = INICIO.set(inicio);

    let mut herdados = Vec::new();
    for _ in 0..p.numero()? {
        let handle = p.numero()? as usize;
        let numero = p.numero()? as i64;
        let bits = p.numero()?;
        let acesso = Acesso {
            ler: bits & 1 != 0,
            gravar: bits & 2 != 0,
            acrescentar: bits & 4 != 0,
            apagar: bits & 8 != 0,
            executar: bits & 64 != 0,
            datar: bits & 128 != 0,
            partilha: (bits >> 32) as u32,
        };
        // SAFETY: o pai abriu este descritor só para nós, e cada um aparece uma vez.
        let arquivo = (numero >= 0).then(|| unsafe { Arquivo::herdado(numero as i32) });
        herdados.push((handle, arquivo, acesso, bits & 16 != 0, bits & 32 != 0));
    }
    canais::adotar(padroes, herdados);
    Some(recebido)
}

/// Título com que o console começa: o que o pai pediu ou o caminho do programa.
pub fn titulo() -> Vec<u16> {
    match INICIO.get().map_or(0, |i| i.titulo) as *const u16 {
        // SAFETY: `receber` deixou ali um texto terminado em zero que dura até o fim.
        t if !t.is_null() => unsafe { std::slice::from_raw_parts(t, texto::tamanho(t)) }.to_vec(),
        _ => processo::dados().caminho.encode_utf16().collect(),
    }
}

/// # Safety
/// `info` precisa apontar para 104 bytes graváveis.
pub unsafe extern "win64" fn get_startup_info(info: *mut Inicio) {
    let dados = INICIO.get_or_init(|| Inicio {
        tamanho: 104,
        ..Inicio::default()
    });
    // SAFETY: garantido por quem chama.
    unsafe { info.write_unaligned(*dados) };
}

/// Procura o programa pelas regras documentadas. Devolve o caminho no Windows e no hospedeiro.
fn achar(nome: &str) -> Option<(String, Caminho, Tipo)> {
    match localizar(&completar(nome)?).ok()? {
        Alvo::Local(l) => Some((completar(nome)?, l.caminho, l.dados?.tipo)),
        Alvo::Nulo => None,
    }
}

/// Programa citado na linha de comando, ainda sem pasta.
fn procurar(nome: &str) -> Option<(String, Caminho, Tipo)> {
    let ultimo = nome.rsplit(['\\', '/', ':']).next().unwrap_or(nome);
    let nome = match ultimo.contains('.') {
        true => nome.to_string(),
        false => format!("{nome}.exe"),
    };
    if ultimo.len() < nome.len() && nome.contains(['\\', '/', ':']) {
        return achar(&nome);
    }
    let programa = &processo::dados().caminho;
    let pasta = programa.rsplit_once('\\').map_or("", |(p, _)| p);
    let so_no_caminho = ambiente::valor("NoDefaultCurrentDirectoryInExePath").is_some();
    let caminho = ambiente::valor("PATH").unwrap_or_default();
    let mut pastas = [pasta]
        .into_iter()
        .chain((!so_no_caminho).then_some("."))
        .chain([crate::caminhos::SISTEMA])
        .chain(caminho.split(';').map(|p| p.trim_matches('"')))
        .filter(|p| !p.is_empty());
    pastas.find_map(|p| achar(&format!("{p}\\{nome}")))
}

/// Acha o programa da linha. Sem aspas, cada espaço pode ser o fim do nome ou parte dele; se
/// for parte, o filho recebe a linha com o nome entre aspas.
fn da_linha(linha: &mut String) -> Result<(String, Caminho, Tipo), u32> {
    let branco = [' ', '\t'];
    if let Some(resto) = linha.strip_prefix('"') {
        let nome = resto.split('"').next().unwrap_or("");
        if nome.is_empty() {
            return Err(ERRO_PARAMETRO_INVALIDO);
        }
        return procurar(nome).ok_or(ERRO_ARQUIVO_NAO_ACHADO);
    }
    if linha.is_empty() || linha.starts_with(branco) {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    let mut fins = linha
        .match_indices(branco)
        .map(|(i, _)| i)
        .chain([linha.len()]);
    let (fim, achado) = fins
        .find_map(|i| Some((i, procurar(&linha[..i])?)))
        .ok_or(ERRO_ARQUIVO_NAO_ACHADO)?;
    if linha[..fim].contains(branco) {
        linha.insert(fim, '"');
        linha.insert(0, '"');
    }
    Ok(achado)
}

/// Confere se é um programa que sabemos executar.
fn conferir(caminho: &str, local: &Caminho, tipo: Tipo) -> Result<(), u32> {
    if tipo == Tipo::Pasta {
        return Err(ERRO_NEGADO);
    }
    let so_ler = Abertura {
        ler: true,
        ..Abertura::default()
    };
    let arquivo = Arquivo::abrir(local, so_ler).map_err(canais::traduzir)?;
    let ler = |posicao: u64| -> Result<[u8; 64], u32> {
        let mut b = [0; 64];
        arquivo.ir_para(posicao).map_err(canais::traduzir)?;
        // SAFETY: o destino é local, com este tamanho.
        unsafe { arquivo.ler(b.as_mut_ptr(), b.len()) }.map_err(canais::traduzir)?;
        Ok(b)
    };
    let vazio = arquivo.dados().map_err(canais::traduzir)?.tamanho == 0;
    let inicio = ler(0)?;
    let pe = u32::from_le_bytes([inicio[60], inicio[61], inicio[62], inicio[63]]);
    let c = ler(pe.into())?;
    let numero = |i: usize| u16::from_le_bytes([c[i], c[i + 1]]);
    if inicio.starts_with(b"MZ") && c.starts_with(b"PE\0\0") {
        const X86_64: u16 = 0x8664;
        const EXECUTAVEL: u16 = 2;
        const DLL: u16 = 0x2000;
        return match (numero(4), numero(22) & (EXECUTAVEL | DLL)) {
            (X86_64, EXECUTAVEL) => Ok(()),
            (X86_64, _) => Err(ERRO_NAO_E_PROGRAMA),
            _ => Err(ERRO_PROGRAMA_DE_OUTRO_TIPO),
        };
    }
    // Observado: o erro muda com a extensão, menos quando o arquivo está vazio.
    let exe = caminho.to_ascii_lowercase().ends_with(".exe");
    Err(if exe && !vazio {
        ERRO_PROGRAMA_DE_OUTRO_TIPO
    } else {
        ERRO_NAO_E_PROGRAMA
    })
}

/// Pasta em que o filho começa.
fn pasta_inicial(pedida: Option<String>) -> Result<String, u32> {
    let Some(pedida) = pedida else {
        return Ok(caminhos::atual());
    };
    let completa = completar(&pedida).ok_or(ERRO_NOME_INVALIDO)?;
    match localizar(&completa) {
        Ok(Alvo::Local(l)) if l.dados.is_some_and(|d| d.tipo == Tipo::Pasta) => {
            Ok(match completa.strip_suffix('\\') {
                Some(p) if !p.ends_with(':') => p.into(),
                _ => completa,
            })
        }
        _ => Err(ERRO_PASTA_INVALIDA),
    }
}

/// Tudo que `CreateProcess` recebe, já convertido.
struct Pedido {
    programa: Option<String>,
    linha: Option<String>,
    herda: bool,
    opcoes: u32,
    variaveis: Option<ambiente::Variaveis>,
    pasta: Option<String>,
    inicio: Inicio,
    titulo: Option<String>,
    extra: Vec<u8>,
    /// Só estes podem ser herdados.
    lista: Option<Vec<usize>>,
    herdaveis: [bool; 2],
}

/// Números dos processos que este abriu e que ainda executam.
pub fn filhos_vivos() -> Vec<u32> {
    let abertos = ABERTOS.lock().unwrap_or_else(|e| e.into_inner());
    let vivos = abertos.iter().filter_map(Weak::upgrade);
    let vivos = vivos.filter(|o| o.codigo_de_saida().is_none_or(|c| c == 259));
    vivos.filter_map(|o| o.filho.get().map(|f| f.id)).collect()
}

/// Processos abertos por este, para `OpenProcess`.
static ABERTOS: Mutex<Vec<Weak<Objeto>>> = Mutex::new(Vec::new());

fn criar(mut p: Pedido) -> Result<Criado, u32> {
    const SUSPENSO: u32 = 4;
    let (caminho, local, tipo) = match (&p.programa, &mut p.linha) {
        (None, None) => return Err(ERRO_PARAMETRO_INVALIDO),
        (None, Some(l)) => da_linha(l)?,
        (Some(a), _) => {
            let completo = completar(a).ok_or(ERRO_CAMINHO_NAO_ACHADO)?;
            match localizar(&completo)? {
                Alvo::Nulo => return Err(ERRO_NAO_E_PROGRAMA),
                Alvo::Local(l) => {
                    let d = l.dados.ok_or(ERRO_ARQUIVO_NAO_ACHADO)?;
                    (completo, l.caminho, d.tipo)
                }
            }
        }
    };
    conferir(&caminho, &local, tipo)?;
    let pasta = pasta_inicial(p.pasta)?;
    if p.lista.is_some() && !p.herda {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    let linha = match (p.linha, &p.programa) {
        (Some(l), _) if !l.is_empty() => l,
        (_, nome) => format!("\"{}\"", nome.as_deref().unwrap_or(&caminho)),
    };
    let titulo = p.titulo.or(p.programa).unwrap_or_else(|| caminho.clone());

    let usa = p.inicio.opcoes & USA_PADROES != 0;
    let atuais = canais::padroes();
    let padroes = if usa { p.inicio.padroes } else { atuais };
    // Sem herança, os canais padrão deste processo ainda são copiados para o filho.
    let copiados = if p.herda || usa { &[][..] } else { &atuais[..] };
    let serve = |h: usize, herdavel: bool| {
        copiados.contains(&h)
            || p.herda && herdavel && p.lista.as_ref().is_none_or(|l| l.contains(&h))
    };
    let herdados = canais::para_o_filho(serve)?;

    let mut pacote = Pacote::default();
    let local = local.to_str().ok_or(ERRO_ARQUIVO_NAO_ACHADO)?;
    for texto in [local, &caminho, &linha, &pasta] {
        pacote.bytes(texto.as_bytes());
    }
    let variaveis = p.variaveis.unwrap_or_else(ambiente::todas);
    pacote.numero(variaveis.len() as u64);
    for (nome, valor) in &variaveis {
        pacote.bytes(nome.as_bytes());
        pacote.bytes(valor.as_bytes());
    }
    pacote.bytes(titulo.as_bytes());
    pacote.numero(p.inicio.opcoes.into());
    pacote.numero(p.inicio.mostrar.into());
    p.inicio
        .janela
        .iter()
        .for_each(|j| pacote.numero(u64::from(*j)));
    pacote.bytes(&p.extra);
    padroes.iter().for_each(|h| pacote.numero(*h as u64));
    pacote.numero(herdados.len() as u64);
    let mut arquivos = Vec::new();
    let mut erro = None;
    for (handle, arquivo, a, tem_identidade, herdavel) in herdados {
        pacote.numero(handle as u64);
        pacote.numero(arquivo.as_ref().map_or(-1, |a| i64::from(a.numero())) as u64);
        let bits = [
            a.ler,
            a.gravar,
            a.acrescentar,
            a.apagar,
            tem_identidade,
            herdavel,
            a.executar,
            a.datar,
        ];
        let bits = bits.iter().rev().fold(0, |v, b| v << 1 | u64::from(*b));
        pacote.numero(bits | u64::from(a.partilha) << 32);
        if let Some(a) = arquivo {
            if handle == padroes[2] {
                // Só para as mensagens do próprio carregador.
                erro = a.duplicar().ok();
            }
            arquivos.push(a);
        }
    }

    let processo = Objeto::novo(Estado::Processo { codigo: None }, None);
    let thread = Objeto::novo(Estado::Thread { codigo: None }, None);
    let (p2, t2) = (processo.clone(), thread.clone());
    let filho = processos::abrir(
        &pacote.0,
        &arquivos,
        erro,
        p.opcoes & SUSPENSO != 0,
        move |codigo, da_thread, tempos| {
            tempo::terminou([&t2, &p2], tempos);
            objetos::terminou(&t2, da_thread);
            objetos::terminou(&p2, codigo);
        },
    )
    .map_err(canais::traduzir)?;
    let _ = processo.filho.set(filho.clone());
    let _ = thread.filho.set(filho.clone());
    let mut abertos = ABERTOS.lock().unwrap_or_else(|e| e.into_inner());
    abertos.retain(|a| a.strong_count() > 0);
    abertos.push(Arc::downgrade(&processo));
    drop(abertos);
    console::abriu_filho();
    Ok(Criado {
        processo: por_na_tabela(Coisa::Objeto(processo, canais::TUDO), p.herdaveis[0]),
        thread: por_na_tabela(Coisa::Objeto(thread, canais::TUDO), p.herdaveis[1]),
        id: filho.id,
        id_da_thread: filho.thread(),
    })
}

/// O que é igual nas duas formas de `CreateProcess`.
///
/// # Safety
/// `inicio` precisa apontar para a estrutura documentada; `ambiente`, ser nulo ou um bloco.
unsafe fn comum(
    seguranca: [*const Seguranca; 2],
    herda: i32,
    opcoes: u32,
    bloco: usize,
    inicio: *const Inicio,
) -> Result<Pedido, u32> {
    const BLOCO_LARGO: u32 = 0x400;
    const TEM_LISTA: u32 = 0x8_0000;
    // SAFETY: garantido por quem chama.
    unsafe {
        let i = inicio.read_unaligned();
        let extra = match i.extra {
            0 => Vec::new(),
            e => std::slice::from_raw_parts(e as *const u8, i.extra_tamanho.into()).to_vec(),
        };
        let variaveis = match bloco {
            0 => None,
            b => Some(ambiente::ler_bloco(b, opcoes & BLOCO_LARGO != 0)?),
        };
        let lista = match opcoes & TEM_LISTA {
            0 => 0,
            _ => inicio.add(1).cast::<usize>().read_unaligned(),
        };
        Ok(Pedido {
            programa: None,
            linha: None,
            herda: herda != 0,
            opcoes,
            variaveis,
            pasta: None,
            inicio: i,
            titulo: None,
            extra,
            lista: match lista {
                0 => None,
                l => handles_da_lista(l as *const usize),
            },
            herdaveis: seguranca.map(|s| herdavel(s)),
        })
    }
}

/// # Safety
/// `criado` precisa ser gravável.
unsafe fn devolver(r: Result<Criado, u32>, criado: *mut Criado) -> i32 {
    // SAFETY: garantido por quem chama.
    verdade(r.map(|c| unsafe { criado.write_unaligned(c) }))
}

/// # Safety
/// Ponteiros como na documentação da função.
pub unsafe extern "win64" fn create_process_w(
    programa: *const u16,
    linha: *const u16,
    do_processo: *const Seguranca,
    da_thread: *const Seguranca,
    herda: i32,
    opcoes: u32,
    bloco: usize,
    pasta: *const u16,
    inicio: *const Inicio,
    criado: *mut Criado,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        let r = comum([do_processo, da_thread], herda, opcoes, bloco, inicio).and_then(|p| {
            criar(Pedido {
                programa: ler_nome(programa),
                linha: ler_nome(linha),
                pasta: ler_nome(pasta),
                titulo: ler_nome(p.inicio.titulo as *const u16),
                ..p
            })
        });
        devolver(r, criado)
    }
}

/// # Safety
/// Ponteiros como na documentação da função.
pub unsafe extern "win64" fn create_process_a(
    programa: *const u8,
    linha: *const u8,
    do_processo: *const Seguranca,
    da_thread: *const Seguranca,
    herda: i32,
    opcoes: u32,
    bloco: usize,
    pasta: *const u8,
    inicio: *const Inicio,
    criado: *mut Criado,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        let r = comum([do_processo, da_thread], herda, opcoes, bloco, inicio).and_then(|p| {
            criar(Pedido {
                programa: ler_nome_curto(programa),
                linha: ler_nome_curto(linha),
                pasta: ler_nome_curto(pasta),
                titulo: ler_nome_curto(p.inicio.titulo as *const u8),
                ..p
            })
        });
        devolver(r, criado)
    }
}

/// O próprio processo como objeto, para virar um handle comum.
pub fn este() -> Arc<Objeto> {
    static ESTE: OnceLock<Arc<Objeto>> = OnceLock::new();
    ESTE.get_or_init(|| Objeto::novo(Estado::Processo { codigo: None }, None))
        .clone()
}

/// Só o próprio processo e os que ele abriu.
/// O que um pedido de acesso a um processo dá de verdade.
pub fn dar_acesso(pedido: u32) -> u32 {
    const CONSULTA_LIMITADA: u32 = 0x1000;
    const MEXER_E_GRAVAR: u32 = 0x28;
    let gerais = [
        (0x8000_0000, 0x2_0410),
        (0x4000_0000, 0x2_0bea),
        (0x2000_0000, 0x12_1000),
        (0x1000_0000, 0x1f_ffff),
        (0x0200_0000, 0x1f_ffff),
    ];
    let mut acesso = pedido & 0x1f_ffff;
    for (geral, vale) in gerais {
        if pedido & geral != 0 {
            acesso |= vale;
        }
    }
    // Medido: consultar tudo, ou poder mexer e gravar na memória, inclui a consulta limitada.
    if acesso & 0x400 != 0 || acesso & MEXER_E_GRAVAR == MEXER_E_GRAVAR {
        acesso |= CONSULTA_LIMITADA;
    }
    acesso
}

pub extern "win64" fn open_process(acesso: u32, herda: i32, id: u32) -> usize {
    let abertos = ABERTOS.lock().unwrap_or_else(|e| e.into_inner());
    let achado = if id == std::process::id() {
        Some(este())
    } else {
        abertos
            .iter()
            .filter_map(Weak::upgrade)
            .find(|o| o.filho.get().is_some_and(|f| f.id == id))
    };
    drop(abertos);
    match achado {
        Some(_) if acesso == 0 => falhar(ERRO_NEGADO, 0),
        Some(o) => por_na_tabela(Coisa::Objeto(o, dar_acesso(acesso)), herda != 0),
        None => falhar(ERRO_PARAMETRO_INVALIDO, 0),
    }
}

/// O processo do handle, com o filho que ele representa. `None` é este processo.
pub fn processo_de(handle: usize) -> Result<(Arc<Objeto>, Option<Arc<processos::Filho>>), u32> {
    let o = canais::objeto(handle)?;
    if o.codigo_do_processo().is_none() {
        return Err(ERRO_HANDLE_INVALIDO);
    }
    let filho = o.filho.get().cloned();
    Ok((o, filho))
}

pub extern "win64" fn get_process_id(handle: usize) -> u32 {
    match processo_de(handle) {
        Ok((_, f)) => f.map_or_else(std::process::id, |f| f.id),
        Err(e) => falhar(e, 0),
    }
}

/// # Safety
/// `codigo` precisa ser gravável.
pub unsafe extern "win64" fn get_exit_code_process(handle: usize, codigo: *mut u32) -> i32 {
    let r = processo_de(handle).map(|(o, _)| o.codigo_do_processo().unwrap_or(0));
    // SAFETY: garantido por quem chama.
    verdade(r.map(|c| unsafe { codigo.write_unaligned(c) }))
}

/// Encerra sem avisar ninguém.
pub extern "win64" fn terminate_process(handle: usize, codigo: u32) -> i32 {
    verdade(processo_de(handle).and_then(|(_, f)| match f {
        None => basculante_plataforma::encerrar(codigo),
        Some(f) if f.encerrar(codigo) => Ok(()),
        Some(_) => Err(ERRO_NEGADO),
    }))
}

/// Lista de opções extras. Formato nosso: marca, quantos cabem, quantos há; depois, trios de
/// opção, endereço do valor e tamanho.
const MARCA: usize = 0x6c69_7374_6162_6173;
const HANDLES: usize = 0x2_0002;

/// # Safety
/// `tamanho` precisa ser gravável; `lista`, nulo ou com os bytes que esta função pediu.
pub unsafe extern "win64" fn initialize_attribute_list(
    lista: *mut usize,
    quantos: u32,
    opcoes: u32,
    tamanho: *mut usize,
) -> i32 {
    if opcoes != 0 {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    let precisa = 24 + 24 * quantos as usize;
    // SAFETY: garantido por quem chama.
    unsafe {
        let cabe = tamanho.read_unaligned();
        tamanho.write_unaligned(precisa);
        if lista.is_null() || cabe < precisa {
            return falhar(ERRO_BUFFER_PEQUENO, FALSO);
        }
        lista.write_bytes(0, precisa / 8);
        lista.write(MARCA);
        lista.add(1).write(quantos as usize);
    }
    VERDADEIRO
}

/// Aceita qualquer opção, mas só a lista de handles tem efeito.
///
/// # Safety
/// `lista` precisa ter vindo da função acima; `valor` precisa durar até o uso da lista.
pub unsafe extern "win64" fn update_attribute(
    lista: *mut usize,
    _opcoes: u32,
    qual: usize,
    valor: usize,
    tamanho: usize,
    _antigo: usize,
    _volta: usize,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let ha = unsafe {
        if lista.is_null() || *lista != MARCA {
            return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
        }
        let ha = *lista.add(2);
        let repetida = (0..ha).any(|i| *lista.add(3 + i * 3) == qual);
        if repetida || ha == *lista.add(1) {
            return falhar(ERRO_FALHA_GERAL, FALSO);
        }
        ha
    };
    if qual == HANDLES && (tamanho == 0 || !tamanho.is_multiple_of(8)) {
        return falhar(ERRO_TAMANHO_ERRADO, FALSO);
    }
    // SAFETY: a lista tem lugar para mais um trio.
    unsafe {
        lista
            .add(3 + ha * 3)
            .cast::<[usize; 3]>()
            .write([qual, valor, tamanho]);
        lista.add(2).write(ha + 1);
    }
    VERDADEIRO
}

/// # Safety
/// `lista` precisa ser nula ou ter vindo de `initialize_attribute_list`.
pub unsafe extern "win64" fn delete_attribute_list(lista: *mut usize) {
    if !lista.is_null() {
        // SAFETY: garantido por quem chama.
        unsafe { lista.write(0) };
    }
}

/// # Safety
/// `lista` precisa ser legível, e os valores dela ainda precisam existir.
unsafe fn handles_da_lista(lista: *const usize) -> Option<Vec<usize>> {
    // SAFETY: garantido por quem chama.
    unsafe {
        if *lista != MARCA {
            return None;
        }
        (0..*lista.add(2))
            .map(|i| lista.add(3 + i * 3).cast::<[usize; 3]>().read())
            .find(|t| t[0] == HANDLES)
            .map(|[_, valor, tamanho]| {
                let valor = valor as *const usize;
                (0..tamanho / 8)
                    .map(|i| valor.add(i).read_unaligned())
                    .collect()
            })
    }
}
