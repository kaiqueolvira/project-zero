//! Regras de abertura de arquivos: acesso, compartilhamento, exclusão e troca de nome (spec K06).
//!
//! As respostas são as do Windows, medidas por `basculante-diferencial ... arquivos`.

use crate::avisos::{self, Acao, Avisos};
use crate::cache::Disco;
use crate::partes::{Dono, Partes};
use crate::regioes::{ESCRITA, EXECUCAO, EXECUCAO_ESCRITA};
use crate::seguranca::{
    Descritor, Ficha, Regra, Sid, DE_ARQUIVO, ESPERAR, LISTA_DE_AUDITORIA, O_MAXIMO, PERMITE, PRIVILEGIO_ATRAVESSAR, PRIVILEGIO_AUDITORIA,
};
use crate::volume::{ACESSADO, CRIADO, GRAVADO, Falha, Item, Volume, ARQUIVO, OCULTO, PASTA, SISTEMA, SO_LEITURA};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

type R<T> = Result<T, Falha>;

// Permissões, com os números públicos do Windows.
pub const LER_DADOS: u32 = 1;
pub const GRAVAR_DADOS: u32 = 2;
pub const ACRESCENTAR: u32 = 4;
const EXECUTAR: u32 = 0x20;
const GRAVAR_EXTRAS: u32 = 0x10;
const EXCLUIR_DE_DENTRO: u32 = 0x40;
const LER_ATRIBUTOS: u32 = 0x80;
pub const GRAVAR_ATRIBUTOS: u32 = 0x100;
/// Sinal, no descritor, de que a lista segue a herança automática.
const AUTOMATICA: u8 = 4;
pub const EXCLUIR: u32 = 0x1_0000;
const GERAL_GRAVAR: u32 = 0x4000_0000;

pub const COMPARTILHA_LER: u32 = 1;
pub const COMPARTILHA_GRAVAR: u32 = 2;
pub const COMPARTILHA_EXCLUIR: u32 = 4;
const COMPARTILHA_TUDO: u32 = 7;

/// Aceita abrir uma pasta.
pub const ACEITA_PASTA: u32 = 0x0200_0000;
pub const EXCLUIR_AO_FECHAR: u32 = 0x0400_0000;
/// Cada leitura e gravação é de setores inteiros.
pub const SEM_CACHE: u32 = 0x2000_0000;
/// Uma gravação só termina depois de guardada no disco.
pub const GRAVACAO_DIRETA: u32 = 0x8000_0000;
const SETOR: u64 = 512;

/// Posição que quer dizer "no fim do arquivo".
pub const NO_FIM: u64 = u64::MAX;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Disposicao {
    CriarNovo = 1,
    CriarSempre,
    AbrirExistente,
    AbrirSempre,
    Esvaziar,
}

impl Disposicao {
    pub fn de(n: u32) -> Option<Self> {
        use Disposicao::*;
        [CriarNovo, CriarSempre, AbrirExistente, AbrirSempre, Esvaziar].into_iter().find(|d| *d as u32 == n)
    }
}

/// Troca as permissões gerais pelas que elas representam em arquivos.
pub fn detalhar(acesso: u32) -> u32 {
    let gerais = [(31, 0x12_0089), (30, 0x12_0116), (29, 0x12_00a0), (28, 0x1f_01ff)];
    // Toda abertura também pode esperar e ler atributos.
    gerais.iter().fold(acesso & 0x0fff_ffff | 0x10_0080, |a, (bit, v)| if acesso & 1 << bit != 0 { a | v } else { a })
}

struct Aberto {
    no: u32,
    acesso: u32,
    compartilha: u32,
    excluir_ao_fechar: bool,
    mudou: bool,
    /// Gravou algo que ainda não foi avisado.
    gravou: bool,
    pos: u64,
    sem_cache: bool,
    direta: bool,
    /// Gravar por aqui não muda mais as datas de acesso e de gravação.
    datas_fixas: [bool; 3],
}

pub struct Arquivos<D> {
    pub v: Volume<D>,
    abertos: BTreeMap<u32, Aberto>,
    proximo: u32,
    /// Arquivos com conteúdo mapeado na memória, como dados e como programa.
    mapeados: BTreeSet<(u32, bool)>,
    /// Dos mapeados, os que ainda podem ser gravados pela memória. Quem usa acerta antes de abrir.
    pub pela_memoria: BTreeSet<u32>,
    /// Diferencia este volume dos outros; quem monta escolhe.
    pub marca: u32,
    partes: Partes,
    avisos: Avisos,
    /// O tamanho de cada arquivo aberto que os avisos já contaram.
    contado: BTreeMap<u32, u64>,
    /// Arquivos que mudaram de nome e que ninguém ainda abriu pelo nome novo.
    nome_novo: BTreeSet<u32>,
    /// Lugar na pasta dos arquivos fechados em que alguém já tentou travar algo.
    ja_travados: BTreeSet<u64>,
    /// Processo por quem se trava, lê e grava. Quem usa muda antes de cada pedido.
    pub quem: u32,
    /// Quem pede. Sem ninguém é o próprio kernel, que pode tudo.
    pub ficha: Option<Ficha>,
    /// As permissões que quem pede quer no que for criado.
    pub dado: Option<Descritor>,
}

/// Acesso ao arquivo que a proteção de uma seção pede.
fn precisa(protecao: u32) -> u32 {
    LER_DADOS
        | if protecao & (ESCRITA | EXECUCAO_ESCRITA) != 0 { GRAVAR_DADOS } else { 0 }
        | if protecao >= EXECUCAO { EXECUTAR } else { 0 }
}

/// Lê um descritor e se a lista dele segue a herança automática.
fn ler_descritor(b: &[u8]) -> R<(Descritor, bool)> {
    let d = Descritor::ler(b).ok_or(Falha::AcessoNegado)?;
    Ok((d, b[3] & AUTOMATICA != 0))
}
fn gravar_descritor(d: &Descritor, automatica: bool) -> Vec<u8> {
    let mut b = d.gravar();
    b[3] |= if automatica { AUTOMATICA } else { 0 };
    b
}

/// O que o kernel guarda para si, como o registro, só o sistema e os administradores alcançam.
fn so_do_sistema() -> Descritor {
    let quem = [Sid::novo(5, &[18]), Sid::novo(5, &[32, 544])];
    let regras = quem.iter().map(|q| Regra { tipo: PERMITE, sinais: 0, acesso: DE_ARQUIVO.tudo, quem: q.clone() });
    Descritor { dono: Some(quem[1].clone()), grupo: Some(quem[0].clone()), permissoes: Some(regras.collect()), sistema: None }
}

/// A pasta em que está o que o caminho diz.
fn pasta_de(caminho: &str) -> &str {
    caminho.trim_end_matches(['\\', '/']).rsplit_once(['\\', '/']).map_or("", |c| c.0)
}

impl<D: Disco> Arquivos<D> {
    pub fn novo(v: Volume<D>) -> Self {
        Arquivos { v, abertos: BTreeMap::new(), proximo: 0, partes: Partes::default(), avisos: Avisos::default(), contado: BTreeMap::new(), nome_novo: BTreeSet::new(), ja_travados: BTreeSet::new(), quem: 0, ficha: None, dado: None, mapeados: BTreeSet::new(), pela_memoria: BTreeSet::new(), marca: 0 }
    }

    /// Prepara um arquivo aberto para uma seção: confere o acesso e, se o tamanho pedido passa do
    /// arquivo, aumenta-o. Zero quer dizer o arquivo inteiro. Devolve o arquivo e o tamanho.
    pub fn para_mapear(&mut self, a: u32, protecao: u32, tamanho: u64) -> R<(u32, u64)> {
        let x = self.aberto(a)?;
        let grava = protecao & (ESCRITA | EXECUCAO_ESCRITA) != 0;
        let no = x.no;
        if precisa(protecao) & !x.acesso != 0 || self.v.item(no).pasta() {
            return Err(Falha::AcessoNegado);
        }
        let atual = self.v.item(no).tamanho;
        if tamanho == 0 && atual == 0 {
            return Err(Falha::Vazio);
        }
        if tamanho > atual {
            if !grava {
                return Err(Falha::SemMemoria);
            }
            // Um tamanho impossível tem aqui outro erro (medido).
            self.definir_tamanho(a, tamanho).map_err(|e| if e == Falha::Grande { Falha::SemMemoria } else { e })?;
        }
        Ok((no, if tamanho == 0 { atual } else { tamanho }))
    }

    /// Confere o acesso para uma seção de programa. Devolve o arquivo, o tamanho dele e se alguém o
    /// tem aberto para gravar.
    pub fn para_imagem(&self, a: u32, protecao: u32) -> R<(u32, u64, bool)> {
        let x = self.aberto(a)?;
        let item = self.v.item(x.no);
        if precisa(protecao) & !x.acesso != 0 || item.pasta() {
            return Err(Falha::AcessoNegado);
        }
        let grava = |b: &Aberto| b.no == x.no && b.acesso & (GRAVAR_DADOS | ACRESCENTAR) != 0;
        Ok((x.no, item.tamanho, self.abertos.values().any(grava)))
    }

    /// Mantém o arquivo no volume, mesmo sem ninguém com ele aberto, até `largar`.
    pub fn segurar(&mut self, no: u32, programa: bool) {
        assert!(self.mapeados.insert((no, programa)), "um uso de cada tipo por arquivo");
        self.v.segurar(no, programa);
    }

    pub fn largar(&mut self, no: u32, programa: bool) -> R<()> {
        self.mapeados.remove(&(no, programa));
        if !programa {
            self.pela_memoria.remove(&no);
        }
        self.v.desligar_da_memoria(no, programa);
        self.soltar(no)
    }

    fn na_memoria(&self, no: u32) -> bool {
        [false, true].iter().any(|p| self.mapeados.contains(&(no, *p)))
    }

    /// Se algum arquivo está mapeado.
    pub fn tem_mapeados(&self) -> bool {
        !self.mapeados.is_empty()
    }

    pub fn no(&self, a: u32) -> R<u32> {
        Ok(self.aberto(a)?.no)
    }

    /// Quantos estão abertos.
    pub fn abertos(&self) -> usize {
        self.abertos.len()
    }

    /// Cada lado precisa aceitar o que o outro pretende fazer.
    fn combina(&self, no: u32, acesso: u32, compartilha: u32) -> R<()> {
        let quer = |a: u32| {
            let mut c = 0;
            for (bits, aceita) in [
                (LER_DADOS | EXECUTAR, COMPARTILHA_LER),
                (GRAVAR_DADOS | ACRESCENTAR, COMPARTILHA_GRAVAR),
                (EXCLUIR, COMPARTILHA_EXCLUIR),
            ] {
                if a & bits != 0 {
                    c |= aceita;
                }
            }
            c
        };
        let eu = quer(acesso);
        // Medido: quem pode gravar pela memória conta como quem grava, mesmo sem handle do arquivo.
        if eu != 0 && compartilha & COMPARTILHA_GRAVAR == 0 && self.pela_memoria.contains(&no) {
            return Err(Falha::EmUso);
        }
        // Um programa na memória conta como alguém que lê e não deixa gravar (medido). Só acrescentar
        // ao fim passa.
        if self.mapeados.contains(&(no, true)) && (acesso & GRAVAR_DADOS != 0 || eu != 0 && compartilha & COMPARTILHA_LER == 0) {
            return Err(Falha::EmUso);
        }
        // Quem só mexe em atributos não disputa com ninguém.
        let outros = || self.abertos.values().filter(|a| a.no == no && quer(a.acesso) != 0);
        if eu != 0 && outros().any(|a| eu & !a.compartilha != 0 || quer(a.acesso) & !compartilha != 0) {
            return Err(Falha::EmUso);
        }
        Ok(())
    }

    fn registrar(&mut self, no: u32, acesso: u32, compartilha: u32, opcoes: u32) -> u32 {
        self.proximo += 1;
        self.abertos.insert(self.proximo, Aberto {
            no, acesso, compartilha, mudou: false, gravou: false, pos: 0,
            excluir_ao_fechar: opcoes & EXCLUIR_AO_FECHAR != 0,
            sem_cache: opcoes & SEM_CACHE != 0,
            direta: opcoes & GRAVACAO_DIRETA != 0,
            datas_fixas: [false; 3],
        });
        self.proximo
    }

    // --- permissões ---

    fn descritor(&mut self, no: u32) -> R<Option<(Descritor, bool)>> {
        self.v.seguranca(no)?.map(|b| ler_descritor(&b)).transpose()
    }

    /// O que `f` pode, do que pediu, segundo as permissões do próprio item.
    fn direitos(&mut self, f: &Ficha, no: u32, pedido: u32) -> R<u32> {
        match self.descritor(no)? {
            Some((d, _)) => f.abrir(&d, pedido, &DE_ARQUIVO).map_err(|_| Falha::AcessoNegado),
            None => Ok(pedido & !O_MAXIMO | if pedido & O_MAXIMO != 0 { DE_ARQUIVO.tudo } else { 0 }),
        }
    }

    fn na_pasta_de<T>(&mut self, caminho: &str, f: impl FnOnce(&mut Self, u32) -> R<T>) -> R<T> {
        let no = self.v.abrir(pasta_de(caminho)).map_err(|e| if e == Falha::NaoExiste { Falha::CaminhoInexistente } else { e })?;
        let r = f(self, no);
        self.v.fechar(no)?;
        r
    }

    /// Quem não tem o privilégio de atravessar precisa poder passar por cada pasta do caminho.
    fn atravessar(&mut self, f: &Ficha, caminho: &str) -> R<()> {
        if f.tem(PRIVILEGIO_ATRAVESSAR) || !self.v.tem_permissoes() {
            return Ok(());
        }
        let mut c = caminho;
        while !c.trim_matches(['\\', '/']).is_empty() {
            self.na_pasta_de(c, |x, no| x.direitos(f, no, EXECUTAR))?;
            c = pasta_de(c);
        }
        Ok(())
    }

    /// Confere o pedido e devolve os direitos da abertura. Quem pode listar a pasta de cima pode
    /// ler os atributos do que há nela; quem pode excluir o que há nela, pode excluir isto.
    fn permitir(&mut self, no: u32, caminho: &str, pedido: u32) -> R<u32> {
        let Some(f) = self.ficha.clone().filter(|_| self.v.tem_permissoes()) else {
            return Ok(pedido & !O_MAXIMO | if pedido & O_MAXIMO != 0 { DE_ARQUIVO.tudo } else { 0 });
        };
        self.atravessar(&f, caminho)?;
        let maximo = pedido & O_MAXIMO != 0;
        if let (Ok(dado), false) = (self.direitos(&f, no, pedido), maximo) {
            return Ok(dado);
        }
        let mut da_pasta = 0;
        if !caminho.trim_matches(['\\', '/']).is_empty() {
            for (direito, na_pasta) in [(LER_ATRIBUTOS, LER_DADOS), (EXCLUIR, EXCLUIR_DE_DENTRO)] {
                let quer = maximo || pedido & direito != 0;
                if quer && self.na_pasta_de(caminho, |x, p| x.direitos(&f, p, na_pasta)).is_ok() {
                    da_pasta |= direito;
                }
            }
        }
        match pedido & !da_pasta {
            0 => Ok(da_pasta),
            falta => match self.direitos(&f, no, falta) {
                Ok(dado) => Ok(dado | da_pasta),
                Err(_) if falta == O_MAXIMO && da_pasta != 0 => Ok(da_pasta),
                Err(e) => Err(e),
            },
        }
    }

    /// Confere se quem pede pode criar ali e diz com que permissões.
    fn nascer(&mut self, caminho: &str, pasta: bool) -> R<Option<Vec<u8>>> {
        if !self.v.tem_permissoes() {
            return Ok(None);
        }
        let Some(f) = self.ficha.clone() else { return Ok(Some(so_do_sistema().gravar())) };
        self.atravessar(&f, caminho)?;
        self.na_pasta_de(caminho, |x, mae| {
            x.direitos(&f, mae, if pasta { ACRESCENTAR } else { GRAVAR_DADOS })?;
            let (d, automatica) = x.descritor(mae)?.unwrap_or_default();
            let (d, automatica) = f.novo_arquivo(&d, automatica, x.dado.as_ref(), pasta).map_err(|_| Falha::AcessoNegado)?;
            Ok(Some(gravar_descritor(&d, automatica)))
        })
    }

    /// O descritor de um arquivo aberto; onde não há permissões, um que libera tudo. Se quem pede
    /// pode ler é conferido no handle, por quem chama.
    pub fn seguranca(&mut self, a: u32) -> R<Descritor> {
        let no = self.aberto(a)?.no;
        Ok(self.descritor(no)?.unwrap_or_default().0)
    }

    /// Troca partes do descritor. Os direitos do handle também já foram conferidos.
    pub fn proteger(&mut self, a: u32, novo: &Descritor, automatica: bool, quais: u32) -> R<()> {
        let no = self.aberto(a)?.no;
        let (atual, era) = self.descritor(no)?.unwrap_or_default();
        let f = self.ficha.clone().unwrap_or_else(Ficha::sistema);
        let d = f.trocar_partes(&atual, novo, quais, &DE_ARQUIVO).map_err(|_| Falha::AcessoNegado)?;
        let automatica = if quais & crate::seguranca::PERMISSOES != 0 { automatica } else { era };
        self.v.proteger(no, &gravar_descritor(&d, automatica))
    }

    // --- abrir ---

    /// Devolve o número da abertura e se o arquivo já existia.
    pub fn abrir(&mut self, caminho: &str, acesso: u32, compartilha: u32, d: Disposicao, opcoes: u32) -> R<(u32, bool)> {
        use Disposicao::*;
        // Quem só acrescenta não tem como gravar setores inteiros.
        let torto = opcoes & SEM_CACHE != 0 && acesso & ACRESCENTAR != 0;
        if torto || d == Esvaziar && acesso & GERAL_GRAVAR == 0 {
            return Err(Falha::Parametro);
        }
        self.abrir_exato(caminho, detalhar(acesso), compartilha, d, opcoes)
    }

    /// O mesmo, só com os direitos pedidos, sem os que toda abertura ganha.
    fn abrir_exato(&mut self, caminho: &str, acesso: u32, compartilha: u32, d: Disposicao, opcoes: u32) -> R<(u32, bool)> {
        use Disposicao::*;
        if compartilha & !COMPARTILHA_TUDO != 0 {
            return Err(Falha::Parametro);
        }
        let ao_fechar = opcoes & EXCLUIR_AO_FECHAR != 0;
        let acesso = acesso | if ao_fechar { EXCLUIR } else { 0 };
        let atributos = (opcoes as u16) & (SO_LEITURA | OCULTO | SISTEMA | ARQUIVO);
        let no = match self.v.abrir(caminho) {
            Ok(no) => no,
            Err(Falha::NaoExiste) if matches!(d, CriarNovo | CriarSempre | AbrirSempre) => {
                if caminho.ends_with(['\\', '/']) {
                    return Err(Falha::NomeInvalido);
                }
                if ao_fechar && atributos & SO_LEITURA != 0 {
                    return Err(Falha::AcessoNegado);
                }
                if acesso & LISTA_DE_AUDITORIA != 0 && self.ficha.as_ref().is_some_and(|f| !f.tem(PRIVILEGIO_AUDITORIA)) {
                    return Err(Falha::AcessoNegado);
                }
                let descritor = self.nascer(caminho, false)?;
                let no = self.v.criar_com(caminho, atributos | ARQUIVO, descritor.as_deref())?;
                self.contado.insert(no, 0);
                self.avisar(no, avisos::NOME, Acao::Entrou);
                // Quem cria ganha o que pediu, digam o que disserem as permissões novas.
                let acesso = acesso & !O_MAXIMO | if acesso & O_MAXIMO != 0 { DE_ARQUIVO.tudo } else { 0 };
                return Ok((self.registrar(no, acesso, compartilha, opcoes), false));
            }
            Err(e) => return Err(self.passou(caminho, e)),
        };
        if self.ja_travados.remove(&self.v.item(no).chave()) {
            self.partes.usar(no);
        }
        let tinha = self.v.item(no).tamanho;
        self.contado.entry(no).or_insert(tinha);
        let condenado = self.v.condenado(no);
        let r = self.conferir(no, caminho, acesso, compartilha, d, opcoes, atributos);
        // Medido: a abertura barrada por outra e a que só queria um arquivo novo não contam.
        if d != CriarNovo && !condenado && r != Err(Falha::EmUso) {
            self.nome_novo.remove(&no);
        }
        match r {
            Ok(acesso) => Ok((self.registrar(no, acesso, compartilha, opcoes), true)),
            // Aqui o Windows já tinha aberto a pasta, então a exclusão pedida acontece.
            Err(Falha::Parametro) => {
                let a = self.registrar(no, acesso, compartilha, opcoes);
                self.fechar(a)?;
                Err(Falha::Parametro)
            }
            Err(e) => {
                // Medido: já conta o tamanho novo a abertura que gravaria, refaria ou excluiria o arquivo,
                // barrada por outra ou pelos atributos; não a que nem poderia gravar nele.
                let item = self.v.item(no);
                let grava = acesso & (GRAVAR_DADOS | ACRESCENTAR) != 0;
                let conta = match e {
                    Falha::EmUso => grava || ao_fechar || matches!(d, CriarSempre | Esvaziar),
                    Falha::AcessoNegado => (ao_fechar || d == CriarSempre) && !(grava && item.atributos & SO_LEITURA != 0),
                    _ => false,
                };
                if conta && !item.pasta() && !self.v.condenado(no) {
                    self.avisar_tamanho(no);
                }
                if !self.usado(no) {
                    self.esquecer(no);
                }
                self.v.fechar(no)?;
                Err(e)
            }
        }
    }

    /// Tentar passar por um arquivo como se fosse pasta já é usar o nome dele.
    fn passou(&mut self, caminho: &str, e: Falha) -> Falha {
        const BARRA: u16 = b'\\' as u16;
        if e == Falha::CaminhoInexistente && !self.nome_novo.is_empty() {
            let c: Vec<u16> = caminho.encode_utf16().collect();
            let v = &self.v;
            self.nome_novo.retain(|no| {
                let n = v.caminho(*no);
                c.get(n.len()) != Some(&BARRA) || !v.mesmo_nome(&c[..n.len()], n)
            });
        }
        e
    }

    /// Nenhum programa tem mais o arquivo aberto, mesmo que a memória ainda o use. Que ele já teve
    /// travas continua sabido, como no Windows.
    fn esquecer(&mut self, no: u32) {
        self.contado.remove(&no);
        self.nome_novo.remove(&no);
        let chave = self.v.item(no).chave();
        if self.partes.usado(no) && !self.v.apagado(no) && !self.v.condenado(no) && chave != 0 {
            // Um limite, para a lista não crescer sem fim.
            if self.ja_travados.len() >= 4096 {
                self.ja_travados.pop_first();
            }
            self.ja_travados.insert(chave);
        }
        self.partes.esquecer(no);
    }

    fn usado(&self, no: u32) -> bool {
        self.abertos.values().any(|o| o.no == no)
    }

    /// Confere e prepara a abertura de algo que já existe.
    #[allow(clippy::too_many_arguments)]
    fn conferir(
        &mut self, no: u32, caminho: &str, acesso: u32, compartilha: u32, d: Disposicao, opcoes: u32, atributos: u16,
    ) -> R<u32> {
        use Disposicao::*;
        if self.v.condenado(no) {
            return Err(Falha::AcessoNegado);
        }
        let antes = self.v.item(no).atributos;
        if antes & PASTA != 0 && opcoes & ACEITA_PASTA == 0 {
            return Err(Falha::AcessoNegado);
        }
        if d == CriarNovo || d == CriarSempre && antes & PASTA != 0 {
            return Err(Falha::ArquivoExiste);
        }
        let refaz = matches!(d, CriarSempre | Esvaziar);
        // Medido: refazer pede mais do que gravar o conteúdo, mas a abertura não ganha isso.
        if d == CriarSempre {
            self.permitir(no, caminho, GRAVAR_DADOS | GRAVAR_EXTRAS | GRAVAR_ATRIBUTOS)?;
        }
        let maximo = acesso & O_MAXIMO != 0;
        let mut acesso = self.permitir(no, caminho, acesso)?;
        if maximo && antes & SO_LEITURA != 0 {
            acesso &= !(GRAVAR_DADOS | ACRESCENTAR);
        }
        if antes & PASTA != 0 {
            if antes & SO_LEITURA != 0 && opcoes & EXCLUIR_AO_FECHAR != 0 {
                return Err(Falha::AcessoNegado);
            }
            self.combina(no, acesso, compartilha)?;
            return if d == Esvaziar { Err(Falha::Parametro) } else { Ok(acesso) };
        }
        let grava = acesso & (GRAVAR_DADOS | ACRESCENTAR) != 0;
        if opcoes & EXCLUIR_AO_FECHAR != 0 && self.mapeados.contains(&(no, true)) {
            return Err(Falha::EmUso);
        }
        if antes & SO_LEITURA != 0 && (grava || refaz || opcoes & EXCLUIR_AO_FECHAR != 0) {
            return Err(Falha::AcessoNegado);
        }
        if self.v.so_leitura() && (grava || refaz || acesso & EXCLUIR != 0) {
            return Err(Falha::SoLeitura);
        }
        // Criar por cima não pode fazer um arquivo deixar de ser oculto ou do sistema sem querer.
        if d == CriarSempre && antes & (OCULTO | SISTEMA) & !atributos != 0 {
            return Err(Falha::AcessoNegado);
        }
        // Refazer conta como gravar para os outros que o têm aberto.
        self.combina(no, acesso | if refaz { GRAVAR_DADOS } else { 0 }, compartilha)?;
        if refaz {
            if self.na_memoria(no) {
                return Err(Falha::Mapeado);
            }
            let tinha = self.v.item(no).tamanho;
            // Cortar um arquivo já vazio não muda nem a data dele.
            if d == CriarSempre || tinha != 0 {
                self.v.definir_tamanho(no, 0)?;
            }
            let mantem = if d == CriarSempre { atributos } else { antes };
            self.v.mudar_atributos(no, mantem | ARQUIVO)?;
            // Medido: esvaziar o que já está vazio não mexe nas datas; criar por cima, sempre.
            if d == CriarSempre || tinha > 0 {
                self.v.gravado_agora(no);
            }
            // Medido: criar por cima avisa sempre; esvaziar o que já está vazio, só o bit que volta.
            let atributos = if d == CriarSempre || self.v.item(no).atributos != antes { avisos::ATRIBUTOS } else { 0 };
            let gravou = if d == CriarSempre || tinha > 0 { avisos::GRAVACAO | avisos::ACESSO } else { 0 };
            let mudou = self.tamanho_novo(no) | gravou | atributos;
            self.avisar(no, mudou, Acao::Mudou);
        }
        Ok(acesso)
    }

    fn aberto(&self, a: u32) -> R<&Aberto> {
        self.abertos.get(&a).ok_or(Falha::NaoExiste)
    }

    fn com(&self, a: u32, acesso: u32) -> R<u32> {
        let x = self.aberto(a)?;
        if x.acesso & acesso == 0 { Err(Falha::AcessoNegado) } else { Ok(x.no) }
    }

    pub fn fechar(&mut self, a: u32) -> R<()> {
        // Do que vai sumir agora só se avisa que saiu.
        let (no, sai) = (self.aberto(a)?.no, self.aberto(a)?.excluir_ao_fechar);
        let some = self.v.condenado(no) || sai && self.v.pode_apagar(no).is_ok();
        if !some || self.abertos.values().filter(|o| o.no == no).count() > 1 {
            self.avisar_guardado(a)?;
        }
        let x = self.abertos.remove(&a).ok_or(Falha::NaoExiste)?;
        self.avisos.esquecer(a);
        self.partes.soltar_todas(|d| d.aberto == a);
        if x.excluir_ao_fechar && self.v.pode_apagar(x.no).is_ok() {
            self.marcar(x.no, true);
        }
        if !self.usado(x.no) {
            self.esquecer(x.no);
        }
        self.soltar(x.no)
    }

    /// Um uso a menos. O último, contando o da memória, leva embora o que estava marcado para sair.
    fn soltar(&mut self, no: u32) -> R<()> {
        if self.v.aberturas(no) == 1 && self.v.condenado(no) {
            // Uma pasta pode ter ganhado algo depois de ser marcada.
            if let Err(e) = self.apagar(no) {
                self.v.fechar(no)?;
                return if e == Falha::Disco { Err(e) } else { Ok(()) };
            }
        }
        self.v.fechar(no)
    }

    /// Marca ou desmarca para sair. Quem acompanha uma pasta marcada já recebe o fim.
    fn marcar(&mut self, no: u32, sim: bool) {
        self.v.condenar(no, sim);
        if sim {
            self.avisos.removida(no);
        }
    }

    /// Tira o nome e avisa.
    fn apagar(&mut self, no: u32) -> R<()> {
        if self.v.apagado(no) {
            return Ok(());
        }
        self.v.apagar(no)?;
        self.avisar(no, self.do_nome(no), Acao::Saiu);
        self.avisos.removida(no);
        Ok(())
    }

    fn do_nome(&self, no: u32) -> u32 {
        if self.v.item(no).pasta() { avisos::NOME_DE_PASTA } else { avisos::NOME }
    }

    /// `o_que` diz por que filtros o aviso passa.
    fn avisar(&mut self, no: u32, o_que: u32, acao: Acao) {
        let v = &self.v;
        // O que já não tem nome ainda pode mudar, mas ninguém fica sabendo.
        if acao == Acao::Mudou && v.apagado(no) {
            return;
        }
        self.avisos.avisar(|n| v.caminho(n), o_que, acao, v.caminho(no));
    }

    /// `TAMANHO` se ele não é o que os avisos já contaram, e passa a ser.
    fn tamanho_novo(&mut self, no: u32) -> u32 {
        let n = self.v.item(no).tamanho;
        if self.contado.insert(no, n) == Some(n) { 0 } else { avisos::TAMANHO }
    }

    fn avisar_tamanho(&mut self, no: u32) {
        let t = self.tamanho_novo(no);
        self.avisar(no, t, Acao::Mudou);
    }

    /// Ao fechar ou descarregar: o tamanho, seja quem for que o mudou, e o que esta abertura gravou.
    fn avisar_guardado(&mut self, a: u32) -> R<()> {
        let no = self.no(a)?;
        let antes = self.v.item(no).atributos;
        self.marcar_mudanca(a)?;
        let atributos = if self.v.item(no).atributos != antes { avisos::ATRIBUTOS } else { 0 };
        let que = self.tamanho_novo(no) | self.gravado(a) | atributos;
        self.avisar(no, que, Acao::Mudou);
        Ok(())
    }

    /// O que esta abertura gravou e ninguém avisou.
    fn gravado(&mut self, a: u32) -> u32 {
        let gravou = self.abertos.get_mut(&a).is_some_and(|x| core::mem::take(&mut x.gravou));
        if gravou { avisos::GRAVACAO | avisos::ACESSO } else { 0 }
    }

    /// Passa a acompanhar uma pasta. Depois do primeiro pedido da abertura, os outros só esperam.
    pub fn vigiar(&mut self, a: u32, cabe: usize, filtro: u32, arvore: bool) -> R<()> {
        let no = self.com(a, LER_DADOS)?;
        if !self.v.item(no).pasta() || !avisos::filtro_certo(filtro) {
            return Err(Falha::Parametro);
        }
        if self.v.apagado(no) {
            return Err(Falha::AcessoNegado);
        }
        self.avisos.vigiar(a, no, filtro, arvore, cabe);
        Ok(())
    }

    /// O que mudou desde a última vez, ou nada ainda. Vazio quer dizer que não coube.
    pub fn colher_avisos(&mut self, a: u32, cabe: usize) -> R<Option<Vec<u8>>> {
        self.avisos.colher(a, cabe).map_err(|_| Falha::AcessoNegado)
    }

    /// Quantos bytes `colher_avisos` daria agora, para quem precisa preparar o lugar antes.
    pub fn avisos_prontos(&self, a: u32, cabe: usize) -> usize {
        self.avisos.prontos(a, cabe)
    }

    /// Se alguma pasta é acompanhada.
    pub fn ha_vigias(&self) -> bool {
        !self.avisos.vazio()
    }

    /// Tamanho do conteúdo; o de uma pasta é zero.
    pub fn tamanho(&self, a: u32) -> R<u64> {
        let i = self.item(a)?;
        Ok(if i.pasta() { 0 } else { i.tamanho })
    }

    pub fn item(&self, a: u32) -> R<&Item> {
        Ok(self.v.item(self.aberto(a)?.no))
    }

    /// Criação, último acesso e última gravação, em 100 ns desde 1601.
    pub fn datas(&self, a: u32) -> R<[u64; 3]> {
        Ok(self.item(a)?.datas)
    }

    /// Troca as datas. Zero deixa como está, e tudo ligado também, mas dali em diante esta abertura
    /// não muda mais aquela data ao gravar. Dizer uma data tem o mesmo efeito depois.
    pub fn mudar_datas(&mut self, a: u32, novas: [u64; 3]) -> R<()> {
        let no = self.com(a, GRAVAR_ATRIBUTOS)?;
        if novas.iter().any(|t| *t != u64::MAX && *t > i64::MAX as u64) {
            return Err(Falha::Parametro);
        }
        let ditas = novas.map(|t| (t != 0 && t != u64::MAX).then_some(t));
        if ditas != [None; 3] {
            self.v.mudar_datas(no, ditas)?;
            // Dizer a mesma data de novo também é avisado.
            let que = [(CRIADO, avisos::CRIACAO), (ACESSADO, avisos::ACESSO), (GRAVADO, avisos::GRAVACAO)];
            let ditas = que.iter().filter(|(q, _)| ditas[*q].is_some()).fold(0, |m, q| m | q.1);
            let adiado = self.tamanho_novo(no) | self.gravado(a);
            self.avisar(no, adiado | ditas, Acao::Mudou);
        }
        let x = self.abertos.get_mut(&a).expect("conferida");
        novas.iter().zip(&mut x.datas_fixas).for_each(|(t, f)| *f |= *t != 0);
        Ok(())
    }

    /// Faz `f`, que pode mudar datas, e devolve as que esta abertura não deve mudar.
    fn sem_mudar_fixas(&mut self, a: u32, no: u32, f: impl FnOnce(&mut Self) -> R<()>) -> R<()> {
        let (fixas, antes) = (self.aberto(a)?.datas_fixas, self.v.item(no).datas);
        f(self)?;
        if fixas == [false; 3] || self.v.item(no).datas == antes {
            return Ok(());
        }
        let volta = |q: usize| (fixas[q] && antes[q] != 0).then_some(antes[q]);
        self.v.mudar_datas(no, [None, volta(ACESSADO), volta(GRAVADO)])
    }

    /// O que esta abertura pode fazer.
    pub fn acesso(&self, a: u32) -> R<u32> {
        Ok(self.aberto(a)?.acesso)
    }

    /// Onde a próxima leitura ou gravação sem posição própria acontece.
    pub fn posicao(&self, a: u32) -> R<u64> {
        Ok(self.aberto(a)?.pos)
    }

    pub fn mudar_posicao(&mut self, a: u32, pos: u64) -> R<()> {
        self.abertos.get_mut(&a).ok_or(Falha::NaoExiste)?.pos = pos;
        Ok(())
    }

    /// Diz se há espaço para o arquivo chegar a `total` bytes, sem mudar nada.
    pub fn caber(&mut self, a: u32, total: u64) -> R<()> {
        let no = self.aberto(a)?.no;
        self.v.caber(no, total)
    }

    pub fn ler(&mut self, a: u32, pos: u64, b: &mut [u8]) -> R<usize> {
        let no = self.com(a, LER_DADOS)?;
        self.alinhado(a, pos, b.len() as u64)?;
        if self.v.item(no).pasta() {
            return Err(Falha::SoArquivo);
        }
        if b.is_empty() {
            return Ok(0);
        }
        self.livre(a, no, pos, b.len() as u64, false)?;
        match self.v.ler(no, pos, b)? {
            0 => Err(Falha::Fim),
            n => Ok(n),
        }
    }

    /// Sem cache, o começo e o tamanho são de setores inteiros.
    pub fn alinhado(&self, a: u32, pos: u64, n: u64) -> R<()> {
        let torto = !pos.is_multiple_of(SETOR) || !n.is_multiple_of(SETOR);
        if self.aberto(a)?.sem_cache && torto { Err(Falha::Parametro) } else { Ok(()) }
    }

    /// Fim de uma gravação inteira: se ela é direta, espera o disco guardar.
    pub fn gravou(&mut self, a: u32) -> R<()> {
        let x = self.aberto(a)?;
        if x.direta || x.sem_cache { self.v.descarregar() } else { Ok(()) }
    }

    fn livre(&self, a: u32, no: u32, pos: u64, n: u64, gravar: bool) -> R<()> {
        let dono = Dono { aberto: a, processo: self.quem };
        // Zero bytes nunca esbarram em uma trava.
        if n == 0 || self.partes.deixa(no, dono, pos, n, gravar) { Ok(()) } else { Err(Falha::ParteTravada) }
    }

    /// Trava uma parte, que pode passar do fim do arquivo.
    pub fn travar(&mut self, a: u32, inicio: u64, n: u64, exclusiva: bool) -> R<()> {
        let no = self.com(a, LER_DADOS | GRAVAR_DADOS)?;
        if self.v.item(no).pasta() {
            return Err(Falha::Parametro);
        }
        self.partes.usar(no);
        if n > 0 && inicio.checked_add(n - 1).is_none() {
            return Err(Falha::TrechoImpossivel);
        }
        let dono = Dono { aberto: a, processo: self.quem };
        if self.partes.travar(no, dono, inicio, n, exclusiva) { Ok(()) } else { Err(Falha::ParteTravada) }
    }

    pub fn destravar(&mut self, a: u32, inicio: u64, n: u64) -> R<()> {
        let no = self.com(a, LER_DADOS | GRAVAR_DADOS)?;
        if self.v.item(no).pasta() {
            return Err(Falha::Parametro);
        }
        // Se ninguém tentou travar este arquivo, o trecho nem é olhado.
        if self.partes.usado(no) && n > 0 && inicio.checked_add(n - 1).is_none() {
            return Err(Falha::TrechoImpossivel);
        }
        let dono = Dono { aberto: a, processo: self.quem };
        if self.partes.soltar(no, dono, inicio, n) { Ok(()) } else { Err(Falha::NaoTravada) }
    }

    /// Um processo que acaba solta o que travou, mesmo que outro ainda tenha o arquivo aberto.
    pub fn soltar_do_processo(&mut self, processo: u32) {
        self.partes.soltar_todas(|d| d.processo == processo);
    }

    /// O mesmo em uma abertura só, quando um processo fecha o último handle dela e outro ainda a usa.
    pub fn soltar_da_abertura(&mut self, a: u32, processo: u32) {
        self.partes.soltar_todas(|d| d.processo == processo && d.aberto == a);
    }

    /// Diz se as travas deixam ler ou gravar um trecho, para quem o faz aos pedaços.
    pub fn conferir_partes(&self, a: u32, pos: u64, n: u64, gravar: bool) -> R<()> {
        self.livre(a, self.aberto(a)?.no, pos, n, gravar)
    }

    /// Quantas partes estão travadas.
    pub fn travadas(&self) -> usize {
        self.partes.total()
    }

    pub fn adiantar(&mut self, a: u32, pos: u64, n: u64) -> R<()> {
        let no = self.com(a, LER_DADOS)?;
        self.v.adiantar(no, pos, n)
    }

    /// Onde a gravação começa de verdade. Quem só pode acrescentar grava sempre no fim.
    pub fn onde_gravar(&self, a: u32, pos: u64) -> R<u64> {
        let no = self.com(a, GRAVAR_DADOS | ACRESCENTAR)?;
        let so_acrescenta = self.aberto(a)?.acesso & GRAVAR_DADOS == 0;
        Ok(if pos == NO_FIM || so_acrescenta { self.v.item(no).tamanho } else { pos })
    }

    pub fn gravar(&mut self, a: u32, pos: u64, b: &[u8]) -> R<usize> {
        let pos = self.onde_gravar(a, pos)?;
        self.alinhado(a, pos, b.len() as u64)?;
        let no = self.aberto(a)?.no;
        if self.v.item(no).pasta() {
            return Err(Falha::SoArquivo);
        }
        self.livre(a, no, pos, b.len() as u64, true)?;
        self.sem_mudar_fixas(a, no, |x| x.v.gravar(no, pos, b))?;
        // No NTFS do Windows, gravar zero bytes não conta como mudança. Nos outros não foi medido.
        if !b.is_empty() || !self.v.tem_permissoes() {
            self.anotar_mudanca(a);
        }
        if let Some(x) = self.abertos.get_mut(&a).filter(|_| !b.is_empty()) {
            // Sem mudar a data de gravação, só o tamanho é avisado.
            x.gravou |= !x.datas_fixas[GRAVADO];
        }
        Ok(b.len())
    }

    pub fn definir_tamanho(&mut self, a: u32, n: u64) -> R<()> {
        let no = self.com(a, GRAVAR_DADOS)?;
        if self.v.item(no).pasta() {
            return Err(Falha::Parametro);
        }
        if n < self.v.item(no).tamanho && self.na_memoria(no) {
            return Err(Falha::Mapeado);
        }
        self.sem_mudar_fixas(a, no, |x| x.v.definir_tamanho(no, n))?;
        let antes = self.v.item(no).atributos;
        self.v.mudar_atributos(no, antes | ARQUIVO)?;
        self.gravado(a);
        let gravou = if self.aberto(a)?.datas_fixas[GRAVADO] { 0 } else { avisos::GRAVACAO | avisos::ACESSO };
        let que = self.tamanho_novo(no) | gravou;
        self.avisar(no, que, Acao::Mudou);
        Ok(())
    }

    /// Uma gravação só marca o arquivo como mudado ao fechar ou descarregar.
    fn marcar_mudanca(&mut self, a: u32) -> R<()> {
        let x = self.abertos.get_mut(&a).ok_or(Falha::NaoExiste)?;
        let no = x.no;
        if core::mem::take(&mut x.mudou) && !self.v.apagado(no) {
            let antes = self.v.item(no).atributos;
            self.v.mudar_atributos(no, antes | ARQUIVO)?;
        }
        Ok(())
    }

    fn anotar_mudanca(&mut self, a: u32) {
        if let Some(a) = self.abertos.get_mut(&a) {
            a.mudou = true;
        }
    }

    pub fn descarregar(&mut self, a: u32) -> R<()> {
        self.com(a, GRAVAR_DADOS | ACRESCENTAR)?;
        self.avisar_guardado(a)?;
        self.v.descarregar()
    }

    /// Marca ou desmarca para sair quando todos fecharem. Enquanto isso, ninguém mais abre.
    pub fn condenar(&mut self, a: u32, sim: bool) -> R<()> {
        let no = self.com(a, EXCLUIR)?;
        if self.v.apagado(no) {
            return Err(Falha::AcessoNegado);
        }
        if sim {
            self.pode_excluir(no)?;
        }
        self.marcar(no, sim);
        Ok(())
    }

    fn pode_excluir(&mut self, no: u32) -> R<()> {
        if self.v.item(no).atributos & SO_LEITURA != 0 {
            return Err(Falha::AcessoNegado);
        }
        self.v.pode_apagar(no)
    }

    /// Abre só pelo tempo de `f`, aceitando dividir com todos.
    fn por_um_momento<T>(&mut self, caminho: &str, acesso: u32, f: impl FnOnce(&mut Self, u32) -> R<T>) -> R<T> {
        let (a, _) = self.abrir_exato(caminho, acesso, COMPARTILHA_TUDO, Disposicao::AbrirExistente, ACEITA_PASTA)?;
        let no = self.aberto(a)?.no;
        let r = f(self, no);
        self.fechar(a)?;
        r
    }

    /// Saber se é pasta vem antes de saber se alguém está usando.
    fn exigir(&mut self, caminho: &str, pasta: bool) -> R<()> {
        let no = self.v.abrir(caminho).map_err(|e| self.passou(caminho, e))?;
        let (condenado, e_pasta) = (self.v.condenado(no), self.v.item(no).pasta());
        self.v.fechar(no)?;
        match (e_pasta, pasta) {
            // Medido: com um nome que ninguém usou, o Windows vê que não é pasta antes de ver a marca.
            (false, true) if self.nome_novo.contains(&no) => Err(Falha::NaoEPasta),
            _ if condenado => Err(Falha::AcessoNegado),
            (true, false) => Err(Falha::AcessoNegado),
            (false, true) => Err(Falha::NaoEPasta),
            _ => Ok(()),
        }
    }

    /// O nome some na hora; quem já tem o arquivo aberto continua com ele.
    pub fn excluir(&mut self, caminho: &str, pasta: bool) -> R<()> {
        self.exigir(caminho, pasta)?;
        // Medido: uma pasta também é esperada, e um arquivo, não.
        self.por_um_momento(caminho, EXCLUIR | if pasta { ESPERAR } else { 0 }, |x, no| {
            x.pode_excluir(no)?;
            x.apagar(no)
        })
    }

    pub fn criar_pasta(&mut self, caminho: &str) -> R<()> {
        let caminho = caminho.trim_end_matches(['\\', '/']);
        let criada = match self.nascer(caminho, true) {
            Ok(d) => self.v.criar_com(caminho, PASTA, d.as_deref()),
            // Medido: que ela já existe vem antes de não poder criá-la.
            Err(Falha::AcessoNegado) if self.v.abrir(caminho).is_ok_and(|no| self.v.fechar(no).is_ok()) => Err(Falha::JaExiste),
            Err(e) => Err(e),
        };
        match criada {
            Ok(no) => {
                self.avisar(no, avisos::NOME_DE_PASTA, Acao::Entrou);
                self.v.fechar(no)
            }
            Err(Falha::JaExiste) => {
                let no = self.v.abrir(caminho)?;
                let condenado = self.v.condenado(no) && !self.nome_novo.contains(&no);
                self.v.fechar(no)?;
                Err(if condenado { Falha::AcessoNegado } else { Falha::JaExiste })
            }
            Err(e) => Err(self.passou(caminho, e)),
        }
    }

    pub fn atributos(&mut self, caminho: &str) -> R<u16> {
        self.por_um_momento(caminho, LER_ATRIBUTOS, |x, no| Ok(x.v.item(no).atributos))
    }

    pub fn mudar_atributos(&mut self, caminho: &str, atributos: u16) -> R<()> {
        self.por_um_momento(caminho, GRAVAR_ATRIBUTOS | ESPERAR, |x, no| {
            let antes = x.v.item(no).atributos;
            x.v.mudar_atributos(no, atributos)?;
            if x.v.item(no).atributos != antes {
                let que = x.tamanho_novo(no) | avisos::ATRIBUTOS;
                x.avisar(no, que, Acao::Mudou);
            }
            Ok(())
        })
    }

    pub fn mover(&mut self, de: &str, para: &str, substituir: bool) -> R<()> {
        self.por_um_momento(de, EXCLUIR | ESPERAR | LER_ATRIBUTOS, |x, no| {
            // A pasta de destino é aberta para receber um nome, e disputa como qualquer abertura.
            let cima = para.rsplit_once(['\\', '/']).map_or("", |c| c.0);
            let poe = ESPERAR | if x.v.item(no).pasta() { ACRESCENTAR } else { GRAVAR_DADOS };
            let (a, _) = x.abrir_exato(cima, poe, COMPARTILHA_TUDO, Disposicao::AbrirExistente, ACEITA_PASTA)
                .map_err(|e| if e == Falha::NaoExiste { Falha::CaminhoInexistente } else { e })?;
            // Nada pode estar aberto dentro da pasta que muda de lugar, nem a própria pasta de destino.
            let presa = x.v.item(no).pasta() && x.v.abertos_dentro(no)?;
            let destino = x.item(a)?;
            let (e_pasta, mesma) = (destino.pasta(), x.aberto(a)?.no == no);
            x.fechar(a)?;
            if presa {
                return Err(Falha::AcessoNegado);
            }
            if !e_pasta || mesma {
                return Err(Falha::Parametro);
            }
            let mut sai = None;
            if substituir {
                if let Ok(alvo) = x.v.abrir(para) {
                    let i = x.v.item(alvo).atributos;
                    let outro = alvo != no;
                    let nega = outro && (i & (PASTA | SO_LEITURA) != 0 || x.abertos.values().any(|o| o.no == alvo));
                    if outro {
                        sai = Some(x.v.caminho(alvo).to_vec());
                    }
                    let chave = x.v.item(alvo).chave();
                    let pode = if outro { x.permitir(alvo, para, EXCLUIR).map(|_| ()) } else { Ok(()) };
                    x.v.fechar(alvo)?;
                    pode?;
                    if outro && !nega {
                        // O lugar dele na pasta pode passar a ser de outro arquivo.
                        x.ja_travados.remove(&chave);
                    }
                    if nega {
                        return Err(Falha::AcessoNegado);
                    }
                }
            }
            // Pedir o nome que já é o dele não muda nada.
            if x.v.mesmo_lugar(no, para)? {
                return Ok(());
            }
            x.avisar_tamanho(no);
            let antigo = x.v.caminho(no).to_vec();
            x.v.renomear(no, para, substituir)?;
            if !x.v.item(no).pasta() {
                x.nome_novo.insert(no);
            }
            x.avisar_troca(no, &antigo, sai.as_deref());
            let antes = x.v.item(no).atributos;
            if antes & PASTA == 0 {
                x.v.mudar_atributos(no, antes | ARQUIVO)?;
            }
            Ok(())
        })
    }

    /// Avisa uma troca de nome; `sai` é quem tinha o nome novo.
    fn avisar_troca(&mut self, no: u32, antigo: &[u16], sai: Option<&[u16]>) {
        const BARRA: u16 = b'\\' as u16;
        let (tipo, v) = (self.do_nome(no), &self.v);
        let novo = v.caminho(no);
        let cima = |c: &[u16]| c.iter().rposition(|x| *x == BARRA).unwrap_or(0);
        let mesma_pasta = antigo[..cima(antigo)] == novo[..cima(novo)];
        // Quando só as maiúsculas mudam, o nome antigo é também o de quem sai.
        let so_letras = mesma_pasta && v.mesmo_nome(antigo, novo);
        let sai = if so_letras { Some(antigo) } else { sai };
        let (a, b) = if mesma_pasta { (Acao::NomeAntigo, Acao::NomeNovo) } else { (Acao::Saiu, Acao::Entrou) };
        // Quem dá lugar é sempre um arquivo.
        let que = if so_letras { tipo } else { avisos::NOME };
        for (acao, c, tipo) in sai.map(|c| (Acao::Saiu, c, que)).into_iter().chain([(a, antigo, tipo), (b, novo, tipo)]) {
            self.avisos.avisar(|n| v.caminho(n), tipo, acao, c);
        }
    }

    pub fn listar(&mut self, caminho: &str) -> R<Vec<Item>> {
        let r = self.exigir(caminho, true).and_then(|_| self.por_um_momento(caminho, LER_DADOS | ESPERAR, |x, no| x.v.listar(no)));
        // A lista é pedida como algo dentro da pasta, então a pasta é parte do caminho.
        r.map_err(|e| if e == Falha::NaoExiste { Falha::CaminhoInexistente } else { e })
    }
}
