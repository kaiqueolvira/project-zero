// Arquivos de vídeo pequenos e válidos em formatos antigos, feitos aqui (sem baixar nada): AVI com MJPEG, AVI com DivX (MPEG-4 parte 2), VOB com MPEG-2 e MKV.
const u32 = n => { const b = Buffer.alloc(4); b.writeUInt32LE(n >>> 0); return b; }, u16 = n => { const b = Buffer.alloc(2); b.writeUInt16LE(n & 0xffff); return b; };
const bloco = (id, ...p) => { const d = Buffer.concat(p); return Buffer.concat([Buffer.from(id), u32(d.length), d, Buffer.alloc(d.length % 2)]); }, lista = (tp, ...p) => bloco('LIST', Buffer.from(tp), ...p);
/** Junta quadros já comprimidos num AVI. */
export const avi = (quadros, w, h, fcc, fps = 25) => {
  const maior = Math.max(...quadros.map(q => q.length)), avih = Buffer.concat([1e6 / fps, maior * fps, 0, 0x10, quadros.length, 0, 1, maior, w, h, 0, 0, 0, 0].map(u32));
  const strh = Buffer.concat([Buffer.from('vids' + fcc), u32(0), u16(0), u16(0), u32(0), u32(1), u32(fps), u32(0), u32(quadros.length), u32(maior), u32(0xffffffff), u32(0), u16(0), u16(0), u16(w), u16(h)]);
  const strf = Buffer.concat([u32(40), u32(w), u32(h), u16(1), u16(24), Buffer.from(fcc), u32(w * h * 3), u32(0), u32(0), u32(0), u32(0)]);
  let pos = 4; const idx = quadros.map(q => { const e = Buffer.concat([Buffer.from('00dc'), u32(0x10), u32(pos), u32(q.length)]); pos += 8 + q.length + q.length % 2; return e; });
  return bloco('RIFF', Buffer.from('AVI '), lista('hdrl', bloco('avih', avih), lista('strl', bloco('strh', strh), bloco('strf', strf))), lista('movi', ...quadros.map(q => bloco('00dc', q))), bloco('idx1', ...idx));
};
/** Escritor de bits. */
class Bits {
  s = '';
  p(v, n) { this.s += (v >>> 0).toString(2).padStart(n, '0').slice(-n); return this; }
  c(t) { this.s += t; return this; }
  bytes(fim) { let t = this.s; if (fim === 'mp4v') { t += '0'; while (t.length % 8) t += '1'; } else while (t.length % 8) t += '0'; return Buffer.from(t.match(/.{8}/g).map(x => parseInt(x, 2))); }
}
const dif = (n, v) => { const a = Math.abs(v), t = a ? a.toString(2).length : 0; return [t, t ? (v > 0 ? v : v + 2 ** t - 1).toString(2).padStart(t, '0') : '']; };
const ycc = ([r, g, b]) => [16 + (65.5 * r + 128.6 * g + 25 * b) / 255, 128 + (-37.8 * r - 74.2 * g + 112 * b) / 255, 128 + (112 * r - 93.8 * g - 18.2 * b) / 255];
/** Quadro MPEG-4 parte 2 de uma cor só (só quadros-chave). */
export const divx = (w, h, cor, fps = 25) => {
  const L4 = ['011', '11', '10', '010', '001', '0001', '00001', '000001', '0000001'], C4 = ['11', '10', '01', '001', '0001', '00001', '000001', '0000001', '00000001'], Q = 4, [y, cb, cr] = ycc(cor), alvo = [y, cb, cr].map(Math.round), base = 1024 / 8;
  const vol = new Bits().p(0x000001b0, 32).p(1, 8).p(0x000001b5, 32).p(0, 1).p(1, 4).p(0, 1).bytes('mp4v');
  const v = new Bits().p(0x00000100, 32).p(0x00000120, 32).p(0, 1).p(1, 8).p(0, 1).p(1, 4).p(0, 1).p(0, 2).p(1, 1).p(fps, 16).p(1, 1).p(0, 1).p(1, 1).p(w, 13).p(1, 1).p(h, 13).p(1, 1).p(0, 1).p(1, 1).p(0, 1).p(0, 1).p(0, 1).p(1, 1).p(1, 1).p(0, 1).p(0, 1).bytes('mp4v');
  return n => { const b = new Bits().p(0x000001b6, 32).p(0, 2); for (let i = 0; i < (n && n % fps === 0 ? 1 : 0); i++) b.c('1'); b.c('0').c('1').p(n % fps, 5).c('1').c('1').p(0, 3).p(Q, 5);
    const N = Math.ceil(w / 16) * Math.ceil(h / 16); for (let m = 0; m < N; m++) { b.c('1').c('0').c('0011'); for (let k = 0; k < 6; k++) { const pri = m === 0 && (k === 0 || k > 3), c = k < 4 ? 0 : k - 3, [t, x] = dif(0, pri ? alvo[c] - base : 0); b.c((k < 4 ? L4 : C4)[t]).c(x); if (t > 8) b.c('1'); } }
    return Buffer.concat([...(n ? [] : [vol, v]), b.bytes('mp4v')]); };
};
/** VOB: fluxo de programa MPEG-2 com quadros-chave de uma cor só. */
export const vob = (w, h, cor, n, rate = 3, fps = 25) => {
  const L = ['100', '00', '01', '101', '110', '1110', '11110', '111110', '1111110'], C = ['00', '01', '10', '110', '1110', '11110', '111110', '1111110', '11111110'], alvo = ycc(cor).map(Math.round), qs = [];
  for (let i = 0; i < n; i++) {
    const p = []; if (i % 12 === 0) p.push(new Bits().p(0x1b3, 32).p(w, 12).p(h, 12).p(2, 4).p(rate, 4).p(7500, 18).p(1, 1).p(112, 10).p(0, 1).p(0, 1).p(0, 1).bytes(), new Bits().p(0x1b5, 32).p(1, 4).p(0x48, 8).p(1, 1).p(1, 2).p(0, 2).p(0, 2).p(0, 12).p(1, 1).p(0, 8).p(0, 1).p(0, 2).p(0, 5).bytes(), new Bits().p(0x1b8, 32).p(0, 1).p(0, 5).p(0, 6).p(1, 1).p(Math.floor(i / fps), 6).p(i % fps, 6).p(1, 1).p(0, 1).bytes());
    p.push(new Bits().p(0x100, 32).p(i % 12, 10).p(1, 3).p(0xffff, 16).p(0, 1).bytes(), new Bits().p(0x1b5, 32).p(8, 4).p(0xffff, 16).p(0, 2).p(3, 2).p(0, 1).p(1, 1).p(0, 1).p(0, 1).p(0, 1).p(0, 1).p(0, 1).p(1, 1).p(1, 1).p(0, 1).bytes());
    for (let l = 0; l < h / 16; l++) { const b = new Bits().p(0x101 + l, 32).p(4, 5).c('0'); for (let m = 0; m < w / 16; m++) { b.c('1').c('1'); for (let k = 0; k < 6; k++) { const c = k < 4 ? 0 : k - 3, [t, x] = dif(0, m === 0 && (k === 0 || k > 3) ? alvo[c] - 128 : 0); b.c((k < 4 ? L : C)[t]).c(x).c('10'); } } p.push(b.bytes()); }
    qs.push(Buffer.concat(p));
  }
  const marca = (pre, t) => new Bits().p(pre, 4).p(Math.floor(t / 2 ** 30) & 7, 3).p(1, 1).p(Math.floor(t / 2 ** 15) & 0x7fff, 15).p(1, 1).p(t & 0x7fff, 15).p(1, 1).bytes(), out = [];
  qs.forEach((q, i) => {
    const t = Math.round(i * 90000 / fps); out.push(new Bits().p(0x1ba, 32).p(1, 2).p(0, 3).p(1, 1).p(Math.floor(t / 2 ** 15) & 0x7fff, 15).p(1, 1).p(t & 0x7fff, 15).p(1, 1).p(0, 9).p(1, 1).p(25200, 22).p(3, 2).p(31, 5).p(0, 3).bytes());
    if (!i) out.push(new Bits().p(0x1bb, 32).p(9, 16).p(1, 1).p(25200, 22).p(1, 1).p(0, 6).p(0, 1).p(0, 1).p(0, 1).p(1, 1).p(1, 1).p(1, 5).p(0, 1).p(0x7f, 7).p(0xe0, 8).p(3, 2).p(1, 1).p(230, 13).bytes());
    for (let o = 0; o < q.length; o += 60000) { const d = q.subarray(o, o + 60000), cab = o ? Buffer.from([0x81, 0, 0]) : Buffer.concat([Buffer.from([0x81, 0x80, 5]), marca(2, t + 18000)]), n = d.length + cab.length; out.push(Buffer.from([0, 0, 1, 0xe0, n >> 8, n & 255]), cab, d); }
  });
  return Buffer.concat([...out, Buffer.from([0, 0, 1, 0xb9])]);
};
/** Troca o cabeçalho de um .webm pelo de Matroska: o resto do arquivo é igual nos dois formatos. */
export const mkv = b => { const i = b.indexOf(Buffer.from([0x18, 0x53, 0x80, 0x67])), e = (id, v) => Buffer.concat([Buffer.from(id), Buffer.from([0x80 | v.length]), v]), d = Buffer.concat([e([0x42, 0x86], Buffer.from([1])), e([0x42, 0xf7], Buffer.from([1])), e([0x42, 0xf2], Buffer.from([4])), e([0x42, 0xf3], Buffer.from([8])), e([0x42, 0x82], Buffer.from('matroska')), e([0x42, 0x87], Buffer.from([4])), e([0x42, 0x85], Buffer.from([2]))]); return Buffer.concat([Buffer.from([0x1a, 0x45, 0xdf, 0xa3, 0x80 | d.length]), d, b.subarray(i)]); };
