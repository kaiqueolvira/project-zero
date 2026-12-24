//! Handles abertos, leitura, gravação e posição.

use crate::arquivos::resumo;
use crate::objetos::Objeto;
use crate::*;
use basculante_plataforma::arquivos::{remover_arquivo, Arquivo, Caminho, Dados, Tipo};
use basculante_plataforma::{Falha, Padrao};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard};

pub const HANDLE_INVALIDO: usize = usize::MAX;
const PRIMEIRO: usize = 0x10;

/// O que um handle permite e o que ele deixa os outros fazerem.
#[derive(Clone, Copy, Default)]
pub struct Acesso {
    pub ler: bool,
    pub gravar: bool,
    pub acrescentar: bool,
    pub apagar: bool,
    /// Só importa para mapear o arquivo como código.
    pub executar: bool,
    /// Pode mudar datas e atributos.
    pub datar: bool,
    pub partilha: u32,
}

pub struct Aberto {
    /// `None` é o dispositivo nulo.
    pub arquivo: Option<Arquivo>,
    pub acesso: Acesso,
    /// Só arquivos abertos pelo nome entram no controle de partilha.
    pub identidade: Option<(u64, u64)>,
    pub apagar_ao_fechar: Option<Caminho>,
}

impl Drop for Aberto {
    fn drop(&mut self) {
        if let Some(c) = &self.apagar_ao_fechar {
            let _ = remover_arquivo(c);
        }
    }
}

/// Handle sem restrição.
pub const TUDO: u32 = u32::MAX;

/// O que um handle representa.
#[derive(Clone)]
pub enum Coisa {
    Canal(Arc<Aberto>),
    /// Processo, thread, evento etc. e o que o handle permite. O das threads ainda não é conferido.
    Objeto(Arc<Objeto>, u32),
    /// Mapeamento e o que este handle permite fazer com ele.
    Mapa(Arc<Objeto>, u32),
    Console(console::Ponta),
    /// Chave do registro.
    Chave(Arc<registro::ChaveAberta>),
}

/// Um handle: o que ele representa e as duas opções de `SetHandleInformation`.
#[derive(Clone)]
struct Item {
    coisa: Coisa,
    herdavel: bool,
    protegido: bool,
}

type Tabela = Vec<Option<Item>>;
static TABELA: Mutex<Tabela> = Mutex::new(Vec::new());
static PADROES: [AtomicUsize; 3] = [
    AtomicUsize::new(PRIMEIRO),
    AtomicUsize::new(PRIMEIRO + 4),
    AtomicUsize::new(PRIMEIRO + 8),
];

/// Tabela de handles. Os três primeiros são os canais padrão do processo.
fn tabela() -> MutexGuard<'static, Tabela> {
    let mut t = TABELA.lock().unwrap_or_else(|e| e.into_inner());
    if t.is_empty() {
        for (p, ler) in [
            (Padrao::Entrada, true),
            (Padrao::Saida, false),
            (Padrao::Erro, false),
        ] {
            // SAFETY: a tabela só é preenchida uma vez e nunca volta a ficar vazia.
            let arquivo = unsafe { Arquivo::padrao(p) };
            let no_terminal = arquivo.e_terminal() && console::existe();
            let aberto = Aberto {
                arquivo: Some(arquivo),
                acesso: Acesso {
                    ler,
                    gravar: !ler,
                    ..Acesso::default()
                },
                identidade: None,
                apagar_ao_fechar: None,
            };
            t.push(Some(Item {
                coisa: if no_terminal {
                    Coisa::Console(console::padrao(ler))
                } else {
                    Coisa::Canal(Arc::new(aberto))
                },
                herdavel: true,
                protegido: false,
            }));
        }
    }
    t
}

pub fn guardar(aberto: Aberto, herdavel: bool) -> usize {
    por_na_tabela(Coisa::Canal(Arc::new(aberto)), herdavel)
}

/// Handle, arquivo, acesso, se entra no controle de partilha e se é herdável.
pub type Herdado = (usize, Option<Arquivo>, Acesso, bool, bool);

/// Começa com os handles que vieram de outro processo, nos mesmos números.
pub fn adotar(padroes: [usize; 3], herdados: Vec<Herdado>) {
    let mut t = TABELA.lock().unwrap_or_else(|e| e.into_inner());
    // Nunca vazia, para não abrir os canais do hospedeiro.
    t.resize(3, None);
    for (handle, arquivo, acesso, tem_identidade, herdavel) in herdados {
        let Some(i) = posicao(handle).filter(|i| *i < 1 << 24) else {
            continue;
        };
        let no_terminal = arquivo.as_ref().is_some_and(Arquivo::e_terminal) && console::existe();
        let dados = arquivo.as_ref().and_then(|a| a.dados().ok());
        let aberto = Aberto {
            arquivo,
            acesso,
            identidade: dados.filter(|_| tem_identidade).map(|d| d.identidade),
            apagar_ao_fechar: None,
        };
        if t.len() <= i {
            t.resize(i + 1, None);
        }
        t[i] = Some(Item {
            coisa: if no_terminal {
                Coisa::Console(console::Ponta {
                    ler: acesso.ler,
                    gravar: acesso.gravar,
                    ..console::padrao(acesso.partilha == ENTRADA_DO_CONSOLE)
                })
            } else {
                Coisa::Canal(Arc::new(aberto))
            },
            herdavel,
            protegido: false,
        });
    }
    for (p, h) in PADROES.iter().zip(padroes) {
        p.store(h, SeqCst);
    }
}

pub fn padroes() -> [usize; 3] {
    [0, 1, 2].map(|i: usize| PADROES[i].load(SeqCst))
}

/// Cópias dos canais que `serve` aceitar. Objetos de espera ainda não passam para outro processo.
pub fn para_o_filho(serve: impl Fn(usize, bool) -> bool) -> Result<Vec<Herdado>, u32> {
    let mut lista = Vec::new();
    for (i, item) in tabela().iter().enumerate() {
        let handle = PRIMEIRO + i * 4;
        let Some(Item {
            coisa, herdavel, ..
        }) = item
        else {
            continue;
        };
        let a = match coisa {
            Coisa::Canal(a) => a,
            Coisa::Console(p) if serve(handle, *herdavel) => {
                let acesso = Acesso {
                    ler: p.ler,
                    gravar: p.gravar,
                    partilha: if p.entrada() { ENTRADA_DO_CONSOLE } else { 0 },
                    ..Acesso::default()
                };
                lista.push((handle, console::arquivo(), acesso, false, *herdavel));
                continue;
            }
            _ => continue,
        };
        if serve(handle, *herdavel) {
            let copia = match a.arquivo.as_ref().map(Arquivo::duplicar) {
                None => None,
                // Canal padrão que já veio fechado do hospedeiro.
                Some(Err(Falha::DescritorInvalido)) => continue,
                Some(r) => Some(r.map_err(traduzir)?),
            };
            lista.push((handle, copia, a.acesso, a.identidade.is_some(), *herdavel));
        }
    }
    Ok(lista)
}

/// Marca, no lugar da partilha, o handle herdado que é a entrada do console.
const ENTRADA_DO_CONSOLE: u32 = 1 << 16;

/// No fim do processo: apaga os arquivos abertos com essa opção.
pub fn encerrar() {
    for item in tabela().iter().flatten() {
        if let Coisa::Canal(a) = &item.coisa {
            if let Some(c) = &a.apagar_ao_fechar {
                let _ = remover_arquivo(c);
            }
        }
    }
}

pub fn por_na_tabela(coisa: Coisa, herdavel: bool) -> usize {
    let mut t = tabela();
    let i = t.iter().position(Option::is_none).unwrap_or(t.len());
    if i == t.len() {
        t.push(None);
    }
    t[i] = Some(Item {
        coisa,
        herdavel,
        protegido: false,
    });
    PRIMEIRO + i * 4
}

fn posicao(handle: usize) -> Option<usize> {
    let i = handle.checked_sub(PRIMEIRO)?;
    i.is_multiple_of(4).then_some(i / 4)
}

fn procurar(handle: usize) -> Result<Coisa, u32> {
    posicao(handle)
        .and_then(|i| Some(tabela().get(i)?.as_ref()?.coisa.clone()))
        .ok_or(ERRO_HANDLE_INVALIDO)
}

pub fn achar(handle: usize) -> Result<Arc<Aberto>, u32> {
    match procurar(handle)? {
        Coisa::Canal(a) => Ok(a),
        _ => Err(ERRO_HANDLE_INVALIDO),
    }
}

/// Ponta do console que o handle representa.
pub fn console(handle: usize) -> Result<console::Ponta, u32> {
    match procurar(handle)? {
        Coisa::Console(p) => Ok(p),
        _ => Err(ERRO_HANDLE_INVALIDO),
    }
}

/// Representa sempre a thread que o usa.
pub const ESTA_THREAD: usize = usize::MAX - 1;
const ESTE_PROCESSO: usize = usize::MAX;

/// Objeto em que se pode esperar.
pub fn objeto(handle: usize) -> Result<Arc<Objeto>, u32> {
    match handle {
        ESTA_THREAD => return Ok(thread::atual()),
        ESTE_PROCESSO => return Ok(criacao::este()),
        _ => {}
    }
    match procurar(handle)? {
        Coisa::Objeto(o, _) => Ok(o),
        _ => Err(ERRO_HANDLE_INVALIDO),
    }
}

pub fn chave(handle: usize) -> Result<Arc<registro::ChaveAberta>, u32> {
    match procurar(handle)? {
        Coisa::Chave(c) => Ok(c),
        _ => Err(ERRO_HANDLE_INVALIDO),
    }
}

/// O que o handle, de um objeto que existe, permite fazer.
pub fn permitido(handle: usize) -> u32 {
    match procurar(handle) {
        Ok(Coisa::Objeto(_, acesso)) => acesso,
        _ => TUDO,
    }
}

/// Como `objeto`, mas distingue o que existe e não serve para esperar.
pub fn para_esperar(handle: usize) -> Result<Arc<Objeto>, u32> {
    match procurar(handle) {
        Ok(Coisa::Mapa(..) | Coisa::Chave(_)) => Err(ERRO_NEGADO),
        Ok(Coisa::Console(_)) => Ok(console::para_esperar()),
        Ok(Coisa::Objeto(_, acesso)) if acesso & objetos::ESPERAR == 0 => Err(ERRO_NEGADO),
        _ => objeto(handle),
    }
}

/// Mapeamento de arquivo e o acesso que o handle dá.
pub fn mapa(handle: usize) -> Result<(Arc<Objeto>, u32), u32> {
    match procurar(handle)? {
        Coisa::Mapa(o, acesso) => Ok((o, acesso)),
        _ => Err(ERRO_HANDLE_INVALIDO),
    }
}

/// Só entre handles deste processo.
///
/// # Safety
/// `novo` precisa ser nulo ou gravável.
pub unsafe extern "win64" fn duplicate_handle(
    de: usize,
    handle: usize,
    para: usize,
    novo: *mut usize,
    acesso: u32,
    herda: i32,
    opcoes: u32,
) -> i32 {
    const FECHAR_ORIGEM: u32 = 1;
    const MESMO_ACESSO: u32 = 2;
    let pedido = acesso;
    let acesso = if opcoes & MESMO_ACESSO != 0 {
        TUDO
    } else {
        criacao::dar_acesso(acesso)
    };
    let este = |h| objeto(h).is_ok_and(|o| Arc::ptr_eq(&o, &criacao::este()));
    let coisa = match handle {
        _ if !este(de) || !este(para) => Err(ERRO_HANDLE_INVALIDO),
        ESTE_PROCESSO => Ok(Coisa::Objeto(criacao::este(), acesso)),
        ESTA_THREAD => Ok(Coisa::Objeto(thread::atual(), acesso)),
        _ => procurar(handle).and_then(|c| {
            Ok(match c {
                Coisa::Mapa(o, _) if opcoes & MESMO_ACESSO == 0 => Coisa::Mapa(o, pedido),
                Coisa::Objeto(o, _) if opcoes & MESMO_ACESSO == 0 => {
                    let acesso = o.acesso_da_copia(pedido).unwrap_or(Ok(acesso))?;
                    Coisa::Objeto(o, acesso)
                }
                Coisa::Chave(c) if opcoes & MESMO_ACESSO == 0 => {
                    Coisa::Chave(registro::copia(&c, pedido))
                }
                Coisa::Console(p) if opcoes & MESMO_ACESSO == 0 => Coisa::Console(console::Ponta {
                    ler: pedido & 0x9000_0000 != 0,
                    gravar: pedido & 0x5000_0000 != 0,
                    ..p
                }),
                c => c,
            })
        }),
    };
    if opcoes & FECHAR_ORIGEM != 0 {
        close_handle(handle);
    }
    verdade(coisa.map(|c| {
        if !novo.is_null() {
            // SAFETY: não é nulo, e quem chama garante que é gravável.
            unsafe { novo.write_unaligned(por_na_tabela(c, herda != 0)) };
        }
    }))
}

/// Recusa se algum handle aberto conflitar com o acesso pedido.
pub fn conferir_partilha(identidade: (u64, u64), novo: Acesso) -> Result<(), u32> {
    /// `a` permite, pela partilha, tudo o que `b` faz?
    fn permite(a: Acesso, b: Acesso) -> bool {
        (a.partilha & 1 != 0 || !b.ler)
            && (a.partilha & 2 != 0 || !(b.gravar || b.acrescentar))
            && (a.partilha & 4 != 0 || !b.apagar)
    }
    let usa = |a: Acesso| a.ler || a.gravar || a.acrescentar || a.apagar;
    let conflito = tabela().iter().flatten().any(|c| {
        let Coisa::Canal(a) = &c.coisa else {
            return false;
        };
        a.identidade == Some(identidade)
            && usa(a.acesso)
            && usa(novo)
            && !(permite(a.acesso, novo) && permite(novo, a.acesso))
    });
    if conflito {
        Err(ERRO_PARTILHA)
    } else {
        Ok(())
    }
}

fn qual_padrao(qual: u32) -> Option<&'static AtomicUsize> {
    // -10 é a entrada, -11 a saída e -12 o erro.
    PADROES.get((-10i32 as u32).checked_sub(qual)? as usize)
}

pub extern "win64" fn get_std_handle(qual: u32) -> usize {
    match qual_padrao(qual) {
        Some(p) => p.load(SeqCst),
        None => falhar(ERRO_HANDLE_INVALIDO, HANDLE_INVALIDO),
    }
}

pub extern "win64" fn set_std_handle(qual: u32, handle: usize) -> i32 {
    match qual_padrao(qual) {
        Some(p) => {
            p.store(handle, SeqCst);
            VERDADEIRO
        }
        None => falhar(ERRO_HANDLE_INVALIDO, FALSO),
    }
}

pub extern "win64" fn close_handle(handle: usize) -> i32 {
    verdade(soltar(handle))
}

/// Falso se o handle não existir.
pub fn fechar(handle: usize) -> bool {
    soltar(handle).is_ok()
}

fn soltar(handle: usize) -> Result<(), u32> {
    let tirado = posicao(handle).and_then(|i| {
        let mut t = tabela();
        t.get_mut(i)?.take_if(|i| !i.protegido)
    });
    // A trava já foi solta: descartar pode apagar o arquivo.
    tirado.map(drop).ok_or(ERRO_HANDLE_INVALIDO)
}

/// # Safety
/// `gravados` precisa ser nulo ou apontar para 4 bytes graváveis, como no Windows.
pub unsafe extern "win64" fn write_file(
    handle: usize,
    dados: *const u8,
    tamanho: u32,
    gravados: *mut u32,
    sobreposto: usize,
) -> i32 {
    let resultado = (|| {
        if sobreposto != 0 {
            return Err((0, ERRO_PARAMETRO_INVALIDO));
        }
        if console(handle).is_ok() {
            // SAFETY: garantido por quem chama.
            return unsafe { console::gravar(handle, dados, tamanho) }.map_err(|e| (0, e));
        }
        let a = achar(handle).map_err(|e| (0, e))?;
        if !(a.acesso.gravar || a.acesso.acrescentar) {
            return Err((0, ERRO_NEGADO));
        }
        match &a.arquivo {
            Some(f) => f
                .gravar(dados, tamanho as usize)
                .map(|()| {
                    if tamanho > 0 {
                        f.marcar(arquivos::ARQUIVAR)
                    }
                })
                .map_err(|(n, f)| (n, traduzir(f))),
            None => Ok(()),
        }
    })();
    let feito = match resultado {
        Ok(()) => tamanho,
        Err((n, _)) => n as u32,
    };
    if !gravados.is_null() {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { gravados.write_unaligned(feito) };
    }
    verdade(resultado.map_err(|(_, e)| e))
}

/// # Safety
/// `dados` precisa ter `tamanho` bytes graváveis; `lidos`, nulo ou gravável.
pub unsafe extern "win64" fn read_file(
    handle: usize,
    dados: *mut u8,
    tamanho: u32,
    lidos: *mut u32,
    sobreposto: usize,
) -> i32 {
    let resultado = (|| {
        if sobreposto != 0 {
            return Err(ERRO_PARAMETRO_INVALIDO);
        }
        if console(handle).is_ok() {
            let b = console::ler_como_arquivo(handle, tamanho as usize)?;
            // SAFETY: garantido por quem chama; não vem mais do que foi pedido.
            unsafe { dados.copy_from_nonoverlapping(b.as_ptr(), b.len()) };
            return Ok(b.len() as u32);
        }
        let a = achar(handle)?;
        if !a.acesso.ler {
            return Err(ERRO_NEGADO);
        }
        let Some(f) = &a.arquivo else {
            return Ok(0);
        };
        // SAFETY: garantido por quem chama.
        let n = unsafe { f.ler(dados, tamanho as usize) }.map_err(traduzir)?;
        let canal = || f.dados().is_ok_and(|d| d.tipo == Tipo::Canal);
        if n == 0 && tamanho > 0 && canal() {
            return Err(ERRO_CANAL_ACABOU);
        }
        Ok(n as u32)
    })();
    if !lidos.is_null() {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { lidos.write_unaligned(resultado.unwrap_or(0)) };
    }
    verdade(resultado.map(drop))
}

pub extern "win64" fn get_file_type(handle: usize) -> u32 {
    if console(handle).is_ok() {
        return 2;
    }
    let tipo = achar(handle).and_then(|a| match &a.arquivo {
        Some(f) => f.dados().map(|d| d.tipo).map_err(traduzir),
        None => Ok(Tipo::Terminal),
    });
    match tipo {
        Ok(Tipo::Arquivo | Tipo::Pasta) => 1,
        Ok(Tipo::Terminal) => 2,
        Ok(Tipo::Canal) => 3,
        Ok(Tipo::Outro) => falhar(0, 0),
        Err(e) => falhar(e, 0),
    }
}

/// Executa `f` só se o handle tiver posição e tamanho.
fn com_arquivo<T>(
    handle: usize,
    f: impl Fn(&Aberto, &Arquivo) -> Result<T, u32>,
) -> Result<T, u32> {
    let a = achar(handle)?;
    match &a.arquivo {
        Some(arq) if arq.dados().map_err(traduzir)?.tipo == Tipo::Arquivo => f(&a, arq),
        _ => Err(ERRO_FUNCAO_INVALIDA),
    }
}

/// # Safety
/// `tamanho` precisa apontar para 8 bytes graváveis.
pub unsafe extern "win64" fn get_file_size_ex(handle: usize, tamanho: *mut u64) -> i32 {
    let r = com_arquivo(handle, |_, f| Ok(f.dados().map_err(traduzir)?.tamanho));
    if let (Ok(n), false) = (r, tamanho.is_null()) {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { tamanho.write_unaligned(n) };
    }
    verdade(r.map(drop))
}

/// Arquivo ou pasta que o handle representa.
fn do_disco<T>(handle: usize, f: impl Fn(&Arquivo, Dados) -> Result<T, u32>) -> Result<T, u32> {
    let a = achar(handle)?;
    let arquivo = a.arquivo.as_ref().ok_or(ERRO_FUNCAO_INVALIDA)?;
    let d = arquivo.dados().map_err(traduzir)?;
    match d.tipo {
        Tipo::Arquivo | Tipo::Pasta => f(arquivo, d),
        _ => Err(ERRO_FUNCAO_INVALIDA),
    }
}

/// # Safety
/// `ficha` precisa apontar para 52 bytes graváveis.
pub unsafe extern "win64" fn get_file_information(handle: usize, ficha: *mut [u32; 13]) -> i32 {
    let r = do_disco(handle, |_, d| {
        let r = resumo(&d);
        let (volume, numero) = d.identidade;
        let mut f = [0; 13];
        f[..7].copy_from_slice(&r[..7]);
        f[7..].copy_from_slice(&[
            volume as u32,
            r[7],
            r[8],
            d.ligacoes as u32,
            (numero >> 32) as u32,
            numero as u32,
        ]);
        Ok(f)
    });
    verdade(r.map(|f| {
        // SAFETY: garantido por quem chama.
        unsafe { ficha.write_unaligned(f) }
    }))
}

/// Só datas e atributos. As datas seguem as regras de `set_file_time`; atributos zero não mudam.
///
/// # Safety
/// `dados` precisa ser nulo ou legível no tamanho dito.
pub unsafe extern "win64" fn set_file_information_by_handle(
    handle: usize,
    classe: i32,
    dados: *const u64,
    tamanho: u32,
) -> i32 {
    const BASICOS: i32 = 0;
    const PALAVRAS: usize = 5;
    const ERRO_ENDERECO_INVALIDO: u32 = 998;
    verdade((|| {
        if classe != BASICOS {
            return Err(ERRO_PARAMETRO_INVALIDO);
        }
        if (tamanho as usize) < PALAVRAS * 8 {
            return Err(ERRO_TAMANHO_ERRADO);
        }
        if dados.is_null() {
            return Err(ERRO_ENDERECO_INVALIDO);
        }
        if !achar(handle)?.acesso.datar {
            return Err(ERRO_NEGADO);
        }
        // SAFETY: não é nulo, e o tamanho foi conferido.
        let [_, acessado, alterado, _, novos] =
            unsafe { dados.cast::<[u64; PALAVRAS]>().read_unaligned() };
        let data = |t: u64| (t != 0 && t != u64::MAX).then(|| tempo::tempo_para(t));
        do_disco(handle, |f, d| {
            arquivos::mudar_atributos(f, &d, novos as u32)?;
            f.datar(data(acessado), data(alterado)).map_err(traduzir)
        })
    })())
}

/// Devolve a parte baixa. Uma parte baixa toda ligada só é erro se o último erro não for 0.
///
/// # Safety
/// `alto` precisa ser nulo ou gravável.
pub unsafe extern "win64" fn get_file_size(handle: usize, alto: *mut u32) -> u32 {
    match com_arquivo(handle, |_, f| Ok(f.dados().map_err(traduzir)?.tamanho)) {
        Ok(n) => {
            if !alto.is_null() {
                // SAFETY: não é nulo, e quem chama garante que é gravável.
                unsafe { alto.write_unaligned((n >> 32) as u32) }
            }
            if n as u32 == u32::MAX {
                return falhar(0, u32::MAX);
            }
            n as u32
        }
        Err(e) => falhar(e, u32::MAX),
    }
}

/// # Safety
/// Cada ponteiro precisa ser nulo ou apontar para 8 bytes graváveis.
pub unsafe extern "win64" fn get_file_time(
    handle: usize,
    criado: *mut u64,
    acessado: *mut u64,
    alterado: *mut u64,
) -> i32 {
    let datas = do_disco(handle, |_, d| Ok([d.criado, d.acessado, d.alterado]));
    verdade(datas.map(|datas| {
        for (para, t) in [criado, acessado, alterado].into_iter().zip(datas) {
            if !para.is_null() {
                // SAFETY: não é nulo, e quem chama garante que é gravável.
                unsafe { para.write_unaligned(tempo::tempo_de(t)) }
            }
        }
    }))
}

/// Zero, todos os bits ligados ou ponteiro nulo deixam a data como está. A de criação é ignorada.
///
/// # Safety
/// Cada ponteiro precisa ser nulo ou apontar para 8 bytes.
pub unsafe extern "win64" fn set_file_time(
    handle: usize,
    _criado: *const u64,
    acessado: *const u64,
    alterado: *const u64,
) -> i32 {
    let ler = |p: *const u64| {
        // SAFETY: não é nulo, e quem chama garante que é legível.
        let t = (!p.is_null()).then(|| unsafe { p.read_unaligned() });
        t.filter(|t| *t != 0 && *t != u64::MAX)
            .map(tempo::tempo_para)
    };
    let (a, m) = (ler(acessado), ler(alterado));
    verdade(do_disco(handle, |f, _| f.datar(a, m).map_err(traduzir)))
}

/// Muda a posição, se a nova não passar de `maior`.
fn mover(handle: usize, distancia: i64, origem: u32, maior: u64) -> Result<u64, u32> {
    com_arquivo(handle, |_, f| {
        let inicio = match origem {
            0 => 0,
            1 => f.posicao().map_err(traduzir)?,
            2 => f.dados().map_err(traduzir)?.tamanho,
            _ => return Err(ERRO_PARAMETRO_INVALIDO),
        };
        let posicao = i128::from(inicio) + i128::from(distancia);
        let posicao = i64::try_from(posicao).unwrap_or(-1);
        let posicao = u64::try_from(posicao).map_err(|_| ERRO_POSICAO_NEGATIVA)?;
        if posicao > maior {
            return Err(ERRO_PARAMETRO_INVALIDO);
        }
        f.ir_para(posicao).map_err(traduzir)?;
        Ok(posicao)
    })
}

/// # Safety
/// `nova` precisa ser nulo ou apontar para 8 bytes graváveis.
pub unsafe extern "win64" fn set_file_pointer_ex(
    handle: usize,
    distancia: i64,
    nova: *mut u64,
    origem: u32,
) -> i32 {
    let r = mover(handle, distancia, origem, u64::MAX);
    if let (Ok(p), false) = (r, nova.is_null()) {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { nova.write_unaligned(p) };
    }
    verdade(r.map(drop))
}

/// Sem `alto`, a posição precisa caber em 32 bits. 0xffffffff também é posição: aí o erro é zero.
///
/// # Safety
/// `alto` precisa ser nulo ou gravável.
pub unsafe extern "win64" fn set_file_pointer(
    handle: usize,
    baixo: i32,
    alto: *mut i32,
    origem: u32,
) -> u32 {
    const NENHUMA: u32 = u32::MAX;
    if alto.is_null() {
        return match mover(handle, baixo.into(), origem, u32::MAX.into()) {
            Ok(p) if p as u32 == NENHUMA => falhar(0, NENHUMA),
            Ok(p) => p as u32,
            Err(e) => falhar(e, NENHUMA),
        };
    }
    // SAFETY: não é nulo, e quem chama garante que é legível.
    let distancia = i64::from(unsafe { alto.read_unaligned() }) << 32 | i64::from(baixo as u32);
    let r = mover(handle, distancia, origem, u64::MAX);
    let novo = match r {
        Ok(p) => Some((p >> 32) as i32),
        Err(ERRO_HANDLE_INVALIDO) => Some(-1),
        Err(_) => None,
    };
    if let Some(novo) = novo {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { alto.write_unaligned(novo) };
    }
    match r {
        Ok(p) if p as u32 == NENHUMA => falhar(0, NENHUMA),
        Ok(p) => p as u32,
        Err(e) => falhar(e, NENHUMA),
    }
}

pub extern "win64" fn set_end_of_file(handle: usize) -> i32 {
    verdade(com_arquivo(handle, |a, f| {
        if !a.acesso.gravar {
            return Err(ERRO_NEGADO);
        }
        let posicao = f.posicao().map_err(traduzir)?;
        let dados = f.dados().map_err(traduzir)?;
        if posicao < dados.tamanho && mapas::em_uso(dados.identidade) {
            return Err(ERRO_ARQUIVO_MAPEADO);
        }
        f.definir_tamanho(posicao).map_err(traduzir)?;
        f.marcar(arquivos::ARQUIVAR);
        Ok(())
    }))
}

pub extern "win64" fn flush_file_buffers(handle: usize) -> i32 {
    verdade(achar(handle).and_then(|a| match &a.arquivo {
        _ if !(a.acesso.gravar || a.acesso.acrescentar) => Err(ERRO_NEGADO),
        Some(f) => f.descarregar().map_err(traduzir),
        None => Ok(()),
    }))
}

pub fn traduzir(falha: Falha) -> u32 {
    match falha {
        Falha::DescritorInvalido => ERRO_HANDLE_INVALIDO,
        Falha::MemoriaInvalida => ERRO_ACESSO_A_MEMORIA,
        Falha::SemEspaco => ERRO_DISCO_CHEIO,
        Falha::CanalFechado => ERRO_CANAL_FECHANDO,
        Falha::NaoAchado => ERRO_ARQUIVO_NAO_ACHADO,
        Falha::JaExiste => ERRO_JA_EXISTE,
        Falha::Negado | Falha::EPasta => ERRO_NEGADO,
        Falha::NaoEPasta => ERRO_PASTA_INVALIDA,
        Falha::NaoVazia => ERRO_PASTA_NAO_VAZIA,
        Falha::OutroVolume => ERRO_OUTRO_VOLUME,
        Falha::NomeLongo => ERRO_NOME_LONGO,
        Falha::Invalido => ERRO_PARAMETRO_INVALIDO,
        Falha::Outra => ERRO_FALHA_GERAL,
    }
}

const HERDAVEL: u32 = 1;
const PROTEGIDO: u32 = 2;

/// # Safety
/// `opcoes` precisa ser gravável.
pub unsafe extern "win64" fn get_handle_information(handle: usize, opcoes: *mut u32) -> i32 {
    let achado = posicao(handle).and_then(|i| {
        let t = tabela();
        let item = t.get(i)?.as_ref()?;
        let herdavel = if item.herdavel { HERDAVEL } else { 0 };
        Some(herdavel | if item.protegido { PROTEGIDO } else { 0 })
    });
    // SAFETY: garantido por quem chama.
    let anotar = |o| unsafe { opcoes.write_unaligned(o) };
    verdade(achado.map(anotar).ok_or(ERRO_HANDLE_INVALIDO))
}

pub extern "win64" fn set_handle_information(handle: usize, mascara: u32, opcoes: u32) -> i32 {
    let achado = posicao(handle).and_then(|i| {
        let mut t = tabela();
        let item = t.get_mut(i)?.as_mut()?;
        if mascara & HERDAVEL != 0 {
            item.herdavel = opcoes & HERDAVEL != 0;
        }
        if mascara & PROTEGIDO != 0 {
            item.protegido = opcoes & PROTEGIDO != 0;
        }
        Some(())
    });
    verdade(achado.ok_or(ERRO_HANDLE_INVALIDO))
}

/// O tamanho pedido é só uma sugestão, como diz a documentação.
///
/// # Safety
/// `ler` e `gravar` precisam ser graváveis; `seguranca`, nulo ou legível.
pub unsafe extern "win64" fn create_pipe(
    ler: *mut usize,
    gravar: *mut usize,
    seguranca: *const Seguranca,
    _tamanho: u32,
) -> i32 {
    verdade(Arquivo::canal().map_err(traduzir).map(|(l, g)| {
        let ponta = |arquivo, le: bool| Aberto {
            arquivo: Some(arquivo),
            acesso: Acesso {
                ler: le,
                gravar: !le,
                ..Acesso::default()
            },
            identidade: None,
            apagar_ao_fechar: None,
        };
        // SAFETY: garantido por quem chama.
        unsafe {
            let herda = herdavel(seguranca);
            ler.write_unaligned(guardar(ponta(l, true), herda));
            gravar.write_unaligned(guardar(ponta(g, false), herda));
        }
    }))
}

/// # Safety
/// `dados` precisa ser nulo ou ter `tamanho` bytes; os outros, ser nulos ou graváveis.
pub unsafe extern "win64" fn peek_named_pipe(
    handle: usize,
    dados: *mut u8,
    tamanho: u32,
    lidos: *mut u32,
    ha: *mut u32,
    resto: *mut u32,
) -> i32 {
    let r = achar(handle).and_then(|a| {
        let f = a.arquivo.as_ref().ok_or(ERRO_FUNCAO_INVALIDA)?;
        if f.dados().map_err(traduzir)?.tipo != Tipo::Canal {
            return Err(ERRO_FUNCAO_INVALIDA);
        }
        if !a.acesso.ler {
            return Err(ERRO_NEGADO);
        }
        let cabe = if dados.is_null() { 0 } else { tamanho as usize };
        // SAFETY: garantido por quem chama.
        unsafe { f.espiar(dados, cabe) }.map_err(|e| match e {
            Falha::CanalFechado => ERRO_CANAL_ACABOU,
            e => traduzir(e),
        })
    });
    verdade(r.map(|(n, total)| {
        let n = n as u32;
        // Observado: num canal sem mensagens, o "resto da mensagem" é zero menos o que foi lido.
        for (onde, valor) in [(lidos, n), (ha, total), (resto, n.wrapping_neg())] {
            if !onde.is_null() {
                // SAFETY: não é nulo, e quem chama garante que é gravável.
                unsafe { onde.write_unaligned(valor) };
            }
        }
    }))
}
