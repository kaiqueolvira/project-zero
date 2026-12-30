//! Impressão pelo spooler do Windows (GDI): diálogo "Imprimir" padrão, quebra de linha,
//! paginação, margens, cabeçalho e rodapé da configuração de página. Sai o texto como está no
//! arquivo. Nada vai pela rede além do que o próprio Windows faz com a impressora escolhida.

use crate::pagina::{Pagina, expande};

/// O que imprimir e como.
pub struct Job {
    pub title: String,
    pub text: String,
    /// Só o trecho selecionado, se houver seleção (o diálogo oferece "Seleção").
    pub selecao: Option<String>,
    pub font: String,
    pub size_pt: f32,
    pub peso: u16,
    pub italico: bool,
    pub pagina: Pagina,
    pub rtl: bool,
    /// Fontes que só existem dentro do app (as do Maktub), para o Windows poder usar.
    pub embutidas: Vec<Vec<u8>>,
}

/// Quebra uma linha (sem '\n') em pedaços que cabem em `max` unidades, usando
/// `measure(prefixo) -> quantas unidades do prefixo cabem`. Prefere quebrar no
/// último espaço; nunca devolve pedaço vazio (uma letra larga demais vai sozinha).
/// As posições são índices no vetor UTF-16.
pub fn wrap_utf16(line: &[u16], mut fit: impl FnMut(&[u16]) -> usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0;
    if line.is_empty() {
        out.push((0, 0));
        return out;
    }
    while start < line.len() {
        let rest = &line[start..];
        let mut n = fit(rest).min(rest.len());
        if n == rest.len() {
            out.push((start, line.len()));
            break;
        }
        // Não corta um par substituto ao meio.
        if n > 0 && (0xDC00..0xE000).contains(&rest[n]) {
            n -= 1;
        }
        if n == 0 {
            n = if (0xD800..0xDC00).contains(&rest[0]) && rest.len() > 1 { 2 } else { 1 };
        } else if let Some(sp) = rest[..n].iter().rposition(|&c| c == b' ' as u16) {
            if sp > 0 {
                n = sp + 1;
            }
        }
        out.push((start, start + n));
        start += n;
    }
    out
}

/// Troca tabulações por espaços (paradas de 8 colunas, como o Bloco de Notas imprime).
pub fn expand_tabs(line: &str) -> String {
    if !line.contains('\t') {
        return line.to_owned();
    }
    let mut out = String::with_capacity(line.len() + 16);
    let mut col = 0;
    for c in line.chars() {
        if c == '\t' {
            let n = 8 - col % 8;
            out.extend(std::iter::repeat_n(' ', n));
            col += n;
        } else {
            out.push(c);
            col += 1;
        }
    }
    out
}

mod win {
    use super::*;
    use windows::Win32::Foundation::{GlobalFree, HWND, SIZE};
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::Storage::Xps::{AbortDoc, DOCINFOW, EndDoc, EndPage, StartDocW, StartPage};
    use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
    use windows::Win32::UI::Controls::Dialogs::*;
    use windows::core::{HSTRING, PCWSTR};

    unsafe fn solta(pd: &PRINTDLGW) {
        unsafe {
            if !pd.hDC.is_invalid() {
                let _ = DeleteDC(pd.hDC);
            }
            if !pd.hDevMode.is_invalid() {
                let _ = GlobalFree(Some(pd.hDevMode));
            }
            if !pd.hDevNames.is_invalid() {
                let _ = GlobalFree(Some(pd.hDevNames));
            }
        }
    }

    /// Mostra o diálogo do Windows (já com o papel e a orientação escolhidos) e imprime.
    /// `Ok(None)` = cancelado; senão, quantas páginas saíram.
    pub fn imprime(owner: Option<isize>, job: &Job) -> Result<Option<usize>, String> {
        if fluent::em_teste() {
            return Err("No modo de teste nada é impresso.".into());
        }
        unsafe {
            let mut pd = PRINTDLGW { lStructSize: size_of::<PRINTDLGW>() as u32, Flags: PD_RETURNDEFAULT, ..Default::default() };
            if PrintDlgW(&mut pd).as_bool() && !pd.hDevMode.is_invalid() {
                let m = GlobalLock(pd.hDevMode) as *mut DEVMODEW;
                if !m.is_null() {
                    (*m).dmFields |= DM_ORIENTATION | DM_PAPERSIZE;
                    (*m).Anonymous1.Anonymous1.dmOrientation = if job.pagina.paisagem { 2 } else { 1 };
                    (*m).Anonymous1.Anonymous1.dmPaperSize = job.pagina.papel;
                    let _ = GlobalUnlock(pd.hDevMode);
                }
            }
            pd.hwndOwner = HWND(owner.unwrap_or(0) as *mut _);
            pd.Flags = PD_RETURNDC | PD_USEDEVMODECOPIESANDCOLLATE | if job.selecao.is_some() { PD_SELECTION } else { PD_NOSELECTION };
            pd.nCopies = 1;
            pd.nMinPage = 1;
            pd.nMaxPage = u16::MAX;
            pd.nFromPage = 1;
            pd.nToPage = 1;
            if !PrintDlgW(&mut pd).as_bool() {
                // Zero = a pessoa cancelou; outro valor é erro do diálogo.
                let e = CommDlgExtendedError();
                solta(&pd);
                return if e.0 == 0 { Ok(None) } else { Err(format!("O diálogo de impressão falhou (código {:#x}).", e.0)) };
            }
            let faixa = if pd.Flags.contains(PD_PAGENUMS) { (pd.nFromPage as usize, pd.nToPage as usize) } else { (1, usize::MAX) };
            let texto = job.selecao.as_deref().filter(|_| pd.Flags.contains(PD_SELECTION)).unwrap_or(&job.text);
            let r = if pd.hDC.is_invalid() { Err("A impressora escolhida não pôde ser aberta.".into()) } else { no_dc(pd.hDC, job, texto, faixa) };
            solta(&pd);
            r.map(Some)
        }
    }

    /// Medidas da folha no dispositivo, em pontos dele.
    #[derive(Clone, Copy, Debug)]
    pub struct Folha {
        pub dpi: (i32, i32),
        pub tam: (i32, i32),
        pub desloc: (i32, i32),
    }

    pub struct Letra {
        fonte: HFONT,
        velha: HGDIOBJ,
        mems: Vec<HANDLE>,
        dc: HDC,
    }

    impl Drop for Letra {
        fn drop(&mut self) {
            unsafe {
                SelectObject(self.dc, self.velha);
                let _ = DeleteObject(self.fonte.into());
                for m in &self.mems {
                    let _ = RemoveFontMemResourceEx(*m);
                }
            }
        }
    }

    use windows::Win32::Foundation::HANDLE;

    fn letra(dc: HDC, job: &Job, dpi_y: i32) -> Letra {
        unsafe {
            let mems = job
                .embutidas
                .iter()
                .filter_map(|b| {
                    let mut n = 0u32;
                    let h = AddFontMemResourceEx(b.as_ptr() as *const _, b.len() as u32, None, &mut n);
                    (!h.is_invalid()).then_some(h)
                })
                .collect();
            let fonte = CreateFontW(
                -((job.size_pt.max(4.0) * dpi_y as f32 / 72.0).round() as i32),
                0,
                0,
                0,
                job.peso as i32,
                job.italico as u32,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                DEFAULT_QUALITY,
                0,
                &HSTRING::from(job.font.as_str()),
            );
            let velha = SelectObject(dc, fonte.into());
            let _ = SetBkMode(dc, TRANSPARENT);
            if job.rtl {
                SetTextAlign(dc, TA_RTLREADING);
            }
            Letra { fonte, velha, mems, dc }
        }
    }

    /// Escreve as páginas. `abre(n)` antes e `fecha(n)` depois de cada uma; as fora de `faixa`
    /// só são contadas. Devolve quantas saíram.
    pub fn paginas(dc: HDC, f: Folha, job: &Job, texto: &str, faixa: (usize, usize), mut abre: impl FnMut(usize) -> bool, mut fecha: impl FnMut(usize) -> bool) -> Result<usize, String> {
        let _letra = letra(dc, job, f.dpi.1);
        unsafe {
            let mm = |v: f32, dpi: i32| (v * dpi as f32 / 25.4).round() as i32;
            let [me, md, ms, mi] = job.pagina.margens;
            let left = mm(me, f.dpi.0) - f.desloc.0;
            let right = f.tam.0 - mm(md, f.dpi.0) - f.desloc.0;
            let top = mm(ms, f.dpi.1) - f.desloc.1;
            let bottom = f.tam.1 - mm(mi, f.dpi.1) - f.desloc.1;
            let width = (right - left).max(f.dpi.0 / 2);
            let mut tm = TEXTMETRICW::default();
            let _ = GetTextMetricsW(dc, &mut tm);
            let line_h = (tm.tmHeight + tm.tmExternalLeading).max(1);
            // Cabeçalho e rodapé ficam dentro da faixa da margem.
            let header_y = (top - line_h * 2).max(mm(5.0, f.dpi.1) - f.desloc.1);
            let footer_y = (bottom + line_h).min(f.tam.1 - f.desloc.1 - line_h - mm(5.0, f.dpi.1));
            let mede = |w: &[u16]| {
                let mut s = SIZE::default();
                let _ = GetTextExtentPoint32W(dc, w, &mut s);
                s.cx
            };
            let fit = |s: &[u16]| -> usize {
                // Uma linha enorme não precisa ser medida inteira a cada pedaço.
                let s = &s[..s.len().min(4096)];
                let mut n = 0i32;
                let mut size = SIZE::default();
                let _ = GetTextExtentExPointW(dc, PCWSTR(s.as_ptr()), s.len() as i32, width, Some(&mut n), None, &mut size);
                n.max(0) as usize
            };
            let agora = chrono::Local::now();
            let (data, hora) = (agora.format("%d/%m/%Y").to_string(), agora.format("%H:%M").to_string());
            let faixa_de = |y: i32, t: &str, n: usize| {
                for (k, s) in expande(t, &job.title, n, &data, &hora).iter().enumerate().filter(|s| !s.1.is_empty()) {
                    let w: Vec<u16> = s.encode_utf16().collect();
                    let x = left + [0, (width - mede(&w)) / 2, width - mede(&w)][k];
                    let _ = TextOutW(dc, x, y, &w);
                }
            };
            let (mut n, mut saiu, mut aberta) = (0usize, 0usize, false);
            let mut y = i32::MAX - line_h; // força abrir a primeira página
            let parou = || Err("A impressão foi interrompida.".to_string());
            let mut nova = |n: &mut usize, aberta: &mut bool, saiu: &mut usize| -> Result<(), String> {
                if std::mem::take(aberta) && !fecha(*n) {
                    return parou();
                }
                *n += 1;
                if (faixa.0..=faixa.1).contains(n) {
                    if !abre(*n) {
                        return parou();
                    }
                    (*aberta, *saiu) = (true, *saiu + 1);
                    faixa_de(header_y, &job.pagina.cabecalho, *n);
                    faixa_de(footer_y, &job.pagina.rodape, *n);
                }
                Ok(())
            };
            'tudo: for raw in texto.split('\n') {
                let line: Vec<u16> = expand_tabs(raw).encode_utf16().collect();
                for (a, b) in wrap_utf16(&line, &fit) {
                    if y + line_h > bottom {
                        if n >= faixa.1 {
                            break 'tudo;
                        }
                        nova(&mut n, &mut aberta, &mut saiu)?;
                        y = top;
                    }
                    if b > a && aberta {
                        let x = if job.rtl { right - mede(&line[a..b]) } else { left };
                        let _ = TextOutW(dc, x, y, &line[a..b]);
                    }
                    y += line_h;
                }
            }
            if aberta && !fecha(n) {
                parou()?;
            }
            if saiu == 0 { Err(format!("Não há essa página: o texto tem {n}.")) } else { Ok(saiu) }
        }
    }

    fn no_dc(dc: HDC, job: &Job, texto: &str, faixa: (usize, usize)) -> Result<usize, String> {
        unsafe {
            let cap = |i| GetDeviceCaps(Some(dc), i);
            let f = Folha {
                dpi: (cap(LOGPIXELSX), cap(LOGPIXELSY)),
                tam: (cap(PHYSICALWIDTH), cap(PHYSICALHEIGHT)),
                desloc: (cap(PHYSICALOFFSETX), cap(PHYSICALOFFSETY)),
            };
            if f.dpi.0 <= 0 || f.dpi.1 <= 0 || f.tam.0 <= 0 || f.tam.1 <= 0 {
                return Err("A impressora não informou o tamanho da página.".into());
            }
            let nome = HSTRING::from(job.title.as_str());
            let di = DOCINFOW { cbSize: size_of::<DOCINFOW>() as i32, lpszDocName: PCWSTR(nome.as_ptr()), ..Default::default() };
            if StartDocW(dc, &di) <= 0 {
                return Err("O Windows recusou o trabalho de impressão.".into());
            }
            let r = paginas(dc, f, job, texto, faixa, |_| StartPage(dc) > 0, |_| EndPage(dc) > 0);
            if r.is_ok() {
                EndDoc(dc);
            } else {
                AbortDoc(dc);
            }
            r
        }
    }

    /// Desenha as páginas em imagens na memória (testes: nenhuma impressora entra nisso).
    #[cfg(test)]
    pub fn em_imagens(job: &Job, faixa: (usize, usize), dpi: i32) -> Result<(Vec<Vec<bool>>, (i32, i32)), String> {
        let (w, h) = job.pagina.folha();
        let px = |v: f32| (v * dpi as f32 / 25.4) as i32;
        let (w, h) = (px(w), px(h));
        unsafe {
            let dc = CreateCompatibleDC(None);
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let bmp = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).map_err(|e| e.message())?;
            let velho = SelectObject(dc, bmp.into());
            let n = (w * h) as usize;
            let mut fora = Vec::new();
            let r = paginas(
                dc,
                Folha { dpi: (dpi, dpi), tam: (w, h), desloc: (0, 0) },
                job,
                &job.text,
                faixa,
                |_| {
                    std::ptr::write_bytes(bits as *mut u8, 255, n * 4);
                    true
                },
                |_| {
                    let _ = GdiFlush();
                    fora.push(std::slice::from_raw_parts(bits as *const u32, n).iter().map(|p| p & 0xFF < 160).collect());
                    true
                },
            );
            SelectObject(dc, velho);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(dc);
            r.map(|_| (fora, (w, h)))
        }
    }
}

pub use win::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quebra_no_espaco() {
        let s: Vec<u16> = "abc def ghi".encode_utf16().collect();
        // cabe no máximo 5 unidades por linha
        let parts = wrap_utf16(&s, |r| r.len().min(5));
        let texts: Vec<String> = parts.iter().map(|&(a, b)| String::from_utf16_lossy(&s[a..b])).collect();
        assert_eq!(texts, vec!["abc ", "def ", "ghi"]);
        // sem espaço, corta na largura; nada cabe → uma unidade por vez
        let s: Vec<u16> = "abcdefg".encode_utf16().collect();
        assert_eq!(wrap_utf16(&s, |r| r.len().min(3)).len(), 3);
        assert_eq!(wrap_utf16(&s, |_| 0).len(), 7);
        assert_eq!(wrap_utf16(&[], |_| 0), vec![(0, 0)]);
        // não separa um emoji (par substituto)
        let s: Vec<u16> = "a😀b".encode_utf16().collect();
        let parts = wrap_utf16(&s, |r| r.len().min(2));
        assert!(parts.iter().all(|&(a, b)| String::from_utf16(&s[a..b]).is_ok()));
    }

    #[test]
    fn tabs_viram_espacos() {
        assert_eq!(expand_tabs("a\tb"), "a       b");
        assert_eq!(expand_tabs("\tx"), "        x");
    }

    fn job(text: String, pagina: Pagina) -> Job {
        Job { title: "teste.txt".into(), text, selecao: None, font: "Consolas".into(), size_pt: 11.0, peso: 400, italico: false, pagina, rtl: false, embutidas: vec![] }
    }

    /// Caixa do que foi pintado entre as linhas `y0..y1`.
    fn tinta(p: &[bool], w: i32, y0: i32, y1: i32) -> Option<(i32, i32, i32, i32)> {
        let mut r: Option<(i32, i32, i32, i32)> = None;
        for y in y0..y1 {
            for x in 0..w {
                if p[(y * w + x) as usize] {
                    let k = r.get_or_insert((x, y, x, y));
                    *k = (k.0.min(x), k.1.min(y), k.2.max(x), k.3.max(y));
                }
            }
        }
        r
    }

    #[test]
    fn paginas_respeitam_papel_margens_e_cabecalho() {
        let t: String = (1..=150).map(|i| format!("Linha {i}: olá, mundo, com texto comprido o bastante para quebrar na largura da folha e continuar embaixo\n")).collect();
        let mut j = job(t, Pagina { margens: [30.0, 40.0, 25.0, 25.0], cabecalho: "&l&f&r&p".into(), rodape: "&&".into(), ..Pagina::default() });
        let (ps, (w, h)) = em_imagens(&j, (1, usize::MAX), 100).unwrap();
        let mm = |v: f32| (v * 100.0 / 25.4) as i32;
        assert!(ps.len() >= 5, "{} páginas", ps.len());
        let c = tinta(&ps[0], w, mm(25.0), h - mm(25.0)).unwrap();
        assert!(c.0 >= mm(30.0) - 1 && c.2 <= w - mm(40.0) + 1 && c.2 > w - mm(40.0) - 60, "{c:?} em {w}x{h}");
        let cab = tinta(&ps[0], w, 0, mm(25.0)).unwrap();
        assert!(cab.0 < mm(31.0) && cab.2 > w - mm(42.0), "nome à esquerda e número à direita: {cab:?}");
        assert!(tinta(&ps[0], w, h - mm(25.0), h).is_some(), "rodapé");
        // Só a página 2, idêntica à do trabalho inteiro.
        let (so, _) = em_imagens(&j, (2, 2), 100).unwrap();
        assert_eq!(so.len(), 1);
        assert!(so[0] == ps[1]);
        assert!(em_imagens(&j, (90, 95), 100).is_err());
        // Paisagem: folha virada, menos linhas por página.
        j.pagina.paisagem = true;
        let (pp, (w2, h2)) = em_imagens(&j, (1, usize::MAX), 100).unwrap();
        assert!(w2 > h2 && !pp.is_empty());
        // Vazio ainda dá uma página.
        assert_eq!(em_imagens(&job(String::new(), Pagina::default()), (1, 9), 50).unwrap().0.len(), 1);
    }
}
