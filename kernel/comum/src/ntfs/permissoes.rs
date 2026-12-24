//! Permissões guardadas em um volume NTFS (spec D07).
//!
//! Há dois jeitos de guardar o descritor de um arquivo: um número, que leva à tabela do volume, e
//! o próprio descritor dentro do registro. Lemos os dois; gravamos o segundo, que não obriga a
//! mudar a tabela nem os índices dela.

use super::gravar::{nos_trechos, por, Escrita, SEGURANCA};
use super::*;
use crate::cache::Classe;

/// O arquivo do volume com a tabela dos descritores.
const TABELA: u32 = 9;
/// Maior descritor que o formato binário permite, com folga.
const MAIOR: u64 = 1 << 18;
/// Até este tamanho ele fica no registro, com o resto da descrição.
const PEQUENO: usize = 400;

/// O número do descritor na tabela, se este registro usa a tabela.
pub(super) fn da_tabela(padrao: &[u8]) -> R<Option<u32>> {
    Ok(if padrao.len() >= 0x48 { Some(n32(padrao, 0x34)?).filter(|n| *n != 0) } else { None })
}

impl Ntfs {
    /// O descritor, na forma binária pública. `None` se o arquivo não tem nenhum.
    pub fn seguranca<D: Disco>(&self, c: &mut Cache<D>, numero: u32) -> R<Option<Vec<u8>>> {
        let r = self.ler_registro(c, numero, false)?;
        let mut padrao = self.atributo(c, numero, &r, PADRAO, &[])?.ok_or(Falha::Corrompido)?;
        if let Some(n) = da_tabela(&self.tudo(c, &mut padrao)?)? {
            return self.descritor_numero(c, n).map(Some);
        }
        match self.atributo(c, numero, &r, SEGURANCA, &[])? {
            Some(d) if d.tamanho > MAIOR => Err(Falha::Corrompido),
            Some(mut d) => self.tudo(c, &mut d).map(Some),
            None => Ok(None),
        }
    }

    fn descritor_numero<D: Disco>(&self, c: &mut Cache<D>, numero: u32) -> R<Vec<u8>> {
        let r = self.ler_registro(c, TABELA, false)?;
        let nome = |n: &str| n.encode_utf16().collect::<Vec<u16>>();
        let raiz = self.atributo(c, TABELA, &r, RAIZ_DO_INDICE, &nome("$SII"))?;
        let mut blocos = self.atributo(c, TABELA, &r, INDICE, &nome("$SII"))?;
        let mut b = raiz.and_then(|d| d.dentro).ok_or(Falha::Corrompido)?.split_off(16);
        for _ in 0..MAXIMO_NIVEIS {
            let mut p = n32(&b, 0)? as usize;
            let abaixo = loop {
                let n = n16(&b, p + 8)?;
                let e = parte(&b, p, n)?;
                let sinais = n16(e, 12)?;
                if n < 16 {
                    return Err(Falha::Corrompido);
                }
                let chave = if sinais & 2 != 0 { None } else { Some(n32(e, 16)?) };
                if chave == Some(numero) {
                    // Soma, número, onde está e quantos bytes, contando este começo repetido.
                    let d = parte(e, n16(e, 0)?, 20)?;
                    return self.ler_descritor(c, &r, n64(d, 8)?, n32(d, 16)?.into(), d);
                }
                if chave.is_none_or(|k| k > numero) {
                    break if sinais & 1 != 0 { n64(e, n - 8)? } else { return Err(Falha::Corrompido) };
                }
                p += n;
            };
            b = self.bloco_de_nomes(c, &mut blocos, abaixo)?.split_off(24);
        }
        Err(Falha::Corrompido)
    }

    fn ler_descritor<D: Disco>(&self, c: &mut Cache<D>, r: &Registro, onde: u64, n: u64, comeco: &[u8]) -> R<Vec<u8>> {
        let nome: Vec<u16> = "$SDS".encode_utf16().collect();
        let mut d = self.atributo(c, TABELA, r, CONTEUDO, &nome)?.ok_or(Falha::Corrompido)?;
        if !(20..MAIOR).contains(&n) || onde.checked_add(n).is_none_or(|f| f > d.valido) {
            return Err(Falha::Corrompido);
        }
        let mut b = vec![0; n as usize];
        self.ler(c, &mut d, onde, &mut b)?;
        if b[..20] != *comeco { Err(Falha::Corrompido) } else { Ok(b.split_off(20)) }
    }
}

impl<D: Disco> Escrita<'_, D> {
    /// Troca o descritor inteiro de um arquivo ou pasta.
    pub fn proteger(&mut self, numero: u32, descritor: &[u8]) -> R<()> {
        self.mudar(|e| {
            let mut f = e.ficha(numero)?;
            if f.tem(LISTA)? {
                e.so_conteudo_fora(&f)?;
            }
            // Fora do registro, um descritor ocupa bem menos do que isto.
            let antes = f.b.len();
            e.abrir_espaco(&mut f, 0x60)?;
            if f.b.len() != antes {
                e.espalhar(&f)?;
            }
            e.por_seguranca(&mut f, descritor)?;
            e.mexida(&mut f, false)?;
            e.guardar_ficha(&f)
        })
    }

    pub(super) fn por_seguranca(&mut self, f: &mut super::gravar::Ficha, descritor: &[u8]) -> R<()> {
        let v = f.valor(PADRAO)?;
        if da_tabela(v)?.is_some() {
            por(v, 0x34, &[0; 4]);
        }
        if let Some(mut d) = self.dados(f, SEGURANCA, &[])? {
            self.cortar(&mut d, 0);
        }
        if descritor.len() <= PEQUENO {
            let mut t = f.clone();
            t.guardar_valor(SEGURANCA, &[], descritor)?;
            if self.cabe(&t) {
                *f = t;
                return Ok(());
            }
        }
        self.seguranca_fora(f, descritor)
    }

    /// Guarda o descritor em grupos próprios, fora do registro.
    pub(super) fn seguranca_fora(&mut self, f: &mut super::gravar::Ficha, descritor: &[u8]) -> R<()> {
        let n = descritor.len() as u64;
        let mut d = Dados { tamanho: n, valido: n, ..Dados::vazio() };
        self.crescer(&mut d, n.div_ceil(self.e.n.grupo))?;
        let mut b = descritor.to_vec();
        b.resize(self.reservado(&d) as usize, 0);
        nos_trechos(self.c, &self.e.n, &d.trechos, 0, &b, Classe::Pasta)?;
        f.guardar_dados(SEGURANCA, &[], &d, self.e.n.grupo)
    }
}
