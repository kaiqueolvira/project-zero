//! Notas: blocos > grupos > seções > páginas (3 níveis), com caixas livres, tinta, marcas, senha, versões e busca.
use crate::{base::{self, *}, notas_mais as mais_, notas_sai as sai, notas_senha as senha};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{cmd, s, App, Ctx};

pub const MARCAS: &[&str] = &["tarefa", "importante", "pergunta", "destaque", "definicao", "realce", "contato", "endereco", "telefone", "site", "ideia", "critico", "projeto", "senha", "filme", "livro", "musica", "fonte", "blog", "citar", "discutir", "reuniao", "email", "ligar", "prioridade1", "prioridade2"];
const FUNDOS: &[&str] = &["liso", "pautado_fino", "pautado", "pautado_largo", "quadri_fino", "quadriculado", "quadri_largo", "pontos"];
const BLOCO: &[Campo] = &[("nome", T::Txt, "nome do bloco"), ("cor", T::Cor, "cor"), ("fechado", T::Bool, "bloco fechado: some da lista sem perder nada")];
const GRUPO: &[Campo] = &[("nome", T::Txt, "nome do grupo"), ("bloco", T::Txt, "id do bloco"), ("pai", T::Txt, "grupo de fora (vazio = nenhum)"), ("recolhido", T::Bool, "grupo recolhido na lista")];
const SECAO: &[Campo] = &[("nome", T::Txt, "nome da seção"), ("cor", T::Cor, "cor"), ("bloco", T::Txt, "id do bloco"), ("grupo", T::Txt, "id do grupo de seções (vazio = nenhum); um nome novo cria o grupo"), ("modelo", T::Txt, "modelo das páginas novas (vazio = página em branco)")];
const PAGINA: &[Campo] = &[("titulo", T::Txt, "título"), ("secao", T::Txt, "id da seção"), ("nivel", T::Num, "0 = página, 1 ou 2 = subpágina"), ("fundo", T::Op(FUNDOS), "linhas do papel"), ("cor", T::Cor, "cor do papel"), ("cor_linha", T::Cor, "cor das linhas do papel"), ("fixada", T::Bool, "fixar em Fixadas"), ("recolhida", T::Bool, "esconde as subpáginas na lista"), ("criada", T::DataHora, "data mostrada no topo da página"), ("sem_titulo", T::Bool, "esconde o título e a data na página"), ("idioma", T::Txt, "idioma da correção, ex.: pt-BR"), ("papel", T::Json, "tamanho do papel: {tam: auto|a4|a5|a3|carta|oficio|cartao, l, a (mm), deitado, margens: [cima, direita, baixo, esquerda] em mm}")];
const CAIXA: &[Campo] = &[("html", T::Html, "conteúdo. Marcas: data-marca no bloco, ex. <p data-marca=\"tarefa\">; feita: data-feita=\"1\""), ("x", T::Num, "posição"), ("y", T::Num, "posição"), ("l", T::Num, "largura"), ("anexo", T::Txt, "id de anexo (imagem, arquivo ou gravação)"), ("nome", T::Txt, "nome do anexo"), ("alt", T::Txt, "texto alternativo da imagem"), ("tipo", T::Op(&["texto", "imagem", "arquivo", "audio", "video"]), "tipo da caixa"), ("fundo", T::Bool, "imagem no fundo da página, sem atrapalhar quem escreve por cima"), ("impressao", T::Bool, "página de um arquivo inserido como imagem"), ("duracao", T::Num, "segundos da gravação"), ("doc", T::Txt, "arquivo a que esta anotação está ligada"), ("contraste", T::Bool, "imagem em alto contraste")];

fn semente() -> Value {
    let a = agora();
    json!({"blocos":[{"id":"b1","nome":"Meu bloco","cor":"#7552c4"}],"grupos":[],"secoes":[{"id":"s1","bloco":"b1","nome":"Anotações","cor":"#2f6fd0","grupo":""}],
        "paginas":[{"id":"p1","secao":"s1","titulo":"Primeira página","criada":a,"alterada":a,"nivel":0,"fundo":"liso","caixas":[{"id":"c1","tipo":"texto","x":40,"y":20,"l":560,"html":"<p>Clique em qualquer ponto vazio da página e escreva.</p><p data-marca=\"tarefa\">Marque esta linha como feita</p>"}],"tracos":[]}],"lixeira":[],"lixeira_secoes":[],"marcas":[],"modelos":[],"adesivas":[]})
}
/// Bancos de antes: o grupo era só um nome dentro da seção.
fn ajeita(v: &mut Value) {
    for t in ["grupos", "lixeira_secoes", "marcas", "modelos", "adesivas"] { tab(v, t); }
    let velhos: Vec<(String, String, String)> = linhas(v, "secoes").iter().filter(|x| !txt(x, "grupo").is_empty() && !linhas(v, "grupos").iter().any(|g| g["id"] == x["grupo"])).map(|x| (txt(x, "id").into(), txt(x, "bloco").into(), txt(x, "grupo").into())).collect();
    for (i, b, g) in velhos { let gi = format!("g-{b}-{}", plano(&g).replace(|c: char| !c.is_ascii_alphanumeric(), "-")); if !linhas(v, "grupos").iter().any(|x| x["id"] == gi) { tab(v, "grupos").push(json!({"id":gi,"bloco":b,"nome":g,"pai":""})) } if let Ok(x) = achar(v, "secoes", &i) { x["grupo"] = json!(gi) } }
}
pub fn ler(c: &Ctx) -> Result<Value> { let mut v = base::ler(c, semente)?; ajeita(&mut v); senha::abrir(c, &mut v)?; Ok(v) }
fn dentro<T>(c: &Ctx, f: impl FnOnce(&mut Value) -> Result<T>) -> impl FnOnce(&mut Value) -> Result<T> { let c = Ctx { dir: c.dir.clone(), headless: c.headless }; move |v| { ajeita(v); let s = senha::abrir(&c, v)?; let r = f(v)?; senha::fechar(&c, v, s)?; Ok(r) } }
pub fn tx<T>(c: &Ctx, k: &str, f: impl FnOnce(&mut Value) -> Result<T>) -> Result<T> { base::tx(c, semente, k, dentro(c, f)) }
pub fn quieto<T>(c: &Ctx, f: impl FnOnce(&mut Value) -> Result<T>) -> Result<T> { base::quieto(c, semente, dentro(c, f)) }
pub fn ok() -> Value { json!({"ok":true}) }
/// Página aberta para mudança; conta como uso da seção com senha.
pub fn pag<'a>(c: &Ctx, v: &'a mut Value, i: &str) -> Result<&'a mut Value> { let p = achar(v, "paginas", i).map_err(|_| anyhow!("a página não existe ou está numa seção trancada: {i}"))?; senha::usou(c, txt(p, "secao")); Ok(p) }
/// A página e as subpáginas dela, na ordem da lista.
pub fn familia(v: &Value, i: &str) -> Vec<String> {
    let l = linhas(v, "paginas"); let Some(n) = l.iter().position(|p| p["id"] == i) else { return vec![] }; let (s, k) = (&l[n]["secao"], num(&l[n], "nivel", 0.));
    let mut o = vec![i.to_owned()]; for p in l[n + 1..].iter().filter(|p| p["secao"] == *s) { if num(p, "nivel", 0.) <= k { break } o.push(txt(p, "id").into()) } o
}
/// Ids pedidos, com as subpáginas junto quando 'com_subpaginas'.
fn quais(v: &Value, a: &Value) -> Result<Vec<String>> { let mut o: Vec<String> = vec![]; for i in ids(a)? { for x in if sim(a, "com_subpaginas") { familia(v, &i) } else { vec![i] } { if !o.contains(&x) { o.push(x) } } } let l = linhas(v, "paginas"); for i in &o { if !l.iter().any(|p| p["id"] == i.as_str()) { bail!("página não encontrada: {i}") } } o.sort_by_key(|i| l.iter().position(|p| p["id"] == i.as_str())); Ok(o) }
fn p_quais(mut p: Value) -> Value { p["id"] = t(); p["ids"] = json!({"type":"array","items":{"type":"string"}}); p["com_subpaginas"] = json!({"type":"boolean","description":"leva as subpáginas junto"}); p }
fn destrancada(v: &Value, i: &str) -> Result<()> { if sim(ver(v, "secoes", i)?, "trancada") { bail!("a seção está trancada; abra com a senha primeiro") } Ok(()) }

fn b() -> Value { json!({"type":"boolean"}) }
pub fn app() -> App {
    let _ = ABRE_CIFRA.set(senha::abre_anexo);
    let mut cmds = vec![
        cmd("arvore", "Lista blocos, grupos, seções e páginas (sem o conteúdo), a lixeira, as marcas próprias e os modelos. 'previa' é a primeira linha de quem não tem título", json!({}), &[], false, |c, _| {
            let mut v = ler(c)?;
            for t in ["paginas", "lixeira"] { for p in tab(&mut v, t) { let previa = if txt(p, "titulo").trim().is_empty() { primeira(p) } else { String::new() }; let o = p.as_object_mut().unwrap(); o.remove("caixas"); o.remove("tracos"); if !previa.is_empty() { p["previa"] = json!(previa) } } }
            for t in ["secoes", "lixeira_secoes"] { for x in tab(&mut v, t) { x["protegida"] = json!(x["cofre"].is_object()); x.as_object_mut().unwrap().remove("cofre"); } }
            for m in tab(&mut v, "modelos") { let o = m.as_object_mut().unwrap(); o.remove("caixas"); o.remove("tracos"); }
            v["prontos"] = json!(MODELOS.iter().map(|m| json!({"id":m.0,"nome":m.1,"categoria":m.2,"cor":m.4,"fundo":m.3})).collect::<Vec<_>>()); Ok(v)
        }),
        cmd("bloco_gravar", "Cria um bloco (sem id) ou edita (com id)", mais(BLOCO, json!({"id":t()})), &[], true, |c, a| gravar(c, "blocos", BLOCO, a, json!({"nome":"Novo bloco","cor":"#2f6fd0"}))),
        cmd("grupo_gravar", "Cria um grupo de seções (sem id, informe bloco) ou edita: nome, bloco, grupo de fora", mais(GRUPO, json!({"id":t()})), &[], true, |c, a| gravar(c, "grupos", GRUPO, a, json!({"nome":"Novo grupo","bloco":"","pai":"","recolhido":false}))),
        cmd("secao_gravar", "Cria uma seção (sem id, informe bloco) ou edita (com id)", mais(SECAO, json!({"id":t()})), &[], true, |c, a| gravar(c, "secoes", SECAO, a, json!({"nome":"Nova seção","cor":"#2f6fd0","grupo":"","bloco":""}))),
        cmd("bloco_excluir", "Exclui o bloco; as seções vão inteiras para a lixeira", json!({"id":t()}), &["id"], true, |c, a| tx(c, "", |v| {
            let i = s(a, "id")?; if linhas(v, "blocos").len() < 2 { bail!("é preciso manter um bloco") } tirar(v, "blocos", i)?;
            for s in secoes_de(v, "bloco", i) { lixo_secao(v, &s)?; } tab(v, "grupos").retain(|g| g["bloco"] != i); Ok(ok())
        })),
        cmd("grupo_excluir", "Exclui o grupo com os grupos de dentro; as seções vão para a lixeira, ou ficam soltas com 'manter_secoes'", json!({"id":t(),"manter_secoes":b()}), &["id"], true, |c, a| tx(c, "", |v| {
            ver(v, "grupos", s(a, "id")?)?; for g in dentro_do_grupo(v, s(a, "id")?) { for x in secoes_de(v, "grupo", &g) { if sim(a, "manter_secoes") { achar(v, "secoes", &x)?["grupo"] = json!("") } else { lixo_secao(v, &x)? } } tirar(v, "grupos", &g)?; } Ok(ok())
        })),
        cmd("secao_excluir", "Manda a seção com as páginas para a lixeira", json!({"id":t()}), &["id"], true, |c, a| tx(c, "", |v| { lixo_secao(v, s(a, "id")?)?; Ok(ok()) })),
        cmd("secao_restaurar", "Tira a seção inteira da lixeira, com as páginas que foram com ela", json!({"id":t()}), &["id"], true, |c, a| tx(c, "", |v| {
            let i = s(a, "id")?; let mut x = tirar(v, "lixeira_secoes", i)?; let g = x["excluida"].clone(); x.as_object_mut().unwrap().remove("excluida");
            if !linhas(v, "blocos").iter().any(|b| b["id"] == x["bloco"]) { x["bloco"] = v["blocos"][0]["id"].clone(); } if !linhas(v, "grupos").iter().any(|b| b["id"] == x["grupo"] && b["bloco"] == x["bloco"]) { x["grupo"] = json!(""); }
            let (d, f): (Vec<_>, Vec<_>) = std::mem::take(tab(v, "lixeira")).into_iter().partition(|p| p["secao"] == i && p["excluida"] == g); v["lixeira"] = json!(f); for mut p in d { p.as_object_mut().unwrap().remove("excluida"); tab(v, "paginas").push(p); } tab(v, "secoes").push(x); Ok(ok())
        })),
        cmd("secao_copiar", "Copia a seção com todas as páginas para um bloco ou grupo", json!({"id":t(),"bloco":t(),"grupo":t()}), &["id"], true, |c, a| tx(c, "", |v| {
            let i = s(a, "id")?; destrancada(v, i)?; let mut x = ver(v, "secoes", i)?.clone(); let n = id(); let mesmo = a["bloco"].as_str().is_none_or(|b| x["bloco"] == b) && a["grupo"].as_str().is_none_or(|g| x["grupo"] == g); x["id"] = json!(n); x.as_object_mut().unwrap().remove("cofre");
            if mesmo { x["nome"] = json!(format!("{} (cópia)", txt(&x, "nome"))) } if let Some(b) = a["bloco"].as_str() { ver(v, "blocos", b)?; if x["bloco"] != b { x["grupo"] = json!("") } x["bloco"] = json!(b); } if let Some(g) = a["grupo"].as_str() { if !g.is_empty() { let g = ver(v, "grupos", g)?; x["bloco"] = g["bloco"].clone(); } x["grupo"] = json!(g); }
            tab(v, "secoes").push(x.clone()); let ps: Vec<Value> = linhas(v, "paginas").iter().filter(|p| p["secao"] == i).cloned().collect(); for p in ps { let p = copia(c, &p, &n)?; tab(v, "paginas").push(p); } Ok(json!({"id":n}))
        })),
        cmd("secao_juntar", "Passa todas as páginas de uma seção para o fim de outra e exclui a seção vazia", json!({"id":t(),"em":{"type":"string","description":"seção que recebe"}}), &["id", "em"], true, |c, a| tx(c, "", |v| {
            let (i, e) = (s(a, "id")?, s(a, "em")?); if i == e { bail!("escolha outra seção") } destrancada(v, i)?; destrancada(v, e)?; let (d, f): (Vec<_>, Vec<_>) = std::mem::take(tab(v, "paginas")).into_iter().partition(|p| p["secao"] == i); v["paginas"] = json!(f); let n = d.len(); for mut p in d { p["secao"] = json!(e); tab(v, "paginas").push(p); } tirar(v, "secoes", i)?; Ok(json!({"paginas":n}))
        })),
        cmd("pagina_ler", "Lê uma página: caixas em HTML, texto puro, tinta e o que foi lido das imagens", json!({"id":t()}), &["id"], false, |c, a| { let mut v = ler(c)?; let p = pag(c, &mut v, s(a, "id")?)?; p["texto"] = json!(pag_texto(p)); Ok(p.take()) }),
        cmd("pagina_criar", "Cria uma página na seção, com HTML ou modelo opcional. Sem os dois, usa o modelo padrão da seção", mais(PAGINA, json!({"html":{"type":"string"},"modelo":{"type":"string","description":"id de um modelo de 'arvore' (prontos ou modelos); 'nenhum' ignora o padrão da seção"},"depois_de":{"type":"string","description":"id da página anterior"},"antes_de":t()})), &["secao"], true, |c, a| tx(c, "", |v| {
            destrancada(v, s(a, "secao")?)?; let g = agora(); let sec = ver(v, "secoes", s(a, "secao")?)?.clone();
            let mut p = json!({"id":id(),"titulo":"","criada":g,"alterada":g,"nivel":0,"fundo":"liso","caixas":[],"tracos":[]}); let h = txt(a, "html");
            let m = a["modelo"].as_str().or(if h.is_empty() { sec["modelo"].as_str() } else { None }).filter(|m| !m.is_empty() && *m != "nenhum"); if let Some(m) = m { usa_modelo(c, v, m, &mut p, &sec, a["modelo"].is_string())?; }
            aplicar(&mut p, a, PAGINA)?; confere(&p)?; if !h.is_empty() { p["caixas"] = json!([{"id":id(),"tipo":"texto","x":40,"y":20,"l":640,"html":sanear(h)}]); }
            let r = p.clone(); let l = tab(v, "paginas"); let i = a["depois_de"].as_str().and_then(|d| l.iter().position(|x| x["id"] == d)).map(|i| i + 1).or_else(|| a["antes_de"].as_str().and_then(|d| l.iter().position(|x| x["id"] == d))).unwrap_or(l.len()); l.insert(i, p); Ok(r)
        })),
        cmd("pagina_editar", "Muda título, seção, nível, papel, cor, data ou fixação de uma ou várias páginas", p_quais(props(PAGINA)), &[], true, |c, a| { let k = if a["titulo"].is_string() { a["id"].as_str().map(|i| format!("titulo{i}")).unwrap_or_default() } else { String::new() }; tx(c, &k, |v| {
            if let Some(x) = a["secao"].as_str() { destrancada(v, x)?; }
            for i in quais(v, a)? { if a["titulo"].is_string() { mais_::versionar(c, v, &i)?; } let p = pag(c, v, &i)?; let de = p["secao"].clone(); aplicar(p, a, PAGINA)?; confere(p)?; if a["recolhida"].is_null() || a.as_object().is_some_and(|o| o.len() > 2) { p["alterada"] = json!(agora()); } let q = p.clone(); if q["secao"] != de { let x = tirar(v, "paginas", &i)?; tab(v, "paginas").push(x); } } Ok(ok())
        }) }),
        cmd("mover", "Reordena um bloco, grupo, seção ou página, pondo antes de outro (sem 'antes' = no fim). A página leva as subpáginas", json!({"tipo":{"type":"string","enum":["blocos","grupos","secoes","paginas"]},"id":t(),"antes":t()}), &["tipo", "id"], true, |c, a| tx(c, "", |v| { let q = s(a, "tipo")?; match q {
            "blocos" | "grupos" | "secoes" => { base::mover(v, q, s(a, "id")?, a["antes"].as_str())?; if q == "secoes" { if let Some(x) = a["antes"].as_str() { let y = ver(v, q, x)?.clone(); let m = achar(v, q, s(a, "id")?)?; m["grupo"] = y["grupo"].clone(); m["bloco"] = y["bloco"].clone(); } } }
            "paginas" => { let f = familia(v, s(a, "id")?); if f.is_empty() { bail!("página não encontrada") } let antes = a["antes"].as_str(); if antes.is_some_and(|x| f.iter().any(|i| i == x)) { bail!("não dá para pôr a página dentro dela mesma") } let sec = antes.map(|x| ver(v, "paginas", x).map(|p| p["secao"].clone())).transpose()?; let mut m = vec![]; for i in &f { let mut p = tirar(v, "paginas", i)?; if let Some(s) = &sec { p["secao"] = s.clone(); } m.push(p); } let l = tab(v, "paginas"); let n = antes.and_then(|x| l.iter().position(|p| p["id"] == x)).unwrap_or(l.len()); l.splice(n..n, m); }
            _ => bail!("tipo inválido") } Ok(ok()) })),
        cmd("pagina_mover", "Move páginas para o fim de outra seção", p_quais(json!({"secao":t()})), &["secao"], true, |c, a| tx(c, "", |v| { let d = s(a, "secao")?; destrancada(v, d)?; let l = quais(v, a)?; let base = l.first().and_then(|i| ver(v, "paginas", i).ok()).map(|p| num(p, "nivel", 0.)).unwrap_or(0.); for i in &l { let mut p = tirar(v, "paginas", i)?; p["secao"] = json!(d); p["nivel"] = json!((num(&p, "nivel", 0.) - base).max(0.)); tab(v, "paginas").push(p); } Ok(json!({"paginas":l.len()})) })),
        cmd("pagina_copiar", "Copia páginas para o fim de outra seção", p_quais(json!({"secao":t()})), &["secao"], true, |c, a| tx(c, "", |v| { let d = s(a, "secao")?.to_owned(); destrancada(v, &d)?; let mut o = vec![]; for i in quais(v, a)? { let p = copia(c, ver(v, "paginas", &i)?, &d)?; o.push(p["id"].clone()); tab(v, "paginas").push(p); } Ok(json!({"ids":o})) })),
        cmd("pagina_duplicar", "Duplica a página logo abaixo dela", json!({"id":t()}), &["id"], true, |c, a| tx(c, "", |v| { let i = s(a, "id")?; let x = ver(v, "paginas", i)?; let mut p = copia(c, x, txt(x, "secao"))?; p["titulo"] = json!(format!("{} (cópia)", txt(&p, "titulo"))); let r = json!({"id":p["id"]}); let l = tab(v, "paginas"); let n = l.iter().position(|x| x["id"] == i).unwrap(); l.insert(n + 1, p); Ok(r) })),
        cmd("paginas_ordenar", "Ordena as páginas da seção por nome, criação ou alteração. As subpáginas acompanham a página delas", json!({"secao":t(),"por":{"type":"string","enum":["nome","criada","alterada"]},"decrescente":b()}), &["secao", "por"], true, |c, a| tx(c, "", |v| {
            let (sec, por) = (s(a, "secao")?, s(a, "por")?); if !["nome", "criada", "alterada"].contains(&por) { bail!("ordem inválida") } destrancada(v, sec)?; let (d, f): (Vec<_>, Vec<_>) = std::mem::take(tab(v, "paginas")).into_iter().partition(|p| p["secao"] == sec); let mut g: Vec<Vec<Value>> = vec![]; for p in d { if g.is_empty() || num(&p, "nivel", 0.) == 0. { g.push(vec![p]) } else { g.last_mut().unwrap().push(p) } }
            let k = |p: &Value| if por == "nome" { let t = txt(p, "titulo"); plano(&if t.trim().is_empty() { primeira(p) } else { t.into() }) } else { txt(p, por).to_owned() }; g.sort_by(|a, b| natural(&k(&a[0]), &k(&b[0]))); if sim(a, "decrescente") { g.reverse(); } v["paginas"] = json!(f.into_iter().chain(g.into_iter().flatten()).collect::<Vec<_>>()); Ok(ok())
        })),
        cmd("pagina_excluir", "Manda páginas para a lixeira do app", p_quais(json!({})), &[], true, |c, a| tx(c, "", |v| { let g = agora(); let l = quais(v, a)?; for i in &l { let mut p = tirar(v, "paginas", i)?; p["excluida"] = json!(g); tab(v, "lixeira").push(p); } Ok(json!({"paginas":l.len()})) })),
        cmd("pagina_restaurar", "Tira páginas da lixeira", json!({"id":t(),"ids":{"type":"array","items":{"type":"string"}}}), &[], true, |c, a| tx(c, "", |v| { for i in ids(a)? {
            let mut p = tirar(v, "lixeira", &i)?; p.as_object_mut().unwrap().remove("excluida");
            if !linhas(v, "secoes").iter().any(|x| x["id"] == p["secao"] && !sim(x, "trancada")) { let r = linhas(v, "secoes").iter().find(|x| x["nome"] == "Recuperadas" && !sim(x, "trancada")).map(|x| x["id"].clone()); p["secao"] = r.unwrap_or_else(|| { let b = v["blocos"][0]["id"].clone(); let i = json!(id()); tab(v, "secoes").push(json!({"id":i,"bloco":b,"nome":"Recuperadas","cor":"#5f6b76","grupo":""})); i }); }
            tab(v, "paginas").push(p); } Ok(ok()) })),
        cmd("lixeira_esvaziar", "Apaga de vez o que está na lixeira. Com 'antigas', só o que passou de 60 dias", json!({"antigas":b()}), &[], true, |c, a| { let f = |v: &mut Value| { let lim = (hoje() - chrono::Duration::days(60)).to_string(); let mut n = 0; for t in ["lixeira", "lixeira_secoes"] { let l = tab(v, t); let q = l.len(); l.retain(|p| sim(a, "antigas") && txt(p, "excluida") >= lim.as_str()); n += q - l.len(); } Ok(json!({"apagadas":n})) };
            // Conferência diária: sem nada vencido, nem abre a transação.
            if sim(a, "antigas") { quieto(c, f) } else { tx(c, "", f) } }),
        cmd("caixa_gravar", "Cria (sem id) ou edita (com id) uma caixa na página", mais(CAIXA, json!({"pagina":t(),"id":t(),"fim":{"type":"boolean","description":"caixa nova embaixo de tudo"}})), &["pagina"], true, |c, a| {
            let k = a["id"].as_str().map(|i| format!("caixa{i}")).unwrap_or_default();
            if let Some(x) = a["anexo"].as_str().filter(|x| !x.is_empty()) { anexo(c, x)?; }
            tx(c, &k, |v| { let pi = s(a, "pagina")?; pag(c, v, pi)?; mais_::versionar(c, v, pi)?; let p = achar(v, "paginas", pi)?; p["alterada"] = json!(agora());
                let i = match a["id"].as_str() { Some(i) => i.to_owned(), None => { let i = id(); let y = if sim(a, "fim") { base_da(p) } else { 20. }; tab(p, "caixas").push(json!({"id":i,"tipo":"texto","x":40,"y":y,"l":480,"html":""})); i } };
                let x = achar(p, "caixas", &i)?; aplicar(x, a, CAIXA)?; Ok(x.clone()) })
        }),
        cmd("caixa_excluir", "Exclui uma ou várias caixas e, com 'tracos', a tinta junto", json!({"pagina":t(),"id":t(),"ids":{"type":"array","items":{"type":"string"}},"tracos":{"type":"array","items":{"type":"string"}}}), &["pagina"], true, |c, a| tx(c, "", |v| { let pi = s(a, "pagina")?; pag(c, v, pi)?; mais_::versionar(c, v, pi)?; let p = achar(v, "paginas", pi)?; let l = linhas(a, "tracos"); tab(p, "tracos").retain(|t| !l.contains(&t["id"])); if l.is_empty() || a["ids"].is_array() || a["id"].is_string() { for i in ids(a)? { tirar(p, "caixas", &i)?; } } p["alterada"] = json!(agora()); Ok(ok()) })),
        cmd("caixa_juntar", "Junta o texto de uma caixa no fim de outra", json!({"pagina":t(),"de":t(),"para":t()}), &["pagina", "de", "para"], true, |c, a| tx(c, "", |v| { let pi = s(a, "pagina")?; pag(c, v, pi)?; mais_::versionar(c, v, pi)?; let p = achar(v, "paginas", pi)?; if a["de"] == a["para"] { bail!("escolha duas caixas") } for k in ["de", "para"] { if txt(ver(p, "caixas", s(a, k)?)?, "tipo") != "texto" { bail!("só caixas de texto se juntam") } } let d = tirar(p, "caixas", s(a, "de")?)?; let x = achar(p, "caixas", s(a, "para")?)?; let (dx, dy) = (num(&d, "y", 0.) < num(x, "y", 0.), txt(x, "html").to_owned()); x["html"] = json!(if dx { format!("{}{dy}", txt(&d, "html")) } else { format!("{dy}{}", txt(&d, "html")) }); if dx { x["y"] = d["y"].clone(); } x["l"] = json!(num(x, "l", 480.).max(num(&d, "l", 480.))); p["alterada"] = json!(agora()); Ok(p["caixas"].clone()) })),
        cmd("pagina_mexer", "Move caixas e traços juntos por (dx, dy). Sem ids, tudo que começa abaixo de 'desde_y': serve para abrir ou tirar espaço no meio da página", json!({"pagina":t(),"caixas":{"type":"array","items":{"type":"string"}},"tracos":{"type":"array","items":{"type":"string"}},"dx":{"type":"number"},"dy":{"type":"number"},"desde_y":{"type":"number"}}), &["pagina"], true, |c, a| tx(c, "", |v| {
            let pi = s(a, "pagina")?; pag(c, v, pi)?; mais_::versionar(c, v, pi)?; let p = achar(v, "paginas", pi)?; let (dx, dy, y) = (num(a, "dx", 0.), num(a, "dy", 0.), a["desde_y"].as_f64()); if y.is_none() && !a["caixas"].is_array() && !a["tracos"].is_array() { bail!("diga quais caixas e traços, ou 'desde_y'") }
            for x in tab(p, "caixas") { if y.is_some_and(|y| num(x, "y", 0.) >= y) || linhas(a, "caixas").contains(&x["id"]) { x["x"] = json!((num(x, "x", 0.) + dx).max(0.)); x["y"] = json!((num(x, "y", 0.) + dy).max(0.)); } }
            for t in tab(p, "tracos") { let ty = linhas(t, "p").iter().skip(1).step_by(2).filter_map(Value::as_f64).fold(f64::MAX, f64::min); if y.is_some_and(|y| ty >= y) || linhas(a, "tracos").contains(&t["id"]) { let q: Vec<f64> = linhas(t, "p").iter().filter_map(Value::as_f64).enumerate().map(|(i, n)| ((n + if i % 2 == 0 { dx } else { dy }) * 10.).round() / 10.).collect(); t["p"] = json!(q); } }
            p["alterada"] = json!(agora()); Ok(p.clone())
        })),
        cmd("tinta_gravar", "Acrescenta um traço de tinta: pontos [x,y,x,y...]", p_traco(json!({"pagina":t()})), &["pagina", "pontos"], true, |c, a| tx(c, "", |v| { let t = traco(a)?; let pi = s(a, "pagina")?; pag(c, v, pi)?; mais_::versionar(c, v, pi)?; let p = achar(v, "paginas", pi)?; tab(p, "tracos").push(t.clone()); p["alterada"] = json!(agora()); Ok(t) })),
        cmd("tinta_trocar", "Tira traços e põe outros no lugar, num só passo: borracha, mover, recolorir, virar forma. 'por' aceita os campos de tinta_gravar; com 'id' mantém o traço no mesmo lugar da ordem. 'texto' cria uma caixa com o que foi lido", json!({"pagina":t(),"tirar":{"type":"array","items":{"type":"string"}},"por":{"type":"array","items":{"type":"object","properties":p_traco(json!({"id":t()}))}},"texto":{"type":"object","properties":{"html":t(),"x":{"type":"number"},"y":{"type":"number"},"l":{"type":"number"}}}}), &["pagina"], true, |c, a| tx(c, "", |v| {
            let pi = s(a, "pagina")?; pag(c, v, pi)?; mais_::versionar(c, v, pi)?; let p = achar(v, "paginas", pi)?; let q = linhas(a, "tirar"); let mut novos = vec![];
            for x in linhas(a, "por") { let mut t = traco(x)?; if let Some(i) = x["id"].as_str() { t["id"] = json!(i); if let Some(y) = tab(p, "tracos").iter_mut().find(|y| y["id"] == i) { *y = t.clone(); novos.push(t); continue } } tab(p, "tracos").push(t.clone()); novos.push(t); }
            tab(p, "tracos").retain(|t| !q.contains(&t["id"]) || novos.iter().any(|n| n["id"] == t["id"])); let cx = if a["texto"].is_object() { let mut x = json!({"id":id(),"tipo":"texto","x":40,"y":20,"l":480,"html":""}); aplicar(&mut x, &a["texto"], CAIXA)?; tab(p, "caixas").push(x.clone()); x } else { Value::Null }; p["alterada"] = json!(agora()); Ok(json!({"tracos":novos,"caixa":cx}))
        })),
        cmd("tinta_apagar", "Apaga traços pelos ids, ou toda a tinta da página sem 'ids'", json!({"pagina":t(),"ids":{"type":"array","items":t()}}), &["pagina"], true, |c, a| tx(c, "", |v| { let pi = s(a, "pagina")?; pag(c, v, pi)?; mais_::versionar(c, v, pi)?; let p = achar(v, "paginas", pi)?; match a["ids"].as_array() { Some(i) => tab(p, "tracos").retain(|t| !i.contains(&t["id"])), None => p["tracos"] = json!([]) } Ok(ok()) })),
        cmd("buscar", "Busca em títulos, texto, imagens e escrita à mão; devolve trecho e caminho. Sem 'q' e com 'desde', lista o que mudou no período", json!({"q":t(),"bloco":t(),"grupo":t(),"secao":{"type":"string","description":"limita a uma seção"},"pagina":t(),"desde":{"type":"string","description":"AAAA-MM-DD: só páginas alteradas desde esse dia"}}), &[], false, |c, a| {
            let v = ler(c)?; let q = txt(a, "q"); let desde = a["desde"].as_str().map(data).transpose()?.map(|d| d.to_string()); if q.trim().is_empty() && desde.is_none() { return Ok(json!([])) } let ix = mais_::indice(c); let gs = a["grupo"].as_str().map(|g| dentro_do_grupo(&v, g));
            let mut o: Vec<Value> = linhas(&v, "paginas").iter().filter(|p| a["secao"].as_str().is_none_or(|x| p["secao"] == x) && a["pagina"].as_str().is_none_or(|x| p["id"] == x) && desde.as_ref().is_none_or(|d| txt(p, "alterada") >= d.as_str())).filter_map(|p| {
                let sc = ver(&v, "secoes", txt(p, "secao")).ok()?; if a["bloco"].as_str().is_some_and(|b| sc["bloco"] != b) || gs.as_ref().is_some_and(|g| !g.iter().any(|x| sc["grupo"] == x.as_str())) { return None }
                let bl = ver(&v, "blocos", txt(sc, "bloco")).map(|b| txt(b, "nome")).unwrap_or(""); let t = pag_texto(p); let ti = if txt(p, "titulo").trim().is_empty() { primeira(p) } else { txt(p, "titulo").into() }; let r = |onde: &str, tr: String| Some(json!({"id":p["id"],"titulo":ti,"secao":sc["nome"],"bloco":bl,"trecho":tr,"onde":onde,"alterada":p["alterada"]}));
                if q.trim().is_empty() { return r("alterada", trecho(&t, "")) } if casa(&ti, q) { return r("titulo", trecho(&t, q)) } if casa(&format!("{ti} {t}"), q) { return r("texto", trecho(&t, q)) }
                let im = senha::usados(p).iter().filter_map(|i| ix["img"][i]["t"].as_str()).collect::<Vec<_>>().join("\n"); if casa(&im, q) { return r("imagem", trecho(&im, q)) } let m = txt(&ix["tinta"][txt(p, "id")], "t"); if casa(m, q) { return r("mao", trecho(m, q)) } None
            }).collect(); if q.trim().is_empty() { o.sort_by(|a, b| txt(b, "alterada").cmp(txt(a, "alterada"))) } else { o.sort_by_key(|x| x["onde"] != "titulo") } Ok(json!(o))
        }),
        cmd("marcas_listar", "Lista as linhas marcadas (tarefas, importante, perguntas...) de todas as páginas, ou só de um bloco, seção ou página", json!({"marca":{"type":"string","description":"id da marca, pronta ou própria"},"abertas":{"type":"boolean","description":"só as não feitas"},"bloco":t(),"grupo":t(),"secao":t(),"pagina":t(),"desde":t()}), &[], false, |c, a| Ok(json!(marcadas(&ler(c)?, a)?))),
        cmd("marca_gravar", "Cria (sem id) ou edita uma marca própria. 'tarefa' faz dela uma caixa de marcar. Nas marcas prontas, 'id' da pronta muda nome, ícone e cor", json!({"id":t(),"nome":t(),"icone":{"type":"string","description":"nome do ícone"},"cor":t(),"tarefa":b(),"realce":{"type":"string","description":"cor de fundo da linha"}}), &["nome"], true, |c, a| tx(c, "", |v| {
            let n = s(a, "nome")?.trim(); if n.is_empty() || n.chars().count() > 60 { bail!("o nome precisa ter de 1 a 60 letras") } for k in ["cor", "realce"] { if a[k].as_str().is_some_and(|x| !x.is_empty() && !cor_ok(x)) { bail!("cor inválida") } } if a["icone"].as_str().is_some_and(|i| !i.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') || i.len() > 60) { bail!("ícone inválido") }
            let i = match a["id"].as_str() { Some(i) => { if !MARCAS.contains(&i) { ver(v, "marcas", i)?; } i.to_owned() } None => format!("m{}", id()) }; let l = tab(v, "marcas"); if !l.iter().any(|x| x["id"] == i) { l.push(json!({"id":i,"icone":"tag","cor":"#2f6fd0","tarefa":false,"realce":""})) } let x = achar(v, "marcas", &i)?; for k in ["nome", "icone", "cor", "tarefa", "realce"] { if !a[k].is_null() { x[k] = a[k].clone() } } x["nome"] = json!(n); Ok(x.clone())
        })),
        cmd("marca_excluir", "Exclui uma marca própria (as linhas ficam sem ela) ou desfaz a mudança numa marca pronta", json!({"id":t()}), &["id"], true, |c, a| tx(c, "", |v| { let i = s(a, "id")?.to_owned(); tirar(v, "marcas", &i)?; if !MARCAS.contains(&i.as_str()) { for p in tab(v, "paginas") { for x in tab(p, "caixas") { if txt(x, "html").contains(&i) { let h = sem_marca(txt(x, "html"), &i); x["html"] = json!(h); } } } } Ok(ok()) })),
        cmd("exportar", "Exporta página, seção ou bloco em html, mht, md, txt, docx, pdf ou xps", p_saida(json!({"id":{"type":"string","description":"id da página, seção ou bloco"},"ids":{"type":"array","items":{"type":"string"},"description":"várias páginas"},"formato":{"type":"string","enum":sai::FORMATOS}})), &["formato"], false, sai::exportar),
        cmd("importar", "Importa .txt, .md, .html ou .docx como páginas novas", mais(&[], { let mut p = p_entrada(); p["secao"] = t(); p }), &["secao"], true, |c, a| {
            let (n, b) = entrada(a)?; let (nome, ext) = n.rsplit_once('.').unwrap_or((&n, "txt")); let mut ps: Vec<(String, String, i64)> = vec![];
            match ext.to_lowercase().as_str() { "html" | "htm" => ps.push((nome.into(), para_texto(&b), 0)), "md" => ps.push((nome.into(), md_html(&para_texto(&b)), 0)), "txt" => ps.push((nome.into(), para_texto(&b).lines().map(|l| format!("<p>{}</p>", if l.trim().is_empty() { "<br>".into() } else { esc(l) })).collect(), 0)), "docx" => ps.push((nome.into(), crate::arquivos_ver::word(&b)?, 0)), x => bail!("formato não aceito: .{x}") }
            tx(c, "", |v| { destrancada(v, s(a, "secao")?)?; let g = agora(); let mut r = vec![]; for (nome, h, n) in ps { let i = id(); r.push(json!(i)); tab(v, "paginas").push(json!({"id":i,"secao":a["secao"],"titulo":nome,"criada":g,"alterada":g,"nivel":n,"fundo":"liso","tracos":[],"caixas":[{"id":id(),"tipo":"texto","x":40,"y":20,"l":720,"html":sanear(&h)}]})); } Ok(json!({"id":r.first(),"ids":r})) })
        }),
        cmd("ia", "IA local sobre a página: resumir, tarefas, reescrever ou perguntar. Só devolve o texto; não altera a página", json!({"pagina":t(),"acao":{"type":"string","enum":["resumir","tarefas","reescrever","perguntar"]},"texto":{"type":"string","description":"trecho a reescrever ou a pergunta"}}), &["pagina", "acao"], false, |c, a| {
            let v = ler(c)?; let p = ver(&v, "paginas", s(a, "pagina")?)?; let t: String = pag_texto(p).chars().take(12000).collect();
            let (sys, u) = match s(a, "acao")? { "resumir" => ("Resuma a nota em português, em até 5 tópicos curtos. Use só o que está nela.", t), "tarefas" => ("Extraia as tarefas da nota, uma por linha, em português. Sem comentários.", t),
                "reescrever" => ("Reescreva o texto em português claro e correto, mantendo o sentido. Devolva só o texto.", s(a, "texto")?.into()), "perguntar" => ("Responda em português usando apenas a nota. Se não estiver nela, diga que não está.", format!("NOTA:\n{t}\n\nPERGUNTA: {}", s(a, "texto")?)), _ => bail!("ação inválida") };
            Ok(json!({"texto":c.ai(sys, &u)?}))
        }),
    ];
    cmds.extend(mais_::comandos()); cmds.extend(crate::leitor::comandos()); cmds.extend(comuns());
    App { id: "notas", name: "Notas", desc: "Blocos, seções e páginas livres", color: "#6b4fa0", icon: "notebook", assets: crate::ui, cmds }
}
fn gravar(c: &Ctx, tb: &str, cs: &[Campo], a: &Value, padrao: Value) -> Result<Value> {
    if a["nome"].as_str().is_some_and(|n| n.trim().is_empty()) { bail!("o nome não pode ficar vazio") }
    let k = if tb == "grupos" && a["recolhido"].is_boolean() { "recolher" } else { "" };
    tx(c, k, |v| {
        if tb != "blocos" && (a["id"].is_null() || a["bloco"].is_string()) { ver(v, "blocos", s(a, "bloco")?)?; }
        let mut x = match a["id"].as_str() { Some(i) => ver(v, tb, i)?.clone(), None => { let mut p = padrao; p["id"] = json!(id()); p } }; let bloco = x["bloco"].clone(); aplicar(&mut x, a, cs)?;
        if tb == "secoes" { let g = txt(&x, "grupo").to_owned(); if !g.is_empty() { match ver(v, "grupos", &g).map(|g| g["bloco"].clone()) { Ok(b) if a["grupo"].is_string() => x["bloco"] = b, Ok(b) => if b != x["bloco"] { x["grupo"] = json!("") }, Err(_) => { // Um nome no lugar do id acha ou cria o grupo.
            let i = linhas(v, "grupos").iter().find(|y| y["bloco"] == x["bloco"] && y["nome"] == g.as_str()).map(|y| y["id"].clone()).unwrap_or_else(|| { let i = json!(id()); let n = json!({"id":i,"bloco":x["bloco"],"nome":g,"pai":""}); tab(v, "grupos").push(n); i }); x["grupo"] = i; } } }
            let m = txt(&x, "modelo"); if !m.is_empty() && a["modelo"].is_string() && !MODELOS.iter().any(|p| p.0 == m) { ver(v, "modelos", m)?; } }
        if tb == "grupos" { let p = txt(&x, "pai").to_owned(); if !p.is_empty() { x["bloco"] = ver(v, "grupos", &p)?["bloco"].clone(); if dentro_do_grupo(v, txt(&x, "id")).contains(&p) { bail!("um grupo não pode ficar dentro dele mesmo") } }
            if a["id"].is_string() && x["bloco"] != bloco { for g in dentro_do_grupo(v, txt(&x, "id")) { if let Ok(y) = achar(v, "grupos", &g) { y["bloco"] = x["bloco"].clone() } for q in secoes_de(v, "grupo", &g) { achar(v, "secoes", &q)?["bloco"] = x["bloco"].clone(); } } if p.is_empty() { x["pai"] = json!("") } } }
        if tb == "blocos" && sim(&x, "fechado") && !linhas(v, "blocos").iter().any(|b| b["id"] != x["id"] && !sim(b, "fechado")) { bail!("deixe ao menos um bloco aberto") }
        match a["id"].as_str() { Some(i) => *achar(v, tb, i)? = x.clone(), None => tab(v, tb).push(x.clone()) } if let Some(o) = x.as_object_mut() { o.remove("cofre"); } Ok(x)
    })
}
fn confere(p: &Value) -> Result<()> {
    if !(0.0..=2.0).contains(&num(p, "nivel", 0.0)) { bail!("nível vai de 0 a 2") }
    let q = &p["papel"]; if !q.is_null() { if !q.is_object() || !["auto", "a4", "a5", "a3", "carta", "oficio", "cartao", "livre"].contains(&txt(q, "tam")) { bail!("papel inválido") } for k in ["l", "a"] { if !q[k].is_null() && !(20. ..=2000.).contains(&num(q, k, 0.)) { bail!("o papel vai de 20 a 2000 mm") } } if !q["margens"].is_null() && (linhas(q, "margens").len() != 4 || !linhas(q, "margens").iter().all(|m| m.as_f64().is_some_and(|m| (0. ..=100.).contains(&m)))) { bail!("margens: quatro números de 0 a 100 mm") } } Ok(())
}
fn p_traco(extra: Value) -> Value { let mut p = json!({"pontos":{"type":"array","items":{"type":"number"}},"cor":t(),"espessura":{"type":"number"},"marca_texto":{"type":"boolean"},"pressao":{"type":"array","items":{"type":"number"},"description":"pressão de 0 a 1 em cada ponto"},"efeito":{"type":"string","enum":["","galaxia","arcoiris","lava","oceano","ouro","prata"]},"forma":{"type":"string","description":"forma limpa: reta, seta, seta_dupla, retangulo, elipse, triangulo, losango, pentagono, hexagono, estrela, eixos, eixos3d, curva"},"quando":{"type":"number","description":"momento do traço, em milissegundos desde 1970"},"gravacao":{"type":"string","description":"caixa de áudio ou vídeo que gravava na hora"},"seg":{"type":"number","description":"segundo da gravação"}}); for (k, v) in extra.as_object().unwrap() { p[k] = v.clone() } p }
fn traco(a: &Value) -> Result<Value> {
    let pts = a["pontos"].as_array().filter(|p| p.len() >= 2 && p.len() % 2 == 0 && p.len() <= 20000 && p.iter().all(|x| x.as_f64().is_some_and(|x| x.abs() < 1e6))).ok_or_else(|| anyhow!("pontos inválidos: use [x,y,x,y...]"))?;
    let cor = a["cor"].as_str().unwrap_or("#242424"); if !cor_ok(cor) { bail!("cor inválida") }
    let mut t = json!({"id":id(),"p":pts,"cor":cor,"e":num(a, "espessura", 2.0).clamp(0.5, 60.0),"m":sim(a, "marca_texto")});
    if let Some(p) = a["pressao"].as_array() { if p.len() * 2 != pts.len() || !p.iter().all(|x| x.as_f64().is_some_and(|x| (0. ..=1.).contains(&x))) { bail!("a pressão precisa de um número de 0 a 1 por ponto") } t["pr"] = a["pressao"].clone(); }
    if let Some(f) = a["efeito"].as_str().filter(|f| !f.is_empty()) { if !["galaxia", "arcoiris", "lava", "oceano", "ouro", "prata"].contains(&f) { bail!("efeito inválido") } t["ef"] = json!(f); }
    if let Some(f) = a["forma"].as_str().filter(|f| !f.is_empty()) { if f.len() > 20 || !f.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') { bail!("forma inválida") } t["f"] = json!(f); }
    for (k, n) in [("quando", "q"), ("seg", "s")] { if let Some(x) = a[k].as_f64() { t[n] = json!(x) } } if let Some(g) = a["gravacao"].as_str().filter(|g| !g.is_empty()) { t["g"] = json!(g); } Ok(t)
}
pub fn base_da(p: &Value) -> f64 { linhas(p, "caixas").iter().map(|x| num(x, "y", 0.) + if txt(x, "tipo") == "texto" { 40. + texto(txt(x, "html")).lines().map(|l| 1. + (l.chars().count() as f64 * 7.5 / num(x, "l", 480.)).floor()).sum::<f64>() * 24. } else { num(x, "a", num(x, "l", 300.)) + 20. }).fold(20., f64::max) }
fn secoes_de(v: &Value, k: &str, i: &str) -> Vec<String> { linhas(v, "secoes").iter().filter(|x| x[k] == i).map(|x| txt(x, "id").to_owned()).collect() }
/// O grupo e todos os grupos de dentro.
fn dentro_do_grupo(v: &Value, i: &str) -> Vec<String> { let mut o = vec![i.to_owned()]; let mut n = 0; while n < o.len() { for g in linhas(v, "grupos") { let x = txt(g, "id"); if g["pai"] == o[n].as_str() && !o.iter().any(|y| y == x) { o.push(x.into()) } } n += 1; } o }
fn lixo_secao(v: &mut Value, i: &str) -> Result<()> {
    let mut x = tirar(v, "secoes", i)?; let g = agora(); x["excluida"] = json!(g); let (f, l): (Vec<_>, Vec<_>) = std::mem::take(tab(v, "paginas")).into_iter().partition(|p| p["secao"] != i); v["paginas"] = json!(f);
    for mut p in l { p["excluida"] = json!(g); tab(v, "lixeira").push(p); } tab(v, "lixeira_secoes").push(x); Ok(())
}
/// Cópia com ids novos; os anexos também são copiados, para cada página ter os seus.
fn copia(c: &Ctx, p: &Value, sec: &str) -> Result<Value> { let mut p = p.clone(); p["id"] = json!(id()); p["secao"] = json!(sec); p["fixada"] = json!(false); let g = agora(); p["alterada"] = json!(g); copia_anexos(c, &mut p)?; for x in tab(&mut p, "caixas") { x["id"] = json!(id()); } for x in tab(&mut p, "tracos") { x["id"] = json!(id()); } Ok(p) }
fn copia_anexos(c: &Ctx, p: &mut Value) -> Result<()> { let mut t = p["caixas"].to_string(); for i in senha::usados(p) { if let Ok(b) = ler_anexo(c, &i) { let n = anexar(c, &i, &b)?; t = t.replace(&i, &n); } } p["caixas"] = serde_json::from_str(&t)?; Ok(()) }
fn usa_modelo(c: &Ctx, v: &Value, m: &str, p: &mut Value, sec: &Value, titulo: bool) -> Result<()> {
    if let Some(m) = MODELOS.iter().find(|x| x.0 == m) { if titulo { p["titulo"] = json!(m.1); } p["fundo"] = json!(m.3); if !m.4.is_empty() { p["cor"] = json!(m.4); } let h = datas(m.5, txt(sec, "nome")); if !h.is_empty() { p["caixas"] = json!([{"id":id(),"tipo":"texto","x":40,"y":20,"l":640,"html":h}]); } return Ok(()) }
    let m = ver(v, "modelos", m).map_err(|_| anyhow!("modelo desconhecido"))?; let mut q = json!({"caixas":m["caixas"],"tracos":m["tracos"]}); copia_anexos(c, &mut q)?; for t in ["caixas", "tracos"] { for x in tab(&mut q, t) { x["id"] = json!(id()); } p[t] = q[t].take(); } for x in tab(p, "caixas") { if txt(x, "html").contains('{') { let h = datas(txt(x, "html"), txt(sec, "nome")); x["html"] = json!(h); } } for k in ["fundo", "cor", "cor_linha", "papel"] { if !m[k].is_null() { p[k] = m[k].clone() } } if titulo { p["titulo"] = m["nome"].clone(); } Ok(())
}
fn datas(h: &str, sec: &str) -> String { h.replace("{data}", &hoje().format("%d/%m/%Y").to_string()).replace("{secao}", &esc(sec)) }
/// Compara nomes com número no meio pelo valor: "Aula 2" antes de "Aula 10".
fn natural(a: &str, b: &str) -> std::cmp::Ordering { let p = |t: &str| { let mut o: Vec<(u64, String)> = vec![]; for ch in t.chars() { let d = ch.is_ascii_digit(); match o.last_mut() { Some(l) if d && l.1.is_empty() => l.0 = l.0.saturating_mul(10).saturating_add(ch as u64 - 48), Some(l) if !d && !l.1.is_empty() => l.1.push(ch), _ => o.push(if d { (ch as u64 - 48, String::new()) } else { (0, ch.to_string()) }) } } o }; p(a).cmp(&p(b)) }
pub fn ordem(p: &Value) -> Vec<&Value> { let mut c: Vec<_> = linhas(p, "caixas").iter().collect(); c.sort_by(|a, b| (num(a, "y", 0.0), num(a, "x", 0.0)).partial_cmp(&(num(b, "y", 0.0), num(b, "x", 0.0))).unwrap()); c }
pub fn pag_texto(p: &Value) -> String { ordem(p).iter().map(|c| if txt(c, "tipo") == "texto" { texto(txt(c, "html")) } else { [txt(c, "nome"), txt(c, "alt")].iter().filter(|x| !x.is_empty()).map(|x| x.to_string()).collect::<Vec<_>>().join(" ") }).filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n") }
fn primeira(p: &Value) -> String { pag_texto(p).lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").chars().take(80).collect() }
pub fn trecho(t: &str, q: &str) -> String { let p = plano(q); let p = p.split_whitespace().next().unwrap_or(""); let l = t.lines().find(|l| plano(l).contains(p)).or(t.lines().next()).unwrap_or(""); let i = plano(l).find(p).map(|i| plano(l)[..i].chars().count()).unwrap_or(0).saturating_sub(50); format!("{}{}", if i > 0 { "…" } else { "" }, l.chars().skip(i).take(140).collect::<String>()) }
pub fn marcadas(v: &Value, a: &Value) -> Result<Vec<Value>> {
    let minhas: Vec<&str> = linhas(v, "marcas").iter().map(|m| txt(m, "id")).collect(); let gs = a["grupo"].as_str().map(|g| dentro_do_grupo(v, g)); let desde = a["desde"].as_str().map(data).transpose()?.map(|d| d.to_string()).unwrap_or_default(); let mut o = vec![];
    for p in linhas(v, "paginas") { let Ok(sc) = ver(v, "secoes", txt(p, "secao")) else { continue }; if a["bloco"].as_str().is_some_and(|b| sc["bloco"] != b) || a["secao"].as_str().is_some_and(|b| sc["id"] != b) || a["pagina"].as_str().is_some_and(|b| p["id"] != b) || gs.as_ref().is_some_and(|g| !g.iter().any(|x| sc["grupo"] == x.as_str())) || txt(p, "alterada") < desde.as_str() { continue }
        for x in ordem(p) { for (n, m) in marcas(txt(x, "html"), &minhas).into_iter().enumerate() {
            if a["marca"].as_str().is_none_or(|q| q == m.0) && !(sim(a, "abertas") && m.1) { o.push(json!({"pagina":p["id"],"titulo":if txt(p, "titulo").is_empty() { primeira(p) } else { txt(p, "titulo").into() },"secao":sc["nome"],"caixa":x["id"],"n":n,"marca":m.0,"feita":m.1,"texto":m.2,"quando":p["alterada"]})) }
        } } } Ok(o)
}
/// (marca, feita, texto) de cada linha marcada.
fn marcas(h: &str, minhas: &[&str]) -> Vec<(String, bool, String)> {
    let mut o = vec![]; let mut r = h;
    while let Some(i) = r.find("data-marca=\"") {
        let ini = r[..i].rfind('<').unwrap_or(i); let tag: String = r[ini + 1..].chars().take_while(|c| c.is_alphanumeric()).collect();
        let f = r[ini..].find('>').map(|x| ini + x + 1).unwrap_or(r.len()); let abre = &r[ini..f]; let fim = r[f..].find(&format!("</{tag}>")).map(|x| f + x).unwrap_or(r.len());
        for m in r[i + 12..].split('"').next().unwrap_or("").split(' ') { if MARCAS.contains(&m) || minhas.contains(&m) { o.push((m.to_owned(), abre.contains("data-feita=\"1\""), texto(&r[f..fim]))) } } r = &r[f..];
    } o
}
fn sem_marca(h: &str, m: &str) -> String { let mut o = String::new(); let mut r = h; while let Some(i) = r.find("data-marca=\"") { let (a, b) = r.split_at(i + 12); o.push_str(a); let f = b.find('"').unwrap_or(b.len()); o.push_str(&b[..f].split(' ').filter(|x| *x != m).collect::<Vec<_>>().join(" ")); r = &b[f..]; } (o + r).replace(" data-marca=\"\"", "") }
/// Conversão enxuta HTML -> Markdown (o HTML já vem saneado).
pub fn html_md(h: &str) -> String {
    let mut o = String::new(); let mut r = h; let mut num: Vec<Option<u32>> = vec![]; let (mut td, mut cab) = (0, false);
    while let Some(i) = r.find('<') {
        o.push_str(&r[..i]); let f = r[i..].find('>').map(|x| i + x).unwrap_or(r.len() - 1); let t = &r[i + 1..f]; let fecha = t.starts_with('/'); let n: String = t.trim_start_matches('/').chars().take_while(|c| c.is_alphanumeric()).collect();
        if !fecha && t.contains("data-marca=\"") && n != "li" { let m = t.split("data-marca=\"").nth(1).unwrap_or("").split('"').next().unwrap_or(""); if m.contains("tarefa") { o.push_str(if t.contains("data-feita=\"1\"") { "- [x] " } else { "- [ ] " }) } else { o.push_str(&format!("**[{m}]** ")) } }
        match (n.as_str(), fecha) {
            ("b" | "strong", _) => o.push_str("**"), ("i" | "em", _) => o.push('*'), ("s" | "strike" | "del", _) => o.push_str("~~"), ("code", _) => o.push('`'), ("br", _) => o.push('\n'), ("hr", _) => o.push_str("\n---\n"),
            ("h1" | "h2" | "h3" | "h4", false) => o.push_str(&format!("\n{} ", "#".repeat(1 + n[1..].parse::<usize>().unwrap_or(1)))), ("blockquote", false) => o.push_str("> "),
            ("ul", false) => num.push(None), ("ol", false) => num.push(Some(0)), ("ul" | "ol", true) => { num.pop(); o.push('\n') }
            ("li", false) => { if !o.ends_with('\n') && !o.is_empty() { o.push('\n') } o.push_str(&"  ".repeat(num.len().saturating_sub(1))); match num.last_mut() { Some(Some(k)) => { *k += 1; o.push_str(&format!("{k}. ")) } _ => o.push_str("- ") } }
            ("table", false) => { o.push('\n'); cab = true } ("table", true) => o.push('\n'),
            ("tr", false) => { o.push('|'); td = 0 } ("td" | "th", true) => { o.push('|'); td += 1 } ("tr", true) => { o.push('\n'); if cab && td > 0 { o.push_str(&format!("|{}\n", "---|".repeat(td))) } cab = false }
            ("p" | "div" | "h1" | "h2" | "h3" | "h4" | "blockquote", true) => o.push_str("\n\n"),
            ("a", false) => o.push('['), ("a", true) => o.push(']'), _ => {}
        }
        if n == "a" && !fecha { let u = t.split("href=\"").nth(1).and_then(|x| x.split('"').next()).unwrap_or(""); if let Some(e) = r[f..].find("</a>") { let tx = texto(&r[f + 1..f + e]); o.push_str(&format!("{tx}]({u})")); r = &r[f + e + 4..]; continue } }
        r = &r[f + 1..];
    }
    o.push_str(r); let mut o = desesc(&o); while o.contains("\n\n\n") { o = o.replace("\n\n\n", "\n\n") } o.trim().to_owned()
}
fn md_linha(t: &str) -> String {
    let mut o = esc(t);
    for (m, g) in [("**", "b"), ("~~", "s"), ("`", "code"), ("*", "i")] { while let Some(i) = o.find(m) { let Some(j) = o[i + m.len()..].find(m).filter(|j| *j > 0) else { break }; let d = o[i + m.len()..i + m.len() + j].to_owned(); o.replace_range(i..i + 2 * m.len() + j, &format!("<{g}>{d}</{g}>")); } }
    while let Some(i) = o.find("](") { let (Some(a), Some(f)) = (o[..i].rfind('['), o[i..].find(')')) else { break }; let n = format!("<a href=\"{}\">{}</a>", &o[i + 2..i + f], &o[a + 1..i]); o.replace_range(a..=i + f, &n); }
    o
}
/// Markdown básico -> HTML: títulos, listas, tarefas, citação, código, tabela, ênfase e link.
pub fn md_html(m: &str) -> String {
    let mut o = String::new(); let mut lista = ""; let mut cod = false; let mut tb = false;
    for l in m.lines() {
        let t = l.trim();
        if t.starts_with("```") { o += if cod { "</pre>" } else { "<pre>" }; cod = !cod; continue } if cod { o += &esc(l); o.push('\n'); continue }
        let (nova, corpo) = if t.starts_with("- [") { ("", "") } else if let Some(x) = t.strip_prefix("- ").or(t.strip_prefix("* ")) { ("ul", x) } else if let Some((_, x)) = t.split_once(". ").filter(|x| !x.0.is_empty() && x.0.bytes().all(|b| b.is_ascii_digit())) { ("ol", x) } else { ("", "") };
        if nova != lista { if !lista.is_empty() { o += &format!("</{lista}>") } if !nova.is_empty() { o += &format!("<{nova}>") } lista = nova }
        let linha_tb = t.starts_with('|') && t.ends_with('|') && t.len() > 1; if linha_tb != tb { o += if tb { "</tbody></table>" } else { "<table><tbody>" }; tb = linha_tb }
        if linha_tb { if !t.bytes().all(|b| b"|-: ".contains(&b)) { o += &format!("<tr>{}</tr>", t[1..t.len() - 1].split('|').map(|c| format!("<td>{}</td>", md_linha(c.trim()))).collect::<String>()) } continue }
        if !nova.is_empty() { o += &format!("<li>{}</li>", md_linha(corpo)); continue }
        o += &if t.is_empty() { continue } else if let Some(x) = t.strip_prefix("- [ ] ") { format!("<p data-marca=\"tarefa\">{}</p>", md_linha(x)) } else if let Some(x) = t.strip_prefix("- [x] ") { format!("<p data-marca=\"tarefa\" data-feita=\"1\">{}</p>", md_linha(x)) }
            else if t == "---" { "<hr>".into() } else if let Some(x) = t.strip_prefix("> ") { format!("<blockquote>{}</blockquote>", md_linha(x)) } else { let n = t.bytes().take_while(|b| *b == b'#').count(); if (1..=6).contains(&n) && t[n..].starts_with(' ') { format!("<h{0}>{1}</h{0}>", n.min(4), md_linha(&t[n + 1..])) } else { format!("<p>{}</p>", md_linha(t)) } };
    }
    if !lista.is_empty() { o += &format!("</{lista}>") } if tb { o += "</tbody></table>" } if cod { o += "</pre>" } o
}
/// (id, nome, categoria, linhas do papel, cor do papel, conteúdo)
const MODELOS: &[(&str, &str, &str, &str, &str, &str)] = &[
    ("reuniao", "Reunião", "Trabalho", "liso", "", "<h2>Reunião de {data}</h2><p><b>Participantes:</b> </p><h3>Pauta</h3><ul><li></li></ul><h3>Decisões</h3><p data-marca=\"importante\"> </p><h3>Próximos passos</h3><p data-marca=\"tarefa\"> </p>"),
    ("ata", "Ata formal", "Trabalho", "liso", "", "<h2>Ata de reunião</h2><table><tbody><tr><td><b>Data</b></td><td>{data}</td></tr><tr><td><b>Local</b></td><td><br></td></tr><tr><td><b>Condução</b></td><td><br></td></tr><tr><td><b>Presentes</b></td><td><br></td></tr></tbody></table><h3>Assuntos tratados</h3><ol><li></li></ol><h3>Encaminhamentos</h3><table><tbody><tr><td><b>O quê</b></td><td><b>Quem</b></td><td><b>Até quando</b></td></tr><tr><td><br></td><td><br></td><td><br></td></tr></tbody></table>"),
    ("projeto", "Projeto", "Trabalho", "liso", "", "<h2>Objetivo</h2><p><br></p><h3>Etapas</h3><table><tbody><tr><td><b>Etapa</b></td><td><b>Responsável</b></td><td><b>Prazo</b></td></tr><tr><td><br></td><td><br></td><td><br></td></tr></tbody></table><h3>Riscos</h3><p data-marca=\"critico\"> </p>"),
    ("cliente", "Conversa com cliente", "Trabalho", "liso", "", "<h2>Cliente</h2><p data-marca=\"contato\"> </p><p data-marca=\"telefone\"> </p><p data-marca=\"email\"> </p><h3>O que foi pedido</h3><ul><li></li></ul><h3>O que ficou combinado</h3><p data-marca=\"tarefa\"> </p>"),
    ("estudo", "Aula", "Escola", "pautado", "", "<h2>Tema</h2><p data-marca=\"definicao\">Conceito central</p><p data-marca=\"pergunta\">Dúvida</p><h3>Resumo</h3><p><br></p>"),
    ("cornell", "Aula em duas colunas", "Escola", "liso", "", "<h2>Aula de {data}</h2><table><tbody><tr><td style=\"width:170px\"><b>Perguntas e palavras-chave</b></td><td style=\"width:420px\"><b>Anotações</b></td></tr><tr><td><br><br><br><br><br><br><br></td><td><br></td></tr></tbody></table><h3>Resumo em três linhas</h3><p><br></p>"),
    ("matematica", "Matemática", "Escola", "quadriculado", "", "<h2>Exercícios</h2><p><b>Dados:</b> </p><p><b>Conta:</b> </p><p><b>Resposta:</b> </p>"),
    ("laboratorio", "Relatório de laboratório", "Escola", "quadri_fino", "", "<h2>Experimento</h2><h3>Pergunta</h3><p><br></p><h3>Material</h3><ul><li></li></ul><h3>Como foi feito</h3><ol><li></li></ol><h3>O que aconteceu</h3><p><br></p><h3>Conclusão</h3><p><br></p>"),
    ("diario", "Diário", "Planejar", "liso", "", "<h2>{data}</h2><h3>Três coisas boas</h3><ol><li></li><li></li><li></li></ol><h3>O que aprendi</h3><p><br></p>"),
    ("lista", "Lista de afazeres", "Planejar", "liso", "", "<p data-marca=\"tarefa\">Primeiro item</p><p data-marca=\"tarefa\">Segundo item</p>"),
    ("prioridades", "Afazeres por prioridade", "Planejar", "liso", "", "<h3>Prioridade 1</h3><p data-marca=\"prioridade1\"> </p><h3>Prioridade 2</h3><p data-marca=\"prioridade2\"> </p><h3>Quando der</h3><p data-marca=\"tarefa\"> </p>"),
    ("semana", "Semana", "Planejar", "liso", "", "<h2>Semana de {data}</h2><table><tbody><tr><td><b>Segunda</b></td><td style=\"width:440px\"><br></td></tr><tr><td><b>Terça</b></td><td><br></td></tr><tr><td><b>Quarta</b></td><td><br></td></tr><tr><td><b>Quinta</b></td><td><br></td></tr><tr><td><b>Sexta</b></td><td><br></td></tr><tr><td><b>Sábado</b></td><td><br></td></tr><tr><td><b>Domingo</b></td><td><br></td></tr></tbody></table>"),
    ("compras", "Compras", "Planejar", "pautado", "", "<h3>Mercado</h3><p data-marca=\"tarefa\"> </p><h3>Farmácia</h3><p data-marca=\"tarefa\"> </p><h3>Outros</h3><p data-marca=\"tarefa\"> </p>"),
    ("caderno", "Folha pautada", "Decorativos", "pautado", "#b8860b", ""),
    ("ceu", "Céu", "Decorativos", "liso", "#2f6fd0", "<h1 style=\"color:#2f6fd0\">☁️ ☀️ ☁️</h1>"),
    ("jardim", "Jardim", "Decorativos", "pontos", "#4b8b3b", "<h1 style=\"color:#4b8b3b\">🌿 🌼 🌿 🌸 🌿</h1>"),
    ("festa", "Festa", "Decorativos", "liso", "#b03a9b", "<h1 style=\"color:#b03a9b\">🎈 🎉 🎈 🎊 🎈</h1>"),
    ("noite", "Noite estrelada", "Decorativos", "pontos", "#7552c4", "<h1 style=\"color:#7552c4\">🌙 ⭐ ✨ ⭐ ✨</h1>"),
    ("mar", "Mar", "Decorativos", "pautado_largo", "#0e8a7d", "<h1 style=\"color:#0e8a7d\">🌊 🐚 🐠 🌊</h1>"),
];
