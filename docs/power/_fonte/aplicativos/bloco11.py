# Bloco 11: abas fixas e barra no pé da tela em telefone, campos do visual novo. Aplicado uma vez à cópia de trabalho.
W='target/apcopia/crates/power/'
def ed(p, trocas):
    s=open(W+p,encoding='utf8',newline='').read()
    for a,b in trocas:
        assert s.count(a)>=1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(W+p,'w',encoding='utf8',newline='').write(s)
ed('src/apps/mod.rs',[('"visual_novo" | "lista_ao_lado" => v.is_boolean()','"visual_novo" | "lista_ao_lado" | "abas_fixas" | "barra_movel" => v.is_boolean()')])
ed('ui/apps/modelo.js',[("['visual_novo', 'Visual novo: barra flutuante e sombras', false]]","['visual_novo', 'Visual novo: barra flutuante, sombras e campos preenchidos', false], ['abas_fixas', 'No telefone, abas do formulário sempre à vista', true], ['barra_movel', 'No telefone, comandos no pé da tela', true]]")])
ed('ui/dados/aplicativo.js',[("document.body.classList.toggle('visual-novo', !!(so.config.ler(chave + ':visual', null) ?? m.visual_novo));","document.body.classList.toggle('visual-novo', !!(so.config.ler(chave + ':visual', null) ?? m.visual_novo)); document.body.classList.toggle('abas-fixas', m.abas_fixas !== false); document.body.classList.toggle('barra-movel', m.barra_movel !== false);")])
s=open(W+'ui/dados/aplicativo.css',encoding='utf8',newline='').read()
s+="""
/* visual novo: campos preenchidos, sem contorno, com a linha de foco embaixo */
.visual-novo .form-reg :is(input.input,select.input,textarea.input){background:var(--bg);border-color:transparent;border-radius:4px;border-bottom:1px solid var(--line)}.visual-novo .form-reg :is(input.input,select.input,textarea.input):focus{border-bottom:2px solid var(--app-cor,var(--brand));outline:0}
@media(max-width:640px){.modo-app.abas-fixas .form-reg .abas-reg{position:sticky;top:0;z-index:5;background:var(--card);overflow-x:auto;flex-wrap:nowrap}.modo-app.barra-movel .cmds-a{position:fixed;inset:auto 0 0;z-index:30;margin:0;border:0;border-top:1px solid var(--line);border-radius:0;flex-wrap:nowrap;overflow-x:auto;box-shadow:0 -2px 8px #0002}.modo-app.barra-movel .content{padding-bottom:52px}}
"""
open(W+'ui/dados/aplicativo.css','w',encoding='utf8',newline='').write(s)
