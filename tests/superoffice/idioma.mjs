// Agenda em inglês, sem janela e com dados temporários: percorre abas, menus e janelas, cobra que não sobre português e que o texto da pessoa não mude.
// Uso: node tests/superoffice/idioma.mjs [exe] [pasta com so.js, idioma.js e agenda.en.json, para provar um rascunho]
import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
const exe = process.argv[2] ?? 'target/superoffice/release/superoffice.exe', ras = process.argv[3], data = mkdtempSync(join(tmpdir(), 'so-')), out = 'tests/superoffice/saida-idioma', falhas = []; mkdirSync(out, { recursive: true }); let br, pt = false;
const srv = spawn(exe, ['serve', '--data', data], { windowsHide: true, stdio: ['pipe', 'pipe', 'inherit'] }), t0 = Date.now(), sobra = new Map(), vistos = new Set(), emPt = new Set(), onde = new Map();
// Nomes que a pessoa pode dar e que também são palavras do programa: têm de ficar iguais.
// Comando de linha acionado sem linha, vozes do Windows e endereços não são texto de interface; nem "No ..." em inglês.
const NADA = /cannot read|is not a function|not iterable|\((Brazil|United States)\)$|^dc=|^(festa )?<?[ab]@exemplo|^Folder: |^festa$/i;
const DELA = ['Excluir', 'Semana', 'Reunião', 'Relatório de vendas', 'Evento criado: festa'];
const IGUAL = new Set(JSON.parse(readFileSync(new URL('./idioma-iguais.json', import.meta.url))));
const PT = /[ãõçáéíóúâêôà]|\b(de|da|dos|das|para|não|sem|uma?|os|em|na|por|ao|que|esta|este|abrir|novo|nova|salvar|excluir|editar|copiar|mostrar|todos|hoje|nome|pasta|hora|dia|dias|mensagem|assunto|não)\b/i;
try {
  const url = await new Promise((ok, no) => { srv.stdout.once('data', d => ok(String(d).trim())); srv.once('error', no); srv.once('exit', c => no(new Error('saiu ' + c))); });
  br = await chromium.launch({ channel: 'msedge', headless: true });
  const abre = async () => { const c = await br.newContext({ viewport: { width: 1280, height: 800 }, acceptDownloads: true }), p = await c.newPage(); p.setDefaultTimeout(15000); p.er = []; p.on('pageerror', e => p.er.push(e.message)); p.on('filechooser', () => {});
    if (ras) for (const [u, f, t] of [['/shared/so.js', 'so.js', 'text/javascript'], ['/shared/idioma.js', 'idioma.js', 'text/javascript'], ['/shared/idiomas/agenda.en.json', 'agenda.en.json', 'application/json']]) await p.route('**' + u, r => r.fulfill({ body: readFileSync(join(ras, f)), contentType: t + '; charset=utf-8' }));
    await p.goto(url + '/agenda/'); await p.locator('.titlebar').waitFor(); await p.waitForLoadState('networkidle'); return p; };
  let p = await abre(); const api = (c, a) => p.evaluate(async ([c, a]) => (await import('/shared/so.js')).call(c, a), [c, a]);
  // Troca pelo caminho da pessoa: Preferências.
  await p.locator('.titlebar [title="Preferências"]').click(); await p.locator('dialog [name=_idioma]').selectOption('en'); const nav = p.waitForEvent('framenavigated'); await p.locator('dialog .primary').click(); await nav; await p.locator('.titlebar').waitFor(); await p.waitForLoadState('networkidle');
  await p.waitForFunction(() => document.documentElement.lang === 'en-US');
  const { hoje } = await p.evaluate(() => ({ hoje: new Date(Date.now() - new Date().getTimezoneOffset() * 6e4).toISOString().slice(0, 10) })); const semeou = [];
  const eml = n => Buffer.from(`From: ${n} <a@exemplo.com>\r\nTo: b@exemplo.com\r\nSubject: ${n}\r\nDate: ${new Date().toUTCString()}\r\nMIME-Version: 1.0\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<p>${n}</p>`).toString('base64');
  for (const [i, n] of DELA.entries()) for (const [c, a] of [['evento_gravar', { titulo: n, inicio: `${hoje}T${10 + i}:00`, fim: `${hoje}T${10 + i}:30`, lembrete: null }], ['contato_gravar', { nome: n }], ['nota_gravar', { html: `<p>${n}</p>` }], ['email_importar', { nome: 'a.eml', base64: eml(n) }]]) try { await api(c, a); semeou.push(c); } catch (e) { falhas.push('não criou ' + c + ': ' + e.message.slice(0, 90)); }
  console.log([...new Set(semeou)].join(' | ')); await p.reload(); await p.waitForLoadState('networkidle');
  const olha = async (p, lugar) => { for (const s of await p.evaluate(() => { const r = [], F = 'textarea,script,style,iframe,[contenteditable]:not([contenteditable=false]),kbd'; const w = document.createTreeWalker(document.body, 5); for (let n; (n = w.nextNode());) { const e = n.nodeType === 3 ? n.parentElement : n; if (!e || e.closest(F)) continue; if (n.nodeType === 3) { if (n.data.trim()) r.push(n.data.trim()); } else for (const k of ['title', 'aria-label', 'placeholder']) if (e.getAttribute(k)) r.push(e.getAttribute(k).trim()); } return r; })) { if (pt) { emPt.add(s); continue; } vistos.add(s); if (!onde.has(s)) onde.set(s, lugar); if (PT.test(s) && !DELA.some(d => s.includes(d)) && !IGUAL.has(s) && !NADA.test(s)) sobra.set(s, lugar); } };
  const abas = await p.locator('.tabs .tab').count(), ids = await p.evaluate(() => [...__so.cmds].map(([i, c]) => i)); await p.context().close();
  // Quatro páginas ao mesmo tempo, cada uma com uma fatia dos comandos.
  // Primeiro em português, depois em inglês: texto igual nas duas passadas é texto que ficou sem tradução.
  for (pt of [true, false]) { p = await abre(); await p.evaluate(async i => (await import('/shared/so.js')).config.gravar('_idioma', i), pt ? 'pt' : 'en'); await p.context().close();
  await Promise.all([0, 1, 2, 3].map(async k => { let p = await abre(); await olha(p, 'início');
    for (let a = k; a < abas; a += 4) { await p.locator('.tabs .tab').nth(a).click(); await p.waitForTimeout(250); await olha(p, 'aba ' + a); if (!pt) await p.screenshot({ path: `${out}/aba-${a}.png` }); }
    for (const id of ids.filter((_, i) => i % 4 === k)) { if (Date.now() - t0 > 280000) { falhas.push('passou de 4 minutos'); break; }
      try { await p.evaluate(async i => { const so = await import('/shared/so.js'); Promise.resolve(so.run(i, new MouseEvent('click', { clientX: 300, clientY: 200 }))).catch(() => {}); }, id); await p.waitForTimeout(120); await olha(p, id);
        for (let n = 0; n < 3 && await p.locator('dialog[open]').count(); n++) { await p.keyboard.press('Escape'); await p.waitForTimeout(40); } } catch (e) { if (/closed|crash/i.test(e.message)) throw e; await p.context().close().catch(() => {}); p = await abre(); } }
    if (p.er.length) falhas.push('erros na página: ' + [...new Set(p.er)].slice(0, 4).join(' | ')); await p.context().close(); }));
  }
  for (const s of vistos) if (emPt.has(s) && /\p{L}{3}/u.test(s) && !DELA.some(d => s.includes(d)) && !IGUAL.has(s) && !NADA.test(s)) sobra.set(s, onde.get(s));
  // O que é da pessoa continua como ela escreveu, na tela e no disco.
  p = await abre(); await p.locator('.tabs .tab').nth(1).click(); await p.waitForTimeout(500); await p.screenshot({ path: out + '/calendario.png' }); const corpo = await p.evaluate(() => document.body.innerText); for (const d of DELA) if (!corpo.includes(d)) falhas.push('texto da pessoa sumiu ou mudou no calendário: ' + d);
  await p.locator('.tabs .tab').first().click(); await p.locator('.msg').first().click(); await p.waitForTimeout(500); await p.screenshot({ path: out + '/leitura.png' }); await p.locator('.titlebar [title="Preferences"]').click(); await p.locator('dialog [name=_idioma]').selectOption('pt'); const v2 = p.waitForEvent('framenavigated'); await p.locator('dialog .primary').click(); await v2; await p.waitForLoadState('networkidle'); if (!(await p.evaluate(() => document.querySelector('.tabs').innerText)).includes('Calendário')) falhas.push('não voltou para o português'); await p.context().close();
} catch (e) { falhas.push(e.message.slice(0, 400)); }
finally { await br?.close(); srv.stdin.end(); await new Promise(r => srv.exitCode !== null ? r() : srv.once('exit', r)); rmSync(data, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 }); }
writeFileSync(out + '/sobra.json', JSON.stringify([...sobra], null, 0).replaceAll('],[', '],\n['));
if (sobra.size) falhas.push(`${sobra.size} textos ainda em português (lista em ${out}/sobra.json)`);
console.log(`${vistos.size} textos vistos, ${((Date.now() - t0) / 1000).toFixed(0)}s`); console.log(falhas.length ? 'FALHOU\n' + falhas.join('\n') : 'TUDO OK'); process.exitCode = falhas.length ? 1 : 0;
