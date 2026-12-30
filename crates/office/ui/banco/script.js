// Linguagem das macros: vem de ui/comum/vba.js, igual em todos os apps. Aqui só o jeito deste app.
import { maquina as motor } from './_c/vba.js'; import { liga } from './_c/fora.js';
export * from './_c/vba.js';
export const maquina = (mod, host, base) => motor(mod, liga(Object.assign(host, { binario: false })), base);
