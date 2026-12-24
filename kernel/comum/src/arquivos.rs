//! Regras de abertura de arquivos: acesso, compartilhamento, exclusão e troca de nome (spec K06).
//!
//! As respostas são as do Windows, medidas por `basculante-diferencial ... arquivos`.

use crate::cache::Disco;
use crate::seguranca::{
    Descritor, Ficha, Regra, Sid, DE_ARQUIVO, ESPERAR, LISTA_DE_AUDITORIA, O_MAXIMO, PERMITE, PRIVILEGIO_ATRAVESSAR, PRIVILEGIO_AUDITORIA,
};
use crate::volume::{Falha, Item, Volume, ARQUIVO, OCULTO, PASTA, SISTEMA, SO_LEITURA};
use alloc::collections::BTreeMap;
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
const GRAVAR_ATRIBUTOS: u32 = 0x100;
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
    pos: u64,
}

pub struct Arquivos<D> {
    pub v: Volume<D>,
    abertos: BTreeMap<u32, Aberto>,
    proximo: u32,
    /// Quem pede. Sem ninguém é o próprio kernel, que pode tudo.
    pub quem: Option<Ficha>,
    /// As permissões que quem pede quer no que for criado.
    pub dado: Option<Descritor>,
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
        Arquivos { v, abertos: BTreeMap::new(), proximo: 0, quem: None, dado: None }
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
        // Quem só mexe em atributos não disputa com ninguém.
        let outros = || self.abertos.values().filter(|a| a.no == no && quer(a.acesso) != 0);
        if eu != 0 && outros().any(|a| eu & !a.compartilha != 0 || quer(a.acesso) & !compartilha != 0) {
            return Err(Falha::EmUso);
        }
        Ok(())
    }

    fn registrar(&mut self, no: u32, acesso: u32, compartilha: u32, excluir_ao_fechar: bool) -> u32 {
        self.proximo += 1;
        self.abertos.insert(self.proximo, Aberto { no, acesso, compartilha, excluir_ao_fechar, mudou: false, pos: 0 });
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
        let Some(f) = self.quem.clone().filter(|_| self.v.tem_permissoes()) else {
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
        let Some(f) = self.quem.clone() else { return Ok(Some(so_do_sistema().gravar())) };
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
        let f = self.quem.clone().unwrap_or_else(Ficha::sistema);
        let d = f.trocar_partes(&atual, novo, quais, &DE_ARQUIVO).map_err(|_| Falha::AcessoNegado)?;
        let automatica = if quais & crate::seguranca::PERMISSOES != 0 { automatica } else { era };
        self.v.proteger(no, &gravar_descritor(&d, automatica))
    }

    // --- abrir ---

    /// Devolve o número da abertura e se o arquivo já existia.
    pub fn abrir(&mut self, caminho: &str, acesso: u32, compartilha: u32, d: Disposicao, opcoes: u32) -> R<(u32, bool)> {
        use Disposicao::*;
        if d == Esvaziar && acesso & GERAL_GRAVAR == 0 {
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
                if acesso & LISTA_DE_AUDITORIA != 0 && self.quem.as_ref().is_some_and(|f| !f.tem(PRIVILEGIO_AUDITORIA)) {
                    return Err(Falha::AcessoNegado);
                }
                let descritor = self.nascer(caminho, false)?;
                let no = self.v.criar_com(caminho, atributos | ARQUIVO, descritor.as_deref())?;
                // Quem cria ganha o que pediu, digam o que disserem as permissões novas.
                let acesso = acesso & !O_MAXIMO | if acesso & O_MAXIMO != 0 { DE_ARQUIVO.tudo } else { 0 };
                return Ok((self.registrar(no, acesso, compartilha, ao_fechar), false));
            }
            Err(e) => return Err(e),
        };
        match self.conferir(no, caminho, acesso, compartilha, d, opcoes, atributos) {
            Ok(acesso) => Ok((self.registrar(no, acesso, compartilha, ao_fechar), true)),
            // Aqui o Windows já tinha aberto a pasta, então a exclusão pedida acontece.
            Err(Falha::Parametro) => {
                let a = self.registrar(no, acesso, compartilha, ao_fechar);
                self.fechar(a)?;
                Err(Falha::Parametro)
            }
            Err(e) => {
                self.v.fechar(no)?;
                Err(e)
            }
        }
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
            // Cortar um arquivo já vazio não muda nem a data dele.
            if d == CriarSempre || self.v.item(no).tamanho != 0 {
                self.v.definir_tamanho(no, 0)?;
            }
            let mantem = if d == CriarSempre { atributos } else { antes };
            self.v.mudar_atributos(no, mantem | ARQUIVO)?;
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
        self.marcar_mudanca(a)?;
        let x = self.abertos.remove(&a).ok_or(Falha::NaoExiste)?;
        if x.excluir_ao_fechar && self.v.pode_apagar(x.no).is_ok() {
            self.v.condenar(x.no, true);
        }
        if self.v.aberturas(x.no) == 1 && self.v.condenado(x.no) {
            // Uma pasta pode ter ganhado algo depois de ser marcada.
            if let Err(e) = self.v.apagar(x.no) {
                self.v.fechar(x.no)?;
                return if e == Falha::Disco { Err(e) } else { Ok(()) };
            }
        }
        self.v.fechar(x.no)
    }

    /// Tamanho do conteúdo; o de uma pasta é zero.
    pub fn tamanho(&self, a: u32) -> R<u64> {
        let i = self.item(a)?;
        Ok(if i.pasta() { 0 } else { i.tamanho })
    }

    pub fn item(&self, a: u32) -> R<&Item> {
        Ok(self.v.item(self.aberto(a)?.no))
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
        if b.is_empty() {
            return Ok(0);
        }
        if self.v.item(no).pasta() {
            return Err(Falha::SoArquivo);
        }
        match self.v.ler(no, pos, b)? {
            0 => Err(Falha::Fim),
            n => Ok(n),
        }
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
        let no = self.aberto(a)?.no;
        if self.v.item(no).pasta() {
            return Err(Falha::SoArquivo);
        }
        self.v.gravar(no, pos, b)?;
        // No NTFS do Windows, gravar zero bytes não conta como mudança. Nos outros não foi medido.
        if !b.is_empty() || !self.v.tem_permissoes() {
            self.anotar_mudanca(a);
        }
        Ok(b.len())
    }

    pub fn definir_tamanho(&mut self, a: u32, n: u64) -> R<()> {
        let no = self.com(a, GRAVAR_DADOS)?;
        if self.v.item(no).pasta() {
            return Err(Falha::Parametro);
        }
        self.v.definir_tamanho(no, n)?;
        let antes = self.v.item(no).atributos;
        self.v.mudar_atributos(no, antes | ARQUIVO)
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
        self.marcar_mudanca(a)?;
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
        self.v.condenar(no, sim);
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
        let no = self.v.abrir(caminho)?;
        let (condenado, e_pasta) = (self.v.condenado(no), self.v.item(no).pasta());
        self.v.fechar(no)?;
        match (e_pasta, pasta) {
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
            x.v.apagar(no)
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
            Ok(no) => self.v.fechar(no),
            Err(Falha::JaExiste) => {
                let no = self.v.abrir(caminho)?;
                let condenado = self.v.condenado(no);
                self.v.fechar(no)?;
                Err(if condenado { Falha::AcessoNegado } else { Falha::JaExiste })
            }
            Err(e) => Err(e),
        }
    }

    pub fn atributos(&mut self, caminho: &str) -> R<u16> {
        self.por_um_momento(caminho, LER_ATRIBUTOS, |x, no| Ok(x.v.item(no).atributos))
    }

    pub fn mudar_atributos(&mut self, caminho: &str, atributos: u16) -> R<()> {
        self.por_um_momento(caminho, GRAVAR_ATRIBUTOS | ESPERAR, |x, no| x.v.mudar_atributos(no, atributos))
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
            if substituir {
                if let Ok(alvo) = x.v.abrir(para) {
                    let (i, usos) = (x.v.item(alvo).atributos, x.v.aberturas(alvo));
                    let pode = if alvo != no { x.permitir(alvo, para, EXCLUIR).map(|_| ()) } else { Ok(()) };
                    x.v.fechar(alvo)?;
                    pode?;
                    if alvo != no && (i & (PASTA | SO_LEITURA) != 0 || usos > 1) {
                        return Err(Falha::AcessoNegado);
                    }
                }
            }
            // Pedir o nome que já é o dele não muda nada.
            if x.v.mesmo_lugar(no, para)? {
                return Ok(());
            }
            x.v.renomear(no, para, substituir)?;
            let antes = x.v.item(no).atributos;
            if antes & PASTA == 0 {
                x.v.mudar_atributos(no, antes | ARQUIVO)?;
            }
            Ok(())
        })
    }

    pub fn listar(&mut self, caminho: &str) -> R<Vec<Item>> {
        let r = self.exigir(caminho, true).and_then(|_| self.por_um_momento(caminho, LER_DADOS | ESPERAR, |x, no| x.v.listar(no)));
        // A lista é pedida como algo dentro da pasta, então a pasta é parte do caminho.
        r.map_err(|e| if e == Falha::NaoExiste { Falha::CaminhoInexistente } else { e })
    }
}
