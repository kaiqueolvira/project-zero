//! Onde cada parte do registro fica guardada, quem a tem aberta e quem espera mudanças.

use super::arvore::{Arvore, Mudanca, Nome, RAIZ};
use crate::objetos::{acender, Objeto};
use crate::*;
use basculante_plataforma::diario::{desta_ligacao, pasta_de_dados, Diario, Exclusivo};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, Weak};

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

enum Onde {
    /// Partilhada com os outros processos.
    Sistema(Diario),
    /// Arquivo do programa. O segundo campo diz se há o que gravar.
    Arquivo(Exclusivo, bool),
    /// Some com o processo: não há onde gravar.
    Memoria,
}

/// Quem espera uma mudança. Fica depois de avisado, para não perder o que vier antes do próximo
/// pedido.
struct Vigia {
    chave: u64,
    no: u32,
    filtro: u32,
    com_filhas: bool,
    evento: Option<Arc<Objeto>>,
    pendente: bool,
}

struct Estado {
    arvore: Arvore,
    onde: Onde,
    vigias: Vec<Vigia>,
}

/// Uma árvore com o lugar onde fica guardada.
pub struct Colmeia {
    estado: Mutex<Estado>,
    /// Níveis acima da raiz dela.
    pub acima: usize,
    pub do_sistema: bool,
    identidade: Option<(u64, u64)>,
    exclusiva: bool,
}

/// O que `RegNotifyChangeKeyValue` distingue.
pub const MUDOU_FILHA: u32 = 1;
pub const MUDOU_VALOR: u32 = 4;

/// Mudanças feitas de uma vez, sem que outro processo veja o meio.
pub struct Lote<'a> {
    pub arvore: &'a mut Arvore,
    agora: u64,
    anotar: Vec<u8>,
    mexidas: Vec<(u32, u32)>,
}

impl Lote<'_> {
    pub fn fazer(&mut self, m: Mudanca) {
        let bytes = m.escrever(self.agora);
        if aplicar(self.arvore, m, self.agora, &mut self.mexidas) {
            self.anotar.extend(bytes);
        }
    }
}

/// Aplica e anota em `mexidas` a chave e o tipo de mudança.
fn aplicar(a: &mut Arvore, m: Mudanca, agora: u64, mexidas: &mut Vec<(u32, u32)>) -> bool {
    let (no, tipo) = match &m {
        Mudanca::Criar { mae, .. } => (*mae, MUDOU_FILHA),
        Mudanca::Gravar { no, .. } | Mudanca::Tirar { no, .. } => (*no, MUDOU_VALOR),
        Mudanca::Apagar { no } | Mudanca::Renomear { no, .. } => (*no, MUDOU_FILHA),
    };
    let sobe = matches!(m, Mudanca::Apagar { .. } | Mudanca::Renomear { .. });
    if !a.aplicar(m, agora) {
        return false;
    }
    mexidas.push((if sobe { a[no].mae } else { no }, tipo));
    if a[no].apagado {
        mexidas.push((no, u32::MAX));
    }
    true
}

impl Estado {
    /// Lê o que os outros processos anotaram. A trava do diário já está tomada.
    fn sincronizar(&mut self, mexidas: &mut Vec<(u32, u32)>) {
        let Onde::Sistema(d) = &mut self.onde else {
            return;
        };
        let novidades = d.novidades().unwrap_or_default();
        let mut resto = &novidades[..];
        while let Some((m, agora)) = Mudanca::ler(&mut resto) {
            aplicar(&mut self.arvore, m, agora, mexidas);
        }
        d.leu(novidades.len() - resto.len());
    }

    /// Eventos a acender por causa das mudanças.
    fn avisados(&mut self, mexidas: &[(u32, u32)]) -> Vec<Arc<Objeto>> {
        let a = &self.arvore;
        let interessa = |v: &Vigia| {
            mexidas.iter().any(|(no, tipo)| {
                v.filtro & tipo != 0 && (v.no == *no || v.com_filhas && a.contem(v.no, *no))
                    || *tipo == u32::MAX && v.no == *no
            })
        };
        let mut eventos = Vec::new();
        for v in self.vigias.iter_mut().filter(|v| interessa(v)) {
            match v.evento.take() {
                Some(e) => eventos.push(e),
                None => v.pendente = true,
            }
        }
        eventos
    }
}

impl Colmeia {
    fn nova(arvore: Arvore, onde: Onde, acima: usize, identidade: Option<(u64, u64)>) -> Self {
        Self {
            do_sistema: identidade.is_none(),
            estado: Mutex::new(Estado {
                arvore,
                onde,
                vigias: Vec::new(),
            }),
            acima,
            identidade,
            exclusiva: false,
        }
    }

    /// Consulta com o que já foi mudado por qualquer processo.
    pub fn ver<T>(&self, f: impl FnOnce(&Arvore) -> T) -> T {
        let mut e = travar(&self.estado);
        let mut mexidas = Vec::new();
        if let Onde::Sistema(d) = &e.onde {
            if d.tem_novidade() && d.trancar_para_ler().is_ok() {
                e.sincronizar(&mut mexidas);
                if let Onde::Sistema(d) = &e.onde {
                    d.soltar();
                }
            }
        }
        let r = f(&e.arvore);
        let eventos = e.avisados(&mexidas);
        drop(e);
        eventos.iter().for_each(|o| acender(o, true));
        r
    }

    /// O que `f` fizer antes de falhar continua valendo.
    pub fn mudar<T>(&self, f: impl FnOnce(&mut Lote) -> Result<T, u32>) -> Result<T, u32> {
        let mut guarda = travar(&self.estado);
        let e = &mut *guarda;
        let mut mexidas = Vec::new();
        if let Onde::Sistema(d) = &e.onde {
            d.trancar().map_err(|_| ERRO_SEM_RECURSOS)?;
            e.sincronizar(&mut mexidas);
        }
        let mut lote = Lote {
            arvore: &mut e.arvore,
            agora: tempo::agora(),
            anotar: Vec::new(),
            mexidas,
        };
        let r = f(&mut lote);
        let Lote {
            anotar, mexidas, ..
        } = lote;
        let gravou = match &mut e.onde {
            Onde::Sistema(d) => {
                let gravou = anotar.is_empty() || d.anotar(&anotar).is_ok();
                d.soltar();
                gravou
            }
            Onde::Arquivo(_, mudou) => {
                *mudou |= !anotar.is_empty();
                true
            }
            Onde::Memoria => true,
        };
        if !gravou {
            // Os números das chaves já não batem com os dos outros processos.
            eprintln!("basculante: não consegui gravar o registro; as mudanças valem só aqui");
            e.onde = Onde::Memoria;
        }
        let eventos = e.avisados(&mexidas);
        drop(guarda);
        eventos.iter().for_each(|o| acender(o, true));
        r
    }

    pub fn despejar(&self) -> Result<(), u32> {
        let mut guarda = travar(&self.estado);
        let e = &mut *guarda;
        let feito = match &mut e.onde {
            Onde::Sistema(d) => d.despejar().is_ok(),
            Onde::Arquivo(arquivo, mudou) if *mudou => {
                let bytes = e.arvore.escrever(tempo::agora());
                *mudou = false;
                bytes.is_ok_and(|b| arquivo.gravar(&b).is_ok())
            }
            _ => true,
        };
        feito.then_some(()).ok_or(ERRO_FALHA_GERAL)
    }

    /// Pede um aviso da próxima mudança, ou avisa já se uma aconteceu desde o último pedido.
    fn vigiar(&self, chave: &ChaveAberta, filtro: u32, com_filhas: bool, evento: Arc<Objeto>) {
        let mut e = travar(&self.estado);
        let i = e.vigias.iter().position(|v| v.chave == chave.numero);
        let i = i.unwrap_or_else(|| {
            e.vigias.push(Vigia {
                chave: chave.numero,
                no: chave.no,
                filtro,
                com_filhas,
                evento: None,
                pendente: false,
            });
            e.vigias.len() - 1
        });
        let v = &mut e.vigias[i];
        if std::mem::take(&mut v.pendente) {
            drop(e);
            return acender(&evento, true);
        }
        v.evento = Some(evento);
    }
}

/// Arquivos de programa abertos por este processo.
static ARQUIVOS: Mutex<Vec<(u64, u64, Weak<Colmeia>)>> = Mutex::new(Vec::new());

impl Drop for Colmeia {
    fn drop(&mut self) {
        let Some((a, b)) = self.identidade else {
            return;
        };
        let _ = self.despejar();
        // Solta o arquivo antes de sair da lista: quem o abrir de novo espera por isso.
        let mut lista = travar(&ARQUIVOS);
        travar(&self.estado).onde = Onde::Memoria;
        lista.retain(|(x, y, c)| (*x, *y) != (a, b) || c.strong_count() > 0);
    }
}

/// Uma chave aberta por um handle.
pub struct ChaveAberta {
    pub colmeia: Arc<Colmeia>,
    pub no: u32,
    pub acesso: u32,
    numero: u64,
}

impl ChaveAberta {
    pub fn nova(colmeia: Arc<Colmeia>, no: u32, acesso: u32) -> Arc<Self> {
        static NUMERO: AtomicU64 = AtomicU64::new(0);
        Arc::new(Self {
            colmeia,
            no,
            acesso,
            numero: NUMERO.fetch_add(1, SeqCst),
        })
    }

    pub fn vigiar(&self, filtro: u32, com_filhas: bool, evento: Arc<Objeto>) {
        self.colmeia.vigiar(self, filtro, com_filhas, evento);
    }
}

impl Drop for ChaveAberta {
    /// Fechar a chave também avisa quem espera.
    fn drop(&mut self) {
        let mut e = travar(&self.colmeia.estado);
        let i = e.vigias.iter().position(|v| v.chave == self.numero);
        let v = i.map(|i| e.vigias.swap_remove(i));
        drop(e);
        if let Some(evento) = v.and_then(|v| v.evento) {
            acender(&evento, true);
        }
    }
}

/// Níveis acima da raiz de um arquivo de programa: `\REGISTRY\A\{número}`.
const ACIMA_DO_ARQUIVO: usize = 3;

pub fn abrir_arquivo(caminho: &Path, exclusiva: bool) -> Result<Arc<Colmeia>, u32> {
    let arquivo = Exclusivo::abrir(caminho).map_err(|e| canais::traduzir(e.into()))?;
    let id = arquivo.identidade().map_err(|_| ERRO_FALHA_GERAL)?;
    loop {
        let mut lista = travar(&ARQUIVOS);
        if let Some((_, _, c)) = lista.iter().find(|(a, b, _)| (*a, *b) == id) {
            let viva = c.upgrade();
            drop(lista);
            match viva {
                Some(c) if exclusiva || c.exclusiva => return Err(ERRO_PARTILHA),
                Some(c) => return Ok(c),
                // Está sendo gravada e fechada por outra thread.
                None => std::thread::yield_now(),
            }
            continue;
        }
        if !arquivo.segurar() {
            return Err(ERRO_PARTILHA);
        }
        let bytes = arquivo.ler().map_err(|_| ERRO_FALHA_GERAL)?;
        let novo = bytes.is_empty();
        let arvore = if novo {
            Arvore::nova()
        } else {
            Arvore::ler(&bytes).map_err(|_| super::ERRO_REGISTRO_ESTRAGADO)?
        };
        let onde = Onde::Arquivo(arquivo, novo);
        let mut c = Colmeia::nova(arvore, onde, ACIMA_DO_ARQUIVO, Some(id));
        c.exclusiva = exclusiva;
        let c = Arc::new(c);
        lista.push((id.0, id.1, Arc::downgrade(&c)));
        return Ok(c);
    }
}

/// Grava os arquivos de programa que ficaram abertos.
pub fn encerrar() {
    let abertos: Vec<_> = travar(&ARQUIVOS)
        .iter()
        .filter_map(|(_, _, c)| c.upgrade())
        .collect();
    for c in abertos {
        let _ = c.despejar();
    }
}

const MARCA: &[u8; 8] = b"BSCREG1\n";
/// A partir daqui vale a pena juntar o diário com a base.
const DIARIO_GRANDE: usize = 1 << 20;

/// Marca, ligação da máquina e resumo da base a que o diário pertence.
fn comeco(base: &[u8]) -> Vec<u8> {
    // FNV-1a, só para notar que a base foi trocada.
    let passo = |s: u64, b: &u8| (s ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3);
    let resumo = base.iter().fold(0xcbf2_9ce4_8422_2325, passo);
    [&MARCA[..], &desta_ligacao(), &resumo.to_le_bytes()].concat()
}

fn abrir_sistema() -> Result<Colmeia, String> {
    let pasta = pasta_de_dados().ok_or("não sei onde fica a pasta do usuário")?;
    let falha = |e: std::io::Error| format!("{}: {e}", pasta.display());
    let (mut d, sozinho) = Diario::abrir(&pasta).map_err(falha)?;
    let mut base = d.base().map_err(falha)?;
    let mut esperado = comeco(&base);
    let ler = |b: &[u8]| Arvore::ler(b).map_err(|e| format!("{}: {e}", pasta.display()));
    let mut arvore = if base.is_empty() {
        super::padrao::arvore()
    } else {
        ler(&base)?
    };
    let anotado = d.novidades().map_err(falha)?;
    // Tudo menos a ligação da máquina precisa bater.
    let ligacao = MARCA.len()..MARCA.len() + desta_ligacao().len();
    let mesma_base = anotado.len() >= esperado.len()
        && anotado[..ligacao.start] == esperado[..ligacao.start]
        && anotado[ligacao.end..esperado.len()] == esperado[ligacao.end..];
    let mesma_ligacao = mesma_base && anotado[ligacao.clone()] == esperado[ligacao];
    if mesma_base {
        let mut resto = &anotado[esperado.len()..];
        while let Some((m, agora)) = Mudanca::ler(&mut resto) {
            arvore.aplicar(m, agora);
        }
        d.leu(anotado.len() - resto.len());
    }
    let juntar = anotado.len() > DIARIO_GRANDE && !arvore.tem_volateis();
    if sozinho && (base.is_empty() || !mesma_ligacao || juntar) {
        base = arvore
            .escrever(tempo::agora())
            .map_err(|e| format!("{}: {e}", pasta.display()))?;
        esperado = comeco(&base);
        d.recomecar(&base, &esperado).map_err(falha)?;
        // Relida, para as chaves terem os mesmos números que nos outros processos.
        arvore = ler(&base)?;
    } else if !mesma_base {
        return Err(format!("{}: o diário não é desta base", pasta.display()));
    }
    d.entrar().map_err(falha)?;
    d.soltar();
    // A raiz é `\REGISTRY`.
    Ok(Colmeia::nova(arvore, Onde::Sistema(d), 1, None))
}

pub fn sistema() -> &'static Arc<Colmeia> {
    static SISTEMA: OnceLock<Arc<Colmeia>> = OnceLock::new();
    SISTEMA.get_or_init(|| {
        Arc::new(abrir_sistema().unwrap_or_else(|e| {
            eprintln!("basculante: registro só em memória, porque não abriu: {e}");
            Colmeia::nova(super::padrao::arvore(), Onde::Memoria, 1, None)
        }))
    })
}

/// Anda da chave `no` até a do caminho, seguindo as ligações. `None` se faltar alguma.
pub fn andar(a: &Arvore, no: u32, partes: &[Nome], seguir_a_ultima: bool) -> Option<u32> {
    /// Ligações em círculo acabam aqui.
    fn passo(a: &Arvore, mut no: u32, partes: &[Nome], seguir: bool, restam: u32) -> Option<u32> {
        for (i, p) in partes.iter().enumerate() {
            no = a[no].filha(p)?;
            if a[no].ligacao && (seguir || i + 1 < partes.len()) {
                no = passo(a, RAIZ, &destino(a, no)?, true, restam.checked_sub(1)?)?;
            }
        }
        Some(no)
    }
    const LIGACOES: u32 = 64;
    passo(a, no, partes, seguir_a_ultima, LIGACOES)
}

/// Aonde uma ligação leva: um caminho que começa por `\Registry`, a raiz do sistema.
fn destino(a: &Arvore, no: u32) -> Option<Vec<Nome>> {
    let nome: Nome = super::ALVO_DA_LIGACAO.encode_utf16().collect();
    let caminho = super::letras(&a[no].valor(&nome)?.dados);
    let mut partes = caminho.split(|u| *u == super::BARRA).skip(1);
    let raiz = String::from_utf16_lossy(partes.next()?);
    let certo = raiz.eq_ignore_ascii_case("Registry");
    certo.then(|| partes.map(<[u16]>::to_vec).collect())
}
