# Liga as soluções no app Dados. Uso: --faz, depois do p1.py --faz
import sys
R=__import__('os').environ.get('RZ','C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/'); novo={}
def ed(p,*sub):
    s=novo.get(p) or open(R+p,encoding='utf8').read()
    for a,b,*n in sub:
        n=n[0] if n else 1
        assert s.count(a)==n,(p,s.count(a),a[:110]); s=s.replace(a,b)
    novo[p]=s
O='{"type":"string"}'; L='{"type":"array","items":{"type":"object"},"description":"[{tipo: tabela, escolha, relacao, painel, fluxo, app, agente, relatorio, variavel ou definicao, id}]"}'
def c(n,d,p,r,m,f=None): return f'''
        ("{n}", "{d}", {{{p}}}, [{", ".join(f'"{x}"' for x in r)}], {str(m).lower()}, solucoes::{f or n}),'''
ID='"id":'+O; TC='"tipo":'+O+',"componente":{"type":"string","description":"id do componente"}'; ARQ='"arquivo":'+O+',"conteudo_base64":'+O+',"caminho":'+O
CM=''.join([
 c('solucoes','Lista as soluções (as mesmas do app Fluxos), com versão, fornecedor e tipo','',[],False),
 c('sol_ver',"Uma solução e os componentes dela: quais vieram de solução gerenciada e quais foram personalizados. id 'padrao' mostra tudo o que existe",ID,['id'],False),
 c('sol_salvar','Cria ou altera uma solução. unico não muda depois; preferida recebe o que for criado fora de uma solução; pagina é o aplicativo de configuração',ID+',"nome":'+O+',"unico":'+O+',"fornecedor":'+O+',"versao":'+O+',"descricao":'+O+',"pagina":'+O+',"preferida":{"type":"boolean"}',[],True),
 c('sol_incluir','Coloca componentes na solução; com_dependencias traz também o que eles usam',ID+',"componentes":'+L+',"com_dependencias":{"type":"boolean"}',['id','componentes'],True),
 c('sol_remover','Tira componentes da solução sem apagar do computador',ID+',"componentes":'+L,['id','componentes'],True),
 c('sol_apagar','Apaga componentes do computador, COM os dados das tabelas','"componentes":'+L+',"confirmar":{"type":"boolean"}',['componentes','confirmar'],True),
 c('sol_dependencias','O que impede a exclusão de um componente, quem o usa e o que ele usa',TC,['tipo','componente'],False),
 c('sol_verificar','Verificador: o que a solução usa e não contém e os problemas dos componentes',ID,['id'],False),
 c('sol_exportar','Exporta em .zip. Sem versao, soma 1 na última parte; gerenciada: quem instala usa sem mudar; sem_valor: variáveis e definições que vão sem o valor atual',ID+',"versao":'+O+',"gerenciada":{"type":"boolean"},"sem_valor":{"type":"array","items":'+O+'},"verificar":{"type":"boolean"},"caminho":'+O+',"sobrescrever":{"type":"boolean"}',['id'],True),
 c('sol_ler','Mostra o que vem num pacote de solução, o que falta aqui, os valores a pedir e as ações possíveis',ARQ,[],False),
 c('sol_importar',"Importa um pacote. acao: atualizar (tira o que saiu da versão nova), preparar (tira só com sol_aplicar) ou manter; sobrepor troca também o que foi personalizado aqui; variaveis: {nome: valor}",ARQ+',"acao":'+O+',"sobrepor":{"type":"boolean"},"ligar_fluxos":{"type":"boolean"},"variaveis":{"type":"object"}',[],True),
 c('sol_aplicar','Termina a atualização preparada: apaga o que saiu da versão nova, com os dados',ID,['id'],True),
 c('sol_excluir','Exclui a solução. Não gerenciada: os componentes ficam. Gerenciada: desinstala e APAGA os componentes e dados (confirmar=true)',ID+',"confirmar":{"type":"boolean"}',['id'],True),
 c('sol_camadas','Camadas de um componente e o que foi mudado por cima do que veio no pacote',TC,['tipo','componente'],False),
 c('sol_tirar_personalizacao','Volta um componente ao que veio na solução gerenciada',TC,['tipo','componente'],True),
 c('sol_travas','Propriedades gerenciadas de uma tabela, coluna ou exibição: o que se poderá mudar depois da instalação','"tabela":'+O+',"coluna":'+O+',"exibicao":'+O+',"travas":{"type":"object","description":"{personalizavel, rotulo, nivel, outras: true ou false}"}',['tabela','travas'],True),
 c('sol_historico','Operações de solução dos últimos 180 dias',ID,[],False),
 c('sol_registro','Registro em XML da última importação que falhou','"caminho":'+O+',"sobrescrever":{"type":"boolean"}',[],False),
 c('fornecedores','Lista os fornecedores de solução','',[],False),
 c('fornecedor_salvar','Cria ou altera um fornecedor: nome, prefixo (2 a 8 letras) e prefixo de valor de escolha (10000 a 99999)',ID+',"nome":'+O+',"unico":'+O+',"descricao":'+O+',"prefixo":'+O+',"prefixo_opcao":{"type":"integer"}',[],True),
 c('fornecedor_excluir','Exclui um fornecedor sem soluções',ID,['id'],True),
 c('definicoes','Lista as definições de configuração','',[],False),
 c('definicao_salvar','Cria ou altera uma definição. tipo: texto, numero ou logico (não muda); mudar: tudo, ambiente, app ou nenhum; liberacao: final ou previa','"nome":'+O+',"rotulo":'+O+',"descricao":'+O+',"tipo":'+O+',"padrao":{},"mudar":'+O+',"liberacao":'+O+',"link":'+O+',"nova":{"type":"boolean"}',[],True),
 c('definicao_valor','Muda o valor de uma definição no ambiente ou, com app, em um aplicativo. valor nulo volta ao nível de baixo','"nome":'+O+',"app":'+O+',"valor":{}',['nome'],True),
 c('definicao_ler','Valor que vale para uma definição: o do aplicativo vence o do ambiente, que vence o padrão','"nome":'+O+',"app":'+O,['nome'],False),
 c('definicao_excluir','Exclui uma definição','"nome":'+O,['nome'],True)])
IMP='("importar_solucao", "Importa um arquivo .sodados. Tabelas que já existem recebem só o que falta", {"caminho":{"type":"string"},"conteudo_base64":{"type":"string"},"arquivo":{"type":"string"}}, [], true, importar_solucao),'
ed('src/dados/mod.rs',('mod relacoes;\n','mod relacoes;\npub mod solucoes;\n#[cfg(test)]\nmod provas_s;\n#[cfg(test)]\nmod provas_d;\n'),(IMP,IMP+CM),
 ('if txt(&o, "tipo") != "sodados" { bail!("o arquivo não é uma solução do app Dados") } let b = Bd::abrir(c)?;\n','if txt(&o, "tipo") != "sodados" { bail!("o arquivo não é uma solução do app Dados") } importa_def(c, &o)\n}\n/// Cria o que falta: escolhas, tabelas, colunas, relações e dados. O que já existe fica como está.\nfn importa_def(c: &Ctx, o: &Value) -> Result<Value> {\n    let b = Bd::abrir(c)?;\n'),
 ('fn tabela_salvar(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; Ok(json!({"nome": tabela_em(&b, a)?})) }','fn tabela_salvar(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let nova = txt(a, "nome").is_empty(); let n = tabela_em(&b, a)?; if nova { solucoes::na_preferida(c, "tabela", &n) } Ok(json!({"nome": n})) }'))
ed('src/dados/banco.rs',('pub fn grava_def(&self, d: &Def) -> Result<()> { self.c.execute(','pub fn grava_def(&self, d: &Def) -> Result<()> { let mut x = d.clone(); if let Some(v) = self.defs()?.iter().find(|v| v["nome"] == d["nome"]) { super::solucoes::guarda_travas(v, &mut x)? } let d = &x; self.c.execute('))
ed('src/loja.rs',('    /// O que está na lixeira, do mais novo para o mais velho.','    /// Apaga sem passar pela lixeira: só para cópias de trabalho.\n    pub fn descartar(&self, n: &str) -> Result<()> { let _t = trava(&self.dir)?; std::fs::remove_file(self.arq(n)?)?; let _ = std::fs::remove_dir_all(self.dir.join(".hist").join(n)); Ok(()) }\n    /// O que está na lixeira, do mais novo para o mais velho.'))
F='src/fluxos/mod.rs'
ed(F,('if !["texto", "numero", "logico", "json"].contains(&tp.as_str()) { bail!("tipo desconhecido: {tp}") }','if !["texto", "numero", "logico", "json", "fonte", "segredo"].contains(&tp.as_str()) { bail!("tipo desconhecido: {tp}") } if let Some(d) = a["descricao"].as_str() { x["descricao"] = json!(d) } if tp == "segredo" && !expr::vazio(&a["padrao"]) { bail!("segredo não tem valor padrão") }'),
 ('v => v.clone() }, _ => json!(expr::texto(v)) } } } } match i {','v => v.clone() }, "segredo" => json!(tranca(&expr::texto(v))?), _ => json!(expr::texto(v)) } } } } match i {'),
 ('save(&arq_amb(c), json!(l).to_string().as_bytes())?; Ok(x) }','save(&arq_amb(c), json!(l).to_string().as_bytes())?; Ok(sem_segredo(x)) }\n/// Segredo fica cifrado com a conta do Windows e nunca volta para a tela.\nfn tranca(t: &str) -> Result<String> { use base64::Engine; Ok(base64::engine::general_purpose::STANDARD.encode(crate::odbc::cofre(t.as_bytes(), true).map_err(|e| anyhow!(e))?)) }\nfn sem_segredo(mut x: Value) -> Value { if x["tipo"] == "segredo" { x["tem_valor"] = json!(!x["valor"].is_null()); x["valor"] = Value::Null } x }\nfn valor_amb(x: &Value) -> Value { if x["valor"].is_null() { return x["padrao"].clone() } if x["tipo"] == "segredo" { use base64::Engine; return base64::engine::general_purpose::STANDARD.decode(txt(x, "valor")).ok().and_then(|b| crate::odbc::cofre(&b, false).ok()).map_or(Value::Null, |b| json!(String::from_utf8_lossy(&b))) } x["valor"].clone() }'),
 ('find(|x| crate::fx::igual(txt(x, "nome"), n.trim())).map(|x| if x["valor"].is_null() { x["padrao"].clone() } else { x["valor"].clone() }) }','find(|x| crate::fx::igual(txt(x, "nome"), n.trim())).map(|x| valor_amb(&x)) }'),
 ('find(|x| fx::igual(txt(x, "nome"), n)).map(|x| if x["valor"].is_null() { x["padrao"].clone() } else { x["valor"].clone() })) }','find(|x| fx::igual(txt(x, "nome"), n)).map(|x| valor_amb(&x))) }'),
 ('.map(|d| &d.0).collect::<Vec<_>>()); x }).collect::<Vec<_>>())) }\npub fn ambiente_salvar','.map(|d| &d.0).collect::<Vec<_>>()); sem_segredo(x) }).collect::<Vec<_>>())) }\npub fn ambiente_salvar'))
ed('src/fluxos/solucoes.rs',('for x in va.values() { let mut v = x.clone();','for x in va.values() { let mut v = x.clone(); if v["tipo"] == "segredo" { v["valor"] = Value::Null }'))
D='ui/dados/dados.js'
ed(D,("import { ligaPaineis } from './paineis.js';","import { ligaPaineis } from './paineis.js';\nimport { solucoesUI } from './solucoes.js';"),('S.pq = null; S.pn = null;','S.pq = null; S.pn = null; S.sl = null;'),(' pn: null, vd: null,',' pn: null, sl: null, vd: null,'),
 ("V.grafico = pai.vistaGrafico;","V.grafico = pai.vistaGrafico; const sol = solucoesUI({ S, carregar, desenhar: () => desenhar(), sairOk, abrirT });"),("[S.pn ? pai.vistaPainel()","[S.sl ? sol.vista() : S.pn ? pai.vistaPainel()"),
 ("items: ['inicio', 'paineis',","items: ['inicio', 'paineis', 'solucoes',"),("{ label: 'Pacote', items: ['exportar_solucao', 'importar_solucao'] }","{ label: 'Soluções', items: ['solucoes', 'sol_nova', 'sol_importar'] }, { label: 'Tabelas com dados', items: ['exportar_solucao', 'importar_solucao'] }"),
 ("cmd('exportar_solucao', 'Exportar solução'","cmd('exportar_solucao', 'Exportar tabelas'"),("cmd('importar_solucao', 'Importar solução'","cmd('importar_solucao', 'Importar tabelas'"),
 ("else if (!S.reg) {\n","else if (S.sl && !S.t) { await lista(); await sol.recarrega().catch(() => {}); desenhar(); } else if (!S.reg) {\n"))
ed('ui/dados/paineis.js',("Object.assign(S, { pq: null, vd: null,","Object.assign(S, { pq: null, sl: null, vd: null,")); ed('ui/dados/desenho.js',("Object.assign(S, { pq: null, pn: null,","Object.assign(S, { pq: null, pn: null, sl: null,"))
# abrir um documento direto: #abrir=nome
ed('ui/fluxos/console.js',("const n = p.get('rodar'); if (!n) return;","const ab = p.get('abrir'); if (ab) return E.docs.some(x => x.nome === ab) ? N.abrir(ab) : toast(`O fluxo “${ab}” não existe`, 'error'); const n = p.get('rodar'); if (!n) return;"))
AB="const ab = new URLSearchParams(location.hash.slice(1).replaceAll('+', '%2B')).get('abrir'); if (ab) { history.replaceState(null, '', location.pathname + location.search); "
ed('ui/apps/apps.js',("  await carregar(); aoMudarFora(carregar, { pula: () => !!E.run && !E.run.modelo });","  await carregar(); aoMudarFora(carregar, { pula: () => !!E.run && !E.run.modelo });\n  "+AB+"await abrir(ab).catch(e => toast(e.message, 'error')); }"))
ed('ui/agentes/agentes.js',("await carregar(); aoMudarFora(carregar, { livre: a => a === cvI });","await carregar(); aoMudarFora(carregar, { livre: a => a === cvI });\n"+AB+"await abrir(ab).catch(e => toast(e.message, 'error')); }"))
s=open(R+'ui/bi/bi.js',encoding='utf8').read(); assert s.rstrip().endswith('telaInicial();'); s=s.rstrip()[:-len('telaInicial();')]+AB+"carregar(ab).catch(e => { toast(e.message, 'error'); telaInicial(); }); } else telaInicial();\n"; novo['ui/bi/bi.js']=s
s=novo.get('ui/dados/dados.css') or open(R+'ui/dados/dados.css',encoding='utf8').read(); assert '.sol-obj' not in s
novo['ui/dados/dados.css']=s.rstrip('\n')+'''
/* soluções */
.sol{display:flex;flex-direction:column;min-height:0}.sol>.barra{flex-wrap:wrap}.abas-s{display:flex;gap:4px;margin-left:12px}.abas-s [aria-selected=true]{border-color:var(--brand);color:var(--brand);font-weight:600}
.sol .elo{border:0;background:none;color:var(--brand);font:inherit;padding:0;cursor:pointer}.sol .elo:hover{text-decoration:underline}.sol .chip{margin-left:8px}.sol tr{cursor:default}.sol td .icon,.sol td svg{vertical-align:-4px}
.sol-obj{display:grid;grid-template-columns:210px 1fr;gap:12px;flex:1;min-height:0}.sol-obj nav{display:flex;flex-direction:column;gap:2px;overflow:auto;padding:8px 0 8px 10px}.sol-obj nav .input{margin-bottom:6px}
.sol-obj nav .t{display:flex;align-items:center;gap:8px;border:0;background:none;color:inherit;font:inherit;text-align:left;padding:7px 8px;border-radius:6px;cursor:pointer}.sol-obj nav .t:hover,.sol-obj nav .t[aria-current=true]{background:var(--hover)}.sol-obj nav .t span{flex:1}.sol-obj nav small{margin-left:auto;color:var(--fg2)}.sol-tab{overflow:auto;padding:8px 10px 8px 0}
.sol-lista{display:grid;gap:2px;max-height:320px;overflow:auto;border:1px solid var(--line);border-radius:6px;padding:6px;margin:8px 0}.sol-lista label{padding:4px;gap:8px}.sol-lista span{flex:1}.sol-lista small,.sol-dep small,.sol-imp small,.sol-prob small{color:var(--fg2)}
.sol-dep{display:grid;grid-template-columns:repeat(3,1fr);gap:16px}.sol-dep ul,.sol-prob ul,.sol-imp ul{margin:4px 0;padding-left:18px}.sol-dep h4,.sol-prob h4{margin:0 0 4px}.sol-prob .erro,.sol-imp .erro,.sol td.erro,.chip.erro{color:var(--err)}
.camadas{list-style:none;margin:0 0 10px;padding:0;display:grid;gap:4px}.camadas .btn{width:100%;justify-content:flex-start;gap:8px}.camadas small{color:var(--fg2);margin-left:auto}.sol-cam{max-height:340px;overflow:auto}.sol-cam pre{font-size:12px;white-space:pre-wrap}
.sol-visao{padding:14px}.sol-visao dl{display:grid;grid-template-columns:200px 1fr;gap:8px 12px;margin:0 0 14px}.sol-visao dt{color:var(--fg2)}.sol-visao dd{margin:0}.sol-trava{display:grid;gap:8px}
@media(max-width:900px){.sol-obj,.sol-dep{grid-template-columns:1fr}}
'''
if '--faz' in sys.argv:
    for p,s in novo.items(): open(R+p,'w',encoding='utf8',newline='').write(s)
print('ok',list(novo))
