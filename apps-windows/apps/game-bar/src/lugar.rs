//! Onde cada widget fica: tamanho, lugar de costume e encaixe na tela.

pub const CAPTURA: usize = 0;
pub const SOM: usize = 1;
pub const DESEMPENHO: usize = 2;
pub const RECURSOS: usize = 3;
pub const GALERIA: usize = 4;
pub const AJUSTES: usize = 5;
pub const N: usize = 6;

/// Largura e altura, sem a escala da tela.
pub const TAM: [(f32, f32); N] = [(400.0, 344.0), (400.0, 350.0), (400.0, 300.0), (480.0, 380.0), (480.0, 420.0), (480.0, 520.0)];

/// Largura da barra: inteira e curta (telas estreitas).
pub const BARRA: (f32, f32) = (760.0, 470.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ret {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Ret {
    fn comum(&self, o: &Ret) -> i64 {
        let w = (self.x + self.w).min(o.x + o.w) - self.x.max(o.x);
        let h = (self.y + self.h).min(o.y + o.h) - self.y.max(o.y);
        if w > 0 && h > 0 { w as i64 * h as i64 } else { 0 }
    }

    fn longe(&self, o: &Ret) -> i64 {
        let d = |a: i32, aw: i32, b: i32, bw: i32| ((a + aw / 2) as i64 - (b + bw / 2) as i64).pow(2);
        d(self.x, self.w, o.x, o.w) + d(self.y, self.h, o.y, o.h)
    }
}

/// Traz a janela inteira para dentro da tela onde ela mais aparece (ou da mais perto, se o
/// monitor onde ela estava sumiu). Maior que a tela: vale o canto de cima.
pub fn encaixar(r: Ret, telas: &[Ret]) -> Ret {
    let Some(t) = telas.iter().max_by_key(|t| (r.comum(t), -r.longe(t))) else { return r };
    Ret { x: r.x.min(t.x + t.w - r.w).max(t.x), y: r.y.min(t.y + t.h - r.h).max(t.y), ..r }
}

/// Tamanho do widget nesta escala.
pub fn tamanho(i: usize, escala: f32) -> (i32, i32) {
    ((TAM[i].0 * escala).round() as i32, (TAM[i].1 * escala).round() as i32)
}

/// Lugar de quem nunca foi arrastado: duas colunas, com o meio livre para o jogo.
pub fn costume(i: usize, tela: Ret, escala: f32) -> Ret {
    let e = |v: f32| (v * escala).round() as i32;
    let (w, h) = tamanho(i, escala);
    let (topo, vao) = (tela.y + e(98.0), e(16.0));
    let embaixo = |de: usize| topo + tamanho(de, escala).1 + vao;
    let (x, y) = match i {
        CAPTURA => (tela.x + vao, topo),
        SOM => (tela.x + vao, embaixo(CAPTURA)),
        DESEMPENHO => (tela.x + tela.w - w - vao, topo),
        RECURSOS => (tela.x + tela.w - w - vao, embaixo(DESEMPENHO)),
        _ => (tela.x + (tela.w - w) / 2, topo),
    };
    encaixar(Ret { x, y, w, h }, &[tela])
}

/// A barra inteira não cabe nesta tela?
pub fn barra_curta(tela: Ret, escala: f32) -> bool {
    BARRA.0 * escala + 16.0 > tela.w as f32
}

/// Canto da barra: em cima, no centro.
pub fn barra(tela: Ret, escala: f32) -> (i32, i32) {
    let l = if barra_curta(tela, escala) { BARRA.1 } else { BARRA.0 };
    (tela.x + (tela.w - (l * escala) as i32) / 2, tela.y + (16.0 * escala) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: Ret = Ret { x: 0, y: 0, w: 1920, h: 1040 };
    const B: Ret = Ret { x: -1280, y: 200, w: 1280, h: 984 };

    #[test]
    fn dentro_da_tela_nao_mexe() {
        let r = Ret { x: 100, y: 100, w: 400, h: 300 };
        assert_eq!(encaixar(r, &[A, B]), r);
    }

    #[test]
    fn volta_para_a_tela_onde_mais_aparece() {
        assert_eq!(encaixar(Ret { x: 1700, y: -30, w: 400, h: 300 }, &[A, B]), Ret { x: 1520, y: 0, w: 400, h: 300 });
        assert_eq!(encaixar(Ret { x: -390, y: 300, w: 400, h: 300 }, &[A, B]).x, -400);
    }

    #[test]
    fn monitor_que_sumiu_vai_para_o_mais_perto() {
        assert_eq!(encaixar(Ret { x: 5000, y: 500, w: 400, h: 300 }, &[B, A]), Ret { x: 1520, y: 500, w: 400, h: 300 });
        assert_eq!(encaixar(Ret { x: 1, y: 2, w: 3, h: 4 }, &[]), Ret { x: 1, y: 2, w: 3, h: 4 });
    }

    #[test]
    fn maior_que_a_tela_mostra_o_titulo() {
        let r = encaixar(Ret { x: 50, y: 700, w: 400, h: 2000 }, &[A]);
        assert_eq!((r.x, r.y), (50, 0));
    }

    #[test]
    fn lugar_de_costume_cabe_em_qualquer_tela() {
        for (w, h, e) in [(1920, 1040, 1.0), (1366, 728, 1.0), (2880, 1700, 2.0), (3840, 2100, 1.5)] {
            let t = Ret { x: -w, y: 10, w, h };
            for i in 0..N {
                let r = costume(i, t, e);
                assert!(r.x >= t.x && r.x + r.w <= t.x + t.w, "{i} em {w}: {r:?}");
                assert!(r.y >= t.y, "{i} em {w}: {r:?}");
            }
        }
    }

    #[test]
    fn colunas_nao_se_cobrem_em_full_hd() {
        let r: Vec<Ret> = (0..4).map(|i| costume(i, A, 1.0)).collect();
        for i in 0..4 {
            for j in i + 1..4 {
                assert_eq!(r[i].comum(&r[j]), 0, "{i} e {j}");
            }
        }
    }

    #[test]
    fn barra_no_centro_e_curta_em_tela_estreita() {
        assert_eq!(barra(A, 1.0), (580, 16));
        assert!(!barra_curta(A, 1.0));
        assert!(barra_curta(Ret { w: 1280, ..A }, 2.0));
    }
}
