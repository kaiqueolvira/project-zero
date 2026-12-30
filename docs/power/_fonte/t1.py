# Liga fluxos de trabalho clássicos e ações no app Dados. Uso: --faz, DEPOIS de p1.py e s1.py
import sys
R='C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/'; R=next((a[7:] for a in sys.argv if a.startswith('--raiz=')),R); novo={}
def ed(p,*sub):
    s=novo.get(p) or open(R+p,encoding='utf8').read()
    for a,b in sub:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    novo[p]=s
S1='{"type":"string"}'; B='{"type":"boolean"}'; O='{"type":"object"}'
RX='("regra_excluir", "Exclui uma regra", {"tabela":{"type":"string"},"id":{"type":"string"}}, ["tabela","id"], true, regra_excluir),'
ed('src/dados/mod.rs',('mod relacoes;\n','mod relacoes;\npub mod trabalhos;\n#[cfg(test)]\nmod provas_t;\n'),(RX,RX+'''
        ("trabalhos", "Fluxos de trabalho clássicos e ações, com quantas execuções há em cada situação", {"tabela":{"type":"string"}}, [], false, trabalhos::trabalhos),
        ("trabalho_salvar", "Cria ou altera um fluxo de trabalho ou ação (precisa estar desativado): {id?, tipo:'trabalho'|'acao', nome, descricao, tabela, modo:'segundo_plano'|'tempo_real', momento:'antes'|'depois', quando:{criar, estado, excluir, colunas:[]}, manual, filho, modelo, entradas/saidas:[{nome, tipo, tabela, obrigatorio}], reverter, passos:[...]}. Passos: {tipo:'criar', tabela, valores} | {tipo:'atualizar', alvo, valores} | {tipo:'estado', alvo, ativo, razao} | {tipo:'filho', trabalho, alvo} | {tipo:'acao', acao, alvo, entradas} | {tipo:'fluxo', fluxo, entradas} | {tipo:'parar', resultado:'concluido'|'cancelado', mensagem} | {tipo:'saida', saida, valor} | {tipo:'estagio', nome, passos} | {tipo:'se', ramos:[{condicao, passos}], senao:[]} | {tipo:'esperar', ramos:[{condicao | prazo:'+3d', passos}]}. alvo: vazio (o próprio), coluna de pesquisa ou passo.ID. valores: {coluna: valor | {op:'somar'|'subtrair'|'multiplicar'|'acrescentar'|'limpar', valor}}. Valor dinâmico: {coluna}, {pesquisa.coluna}, {passo.ID.coluna}, {entrada.nome}, {agora+3d}, com alternativas {a|b|'padrão'}", {"trabalho":{"type":"object"}}, ["trabalho"], true, trabalhos::trabalho_salvar),
        ("trabalho_validar", "Confere um fluxo de trabalho (id, nome ou a definição) e aponta cada problema", {"trabalho":{}}, ["trabalho"], false, trabalhos::trabalho_validar),
        ("trabalho_ativar", "Ativa ou desativa um fluxo de trabalho ou ação", {"id":{"type":"string"},"ativo":{"type":"boolean"}}, ["id"], true, trabalhos::trabalho_ativar),
        ("trabalho_excluir", "Exclui um fluxo de trabalho desativado e o histórico dele", {"id":{"type":"string"}}, ["id"], true, trabalhos::trabalho_excluir),
        ("trabalho_de_modelo", "Cria um fluxo de trabalho ou ação a partir de um modelo", {"modelo":{"type":"string"},"nome":{"type":"string"}}, ["modelo","nome"], true, trabalhos::trabalho_de_modelo),
        ("trabalho_executar", "Executa à mão um fluxo de trabalho para os registros dados", {"trabalho":{"type":"string"},"registros":{"type":"array","items":{"type":"string"}}}, ["trabalho","registros"], true, trabalhos::trabalho_executar),
        ("acao_chamar", "Executa uma ação e devolve as saídas", {"acao":{"type":"string"},"registro":{"type":"string"},"entradas":{"type":"object"}}, ["acao"], true, trabalhos::acao_chamar),
        ("trabalho_sessoes", "Execuções dos fluxos de trabalho; com id, traz os passos", {"id":{"type":"integer"},"trabalho":{"type":"string"},"tabela":{"type":"string"},"registro":{"type":"string"},"estado":{"type":"string"},"n":{"type":"integer"}}, [], false, trabalhos::trabalho_sessoes),
        ("trabalho_sessao", "Cancela, pausa, retoma ou exclui uma execução", {"id":{"type":"integer"},"faz":{"type":"string","enum":["cancelar","pausar","retomar","excluir"]}}, ["id","faz"], true, trabalhos::trabalho_sessao),'''))
ed('src/dados/banco.rs',('pub form: std::cell::RefCell<Option<String>> }','pub form: std::cell::RefCell<Option<String>>, /** falhas e fila dos fluxos de trabalho desta gravação */ pub pend: std::cell::RefCell<super::trabalhos::Pendente> }'),
 ('Bd { c, dir, defs: Default::default(), form: Default::default() }','Bd { c, dir, defs: Default::default(), form: Default::default(), pend: Default::default() }'),
 ('        c.execute_batch("PRAGMA journal_mode=WAL;','        c.execute_batch(super::trabalhos::TABELAS)?; c.execute_batch("PRAGMA journal_mode=WAL;'),
 ('super::relacoes::status(c, velho.as_ref(), &mut novo, &mut mexeu, &mut ativo)? }','super::relacoes::status(c, velho.as_ref(), &mut novo, &mut mexeu, &mut ativo)? }\n        super::trabalhos::antes(self, d, velho.as_ref(), &mut novo, &mut mexeu, ativo)?;'),
 ('pub fn registra(&self, d: &Def, id: &str, acao: &str, dif: &Value, origem: &str) -> Result<()> {','pub fn registra(&self, d: &Def, id: &str, acao: &str, dif: &Value, origem: &str) -> Result<()> { self.registra_(d, id, acao, dif, origem)?; super::trabalhos::depois(self, d, id, acao, dif) }\n    fn registra_(&self, d: &Def, id: &str, acao: &str, dif: &Value, origem: &str) -> Result<()> {'),
 ('bail!("exclusão em cascata grande demais") } let r = self.ler(d, id)?;','bail!("exclusão em cascata grande demais") } let r = self.ler(d, id)?; super::trabalhos::ao_excluir(self, d, &r)?;'))
ed('src/fluxos/gatilhos.rs',('i += 1; match tique(&c) {','if i % 6 == 0 { crate::dados::trabalhos::acorda(&Ctx { dir: c.dir.parent().unwrap_or(&c.dir).join("dados"), headless: c.headless }) } i += 1; match tique(&c) {'))
D='ui/dados/dados.js'
ed(D,("import { solucoesUI } from './solucoes.js';","import { solucoesUI } from './solucoes.js';\nimport { trabalhosUI } from './trabalhos.js';"),('S.sl = null;','S.sl = null; S.tb = null;'),(' sl: null, vd: null,',' sl: null, tb: null, vd: null,'),
 ("const sol = solucoesUI({ S, carregar, desenhar: () => desenhar(), sairOk, abrirT });","const sol = solucoesUI({ S, carregar, desenhar: () => desenhar(), sairOk, abrirT }), trab = trabalhosUI({ S, tab, carregar, desenhar: () => desenhar(), sairOk, irReg });"),("[S.sl ? sol.vista()","[S.tb ? trab.vista() : S.sl ? sol.vista()"),
 ("items: ['inicio', 'paineis', 'solucoes',","items: ['inicio', 'paineis', 'solucoes', 'trabalhos',"),("items: ['registro_novo', 'registro_rapido', 'registro_abrir'] }","items: ['registro_novo', 'registro_rapido', 'registro_abrir'] }, { label: 'Automação', items: ['tb_executar', 'tb_do_registro'] }"),
 ("else if (S.sl && !S.t) {","else if (S.tb && !S.t) { await lista(); await trab.recarrega().catch(() => {}); desenhar(); } else if (S.sl && !S.t) {"))
ed('ui/dados/paineis.js',("sl: null, vd: null,","sl: null, tb: null, vd: null,")); ed('ui/dados/desenho.js',("pn: null, sl: null,","pn: null, sl: null, tb: null,")); ed('ui/dados/solucoes.js',("Object.assign(S, { pn: null, pq: null,","Object.assign(S, { pn: null, tb: null, pq: null,"))
s=novo[D]; a='const sairOk = async () => '; i=s.index(a)+len(a); j=s.index(';\n',i); novo[D]=s[:i]+'(!S.tb?.x || await trab.livre() && (S.tb = null, true)) && ('+s[i:j]+')'+s[j:]
s=novo.get('ui/dados/dados.css') or open(R+'ui/dados/dados.css',encoding='utf8').read(); assert '.tb-passos' not in s
novo['ui/dados/dados.css']=s.rstrip('\n')+'''
/* fluxos de trabalho clássicos */
.tb{overflow:auto}.tb-info{color:var(--fg2);margin:6px 0 10px}.tb-passos{max-width:900px;outline:none}.tb-l{list-style:none;margin:0;padding:0 0 0 14px;border-left:2px solid var(--line);display:grid;gap:6px}.tb-l>.vazio{padding:4px 8px;color:var(--fg2);text-align:left}
.tb-c{display:flex;gap:10px;align-items:flex-start;width:100%;text-align:left;padding:8px 10px;border:1px solid var(--line);border-radius:6px;background:var(--card);color:inherit;font:inherit;cursor:pointer}.tb-c:hover{background:var(--hover)}.tb-c span{display:grid;gap:2px;min-width:0}.tb-c small{color:var(--fg2);overflow-wrap:anywhere}.tb-p.sel>.tb-c{border-color:var(--brand);box-shadow:inset 3px 0 0 var(--brand)}.tb-p.ruim>.tb-c{border-color:#c4314b}
.tb-r{margin:6px 0 6px 16px;display:grid;gap:6px}.tb-passos>.tb-r{margin-left:0}.tb-v{justify-self:start;max-width:100%;border:1px dashed transparent;border-radius:6px;background:none;color:inherit;font:inherit;font-weight:600;font-size:13px;padding:3px 8px;cursor:pointer;text-align:left;overflow-wrap:anywhere}.tb-v:hover{background:var(--hover)}.tb-v.sel{border-color:var(--brand);background:var(--hover)}
.tb-din{display:flex;flex-wrap:wrap;gap:6px;align-items:center;border:1px solid var(--line);border-radius:6px;margin:0 0 10px;padding:8px}.tb-din select{flex:1 1 200px;min-width:0}.tb-din input{flex:0 1 150px}.tb-din small{flex-basis:100%;color:var(--fg2)}.tb-saidas{display:grid;grid-template-columns:auto 1fr;gap:4px 14px}.tb-saidas dt{font-weight:600}.tb-saidas dd{margin:0;overflow-wrap:anywhere}
'''
if '--faz' in sys.argv:
    for p,s in novo.items(): open(R+p,'w',encoding='utf8',newline='').write(s)
print('ok',list(novo))
