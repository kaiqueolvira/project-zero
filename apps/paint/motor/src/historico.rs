//! Desfazer/refazer por blocos de 128 px. Cada passo guarda só os blocos que mudaram (os outros
//! são compartilhados com o passo anterior), comprimidos. Passando do limite de memória, os
//! blocos dos passos mais velhos vão para um arquivo temporário: não há limite prático.

use crate::documento::{Camada, Doc, Fundo};
use crate::img::NADA;
use crate::{Img, Px, Ret};
use std::cell::Cell;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::sync::{Arc, Mutex};

pub const T: i32 = 128;

enum Dado {
    Mem(Box<[u8]>),
    Disco(u64, u32),
}
struct Bloco(Mutex<Dado>);

struct FotoCamada {
    id: u64,
    nome: String,
    visivel: bool,
    opacidade: u8,
    blocos: Vec<Arc<Bloco>>,
}

#[derive(Clone)]
struct Foto {
    serie: u64,
    w: i32,
    h: i32,
    dpi: (f32, f32),
    fundo: Fundo,
    ativa: usize,
    camadas: Vec<Arc<FotoCamada>>,
}

pub struct Historico {
    fotos: Vec<Foto>,
    atual: usize,
    serie: u64,
    salvo: u64,
    limite: usize,
    na_memoria: usize,
    disco: Option<File>,
    /// Um bloco guardado no disco não pôde ser lido de volta.
    falhou: Cell<bool>,
}

/// Compressão simples e rápida: trechos repetidos e trechos literais de pixels.
fn comprime(px: &[Px]) -> Box<[u8]> {
    let mut v = Vec::with_capacity(256);
    let mut i = 0;
    while i < px.len() {
        let mut n = 1;
        while i + n < px.len() && px[i + n] == px[i] && n < 0x7FFF {
            n += 1;
        }
        if n >= 3 {
            v.extend_from_slice(&(0x8000 | n as u16).to_le_bytes());
            v.extend_from_slice(&px[i]);
            i += n;
            continue;
        }
        let ini = i;
        while i < px.len() && i - ini < 0x7FFF {
            if i + 2 < px.len() && px[i] == px[i + 1] && px[i] == px[i + 2] {
                break;
            }
            i += 1;
        }
        v.extend_from_slice(&((i - ini) as u16).to_le_bytes());
        v.extend_from_slice(px[ini..i].as_flattened());
    }
    v.into_boxed_slice()
}

fn descomprime(b: &[u8], n: usize) -> Vec<Px> {
    let mut v = Vec::with_capacity(n);
    let mut i = 0;
    while i + 2 <= b.len() {
        let c = u16::from_le_bytes([b[i], b[i + 1]]);
        i += 2;
        if c & 0x8000 != 0 {
            v.resize(v.len() + (c & 0x7FFF) as usize, [b[i], b[i + 1], b[i + 2], b[i + 3]]);
            i += 4;
        } else {
            let fim = i + c as usize * 4;
            v.extend_from_slice(b[i..fim].as_chunks::<4>().0);
            i = fim;
        }
    }
    v
}

fn grade(w: i32, h: i32) -> (i32, i32) {
    ((w + T - 1) / T, (h + T - 1) / T)
}

fn ret_bloco(i: usize, w: i32, h: i32) -> Ret {
    let nx = grade(w, h).0 as usize;
    Ret::novo((i % nx) as i32 * T, (i / nx) as i32 * T, T, T).corta(Ret::novo(0, 0, w, h))
}

impl Historico {
    pub fn novo(doc: &mut Doc) -> Historico {
        Historico::com_limite(doc, 768 << 20)
    }
    pub fn com_limite(doc: &mut Doc, limite: usize) -> Historico {
        let mut h = Historico { fotos: Vec::new(), atual: 0, serie: 0, salvo: 1, limite, na_memoria: 0, disco: None, falhou: Cell::new(false) };
        h.registra(doc);
        h
    }

    fn foto(&mut self, doc: &mut Doc) -> Foto {
        let velha = self.fotos.get(self.atual).filter(|f| f.w == doc.w && f.h == doc.h).cloned();
        let n = { grade(doc.w, doc.h).0 * grade(doc.w, doc.h).1 } as usize;
        let mut camadas = Vec::with_capacity(doc.camadas.len());
        for c in &mut doc.camadas {
            let ant = velha.as_ref().and_then(|f| f.camadas.iter().find(|v| v.id == c.id));
            let mudou = |i: usize| ant.is_none() || !ret_bloco(i, doc.w, doc.h).corta(c.sujo).vazio();
            let lista: Vec<usize> = (0..n).filter(|i| mudou(*i)).collect();
            let img = &c.img;
            let mut novos: Vec<Option<Box<[u8]>>> = (0..lista.len()).map(|_| None).collect();
            crate::por_linha_n(&mut novos, lista.len() > 16, |k, s| {
                let r = ret_bloco(lista[k], doc.w, doc.h);
                *s = Some(comprime(&img.recorte(r).px));
            });
            let mut blocos = ant.map_or_else(Vec::new, |a| a.blocos.clone());
            let mut igual = ant.is_some();
            for (i, dado) in lista.into_iter().zip(novos) {
                let dado = dado.expect("bloco comprimido");
                if let Some(b) = blocos.get(i)
                    && matches!(&*b.0.lock().unwrap(), Dado::Mem(v) if **v == *dado)
                {
                    continue;
                }
                igual = false;
                self.na_memoria += dado.len();
                let b = Arc::new(Bloco(Mutex::new(Dado::Mem(dado))));
                if i < blocos.len() { blocos[i] = b } else { blocos.push(b) }
            }
            c.sujo = Ret::VAZIO;
            match ant {
                Some(a) if igual && a.nome == c.nome && a.visivel == c.visivel && a.opacidade == c.opacidade => camadas.push(a.clone()),
                _ => camadas.push(Arc::new(FotoCamada {
                    id: c.id,
                    nome: c.nome.clone(),
                    visivel: c.visivel,
                    opacidade: c.opacidade,
                    blocos,
                })),
            }
        }
        Foto { serie: 0, w: doc.w, h: doc.h, dpi: doc.dpi, fundo: doc.fundo, ativa: doc.ativa, camadas }
    }

    /// Guarda o estado atual como um passo novo. Devolve `false` se nada mudou de verdade.
    pub fn registra(&mut self, doc: &mut Doc) -> bool {
        let mut f = self.foto(doc);
        if let Some(a) = self.fotos.get_mut(self.atual) {
            let igual = (a.w, a.h, a.dpi, a.fundo) == (f.w, f.h, f.dpi, f.fundo)
                && a.camadas.len() == f.camadas.len()
                && a.camadas.iter().zip(&f.camadas).all(|(x, y)| Arc::ptr_eq(x, y));
            if igual {
                a.ativa = f.ativa; // trocar de camada não é um passo
                return false;
            }
        }
        self.serie += 1;
        f.serie = self.serie;
        if !self.fotos.is_empty() {
            self.fotos.truncate(self.atual + 1);
        }
        self.fotos.push(f);
        self.atual = self.fotos.len() - 1;
        if self.na_memoria > self.limite {
            self.recalcula_memoria();
            if self.na_memoria > self.limite {
                self.para_o_disco();
            }
        }
        true
    }

    fn blocos(&self) -> impl Iterator<Item = &Arc<Bloco>> {
        self.fotos.iter().flat_map(|f| f.camadas.iter().flat_map(|c| c.blocos.iter()))
    }

    fn recalcula_memoria(&mut self) {
        let mut vistos = std::collections::HashSet::new();
        self.na_memoria = self
            .blocos()
            .filter(|b| vistos.insert(Arc::as_ptr(b)))
            .map(|b| if let Dado::Mem(v) = &*b.0.lock().unwrap() { v.len() } else { 0 })
            .sum();
    }

    fn para_o_disco(&mut self) {
        if self.disco.is_none() {
            self.disco = arquivo_temporario().ok();
        }
        // Sem espaço ou sem permissão no disco, segue só na memória.
        let Some(mut arq) = self.disco.take() else { return };
        let Ok(mut pos) = arq.seek(SeekFrom::End(0)) else {
            self.disco = Some(arq);
            return;
        };
        let mut mem = self.na_memoria;
        for b in self.blocos() {
            if mem <= self.limite / 2 {
                break;
            }
            let mut d = b.0.lock().unwrap();
            if let Dado::Mem(v) = &*d {
                if arq.write_all(v).is_err() {
                    break;
                }
                let n = v.len();
                *d = Dado::Disco(pos, n as u32);
                pos += n as u64;
                mem -= n;
            }
        }
        self.na_memoria = mem;
        self.disco = Some(arq);
    }

    fn le(&self, b: &Bloco, r: Ret) -> Option<Img> {
        let n = r.area() as usize;
        let px = match &*b.0.lock().unwrap() {
            Dado::Mem(v) => descomprime(v, n),
            Dado::Disco(pos, tam) => {
                let mut arq = self.disco.as_ref()?;
                let mut v = vec![0; *tam as usize];
                arq.seek(SeekFrom::Start(*pos)).ok()?;
                arq.read_exact(&mut v).ok()?;
                descomprime(&v, n)
            }
        };
        (px.len() == n).then_some(Img { w: r.w(), h: r.h(), px })
    }

    /// Leva o documento ao passo `alvo`, decodificando só os blocos diferentes.
    fn aplica(&self, doc: &mut Doc, alvo: usize) -> Ret {
        let (f, agora) = (&self.fotos[alvo], &self.fotos[self.atual]);
        let mesmo_tam = doc.w == f.w && doc.h == f.h && agora.w == f.w && agora.h == f.h;
        let estrutura = !mesmo_tam
            || doc.fundo != f.fundo
            || doc.camadas.len() != f.camadas.len()
            || doc.camadas.iter().zip(&f.camadas).any(|(a, b)| a.id != b.id || a.visivel != b.visivel || a.opacidade != b.opacidade);
        let mut mudou = if estrutura { doc.ret().une(Ret::novo(0, 0, f.w, f.h)) } else { Ret::VAZIO };
        let mut velhas = std::mem::take(&mut doc.camadas);
        for fc in &f.camadas {
            let ant = agora.camadas.iter().find(|c| c.id == fc.id).filter(|_| mesmo_tam);
            let achou = velhas.iter().position(|c| c.id == fc.id && c.img.w == f.w && c.img.h == f.h).filter(|_| ant.is_some());
            let (mut img, sujo) = match achou {
                Some(i) => {
                    let v = velhas.swap_remove(i);
                    (v.img, v.sujo)
                }
                None => (Img::nova(f.w, f.h, NADA), Ret::novo(0, 0, f.w, f.h)),
            };
            for (i, b) in fc.blocos.iter().enumerate() {
                let r = ret_bloco(i, f.w, f.h);
                let igual = achou.is_some() && ant.is_some_and(|a| Arc::ptr_eq(&a.blocos[i], b)) && r.corta(sujo).vazio();
                if igual {
                    continue;
                }
                let p = self.le(b, r);
                self.falhou.set(self.falhou.get() || p.is_none());
                if let Some(p) = p {
                    for y in 0..p.h {
                        img.linha_mut(r.y0 + y, r.x0, r.x1).copy_from_slice(p.linha(y, 0, p.w));
                    }
                    mudou = mudou.une(r);
                }
            }
            doc.camadas.push(Camada {
                id: fc.id,
                nome: fc.nome.clone(),
                visivel: fc.visivel,
                opacidade: fc.opacidade,
                img,
                sujo: Ret::VAZIO,
            });
        }
        (doc.w, doc.h, doc.dpi, doc.fundo) = (f.w, f.h, f.dpi, f.fundo);
        doc.ativa = f.ativa.min(doc.camadas.len() - 1);
        mudou
    }

    /// Joga fora o que mudou desde o último passo registrado.
    pub fn restaura(&self, doc: &mut Doc) -> Ret {
        let ativa = doc.ativa;
        let r = self.aplica(doc, self.atual);
        doc.ativa = ativa.min(doc.camadas.len() - 1);
        r
    }
    /// `true` uma vez só, se o último desfazer não conseguiu ler parte da imagem.
    pub fn falhou(&self) -> bool {
        self.falhou.take()
    }
    pub fn pode_desfazer(&self) -> bool {
        self.atual > 0
    }
    pub fn pode_refazer(&self) -> bool {
        self.atual + 1 < self.fotos.len()
    }
    pub fn desfaz(&mut self, doc: &mut Doc) -> Option<Ret> {
        self.pode_desfazer().then(|| {
            let r = self.aplica(doc, self.atual - 1);
            self.atual -= 1;
            r
        })
    }
    pub fn refaz(&mut self, doc: &mut Doc) -> Option<Ret> {
        self.pode_refazer().then(|| {
            let r = self.aplica(doc, self.atual + 1);
            self.atual += 1;
            r
        })
    }
    pub fn marca_salvo(&mut self) {
        self.salvo = self.fotos[self.atual].serie;
    }
    pub fn mudou_desde_salvo(&self) -> bool {
        self.fotos[self.atual].serie != self.salvo
    }
    pub fn passos(&self) -> usize {
        self.fotos.len() - 1
    }
}

/// Arquivo que some sozinho quando o app fecha.
fn arquivo_temporario() -> std::io::Result<File> {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let nome = std::env::temp_dir().join(format!("maktub-paint-{}-{n}.tmp", std::process::id()));
    let mut o = File::options();
    o.read(true).write(true).create(true).truncate(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        o.custom_flags(0x0400_0000); // FILE_FLAG_DELETE_ON_CLOSE
    }
    o.open(nome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::img::PRETO;

    fn ruido(w: i32, h: i32, s: u32) -> Img {
        let mut v = s | 1;
        let mut i = Img::nova(w, h, NADA);
        for p in &mut i.px {
            v ^= v << 13;
            v ^= v >> 17;
            v ^= v << 5;
            *p = [v as u8, (v >> 8) as u8, (v >> 16) as u8, 255];
        }
        i
    }

    #[test]
    fn compressao_ida_e_volta() {
        for px in [vec![PRETO; 40000], ruido(100, 100, 3).px, vec![PRETO], [vec![NADA; 5], ruido(9, 1, 5).px, vec![PRETO; 4]].concat()] {
            assert_eq!(descomprime(&comprime(&px), px.len()), px);
        }
        assert!(comprime(&[PRETO; 16384]).len() < 10);
    }

    #[test]
    fn desfaz_e_refaz_exatamente() {
        let mut d = Doc::de_imagem(ruido(300, 200, 7), (96., 96.));
        let mut h = Historico::novo(&mut d);
        assert!(!h.mudou_desde_salvo() && !h.pode_desfazer());
        let mut estados = vec![d.clone()];
        for k in 0..12 {
            match k % 4 {
                0 => {
                    let r = Ret::novo(k * 9, k * 5, 40, 40);
                    d.camada_mut().img.preenche(r, [k as u8, 0, 9, 255]);
                    d.suja(r);
                }
                1 => d.insere(d.ativa + 1, ruido(d.w, d.h, k as u32), None),
                2 => d.todas(crate::transforma::gira90),
                _ => d.camada_mut().opacidade = 90 + k as u8,
            }
            assert!(h.registra(&mut d));
            estados.push(d.clone());
        }
        let igual = |a: &Doc, b: &Doc| {
            assert_eq!((a.w, a.h, a.ativa, a.camadas.len()), (b.w, b.h, b.ativa, b.camadas.len()));
            for (x, y) in a.camadas.iter().zip(&b.camadas) {
                assert!(x.img == y.img && x.opacidade == y.opacidade && x.id == y.id);
            }
        };
        for e in estados.iter().rev().skip(1) {
            h.desfaz(&mut d).unwrap();
            igual(&d, e);
        }
        assert!(h.desfaz(&mut d).is_none() && !h.mudou_desde_salvo());
        for e in &estados[1..] {
            h.refaz(&mut d).unwrap();
            igual(&d, e);
        }
        assert!(h.refaz(&mut d).is_none() && h.mudou_desde_salvo());
    }

    #[test]
    fn so_a_regiao_mudada() {
        let mut d = Doc::novo(1000, 1000);
        let mut h = Historico::novo(&mut d);
        let r = Ret::novo(300, 300, 10, 10);
        d.camada_mut().img.preenche(r, PRETO);
        d.suja(r);
        h.registra(&mut d);
        assert_eq!(h.desfaz(&mut d).unwrap(), Ret::novo(256, 256, T, T));
        // passo que não muda nada não conta
        d.suja(r);
        assert!(!h.registra(&mut d));
        // restaura joga fora o que não foi registrado
        d.camada_mut().img.preenche(r, PRETO);
        d.suja(r);
        assert_eq!(h.restaura(&mut d), Ret::novo(256, 256, T, T));
        assert_eq!(d.camada().img.em(305, 305), NADA);
    }

    #[test]
    fn passa_para_o_disco_e_volta() {
        let mut d = Doc::de_imagem(ruido(256, 256, 1), (96., 96.));
        let mut h = Historico::com_limite(&mut d, 600_000);
        let mut fotos = vec![d.camada().img.clone()];
        for k in 2..12 {
            // semente ímpar e diferente a cada passo: imagem igual não vira passo
            d.camada_mut().img = ruido(256, 256, 2 * k + 1);
            d.suja(Ret::novo(0, 0, 256, 256));
            h.registra(&mut d);
            fotos.push(d.camada().img.clone());
        }
        assert!(h.disco.is_some() && h.na_memoria <= 600_000);
        for f in fotos.iter().rev().skip(1) {
            h.desfaz(&mut d).unwrap();
            assert!(d.camada().img == *f);
        }
    }

    #[test]
    fn salvo_segue_o_passo() {
        let mut d = Doc::novo(10, 10);
        let mut h = Historico::novo(&mut d);
        d.camada_mut().img.poe(1, 1, PRETO);
        d.suja(d.ret());
        h.registra(&mut d);
        h.marca_salvo();
        h.desfaz(&mut d);
        assert!(h.mudou_desde_salvo());
        h.refaz(&mut d);
        assert!(!h.mudou_desde_salvo());
    }
}
