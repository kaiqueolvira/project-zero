//! Quadro: modelos por categoria, documentos em páginas, pastas, lixeira, comentários, grade de notas e desenho das reações.
use crate::base::*;
use crate::quadro::{conferir, muda, ok, p_obj, semente};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{cmd, s, Cmd};

pub const REACOES: &[&str] = &["👍", "❤️", "✅", "🙂", "🎉", "💡", "❓", "⭐"];
/// Desenho de cada reação numa caixa de 48 × 48: igual na tela e no arquivo exportado.
pub fn arte(r: &str) -> &'static str {
    match r {
        "👍" => "<g fill=\"#ffc83d\" stroke=\"#a86b12\" stroke-width=\"1.6\" stroke-linejoin=\"round\"><rect x=\"8\" y=\"21\" width=\"8\" height=\"19\" rx=\"2\"/><path d=\"M18 38V22L25 7c4 0 5 3 5 6l-1 6h8c3 0 4 2 4 5l-3 12c-1 2-3 3-5 3H22z\"/></g>",
        "❤️" => "<path d=\"M24 42C9 31 5 24 5 17A10 10 0 0 1 24 12 10 10 0 0 1 43 17C43 24 39 31 24 42Z\" fill=\"#e0314b\"/>",
        "✅" => "<rect x=\"5\" y=\"5\" width=\"38\" height=\"38\" rx=\"8\" fill=\"#2e9e4f\"/><path d=\"M14 25L21 32L35 16\" fill=\"none\" stroke=\"#ffffff\" stroke-width=\"5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
        "🙂" => "<circle cx=\"24\" cy=\"24\" r=\"20\" fill=\"#ffc83d\"/><circle cx=\"17\" cy=\"20\" r=\"2.6\" fill=\"#4a3208\"/><circle cx=\"31\" cy=\"20\" r=\"2.6\" fill=\"#4a3208\"/><path d=\"M14 29Q24 39 34 29\" fill=\"none\" stroke=\"#4a3208\" stroke-width=\"2.6\" stroke-linecap=\"round\"/>",
        "🎉" => "<path d=\"M6 43L18 16L32 30Z\" fill=\"#f2a900\" stroke=\"#a86b12\" stroke-width=\"1.4\" stroke-linejoin=\"round\"/><path d=\"M26 15Q30 10 27 5M33 22Q40 22 43 17\" fill=\"none\" stroke=\"#7552c4\" stroke-width=\"3\" stroke-linecap=\"round\"/><circle cx=\"37\" cy=\"8\" r=\"3\" fill=\"#e0314b\"/><circle cx=\"41\" cy=\"30\" r=\"3\" fill=\"#2f6fd0\"/><circle cx=\"17\" cy=\"7\" r=\"3\" fill=\"#2e9e4f\"/>",
        "💡" => "<path d=\"M24 4A14 14 0 0 1 32 29C31 31 31 33 31 34H17C17 33 17 31 16 29A14 14 0 0 1 24 4Z\" fill=\"#ffd84d\" stroke=\"#a88312\" stroke-width=\"1.6\"/><path d=\"M18 38H30M20 43H28\" stroke=\"#5f6b76\" stroke-width=\"3.4\" stroke-linecap=\"round\"/>",
        "❓" => "<circle cx=\"24\" cy=\"24\" r=\"20\" fill=\"#c4314b\"/><path d=\"M17 19C17 10 31 10 31 19C31 25 24 24 24 30\" fill=\"none\" stroke=\"#ffffff\" stroke-width=\"4.4\" stroke-linecap=\"round\"/><circle cx=\"24\" cy=\"37\" r=\"2.8\" fill=\"#ffffff\"/>",
        _ => "<path d=\"M24 4L30 18L45 19L33 29L37 44L24 36L11 44L15 29L3 19L18 18Z\" fill=\"#f2b900\" stroke=\"#a88312\" stroke-width=\"1.4\" stroke-linejoin=\"round\"/>",
    }
}

/// Maior letra que cabe na caixa sem partir palavra. A nota diminui a letra conforme o texto cresce.
pub fn caber(t: &str, w: f64, h: f64, neg: bool, ita: bool) -> f64 {
    let (w, h) = ((w - 24.).max(8.), (h - 24.).max(8.));
    let cabe = |k: f64| quebrar_em(t, "Segoe UI", neg, ita, k, 0., w).len() as f64 * k * 1.3 <= h && t.split_whitespace().all(|p| quebrar_em(p, "Segoe UI", neg, ita, k, 0., w).len() <= 1);
    let mut k = ((w + 24.).min(h + 24.) * 0.1).clamp(8., 96.).round();
    while k > 6. && !cabe(k) { k -= if k > 24. { 2. } else { 1. } }
    k.max(6.)
}
pub const FOLGA: f64 = 10.;
/// Título da grade: a altura acompanha o tamanho da célula.
pub fn topo(cel: f64) -> f64 { (cel * 0.32).clamp(30., 90.) }
/// Confere as notas da grade e calcula o tamanho dela.
pub fn grade(o: &mut Value, notas: &Value, cols: f64, cel: f64) -> Result<()> {
    let l = notas.as_array().map(Vec::as_slice).unwrap_or(&[]);
    if l.len() > 200 { bail!("a grade aceita até 200 notas") }
    let (cols, cel) = (cols.round().clamp(1., 12.), (cel.clamp(50., 800.) * 100.).round() / 100.);
    let mut r = vec![];
    for n in l {
        let c = n["cor"].as_str().unwrap_or("#fff3a3"); if !cor_ok(c) { bail!("cor inválida: {c}") }
        let t: String = txt(n, "texto").chars().take(4000).collect();
        let i = n["id"].as_str().filter(|i| !i.is_empty() && i.len() <= 40 && i.bytes().all(|b| b.is_ascii_alphanumeric())).map(str::to_owned).unwrap_or_else(id);
        r.push(json!({"id":i,"tam":caber(&t, cel, cel, false, false),"texto":t,"cor":c,"autor":txt(n, "autor").chars().take(60).collect::<String>()}));
    }
    let lin = (r.len() as f64 / cols).ceil().max(1.);
    o["w"] = json!(cols * (cel + FOLGA) + FOLGA); o["h"] = json!(topo(cel) + lin * (cel + FOLGA) + FOLGA);
    o["cols"] = json!(cols); o["cel"] = json!(cel); o["notas"] = json!(r); Ok(())
}
/// Posição da nota `i` dentro da grade.
pub fn lugar(o: &Value, i: usize) -> (f64, f64, f64) { let (c, k) = (num(o, "cel", 140.), num(o, "cols", 3.).max(1.) as usize); (FOLGA + (i % k) as f64 * (c + FOLGA), topo(c) + (i / k) as f64 * (c + FOLGA), c) }

/// Uma fala de comentário.
pub fn fala(x: &Value) -> Result<Value> {
    let t: String = txt(x, "texto").trim().chars().take(4000).collect(); if t.is_empty() { bail!("escreva o comentário") }
    let i = x["id"].as_str().filter(|i| !i.is_empty() && i.len() <= 40 && i.bytes().all(|b| b.is_ascii_alphanumeric())).map(str::to_owned).unwrap_or_else(id);
    let q = x["quando"].as_str().filter(|q| datahora(q).is_ok()).map(str::to_owned).unwrap_or_else(agora);
    Ok(json!({"id":i,"texto":t,"autor":txt(x, "autor").chars().take(60).collect::<String>(),"quando":q,"editado":sim(x, "editado")}))
}

// ---------- modelos ----------
pub struct Modelo { pub nome: &'static str, pub cat: &'static str, pub desc: &'static str, forma: F }
enum F { Colunas(&'static [&'static str]), Quadro4(&'static [&'static str]), Grade(&'static [&'static str], usize), Tabela(&'static [&'static str], &'static [&'static str]), Notas(&'static str, usize), Passos(&'static [&'static str]), Ciclo(&'static [&'static str]), Alvo(&'static [&'static str]), Peixe(&'static [&'static str]), Funil(&'static [&'static str]), Antigo }
const fn m(cat: &'static str, nome: &'static str, desc: &'static str, forma: F) -> Modelo { Modelo { nome, cat, desc, forma } }
pub const MODELOS: &[Modelo] = &[
    m("Ideias", "Tempestade de ideias", "Uma pergunta e oito notas coloridas para começar.", F::Antigo),
    m("Ideias", "Mapa mental", "Um tema no centro e quatro ramos.", F::Antigo),
    m("Ideias", "Afinidades", "Junte ideias soltas em grupos que combinam.", F::Colunas(&["Ideias soltas", "Grupo 1", "Grupo 2", "Grupo 3"])),
    m("Ideias", "Ideias em rodadas", "Três rodadas: cada pessoa continua a ideia de quem veio antes.", F::Tabela(&["Rodada 1", "Rodada 2", "Rodada 3"], &["Pessoa 1", "Pessoa 2", "Pessoa 3", "Pessoa 4"])),
    m("Ideias", "Como poderíamos", "Transforme um problema em perguntas que abrem caminhos.", F::Notas("Como poderíamos…?", 9)),
    m("Ideias", "Seis chapéus", "Olhe a mesma ideia por seis pontos de vista.", F::Grade(&["Fatos", "Sentimentos", "Riscos", "Benefícios", "Criatividade", "Organização"], 3)),
    m("Solução de problemas", "Fluxograma", "Passos, uma decisão e a volta quando dá errado.", F::Antigo),
    m("Solução de problemas", "Esforço e impacto", "Compare ideias pelo trabalho que dão e pelo resultado.", F::Antigo),
    m("Solução de problemas", "Cinco porquês", "Pergunte por quê até chegar à causa.", F::Passos(&["Problema", "Por quê? 1", "Por quê? 2", "Por quê? 3", "Por quê? 4", "Por quê? 5", "Causa"])),
    m("Solução de problemas", "Causa e efeito", "Espinha de peixe com seis famílias de causas.", F::Peixe(&["Pessoas", "Método", "Máquina", "Material", "Medida", "Ambiente"])),
    m("Solução de problemas", "Prós e contras", "Os dois lados de uma decisão e a conclusão.", F::Colunas(&["A favor", "Contra", "Conclusão"])),
    m("Solução de problemas", "Matriz de decisão", "Dê nota para cada opção em cada critério.", F::Tabela(&["Custo", "Prazo", "Qualidade", "Total"], &["Opção A", "Opção B", "Opção C"])),
    m("Design e pesquisa", "Mapa de empatia", "O que a pessoa diz, pensa, faz e sente.", F::Quadro4(&["Diz", "Pensa", "Faz", "Sente"])),
    m("Design e pesquisa", "Jornada do cliente", "Etapas do cliente, com ações, sentimentos e melhorias.", F::Tabela(&["Descobre", "Avalia", "Compra", "Usa", "Indica"], &["Ações", "Sentimentos", "Dificuldades", "Melhorias"])),
    m("Design e pesquisa", "Persona", "Quem é a pessoa para quem você está criando.", F::Grade(&["Quem é", "Objetivos", "Frustrações", "Rotina", "Frase típica", "Ferramentas que usa"], 3)),
    m("Design e pesquisa", "Pesquisa com clientes", "Anote o que foi ouvido e o que isso ensina.", F::Colunas(&["Perguntas", "O que ouvimos", "O que aprendemos", "Próximo teste"])),
    m("Design e pesquisa", "Retorno do cliente", "Separe elogios, críticas, dúvidas e ideias.", F::Quadro4(&["Gostou", "Criticou", "Perguntou", "Sugeriu"])),
    m("Estratégia", "Forças e fraquezas (SWOT)", "Forças, fraquezas, oportunidades e ameaças.", F::Antigo),
    m("Estratégia", "Custo e benefício", "O que se gasta, o que se ganha e o saldo.", F::Colunas(&["Custos", "Benefícios", "Saldo"])),
    m("Estratégia", "Definir metas", "Objetivos e os resultados que mostram o avanço.", F::Tabela(&["Resultado 1", "Resultado 2", "Resultado 3", "Prazo"], &["Objetivo 1", "Objetivo 2", "Objetivo 3"])),
    m("Estratégia", "Modelo de negócio", "As nove partes de um negócio numa folha só.", F::Grade(&["Parceiros", "Atividades", "Proposta de valor", "Relação com clientes", "Clientes", "Recursos", "Canais", "Custos", "Receitas"], 3)),
    m("Estratégia", "Funil de vendas", "Do primeiro contato à compra repetida.", F::Funil(&["Conhece", "Tem interesse", "Decide", "Compra", "Volta"])),
    m("Estratégia", "Prioridades", "O que é obrigatório, importante, desejável e o que fica fora.", F::Colunas(&["Obrigatório", "Importante", "Desejável", "Fica fora"])),
    m("Planejamento de projeto", "Quadro de tarefas", "A fazer, fazendo e feito.", F::Antigo),
    m("Planejamento de projeto", "Linha do tempo", "Cinco marcos em ordem.", F::Antigo),
    m("Planejamento de projeto", "Reunião diária", "O que cada pessoa fez, vai fazer e o que atrapalha.", F::Tabela(&["Ontem", "Hoje", "Impedimentos"], &["Pessoa 1", "Pessoa 2", "Pessoa 3", "Pessoa 4"])),
    m("Planejamento de projeto", "Início de projeto", "Objetivo, equipe, prazos, riscos e combinados.", F::Grade(&["Objetivo", "Equipe", "Entregas", "Prazos", "Riscos", "Combinados"], 3)),
    m("Planejamento de projeto", "Quem faz o quê", "Responsável, aprova, ajuda e fica sabendo.", F::Tabela(&["Responsável", "Aprova", "Ajuda", "Fica sabendo"], &["Tarefa 1", "Tarefa 2", "Tarefa 3", "Tarefa 4"])),
    m("Planejamento de projeto", "Plano da semana", "Uma coluna para cada dia útil.", F::Colunas(&["Segunda", "Terça", "Quarta", "Quinta", "Sexta"])),
    m("Jogos", "Duas verdades e uma mentira", "Cada pessoa conta três coisas; o grupo acha a mentira.", F::Tabela(&["Frase 1", "Frase 2", "Frase 3", "Votos"], &["Pessoa 1", "Pessoa 2", "Pessoa 3", "Pessoa 4"])),
    m("Jogos", "Escolha o seu favorito", "Dois lados: ponha seu nome no que você prefere.", F::Tabela(&["Este", "Aquele"], &["Praia ou montanha", "Doce ou salgado", "Dia ou noite", "Livro ou filme"])),
    m("Jogos", "Quebra-gelo", "Nove perguntas leves para conhecer o grupo.", F::Grade(&["Um lugar que quero visitar", "Uma comida que faço bem", "Um filme que revejo", "Meu primeiro trabalho", "Um talento escondido", "Uma música da infância", "O melhor conselho que ouvi", "Um passatempo", "Um orgulho recente"], 3)),
    m("Jogos", "Jogo da velha", "Nove casas para jogar com desenho ou reação.", F::Grade(&["", "", "", "", "", "", "", "", ""], 3)),
    m("Retrospectiva", "Retrospectiva", "O que foi bem, o que melhorar e os próximos passos.", F::Antigo),
    m("Retrospectiva", "Começar, parar, continuar", "Três listas para mudar o jeito de trabalhar.", F::Colunas(&["Começar", "Parar", "Continuar"])),
    m("Retrospectiva", "Barco a vela", "Vento que empurra, âncora que segura, pedras e a ilha.", F::Quadro4(&["Vento: o que ajuda", "Âncora: o que segura", "Pedras: riscos", "Ilha: onde queremos chegar"])),
    m("Retrospectiva", "Feliz, triste, bravo", "Como o time se sentiu no período.", F::Colunas(&["Feliz", "Triste", "Bravo"])),
    m("Retrospectiva", "Quatro L", "Gostei, aprendi, faltou e desejei.", F::Quadro4(&["Gostei", "Aprendi", "Faltou", "Desejei"])),
    m("Oficinas", "Roteiro da oficina", "Abertura, atividades, pausa e fechamento.", F::Passos(&["Abertura", "Aquecimento", "Atividade 1", "Pausa", "Atividade 2", "Fechamento"])),
    m("Oficinas", "Alinhamento do time", "O que sabemos, supomos e precisamos descobrir.", F::Colunas(&["Sabemos", "Supomos", "Precisamos descobrir"])),
    m("Oficinas", "Alvo de votação", "Quanto mais perto do centro, mais importante.", F::Alvo(&["Agora", "Logo", "Um dia"])),
    m("Oficinas", "Estacionamento de assuntos", "Guarde o que apareceu e fica para depois.", F::Notas("Fica para depois", 12)),
    m("Aprendizagem", "Comparar e contrastar", "Diferenças de cada lado e o que há em comum.", F::Colunas(&["Só do primeiro", "Dos dois", "Só do segundo"])),
    m("Aprendizagem", "O que sei e quero saber", "O que sei, o que quero saber e o que aprendi.", F::Colunas(&["O que sei", "O que quero saber", "O que aprendi"])),
    m("Aprendizagem", "Bilhete de saída", "Três respostas curtas no fim da aula.", F::Grade(&["Aprendi que…", "Ainda tenho dúvida em…", "Vou usar isso para…"], 3)),
    m("Aprendizagem", "Mapa da palavra", "Significado, características, exemplos e o que não é.", F::Quadro4(&["Significado", "Características", "Exemplos", "O que não é"])),
    m("Aprendizagem", "Ciclo", "Quatro etapas que se repetem.", F::Ciclo(&["Etapa 1", "Etapa 2", "Etapa 3", "Etapa 4"])),
    m("Aprendizagem", "Projeto da turma", "Pergunta, pesquisa, produção e apresentação.", F::Colunas(&["Pergunta", "Pesquisa", "Produção", "Apresentação"])),
];
pub fn nomes() -> Vec<&'static str> { MODELOS.iter().map(|m| m.nome).collect() }
pub fn catalogo(v: &Value) -> Vec<Value> {
    linhas(v, "meus_modelos").iter().map(|m| json!({"id":m["id"],"nome":m["nome"],"categoria":"Meus modelos","desc":m["desc"],"previa":m["previa"]}))
        .chain(MODELOS.iter().map(|m| { let os = montar(m.nome, 0., 0.).unwrap_or_default(); json!({"id":m.nome,"nome":m.nome,"categoria":m.cat,"desc":m.desc,"previa":crate::quadro::previa(&json!({"objetos":os}))}) })).collect()
}
/// Objetos do modelo, pronto (pelo nome) ou guardado pela pessoa (pelo id).
pub fn do_modelo(v: &Value, i: &str, x: f64, y: f64) -> Result<Vec<Value>> {
    match linhas(v, "meus_modelos").iter().find(|m| m["id"] == i) { Some(m) => Ok(copiar(linhas(m, "objetos"), x, y)), None => montar(i, x, y) }
}
/// Copia com ids novos; ligações, grupos e o que está preso seguem os novos ids. O canto fica em x,y.
fn copiar(os: &[Value], x: f64, y: f64) -> Vec<Value> {
    let (x0, y0) = os.iter().filter(|o| o["tipo"] != "conector").fold((f64::MAX, f64::MAX), |a, o| (a.0.min(num(o, "x", 0.)), a.1.min(num(o, "y", 0.)))); let (dx, dy) = if x0 == f64::MAX { (x, y) } else { (x - x0, y - y0) };
    let mut ids = std::collections::HashMap::<String, String>::new(); let mut troca = |a: &str| ids.entry(a.to_owned()).or_insert_with(id).clone();
    os.iter().map(|o| { let mut n = o.clone(); n["id"] = json!(troca(txt(o, "id"))); for k in ["grupo", "preso"] { if let Some(g) = o[k].as_str() { n[k] = json!(troca(g)) } }
        if o["tipo"] == "conector" { for k in ["de", "para"] { n[k] = match o[k]["id"].as_str() { Some(i) => json!({"id":troca(i)}), None => json!({"x":num(&o[k], "x", 0.) + dx,"y":num(&o[k], "y", 0.) + dy}) } } } else { n["x"] = json!(num(o, "x", 0.) + dx); n["y"] = json!(num(o, "y", 0.) + dy) } n }).collect()
}
const TONS: &[&str] = &["#fff3a3", "#c9efc4", "#c5e3fb", "#ffd1dc", "#e2d3f8", "#ffd9a8"];
const FUNDOS4: &[&str] = &["#eef9ec", "#fdeef1", "#eaf4fd", "#fff9dd", "#f4eefc", "#fff1e2"];
fn montar(nome: &str, x: f64, y: f64) -> Result<Vec<Value>> {
    let m = MODELOS.iter().find(|m| m.nome == nome).ok_or_else(|| anyhow!("modelo desconhecido: {nome}"))?;
    let base = |mut v: Value| { v["id"] = json!(id()); v["x"] = json!(num(&v, "x", 0.) + x); v["y"] = json!(num(&v, "y", 0.) + y); for (k, z) in json!({"cor":"","linha":"","esp":2.,"texto":"","tam":18.,"alinhar":"centro"}).as_object().unwrap() { if v[k].is_null() { v[k] = z.clone() } } v };
    let titulo = |t: &str| base(json!({"tipo":"texto","x":0.,"y":0.,"w":760.,"h":44.,"texto":t,"tam":28.,"negrito":true,"alinhar":"esquerda"}));
    let area = |t: &str, x: f64, y: f64, w: f64, h: f64, c: &str| base(json!({"tipo":"moldura","x":x,"y":y,"w":w,"h":h,"texto":t,"cor":c,"linha":"#8a8a8a","alinhar":"esquerda"}));
    let nota = |t: &str, x: f64, y: f64, i: usize| base(json!({"tipo":"nota","x":x,"y":y,"w":160.,"h":120.,"texto":t,"cor":TONS[i % TONS.len()],"tam":16.,"ajusta":true}));
    let forma = |f: &str, t: &str, r: [f64; 4], c: &str| base(json!({"tipo":"forma","forma":f,"x":r[0],"y":r[1],"w":r[2],"h":r[3],"texto":t,"cor":c,"linha":"#3b3b3b","tam":16.}));
    let liga = |a: &Value, b: &Value, e: &str, p: &str| json!({"id":id(),"tipo":"conector","x":0,"y":0,"w":1,"h":1,"cor":"","linha":"#3b3b3b","esp":2.,"texto":"","tam":14.,"alinhar":"centro","de":{"id":a["id"]},"para":{"id":b["id"]},"estilo":e,"pontas":p});
    let mut r = vec![];
    match &m.forma {
        F::Antigo => return crate::quadro::modelo(nome, x, y),
        F::Colunas(l) => { for (i, t) in l.iter().enumerate() { r.push(area(t, i as f64 * 300., 70., 280., 520., FUNDOS4[i % 6])) } r.push(titulo(nome)); for i in 0..l.len() { for j in 0..2 { r.push(nota("", i as f64 * 300. + 60., 130. + j as f64 * 140., i)) } } }
        F::Quadro4(l) => { for (i, t) in l.iter().enumerate() { r.push(area(t, (i % 2) as f64 * 440., 70. + (i / 2) as f64 * 320., 420., 300., FUNDOS4[i % 6])) } r.push(titulo(nome)); for i in 0..l.len() { r.push(nota("", (i % 2) as f64 * 440. + 20., 130. + (i / 2) as f64 * 320., i)) } }
        F::Grade(l, k) => { for (i, t) in l.iter().enumerate() { r.push(area(t, (i % k) as f64 * 280., 70. + (i / k) as f64 * 220., 260., 200., FUNDOS4[(i + i / k) % 6])) } r.push(titulo(nome)) }
        F::Tabela(cs, ls) => { let (w, h) = (190., 110.); r.push(titulo(nome)); for (i, c) in cs.iter().enumerate() { r.push(forma("retangulo", c, [170. + i as f64 * w, 70., w, 50.], "#cfe4fa")) } for (j, l) in ls.iter().enumerate() { let y = 120. + j as f64 * h; r.push(forma("retangulo", l, [0., y, 170., h], "#eaf4fd")); for i in 0..cs.len() { r.push(forma("retangulo", "", [170. + i as f64 * w, y, w, h], "#ffffff")) } } }
        F::Notas(t, n) => { r.push(titulo(t)); let k = (*n as f64).sqrt().ceil() as usize; for i in 0..*n { r.push(nota("", (i % k) as f64 * 180., 70. + (i / k) as f64 * 140., i)) } }
        F::Passos(l) => { r.push(titulo(nome)); let fs: Vec<Value> = l.iter().enumerate().map(|(i, t)| forma("redondo", t, [i as f64 * 220., 90., 180., 80.], if i == 0 || i + 1 == l.len() { "#c9efc4" } else { "#cfe4fa" })).collect(); for p in fs.windows(2) { r.push(liga(&p[0], &p[1], "reta", "fim")) } for i in 0..l.len() { r.push(nota("", i as f64 * 220. + 10., 200., i)) } r.extend(fs) }
        F::Ciclo(l) => { r.push(titulo(nome)); let n = l.len() as f64; let fs: Vec<Value> = l.iter().enumerate().map(|(i, t)| { let a = std::f64::consts::TAU * i as f64 / n - std::f64::consts::FRAC_PI_2; forma("elipse", t, [260. + 240. * a.cos(), 320. + 200. * a.sin(), 180., 90.], TONS[i % 6]) }).collect(); for i in 0..fs.len() { r.push(liga(&fs[i], &fs[(i + 1) % fs.len()], "curva", "fim")) } r.extend(fs) }
        F::Alvo(l) => { r.push(titulo(nome)); let n = l.len(); for i in 0..n { let d = 600. - i as f64 * 200.; r.push(forma("elipse", "", [(600. - d) / 2., 70. + (600. - d) / 2., d, d], ["#eaf4fd", "#c5e3fb", "#8fc7f5"][i.min(2)])) } for (i, t) in l.iter().rev().enumerate() { let mut z = titulo(t); let o = json!({"x":200. + x,"y":78. + i as f64 * 100. + y,"w":200.,"h":32.,"tam":18.,"alinhar":"centro"}); for (k, q) in o.as_object().unwrap() { z[k] = q.clone() } r.push(z) } }
        F::Peixe(l) => { r.push(titulo(nome)); let c = forma("retangulo", "Efeito", [900., 290., 200., 90.], "#ffd1dc"); let ponto = |x1: f64, y1: f64, x2: f64, y2: f64| json!({"id":id(),"tipo":"conector","x":0,"y":0,"w":1,"h":1,"cor":"","linha":"#3b3b3b","esp":3.,"texto":"","tam":14.,"alinhar":"centro","de":{"x":x1 + x,"y":y1 + y},"para":{"x":x2 + x,"y":y2 + y},"estilo":"reta","pontas":"nenhuma"}); r.push(ponto(0., 335., 900., 335.)); for (i, t) in l.iter().enumerate() { let k = (i / 2) as f64 * 280. + 60.; let cima = i % 2 == 0; r.push(ponto(k + 90., if cima { 130. } else { 540. }, k + 210., 335.)); r.push(forma("redondo", t, [k, if cima { 80. } else { 540. }, 180., 50.], TONS[i % 6])) } r.push(c) }
        F::Funil(l) => { r.push(titulo(nome)); for (i, t) in l.iter().enumerate() { let w = 640. - i as f64 * 110.; r.push(forma("paralelogramo", t, [(640. - w) / 2., 70. + i as f64 * 90., w, 80.], TONS[i % 6])) } }
    }
    Ok(r)
}

// ---------- documentos em páginas ----------
const DOCS: &[&str] = &["pdf", "pptx", "docx"];
fn para_pdf(nome: &str, b: &[u8]) -> Result<Vec<u8>> {
    let e = nome.rsplit('.').next().unwrap_or("").to_lowercase();
    match e.as_str() {
        "pdf" => Ok(b.to_vec()),
        "pptx" => { let v = crate::arquivos_ver::slides(b)?; let p = v["proporcao"].as_f64().unwrap_or(1.78).clamp(0.3, 4.); let l = 300.; let a = l / p; let f: String = linhas(&v, "slides").iter().map(|z| format!("<section>{}</section>", linhas(z, "pecas").iter().map(|q| format!("<div class=\"p\" style=\"left:{:.2}%;top:{:.2}%;width:{:.2}%;height:{:.2}%\">{}</div>", num(q, "x", 0.), num(q, "y", 0.), num(q, "l", 0.), num(q, "a", 0.), txt(q, "html"))).collect::<String>())).collect(); if f.is_empty() { bail!("a apresentação não tem slides") } pdf_de_html(&format!("<style>body{{margin:0;font-family:Calibri,'Segoe UI',sans-serif}}section{{position:relative;width:{l}mm;height:{a}mm;overflow:hidden;page-break-after:always;container-type:size;font-size:1.9cqw}}section:last-child{{page-break-after:auto}}.p{{position:absolute}}.p img{{width:100%;height:100%;object-fit:contain}}.p p{{margin:0 0 .3em}}.tit{{font-size:3.6cqw}}table{{border-collapse:collapse;width:100%}}td{{border:1px solid #888;padding:.3em}}</style>{f}"), l, a) }
        "docx" => { let h = sanear(&crate::arquivos_ver::word(b)?); pdf_de_html(&format!("<style>@page{{margin:0}}body{{margin:20mm;font-family:Calibri,'Segoe UI',sans-serif;font-size:11pt;line-height:1.4}}img{{max-width:100%}}table{{border-collapse:collapse}}td{{border:1px solid #888;padding:4px}}</style>{h}"), 210., 297.) }
        _ => bail!("aqui entram PDF, PowerPoint (.pptx) e Word (.docx)"),
    }
}
fn tamanho_png(b: &[u8]) -> (f64, f64) { let n = |i: usize| b.get(i..i + 4).map(|x| u32::from_be_bytes(x.try_into().unwrap()) as f64).unwrap_or(1.).max(1.); (n(16), n(20)) }

pub fn cmds() -> Vec<Cmd> {
    let b = || json!({"type":"boolean"}); let n = || json!({"type":"number"}); let lista = || json!({"type":"array","items":{"type":"string"}});
    vec![
        cmd("quadro_restaurar", "Tira o quadro da lixeira", json!({"quadro":t()}), &["quadro"], true, |c, a| tx(c, semente, "", |v| { let q = achar(v, "quadros", s(a, "quadro")?)?; if let Some(o) = q.as_object_mut() { o.remove("excluido"); } ok() })),
        cmd("lixeira_limpar", "Apaga de vez um quadro da lixeira, ou todos se faltar 'quadro'", json!({"quadro":t()}), &[], true, |c, a| tx(c, semente, "", |v| { let i = a["quadro"].as_str(); if let Some(i) = i { if txt(ver(v, "quadros", i)?, "excluido").is_empty() { bail!("esse quadro não está na lixeira") } } let l = tab(v, "quadros"); let k = l.len(); l.retain(|q| txt(q, "excluido").is_empty() || i.is_some_and(|i| q["id"] != i)); Ok(json!({"apagados":k - l.len()})) })),
        cmd("pasta_gravar", "Cria uma pasta de quadros ou, com 'novo', muda o nome dela", json!({"nome":t(),"novo":t()}), &["nome"], true, |c, a| tx(c, semente, "", |v| { let limpo = |x: &str| x.trim().chars().take(80).collect::<String>(); let n = limpo(s(a, "nome")?); if n.is_empty() { bail!("dê um nome à pasta") } let l = tab(v, "pastas"); match a["novo"].as_str().map(limpo) { None => { if l.iter().any(|p| *p == n.as_str()) { bail!("já existe a pasta {n}") } l.push(json!(n)) } Some(x) => { if x.is_empty() { bail!("dê um nome à pasta") } if x != n && l.iter().any(|p| *p == x.as_str()) { bail!("já existe a pasta {x}") } let p = l.iter_mut().find(|p| **p == n.as_str()).ok_or_else(|| anyhow!("não existe a pasta {n}"))?; *p = json!(x); for q in tab(v, "quadros").iter_mut().filter(|q| q["pasta"] == n.as_str()) { q["pasta"] = json!(x) } } } ok() })),
        cmd("pasta_excluir", "Exclui a pasta; os quadros dela ficam sem pasta", json!({"nome":t()}), &["nome"], true, |c, a| tx(c, semente, "", |v| { let n = s(a, "nome")?; let l = tab(v, "pastas"); let k = l.len(); l.retain(|p| *p != n); if l.len() == k { bail!("não existe a pasta {n}") } for q in tab(v, "quadros").iter_mut().filter(|q| q["pasta"] == n) { q["pasta"] = json!("") } ok() })),
        cmd("objetos_trocar", "Exclui e cria objetos de uma vez, num só passo do desfazer. Serve para cortar traço ou virar forma", json!({"quadro":t(),"excluir":lista(),"objetos":p_obj()}), &["quadro"], true, |c, a| muda(c, a, |q| {
            let fora: Vec<&str> = linhas(a, "excluir").iter().filter_map(|x| x.as_str()).collect(); let pos = linhas(q, "objetos").iter().position(|o| fora.iter().any(|z| o["id"] == *z)); let mut novos = vec![];
            for o in linhas(a, "objetos") { let i = o["id"].as_str().filter(|i| linhas(q, "objetos").iter().any(|x| x["id"] == *i)); if i.is_some_and(|i| !fora.contains(&i)) { bail!("já existe um objeto com esse id") } novos.push(conferir(c, None, o)?) }
            let l = tab(q, "objetos"); l.retain(|o| !fora.iter().any(|z| o["id"] == *z)); let p = pos.unwrap_or(l.len()).min(l.len()); for (i, o) in novos.iter().enumerate() { l.insert(p + i, o.clone()) } if l.len() > 20000 { bail!("o quadro chegou a 20.000 objetos") } Ok(json!(novos)) })),
        cmd("destravar_tudo", "Destranca todos os objetos do quadro", json!({"quadro":t()}), &["quadro"], true, |c, a| muda(c, a, |q| { let mut n = 0; for o in tab(q, "objetos") { if sim(o, "trancado") { o.as_object_mut().unwrap().remove("trancado"); n += 1 } } Ok(json!({"destravados":n})) })),
        cmd("grade_editar", "Grade de notas: somar nota, mudar texto ou cor, tirar nota ou ordenar por cor", json!({"quadro":t(),"id":t(),"acao":{"type":"string","enum":["somar","mudar","tirar","ordenar"]},"nota":t(),"texto":t(),"cor":t(),"autor":t()}), &["quadro", "id", "acao"], true, |c, a| muda(c, a, |q| {
            let o = achar(q, "objetos", s(a, "id")?)?; if o["tipo"] != "grade" { bail!("esse objeto não é uma grade de notas") } if sim(o, "trancado") { bail!("a grade está trancada") } let mut l = linhas(o, "notas").to_vec(); let i = a["nota"].as_str().and_then(|i| l.iter().position(|n| n["id"] == i)); let qual = || i.ok_or_else(|| anyhow!("essa nota não existe na grade"));
            match s(a, "acao")? { "somar" => { let cor = a["cor"].as_str().or(l.last().map(|n| txt(n, "cor"))).unwrap_or("#fff3a3").to_owned(); l.push(json!({"texto":txt(a, "texto"),"cor":cor,"autor":txt(a, "autor")})) } "mudar" => { let n = &mut l[qual()?]; for k in ["texto", "cor", "autor"] { if a[k].is_string() { n[k] = a[k].clone() } } } "tirar" => { let i = qual()?; if l.len() == 1 { bail!("é a última nota: exclua a grade") } l.remove(i); } "ordenar" => { let mut cs: Vec<String> = vec![]; for n in &l { if !cs.iter().any(|c| n["cor"] == c.as_str()) { cs.push(txt(n, "cor").to_owned()) } } l.sort_by_key(|n| cs.iter().position(|c| n["cor"] == c.as_str())) } x => bail!("ação desconhecida: {x}") }
            let (k, z) = (num(o, "cols", 3.), num(o, "cel", 140.)); grade(o, &json!(l), k, z)?; Ok(o.clone()) })),
        cmd("comentario_editar", "Responde, edita ou exclui uma fala do comentário, ou marca como resolvido", json!({"quadro":t(),"id":t(),"acao":{"type":"string","enum":["responder","editar","excluir","resolver"]},"fala":t(),"texto":t(),"autor":t()}), &["quadro", "id", "acao"], true, |c, a| muda(c, a, |q| {
            let i = s(a, "id")?.to_owned(); let o = achar(q, "objetos", &i)?; if o["tipo"] != "comentario" { bail!("esse objeto não é um comentário") } let f = a["fala"].as_str().and_then(|f| linhas(o, "itens").iter().position(|x| x["id"] == f)); let qual = || f.ok_or_else(|| anyhow!("essa fala não existe"));
            match s(a, "acao")? { "responder" => { let x = fala(a)?; let mut x = x; x["id"] = json!(id()); x["quando"] = json!(agora()); let l = tab(o, "itens"); if l.len() >= 500 { bail!("a conversa chegou a 500 falas") } l.push(x) } "editar" => { let k = qual()?; let mut x = linhas(o, "itens")[k].clone(); x["texto"] = a["texto"].clone(); x["editado"] = json!(true); tab(o, "itens")[k] = fala(&x)? } "excluir" => { let k = qual()?; tab(o, "itens").remove(k); if linhas(o, "itens").is_empty() { tirar(q, "objetos", &i)?; return Ok(json!({"excluido":true})) } } "resolver" => { let r = !sim(o, "resolvido"); o["resolvido"] = json!(r) } x => bail!("ação desconhecida: {x}") } Ok(o.clone()) })),
        cmd("modelo_salvar", "Guarda o quadro, ou só os 'ids', como modelo próprio. Com 'id', muda nome e descrição de um modelo guardado", json!({"quadro":t(),"ids":lista(),"nome":t(),"desc":t(),"id":t()}), &["nome"], true, |c, a| tx(c, semente, "", |v| {
            let n: String = s(a, "nome")?.trim().chars().take(80).collect(); if n.is_empty() { bail!("dê um nome ao modelo") } let d: String = txt(a, "desc").trim().chars().take(300).collect();
            if let Some(i) = a["id"].as_str() { let m = achar(v, "meus_modelos", i)?; m["nome"] = json!(n); m["desc"] = json!(d); return ok() }
            let q = ver(v, "quadros", s(a, "quadro")?)?; let i = if a["ids"].is_array() { Some(ids(a)?) } else { None }; let os: Vec<Value> = linhas(q, "objetos").iter().filter(|o| o["tipo"] != "comentario" && i.as_ref().is_none_or(|i| i.iter().any(|z| o["id"] == z.as_str()))).cloned().collect(); if os.is_empty() { bail!("não há objetos para guardar") }
            // Seta ligada a algo que ficou de fora vira seta solta.
            let tem: Vec<String> = os.iter().map(|o| txt(o, "id").to_owned()).collect(); let os: Vec<Value> = os.into_iter().filter(|o| ["de", "para"].iter().all(|k| o[*k]["id"].as_str().is_none_or(|i| tem.iter().any(|t| t == i)))).map(|mut o| { if o["preso"].as_str().is_some_and(|p| !tem.iter().any(|t| t == p)) { o.as_object_mut().unwrap().remove("preso"); } o }).collect();
            let m = json!({"id":id(),"nome":n,"desc":d,"previa":crate::quadro::previa(&json!({"objetos":os})),"objetos":os}); tab(v, "meus_modelos").insert(0, m.clone()); Ok(json!({"id":m["id"]})) })),
        cmd("modelo_excluir", "Exclui um modelo próprio", json!({"id":t()}), &["id"], true, |c, a| tx(c, semente, "", |v| { tirar(v, "meus_modelos", s(a, "id")?)?; ok() })),
        cmd("documento_abrir", "Abre PDF, PowerPoint ou Word e devolve a miniatura de cada página, para escolher quais entram no quadro", { let mut p = p_entrada(); p["anexo"] = t(); p }, &[], true, |c, a| {
            let (nome, d) = match a["anexo"].as_str() { Some(i) => { let d = ler_anexo(c, i)?; if let Ok(p) = anexo(c, i) { let _ = std::fs::remove_file(p); } (s(a, "nome")?.to_owned(), d) } None => entrada(a)? };
            if !DOCS.contains(&nome.rsplit('.').next().unwrap_or("").to_lowercase().as_str()) { bail!("aqui entram PDF, PowerPoint (.pptx) e Word (.docx)") } if d.len() > 200 << 20 { bail!("o documento passa de 200 MB") }
            let p = para_pdf(&nome, &d)?; let total = crate::arquivos_pdf::abrir(&p)?.get_pages().len(); let mut l = vec![]; for i in 1..=total.min(200) { l.push(json!({"pagina":i,"base64":b64(&crate::arquivos_pdf::pagina_png(&p, i as u32, 180)?)})) }
            Ok(json!({"doc":anexar(c, "documento.pdf", &p)?,"nome":nome,"total":total,"paginas":l})) }),
        cmd("documento_inserir", "Põe no quadro as páginas escolhidas de um documento aberto com documento_abrir. Sem 'paginas', todas (até 200)", json!({"quadro":t(),"doc":t(),"nome":t(),"paginas":{"type":"array","items":{"type":"integer"}},"x":n(),"y":n(),"largura":n(),"guardar":b()}), &["quadro", "doc"], true, |c, a| {
            let d = s(a, "doc")?; let b = ler_anexo(c, d)?; let total = crate::arquivos_pdf::abrir(&b)?.get_pages().len(); let ps: Vec<usize> = if a["paginas"].is_array() { linhas(a, "paginas").iter().map(|p| p.as_u64().map(|p| p as usize).filter(|p| (1..=total).contains(p)).ok_or_else(|| anyhow!("essa página não existe"))).collect::<Result<_>>()? } else { (1..=total.min(200)).collect() }; if ps.is_empty() { bail!("escolha ao menos uma página") } if ps.len() > 200 { bail!("no máximo 200 páginas por vez") }
            let l = num(a, "largura", 640.).clamp(100., 4000.); let mut im = vec![]; for p in &ps { let g = crate::arquivos_pdf::pagina_png(&b, *p as u32, 1600)?; let (w, h) = tamanho_png(&g); im.push((anexar(c, "pagina.png", &g)?, l * h / w, *p)) }
            let k = (ps.len() as f64).sqrt().ceil() as usize; let passo = im.iter().map(|x| x.1).fold(0., f64::max) + 30.; let n = a["nome"].as_str().unwrap_or("Documento").to_owned();
            let r = muda(c, a, |q| { let mut r = vec![]; for (i, (id, h, p)) in im.iter().enumerate() { let o = conferir(c, None, &json!({"tipo":"imagem","imagem":id,"x":num(a, "x", 0.) + (i % k) as f64 * (l + 30.),"y":num(a, "y", 0.) + (i / k) as f64 * passo,"w":l,"h":h,"alt":format!("{n}, página {p}")}))?; tab(q, "objetos").push(o.clone()); r.push(o) } Ok(json!(r)) })?;
            if !sim(a, "guardar") { if let Ok(p) = anexo(c, d) { let _ = std::fs::remove_file(p); } } Ok(r) }),
    ]
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn todo_modelo_monta_e_tem_descricao() { for m in MODELOS { let o = montar(m.nome, 100., 50.).unwrap(); assert!(o.len() > 2, "{}", m.nome); assert!(!m.desc.is_empty()); assert!(o.iter().filter(|o| o["tipo"] != "conector").all(|o| num(o, "x", -1.) >= 99. && num(o, "y", -1.) >= 49.), "{}", m.nome) } assert_eq!(MODELOS.iter().map(|m| m.cat).collect::<std::collections::BTreeSet<_>>().len(), 9) }
    #[test] fn letra_da_nota_diminui_ate_caber() { let a = caber("Oi", 180., 180., false, false); let b = caber(&"palavra comprida ".repeat(30), 180., 180., false, false); assert_eq!(a, 18.); assert!(b < a && b >= 6.); assert!(quebrar_em(&"palavra comprida ".repeat(30), "Segoe UI", false, false, b, 0., 156.).len() as f64 * b * 1.3 <= 156. || b == 6.) }
    #[test] fn copia_de_modelo_mantem_ligacoes() { let o = vec![json!({"id":"a","tipo":"nota","x":10,"y":20}), json!({"id":"b","tipo":"traco","x":15,"y":25,"preso":"a"}), json!({"id":"c","tipo":"conector","de":{"id":"a"},"para":{"x":50,"y":60}})]; let r = copiar(&o, 100., 200.); assert_ne!(r[0]["id"], "a"); assert_eq!(r[1]["preso"], r[0]["id"]); assert_eq!(r[2]["de"]["id"], r[0]["id"]); assert_eq!((num(&r[0], "x", 0.), num(&r[1], "y", 0.), num(&r[2]["para"], "x", 0.)), (100., 205., 140.)) }
    #[test] fn grade_calcula_o_tamanho() { let mut o = json!({}); grade(&mut o, &json!([{"texto":"a"}, {"texto":"b"}, {"texto":"c"}, {"texto":"d"}]), 3., 140.).unwrap(); assert_eq!(num(&o, "w", 0.), 460.); assert_eq!(num(&o, "h", 0.), topo(140.) + 310.); assert_eq!(lugar(&o, 3).0, 10.); assert!(grade(&mut o, &json!([{"cor":"red"}]), 3., 140.).is_err()) }
}
