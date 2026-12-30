// Altura da faixa em todas as guias, trocando, voltando e recarregando: nunca passa do normal e a página não pula.
import { parte } from './util.mjs'; import { testaFaixa } from './faixa.util.mjs';
await parte('publicador', 'faixa', testaFaixa);
