//! O que fica por cima da tela: números, grade e opções. É uma janela nativa em camadas, com alfa
//! próprio: o Slint desenha com OpenGL, que não aparece numa janela que deixa o clique passar.

use crate::cerebro::Sobre;
use crate::grade::Ret;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

/// Um retângulo cheio, em pixels a partir do canto da tela, com ou sem texto.
#[derive(Clone, Debug, PartialEq)]
pub struct Forma {
    pub ret: Ret,
    pub texto: String,
}

fn caber(mut r: Ret, w: i32, h: i32) -> Ret {
    r.x = r.x.min(w - r.w).max(0);
    r.y = r.y.min(h - r.h).max(0);
    r
}

/// Formas a desenhar numa tela de `tela`, na escala dada. Para as opções é um cartão só.
pub fn formas(s: &Sobre, tela: Ret, escala: f32) -> Vec<Forma> {
    let px = |v: f32| (v * escala).round() as i32;
    let aqui = |r: &Ret| Ret { x: r.x - tela.x, y: r.y - tela.y, ..*r };
    match s {
        Sobre::Nada => Vec::new(),
        Sobre::Numeros(v) => v
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let texto = (i + 1).to_string();
                let r = aqui(r);
                Forma { ret: caber(Ret { x: r.x, y: r.y, w: px(10.0 + 9.0 * texto.len() as f32), h: px(22.0) }, tela.w, tela.h), texto }
            })
            .collect(),
        Sobre::Grade(q) => {
            let (mut linhas, mut nomes) = (Vec::new(), Vec::new());
            let (q, t) = (aqui(q), px(2.0).max(2));
            for i in 0..4 {
                let (x, y) = (q.x + q.w * i / 3, q.y + q.h * i / 3);
                linhas.push(Ret { x: (x - t / 2).min(q.x + q.w - t).max(q.x), y: q.y, w: t, h: q.h });
                linhas.push(Ret { x: q.x, y: (y - t / 2).min(q.y + q.h - t).max(q.y), w: q.w, h: t });
            }
            for n in 1..=9 {
                let Some(p) = q.parte(n) else { continue };
                let lado = px(30.0).min(p.w / 2).min(p.h / 2);
                // Pequeno demais para ler: ficam só as linhas.
                if lado >= px(14.0) {
                    // No canto, para o alvo no centro continuar à vista.
                    nomes.push(Forma { ret: Ret { x: p.x + t, y: p.y + t, w: lado, h: lado }, texto: n.to_string() });
                }
            }
            linhas.into_iter().map(|ret| Forma { ret, texto: String::new() }).chain(nomes).collect()
        }
        Sobre::Opcoes(_, v) => {
            let (w, h) = (px(480.0).min(tela.w - px(32.0)), px(92.0 + 40.0 * v.len() as f32));
            vec![Forma { ret: Ret { x: (tela.w - w) / 2, y: (tela.h - h) / 2, w, h }, texto: String::new() }]
        }
    }
}

/// Tela na memória, em BGRA com alfa pré-multiplicado, como o Windows pede.
struct Quadro {
    dc: HDC,
    bmp: HBITMAP,
    velho: HGDIOBJ,
    px: *mut u32,
    w: i32,
    h: i32,
}

impl Quadro {
    fn novo(w: i32, h: i32) -> Option<Self> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            let dc = CreateCompatibleDC(None);
            let mut p = std::ptr::null_mut();
            let Ok(bmp) = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut p, None, 0) else {
                let _ = DeleteDC(dc);
                return None;
            };
            let velho = SelectObject(dc, bmp.into());
            SetBkMode(dc, TRANSPARENT);
            Some(Self { dc, bmp, velho, px: p as *mut u32, w, h })
        }
    }

    fn pontos(&mut self) -> &mut [u32] {
        unsafe {
            // O GDI pode ter desenho pendente.
            let _ = GdiFlush();
            std::slice::from_raw_parts_mut(self.px, (self.w * self.h) as usize)
        }
    }

    /// Retângulo cheio com cantos redondos suavizados, por cima do que houver.
    fn caixa(&mut self, r: Ret, raio: f32, cor: [u8; 3]) {
        let w = self.w;
        let (x1, y1) = ((r.x + r.w).min(w), (r.y + r.h).min(self.h));
        let p = self.pontos();
        for y in r.y.max(0)..y1 {
            for x in r.x.max(0)..x1 {
                let a = dentro(r, raio, x, y);
                let i = (y * w + x) as usize;
                let antes = p[i].to_le_bytes();
                let mistura = |novo: u8, velho: u8| (novo as f32 * a + velho as f32 * (1.0 - a)).round() as u8;
                p[i] = u32::from_le_bytes([
                    mistura(cor[2], antes[0]),
                    mistura(cor[1], antes[1]),
                    mistura(cor[0], antes[2]),
                    mistura(255, antes[3]),
                ]);
            }
        }
    }

    /// Texto numa linha só, sobre uma caixa já pintada.
    fn texto(&mut self, t: &str, r: Ret, px: i32, forte: bool, cor: [u8; 3], modo: DRAW_TEXT_FORMAT) {
        fontes();
        let (w, x0, x1) = (self.w, r.x.clamp(0, self.w), (r.x + r.w).clamp(0, self.w));
        let area = (r.y.max(0)..(r.y + r.h).min(self.h)).flat_map(|y| y * w + x0..y * w + x1.max(x0));
        let p = self.pontos();
        let alfas: Vec<u32> = area.clone().map(|i| p[i as usize] & 0xFF00_0000).collect();
        unsafe {
            let f = CreateFontW(
                -px, 0, 0, 0,
                if forte { 700 } else { 400 },
                0, 0, 0,
                DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY,
                0, w!("Ubuntu Sans"),
            );
            let velha = SelectObject(self.dc, f.into());
            SetTextColor(self.dc, COLORREF(u32::from_le_bytes([cor[0], cor[1], cor[2], 0])));
            let mut b: Vec<u16> = t.encode_utf16().collect();
            let mut q = RECT { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h };
            DrawTextW(self.dc, &mut b, &mut q, modo | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS);
            SelectObject(self.dc, velha);
            let _ = DeleteObject(f.into());
        }
        // O GDI zera o alfa onde escreve: volta o de antes.
        let p = self.pontos();
        for (i, a) in area.zip(alfas) {
            let v = &mut p[i as usize];
            *v = *v & 0x00FF_FFFF | a;
        }
    }
}

impl Drop for Quadro {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.velho);
            let _ = DeleteObject(self.bmp.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

/// Carrega a fonte do projeto só neste processo (nada é instalado no Windows).
fn fontes() {
    static UMA: std::sync::Once = std::sync::Once::new();
    UMA.call_once(|| {
        for f in [
            &include_bytes!("../../../fluent/ui/fonts/UbuntuSans-Regular.ttf")[..],
            &include_bytes!("../../../fluent/ui/fonts/UbuntuSans-Bold.ttf")[..],
        ] {
            let n = 0u32;
            unsafe { AddFontMemResourceEx(f.as_ptr() as *const _, f.len() as u32, None, &n) };
        }
    });
}

/// Quanto do ponto está dentro do retângulo redondo, 0 a 1.
fn dentro(r: Ret, raio: f32, x: i32, y: i32) -> f32 {
    let (mx, my) = (r.w as f32 / 2.0, r.h as f32 / 2.0);
    let raio = raio.min(mx).min(my);
    let dx = ((x - r.x) as f32 + 0.5 - mx).abs() - (mx - raio);
    let dy = ((y - r.y) as f32 + 0.5 - my).abs() - (my - raio);
    let fora = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() + dx.max(dy).min(0.0) - raio;
    (0.5 - fora).clamp(0.0, 1.0)
}

pub struct Cores {
    pub principal: [u8; 3],
    pub sobre: [u8; 3],
    pub fundo: [u8; 3],
    pub texto: [u8; 3],
}

fn pintar(q: &mut Quadro, s: &Sobre, v: &[Forma], e: f32, c: &Cores) {
    let px = |n: f32| (n * e).round() as i32;
    if let (Sobre::Opcoes(titulo, nomes), Some(cartao)) = (s, v.first()) {
        let r = cartao.ret;
        let t = px(2.0);
        q.caixa(r, 16.0 * e, c.principal);
        q.caixa(Ret { x: r.x + t, y: r.y + t, w: r.w - 2 * t, h: r.h - 2 * t }, 14.0 * e, c.fundo);
        let linha = |y: f32, h: f32| Ret { x: r.x + px(20.0), y: r.y + px(y), w: r.w - px(40.0), h: px(h) };
        q.texto(titulo, linha(14.0, 28.0), px(20.0), true, c.texto, DT_LEFT);
        q.texto("Diga o número, ou \"cancelar\".", linha(44.0, 22.0), px(14.0), false, c.texto, DT_LEFT);
        for (i, n) in nomes.iter().enumerate() {
            let l = linha(76.0 + 40.0 * i as f32, 40.0);
            let caixa = Ret { x: l.x, y: l.y + px(8.0), w: px(28.0), h: px(24.0) };
            q.caixa(caixa, 4.0 * e, c.principal);
            q.texto(&(i + 1).to_string(), caixa, px(14.0), true, c.sobre, DT_CENTER);
            q.texto(n, Ret { x: l.x + px(40.0), w: l.w - px(40.0), ..l }, px(16.0), false, c.texto, DT_LEFT);
        }
        return;
    }
    for f in v {
        if f.texto.is_empty() {
            q.caixa(f.ret, 0.0, c.principal);
            continue;
        }
        // Borda na cor contrária: a etiqueta aparece sobre qualquer fundo.
        let r = f.ret;
        q.caixa(r, 4.0 * e, c.sobre);
        q.caixa(Ret { x: r.x + 1, y: r.y + 1, w: r.w - 2, h: r.h - 2 }, 3.0 * e, c.principal);
        let tam = if r.h > px(24.0) { 20.0 } else { 14.0 };
        q.texto(&f.texto, r, px(tam).min(r.h * 7 / 10), true, c.sobre, DT_CENTER);
    }
}

/// A janela por cima da tela: sem foco, e os cliques passam por ela.
#[derive(Default)]
pub struct PorCima(Option<HWND>);

impl PorCima {
    fn janela(&mut self) -> Option<HWND> {
        unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
            unsafe { DefWindowProcW(h, m, w, l) }
        }
        if self.0.is_none() {
            let classe = w!("AcessoVozPorCima");
            self.0 = unsafe {
                let eu: HINSTANCE = GetModuleHandleW(None).ok()?.into();
                RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: eu, lpszClassName: classe, ..Default::default() });
                CreateWindowExW(
                    WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                    classe,
                    w!("Números do Acesso de Voz"),
                    WS_POPUP,
                    0, 0, 1, 1,
                    None, None, Some(eu), None,
                )
                .ok()
            };
        }
        self.0
    }

    /// Desenha e mostra; `Sobre::Nada` esconde.
    pub fn mostrar(&mut self, s: &Sobre, tela: Ret, c: &Cores) -> Result<(), String> {
        if *s == Sobre::Nada {
            if let Some(h) = self.0 {
                unsafe {
                    let _ = ShowWindow(h, SW_HIDE);
                }
            }
            return Ok(());
        }
        let falhou = || "Não consegui desenhar por cima da tela.".to_string();
        let h = self.janela().ok_or_else(falhou)?;
        unsafe {
            // Vai primeiro para o monitor certo: a escala é a dele.
            let _ = SetWindowPos(h, Some(HWND_TOPMOST), tela.x, tela.y, 1, 1, SWP_NOACTIVATE);
            let escala = GetDpiForWindow(h).max(96) as f32 / 96.0;
            let mut q = Quadro::novo(tela.w, tela.h).ok_or_else(falhou)?;
            pintar(&mut q, s, &formas(s, tela, escala), escala, c);
            let _ = GdiFlush();
            let mescla = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: 1 };
            UpdateLayeredWindow(
                h,
                None,
                Some(&POINT { x: tela.x, y: tela.y }),
                Some(&SIZE { cx: tela.w, cy: tela.h }),
                Some(q.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&mescla),
                ULW_ALPHA,
            )
            .map_err(|_| falhou())?;
            let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
        }
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    const TELA: Ret = Ret { x: 100, y: 50, w: 900, h: 600 };

    #[test]
    fn numero_na_beirada_cabe_inteiro() {
        let s = Sobre::Numeros(vec![Ret { x: 100, y: 50, w: 9, h: 9 }, Ret { x: 995, y: 645, w: 9, h: 9 }]);
        let v = formas(&s, TELA, 1.5);
        assert_eq!((v[0].ret.x, v[0].ret.y), (0, 0));
        assert_eq!(v[1].ret.x + v[1].ret.w, 900);
        assert_eq!(v[1].ret.y + v[1].ret.h, 600);
        assert_eq!(v[1].texto, "2");
    }

    #[test]
    fn grade_cobre_o_quadro_e_some_com_texto_pequeno() {
        let v = formas(&Sobre::Grade(TELA), TELA, 1.0);
        assert_eq!(v.iter().filter(|f| f.texto.is_empty()).count(), 8);
        assert_eq!(v.iter().filter(|f| !f.texto.is_empty()).count(), 9);
        // O centro de cada quadrado fica livre.
        for n in 1..=9 {
            let (x, y) = Ret { x: 0, y: 0, ..TELA }.parte(n).unwrap().centro();
            assert!(v.iter().all(|f| !f.ret.contem(x, y)));
        }
        let mini = Ret { x: 300, y: 300, w: 60, h: 40 };
        assert!(formas(&Sobre::Grade(mini), TELA, 1.0).iter().all(|f| f.texto.is_empty()));
    }

    #[test]
    fn desenho_so_cobre_as_formas() {
        // Desenha só na memória.
        let c = Cores { principal: [200, 100, 50], sobre: [0, 0, 0], fundo: [20, 20, 30], texto: [255, 255, 255] };
        let t = Ret { x: 0, y: 0, w: 300, h: 200 };
        let s = Sobre::Numeros(vec![Ret { x: 10, y: 10, w: 50, h: 20 }]);
        let mut q = Quadro::novo(300, 200).unwrap();
        pintar(&mut q, &s, &formas(&s, t, 1.0), 1.0, &c);
        let p = q.pontos();
        assert_eq!(p[0], 0);
        assert_eq!(p[150 * 300 + 150], 0);
        assert_eq!(p[12 * 300 + 16], 0xFFC8_6432);
        assert_eq!(p.iter().filter(|v| **v != 0).count() / 10, 19 * 22 / 10);
    }
}
