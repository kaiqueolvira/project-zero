// Agenda inteira. As partes moram em tests/more/agenda/. `agenda.mjs <parte>` roda uma; `agenda.mjs total` soma as já rodadas.
import { readdirSync } from 'node:fs'; import { teste } from './util.mjs';
const partes = {}; for (const f of readdirSync(new URL('./agenda/', import.meta.url)).sort()) if (f !== 'base.mjs') Object.assign(partes, (await import('./agenda/' + f)).default);
await teste('agenda', partes, { allowErrors: ['/api/agenda/conta_testar', '/api/agenda/pedido_decidir'] }); // a senha errada é e o sim dado a um pedido que mudou são recusados de propósito
