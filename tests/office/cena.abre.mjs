// Abre cada app da cena e mostra o erro de carga, se houver (diagnóstico rápido antes das partes).
import { testApp } from '../harness.mjs';
for (const app of process.argv.slice(2).length ? process.argv.slice(2) : ['diagramas', 'publicador', 'slides']) {
  const errs = []; await testApp('office', app, async ({ page, shot }) => { page.on('pageerror', e => errs.push(e.stack)); await page.reload(); let ok = true; await page.waitForFunction(a => window['__' + a]?.pronto, app, { timeout: 8000 }).catch(() => { ok = false; }); await shot('abre'); console.log(app, ok ? 'ABRIU' : 'NÃO ABRIU', errs.join('\n')); }, { skip: new Proxy({}, { get: () => 'abre', ownKeys: () => [] }) });
}
