p='crates/more/ui/notas/lados.js'; t=open(p,encoding='utf8').read()
if 'aviso_foco' not in t:
    a="T(['ctrl+n', 'ctrl+alt+n'], 'nova_pagina');"; assert t.count(a)==1
    t=t.replace(a,"""// Leva o foco ao aviso da vez (gravação em curso ou a última mensagem); Esc devolve ao texto.
P('aviso_foco', 'Ir para o aviso', 'alert', () => { const de = document.activeElement, g = document.querySelector('.gravando:not([hidden]) button'), a = g ?? [...document.querySelectorAll('body>.toasts>.toast')].pop(); if (!a) return C.toast('Nenhum aviso agora'); if (!g) a.tabIndex = -1; a.focus(); a.addEventListener('keydown', e => { if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); (de?.isConnected ? de : document.querySelector('.tela .rico'))?.focus(); } }); });
"""+a+" T('ctrl+shift+w', 'aviso_foco');"); open(p,'w',encoding='utf8',newline='\n').write(t); print('ok')
