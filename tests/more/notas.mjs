// Notas inteiro. As partes moram em tests/more/notas/. `notas.mjs <parte>` roda uma; `notas.mjs total` soma as já rodadas.
import { readdirSync } from 'node:fs'; import { teste } from './util.mjs';
const partes = {}; for (const f of readdirSync(new URL('./notas/', import.meta.url)).sort()) if (f !== 'base.mjs') Object.assign(partes, (await import('./notas/' + f)).default);
partes.trocar.completo = true; // .docx passa pelo app de texto, que só existe no programa inteiro
await teste('notas', partes, { allowErrors: ['/api/notas/secao_abrir'] }); // a senha errada é recusada de propósito
