//! Provas da K08 fora do kernel: transações, limites, arquivos estragados e quedas de energia.
//! A igualdade com o Windows é provada por `basculante-diferencial ... registro`.

use basculante_comum::arquivos::Arquivos;
use basculante_comum::cache::{Disco, FalhaDeDisco};
use basculante_comum::formatar::formatar;
use basculante_comum::registro::disco::{Guarda, Trabalho};
use basculante_comum::registro::*;
use basculante_comum::seguranca;
use basculante_comum::volume::{Formato, Volume};
use std::collections::HashMap;

fn u(t: &str) -> Vec<u16> {
    t.encode_utf16().collect()
}

struct Sorte(u64);
impl Sorte {
    fn ate(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) % n
    }
}

/// Tudo o que há no registro, em texto. Com `fica`, só o que sobrevive ao desligamento.
fn retrato(r: &mut Registro) -> String {
    retrato_em(r, None)
}

fn retrato_em(r: &mut Registro, t: Option<u32>) -> String {
    fn chave(r: &mut Registro, a: u32, fundo: usize, s: &mut String) {
        let x = r.resumo(a).unwrap();
        *s += &format!(" {:?} {}\n", x.maiores, x.hora);
        for i in 0..x.valores {
            let v = r.valor_numero(a, i).unwrap();
            *s += &format!("{:fundo$}={} {} {:?}\n", "", String::from_utf16_lossy(&v.nome), v.tipo, v.dados);
        }
        for i in 0..x.filhos {
            let nome = r.filho(a, i).unwrap().0.to_vec();
            *s += &format!("{:fundo$}[{}]", "", String::from_utf16_lossy(&nome));
            let f = r.abrir(a, &nome).unwrap();
            chave(r, f, fundo + 1, s);
            r.fechar(f).unwrap();
        }
    }
    let a = r.raiz(t).unwrap();
    let mut s = String::new();
    chave(r, a, 0, &mut s);
    r.fechar(a).unwrap();
    s
}

fn chave(r: &mut Registro, c: &str) -> u32 {
    let raiz = r.raiz(None).unwrap();
    let a = r.criar(raiz, &u(c), false).unwrap().0;
    r.fechar(raiz).unwrap();
    a
}

#[test]
fn transacao_e_tudo_ou_nada() {
    let mut r = Registro::default();
    let fora = chave(&mut r, "app");
    r.por_valor(fora, &u("v"), 4, &[1]).unwrap();
    r.avisar(fora, true, 5, 7).unwrap();
    let t = r.comecar().unwrap();
    let raiz = r.raiz(Some(t)).unwrap();
    let dentro = r.abrir(raiz, &u("app")).unwrap();
    r.por_valor(dentro, &u("v"), 4, &[2]).unwrap();
    let (nova, _) = r.criar(dentro, &u("x\\y"), false).unwrap();
    r.por_valor(nova, &u("z"), 3, &[3]).unwrap();
    // Dentro se vê; fora ainda não, e ninguém é avisado.
    assert_eq!(r.valor(dentro, &u("v")).unwrap().dados, [2]);
    assert_eq!(r.valor(fora, &u("v")).unwrap().dados, [1]);
    assert_eq!(r.abrir(fora, &u("x")), Err(NAO_EXISTE));
    assert!(r.recolher_sinais().is_empty());
    r.confirmar(t).unwrap();
    assert_eq!(r.recolher_sinais(), [7]);
    assert_eq!(r.valor(fora, &u("v")).unwrap().dados, [2]);
    let y = r.abrir(fora, &u("X\\Y")).unwrap();
    assert_eq!(r.valor(y, &u("Z")).unwrap().dados, [3]);
    // As aberturas da transação acabaram com ela.
    assert_eq!(r.valor(dentro, &u("v")), Err(TRANSACAO_ACABOU));
    assert_eq!(r.confirmar(t), Err(TRANSACAO_ACABOU));
    r.fechar(dentro).unwrap();

    let antes = retrato(&mut r);
    let t = r.comecar().unwrap();
    let raiz = r.raiz(Some(t)).unwrap();
    r.excluir_arvore(raiz, Some(&u("app"))).unwrap();
    assert_eq!(r.resumo(raiz).unwrap().filhos, 0);
    r.desistir(t).unwrap();
    assert_eq!(retrato(&mut r), antes);
}

#[test]
fn quem_confirma_primeiro_ganha() {
    let mut r = Registro::default();
    let a = chave(&mut r, "a");
    let b = chave(&mut r, "b");
    let abrir = |r: &mut Registro, c: &str| {
        let t = r.comecar().unwrap();
        let raiz = r.raiz(Some(t)).unwrap();
        (t, r.abrir(raiz, &u(c)).unwrap())
    };
    // Na mesma chave, o segundo perde e nada dele vale.
    let (t1, x) = abrir(&mut r, "a");
    let (t2, y) = abrir(&mut r, "a");
    r.por_valor(x, &u("v"), 4, &[1]).unwrap();
    r.por_valor(y, &u("w"), 4, &[2]).unwrap();
    r.confirmar(t2).unwrap();
    assert_eq!(r.confirmar(t1), Err(TRANSACAO_EM_CONFLITO));
    assert!(r.valor(a, &u("v")).is_err());
    // Em chaves diferentes, os dois valem.
    let (t1, x) = abrir(&mut r, "a");
    let (t2, y) = abrir(&mut r, "b");
    r.por_valor(x, &u("v"), 4, &[1]).unwrap();
    r.por_valor(y, &u("v"), 4, &[2]).unwrap();
    r.confirmar(t1).unwrap();
    r.confirmar(t2).unwrap();
    assert_eq!(r.valor(a, &u("v")).unwrap().dados, [1]);
    assert_eq!(r.valor(b, &u("v")).unwrap().dados, [2]);
    // A chave sumiu de fora.
    let (t, x) = abrir(&mut r, "b");
    r.por_valor(x, &u("v"), 4, &[9]).unwrap();
    r.excluir(b, &[]).unwrap();
    assert_eq!(r.confirmar(t), Err(TRANSACAO_EM_CONFLITO));
}

/// Transações sorteadas contra um modelo: confirmada é igual a fazer tudo de uma vez fora dela.
#[test]
fn transacoes_sorteadas() {
    let mut s = Sorte(77);
    let mut conflitos = 0;
    for volta in 0..400 {
        // Uma transação segue as chaves, e o modelo segue os nomes: trocar nomes com mais de uma em
        // andamento daria respostas diferentes, e certas.
        let maximo = if volta % 2 == 0 { 1 } else { 4 };
        let mut r = Registro::default();
        let mut m = Registro::default();
        type Operacoes = Vec<(u64, u64, u64, u64)>;
        let mut abertas: Vec<(u32, Operacoes, bool)> = Vec::new();
        for _ in 0..60 {
            match s.ate(12) {
                0 if abertas.len() < maximo => abertas.push((r.comecar().unwrap(), Vec::new(), false)),
                1 | 2 if !abertas.is_empty() => {
                    let (t, ops, _) = abertas.remove(s.ate(abertas.len() as u64) as usize);
                    match r.confirmar(t) {
                        Ok(()) => ops.iter().for_each(|o| _ = operar(&mut m, None, *o)),
                        Err(e) => {
                            assert_eq!(e, TRANSACAO_EM_CONFLITO);
                            conflitos += 1;
                        }
                    }
                }
                3 if !abertas.is_empty() => {
                    let (t, ..) = abertas.remove(0);
                    r.desistir(t).unwrap();
                }
                _ => {
                    let mut op = (s.ate(5), s.ate(4), s.ate(4), s.ate(3));
                    let fora = abertas.is_empty() || s.ate(4) == 0;
                    if maximo > 1 || fora && !abertas.is_empty() {
                        op.0 %= 4;
                    }
                    if fora {
                        assert_eq!(operar(&mut r, None, op), operar(&mut m, None, op));
                    } else {
                        let i = s.ate(abertas.len() as u64) as usize;
                        // Só o que mudou algo dentro precisa se repetir fora.
                        let t = Some(abertas[i].0);
                        let antes = retrato_em(&mut r, t);
                        if operar(&mut r, t, op).is_ok() && retrato_em(&mut r, t) != antes {
                            abertas[i].1.push(op);
                        }
                    }
                }
            }
            assert_eq!(retrato(&mut r), retrato(&mut m));
        }
    }
    assert!(conflitos > 50, "{conflitos} conflitos");
}

fn operar(r: &mut Registro, t: Option<u32>, (o, a, b, c): (u64, u64, u64, u64)) -> Result<(), u32> {
    let raiz = r.raiz(t).unwrap();
    let nome = u(["a", "b", "a\\b", "b\\a"][a as usize]);
    let feito = match o {
        0 => r.criar(raiz, &nome, false).map(|x| r.fechar(x.0).unwrap()),
        1 | 2 => r.abrir(raiz, &nome).and_then(|x| {
            let f = if o == 1 { r.por_valor(x, &[b as u16 + 65], 4, &[c as u8]) } else { r.tirar_valor(x, &[b as u16 + 65]) };
            r.fechar(x).unwrap();
            f
        }),
        3 => r.excluir_arvore(raiz, Some(&nome)),
        _ => r.renomear(raiz, &nome, &[b as u16 + 97]),
    };
    r.fechar(raiz).unwrap();
    feito
}

#[test]
fn limites() {
    let mut r = Registro::default();
    let a = chave(&mut r, "a");
    let grande = vec![7; MAXIMO_VALOR + 1];
    assert_eq!(r.por_valor(a, &u("v"), 3, &grande), Err(SEM_RECURSOS));
    let mut n = 0;
    while r.por_valor(a, &u(&n.to_string()), 3, &grande[1..]).is_ok() {
        n += 1;
    }
    assert!((14..=16).contains(&n), "{n} valores do maior tamanho");
    // Diminuir continua possível, e o espaço volta.
    r.tirar_valor(a, &u("0")).unwrap();
    r.por_valor(a, &u("0"), 3, &grande[1..]).unwrap();
    // As transações dividem o mesmo limite.
    r.excluir_arvore(a, None).unwrap();
    let t = r.comecar().unwrap();
    let raiz = r.raiz(Some(t)).unwrap();
    let mut n = 0;
    while r.por_valor(raiz, &u("v"), 3, &vec![n; MAXIMO_VALOR]).is_ok() {
        n += 1;
    }
    assert!((14..=16).contains(&n), "{n} regravações em uma transação");
    r.desistir(t).unwrap();
    let mut abertas = Vec::new();
    while let Ok(t) = r.comecar() {
        abertas.push(t);
    }
    assert_eq!(abertas.len(), MAXIMO_TRANSACOES);

    let mut r = Registro::default();
    let fundo = vec!["n"; MAXIMO_FUNDO].join("\\");
    let a = chave(&mut r, &fundo);
    assert_eq!(r.criar(a, &u("n"), false), Err(PARAMETRO));
    let raiz = r.raiz(None).unwrap();
    r.excluir_arvore(raiz, None).unwrap();
    assert_eq!(r.resumo(raiz).unwrap().filhos, 0);
}

#[test]
fn volatil_nao_vai_para_o_disco() {
    let mut r = Registro::default();
    let raiz = r.raiz(None).unwrap();
    let (v, _) = r.criar(raiz, &u("some\\tudo"), true).unwrap();
    r.por_valor(v, &u("x"), 4, &[1]).unwrap();
    assert!(!r.falta_guardar());
    let a = chave(&mut r, "fica");
    r.por_valor(a, &u("x"), 4, &[1]).unwrap();
    let Trabalho::Anexar(d) = r.trabalho(false) else { panic!("devia anexar") };
    let (mut do_diario, _) = Registro::carregar(&[], &d).unwrap();
    let (mut da_foto, _) = Registro::carregar(&r.retrato().bytes(), &[]).unwrap();
    for r in [&mut do_diario, &mut da_foto] {
        let raiz = r.raiz(None).unwrap();
        assert_eq!(r.resumo(raiz).unwrap().filhos, 1);
        assert!(r.abrir(raiz, &u("fica")).is_ok());
    }
}

/// Bytes sorteados nos arquivos nunca derrubam a leitura nem criam o que não foi gravado.
#[test]
fn arquivos_estragados() {
    let mut s = Sorte(5);
    let mut r = Registro::default();
    let mut retratos = vec![retrato(&mut r)];
    let mut diario = Vec::new();
    for i in 0..40 {
        r.agora = i;
        while operar(&mut r, None, (s.ate(5), s.ate(4), s.ate(4), s.ate(200))).is_err() {}
        if let Trabalho::Anexar(d) = r.trabalho(false) {
            diario.extend(d);
        }
        retratos.push(retrato(&mut r));
    }
    let foto = r.retrato().bytes();
    for _ in 0..20_000 {
        let mut d = diario.clone();
        match s.ate(3) {
            0 => d.truncate(s.ate(d.len() as u64) as usize),
            1 => {
                let i = s.ate(d.len() as u64) as usize;
                d[i] ^= 1 << s.ate(8);
            }
            _ => {
                let i = s.ate(d.len() as u64) as usize;
                let n = s.ate(300) as usize;
                d.iter_mut().skip(i).take(n).for_each(|b| *b = s.ate(256) as u8);
            }
        }
        let (mut lido, vale) = Registro::carregar(&[], &d).expect("o diário só encurta");
        assert!(vale <= d.len());
        assert!(retratos.contains(&retrato(&mut lido)));
        let mut f = foto.clone();
        let i = s.ate(f.len() as u64) as usize;
        f[i] ^= 1 << s.ate(8);
        assert!(Registro::carregar(&f, &[]).is_none());
        f = foto.clone();
        f.truncate(i);
        assert!(i == 0 || Registro::carregar(&f, &[]).is_none());
    }
}

#[derive(Clone, Default)]
struct Ram {
    setores: HashMap<u64, [u8; 512]>,
    total: u64,
    soltos: Vec<(u64, [u8; 512])>,
    corte: Option<u64>,
}

impl Ram {
    fn desligar(mut self, s: &mut Sorte) -> Self {
        let mut antigos = HashMap::new();
        for (n, b) in self.soltos.drain(..) {
            antigos.entry(n).or_insert(b);
        }
        for (n, b) in antigos {
            if s.ate(2) == 0 {
                self.setores.insert(n, b);
            }
        }
        self.corte = None;
        self
    }
}

impl Disco for Ram {
    fn ler(&mut self, setor: u64, b: &mut [u8]) -> Result<(), FalhaDeDisco> {
        if setor + (b.len() / 512) as u64 > self.total {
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

fn montar(r: Ram) -> Arquivos<Ram> {
    Arquivos::novo(Volume::montar(r, 256).map_err(|e| e.0).unwrap())
}

/// Falta de energia em qualquer gravação, com setores que chegam ou não: ao ligar, o registro está
/// em um dos estados pelos quais passou desde a última descarga, nunca em um meio-termo.
#[test]
fn quedas_de_energia() {
    let (mut cortes, mut fotos) = (0, 0);
    for formato in [Formato::Fat32, Formato::ExFat] {
        let mut s = Sorte(9);
        let mut ram = Ram { total: 140_000, ..Ram::default() };
        formatar(&mut ram, formato, 1).unwrap();
        let mut guardado = vec![retrato(&mut Registro::default())];
        for volta in 0..400u64 {
            let mut a = montar(ram);
            let (mut g, mut r, ruim) = Guarda::abrir(&mut a).unwrap();
            assert!(!ruim, "volta {volta}");
            let agora = retrato(&mut r);
            assert!(guardado.contains(&agora), "volta {volta}: estado que nunca existiu\n{agora}");
            a.v.descarregar().unwrap();
            guardado = vec![agora];
            a.v.disco().corte = Some(s.ate(90));
            for _ in 0..30 {
                r.agora += 1;
                for _ in 0..1 + s.ate(4) {
                    if s.ate(5) == 0 {
                        // Uma transação grande vale inteira ou nada.
                        let t = r.comecar().unwrap();
                        for _ in 0..6 {
                            let _ = operar(&mut r, Some(t), (s.ate(5), s.ate(4), s.ate(4), s.ate(200)));
                        }
                        r.confirmar(t).unwrap();
                    } else {
                        let _ = operar(&mut r, None, (s.ate(5), s.ate(4), s.ate(4), s.ate(200)));
                    }
                    guardado.push(retrato(&mut r));
                }
                let t = r.trabalho(s.ate(6) == 0);
                fotos += u32::from(matches!(t, Trabalho::Foto(_)));
                let foi = g.salvar(&mut a, &t).and_then(|_| if s.ate(3) == 0 { a.v.descarregar().map(|_| true) } else { Ok(false) });
                match foi {
                    Ok(true) => _ = guardado.drain(..guardado.len() - 1),
                    Ok(false) => {}
                    Err(_) => {
                        cortes += 1;
                        break;
                    }
                }
            }
            ram = std::mem::take(a.v.disco()).desligar(&mut s);
        }
    }
    assert!(cortes > 300 && fotos > 200, "{cortes} cortes, {fotos} fotos");
}

/// Depois de um disco cheio, nada se perde: a próxima gravação leva o que faltou.
#[test]
fn falha_ao_guardar() {
    let mut ram = Ram { total: 140_000, ..Ram::default() };
    formatar(&mut ram, Formato::Fat32, 1).unwrap();
    let mut a = montar(ram);
    let (mut g, mut r, _) = Guarda::abrir(&mut a).unwrap();
    for i in 0..20 {
        let c = chave(&mut r, "x");
        r.por_valor(c, &u(&i.to_string()), 4, &[i]).unwrap();
        let t = r.trabalho(i % 5 == 0);
        if i % 2 == 0 {
            a.v.disco().corte = Some(0);
            let foi = g.salvar(&mut a, &t).and_then(|_| a.v.descarregar());
            a.v.disco().corte = None;
            if foi.is_err() {
                r.devolver(t);
            }
        } else {
            g.salvar(&mut a, &t).unwrap();
        }
    }
    let t = r.trabalho(false);
    g.salvar(&mut a, &t).unwrap();
    a.v.descarregar().unwrap();
    let mut a = montar(std::mem::take(a.v.disco()));
    let (_, mut lido, _) = Guarda::abrir(&mut a).unwrap();
    assert_eq!(retrato(&mut lido), retrato(&mut r));
}

#[test]
fn foto_estragada_e_posta_de_lado() {
    let mut ram = Ram { total: 140_000, ..Ram::default() };
    formatar(&mut ram, Formato::ExFat, 1).unwrap();
    let mut a = montar(ram);
    let no = a.v.criar("\\registro.dat", 0x20).unwrap();
    a.v.gravar(no, 0, &[1; 5000]).unwrap();
    a.v.fechar(no).unwrap();
    let (mut g, mut r, ruim) = Guarda::abrir(&mut a).unwrap();
    assert!(ruim);
    chave(&mut r, "nova");
    let t = r.trabalho(false);
    g.salvar(&mut a, &t).unwrap();
    assert_eq!(a.atributos("\\registro.rui"), Ok(0x20));
    a.v.descarregar().unwrap();
    let mut a = montar(std::mem::take(a.v.disco()));
    let (_, mut lido, ruim) = Guarda::abrir(&mut a).unwrap();
    assert!(!ruim);
    assert_eq!(retrato(&mut lido), retrato(&mut r));
}

#[test]
fn seguranca_das_chaves() {
    use basculante_comum::seguranca::*;
    let regra = |n: u32, acesso| Regra { tipo: 0, sinais: 2, acesso, quem: Sid::novo(5, &[21, n]) };
    let d = |v: Vec<Regra>| Descritor { dono: Some(Sid::novo(5, &[18])), grupo: Some(Sid::novo(5, &[18])), permissoes: Some(v), sistema: None };
    let mut r = Registro::default();
    r.raiz_padrao(d(vec![regra(1, 0xf003f)]));
    r.raiz_padrao(d(vec![]));
    let raiz = r.raiz(None).unwrap();
    // Cada nível recebe o descritor do de cima e diz se é o último.
    let mut vistos = Vec::new();
    let (a, _) = r.criar_com(raiz, &u("A\\B\\C"), Jeito::default(), |mae, ultima| {
        vistos.push((mae.permissoes.as_ref().unwrap().len(), ultima));
        let mut d = mae.clone();
        d.permissoes.as_mut().unwrap().push(regra(9, 1));
        Ok(d)
    }).unwrap();
    assert_eq!(vistos, [(1, false), (2, false), (3, true)]);
    assert_eq!(r.seguranca(a).unwrap().permissoes.as_ref().unwrap().len(), 4);
    // Uma recusa no meio deixa o que já foi criado.
    let mut n = 0;
    let e = r.criar_com(raiz, &u("X\\Y\\Z"), Jeito::default(), |mae, _| { n += 1; if n == 3 { Err(NEGADO) } else { Ok(mae.clone()) } });
    assert_eq!(e, Err(NEGADO));
    assert!(r.abrir(raiz, &u("X\\Y")).is_ok());
    assert_eq!(r.abrir(raiz, &u("X\\Y\\Z")), Err(NAO_EXISTE));
    // Trocar avisa só quem pediu esse filtro, e listas que não cabem são recusadas.
    r.avisar(a, false, AVISA_VALOR, 1).unwrap();
    let b = r.abrir(raiz, &u("a\\b\\c")).unwrap();
    r.avisar(b, false, AVISA_SEGURANCA, 2).unwrap();
    r.proteger(a, d(vec![regra(3, 5)])).unwrap();
    assert_eq!(r.recolher_sinais(), [2]);
    assert_eq!(r.proteger(a, d(vec![regra(3, 5); 4000])), Err(HERANCA_GRANDE));
    // Dentro de uma transação, só vale depois de confirmar.
    let t = r.comecar().unwrap();
    let c = r.em(a, t).unwrap();
    r.proteger(c, d(vec![regra(4, 6)])).unwrap();
    assert_eq!(r.seguranca(a).unwrap().permissoes.as_ref().unwrap()[0].acesso, 5);
    r.confirmar(t).unwrap();
    assert_eq!(r.seguranca(a).unwrap().permissoes.as_ref().unwrap()[0].acesso, 6);
    let x = r.abrir(raiz, &u("A")).unwrap();
    assert_eq!(r.todas_abaixo(x, |d| d.permissoes.as_ref().unwrap()[0].acesso == 0xf003f), Ok(false));
    // O diário e a foto trazem tudo de volta.
    let Trabalho::Anexar(diario) = r.trabalho(false) else { panic!("devia anexar") };
    let foto = r.retrato().bytes();
    for (foto, diario) in [(&[][..], &diario[..]), (&foto[..], &[][..]), (&foto[..], &diario[..])] {
        let (mut v, _) = Registro::carregar(foto, diario).unwrap();
        v.raiz_padrao(d(vec![regra(1, 0xf003f)]));
        let raiz2 = v.raiz(None).unwrap();
        for c in ["", "A", "A\\B", "A\\B\\C", "X", "X\\Y"] {
            let (i, j) = (v.abrir(raiz2, &u(c)).unwrap(), r.abrir(raiz, &u(c)).unwrap());
            assert_eq!(v.seguranca(i).unwrap(), r.seguranca(j).unwrap(), "{c}");
        }
    }
    // Uma foto cortada entre dois grupos não vale.
    for n in 1..foto.len() {
        assert!(Registro::carregar(&foto[..n], &[]).is_none(), "cortada em {n}");
    }
}

#[test]
fn aviso_acaba_com_a_thread() {
    let mut r = Registro::default();
    let a = chave(&mut r, "A");
    let b = chave(&mut r, "A");
    r.avisar_thread(a, false, AVISA_NOME, 1, Some(7)).unwrap();
    r.avisar_thread(b, false, AVISA_NOME | AVISO_SEM_THREAD, 2, Some(7)).unwrap();
    r.thread_acabou(8);
    assert!(r.recolher_sinais().is_empty());
    r.thread_acabou(7);
    assert_eq!(r.recolher_sinais(), [1]);
    chave(&mut r, "A\\B");
    assert_eq!(r.recolher_sinais(), [2]);
}

fn com_classe(classe: &[u16]) -> Jeito<'_> {
    Jeito { classe, ..Jeito::default() }
}

/// Os números são os que o Windows deu em um registro particular (modo `classes` do comparador).
#[test]
fn classe_das_chaves() {
    let igual = |m: &seguranca::Descritor, _: bool| Ok(m.clone());
    let mut r = Registro::default();
    let raiz = r.raiz(None).unwrap();
    let (a, _) = r.criar_com(raiz, &u("a"), com_classe(&u("Alfa")), igual).unwrap();
    // Abrir de novo com outra não troca.
    assert!(r.criar_com(raiz, &u("a"), com_classe(&u("Outra")), igual).unwrap().1);
    assert_eq!(r.classe(a), Ok(&u("Alfa")[..]));
    r.criar_com(raiz, &u("p\\q\\r"), com_classe(&u("Funda")), igual).unwrap();
    let p = r.abrir(raiz, &u("p")).unwrap();
    assert_eq!((r.classe(p).unwrap(), r.resumo(p).unwrap().maiores.classe), (&u("Funda")[..], 5));
    let grande = vec![b'k' as u16; MAXIMO_CLASSE];
    r.criar_com(raiz, &u("g"), com_classe(&grande), igual).unwrap();
    let demais = vec![b'k' as u16; MAXIMO_CLASSE + 1];
    assert_eq!(r.criar_com(raiz, &u("h"), com_classe(&demais), igual), Err(CLASSE_COMPRIDA));
    r.excluir(raiz, &u("g")).unwrap();
    assert_eq!(r.resumo(raiz).unwrap().maiores.classe, 32766);
    r.renomear(raiz, &u("a"), &u("n")).unwrap();
    assert_eq!(r.classe(a), Ok(&u("Alfa")[..]));

    // Volta do diário e da foto, com o maior que já houve.
    let Trabalho::Anexar(diario) = r.trabalho(false) else { panic!("há o que anexar") };
    let foto = r.retrato().bytes();
    for (foto, diario) in [(&[][..], &diario[..]), (&foto[..], &[][..])] {
        let (mut v, _) = Registro::carregar(foto, diario).unwrap();
        let raiz = v.raiz(None).unwrap();
        assert_eq!(v.filho_com_classe(raiz, 0).unwrap().1, &u("Alfa")[..]);
        assert_eq!(v.resumo(raiz).unwrap().maiores.classe, 32766);
    }
}

#[test]
fn atalhos() {
    let igual = |m: &seguranca::Descritor, _: bool| Ok(m.clone());
    let atalho = Jeito { atalho: true, ..Jeito::default() };
    let bytes = |t: &str| u(t).iter().flat_map(|c| c.to_le_bytes()).collect::<Vec<u8>>();
    let mut r = Registro::default();
    let raiz = r.raiz(None).unwrap();
    r.criar(raiz, &u("Maquina\\Um\\x"), false).unwrap();
    let (l, _) = r.criar_com(raiz, &u("Maquina\\Atual"), atalho, igual).unwrap();
    assert_eq!(r.criar_com(raiz, &u("Maquina\\Um"), atalho, igual), Err(JA_EXISTE));
    // Medido: outro valor ou outro tipo é 5, e sem destino a chave não se acha.
    assert_eq!(r.por_valor(l, &u("x"), 4, &[1; 4]), Err(NEGADO));
    assert_eq!(r.por_valor(l, &u("SymbolicLinkValue"), 1, &bytes("x")), Err(NEGADO));
    assert_eq!(r.abrir(raiz, &u("Maquina\\Atual")), Err(NAO_EXISTE));
    r.por_valor(l, &u("SymbolicLinkValue"), DESTINO, &bytes("\\Registry\\Maquina\\Um")).unwrap();
    // No meio e no fim do caminho, para abrir e para criar.
    assert!(r.abrir(raiz, &u("maquina\\atual\\X")).is_ok());
    assert!(!r.criar(raiz, &u("Maquina\\Atual\\novo"), false).unwrap().1);
    assert!(r.criar(raiz, &u("Maquina\\Atual"), false).unwrap().1);
    assert!(r.abrir(raiz, &u("Maquina\\Um\\novo")).is_ok());
    let ele = r.abrir_atalho(raiz, &u("Maquina\\Atual")).unwrap();
    assert_eq!(r.resumo(ele).unwrap().valores, 1);
    assert!(r.criar(ele, &u("NOVO"), false).unwrap().1, "a partir dele se vai ao destino");
    // Um círculo acaba.
    r.por_valor(l, &u("SymbolicLinkValue"), DESTINO, &bytes("\\REGISTRY\\Maquina\\Atual\\x")).unwrap();
    assert_eq!(r.criar(l, &u("f"), false), Err(NAO_EXISTE));
    assert_eq!(r.abrir(raiz, &u("Maquina\\Atual")), Err(NAO_EXISTE));
    r.por_valor(l, &u("SymbolicLinkValue"), DESTINO, &bytes("\\Registry\\Maquina\\Um")).unwrap();
    let foto = r.retrato().bytes();
    let (mut v, _) = Registro::carregar(&foto, &[]).unwrap();
    let raiz2 = v.raiz(None).unwrap();
    assert!(v.abrir(raiz2, &u("Maquina\\Atual\\novo")).is_ok());
    // Pelo caminho sai o destino; pelo próprio atalho, sai ele.
    r.excluir(ele, &[]).unwrap();
    assert_eq!(r.abrir(raiz, &u("Maquina\\Atual")), Err(NAO_EXISTE));
    assert!(r.abrir(raiz, &u("Maquina\\Um\\novo")).is_ok());
}
