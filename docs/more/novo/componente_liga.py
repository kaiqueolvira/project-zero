"""Mostra componentes do app Blocos dentro do Notas e do Quadro. Rodar da raiz, depois de instalar os apps:
python -X utf8 docs/more/novo/componente_liga.py crates/more notas quadro [--testes]"""
import sys
D=sys.argv[1]+'/'; A=sys.argv[2:]
def ed(p,*tr):
    s=open(p,encoding='utf8').read()
    for a,b in tr:
        if b in s: continue
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(p,'w',encoding='utf8',newline='\n').write(s)
s=open(D+'src/base.rs',encoding='utf8').read()
if 'fn componentes_blocos' not in s:
    s=s.rstrip('\n')+'''

/// Componentes do app Blocos para mostrar em outro app. Sem `ids`, a lista; com `ids`, cada um em HTML já limpo.
pub fn componentes_blocos() -> Cmd { cmd("componentes_blocos", "Componentes do app Blocos para mostrar aqui. Com 'ids', devolve cada um em HTML", json!({"ids":{"type":"array","items":{"type":"string"}}}), &[], false, |_, a| { if !a["ids"].is_array() { return so_core::outro_app("blocos", "componentes", &json!({})) } Ok(json!(linhas(a, "ids").iter().take(200).filter_map(|i| { let k = so_core::outro_app("blocos", "componente_ver", &json!({"id":i})).ok()?; Some(json!({"id":k["id"],"titulo":k["titulo"],"html":sanear(txt(&k, "html"))})) }).collect::<Vec<_>>())) }) }
'''; open(D+'src/base.rs','w',encoding='utf8',newline='\n').write(s)
if 'notas' in A:
    ed(D+'src/notas_mais.rs',('    cmd("reunioes",','    componentes_blocos(),\n    cmd("reunioes",'))
    ed(D+'ui/notas/base.js',("rico.esquecer(); desenhar();\n","rico.esquecer(); desenhar(); S.vivos?.();\n"))
    ed(D+'ui/notas/arquivo.js',("P('reuniao', 'Detalhes da reunião'","""const corpoComp = k => `<p><b>${escH(k.titulo || 'Componente')}</b></p>${k.html}`; S.vivos = async () => { const l = [...S.tela.querySelectorAll('[data-tipo="componente"]')], pag = S.pag?.id; if (!l.length) return; const r = await call('componentes_blocos', { ids: [...new Set(l.map(e => e.dataset.id))] }).catch(() => []); if (S.pag?.id !== pag) return; for (const e of l) { const k = r.find(k => k.id === e.dataset.id), t = document.createElement('div'); if (!k || e.contains(document.activeElement)) continue; t.innerHTML = corpoComp(k); if (t.innerHTML !== e.innerHTML) { e.replaceChildren(...t.childNodes); sujo(e); } } };
  P('componente', 'Componente do Blocos', 'puzzle_piece', async () => { await garantirTexto(); const v = rico.marca(), l = await call('componentes_blocos'); if (!l.length) throw new Error('o app Blocos ainda não tem componentes'); const r = await dialog({ title: 'Componente do Blocos', ok: 'Inserir', body: el('p', { class: 'fg2' }, 'Aparece aqui e se atualiza ao abrir a página. Para mudar, use o app Blocos.'), fields: [{ name: 'id', label: 'Componente', options: l.map(k => ({ value: k.id, label: k.titulo || k.tipo })) }] }); if (!r) return; const [k] = await call('componentes_blocos', { ids: [r.id] }); v(); rico.inserir(`<div data-tipo="componente" data-id="${escH(k.id)}">${corpoComp(k)}</div><p><br></p>`); });
  P('reuniao', 'Detalhes da reunião'"""))
    ed(D+'ui/notas/index.html',("'reuniao']","'reuniao', 'componente']"))
if 'quadro' in A:
    ed(D+'src/quadro.rs',('cmds.extend(Q::cmds());','cmds.extend(Q::cmds()); cmds.push(componentes_blocos());'),('("preso", 40)]','("preso", 40), ("comp", 40)]'))
    ed(D+'ui/quadro/mais.js',("  R('abrir_link', 'Abrir link'","""  const textoComp = k => { const d = document.createElement('template'); d.innerHTML = k.html; const l = []; for (const e of d.content.querySelectorAll('li,tr,p,h1,h2,h3,h4,h5,h6,div')) { if (e.tagName === 'DIV' && e.querySelector('li,tr,p,h1,h2,h3,div')) continue; if (e.closest('tr') && e.tagName !== 'TR') continue; const t = e.tagName === 'TR' ? [...e.children].map(c => c.textContent.trim()).join(' | ') : (e.tagName === 'LI' ? '• ' : '') + [...e.childNodes].filter(n => !['UL', 'OL'].includes(n.nodeName)).map(n => n.textContent).join('').trim(); if (t.trim()) l.push(t); } return (k.titulo || 'Componente') + '\\n' + (l.join('\\n') || d.content.textContent.trim()); };
  /** Ao abrir o quadro, cada componente do Blocos mostra o que ele tem agora. */
  X.vivos = async () => { const q = K.Q?.id, l = (K.Q?.objetos ?? []).filter(o => o.comp); if (!l.length || K.Q.leitura) return; const r = await call('componentes_blocos', { ids: [...new Set(l.map(o => o.comp))] }).catch(() => []), m = l.map(o => [o, r.find(k => k.id === o.comp)]).filter(([o, k]) => k && textoComp(k) !== o.texto); if (m.length && K.Q?.id === q) await grava(m.map(([o, k]) => ({ id: o.id, texto: textoComp(k) }))); };
  R('componente', 'Componente do Blocos', 'puzzle_piece', async () => { const l = await call('componentes_blocos'); if (!l.length) throw new Error('o app Blocos ainda não tem componentes'); const r = await dialog({ title: 'Componente do Blocos', ok: 'Pôr no quadro', body: el('p', { class: 'fg2' }, 'Aparece aqui e se atualiza ao abrir o quadro. Para mudar, use o app Blocos.'), fields: [{ name: 'id', label: 'Componente', options: l.map(k => ({ value: k.id, label: k.titulo || k.tipo })) }] }); if (!r) return; const [k] = await call('componentes_blocos', { ids: [r.id] }), t = textoComp(k), [x, y] = centro(), h = Math.max(120, 44 + t.split('\\n').length * 24); await criar({ tipo: 'forma', forma: 'retangulo', comp: k.id, texto: t, alinhar: 'esquerda', cor: '#ffffff', linha: '#8a8a8a', x: r1(x - 160), y: r1(y - h / 2), w: 320, h }); }, NE);
  R('abrir_link', 'Abrir link'"""))
    ed(D+'ui/quadro/index.html',("await carregar(); if (Q) { ferramenta('selecionar'); enquadrar(); } };","await carregar(); if (Q) { ferramenta('selecionar'); enquadrar(); X.vivos?.(); } };"),("items: ['imagem', 'camera', 'documento', 'link']","items: ['imagem', 'camera', 'documento', 'link', 'componente']"))
if '--testes' in A:
    if 'notas' in A: ed('tests/more/notas/rprovas.mjs',("  r_copia:","""  r_componente: async x => { const { page, vai, dlg, mcpDe } = x, k = await prep(x, '<p>um</p>', 'Com componente'), b = await mcpDe('blocos'); try { const q = await b.tool('componente_criar', { tipo: 'tarefas', titulo: 'Compras', dados: { itens: [{ texto: 'Pão' }] } }), id = q.id ?? q.componente?.id; await k.fim(); await vai('componente'); await dlg({ id }); const e = page.locator('.tela [data-tipo=componente]'); await e.getByText('Pão').waitFor(); await b.tool('componente_gravar', { id, dados: { itens: [{ texto: 'Leite' }] } }); await page.reload(); await k.pronto(); await e.getByText('Leite').waitFor(); igual(await e.getByText('Pão').count(), 0, 'componente atualizado na nota'); } finally { b.close?.(); } },
  r_copia:"""))
print('componentes ligados em',D,A)
