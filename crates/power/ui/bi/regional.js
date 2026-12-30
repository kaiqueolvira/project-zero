// Números e datas iguais para todo mundo que abre o relatório.
import { cmd, form } from './pw.js';
import { E } from './estado.js';
import { muda } from './bi.js';

const L = [['', 'Português (Brasil)'], ['pt-PT', 'Português (Portugal)'], ['en-US', 'Inglês (Estados Unidos)'], ['en-GB', 'Inglês (Reino Unido)'], ['es-ES', 'Espanhol'], ['fr-FR', 'Francês'], ['de-DE', 'Alemão'], ['it-IT', 'Italiano']].map(([value, label]) => ({ value, label }));
cmd('regional', 'Números e datas', 'local_language', async () => {
  const o = E.doc.opcoes ?? {}, r = await form({ titulo: 'Números e datas do relatório', campos: [{ nome: 'localidade', rotulo: 'Escrever como em', tipo: 'opcao', opcoes: L, valor: o.localidade ?? '', ajuda: 'Vale para todos os visuais e para quem lê, sem depender do computador.' }, { nome: 'escala', rotulo: 'Abreviar números grandes (12,9 mil)', tipo: 'check', valor: !o.sem_escala }] });
  if (r) await muda('opcoes_salvar', { opcoes: { localidade: r.localidade || null, sem_escala: r.escala ? null : true } });
}, { enabled: () => !!E.nome && !E.leitura });
