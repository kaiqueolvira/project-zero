//! Provas de D05 e K07 fora do kernel: comparação com um modelo simples e quedas de energia.

use basculante_comum::cache::{Disco, FalhaDeDisco};
use basculante_comum::formatar::{formatar, formatar_em};
use basculante_comum::volume::{Falha, Formato, Hora, Volume, ARQUIVO, PASTA};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Default)]
struct Ram {
    setores: HashMap<u64, [u8; 512]>,
    total: u64,
    /// Setores gravados desde a última barreira, e o que havia antes neles.
    soltos: Vec<(u64, [u8; 512])>,
    /// Falta de energia depois de tantas gravações.
    corte: Option<u64>,
    ler_ruim: bool,
}

impl Ram {
    fn nova(total: u64) -> Self {
        Ram { total, ..Ram::default() }
    }
    /// Desliga: cada setor gravado depois da última barreira pode ter chegado ou não.
    fn desligar(mut self, sorte: &mut Sorte) -> Self {
        let mut antigos = HashMap::new();
        for (s, b) in self.soltos.drain(..) {
            antigos.entry(s).or_insert(b);
        }
        for (s, b) in antigos {
            if sorte.ate(2) == 0 {
                self.setores.insert(s, b);
            }
        }
        self.corte = None;
        self
    }
}

impl Disco for Ram {
    fn ler(&mut self, setor: u64, b: &mut [u8]) -> Result<(), FalhaDeDisco> {
        if self.ler_ruim || setor + (b.len() / 512) as u64 > self.total {
            return Err(FalhaDeDisco);
        }
        for (i, p) in b.chunks_mut(512).enumerate() {
            p.copy_from_slice(self.setores.get(&(setor + i as u64)).unwrap_or(&[0; 512]));
        }
        Ok(())
    }
    fn gravar(&mut self, setor: u64, b: &[u8]) -> Result<(), FalhaDeDisco> {
        assert!(setor + (b.len() / 512) as u64 <= self.total);
        for (i, p) in b.chunks(512).enumerate() {
            if let Some(c) = &mut self.corte {
                if *c == 0 {
                    return Err(FalhaDeDisco);
                }
                *c -= 1;
            }
            let s = setor + i as u64;
            let antes = self.setores.insert(s, p.try_into().unwrap()).unwrap_or([0; 512]);
            self.soltos.push((s, antes));
        }
        Ok(())
    }
    fn barreira(&mut self) -> Result<(), FalhaDeDisco> {
        if self.corte == Some(0) {
            return Err(FalhaDeDisco);
        }
        self.soltos.clear();
        Ok(())
    }
    fn setores(&self) -> u64 {
        self.total
    }
}

struct Sorte(u64);
impl Sorte {
    fn ate(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

fn vazio(f: Formato, setores: u64, por_grupo: u32) -> Ram {
    let mut r = Ram::nova(setores);
    formatar(&mut r, f, por_grupo).unwrap();
    r
}

fn montar(r: Ram, blocos: usize) -> Volume<Ram> {
    let mut v = Volume::montar(r, blocos).map_err(|e| e.0).unwrap();
    v.agora = Hora { ano: 2026, mes: 12, dia: 23, hora: 14, minuto: 5, segundo: 6 };
    v
}

fn ler_tudo(v: &mut Volume<Ram>, n: u32) -> Result<Vec<u8>, Falha> {
    let mut b = vec![0xaa; v.item(n).tamanho as usize];
    assert_eq!(v.ler(n, 0, &mut b)?, b.len());
    Ok(b)
}

/// Caminho -> conteúdo; `None` é pasta.
type Arvore = BTreeMap<String, Option<Vec<u8>>>;

fn arvore(v: &mut Volume<Ram>) -> Arvore {
    let mut r = Arvore::new();
    let mut fila = vec![String::new()];
    while let Some(p) = fila.pop() {
        let n = v.abrir(&p).unwrap();
        for i in v.listar(n).unwrap() {
            let c = format!("{p}/{}", i.texto());
            let dados = if i.pasta() {
                fila.push(c.clone());
                None
            } else {
                let a = v.abrir(&c).unwrap();
                let d = ler_tudo(v, a).unwrap();
                v.fechar(a).unwrap();
                Some(d)
            };
            assert!(r.insert(c.clone(), dados).is_none(), "nome repetido: {c}");
        }
        v.fechar(n).unwrap();
    }
    r
}

const NOMES: [&str; 13] = [
    "nome de mais de duzentas letras, que no FAT32 ocupa dezoito pedaços e por isso nunca cabe em um setor só, nem mesmo quando a pasta está vazia, porque um setor guarda apenas dezesseis pedaços de trinta e dois bytes cada um deles.x",
    "A.TXT", "b.txt", "nome comprido com espaços.dados", "ação.txt", "LEIAME", "leiame2.md", "um.dois.tres",
    "PASTA", "x", "日本語.txt", "um nome tão comprido que ocupa vários pedaços na pasta, bem mais do que treze letras.arquivo", "B~1.TXT",
];

/// Uma operação sorteada nos dois lados. O erro só vale quando o disco falhou.
fn passo(v: &mut Volume<Ram>, m: &mut Arvore, s: &mut Sorte) -> Result<(), Falha> {
    passo_em(v, m, s, &mut Vec::new())
}

/// Anota em `tocados` os caminhos da operação, que valem também para o que há dentro deles.
fn passo_em(v: &mut Volume<Ram>, m: &mut Arvore, s: &mut Sorte, tocados: &mut Vec<String>) -> Result<(), Falha> {
    let pastas: Vec<String> =
        [String::new()].into_iter().chain(m.iter().filter(|x| x.1.is_none()).map(|x| x.0.clone())).collect();
    let caminho = |s: &mut Sorte| {
        format!("{}/{}", pastas[s.ate(pastas.len() as u64) as usize], NOMES[s.ate(13) as usize])
    };
    let c = caminho(s);
    tocados.push(c.clone());
    let filhos = |m: &Arvore, c: &str| m.keys().any(|k| k.starts_with(&format!("{c}/")));
    match s.ate(12) {
        0..=2 => {
            let pasta = s.ate(4) == 0 && c.matches('/').count() < 4;
            let r = v.criar(&c, if pasta { PASTA } else { ARQUIVO });
            match (&r, m.contains_key(&c)) {
                (Err(Falha::JaExiste), true) => {}
                (Ok(n), false) => {
                    m.insert(c, if pasta { None } else { Some(vec![]) });
                    v.fechar(*n)?;
                }
                (Err(Falha::Disco), _) => return Err(Falha::Disco),
                _ => panic!("criar {c}: {r:?}"),
            }
        }
        3..=6 => {
            let Some(Some(dados)) = m.get_mut(&c) else { return Ok(()) };
            let n = v.abrir(&c)?;
            // O modelo muda antes: se faltar energia, o novo conteúdo pode ter chegado.
            let pos = s.ate(dados.len() as u64 + 3000) as usize;
            let b: Vec<u8> = (0..s.ate(9000) + 1).map(|_| s.ate(256) as u8).collect();
            dados.resize(dados.len().max(pos + b.len()), 0);
            dados[pos..pos + b.len()].copy_from_slice(&b);
            v.gravar(n, pos as u64, &b)?;
            v.fechar(n)?;
        }
        7 => {
            let Some(Some(dados)) = m.get_mut(&c) else { return Ok(()) };
            let n = v.abrir(&c)?;
            let t = s.ate(dados.len() as u64 * 5 / 4 + 10) as usize;
            dados.resize(t, 0);
            v.definir_tamanho(n, t as u64)?;
            v.fechar(n)?;
        }
        8 | 9 => {
            if !m.contains_key(&c) {
                assert!(matches!(v.abrir(&c), Err(Falha::NaoExiste | Falha::Disco)));
                return Ok(());
            }
            let n = v.abrir(&c)?;
            match v.apagar(n) {
                Err(Falha::NaoVazia) => assert!(filhos(m, &c)),
                r => {
                    r?;
                    assert!(!filhos(m, &c));
                    m.remove(&c);
                }
            }
            v.fechar(n)?;
        }
        10 => {
            let Some(antes) = m.get(&c).cloned() else { return Ok(()) };
            let para = caminho(s);
            tocados.push(para.clone());
            let n = v.abrir(&c)?;
            match v.renomear(n, &para, true) {
                Err(Falha::DentroDeSi) => assert!(para.starts_with(&format!("{c}/"))),
                Err(Falha::EPasta) => assert!(m[&para].is_none()),
                r => {
                    r?;
                    let dentro: Vec<String> =
                        m.keys().filter(|k| k.starts_with(&format!("{c}/"))).cloned().collect();
                    for k in dentro {
                        let d = m.remove(&k).unwrap();
                        m.insert(format!("{para}{}", &k[c.len()..]), d);
                    }
                    m.remove(&c);
                    m.insert(para, antes);
                }
            }
            v.fechar(n)?;
        }
        _ => {
            if let Some(Some(d)) = m.get(&c) {
                let n = v.abrir(&c)?;
                assert_eq!(&ler_tudo(v, n)?, d, "{c}");
                v.fechar(n)?;
            }
        }
    }
    Ok(())
}

const TIPOS: [(Formato, u32); 4] =
    [(Formato::Fat32, 1), (Formato::Fat32, 2), (Formato::ExFat, 1), (Formato::ExFat, 8)];

/// Uma remontagem forçada a consertar não pode achar nada de errado.
fn conferir_estrutura(r: Ram) -> Ram {
    let mut r = r;
    // Marca o volume como em uso, para o conserto percorrer tudo.
    let mut b = [0; 512];
    r.ler(0, &mut b).unwrap();
    if &b[3..8] == b"EXFAT" {
        b[106] |= 2;
        r.gravar(0, &b).unwrap();
    } else {
        for s in [32, 32 + u64::from(u32::from_le_bytes(b[36..40].try_into().unwrap()))] {
            r.ler(s, &mut b).unwrap();
            b[7] &= !8;
            r.gravar(s, &b).unwrap();
        }
    }
    let v = montar(r, 256);
    let c = v.conserto;
    assert!(c.feito && (c.grupos_soltos, c.itens_ruins, c.tamanhos) == (0, 0, 0), "{c:?}");
    v.largar()
}

#[test]
fn igual_ao_modelo() {
    for (k, (f, g)) in TIPOS.into_iter().enumerate() {
        let mut v = montar(vazio(f, 140_000 * u64::from(g.min(2)), g), 64);
        let livre = v.espaco().0;
        let (mut m, mut s) = (Arvore::new(), Sorte(77 + k as u64));
        for volta in 0..12 {
            for _ in 0..250 {
                passo(&mut v, &mut m, &mut s).unwrap();
            }
            assert_eq!(arvore(&mut v), m, "volta {volta}");
            v.descarregar().unwrap();
            v = montar(conferir_estrutura(v.largar()), 64 + volta * 50);
            assert_eq!(arvore(&mut v), m);
        }
        // Apagar tudo devolve todo o espaço.
        for c in m.keys().rev() {
            let n = v.abrir(c).unwrap();
            v.apagar(n).unwrap();
            v.fechar(n).unwrap();
        }
        v.descarregar().unwrap();
        assert!(arvore(&mut v).is_empty());
        // A pasta principal não encolhe.
        assert!(livre - v.espaco().0 <= 64 * 1024, "{} de {livre}", v.espaco().0);
    }
}

/// Falta energia em um ponto qualquer. O que foi descarregado antes tem de estar inteiro, e o
/// volume tem de voltar sem nenhum erro de estrutura.
#[test]
fn queda_de_energia() {
    let quedas = std::env::var("QUEDAS").map_or(150, |q| q.parse().unwrap());
    let mut consertos = 0;
    for (k, (f, g)) in TIPOS.into_iter().enumerate() {
        let mut r = vazio(f, 140_000 * u64::from(g.min(2)), g);
        let mut s = Sorte(1000 + k as u64);
        let mut m = Arvore::new();
        for queda in 0..quedas {
            let mut v = montar(r, 64 + (queda % 5) * 40);
            let mut mexidos: Vec<String> = Vec::new();
            let mut cortados: Vec<String> = Vec::new();
            for _ in 0..s.ate(12) {
                passo(&mut v, &mut m, &mut s).unwrap();
            }
            v.descarregar().unwrap();
            let guardado = m.clone();
            v.disco().corte = Some(s.ate(120));
            for _ in 0..20 {
                let antes = m.clone();
                let mut tocados = Vec::new();
                let r = passo_em(&mut v, &mut m, &mut s, &mut tocados).and_then(|_| if s.ate(4) == 0 { v.descarregar() } else { Ok(()) });
                mexidos.extend(antes.keys().chain(m.keys()).filter(|c| antes.get(*c) != m.get(*c)).cloned());
                if r.is_err() {
                    cortados = tocados;
                    break;
                }
            }
            r = v.largar().desligar(&mut s);
            let mut v = montar(r, 256);
            consertos += u32::from(v.conserto.feito);
            let depois = arvore(&mut v);
            // A operação que a queda interrompeu pode ter chegado ou não ao disco.
            let cortado = |c: &str| cortados.iter().any(|t| c == t || c.starts_with(&format!("{t}/")));
            for (c, d) in &guardado {
                // O que foi mexido depois pode estar de qualquer jeito válido.
                if !mexidos.contains(c) && !cortado(c) {
                    assert_eq!(depois.get(c), Some(d), "{f:?}, queda {queda}: {c}");
                }
            }
            for c in depois.keys() {
                assert!(guardado.contains_key(c) || mexidos.contains(c) || cortado(c), "{f:?}, queda {queda}: apareceu {c}");
            }
            m = depois;
            r = conferir_estrutura(v.largar());
        }
    }
    println!("{consertos} volumes consertados");
    assert!(consertos > quedas as u32);
}

/// Trocar um arquivo por outro: depois da queda existe o conteúdo antigo ou o novo, inteiro.
#[test]
fn troca_de_nome_nunca_perde() {
    for (f, g) in TIPOS {
        let mut vistos = [0; 2];
        for corte in 0..180 {
            let mut v = montar(vazio(f, 140_000 * u64::from(g.min(2)), g), 256);
            // Os dois nomes em qualquer ordem na pasta, e também em pastas diferentes.
            let novo = if corte % 3 == 2 { "/outra/dados.novo" } else { "/dados.novo" };
            let n = v.criar("/outra", PASTA).unwrap();
            v.fechar(n).unwrap();
            let mut dois = [("/dados.cfg", vec![1u8; 5000]), (novo, vec![2u8; 7000])];
            if corte % 3 == 1 {
                dois.reverse();
            }
            for (nome, b) in dois {
                let n = v.criar(nome, ARQUIVO).unwrap();
                v.gravar(n, 0, &b).unwrap();
                v.fechar(n).unwrap();
            }
            v.descarregar().unwrap();
            v.disco().corte = Some(corte / 3);
            let n = v.abrir(novo).unwrap();
            let _ = v.renomear(n, "/dados.cfg", true).and_then(|_| v.descarregar());
            let mut v = montar(v.largar().desligar(&mut Sorte(corte + 5)), 256);
            let t = arvore(&mut v);
            let d = t["/dados.cfg"].clone().unwrap();
            match t.get(novo) {
                Some(b) => {
                    assert_eq!(d, vec![1; 5000]);
                    assert_eq!(b.as_deref(), Some(&[2; 7000][..]));
                }
                None => assert_eq!(d, vec![2; 7000]),
            }
            vistos[usize::from(d[0] == 2)] += 1;
        }
        assert!(vistos[0] > 0 && vistos[1] > 0, "{vistos:?}");
    }
}

#[test]
fn erros() {
    for (f, g) in TIPOS {
        let mut v = montar(vazio(f, 140_000 * u64::from(g.min(2)), g), 256);
        assert_eq!(v.abrir("/nada"), Err(Falha::NaoExiste));
        assert_eq!(v.abrir("/nada/x"), Err(Falha::CaminhoInexistente));
        for ruim in ["/a*b", "/..", "/c:d", "/\u{1}", &format!("/{}", "n".repeat(256))] {
            assert_eq!(v.criar(ruim, ARQUIVO), Err(Falha::NomeInvalido), "{ruim}");
        }
        let n = v.criar("/Um Nome.txt", ARQUIVO).unwrap();
        assert_eq!(v.criar("/UM NOME.TXT", ARQUIVO), Err(Falha::JaExiste));
        assert_eq!(v.abrir("\\um nome.TXT"), Ok(n));
        assert_eq!(v.aberturas(n), 2);
        // Apagado, o nome some, mas quem o tem aberto ainda usa o conteúdo.
        v.gravar(n, 10, b"abc").unwrap();
        v.apagar(n).unwrap();
        assert_eq!(v.abrir("/Um Nome.txt"), Err(Falha::NaoExiste));
        assert_eq!(ler_tudo(&mut v, n).unwrap(), b"\0\0\0\0\0\0\0\0\0\0abc");
        v.fechar(n).unwrap();
        v.fechar(n).unwrap();
        // Disco cheio não estraga nada, e apagar devolve o lugar.
        let n = v.criar("/grande", ARQUIVO).unwrap();
        let livre = v.espaco().0;
        if f == Formato::Fat32 {
            assert_eq!(v.definir_tamanho(n, 1 << 32), Err(Falha::Grande));
        }
        assert_eq!(v.definir_tamanho(n, livre + 1), Err(Falha::Cheio));
        v.definir_tamanho(n, livre).unwrap();
        assert_eq!(v.gravar(n, livre, b"x"), Err(Falha::Cheio));
        v.apagar(n).unwrap();
        v.fechar(n).unwrap();
        assert_eq!(v.espaco().0, livre);
        let n = v.criar("/outro", ARQUIVO).unwrap();
        v.gravar(n, livre / 2, &[7; 4096]).unwrap();
        v.descarregar().unwrap();
        v.fechar(n).unwrap();
        // Mudar só as maiúsculas mantém o arquivo.
        let n = v.abrir("/outro").unwrap();
        v.renomear(n, "/OUTRO", false).unwrap();
        v.fechar(n).unwrap();
        assert_eq!(arvore(&mut v).keys().collect::<Vec<_>>(), ["/OUTRO"]);
        v.descarregar().unwrap();
        conferir_estrutura(v.largar());
    }
}

/// Volume estragado de propósito nunca faz o kernel cair nem ficar preso.
#[test]
fn volumes_estragados() {
    let mut s = Sorte(4242);
    let vezes = std::env::var("QUEDAS").map_or(300, |q| q.parse().unwrap());
    for (f, g) in TIPOS {
        let mut v = montar(vazio(f, 140_000 * u64::from(g.min(2)), g), 256);
        let mut m = Arvore::new();
        for _ in 0..200 {
            passo(&mut v, &mut m, &mut s).unwrap();
        }
        v.descarregar().unwrap();
        let bom = v.largar();
        let usados: Vec<u64> = bom.setores.keys().copied().collect();
        for _ in 0..vezes {
            let mut r = bom.clone();
            for _ in 0..s.ate(20) + 1 {
                // Metade nos setores que descrevem o volume.
                let i = s.ate(usados.len() as u64) as usize;
                let setor = if s.ate(2) == 0 { usados[i] } else { *usados.iter().min_by_key(|x| x.abs_diff(s.0 % 2400)).unwrap() };
                r.setores.get_mut(&setor).unwrap()[s.ate(512) as usize] = s.ate(256) as u8;
            }
            let Ok(mut v) = Volume::montar(r, 128) else { continue };
            let mut fila = vec![(String::new(), 0)];
            let mut vistas = 0;
            while let Some((p, fundo)) = fila.pop() {
                let Ok(n) = v.abrir(&p) else { continue };
                for i in v.listar(n).unwrap_or_default() {
                    vistas += 1;
                    let c = format!("{p}/{}", i.texto());
                    if i.pasta() && fundo < 6 && vistas < 2000 {
                        fila.push((c, fundo + 1));
                    } else if let Ok(a) = v.abrir(&c) {
                        let _ = v.ler(a, i.tamanho / 2, &mut [0; 3000]);
                        if i.tamanho < 1 << 20 {
                            let _ = v.gravar(a, i.tamanho, &[1; 700]);
                        }
                        let _ = v.fechar(a);
                    }
                }
                let _ = v.fechar(n);
            }
            let _ = v.descarregar();
        }
    }
}

#[test]
fn leitura_e_escrita_em_poucos_pedidos() {
    let mut v = montar(vazio(Formato::Fat32, 400_000, 4), 1024);
    let n = v.criar("/seguido", ARQUIVO).unwrap();
    let b: Vec<u8> = (0..1 << 20).map(|i| (i / 7) as u8).collect();
    b.chunks(4096).enumerate().for_each(|(i, p)| v.gravar(n, i as u64 * 4096, p).unwrap());
    let antes = v.contas().escritas;
    v.descarregar().unwrap();
    assert!(v.contas().escritas - antes <= 40, "{}", v.contas().escritas - antes);
    let mut v = montar(v.largar(), 1024);
    let n = v.abrir("/seguido").unwrap();
    let antes = v.contas().leituras;
    v.adiantar(n, 0, 256 << 10).unwrap();
    let mut p = vec![0; 256 << 10];
    assert_eq!(v.contas().leituras - antes, 4);
    v.ler(n, 0, &mut p).unwrap();
    assert!(p == b[..256 << 10] && v.contas().leituras - antes == 4);
    // Falha do disco é informada e não estraga o que já estava no cache.
    v.disco().ler_ruim = true;
    assert_eq!(v.ler(n, 512 << 10, &mut p), Err(Falha::Disco));
    assert_eq!(v.ler(n, 0, &mut p), Ok(256 << 10));
}

#[test]
fn hora_de_1601() {
    let mut sorte = Sorte(5);
    let mut t = 0u64;
    let mut antes = (0, 0, 0);
    while t < 200_000_000_000_000_000 {
        let h = Hora::de_1601(t);
        assert_eq!(h.desde_1601(), t, "{h:?}");
        assert!((1..=12).contains(&h.mes) && (1..=31).contains(&h.dia) && antes <= (h.ano, h.mes, h.dia), "{h:?}");
        antes = (h.ano, h.mes, h.dia);
        // Até um dia por vez, em segundos.
        t += (1 + sorte.ate(86_400)) * 10_000_000;
    }
    // Valor conhecido: 1º de janeiro de 1970.
    let h = Hora::de_1601(116_444_736_000_000_000);
    assert_eq!((h.ano, h.mes, h.dia, h.hora), (1970, 1, 1, 0));
}

/// O que uma seção exige do arquivo, e o que ele não pode mais fazer enquanto está mapeado.
#[test]
fn arquivo_mapeado() {
    use basculante_comum::arquivos::{Arquivos, Disposicao};
    for f in [Formato::Fat32, Formato::ExFat] {
        let mut a = Arquivos::novo(montar(vazio(f, 140_000, 1), 64));
        let (le, tudo) = (0x8000_0000, 0xc000_0000);
        let (h, _) = a.abrir("\\x", tudo, 7, Disposicao::CriarNovo, 0).unwrap();
        assert_eq!(a.para_mapear(h, 4, 0), Err(Falha::Vazio));
        assert_eq!(a.para_mapear(h, 2, 1), Err(Falha::SemMemoria));
        let no = a.para_mapear(h, 4, 5000).unwrap().0;
        assert_eq!((a.tamanho(h).unwrap(), a.para_mapear(h, 2, 0)), (5000, Ok((no, 5000))));
        assert_eq!(a.para_mapear(h, 0x20, 0), Err(Falha::AcessoNegado));
        let (so_le, _) = a.abrir("\\x", le, 7, Disposicao::AbrirExistente, 0).unwrap();
        assert_eq!((a.para_mapear(so_le, 4, 0), a.para_mapear(so_le, 8, 10)), (Err(Falha::AcessoNegado), Ok((no, 10))));

        a.segurar(no, false);
        assert_eq!((a.definir_tamanho(h, 4999), a.definir_tamanho(h, 9000)), (Err(Falha::Mapeado), Ok(())));
        assert_eq!(a.abrir("\\x", tudo, 7, Disposicao::CriarSempre, 0), Err(Falha::Mapeado));
        // Gravar pela memória não avisa a pasta, nem ao fechar.
        let (pasta, _) = a.abrir("\\", le, 7, Disposicao::AbrirExistente, 0x0200_0000).unwrap();
        a.vigiar(pasta, 4096, 0x17f, true).unwrap();
        let (outro, _) = a.abrir("\\x", tudo, 7, Disposicao::AbrirExistente, 0).unwrap();
        a.v.gravar(no, 10, &[1, 2, 3]).unwrap();
        a.fechar(outro).unwrap();
        assert_eq!((a.avisos_prontos(pasta, 4096), a.colher_avisos(pasta, 4096)), (0, Ok(None)));
        a.fechar(pasta).unwrap();
        // Some da pasta, mas continua servindo a quem o mapeou.
        a.excluir("\\x", false).unwrap();
        a.fechar(h).unwrap();
        a.fechar(so_le).unwrap();
        assert!(a.tem_mapeados() && a.abertos() == 0);
        a.v.gravar(no, 8000, &[7]).unwrap();
        let mut b = [0];
        assert_eq!((a.v.ler(no, 8000, &mut b), b), (Ok(1), [7]));
        a.largar(no, false).unwrap();
        assert!(!a.tem_mapeados());
        assert_eq!(a.abrir("\\x", le, 7, Disposicao::AbrirExistente, 0), Err(Falha::NaoExiste));
        let (h, _) = a.abrir("\\x", tudo, 7, Disposicao::CriarNovo, 0).unwrap();
        // No exFAT um arquivo pode ter esse tamanho; o que falta é espaço.
        let enorme = if f == Formato::ExFat { Falha::Cheio } else { Falha::SemMemoria };
        assert_eq!(a.para_mapear(h, 4, 1 << 62), Err(enorme));

        // Outro arquivo pode tomar o nome de um que só está na memória, que guarda o conteúdo.
        a.gravar(h, 0, b"velho").unwrap();
        let no = a.para_mapear(h, 4, 0).unwrap().0;
        a.segurar(no, false);
        let (n, _) = a.abrir("\\y", tudo, 7, Disposicao::CriarNovo, 0).unwrap();
        a.gravar(n, 0, b"novo").unwrap();
        a.fechar(n).unwrap();
        assert_eq!(a.mover("\\y", "\\x", true), Err(Falha::AcessoNegado));
        a.fechar(h).unwrap();
        // Quem pode gravar pela memória conta como quem grava; só para atributos ninguém disputa.
        a.pela_memoria.insert(no);
        let mut abrir = |acesso, divide| {
            let r = a.abrir("\\x", acesso, divide, Disposicao::AbrirExistente, 0);
            r.map(|(h, _)| a.fechar(h).unwrap())
        };
        for acesso in [le, 0x4000_0000, tudo, 0x1_0000] {
            assert_eq!((abrir(acesso, 5), abrir(acesso, 7)), (Err(Falha::EmUso), Ok(())), "{acesso:#x}");
        }
        assert_eq!(abrir(0x80, 0), Ok(()));
        a.mover("\\y", "\\x", true).unwrap();
        let mut b = [0; 5];
        assert_eq!((a.v.ler(no, 0, &mut b), &b), (Ok(5), b"velho"));
        a.largar(no, false).unwrap();
        let (h, _) = a.abrir("\\x", le, 7, Disposicao::AbrirExistente, 0).unwrap();
        assert_eq!((a.tamanho(h).unwrap(), a.abrir("\\y", le, 7, Disposicao::AbrirExistente, 0)), (4, Err(Falha::NaoExiste)));
        a.fechar(h).unwrap();
    }
}

/// Datas pedidas voltam depois de religar, no que cada formato guarda, e sobrevivem à troca de nome.
#[test]
fn datas_guardadas() {
    use basculante_comum::volume::{ACESSADO, CRIADO, GRAVADO};
    const SEGUNDO: u64 = 10_000_000;
    let dia = Hora { ano: 2001, mes: 2, dia: 28, hora: 0, minuto: 0, segundo: 0 }.desde_1601();
    let t = dia + (13 * 3600 + 7 * 60 + 5) * SEGUNDO + 6_789_012;
    for (f, por_grupo) in [(Formato::Fat32, 1), (Formato::ExFat, 8)] {
        let mut v = montar(vazio(f, 300_000, por_grupo), 64);
        let agora = v.agora.desde_1601();
        let n = v.criar("a", ARQUIVO).unwrap();
        let so_dia = |t: u64| if f == Formato::Fat32 { t - t % (86_400 * SEGUNDO) } else { t - t % (2 * SEGUNDO) };
        assert_eq!(v.item(n).datas[CRIADO], agora);
        for ruim in [1, dia - 40 * 365 * 86_400 * SEGUNDO, Hora { ano: 2108, ..Hora::default() }.desde_1601()] {
            assert_eq!(v.mudar_datas(n, [Some(ruim), None, None]), Err(Falha::Parametro), "{ruim}");
        }
        v.mudar_datas(n, [Some(t), Some(t), Some(t)]).unwrap();
        let certas = [t - t % 100_000, so_dia(t), if f == Formato::Fat32 { t - t % (2 * SEGUNDO) } else { t - t % 100_000 }];
        assert_eq!(v.item(n).datas, certas);
        v.renomear(n, "pasta nova com nome comprido.txt", false).unwrap();
        v.fechar(n).unwrap();
        v.descarregar().unwrap();
        let mut v = Volume::montar(v.largar(), 64).map_err(|e| e.0).unwrap();
        v.agora = Hora { ano: 2030, ..Hora::default() };
        let n = v.abrir("pasta nova com nome comprido.txt").unwrap();
        assert_eq!(v.item(n).datas, certas, "{f:?}");
        v.gravar(n, 0, b"oi").unwrap();
        let depois = v.item(n).datas;
        assert_eq!((depois[CRIADO], depois[GRAVADO]), (certas[CRIADO], v.agora.desde_1601()));
        assert_eq!(depois[ACESSADO], v.agora.desde_1601());
    }
}

/// Quem gravou em outro fuso: a hora lida é a deste computador.
#[test]
fn fuso_no_exfat() {
    use basculante_comum::volume::GRAVADO;
    const HORA: u64 = 36_000_000_000;
    let mut v = montar(vazio(Formato::ExFat, 300_000, 8), 64);
    // Três horas a menos que o universal, em quartos de hora.
    v.fuso = Some(-12);
    let n = v.criar("a", ARQUIVO).unwrap();
    let t = v.item(n).datas[GRAVADO];
    v.fechar(n).unwrap();
    v.descarregar().unwrap();
    let mut r = v.largar();
    for (fuso, esperado) in [(Some(-12), t), (Some(0), t + 3 * HORA), (Some(22), t + 8 * HORA + HORA / 2), (None, t)] {
        let mut v = Volume::montar(r, 64).map_err(|e| e.0).unwrap();
        v.fuso = fuso;
        let n = v.abrir("a").unwrap();
        assert_eq!(v.item(n).datas[GRAVADO], esperado, "{fuso:?}");
        v.fechar(n).unwrap();
        v.descarregar().unwrap();
        r = v.largar();
    }
}

#[test]
fn rotulo_do_volume() {
    let largo = |t: &str| t.encode_utf16().collect::<Vec<u16>>();
    for (f, por_grupo, fica) in [(Formato::Fat32, 1, "MEU DISCO"), (Formato::ExFat, 8, "Meu disco")] {
        let mut v = montar(vazio(f, 300_000, por_grupo), 64);
        assert_eq!(v.rotulo(), Ok(vec![]));
        // Com a pasta cheia de itens antes e depois dele.
        for i in 0..40 {
            let n = v.criar(&format!("arquivo de nome comprido {i}"), ARQUIVO).unwrap();
            v.fechar(n).unwrap();
            if i == 20 {
                v.mudar_rotulo(&largo("Meu disco")).unwrap();
            }
        }
        assert_eq!(v.mudar_rotulo(&largo("doze letras!")), Err(Falha::RotuloComprido));
        assert_eq!(v.mudar_rotulo(&largo("a/b")), Err(Falha::NomeInvalido));
        v.descarregar().unwrap();
        let mut v = montar(v.largar(), 64);
        assert_eq!(v.rotulo(), Ok(largo(fica)));
        assert_eq!(arvore(&mut v).len(), 40);
        v.mudar_rotulo(&[]).unwrap();
        assert_eq!(v.rotulo(), Ok(vec![]));
        assert_eq!(arvore(&mut v).len(), 40);
    }
}

/// Itens e pedaços do exFAT que não conhecemos: o espaço deles não se perde nem é dado a outro.
#[test]
fn exfat_desconhecido() {
    let mut v = montar(vazio(Formato::ExFat, 300_000, 8), 64);
    // Dois grupos com dono, cujos nomes viram outra coisa logo abaixo, e um arquivo comum.
    let mut grupos = vec![];
    for nome in ["p", "q", "x"] {
        let n = v.criar(nome, ARQUIVO).unwrap();
        if nome != "x" {
            v.gravar(n, 0, &[7; 100]).unwrap();
            grupos.push(v.item(n).primeiro);
        }
        v.fechar(n).unwrap();
    }
    v.descarregar().unwrap();
    let mut r = v.largar();
    // O setor da pasta principal é o que tem o nome "x" no terceiro item.
    let setor = *r.setores.iter().find(|(_, b)| {
        b.as_chunks::<32>().0.windows(3).any(|s| s[0][0] == 0x85 && s[1][0] == 0xc0 && s[2][..4] == [0xc1, 0, b'x', 0])
    }).unwrap().0;
    let b = r.setores.get_mut(&setor).unwrap();
    let s = b.as_chunks_mut::<32>().0;
    let de: Vec<usize> = (0..16).filter(|i| s[*i][0] == 0x85).collect();
    assert_eq!((de.len(), s[de[2] + 3][0]), (3, 0), "cabe mais um pedaço");
    let espaco = |s: &mut [u8; 32], g: u32| {
        s[20..24].copy_from_slice(&g.to_le_bytes());
        s[24..32].copy_from_slice(&100u64.to_le_bytes());
    };
    // "p" vira um principal desconhecido com um secundário que tem o grupo; "q" some, e o grupo dele
    // passa a ser de um pedaço a mais de "x".
    s[de[0]..de[0] + 3].fill([0; 32]);
    (s[de[0]][0], s[de[0]][1], s[de[0] + 1][0], s[de[0] + 1][1], s[de[0] + 2][0]) = (0xa7, 1, 0xe7, 3, 5);
    espaco(&mut s[de[0] + 1], grupos[0]);
    (0..3).for_each(|i| s[de[1] + i][0] &= 0x7f);
    let x = de[2];
    s[x][1] = 3;
    s[x + 3] = [0; 32];
    (s[x + 3][0], s[x + 3][1]) = (0xe5, 3);
    espaco(&mut s[x + 3], grupos[1]);
    let soma = s[x..x + 4].as_flattened().iter().enumerate().filter(|(i, _)| !matches!(i, 2 | 3))
        .fold(0u16, |s, (_, x)| s.rotate_right(1).wrapping_add((*x).into()));
    s[x][2..4].copy_from_slice(&soma.to_le_bytes());
    // Marcado como em uso, para o conserto passar.
    r.setores.get_mut(&0).unwrap()[106] |= 2;
    {
        // Outro arquivo toma o nome de "x", que só está na memória: o pedaço passa a ser do novo, e
        // largar o antigo não solta o espaço dele.
        let mut v = montar(r.clone(), 64);
        let livres = v.espaco().0;
        let x = v.abrir("x").unwrap();
        v.segurar(x, false);
        v.fechar(x).unwrap();
        let z = v.criar("z", ARQUIVO).unwrap();
        v.renomear(z, "x", true).unwrap();
        v.fechar(z).unwrap();
        v.desligar_da_memoria(x, false);
        v.fechar(x).unwrap();
        v.descarregar().unwrap();
        assert_eq!(v.espaco().0, livres);
        let mut r = v.largar();
        r.setores.get_mut(&0).unwrap()[106] |= 2;
        assert_eq!(montar(r, 64).conserto.grupos_soltos, 0);
    }
    let mut v = montar(r, 64);
    assert!(v.conserto.feito);
    assert_eq!((v.conserto.grupos_soltos, v.conserto.itens_ruins), (0, 0));
    let livres = v.espaco().0;
    let n = v.abrir("x").unwrap();
    // Mudar o nome não leva o pedaço desconhecido, e o espaço dele fica livre.
    v.renomear(n, "y", false).unwrap();
    v.fechar(n).unwrap();
    v.descarregar().unwrap();
    assert_eq!(v.espaco().0, livres + 4096);
    let mut r = v.largar();
    r.setores.get_mut(&0).unwrap()[106] |= 2;
    let mut v = montar(r, 64);
    assert_eq!((v.conserto.grupos_soltos, v.conserto.itens_ruins), (0, 0));
    assert_eq!(arvore(&mut v).into_keys().collect::<Vec<_>>(), ["/y"]);
}

/// Discos que se dizem de setores maiores, até 4096 bytes.
#[test]
fn setores_maiores() {
    for (f, g, k) in [(Formato::Fat32, 8, 8), (Formato::Fat32, 8, 2), (Formato::ExFat, 8, 8), (Formato::ExFat, 16, 4)] {
        let mut r = Ram::nova(u64::from(g) * 70_000);
        formatar_em(&mut r, f, g, k).unwrap();
        let mut v = montar(r, 64);
        let (mut m, mut s) = (Arvore::new(), Sorte(5 + u64::from(k)));
        for _ in 0..3 {
            (0..300).for_each(|_| passo(&mut v, &mut m, &mut s).unwrap());
            v.descarregar().unwrap();
            let mut r = v.largar();
            // Marca como em uso, para o conserto percorrer tudo.
            let mut b = [0; 512];
            if f == Formato::ExFat {
                r.ler(0, &mut b).unwrap();
                b[106] |= 2;
                r.gravar(0, &b).unwrap();
            } else {
                r.ler(u64::from(32 * k), &mut b).unwrap();
                b[7] &= !8;
                r.gravar(u64::from(32 * k), &b).unwrap();
            }
            v = montar(r, 200);
            let c = v.conserto;
            assert!(c.feito && (c.grupos_soltos, c.itens_ruins, c.tamanhos) == (0, 0, 0), "{f:?} {k}: {c:?}");
            assert_eq!(arvore(&mut v), m, "{f:?} {k}");
        }
    }
}

/// O cache muda de tamanho com o volume em uso, sem perder o que ainda não foi ao disco.
#[test]
fn cache_que_muda_de_tamanho() {
    let mut v = montar(vazio(Formato::ExFat, 200_000, 8), 4000);
    let dados: Vec<u8> = (0..8 << 20).map(|i: u32| (i / 7) as u8).collect();
    let n = v.criar("/grande", 0x20).unwrap();
    v.gravar(n, 0, &dados[..4 << 20]).unwrap();
    v.descarregar().unwrap();
    assert!(v.blocos() > 1000);
    // O que espera ir ao disco fica; o resto sai na hora.
    v.gravar(n, 4 << 20, &dados[4 << 20..5 << 20]).unwrap();
    v.mudar_cache(0);
    assert!((256..400).contains(&v.blocos()), "{}", v.blocos());
    v.descarregar().unwrap();
    v.mudar_cache(0);
    assert!(v.blocos() <= 64, "{}", v.blocos());
    v.mudar_cache(6000);
    v.gravar(n, 5 << 20, &dados[5 << 20..]).unwrap();
    assert!(ler_tudo(&mut v, n).unwrap() == dados);
    assert!(v.blocos() > 2000);
    v.fechar(n).unwrap();
    v.descarregar().unwrap();
    conferir_estrutura(v.largar());
}

/// Quem ganha um nome solto há pouco fica com a data de criação de quem o tinha.
#[test]
fn nome_solto_ha_pouco() {
    for (f, g) in TIPOS {
        let mut v = montar(vazio(f, 140_000 * u64::from(g.min(2)), g), 64);
        const VELHA: u64 = 130_000_000_000_000_000;
        let criar = |v: &mut Volume<Ram>, c: &str, velha: bool| {
            let n = v.criar(c, 0x20).unwrap();
            if velha {
                v.mudar_datas(n, [Some(VELHA), None, None]).unwrap();
            }
            let d = v.item(n).datas[0];
            v.fechar(n).unwrap();
            d == VELHA
        };
        let tirar = |v: &mut Volume<Ram>, c: &str| {
            let n = v.abrir(c).unwrap();
            v.apagar(n).unwrap();
            v.fechar(n).unwrap();
        };
        assert!(criar(&mut v, "/Um nome comprido.txt", true));
        tirar(&mut v, "/um nome comprido.txt");
        assert!(criar(&mut v, "/UM NOME comprido.txt", false), "excluído e criado");
        // Gravar em um novo e trocar os nomes.
        assert!(!criar(&mut v, "/novo", false));
        let n = v.abrir("/Um nome comprido.txt").unwrap();
        v.renomear(n, "/antigo", false).unwrap();
        v.fechar(n).unwrap();
        let n = v.abrir("/novo").unwrap();
        v.renomear(n, "/Um nome comprido.txt", false).unwrap();
        assert_eq!(v.item(n).datas[0], VELHA);
        v.fechar(n).unwrap();
        // Em outra pasta, ou tarde demais, não.
        v.criar("/p", 0x10).and_then(|n| v.fechar(n)).unwrap();
        tirar(&mut v, "/Um nome comprido.txt");
        assert!(!criar(&mut v, "/p/Um nome comprido.txt", false));
        v.agora.segundo += 20;
        assert!(!criar(&mut v, "/Um nome comprido.txt", false));
        v.descarregar().unwrap();
        conferir_estrutura(v.largar());
    }
}
