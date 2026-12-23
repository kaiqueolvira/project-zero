//! Tabelas de páginas do x86-64, em 4 níveis (spec K03).
//!
//! A lógica não acessa memória: quem usa fornece a leitura e a escrita das tabelas.

pub const PRESENTE: u64 = 1;
pub const GRAVAVEL: u64 = 1 << 1;
pub const USUARIO: u64 = 1 << 2;
pub const SEM_CACHE: u64 = (1 << 3) | (1 << 4);
pub const GRANDE: u64 = 1 << 7;
pub const NAO_EXECUTAVEL: u64 = 1 << 63;
/// O processador liga este bit ao usar a página.
pub const USADA: u64 = 1 << 5;
pub const ENDERECO: u64 = 0x000f_ffff_ffff_f000;

/// Tamanho da página grande.
pub const PAGINA_GRANDE: u64 = 2 << 20;

pub trait Memoria {
    fn ler(&self, tabela: u64, indice: usize) -> u64;
    fn gravar(&mut self, tabela: u64, indice: usize, valor: u64);
    /// Um quadro novo e zerado.
    fn nova_tabela(&mut self) -> Option<u64>;
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Erro {
    SemMemoria,
    Desalinhado,
    EnderecoInvalido,
    JaMapeado,
    NaoMapeado,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Traducao {
    pub fisico: u64,
    pub gravavel: bool,
    pub usuario: bool,
    pub executavel: bool,
}

/// Endereço cujos bits altos repetem o bit 47.
pub fn canonico(e: u64) -> bool {
    let alto = e >> 47;
    alto == 0 || alto == 0x1ffff
}

fn indice(e: u64, nivel: u32) -> usize {
    ((e >> (12 + 9 * nivel)) & 511) as usize
}

/// Liga a página em `virtual_` ao quadro em `fisico`. Com `GRANDE`, a página tem 2 MiB.
pub fn mapear(
    m: &mut impl Memoria,
    raiz: u64,
    virtual_: u64,
    fisico: u64,
    opcoes: u64,
) -> Result<(), Erro> {
    let folha = u32::from(opcoes & GRANDE != 0);
    let tamanho = if folha == 1 { PAGINA_GRANDE } else { crate::PAGINA };
    if !virtual_.is_multiple_of(tamanho) || !fisico.is_multiple_of(tamanho) {
        return Err(Erro::Desalinhado);
    }
    if !canonico(virtual_) || fisico & !ENDERECO != 0 {
        return Err(Erro::EnderecoInvalido);
    }
    let mut tabela = raiz;
    for nivel in (folha + 1..4).rev() {
        let i = indice(virtual_, nivel);
        let e = m.ler(tabela, i);
        tabela = if e & PRESENTE == 0 {
            let nova = m.nova_tabela().ok_or(Erro::SemMemoria)?;
            m.gravar(tabela, i, nova | PRESENTE | GRAVAVEL | (opcoes & USUARIO));
            nova
        } else if nivel < 3 && e & GRANDE != 0 {
            return Err(Erro::JaMapeado);
        } else {
            e & ENDERECO
        };
    }
    let i = indice(virtual_, folha);
    if m.ler(tabela, i) & PRESENTE != 0 {
        return Err(Erro::JaMapeado);
    }
    m.gravar(tabela, i, fisico | opcoes | PRESENTE);
    Ok(())
}

/// Lugar do item de uma página de 4 KiB: tabela e índice. Com `criar`, faz as tabelas que faltam.
pub fn folha(m: &mut impl Memoria, raiz: u64, virtual_: u64, criar: bool) -> Option<(u64, usize)> {
    let mut tabela = raiz;
    for nivel in (1..4).rev() {
        let i = indice(virtual_, nivel);
        let e = m.ler(tabela, i);
        tabela = if e & PRESENTE != 0 {
            e & ENDERECO
        } else if criar {
            let nova = m.nova_tabela()?;
            m.gravar(tabela, i, nova | PRESENTE | GRAVAVEL | USUARIO);
            nova
        } else {
            return None;
        };
    }
    Some((tabela, indice(virtual_, 0)))
}

/// Desfaz uma página de 4 KiB e devolve o quadro. Quem chama limpa o cache de tradução.
pub fn desmapear(m: &mut impl Memoria, raiz: u64, virtual_: u64) -> Result<u64, Erro> {
    if !virtual_.is_multiple_of(crate::PAGINA) {
        return Err(Erro::Desalinhado);
    }
    if !canonico(virtual_) {
        return Err(Erro::EnderecoInvalido);
    }
    let mut tabela = raiz;
    for nivel in (1..4).rev() {
        let e = m.ler(tabela, indice(virtual_, nivel));
        if e & PRESENTE == 0 || (nivel < 3 && e & GRANDE != 0) {
            return Err(Erro::NaoMapeado);
        }
        tabela = e & ENDERECO;
    }
    let i = indice(virtual_, 0);
    let e = m.ler(tabela, i);
    if e & PRESENTE == 0 {
        return Err(Erro::NaoMapeado);
    }
    m.gravar(tabela, i, 0);
    Ok(e & ENDERECO)
}

/// O que o processador faria com este endereço, juntando as permissões de todos os níveis.
pub fn traduzir(m: &impl Memoria, raiz: u64, virtual_: u64) -> Option<Traducao> {
    if !canonico(virtual_) {
        return None;
    }
    let mut t = Traducao { fisico: 0, gravavel: true, usuario: true, executavel: true };
    let mut tabela = raiz;
    for nivel in (0..4).rev() {
        let e = m.ler(tabela, indice(virtual_, nivel));
        if e & PRESENTE == 0 {
            return None;
        }
        t.gravavel &= e & GRAVAVEL != 0;
        t.usuario &= e & USUARIO != 0;
        t.executavel &= e & NAO_EXECUTAVEL == 0;
        if nivel == 0 || (nivel < 3 && e & GRANDE != 0) {
            let dentro = (1u64 << (12 + 9 * nivel)) - 1;
            t.fisico = (e & ENDERECO & !dentro) | (virtual_ & dentro);
            return Some(t);
        }
        tabela = e & ENDERECO;
    }
    None
}
