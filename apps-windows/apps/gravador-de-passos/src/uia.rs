//! O que está debaixo do clique, pela UI Automation, e se há campo de senha à vista. Só lê
//! nome, tipo e lugar dos controles: o valor de um campo nunca é pedido. Roda numa linha à
//! parte; se um programa não responde, a pergunta é abandonada e vale "não sei".

use crate::passo::{Alvo, Resposta, Ret, Senha, e_campo, nome_permitido, uma_linha};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, IsWindow, IsWindowVisible};
use windows::core::{Interface, Result};

pub struct Pergunta {
    pub ponto: Option<(i32, i32)>,
    /// Janelas em que procurar campo de senha.
    pub conferir: Vec<isize>,
    pub volta: Sender<Resposta>,
}

/// Quem responde. Trocado por outro quando fica preso num programa travado.
pub struct Atendente {
    fila: Option<Sender<Pergunta>>,
    vivos: Arc<AtomicUsize>,
}

/// Linhas presas ao mesmo tempo. Passou disso, a resposta é "não sei" na hora.
const PRESAS: usize = 4;

impl Atendente {
    pub fn novo() -> Atendente {
        Atendente { fila: None, vivos: Arc::default() }
    }

    pub fn pergunta(&mut self, ponto: Option<(i32, i32)>, conferir: Vec<isize>) -> Receiver<Resposta> {
        let (volta, rx) = channel();
        if crate::protegido() {
            return rx;
        }
        if self.fila.is_none() && self.vivos.load(Ordering::SeqCst) < PRESAS {
            let (tx, fila) = channel::<Pergunta>();
            let vivos = self.vivos.clone();
            vivos.fetch_add(1, Ordering::SeqCst);
            std::thread::spawn(move || {
                atende(fila);
                vivos.fetch_sub(1, Ordering::SeqCst);
            });
            self.fila = Some(tx);
        }
        // Sem ninguém para atender, `volta` cai aqui e quem espera sabe na hora.
        if let Some(f) = &self.fila
            && f.send(Pergunta { ponto, conferir, volta }).is_err()
        {
            self.fila = None;
        }
        rx
    }

    /// A resposta não veio a tempo: a próxima pergunta vai para uma linha nova.
    pub fn abandona(&mut self) {
        self.fila = None;
    }
}

fn atende(fila: Receiver<Pergunta>) {
    unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            return;
        }
        if let Ok(o) = Olho::novo() {
            while let Ok(p) = fila.recv() {
                let r = Resposta { alvo: p.ponto.and_then(|(x, y)| o.alvo(x, y)), senha: o.senha(&p.conferir) };
                let _ = p.volta.send(r);
            }
        }
        CoUninitialize();
    }
}

struct Olho {
    a: IUIAutomation,
    andador: IUIAutomationTreeWalker,
    de_senha: IUIAutomationCondition,
    documento: IUIAutomationCondition,
}

type El = IUIAutomationElement;

fn sim(b: Result<windows::core::BOOL>) -> bool {
    b.is_ok_and(|b| b.as_bool())
}

impl Olho {
    fn novo() -> Result<Olho> {
        unsafe {
            let a: IUIAutomation =
                CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER).or_else(|_| CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER))?;
            if let Ok(a2) = a.cast::<IUIAutomation2>() {
                let _ = a2.SetConnectionTimeout(1000);
                let _ = a2.SetTransactionTimeout(1500);
            }
            let andador = a.ControlViewWalker()?;
            let de_senha = a.CreateAndCondition(
                &a.CreatePropertyCondition(UIA_IsPasswordPropertyId, &VARIANT::from(true))?,
                &a.CreatePropertyCondition(UIA_IsOffscreenPropertyId, &VARIANT::from(false))?,
            )?;
            let documento = a.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(UIA_DocumentControlTypeId.0))?;
            Ok(Olho { a, andador, de_senha, documento })
        }
    }

    fn alvo(&self, x: i32, y: i32) -> Option<Alvo> {
        unsafe {
            let e = self.a.ElementFromPoint(POINT { x, y }).ok()?;
            let tipo = e.CurrentControlType().ok()?.0;
            let (campo, em_campo, em_documento) = self.acima(&e, tipo)?;
            // Do campo interessa o rótulo que o programa ligou a ele, nunca o conteúdo.
            let de = |e: &El| e.CurrentName().map(|n| uma_linha(&n.to_string(), 80)).unwrap_or_default();
            let nome = match &campo {
                Some(c) => self.rotulo(c).map(|r| de(&r)).unwrap_or_default(),
                None if nome_permitido(tipo, em_campo, em_documento) => de(&e),
                None => self.rotulo(&e).map(|r| de(&r)).unwrap_or_default(),
            };
            let r = campo.as_ref().unwrap_or(&e).CurrentBoundingRectangle().ok();
            let ret = r.map(|r| Ret { x: r.left, y: r.top, w: r.right.saturating_sub(r.left), h: r.bottom.saturating_sub(r.top) });
            Some(Alvo { nome, tipo, campo: campo.is_some(), ret: ret.filter(|r| r.w > 0 && r.h > 0) })
        }
    }

    #[allow(non_upper_case_globals)] // nomes das constantes do Windows
    /// Sobe até a janela: o campo que contém o ponto (se houver) e se está num documento.
    /// `None`: não deu para saber, e então não se guarda nome nenhum.
    fn acima(&self, e: &El, tipo: i32) -> Option<(Option<El>, bool, bool)> {
        unsafe {
            if e_campo(tipo) {
                return Some((Some(e.clone()), true, true));
            }
            let (mut a, mut doc) = (e.clone(), false);
            for _ in 0..64 {
                a = match self.andador.GetParentElement(&a) {
                    Ok(p) => p,
                    // Acabou: vazio chega como erro sem código.
                    Err(e) if e.code().is_ok() => return Some((None, false, doc)),
                    Err(_) => return None,
                };
                match a.CurrentControlType().ok()? {
                    UIA_EditControlTypeId => return Some((Some(a), true, doc)),
                    UIA_DocumentControlTypeId => doc = true,
                    _ => {}
                }
            }
            None
        }
    }

    /// O texto fixo que dá nome ao controle.
    fn rotulo(&self, e: &El) -> Option<El> {
        unsafe {
            let r = e.CurrentLabeledBy().ok()?;
            let t = r.CurrentControlType().ok()?.0;
            let (_, em_campo, _) = self.acima(&r, t)?;
            (!em_campo && t == UIA_TextControlTypeId.0).then_some(r)
        }
    }

    fn senha(&self, janelas: &[isize]) -> Senha {
        if janelas.is_empty() {
            return Senha::NaoSei;
        }
        let v: Vec<Senha> = janelas.iter().map(|h| self.senha_em(*h)).collect();
        if v.contains(&Senha::Sim) {
            Senha::Sim
        } else if v.contains(&Senha::NaoSei) {
            Senha::NaoSei
        } else {
            Senha::Nao
        }
    }

    fn senha_em(&self, h: isize) -> Senha {
        unsafe {
            let w = HWND(h as *mut _);
            let Ok(raiz) = self.a.ElementFromHandle(w) else { return Senha::NaoSei };
            match raiz.FindFirst(TreeScope_Subtree, &self.de_senha) {
                Ok(_) => return Senha::Sim,
                Err(e) if e.code().is_ok() => {}
                Err(_) => return Senha::NaoSei,
            }
            // Navegadores só montam a árvore da página depois da primeira pergunta. Página sem
            // nada dentro quer dizer "ainda não sei", não "não há senha".
            if crate::mundo::navegador(&classe(w)) {
                let com_pagina = raiz.FindFirst(TreeScope_Subtree, &self.documento).is_ok_and(|d| self.andador.GetFirstChildElement(&d).is_ok());
                if !com_pagina {
                    return Senha::NaoSei;
                }
            }
            // Se a janela sumiu no meio, a resposta não é sobre o que foi fotografado.
            if IsWindow(Some(w)).as_bool() && IsWindowVisible(w).as_bool() && !sim(raiz.CurrentIsPassword()) { Senha::Nao } else { Senha::NaoSei }
        }
    }
}

pub fn classe(h: HWND) -> String {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut b) }.clamp(0, 64) as usize;
    String::from_utf16_lossy(&b[..n])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn em_teste_ninguem_pergunta_nada() {
        let mut a = Atendente::novo();
        let r = a.pergunta(Some((0, 0)), vec![1]);
        assert!(r.recv().is_err(), "sem resposta: vale como não sei");
        assert!(a.fila.is_none() && a.vivos.load(Ordering::SeqCst) == 0);
    }
}
