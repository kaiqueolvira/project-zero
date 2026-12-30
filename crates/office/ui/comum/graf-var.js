// Variações de gráfico que são um tipo com uma opção ligada (mesma tabela de planilha/grafico.rs).
export const VARIA = { bolhas3d: { sub: 'bolhas', bolha3d: true }, superficieMalha: { sub: 'superficie', malha: true }, contorno: { sub: 'superficie', contorno: true }, contornoMalha: { sub: 'superficie', contorno: true, malha: true }, acoesVol: { sub: 'acoes', volume: true } };
const LIMPA = { bolha3d: null, malha: null, contorno: null, volume: null };
/** O que mudar no gráfico para ele virar o tipo pedido. */
export const vira = k => ({ ...LIMPA, ...(VARIA[k] ?? { sub: k }) });
/** O nome do tipo, contando a variação. */
export const tipoDe = g => Object.entries(VARIA).find(([, v]) => v.sub === g?.sub && ['bolha3d', 'malha', 'contorno', 'volume'].every(x => !!g[x] === !!v[x]))?.[0] ?? g?.sub;
export const FORMAS3D = [['', 'Caixa'], ['cilindro', 'Cilindro'], ['cone', 'Cone'], ['piramide', 'Pirâmide']];
