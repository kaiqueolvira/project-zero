//! Usa o código de volumes do kernel em uma imagem de disco: só arquivos comuns, nunca um disco.
//!
//! `volume formatar <imagem> <fat32|exfat> <MiB> <setores por grupo>`
//! `volume consertar <imagem>`: monta, conserta e desliga direito.

use basculante_comum::cache::{Disco, FalhaDeDisco};
use basculante_comum::formatar::formatar;
use basculante_comum::volume::{Formato, Volume};
use std::fs;

struct Imagem(Vec<u8>);

impl Disco for Imagem {
    fn ler(&mut self, setor: u64, b: &mut [u8]) -> Result<(), FalhaDeDisco> {
        let i = setor as usize * 512;
        b.copy_from_slice(self.0.get(i..i + b.len()).ok_or(FalhaDeDisco)?);
        Ok(())
    }
    fn gravar(&mut self, setor: u64, b: &[u8]) -> Result<(), FalhaDeDisco> {
        let i = setor as usize * 512;
        self.0.get_mut(i..i + b.len()).ok_or(FalhaDeDisco)?.copy_from_slice(b);
        Ok(())
    }
    fn barreira(&mut self) -> Result<(), FalhaDeDisco> {
        Ok(())
    }
    fn setores(&self) -> u64 {
        self.0.len() as u64 / 512
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = a.iter().map(String::as_str).collect();
    let comum = |c: &str| !c.starts_with(r"\\.\") && fs::metadata(c).is_ok_and(|m| m.is_file());
    match a[..] {
        ["formatar", onde, formato, mib, por_grupo] => {
            let formato = match formato {
                "fat32" => Formato::Fat32,
                "exfat" => Formato::ExFat,
                x => panic!("formato desconhecido: {x}"),
            };
            assert!(!fs::exists(onde).expect("caminho"), "{onde} já existe");
            let mut i = Imagem(vec![0; mib.parse::<usize>().expect("tamanho") << 20]);
            formatar(&mut i, formato, por_grupo.parse().expect("setores")).expect("medidas recusadas");
            fs::write(onde, i.0).expect("gravar a imagem");
        }
        ["consertar", onde] => {
            assert!(comum(onde), "{onde} não é um arquivo comum");
            let i = Imagem(fs::read(onde).expect("ler a imagem"));
            let mut v = Volume::montar(i, 1024).map_err(|e| e.0).expect("volume recusado");
            println!("{:?}", v.conserto);
            v.descarregar().expect("descarregar");
            fs::write(onde, v.largar().0).expect("gravar a imagem");
        }
        _ => panic!("veja o uso no começo deste arquivo"),
    }
}
