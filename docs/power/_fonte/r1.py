# Restaurar fluxo excluído (item 53). Uso: python -X utf8 r1.py --faz (depois de publicar)
import sys
R='C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/'; novo={}
def ed(p,*sub):
    s=novo.get(p) or open(R+p,encoding='utf8').read()
    for a,b in sub:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    novo[p]=s
ed('src/loja.rs',("    /// Primeiro nome livre: ",'''    /// O que está na lixeira, do mais novo para o mais velho.
    pub fn excluidos(&self) -> Vec<Value> {
        let mut v: Vec<(String, String)> = std::fs::read_dir(self.dir.join(".lixeira")).into_iter().flatten().flatten().filter_map(|e| { let a = e.file_name().to_string_lossy().into_owned(); let n = a.strip_suffix(".json")?.split_once(' ')?.1.to_owned(); Some((a, n)) }).collect();
        v.sort_by(|a, b| b.cmp(a));
        v.into_iter().filter_map(|(a, n)| { let q = chrono::NaiveDateTime::parse_from_str(a.get(..15)?, "%Y%m%d-%H%M%S").ok()?; Some(json!({"id": a.strip_suffix(".json")?, "nome": n, "quando": q.format("%Y-%m-%dT%H:%M:%S").to_string()})) }).collect()
    }
    /// Tira da lixeira. Se o nome já foi usado, volta com o primeiro livre. Devolve o nome que ficou.
    pub fn restaurar(&self, id: &str) -> Result<String> {
        let _t = trava(&self.dir)?;
        let n = id.split_once(' ').map(|x| x.1).ok_or_else(|| anyhow!("item da lixeira inválido"))?;
        let p = self.dir.join(".lixeira").join(format!("{}.json", safe_name(id)?));
        if !p.exists() { bail!("'{n}' não está mais na lixeira") }
        let l = self.livre(n);
        std::fs::rename(p, self.arq(&l)?)?;
        Ok(l)
    }
    /// Primeiro nome livre: '''))
ed('src/fluxos/mod.rs',('("excluir", "Manda o fluxo para a lixeira do app", {"fluxo":{"type":"string"}}, ["fluxo"], true, excluir),','("excluir", "Manda o fluxo para a lixeira do app", {"fluxo":{"type":"string"}}, ["fluxo"], true, excluir),\n        ("lixeira", "Lista os fluxos excluídos que ainda dá para restaurar", {}, [], false, lixeira),\n        ("restaurar", "Traz de volta um fluxo excluído (id vem de lixeira). Ele volta desligado e sem autorização", {"id":{"type":"string"}}, ["id"], true, restaurar),'),
 ("pub fn excluir(c: &Ctx, a: &Value)",'''fn lixeira(c: &Ctx, _: &Value) -> Result<Value> { Ok(json!(Loja::new(c).excluidos())) }
fn restaurar(c: &Ctx, a: &Value) -> Result<Value> { let l = Loja::new(c); if l.listar().len() >= 600 { bail!("o app guarda até 600 fluxos: exclua os que não usa") } let n = l.restaurar(s(a, "id")?)?; solucoes::preferida(c, &n); Ok(json!({"nome": n})) }
pub fn excluir(c: &Ctx, a: &Value)'''))
ed('ui/fluxos/fluxos.js',("'importar', 'pacote_importar'].map","'importar', 'pacote_importar', 'lixeira'].map"),
 ("cmd('importar', 'Importar', 'arrow_import'","""cmd('lixeira', 'Excluídos', 'bin_recycle', async () => { const l = await call('lixeira'); if (!l.length) return toast('Nenhum fluxo excluído', 'info'); const r = await form({ titulo: 'Fluxos excluídos', ok: 'Restaurar', corpo: el('p', {}, 'O fluxo volta desligado. Se ele pedia autorização, autorize outra vez.'), campos: [{ nome: 'id', rotulo: 'Fluxo', tipo: 'opcao', valor: l[0].id, opcoes: l.map(x => ({ value: x.id, label: `${x.nome} · excluído em ${val(x.quando).slice(0, 16)}` })) }], conferir: v => call('restaurar', v) }); if (r) { toast(`“${r.nome}” voltou`, 'success'); await carregar(); } }, { enabled: () => !E.nome });
cmd('importar', 'Importar', 'arrow_import'"""))
if '--faz' in sys.argv:
    for p,s in novo.items(): open(R+p,'w',encoding='utf8',newline='').write(s)
print('ok',list(novo))
