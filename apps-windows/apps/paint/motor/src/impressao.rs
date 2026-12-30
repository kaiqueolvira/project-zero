//! Onde a imagem cai no papel (milímetros). A mesma conta serve para a prévia e para imprimir.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pagina {
    pub paisagem: bool,
    pub margem_h: f32,
    pub margem_v: f32,
    pub centro_h: bool,
    pub centro_v: bool,
    /// `None` ajusta a uma página; senão, porcentagem do tamanho real.
    pub escala: Option<f32>,
}

impl Default for Pagina {
    fn default() -> Self {
        Pagina { paisagem: false, margem_h: 19., margem_v: 19., centro_h: true, centro_v: false, escala: None }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leiaute {
    /// Área útil do papel: x, y, largura, altura.
    pub util: (f32, f32, f32, f32),
    /// Tamanho impresso da imagem e canto dela dentro da área útil (na primeira página).
    pub img: (f32, f32),
    pub canto: (f32, f32),
    pub colunas: i32,
    pub linhas: i32,
}

/// `papel` já na orientação escolhida.
pub fn leiaute(papel: (f32, f32), p: &Pagina, px: (i32, i32), dpi: (f32, f32)) -> Leiaute {
    let mh = p.margem_h.clamp(0., papel.0 / 2. - 5.);
    let mv = p.margem_v.clamp(0., papel.1 / 2. - 5.);
    let util = (mh, mv, papel.0 - 2. * mh, papel.1 - 2. * mv);
    let real = (px.0 as f32 / dpi.0.max(1.) * 25.4, px.1 as f32 / dpi.1.max(1.) * 25.4);
    let k = match p.escala {
        None => (util.2 / real.0).min(util.3 / real.1),
        Some(e) => e.clamp(1., 1000.) / 100.,
    };
    let img = (real.0 * k, real.1 * k);
    let paginas = |a: f32, b: f32| ((a / b - 0.001).ceil() as i32).clamp(1, 100);
    let (colunas, linhas) = (paginas(img.0, util.2), paginas(img.1, util.3));
    let folga = |centro: bool, n: i32, util: f32, img: f32| if centro && n == 1 { ((util - img) / 2.).max(0.) } else { 0. };
    Leiaute { util, img, canto: (folga(p.centro_h, colunas, util.2, img.0), folga(p.centro_v, linhas, util.3, img.1)), colunas, linhas }
}

#[cfg(test)]
mod tests {
    use super::*;
    const A4: (f32, f32) = (210., 297.);

    #[test]
    fn ajustar_cabe_e_centra() {
        let p = Pagina { margem_h: 10., margem_v: 10., centro_v: true, ..Default::default() };
        let l = leiaute(A4, &p, (4000, 2000), (96., 96.));
        assert!((l.img.0 - 190.).abs() < 0.01 && (l.img.1 - 95.).abs() < 0.01);
        assert_eq!((l.colunas, l.linhas), (1, 1));
        assert!((l.canto.1 - (277. - 95.) / 2.).abs() < 0.01);
    }

    #[test]
    fn tamanho_real_usa_dpi_e_varias_paginas() {
        let p = Pagina { margem_h: 5., margem_v: 5., escala: Some(100.), ..Default::default() };
        let l = leiaute(A4, &p, (960, 960), (96., 96.));
        assert!((l.img.0 - 254.).abs() < 0.01);
        assert_eq!((l.colunas, l.linhas), (2, 1));
        let l = leiaute(A4, &p, (960, 960), (960., 960.));
        assert!((l.img.0 - 25.4).abs() < 0.01 && l.colunas == 1);
        // margem absurda não vira área negativa
        assert!(leiaute(A4, &Pagina { margem_h: 900., ..p }, (10, 10), (96., 96.)).util.2 >= 9.);
    }
}
