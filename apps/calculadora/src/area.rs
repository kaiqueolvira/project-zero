//! Área de transferência. Em teste (`fluent::em_teste()`) usa uma de mentira, só deste
//! processo: a da pessoa não é lida nem mudada.

use std::cell::RefCell;

thread_local! {
    static FALSA: RefCell<Option<String>> = const { RefCell::new(None) };
}

fn falsa() -> bool {
    cfg!(test) || fluent::em_teste()
}

pub fn copiar(t: String) -> bool {
    if falsa() {
        FALSA.with(|f| *f.borrow_mut() = Some(t));
        return true;
    }
    arboard::Clipboard::new().and_then(|mut c| c.set_text(t)).is_ok()
}

pub fn ler() -> Option<String> {
    if falsa() {
        return FALSA.with(|f| f.borrow().clone());
    }
    arboard::Clipboard::new().ok()?.get_text().ok()
}

pub fn copiar_imagem(w: usize, h: usize, rgba: Vec<u8>) -> bool {
    if falsa() {
        return true;
    }
    arboard::Clipboard::new().and_then(|mut c| c.set_image(arboard::ImageData { width: w, height: h, bytes: rgba.into() })).is_ok()
}
