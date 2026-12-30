"""Situação dos 24 apps, contada dos inventários. Uso: python tools/situacao.py  (grava docs/SITUACAO.md)"""
import collections, datetime, os, re
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
G = {'more': ('Demais (sem contar a IA)', 'agenda Agenda Outlook|arquivos Arquivos OneDrive|tarefas Tarefas To_Do|planos Planos Planner|listas Listas Lists|notas Notas OneNote|blocos Blocos Loop|quadro Quadro Whiteboard|historias Histórias Sway|midia Mídia Stream|video Vídeo Clipchamp|estudio Estúdio Designer|assistente Assistente Copilot'),
     'office': ('Office', 'texto Texto Word|planilha Planilha Excel|slides Slides PowerPoint|banco Banco Access|publicador Publicador Publisher|diagramas Diagramas Visio'),
     'power': ('Power', 'bi BI Power_BI|dados Dados Dataverse|apps Aplicativos Power_Apps|fluxos Fluxos Power_Automate|agentes Agentes Copilot_Studio')}
quando = lambda f: datetime.datetime.fromtimestamp(os.path.getmtime(f)).strftime('%d/%m %H:%M')
def conta(g, a):
    if g == 'power':
        f = f'docs/power/{a}.md'; t = open(f, encoding='utf-8').read()
        return [len(re.findall(r'(?m)^\s*- \[' + p + r'\]', t)) for p in ('x', '~', ' ')], f
    f = f'docs/{g}/auditoria/{a}.tsv'; c = collections.Counter()
    for l in open(f, encoding='utf-8', errors='replace'):
        for y in l.rstrip('\n').split('\t'):
            if y.strip() in ('existe', 'parcial', 'falta', 'ia', 'inviavel'): c[y.strip()] += 1; break
    return [c['existe'], c['parcial'], c['falta']], f
o = [f'# Situação dos apps ({datetime.datetime.now():%d/%m/%Y %H:%M})', '', '"1 pra 1" conta só o que dá para fazer num PC sozinho, sem rede.', '']
for g, (nome, apps) in G.items():
    e = f'target/estavel/{g}.txt'; o += [f'## {nome}', f'Última versão estável: {open(e, encoding="utf-8").read().strip() if os.path.exists(e) else "nenhuma"}', '', '| App | Copia | Pronto | Em parte | Falta | 1 pra 1 | Contagem de |', '|---|---|---|---|---|---|---|']
    for x in apps.split('|'):
        a, n, m = x.split(' '); (s, p, k), f = conta(g, a); o.append(f'| {n} | {m.replace("_", " ")} | {s} | {p} | {k} | {100 * s // max(s + p + k, 1)}% | {quando(f)} |')
    o.append('')
o += ['## De fora', '- Rede (2ª fase): Teams, SharePoint, Exchange, Forms, Bookings, Viva (com o Engage), Power Pages.', '- Falta o dono decidir: Project.', '- Não entram: administração e segurança (Entra, Intune, Defender).']
t = '\n'.join(o) + '\n'; open('docs/SITUACAO.md', 'w', encoding='utf-8', newline='\n').write(t)
import sys; sys.stdout.buffer.write(t.encode())
