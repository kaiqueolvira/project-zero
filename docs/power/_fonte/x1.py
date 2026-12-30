# Liga as funções e plug-ins. Uso: --faz, DEPOIS de w1
import sys
R='C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/'; R=next((a[7:] for a in sys.argv if a.startswith('--raiz=')),R); novo={}
def ed(p,*sub):
    s=novo.get(p) or open(R+p,encoding='utf8').read()
    for a,b in sub:
        assert s.count(a)==1,(p,s.count(a),a[:110]); s=s.replace(a,b)
    novo[p]=s
T='{"type":"string"}'; M='src/dados/mod.rs'; D='ui/dados/dados.js'
ed('src/dados/banco.rs',('c.execute_batch(super::tarefas::TABELAS)?;','c.execute_batch(super::tarefas::TABELAS)?; c.execute_batch(super::funcoes::TABELAS)?;'),
 ('        super::trabalhos::antes(self, d, velho.as_ref(), &mut novo, &mut mexeu, ativo)?;','        super::trabalhos::antes(self, d, velho.as_ref(), &mut novo, &mut mexeu, ativo)?; super::funcoes::antes(self, d, velho.as_ref(), &mut novo, &mut mexeu)?;'),
 ('&Value::Object(dif), origem)?; self.ler(d, &rid)','&Value::Object(dif), origem)?; super::funcoes::depois(self, d, &rid, velho.as_ref())?; self.ler(d, &rid)'),
 ('super::trabalhos::ao_excluir(self, d, &r)?;','super::trabalhos::ao_excluir(self, d, &r)?; super::funcoes::ao_excluir(self, d, &r, "antes")?;'),
 ('self.registra(d, id, "excluir", &Value::Object(m), origem)','self.registra(d, id, "excluir", &Value::Object(m.clone()), origem)?; super::funcoes::ao_excluir(self, d, &m, "depois")'))
ed(M,('pub mod tarefas;\n','pub mod tarefas;\npub mod funcoes;\n#[cfg(test)]\nmod provas_f;\n'),('        ("tarefas", ','''        ("funcoes", "Funções e plug-ins em fórmulas, os tipos aceitos e as últimas execuções", {}, [], false, funcoes::listar),
        ("funcao_salvar", "Cria ou altera (com id) uma função ou plug-in. tipo: funcao (entradas, saidas, fórmula), automatico (tabela, quando {criar, alterar, excluir}, momento antes|depois, condicao) ou instantaneo (tabela opcional). Na fórmula valem NewRecord, OldRecord, ThisRecord, Set, Patch, Collect, Remove, RemoveIf e Error", {"id":'''+T+''',"tipo":'''+T+''',"nome":'''+T+''',"unico":'''+T+''',"descricao":'''+T+''',"formula":'''+T+''',"entradas":{"type":"array"},"saidas":{"type":"array"},"tabelas":{"type":"array"},"tabela":'''+T+''',"quando":{"type":"object"},"momento":'''+T+''',"condicao":'''+T+''',"ativa":{"type":"boolean"}}, [], true, funcoes::salvar),
        ("funcao_excluir", "Exclui uma função que nenhuma outra usa", {"id":'''+T+'''}, ["id"], true, funcoes::excluir),
        ("funcao_executar", "Executa uma função ou plug-in com as entradas dadas. teste:true roda e desfaz tudo no fim", {"funcao":'''+T+''',"entradas":{"type":"object"},"registro":'''+T+''',"teste":{"type":"boolean"}}, ["funcao"], true, funcoes::executar),
        ("tarefas", '''))
ed(D,("import { tarefasUI } from './tarefas.js';","import { tarefasUI } from './tarefas.js';\nimport { funcoesUI } from './funcoes.js';"),
 ("V.retidos = tare.retidos;","V.retidos = tare.retidos; const fun = funcoesUI({ S, tab, carregar, desenhar: () => desenhar(), sairOk, sugerir: (p, a) => [...['NewRecord', 'OldRecord', 'ThisRecord', 'Patch', 'Collect', 'Remove', 'RemoveIf', 'Error', 'Set', 'LookUp', 'Filter', 'Sum', 'CountRows', 'If', 'IsBlank', 'With', 'Text', 'Now'].map(texto => ({ texto, tipo: 'função' })), ...S.ts.flatMap(t => [{ texto: t.plural, tipo: 'tabela', inserir: /^[\\p{L}_][\\p{L}\\d_]*$/u.test(t.plural) ? t.plural : `'${t.plural}'` }, ...(a.includes(t.plural) || a.includes('Record') ? t.colunas.map(c => ({ texto: c.nome, tipo: t.rotulo })) : [])])].filter(x => p && x.texto.toLowerCase().startsWith(p.toLowerCase())) });"),
 ("S.tf ? tare.vista() :","S.tf ? tare.vista() : S.fn ? fun.vista() :"),
 ("S.tf = null; S.pq ??= PQ0();","S.tf = null; S.fn = null; S.pq ??= PQ0();"),("S.tf = null; S.vd = null;","S.tf = null; S.fn = null; S.vd = null;"),("'trabalhos', 'tarefas', 'pesquisar'","'trabalhos', 'funcoes', 'tarefas', 'pesquisar'"))
for f in ['trabalhos','solucoes','paineis','desenho']: ed(f'ui/dados/{f}.js',('tf: null','tf: null, fn: null'))
ed('ui/dados/tarefas.js',('tb: null, t: null','tb: null, fn: null, t: null'))
p='ui/dados/dados.css'; s=novo.get(p) or open(R+p,encoding='utf8').read(); novo[p]=s.rstrip('\n')+'\n.fn-log{margin:0;padding-left:18px}.fn-saida dl{display:grid;grid-template-columns:auto minmax(0,1fr);gap:4px 12px;margin:0}.fn-saida dd{margin:0;overflow-wrap:anywhere}.fn-saida dt{color:var(--fg2)}\n'
if '--faz' in sys.argv:
    for p,s in novo.items(): open(R+p,'w',encoding='utf8',newline='').write(s)
print('ok',list(novo))
