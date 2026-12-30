# Liga as tarefas (exclusão em massa, retenção, busca agendada de repetidos). Uso: --faz, DEPOIS de v1
import sys
R='C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/'; R=next((a[7:] for a in sys.argv if a.startswith('--raiz=')),R); novo={}
def ed(p,*sub):
    s=novo.get(p) or open(R+p,encoding='utf8').read()
    for a,b in sub:
        assert s.count(a)==1,(p,s.count(a),a[:110]); s=s.replace(a,b)
    novo[p]=s
T='{"type":"string"}'; M='src/dados/mod.rs'; D='ui/dados/dados.js'
CRIT='"tabela":'+T+',"exibicao":'+T+',"filtro":{"type":"object"},"inativos":{}'
ed('src/dados/banco.rs',('c.execute_batch(super::trabalhos::TABELAS)?;','c.execute_batch(super::trabalhos::TABELAS)?; c.execute_batch(super::tarefas::TABELAS)?;'))
ed('src/dados/trabalhos.rs',("if mudou { b.avisa() } Ok(b.c.query_row(\"SELECT MIN(acorda) FROM _sessoes WHERE estado = 'aguardando' AND acorda IS NOT NULL AND COALESCE(motivo, '') <> 'pausado'\", [], |r| r.get(0)).optional()?.flatten())",
 "if mudou { b.avisa() } let p: Option<String> = b.c.query_row(\"SELECT MIN(acorda) FROM _sessoes WHERE estado = 'aguardando' AND acorda IS NOT NULL AND COALESCE(motivo, '') <> 'pausado'\", [], |r| r.get(0)).optional()?.flatten(); drop(b); Ok([p, super::tarefas::anda(dir)?].into_iter().flatten().min())"))
ed(M,('pub mod atividades;\n','pub mod atividades;\npub mod tarefas;\n#[cfg(test)]\nmod provas_k;\n'),('        ("nota_salvar", ','''        ("tarefas", "Tarefas de dados (exclusão em massa, retenção, busca de repetidos) e as execuções delas", {"id":'''+T+''',"tipo":'''+T+'''}, [], false, tarefas::listar),
        ("tarefa_salvar", "Cria ou altera (com id) uma tarefa. tipo: exclusao, retencao ou duplicados; precisa de exibicao ou filtro. freq: uma, dia, semana, mes, ano ou dias (com dias). Sem início, começa agora. permanente exclui sem guardar para restaurar", {"id":'''+T+''',"tipo":'''+T+''',"nome":'''+T+','+CRIT+''',"inicio":'''+T+''',"freq":'''+T+''',"dias":{"type":"integer"},"permanente":{"type":"boolean"},"ativa":{"type":"boolean"}}, [], true, tarefas::salvar),
        ("tarefa_excluir", "Exclui uma tarefa e o histórico dela", {"id":'''+T+'''}, ["id"], true, tarefas::excluir),
        ("tarefa_previa", "Quantos registros a tarefa pegaria agora", {'''+CRIT+'''}, ["tabela"], false, tarefas::previa),
        ("tarefa_controlar", "pausar, retomar ou cancelar uma execução; adiar (para) ou rodar já uma tarefa", {"faz":{"type":"string","enum":["pausar","retomar","cancelar","adiar","rodar"]},"execucao":{"type":"integer"},"tarefa":'''+T+''',"para":'''+T+'''}, ["faz"], true, tarefas::controlar),
        ("tarefa_restaurar", "Desfaz uma exclusão em massa, voltando os registros", {"execucao":{"type":"integer"}}, ["execucao"], true, tarefas::restaurar),
        ("retencao_ligar", "Liga ou desliga a retenção de longo prazo de uma tabela; ligar leva as filhas junto", {"tabela":'''+T+''',"ligar":{"type":"boolean"}}, ["tabela"], true, tarefas::retencao),
        ("retidos", "Consulta, só para leitura, os registros retidos de uma tabela", {"tabela":'''+T+''',"busca":'''+T+''',"filtro":{"type":"object"},"de":{"type":"integer"},"n":{"type":"integer"}}, ["tabela"], false, tarefas::retidos),
        ("nota_salvar", '''),
 ('"rapida": d["rapida"], "atividade"','"rapida": d["rapida"], "retencao": d["retencao"], "atividade"'),
 ('atividades::sem_tabela(b, &t)?;','atividades::sem_tabela(b, &t)?; b.c.execute("DELETE FROM _retidos WHERE tabela = ?", [&t])?; b.c.execute("DELETE FROM _tarefas WHERE json_extract(def, \'$.tabela\') = ?", [&t])?;'))
ed('ui/comum/pw.js',("data: 'date', senha","data: 'date', datahora: 'datetime-local', senha"))
ed(D,("import { calendarioUI } from './calendario.js';","import { calendarioUI } from './calendario.js';\nimport { tarefasUI } from './tarefas.js';"),
 ("trab = trabalhosUI({ S, tab, carregar, desenhar: () => desenhar(), sairOk, irReg });","trab = trabalhosUI({ S, tab, carregar, desenhar: () => desenhar(), sairOk, irReg }), tare = tarefasUI({ S, T, tab, carregar, desenhar: () => desenhar(), sairOk, irReg, colF: d => colsDeTab(d.nome)(), temT }); V.retidos = tare.retidos;"),
 ("S.tb ? trab.vista() : S.sl","S.tb ? trab.vista() : S.tf ? tare.vista() : S.sl"),
 ("S.sl = null; S.tb = null; S.vd = null; S.t = null; S.d = null; S.reg = null; S.ed = null; await carregar(); } });","S.sl = null; S.tb = null; S.tf = null; S.vd = null; S.t = null; S.d = null; S.reg = null; S.ed = null; await carregar(); } });"),
 ("'solucoes', 'trabalhos', 'pesquisar'","'solucoes', 'trabalhos', 'tarefas', 'pesquisar'"),
 ("items: ['dup_buscar', 'dup_regras'] }","items: ['dup_buscar', 'dup_regras', 'tf_duplicados'] }, { label: 'Em massa', items: ['tf_exclusao', 'reter', 'tf_retencao', 'retidos'] }"))
ed(D,("S.ed = null; S.pq ??= PQ0();","S.ed = null; S.pn = null; S.sl = null; S.tb = null; S.tf = null; S.pq ??= PQ0();"))
ed('ui/dados/trabalhos.js',("vd: null, sl: null, t: null","vd: null, sl: null, tf: null, t: null")); ed('ui/dados/solucoes.js',("pn: null, tb: null, pq: null","pn: null, tb: null, tf: null, pq: null")); ed('ui/dados/paineis.js',("sl: null, tb: null, vd: null","sl: null, tb: null, tf: null, vd: null")); ed('ui/dados/desenho.js',("sl: null, tb: null, reg: null","sl: null, tb: null, tf: null, reg: null"))
p='ui/dados/dados.css'; s=novo.get(p) or open(R+p,encoding='utf8').read(); novo[p]=s.rstrip('\n')+'\n.tarefas{display:grid;gap:12px;align-content:start}.tarefas h3{margin:8px 0 0}.tarefas tr[aria-selected=true]{background:var(--sel)}.tarefas td{cursor:default}.selo-t[data-exec=falha]{color:var(--err)}\n'
if '--faz' in sys.argv:
    for p,s in novo.items(): open(R+p,'w',encoding='utf8',newline='').write(s)
print('ok',list(novo))
