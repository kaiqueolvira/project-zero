//! Fontes instaladas e quais caracteres cada uma desenha (tabela `cmap` da própria fonte).

use windows::Win32::Foundation::LPARAM;
use windows::Win32::Graphics::Gdi::*;
use windows::core::PCWSTR;

struct Tela(HDC);
impl Tela {
    fn nova() -> Tela {
        Tela(unsafe { CreateCompatibleDC(None) })
    }
}
impl Drop for Tela {
    fn drop(&mut self) {
        let _ = unsafe { DeleteDC(self.0) };
    }
}

fn cabe(nome: &str) -> LOGFONTW {
    let mut l = LOGFONTW { lfCharSet: DEFAULT_CHARSET, lfHeight: -32, ..Default::default() };
    // Sobra sempre um zero no fim.
    for (d, c) in l.lfFaceName[..31].iter_mut().zip(nome.encode_utf16()) {
        *d = c;
    }
    l
}

/// Famílias instaladas, em ordem alfabética, sem as verticais (`@`) nem as de mapa de bits.
pub fn listar() -> Vec<String> {
    unsafe extern "system" fn uma(l: *const LOGFONTW, _: *const TEXTMETRICW, tipo: u32, p: LPARAM) -> i32 {
        // RASTER_FONTTYPE = 1.
        if tipo & 1 == 0 {
            let (v, l) = unsafe { (&mut *(p.0 as *mut Vec<String>), &*l) };
            let n = l.lfFaceName.iter().position(|c| *c == 0).unwrap_or(32);
            let nome = String::from_utf16_lossy(&l.lfFaceName[..n]);
            if !nome.is_empty() && !nome.starts_with('@') {
                v.push(nome);
            }
        }
        1
    }
    let mut v: Vec<String> = Vec::new();
    let t = Tela::nova();
    unsafe { EnumFontFamiliesExW(t.0, &cabe(""), Some(uma), LPARAM(&raw mut v as isize), 0) };
    v.sort_by_cached_key(|n| (crate::nomes::chao(n), n.clone()));
    v.dedup();
    v
}

/// Códigos que a fonte desenha, em ordem.
pub fn cobertura(nome: &str) -> Result<Vec<u32>, String> {
    let ruim = || format!("Não deu para ler os caracteres da fonte {nome}.");
    let t = Tela::nova();
    let bytes = unsafe {
        let f = CreateFontIndirectW(&cabe(nome));
        if f.is_invalid() {
            return Err(ruim());
        }
        let antes = SelectObject(t.0, f.into());
        const CMAP: u32 = u32::from_le_bytes(*b"cmap");
        let n = GetFontData(t.0, CMAP, 0, None, 0);
        // GDI_ERROR = tudo 1. Nenhuma tabela dessas passa de poucos MB.
        let b = (n != u32::MAX && n > 0 && n < 32 << 20).then(|| {
            let mut b = vec![0u8; n as usize];
            let lido = GetFontData(t.0, CMAP, 0, Some(b.as_mut_ptr().cast()), n);
            (lido == n).then_some(b)
        });
        SelectObject(t.0, antes);
        let _ = DeleteObject(f.into());
        b.flatten()
    };
    ler_cmap(&bytes.ok_or_else(ruim)?).ok_or_else(ruim)
}

fn ler_cmap(b: &[u8]) -> Option<Vec<u32>> {
    let t = ttf_parser::cmap::Table::parse(b)?;
    let mut v = Vec::new();
    let mut simbolo = false;
    for s in t.subtables {
        simbolo |= s.platform_id == ttf_parser::PlatformId::Windows && s.encoding_id == 0;
        if s.is_unicode() {
            s.codepoints(|c| {
                if v.len() < 400_000 && char::from_u32(c).is_some_and(|c| !c.is_control()) && s.glyph_index(c).is_some_and(|g| g.0 != 0) {
                    v.push(c);
                }
            });
        }
    }
    if v.is_empty() && simbolo {
        // Fontes de símbolos antigas (Wingdings): os códigos ficam na área de uso privado.
        for s in t.subtables.into_iter().filter(|s| s.encoding_id == 0) {
            s.codepoints(|c| v.push(if c < 0x100 { 0xF000 + c } else { c }));
        }
        v.retain(|c| (0xF020..=0xF8FF).contains(c));
    }
    v.sort_unstable();
    v.dedup();
    Some(v)
}

/// Conjuntos de caracteres antigos: nome e página de código do Windows (0 = Unicode, sem filtro).
pub const CONJUNTOS: [(&str, u32); 12] = [
    ("Unicode (todos)", 0),
    ("Windows: Ocidental (1252)", 1252),
    ("Windows: Europa Central (1250)", 1250),
    ("Windows: Cirílico (1251)", 1251),
    ("Windows: Grego (1253)", 1253),
    ("Windows: Turco (1254)", 1254),
    ("Windows: Hebraico (1255)", 1255),
    ("Windows: Árabe (1256)", 1256),
    ("Windows: Báltico (1257)", 1257),
    ("DOS: Europa Ocidental (850)", 850),
    ("DOS: Português (860)", 860),
    ("DOS: Estados Unidos (437)", 437),
];

/// Caracteres de uma página de código de 1 byte, na ordem dela.
pub fn do_conjunto(pagina: u32) -> Vec<u32> {
    use windows::Win32::Globalization::{MB_ERR_INVALID_CHARS, MultiByteToWideChar};
    (0x20u8..=0xFF)
        .filter_map(|b| {
            let mut s = [0u16; 2];
            let n = unsafe { MultiByteToWideChar(pagina, MB_ERR_INVALID_CHARS, &[b], Some(&mut s)) };
            char::from_u32(s[0] as u32).filter(|c| n == 1 && !c.is_control()).map(|c| c as u32)
        })
        .collect()
}

/// Abre a configuração de fontes do Windows. Só com clique.
pub fn abrir_ajustes() -> Result<(), String> {
    if fluent::em_teste() {
        return Err("No modo de teste nada é aberto.".into());
    }
    let r = unsafe {
        windows::Win32::UI::Shell::ShellExecuteW(
            None,
            windows::core::w!("open"),
            windows::core::w!("ms-settings:fonts"),
            PCWSTR::null(),
            PCWSTR::null(),
            windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL,
        )
    };
    if r.0 as isize > 32 { Ok(()) } else { Err("Não deu para abrir as configurações de fontes.".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fontes_do_windows() {
        let v = listar();
        assert!(v.len() > 10 && v.iter().any(|f| f == "Arial"), "{}", v.len());
        assert!(v.iter().all(|f| !f.starts_with('@')));
        let a = cobertura("Arial").unwrap();
        assert!(a.len() > 500 && a.binary_search(&('ç' as u32)).is_ok(), "{}", a.len());
        assert!(a.windows(2).all(|p| p[0] < p[1]));
        let w = cobertura("Wingdings").unwrap();
        assert!(w.len() > 150 && w.iter().all(|c| (0xF020..=0xF8FF).contains(c)), "{}", w.len());
        let e = cobertura("Segoe UI Emoji").unwrap();
        assert!(e.binary_search(&('😀' as u32)).is_ok());
    }

    #[test]
    fn tabela_estragada_nao_derruba() {
        assert_eq!(ler_cmap(&[]), None);
        assert!(ler_cmap(&[0, 0, 0, 9, 1, 2, 3]).is_none_or(|v| v.is_empty()));
    }

    #[test]
    fn paginas_de_codigo() {
        let a = do_conjunto(1252);
        assert!(a.contains(&('€' as u32)) && a.contains(&('ã' as u32)) && !a.contains(&('Ω' as u32)));
        assert!(do_conjunto(1253).contains(&('Ω' as u32)));
        assert!(CONJUNTOS[1..].iter().all(|c| do_conjunto(c.1).len() > 180), "alguma página não existe neste Windows");
    }
}
