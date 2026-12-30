// Qualidade da imagem: cópias menores do vídeo, feitas nesta máquina, para tocar bem em computador fraco ou em pasta de rede lenta. O original nunca muda.
import * as C from './comum.js'; import { mp4, gravador, codificaSom } from './mp4.js';
const { el, call, dialog, toast } = C, ALT = [1080, 720, 480, 360, 240, 144];
const espera = (v, ev) => new Promise((ok, no) => { v.addEventListener(ev, ok, { once: true }); v.addEventListener('error', () => no(new Error('este vídeo não abre nesta máquina')), { once: true }); });
const som = async url => { let b; try { b = await new OfflineAudioContext(2, 48000, 48000).decodeAudioData(await (await fetch(url)).arrayBuffer()); } catch { return null; } const o = new OfflineAudioContext(2, Math.max(1, Math.ceil(b.duration * 48000)), 48000), f = o.createBufferSource(); f.buffer = b; f.connect(o.destination); f.start(); return codificaSom(await o.startRendering()); };
const menor = async (m, alt, passo, sai) => {
  const url = await C.urlAnexo(m.anexo), v = el('video', { src: url, muted: true, preload: 'auto' }); await espera(v, 'loadeddata'); if (!isFinite(v.duration)) { v.currentTime = 1e8; await espera(v, 'seeked'); }
  const e = alt / Math.min(v.videoWidth, v.videoHeight), W = Math.round(v.videoWidth * e / 2) * 2, H = Math.round(v.videoHeight * e / 2) * 2, fps = 24, cv = new OffscreenCanvas(W, H), g = cv.getContext('2d', { alpha: false }), en = await gravador(W, H, fps), N = Math.max(1, Math.round(v.duration * fps));
  try { for (let i = 0; i < N; i++) { if (sai.para) return null; const t = Math.min(i / fps + .0005, v.duration); if (Math.abs(v.currentTime - t) > .002) { v.currentTime = t; await espera(v, 'seeked'); } g.drawImage(v, 0, 0, W, H); await en.quadro(cv, i); passo((i + 1) / N * .9); } const am = await en.fim(); return mp4({ w: W, h: H, fps, ...am }, await som(url)); } finally { en.fecha(); v.removeAttribute('src'); v.load(); }
};
/** A escolha fica guardada: na próxima mídia, toca a cópia mais próxima do tamanho preferido. */
export const ligarQualidade = A => {
  const { R, NM, v } = A, vid = { enabled: () => A.M?.tipo === 'video' }, tem = () => A.M?.qualidades ?? [];
  const preferida = () => { const q = +(C.prefs.qualidade ?? 0); return q ? tem().find(k => k.alt === q) : null; };
  const troca = async k => { const t = v.currentTime, toca = !v.paused, r = v.playbackRate; v.src = await C.urlAnexo(k?.anexo ?? A.M.anexo); await espera(v, 'loadeddata'); v.playbackRate = r; v.currentTime = t; if (toca) await v.play(); };
  R('qualidade', 'Qualidade', 'video_clip_optimize', async alt => { await C.gravarPrefs({ qualidade: alt || 0 }); await troca(tem().find(k => k.alt === alt)); toast(alt ? `Tocando em ${alt}p` : 'Tocando o original'); }, vid);
  R('qualidade_nova', 'Fazer uma cópia mais leve', 'add', async () => {
    const m = A.M, base = Math.min(v.videoWidth, v.videoHeight) || Math.min(m.w, m.h), l = ALT.filter(a => a < base && !tem().some(k => k.alt === a)); if (!l.length) throw new Error('este vídeo já é pequeno ou já tem todas as cópias');
    const r = await dialog({ title: 'Cópia mais leve', ok: 'Fazer', body: el('p', {}, 'O original continua igual. A cópia serve para tocar melhor em computador fraco ou numa pasta de rede lenta.'), fields: [{ name: 'alt', label: 'Tamanho', options: l.map(a => ({ value: a, label: a + 'p' })) }] }); if (!r) return;
    const sai = { para: false }, p = el('progress', { max: 1, value: 0, 'aria-label': 'Fazendo a cópia', style: 'width:100%' }), d = dialog({ title: 'Fazendo a cópia', ok: 'Parar', cancel: null, body: p }), D = p.closest('dialog'); let pronto = false; d.then(() => { if (!pronto) sai.para = true; });
    try { const b = await menor(m, +r.alt, x => { p.value = x; }, sai); if (!b) return toast('Cópia cancelada'); const id = await C.enviar(new File([b], 'copia.mp4', { type: 'video/mp4' })); await call('qualidade_gravar', { id: m.id, alt: +r.alt, anexo: id }); } finally { pronto = true; D?.open && D.close(); }
    await A.carregar(); await C.direto('qualidade', +r.alt);
  }, vid);
  R('qualidade_excluir', 'Tirar as cópias leves', 'delete', async () => { await troca(null); await call('qualidade_excluir', { id: A.M.id }); await A.carregar(); toast('Cópias tiradas. O original continua aqui.'); }, { enabled: () => tem().length > 0 });
  return { preferida, sub: () => { const q = preferida(); return [{ id: 'qualidade', arg: 0, rotulo: 'Original', marcado: !q }, ...tem().slice().sort((a, b) => b.alt - a.alt).map(k => ({ id: 'qualidade', arg: k.alt, rotulo: k.alt + 'p', marcado: q === k })), '-', 'qualidade_nova', 'qualidade_excluir']; } };
};
