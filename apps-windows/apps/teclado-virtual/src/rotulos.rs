//! O que está escrito em cada tecla, perguntando ao layout ativo (`ToUnicodeEx`).

use crate::teclas::Formato;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

/// `HKL` guardado como número: vai de uma linha de execução para outra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout(pub isize);

impl Layout {
    pub fn hkl(self) -> HKL {
        HKL(self.0 as *mut _)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Estado {
    pub shift: bool,
    pub caps: bool,
    pub altgr: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Saida {
    pub c: char,
    pub morta: bool,
}

/// Não mexe no estado do teclado (Windows 10 1607 em diante): uma tecla morta pendente no
/// programa da pessoa não é perdida só porque os rótulos foram lidos.
const SEM_MUDAR_ESTADO: u32 = 1 << 2;

pub fn vk(l: Layout, sc: u16) -> u32 {
    unsafe { MapVirtualKeyExW(sc as u32, MAPVK_VSC_TO_VK_EX, Some(l.hkl())) }
}

fn sai_vk(l: Layout, vk: u32, sc: u16, e: Estado) -> Option<Saida> {
    let mut est = [0u8; 256];
    let mut liga = |ks: &[VIRTUAL_KEY]| ks.iter().for_each(|k| est[k.0 as usize] = 0x80);
    if e.shift {
        liga(&[VK_SHIFT, VK_LSHIFT]);
    }
    if e.altgr {
        liga(&[VK_CONTROL, VK_LCONTROL, VK_MENU, VK_RMENU]);
    }
    if e.caps {
        est[VK_CAPITAL.0 as usize] = 1;
    }
    let mut b = [0u16; 8];
    let n = unsafe { ToUnicodeEx(vk, sc as u32, &est, &mut b, SEM_MUDAR_ESTADO, Some(l.hkl())) };
    let c = match n {
        0 => return None,
        n if n < 0 => char::decode_utf16([b[0]]).next()?.ok()?,
        n => char::decode_utf16(b[..n as usize].iter().copied()).next()?.ok()?,
    };
    (!c.is_control()).then_some(Saida { c, morta: n < 0 })
}

pub fn sai(l: Layout, sc: u16, e: Estado) -> Option<Saida> {
    match vk(l, sc) {
        0 => None,
        v => sai_vk(l, v, sc, e),
    }
}

/// Ponto do teclado numérico: "," no Brasil, "." nos EUA.
pub fn decimal(l: Layout) -> char {
    sai_vk(l, VK_DECIMAL.0 as u32, 0x53, Estado::default()).map_or('.', |s| s.c)
}

const ABNT_C1: u32 = 0xC1;

/// Em teste, `TECLADO_FORMATO=iso` mostra um desenho que não combina com o layout carregado.
fn formato_de_teste() -> Option<Formato> {
    if !fluent::em_teste() {
        return None;
    }
    match std::env::var("TECLADO_FORMATO").ok()?.as_str() {
        "ansi" => Some(Formato::Ansi),
        "iso" => Some(Formato::Iso),
        "abnt2" => Some(Formato::Abnt2),
        _ => None,
    }
}

/// Os layouts que a pessoa já tem instalados no Windows, na ordem dele.
pub fn instalados() -> Vec<Layout> {
    let mut v = [HKL::default(); 32];
    let n = unsafe { GetKeyboardLayoutList(Some(&mut v)) };
    v[..n.max(0) as usize].iter().map(|h| Layout(h.0 as isize)).collect()
}

/// O próximo da lista; `None` se só há um.
pub fn proximo(v: &[Layout], atual: Layout) -> Option<Layout> {
    let i = v.iter().position(|l| *l == atual).map_or(0, |i| i + 1);
    v.get(i % v.len().max(1)).copied().filter(|l| *l != atual)
}

/// Pede ao programa da frente para trocar o layout, como a barra de idiomas faz. O teclado
/// acompanha a troca na leitura seguinte. Só por clique da pessoa.
pub fn pedir(l: Layout) {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::*;
    if cfg!(test) || fluent::em_teste() {
        return;
    }
    unsafe {
        let frente = GetForegroundWindow();
        let mut g = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        let fio = GetWindowThreadProcessId(frente, None);
        let alvo = if GetGUIThreadInfo(fio, &mut g).is_ok() && !g.hwndFocus.is_invalid() { g.hwndFocus } else { frente };
        let _ = PostMessageW(Some(alvo), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(l.0));
    }
}

/// Formato físico que combina com o layout.
pub fn formato(l: Layout) -> Formato {
    if let Some(f) = formato_de_teste() {
        return f;
    }
    if vk(l, 0x73) == ABNT_C1 && sai(l, 0x73, Estado::default()).is_some() {
        return Formato::Abnt2;
    }
    let par = |sc| {
        let c = |shift| sai(l, sc, Estado { shift, ..Default::default() }).map(|s| s.c);
        (c(false), c(true))
    };
    // Nos layouts de 101 teclas a tecla extra só repete a barra invertida.
    let extra = par(0x56);
    if extra.0.is_none() || extra == par(0x2B) { Formato::Ansi } else { Formato::Iso }
}

/// O Alt da direita é AltGr quando ele muda alguma tecla.
pub fn tem_altgr(l: Layout) -> bool {
    let e = Estado { altgr: true, ..Default::default() };
    (0x02..=0x35).chain([0x56]).any(|sc| sai(l, sc, e).is_some())
}

/// Junta a tecla morta com a letra (´ + a = á). `None`: as duas saem separadas.
pub fn compor(morta: char, letra: char) -> Option<char> {
    let linha = match morta {
        '´' | '\'' => "aáeéiíoóuúcçyýAÁEÉIÍOÓUÚCÇYÝ",
        '`' => "aàeèiìoòuùAÀEÈIÌOÒUÙ",
        '^' => "aâeêiîoôuûAÂEÊIÎOÔUÛ",
        '~' => "aãoõnñAÃOÕNÑ",
        '¨' | '"' => "aäeëiïoöuüyÿAÄEËIÏOÖUÜ",
        _ => return None,
    };
    let v: Vec<char> = linha.chars().collect();
    v.chunks(2).find(|p| p[0] == letra).map(|p| p[1])
}

/// Nome do layout ("pt-BR").
pub fn idioma(l: Layout) -> String {
    use windows::Win32::Globalization::LCIDToLocaleName;
    let mut b = [0u16; 85];
    let n = unsafe { LCIDToLocaleName((l.0 & 0xFFFF) as u32, Some(&mut b), 0) };
    String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize])
}

/// Em teste, `TECLADO_LAYOUT=0416` escolhe entre os layouts que já estão carregados (só lê a
/// lista; nunca carrega um novo, porque isso mudaria a barra de idiomas do dono).
fn de_teste() -> Option<Layout> {
    if !fluent::em_teste() {
        return None;
    }
    let quer = u16::from_str_radix(&std::env::var("TECLADO_LAYOUT").ok()?, 16).ok()?;
    let mut v = [HKL::default(); 32];
    let n = unsafe { GetKeyboardLayoutList(Some(&mut v)) };
    v[..n.max(0) as usize].iter().map(|h| Layout(h.0 as isize)).find(|l| l.0 as u16 == quer)
}

/// Layout da janela em primeiro plano (ou o desta linha, quando não dá para saber).
pub fn ativo() -> Layout {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    if let Some(l) = de_teste() {
        return l;
    }
    unsafe {
        let fio = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let mut h = GetKeyboardLayout(fio);
        if h.0.is_null() {
            h = GetKeyboardLayout(0);
        }
        Layout(h.0 as isize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roda_pelos_layouts() {
        let v = [Layout(1), Layout(2), Layout(3)];
        assert_eq!(proximo(&v, Layout(1)), Some(Layout(2)));
        assert_eq!(proximo(&v, Layout(3)), Some(Layout(1)));
        assert_eq!(proximo(&v, Layout(9)), Some(Layout(1)));
        assert_eq!(proximo(&v[..1], Layout(1)), None);
        assert_eq!(proximo(&[], Layout(1)), None);
    }

    #[test]
    fn acentos() {
        assert_eq!(compor('~', 'a'), Some('ã'));
        assert_eq!(compor('´', 'E'), Some('É'));
        assert_eq!(compor('^', 'x'), None);
        assert_eq!(compor('?', 'a'), None);
    }
}
