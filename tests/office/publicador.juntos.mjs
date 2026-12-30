// Edição ao mesmo tempo por pasta partilhada.
import { cenaP } from './cena.util.mjs'; import { testaJuntos } from './juntos.util.mjs';
await cenaP('publicador', 'juntos', c => testaJuntos(c, { app: 'publicador', ext: 'publi', pags: 'paginas' }));
