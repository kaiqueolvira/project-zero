//! Regras de abertura de arquivos: acesso, compartilhamento, exclusão e troca de nome (spec K06).
//!
//! As respostas são as do Windows, medidas por `basculante-diferencial ... arquivos`.

use crate::cache::Disco;
use crate::partes::{Dono, Partes};
use crate::volume::{Falha, Item, Volume, ARQUIVO, OCULTO, PASTA, SISTEMA, SO_LEITURA};
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

type R<T> = Result<T, Falha>;

// Permissões, com os números públicos do Windows.
pub const LER_DADOS: u32 = 1;
pub const GRAVAR_DADOS: u32 = 2;
pub const ACRESCENTAR: u32 = 4;
const EXECUTAR: u32 = 0x20;
const GRAVAR_ATRIBUTOS: u32 = 0x100;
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
    partes: Partes,
    /// Processo por quem se trava, lê e grava. Quem usa muda antes de cada pedido.
    pub quem: u32,
}

impl<D: Disco> Arquivos<D> {
    pub fn novo(v: Volume<D>) -> Self {
        Arquivos { v, abertos: BTreeMap::new(), proximo: 0, partes: Partes::default(), quem: 0 }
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

    /// Devolve o número da abertura e se o arquivo já existia.
    pub fn abrir(&mut self, caminho: &str, acesso: u32, compartilha: u32, d: Disposicao, opcoes: u32) -> R<(u32, bool)> {
        use Disposicao::*;
        if d == Esvaziar && acesso & GERAL_GRAVAR == 0 || compartilha & !COMPARTILHA_TUDO != 0 {
            return Err(Falha::Parametro);
        }
        let ao_fechar = opcoes & EXCLUIR_AO_FECHAR != 0;
        let acesso = detalhar(acesso) | if ao_fechar { EXCLUIR } else { 0 };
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
                let no = self.v.criar(caminho, atributos | ARQUIVO)?;
                return Ok((self.registrar(no, acesso, compartilha, ao_fechar), false));
            }
            Err(e) => return Err(e),
        };
        match self.conferir(no, acesso, compartilha, d, opcoes, atributos) {
            Ok(()) => Ok((self.registrar(no, acesso, compartilha, ao_fechar), true)),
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
    fn conferir(&mut self, no: u32, acesso: u32, compartilha: u32, d: Disposicao, opcoes: u32, atributos: u16) -> R<()> {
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
        if antes & PASTA != 0 {
            if antes & SO_LEITURA != 0 && opcoes & EXCLUIR_AO_FECHAR != 0 {
                return Err(Falha::AcessoNegado);
            }
            self.combina(no, acesso, compartilha)?;
            return if d == Esvaziar { Err(Falha::Parametro) } else { Ok(()) };
        }
        let grava = acesso & (GRAVAR_DADOS | ACRESCENTAR) != 0;
        let refaz = matches!(d, CriarSempre | Esvaziar);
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
            self.v.definir_tamanho(no, 0)?;
            let mantem = if d == CriarSempre { atributos } else { antes };
            self.v.mudar_atributos(no, mantem | ARQUIVO)?;
        }
        Ok(())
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
        self.partes.soltar_todas(|d| d.aberto == a);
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
        self.livre(a, no, pos, b.len() as u64, false)?;
        match self.v.ler(no, pos, b)? {
            0 => Err(Falha::Fim),
            n => Ok(n),
        }
    }

    fn livre(&self, a: u32, no: u32, pos: u64, n: u64, gravar: bool) -> R<()> {
        let dono = Dono { aberto: a, processo: self.quem };
        if self.partes.deixa(no, dono, pos, n, gravar) { Ok(()) } else { Err(Falha::ParteTravada) }
    }

    /// Trava uma parte, que pode passar do fim do arquivo.
    pub fn travar(&mut self, a: u32, inicio: u64, n: u64, exclusiva: bool) -> R<()> {
        let no = self.com(a, LER_DADOS | GRAVAR_DADOS)?;
        if self.v.item(no).pasta() {
            return Err(Falha::Parametro);
        }
        let dono = Dono { aberto: a, processo: self.quem };
        if self.partes.travar(no, dono, inicio, n, exclusiva) { Ok(()) } else { Err(Falha::ParteTravada) }
    }

    pub fn destravar(&mut self, a: u32, inicio: u64, n: u64) -> R<()> {
        let no = self.com(a, LER_DADOS | GRAVAR_DADOS)?;
        if self.v.item(no).pasta() {
            return Err(Falha::Parametro);
        }
        let dono = Dono { aberto: a, processo: self.quem };
        if self.partes.soltar(no, dono, inicio, n) { Ok(()) } else { Err(Falha::NaoTravada) }
    }

    /// Um processo que acaba solta o que travou, mesmo que outro ainda tenha o arquivo aberto.
    pub fn soltar_do_processo(&mut self, processo: u32) {
        self.partes.soltar_todas(|d| d.processo == processo);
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
        let no = self.aberto(a)?.no;
        if self.v.item(no).pasta() {
            return Err(Falha::SoArquivo);
        }
        self.livre(a, no, pos, b.len() as u64, true)?;
        self.v.gravar(no, pos, b)?;
        self.anotar_mudanca(a);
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
        let (a, _) = self.abrir(caminho, acesso, COMPARTILHA_TUDO, Disposicao::AbrirExistente, ACEITA_PASTA)?;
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
        self.por_um_momento(caminho, EXCLUIR, |x, no| {
            x.pode_excluir(no)?;
            x.v.apagar(no)
        })
    }

    pub fn criar_pasta(&mut self, caminho: &str) -> R<()> {
        match self.v.criar(caminho.trim_end_matches(['\\', '/']), PASTA) {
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
        self.por_um_momento(caminho, 0, |x, no| Ok(x.v.item(no).atributos))
    }

    pub fn mudar_atributos(&mut self, caminho: &str, atributos: u16) -> R<()> {
        self.por_um_momento(caminho, GRAVAR_ATRIBUTOS, |x, no| x.v.mudar_atributos(no, atributos))
    }

    pub fn mover(&mut self, de: &str, para: &str, substituir: bool) -> R<()> {
        self.por_um_momento(de, EXCLUIR, |x, no| {
            // A pasta de destino é aberta para receber um nome, e disputa como qualquer abertura.
            let cima = para.rsplit_once(['\\', '/']).map_or("", |c| c.0);
            let (a, _) = x.abrir(cima, GRAVAR_DADOS, COMPARTILHA_TUDO, Disposicao::AbrirExistente, ACEITA_PASTA)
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
                    x.v.fechar(alvo)?;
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
        let r = self.exigir(caminho, true).and_then(|_| self.por_um_momento(caminho, LER_DADOS, |x, no| x.v.listar(no)));
        // A lista é pedida como algo dentro da pasta, então a pasta é parte do caminho.
        r.map_err(|e| if e == Falha::NaoExiste { Falha::CaminhoInexistente } else { e })
    }
}
