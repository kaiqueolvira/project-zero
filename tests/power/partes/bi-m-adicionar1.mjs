// Operações de coluna pela guia Adicionar Coluna, metade 1.
import { parte } from '../comum.mjs';
import { operacoes } from './bi-m-base.mjs';
await parte('bi', 'm-adicionar1', t => operacoes(t, 'ad_', 0));
