# Bloco 8: segunda leva de defeitos achados pelas provas de 30/12. Aplicado uma vez à cópia de trabalho.
W='target/apcopia/crates/power/'
def ed(p, trocas):
    s=open(W+p,encoding='utf8',newline='').read()
    for a,b in trocas:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(W+p,'w',encoding='utf8',newline='').write(s)
ed('src/apps/motor.rs',[('(self.prop(i, "PageSize")?.num()? as usize).clamp(1, 2000)','match self.prop(i, "PageSize")?.num()? { x if x >= 1.0 => (x as usize).min(2000), _ => 100 }'),
 ("None => match PROPS_APP.iter().find(|x| x.0 == p)","None if p == \"SizeBreakpoints\" && self.app.doc[\"largura\"].as_f64().unwrap_or(1366.0) < self.app.doc[\"altura\"].as_f64().unwrap_or(768.0) => self.ev(&*padrao(\"[1200, 1800, 2400]\")?), None => match PROPS_APP.iter().find(|x| x.0 == p)")])
ed('ui/apps/pintor.js',[("for (const x of sec.querySelectorAll(':scope>.livre-c')) x.remove();","for (const x of f.no.querySelectorAll('.livre-c')) x.remove();")])
ed('ui/apps/classicos.js',[("dia(s).toLocaleDateString('pt-BR', { dateStyle: 'full' })","dia(s).toLocaleDateString(idi, { dateStyle: 'full' })")])
ed('ui/apps/pintor2.js',[("document.execCommand('styleWithCSS', false, true);","/* sublinhado vai como <u>: o estilo text-decoration não passa pela limpeza do HTML */ document.execCommand('styleWithCSS', false, cm !== 'underline');")])
ed('ui/apps/mesa.js',[("t.value = mostraF(N.atual(E().prop)); t.addEventListener('input'","t.value = N.barra()?.value ?? mostraF(N.atual(E().prop)); t.addEventListener('input'")])
ed('ui/apps/apps.js',[("if (e.key === 'Enter' && !e.shiftKey && !e.defaultPrevented) { e.preventDefault(); so.run('f_aplicar'); }","if (e.key === 'Enter' && !e.shiftKey && !e.defaultPrevented && !document.querySelector('.sugestoes')) { e.preventDefault(); so.run('f_aplicar'); }")])
s=open(W+'ui/apps/apps.css',encoding='utf8',newline='').read(); s+="\n.ct-deslizante input[type=range]:not(:disabled):hover::-webkit-slider-runnable-track{background:linear-gradient(to right,var(--vf-s,var(--vf,#6a2c91)) var(--pc,0%),var(--tf-s,var(--tf,#8a8886)) var(--pc,0%))}.ct-deslizante.em-pe input[type=range]:not(:disabled):hover::-webkit-slider-runnable-track{background:linear-gradient(to top,var(--vf-s,var(--vf,#6a2c91)) var(--pc,0%),var(--tf-s,var(--tf,#8a8886)) var(--pc,0%))}\n"; open(W+'ui/apps/apps.css','w',encoding='utf8',newline='').write(s)
