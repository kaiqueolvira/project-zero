//! O que é avisado a quem acompanha uma pasta, com as respostas medidas no Windows por
//! `basculante-diferencial 0 1 avisos` (spec K06).

use basculante_comum::arquivos::{Arquivos, Disposicao, ACEITA_PASTA, EXCLUIR_AO_FECHAR};
use basculante_comum::cache::{Disco, FalhaDeDisco};
use basculante_comum::formatar::formatar;
use basculante_comum::volume::{Falha, Formato, Volume};
use std::collections::HashMap;
use Disposicao::*;

struct Ram(HashMap<u64, [u8; 512]>);

impl Disco for Ram {
    fn ler(&mut self, setor: u64, b: &mut [u8]) -> Result<(), FalhaDeDisco> {
        b.chunks_mut(512).enumerate().for_each(|(i, p)| p.copy_from_slice(self.0.get(&(setor + i as u64)).unwrap_or(&[0; 512])));
        Ok(())
    }
    fn gravar(&mut self, setor: u64, b: &[u8]) -> Result<(), FalhaDeDisco> {
        b.chunks(512).enumerate().for_each(|(i, p)| _ = self.0.insert(setor + i as u64, p.try_into().unwrap()));
        Ok(())
    }
    fn barreira(&mut self) -> Result<(), FalhaDeDisco> {
        Ok(())
    }
    fn setores(&self) -> u64 {
        300_000
    }
}

const RW: u32 = 0xc000_0000;
const LER: u32 = 0x8000_0000;
const EXCLUIR: u32 = 0x1_0000;
const COMUM: u32 = 0x80;
const OCULTO: u32 = 0x82;

struct Caso {
    a: Arquivos<Ram>,
    /// Quem acompanha a raiz só pelo tamanho, só pela gravação, pelos atributos e pela criação.
    vigias: [u32; 4],
}

impl Caso {
    fn novo() -> Self {
        let mut r = Ram(HashMap::new());
        formatar(&mut r, Formato::ExFat, 8).unwrap();
        let mut a = Arquivos::novo(Volume::montar(r, 256).map_err(|e| e.0).unwrap());
        let vigias = [8, 0x10, 4, 0x40].map(|filtro| {
            let v = a.abrir("", 1, 7, AbrirExistente, ACEITA_PASTA).unwrap().0;
            a.vigiar(v, 4096, filtro, true).unwrap();
            v
        });
        Caso { a, vigias }
    }

    fn abrir(&mut self, acesso: u32, d: Disposicao, opcoes: u32) -> u32 {
        self.a.abrir("b", acesso, 7, d, opcoes).unwrap().0
    }

    /// Que motivos foram avisados desde a última vez: `t`amanho, `g`ravação, `a`tributos e `c`riação.
    fn veio(&mut self) -> String {
        "tgac".chars().zip(self.vigias).filter(|(_, v)| self.a.colher_avisos(*v, 4096).unwrap().is_some()).map(|(c, _)| c).collect()
    }
}

#[test]
fn tamanho_de_um_arquivo_novo() {
    let mut c = Caso::novo();
    let h = c.abrir(RW, CriarNovo, COMUM);
    c.a.gravar(h, 0, &[1; 200]).unwrap();
    assert_eq!(c.veio(), "");
    // Outra abertura não conta nada ao abrir, e conta o tamanho ao fechar.
    let o = c.abrir(LER, AbrirExistente, COMUM);
    assert_eq!(c.veio(), "");
    c.a.fechar(o).unwrap();
    assert_eq!(c.veio(), "t");
    c.a.fechar(h).unwrap();
    assert_eq!(c.veio(), "g");
}

#[test]
fn abertura_barrada() {
    let mut c = Caso::novo();
    let h = c.abrir(RW, CriarNovo, OCULTO);
    let tenta = |c: &mut Caso, acesso, divide, d, opcoes, e| {
        c.a.gravar(h, c.a.tamanho(h).unwrap(), &[1; 50]).unwrap();
        assert_eq!(c.a.abrir("b", acesso, divide, d, opcoes).unwrap_err(), e);
        c.veio()
    };
    assert_eq!(tenta(&mut c, LER, 1, AbrirExistente, COMUM, Falha::EmUso), "");
    assert_eq!(tenta(&mut c, EXCLUIR, 1, AbrirExistente, COMUM, Falha::EmUso), "");
    assert_eq!(tenta(&mut c, RW, 1, AbrirExistente, COMUM, Falha::EmUso), "t");
    assert_eq!(tenta(&mut c, 1, 1, AbrirExistente, EXCLUIR_AO_FECHAR, Falha::EmUso), "t");
    // Negada porque o arquivo é oculto.
    assert_eq!(tenta(&mut c, LER, 7, CriarSempre, COMUM, Falha::AcessoNegado), "t");
}

#[test]
fn quem_some_so_avisa_que_saiu() {
    let mut c = Caso::novo();
    let h = c.abrir(RW, CriarNovo, EXCLUIR_AO_FECHAR);
    c.a.gravar(h, 0, &[1; 200]).unwrap();
    c.a.fechar(h).unwrap();
    assert_eq!(c.veio(), "");
    // Com outra abertura, ele ainda não some.
    let h = c.abrir(RW, CriarNovo, EXCLUIR_AO_FECHAR);
    let o = c.abrir(LER, AbrirExistente, COMUM);
    c.a.gravar(h, 0, &[1; 200]).unwrap();
    c.a.fechar(h).unwrap();
    assert_eq!(c.veio(), "tg");
    c.a.fechar(o).unwrap();
    assert_eq!(c.veio(), "");
}

#[test]
fn datas() {
    const DIA: u64 = 126_227_808_000_000_000;
    let mut c = Caso::novo();
    let h = c.abrir(RW, CriarNovo, COMUM);
    for _ in 0..2 {
        c.a.mudar_datas(h, [DIA, 0, 0]).unwrap();
        assert_eq!(c.veio(), "c", "a mesma data de novo também conta");
    }
    c.a.gravar(h, 0, &[1; 200]).unwrap();
    c.a.mudar_datas(h, [DIA, 0, 0]).unwrap();
    assert_eq!(c.veio(), "tgc");
    // Com a data de gravação parada, só o tamanho.
    c.a.mudar_datas(h, [0, 0, u64::MAX]).unwrap();
    assert_eq!(c.veio(), "");
    c.a.gravar(h, 200, &[1; 200]).unwrap();
    c.a.fechar(h).unwrap();
    assert_eq!(c.veio(), "t");
}

#[test]
fn esvaziar() {
    let mut c = Caso::novo();
    let h = c.abrir(RW, CriarNovo, COMUM);
    c.a.fechar(h).unwrap();
    let h = c.abrir(RW, Esvaziar, COMUM);
    assert_eq!(c.veio(), "");
    c.a.fechar(h).unwrap();
    c.a.mudar_atributos("b", 0).unwrap();
    assert_eq!(c.veio(), "a");
    let h = c.abrir(RW, Esvaziar, COMUM);
    assert_eq!(c.veio(), "a", "o bit de arquivo mudado volta");
    c.a.gravar(h, 0, &[1; 200]).unwrap();
    c.a.fechar(h).unwrap();
    assert_eq!(c.veio(), "tg");
}

#[test]
fn pasta_marcada_para_sair() {
    let mut c = Caso::novo();
    c.a.criar_pasta("p").unwrap();
    let mut abrir = |acesso| c.a.abrir("p", acesso, 7, AbrirExistente, ACEITA_PASTA).unwrap().0;
    let (v, h) = (abrir(1), abrir(1 | EXCLUIR));
    c.a.vigiar(v, 4096, 0x15f, false).unwrap();
    assert!(c.a.colher_avisos(v, 4096).unwrap().is_none());
    c.a.condenar(h, true).unwrap();
    assert!(c.a.colher_avisos(v, 4096).is_err());
    // Desmarcar não traz os avisos de volta para quem já os perdeu.
    c.a.condenar(h, false).unwrap();
    assert!(c.a.colher_avisos(v, 4096).is_err());
}
