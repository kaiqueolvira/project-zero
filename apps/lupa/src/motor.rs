//! Contas da ampliação, sem tocar em nada do Windows: passos de zoom, que pedaço da tela
//! aparece e como a vista acompanha o mouse, o foco e o cursor de texto.

pub const ZOOM_MIN: u32 = 100;
pub const ZOOM_MAX: u32 = 1600;
/// Os incrementos que a Lupa do Windows oferece.
pub const PASSOS: [u32; 8] = [5, 10, 25, 50, 100, 150, 200, 400];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ret {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Ret {
    pub const fn novo(x: i32, y: i32, w: i32, h: i32) -> Self {
        Ret { x, y, w, h }
    }

    pub fn ponto(x: i32, y: i32) -> Self {
        Ret { x, y, w: 1, h: 1 }
    }

    pub fn centro(&self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }
}

/// Próximo nível de zoom somando ou tirando o incremento escolhido.
pub fn zoom(atual: u32, passo: u32, mais: bool) -> u32 {
    let novo = if mais { atual.saturating_add(passo) } else { atual.saturating_sub(passo) };
    novo.clamp(ZOOM_MIN, ZOOM_MAX)
}

/// Tamanho, em pixels da tela, do pedaço que cabe em `w`×`h` com esse zoom.
pub fn tamanho_fonte(w: i32, h: i32, zoom: u32) -> (i32, i32) {
    let f = |v: i32| ((v as i64 * 100 + zoom as i64 / 2) / zoom.max(ZOOM_MIN) as i64).max(1) as i32;
    (f(w), f(h))
}

/// Mantém a fonte dentro da tela.
pub fn prender(mut r: Ret, tela: Ret) -> Ret {
    r.x = r.x.clamp(tela.x, (tela.x + tela.w - r.w).max(tela.x));
    r.y = r.y.clamp(tela.y, (tela.y + tela.h - r.h).max(tela.y));
    r
}

/// Fonte de tamanho `tam` com `centro` no meio, presa na tela.
pub fn centrar(centro: (i32, i32), tam: (i32, i32), tela: Ret) -> Ret {
    prender(Ret::novo(centro.0 - tam.0 / 2, centro.1 - tam.1 / 2, tam.0, tam.1), tela)
}

/// Para onde a vista vai para mostrar `alvo`: sempre no meio (`centrado`) ou só quando ele
/// encosta na borda ("dentro das bordas da tela").
pub fn seguir(vista: Ret, alvo: Ret, tela: Ret, centrado: bool) -> Ret {
    if centrado {
        return centrar(alvo.centro(), (vista.w, vista.h), tela);
    }
    let eixo = |v: i32, vt: i32, a: i32, at: i32| {
        // Folga para o alvo não ficar colado na borda.
        let m = (vt / 20).min((vt - 1) / 2);
        if at + 2 * m >= vt {
            // Alvo maior que a vista: mostra o começo dele.
            a - m
        } else if a < v + m {
            a - m
        } else if a + at > v + vt - m {
            a + at + m - vt
        } else {
            v
        }
    };
    prender(Ret { x: eixo(vista.x, vista.w, alvo.x, alvo.w), y: eixo(vista.y, vista.h, alvo.y, alvo.h), ..vista }, tela)
}

/// Ao mudar o zoom, o ponto observado fica no mesmo lugar relativo da vista.
pub fn mudar_zoom(vista: Ret, foco: (i32, i32), tam: (i32, i32), tela: Ret) -> Ret {
    let p = |f: i32, v: i32, vt: i32, novo: i32| {
        let frac = if vt > 0 { ((f - v) as f64 / vt as f64).clamp(0.0, 1.0) } else { 0.5 };
        f - (frac * novo as f64).round() as i32
    };
    prender(Ret::novo(p(foco.0, vista.x, vista.w, tam.0), p(foco.1, vista.y, vista.h, tam.1), tam.0, tam.1), tela)
}

/// Anda um décimo da vista por toque nas setas (Ctrl+Alt+setas).
pub fn panorama(vista: Ret, dx: i32, dy: i32, tela: Ret) -> Ret {
    let p = |t: i32| (t / 10).max(1);
    prender(Ret { x: vista.x + dx * p(vista.w), y: vista.y + dy * p(vista.h), ..vista }, tela)
}

/// Lente em volta do ponteiro: (janela, fonte). Larguras em porcentagem do monitor.
pub fn lente(p: (i32, i32), monitor: Ret, larg_pct: u32, alt_pct: u32, zoom: u32) -> (Ret, Ret) {
    let w = (monitor.w * larg_pct as i32 / 100).max(80);
    let h = (monitor.h * alt_pct as i32 / 100).max(60);
    let (fw, fh) = tamanho_fonte(w, h, zoom);
    (Ret::novo(p.0 - w / 2, p.1 - h / 2, w, h), Ret::novo(p.0 - fw / 2, p.1 - fh / 2, fw, fh))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Borda {
    Cima,
    Baixo,
    Esquerda,
    Direita,
}

impl Borda {
    pub const TODAS: [Borda; 4] = [Borda::Cima, Borda::Baixo, Borda::Esquerda, Borda::Direita];
    pub fn indice(self) -> i32 {
        Self::TODAS.iter().position(|b| *b == self).unwrap_or(0) as i32
    }
    pub fn de(i: i32) -> Borda {
        *Self::TODAS.get(i.max(0) as usize).unwrap_or(&Borda::Cima)
    }
}

/// Faixa encaixada numa borda do monitor, ocupando `pct` dele.
pub fn faixa(m: Ret, borda: Borda, pct: u32) -> Ret {
    let w = m.w * pct as i32 / 100;
    let h = m.h * pct as i32 / 100;
    match borda {
        Borda::Cima => Ret { h, ..m },
        Borda::Baixo => Ret { y: m.y + m.h - h, h, ..m },
        Borda::Esquerda => Ret { w, ..m },
        Borda::Direita => Ret { x: m.x + m.w - w, w, ..m },
    }
}

/// Matriz 5×5 da Magnification API que inverte as cores.
pub const INVERTER: [f32; 25] = [
    -1.0, 0.0, 0.0, 0.0, 0.0, //
    0.0, -1.0, 0.0, 0.0, 0.0, //
    0.0, 0.0, -1.0, 0.0, 0.0, //
    0.0, 0.0, 0.0, 1.0, 0.0, //
    1.0, 1.0, 1.0, 0.0, 1.0,
];
pub const NORMAL: [f32; 25] = [
    1.0, 0.0, 0.0, 0.0, 0.0, //
    0.0, 1.0, 0.0, 0.0, 0.0, //
    0.0, 0.0, 1.0, 0.0, 0.0, //
    0.0, 0.0, 0.0, 1.0, 0.0, //
    0.0, 0.0, 0.0, 0.0, 1.0,
];

#[cfg(test)]
mod testes {
    use super::*;

    const TELA: Ret = Ret::novo(0, 0, 1920, 1080);

    #[test]
    fn passos_de_zoom_ficam_no_limite() {
        assert_eq!(zoom(200, 100, true), 300);
        assert_eq!(zoom(150, 100, false), 100);
        assert_eq!(zoom(100, 5, false), 100);
        assert_eq!(zoom(1500, 400, true), 1600);
    }

    #[test]
    fn fonte_tem_o_tamanho_do_zoom() {
        assert_eq!(tamanho_fonte(1920, 1080, 200), (960, 540));
        assert_eq!(tamanho_fonte(1920, 1080, 100), (1920, 1080));
        assert_eq!(tamanho_fonte(1920, 1080, 1600), (120, 68));
    }

    #[test]
    fn centrado_prende_no_canto() {
        assert_eq!(centrar((0, 0), (960, 540), TELA), Ret::novo(0, 0, 960, 540));
        assert_eq!(centrar((1919, 1079), (960, 540), TELA), Ret::novo(960, 540, 960, 540));
        // Monitor à esquerda do principal: coordenadas negativas.
        let t = Ret::novo(-1920, 0, 3840, 1080);
        assert_eq!(centrar((-1900, 500), (960, 540), t).x, -1920);
    }

    #[test]
    fn dentro_das_bordas_so_anda_quando_encosta() {
        let v = Ret::novo(400, 300, 960, 540);
        assert_eq!(seguir(v, Ret::ponto(800, 500), TELA, false), v);
        let d = seguir(v, Ret::ponto(1355, 500), TELA, false);
        assert!(d.x > v.x && d.y == v.y);
        assert!(1355 < d.x + d.w);
        let e = seguir(v, Ret::ponto(401, 301), TELA, false);
        assert!(e.x < v.x && e.y < v.y);
    }

    #[test]
    fn alvo_maior_que_a_vista_mostra_o_comeco() {
        let v = Ret::novo(0, 0, 400, 200);
        let r = seguir(v, Ret::novo(500, 500, 900, 20), TELA, false);
        assert!(r.x <= 500 && r.x + r.w > 500);
    }

    #[test]
    fn zoom_mantem_o_ponto_no_lugar() {
        let v = Ret::novo(400, 300, 960, 540);
        let n = mudar_zoom(v, (640, 435), (480, 270), TELA);
        // Um quarto da largura e da altura antes e depois.
        assert_eq!((640 - n.x, 435 - n.y), (120, 68));
    }

    #[test]
    fn panorama_para_na_borda() {
        let v = Ret::novo(0, 0, 960, 540);
        assert_eq!(panorama(v, -1, 0, TELA), v);
        assert_eq!(panorama(v, 1, 1, TELA), Ret::novo(96, 54, 960, 540));
    }

    #[test]
    fn lente_centrada_no_ponteiro() {
        let (j, f) = lente((960, 540), TELA, 30, 30, 200);
        assert_eq!(j.centro(), (960, 540));
        assert_eq!(f.centro(), (960, 540));
        assert_eq!((f.w * 2 - j.w).abs() <= 1, true);
    }

    #[test]
    fn faixas_nas_quatro_bordas() {
        assert_eq!(faixa(TELA, Borda::Cima, 25), Ret::novo(0, 0, 1920, 270));
        assert_eq!(faixa(TELA, Borda::Baixo, 25).y, 810);
        assert_eq!(faixa(TELA, Borda::Direita, 50), Ret::novo(960, 0, 960, 1080));
        assert!(Borda::TODAS.iter().all(|b| Borda::de(b.indice()) == *b));
    }

    #[test]
    fn inverter_troca_preto_e_branco() {
        let aplica = |c: [f32; 3]| -> Vec<f32> {
            let v = [c[0], c[1], c[2], 1.0, 1.0];
            (0..3).map(|j| (0..5).map(|i| v[i] * INVERTER[i * 5 + j]).sum()).collect()
        };
        assert_eq!(aplica([0.0; 3]), [1.0; 3]);
        assert_eq!(aplica([1.0, 0.0, 1.0]), [0.0, 1.0, 0.0]);
    }
}
