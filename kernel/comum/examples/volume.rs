//! Usa o código de volumes do kernel em uma imagem de disco: só arquivos comuns, nunca um disco.
//!
//! `volume formatar <imagem> <fat32|exfat> <MiB> <setores por grupo>`
//! `volume extrair <imagem>`: tamanho, caminho e conteúdo de tudo o que há no volume, em seguida.
//! `volume estragar <imagem> <vezes>`: lê tudo com pedaços trocados ao acaso; só não pode cair.
//! `volume consertar <imagem>`: monta, conserta e desliga direito.

use basculante_comum::cache::{Disco, FalhaDeDisco};
use basculante_comum::formatar::formatar;
use basculante_comum::volume::{Falha, Formato, Volume};
use std::fs;
use std::io::Write;

/// Percorre tudo e dá a `f` o caminho e o conteúdo de cada arquivo, e `None` nas pastas.
fn percorrer(v: &mut Volume<Imagem>, onde: &str, f: &mut dyn FnMut(&str, Option<&[u8]>)) -> Result<(), Falha> {
    let n = v.abrir(onde)?;
    let itens = v.listar(n);
    v.fechar(n)?;
    let mut falhou = None;
    for i in itens? {
        let c = format!("{onde}\\{}", i.texto());
        let r = if i.pasta() {
            f(&c, None);
            percorrer(v, &c, f)
        } else {
            ler(v, &c).map(|b| f(&c, Some(&b)))
        };
        // Um atalho não se abre; o resto segue.
        falhou = r.err().filter(|e| *e != Falha::SemAcesso).or(falhou);
    }
    falhou.map_or(Ok(()), Err)
}

fn ler(v: &mut Volume<Imagem>, c: &str) -> Result<Vec<u8>, Falha> {
    let n = v.abrir(c)?;
    let total = v.item(n).tamanho;
    let mut b = vec![0; usize::try_from(total).ok().filter(|t| *t < 1 << 28).ok_or(Falha::Grande)?];
    let mut p = 0;
    // Pedaços tortos, para passar por todas as emendas.
    while p < b.len() {
        let fim = (p + 70_001).min(b.len());
        match v.ler(n, p as u64, &mut b[p..fim]) {
            Ok(m) => p += m,
            Err(e) => {
                v.fechar(n)?;
                return Err(e);
            }
        }
    }
    v.fechar(n)?;
    Ok(b)
}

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
        ["extrair", onde] => {
            assert!(comum(onde), "{onde} não é um arquivo comum");
            let antes = fs::read(onde).expect("ler a imagem");
            let mut v = Volume::montar(Imagem(antes.clone()), 1024).map_err(|e| e.0).expect("volume recusado");
            let mut s = std::io::BufWriter::new(std::io::stdout().lock());
            percorrer(&mut v, "", &mut |c, b| {
                writeln!(s, "{} {c}", b.map_or(-1, |b| b.len() as i64)).expect("escrever");
                s.write_all(b.unwrap_or_default()).expect("escrever");
            })
            .expect("ler o volume");
            writeln!(s, "{} livres", v.espaco().0).expect("escrever");
            assert!(v.largar().0 == antes, "o volume mudou");
        }
        ["estragar", onde, vezes] => {
            assert!(comum(onde), "{onde} não é um arquivo comum");
            let mut b = fs::read(onde).expect("ler a imagem");
            // Só interessa estragar o que descreve o volume.
            let alvos: Vec<usize> = (0..b.len() / 512)
                .filter(|s| *s == 0 || [&b"FILE"[..], b"INDX"].contains(&&b[s * 512..][..4]))
                .collect();
            let mut x = 0x9e37_79b9_7f4a_7c15u64;
            let mut sorte = |n: usize| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                (x >> 8) as usize % n
            };
            let (mut recusados, mut com_erro) = (0, 0);
            for _ in 0..vezes.parse::<usize>().expect("vezes") {
                let trocas: Vec<(usize, u8)> = (0..1 + sorte(40))
                    .map(|_| {
                        // Os primeiros registros são os do próprio formato.
                        let a = alvos[if sorte(3) == 0 { sorte(40) } else { sorte(alvos.len()) }];
                        (a * 512 + sorte(500), [0, 1, 0x7f, 0xff, sorte(256) as u8][sorte(5)])
                    })
                    .map(|(i, v)| (i, core::mem::replace(&mut b[i], v)))
                    .collect();
                match Volume::montar(Imagem(b), 256) {
                    Ok(mut v) => {
                        com_erro += usize::from(percorrer(&mut v, "", &mut |_, _| ()).is_err());
                        b = v.largar().0;
                    }
                    Err((_, d)) => (recusados, b) = (recusados + 1, d.0),
                }
                trocas.iter().rev().for_each(|(i, v)| b[*i] = *v);
            }
            println!("{recusados} recusados e {com_erro} com erro de {vezes}");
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
