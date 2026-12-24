//! Muda um volume NTFS com o nosso código, para outro programa conferir. Só arquivos comuns.
//!
//! `ntfs_gravar <imagem> <saída> <semente> <cortar>`: grava a imagem mudada em `<saída>` e o que
//! ela deve ter em `<saída>.certo` (tamanho, caminho e conteúdo, em seguida). Com `cortar` igual a
//! 1, o volume passa por quedas simuladas em pontos sorteados, seguidas da recuperação.

use basculante_comum::cache::{Disco, FalhaDeDisco};
use basculante_comum::ntfs::gravar::ESPARSO;
use basculante_comum::ntfs::COMPRIMIDO;
use basculante_comum::volume::{Falha, Hora, Volume, ARQUIVO, OCULTO, PASTA};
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

type V = Volume<Imagem>;

fn hora(i: u32) -> Hora {
    Hora { ano: 2026, mes: 12, dia: 24, hora: 8, minuto: (i / 60 % 60) as u8, segundo: (i % 60) as u8 }
}
fn abrir(b: Vec<u8>, i: u32) -> V {
    let mut v = Volume::montar(Imagem { b, resta: usize::MAX }, 1024).map_err(|e| e.0).expect("montar");
    assert!(!v.so_leitura(), "volume recusado");
    v.agora = hora(i);
    v
}
fn com<T>(v: &mut V, c: &str, f: impl FnOnce(&mut V, u32) -> Result<T, Falha>) -> Result<T, Falha> {
    let n = v.abrir(c)?;
    let r = f(v, n);
    v.fechar(n)?;
    r
}
fn criar(v: &mut V, c: &str, atributos: u16) -> Result<(), Falha> {
    let n = v.criar(c, atributos)?;
    v.fechar(n)
}
fn ler(v: &mut V, c: &str) -> Result<Vec<u8>, Falha> {
    com(v, c, |v, n| {
        let mut b = vec![0; v.item(n).tamanho as usize];
        let lidos = v.ler(n, 0, &mut b)?;
        b.truncate(lidos);
        Ok(b)
    })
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
    let imagem = std::fs::read(onde).expect("ler a imagem");
    let grupo = 512 * u64::from(imagem[13]);
    let mut e = abrir(imagem, 0);
    for velho in ["\\a.txt", "\\nome comprido.txt"] {
        m.insert(velho.into(), Some(ler(&mut e, velho).expect("ler")));
    }
    for i in 0..100 {
        let c = format!("\\d\\arquivo numero {i}");
        m.insert(c.clone(), Some(ler(&mut e, &c).expect("ler")));
    }
    for p in ["\\nova", "\\nova\\dentro", "\\nova\\cheia"] {
        criar(&mut e, p, PASTA).expect("criar pasta");
        m.insert(p.into(), None);
    }
    let (mut quedas, mut perdidas) = (0, 0);
    for i in 0..600 {
        e.agora = hora(i);
        // A operação feita sem corte, para saber o que ela muda.
        let mut depois = m.clone();
        let arquivos: Vec<String> = m.iter().filter(|x| x.1.is_some()).map(|x| x.0.clone()).collect();
        let alvo = arquivos[sorte(arquivos.len())].clone();
        type Op = Box<dyn Fn(&mut V) -> Result<(), Falha>>;
        let (por_cima, op): (bool, Op) = match sorte(13) {
            0..=4 => {
                let pasta = ["", "\\nova", "\\nova\\dentro", "\\nova\\cheia", "\\nova\\cheia", "\\d"][sorte(6)];
                let nome = format!("{pasta}\\{} {i}", ["ação", "Um nome bem mais comprido que os outros", "x"][sorte(3)]);
                depois.insert(nome.clone(), Some(Vec::new()));
                (false, Box::new(move |e| criar(e, &nome, ARQUIVO)))
            }
            5..=7 => {
                let v = depois.get_mut(&alvo).unwrap().as_mut().unwrap();
                let pos = sorte(v.len() + 3000);
                let maior = [300, 5000, 60000][sorte(3)];
                let b: Vec<u8> = (0..1 + sorte(maior)).map(|_| sorte(256) as u8).collect();
                let por_cima = pos < v.len();
                v.resize(v.len().max(pos + b.len()), 0);
                v[pos..pos + b.len()].copy_from_slice(&b);
                (por_cima, Box::new(move |e| com(e, &alvo, |e, n| e.gravar(n, pos as u64, &b))))
            }
            8 => {
                let v = depois.get_mut(&alvo).unwrap().as_mut().unwrap();
                let n = sorte(v.len() + 5000);
                v.resize(n, 0);
                (false, Box::new(move |e| com(e, &alvo, |e, a| e.definir_tamanho(a, n as u64))))
            }
            9 => {
                let para = format!("{}\\movido {i}", ["", "\\nova", "\\d"][sorte(3)]);
                let v = depois.remove(&alvo).unwrap();
                depois.insert(para.clone(), v);
                (false, Box::new(move |e| com(e, &alvo, |e, n| e.renomear(n, &para, false))))
            }
            10 | 11 => {
                // Os grupos de 8 KiB não aceitam compressão.
                let qual = [ESPARSO, COMPRIMIDO, 0][sorte(3)];
                (true, Box::new(move |e| com(e, &alvo, |e, n| match qual {
                    0 => e.mudar_atributos(n, ARQUIVO | OCULTO),
                    _ => match e.especial(n, qual) {
                        Err(Falha::Parametro | Falha::SemAcesso) => Ok(()),
                        r => r,
                    },
                })))
            }
            _ => {
                depois.remove(&alvo);
                (false, Box::new(move |e| com(e, &alvo, |e, n| e.apagar(n))))
            }
        };
        if cortar == "1" && !por_cima && sorte(4) == 0 {
            e.descarregar().expect("descarregar");
            let mut d = e.largar();
            // A abertura grava poucos setores; o corte pode cair nela ou na operação.
            d.resta = sorte(120);
            let mut c = Volume::montar(d, 1024).map_err(|e| e.0).expect("montar");
            c.agora = hora(i);
            let feito = op(&mut c).is_ok() && c.descarregar().is_ok();
            quedas += 1;
            e = abrir(c.largar().b, i);
            // Uma queda depois do aviso ainda pode ter valido: vale o que o volume disser.
            let valeu = feito || match m.keys().find(|c| !depois.contains_key(*c)) {
                Some(apagado) => ler(&mut e, apagado).is_err(),
                None => depois.iter().all(|(c, v)| v.as_ref().is_none_or(|v| ler(&mut e, c).as_ref() == Ok(v))),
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
    e.descarregar().expect("descarregar");
    let livres = e.espaco().0 / grupo;
    std::fs::write(saida, e.largar().b).expect("gravar a imagem");
    let mut s = std::io::BufWriter::new(std::fs::File::create(format!("{saida}.certo")).expect("criar"));
    for (c, b) in &m {
        writeln!(s, "{} {}", b.as_ref().map_or(-1, |b| b.len() as i64), c.replace('\\', "/")).expect("escrever");
        s.write_all(b.as_deref().unwrap_or_default()).expect("escrever");
    }
    // Numa linha só dela: o último arquivo pode não terminar em quebra de linha.
    writeln!(s, "\n{livres} livres").expect("escrever");
}
