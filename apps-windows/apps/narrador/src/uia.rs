//! Os programas de verdade, por UI Automation. Só lê; agir e focar acontecem a pedido da pessoa.

use crate::comandos::{Alvo, Unidade};
use crate::fala::*;
use crate::mundo::*;
use windows::Win32::Foundation::POINT;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::Variant::{VARIANT, VT_I4, VT_UNKNOWN, VariantGetElementCount, VariantToInt32Array};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
use windows::core::{BSTR, Interface, Result};

type El = IUIAutomationElement;

pub struct Uia {
    a: IUIAutomation,
    andador: IUIAutomationTreeWalker,
}

/// Pedidos de título aceitam os nove níveis.
const NIVEL1: i32 = 80051;

fn s(b: Result<BSTR>) -> String {
    b.map(|b| b.to_string()).unwrap_or_default()
}

fn inteiro(e: &El, p: UIA_PROPERTY_ID) -> i32 {
    unsafe { e.GetCurrentPropertyValue(p) }.ok().filter(|v| v.vt() == VT_I4).and_then(|v| i32::try_from(&v).ok()).unwrap_or(0)
}

fn marco(n: i32, proprio: String) -> String {
    match n {
        80000 if !proprio.is_empty() => proprio,
        80000 => "da página".into(),
        80001 => "formulário".into(),
        80002 => "principal".into(),
        80003 => "navegação".into(),
        80004 => "busca".into(),
        _ => String::new(),
    }
}

impl Uia {
    pub fn novo() -> Result<Uia> {
        unsafe {
            let a: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER).or_else(|_| CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER))?;
            if let Ok(a2) = a.cast::<IUIAutomation2>() {
                // Programa travado não pode calar o Narrador por muito tempo.
                let _ = a2.SetConnectionTimeout(1500);
                let _ = a2.SetTransactionTimeout(2500);
            }
            let andador = a.ControlViewWalker()?;
            Ok(Uia { a, andador })
        }
    }

    pub fn de_janela(&self, h: windows::Win32::Foundation::HWND) -> Option<El> {
        unsafe { self.a.ElementFromHandle(h) }.ok()
    }

    unsafe fn padrao<T: Interface>(e: &El, id: UIA_PATTERN_ID) -> Option<T> {
        unsafe { e.GetCurrentPatternAs::<T>(id) }.ok()
    }

    /// O primeiro item de uma propriedade que guarda uma lista de itens.
    fn lista_de(&self, e: &El, p: UIA_PROPERTY_ID) -> Option<El> {
        unsafe {
            let v = e.GetCurrentPropertyValue(p).ok().filter(|v| v.vt() == VT_UNKNOWN)?;
            let l: IUIAutomationElementArray = windows::core::IUnknown::try_from(&v).ok()?.cast().ok()?;
            if l.Length().ok()? > 0 { l.GetElement(0).ok() } else { None }
        }
    }

    pub fn automacao(&self) -> &IUIAutomation {
        &self.a
    }

    /// Célula: o próprio item ou o antepassado que está na grade.
    fn na_grade(&self, e: &El) -> Option<(El, IUIAutomationGridItemPattern)> {
        let mut a = e.clone();
        for _ in 0..8 {
            if let Some(g) = unsafe { Self::padrao(&a, UIA_GridItemPatternId) } {
                return Some((a, g));
            }
            a = self.pai(&a)?;
        }
        None
    }

    fn condicao(&self, alvo: Alvo) -> Option<IUIAutomationCondition> {
        unsafe {
            let igual = |p: UIA_PROPERTY_ID, v: i32| self.a.CreatePropertyCondition(p, &VARIANT::from(v)).ok();
            let ou = |v: Vec<Option<IUIAutomationCondition>>| {
                let mut v = v.into_iter().flatten();
                let mut r = v.next()?;
                for x in v {
                    r = self.a.CreateOrCondition(&r, &x).ok()?;
                }
                Some(r)
            };
            let tipos = |t: &[i32]| ou(t.iter().map(|t| igual(UIA_ControlTypePropertyId, *t)).collect());
            match alvo {
                Alvo::Titulo(0) => ou((0..9).map(|n| igual(UIA_HeadingLevelPropertyId, NIVEL1 + n)).collect()),
                Alvo::Titulo(n) => igual(UIA_HeadingLevelPropertyId, NIVEL1 + n - 1),
                Alvo::Marco => ou((80000..=80004).map(|n| igual(UIA_LandmarkTypePropertyId, n)).collect()),
                Alvo::Link => tipos(&[LINK]),
                Alvo::Tabela => tipos(&[TABELA, GRADE]),
                Alvo::Botao => tipos(&[BOTAO, 50031]),
                Alvo::Campo => tipos(&[BOTAO, CAIXA, COMBO, EDICAO, RADIO, 50015, 50016, 50031]),
                Alvo::Edicao => tipos(&[EDICAO]),
                Alvo::Combo => tipos(&[COMBO]),
                Alvo::Caixa => tipos(&[CAIXA]),
                Alvo::Opcao => tipos(&[RADIO]),
                Alvo::Lista => tipos(&[LISTA]),
                Alvo::ItemLista => tipos(&[ITEM_LISTA]),
                Alvo::Imagem => tipos(&[IMAGEM]),
                Alvo::Paragrafo => tipos(&[TEXTO]),
                Alvo::NaoLink => None,
            }
        }
    }
}

impl Mundo for Uia {
    type E = El;

    fn foco(&self) -> Option<El> {
        unsafe { self.a.GetFocusedElement() }.ok()
    }

    fn janela(&self) -> Option<El> {
        self.de_janela(unsafe { GetForegroundWindow() })
    }

    fn no_ponto(&self, x: i32, y: i32) -> Option<El> {
        unsafe { self.a.ElementFromPoint(POINT { x, y }) }.ok()
    }

    #[allow(non_upper_case_globals)] // nomes das constantes do Windows
    fn info(&self, e: &El) -> Item {
        unsafe {
            let sim = |b: Result<windows::core::BOOL>| b.is_ok_and(|b| b.as_bool());
            let mut i = Item {
                nome: s(e.CurrentName()),
                tipo: e.CurrentControlType().map_or(0, |t| t.0),
                tipo_texto: s(e.CurrentLocalizedControlType()),
                ligado: sim(e.CurrentIsEnabled()),
                focavel: sim(e.CurrentIsKeyboardFocusable()),
                senha: sim(e.CurrentIsPassword()),
                obrigatorio: sim(e.CurrentIsRequiredForForm()),
                fora: sim(e.CurrentIsOffscreen()),
                atalho: s(e.CurrentAcceleratorKey()),
                descricao: s(e.CurrentHelpText()),
                ..Default::default()
            };
            if let Ok(r) = e.CurrentBoundingRectangle() {
                i.ret = (r.left, r.top, r.right - r.left, r.bottom - r.top);
            }
            let t = inteiro(e, UIA_HeadingLevelPropertyId);
            i.titulo = if (NIVEL1..NIVEL1 + 9).contains(&t) { t - NIVEL1 + 1 } else { 0 };
            let m = inteiro(e, UIA_LandmarkTypePropertyId);
            if m != 0 {
                let proprio = e.GetCurrentPropertyValue(UIA_LocalizedLandmarkTypePropertyId).ok().and_then(|v| BSTR::try_from(&v).ok()).map(|b| b.to_string());
                i.marco = marco(m, proprio.unwrap_or_default());
            }
            let (p, n) = (inteiro(e, UIA_PositionInSetPropertyId), inteiro(e, UIA_SizeOfSetPropertyId));
            i.posicao = (p > 0 && n > 0).then_some((p, n));
            i.nivel = inteiro(e, UIA_LevelPropertyId);
            // Senha: o valor nem é pedido ao programa.
            if !i.senha {
                if let Some(v) = Self::padrao::<IUIAutomationValuePattern>(e, UIA_ValuePatternId) {
                    i.valor = s(v.CurrentValue()).chars().take(2000).collect();
                    i.so_leitura = sim(v.CurrentIsReadOnly());
                } else if let Some(v) = Self::padrao::<IUIAutomationRangeValuePattern>(e, UIA_RangeValuePatternId) {
                    i.valor = v.CurrentValue().map(|x| format!("{}", (x * 100.0).round() / 100.0)).unwrap_or_default();
                }
                // Endereço de link não ajuda a ouvir.
                if i.tipo == LINK || i.tipo == DOCUMENTO {
                    i.valor.clear();
                }
            }
            if let Some(t) = Self::padrao::<IUIAutomationTogglePattern>(e, UIA_TogglePatternId) {
                i.marcado = t.CurrentToggleState().ok().map(|t| match t {
                    ToggleState_On => Marca::Sim,
                    ToggleState_Off => Marca::Nao,
                    _ => Marca::Meio,
                });
            }
            if let Some(x) = Self::padrao::<IUIAutomationExpandCollapsePattern>(e, UIA_ExpandCollapsePatternId) {
                i.expandido = match x.CurrentExpandCollapseState() {
                    Ok(ExpandCollapseState_Expanded | ExpandCollapseState_PartiallyExpanded) => Some(true),
                    Ok(ExpandCollapseState_Collapsed) => Some(false),
                    _ => None,
                };
            }
            if let Some(x) = Self::padrao::<IUIAutomationSelectionItemPattern>(e, UIA_SelectionItemPatternId) {
                i.selecionavel = true;
                i.selecionado = sim(x.CurrentIsSelected());
            }
            i
        }
    }

    fn pai(&self, e: &El) -> Option<El> {
        unsafe { self.andador.GetParentElement(e) }.ok()
    }

    fn filho(&self, e: &El, ultimo: bool) -> Option<El> {
        unsafe { if ultimo { self.andador.GetLastChildElement(e) } else { self.andador.GetFirstChildElement(e) } }.ok()
    }

    fn irmao(&self, e: &El, n: i32) -> Option<El> {
        unsafe { if n > 0 { self.andador.GetNextSiblingElement(e) } else { self.andador.GetPreviousSiblingElement(e) } }.ok()
    }

    fn igual(&self, a: &El, b: &El) -> bool {
        unsafe { self.a.CompareElements(a, b) }.is_ok_and(|b| b.as_bool())
    }

    #[allow(non_upper_case_globals)] // nomes das constantes do Windows
    fn agir(&self, e: &El) -> std::result::Result<String, String> {
        if crate::travado() {
            return Err("Nos testes nenhum programa é acionado".into());
        }
        let r = |r: Result<()>, t: &str| r.map(|_| t.to_string()).map_err(|e| e.message());
        unsafe {
            if let Some(p) = Self::padrao::<IUIAutomationInvokePattern>(e, UIA_InvokePatternId) {
                return r(p.Invoke(), "Pressionado");
            }
            if let Some(p) = Self::padrao::<IUIAutomationTogglePattern>(e, UIA_TogglePatternId) {
                r(p.Toggle(), "")?;
                let sim = p.CurrentToggleState() == Ok(ToggleState_On);
                return Ok(if sim { "marcado".into() } else { "desmarcado".into() });
            }
            if let Some(p) = Self::padrao::<IUIAutomationExpandCollapsePattern>(e, UIA_ExpandCollapsePatternId) {
                match p.CurrentExpandCollapseState() {
                    Ok(ExpandCollapseState_Collapsed) => return r(p.Expand(), "expandido"),
                    Ok(ExpandCollapseState_Expanded | ExpandCollapseState_PartiallyExpanded) => return r(p.Collapse(), "recolhido"),
                    _ => {}
                }
            }
            if let Some(p) = Self::padrao::<IUIAutomationSelectionItemPattern>(e, UIA_SelectionItemPatternId) {
                return r(p.Select(), "selecionado");
            }
            if let Some(p) = Self::padrao::<IUIAutomationLegacyIAccessiblePattern>(e, UIA_LegacyIAccessiblePatternId)
                && !s(p.CurrentDefaultAction()).is_empty()
            {
                return r(p.DoDefaultAction(), "Pressionado");
            }
            self.focar(e).map(|_| "foco aqui".into())
        }
    }

    fn acoes(&self, e: &El) -> Vec<&'static str> {
        let tem = |id| unsafe { e.GetCurrentPattern(id) }.is_ok();
        [
            (UIA_InvokePatternId, "pressionar"),
            (UIA_TogglePatternId, "marcar ou desmarcar"),
            (UIA_ExpandCollapsePatternId, "expandir ou recolher"),
            (UIA_SelectionItemPatternId, "selecionar"),
            (UIA_RangeValuePatternId, "mudar o valor com as setas"),
            (UIA_ScrollPatternId, "rolar"),
            (UIA_TextPatternId, "ler por linha, palavra e letra"),
            (UIA_GridItemPatternId, "andar pela tabela"),
        ]
        .into_iter()
        .filter(|(id, _)| tem(*id))
        .map(|x| x.1)
        .collect()
    }

    fn focar(&self, e: &El) -> std::result::Result<(), String> {
        if crate::travado() {
            return Err("Nos testes o foco não muda".into());
        }
        unsafe { e.SetFocus() }.map_err(|e| e.message())
    }

    fn texto(&self, e: &El, no_cursor: bool) -> Option<Box<dyn Texto>> {
        unsafe {
            if e.CurrentIsPassword().is_ok_and(|b| b.as_bool()) {
                return None;
            }
            let p: IUIAutomationTextPattern = Self::padrao(e, UIA_TextPatternId)?;
            let doc = p.DocumentRange().ok()?;
            let mut r = None;
            if no_cursor {
                if let Some(p2) = Self::padrao::<IUIAutomationTextPattern2>(e, UIA_TextPattern2Id) {
                    r = p2.GetCaretRange(&mut Default::default()).ok();
                }
                if r.is_none() {
                    r = p.GetSelection().ok().filter(|s| s.Length().unwrap_or(0) > 0).and_then(|s| s.GetElement(0).ok());
                }
            }
            let r = match r {
                Some(r) => r,
                None => doc.Clone().ok()?,
            };
            r.MoveEndpointByRange(TextPatternRangeEndpoint_End, &r, TextPatternRangeEndpoint_Start).ok()?;
            Some(Box::new(Faixa { doc, em: r }))
        }
    }

    fn selecao(&self, e: &El) -> String {
        unsafe {
            if e.CurrentIsPassword().is_ok_and(|b| b.as_bool()) {
                return String::new();
            }
            let Some(p) = Self::padrao::<IUIAutomationTextPattern>(e, UIA_TextPatternId) else { return String::new() };
            let Ok(v) = p.GetSelection() else { return String::new() };
            (0..v.Length().unwrap_or(0)).filter_map(|i| v.GetElement(i).ok()).map(|r| s(r.GetText(20_000))).collect::<Vec<_>>().join(" ")
        }
    }

    fn celula(&self, e: &El) -> Option<Celula> {
        unsafe {
            let (_, g) = self.na_grade(e)?;
            let t = g.CurrentContainingGrid().ok()?;
            let t: Option<IUIAutomationGridPattern> = Self::padrao(&t, UIA_GridPatternId);
            Some(Celula {
                linha: g.CurrentRow().ok()?,
                coluna: g.CurrentColumn().ok()?,
                linhas: t.as_ref().and_then(|t| t.CurrentRowCount().ok()).unwrap_or(0),
                colunas: t.as_ref().and_then(|t| t.CurrentColumnCount().ok()).unwrap_or(0),
            })
        }
    }

    fn celula_em(&self, e: &El, l: i32, c: i32) -> Option<El> {
        unsafe {
            let t = self.na_grade(e)?.1.CurrentContainingGrid().ok()?;
            Self::padrao::<IUIAutomationGridPattern>(&t, UIA_GridPatternId)?.GetItem(l, c).ok()
        }
    }

    fn cabecalho(&self, e: &El, da_linha: bool) -> Option<String> {
        unsafe {
            let (c, _) = self.na_grade(e)?;
            let t: IUIAutomationTableItemPattern = Self::padrao(&c, UIA_TableItemPatternId)?;
            let v = if da_linha { t.GetCurrentRowHeaderItems() } else { t.GetCurrentColumnHeaderItems() }.ok()?;
            let n: Vec<String> = (0..v.Length().ok()?).filter_map(|i| v.GetElement(i).ok()).map(|x| s(x.CurrentName())).filter(|n| !n.is_empty()).collect();
            (!n.is_empty()).then(|| n.join(", "))
        }
    }

    fn ligado(&self, e: &El) -> Option<El> {
        [UIA_ControllerForPropertyId, UIA_DescribedByPropertyId, UIA_FlowsToPropertyId].into_iter().find_map(|p| self.lista_de(e, p))
    }

    fn anotacao(&self, e: &El) -> Option<El> {
        self.lista_de(e, UIA_AnnotationObjectsPropertyId)
    }

    fn colunas(&self, e: &El) -> Vec<(String, String)> {
        if !unsafe { e.CurrentProcessId() }.is_ok_and(|p| crate::sistema::e_outlook(p as u32)) {
            return vec![];
        }
        let mut v = vec![];
        let mut c = self.filho(e, false);
        while let Some(x) = c.filter(|_| v.len() < 20) {
            let i = self.info(&x);
            let valor = if i.valor.trim().is_empty() { i.nome } else { i.valor };
            if !valor.trim().is_empty() && let Some(t) = self.cabecalho(&x, false) {
                v.push((t, valor));
            }
            c = self.irmao(&x, 1);
        }
        v
    }

    fn mapa(&self, raiz: &El) -> Vec<(String, (i32, i32, i32, i32))> {
        let pedir = || unsafe {
            // Tudo em um pedido só: item a item levaria segundos.
            let c = self.a.CreateCacheRequest()?;
            for p in [UIA_NamePropertyId, UIA_BoundingRectanglePropertyId, UIA_IsOffscreenPropertyId, UIA_IsKeyboardFocusablePropertyId] {
                c.AddProperty(p)?;
            }
            raiz.FindAllBuildCache(TreeScope_Descendants, &self.a.ControlViewCondition()?, &c)
        };
        let Ok(l) = pedir() else { return vec![] };
        let sim = |b: Result<windows::core::BOOL>| b.is_ok_and(|b| b.as_bool());
        unsafe {
            (0..l.Length().unwrap_or(0).min(1500))
                .filter_map(|i| l.GetElement(i).ok())
                .filter(|e| !sim(e.CachedIsOffscreen()))
                .map(|e| (s(e.CachedName()), sim(e.CachedIsKeyboardFocusable()), e.CachedBoundingRectangle().unwrap_or_default()))
                // Sem nome só interessa quando a pessoa pode parar no item.
                .filter(|(n, foco, r)| (*foco || !n.trim().is_empty()) && r.right > r.left && r.bottom > r.top)
                .map(|(n, _, r)| (n, (r.left, r.top, r.right - r.left, r.bottom - r.top)))
                .collect()
        }
    }

    fn todos(&self, raiz: &El, alvo: Alvo) -> Vec<El> {
        let Some(c) = self.condicao(alvo) else { return Vec::new() };
        unsafe {
            let Ok(v) = raiz.FindAll(TreeScope_Descendants, &c) else { return Vec::new() };
            (0..v.Length().unwrap_or(0).min(2000)).filter_map(|i| v.GetElement(i).ok()).collect()
        }
    }
}

struct Faixa {
    doc: IUIAutomationTextRange,
    em: IUIAutomationTextRange,
}

fn unidade(u: Unidade) -> TextUnit {
    match u {
        Unidade::Letra => TextUnit_Character,
        Unidade::Palavra => TextUnit_Word,
        Unidade::Linha => TextUnit_Line,
        Unidade::Frase | Unidade::Paragrafo => TextUnit_Paragraph,
        Unidade::Pagina => TextUnit_Page,
    }
}

impl Faixa {
    /// O parágrafo e quantas letras dele já passaram.
    fn paragrafo(&self) -> Option<(IUIAutomationTextRange, String, usize)> {
        unsafe {
            let p = self.em.Clone().ok()?;
            p.ExpandToEnclosingUnit(TextUnit_Paragraph).ok()?;
            let antes = p.Clone().ok()?;
            antes.MoveEndpointByRange(TextPatternRangeEndpoint_End, &self.em, TextPatternRangeEndpoint_Start).ok()?;
            Some((p.clone(), s(p.GetText(20_000)), s(antes.GetText(20_000)).chars().count()))
        }
    }
}

impl Texto for Faixa {
    fn andar(&mut self, u: Unidade, n: i32) -> bool {
        unsafe {
            // O Windows não conhece frases: elas saem do parágrafo.
            if u == Unidade::Frase
                && let Some((p, t, feitas)) = self.paragrafo()
            {
                let mut solto = Solto::novo(&t);
                for _ in 0..feitas {
                    solto.andar(Unidade::Letra, 1);
                }
                if solto.andar(Unidade::Frase, n) {
                    let k = solto.ate_aqui().chars().count() as i32;
                    let _ = p.MoveEndpointByRange(TextPatternRangeEndpoint_End, &p, TextPatternRangeEndpoint_Start);
                    let _ = p.Move(TextUnit_Character, k);
                    self.em = p;
                    return true;
                }
            }
            let _ = self.em.ExpandToEnclosingUnit(unidade(u));
            let andou = self.em.Move(unidade(u), n).unwrap_or(0) != 0;
            let _ = self.em.MoveEndpointByRange(TextPatternRangeEndpoint_End, &self.em, TextPatternRangeEndpoint_Start);
            if u == Unidade::Frase && n < 0 && andou && let Some((_, t, _)) = self.paragrafo() {
                // Voltou um parágrafo: para na última frase dele.
                let mut solto = Solto::novo(&t);
                solto.ponta(true);
                solto.andar(Unidade::Frase, 0);
                let _ = self.em.Move(TextUnit_Character, solto.ate_aqui().chars().count() as i32);
            }
            andou
        }
    }

    fn ler(&self, u: Unidade) -> String {
        unsafe {
            if u == Unidade::Frase
                && let Some((_, t, feitas)) = self.paragrafo()
            {
                let mut solto = Solto::novo(&t);
                for _ in 0..feitas {
                    solto.andar(Unidade::Letra, 1);
                }
                return solto.ler(Unidade::Frase);
            }
            let Ok(r) = self.em.Clone() else { return String::new() };
            let _ = r.ExpandToEnclosingUnit(unidade(u));
            s(r.GetText(50_000))
        }
    }

    fn ponta(&mut self, fim: bool) {
        let p = if fim { TextPatternRangeEndpoint_End } else { TextPatternRangeEndpoint_Start };
        unsafe {
            for x in [TextPatternRangeEndpoint_Start, TextPatternRangeEndpoint_End] {
                let _ = self.em.MoveEndpointByRange(x, &self.doc, p);
            }
        }
    }

    fn ate_aqui(&self) -> String {
        unsafe {
            let Ok(r) = self.doc.Clone() else { return String::new() };
            let _ = r.MoveEndpointByRange(TextPatternRangeEndpoint_End, &self.em, TextPatternRangeEndpoint_Start);
            s(r.GetText(200_000))
        }
    }

    fn formato(&self) -> String {
        unsafe {
            let Ok(r) = self.em.Clone() else { return String::new() };
            let _ = r.ExpandToEnclosingUnit(TextUnit_Character);
            let v = |id| r.GetAttributeValue(id).ok();
            let mut p = Vec::new();
            if let Some(f) = v(UIA_FontNameAttributeId).and_then(|v| BSTR::try_from(&v).ok()).filter(|f| !f.is_empty()) {
                p.push(format!("fonte {f}"));
            }
            if let Some(t) = v(UIA_FontSizeAttributeId).and_then(|v| f64::try_from(&v).ok()).filter(|t| *t > 0.0) {
                p.push(format!("tamanho {}", (t * 10.0).round() / 10.0));
            }
            if v(UIA_FontWeightAttributeId).and_then(|v| i32::try_from(&v).ok()).is_some_and(|p| p >= 600) {
                p.push("negrito".into());
            }
            if v(UIA_IsItalicAttributeId).and_then(|v| bool::try_from(&v).ok()) == Some(true) {
                p.push("itálico".into());
            }
            if v(UIA_UnderlineStyleAttributeId).and_then(|v| i32::try_from(&v).ok()).is_some_and(|u| u > 0) {
                p.push("sublinhado".into());
            }
            if let Some(c) = v(UIA_ForegroundColorAttributeId).filter(|v| v.vt() == VT_I4).and_then(|v| i32::try_from(&v).ok()) {
                p.push(format!("cor {}", cor(c as u32)));
            }
            if let Some(a) = v(UIA_HorizontalTextAlignmentAttributeId).filter(|v| v.vt() == VT_I4).and_then(|v| i32::try_from(&v).ok()) {
                p.push(["à esquerda", "no centro", "à direita", "justificado"].get(a.max(0) as usize).copied().unwrap_or_default().into());
            }
            if let Some(l) = v(UIA_AnnotationTypesAttributeId) {
                p.extend(anotacoes(&l));
            }
            p.retain(|x| !x.is_empty());
            p.join(", ")
        }
    }
}

/// Comentário, erro de ortografia e afins no trecho.
fn anotacoes(v: &VARIANT) -> Vec<String> {
    let mut n = vec![0i32; unsafe { VariantGetElementCount(v) }.min(16) as usize];
    let mut lidos = 0;
    if n.is_empty() || unsafe { VariantToInt32Array(v, &mut n, &mut lidos) }.is_err() {
        return vec![];
    }
    n.iter().take(lidos as usize).filter_map(|n| anotacao(*n)).map(String::from).collect()
}

fn anotacao(n: i32) -> Option<&'static str> {
    Some(match n {
        60001 => "erro de ortografia",
        60002 => "erro de gramática",
        60003 => "com comentário",
        60008 => "realçado",
        60011 => "texto inserido",
        60012 => "texto excluído",
        60014 => "mudança de formatação",
        _ => return None,
    })
}

/// Nome aproximado de uma cor 0xBBGGRR.
pub fn cor(c: u32) -> &'static str {
    let (r, g, b) = ((c & 255) as i32, (c >> 8 & 255) as i32, (c >> 16 & 255) as i32);
    const N: [(&str, i32, i32, i32); 13] = [
        ("preto", 0, 0, 0),
        ("branco", 255, 255, 255),
        ("cinza", 128, 128, 128),
        ("cinza-claro", 200, 200, 200),
        ("vermelho", 220, 20, 20),
        ("verde", 20, 160, 40),
        ("azul", 20, 60, 220),
        ("azul-claro", 90, 170, 250),
        ("amarelo", 250, 220, 20),
        ("laranja", 250, 140, 20),
        ("roxo", 130, 30, 170),
        ("rosa", 250, 130, 180),
        ("marrom", 130, 70, 20),
    ];
    N.iter().min_by_key(|x| (x.1 - r).pow(2) + (x.2 - g).pow(2) + (x.3 - b).pow(2)).map_or("", |x| x.0)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn anotacoes_do_texto() {
        assert_eq!((anotacao(60003), anotacao(60001), anotacao(1)), (Some("com comentário"), Some("erro de ortografia"), None));
        assert!(anotacoes(&VARIANT::default()).is_empty());
    }

    #[test]
    fn cores_e_marcos() {
        assert_eq!((cor(0), cor(0xFFFFFF), cor(0x0000FF)), ("preto", "branco", "vermelho"));
        assert_eq!(marco(80002, String::new()), "principal");
        assert_eq!(marco(80000, "rodapé".into()), "rodapé");
    }

    /// Só leitura, e só de uma janela criada aqui mesmo: prova o caminho com UI Automation real.
    #[test]
    #[ignore = "usa o UI Automation do Windows em uma janela própria"]
    fn le_uma_janela_propria() {
        use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
        use windows::Win32::UI::WindowsAndMessaging::*;
        use windows::core::w;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || unsafe {
            // Fora da tela e sem ativar: nada aparece.
            let j = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, w!("STATIC"), w!("Prova"), WS_POPUP, -30000, -30000, 300, 200, None, None, None, None).unwrap();
            let v = WS_CHILD | WS_VISIBLE;
            CreateWindowExW(Default::default(), w!("BUTTON"), w!("Salvar"), v, 0, 0, 90, 30, Some(j), None, None, None).unwrap();
            CreateWindowExW(Default::default(), w!("EDIT"), w!("Bom dia. Tudo bem?"), v, 0, 40, 200, 30, Some(j), None, None, None).unwrap();
            CreateWindowExW(Default::default(), w!("EDIT"), w!("segredo"), v | WINDOW_STYLE(ES_PASSWORD as u32), 0, 80, 200, 30, Some(j), None, None, None).unwrap();
            let _ = ShowWindow(j, SW_SHOWNOACTIVATE);
            tx.send(j.0 as isize).unwrap();
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).as_bool() {
                DispatchMessageW(&m);
            }
        });
        let j = windows::Win32::Foundation::HWND(rx.recv().unwrap() as *mut _);
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let u = Uia::novo().unwrap();
        let raiz = u.de_janela(j).unwrap();
        let mut e = raiz.clone();
        let mut ditos = vec![];
        let mut texto = None;
        while let Some((x, i)) = andar(&u, &e, &raiz, true, |i| !i.nome.is_empty() || !i.valor.is_empty() || i.senha) {
            ditos.push(i.dizer(3));
            if i.tipo == EDICAO && !i.senha {
                texto = u.texto(&x, false);
            }
            assert!(!i.senha || u.texto(&x, false).is_none());
            e = x;
        }
        println!("{ditos:?}");
        assert!(ditos.iter().any(|d| d.starts_with("Salvar, botão")));
        let mapa = u.mapa(&raiz);
        println!("{mapa:?}");
        assert!(mapa.iter().all(|x| !x.0.contains("segredo")));
        assert!(u.colunas(&raiz).is_empty() && u.anotacao(&raiz).is_none());
        assert!(ditos.iter().all(|d| !d.contains("segredo")));
        let mut t = texto.expect("caixa de texto");
        assert_eq!(t.ler(Unidade::Palavra).trim(), "Bom");
        assert!(t.andar(Unidade::Frase, 1));
        assert_eq!(t.ler(Unidade::Frase).trim(), "Tudo bem?");
        assert_eq!(t.ler(Unidade::Letra), "T");
        println!("{}", t.formato());
    }
}
