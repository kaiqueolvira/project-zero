# Liga a importação nova. Uso: --faz, DEPOIS de x1
import sys,re
R='C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/'; R=next((a[7:] for a in sys.argv if a.startswith('--raiz=')),R); novo={}
def le(p): return novo.get(p) or open(R+p,encoding='utf8').read()
def ed(p,*sub):
    s=le(p)
    for a,b in sub:
        assert s.count(a)==1,(p,s.count(a),a[:110]); s=s.replace(a,b)
    novo[p]=s
T='{"type":"string"}'; A='"caminho":'+T+',"arquivo":'+T+',"conteudo_base64":'+T+',"arquivos":{"type":"array","description":"Vários de uma vez: [{arquivo, conteudo_base64}] ou [{caminho}]"},"leitura":{"type":"object","description":"{separador: ; , tab |, aspas: aspas, apóstrofo ou nenhum, cabecalho: sim ou não}"}'; I='{"id":'+T+'}'
M='src/dados/mod.rs'; D='ui/dados/dados.js'
ed('src/fluxos/mod.rs',('\nmod planilha;','\npub(crate) mod planilha;'))
ed('src/dados/banco.rs',('c.execute_batch(super::funcoes::TABELAS)?;','c.execute_batch(super::funcoes::TABELAS)?; c.execute_batch(super::trazer::TABELAS)?;'))
ed(M,('pub mod funcoes;\n','pub mod funcoes;\npub mod trazer;\n#[cfg(test)]\nmod provas_i;\n'),('        ("funcoes", ',f'''        ("importar_ler", "Olha arquivos CSV, Excel, JSON, XML ou zip: planilhas, colunas, tipos, 20 linhas, tabela e de-para sugeridos", {{{A},"tabela":{T}}}, [], false, trazer::ler),
        ("importar_valores", "Textos do arquivo que não são opção das colunas de escolha", {{{A},"folha":{T},"tabela":{T},"mapa":{{"type":"object"}}}}, ["tabela","mapa"], false, trazer::valores),
        ("importar_rodar", "Importa uma ou várias planilhas, para tabelas existentes ou novas, e guarda o resultado", {{{A},"itens":{{"type":"array","description":"[{{folha, tabela, mapa: {{coluna do arquivo: coluna}}, valores: {{coluna do arquivo: {{texto: opção, $nova ou $nada}}}}, chave: coluna, chave alternativa, _id ou nenhuma, barrar_duplicados, parar_no_erro}}] ou, para criar a tabela, [{{folha, nova: {{rotulo, plural, principal, colunas: [{{de, rotulo, tipo}}]}}}}]"}}}}, ["itens"], true, trazer::rodar),
        ("importacoes", "As últimas importações, com situação e contagens", {{}}, [], false, trazer::listar),
        ("importacao_ver", "Resultado de uma importação, com as linhas que falharam", {I}, ["id"], false, trazer::ver),
        ("importacao_parar", "Para uma importação em andamento; o que já entrou fica", {I}, ["id"], true, trazer::parar),
        ("importacao_excluir", "Exclui o arquivo guardado, os registros criados pela importação ou tudo", {{"id":{T},"o_que":{{"type":"string","enum":["arquivo","registros","tudo"]}}}}, ["id","o_que"], true, trazer::excluir),
        ("importacao_arquivo", "O arquivo original de uma importação", {{"id":{T},"caminho":{T},"sobrescrever":{{"type":"boolean"}}}}, ["id"], false, trazer::arquivo),
        ("importar_modelo", "Planilha Excel com listas suspensas, para editar e importar de volta atualizando as mesmas linhas", {{"tabela":{T},"exibicao":{T},"filtro":{{"type":"object"}},"vazio":{{"type":"boolean"}},"caminho":{T},"sobrescrever":{{"type":"boolean"}}}}, ["tabela"], false, trazer::modelo),
        ("funcoes", '''))
s=le('ui/dados/duplicados.js'); i=s.index('  // ---------- importar ----------'); f=s.index('  // ---------- auditoria ----------'); novo['ui/dados/duplicados.js']=s[:i]+s[f:]
s=le(D); i=s.index("cmd('tabela_de_arquivo',"); f=s.index("cmd('tabela_ia',"); novo[D]=s[:i]+s[f:]
ed(D,("import { funcoesUI } from './funcoes.js';","import { funcoesUI } from './funcoes.js';\nimport { trazerUI } from './trazer.js';"),
 ("const fun = funcoesUI(","const traz = trazerUI({ S, tab, carregar, desenhar: () => desenhar(), sairOk, abrirT, temT }); const fun = funcoesUI("),
 ("S.fn ? fun.vista() :","S.fn ? fun.vista() : S.im ? traz.vista() :"),
 ("S.fn = null; S.pq ??= PQ0();","S.fn = null; S.im = null; S.pq ??= PQ0();"),("S.fn = null; S.vd = null;","S.fn = null; S.im = null; S.vd = null;"),
 (" : home()]"," : traz.soltar(home())]"),
 ("items: ['importar', 'imp_desfazer', 'exportar_csv'","items: ['importar', 'importar_modelo', 'imp_desfazer', 'exportar_csv'"),
 ("{ label: 'Criar', items: ['tabela_de_arquivo', 'tabela_ia'","{ label: 'Trazer', items: ['importar_varias', 'importacoes'] }, { label: 'Criar', items: ['tabela_de_arquivo', 'tabela_ia'"),
 ("'funcoes', 'tarefas', 'pesquisar'","'funcoes', 'tarefas', 'importacoes', 'pesquisar'"))
for f in ['trabalhos','solucoes','paineis','desenho','tarefas']: ed(f'ui/dados/{f}.js',('fn: null','fn: null, im: null'))
ed('ui/dados/funcoes.js',('tf: null, t: null','tf: null, im: null, t: null'))
p='ui/dados/dados.css'; novo[p]=le(p).rstrip('\n')+'\n.trazer .rola{max-height:240px}.trazer .cartao{display:block}.depara{width:100%}.depara .ex{color:var(--fg2);overflow-wrap:anywhere}.home.solta{outline:2px dashed var(--accent);outline-offset:-8px}\n'
exec(open(__file__.replace('z1.py','z1-fim.py'),encoding='utf8').read()) if __import__('os').path.exists(__file__.replace('z1.py','z1-fim.py')) else None
if '--faz' in sys.argv:
    for p,s in novo.items(): open(R+p,'w',encoding='utf8',newline='').write(s)
print('ok',list(novo))
