f='docs/more/novo/comum.js'; s=open(f,encoding='utf-8').read()
i=s.index("// A versão é lida ANTES"); j=s.index("// Comandos rodam um de cada vez")
s=s[:i]+r'''// Cada resposta traz a versão de antes e a de depois. A leitura principal vale pela de antes; a gravação daqui só avança quando
// partiu do que a tela já mostrava. Assim, mudança de fora que chegue no meio de uma gravação nunca passa despercebida.
let visto = null, ocupada = 0, principal = null; const minhas = new Map();
export const leituras = p => { principal = p; };
const pede = async (c, a) => { const r = await fetch(`/api/${window.SO.app}/${c}`, { method: 'POST', headers: { 'X-SO-Token': window.SO.token }, body: JSON.stringify(a ?? {}) }), v = await r.json(); if (!r.ok) throw new Error(v.error); return [v, r.headers.get('X-SO-Antes'), r.headers.get('X-SO-Rev')]; }, post = async (c, a) => (await pede(c, a))[0];
export const call = async (c, a) => {
  ocupada++; let v; try { let antes, dep; [v, antes, dep] = await pede(c, a); if (c === principal) { visto = antes; minhas.clear(); } else if (antes != null && antes !== dep) { minhas.set(antes, dep); while (minhas.has(visto)) { const n = minhas.get(visto); minhas.delete(visto); visto = n; } } } finally { ocupada--; }
  if (apertado) await new Promise(f => { soltos.push(f); setTimeout(f, 1500); }); return v;
};
'''+s[j:]
open(f,'w',encoding='utf-8',newline='\n').write(s)
