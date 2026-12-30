// Um navegador invisível só, um PNG por vez. Uso: node render.mjs trabalhos.json  → [{svg, png, size}]
import { chromium } from 'playwright-core';
import fs from 'node:fs';
const jobs = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const b = await chromium.launch({ channel: 'chrome', headless: true, args: ['--disable-gpu'] })
  .catch(() => chromium.launch({ channel: 'msedge', headless: true, args: ['--disable-gpu'] }));
try {
  const p = await b.newPage();
  for (const j of jobs) {
    await p.setViewportSize({ width: j.size, height: j.size });
    const d = fs.readFileSync(j.svg).toString('base64');
    await p.setContent(`<style>*{margin:0}body{background:transparent;overflow:hidden}img{display:block;width:${j.size}px;height:${j.size}px}</style><img src="data:image/svg+xml;base64,${d}">`);
    await p.evaluate(() => document.querySelector('img').decode());
    await p.screenshot({ path: j.png, omitBackground: true });
  }
} finally { await b.close(); }
