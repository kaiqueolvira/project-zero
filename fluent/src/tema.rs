//! Motor de tema do Maktub: paleta (Automático + 19), cor principal (sistema, 14 tons ou livre),
//! fundo vivo (lava, bolhas, LCD) e cor do fundo. A escolha fica em
//! `%APPDATA%\AppsLimpos\tema\tema.json`, compartilhada pelos apps: trocar num troca em todos, na hora.
//!
//! As contas de cor (mistura, clarear, escurecer) são feitas em OKLCH/OKLab, nunca em sRGB.

use crate::maktub::{Palette, Rgba};
use crate::paletas::{PALETAS, TONS};
use slint::Color;
use std::cell::RefCell;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

// ---------------------------------------------------------------- escolha guardada

/// O que a pessoa escolheu na tela Tema.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Escolha {
    /// "auto" ou o id de uma das 19 paletas.
    pub p: String,
    /// Cor livre "#RRGGBB" (vence o tom e a cor do sistema).
    pub acc: Option<String>,
    /// Tom do Catppuccin ("mauve", "sky"...).
    #[serde(rename = "accN")]
    pub acc_n: Option<String>,
    /// Fundo vivo: "lava", "bolhas" ou "crt".
    pub w: String,
    /// Cor do fundo: nenhuma (igual à principal), "sys" ou "#RRGGBB".
    pub wc: Option<String>,
}

impl Default for Escolha {
    fn default() -> Self {
        Escolha { p: "auto".into(), acc: None, acc_n: None, w: "lava".into(), wc: None }
    }
}

fn arquivo() -> PathBuf {
    crate::data_dir("tema").join("tema.json")
}

fn ler_escolha() -> Escolha {
    let mut e: Escolha = std::fs::read_to_string(arquivo())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    // Pra testes e prints: MK_PALETA, MK_PRINCIPAL e MK_FUNDO mudam só este processo,
    // sem mexer na escolha guardada.
    if let Ok(v) = std::env::var("MK_PALETA") {
        e.p = v;
    }
    if let Ok(v) = std::env::var("MK_PRINCIPAL") {
        if hex(&v).is_some() {
            e.acc = Some(v);
        } else {
            e.acc = None;
            e.acc_n = Some(v);
        }
    }
    if let Ok(v) = std::env::var("MK_FUNDO") {
        e.w = v;
    }
    if e.p != "auto" && crate::paletas::paleta(&e.p).is_none() {
        e.p = "auto".into();
    }
    if e.acc.as_deref().and_then(hex).is_none() {
        e.acc = None;
    }
    if e.acc_n.as_deref().is_some_and(|n| !TONS.iter().any(|t| t.id == n)) {
        e.acc_n = None;
    }
    if !["lava", "bolhas", "crt"].contains(&e.w.as_str()) {
        e.w = "lava".into();
    }
    if e.wc.as_deref().is_some_and(|w| w != "sys" && hex(w).is_none()) {
        e.wc = None;
    }
    e
}

fn mtime() -> Option<SystemTime> {
    std::fs::metadata(arquivo()).and_then(|m| m.modified()).ok()
}

// ---------------------------------------------------------------- sistema

/// O que vem do Windows e muda o tema.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sistema {
    pub escuro: bool,
    /// Cor de destaque do Windows.
    pub cor: Option<[u8; 3]>,
    /// Modo economia: bateria em 20% ou menos fora da tomada, ou economia de energia ligada.
    pub economia: bool,
    /// Animações do Windows desligadas (movimento reduzido).
    pub sem_movimento: bool,
    /// "Efeitos de transparência" desligados: vidro vira sólido.
    pub sem_transparencia: bool,
    /// Alto contraste: sem linhas de CRT nem granulado.
    pub alto_contraste: bool,
}

#[cfg(windows)]
fn reg_dword(chave: &str, valor: &str) -> Option<u32> {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::core::HSTRING;
    let mut v: u32 = 0;
    let mut n = 4u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(chave),
            &HSTRING::from(valor),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut v as *mut u32 as *mut _),
            Some(&mut n),
        )
    }
    .is_ok()
    .then_some(v)
}

pub fn ler_sistema() -> Sistema {
    #[cfg(windows)]
    {
        use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
        use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
        use windows::Win32::UI::WindowsAndMessaging::{
            SPI_GETCLIENTAREAANIMATION, SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
        };
        // AccentColor é 0xAABBGGRR.
        let cor = reg_dword(r"Software\Microsoft\Windows\DWM", "AccentColor")
            .map(|v| [(v & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, ((v >> 16) & 0xFF) as u8]);
        let mut ps = SYSTEM_POWER_STATUS::default();
        let economia = unsafe { GetSystemPowerStatus(&mut ps) }.is_ok()
            && (ps.SystemStatusFlag == 1 || (ps.ACLineStatus == 0 && ps.BatteryLifePercent <= 20));
        let mut anim = windows::core::BOOL(1);
        let _ = unsafe {
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                Some(&mut anim as *mut _ as *mut _),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        };
        let mut hc = HIGHCONTRASTW { cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32, ..Default::default() };
        let _ = unsafe {
            SystemParametersInfoW(SPI_GETHIGHCONTRAST, hc.cbSize, Some(&mut hc as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0))
        };
        Sistema {
            escuro: crate::system_is_dark(),
            cor,
            economia,
            sem_movimento: !anim.as_bool(),
            sem_transparencia: !crate::mica_available(),
            alto_contraste: hc.dwFlags.contains(HCF_HIGHCONTRASTON),
        }
    }
    #[cfg(not(windows))]
    {
        Sistema { escuro: true, cor: None, economia: false, sem_movimento: false, sem_transparencia: false, alto_contraste: false }
    }
}

// ---------------------------------------------------------------- cor (sRGB, OKLab, contraste)

type C3 = [f32; 3];

fn hex(s: &str) -> Option<[u8; 3]> {
    let s = s.strip_prefix('#')?;
    if s.len() != 6 {
        return None;
    }
    let n = u32::from_str_radix(s, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

fn para_hex(c: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

fn f(c: [u8; 3]) -> C3 {
    [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
}

fn u(c: C3) -> [u8; 3] {
    c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
}

fn lin(v: f32) -> f32 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

fn delin(v: f32) -> f32 {
    if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.max(0.0).powf(1.0 / 2.4) - 0.055 }
}

fn oklab(c: C3) -> C3 {
    let [r, g, b] = c.map(lin);
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    [
        0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    ]
}

fn srgb(lab: C3) -> C3 {
    let [ll, a, b] = lab;
    let l = (ll + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let m = (ll - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let s = (ll - 0.0894841775 * a - 1.2914855480 * b).powi(3);
    [
        delin(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
        delin(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
        delin(-0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s),
    ]
}

/// Mistura `a` com `b` em OKLCH (`t` = quanto de `b`). O matiz anda pelo caminho curto.
pub fn misturar(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let (x, y) = (oklab(f(a)), oklab(f(b)));
    let lch = |c: C3| [c[0], (c[1] * c[1] + c[2] * c[2]).sqrt(), c[2].atan2(c[1])];
    let (p, q) = (lch(x), lch(y));
    // Sem croma (preto, branco, cinza), o matiz não vale: usa o do outro.
    let (hp, hq) = (if p[1] < 0.02 { q[2] } else { p[2] }, if q[1] < 0.02 { p[2] } else { q[2] });
    let mut dh = hq - hp;
    if dh > std::f32::consts::PI {
        dh -= std::f32::consts::TAU;
    } else if dh < -std::f32::consts::PI {
        dh += std::f32::consts::TAU;
    }
    let l = p[0] + (q[0] - p[0]) * t;
    let c = p[1] + (q[1] - p[1]) * t;
    let h = hp + dh * t;
    u(srgb([l, c * h.cos(), c * h.sin()]))
}

fn luminancia(c: [u8; 3]) -> f32 {
    let [r, g, b] = f(c).map(lin);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

pub fn contraste(a: [u8; 3], b: [u8; 3]) -> f32 {
    let (x, y) = (luminancia(a), luminancia(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

const BRANCO: [u8; 3] = [255, 255, 255];
const QUASE_PRETO: [u8; 3] = [0x1A, 0x16, 0x25];
const PRETO: [u8; 3] = [0, 0, 0];

/// Texto em cima de uma cor: branco ou #1A1625, o que der mais contraste.
pub fn texto_sobre(c: [u8; 3]) -> [u8; 3] {
    if contraste(c, BRANCO) >= contraste(c, QUASE_PRETO) { BRANCO } else { QUASE_PRETO }
}

/// Deixa a cor do sistema legível: clareia no escuro e escurece no claro, em passos de 4%,
/// até passar de 4,5:1 contra o fundo e as superfícies, e o texto em cima também passar.
fn ajustar(c: [u8; 3], fundos: &[[u8; 3]]) -> [u8; 3] {
    let ok = |o: [u8; 3]| {
        fundos.iter().all(|&b| contraste(o, b) >= 4.5) && contraste(o, texto_sobre(o)) >= 4.5
    };
    let polo = if contraste(BRANCO, fundos[0]) > contraste(PRETO, fundos[0]) { BRANCO } else { PRETO };
    let mut o = c;
    let mut t = 0.04;
    while t <= 1.001 && !ok(o) {
        o = misturar(c, polo, t);
        t += 0.04;
    }
    o
}

fn rgb(c: Rgba) -> [u8; 3] {
    [c.0, c.1, c.2]
}

fn cor(c: [u8; 3]) -> Color {
    Color::from_rgb_u8(c[0], c[1], c[2])
}

fn cor_a(c: Rgba) -> Color {
    Color::from_argb_u8(c.3, c.0, c.1, c.2)
}

// ---------------------------------------------------------------- estado publicado

/// Tudo o que a interface precisa: os 14 tokens, os derivados e as escolhas.
#[derive(Clone, Debug, PartialEq)]
pub struct Estado {
    pub bg: Color,
    pub surf: Color,
    pub surf2: Color,
    pub ink: Color,
    pub mute: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub acc2: Color,
    pub acc3: Color,
    pub base: Color,
    pub line: Color,
    pub ok: Color,
    pub err: Color,
    pub warn: Color,
    /// Cor de estado misturada 72% com o texto (texto das etiquetas), em OKLCH.
    pub acc_ink: Color,
    pub ok_ink: Color,
    pub err_ink: Color,
    pub warn_ink: Color,
    /// Principal escurecida 8% (borda do botão gel), em OKLCH.
    pub accent_borda: Color,
    /// Principal puxada pro texto (texto do botão fantasma), em OKLCH.
    pub accent_texto: Color,
    /// Cor do fundo vivo (igual à principal, se a pessoa não escolheu outra).
    pub fundo_cor: [u8; 3],
    pub base_rgb: [u8; 3],
    pub acc2_rgb: [u8; 3],
    pub escura: bool,
    /// "lava", "bolhas" ou "crt" (já considerando o modo economia).
    pub fundo: String,
    pub economia: bool,
    pub sem_movimento: bool,
    pub solido: bool,
    pub alto_contraste: bool,
    pub escolha: Escolha,
    /// Cor do sistema (sem ajuste), se houver.
    pub cor_sistema: Option<[u8; 3]>,
}

pub fn calcular(e: &Escolha, s: &Sistema) -> Estado {
    let id = if e.p == "auto" { if s.escuro { "mocha" } else { "latte" } } else { e.p.as_str() };
    let info = crate::paletas::paleta(id).unwrap_or(&PALETAS[0]);
    let p: &Palette = &info.cores;
    let catppuccin = info.grupo.starts_with("Oficiais");
    let (bg, surf, surf2) = (rgb(p.bg), rgb(p.surf), rgb(p.surf2));
    let tom = |n: &str| TONS.iter().find(|t| t.id == n).map(|t| rgb(if info.escura { t.escuro } else { t.claro }));
    // Principal = livre › tom › cor do sistema ajustada › principal da paleta (fora do Catppuccin) › Sky.
    let (accent, da_paleta) = if let Some(c) = e.acc.as_deref().and_then(hex) {
        (c, false)
    } else if let Some(c) = e.acc_n.as_deref().and_then(tom) {
        (c, false)
    } else if let Some(c) = s.cor {
        (ajustar(c, &[bg, surf, surf2]), false)
    } else if !catppuccin {
        (rgb(p.accent), true)
    } else {
        (tom("sky").unwrap_or(rgb(p.accent)), false)
    };
    let on = if da_paleta { rgb(p.on) } else { texto_sobre(accent) };
    let ink = rgb(p.ink);
    let fundo_cor = match e.wc.as_deref() {
        Some("sys") => s.cor.unwrap_or(accent),
        Some(h) => hex(h).unwrap_or(accent),
        None => accent,
    };
    let mistura_texto = |c: [u8; 3]| cor(misturar(c, ink, 0.28));
    Estado {
        bg: cor(bg),
        surf: cor(surf),
        surf2: cor(surf2),
        ink: cor(ink),
        mute: cor(rgb(p.mute)),
        accent: cor(accent),
        on_accent: cor(on),
        acc2: cor(rgb(p.acc2)),
        acc3: cor(rgb(p.acc3)),
        base: cor(rgb(p.base)),
        line: cor_a(p.line),
        ok: cor(rgb(p.ok)),
        err: cor(rgb(p.err)),
        warn: cor(rgb(p.warn)),
        acc_ink: mistura_texto(accent),
        ok_ink: mistura_texto(rgb(p.ok)),
        err_ink: mistura_texto(rgb(p.err)),
        warn_ink: mistura_texto(rgb(p.warn)),
        accent_borda: cor(misturar(accent, PRETO, 0.08)),
        accent_texto: cor(misturar(accent, ink, 0.25)),
        fundo_cor,
        base_rgb: rgb(p.base),
        acc2_rgb: rgb(p.acc2),
        escura: info.escura,
        fundo: if s.economia { "crt".into() } else { e.w.clone() },
        economia: s.economia,
        sem_movimento: s.sem_movimento,
        solido: s.sem_transparencia,
        alto_contraste: s.alto_contraste,
        escolha: e.clone(),
        cor_sistema: s.cor,
    }
}

// ---------------------------------------------------------------- observar e mudar

type Ouvinte = Box<dyn Fn(&Estado) -> bool>;

struct Motor {
    escolha: Escolha,
    mtime: Option<SystemTime>,
    sistema: Sistema,
    estado: Estado,
    ouvintes: Vec<Ouvinte>,
}

thread_local! {
    static MOTOR: RefCell<Option<Motor>> = const { RefCell::new(None) };
    static TIMER: slint::Timer = slint::Timer::default();
    static EVENTO: RefCell<Option<(Color, [u8; 3], Instant)>> = const { RefCell::new(None) };
}

fn com_motor<R>(f: impl FnOnce(&mut Motor) -> R) -> R {
    MOTOR.with(|m| {
        let mut m = m.borrow_mut();
        let motor = m.get_or_insert_with(|| {
            let escolha = ler_escolha();
            let sistema = ler_sistema();
            let estado = calcular(&escolha, &sistema);
            Motor { escolha, mtime: mtime(), sistema, estado, ouvintes: Vec::new() }
        });
        f(motor)
    })
}

/// O tema de agora.
pub fn atual() -> Estado {
    com_motor(|m| m.estado.clone())
}

fn avisar() {
    // Tira os ouvintes do motor pra eles poderem chamar `atual()` sem travar.
    let (estado, mut lista) = com_motor(|m| (m.estado.clone(), std::mem::take(&mut m.ouvintes)));
    lista.retain(|f| f(&estado));
    com_motor(|m| {
        lista.append(&mut m.ouvintes);
        m.ouvintes = lista;
    });
}

fn recalcular() -> bool {
    com_motor(|m| {
        let novo = calcular(&m.escolha, &m.sistema);
        let mudou = novo != m.estado;
        m.estado = novo;
        mudou
    })
}

/// Chama `f` agora e a cada mudança de tema (escolha, modo do sistema, cor do sistema,
/// economia...). `f` devolve `false` quando a janela já não existe e sai da lista.
pub fn ligar(f: impl Fn(&Estado) -> bool + 'static) {
    let estado = atual();
    if !f(&estado) {
        return;
    }
    com_motor(|m| m.ouvintes.push(Box::new(f)));
    TIMER.with(|t| {
        if !t.running() {
            t.start(slint::TimerMode::Repeated, Duration::from_millis(1000), || {
                let mudou_escolha = com_motor(|m| {
                    let mt = mtime();
                    if mt != m.mtime {
                        m.mtime = mt;
                        let e = ler_escolha();
                        if e != m.escolha {
                            m.escolha = e;
                            return true;
                        }
                    }
                    false
                });
                let mudou_sistema = com_motor(|m| {
                    let s = ler_sistema();
                    let mudou = s != m.sistema;
                    m.sistema = s;
                    mudou
                });
                if (mudou_escolha || mudou_sistema) && recalcular() {
                    avisar();
                }
            });
        }
    });
}

fn mudar(f: impl FnOnce(&mut Escolha)) {
    com_motor(|m| {
        f(&mut m.escolha);
        let teste = ["MK_PALETA", "MK_PRINCIPAL", "MK_FUNDO"].iter().any(|v| std::env::var(v).is_ok());
        if !teste && let Ok(t) = serde_json::to_string_pretty(&m.escolha) {
            let _ = std::fs::write(arquivo(), t);
        }
        m.mtime = mtime();
    });
    if recalcular() {
        avisar();
    }
}

/// Paleta: "auto" ou o id de uma das 19.
pub fn definir_paleta(id: &str) {
    let id = if id == "auto" || crate::paletas::paleta(id).is_some() { id.to_string() } else { "auto".into() };
    mudar(|e| e.p = id);
}

/// Cor principal: "sys" (cor do sistema), o id de um tom, ou "#RRGGBB".
pub fn definir_principal(v: &str) {
    let v = v.trim().to_string();
    mudar(|e| {
        if let Some(c) = hex(&v) {
            e.acc = Some(para_hex(c));
            e.acc_n = None;
        } else if TONS.iter().any(|t| t.id == v) {
            e.acc = None;
            e.acc_n = Some(v);
        } else {
            e.acc = None;
            e.acc_n = None;
        }
    });
}

/// Fundo vivo: "lava", "bolhas" ou "crt".
pub fn definir_fundo(v: &str) {
    if ["lava", "bolhas", "crt"].contains(&v) {
        let v = v.to_string();
        mudar(|e| e.w = v);
    }
}

/// Cor do fundo: "" (igual à principal), "sys" ou "#RRGGBB".
pub fn definir_cor_fundo(v: &str) {
    let v = v.trim();
    let novo = if v == "sys" { Some("sys".to_string()) } else { hex(v).map(para_hex) };
    mudar(|e| e.wc = novo);
}

/// Volta tudo pro padrão.
pub fn restaurar() {
    mudar(|e| *e = Escolha::default());
}

/// Lê "#RRGGBB" (ou "RRGGBB"); devolve a cor normalizada, ou nada se não for válida.
pub fn validar_hex(v: &str) -> Option<String> {
    let v = v.trim();
    let v = if v.starts_with('#') { v.to_string() } else { format!("#{v}") };
    hex(&v).map(para_hex)
}

// ---------------------------------------------------------------- eventos do fundo

/// Tipo de evento que pinta o fundo vivo por 2,4 s.
#[derive(Clone, Copy, Debug)]
pub enum Evento {
    Ok,
    Erro,
    Atencao,
}

/// Pinta o fundo de verde (deu certo), vermelho (deu errado) ou amarelo (atenção) por 2,4 s.
pub fn evento(tipo: Evento) {
    let e = atual();
    let c = match tipo {
        Evento::Ok => e.ok,
        Evento::Erro => e.err,
        Evento::Atencao => e.warn,
    };
    EVENTO.with(|v| *v.borrow_mut() = Some((c, [c.red(), c.green(), c.blue()], Instant::now())));
    crate::fundo::acordar();
}

/// Evento em andamento: cor e força (1 → 0 ao longo de 2,4 s).
pub(crate) fn evento_atual() -> Option<([u8; 3], f32)> {
    EVENTO.with(|v| {
        let mut v = v.borrow_mut();
        let (_, c, t) = (*v)?;
        let s = t.elapsed().as_secs_f32();
        if s >= 2.4 {
            *v = None;
            return None;
        }
        // sobe rápido (15%) e desce devagar
        let k = if s < 0.36 { s / 0.36 } else { 1.0 - (s - 0.36) / 2.04 };
        Some((c, k.clamp(0.0, 1.0)))
    })
}

// ---------------------------------------------------------------- listas da tela Tema

/// Uma paleta pra tela Tema.
pub struct ItemPaleta {
    /// Nome do grupo na primeira paleta de cada grupo (vazio nas outras): vira o título da seção.
    pub cabecalho: &'static str,
    pub id: &'static str,
    pub nome: &'static str,
    pub grupo: &'static str,
    pub escura: bool,
    pub bg: Color,
    pub surf: Color,
    pub ink: Color,
    pub accent: Color,
    pub acc2: Color,
}

pub fn paletas() -> Vec<ItemPaleta> {
    PALETAS
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let c = &p.cores;
            let accent = if p.grupo.starts_with("Oficiais") {
                TONS.iter().find(|t| t.id == "sky").map(|t| if p.escura { t.escuro } else { t.claro }).unwrap_or(c.accent)
            } else {
                c.accent
            };
            let novo = i == 0 || PALETAS[i - 1].grupo != p.grupo;
            ItemPaleta {
                cabecalho: if novo { p.grupo } else { "" },
                id: p.id,
                nome: p.nome,
                grupo: p.grupo,
                escura: p.escura,
                bg: cor(rgb(c.bg)),
                surf: cor(rgb(c.surf2)),
                ink: cor(rgb(c.ink)),
                accent: cor(rgb(accent)),
                acc2: cor(rgb(c.acc2)),
            }
        })
        .collect()
}

/// Um tom de cor principal, na versão da paleta de agora (escura ou clara).
pub struct ItemTom {
    pub id: &'static str,
    pub nome: &'static str,
    pub cor: Color,
}

pub fn tons(escura: bool) -> Vec<ItemTom> {
    TONS.iter().map(|t| ItemTom { id: t.id, nome: t.nome, cor: cor(rgb(if escura { t.escuro } else { t.claro })) }).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mistura_oklch_vai_e_volta() {
        let a = [0x89, 0xDC, 0xEB];
        assert_eq!(misturar(a, a, 0.5), a);
        assert_eq!(u(srgb(oklab(f(a)))), a);
    }

    #[test]
    fn cor_do_sistema_fica_legivel_nas_19() {
        let sis = |escuro| Sistema {
            escuro,
            cor: Some([0x00, 0x78, 0xD4]),
            economia: false,
            sem_movimento: false,
            sem_transparencia: false,
            alto_contraste: false,
        };
        for p in PALETAS {
            let e = Escolha { p: p.id.into(), ..Default::default() };
            let est = calcular(&e, &sis(p.escura));
            let c = [est.accent.red(), est.accent.green(), est.accent.blue()];
            let fundo = [est.bg.red(), est.bg.green(), est.bg.blue()];
            assert!(contraste(c, fundo) >= 4.5, "{}: {:.2}", p.id, contraste(c, fundo));
            let on = [est.on_accent.red(), est.on_accent.green(), est.on_accent.blue()];
            assert!(contraste(c, on) >= 4.5, "{} texto sobre a principal", p.id);
        }
    }

    #[test]
    fn padrao_e_mocha_no_escuro_e_latte_no_claro() {
        let s = Sistema { escuro: true, cor: None, economia: false, sem_movimento: false, sem_transparencia: false, alto_contraste: false };
        let e = calcular(&Escolha::default(), &s);
        assert!(e.escura);
        assert_eq!(e.accent, Color::from_rgb_u8(0x89, 0xDC, 0xEB));
        let e = calcular(&Escolha::default(), &Sistema { escuro: false, ..s });
        assert!(!e.escura);
        assert_eq!(e.accent, Color::from_rgb_u8(0x00, 0x6E, 0xAB));
        let e = calcular(&Escolha::default(), &Sistema { economia: true, ..s });
        assert_eq!(e.fundo, "crt");
    }
}
