// Acervo de imagens, imagem por endereço e vídeo de site no documento; o endereço vai para o .docx.
import { parte, python } from './util.mjs'; import { testaAcervo } from './acervo.util.mjs'; import { join } from 'node:path';
await parte('texto', 'acervo', async c => {
  const { page, clicar, dlg, confere, espera, data, mcp } = c; await espera(() => window.__texto?.pronto); await page.locator('.ProseMirror').first().click(); await page.keyboard.type('Fotos');
  const imagens = () => page.evaluate(() => { const v = []; __texto.main().state.doc.descendants(n => { if (n.type.name === 'imagem') v.push({ alt: n.attrs.alt, link: n.marks.find(m => m.type.name === 'link')?.attrs.href }); }); return v; }); await testaAcervo(c, { imagens });
  await clicar('salvar-como'); await dlg({ nome: 'Com acervo' }); await espera(() => document.title === 'Com acervo'); const z = python(`import zipfile,re\nz=zipfile.ZipFile(sys.argv[1]);r=z.read('word/_rels/document.xml.rels').decode();d=z.read('word/document.xml').decode();i=re.search(r'Id="([^"]+)"[^>]*youtu\\.be|youtu\\.be[^>]*Id="([^"]+)"',r);k=i and (i.group(1) or i.group(2));print(json.dumps([k,bool(k) and bool(re.search(r'<w:hyperlink[^>]*r:id="'+k+r'"[^>]*>.*?<w:drawing',d,re.S) or re.search(r'hlinkClick[^>]*r:id="'+k+'"',d))]))`, join(data, 'texto', 'Com acervo.docx')); confere(z[0] && z[1], 'o endereço do vídeo está na imagem do .docx: ' + JSON.stringify(z));
  const a = JSON.stringify(await mcp.tool('abrir', { nome: 'Com acervo' })); confere(/dQw4w9WgXcQ/.test(a), 'e volta ao abrir');
});
