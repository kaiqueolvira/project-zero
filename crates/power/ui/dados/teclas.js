// Atalhos de teclado do Dados que valem na tela toda: regiões, avisos, formulário, datas, gráficos e editor de texto.
import * as so from '/shared/so.js';
import { $, $$, toast } from './pw.js';
const FOCAVEL = 'button:not([disabled]),a[href],input:not([disabled]),select:not([disabled]),textarea:not([disabled]),[contenteditable=true],[tabindex="0"]', visivel = n => !!n && n.getClientRects().length > 0;
const foca = n => { const a = !n ? null : n.matches(FOCAVEL) ? n : [...n.querySelectorAll(FOCAVEL)].find(visivel); if (a) a.focus(); else if (n) { n.tabIndex = -1; n.focus(); } return !!n; };
/** O vizinho na lista, dando a volta. */
const vizinho = (l, a, n) => l[((l.findIndex(x => x === a || x.contains(a)) + n) % l.length + l.length) % l.length];

export function teclasUI({ S }) {
  document.addEventListener('keydown', e => {
    if (e.defaultPrevented) return; const a = document.activeElement, d = $('dialog[open]'), k = e.key, usa = () => { e.preventDefault(); e.stopPropagation(); };
    // aviso, dica ou menu aberto
    if (k === 'F2' && !a.closest('td')) { const n = $$('.toasts .toast, .aj-dica, .menu').filter(visivel).at(-1); if (n) { usa(); foca(n); } return; }
    // regiões da página; num painel interativo, primeiro os fluxos
    if (k === 'F6' && e.ctrlKey && !d) { const f = $$('.fluxo').filter(visivel), l = f.length > 1 && a.closest('.fluxo') ? f : ['.tabs', '.ribbon', '.lado', '.meio', '.aj-painel', 'footer.status'].map(s => $(s)).filter(visivel); usa(); foca(vizinho(l, a, e.shiftKey ? -1 : 1)); return; }
    if (k === 'a' && e.ctrlKey && e.altKey) { const g = $('.barra.filtros'); if (visivel(g)) { usa(); foca(g); } return; }
    const rico = a.closest('.rico-cx');
    if (rico && e.altKey) {
      const ed = $('.rico', rico), barra = $('[role=toolbar]', rico);
      if (k === '0') { usa(); toast('Alt+1 editor, Alt+2 HTML, Alt+3 prévia, Alt+F10 barra, Alt+- recolhe a barra, Ctrl+B, I, U e Z'); return; }
      if (k === 'F10') { usa(); barra.hidden = false; foca(barra); return; }
      if (k === '-') { usa(); barra.hidden = !barra.hidden; return; }
      if (['1', '2', '3'].includes(k)) { usa(); rico.dispatchEvent(new CustomEvent('modo', { detail: { 1: 'editor', 2: 'html', 3: 'previa' }[k] })); return; }
      if (ed) return;
    }
    // lista de valores do filtro: setas, Home e End; Delete numa etiqueta tira o filtro
    if (a.matches('.multi input[type=checkbox]') && ['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(k)) { const l = [...a.closest('.multi').querySelectorAll('input')]; usa(); (k === 'Home' ? l[0] : k === 'End' ? l.at(-1) : vizinho(l, a, k === 'ArrowDown' ? 1 : -1)).focus(); return; }
    if (k === 'Delete' && a.matches('.chip-f')) { usa(); a.click(); foca($('.barra.filtros')); return; }
    if (d) return;
    if (S.reg && a.closest('.reg, .barra')) {
      if (k === 'Escape' && !$('.sugestoes, .menu')) { usa(); so.run('reg_fechar'); return; }
      if (k === 'Home' && e.ctrlKey) { usa(); foca($$('.reg [role=tab][aria-selected=true]').find(visivel) ?? $('.meio .barra')); return; }
    }
    // Enter e espaço abrem o calendário; Home e End vão ao primeiro e ao último dia do mês
    if (a.matches('.reg input[type=date], .reg input[type=datetime-local]') && !a.readOnly) {
      if (k === 'Enter' || k === ' ') { usa(); a.showPicker(); return; }
      if ((k === 'Home' || k === 'End') && a.value) { usa(); const [y, m] = a.value.split('-').map(Number), dia = k === 'Home' ? 1 : new Date(y, m, 0).getDate(); a.value = a.value.slice(0, 8) + String(dia).padStart(2, '0') + a.value.slice(10); a.dispatchEvent(new Event('input', { bubbles: true })); a.dispatchEvent(new Event('change', { bubbles: true })); return; }
    }
    // pontos do gráfico
    if (a.matches('.m[role=button]')) { const l = [...a.ownerSVGElement.querySelectorAll('.m[role=button]')], n = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[k]; if (n || k === 'Home' || k === 'End') { usa(); (n ? vizinho(l, a, n) : k === 'Home' ? l[0] : l.at(-1)).focus(); } }
  });
}
