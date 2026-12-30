import json,os
R='C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/src/fluxos/'
novo={}
def ed(p,*sub):
    q=R+p; s=novo.get(q) or open(q,encoding='utf8').read()
    for a,b in sub:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    novo[q]=s
# elementos
E='desk/edita.rs'
s=open(R+E,encoding='utf8').read()
i=s.index("pub fn elemento(c: &Ctx, a: &Value) -> Result<Value> {\n"); j=s.index("\n/// Sem `janela`, as janelas abertas"); b=s[i:j]
assert b.rstrip().endswith("Ok(o) })\n}")
c=b.replace("pub fn elemento(c: &Ctx, a: &Value) -> Result<Value> {\n    muda(c, a, |d| { let n","pub fn elemento(c: &Ctx, a: &Value) -> Result<Value> { muda(c, a, |d| poe_elemento(d, a)) }\n/// O mesmo, num documento já aberto: serve também às coleções.\npub fn poe_elemento(d: &mut Value, a: &Value) -> Result<Value> {\n    let n",1)
k=c.index("        if let Some(v) = velho.filter(|v| *v != n) { for s in arr"); lin=c[k:]
c=c[:k]+"        if let Some(v) = velho.filter(|v| *v != n) { troca_elemento(d, &v, &n) } Ok(o)\n}\n/// Troca o nome de um elemento nas ações que o usam.\npub fn troca_elemento(d: &mut Value, velho: &str, novo: &str) { "+lin[lin.index("for s in arr"):lin.rindex(" } Ok(o) })")].replace("igual(y, &v)","igual(y, velho)").replace("json!(n)","json!(novo)")+" }"
x='if a["foto"].is_object() { x["foto"] = a["foto"].clone() }'
assert c.count(x)==1
c=c.replace(x,x+' if let Some(t) = a["imagem"].as_str() { x["imagem"] = json!(t.trim()) } if let Some(t) = a["algoritmo"].as_str() { if !["", "basico", "avancado"].contains(&t) { bail!("o algoritmo é basico ou avancado") } x["algoritmo"] = json!(t) } if let Some(t) = a["tolerancia"].as_f64() { if !(0.0..=100.0).contains(&t) { bail!("a tolerância vai de 0 a 100") } x["tolerancia"] = json!(t) }')
s=s[:i]+c+s[j:]; novo[R+E]=s
ed(E,('"captura" | "sessao" |','"tempo_ui" => if v.as_f64().is_some_and(|x| !(1.0..=600.0).contains(&x)) { bail!("a espera por elementos vai de 1 a 600 segundos") }, "captura" | "video" | "sessao" |'),
 ('pub fn novo(','pub fn novo(' ))
A='desk/alvos.rs'
ed(A,("\nfn elemento<'a>","\npub fn elemento<'a>"),
 ("pub fn sem_uso(d: &Value) -> Vec<String> { let mut us = vec![]; for s in","pub fn sem_uso(d: &Value) -> Vec<String> { let us = usados(d); lista(&d[\"desk\"], \"elementos\").iter().map(|e| txt(e, \"nome\").to_owned()).filter(|n| !us.contains(&n.to_lowercase())).collect() }\n/// Nomes, em minúsculas, que as ações citam como elemento.\npub fn usados(d: &Value) -> Vec<String> { let mut us = vec![]; for s in"),
 ('.trim().to_lowercase()) } } } lista(&d["desk"], "elementos").iter().map(|e| txt(e, "nome").to_owned()).filter(|n| !us.contains(&n.to_lowercase())).collect() }','.trim().to_lowercase()) } } } us }'),
 ('let modo = txt(a, "reparo");','if let Some(r) = super::imagens::pela_imagem(d, t, p)? { return Ok(r) } let modo = txt(a, "reparo");'))
P='desk/pc.rs'
ed(P,("\nfn mouse_em(","\npub fn mouse_em("),
 ("\nfn acha_imagem(","\npub fn acha_imagem("),
 ('let mut q = area(p); q["imagem"] = json!(arq(d, &json!(i))?);','let mut q = area(p); let tmp = super::imagens::temporaria(d, &i)?; q["imagem"] = match &tmp { Some(t) => json!(t.to_string_lossy()), None => json!(arq(d, &json!(i))?) }; q["algoritmo"] = json!(txt(p, "algoritmo"));'),
 ('let r = pede(d, "imagem", q)?; for c in','let r = pede(d, "imagem", q); if let Some(t) = tmp { let _ = std::fs::remove_file(t); } let r = r?; for c in'),
 ("pub fn pede(d: &mut D<'_>, acao: &str, mut p: Value) -> R<Value> {\n","/// Ajudante de mentira dos testes: guarda os pedidos e responde pela função, sem tocar na tela.\n#[cfg(test)] pub type Falso = Box<dyn FnMut(&str, &Value) -> Option<R<Value>> + Send>;\n#[cfg(test)] pub static FALSO: Mutex<Option<Falso>> = Mutex::new(None);\npub fn pede(d: &mut D<'_>, acao: &str, mut p: Value) -> R<Value> {\n    #[cfg(test)] if let Some(g) = FALSO.lock().unwrap_or_else(|e| e.into_inner()).as_mut() { if let Some(r) = g(acao, &p) { return r } }\n    if p[\"prazo\"].is_null() && d.def[\"desk\"][\"ajustes\"][\"tempo_ui\"].is_number() { p[\"prazo\"] = d.def[\"desk\"][\"ajustes\"][\"tempo_ui\"].clone() }\n"),
 ('        "se_imagem" => !acha_imagem(d, p)?','        "gatilho_el" => { let l = num(&p["limite"]).unwrap_or(0.0); let z = Instant::now() + Duration::from_secs_f64(l.clamp(0.0, 1e8)); loop { let r = pede(d, "el_evento", json!({"elemento": texto(&p["elemento"]), "evento": txt(p, "evento"), "botao": txt(p, "botao"), "tecla": texto(&p["tecla"]), "mods": texto(&p["mods"]), "ms": 800}))?; if r == true { break true } if l > 0.0 && Instant::now() >= z { break false } d.e.para()? } }\n        "se_imagem" => !acha_imagem(d, p)?'))
s=novo[R+P]; s+='''
/// Ajudante só para fotografar a tela em JPEG pequeno, um quadro por pedido: serve à foto e ao vídeo da falha.
pub struct Quadros(Ajuda);
impl Quadros {
    fn le(&mut self, s: u64) -> Option<Value> { let z = Instant::now() + Duration::from_secs(s); loop { let l = self.0.sai.recv_timeout(z.saturating_duration_since(Instant::now())).ok()?; if l.starts_with('{') { return serde_json::from_str(&l).ok() } } }
    pub fn abre(dir: &Path) -> R<Quadros> { let mut q = Quadros(abre(dir)?); if q.le(60).is_none() { return f("falhou", "o ajudante do Windows não abriu") } Ok(q) }
    pub fn um(&mut self) -> Option<Vec<u8>> { use base64::Engine; self.0.ent.write_all(b"{\\"acao\\":\\"quadro\\"}\\n").ok()?; self.0.ent.flush().ok()?; let r = self.le(20)?; base64::engine::general_purpose::STANDARD.decode(r["v"].as_str()?).ok() }
}
'''
novo[R+P]=s
C='desk/pc.cs'
ed(C,("  public static DEVMODE Modo(",'''  static double[] Cinza(int[] p, int W, int H, int k, out int w, out int h) { w = W / k; h = H / k; var o = new double[w * h]; for (int y = 0; y < h; y++) for (int x = 0; x < w; x++) { double s = 0; for (int j = 0; j < k; j++) for (int i = 0; i < k; i++) { int c = p[(y * k + j) * W + x * k + i]; s += 0.299 * (c >> 16 & 255) + 0.587 * (c >> 8 & 255) + 0.114 * (c & 255); } o[y * w + x] = s / (k * k); } return o; }
  /// Correlação de 0 a 1 entre a imagem e um pedaço da tela; mudança de brilho e contraste não atrapalha.
  static double Corr(double[] a, int W, double[] b, int w, int h, int x, int y, int passo) { double sa = 0, sb = 0, aa = 0, bb = 0, ab = 0; int n = 0; for (int i = 0; i < b.Length; i += passo) { double p = a[(y + i / w) * W + x + i % w], q = b[i]; sa += p; sb += q; aa += p * p; bb += q * q; ab += p * q; n++; } double va = aa - sa * sa / n, vb = bb - sb * sb / n; if (va < 1e-6 || vb < 1e-6) return 0; return (ab - sa * sb / n) / Math.Sqrt(va * vb); }
  /// Básico compara ponto a ponto; avançado usa correlação, primeiro reduzido e depois no tamanho real.
  public static List<int[]> Acha(Bitmap tela, Bitmap img, int tol, string alg) {
    if (alg != "avancado") return Procura(tela, img, tol); int W = tela.Width, H = tela.Height, w = img.Width, h = img.Height; if (w > W || h > H) return new List<int[]>(); var pa = Pix(tela); var pb = Pix(img); int cw, ch, gw, gh; var g1 = Cinza(pb, w, h, 1, out gw, out gh); double m = g1.Average(); if (g1.Average(v => (v - m) * (v - m)) < 4) return Procura(tela, img, tol);
    double quer = 1 - Math.Max(0, Math.Min(100, tol)) / 100.0; int k = Math.Max(1, Math.Min(w, h) / 16); int tw, th; var bp = Cinza(pb, w, h, k, out tw, out th); var ap = Cinza(pa, W, H, k, out cw, out ch); int ps = Math.Max(1, bp.Length / 120); if (ps > 1 && ps % tw == 0) ps++; var cand = new List<double[]>();
    for (int y = 0; y <= ch - th; y++) for (int x = 0; x <= cw - tw; x++) { double c = Corr(ap, cw, bp, tw, th, x, y, ps); if (c > quer - 0.25) cand.Add(new[] { c, x * k, y * k }); }
    var a1 = k == 1 ? ap : Cinza(pa, W, H, 1, out cw, out ch); int pf = Math.Max(1, g1.Length / 2000); if (pf > 1 && pf % w == 0) pf++; var bons = new List<double[]>();
    foreach (var q in cand.OrderByDescending(q => q[0]).Take(400)) { double mc = -1; int mx = 0, my = 0; for (int y = Math.Max(0, (int)q[2] - k); y <= Math.Min(H - h, (int)q[2] + k); y++) for (int x = Math.Max(0, (int)q[1] - k); x <= Math.Min(W - w, (int)q[1] + k); x++) { double c = Corr(a1, W, g1, w, h, x, y, pf); if (c > mc) { mc = c; mx = x; my = y; } } if (mc >= quer) bons.Add(new[] { mc, mx, my }); }
    var o = new List<int[]>(); foreach (var q in bons.OrderByDescending(q => q[0])) if (!o.Any(z => Math.Abs(z[0] - q[1]) < w / 2 + 1 && Math.Abs(z[1] - q[2]) < h / 2 + 1)) o.Add(new[] { (int)q[1], (int)q[2], w, h }); return o.OrderBy(z => z[1]).ThenBy(z => z[0]).ToList(); }
  /// Olha por alguns instantes se a pessoa clicou no elemento ou apertou a tecla com ele em foco.
  public static bool Evento(string sel, string ev, string botao, string tecla, string mods, int ms) {
    AutomationElement e = null; try { e = Elem(sel); } catch (ElementNotAvailableException) { } var z = DateTime.Now.AddMilliseconds(ms); if (e == null) { Thread.Sleep(ms); return false; } bool clique = ev != "tecla"; int vk = clique ? (botao == "direito" ? 2 : botao == "meio" ? 4 : 1) : Tecla(tecla); var quer = mods.Split(new[] { '+', ',', ' ' }, StringSplitOptions.RemoveEmptyEntries).Select(x => (int)Tecla(x)).ToArray(); bool antes = (GetAsyncKeyState(vk) & 0x8000) != 0;
    while (DateTime.Now < z) { bool d = (GetAsyncKeyState(vk) & 0x8000) != 0; if (d && !antes && quer.All(m => (GetAsyncKeyState(m) & 0x8000) != 0)) { try { if (clique) { PT p; GetCursorPos(out p); if (e.Current.BoundingRectangle.Contains(p.X, p.Y)) return true; } else for (var f = AutomationElement.FocusedElement; f != null; f = TreeWalker.RawViewWalker.GetParent(f)) if (Automation.Compare(f, e)) return true; } catch (ElementNotAvailableException) { return false; } } antes = d; Thread.Sleep(10); } return false; }
  /// Quadro pequeno em JPEG, em Base64.
  public static string Quadro(int x, int y, int w, int h) { using (var b = Foto(x, y, w, h)) { double k = Math.Min(1, 1280.0 / w); using (var p = new Bitmap(Math.Max(2, (int)(w * k) / 2 * 2), Math.Max(2, (int)(h * k) / 2 * 2))) { using (var g = Graphics.FromImage(p)) g.DrawImage(b, 0, 0, p.Width, p.Height); var c = ImageCodecInfo.GetImageEncoders().First(i => i.MimeType == "image/jpeg"); var q = new EncoderParameters(1); q.Param[0] = new EncoderParameter(System.Drawing.Imaging.Encoder.Quality, 60L); using (var m = new System.IO.MemoryStream()) { p.Save(m, c, q); return Convert.ToBase64String(m.ToArray()); } } } }
  public static DEVMODE Modo('''))
s=open(R+'desk/pc.ps1',encoding='utf-8-sig').read()
for a,b in [("[W]::Procura($t, $i, [int]$p.tolerancia) | ForEach","[W]::Acha($t, $i, [int]$p.tolerancia, [string]$p.algoritmo) | ForEach"),("@([W]::Procura($t, $i, [int]$p.tolerancia))","@([W]::Acha($t, $i, [int]$p.tolerancia, [string]$p.algoritmo))"),
 ("    'imagem' {","    'quadro' { $s = [Windows.Forms.SystemInformation]::VirtualScreen; [W]::Quadro($s.X, $s.Y, $s.Width, $s.Height) }\n    'el_evento' { [W]::Evento([string]$p.elemento, [string]$p.evento, [string]$p.botao, [string]$p.tecla, [string]$p.mods, [int]$p.ms) }\n    'imagem' {")]:
    assert s.count(a)==1,a; s=s.replace(a,b)
novo[R+'desk/pc.ps1']=s
# ações
s=open(R+'desk/acoes-3.txt',encoding='utf8').read().split('\n'); n=0
for i,l in enumerate(s):
    if l.split('|')[0] in('se_imagem','espera_imagem','mouse_imagem'):
        c=l.split('|'); c[2]+=';algoritmo:Algoritmo de comparação:o:basico:basico=Básico (ponto a ponto),avancado=Avançado (aguenta mudança de brilho)'; s[i]='|'.join(c); n+=1
assert n==3
s=[l for l in s if l]; s+=["# Gatilhos|cursor_click","gatilho_el|Gatilho de evento de elemento|elemento:Elemento da interface*:elem;evento:Evento:o:clique:clique=Clique,tecla=Tecla;botao:Botão:o:esquerdo:esquerdo=Esquerdo,direito=Direito,meio=Meio?evento=clique;tecla:Tecla*:t:Enter?evento=tecla;mods:Com as teclas (Ctrl+Shift):t;modo:Modo:o:uma:uma=Uma vez,sequencial=Sequencial (repete a cada evento);limite:Tempo limite em segundos (0 = sem limite):n:0||elemento|bloco,pc"]
novo[R+'desk/acoes-3.txt']='\n'.join(s)+'\n'
ed('console.rs',('["diario", "jsonl", "png"]','["diario", "jsonl", "png", "avi", "jpg"]'))
# motor de desktop
M='desk/motor.rs'
ed(M,("Fila(fluxos::trabalho::Vez), Nada }","Fila(fluxos::trabalho::Vez), Gat, Nada }"),
 ('            "regiao" => { empilha(self, K::Nada)','            "gatilho_el" => { let p = self.params(a)?; if self.cond(a, &p)? { empilha(self, K::Gat); Ok(Vai::Segue) } else { Ok(Vai::Para(s.fim[i] + 1)) } }\n            "regiao" => { empilha(self, K::Nada)'),
 ("K::Segura(true) => return Ok(Vai::Acabou),",'K::Gat => { let p = self.params(ba)?; if txt(&p, "modo") != "sequencial" || !self.cond(ba, &p)? { return Ok(Vai::Segue) } K::Gat } K::Segura(true) => return Ok(Vai::Acabou),'),
 ("K::Cond | K::Fila(_)) { let fi","K::Cond | K::Fila(_) | K::Gat) { let fi"),
 ("    let r = (|| -> R<()> { let de = &o",'    let aj = d.def["desk"]["ajustes"].clone(); let filme = (aj["video"] == true && !d.e.n.c.headless).then(|| fluxos::extras::Filme::novo(d.e.n.c.dir.clone()));\n    let r = (|| -> R<()> { let de = &o'),
 ("    if let Some(m) = &ruim {",'    { let c = &d.e.n.c; let q = filme.map(|x| x.para()); if ruim.is_some() { if let Some(q) = q { fluxos::extras::guarda_video(c, &d.e.n.fluxo, &d.e.n.id, q) } if aj["captura"] == true && !c.headless { fluxos::extras::guarda_foto(c, &d.e.n.fluxo, &d.e.n.id) } } }\n    if let Some(m) = &ruim {'))
s=open(R+'desk/regras.rs',encoding='utf8').read(); a='"laco" | "laco_cond"'; print('regras',s.count(a)); assert s.count(a)>=1; novo[R+'desk/regras.rs']=s.replace(a,'"laco" | "gatilho_el" | "laco_cond"')
ed('desk/mod.rs',("pub mod fio;","pub mod fio; pub mod imagens;"))
# generativa
c=json.load(open(R+'catalogo.json',encoding='utf8')); k=next(i for i,a in enumerate(c['acoes']) if a['tipo']=='agente'); p=lambda n,r,t,**x: dict({'nome':n,'rotulo':r,'tipo':t},**x)
c['acoes'].insert(k+1,{'tipo':'generativa','nome':'Ação generativa','grupo':'IA local','icone':'sparkle','desc':'A IA local lê o pedido e escolhe, passo a passo, quais das ações liberadas usar','params':[p('pedido','O que a ação deve fazer','longo',obrigatorio=True,dica='Até 2.500 letras'),p('entradas','Dados de entrada','longo'),p('acoes','Ações liberadas','liberadas',obrigatorio=True),p('documentos','Documentos de referência','texto',dica='Até 3 arquivos .docx de 10 MB, separados por vírgula'),p('saidas','Saídas','texto',dica='Nomes separados por vírgula'),p('passos','Máximo de passos','numero',padrao=5)],'saidas':['resumo','saidas','acoes']})
raw=open(R+'catalogo.json',encoding='utf8').read(); ind=1 if raw.startswith('{\n "') else 2 if raw.startswith('{\n  "') else None; novo[R+'catalogo.json']=json.dumps(c,ensure_ascii=False,indent=ind)+('\n' if raw.endswith('\n') else '')
ed('motor.rs',('lim.as_str()) { let _ = std::fs::remove_file(p); } }','lim.as_str()) { for x in ["avi", "jpg"] { let _ = std::fs::remove_file(p.with_extension(x)); } let _ = std::fs::remove_file(p); } }'))
ed('motor.rs',('            "ia_texto" =>','            "generativa" => ok(super::extras::generativa(self, &p)?),\n            "ia_texto" =>'),
 ("    fn faz(&mut self, a: &Value, tipo: &str, k: Option<usize>)",'''    /// Roda uma ação escolhida pela IA local, com os valores como vieram: nada do que ela escreve é lido como expressão.
    pub fn dentro(&mut self, tipo: &str, ps: Value, vez: usize) -> Result<Value> {
        let mut l = vec![&ps]; while let Some(v) = l.pop() { match v { Value::String(s) if s.contains("@{") || s.trim_start().starts_with('@') => bail!("expressões não são aceitas aqui"), Value::Array(x) => l.extend(x), Value::Object(x) => l.extend(x.values()), _ => {} } }
        let g = (self.atual.take(), std::mem::replace(&mut self.chave, format!("{}/g{vez}", self.chave)), std::mem::replace(&mut self.tipo, tipo.into()), std::mem::replace(&mut self.cru, true), self.bruto.take(), self.erro.take());
        let r = self.faz(&json!({"tipo": tipo, "nome": catalogo::acao(tipo).map_or(tipo, |x| txt(x, "nome")), "params": ps}), tipo, None); (self.atual, self.chave, self.tipo, self.cru, self.bruto, self.erro) = g; match r? { (Est::Ok, v) => Ok(v), (e, v) => bail!("terminou como {}: {}", e.id(), texto(&v).chars().take(200).collect::<String>()) }
    }
    fn faz(&mut self, a: &Value, tipo: &str, k: Option<usize>)'''))
ed('gatilhos.rs',("notifica(c, n, \"O fluxo não começou\", &x.to_string())? } } } Ok(o)\n","notifica(c, n, \"O fluxo não começou\", &x.to_string())? } } } super::extras::agendados(c, &mut o)?; Ok(o)\n"))
m=open(R+'mod.rs',encoding='utf8').read()
import re
x=re.search(r'\n((?:pub )?mod [a-z_]+;)',m); assert x; m=m[:x.start()+1]+'pub mod extras; '+m[x.start()+1:]
x='v.push(format!("Gatilho ({}{})"'; assert m.count(x)==1
a='if catalogo::gatilho(txt(&d["gatilho"], "tipo")).is_some_and(|g| g["rede"] == true) { v.push(format!("Gatilho'; assert m.count(a)==1; m=m.replace(a,'for a in &o { v.extend(extras::sensiveis_de(a)) } '+a)
F='{"fluxo":{"type":"string"},'; cm=[
('desk_imagem','Guarda (base64 de um PNG), renomeia, move de pasta ou exclui uma imagem que as ações procuram na tela','{"fluxo":{"type":"string"},"id":{"type":"string"},"nome":{"type":"string"},"pasta":{"type":"string"},"base64":{"type":"string"},"excluir":{"type":"boolean"}}','["fluxo"]','true','desk::imagens::imagem'),
('desk_imagens','Imagens do fluxo e onde cada uma é usada. Com limpar, tira as que ninguém usa','{"fluxo":{"type":"string"},"id":{"type":"string"},"limpar":{"type":"boolean"}}','["fluxo"]','true','desk::imagens::imagens'),
('desk_captura','Foto da tela para recortar uma imagem, depois de uma espera em segundos. Só pela tela do SuperOffice','{"espera":{"type":"number"}}','[]','false','desk::imagens::captura'),
('colecoes','Coleções de elementos e os fluxos que usam cada uma; com id, a coleção inteira','{"id":{"type":"string"}}','[]','false','desk::imagens::colecoes'),
('colecao_salvar','Publica elementos de um fluxo como coleção (fluxo e elementos) ou muda nome, descrição e um elemento dela','{"id":{"type":"string"},"nome":{"type":"string"},"descricao":{"type":"string"},"fluxo":{"type":"string"},"elementos":{"type":"array","items":{"type":"string"}},"elemento":{"type":"object"},"excluir":{"type":"boolean"}}','[]','true','desk::imagens::salvar'),
('colecao_copiar','Copia uma coleção de elementos com outro nome','{"id":{"type":"string"},"nome":{"type":"string"}}','["id","nome"]','true','desk::imagens::copiar'),
('colecao_excluir','Exclui uma coleção. Em uso, só com forcar: os elementos ficam nos fluxos como elementos comuns','{"id":{"type":"string"},"forcar":{"type":"boolean"}}','["id"]','true','desk::imagens::excluir'),
('desk_colecao','Põe uma coleção de elementos no fluxo, atualiza para a versão nova ou tira','{"fluxo":{"type":"string"},"id":{"type":"string"},"tirar":{"type":"boolean"}}','["fluxo","id"]','true','desk::imagens::incluir'),
('colecao_exportar','Arquivo de uma coleção de elementos','{"id":{"type":"string"}}','["id"]','false','desk::imagens::exportar'),
('colecao_importar','Traz uma coleção de elementos de um arquivo','{"base64":{"type":"string"}}','["base64"]','true','desk::imagens::importar'),
('desk_agenda','Agenda de um fluxo de desktop: lê, muda (a_cada, unidade minuto/hora/dia/semana/mes, inicio, fuso, dias, horas, minutos, entradas, ligada) ou tira. Horário perdido não é recuperado','{"fluxo":{"type":"string"},"agenda":{"type":"object"},"tirar":{"type":"boolean"}}','["fluxo"]','true','extras::agenda'),
('desk_video','Vídeo ou foto da tela na hora da falha de uma execução','{"fluxo":{"type":"string"},"id":{"type":"string"},"foto":{"type":"boolean"},"baixar":{"type":"boolean"}}','["fluxo","id"]','false','extras::video'),
('desk_proximas','Até 3 ações sugeridas para o próximo passo de um fluxo de desktop; com ia, também o palpite da IA local','{"fluxo":{"type":"string"},"sub":{"type":"string"},"depois":{"type":"string"},"objetivo":{"type":"string"},"ia":{"type":"boolean"}}','["fluxo"]','false','extras::proximas'),
('generativa_sugere','Sugere ações, entradas e saídas para o pedido de uma ação generativa','{"pedido":{"type":"string"}}','["pedido"]','false','extras::generativa_sugere'),
('generativa_acoes','Ações que uma ação generativa pode usar','{}','[]','false','extras::generativa_acoes'),
('atividade_ia','Responde a uma pergunta sobre as execuções guardadas, com a IA local','{"pergunta":{"type":"string"},"dias":{"type":"number"}}','["pergunta"]','false','extras::atividade_ia'),
('atividade_bi','Cria no app BI um relatório com a atividade dos fluxos','{"nome":{"type":"string"},"dias":{"type":"number"}}','[]','true','extras::atividade_bi')]
y='        ("desk_ajustes",'; assert m.count(y)==1; m=m.replace(y,''.join(f'        ("{n}", "{d}", {p}, {r}, {q}, {f}),\n' for n,d,p,r,q,f in cm)+y).replace("captura na falha, regras","foto (captura) e vídeo (video) na falha, tempo_ui para achar elementos, regras").replace("etiquetas, atalho, avisos, captura, sessao","etiquetas, atalho, avisos, captura, video, tempo_ui, sessao")
x='fn execucao(c: &Ctx, a: &Value) -> Result<Value> { le_exec(c, s(a, "fluxo")?, s(a, "id")?) }'; assert m.count(x)==1; m=m.replace(x,'fn execucao(c: &Ctx, a: &Value) -> Result<Value> { let (n, i) = (s(a, "fluxo")?, s(a, "id")?); let mut v = le_exec(c, n, i)?; if extras::tem_video(c, n, i) { v["video"] = json!(true) } if extras::tem_foto(c, n, i) { v["foto"] = json!(true) } Ok(v) }')
x='let _ = std::fs::remove_file(p.with_extension("diario")); std::fs::remove_file(p)?;'; assert m.count(x)==1; m=m.replace(x,'for x in ["diario", "avi", "jpg"] { let _ = std::fs::remove_file(p.with_extension(x)); } std::fs::remove_file(p)?;')
novo[R+'mod.rs']=m
# extras
X=R+'extras.rs'; s=open(X,encoding='utf8').read()
for a,b in [("match x.dentro(t, ps.clone())","match x.dentro(t, ps.clone(), feito.len())"),("/// O vídeo da falha:",'pub fn guarda_foto(c: &Ctx, n: &str, id: &str) { if let Some(b) = pc::Quadros::abre(&c.dir).ok().and_then(|mut q| q.um()) { if let Ok(p) = arq_exec(c, n, id) { let _ = save(&p.with_extension("jpg"), &b); } } }\n/// O vídeo da falha:'),
 ('let (n, id) = (s(a, "fluxo")?, s(a, "id")?); let b','let (n, id) = (s(a, "fluxo")?, s(a, "id")?); if a["foto"] == true { let b = std::fs::read(arq_exec(c, n, id)?.with_extension("jpg")).map_err(|_| anyhow!("esta execução não tem foto. Ela é tirada quando o fluxo falha e a opção está ligada nas propriedades"))?; return Ok(json!({"quadros": [format!("data:image/jpeg;base64,{}", B64.encode(b))]})) } let b'),
 ("extension(\"avi\").exists()) }","extension(\"avi\").exists()) }\npub fn tem_foto(c: &Ctx, n: &str, id: &str) -> bool { arq_exec(c, n, id).is_ok_and(|p| p.with_extension(\"jpg\").exists()) }")]:
    assert s.count(a)==1,a; s=s.replace(a,b)
novo[X]=s
ed('catalogo.rs',("\npub fn acao(t: &str)","\npub fn tudo() -> &'static Value { &CAT }\n/// Mexe no computador ou fala com a rede: pede autorização.\npub fn sensivel(x: &Value) -> bool { x[\"sensivel\"] == true || x[\"rede\"] == true }\npub fn acao(t: &str)"))
ed('console.rs',("fn escolhidas(q","pub fn escolhidas(q"))
s=novo[X]; b="use super::{catalogo, desk::{cat, pc}, expr, gatilhos, ler, motor::{arq_exec, Exec}, resumos, sensivel};"; assert s.count(b)==1; novo[X]=s.replace(b,"use super::{catalogo::{self, sensivel}, desk::{cat, pc}, expr, gatilhos, ler, motor::{arq_exec, Exec}, resumos};")
x='mod provas10;'; q=R+'desk/mod.rs'; assert novo[q].count(x)==1; novo[q]=novo[q].replace(x,'mod provas10; #[cfg(test)] mod provas11;')
q=R+'mod.rs'; b='Loja::new(c).excluir(n)?; let _ = std::fs::remove_file(estado_arq(c, n));'; assert novo[q].count(b)==1; novo[q]=novo[q].replace(b,b+' let _ = std::fs::remove_file(extras::arq_agenda(c, n));')
novo[X]=novo[X].replace('\nfn arq_agenda(','\npub fn arq_agenda(')
b='let _ = std::fs::rename(estado_arq(c, n), estado_arq(c, v));'; assert novo[q].count(b)==1; novo[q]=novo[q].replace(b,b+' let _ = std::fs::rename(extras::arq_agenda(c, n), extras::arq_agenda(c, v));')
ed(E,('o["ajustes"] = k["ajustes"].clone() } Ok(o) }','o["ajustes"] = k["ajustes"].clone() } let mut d = json!({"desk": o}); for x in lista(k, "imagens") { super::imagens::poe(&mut d, &json!({"nome": x["nome"], "pasta": x["pasta"], "base64": x["dados"]}))?; } for x in lista(k, "elementos") { let mut x = x.clone(); if let Some(m) = x.as_object_mut() { for t in ["id", "excluir", "colecao", "origem"] { m.remove(t); } } poe_elemento(&mut d, &x)?; } Ok(d["desk"].take()) }'))
if __name__=='__main__':
    import sys
    if '--faz' in sys.argv:
        for q,t in novo.items(): open(q,'w',encoding='utf8',newline='\n').write(t)
        print('gravado',len(novo))
    else: print('ok',len(novo))
