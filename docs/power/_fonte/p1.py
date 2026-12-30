# Liga os processos de negócio no app Dados. Uso: --faz (depois de publicar os Fluxos)
import sys
R=__import__('os').environ.get('RZ','C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/'); novo={}
def ed(p,*sub):
    s=novo.get(p) or open(R+p,encoding='utf8').read()
    for a,b in sub:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    novo[p]=s
RX='("regra_excluir", "Exclui uma regra", {"tabela":{"type":"string"},"id":{"type":"string"}}, ["tabela","id"], true, regra_excluir),'
ed('src/dados/mod.rs',('mod relacoes;\n','mod relacoes;\nmod processos;\n#[cfg(test)]\nmod provas;\n'),(RX,RX+'''
        ("processo_salvar", "Cria ou altera um processo de negócio (rascunho, até ser ativado): {id?, nome, descricao, estado:'rascunho'|'ativo', inicio: id do primeiro nó, globais:{ativar, concluir, abandonar: nome de fluxo}, nos:[{id, tipo:'estagio', nome, categoria, tabela, relacao (só quando a tabela muda: 'filho:coluna' da tabela nova ou 'pai:coluna' da anterior), passos:[{tipo:'coluna', rotulo, coluna, obrigatorio} | {tipo:'acao', rotulo, fluxo}], ao_entrar, ao_sair, prox: id} | {id, tipo:'condicao', juncao:'e'|'ou', condicoes:[{coluna, op, valor}] sobre passos do estágio anterior, sim: id, nao: id}]}", {"tabela":{"type":"string","description":T},"processo":{"type":"object"}}, ["tabela","processo"], true, processos::processo_salvar),
        ("processo_validar", "Confere um processo sem gravar e aponta cada problema", {"tabela":{"type":"string"},"processo":{"type":"object"}}, ["tabela","processo"], false, processos::processo_validar),
        ("processo_ativar", "Ativa ou desativa um processo. Só ativa sem problemas; até 10 ativos por tabela", {"tabela":{"type":"string"},"id":{"type":"string"},"ativo":{"type":"boolean"}}, ["tabela","id"], true, processos::processo_ativar),
        ("processo_excluir", "Exclui um processo desativado", {"tabela":{"type":"string"},"id":{"type":"string"}}, ["tabela","id"], true, processos::processo_excluir),
        ("processos_ordem", "Ordem dos processos: o primeiro ativo vale para os registros novos", {"tabela":{"type":"string"},"ids":{"type":"array","items":{"type":"string"}}}, ["tabela","ids"], true, processos::processos_ordem),
        ("processo_relacoes", "Relações possíveis entre as tabelas de dois estágios seguidos", {"de":{"type":"string"},"para":{"type":"string"}}, ["de","para"], false, processos::processo_relacoes),
        ("processo_do_registro", "Em que estágio do processo um registro está, o que falta preencher e os outros processos que valem para ele", {"tabela":{"type":"string"},"registro":{"type":"string"},"processo":{"type":"string"}}, ["tabela","registro"], false, processos::processo_do_registro),
        ("processo_mover", "Anda no processo de um registro. faz: proximo, anterior, ir (com estagio), concluir, abandonar, reativar, trocar (com processo) ou acao (com passo, a posição). Se a tabela muda e não há registro ligado, devolve 'precisa': repita com vincular (id) ou valores (cria)", {"tabela":{"type":"string"},"registro":{"type":"string"},"processo":{"type":"string"},"faz":{"type":"string"},"estagio":{"type":"string"},"passo":{"type":"integer"},"vincular":{"type":"string"},"valores":{"type":"object"}}, ["tabela","registro","faz"], true, processos::processo_mover),
        ("processo_resumo", "Quantos registros há em cada estágio de um processo", {"tabela":{"type":"string"},"id":{"type":"string"}}, ["tabela","id"], false, processos::processo_resumo),'''),
 ('["exibicoes", "formularios", "regras"] {','["exibicoes", "formularios", "regras", "processos"] {'))
ed('ui/dados/dados.js',("['regras', 'Regras', 'gavel'],","['regras', 'Regras', 'gavel'], ['processos', 'Processos', 'flow'],"),
 ("const pai = ligaPaineis(","const PROC = processosUI({ S, T, tab, carregar, desenhar: () => desenhar(), temT, irV: ir, sairOk, irReg, salvar, rapido }); V.processos = PROC.vista;\nconst pai = ligaPaineis("),
 ("import { criaFiltro, OPS, semValor } from './filtro.js';","import { criaFiltro, OPS, semValor } from './filtro.js';\nimport { processosUI } from './processos.js';"),
 ("title: 'Ajuda desta tabela' }, icon('question_circle')) : null), el('div', { class: 'vista' }, el('div', { class: 'reg'","title: 'Ajuda desta tabela' }, icon('question_circle')) : null), id ? PROC.barra() : null, el('div', { class: 'vista' }, el('div', { class: 'reg'"),
 ("(e.rg ? S.d?.regras : S.d?.formularios)?.find","(e.pn ? S.d?.processos : e.rg ? S.d?.regras : S.d?.formularios)?.find"),
 ("k = e?.rg ? 'rg' : 'f'","k = e?.pn ? 'pn' : e?.rg ? 'rg' : 'f'"))
s=open(R+'ui/dados/dados.css',encoding='utf8').read(); assert '.proc-e' not in s
novo['ui/dados/dados.css']=s.rstrip('\n')+'''
/* processos de negócio */
.meio:has(>.proc-fixo){position:relative;padding-right:320px}
.proc{display:flex;flex-wrap:wrap;align-items:stretch;gap:0 14px;padding:8px 14px;background:var(--card);border-bottom:1px solid var(--line);position:relative}.proc[hidden]{display:none}
.proc-n{display:grid;grid-template-columns:auto auto;align-items:center;gap:0 6px;max-width:260px}.proc-n small{grid-row:2;color:var(--fg2)}.proc-n span{grid-row:1/3;grid-column:2;display:flex}
.proc-n .btn:disabled{display:none}
.proc-e{flex:1;display:flex;list-style:none;margin:0;padding:0;min-width:0;overflow-x:auto}.proc-e li{flex:1;min-width:104px;position:relative}
.proc-e li+li::before{content:"";position:absolute;top:15px;left:calc(-50% + 16px);right:calc(50% + 16px);height:2px;background:var(--line)}.proc-e li:is(.feito,.concluido,.atual)+li:is(.feito,.concluido,.atual)::before{background:var(--brand)}
.proc-e button{width:100%;border:0;background:none;color:inherit;font:inherit;font-size:13px;display:flex;flex-direction:column;align-items:center;gap:3px;padding:3px 4px;border-radius:6px;cursor:pointer}.proc-e button:hover{background:var(--hover)}.proc-e button[aria-expanded=true]{background:var(--hover)}
.proc-e i{width:24px;height:24px;border-radius:50%;display:grid;place-items:center;font-style:normal;font-size:12px;border:2px solid var(--line);background:var(--bg);box-sizing:border-box}.proc-e i svg,.proc-e i .icon{width:14px;height:14px}
.proc-e .atual i{border-color:var(--brand);box-shadow:0 0 0 3px color-mix(in srgb,var(--brand) 25%,transparent);font-weight:600}.proc-e .atual span{font-weight:600}.proc-e :is(.feito,.concluido) i{background:var(--brand);border-color:var(--brand);color:#fff}
.proc-e span{max-width:100%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.proc-p{flex-basis:100%;margin-top:8px;border:1px solid var(--line);border-radius:8px;background:var(--bg);padding:10px 12px}.proc-p header,.proc-p footer{display:flex;align-items:center;gap:8px}.proc-p header small{flex:1;color:var(--fg2)}.proc-p footer{justify-content:flex-end;margin-top:8px}
.passos-b{display:grid;grid-template-columns:repeat(auto-fill,minmax(230px,1fr));gap:8px 16px;margin-top:8px}.passo-b{display:grid;gap:3px;font-size:13px;align-content:start}.passo-b input[type=checkbox]{justify-self:start}.passo-b.falta .input{border-color:#c4314b}.passo-b .obr{color:#c4314b}.passo-b .btn{justify-self:start}
.proc-fixo{position:absolute;top:0;right:0;bottom:0;width:320px;box-sizing:border-box;margin:0;border-radius:0;border-width:0 0 0 1px;overflow:auto}.proc-fixo .passos-b{grid-template-columns:1fr}
.fluxo-p .no:focus-visible rect:first-child{stroke:var(--brand);stroke-width:3}.prop-p .lista .linha{display:grid;grid-template-columns:1fr auto auto auto;gap:4px;margin-bottom:8px}.prop-p .lista .linha .input{min-width:0;width:100%}.prop-p .lista .linha select{grid-column:1/-1;grid-row:2}
.ordem-p{padding-left:22px}.ordem-p li{padding:2px 0}.ordem-p li>span{display:inline-block;min-width:240px}.andamento .barra-f{width:35%}.andamento .barra-f i{display:block;height:12px;border-radius:3px;background:var(--brand)}
@media(max-width:900px){.meio:has(>.proc-fixo){padding-right:0}.proc-fixo{position:static;width:auto}}
'''
if '--faz' in sys.argv:
    for p,s in novo.items(): open(R+p,'w',encoding='utf8',newline='').write(s)
print('ok',list(novo))
