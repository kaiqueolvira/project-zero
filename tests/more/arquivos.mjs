// Arquivos inteiro. As partes moram em tests/more/arquivos/. `arquivos.mjs <parte>` roda uma; `arquivos.mjs total` soma as já rodadas.
import { readdirSync } from 'node:fs'; import { teste } from './util.mjs';
const partes = {}; for (const f of readdirSync(new URL('./arquivos/', import.meta.url)).sort()) if (f !== 'base.mjs') Object.assign(partes, (await import('./arquivos/' + f)).default);
await teste('arquivos', partes);
