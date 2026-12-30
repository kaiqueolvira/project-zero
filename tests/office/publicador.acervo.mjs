// Acervo de imagens, imagem por endereço e vídeo de site.
import { cenaP } from './cena.util.mjs'; import { testaAcervo } from './acervo.util.mjs';
await cenaP('publicador', 'acervo', async c => { await c.limpa(); await testaAcervo(c, { imagens: () => c.M("O.filter(o => o.tipo === 'imagem').map(o => ({ alt: o.alt ?? o.nome, link: o.acao }))") }); });
