//! Prova da gravação em NTFS em um volume montado aqui mesmo, só na memória.
//!
//! `conferir_volume` não usa o que a gravação usa para se decidir: refaz os mapas a partir dos
//! registros e exige que batam com os do disco.

use super::gravar::{escrever_trechos, formatar_para_teste, ESPARSO};
use super::*;
use crate::cache::FalhaDeDisco;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
extern crate std;
use crate::volume::{Hora, Volume};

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

type V = Volume<Fita>;

fn abrir(b: Vec<u8>) -> V {
    let mut v = Volume::montar(Fita { b, ops: Vec::new() }, 256).map_err(|e| e.0).expect("montar");
    v.agora = Hora { ano: 2026, mes: 12, dia: 24, hora: 8, minuto: 30, segundo: 0 };
    v
}

fn fechar_fita(mut v: V) -> Fita {
    v.descarregar().expect("descarregar");
    v.largar()
}

fn fechar(v: V) -> Vec<u8> {
    fechar_fita(v).b
}

fn com<T>(v: &mut V, caminho: &str, f: impl FnOnce(&mut V, u32) -> Result<T, Falha>) -> Result<T, Falha> {
    let n = v.abrir(caminho)?;
    let r = f(v, n);
    v.fechar(n)?;
    r
}
fn criar(v: &mut V, caminho: &str, pasta: bool) -> Result<(), Falha> {
    let n = v.criar(caminho, if pasta { PASTA } else { ARQUIVO })?;
    v.fechar(n)
}
fn gravar(v: &mut V, caminho: &str, pos: u64, b: &[u8]) -> Result<(), Falha> {
    com(v, caminho, |v, n| v.gravar(n, pos, b))
}
fn apagar(v: &mut V, caminho: &str) -> Result<(), Falha> {
    com(v, caminho, |v, n| v.apagar(n))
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
        let base = n64(&r.0, 0x20).unwrap() as u32;
        let dividido = base != 0 || r.pedacos().unwrap().iter().any(|p| p.tipo == LISTA);
        for p in r.pedacos().expect("pedaços") {
            if p.b[8] != 0 {
                let t = n.trechos(&p).expect("trechos");
                if !dividido {
                    assert_eq!(n64(p.b, 0x28).unwrap(), t.iter().map(|t| t.quantos).sum::<u64>() * n.grupo);
                }
                for t in t.iter().filter(|t| t.lugar.is_some()) {
                    for g in t.lugar.unwrap()..t.lugar.unwrap() + t.quantos {
                        assert!(!core::mem::replace(&mut grupos[g as usize], true), "grupo {g} de dois donos ({i})");
                    }
                }
            }
        }
        if base != 0 {
            let b = n.ler_registro(&mut c, base, false).expect("dono da continuação");
            let l = n.lista(&mut c, &b, CONTEUDO, &[]).expect("lista").expect("lista");
            assert!(l.iter().any(|x| x.0 == i), "continuação {i} fora da lista");
            continue;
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
            let atributos = item.atributos;
            let d = n.abrir_item(&mut c, &mut item).expect("abrir");
            assert_eq!(item.atributos, atributos, "atributos de {c2}");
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
            let i = e.item(0).unwrap();
            // A vez fica antes da chave, que é o que `Entrada` guarda.
            let r = (e.chave.as_ptr() as usize) - (b.as_ptr() as usize) - 16;
            v.push((e.nome().unwrap(), n16(b, r + 6).unwrap(), i));
        }
    }
}

fn mudar_ao_acaso(e: &mut V, m: &mut Arvore, s: &mut Sorte) -> String {
    e.agora.segundo = s.ate(60) as u8;
    let pastas: Vec<String> =
        m.iter().filter(|x| x.1.is_none()).map(|x| x.0.clone()).chain([String::new()]).collect();
    let arquivos: Vec<String> = m.iter().filter(|x| x.1.is_some()).map(|x| x.0.clone()).collect();
    let qual = if arquivos.is_empty() { 0 } else { s.ate(14) };
    let alvo = if arquivos.is_empty() { String::new() } else { arquivos[s.ate(arquivos.len())].clone() };
    let novo_nome = |s: &mut Sorte| {
        let tam = 1 + s.ate(60);
        format!("{}\\{}{}", pastas[s.ate(pastas.len())], "ação".repeat(tam / 4), s.ate(1 << 30))
    };
    match qual {
        0..=3 => {
            let nome = novo_nome(s);
            let pasta = s.ate(8) == 0;
            criar(e, &nome, pasta).expect("criar");
            m.insert(nome.clone(), if pasta { None } else { Some(Vec::new()) });
            format!("criar {nome}")
        }
        4..=6 => {
            let v = m.get_mut(&alvo).unwrap().as_mut().unwrap();
            let folga = [2000, 90_000][s.ate(2)];
            let pos = s.ate(v.len() + folga);
            let n = 1 + [s.ate(200), s.ate(9000), s.ate(40000)][s.ate(3)];
            let b = if s.ate(5) == 0 { vec![0; n] } else { s.bytes(n) };
            gravar(e, &alvo, pos as u64, &b).unwrap_or_else(|f| panic!("gravar {alvo} em {pos}, {n}: {f:?}"));
            v.resize(v.len().max(pos + b.len()), 0);
            v[pos..pos + b.len()].copy_from_slice(&b);
            format!("gravar {alvo} {pos} {}", b.len())
        }
        7 => {
            let v = m.get_mut(&alvo).unwrap().as_mut().unwrap();
            let n = [0, s.ate(v.len() + 1), s.ate(v.len() + 20000)][s.ate(3)];
            com(e, &alvo, |e, i| e.definir_tamanho(i, n as u64)).expect("redimensionar");
            v.resize(n, 0);
            format!("redimensionar {alvo} {n}")
        }
        8 | 9 => {
            apagar(e, &alvo).expect("apagar");
            m.remove(&alvo);
            format!("apagar {alvo}")
        }
        10 | 11 => {
            // Às vezes por cima de outro.
            let outro = arquivos[s.ate(arquivos.len())].clone();
            let para = if s.ate(3) == 0 && outro != alvo { outro } else { novo_nome(s) };
            com(e, &alvo, |e, i| e.renomear(i, &para, true)).expect("renomear");
            let v = m.remove(&alvo).unwrap();
            m.insert(para.clone(), v);
            format!("mover {alvo} para {para}")
        }
        12 => {
            let a = [ARQUIVO, ARQUIVO | OCULTO, SISTEMA][s.ate(3)];
            com(e, &alvo, |e, i| e.mudar_atributos(i, a)).expect("atributos");
            format!("atributos de {alvo}")
        }
        _ => {
            // Grupos grandes não aceitam compressão.
            let qual = [ESPARSO, COMPRIMIDO][s.ate(2)];
            match com(e, &alvo, |e, i| e.especial(i, qual)) {
                Ok(()) | Err(Falha::Parametro) | Err(Falha::SemAcesso) => {}
                Err(f) => panic!("especial: {f:?}"),
            }
            format!("especial {alvo} {qual}")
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
        let mut e = abrir(v.clone());
        assert_eq!(e.abrir("\\nada").err(), Some(Falha::NaoExiste));
        assert!(fechar(e) == v);
    }
}

#[test]
fn sorteio_igual_ao_modelo() {
    for (i, (g, r)) in FORMATOS.into_iter().enumerate() {
        let mut s = Sorte(77 + i as u64);
        let mut m = Arvore::new();
        let mut v = formatar_para_teste(g, r);
        let livres = abrir(v.clone()).espaco().0 / g as u64;
        for _ in 0..12 {
            let mut e = abrir(v);
            for _ in 0..25 {
                // Só aparece se o teste falhar.
                std::println!("{}", mudar_ao_acaso(&mut e, &mut m, &mut s));
            }
            v = fechar(e);
            assert!(conferir_volume(&v) == m);
        }
        // Apagar tudo devolve o espaço, menos o que a tabela de registros cresceu.
        let mut e = abrir(v);
        for c in m.keys().rev() {
            apagar(&mut e, c).unwrap();
        }
        assert!(livres - e.espaco().0 / g as u64 <= (64 * r / g) as u64 + 4, "{livres} {}", e.espaco().0);
        assert!(conferir_volume(&fechar(e)).is_empty());
    }
}

#[test]
fn pasta_com_muitos_nomes() {
    for (g, r) in FORMATOS {
        let mut e = abrir(formatar_para_teste(g, r));
        let mut s = Sorte(5);
        let mut nomes: Vec<String> = (0..500).map(|i| format!("\\p\\arquivo de nome comprido {}", i * 7919 % 1000)).collect();
        criar(&mut e, "\\p", true).unwrap();
        for n in &nomes {
            criar(&mut e, n, false).unwrap();
        }
        assert_eq!(criar(&mut e, &nomes[3].to_uppercase(), false), Err(Falha::JaExiste));
        assert_eq!(apagar(&mut e, "\\p"), Err(Falha::NaoVazia));
        let mut v = fechar(e);
        assert_eq!(conferir_volume(&v).len(), 501);
        while !nomes.is_empty() {
            let mut e = abrir(v);
            for _ in 0..100 {
                apagar(&mut e, &nomes.swap_remove(s.ate(nomes.len()))).unwrap();
            }
            v = fechar(e);
            assert_eq!(conferir_volume(&v).len(), nomes.len() + 1);
        }
        let mut e = abrir(v);
        apagar(&mut e, "\\p").unwrap();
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
        let mut e = abrir(formatar_para_teste(g, r));
        // Uma pasta perto de se dividir, para os cortes passarem por aí também.
        for i in 0..30 {
            let n = format!("\\inicial com nome comprido {i}");
            criar(&mut e, &n, false).unwrap();
            m.insert(n, Some(Vec::new()));
        }
        let mut cortes = 0;
        for _ in 0..8 {
            // Aberto e fechado a cada mudança: os cortes pegam também a abertura e o fim.
            let antes_b = fechar(e);
            let antes = m.clone();
            e = abrir(antes_b.clone());
            let feito = mudar_ao_acaso(&mut e, &mut m, &mut s);
            let d = fechar_fita(e);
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
                    let mut e = abrir(b);
                    assert!(!e.so_leitura(), "{feito}, corte {k}");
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
            e = abrir(d.b);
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
        let mut e = abrir(b);
        assert!(e.so_leitura());
        assert_eq!(criar(&mut e, "\\um", false), Err(Falha::SoLeitura));
        assert!(e.largar().ops.is_empty());
    }
    // Queda nossa e depois alguém mexeu: a cópia não pode ser aplicada.
    let mut e = abrir(v.clone());
    criar(&mut e, "\\um", false).unwrap();
    let ops = fechar_fita(e).ops;
    // O segundo aviso é o que diz que a cópia vale.
    let aviso = ops.iter().flatten().filter(|x| x.0 == (d as u64 + (1 << 19)) / 512).nth(1).unwrap();
    let ate = ops.iter().position(|x| x.as_ref() == Some(aviso)).unwrap();
    let mut b = v.clone();
    ops[..=ate].iter().flatten().for_each(|x| b[x.0 as usize * 512..][..512].copy_from_slice(&x.1));
    assert_eq!(conferir_volume(&fechar(abrir(b.clone()))).len(), 1);
    // Um setor que a mudança também troca, com outro conteúdo.
    let alvo = ops[ate + 1..].iter().flatten().next().unwrap().0 as usize * 512;
    b[alvo + 100] ^= 1;
    let antes = b.clone();
    let mut e = abrir(b);
    assert!(e.so_leitura(), "aplicou por cima do que outro mudou");
    let d = e.largar();
    assert!(d.b == antes && d.ops.is_empty());
}

#[test]
fn volume_cheio_continua_inteiro() {
    let mut e = abrir(formatar_para_teste(4096, 1024));
    criar(&mut e, "\\a", false).unwrap();
    let mut n = 0u64;
    let b = vec![7; 100_000];
    let erro = loop {
        match gravar(&mut e, "\\a", n, &b) {
            Ok(()) => n += b.len() as u64,
            Err(f) => break f,
        }
    };
    assert_eq!(erro, Falha::Cheio);
    criar(&mut e, "\\b", false).unwrap();
    let v = conferir_volume(&fechar(e));
    assert_eq!(v["\\a"].as_ref().unwrap().len() as u64, n);
    assert!(v.contains_key("\\b") && !v.contains_key("\\c"));
}

#[test]
fn arquivo_apagado_continua_aberto() {
    let mut e = abrir(formatar_para_teste(4096, 1024));
    let livres = e.espaco().0;
    let n = e.criar("\\a", ARQUIVO).unwrap();
    e.gravar(n, 0, &[7; 50_000]).unwrap();
    e.apagar(n).unwrap();
    assert_eq!(e.abrir("\\a").err(), Some(Falha::NaoExiste));
    e.gravar(n, 50_000, &[8; 50_000]).unwrap();
    criar(&mut e, "\\a", false).unwrap();
    let mut b = [0; 2];
    e.ler(n, 49_999, &mut b).unwrap();
    assert_eq!(b, [7, 8]);
    // Queda com ele aberto: ao montar, o espaço volta.
    e.descarregar().unwrap();
    let mut e = abrir(e.largar().b);
    assert_eq!(e.espaco().0, livres);
    let n = e.criar("\\b", ARQUIVO).unwrap();
    e.gravar(n, 0, &[7; 50_000]).unwrap();
    e.apagar(n).unwrap();
    e.fechar(n).unwrap();
    let v = fechar(e);
    assert_eq!(conferir_volume(&v).into_keys().collect::<Vec<_>>(), ["\\a"]);
    assert_eq!(abrir(v).espaco().0, livres);
}

#[test]
fn arquivo_muito_dividido() {
    for qual in [0, ESPARSO, COMPRIMIDO] {
        let mut e = abrir(formatar_para_teste(512, 1024));
        let mut s = Sorte(5);
        criar(&mut e, "\\a", false).unwrap();
        criar(&mut e, "\\b", false).unwrap();
        if qual != 0 {
            com(&mut e, "\\a", |e, n| e.especial(n, qual)).unwrap();
        }
        let livres = e.espaco().0;
        let mut a = Vec::new();
        let parte = if qual == 0 { 512 } else { 8192 };
        // Os grupos dos dois se alternam. Os buracos também dividem.
        // Um buraco preenchido reserva 64 KiB, e o disco tem 4 MiB.
        for i in 0..[1500, 150, 40][(qual != 0) as usize + (qual == ESPARSO) as usize] {
            let b = s.bytes(parte);
            let pos = if qual == ESPARSO { i * 3 * 65536 } else { a.len() as u64 };
            a.resize(pos as usize, 0);
            gravar(&mut e, "\\a", pos, &b).unwrap();
            gravar(&mut e, "\\b", i * 512, &b[..512]).unwrap();
            a.extend(b);
        }
        let v = fechar(e);
        assert!(conferir_volume(&v)["\\a"].as_ref() == Some(&a), "{qual}");
        let mut e = abrir(v);
        a.truncate(a.len() / 2 + 100);
        com(&mut e, "\\a", |e, n| e.definir_tamanho(n, a.len() as u64)).unwrap();
        let v = fechar(e);
        assert!(conferir_volume(&v)["\\a"].as_ref() == Some(&a), "{qual}");
        let mut e = abrir(v);
        com(&mut e, "\\b", |e, n| e.definir_tamanho(n, 0)).unwrap();
        apagar(&mut e, "\\a").unwrap();
        let v = fechar(e);
        conferir_volume(&v);
        // A tabela de registros pode ter crescido, e não encolhe.
        assert!(livres - abrir(v).espaco().0 <= 32 * 1024, "{qual}");
    }
}

#[test]
fn espaco_solto_serve_logo() {
    let mut e = abrir(formatar_para_teste(4096, 1024));
    let b = vec![7; e.espaco().0 as usize * 2 / 3];
    // Sem descarregar: o espaço do anterior só serve depois que a remoção estiver no disco.
    for i in 0..6 {
        let c = format!("\\{i}");
        criar(&mut e, &c, false).unwrap();
        gravar(&mut e, &c, 0, &b).unwrap();
        apagar(&mut e, &c).unwrap();
    }
    assert!(conferir_volume(&fechar(e)).is_empty());
}

/// Casos medidos no Windows por `testes/permissoes.py`.
#[test]
fn heranca_como_no_windows() {
    use crate::seguranca::{Descritor, Ficha, Regra, Sid, PERMITE};
    let eu = Sid::novo(5, &[21, 1, 2, 3, 1001]);
    let mut f = Ficha::sistema();
    (f.usuario, f.dono, f.grupo) = (eu.clone(), eu.clone(), eu.clone());
    f.grupos.clear();
    (f.privilegios, f.privilegios_que_tem, f.integridade) = (0, 0, 0x2000);
    let tudo = |quem| Regra { tipo: PERMITE, sinais: 0, acesso: 0x1f_01ff, quem };
    f.permissoes = Some(vec![tudo(eu), tudo(Sid::novo(5, &[32, 544])), tudo(Sid::novo(5, &[18]))]);
    let mut b = &include_bytes!("heranca.bin")[..];
    let (mut casos, mut ruins) = (0, 0);
    while !b.is_empty() {
        let pasta = b[0] != 0;
        b = &b[1..];
        let [mae, dado, certo] = [0; 3].map(|_| {
            let n = n16(b, 0).unwrap();
            let v = &b[2..2 + n];
            b = &b[2 + n..];
            v
        });
        let automatica = |b: &[u8]| n16(b, 2).unwrap() & 0x400 != 0;
        let (m, c) = (Descritor::ler(mae).unwrap(), Descritor::ler(certo).unwrap());
        let r = f.novo_arquivo(&m, automatica(mae), Descritor::ler(dado).as_ref(), pasta);
        casos += 1;
        if r.as_ref().ok() != Some(&(c.clone(), automatica(certo))) {
            ruins += 1;
            if ruins < 6 {
                std::println!("pasta {pasta}\nmãe {m:x?}\ndado {:x?}\ncerto {c:x?}\nnosso {r:x?}\n", Descritor::ler(dado));
            }
        }
    }
    assert_eq!((casos, ruins), (300, 0));
}

/// Cada linha foi medida no Windows com `testes/ntfs_regras.py`.
#[test]
fn datas_e_nomes_como_no_windows() {
    use crate::arquivos::{Arquivos, Disposicao};
    type A = Arquivos<Fita>;
    let mut a = Arquivos::novo(abrir(formatar_para_teste(4096, 1024)));
    fn ver(a: &mut A, c: &str) -> (u32, u16) {
        com(&mut a.v, c, |v, n| Ok((v.item(n).mudado(), v.item(n).atributos))).unwrap()
    }
    fn usar(a: &mut A, d: Disposicao, f: impl FnOnce(&mut A, u32) -> Result<(), Falha>) -> Result<(), Falha> {
        let (h, _) = a.abrir("\\p\\a", 0x4000_0000, 7, d, 0)?;
        let r = f(a, h);
        a.fechar(h)?;
        r
    }
    a.criar_pasta("\\p").unwrap();
    usar(&mut a, Disposicao::CriarNovo, |a, h| a.gravar(h, 0, b"abc").map(|_| ())).unwrap();
    // Muda a hora, faz e diz se mudaram a data do arquivo, a da pasta e o atributo "arquivo".
    let passo = |a: &mut A, f: &dyn Fn(&mut A) -> Result<(), Falha>| {
        a.v.agora.minuto += 1;
        a.mudar_atributos("\\p\\a", 0x80).unwrap();
        let (antes, pasta) = (ver(a, "\\p\\a"), ver(a, "\\p"));
        assert_eq!(antes.1, 0, "0x80 tira todos");
        f(a).unwrap();
        let depois = ver(a, "\\p\\a");
        (depois.0 != antes.0, ver(a, "\\p").0 != pasta.0, depois.1 == ARQUIVO)
    };
    use Disposicao::*;
    let nada = |_: &mut A, _: u32| Ok(());
    assert_eq!(passo(&mut a, &|a| usar(a, AbrirExistente, nada)), (false, false, false));
    assert_eq!(passo(&mut a, &|a| usar(a, AbrirExistente, |a, h| a.gravar(h, 0, b"xyz").map(|_| ()))), (true, false, true));
    assert_eq!(passo(&mut a, &|a| usar(a, AbrirExistente, |a, h| a.gravar(h, 0, b"").map(|_| ()))), (false, false, false));
    assert_eq!(passo(&mut a, &|a| usar(a, AbrirExistente, |a, h| a.definir_tamanho(h, 3))), (true, false, true));
    assert_eq!(passo(&mut a, &|a| usar(a, AbrirExistente, |a, h| a.definir_tamanho(h, 5000))), (true, false, true));
    assert_eq!(passo(&mut a, &|a| usar(a, Esvaziar, nada)), (true, false, true));
    assert_eq!(passo(&mut a, &|a| usar(a, CriarSempre, nada)), (true, false, true));
    // O tamanho máximo de um arquivo é o do Windows, e o erro também.
    let grande = |a: &mut A, n| usar(a, AbrirExistente, move |a, h| a.definir_tamanho(h, n));
    assert_eq!(grande(&mut a, 1 << 44), Err(Falha::Parametro));
    assert_eq!(grande(&mut a, (1 << 44) - 65536), Err(Falha::Cheio));
    // Mover não muda a data dele, muda a da pasta e liga o atributo.
    a.v.agora.minuto += 1;
    a.mudar_atributos("\\p\\a", 0x80).unwrap();
    let (antes, pasta) = (ver(&mut a, "\\p\\a"), ver(&mut a, "\\p"));
    a.mover("\\p\\a", "\\p\\b", false).unwrap();
    assert_eq!(ver(&mut a, "\\p\\b"), (antes.0, ARQUIVO));
    assert_ne!(ver(&mut a, "\\p").0, pasta.0);
    // Ao substituir, vale a grafia pedida.
    usar(&mut a, CriarNovo, nada).unwrap();
    a.mover("\\p\\a", "\\p\\B", true).unwrap();
    let nomes: Vec<String> = a.listar("\\p").unwrap().iter().map(|i| i.texto()).filter(|n| !n.starts_with('.')).collect();
    assert_eq!(nomes, ["B"]);
    // Uma pasta pode tomar o lugar de um arquivo, mas não o contrário.
    a.criar_pasta("\\q").unwrap();
    a.mover("\\q", "\\p\\b", true).unwrap();
    assert!(com(&mut a.v, "\\p\\b", |v, n| Ok(v.item(n).pasta())).unwrap());
    usar(&mut a, CriarNovo, nada).unwrap();
    assert_eq!(a.mover("\\p\\a", "\\p\\b", true), Err(Falha::AcessoNegado));
    conferir_volume(&fechar(a.v));
}

/// Datas ditas pelo programa, o caminho depois de mudar de nome, e o arquivo que a memória ainda usa
/// quando outro toma o nome dele.
#[test]
fn datas_caminho_e_memoria() {
    use crate::arquivos::{Arquivos, Disposicao::*};
    const T: u64 = 130_000_000_000_000_000;
    let mut a = Arquivos::novo(abrir(formatar_para_teste(4096, 1024)));
    let (h, _) = a.abrir("\\a", 0xc000_0000, 7, CriarNovo, 0).unwrap();
    a.gravar(h, 0, b"abc").unwrap();
    a.mudar_datas(h, [T + 1, T + 2, T + 3]).unwrap();
    a.v.agora.minuto += 1;
    a.gravar(h, 3, b"def").unwrap();
    assert_eq!(a.datas(h).unwrap(), [T + 1, T + 2, T + 3]);
    a.fechar(h).unwrap();
    let mut v = a.v;
    let x = v.abrir("\\a").unwrap();
    assert_eq!(v.item(x).datas, [T + 1, T + 2, T + 3]);
    v.renomear(x, "\\B", false).unwrap();
    assert_eq!(String::from_utf16_lossy(v.caminho(x)), "B");
    v.segurar(x, false);
    v.fechar(x).unwrap();
    let z = v.criar("\\z", ARQUIVO).unwrap();
    v.gravar(z, 0, b"novo").unwrap();
    v.renomear(z, "\\B", true).unwrap();
    v.fechar(z).unwrap();
    let mut b = [0; 6];
    assert_eq!((v.ler(x, 0, &mut b).unwrap(), &b), (6, b"abcdef"));
    v.desligar_da_memoria(x, false);
    v.fechar(x).unwrap();
    assert_eq!(com(&mut v, "\\B", |v, n| v.ler(n, 0, &mut b)).unwrap(), 4);
    assert_eq!(&b[..4], b"novo");
    conferir_volume(&fechar(v));
}

/// Um nome longo ou uma permissão grande tiram o conteúdo de dentro do registro.
#[test]
fn registro_cheio_abre_espaco() {
    use crate::seguranca::{Descritor, Regra, Sid, PERMITE};
    let grande = Descritor {
        permissoes: Some((0..40).map(|i| Regra { tipo: PERMITE, sinais: 0, acesso: 1, quem: Sid::novo(5, &[21, i]) }).collect()),
        ..Default::default()
    };
    for (g, r) in FORMATOS {
        let mut e = abrir(formatar_para_teste(g, r));
        let mut certo = Arvore::new();
        for (i, tam) in (0..r).step_by(r / 24).enumerate() {
            let b = vec![i as u8 + 1; tam];
            let (de, para) = (format!("\\{i}"), format!("\\{i}{}", "n".repeat(i * 10)));
            criar(&mut e, &de, false).unwrap();
            gravar(&mut e, &de, 0, &b).unwrap();
            match i % 3 {
                0 => com(&mut e, &de, |e, n| e.especial(n, ESPARSO)).unwrap(),
                1 => com(&mut e, &de, |e, n| e.proteger(n, &grande.gravar())).unwrap(),
                _ => {}
            }
            com(&mut e, &de, |e, n| e.renomear(n, &para, false)).unwrap();
            com(&mut e, &para, |e, n| e.proteger(n, &grande.gravar())).unwrap();
            assert_eq!(com(&mut e, &para, |e, n| e.seguranca(n)).unwrap(), Some(grande.gravar()));
            certo.insert(para, Some(b));
        }
        // Pastas com mais ou menos nomes no próprio registro.
        for i in 0..12 {
            let (de, para) = (format!("\\p{i}"), format!("\\p{}", "m".repeat(243 + i)));
            criar(&mut e, &de, true).unwrap();
            certo.insert(para.clone(), None);
            for j in 0..i {
                criar(&mut e, &format!("{de}\\{j}"), false).unwrap();
                certo.insert(format!("{para}\\{j}"), Some(Vec::new()));
            }
            // Cabe no registro enquanto o nome for curto.
            let medio = Descritor {
                permissoes: Some((0..13).map(|i| Regra { tipo: PERMITE, sinais: 0, acesso: 1, quem: Sid::novo(5, &[21, i]) }).collect()),
                ..Default::default()
            };
            com(&mut e, &de, |e, n| e.proteger(n, &medio.gravar())).unwrap();
            com(&mut e, &de, |e, n| e.renomear(n, &para, false)).unwrap();
            assert_eq!(com(&mut e, &para, |e, n| e.seguranca(n)).unwrap(), Some(medio.gravar()));
        }
        assert!(conferir_volume(&fechar(e)) == certo);
    }
}

/// Abrir arquivos não pode conferir o diário inteiro a cada vez.
#[test]
fn abrir_le_pouco() {
    struct Contado(Vec<u8>, usize);
    impl Disco for Contado {
        fn ler(&mut self, setor: u64, b: &mut [u8]) -> Result<(), FalhaDeDisco> {
            self.1 += b.len();
            b.copy_from_slice(&self.0[setor as usize * 512..][..b.len()]);
            Ok(())
        }
        fn gravar(&mut self, _: u64, _: &[u8]) -> Result<(), FalhaDeDisco> {
            Err(FalhaDeDisco)
        }
        fn barreira(&mut self) -> Result<(), FalhaDeDisco> {
            Ok(())
        }
        fn setores(&self) -> u64 {
            self.0.len() as u64 / 512
        }
    }
    let mut e = abrir(formatar_para_teste(4096, 1024));
    criar(&mut e, "\\a", false).unwrap();
    let v = Volume::montar(Contado(fechar(e), 0), 256).map_err(|e| e.0).unwrap();
    let mut a = crate::arquivos::Arquivos::novo(v);
    let mut uma = || {
        let (h, _) = a.abrir("\\a", 0x8000_0000, 7, crate::arquivos::Disposicao::AbrirExistente, 0).unwrap();
        a.fechar(h).unwrap();
        a.v.so_leitura();
        a.v.disco().1
    };
    let antes = uma();
    assert_eq!((0..50).map(|_| uma()).last(), Some(antes));
}
