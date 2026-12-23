//! Arquivos mapeados na memória e memória com nome. Requisitos em `specs/A03/SPEC.md`.

use crate::caminhos::ler_nome;
use crate::canais::{self, por_na_tabela, Coisa, HANDLE_INVALIDO};
use crate::memoria::{
    achar, limite, permissao, separar, tabela, Origem, Reserva, Tabela, Trechos, MAIOR_ENDERECO,
    PASSO, VAZIA,
};
use crate::objetos::{self, ler_nome_curto, Estado, Objeto};
use crate::*;
use basculante_plataforma::arquivos::{Arquivo, Tipo};
use basculante_plataforma::{paginas, PAGINA};
use std::ops::Range;
use std::sync::{Arc, Mutex, MutexGuard, Weak};

/// O que está por trás de um mapeamento, qualquer que seja o número de vistas.
pub struct Mapa {
    pub arquivo: Arquivo,
    tamanho: u64,
    /// Proteção pedida na criação, sem as opções.
    protecao: u32,
    /// Somado à proteção das vistas: 0x200 sem cache, 0x400 com gravação combinada.
    extra: u32,
    /// Quais páginas já têm memória, se ela for dada aos poucos por `VirtualAlloc`.
    aos_poucos: Option<Mutex<Trechos>>,
}

/// Arquivos do disco com mapeamento vivo: não podem encolher.
type Mapeados = Vec<((u64, u64), Weak<Mapa>)>;
static MAPEADOS: Mutex<Mapeados> = Mutex::new(Vec::new());

fn mapeados() -> MutexGuard<'static, Mapeados> {
    let mut m = MAPEADOS.lock().unwrap_or_else(|e| e.into_inner());
    m.retain(|(_, o)| o.strong_count() > 0);
    m
}

/// Se algum mapeamento ou vista ainda usa o arquivo.
pub fn em_uso(identidade: (u64, u64)) -> bool {
    mapeados().iter().any(|(i, _)| *i == identidade)
}

const COPIAR: u32 = 1;
const GRAVAR: u32 = 2;
const LER: u32 = 4;
const EXECUTAR: u32 = 0x20;

fn deixa_gravar(protecao: u32) -> bool {
    matches!(protecao, 4 | 0x40)
}

/// Separa a proteção das opções: proteção, extra e se a memória é dada aos poucos.
fn conferir_opcoes(pedido: u32) -> Result<(u32, u32, bool), u32> {
    const DE_PROGRAMA: u32 = 0x100_0000;
    const TODA: u32 = 0x800_0000;
    const AOS_POUCOS: u32 = 0x400_0000;
    const SEM_CACHE: u32 = 0x1000_0000;
    const COMBINADA: u32 = 0x4000_0000;
    const PAGINAS_GRANDES: u32 = 0x8000_0000;
    let (protecao, opcoes) = (pedido & 0xffff, pedido & !0xffff);
    if !matches!(protecao, 2 | 4 | 8 | 0x20 | 0x40 | 0x80) {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    if opcoes & !SEM_CACHE == DE_PROGRAMA {
        return Err(ERRO_NAO_E_PROGRAMA);
    }
    if opcoes == TODA | PAGINAS_GRANDES {
        return Err(ERRO_SEM_PRIVILEGIO);
    }
    let extra = match opcoes & !(TODA | AOS_POUCOS) {
        0 => 0,
        _ if opcoes & (TODA | AOS_POUCOS) == 0 => return Err(ERRO_PARAMETRO_INVALIDO),
        COMBINADA if protecao < 0x10 => 0x400,
        c if c & !COMBINADA == SEM_CACHE => 0x200,
        _ => return Err(ERRO_PARAMETRO_INVALIDO),
    };
    if opcoes & TODA != 0 && opcoes & AOS_POUCOS != 0 {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    Ok((protecao, extra, opcoes & AOS_POUCOS != 0))
}

/// Mapeamento sem arquivo: a memória vem do sistema.
fn de_memoria(tamanho: u64, protecao: u32, extra: u32, aos_poucos: bool) -> Result<Mapa, u32> {
    /// A partir daqui nem o que o sistema prometeria importa.
    const DEMAIS: u64 = 1 << 44;
    if tamanho == 0 {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    if tamanho >= 1 << 62 {
        return Err(if aos_poucos {
            ERRO_SEM_RECURSOS
        } else {
            ERRO_SEM_MEMORIA
        });
    }
    if !aos_poucos && tamanho >= DEMAIS {
        return Err(ERRO_SEM_MEMORIA);
    }
    if !aos_poucos && tamanho > limite() {
        return Err(ERRO_SEM_LIMITE);
    }
    let paginas = tamanho.div_ceil(PAGINA as u64) as usize;
    Ok(Mapa {
        arquivo: paginas::arquivo_de_memoria(tamanho).map_err(canais::traduzir)?,
        tamanho,
        protecao,
        extra,
        aos_poucos: aos_poucos.then(|| Mutex::new(Trechos::novo(paginas, VAZIA))),
    })
}

fn de_arquivo(handle: usize, tamanho: u64, protecao: u32, extra: u32) -> Result<Mapa, u32> {
    let a = canais::achar(handle)?;
    let arquivo = a.arquivo.as_ref().ok_or(ERRO_NAO_E_PROGRAMA)?;
    let dados = arquivo.dados().map_err(canais::traduzir)?;
    if dados.tipo != Tipo::Arquivo {
        return Err(ERRO_NAO_E_PROGRAMA);
    }
    let grava = deixa_gravar(protecao);
    if !a.acesso.ler || grava && !a.acesso.gravar || protecao >= 0x10 && !a.acesso.executar {
        return Err(ERRO_NEGADO);
    }
    if tamanho == 0 && dados.tamanho == 0 {
        return Err(ERRO_ARQUIVO_VAZIO);
    }
    if tamanho > dados.tamanho {
        if !grava {
            return Err(ERRO_SEM_MEMORIA);
        }
        arquivo.definir_tamanho(tamanho).map_err(canais::traduzir)?;
    }
    Ok(Mapa {
        arquivo: arquivo.duplicar().map_err(canais::traduzir)?,
        tamanho: if tamanho == 0 { dados.tamanho } else { tamanho },
        protecao,
        extra,
        aos_poucos: None,
    })
}

fn criar(
    arquivo: usize,
    seguranca: *const Seguranca,
    pedido: u32,
    tamanho: u64,
    nome: Option<String>,
) -> usize {
    let r = conferir_opcoes(pedido).and_then(|(protecao, extra, aos_poucos)| {
        let novo = || {
            // Medido: o handle zero vale como o de quem não tem arquivo.
            let sem_arquivo = arquivo == HANDLE_INVALIDO || arquivo == 0;
            let mapa = if sem_arquivo {
                de_memoria(tamanho, protecao, extra, aos_poucos)?
            } else {
                de_arquivo(arquivo, tamanho, protecao, extra)?
            };
            let identidade = mapa.arquivo.dados().map_err(canais::traduzir)?.identidade;
            let mapa = Arc::new(mapa);
            if !sem_arquivo {
                mapeados().push((identidade, Arc::downgrade(&mapa)));
            }
            // As vistas seguram só o mapa: o nome some quando o último handle fecha.
            let o = Objeto::novo(Estado::Mapa, None);
            let _ = o.mapa.set(mapa);
            Ok(o)
        };
        let tipo = std::mem::discriminant(&Estado::Mapa);
        let (o, existia) = objetos::criar_com_nome(nome, tipo, novo)?;
        let acesso = LER
            | if deixa_gravar(protecao) { GRAVAR } else { 0 }
            | if protecao >= 0x10 { EXECUTAR } else { 0 };
        Ok((o, existia, acesso))
    });
    match r {
        Ok((o, existia, acesso)) => {
            let aviso = if existia { ERRO_JA_EXISTE } else { 0 };
            // SAFETY: as funções públicas exigem que seja nulo ou legível.
            let herda = unsafe { herdavel(seguranca) };
            falhar(aviso, por_na_tabela(Coisa::Mapa(o, acesso), herda))
        }
        Err(e) => falhar(e, 0),
    }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_file_mapping_w(
    arquivo: usize,
    seguranca: *const Seguranca,
    protecao: u32,
    alto: u32,
    baixo: u32,
    nome: *const u16,
) -> usize {
    let tamanho = u64::from(alto) << 32 | u64::from(baixo);
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) };
    criar(arquivo, seguranca, protecao, tamanho, nome)
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_file_mapping_a(
    arquivo: usize,
    seguranca: *const Seguranca,
    protecao: u32,
    alto: u32,
    baixo: u32,
    nome: *const u8,
) -> usize {
    let tamanho = u64::from(alto) << 32 | u64::from(baixo);
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome_curto(nome) };
    criar(arquivo, seguranca, protecao, tamanho, nome)
}

fn abrir(acesso: u32, herda: i32, nome: Option<String>) -> usize {
    let r = nome.ok_or(ERRO_PARAMETRO_INVALIDO).and_then(|nome| {
        if nome.is_empty() {
            return Err(ERRO_HANDLE_INVALIDO);
        }
        let o = objetos::achar_nome(&nome, |e| matches!(e, Estado::Mapa))?;
        (acesso != 0).then_some(o).ok_or(ERRO_NEGADO)
    });
    match r {
        Ok(o) => por_na_tabela(Coisa::Mapa(o, acesso), herda != 0),
        Err(e) => falhar(e, 0),
    }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn open_file_mapping_w(a: u32, herda: i32, nome: *const u16) -> usize {
    // SAFETY: garantido por quem chama.
    abrir(a, herda, unsafe { ler_nome(nome) })
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn open_file_mapping_a(a: u32, herda: i32, nome: *const u8) -> usize {
    // SAFETY: garantido por quem chama.
    abrir(a, herda, unsafe { ler_nome_curto(nome) })
}

/// Proteção da vista para o acesso pedido, se o mapeamento e o handle deixarem.
fn protecao_da_vista(mapa: &Mapa, permitido: u32, acesso: u32) -> Result<u32, u32> {
    let pedido = acesso & (COPIAR | GRAVAR | LER | EXECUTAR);
    let executa = acesso & EXECUTAR != 0;
    // Cópia só vale sozinha; qualquer outro bit ganha dela.
    let copia = acesso & !EXECUTAR == COPIAR;
    let nivel = match pedido {
        _ if copia => 8,
        p if p & GRAVAR != 0 => 4,
        p if p & LER != 0 => 2,
        _ => 1,
    };
    let falta_handle = match nivel {
        8 => LER & !permitido,
        _ => pedido & (GRAVAR | LER) & !permitido,
    };
    let grava = nivel == 4;
    if grava && !deixa_gravar(mapa.protecao)
        || executa && nivel > 1 && mapa.protecao < 0x10
        || falta_handle != 0
    {
        return Err(ERRO_NEGADO);
    }
    if nivel == 1 {
        return if mapa.extra == 0 {
            Ok(1)
        } else {
            Err(ERRO_PARAMETRO_INVALIDO)
        };
    }
    Ok(mapa.extra | if executa { nivel << 4 } else { nivel })
}

fn ver(
    handle: usize,
    acesso: u32,
    posicao: u64,
    tamanho: usize,
    lugar: usize,
) -> Result<usize, u32> {
    let (o, permitido) = canais::mapa(handle)?;
    let mapa = o.mapa.get().ok_or(ERRO_HANDLE_INVALIDO)?;
    if !posicao.is_multiple_of(PASSO as u64) || !lugar.is_multiple_of(PASSO) {
        return Err(ERRO_MAL_ALINHADO);
    }
    let passa = |n| {
        lugar
            .checked_add(n)
            .is_none_or(|f: usize| f > MAIOR_ENDERECO + 1)
    };
    if passa(tamanho.max(1)) {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    let protecao = protecao_da_vista(mapa, permitido, acesso)?;
    let inteiro = mapa.tamanho.next_multiple_of(PAGINA as u64);
    let resto = inteiro.checked_sub(posicao).filter(|r| *r > 0);
    let resto = resto.ok_or(ERRO_NEGADO)?;
    if tamanho as u64 > resto {
        return Err(ERRO_NEGADO);
    }
    let tamanho = match tamanho {
        0 => usize::try_from(resto).map_err(|_| ERRO_SEM_MEMORIA)?,
        n => n.next_multiple_of(PAGINA),
    };
    if passa(tamanho) {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    let copia = matches!(protecao & 0xff, 8 | 0x80);
    let mut t = tabela();
    let (lugar, falta) = if lugar == 0 {
        (None, ERRO_SEM_MEMORIA)
    } else {
        (Some(lugar), ERRO_ENDERECO_INVALIDO)
    };
    let (base, sobra) = separar(lugar, tamanho).ok_or(falta)?;
    let valor = if mapa.aos_poucos.is_some() {
        VAZIA
    } else {
        protecao
    };
    // SAFETY: o lugar acabou de ser reservado e ninguém o usa.
    let r = unsafe {
        paginas::ver_arquivo(
            base,
            tamanho,
            &mapa.arquivo,
            posicao,
            copia,
            permissao(valor),
        )
    };
    if let Err(f) = r {
        // SAFETY: o mesmo lugar, ainda sem uso.
        unsafe { paginas::soltar(base, tamanho + sobra) };
        return Err(canais::traduzir(f));
    }
    let origem = Origem::Vista {
        mapa: mapa.clone(),
        posicao,
        copia,
    };
    let mut r = Reserva::nova(base, tamanho, protecao, origem, valor).com_sobra(sobra);
    if let Some(dadas) = &mapa.aos_poucos {
        let dadas = dadas.lock().unwrap_or_else(|e| e.into_inner());
        let primeira = (posicao / PAGINA as u64) as usize;
        for (f, v) in dadas.partes(primeira..primeira + tamanho / PAGINA) {
            if v != VAZIA {
                r.mudar(f.start - primeira..f.end - primeira, protecao)?;
            }
        }
    }
    t.insert(base, r);
    Ok(base)
}

/// `VirtualAlloc` deu memória a um trecho de uma vista: todas as outras também a recebem.
pub fn dar_memoria(t: &mut Tabela, m: &Arc<Mapa>, posicao: u64, faixa: Range<usize>) {
    let Some(dadas) = &m.aos_poucos else {
        return;
    };
    let pagina = |posicao: u64| (posicao / PAGINA as u64) as usize;
    let inicio = pagina(posicao);
    let faixa = inicio + faixa.start..inicio + faixa.end;
    let mut dadas = dadas.lock().unwrap_or_else(|e| e.into_inner());
    dadas.trocar(faixa.clone(), 1);
    for r in t.values_mut() {
        let Origem::Vista { mapa, posicao, .. } = &r.origem else {
            continue;
        };
        if !Arc::ptr_eq(mapa, m) {
            continue;
        }
        let (de, ate) = (pagina(*posicao), pagina(*posicao) + r.tamanho / PAGINA);
        let (de, ate, base) = (faixa.start.max(de), faixa.end.min(ate), de);
        if de >= ate {
            continue;
        }
        for (f, v) in r.trechos.partes(de - base..ate - base) {
            if v == VAZIA {
                // Se o hospedeiro recusar, a página continua sem memória nesta vista.
                let _ = r.mudar(f, r.original);
            }
        }
    }
}

pub extern "win64" fn map_view_of_file(
    handle: usize,
    acesso: u32,
    alto: u32,
    baixo: u32,
    tamanho: usize,
) -> usize {
    map_view_of_file_ex(handle, acesso, alto, baixo, tamanho, 0)
}

pub extern "win64" fn map_view_of_file_ex(
    handle: usize,
    acesso: u32,
    alto: u32,
    baixo: u32,
    tamanho: usize,
    lugar: usize,
) -> usize {
    let posicao = u64::from(alto) << 32 | u64::from(baixo);
    ver(handle, acesso, posicao, tamanho, lugar).unwrap_or_else(|e| falhar(e, 0))
}

pub extern "win64" fn unmap_view_of_file(endereco: usize) -> i32 {
    let mut t = tabela();
    let achada = achar(&mut t, endereco).filter(|r| matches!(r.origem, Origem::Vista { .. }));
    let Some(r) = achada else {
        return falhar(ERRO_ENDERECO_INVALIDO, FALSO);
    };
    let base = r.base;
    // SAFETY: a vista é do programa, que pediu para desfazê-la.
    unsafe { r.devolver() };
    t.remove(&base);
    VERDADEIRO
}

pub extern "win64" fn flush_view_of_file(endereco: usize, tamanho: usize) -> i32 {
    let mut t = tabela();
    let r = achar(&mut t, endereco).filter(|r| !matches!(r.origem, Origem::Privada));
    let r = r.ok_or(ERRO_ENDERECO_INVALIDO).and_then(|r| {
        let fim = match tamanho {
            0 => Some(r.base + r.tamanho),
            n => endereco.checked_add(n),
        };
        let fim = fim.filter(|f| *f <= r.base + r.tamanho);
        let inicio = endereco / PAGINA * PAGINA;
        Ok((inicio, fim.ok_or(ERRO_ENDERECO_INVALIDO)? - inicio))
    });
    drop(t);
    verdade(r.and_then(|(inicio, n)| paginas::descarregar(inicio, n).map_err(canais::traduzir)))
}
