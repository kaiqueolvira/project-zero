// Operações de coluna pela guia Adicionar Coluna, metade 2.
import { parte } from '../comum.mjs';
import { operacoes } from './bi-m-base.mjs';
await parte('bi', 'm-adicionar2', t => operacoes(t, 'ad_', 1));
