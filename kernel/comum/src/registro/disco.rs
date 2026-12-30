//! O registro em arquivos, em formato nosso (spec K08).
//!
//! `\registro.dat` é uma foto inteira e `\registro.log` tem o que mudou depois dela. Os dois são
//! sequências de grupos numerados, com soma; um grupo vale inteiro ou não vale. A foto nova é
//! escrita ao lado e só troca de nome depois de guardada.

use super::*;
use crate::arquivos::{Arquivos, Disposicao, GRAVAR_DADOS, LER_DADOS, EXCLUIR};
use crate::cache::Disco;
use crate::volume::Falha;

const FOTO: &str = "\\registro.dat";
const FOTO_NOVA: &str = "\\registro.nov";
const DIARIO: &str = "\\registro.log";
/// Para onde vai uma foto que não se lê, em vez de ser perdida.
const ESTRAGADA: &str = "\\registro.rui";

const MARCA: u32 = u32::from_le_bytes(*b"BSRG");
const CABECALHO: usize = 40;
/// Diário a partir do qual vale a pena tirar outra foto.
const DIARIO_GRANDE: u64 = 1 << 20;
/// Mudanças que esperam na memória; passando disso, a próxima gravação é uma foto.
const MAXIMO_ESPERA: usize = 4 << 20;
/// Última mudança de uma foto.
const FIM: u8 = 8;
/// Números de chave aceitos de um arquivo, para nunca acabarem.
const MAIOR_NO: No = 1 << 60;

/// O que falta levar ao disco.
pub enum Trabalho {
    Nada,
    Anexar(Vec<u8>),
    Foto(Retrato),
}

/// O registro em um instante. Escrevê-lo demora, e enquanto isso ele pode mudar.
pub struct Retrato {
    base: Arvore,
    sequencia: u64,
    soma: u64,
}

fn letras(b: &mut Vec<u8>, t: &[u16]) {
    b.extend((t.len() as u16).to_le_bytes());
    b.extend(t.iter().flat_map(|c| c.to_le_bytes()));
}

/// Tamanho e forma binária pública; tamanho zero é o mesmo da chave de cima.
fn descritor(b: &mut Vec<u8>, d: Option<&Descritor>) {
    let d = d.map(Descritor::gravar).unwrap_or_default();
    b.extend((d.len() as u32).to_le_bytes());
    b.extend(d);
}

pub(super) fn gravar(b: &mut Vec<u8>, m: &Mudanca) {
    let (tipo, no) = match m {
        Mudanca::Criar { no, .. } => (1u8, no),
        Mudanca::Por { no, .. } => (2, no),
        Mudanca::Tirar { no, .. } => (3, no),
        Mudanca::Excluir { no } => (4, no),
        Mudanca::Renomear { no, .. } => (5, no),
        Mudanca::Marcar { no, .. } => (9, no),
        Mudanca::Proteger { no, .. } => (7, no),
        Mudanca::Classe { no, .. } => (8, no),
        Mudanca::Atalho { no } => (10, no),
    };
    b.push(tipo);
    b.extend(no.to_le_bytes());
    match m {
        Mudanca::Criar { pai, nome, seguranca, .. } => {
            b.extend(pai.to_le_bytes());
            letras(b, nome);
            descritor(b, seguranca.as_deref());
        }
        Mudanca::Proteger { seguranca, .. } => descritor(b, Some(seguranca)),
        Mudanca::Por { valor, .. } => {
            letras(b, &valor.nome);
            b.extend(valor.tipo.to_le_bytes());
            b.extend((valor.dados.len() as u32).to_le_bytes());
            b.extend(&valor.dados);
        }
        Mudanca::Tirar { nome, .. } | Mudanca::Renomear { nome, .. } => letras(b, nome),
        Mudanca::Classe { classe, .. } => letras(b, classe),
        Mudanca::Excluir { .. } | Mudanca::Atalho { .. } => {}
        Mudanca::Marcar { hora, maiores: m, .. } => {
            b.extend(hora.to_le_bytes());
            [m.nome_de_filho, m.nome_de_valor, m.valor, m.classe].iter().for_each(|n| b.extend(n.to_le_bytes()));
        }
    }
}

struct Leitor<'a>(&'a [u8]);

impl<'a> Leitor<'a> {
    fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn numero<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.bytes(N)?.try_into().ok()
    }
    fn u32(&mut self) -> Option<u32> {
        self.numero().map(u32::from_le_bytes)
    }
    fn u64(&mut self) -> Option<u64> {
        self.numero().map(u64::from_le_bytes)
    }
    fn letras(&mut self) -> Option<Vec<u16>> {
        let n = u16::from_le_bytes(self.numero()?);
        Some(self.bytes(usize::from(n) * 2)?.chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect())
    }
    fn descritor(&mut self) -> Option<Option<Arc<Descritor>>> {
        let n = self.u32()? as usize;
        let b = self.bytes(n)?;
        if n == 0 { Some(None) } else { Descritor::ler(b).map(|d| Some(Arc::new(d))) }
    }
    fn mudanca(&mut self) -> Option<Mudanca> {
        let tipo = self.numero::<1>()?[0];
        let no = self.u64().filter(|n| *n < MAIOR_NO)?;
        Some(match tipo {
            1 => Mudanca::Criar { no, pai: self.u64()?, nome: self.letras()?, volatil: false, seguranca: self.descritor()? },
            2 => {
                let nome = self.letras().filter(|n| n.len() <= MAXIMO_NOME_DE_VALOR)?;
                let tipo = self.u32()?;
                let n = self.u32().filter(|n| *n as usize <= MAXIMO_VALOR)?;
                Mudanca::Por { no, valor: Valor { nome, tipo, dados: self.bytes(n as usize)?.to_vec() } }
            }
            3 => Mudanca::Tirar { no, nome: self.letras()? },
            4 => Mudanca::Excluir { no },
            5 => Mudanca::Renomear { no, nome: self.letras()? },
            // O 6 é de antes de haver classe.
            6 | 9 => {
                let hora = self.u64()?;
                let maiores = Maiores { nome_de_filho: self.u32()?, nome_de_valor: self.u32()?, valor: self.u32()?, classe: if tipo == 9 { self.u32()? } else { 0 } };
                Mudanca::Marcar { no, hora, maiores }
            }
            7 => Mudanca::Proteger { no, seguranca: self.descritor()?? },
            8 => Mudanca::Classe { no, classe: self.letras().filter(|c| c.len() <= MAXIMO_CLASSE)? },
            10 => Mudanca::Atalho { no },
            _ => return None,
        })
    }
}

fn soma(partes: [&[u8]; 2]) -> u64 {
    partes.iter().flat_map(|p| p.iter()).fold(0xcbf2_9ce4_8422_2325, |s, b| (s ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3))
}

/// Põe em `b` um grupo com as mudanças já em bytes e devolve a soma dele. `anterior` é a soma do
/// grupo de antes: sem ela, restos de um diário velho poderiam passar por continuação do novo.
pub(super) fn fechar_registro(b: &mut Vec<u8>, sequencia: u64, hora: u64, anterior: u64, mudancas: &[u8]) -> u64 {
    let mut c = Vec::with_capacity(CABECALHO);
    c.extend(MARCA.to_le_bytes());
    c.extend((mudancas.len() as u32).to_le_bytes());
    c.extend(sequencia.to_le_bytes());
    c.extend(hora.to_le_bytes());
    c.extend(anterior.to_le_bytes());
    let s = soma([&c, mudancas]);
    b.extend(c);
    b.extend(s.to_le_bytes());
    b.extend(mudancas);
    s
}

struct Grupo<'a> {
    sequencia: u64,
    hora: u64,
    anterior: u64,
    soma: u64,
    mudancas: &'a [u8],
    tamanho: usize,
}

/// O grupo no começo de `b`, se estiver inteiro.
fn grupo(b: &[u8]) -> Option<Grupo<'_>> {
    let mut l = Leitor(b);
    let marca = l.u32()?;
    let n = l.u32()? as usize;
    let (sequencia, hora, anterior, s) = (l.u64()?, l.u64()?, l.u64()?, l.u64()?);
    let mudancas = l.bytes(n)?;
    (marca == MARCA && s == soma([&b[..CABECALHO - 8], mudancas])).then_some(Grupo { sequencia, hora, anterior, soma: s, mudancas, tamanho: CABECALHO + n })
}

impl Registro {
    /// Sem disco, as mudanças não precisam ser anotadas.
    pub fn sem_disco() -> Self {
        Registro { anota: false, ..Default::default() }
    }

    /// Diz também se a foto acaba neste grupo.
    fn repetir(&mut self, hora: u64, mudancas: &[u8]) -> Option<bool> {
        let mut l = Leitor(mudancas);
        while !l.0.is_empty() {
            if l.0 == [FIM] {
                return Some(true);
            }
            let m = l.mudanca()?;
            if let Mudanca::Criar { no, .. } = m {
                self.proximo_no = self.proximo_no.max(no + 1);
            }
            self.versao += 1;
            self.base.aplicar(&m, self.versao, hora)?;
        }
        (self.base.bytes <= MAXIMO_TOTAL).then_some(false)
    }

    /// Monta o registro com a foto e o diário. Devolve também quanto do diário vale: o resto é uma
    /// gravação que a falta de energia interrompeu. `None` quer dizer que a foto está estragada.
    pub fn carregar(foto: &[u8], diario: &[u8]) -> Option<(Self, usize)> {
        let mut r = Registro::default();
        let (mut i, mut inteira) = (0, foto.is_empty());
        while i < foto.len() {
            let g = grupo(&foto[i..])?;
            inteira = r.repetir(g.hora, g.mudancas)?;
            (r.sequencia, r.soma) = (g.sequencia, g.anterior);
            i += g.tamanho;
        }
        if !inteira {
            return None;
        }
        let mut vale = 0;
        while let Some(g) = grupo(&diario[vale..]) {
            // O que a foto já tem não se repete: a energia pode ter caído antes de o diário sumir.
            if g.sequencia > r.sequencia {
                if g.sequencia != r.sequencia + 1 || g.anterior != r.soma {
                    break;
                }
                r.repetir(g.hora, g.mudancas)?;
                (r.sequencia, r.soma) = (g.sequencia, g.soma);
            }
            vale += g.tamanho;
        }
        Some((r, vale))
    }

    pub fn retrato(&self) -> Retrato {
        Retrato { base: self.base.clone(), sequencia: self.sequencia, soma: self.soma }
    }

    /// Tira o que falta guardar. Se a gravação falhar, `devolver`.
    pub fn trabalho(&mut self, quer_foto: bool) -> Trabalho {
        let d = core::mem::take(&mut self.diario);
        if self.refazer || quer_foto {
            self.refazer = false;
            Trabalho::Foto(self.retrato())
        } else if d.is_empty() {
            Trabalho::Nada
        } else {
            Trabalho::Anexar(d)
        }
    }

    pub fn devolver(&mut self, t: Trabalho) {
        match t {
            Trabalho::Nada => {}
            Trabalho::Anexar(mut d) => {
                d.append(&mut self.diario);
                self.diario = d;
                self.limitar_espera();
            }
            Trabalho::Foto(_) => self.refazer = true,
        }
    }

    pub(super) fn limitar_espera(&mut self) {
        if self.diario.len() > MAXIMO_ESPERA {
            self.diario = Vec::new();
            self.refazer = true;
        }
    }

    pub fn falta_guardar(&self) -> bool {
        self.refazer || !self.diario.is_empty()
    }
}

impl Retrato {
    /// Entrega, aos pedaços, tudo o que precisa sobreviver ao desligamento.
    pub fn escrever<E>(&self, mut sai: impl FnMut(&[u8]) -> Result<(), E>) -> Result<(), E> {
        let mut grupo = Vec::new();
        let mut b = Vec::new();
        let mut solta = |grupo: &mut Vec<u8>, minimo: usize| {
            if grupo.len() < minimo {
                return Ok(());
            }
            b.clear();
            fechar_registro(&mut b, self.sequencia, 0, self.soma, grupo);
            grupo.clear();
            sai(&b)
        };
        let raiz = &self.base.nos[&RAIZ];
        gravar(&mut grupo, &Mudanca::Proteger { no: RAIZ, seguranca: raiz.seguranca.clone() });
        let mut fila = VecDeque::from([RAIZ]);
        let mut ordem = Vec::new();
        while let Some(no) = fila.pop_front() {
            let c = &self.base.nos[&no];
            if no != RAIZ {
                let mae = &self.base.nos[&c.pai].seguranca;
                let seguranca = (c.seguranca != *mae).then(|| c.seguranca.clone());
                gravar(&mut grupo, &Mudanca::Criar { no, pai: c.pai, nome: c.nome.clone(), volatil: false, seguranca });
                if !c.classe.is_empty() {
                    gravar(&mut grupo, &Mudanca::Classe { no, classe: c.classe.clone() });
                }
                if c.atalho {
                    gravar(&mut grupo, &Mudanca::Atalho { no });
                }
            }
            for v in &c.valores {
                gravar(&mut grupo, &Mudanca::Por { no, valor: v.clone() });
                solta(&mut grupo, 1 << 16)?;
            }
            fila.extend(c.filhos.values().filter(|f| !self.base.nos[f].volatil));
            ordem.push(no);
            solta(&mut grupo, 1 << 16)?;
        }
        // Por último: criar e gravar mudam estes números.
        for no in ordem {
            let c = &self.base.nos[&no];
            gravar(&mut grupo, &Mudanca::Marcar { no, hora: c.hora, maiores: c.maiores });
            solta(&mut grupo, 1 << 16)?;
        }
        // Fecha a foto: sem este grupo, ela não está inteira.
        grupo.push(FIM);
        solta(&mut grupo, 0)
    }

    pub fn bytes(&self) -> Vec<u8> {
        let mut v = Vec::new();
        let _ = self.escrever::<()>(|b| {
            v.extend(b);
            Ok(())
        });
        v
    }
}

/// Os arquivos do registro. Ficam abertos sem compartilhar, então nenhum programa mexe neles.
#[derive(Default)]
pub struct Guarda {
    foto: Option<u32>,
    diario: Option<u32>,
    /// Onde acaba a parte válida do diário.
    fim: u64,
    tamanho_da_foto: u64,
}

impl Guarda {
    /// Lê o que houver no volume. O terceiro valor diz se uma foto estragada foi posta de lado.
    pub fn abrir<D: Disco>(a: &mut Arquivos<D>) -> Result<(Self, Registro, bool), Falha> {
        let mut g = Guarda::default();
        let foto = g.ler_foto(a)?;
        g.diario = abrir(a, DIARIO, Disposicao::AbrirExistente)?;
        let diario = tudo(a, g.diario)?;
        if let Some((r, vale)) = Registro::carregar(&foto, &diario) {
            g.fim = vale as u64;
            if let Some(d) = g.diario.filter(|_| vale < diario.len()) {
                a.definir_tamanho(d, g.fim)?;
            }
            return Ok((g, r, false));
        }
        if let Some(f) = g.foto.take() {
            a.fechar(f)?;
            a.mover(FOTO, ESTRAGADA, true)?;
        }
        Ok((g, Registro { refazer: true, ..Default::default() }, true))
    }

    fn ler_foto<D: Disco>(&mut self, a: &mut Arquivos<D>) -> Result<Vec<u8>, Falha> {
        self.foto = abrir(a, FOTO, Disposicao::AbrirExistente)?;
        let b = tudo(a, self.foto)?;
        self.tamanho_da_foto = b.len() as u64;
        Ok(b)
    }

    /// Se o diário já passou do que vale a pena reler ao ligar.
    pub fn quer_foto(&self) -> bool {
        self.fim > DIARIO_GRANDE.max(self.tamanho_da_foto * 2)
    }

    /// Escreve sem esperar o disco confirmar. Uma foto só volta depois de guardada.
    pub fn salvar<D: Disco>(&mut self, a: &mut Arquivos<D>, t: &Trabalho) -> Result<(), Falha> {
        match t {
            Trabalho::Nada => Ok(()),
            Trabalho::Anexar(b) => {
                let d = self.diario(a)?;
                a.gravar(d, self.fim, b)?;
                self.fim += b.len() as u64;
                Ok(())
            }
            Trabalho::Foto(b) => {
                let n = abrir(a, FOTO_NOVA, Disposicao::CriarSempre)?.ok_or(Falha::NaoExiste)?;
                let mut pos = 0;
                let r = b.escrever(|b| {
                    a.gravar(n, pos, b)?;
                    pos += b.len() as u64;
                    Ok(())
                });
                let r = r.and_then(|_| a.descarregar(n));
                a.fechar(n)?;
                r?;
                if let Some(f) = self.foto.take() {
                    a.fechar(f)?;
                }
                let r = a.mover(FOTO_NOVA, FOTO, true).and_then(|_| a.v.descarregar());
                self.foto = abrir(a, FOTO, Disposicao::AbrirExistente)?;
                r?;
                self.tamanho_da_foto = pos;
                // Só agora o diário antigo deixou de fazer falta.
                self.fim = 0;
                match self.diario {
                    Some(d) => a.definir_tamanho(d, 0),
                    None => Ok(()),
                }
            }
        }
    }

    fn diario<D: Disco>(&mut self, a: &mut Arquivos<D>) -> Result<u32, Falha> {
        if self.diario.is_none() {
            self.diario = abrir(a, DIARIO, Disposicao::AbrirSempre)?;
        }
        self.diario.ok_or(Falha::NaoExiste)
    }
}

fn abrir<D: Disco>(a: &mut Arquivos<D>, nome: &str, d: Disposicao) -> Result<Option<u32>, Falha> {
    match a.abrir(nome, LER_DADOS | GRAVAR_DADOS | EXCLUIR, 0, d, 0) {
        Ok((n, _)) => Ok(Some(n)),
        Err(Falha::NaoExiste) => Ok(None),
        Err(e) => Err(e),
    }
}

fn tudo<D: Disco>(a: &mut Arquivos<D>, n: Option<u32>) -> Result<Vec<u8>, Falha> {
    let Some(n) = n else { return Ok(Vec::new()) };
    let tamanho = a.tamanho(n)?;
    // Muito mais do que o registro pode ocupar não é um arquivo nosso.
    if tamanho > 4 * MAXIMO_TOTAL as u64 {
        return Err(Falha::Grande);
    }
    let mut b = Vec::new();
    b.try_reserve_exact(tamanho as usize).map_err(|_| Falha::SemMemoria)?;
    b.resize(tamanho as usize, 0);
    let mut i = 0;
    while i < b.len() {
        i += a.ler(n, i as u64, &mut b[i..])?;
    }
    Ok(b)
}
