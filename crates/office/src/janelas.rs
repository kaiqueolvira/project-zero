//! Janelas abertas do pacote: listar, trazer para a frente, dividir a tela e pôr duas lado a lado.
use anyhow::{bail, Result};
use serde_json::{json, Value};
use so_core::{cmd, Cmd, Ctx};
type H = isize;
#[repr(C)] #[derive(Default, Clone, Copy)] struct Rect { e: i32, t: i32, d: i32, b: i32 }
#[link(name = "user32")] unsafe extern "system" {
    fn EnumWindows(f: extern "system" fn(H, isize) -> i32, p: isize) -> i32; fn GetWindowThreadProcessId(h: H, p: *mut u32) -> u32; fn IsWindowVisible(h: H) -> i32; fn GetWindowTextW(h: H, s: *mut u16, n: i32) -> i32;
    fn ShowWindow(h: H, c: i32) -> i32; fn SetWindowPos(h: H, z: H, x: i32, y: i32, l: i32, a: i32, f: u32) -> i32; fn SetForegroundWindow(h: H) -> i32; fn SetPropW(h: H, k: *const u16, v: H) -> i32; fn GetPropW(h: H, k: *const u16) -> H; fn RemovePropW(h: H, k: *const u16) -> H; fn SystemParametersInfoW(a: u32, b: u32, c: *mut Rect, d: u32) -> i32;
}
#[link(name = "kernel32")] unsafe extern "system" { fn OpenProcess(a: u32, i: i32, p: u32) -> H; fn CloseHandle(h: H) -> i32; fn QueryFullProcessImageNameW(h: H, f: u32, s: *mut u16, n: *mut u32) -> i32; }
extern "system" fn junta(h: H, p: isize) -> i32 { unsafe { (*(p as *mut Vec<H>)).push(h); } 1 }
/// Marca posta na janela que a pessoa ocultou: sem ela, uma janela invisível é só peça interna.
fn marca() -> Vec<u16> { "SuperOffice.oculta\0".encode_utf16().collect() }
/// Só as janelas deste mesmo programa: as que estão à vista, ou as que a pessoa ocultou.
fn abertas(ocultas: bool) -> Vec<(H, String, u32)> {
    let eu = std::env::current_exe().map(|p| p.to_string_lossy().to_lowercase()).unwrap_or_default(); let mut v: Vec<H> = vec![]; unsafe { EnumWindows(junta, &mut v as *mut _ as isize); }
    v.into_iter().filter_map(|h| unsafe {
        if ocultas == (IsWindowVisible(h) != 0) || ocultas && GetPropW(h, marca().as_ptr()) == 0 { return None } let mut t = [0u16; 400]; let n = GetWindowTextW(h, t.as_mut_ptr(), 400); if n <= 0 { return None } let mut p = 0; GetWindowThreadProcessId(h, &mut p); let q = OpenProcess(0x1000, 0, p); if q == 0 { return None }
        let mut s = [0u16; 1000]; let mut k = 1000; let ok = QueryFullProcessImageNameW(q, 0, s.as_mut_ptr(), &mut k); CloseHandle(q); if ok == 0 || String::from_utf16_lossy(&s[..k as usize]).to_lowercase() != eu { return None } Some((h, String::from_utf16_lossy(&t[..n as usize]), p))
    }).collect()
}
/// Qual janela ocultar: a pedida, ou a deste processo. A última à vista fica, senão não haveria por onde reexibir.
fn qual_oculta(v: &[(H, u32)], id: Option<H>, eu: u32) -> Result<H> { let h = match id { Some(i) => v.iter().find(|x| x.0 == i), None => v.iter().find(|x| x.1 == eu) }.ok_or_else(|| anyhow::anyhow!("essa janela já foi fechada"))?.0; if v.len() < 2 { bail!("esta é a única janela à vista: abra outra antes de ocultar") } Ok(h) }
/// Retângulos para `n` janelas na área livre da tela.
fn divide(r: Rect, n: usize, modo: &str) -> Vec<Rect> {
    let (l, a) = (r.d - r.e, r.b - r.t);
    // Em cascata: cada janela um pouco abaixo e à direita da anterior.
    if modo == "cascata" { return (0..n as i32).map(|i| { let (e, t) = (r.e + 32 * (i % 10), r.t + 32 * (i % 10)); Rect { e, t, d: e + l * 2 / 3, b: t + a * 2 / 3 } }).collect() }
    let (nc, nl) = match modo { "lado" => (n, 1), "empilhar" => (1, n), _ => { let c = (n as f64).sqrt().ceil() as usize; (c, n.div_ceil(c)) } };
    (0..n).map(|i| { let (c, k) = ((i % nc) as i32, (i / nc) as i32); let na_linha = if k as usize == nl - 1 { n - (nl - 1) * nc } else { nc } as i32; let w = l / na_linha; let h = a / nl as i32; Rect { e: r.e + c * w, t: r.t + k * h, d: r.e + (c + 1) * w, b: r.t + (k + 1) * h } }).collect()
}
fn janelas(c: &Ctx, a: &Value) -> Result<Value> {
    let v = abertas(false); let js = |v: &[(H, String, u32)]| json!(v.iter().map(|(h, t, _)| json!({"id":h,"titulo":t})).collect::<Vec<_>>()); let lista = js(&v);
    match a["acao"].as_str().unwrap_or("listar") {
        "listar" => Ok(json!({"janelas":lista,"ocultas":js(&abertas(true))})),
        "ocultar" => { let h = qual_oculta(&v.iter().map(|x| (x.0, x.2)).collect::<Vec<_>>(), a["id"].as_i64().map(|x| x as H), std::process::id())?; if !c.headless { unsafe { SetPropW(h, marca().as_ptr(), 1); ShowWindow(h, 0); } } Ok(json!({"ok":true})) }
        "reexibir" => { let id = a["id"].as_i64().unwrap_or(0) as H; if !abertas(true).iter().any(|x| x.0 == id) { bail!("essa janela não está oculta") } if !c.headless { unsafe { RemovePropW(id, marca().as_ptr()); ShowWindow(id, 5); SetForegroundWindow(id); } } Ok(json!({"ok":true})) }
        "focar" => { let id = a["id"].as_i64().unwrap_or(0) as H; if !v.iter().any(|x| x.0 == id) { bail!("essa janela já foi fechada") } if !c.headless { unsafe { ShowWindow(id, 9); SetForegroundWindow(id); } } Ok(json!({"ok":true})) }
        m @ ("organizar" | "lado" | "empilhar" | "cascata") => {
            let mut r = Rect { e: 0, t: 0, d: 1920, b: 1040 }; unsafe { SystemParametersInfoW(0x30, 0, &mut r, 0); } let v = if m == "lado" { v.into_iter().take(2).collect() } else { v };
            // Sem tela (testes) só devolve o plano.
            let n = if c.headless { a["quantas"].as_u64().unwrap_or(v.len() as u64) as usize } else { v.len() }; if n == 0 { bail!("nenhuma janela aberta") } let q = divide(r, n.min(64), m);
            if !c.headless { for ((h, ..), z) in v.iter().zip(&q) { unsafe { ShowWindow(*h, 9); SetWindowPos(*h, 0, z.e, z.t, z.d - z.e, z.b - z.t, 0x14); } } } Ok(json!({"janelas":lista,"plano":q.iter().map(|z| json!([z.e, z.t, z.d - z.e, z.b - z.t])).collect::<Vec<_>>()}))
        }
        x => bail!("ação desconhecida: {x}"),
    }
}
pub fn comando() -> Cmd { cmd("janelas", "Janelas abertas do pacote: listar, focar {id}, organizar (todas em grade), lado (as duas da frente lado a lado), empilhar, cascata, ocultar {id?} ou reexibir {id}", json!({"acao":{"type":"string","enum":["listar","focar","organizar","lado","empilhar","cascata","ocultar","reexibir"]},"id":{"type":"integer"},"quantas":{"type":"integer","description":"Só nos testes sem tela"}}), &[], false, janelas) }
#[cfg(test)] mod testes { use super::*;
    #[test] fn oculta_a_certa() { let v = [(10, 1), (20, 2)]; assert_eq!(qual_oculta(&v, None, 2).unwrap(), 20); assert_eq!(qual_oculta(&v, Some(10), 2).unwrap(), 10); assert!(qual_oculta(&v, Some(30), 2).is_err()); assert!(qual_oculta(&v[..1], None, 1).is_err()); }
}
