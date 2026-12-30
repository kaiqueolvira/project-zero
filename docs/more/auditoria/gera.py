"""Gera docs/more/<app>.md e docs/more/PARIDADE.md a partir das tabelas .tsv. A parte depois de "## Autoavaliação" é escrita à mão e fica."""
import pathlib, re, sys, collections
sys.path.insert(0, str(pathlib.Path(__file__).parent)); from confere import confere
sys.stdout.reconfigure(encoding='utf8')
D = pathlib.Path(__file__).resolve().parents[1]; A = D / 'auditoria'
APPS = [('agenda', 'Agenda', 'Outlook'), ('arquivos', 'Arquivos', 'OneDrive'), ('notas', 'Notas', 'OneNote'), ('tarefas', 'Tarefas', 'To Do'), ('planos', 'Planos', 'Planner'), ('assistente', 'Assistente', 'Copilot'), ('listas', 'Listas', 'Lists'), ('quadro', 'Quadro', 'Whiteboard'), ('video', 'Vídeo', 'Clipchamp'), ('midia', 'Mídia', 'Stream'), ('blocos', 'Blocos', 'Loop'), ('estudio', 'Estúdio', 'Designer'), ('historias', 'Histórias', 'Sway')]
MARCA = {'existe': '[x]', 'parcial': '[~]', 'falta': '[ ]', '2fase': '2ª fase', 'inviavel': 'inviável', 'ia': 'IA, depois'}
E = list(MARCA); tot = collections.Counter(); linhas = []; decidir = []
for a, nome, orig in APPS:
    f = A / f'{a}.tsv'
    if not f.exists(): print(a, 'sem tabela'); continue
    n, er = confere(a)
    if er: print(a, len(er), 'erros; não gerado'); continue
    L = [[c.strip() for c in l.split('\t')] + [''] * 7 for l in f.read_text(encoding='utf8').splitlines() if l.strip()]
    t = sum(n.values()); tot.update(n); local = n['existe'] + n['parcial'] + n['falta']; pct = 100 * n['existe'] // local if local else 0
    velho = (D / f'{a}.md').read_text(encoding='utf8'); fim = re.search(r'## Autoavaliação[\s\S]*', velho); teste = re.search(r'^Teste: .*$', velho, re.M)
    o = [f'# {nome} (equivale ao {orig})', '', f'**{t} funções do original: {n["existe"]} existem, {n["parcial"]} em parte, {n["falta"]} faltam, {n["2fase"]} são 2ª fase, {n["inviavel"]} inviáveis e {n["ia"]} de IA ficam para depois, por decisão do dono.** Das que cabem numa máquina só, {pct}% estão prontas.', '', teste[0] if teste else '', '', '`[x]` existe, com teste do efeito · `[~]` em parte · `[ ]` falta · `2ª fase` só faz sentido em rede · `inviável` com motivo · `IA, depois` fora por decisão do dono', f'As provas no código e no teste estão em `auditoria/{a}.tsv`.', '']
    areas = {}
    for c in L: areas.setdefault(c[0], []).append(c)
    fontes = {}
    for ar, cs in areas.items():
        o.append(f'## {ar}')
        for c in cs:
            k = fontes.setdefault(c[4], len(fontes) + 1); o.append(f'- {MARCA[c[2]]} {c[1]}' + (f': {c[3]}' if c[3] and c[2] != 'existe' else '') + f' [{k}]')
            if c[2] == 'inviavel': decidir.append((nome, c[1], c[3]))
        o.append('')
    nota = int(100 * (n['existe'] + n['parcial'] / 2) / local) / 10 if local else 0; cauda = fim[0].rstrip() if fim else '## Autoavaliação'
    cauda = re.sub(r'^## Autoavaliação[^\n]*', f'## Autoavaliação: {nota}'.replace('.', ',') + '\nNota pela paridade medida: função pronta vale 1, em parte vale meio, sobre o que cabe numa máquina só. A nota de antes desta auditoria não media isso.', re.sub(r'\nNota pela paridade medida:[^\n]*', '', cauda), count=1)
    o += ['## Fontes'] + [f'{k}. {u}' for u, k in fontes.items()] + ['', cauda, '']
    (D / f'{a}.md').write_text('\n'.join(o), encoding='utf8', newline='\n')
    linhas.append(f'| {nome} | {orig} | {t} | {n["existe"]} | {n["parcial"]} | {n["falta"]} | {n["2fase"]} | {n["inviavel"]} | {n["ia"]} | {pct}% | {str(nota).replace(".", ",")} |'); print(a, t, dict(n), f'{pct}%')
T = sum(tot.values()); loc = tot['existe'] + tot['parcial'] + tot['falta']
o = ['# Paridade 1 pra 1 do grupo more', '', 'Feito a partir da documentação oficial, função por função. "Pronto" conta só as funções que cabem numa máquina só.', '', '| App | Original | Total | Existe | Parcial | Falta | 2ª fase | Inviável | IA, depois | Pronto | Nota |', '|---|---|---|---|---|---|---|---|---|---|---|'] + linhas
o += [f'| **Total** | | **{T}** | **{tot["existe"]}** | **{tot["parcial"]}** | **{tot["falta"]}** | **{tot["2fase"]}** | **{tot["inviavel"]}** | **{tot["ia"]}** | **{100 * tot["existe"] // loc if loc else 0}%** | |', '', 'A ordem da tabela é a ordem de construção: do mais usado para o menos usado.', '', '## Limites desta auditoria',
      '- O support.microsoft.com passou a recusar a leitura (erro 403) no meio do trabalho. Parte das fontes foi vista só no resumo da busca. Confira a página antes de construir algo que dependa de detalhe fino.',
      '- Não há página oficial que liste a faixa de cada app botão por botão: pode faltar alguma função pequena.',
      '- Estúdio está subcontado: a ajuda oficial quase não descreve o editor atual do Designer. Para fechar, alguém precisa olhar o original com uma conta.',
      '- O verificador garante que cada prova existe no código e no teste; se ela prova mesmo a função, só foi olhado por amostra.', '',
      '## Para o dono decidir', '',
      '- Decidido em 22/12/2026: Tarefas cobre o To Do de hoje e a nova visão "Minhas tarefas" do Planner; a IA fica para depois; o alvo é 100%, sem falta nem parcial.', '- **Aviso da Agenda com o app fechado:** só falta autorizar que o app rode em segundo plano junto com o Windows.', '- **Idioma da interface:** hoje a suíte inteira existe só em português; traduzir é decisão para todos os apps juntos.', '- **Funções abaixo:** aceitar a opção indicada, baixar o que falta ou deixar de fora.', '', '| App | Função | Motivo e opção |', '|---|---|---|'] + [f'| {x} | {y} | {z.replace("|", "/")} |' for x, y, z in decidir] + ['']
(D / 'PARIDADE.md').write_text('\n'.join(o), encoding='utf8', newline='\n'); print('total', T, dict(tot))
