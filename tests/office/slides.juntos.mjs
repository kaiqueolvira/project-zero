// Edição ao mesmo tempo por pasta partilhada.
import { cenaP } from './cena.util.mjs'; import { testaJuntos } from './juntos.util.mjs';
await cenaP('slides', 'juntos', c => testaJuntos(c, { app: 'slides', ext: 'pptx', pags: 'slides' }));
