"""Leva o Aplicativos da cópia para um destino. Uso: leva.py <pasta do crate power de destino> [--faz]
Nos arquivos comuns só troca o combinado; cada troca exige achar o texto uma única vez e, se já foi feita, segue."""
import re, runpy, shutil, sys, os
AQUI = os.path.dirname(os.path.abspath(__file__)); RAIZ = os.path.abspath(AQUI + '/../../../..'); COPIA = RAIZ + '/target/apcopia/crates/power/'
dest = os.path.abspath(sys.argv[1]).replace('\\', '/') + '/'; faz = '--faz' in sys.argv
src = open(AQUI + '/a1.py', encoding='utf8').read().split("ed('src/apps/mod.rs'")[0].replace("B='C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/'", 'B=' + repr(dest))
ja = 'pub mod fxm;' in open(dest + 'src/lib.rs', encoding='utf8').read()
g = {'sys': sys}; novo = {}
if ja: print('comuns: já levados')
else:
    exec(src, g); novo = g['novo']
    def ed(p, *sub):
        s = novo.get(p) or open(dest + p, encoding='utf8', newline='').read()
        for a, b in sub:
            assert s.count(a) == 1, (p, s.count(a), a[:100]); s = s.replace(a, b)
        novo[p] = s
    ed('Cargo.toml', ('fancy-regex = "0.21"', 'fancy-regex = "0.21"\nrqrr = "0.10.1"'))
    ed('src/fx.rs', ('    /// Nomes lógicos das colunas com este nome de exibição.', '    /// Registros ligados a este por uma relação com este nome.\n    fn ligados(&mut self, _x: &X, _n: &str) -> Result<Option<X>> { Ok(None) }\n    /// Nomes lógicos das colunas com este nome de exibição.'),
       ('is_some() { return Ok(NADA) } bail!("o registro não tem', 'is_some() { return Ok(NADA) } if k == "IsSelected" || x.campo("_id").is_some() { if let Some(v) = self.h.ligados(x, k)? { return Ok(v) } } bail!("o registro não tem'))
    ed('src/bi/tabela.rs', ('n == n.trunc() && n.abs() < 1e15', 'n == n.trunc() && n.abs() < 9007199254740992.0'))
    ed('ui/dados/dados.js', ('(fora ? S.reg === reg0 : !reg0 || !!S.reg)', '(fora ? S.reg === reg0 && !reg0?.f?.sujo() : !reg0 || !!S.reg)'), ("import { visuaisDe } from './visuais.js';", "import { visuaisDe } from './visuais.js';\nimport { abreAplicativo } from './aplicativo.js';"), ('await aju.abre();', '// #app=<nome> executa o aplicativo orientado a modelo\nif (!await abreAplicativo({ S, tab, abrirT, irReg, sairOk, desenhar, carregar, rapido, lado, area, atividades: () => ESC.atividades() }).catch(e => { toast(\'Aplicativo: \' + e.message, \'error\'); return true; })) await aju.abre();'))
    ed('ui/dados/grade.js', ("export const opcoesDe = d => Object.fromEntries(OPCOES.map(([k, , p]) => [k, d?.grade?.[k] ?? p]));", "/** Dentro de um aplicativo de modelo a grade nasce simples, como no original: edição, agrupamento, totais, letras, páginas e cores são ligados tabela a tabela. */\nconst SIMPLES = ['editar', 'agrupar', 'totais', 'letras', 'paginas', 'cores'];\nexport const opcoesDe = d => { const ap = document.body.classList.contains('modo-app'); return Object.fromEntries(OPCOES.map(([k, , p]) => [k, d?.grade?.[k] ?? (ap && SIMPLES.includes(k) ? false : p)])); };"))
    ed('ui/dados/ajustes.js', (': !!fm?.salvar_auto;', ": !!(fm?.salvar_auto ?? document.body.classList.contains('modo-app'));"))
meus = ['src/fxm.rs', 'ui/dados/aplicativo.js', 'ui/dados/aplicativo.css'] + [d + '/' + f for d in ('src/apps', 'ui/apps') for f in sorted(os.listdir(COPIA + d))]
if faz:
    for p, t in novo.items(): open(dest + p, 'w', encoding='utf8', newline='').write(t)
    if dest.lower() != COPIA.replace('\\', '/').lower():
        for f in meus: shutil.copyfile(COPIA + f, dest + f)
print('comuns:', list(novo)); print('meus:', len(meus))
