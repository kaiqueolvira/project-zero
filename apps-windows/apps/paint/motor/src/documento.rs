//! O documento: tela, cor de fundo e camadas, e a composição delas.

use crate::img::{BRANCO, NADA, sobre};
use crate::{Img, Px, Ret, por_linha, por_linha_area};

#[derive(Clone, Debug)]
pub struct Camada {
    pub id: u64,
    pub nome: String,
    pub visivel: bool,
    pub opacidade: u8,
    pub img: Img,
    /// Área mudada desde o último passo registrado no histórico.
    pub sujo: Ret,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fundo {
    pub cor: Px,
    pub visivel: bool,
}

#[derive(Clone, Debug)]
pub struct Doc {
    pub w: i32,
    pub h: i32,
    pub dpi: (f32, f32),
    pub fundo: Fundo,
    /// Da mais baixa para a mais alta.
    pub camadas: Vec<Camada>,
    pub ativa: usize,
    pub prox_id: u64,
}

impl Doc {
    pub fn novo(w: i32, h: i32) -> Doc {
        Doc::de_imagem(Img::nova(w, h, NADA), (96., 96.))
    }
    /// Imagem aberta vira a camada 1. Se ela tem transparência, o fundo começa escondido.
    pub fn de_imagem(img: Img, dpi: (f32, f32)) -> Doc {
        let vazia = img.px.iter().all(|p| p[3] == 0);
        let visivel = vazia || !img.tem_transparencia();
        let mut d = Doc {
            w: img.w,
            h: img.h,
            dpi,
            fundo: Fundo { cor: BRANCO, visivel },
            camadas: Vec::new(),
            ativa: 0,
            prox_id: 1,
        };
        d.insere(0, img, None);
        d
    }
    pub fn ret(&self) -> Ret {
        Ret::novo(0, 0, self.w, self.h)
    }
    pub fn insere(&mut self, pos: usize, img: Img, nome: Option<String>) {
        let nome = nome.unwrap_or_else(|| {
            let mut n = self.camadas.len() + 1;
            while self.camadas.iter().any(|c| c.nome == format!("Camada {n}")) {
                n += 1;
            }
            format!("Camada {n}")
        });
        let sujo = img.ret();
        self.camadas.insert(pos, Camada { id: self.prox_id, nome, visivel: true, opacidade: 255, img, sujo });
        self.prox_id += 1;
        self.ativa = pos;
    }
    pub fn camada(&self) -> &Camada {
        &self.camadas[self.ativa]
    }
    pub fn camada_mut(&mut self) -> &mut Camada {
        &mut self.camadas[self.ativa]
    }
    pub fn suja(&mut self, r: Ret) {
        let c = self.camada_mut();
        c.sujo = c.sujo.une(r.corta(c.img.ret()));
    }
    /// Troca a imagem de todas as camadas (todas têm sempre o tamanho da tela).
    pub fn todas(&mut self, f: impl Fn(&Img) -> Img) {
        for c in &mut self.camadas {
            c.img = f(&c.img);
            c.sujo = c.img.ret();
        }
        self.w = self.camadas[0].img.w;
        self.h = self.camadas[0].img.h;
    }
    /// Compõe a região `r` em `saida` (do tamanho da tela). `flut` é um pedaço solto
    /// (seleção, forma, texto) que ainda não foi gravado na camada ativa.
    pub fn compor(&self, saida: &mut Img, r: Ret, flut: Option<(&Img, i32, i32)>) {
        let r = r.corta(self.ret());
        if r.vazio() {
            return;
        }
        let w = self.w as usize;
        let ini = r.y0 as usize * w;
        let base = if self.fundo.visivel { self.fundo.cor } else { NADA };
        let vis: Vec<(usize, &Camada)> = self.camadas.iter().enumerate().filter(|(_, c)| c.visivel && c.opacidade > 0).collect();
        por_linha_area(&mut saida.px[ini..r.y1 as usize * w], w, r.area(), |dy, l| {
            let y = r.y0 + dy as i32;
            let l = &mut l[r.x0 as usize..r.x1 as usize];
            l.fill(base);
            for (i, c) in &vis {
                let de = c.img.linha(y, r.x0, r.x1);
                let f = flut.filter(|(o, _, fy)| *i == self.ativa && y >= *fy && y < fy + o.h);
                let Some((o, fx, fy)) = f else {
                    for (d, s) in l.iter_mut().zip(de) {
                        *d = sobre(*d, *s, c.opacidade);
                    }
                    continue;
                };
                for (k, (d, s)) in l.iter_mut().zip(de).enumerate() {
                    let s = sobre(*s, o.em(r.x0 + k as i32 - fx, y - fy), 255);
                    *d = sobre(*d, s, c.opacidade);
                }
            }
        });
    }
    /// A imagem final, com todas as camadas visíveis.
    pub fn achatar(&self) -> Img {
        let mut s = Img::nova(self.w, self.h, NADA);
        self.compor(&mut s, self.ret(), None);
        s
    }
    /// Funde a camada `i` na de baixo, sem mudar o que se vê (se as duas estão visíveis).
    pub fn mescla_abaixo(&mut self, i: usize) -> bool {
        if i == 0 || i >= self.camadas.len() {
            return false;
        }
        let de = self.camadas.remove(i);
        let para = &mut self.camadas[i - 1];
        let (oa, ob) = (if para.visivel { para.opacidade } else { 0 }, if de.visivel { de.opacidade } else { 0 });
        let w = para.img.w as usize;
        por_linha(&mut para.img.px, w, |y, l| {
            for (d, s) in l.iter_mut().zip(de.img.linha(y as i32, 0, de.img.w)) {
                *d = sobre(sobre(NADA, *d, oa), *s, ob);
            }
        });
        para.visivel = true;
        para.opacidade = 255;
        para.sujo = para.img.ret();
        self.ativa = i - 1;
        true
    }
    /// Miniatura (com transparência) de uma imagem, cabendo em `w` × `h`.
    pub fn miniatura(img: &Img, w: i32, h: i32) -> Img {
        let k = (w as f32 / img.w as f32).min(h as f32 / img.h as f32);
        let (tw, th) = (((img.w as f32 * k) as i32).clamp(1, w), ((img.h as f32 * k) as i32).clamp(1, h));
        let mut n = Img::nova(tw, th, NADA);
        // Média de até 6 × 6 pontos por pixel: rápido em imagem grande e sem serrilhado feio.
        for y in 0..th {
            for x in 0..tw {
                let (mut s, m) = ([0u32; 4], 6i64);
                for j in 0..m {
                    for i in 0..m {
                        let sx = ((x as i64 * m + i) * img.w as i64 / (tw as i64 * m)) as i32;
                        let sy = ((y as i64 * m + j) * img.h as i64 / (th as i64 * m)) as i32;
                        let p = img.em(sx, sy);
                        for c in 0..3 {
                            s[c] += p[c] as u32 * p[3] as u32;
                        }
                        s[3] += p[3] as u32;
                    }
                }
                if s[3] > 0 {
                    let c = |v: u32| (v / s[3]) as u8;
                    n.poe(x, y, [c(s[0]), c(s[1]), c(s[2]), (s[3] / 36) as u8]);
                }
            }
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::img::PRETO;

    #[test]
    fn camadas_e_opacidade() {
        let mut d = Doc::novo(4, 4);
        assert_eq!(d.achatar().em(0, 0), BRANCO);
        let r = d.ret();
        d.camadas[0].img.preenche(r, [255, 0, 0, 255]);
        d.insere(1, Img::nova(4, 4, PRETO), None);
        assert_eq!(d.camadas[1].nome, "Camada 2");
        assert_eq!(d.achatar().em(1, 1), PRETO);
        d.camadas[1].opacidade = 128;
        let p = d.achatar().em(1, 1);
        assert!((p[0] as i32 - 127).abs() <= 1 && p[1] == 0, "{p:?}");
        d.camadas[1].visivel = false;
        assert_eq!(d.achatar().em(1, 1), [255, 0, 0, 255]);
        d.camadas[0].visivel = false;
        d.fundo.visivel = false;
        assert_eq!(d.achatar().em(1, 1), NADA);
    }

    #[test]
    fn mesclar_nao_muda_o_que_se_ve() {
        let mut d = Doc::novo(3, 3);
        let r = d.ret();
        d.camadas[0].img.preenche(r, [200, 10, 10, 200]);
        d.insere(1, Img::nova(3, 3, [0, 90, 255, 150]), None);
        d.camadas[1].opacidade = 180;
        d.insere(2, Img::nova(3, 3, [0, 255, 0, 60]), None);
        let antes = d.achatar().em(1, 1);
        assert!(d.mescla_abaixo(1));
        assert_eq!(d.camadas.len(), 2);
        assert_eq!(d.ativa, 0);
        let depois = d.achatar().em(1, 1);
        for c in 0..4 {
            assert!((antes[c] as i32 - depois[c] as i32).abs() <= 2, "{antes:?} {depois:?}");
        }
        assert!(!d.mescla_abaixo(0));
    }

    #[test]
    fn flutuante_fica_na_camada_ativa_e_so_mexe_na_regiao() {
        let mut d = Doc::novo(10, 10);
        d.insere(1, Img::nova(10, 10, NADA), None);
        d.camadas[1].img.poe(3, 3, PRETO);
        d.ativa = 0;
        let f = Img::nova(4, 4, [0, 0, 255, 255]);
        let mut s = Img::nova(10, 10, [9, 9, 9, 9]);
        d.compor(&mut s, Ret::novo(2, 2, 3, 3), Some((&f, 2, 2)));
        assert_eq!(s.em(3, 3), PRETO); // a camada de cima cobre
        assert_eq!(s.em(2, 2), [0, 0, 255, 255]);
        assert_eq!(s.em(5, 5), [9, 9, 9, 9]); // fora da região pedida nada muda
    }

    #[test]
    fn imagem_transparente_esconde_o_fundo() {
        assert!(Doc::de_imagem(Img::nova(2, 2, BRANCO), (96., 96.)).fundo.visivel);
        assert!(!Doc::de_imagem(Img { w: 2, h: 1, px: vec![BRANCO, NADA] }, (96., 96.)).fundo.visivel);
        assert_eq!((Doc::miniatura(&Img::nova(400, 200, PRETO), 40, 40).w, Doc::miniatura(&Img::nova(400, 200, PRETO), 40, 40).h), (40, 20));
    }
}
