//! Muda um volume NTFS com o nosso código, para outro programa conferir. Só arquivos comuns.
//!
//! `ntfs_gravar <imagem> <saída> <semente> <cortar>`: grava a imagem mudada em `<saída>` e o que
//! ela deve ter em `<saída>.certo` (tamanho, caminho e conteúdo, em seguida). Com `cortar` igual a
//! 1, o volume passa por quedas simuladas em pontos sorteados, seguidas da recuperação.

use basculante_comum::cache::{Disco, FalhaDeDisco};
use basculante_comum::ntfs::gravar::Escrita;
use basculante_comum::volume::Falha;
use std::collections::BTreeMap;
use std::io::Write;

/// Depois de `resta` setores gravados, o resto se perde e o disco passa a falhar.
struct Imagem {
    b: Vec<u8>,
    resta: usize,
}

impl Disco for Imagem {
    fn ler(&mut self, setor: u64, b: &mut [u8]) -> Result<(), FalhaDeDisco> {
        let i = setor as usize * 512;
        b.copy_from_slice(self.b.get(i..i + b.len()).ok_or(FalhaDeDisco)?);
        Ok(())
    }
    fn gravar(&mut self, setor: u64, b: &[u8]) -> Result<(), FalhaDeDisco> {
        for (i, b) in b.chunks(512).enumerate() {
            self.resta = self.resta.checked_sub(1).ok_or(FalhaDeDisco)?;
            let i = (setor as usize + i) * 512;
            self.b.get_mut(i..i + 512).ok_or(FalhaDeDisco)?.copy_from_slice(b);
        }
        Ok(())
    }
    fn barreira(&mut self) -> Result<(), FalhaDeDisco> {
        Ok(())
    }
    fn setores(&self) -> u64 {
        self.b.len() as u64 / 512
    }
}

fn abrir(b: Vec<u8>, resta: usize) -> Escrita<Imagem> {
    Escrita::abrir(Imagem { b, resta }, 1024).map_err(|e| e.0).expect("volume recusado")
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [onde, saida, semente, cortar] = &a[..] else { panic!("veja o uso no começo deste arquivo") };
    let comum = |c: &str| !c.starts_with(r"\\.\") && std::fs::metadata(c).is_ok_and(|m| m.is_file());
    assert!(comum(onde), "{onde} não é um arquivo comum");
    let mut x: u64 = semente.parse::<u64>().expect("semente") * 2 + 1;
    let mut sorte = |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x >> 8) as usize % n
    };
    // Um arquivo que já estava no volume também muda.
    let mut m: BTreeMap<String, Option<Vec<u8>>> = BTreeMap::new();
    let mut e = abrir(std::fs::read(onde).expect("ler a imagem"), usize::MAX);
    for velho in ["\\a.txt", "\\nome comprido.txt"] {
        m.insert(velho.into(), Some(e.ler(velho).expect("ler")));
    }
    for i in 0..100 {
        let c = format!("\\d\\arquivo numero {i}");
        m.insert(c.clone(), Some(e.ler(&c).expect("ler")));
    }
    for p in ["\\nova", "\\nova\\dentro", "\\nova\\cheia"] {
        e.criar(p, true).expect("criar pasta");
        m.insert(p.into(), None);
    }
    let (mut quedas, mut perdidas) = (0, 0);
    for i in 0..600 {
        e.agora = 134_000_000_000_000_000 + i * 10_000_000;
        // A operação feita sem corte, para saber o que ela muda.
        let mut depois = m.clone();
        let arquivos: Vec<String> = m.iter().filter(|x| x.1.is_some()).map(|x| x.0.clone()).collect();
        let alvo = arquivos[sorte(arquivos.len())].clone();
        type Op = Box<dyn Fn(&mut Escrita<Imagem>) -> Result<(), Falha>>;
        let (por_cima, op): (bool, Op) = match sorte(10) {
            0..=4 => {
                let pasta = ["", "\\nova", "\\nova\\dentro", "\\nova\\cheia", "\\nova\\cheia", "\\d"][sorte(6)];
                let nome = format!("{pasta}\\{} {i}", ["ação", "Um nome bem mais comprido que os outros", "x"][sorte(3)]);
                depois.insert(nome.clone(), Some(Vec::new()));
                (false, Box::new(move |e| e.criar(&nome, false).map(|_| ())))
            }
            5..=7 => {
                let v = depois.get_mut(&alvo).unwrap().as_mut().unwrap();
                let pos = sorte(v.len() + 3000);
                let maior = [300, 5000, 60000][sorte(3)];
                let b: Vec<u8> = (0..1 + sorte(maior)).map(|_| sorte(256) as u8).collect();
                let por_cima = pos < v.len();
                v.resize(v.len().max(pos + b.len()), 0);
                v[pos..pos + b.len()].copy_from_slice(&b);
                (por_cima, Box::new(move |e| e.gravar(&alvo, pos as u64, &b)))
            }
            8 => {
                let v = depois.get_mut(&alvo).unwrap().as_mut().unwrap();
                let n = sorte(v.len() + 5000);
                v.resize(n, 0);
                (false, Box::new(move |e| e.redimensionar(&alvo, n as u64)))
            }
            _ => {
                depois.remove(&alvo);
                (false, Box::new(move |e| e.apagar(&alvo)))
            }
        };
        if cortar == "1" && !por_cima && sorte(4) == 0 {
            let b = e.fechar().map_err(|e| e.0).expect("fechar").b;
            // A abertura grava poucos setores; o corte pode cair nela ou na operação.
            let corte = sorte(120);
            let r = match Escrita::abrir(Imagem { b, resta: corte }, 1024) {
                Err((_, d)) => (false, d.b),
                Ok(mut c) => {
                    let feito = op(&mut c).is_ok();
                    match c.fechar() {
                        Ok(d) => (feito, d.b),
                        Err((_, d)) => (feito, d.b),
                    }
                }
            };
            quedas += 1;
            e = abrir(r.1, usize::MAX);
            e.agora = 134_000_000_000_000_000 + i * 10_000_000;
            // Uma queda depois do aviso ainda pode ter valido: vale o que o volume disser.
            let valeu = r.0 || match m.keys().find(|c| !depois.contains_key(*c)) {
                Some(apagado) => e.procurar(apagado).is_err(),
                None => depois.iter().all(|(c, v)| v.as_ref().is_none_or(|v| e.ler(c).as_ref() == Ok(v))),
            };
            perdidas += usize::from(!valeu);
            if valeu {
                m = depois;
            }
            continue;
        }
        op(&mut e).unwrap_or_else(|f| panic!("operação {i}: {f:?}"));
        m = depois;
    }
    println!("{quedas} quedas, {perdidas} antes de valer; {} itens", m.len());
    let livres = e.livres();
    std::fs::write(saida, e.fechar().map_err(|e| e.0).expect("fechar").b).expect("gravar a imagem");
    let mut s = std::io::BufWriter::new(std::fs::File::create(format!("{saida}.certo")).expect("criar"));
    for (c, b) in &m {
        writeln!(s, "{} {}", b.as_ref().map_or(-1, |b| b.len() as i64), c.replace('\\', "/")).expect("escrever");
        s.write_all(b.as_deref().unwrap_or_default()).expect("escrever");
    }
    writeln!(s, "{livres} livres").expect("escrever");
}
