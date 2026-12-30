//! Área selecionada: retângulo ou máscara de forma livre.

use crate::img::NADA;
use crate::{Img, Ret};
use tiny_skia::{FillRule, Mask, PathBuilder, Transform};

#[derive(Clone, Debug, PartialEq)]
pub struct Selecao {
    pub ret: Ret,
    /// Sem máscara, o retângulo todo está selecionado.
    pub mask: Option<Vec<bool>>,
}

impl Selecao {
    pub fn de_ret(r: Ret, tela: Ret) -> Option<Selecao> {
        let r = r.corta(tela);
        (!r.vazio()).then_some(Selecao { ret: r, mask: None })
    }
    /// Laço: o interior do polígono fechado pelos pontos.
    pub fn de_pontos(pts: &[(f32, f32)], tela: Ret) -> Option<Selecao> {
        if pts.len() < 3 {
            return None;
        }
        let r = Ret::de_pontos(pts.iter().copied(), 0.).corta(tela);
        if r.vazio() {
            return None;
        }
        let mut b = PathBuilder::new();
        b.move_to(pts[0].0, pts[0].1);
        pts[1..].iter().for_each(|p| b.line_to(p.0, p.1));
        b.close();
        let mut m = Mask::new(r.w() as u32, r.h() as u32)?;
        m.fill_path(&b.finish()?, FillRule::EvenOdd, false, Transform::from_translate(-r.x0 as f32, -r.y0 as f32));
        Selecao { ret: r, mask: Some(m.data().iter().map(|v| *v > 127).collect()) }.apertada()
    }
    /// Encolhe a caixa até a máscara; `None` se ela ficou vazia.
    fn apertada(self) -> Option<Selecao> {
        let Some(m) = &self.mask else { return Some(self) };
        let w = self.ret.w();
        let mut r = Ret::VAZIO;
        for y in 0..self.ret.h() {
            let l = &m[(y * w) as usize..((y + 1) * w) as usize];
            if let (Some(a), Some(b)) = (l.iter().position(|v| *v), l.iter().rposition(|v| *v)) {
                r = r.une(Ret { x0: a as i32, y0: y, x1: b as i32 + 1, y1: y + 1 });
            }
        }
        if r.vazio() {
            return None;
        }
        let novo = r.desloca(self.ret.x0, self.ret.y0);
        let mask: Vec<bool> = (novo.y0..novo.y1).flat_map(|y| (novo.x0..novo.x1).map(move |x| (x, y))).map(|(x, y)| self.contem(x, y)).collect();
        let cheia = mask.iter().all(|v| *v);
        Some(Selecao { ret: novo, mask: (!cheia).then_some(mask) })
    }
    pub fn contem(&self, x: i32, y: i32) -> bool {
        self.ret.contem(x, y) && self.mask.as_ref().is_none_or(|m| m[((y - self.ret.y0) * self.ret.w() + x - self.ret.x0) as usize])
    }
    pub fn inverte(&self, tela: Ret) -> Option<Selecao> {
        let mask = (0..tela.h()).flat_map(|y| (0..tela.w()).map(move |x| (x, y))).map(|(x, y)| !self.contem(x, y)).collect();
        Selecao { ret: tela, mask: Some(mask) }.apertada()
    }
    /// Pixels selecionados, numa imagem do tamanho da caixa.
    pub fn extrai(&self, img: &Img) -> Img {
        let mut n = img.recorte(self.ret);
        if let Some(m) = &self.mask {
            n.px.iter_mut().zip(m).filter(|(_, v)| !**v).for_each(|(p, _)| *p = NADA);
        }
        n
    }
    /// Deixa a área selecionada transparente.
    pub fn limpa(&self, img: &mut Img) {
        for y in self.ret.y0..self.ret.y1 {
            for x in self.ret.x0..self.ret.x1 {
                if self.contem(x, y) {
                    img.poe(x, y, NADA);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::img::PRETO;
    const TELA: Ret = Ret { x0: 0, y0: 0, x1: 20, y1: 20 };

    #[test]
    fn retangulo_cortado_na_tela() {
        let s = Selecao::de_ret(Ret::novo(-5, -5, 10, 10), TELA).unwrap();
        assert_eq!(s.ret, Ret::novo(0, 0, 5, 5));
        assert!(Selecao::de_ret(Ret::novo(30, 30, 5, 5), TELA).is_none());
    }

    #[test]
    fn laco_e_inversao() {
        let s = Selecao::de_pontos(&[(2., 2.), (12., 2.), (2., 12.)], TELA).unwrap();
        assert!(s.contem(3, 3) && !s.contem(11, 11));
        let i = s.inverte(TELA).unwrap();
        for y in 0..20 {
            for x in 0..20 {
                assert_ne!(s.contem(x, y), i.contem(x, y));
            }
        }
        assert_eq!(i.inverte(TELA).unwrap(), s);
        assert!(Selecao { ret: TELA, mask: None }.inverte(TELA).is_none());
        assert!(Selecao::de_pontos(&[(2., 2.), (3., 3.)], TELA).is_none());
    }

    #[test]
    fn extrair_mais_limpar_nao_perde_pixel() {
        let img = Img::nova(20, 20, PRETO);
        let s = Selecao::de_pontos(&[(2., 2.), (15., 4.), (6., 17.)], TELA).unwrap();
        let p = s.extrai(&img);
        let mut furo = img.clone();
        s.limpa(&mut furo);
        assert!(furo != img);
        furo.sobrepoe(&p, s.ret.x0, s.ret.y0, 255);
        assert!(furo == img);
    }
}
