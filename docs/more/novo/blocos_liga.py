import re,io
s=open('crates/more/src/blocos.rs',encoding='utf-8').read()
def t(a,b,n=1):
    global s
    assert s.count(a)>=1,(a[:120]); assert n==0 or s.count(a)==n,(s.count(a),a[:120]); s=s.replace(a,b)
t('use crate::base::*;','use crate::base::{ler as ler0, tx as tx0, *};\nuse crate::blocos_mais as extra;\nuse crate::blocos_tab as grade;')
t('"arquivo", "comp"];','"arquivo", "comp", "indice", "mermaid", "video", "quadro"];')
t('"kanban", "texto"];','"kanban", "texto", "retro", "perguntas"];')
s=re.sub(r'const SITS: .*\n','',s)
t('("icone", T::Txt, "emoji")];\nconst PAGINA','("icone", T::Txt, "emoji"), ("descricao", T::Txt, "descrição"), ("favorito", T::Bool, "favorito"), ("capa", T::Txt, "capa: #rrggbb, g:0 a g:23 ou a:<anexo>")];\nconst PAGINA')
t('("capa", T::Cor, "cor da capa")','("capa", T::Txt, "capa: #rrggbb, g:0 a g:23 ou a:<anexo>")')
t('fn semente() -> Value { json!({"espacos":[{"id":"e1","nome":"Meu espaço","cor":"#7552c4","icone":"📁"}],"paginas":[],"componentes":[],"lixeira":[]}) }','''pub fn semente() -> Value { json!({"espacos":[{"id":"e1","nome":"Meu espaço","cor":"#7552c4","icone":"📁"}],"paginas":[],"componentes":[],"lixeira":[],"modelos":[],"itens":[]}) }
/// Dados de versões anteriores do app passam para a forma de hoje.
fn arruma(v: &mut Value) { for k in ["modelos", "itens"] { if !v[k].is_array() { v[k] = json!([]) } } for k in tab(v, "componentes") { let tp = txt(k, "tipo").to_owned(); if grade::antigo(&tp, &k["dados"]) { if let Ok(d) = grade::conferir(&tp, &k["dados"]) { k["dados"] = d } } } }
pub fn ler(c: &Ctx) -> Result<Value> { let mut v = ler0(c, semente)?; arruma(&mut v); Ok(v) }
pub fn tx<T>(c: &Ctx, k: &str, f: impl FnOnce(&mut Value) -> Result<T>) -> Result<T> { tx0(c, semente, k, |v| { let mut n = v.clone(); arruma(&mut n); let antes = n.clone(); let r = f(&mut n)?; if n != antes { *v = n } Ok(r) }) }''')
t('fn ok() ->','pub fn ok() ->')
s=re.sub(r'fn dados\(tp: &str\) -> Value \{ .*\n',lambda m:'''fn dados(tp: &str) -> Value { match tp { "tarefas" => json!({"itens":[{"id":id(),"feito":false,"texto":"","quem":"","prazo":""}]}), "texto" => json!({"blocos":[novo_bloco("p", "")]}), "perguntas" => json!({"itens":[]}), _ => grade::novo(tp) } }\n''',s,1)
s=s.replace('ler(c, semente)?','ler(c)?').replace('tx(c, semente, ','tx(c, ')
t('"video":t()','"video":t()',0) if '"video":t()' in s else None
t('"comp":{"type":"string","description":"id do componente"}}','"comp":{"type":"string","description":"id do componente"},"url":{"type":"string","description":"bloco video: endereço"},"quadro":{"type":"string","description":"bloco quadro: id no app Quadro"},"ling":{"type":"string","description":"linguagem do código"},"emo":{"type":"string","description":"símbolo do destaque"},"dir":{"type":"string","enum":["","rtl"]}}')
# estado
t('"favorita":p["favorita"],"alterado":p["alterado"]})','"favorita":p["favorita"],"alterado":p["alterado"],"capa":p["capa"],"aberta":p["aberta"],"tambem":p["tambem"]})')
t('"modelos":MODELOS.iter()','"itens":v["itens"],"soltos":extra::soltos(&v),"meus":linhas(&v, "modelos").iter().map(|m| json!({"id":m["id"],"nome":m["nome"],"icone":m["icone"]})).collect::<Vec<_>>(),"modelos":MODELOS.iter()')
t('|c, a| { let v = ler(c)?; let i = s(a, "id")?; let mut p = ver(&v, "paginas", i)?.clone();','|c, a| { let mut v = ler(c)?; let i = s(a, "id")?; let mut p = ver(&v, "paginas", i)?.clone(); for b in linhas(&p, "blocos") { if let Ok(k) = achar(&mut v, "componentes", txt(b, "comp")) { extra::vivo(k) } }')
t('com_id(ESPACO), &[], true, |c, a| gravar_em(','com_id(ESPACO), &[], true, |c, a| { extra::capa(c, a)?; gravar_em(')
t('|_, x| exige(x, "nome"))),','|_, x| exige(x, "nome")) }),')
t('"icone":"📁"}), |_, x|','"icone":"📁","descricao":"","favorito":false,"capa":""}), |_, x|')
t('tirar(v, "espacos", i)?; let (fora','tirar(v, "espacos", i)?; tab(v, "itens").retain(|x| x["espaco"] != i); for p in tab(v, "paginas") { if let Some(l) = p["tambem"].as_array_mut() { l.retain(|x| x != i) } } let (fora')
t('cmd("pagina_criar", "Cria uma página, em branco ou por modelo", json!({"espaco":t(),','cmd("pagina_criar", "Cria uma página, em branco, por modelo pronto (modelo) ou por modelo próprio (meu). espaco vazio = ideia solta, fora dos espaços", json!({"meu":t(),"espaco":t(),')
t('(_, Some(e)) => { ver(v, "espacos", e)?; e.to_owned() }','(_, Some("")) => String::new(), (_, Some(e)) => { ver(v, "espacos", e)?; e.to_owned() }')
t('if let Some(m) = a["modelo"].as_str() {','if let Some(m) = a["meu"].as_str() { let m = ver(v, "modelos", m)?.clone(); if txt(&p, "titulo").is_empty() { p["titulo"] = m["nome"].clone() } for k in ["icone", "capa", "larga"] { p[k] = m[k].clone() } let mut bs = linhas(&m, "blocos").to_vec(); extra::copiar(v, &mut bs, Some(linhas(&m, "componentes"))); p["blocos"] = json!(bs) } else if let Some(m) = a["modelo"].as_str() {')
t('|c, a| tx(c, &format!("t{}", s(a, "id")?), |v| {','|c, a| { extra::capa(c, a)?; tx(c, &format!("t{}", s(a, "id")?), |v| {')
t('aplicar(p, a, PAGINA)?; p["alterado"] = json!(agora()); ok() })),','aplicar(p, a, PAGINA)?; p["alterado"] = json!(agora()); ok() }) }),')
t('ver(v, "espacos", e)?; (Value::Null, json!(e)) };','if !e.is_empty() { ver(v, "espacos", e)?; } (Value::Null, json!(e)) };')
t('achar(v, "paginas", f)?["espaco"] = esp.clone()','let p = achar(v, "paginas", f)?; p["espaco"] = esp.clone(); if let Some(l) = p["tambem"].as_array_mut() { l.retain(|x| *x != esp) }')
t('"Copia a página. Os componentes continuam os mesmos (sincronizados)", json!({"id":t()})','"Copia a página, para outro espaço se informado. Os componentes da cópia são independentes; com ligados=true, continuam os mesmos", json!({"id":t(),"espaco":t(),"ligados":{"type":"boolean"}})')
t('p["versoes"] = json!([]); p["comentarios"] = json!([]); p["alterado"] = json!(agora()); tab(v, "paginas").push','p["versoes"] = json!([]); p["comentarios"] = json!([]); p["tambem"] = json!([]); p["resumos"] = json!([]); p["favorita"] = json!(false); if let Some(e) = a["espaco"].as_str() { if !e.is_empty() { ver(v, "espacos", e)?; } if p["espaco"] != e { p["espaco"] = json!(e); p["pai"] = Value::Null } } if !sim(a, "ligados") { let mut bs = linhas(&p, "blocos").to_vec(); extra::copiar(v, &mut bs, None); p["blocos"] = json!(bs) } p["alterado"] = json!(agora()); tab(v, "paginas").push')
t('if ver(v, "espacos", txt(&p, "espaco")).is_err()','if !txt(&p, "espaco").is_empty() && ver(v, "espacos", txt(&p, "espaco")).is_err()')
# comentários agora em blocos_mais
s=re.sub(r'        cmd\("comentar", .*\n        cmd\("comentario_editar", .*\n','',s)
t('|c, a| { let v = ler(c)?; let q = s(a, "q")?; Ok(','|c, a| { let mut v = ler(c)?; extra::tudo_vivo(&mut v); let q = s(a, "q")?; Ok(')
t('false, |c, a| { let v = ler(c)?; let p = ver(&v, "paginas", s(a, "id")?)?; let ti','false, |c, a| { let mut v = ler(c)?; extra::tudo_vivo(&mut v); let mut q = Map::new(); for b in linhas(ver(&v, "paginas", s(a, "id")?)?, "blocos").iter().filter(|b| b["tipo"] == "quadro") { if let Ok(r) = so_core::outro_app("quadro", "exportar", &json!({"quadro":b["quadro"],"formato":"png"})) { q.insert(txt(b, "quadro").into(), r["base64"].clone()); } } v["_q"] = json!(q); let p = ver(&v, "paginas", s(a, "id")?)?; let ti')
t('    cmds.extend(comuns());','    cmds.extend(extra::comandos()); cmds.extend(comuns());')
t('"comp" => { if em_comp { bail!("um componente não cabe dentro de outro") }','"indice" => {} "video" => { let u = txt(b, "url"); if u.is_empty() { let a = txt(b, "anexo"); anexo(c, a)?; if !tipo(a).starts_with("video/") && !tipo(a).starts_with("audio/") { bail!("o anexo não é vídeo nem áudio") } o["anexo"] = json!(a) } else { extra::link_ok(u)?; o["url"] = json!(u) } o["nome"] = json!(txt(b, "nome").chars().take(200).collect::<String>()) } "quadro" => { let q = txt(b, "quadro"); if q.is_empty() || q.len() > 40 { bail!("informe o quadro") } o["quadro"] = json!(q); o["nome"] = json!(txt(b, "nome").chars().take(200).collect::<String>()) } "comp" => { if em_comp { bail!("um componente não cabe dentro de outro") }')
t('"codigo" => o["html"] = json!(esc(&desesc(&txt(b, "html").replace("<br>", "\\n")))),','"codigo" | "mermaid" => { o["html"] = json!(esc(&desesc(&txt(b, "html").replace("<br>", "\\n")))); let l = txt(b, "ling"); if tp == "codigo" && !l.is_empty() && l.len() < 20 && l.bytes().all(|x| x.is_ascii_alphanumeric()) { o["ling"] = json!(l) } }')
t('if tp == "tarefa" { o["feito"]','if tp == "aviso" && !txt(b, "emo").is_empty() { o["emo"] = json!(txt(b, "emo").chars().take(8).collect::<String>()) } if b["dir"] == "rtl" { o["dir"] = json!("rtl") } if tp == "tarefa" { o["feito"]')
# dados_ok e grade
i=s.index('fn dados_ok('); j=s.index('fn texto_blocos(')
s=s[:i]+'''pub fn dados_ok(c: &Ctx, v: &Value, tp: &str, d: &Value) -> Result<Value> {
    let t = |x: &Value| x.as_str().map(|t| t.chars().take(4000).collect::<String>()).unwrap_or_default(); let its = linhas(d, "itens"); if its.len() > 2000 { bail!("no máximo 2.000 itens") } let ident = |x: &Value| if txt(x, "id").is_empty() || txt(x, "id").len() > 40 { json!(id()) } else { x["id"].clone() }; let prazo = |x: &Value| -> Result<String> { let p = txt(x, "prazo"); if p.is_empty() { Ok(String::new()) } else { Ok(data(p)?.to_string()) } };
    Ok(match tp {
        // Ligada: os itens moram no outro app; aqui fica só a ligação.
        "tarefas" if d["liga"].is_object() => json!({"itens":[],"liga":d["liga"],"quem":d["quem"]}),
        "tarefas" => json!({"itens":its.iter().map(|x| Ok(json!({"id":ident(x),"feito":sim(x, "feito"),"texto":t(&x["texto"]),"quem":t(&x["quem"]),"prazo":prazo(x)?}))).collect::<Result<Vec<_>>>()?}),
        "perguntas" => json!({"itens":its.iter().map(|x| json!({"id":ident(x),"texto":t(&x["texto"]),"quando":if txt(x, "quando").is_empty() { agora() } else { t(&x["quando"]) },"resolvida":sim(x, "resolvida"),"gostei":sim(x, "gostei"),"respostas":linhas(x, "respostas").iter().take(500).map(|r| json!({"id":ident(r),"texto":t(&r["texto"]),"quando":if txt(r, "quando").is_empty() { agora() } else { t(&r["quando"]) },"melhor":sim(r, "melhor")})).collect::<Vec<_>>()})).collect::<Vec<_>>()}),
        "texto" => json!({"blocos":linhas(d, "blocos").iter().map(|b| conferir(c, v, b, true)).collect::<Result<Vec<_>>>()?}),
        _ => grade::conferir(tp, d)?,
    })
}
fn grade(k: &Value) -> (Vec<String>, Vec<Vec<String>>) { if grade::GRADES.contains(&txt(k, "tipo")) { grade::quadrada(&k["dados"], None, false) } else { (vec![], vec![]) } }
fn perguntas(k: &Value) -> Vec<(String, Vec<String>)> { linhas(&k["dados"], "itens").iter().map(|x| (txt(x, "texto").to_owned(), linhas(x, "respostas").iter().map(|r| txt(r, "texto").to_owned()).collect())).collect() }
'''+s[j:]
t('.collect::<Vec<_>>().join("\\n"), _ => { let (c, l) = grade(k); std::iter','.collect::<Vec<_>>().join("\\n"), "perguntas" => perguntas(k).iter().map(|(p, r)| format!("{p}\\n{}", r.join("\\n"))).collect::<Vec<_>>().join("\\n"), _ => { let (c, l) = grade(k); std::iter')
t('"imagem" | "arquivo" => txt(b, "nome").into(), "codigo" =>','"imagem" | "arquivo" | "video" | "quadro" => txt(b, "nome").into(), "indice" => String::new(), "codigo" | "mermaid" =>')
t('"codigo" => format!("```\\n{}\\n```\\n\\n", desesc(txt(b, "html")))','"codigo" => format!("```{}\\n{}\\n```\\n\\n", txt(b, "ling"), desesc(txt(b, "html"))), "mermaid" => format!("```mermaid\\n{}\\n```\\n\\n", desesc(txt(b, "html"))), "indice" => bs.iter().filter_map(|b| Some((["h1", "h2", "h3"].iter().position(|h| b["tipo"] == *h)?, texto(txt(b, "html"))))).map(|(n, t)| format!("{}- {t}\\n", "  ".repeat(n))).collect::<String>() + "\\n", "video" if !txt(b, "url").is_empty() => format!("[{}]({})\\n\\n", if txt(b, "nome").is_empty() { txt(b, "url") } else { txt(b, "nome") }, txt(b, "url"))')
t('"imagem" | "arquivo" => format!("[{}]\\n\\n"','"imagem" | "arquivo" | "video" | "quadro" => format!("[{}]\\n\\n"')
t('.collect::<String>() + "\\n", _ => { let (c, l) = grade(k); let li','.collect::<String>() + "\\n", "perguntas" => perguntas(k).iter().map(|(p, r)| format!("**{p}**\\n\\n{}", r.iter().map(|r| format!("- {r}\\n")).collect::<String>() + "\\n")).collect(), _ => { let (c, l) = grade(k); let li')
t('format!("<{tp}{e}>{h}</{tp}>")','format!("<{tp} id=\\"b-{}\\"{e}>{h}</{tp}>", txt(b, "id"))')
t('let h = txt(b, "html"); let tp = txt(b, "tipo"); if tp == "num" { n += 1 } else { n = 0 } let e = format!(" style','let h = txt(b, "html"); let tp = txt(b, "tipo"); if tp == "num" { n += 1 } else { n = 0 } let e = format!("{} style')
t('margin-left:{}px{}\\"", b["nivel"]','margin-left:{}px{}\\"", if b["dir"] == "rtl" { " dir=\\"rtl\\"" } else { "" }, b["nivel"]')
t('"<div class=aviso>💡 {h}</div>")','"<div class=aviso>{} {h}</div>", esc(if txt(b, "emo").is_empty() { "💡" } else { txt(b, "emo") }))')
t('"divisor" => "<hr>".into()','"mermaid" => format!("<pre class=mermaid>{h}</pre>"), "indice" => format!("<nav class=indice>{}</nav>", bs.iter().filter_map(|b| Some((["h1", "h2", "h3"].iter().position(|h| b["tipo"] == *h)?, b))).map(|(n, b)| format!("<div style=\\"margin-left:{}px\\"><a href=\\"#b-{}\\">{}</a></div>", n * 18, txt(b, "id"), esc(&texto(txt(b, "html"))))).collect::<String>()), "video" => if txt(b, "url").is_empty() { format!("<p>🎬 {}</p>", esc(txt(b, "nome"))) } else { format!("<p>🎬 <a href=\\"{}\\">{}</a></p>", esc(txt(b, "url")), esc(if txt(b, "nome").is_empty() { txt(b, "url") } else { txt(b, "nome") })) }, "quadro" => match v["_q"][txt(b, "quadro")].as_str() { Some(d) => format!("<p><img alt=\\"{}\\" src=\\"data:image/png;base64,{d}\\"></p>", esc(txt(b, "nome"))), None => format!("<p>[{}]</p>", esc(txt(b, "nome"))) }, "divisor" => "<hr>".into()')
a='Ok(k) => format!("<div class=k><b>{}</b>{}</div>", esc(txt(k, "titulo")), match txt(k, "tipo") {'; i=s.index(a); j=s.index(', _ => String::new() }, _ => format!("<p{e}>{h}</p>") } }).collect()\n}',i)
corpo=s[i+len('Ok(k) => '):j]; s=s[:i]+'Ok(k) => comp_html(v, k)'+s[j:]
corpo=corpo.replace(', _ => { let (c, l) = grade(k);',', "perguntas" => perguntas(k).iter().map(|(p, r)| format!("<p><b>{}</b></p>{}", esc(p), r.iter().map(|r| format!("<div class=i>• {}</div>", esc(r))).collect::<String>())).collect(), _ => { let (c, l) = grade(k);')
s=s.replace('/// Markdown em blocos. Tabela vira componente.','pub fn comp_html(v: &Value, k: &Value) -> String { '+corpo+' }\n/// Markdown em blocos. Tabela vira componente.')
t('fn de_md(','pub fn de_md('); t('fn familia(','pub fn familia(')
t('if t.starts_with("```") { let mut c','if t.starts_with("```") { let lg = t[3..].trim().to_lowercase(); let mut c')
t('o.push(novo_bloco("codigo", &esc(&c.join("\\n")))); continue','let mut b = novo_bloco(if lg == "mermaid" { "mermaid" } else { "codigo" }, &esc(&c.join("\\n"))); if !lg.is_empty() && lg != "mermaid" { b["ling"] = json!(lg) } o.push(b); continue')
t('"dados":{"colunas":c,"linhas":r},"alterado"','"dados":grade::conferir("tabela", &json!({"colunas":c,"linhas":r})).unwrap_or_else(|_| grade::novo("tabela")),"alterado"')
t('t.strip_prefix("- [x] ")','t.strip_prefix("- [x] ").or(t.strip_prefix("- [X] "))')
open('docs/more/novo/blocos.rs','w',encoding='utf-8',newline='\n').write(s); print('ok')
