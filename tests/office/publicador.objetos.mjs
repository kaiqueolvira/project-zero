import { testaObjetos } from './cena.util.mjs'; import { pubP } from './publicador.util.mjs';
await pubP('objetos', testaObjetos, { w: 960, h: 540 });
