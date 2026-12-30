// Recalcula os totais do topo de docs/power/<app>.md a partir das linhas do inventário. Uso: node tests/power/totais.mjs dados
import { readFileSync, writeFileSync } from 'node:fs';
const ORD = ['[x]', '[~]', '[ ]', '2ª fase', 'inviável'], NOME = { '[x]': 'prontas e testadas', '[~]': 'parciais', '[ ]': 'faltam', '2ª fase': '2ª fase', inviável: 'inviáveis' };
for (const app of process.argv.slice(2)) {
  const f = new URL(`../../docs/power/${app}.md`, import.meta.url); let s = readFileSync(f, 'utf8'); const i = s.indexOf('<!--inventario-->'), j = s.indexOf('<!--/inventario-->'); if (i < 0 || j < 0) throw new Error(app + ': faltam os marcadores do inventário');
  const n = Object.fromEntries(ORD.map(k => [k, 0])), areas = []; for (const l of s.slice(i, j).split('\n')) { if (l.startsWith('## ')) areas.push([l.slice(3), Object.fromEntries(ORD.map(k => [k, 0]))]); const e = l.match(/^- (\[x\]|\[~\]|\[ \]|2ª fase|inviável) /)?.[1]; if (e) { n[e]++; areas.at(-1)[1][e]++; } else if (l.startsWith('- ')) throw new Error(`${app}: linha sem estado: ${l}`); }
  const t = Object.values(n).reduce((a, b) => a + b, 0), topo = `**${t} funções: ` + ORD.map(k => `${n[k]} ${NOME[k]}`).join(' · ') + '**\n\n| Área | ' + ORD.join(' | ') + ' |\n|---|' + ORD.map(() => '--:|').join('') + '\n' + areas.map(([a, v]) => `| ${a} | ${ORD.map(k => v[k] || '').join(' | ')} |`).join('\n');
  s = s.replace(/<!--totais-->[\s\S]*?<!--\/totais-->/, () => `<!--totais-->\n${topo}\n<!--/totais-->`); writeFileSync(f, s); console.log(`${app}: ${t} funções`, n);
}
