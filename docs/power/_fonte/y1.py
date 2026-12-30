# Testes: ajusta os antigos ao bloco de Dados/Fluxos e liga os novos. Uso: --faz
import sys,shutil,re
S='C:/Users/Kaiqu/AppData/Local/Temp/claude/s/557789732813/scratchpad/'; T='tests/power/'; F='--faz' in sys.argv
def ed(p,*sub):
    s=open(p,encoding='utf8').read()
    for a,b in sub:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    if F: open(p,'w',encoding='utf8',newline='').write(s)
ed(T+'partes/dados-aparencia.mjs',("await preenche({ texto: 'oi' }); await ok();","await page.locator('dialog[open] [contenteditable]').fill('oi'); await ok();"),("await page.click('.ev [data-cmd=nota_excluir]');","await page.click('.ev [data-lt-faz=excluir]'); await ok();"))
def lista(app,novos):
    p=T+app+'.mjs'; s=open(p,encoding='utf8').read(); m=re.search(r"(junta\('"+app+r"', \[)([^\]]*)(\])",s); assert m
    n=[x for x in novos if f"'{x}'" not in m[2]]; s=s[:m.end(2)]+''.join(f", '{x}'" for x in n)+s[m.end(2):]
    if F: open(p,'w',encoding='utf8',newline='').write(s)
    for x in novos:
        src=S+f'{app}-{x}.mjs'; open(src).close()
        if F: shutil.copy(src,T+f'partes/{app}-{x}.mjs')
lista('dados',['processos','solucoes','trabalhos','scripts','atividades','tarefas','funcoes','importar'])
if '--fluxos' in sys.argv: lista('fluxos',['imagens','designer'])
print('ok')
