//! O que está na janela da frente, pela Automação de Interface do Windows: itens clicáveis e o
//! texto do campo em foco. Chamado fora da thread da tela, porque um programa travado demora a
//! responder. Só leitura, menos `selecionar`, que pede a `Mao`.

use crate::grade::Ret;
use crate::sistema::Mao;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize};
use windows::Win32::System::Ole::SafeArrayDestroy;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;
use windows::core::{BSTR, Interface, Result};

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub nome: String,
    pub ret: Ret,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Campo {
    /// Texto do campo (até 20 mil letras). Vazio em campo de senha.
    pub texto: String,
    /// O que vem antes do cursor (até 40 letras).
    pub antes: String,
    pub selecionado: String,
    pub senha: bool,
}

/// Mais que isso não cabe na tela nem na voz.
pub const MAXIMO: usize = 300;

struct Com(bool);
impl Com {
    fn novo() -> Self {
        Self(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}
impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

const CLICAVEIS: &[UIA_CONTROLTYPE_ID] = &[
    UIA_ButtonControlTypeId, UIA_CheckBoxControlTypeId, UIA_ComboBoxControlTypeId, UIA_EditControlTypeId,
    UIA_HyperlinkControlTypeId, UIA_ListItemControlTypeId, UIA_MenuItemControlTypeId, UIA_RadioButtonControlTypeId,
    UIA_SliderControlTypeId, UIA_SpinnerControlTypeId, UIA_SplitButtonControlTypeId, UIA_TabItemControlTypeId,
    UIA_TreeItemControlTypeId, UIA_DataItemControlTypeId, UIA_DocumentControlTypeId,
];

/// Itens clicáveis visíveis da janela, na ordem de leitura (de cima para baixo, da esquerda para
/// a direita).
pub fn itens(janela: isize) -> std::result::Result<Vec<Item>, String> {
    if crate::sistema::em_teste() {
        return Ok(exemplo());
    }
    let _com = Com::novo();
    let mut v = ler_itens(janela).map_err(|e| format!("Essa janela não respondeu: {}", e.message()))?;
    ordenar(&mut v);
    Ok(v)
}

fn ler_itens(janela: isize) -> Result<Vec<Item>> {
    unsafe {
        let a: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
        if let Ok(a2) = a.cast::<IUIAutomation2>() {
            let _ = a2.SetTransactionTimeout(3000);
            let _ = a2.SetConnectionTimeout(2000);
        }
        let raiz = a.ElementFromHandle(HWND(janela as *mut _))?;
        let guarda = a.CreateCacheRequest()?;
        for p in [UIA_NamePropertyId, UIA_BoundingRectanglePropertyId, UIA_ControlTypePropertyId] {
            guarda.AddProperty(p)?;
        }
        let tipos: Vec<_> = CLICAVEIS
            .iter()
            .map(|t| a.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(t.0)).map(Some))
            .collect::<Result<_>>()?;
        let tipos = a.CreateOrConditionFromNativeArray(&tipos)?;
        let visivel = a.CreatePropertyCondition(UIA_IsOffscreenPropertyId, &VARIANT::from(false))?;
        let ligado = a.CreatePropertyCondition(UIA_IsEnabledPropertyId, &VARIANT::from(true))?;
        let cond = a.CreateAndCondition(&tipos, &a.CreateAndCondition(&visivel, &ligado)?)?;
        let achados = raiz.FindAllBuildCache(TreeScope_Descendants, &cond, &guarda)?;
        let mut v = Vec::new();
        for i in 0..achados.Length()? {
            let e = achados.GetElement(i)?;
            let r = e.CachedBoundingRectangle()?;
            let ret = Ret { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top };
            if ret.w < 4 || ret.h < 4 {
                continue;
            }
            v.push(Item { nome: e.CachedName().map(|n| n.to_string()).unwrap_or_default(), ret });
        }
        Ok(v)
    }
}

/// Ordem de leitura, sem itens no mesmo lugar (o botão e o texto dentro dele).
fn ordenar(v: &mut Vec<Item>) {
    v.sort_by_key(|i| (i.ret.y / 12, i.ret.x));
    let mut limpo: Vec<Item> = Vec::with_capacity(v.len());
    for i in v.drain(..) {
        let c = i.ret.centro();
        if let Some(j) = limpo.iter_mut().find(|j| {
            let d = j.ret.centro();
            (d.0 - c.0).abs() < 6 && (d.1 - c.1).abs() < 6
        }) {
            if j.nome.is_empty() {
                j.nome = i.nome;
            }
        } else {
            limpo.push(i);
        }
    }
    limpo.truncate(MAXIMO);
    *v = limpo;
}

fn foco() -> Result<(IUIAutomationElement, IUIAutomationTextPattern)> {
    unsafe {
        let a: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
        let e = a.GetFocusedElement()?;
        let t: IUIAutomationTextPattern = e.GetCurrentPatternAs(UIA_TextPatternId)?;
        Ok((e, t))
    }
}

/// Lê o campo em foco. `None` quando ele não deixa ler texto. Senha nunca é lida.
pub fn campo() -> Option<Campo> {
    if crate::sistema::em_teste() {
        return Some(Campo { texto: "A reunião ficou para sexta.".into(), antes: "ficou para sexta.".into(), ..Default::default() });
    }
    let _com = Com::novo();
    unsafe {
        let (e, t) = foco().ok()?;
        if e.CurrentIsPassword().is_ok_and(|s| s.as_bool()) {
            return Some(Campo { senha: true, ..Default::default() });
        }
        let doc = t.DocumentRange().ok()?;
        let mut c = Campo { texto: doc.GetText(20_000).ok()?.to_string(), ..Default::default() };
        if let Ok(sel) = t.GetSelection()
            && let Ok(s) = sel.GetElement(0)
        {
            c.selecionado = s.GetText(20_000).map(|x| x.to_string()).unwrap_or_default();
            if let Ok(antes) = s.Clone() {
                let _ = antes.MoveEndpointByRange(TextPatternRangeEndpoint_End, &s, TextPatternRangeEndpoint_Start);
                let _ = antes.MoveEndpointByUnit(TextPatternRangeEndpoint_Start, TextUnit_Character, -40);
                c.antes = antes.GetText(80).map(|x| x.to_string()).unwrap_or_default();
            }
        }
        Some(c)
    }
}

/// O campo em foco, visto só para saber se dá para escrever nele o que foi ditado.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Visto {
    /// `None`: o programa não respondeu.
    pub senha: Option<bool>,
    pub so_leitura: Option<bool>,
    pub ligado: bool,
    /// Caixa de texto ou documento.
    pub de_texto: bool,
    /// Tela de comandos dentro da janela, qualquer que seja o programa.
    pub console: bool,
    /// Programa dono, em minúsculas e sem ".exe".
    pub exe: String,
    /// Identidade do campo, para saber se a pessoa mudou de lugar.
    pub quem: Vec<i32>,
}

/// Janelas de comando: a senha pedida ali não é marcada como senha, e o texto vira ordem.
const CONSOLES: &[&str] = &[
    "conhost", "openconsole", "windowsterminal", "windowsterminalpreview", "cmd", "powershell", "pwsh", "powershell_ise", "wsl", "bash",
    "ubuntu", "debian", "mintty", "putty", "kitty", "alacritty", "wezterm-gui", "conemu", "conemu64", "cmder", "hyper", "tabby",
    "warp", "rio", "ghostty", "securecrt", "mobaxterm", "winscp",
];

/// Só libera o campo que se confirma como texto comum. Na dúvida, não escreve.
pub fn aceita(v: &Visto) -> std::result::Result<Vec<i32>, &'static str> {
    if v.senha == Some(true) {
        return Err("É um campo de senha.");
    }
    if v.console || CONSOLES.contains(&v.exe.as_str()) {
        return Err("Não dito em janelas de comando.");
    }
    if v.senha.is_none() || !v.de_texto || v.quem.is_empty() || v.exe.is_empty() {
        return Err("Não consegui confirmar que é um campo de texto.");
    }
    match v.so_leitura {
        Some(false) if v.ligado => Ok(v.quem.clone()),
        Some(_) => Err("Esse campo não aceita texto."),
        None => Err("Não consegui confirmar que o campo aceita texto."),
    }
}

/// Olha o campo em foco. Qualquer falha deixa o dado como desconhecido.
pub fn ver() -> Visto {
    if crate::sistema::em_teste() {
        return Visto { senha: Some(false), so_leitura: Some(false), ligado: true, de_texto: true, exe: "notepad".into(), quem: vec![1], ..Default::default() };
    }
    let _com = Com::novo();
    let mut v = Visto::default();
    unsafe {
        let Ok(a) = CoCreateInstance::<_, IUIAutomation>(&CUIAutomation8, None, CLSCTX_INPROC_SERVER) else { return v };
        if let Ok(a2) = a.cast::<IUIAutomation2>() {
            let _ = a2.SetTransactionTimeout(1500);
            let _ = a2.SetConnectionTimeout(1000);
        }
        let Ok(e) = a.GetFocusedElement() else { return v };
        v.senha = e.CurrentIsPassword().ok().map(|s| s.as_bool());
        v.ligado = e.CurrentIsEnabled().is_ok_and(|s| s.as_bool());
        v.de_texto = e.CurrentControlType().is_ok_and(|t| t == UIA_EditControlTypeId || t == UIA_DocumentControlTypeId);
        v.exe = e.CurrentProcessId().map(|p| crate::sistema::exe_do_processo(p as u32).to_lowercase()).unwrap_or_default();
        // O console antigo responde com o nome do programa que roda dentro dele: vale a janela. Já
        // os terminais de editores (VS Code) são uma caixa de texto com esta classe.
        v.console = crate::sistema::console_na_frente() || e.CurrentClassName().is_ok_and(|c| c.to_string().to_lowercase().contains("xterm"));
        v.quem = quem(&a, &e);
        // O padrão de valor diz na lata; editores grandes só dizem pelo padrão de texto.
        v.so_leitura = match e.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId) {
            Ok(p) => p.CurrentIsReadOnly().ok().map(|s| s.as_bool()),
            Err(_) => e
                .GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
                .and_then(|t| t.GetSelection()?.GetElement(0)?.GetAttributeValue(UIA_IsReadOnlyAttributeId))
                .ok()
                .and_then(|x| bool::try_from(&x).ok()),
        };
    }
    v
}

/// O número que o programa dá ao elemento enquanto ele existe.
unsafe fn quem(a: &IUIAutomation, e: &IUIAutomationElement) -> Vec<i32> {
    unsafe {
        let Ok(id) = e.GetRuntimeId() else { return Vec::new() };
        if id.is_null() {
            return Vec::new();
        }
        let mut p = std::ptr::null_mut();
        let v = match a.IntSafeArrayToNativeArray(id, &mut p) {
            Ok(n) if !p.is_null() => std::slice::from_raw_parts(p, n.max(0) as usize).to_vec(),
            _ => Vec::new(),
        };
        CoTaskMemFree(Some(p as *const _));
        let _ = SafeArrayDestroy(id);
        v
    }
}

/// Seleciona no campo em foco um trecho escrito exatamente assim (a última ocorrência).
pub fn selecionar(_: &Mao, trecho: &str) -> std::result::Result<(), String> {
    let _com = Com::novo();
    let r = (|| -> Result<()> {
        unsafe {
            let (_, t) = foco()?;
            t.DocumentRange()?.FindText(&BSTR::from(trecho), true, false)?.Select()
        }
    })();
    r.map_err(|_| "Esse campo não deixa selecionar pela voz.".into())
}

fn exemplo() -> Vec<Item> {
    let nomes = ["Arquivo", "Editar", "Exibir", "Abrir", "Salvar", "Salvar como", "Imprimir", "Localizar", "Ajuda", "Texto"];
    nomes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let i = i as i32;
            Item { nome: n.to_string(), ret: Ret { x: 60 + (i % 5) * 220, y: 90 + (i / 5) * 160, w: 150, h: 44 } }
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ordem_de_leitura_sem_repetir() {
        let i = |n: &str, x, y| Item { nome: n.into(), ret: Ret { x, y, w: 40, h: 20 } };
        let mut v = vec![i("c", 0, 100), i("b", 80, 2), i("", 0, 0), i("a", 1, 1)];
        ordenar(&mut v);
        assert_eq!(v.iter().map(|x| x.nome.as_str()).collect::<Vec<_>>(), ["a", "b", "c"]);
    }

    #[test]
    fn exemplo_cabe_na_tela_de_teste() {
        for i in exemplo() {
            assert!(i.ret.x + i.ret.w <= 1280 && i.ret.y + i.ret.h <= 720);
        }
    }

    #[test]
    fn so_escreve_em_campo_confirmado() {
        let bom = Visto { senha: Some(false), so_leitura: Some(false), ligado: true, de_texto: true, exe: "winword".into(), quem: vec![42, 7], ..Default::default() };
        assert_eq!(aceita(&bom), Ok(vec![42, 7]));
        assert!(aceita(&Visto { senha: Some(true), ..bom.clone() }).unwrap_err().contains("senha"));
        for ruim in [
            Visto { senha: None, ..bom.clone() },
            Visto { so_leitura: None, ..bom.clone() },
            Visto { so_leitura: Some(true), ..bom.clone() },
            Visto { ligado: false, ..bom.clone() },
            Visto { de_texto: false, ..bom.clone() },
            Visto { quem: vec![], ..bom.clone() },
            Visto { exe: String::new(), ..bom.clone() },
            Visto { exe: "windowsterminal".into(), ..bom.clone() },
            Visto { console: true, ..bom.clone() },
            Visto::default(),
        ] {
            assert!(aceita(&ruim).is_err(), "{ruim:?}");
        }
    }
}
