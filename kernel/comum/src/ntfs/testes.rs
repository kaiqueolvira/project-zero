//! Prova da gravação em NTFS em um volume montado aqui mesmo, só na memória.
//!
//! `conferir_volume` não usa o que a gravação usa para se decidir: refaz os mapas a partir dos
//! registros e exige que batam com os do disco.

use super::gravar::*;
use super::*;
use crate::cache::FalhaDeDisco;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};

/// Um disco que anota cada setor gravado e cada barreira.
#[derive(Clone)]
struct Fita {
    b: Vec<u8>,
    ops: Vec<Option<(u64, [u8; 512])>>,
}

impl Disco for Fita {
    fn ler(&mut self, setor: u64, b: &mut [u8]) -> Result<(), FalhaDeDisco> {
        let i = setor as usize * 512;
        b.copy_from_slice(self.b.get(i..i + b.len()).ok_or(FalhaDeDisco)?);
        Ok(())
    }
    fn gravar(&mut self, setor: u64, b: &[u8]) -> Result<(), FalhaDeDisco> {
        let i = setor as usize * 512;
        self.b.get_mut(i..i + b.len()).ok_or(FalhaDeDisco)?.copy_from_slice(b);
        self.ops.extend((setor..).zip(b.as_chunks().0).map(|(s, b)| Some((s, *b))));
        Ok(())
    }
    fn barreira(&mut self) -> Result<(), FalhaDeDisco> {
        self.ops.push(None);
        Ok(())
    }
    fn setores(&self) -> u64 {
        self.b.len() as u64 / 512
    }
}

type Arvore = BTreeMap<String, Option<Vec<u8>>>;

struct Sorte(u64);
impl Sorte {
    fn ate(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 8) as usize % n
    }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.ate(256) as u8).collect()
    }
}

fn abrir(b: Vec<u8>) -> Result<Escrita<Fita>, Falha> {
    Escrita::abrir(Fita { b, ops: Vec::new() }, 256).map_err(|e| e.0)
}

fn fechar(e: Escrita<Fita>) -> Vec<u8> {
    e.fechar().map_err(|e| e.0).expect("fechar").b
}

/// Confere o volume inteiro e devolve o que há nele.
fn conferir_volume(b: &[u8]) -> Arvore {
    let mut c = Cache::novo(Fita { b: b.to_vec(), ops: Vec::new() }, 4096);
    let n = Ntfs::montar(&mut c, b.first_chunk().expect("setor")).expect("montar");
    let mut mapa = n.conteudo(&mut c, MAPA).expect("mapa");
    let mapa = n.tudo(&mut c, &mut mapa).expect("mapa");
    let r0 = n.ler_registro(&mut c, 0, false).expect("registro 0");
    let mut usados = n.atributo(&mut c, 0, &r0, 0xb0, &[]).expect("usados").expect("usados");
    let usados = n.tudo(&mut c, &mut usados).expect("usados");
    let (mut grupos, mut elos) = (vec![false; n.grupos as usize], BTreeMap::new());
    let total = (n.tabela.valido / n.registro as u64) as u32;
    for i in 0..total {
        let mut b = vec![0; n.registro];
        n.ler_trechos_do_disco(&mut c, &n.tabela.trechos, u64::from(i) * n.registro as u64, &mut b).expect("ler");
        conferir(&mut b, b"FILE").unwrap_or_else(|_| panic!("registro {i} rasgado"));
        let em_uso = b[0x16] & 1 != 0;
        assert_eq!(em_uso, usados[i as usize / 8] & 1 << (i % 8) != 0, "mapa de registros, {i}");
        if !em_uso {
            continue;
        }
        let r = Registro(b);
        for p in r.pedacos().expect("pedaços") {
            if p.b[8] != 0 {
                let t = n.trechos(&p).expect("trechos");
                assert_eq!(n64(&p.b, 0x28).unwrap(), t.iter().map(|t| t.quantos).sum::<u64>() * n.grupo);
                for t in t {
                    for g in t.lugar.expect("sem buracos")..t.lugar.unwrap() + t.quantos {
                        assert!(!core::mem::replace(&mut grupos[g as usize], true), "grupo {g} de dois donos ({i})");
                    }
                }
            }
        }
        elos.insert(i, (n16(&r.0, 0x10).unwrap(), n16(&r.0, 0x12).unwrap(), 0));
    }
    for (g, uso) in grupos.iter().enumerate() {
        assert_eq!(*uso, mapa[g / 8] & 1 << (g % 8) != 0, "mapa de grupos, {g}");
    }
    let mut copia = n.conteudo(&mut c, 1).expect("cópia");
    let copia = n.tudo(&mut c, &mut copia).expect("cópia");
    let mut original = vec![0; copia.len()];
    n.ler_trechos_do_disco(&mut c, &n.tabela.trechos, 0, &mut original).expect("ler");
    assert!(copia == original, "a cópia da tabela difere");
    let mut v = Arvore::new();
    let mut pastas = vec![(RAIZ, String::new())];
    while let Some((p, caminho)) = pastas.pop() {
        let (raiz, mut blocos) = n.indice(&mut c, p).expect("índice");
        let mut vistos = BTreeSet::new();
        let mut nomes = Vec::new();
        ver_galho(&n, &mut c, &raiz[16..], &mut blocos, &mut vistos, &mut nomes, true);
        let nome: Vec<u16> = "$I30".encode_utf16().collect();
        let r = n.ler_registro(&mut c, p, false).unwrap();
        let mut em_uso = 0;
        if let Some(mut m) = n.atributo(&mut c, p, &r, 0xb0, &nome).unwrap() {
            em_uso = n.tudo(&mut c, &mut m).unwrap().iter().map(|x| x.count_ones() as usize).sum();
        }
        assert_eq!(em_uso, vistos.len(), "blocos de {caminho}");
        let grande = |x: &Vec<u16>| x.iter().map(|c| n.maiusculas[usize::from(*c)]).collect::<Vec<_>>();
        assert!(nomes.is_sorted_by(|a, b| grande(&a.0) < grande(&b.0)), "fora de ordem em {caminho}");
        for (nome, vez, mut item) in nomes {
            let c2 = format!("{caminho}\\{}", String::from_utf16(&nome).unwrap());
            let elo = elos.get_mut(&item.primeiro).unwrap_or_else(|| panic!("{c2} aponta para registro solto"));
            assert_eq!(elo.0, vez, "vez de {c2}");
            elo.2 += 1;
            let na_pasta = item.tamanho;
            // Achar pelo nome precisa dar no mesmo lugar.
            let achado = n.achar(&mut c, p, &nome).unwrap().expect("achar");
            assert_eq!(achado.primeiro, item.primeiro);
            let numero = item.primeiro;
            let d = n.abrir_item(&mut c, &mut item).expect("abrir");
            v.insert(c2.clone(), d.map(|mut d| {
                assert_eq!(d.tamanho, na_pasta, "tamanho de {c2}");
                n.tudo(&mut c, &mut d).expect("ler")
            }));
            if item.pasta() {
                pastas.push((numero, c2));
            }
        }
    }
    for (i, e) in elos.iter().filter(|e| *e.0 >= PRIMEIRO_COMUM) {
        assert!(e.1 == e.2 && e.2 > 0, "registro {i}: {} nomes, mas diz {}", e.2, e.1);
    }
    v
}

fn ver_galho(
    n: &Ntfs, c: &mut Cache<Fita>, b: &[u8], blocos: &mut Option<Dados>, vistos: &mut BTreeSet<u64>,
    v: &mut Vec<(Vec<u16>, usize, Item)>, raiz: bool,
) {
    let e = entradas(b).expect("entradas");
    assert!(raiz || e.len() > 1, "bloco sem nomes");
    for e in e {
        if let Some(q) = e.abaixo {
            assert!(vistos.insert(q), "bloco repetido");
            let b = n.bloco_de_nomes(c, blocos, q).expect("bloco");
            ver_galho(n, c, &b[24..], blocos, vistos, v, false);
        }
        if !e.chave.is_empty() {
            let i = e.item().unwrap();
            // A vez fica antes da chave, que é o que `Entrada` guarda.
            let r = (e.chave.as_ptr() as usize) - (b.as_ptr() as usize) - 16;
            v.push((e.nome().unwrap(), n16(b, r + 6).unwrap(), i));
        }
    }
}

fn mudar_ao_acaso(e: &mut Escrita<Fita>, m: &mut Arvore, s: &mut Sorte) -> String {
    e.agora += 10_000_000;
    let pastas: Vec<String> =
        m.iter().filter(|x| x.1.is_none()).map(|x| x.0.clone()).chain([String::new()]).collect();
    let arquivos: Vec<String> = m.iter().filter(|x| x.1.is_some()).map(|x| x.0.clone()).collect();
    let qual = if arquivos.is_empty() { 0 } else { s.ate(10) };
    let alvo = if arquivos.is_empty() { String::new() } else { arquivos[s.ate(arquivos.len())].clone() };
    match qual {
        0..=3 => {
            let tam = 1 + s.ate(60);
            let nome = format!("{}\\{}{}", pastas[s.ate(pastas.len())], "ação".repeat(tam / 4), s.ate(1 << 30));
            let pasta = s.ate(8) == 0;
            e.criar(&nome, pasta).expect("criar");
            m.insert(nome.clone(), if pasta { None } else { Some(Vec::new()) });
            format!("criar {nome}")
        }
        4..=6 => {
            let v = m.get_mut(&alvo).unwrap().as_mut().unwrap();
            let pos = s.ate(v.len() + 2000);
            let n = 1 + [s.ate(200), s.ate(9000), s.ate(40000)][s.ate(3)];
            let b = s.bytes(n);
            e.gravar(&alvo, pos as u64, &b).expect("gravar");
            v.resize(v.len().max(pos + b.len()), 0);
            v[pos..pos + b.len()].copy_from_slice(&b);
            format!("gravar {alvo} {pos} {}", b.len())
        }
        7 => {
            let v = m.get_mut(&alvo).unwrap().as_mut().unwrap();
            let n = [0, s.ate(v.len() + 1), s.ate(v.len() + 20000)][s.ate(3)];
            e.redimensionar(&alvo, n as u64).expect("redimensionar");
            v.resize(n, 0);
            format!("redimensionar {alvo} {n}")
        }
        _ => {
            e.apagar(&alvo).expect("apagar");
            m.remove(&alvo);
            format!("apagar {alvo}")
        }
    }
}

const FORMATOS: [(usize, usize); 3] = [(4096, 1024), (512, 1024), (8192, 4096)];

#[test]
fn trechos_vao_e_voltam() {
    let t = |comeco, quantos, lugar| Trecho { comeco, quantos, lugar };
    let v = [t(0, 1, Some(127)), t(1, 128, Some(0)), t(129, 300, None), t(429, 32768, Some(70000)), t(33197, 5, Some(69000))];
    let volta = ler_trechos(&escrever_trechos(&v), 0, 1 << 30).unwrap();
    assert_eq!(format!("{v:?}"), format!("{volta:?}"));
}

#[test]
fn volume_novo_abre_e_fecha_igual() {
    for (g, r) in FORMATOS {
        let v = formatar_para_teste(g, r);
        assert!(conferir_volume(&v).is_empty());
        let mut e = abrir(v.clone()).unwrap();
        assert_eq!(e.procurar("\\nada").err(), Some(Falha::NaoExiste));
        assert!(fechar(e) == v);
    }
}

#[test]
fn sorteio_igual_ao_modelo() {
    for (i, (g, r)) in FORMATOS.into_iter().enumerate() {
        let mut s = Sorte(77 + i as u64);
        let mut m = Arvore::new();
        let mut v = formatar_para_teste(g, r);
        let livres = abrir(v.clone()).unwrap().livres();
        for _ in 0..12 {
            let mut e = abrir(v).unwrap();
            for _ in 0..25 {
                mudar_ao_acaso(&mut e, &mut m, &mut s);
            }
            v = fechar(e);
            assert!(conferir_volume(&v) == m);
        }
        // Apagar tudo devolve o espaço, menos o que a tabela de registros cresceu.
        let mut e = abrir(v).unwrap();
        for c in m.keys().rev() {
            e.apagar(c).unwrap();
        }
        assert!(livres - e.livres() <= (64 * r / g) as u32 + 4, "{livres} {}", e.livres());
        assert!(conferir_volume(&fechar(e)).is_empty());
    }
}

#[test]
fn pasta_com_muitos_nomes() {
    for (g, r) in FORMATOS {
        let mut e = abrir(formatar_para_teste(g, r)).unwrap();
        let mut s = Sorte(5);
        let mut nomes: Vec<String> = (0..500).map(|i| format!("\\p\\arquivo de nome comprido {}", i * 7919 % 1000)).collect();
        e.criar("\\p", true).unwrap();
        for n in &nomes {
            e.criar(n, false).unwrap();
        }
        assert_eq!(e.criar(&nomes[3].to_uppercase(), false), Err(Falha::JaExiste));
        assert_eq!(e.apagar("\\p"), Err(Falha::NaoVazia));
        let mut v = fechar(e);
        assert_eq!(conferir_volume(&v).len(), 501);
        while !nomes.is_empty() {
            let mut e = abrir(v).unwrap();
            for _ in 0..100 {
                e.apagar(&nomes.swap_remove(s.ate(nomes.len()))).unwrap();
            }
            v = fechar(e);
            assert_eq!(conferir_volume(&v).len(), nomes.len() + 1);
        }
        let mut e = abrir(v).unwrap();
        e.apagar("\\p").unwrap();
        assert!(conferir_volume(&fechar(e)).is_empty());
    }
}

/// Corta a energia depois de cada setor gravado. Entre duas barreiras o disco pode gravar em
/// qualquer ordem: em cada ponto também se perde um sorteio dos setores ainda não garantidos.
#[test]
fn corte_em_cada_gravacao() {
    for (i, (g, r)) in FORMATOS.into_iter().enumerate() {
        let mut s = Sorte(1234 + i as u64);
        let mut m = Arvore::new();
        let mut e = abrir(formatar_para_teste(g, r)).unwrap();
        // Uma pasta perto de se dividir, para os cortes passarem por aí também.
        for i in 0..30 {
            let n = format!("\\inicial com nome comprido {i}");
            e.criar(&n, false).unwrap();
            m.insert(n, Some(Vec::new()));
        }
        let mut cortes = 0;
        for _ in 0..8 {
            // Aberto e fechado a cada mudança: os cortes pegam também a abertura e o fim.
            let antes_b = fechar(e);
            let antes = m.clone();
            e = abrir(antes_b.clone()).unwrap();
            let feito = mudar_ao_acaso(&mut e, &mut m, &mut s);
            let d = e.fechar().map_err(|e| e.0).unwrap();
            let mut firme = antes_b;
            let mut soltos: Vec<(u64, [u8; 512])> = Vec::new();
            // Quase todos os cortes voltam a um de dois volumes: cada um só é conferido uma vez.
            let mut vistos: Vec<Vec<u8>> = Vec::new();
            let por = |b: &mut Vec<u8>, x: &(u64, [u8; 512])| b[x.0 as usize * 512..][..512].copy_from_slice(&x.1);
            // Limpar o diário são centenas de setores iguais: basta uma amostra deles.
            for (k, op) in d.ops.iter().enumerate() {
                match op {
                    None => soltos.drain(..).for_each(|x| por(&mut firme, &x)),
                    Some(x) => soltos.push(*x),
                }
                if op.is_some_and(|x| x.1 == [0xff; 512]) && k % 16 != 0 {
                    continue;
                }
                for sorteado in [false, true] {
                    let mut b = firme.clone();
                    soltos.iter().filter(|_| !sorteado || s.ate(2) == 0).for_each(|x| por(&mut b, x));
                    let e = abrir(b).unwrap_or_else(|e| panic!("{feito}, corte {k}: {e:?}"));
                    cortes += 1;
                    let b = fechar(e);
                    if vistos.contains(&b) {
                        continue;
                    }
                    let agora = conferir_volume(&b);
                    vistos.truncate(3);
                    vistos.insert(0, b);
                    // O que já existia pode ficar com parte velha e parte nova; o resto, não.
                    let misto = |a: &Arvore| {
                        agora.len() == a.len() && agora.iter().all(|(c, v)| match (v, a.get(c), m.get(c)) {
                            (Some(v), Some(Some(a)), Some(Some(d))) => {
                                v.len() == a.len() && v.iter().enumerate().all(|(i, x)| *x == a[i] || d.get(i) == Some(x))
                            }
                            (v, Some(a), _) => v == a,
                            _ => false,
                        })
                    };
                    assert!(agora == m || misto(&antes), "{feito}, corte {k}");
                }
            }
            e = abrir(d.b).unwrap();
        }
        assert!(cortes > 500, "{cortes}");
    }
}

#[test]
fn recusa_o_que_nao_e_seguro() {
    let v = formatar_para_teste(4096, 1024);
    // O diário de outro sistema, em qualquer uma das metades.
    let d = v.windows(4096).step_by(4096).position(|x| x.iter().all(|x| *x == 0xff)).unwrap() * 4096;
    for i in [0, (1 << 20) - 1] {
        let mut b = v.clone();
        b[d + i] = 0;
        assert_eq!(abrir(b).err(), Some(Falha::SoLeitura));
    }
    // Queda nossa e depois alguém mexeu: a cópia não pode ser aplicada.
    let mut e = abrir(v.clone()).unwrap();
    e.criar("\\um", false).unwrap();
    let ops = e.fechar().map_err(|e| e.0).unwrap().ops;
    // O segundo aviso é o que diz que a cópia vale.
    let aviso = ops.iter().flatten().filter(|x| x.0 == (d as u64 + (1 << 19)) / 512).nth(1).unwrap();
    let ate = ops.iter().position(|x| x.as_ref() == Some(aviso)).unwrap();
    let mut b = v.clone();
    ops[..=ate].iter().flatten().for_each(|x| b[x.0 as usize * 512..][..512].copy_from_slice(&x.1));
    let e = abrir(b.clone()).unwrap();
    assert!(e.recuperado);
    assert_eq!(conferir_volume(&fechar(e)).len(), 1);
    // Um setor que a mudança também troca, com outro conteúdo.
    let alvo = ops[ate + 1..].iter().flatten().next().unwrap().0 as usize * 512;
    b[alvo + 100] ^= 1;
    let antes = b.clone();
    match Escrita::abrir(Fita { b, ops: Vec::new() }, 256) {
        Err((f, d)) => assert!(f == Falha::SoLeitura && d.b == antes && d.ops.is_empty()),
        Ok(_) => panic!("aplicou por cima do que outro mudou"),
    }
}

#[test]
fn volume_cheio_continua_inteiro() {
    let mut e = abrir(formatar_para_teste(4096, 1024)).unwrap();
    e.criar("\\a", false).unwrap();
    let mut n = 0u64;
    let b = vec![7; 100_000];
    let erro = loop {
        match e.gravar("\\a", n, &b) {
            Ok(()) => n += b.len() as u64,
            Err(f) => break f,
        }
    };
    assert_eq!(erro, Falha::Cheio);
    e.criar("\\b", false).unwrap();
    let v = conferir_volume(&fechar(e));
    assert_eq!(v["\\a"].as_ref().unwrap().len() as u64, n);
    assert!(v.contains_key("\\b") && !v.contains_key(&"\\c".to_string()));
}
