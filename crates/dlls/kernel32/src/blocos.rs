//! Os blocos de um heap. Requisitos em `specs/N03/SPEC.md`.
//!
//! As listas de blocos livres seguem o esquema publicado como TLSF (Masmano e outros, 2004): duas
//! divisões por tamanho e um mapa de bits de cada, com custo constante. Cada bloco tem um cabeçalho
//! assinado com um segredo do heap; assinatura errada quer dizer memória estragada, bloco já solto
//! ou endereço que não é o começo de um bloco.

use basculante_plataforma::espera::{acordar, esperar};
use basculante_plataforma::{devolver_paginas, mudar_paginas, regiao, reservar_paginas};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicU32, AtomicU8, AtomicUsize, Ordering::*};
use std::sync::OnceLock;

pub enum Falha {
    SemMemoria,
    /// Cabeçalho errado neste bloco.
    Estragado(usize),
    /// Não há memória neste endereço.
    SemAcesso(usize),
}
type R<T> = Result<T, Falha>;

/// Os heaps e seus trechos ficam em múltiplos disto e têm tamanho múltiplo disto.
const PASSO: usize = 0x1_0000;
const UNIDADE: usize = 16;
/// Medido: o Windows trata à parte os blocos acima disto, e um heap de tamanho fixo os recusa.
const MAIOR_COMUM: usize = 0xf_eff8;
const PRIMEIRO_TRECHO: usize = 0x4_0000;
const MAIOR_TRECHO: usize = 0x200_0000;
const MARCA: usize = 0x6261_7363_756c_6121;

const LIVRE: u8 = 1;
const USADO: u8 = 2;
/// Fecha cada trecho.
const FIM: u8 = 3;
const GRANDE: u8 = 4;
/// Somado ao estado quando o bloco é de um handle móvel.
const MOVEL: u8 = 0x80;

/// Fica logo antes dos dados. Tamanhos em unidades de 16 bytes, com o cabeçalho.
#[repr(C)]
#[derive(Clone, Copy)]
struct Cabeca {
    tamanho: u32,
    /// Tamanho do bloco de trás; zero no primeiro.
    anterior: u32,
    /// Número do handle móvel, se houver.
    dono: u16,
    /// Bytes do fim que o programa não pediu.
    folga: u8,
    estado: u8,
    assinatura: u32,
}
const CABECA: usize = size_of::<Cabeca>();

/// Bloco livre: os vizinhos na lista ficam no lugar dos dados.
#[repr(C)]
struct Livre {
    cabeca: Cabeca,
    proximo: *mut Livre,
    antes: *mut Livre,
}
const MENOR: u32 = (size_of::<Livre>() / UNIDADE) as u32;

/// Pedaço contínuo de memória, com blocos encostados uns nos outros.
#[repr(C)]
struct Trecho {
    proximo: *mut Trecho,
    /// Tamanho reservado, múltiplo de `PASSO`.
    tamanho: usize,
    primeiro: *mut Cabeca,
    fim: *mut Cabeca,
}

/// Bloco grande, com páginas só dele.
#[repr(C, align(16))]
struct Grande {
    proximo: *mut Grande,
    antes: *mut Grande,
    reservado: usize,
    tamanho: usize,
    folga: [usize; 2],
    cabeca: Cabeca,
}
const ANTES_DO_GRANDE: usize = size_of::<Grande>();

const NIVEIS: usize = 29;
const DIVISOES: usize = 16;

/// Lista onde fica um bloco livre deste tamanho.
fn lugar(n: u32) -> (usize, usize) {
    if n < DIVISOES as u32 {
        return (0, n as usize);
    }
    let alto = 31 - n.leading_zeros();
    (
        alto as usize - 3,
        (n >> (alto - 4)) as usize & (DIVISOES - 1),
    )
}

/// Menor tamanho cuja lista só tem blocos onde cabem `n`.
fn arredondar(n: u32) -> u32 {
    if n < DIVISOES as u32 {
        return n;
    }
    n.saturating_add((1 << (31 - n.leading_zeros() - 4)) - 1)
}

/// Um bit para cada `PASSO` do espaço de endereços: 1 se for de algum heap. Assim, um endereço
/// qualquer pode ser conferido sem ser lido.
struct Mapa(usize);
impl Mapa {
    fn todo() -> Option<&'static Self> {
        const ESPACO: usize = 1 << 47;
        static MAPA: OnceLock<Option<Mapa>> = OnceLock::new();
        MAPA.get_or_init(|| reservar_paginas(ESPACO / PASSO / 8, 4096).map(Mapa))
            .as_ref()
    }
    fn byte(&self, endereco: usize) -> Option<(&AtomicU8, u8)> {
        let i = endereco / PASSO;
        if endereco >> 47 != 0 {
            return None;
        }
        // SAFETY: dentro da reserva, que nunca é devolvida; o acesso é sempre atômico.
        let b = unsafe { AtomicU8::from_ptr((self.0 + i / 8) as *mut u8) };
        Some((b, 1 << (i % 8)))
    }
    fn marcar(&self, inicio: usize, tamanho: usize, nosso: bool) {
        for e in (inicio..inicio + tamanho).step_by(PASSO) {
            if let Some((b, bit)) = self.byte(e) {
                if nosso {
                    b.fetch_or(bit, Release);
                } else {
                    b.fetch_and(!bit, Release);
                }
            }
        }
    }
    fn tem(endereco: usize) -> bool {
        let lido = Self::todo().and_then(|m| m.byte(endereco));
        lido.is_some_and(|(b, bit)| b.load(Acquire) & bit != 0)
    }
}

fn reservar(tamanho: usize) -> R<usize> {
    let mapa = Mapa::todo().ok_or(Falha::SemMemoria)?;
    let inicio = reservar_paginas(tamanho, PASSO).ok_or(Falha::SemMemoria)?;
    mapa.marcar(inicio, tamanho, true);
    Ok(inicio)
}
/// # Safety
/// O trecho precisa ter vindo de `reservar` e não ser mais usado.
unsafe fn devolver(inicio: usize, tamanho: usize) {
    if let Some(m) = Mapa::todo() {
        m.marcar(inicio, tamanho, false);
    }
    // SAFETY: garantido por quem chama.
    unsafe { devolver_paginas(inicio, tamanho) }
}

/// Número que só esta thread tem, sem perguntar ao sistema.
fn marca_da_thread() -> usize {
    thread_local!(static AQUI: u8 = const { 0 });
    AQUI.with(|a| a as *const u8 as usize)
}

/// Trava que a mesma thread pode tomar várias vezes.
struct Trava {
    estado: AtomicU32,
    vezes: AtomicU32,
    dono: AtomicUsize,
}
impl Trava {
    fn tomar(&self) {
        let eu = marca_da_thread();
        if self.dono.load(Relaxed) != eu {
            if self
                .estado
                .compare_exchange(0, 1, Acquire, Relaxed)
                .is_err()
            {
                self.disputar();
            }
            self.dono.store(eu, Relaxed);
        }
        self.vezes.store(self.vezes.load(Relaxed) + 1, Relaxed);
    }
    #[cold]
    fn disputar(&self) {
        // As operações são curtas: vale insistir um pouco antes de dormir.
        for _ in 0..100 {
            std::hint::spin_loop();
            if self.estado.load(Relaxed) == 0
                && self.estado.compare_exchange(0, 1, Acquire, Relaxed).is_ok()
            {
                return;
            }
        }
        while self.estado.swap(2, Acquire) != 0 {
            esperar(&self.estado, 2, None);
        }
    }
    fn soltar(&self) {
        // Medido: soltar sem ter tomado não é erro.
        if self.dono.load(Relaxed) != marca_da_thread() {
            return;
        }
        let vezes = self.vezes.load(Relaxed) - 1;
        self.vezes.store(vezes, Relaxed);
        if vezes == 0 {
            self.dono.store(0, Relaxed);
            if self.estado.swap(0, Release) == 2 {
                acordar(&self.estado, 1);
            }
        }
    }
}

/// Fica no começo do primeiro trecho; o endereço é o handle do heap.
#[repr(C)]
pub struct Cofre {
    heap: Heap,
    marca: usize,
    trava: Trava,
    /// Opções dadas na criação.
    pub opcoes: u32,
    pub fixo: bool,
    /// Valor que o programa escolheu em `HeapSetInformation`.
    pub modo: AtomicU32,
}

/// Acesso ao heap com a trava tomada, ou sem ela, se o programa a dispensou.
pub struct Aberto {
    cofre: *mut Cofre,
    trancado: bool,
}
impl std::ops::Deref for Aberto {
    type Target = Heap;
    fn deref(&self) -> &Heap {
        // SAFETY: o cofre existe até o programa o destruir, e a trava está tomada.
        unsafe { &(*self.cofre).heap }
    }
}
impl std::ops::DerefMut for Aberto {
    fn deref_mut(&mut self) -> &mut Heap {
        // SAFETY: como acima.
        unsafe { &mut (*self.cofre).heap }
    }
}
impl Drop for Aberto {
    fn drop(&mut self) {
        if self.trancado {
            // SAFETY: como acima.
            unsafe { (*self.cofre).trava.soltar() };
        }
    }
}

/// Os blocos e suas listas.
#[repr(C)]
pub struct Heap {
    trecho: Trecho,
    segredo: u64,
    fixo: bool,
    proximo_tamanho: usize,
    grandes: *mut Grande,
    niveis: u32,
    divisoes: [u32; NIVEIS],
    listas: [[*mut Livre; DIVISOES]; NIVEIS],
}

/// O que o percurso mostra de cada vez.
pub enum Item {
    Trecho {
        inicio: usize,
        cabeca: usize,
        tamanho: usize,
        primeiro: usize,
        fim: usize,
    },
    Bloco {
        dados: usize,
        tamanho: usize,
        custo: usize,
        trecho: usize,
        usado: bool,
        dono: Option<u16>,
    },
}

impl Cofre {
    /// Sem `maximo`, o heap cresce quando precisa. Devolve o handle.
    pub fn criar(opcoes: u32, inicial: usize, maximo: usize) -> R<usize> {
        let fixo = maximo != 0;
        let util = if fixo { inicial.max(maximo) } else { inicial };
        let util = util.checked_next_multiple_of(4096);
        let preciso = util.and_then(|u| u.checked_add(size_of::<Self>() + 2 * CABECA));
        let preciso = preciso.ok_or(Falha::SemMemoria)?;
        let preciso = preciso.max(if fixo { 0 } else { PRIMEIRO_TRECHO });
        let total = preciso.checked_next_multiple_of(PASSO);
        let total = total.filter(|t| t / UNIDADE <= u32::MAX as usize);
        let total = total.ok_or(Falha::SemMemoria)?;
        let c = reservar(total)? as *mut Self;
        // SAFETY: páginas novas, zeradas e só nossas; zero vale para todos os campos.
        unsafe {
            (*c).marca = MARCA ^ c as usize;
            (*c).opcoes = opcoes;
            (*c).fixo = fixo;
            let h = &mut (*c).heap;
            h.segredo = segredo();
            h.fixo = fixo;
            h.proximo_tamanho = 4 * PRIMEIRO_TRECHO;
            h.trecho.tamanho = total;
            let fim = if fixo {
                preciso & !(UNIDADE - 1)
            } else {
                total
            };
            h.preparar(c.cast(), size_of::<Self>(), fim);
        }
        Ok(c as usize)
    }

    /// O heap deste handle, se existir.
    pub fn de<'a>(handle: usize) -> R<&'a Self> {
        if handle.is_multiple_of(PASSO) && Mapa::tem(handle) {
            let c = handle as *const Self;
            // SAFETY: o endereço é de algum heap, então pode ser lido. A parte que muda só é
            // alcançada por `Aberto`.
            unsafe {
                if (*c).marca == MARCA ^ handle {
                    return Ok(&*c);
                }
            }
        }
        Err(Falha::SemAcesso(handle.wrapping_add(16)))
    }

    pub fn abrir(&self, sem_trava: bool) -> Aberto {
        if !sem_trava {
            self.trancar();
        }
        Aberto {
            cofre: self as *const Self as *mut Self,
            trancado: !sem_trava,
        }
    }
    pub fn trancar(&self) {
        self.trava.tomar();
    }
    pub fn destrancar(&self) {
        self.trava.soltar();
    }

    /// # Safety
    /// Ninguém pode usar o heap depois.
    pub unsafe fn destruir(handle: usize) {
        let c = handle as *mut Self;
        // SAFETY: garantido por quem chama; cada ponteiro é lido antes de o dono sumir.
        unsafe {
            let mut g = (*c).heap.grandes;
            while !g.is_null() {
                let proximo = (*g).proximo;
                devolver(g as usize, (*g).reservado);
                g = proximo;
            }
            let mut t = (*c).heap.trecho.proximo;
            while !t.is_null() {
                let proximo = (*t).proximo;
                devolver(t as usize, (*t).tamanho);
                t = proximo;
            }
            (*c).marca = 0;
            devolver(handle, (*c).heap.trecho.tamanho);
        }
    }
}

// SAFETY, para todo o bloco abaixo: os ponteiros usados são de trechos deste heap. Um cabeçalho só
// é seguido depois de a assinatura conferir, e as mudanças são feitas com a trava tomada, salvo se o
// programa dispensou a trava e assumiu essa ordem.
impl Heap {
    fn assinar(&self, c: *const Cabeca) -> u32 {
        // SAFETY: ver o começo do bloco.
        let v = unsafe { *c };
        let a = c as u64 ^ self.segredo;
        let b = u64::from(v.tamanho) | u64::from(v.anterior) << 32;
        let d = u64::from(v.dono) | u64::from(v.folga) << 16 | u64::from(v.estado) << 24;
        let m = (a ^ b.wrapping_mul(0x9e37_79b9_7f4a_7c15)).rotate_left(29);
        ((m ^ d).wrapping_mul(0xd6e8_feb8_6659_fd93) >> 32) as u32
    }
    unsafe fn gravar(&self, c: *mut Cabeca, tamanho: u32, anterior: u32, folga: u8, estado: u8) {
        // SAFETY: ver o começo do bloco.
        unsafe {
            *c = Cabeca {
                tamanho,
                anterior,
                dono: 0,
                folga,
                estado,
                assinatura: 0,
            };
            (*c).assinatura = self.assinar(c);
        }
    }
    unsafe fn conferir(&self, c: *mut Cabeca) -> R<Cabeca> {
        // SAFETY: ver o começo do bloco.
        let v = unsafe { *c };
        if v.assinatura != self.assinar(c) {
            return Err(Falha::Estragado(c as usize + CABECA));
        }
        Ok(v)
    }

    /// Cabeçalho do bloco em uso que começa em `dados`.
    fn bloco(&self, dados: usize) -> R<(*mut Cabeca, Cabeca)> {
        let c = dados.wrapping_sub(CABECA);
        if !Mapa::tem(c) {
            let legivel =
                dados >= PASSO && regiao(c).is_some_and(|r| r.permissao.is_some_and(|p| p.ler));
            return Err(if legivel {
                Falha::Estragado(dados)
            } else {
                Falha::SemAcesso(dados.wrapping_sub(1))
            });
        }
        if !dados.is_multiple_of(UNIDADE) {
            return Err(Falha::Estragado(dados));
        }
        let c = c as *mut Cabeca;
        // SAFETY: a página é de algum heap; se não for um bloco deste, a assinatura não confere.
        let v = unsafe { self.conferir(c) }?;
        match v.estado & !MOVEL {
            USADO | GRANDE => Ok((c, v)),
            _ => Err(Falha::Estragado(dados)),
        }
    }

    unsafe fn preparar(&mut self, t: *mut Trecho, comeco: usize, fim: usize) {
        // SAFETY: trecho novo, só nosso, com espaço de `comeco` até `fim`.
        unsafe {
            let primeiro = (t as usize + comeco.next_multiple_of(UNIDADE)) as *mut Cabeca;
            let ultimo = (t as usize + fim - CABECA) as *mut Cabeca;
            let n = ((ultimo as usize - primeiro as usize) / UNIDADE) as u32;
            (*t).primeiro = primeiro;
            (*t).fim = ultimo;
            self.gravar(ultimo, 1, n, 0, FIM);
            self.guardar(primeiro, n, 0);
        }
    }

    fn crescer(&mut self, n: u32) -> R<()> {
        if self.fixo {
            return Err(Falha::SemMemoria);
        }
        let extra = size_of::<Trecho>() + CABECA;
        let preciso = (n as usize * UNIDADE + extra).next_multiple_of(PASSO);
        let mut total = preciso.max(self.proximo_tamanho);
        let inicio = reservar(total).or_else(|_| {
            total = preciso;
            reservar(total)
        })?;
        self.proximo_tamanho = (self.proximo_tamanho * 2).min(MAIOR_TRECHO);
        let t = inicio as *mut Trecho;
        // SAFETY: trecho novo, só nosso. Entra no fim da lista, para o percurso manter a ordem.
        unsafe {
            (*t).tamanho = total;
            self.preparar(t, size_of::<Trecho>(), total);
            let mut ultimo = &raw mut self.trecho;
            while !(*ultimo).proximo.is_null() {
                ultimo = (*ultimo).proximo;
            }
            (*ultimo).proximo = t;
        }
        Ok(())
    }

    /// Marca o bloco como livre e o põe na lista.
    unsafe fn guardar(&mut self, c: *mut Cabeca, tamanho: u32, anterior: u32) {
        // SAFETY: ver o começo do bloco.
        unsafe {
            self.gravar(c, tamanho, anterior, 0, LIVRE);
            let (i, j) = lugar(tamanho);
            let (l, primeiro) = (c.cast::<Livre>(), self.listas[i][j]);
            (*l).proximo = primeiro;
            (*l).antes = null_mut();
            if !primeiro.is_null() {
                (*primeiro).antes = l;
            }
            self.listas[i][j] = l;
            self.divisoes[i] |= 1 << j;
            self.niveis |= 1 << i;
        }
    }
    unsafe fn tirar(&mut self, c: *mut Cabeca, tamanho: u32) -> R<()> {
        // SAFETY: ver o começo do bloco. Os vizinhos só são usados se apontarem de volta.
        unsafe {
            let l = c.cast::<Livre>();
            let (proximo, antes) = ((*l).proximo, (*l).antes);
            let (i, j) = lugar(tamanho);
            let de_volta = if antes.is_null() {
                self.listas[i][j] == l
            } else {
                Mapa::tem(antes as usize) && (*antes).proximo == l
            };
            let certo = proximo.is_null() || Mapa::tem(proximo as usize) && (*proximo).antes == l;
            if !de_volta || !certo {
                return Err(Falha::Estragado(c as usize + CABECA));
            }
            if !proximo.is_null() {
                (*proximo).antes = antes;
            }
            if !antes.is_null() {
                (*antes).proximo = proximo;
                return Ok(());
            }
            self.listas[i][j] = proximo;
            if proximo.is_null() {
                self.divisoes[i] &= !(1 << j);
                if self.divisoes[i] == 0 {
                    self.niveis &= !(1 << i);
                }
            }
        }
        Ok(())
    }

    /// Bloco livre onde cabem `n` unidades, ainda na lista.
    fn procurar(&self, n: u32) -> Option<*mut Cabeca> {
        let (i, j) = lugar(arredondar(n));
        if i < NIVEIS {
            let aqui = self.divisoes[i] & u32::MAX << j;
            if aqui != 0 {
                return Some(self.listas[i][aqui.trailing_zeros() as usize].cast());
            }
            let acima = self.niveis & (u32::MAX << i) << 1;
            if acima != 0 {
                let i = acima.trailing_zeros() as usize;
                let j = self.divisoes[i].trailing_zeros() as usize;
                return Some(self.listas[i][j].cast());
            }
        }
        // Na lista do próprio tamanho ainda pode haver um que sirva.
        let (i, j) = lugar(n);
        let mut l = self.listas[i][j];
        for _ in 0..32 {
            // SAFETY: ver o começo do bloco.
            unsafe {
                if l.is_null() || !Mapa::tem(l as usize) {
                    return None;
                }
                if (*l).cabeca.tamanho >= n {
                    return Some(l.cast());
                }
                l = (*l).proximo;
            }
        }
        None
    }

    /// Deixa `c`, com `total` unidades já fora das listas, em uso com `tamanho` bytes. O que sobrar
    /// vira bloco livre. O bloco seguinte precisa estar em uso.
    unsafe fn ocupar(
        &mut self,
        c: *mut Cabeca,
        total: u32,
        anterior: u32,
        tamanho: usize,
    ) -> R<()> {
        let n = unidades(tamanho);
        // SAFETY: ver o começo do bloco.
        unsafe {
            let seguinte = c.add(total as usize);
            let s = self.conferir(seguinte)?;
            let resto = total - n;
            let fica = if resto >= MENOR { n } else { total };
            let folga = fica as usize * UNIDADE - CABECA - tamanho;
            self.gravar(c, fica, anterior, folga as u8, USADO);
            if fica != total {
                self.guardar(c.add(n as usize), resto, n);
            }
            self.trocar_anterior(seguinte, s, if fica == total { total } else { resto });
        }
        Ok(())
    }
    unsafe fn trocar_anterior(&self, c: *mut Cabeca, v: Cabeca, anterior: u32) {
        // SAFETY: ver o começo do bloco; `v` é o conteúdo já conferido de `c`.
        unsafe {
            *c = Cabeca { anterior, ..v };
            (*c).assinatura = self.assinar(c);
        }
    }

    pub fn alocar(&mut self, tamanho: usize, zerar: bool) -> R<usize> {
        if tamanho > MAIOR_COMUM {
            return if self.fixo {
                Err(Falha::SemMemoria)
            } else {
                self.alocar_grande(tamanho)
            };
        }
        let n = unidades(tamanho);
        let c = match self.procurar(n) {
            Some(c) => c,
            None => {
                self.crescer(n)?;
                self.procurar(n).ok_or(Falha::SemMemoria)?
            }
        };
        // SAFETY: ver o começo do bloco. Os dados têm pelo menos `tamanho` bytes.
        unsafe {
            let v = self.conferir(c)?;
            if v.estado != LIVRE || v.tamanho < n {
                return Err(Falha::Estragado(c as usize + CABECA));
            }
            self.tirar(c, v.tamanho)?;
            self.ocupar(c, v.tamanho, v.anterior, tamanho)?;
            let dados = c.add(1).cast::<u8>();
            if zerar {
                dados.write_bytes(0, tamanho);
            }
            Ok(dados as usize)
        }
    }

    fn alocar_grande(&mut self, tamanho: usize) -> R<usize> {
        let total = tamanho.checked_add(ANTES_DO_GRANDE);
        let total = total.and_then(|t| t.checked_next_multiple_of(PASSO));
        let total = total.ok_or(Falha::SemMemoria)?;
        let g = reservar(total)? as *mut Grande;
        // SAFETY: páginas novas, zeradas e só nossas.
        unsafe {
            (*g).reservado = total;
            (*g).tamanho = tamanho;
            self.ligar_grande(g);
            self.gravar(&raw mut (*g).cabeca, 0, 0, 0, GRANDE);
        }
        Ok(g as usize + ANTES_DO_GRANDE)
    }
    unsafe fn ligar_grande(&mut self, g: *mut Grande) {
        // SAFETY: ver o começo do bloco.
        unsafe {
            (*g).antes = null_mut();
            (*g).proximo = self.grandes;
            if !self.grandes.is_null() {
                (*self.grandes).antes = g;
            }
        }
        self.grandes = g;
    }
    unsafe fn desligar_grande(&mut self, g: *mut Grande) -> R<()> {
        // SAFETY: ver o começo do bloco. Os vizinhos só são usados se apontarem de volta.
        unsafe {
            let (proximo, antes) = ((*g).proximo, (*g).antes);
            let de_volta = if antes.is_null() {
                self.grandes == g
            } else {
                Mapa::tem(antes as usize) && (*antes).proximo == g
            };
            let certo = proximo.is_null() || Mapa::tem(proximo as usize) && (*proximo).antes == g;
            if !de_volta || !certo {
                return Err(Falha::Estragado(g as usize + ANTES_DO_GRANDE));
            }
            if !proximo.is_null() {
                (*proximo).antes = antes;
            }
            if antes.is_null() {
                self.grandes = proximo;
            } else {
                (*antes).proximo = proximo;
            }
        }
        Ok(())
    }

    pub fn liberar(&mut self, dados: usize) -> R<()> {
        let (mut c, v) = self.bloco(dados)?;
        // SAFETY: ver o começo do bloco. Cada vizinho é conferido antes de ser mudado.
        unsafe {
            if v.estado & !MOVEL == GRANDE {
                let g = (dados - ANTES_DO_GRANDE) as *mut Grande;
                self.desligar_grande(g)?;
                devolver(g as usize, (*g).reservado);
                return Ok(());
            }
            let (mut total, mut anterior) = (v.tamanho, v.anterior);
            let mut seguinte = c.add(total as usize);
            let mut s = self.conferir(seguinte)?;
            let atras = match anterior {
                0 => None,
                n => {
                    let a = c.sub(n as usize);
                    Some((a, self.conferir(a)?)).filter(|(_, v)| v.estado == LIVRE)
                }
            };
            if s.estado == LIVRE {
                self.tirar(seguinte, s.tamanho)?;
                total += s.tamanho;
                (*seguinte).assinatura = 0;
                seguinte = seguinte.add(s.tamanho as usize);
                s = self.conferir(seguinte)?;
            }
            // Quem soltar de novo encontra a assinatura errada, mesmo se o bloco for juntado.
            (*c).assinatura = 0;
            if let Some((a, v)) = atras {
                self.tirar(a, v.tamanho)?;
                (c, total, anterior) = (a, total + v.tamanho, v.anterior);
            }
            self.guardar(c, total, anterior);
            self.trocar_anterior(seguinte, s, total);
            if anterior == 0 && s.estado == FIM {
                self.devolver_trecho(c)?;
            }
        }
        Ok(())
    }

    /// Devolve ao sistema o trecho vazio que começa em `c`, se já houver outro vazio de reserva.
    unsafe fn devolver_trecho(&mut self, c: *mut Cabeca) -> R<()> {
        // SAFETY: ver o começo do bloco.
        unsafe {
            let (mut achado, mut reserva) = (null_mut(), false);
            let mut antes = &raw mut self.trecho;
            loop {
                let t = (*antes).proximo;
                if t.is_null() {
                    break;
                }
                if (*t).primeiro == c {
                    achado = antes;
                } else {
                    let p = (*t).primeiro;
                    reserva |= (*p).estado == LIVRE && p.add((*p).tamanho as usize) == (*t).fim;
                }
                antes = t;
            }
            if !achado.is_null() && reserva {
                let t = (*achado).proximo;
                self.tirar(c, (*c).tamanho)?;
                (*achado).proximo = (*t).proximo;
                devolver(t as usize, (*t).tamanho);
            }
        }
        Ok(())
    }

    pub fn tamanho(&self, dados: usize) -> R<usize> {
        let (_, v) = self.bloco(dados)?;
        Ok(self.tamanho_de(dados, v))
    }
    fn tamanho_de(&self, dados: usize, v: Cabeca) -> usize {
        if v.estado & !MOVEL == GRANDE {
            // SAFETY: bloco grande já conferido.
            return unsafe { (*((dados - ANTES_DO_GRANDE) as *const Grande)).tamanho };
        }
        v.tamanho as usize * UNIDADE - CABECA - v.folga as usize
    }

    /// Número do handle móvel dono deste bloco.
    pub fn dono(&self, dados: usize) -> R<Option<u16>> {
        let (_, v) = self.bloco(dados)?;
        Ok((v.estado & MOVEL != 0).then_some(v.dono))
    }
    pub fn por_dono(&mut self, dados: usize, dono: Option<u16>) -> R<()> {
        let (c, v) = self.bloco(dados)?;
        // SAFETY: bloco conferido agora.
        unsafe {
            (*c).dono = dono.unwrap_or(0);
            (*c).estado = v.estado & !MOVEL | if dono.is_some() { MOVEL } else { 0 };
            (*c).assinatura = self.assinar(c);
        }
        Ok(())
    }

    /// Muda o tamanho, no lugar se der. Mantém o conteúdo e o dono.
    pub fn realocar(&mut self, dados: usize, tamanho: usize, zerar: bool, mover: bool) -> R<usize> {
        let (c, v) = self.bloco(dados)?;
        let antes = self.tamanho_de(dados, v);
        let dono = (v.estado & MOVEL != 0).then_some(v.dono);
        let limpar = |onde: usize| {
            if zerar && tamanho > antes {
                // SAFETY: o bloco em `onde` já tem `tamanho` bytes.
                unsafe { ((onde + antes) as *mut u8).write_bytes(0, tamanho - antes) };
            }
        };
        let no_lugar = if v.estado & !MOVEL == GRANDE {
            // SAFETY: bloco grande já conferido.
            let g = unsafe { &mut *((dados - ANTES_DO_GRANDE) as *mut Grande) };
            let cabe = tamanho <= g.reservado - ANTES_DO_GRANDE;
            // Um bloco que encolheu muito muda de lugar, para devolver a memória.
            let certo = cabe && (!mover || tamanho > MAIOR_COMUM && tamanho >= antes / 2);
            if certo {
                g.tamanho = tamanho;
            }
            certo
        } else {
            // SAFETY: bloco conferido agora.
            unsafe { self.esticar(c, v, tamanho) }?
        };
        if no_lugar {
            self.por_dono(dados, dono)?;
            limpar(dados);
            return Ok(dados);
        }
        if !mover {
            return Err(Falha::SemMemoria);
        }
        if v.estado & !MOVEL == GRANDE && tamanho > MAIOR_COMUM {
            let novo = self.mudar_grande(dados, tamanho)?;
            limpar(novo);
            return Ok(novo);
        }
        let novo = self.alocar(tamanho, false)?;
        // SAFETY: blocos distintos, os dois com pelo menos o menor dos tamanhos.
        unsafe {
            (novo as *mut u8).copy_from_nonoverlapping(dados as *const u8, antes.min(tamanho))
        };
        limpar(novo);
        self.por_dono(novo, dono)?;
        self.liberar(dados)?;
        Ok(novo)
    }

    /// Encolhe ou cresce para cima do vizinho livre. Falso se não couber.
    unsafe fn esticar(&mut self, c: *mut Cabeca, v: Cabeca, tamanho: usize) -> R<bool> {
        if tamanho > MAIOR_COMUM {
            return Ok(false);
        }
        let n = unidades(tamanho);
        // SAFETY: ver o começo do bloco.
        unsafe {
            let seguinte = c.add(v.tamanho as usize);
            let s = self.conferir(seguinte)?;
            let livre = if s.estado == LIVRE { s.tamanho } else { 0 };
            if v.tamanho + livre < n {
                return Ok(false);
            }
            // Só junta o vizinho se for preciso, ou se o fim deste bloco for ficar livre.
            let juntar = livre > 0 && (n > v.tamanho || v.tamanho - n >= MENOR);
            if juntar {
                self.tirar(seguinte, livre)?;
                (*seguinte).assinatura = 0;
            }
            if juntar || s.estado != LIVRE {
                self.ocupar(
                    c,
                    v.tamanho + if juntar { livre } else { 0 },
                    v.anterior,
                    tamanho,
                )?;
            } else {
                let folga = v.tamanho as usize * UNIDADE - CABECA - tamanho;
                self.gravar(c, v.tamanho, v.anterior, folga as u8, USADO);
            }
        }
        Ok(true)
    }

    fn mudar_grande(&mut self, dados: usize, tamanho: usize) -> R<usize> {
        let g = (dados - ANTES_DO_GRANDE) as *mut Grande;
        let total = tamanho.checked_add(ANTES_DO_GRANDE);
        let total = total.and_then(|t| t.checked_next_multiple_of(PASSO));
        let total = total.ok_or(Falha::SemMemoria)?;
        // SAFETY: bloco grande já conferido; sai da lista antes de mudar e volta depois.
        unsafe {
            let antes = (*g).reservado;
            self.desligar_grande(g)?;
            let Some(novo) = mudar_paginas(g as usize, antes, total, PASSO) else {
                self.ligar_grande(g);
                return Err(Falha::SemMemoria);
            };
            if let Some(m) = Mapa::todo() {
                m.marcar(g as usize, antes, false);
                m.marcar(novo, total, true);
            }
            let g = novo as *mut Grande;
            (*g).reservado = total;
            (*g).tamanho = tamanho;
            self.ligar_grande(g);
            // A assinatura depende do endereço.
            let c = &raw mut (*g).cabeca;
            (*c).assinatura = self.assinar(c);
            Ok(novo + ANTES_DO_GRANDE)
        }
    }

    /// Confere um bloco.
    pub fn valido(&self, dados: usize) -> R<()> {
        self.bloco(dados).map(|_| ())
    }
    /// Confere todos os blocos.
    pub fn todos_validos(&self) -> bool {
        // SAFETY: ver o começo do bloco.
        unsafe {
            let mut t = &raw const self.trecho;
            while !t.is_null() {
                let (mut c, mut anterior) = ((*t).primeiro, 0);
                loop {
                    match self.conferir(c) {
                        Ok(v) if v.anterior == anterior => {
                            if v.estado == FIM {
                                break;
                            }
                            anterior = v.tamanho;
                            c = c.add(v.tamanho as usize);
                        }
                        _ => return false,
                    }
                }
                t = (*t).proximo;
            }
            let mut g = self.grandes;
            while !g.is_null() {
                if self.conferir(&raw mut (*g).cabeca).is_err() {
                    return false;
                }
                g = (*g).proximo;
            }
        }
        true
    }

    /// Maior bloco que cabe sem crescer.
    pub fn maior_livre(&self) -> usize {
        let Some(i) = self.niveis.checked_ilog2() else {
            return 0;
        };
        let j = self.divisoes[i as usize].checked_ilog2().unwrap_or(0);
        let (mut l, mut maior) = (self.listas[i as usize][j as usize], 0);
        while !l.is_null() {
            // SAFETY: ver o começo do bloco.
            unsafe {
                maior = maior.max((*l).cabeca.tamanho as usize * UNIDADE - CABECA);
                l = (*l).proximo;
            }
        }
        maior
    }

    /// O item depois do que começa em `atual`; com zero, o primeiro. `None` no fim.
    pub fn seguinte(&self, atual: usize) -> R<Option<Item>> {
        // SAFETY: ver o começo do bloco.
        unsafe {
            let mut t = &raw const self.trecho;
            let mut numero = 0;
            if atual == 0 {
                return Ok(Some(self.item_do_trecho(t)));
            }
            while !t.is_null() {
                let (inicio, fim) = (t as usize, (*t).fim as usize);
                if (inicio..=fim).contains(&atual) {
                    let c = if atual == inicio {
                        (*t).primeiro
                    } else {
                        let c = atual.wrapping_sub(CABECA) as *mut Cabeca;
                        if c < (*t).primeiro || !atual.is_multiple_of(UNIDADE) {
                            return Err(Falha::Estragado(atual));
                        }
                        c.add(self.conferir(c)?.tamanho as usize)
                    };
                    let v = self.conferir(c)?;
                    if v.estado != FIM {
                        return Ok(Some(self.item_do_bloco(c as usize + CABECA, v, numero)));
                    }
                    let proximo = (*t).proximo;
                    return Ok(if !proximo.is_null() {
                        Some(self.item_do_trecho(proximo))
                    } else {
                        self.item_do_grande(self.grandes)
                    });
                }
                t = (*t).proximo;
                numero += 1;
            }
            let (_, v) = self.bloco(atual)?;
            if v.estado & !MOVEL != GRANDE {
                return Err(Falha::Estragado(atual));
            }
            let g = (atual - ANTES_DO_GRANDE) as *const Grande;
            Ok(self.item_do_grande((*g).proximo))
        }
    }
    unsafe fn item_do_trecho(&self, t: *const Trecho) -> Item {
        // SAFETY: trecho deste heap.
        unsafe {
            let inicio = t as usize;
            Item::Trecho {
                inicio,
                cabeca: (*t).primeiro as usize - inicio,
                tamanho: (*t).tamanho,
                primeiro: (*t).primeiro as usize,
                fim: inicio + (*t).tamanho,
            }
        }
    }
    fn item_do_bloco(&self, dados: usize, v: Cabeca, trecho: usize) -> Item {
        let tamanho = self.tamanho_de(dados, v);
        let grande = v.estado & !MOVEL == GRANDE;
        Item::Bloco {
            dados,
            tamanho,
            custo: if grande {
                ANTES_DO_GRANDE
            } else {
                v.tamanho as usize * UNIDADE - tamanho
            },
            trecho,
            usado: v.estado != LIVRE,
            dono: (v.estado & MOVEL != 0).then_some(v.dono),
        }
    }
    unsafe fn item_do_grande(&self, g: *const Grande) -> Option<Item> {
        // SAFETY: nulo ou bloco grande deste heap.
        let v = unsafe { g.as_ref() }?.cabeca;
        Some(self.item_do_bloco(g as usize + ANTES_DO_GRANDE, v, 0))
    }
}

fn unidades(tamanho: usize) -> u32 {
    (((tamanho + CABECA).div_ceil(UNIDADE)) as u32).max(MENOR)
}

/// Número que muda a cada heap e a cada execução.
fn segredo() -> u64 {
    use std::hash::{BuildHasher, Hasher, RandomState};
    RandomState::new().build_hasher().finish()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn listas_por_tamanho() {
        assert_eq!((lugar(2), lugar(15), lugar(16)), ((0, 2), (0, 15), (1, 0)));
        assert_eq!(
            (lugar(31), lugar(32), lugar(u32::MAX)),
            ((1, 15), (2, 0), (28, 15))
        );
        for n in 2..70_000 {
            // Todo bloco da lista escolhida serve para `n`.
            let (i, j) = lugar(arredondar(n));
            let menor = if i == 0 { j } else { (16 + j) << (i - 1) };
            assert!(menor as u32 >= n, "{n}");
        }
    }

    /// Sorteia operações e confere conteúdo, tamanho e estrutura.
    #[test]
    fn sorteio() {
        let handle = Cofre::criar(0, 0, 0).ok().unwrap();
        let mut h = Cofre::de(handle).ok().unwrap().abrir(false);
        let mut semente = 7u64;
        let mut s = |n: u64| {
            semente = semente
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (semente >> 33) % n
        };
        let mut vivos: Vec<(usize, usize, u8)> = Vec::new();
        for volta in 0..60_000u32 {
            let faixa = [40, 700, 20_000, 3_000_000][[0, 0, 0, 1, 1, 1, 2, 3][s(8) as usize]];
            let (n, marca) = (s(faixa) as usize, volta as u8);
            let i = s(vivos.len().max(1) as u64) as usize;
            let cheio = |p: usize, n: usize, m: u8| {
                // SAFETY: bloco vivo com `n` bytes; bastam as pontas.
                unsafe {
                    let p = p as *mut u8;
                    p.write_bytes(m, n.min(64));
                    p.add(n - n.min(64)).write_bytes(m, n.min(64));
                }
            };
            let conferir = |p: usize, n: usize, m: u8| {
                // SAFETY: como acima.
                let v = unsafe { std::slice::from_raw_parts(p as *const u8, n) };
                let pontas = v[..n.min(64)].iter().chain(&v[n - n.min(64)..]);
                assert!(pontas.copied().all(|b| b == m));
            };
            match s(5) {
                0 | 1 if vivos.len() < 400 => {
                    let p = h.alocar(n, false).ok().unwrap();
                    cheio(p, n, marca);
                    vivos.push((p, n, marca));
                }
                2 if !vivos.is_empty() => {
                    let (p, antes, m) = vivos[i];
                    conferir(p, antes, m);
                    let p = h.realocar(p, n, true, true).ok().unwrap();
                    if n >= antes && antes >= 64 {
                        // SAFETY: o bloco tem `n` bytes.
                        let v = unsafe { std::slice::from_raw_parts(p as *const u8, n) };
                        assert!(v[..64].iter().chain(&v[antes - 64..antes]).all(|b| *b == m));
                        assert!(v[antes..].iter().all(|b| *b == 0));
                    }
                    cheio(p, n, marca);
                    vivos[i] = (p, n, marca);
                }
                _ if !vivos.is_empty() => {
                    let (p, n, m) = vivos.swap_remove(i);
                    conferir(p, n, m);
                    assert_eq!(h.tamanho(p).ok(), Some(n));
                    assert!(h.liberar(p).is_ok());
                    assert!(h.valido(p).is_err());
                }
                _ => {}
            }
            if volta % 500 == 0 {
                assert!(h.todos_validos());
            }
        }
        let (mut atual, mut usados) = (0, 0);
        while let Some(i) = h.seguinte(atual).ok().unwrap() {
            atual = match i {
                Item::Trecho { inicio, .. } => inicio,
                Item::Bloco {
                    dados,
                    usado,
                    tamanho,
                    ..
                } => {
                    if usado {
                        usados += 1;
                        assert!(vivos.iter().any(|v| v.0 == dados && v.1 == tamanho));
                    }
                    dados
                }
            };
        }
        assert_eq!(usados, vivos.len());
        for (p, ..) in vivos {
            assert!(h.liberar(p).is_ok());
        }
        assert!(h.todos_validos() && h.grandes.is_null());
        drop(h);
        // SAFETY: ninguém mais usa.
        unsafe { Cofre::destruir(handle) };
    }
}
