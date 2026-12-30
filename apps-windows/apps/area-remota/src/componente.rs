//! Conversa com o componente de Área de Trabalho Remota do Windows (mstscax.dll).
//! As posições nas tabelas saíram da própria biblioteca de tipos da DLL.

use crate::plano::{Onde, Pedido, V, plano};
use std::ffi::c_void;
use windows::Win32::Foundation::{E_FAIL, VARIANT_BOOL};
use windows::Win32::System::Com::*;
use windows::Win32::System::Ole::DISPID_PROPERTYPUT;
use windows::Win32::System::Variant::VARIANT;
use windows::core::{BSTR, Error, GUID, HRESULT, HSTRING, IUnknown, Interface, PCWSTR, Result};

/// MsRdpClient11, 10 e 9 "NotSafeForScripting": o mais novo que existir.
pub const CLASSES: [GUID; 3] = [
    GUID::from_u128(0x1df7c823_b2d4_4b54_975a_f2ac5d7cf8b8),
    GUID::from_u128(0xa0c63c30_f08d_4ab4_907c_34905d770c7d),
    GUID::from_u128(0x8b918b82_7985_4c24_89df_c33ad2bbfbcd),
];
const NS3: GUID = GUID::from_u128(0xb3378d90_0728_45c7_8ed7_b6159fb92219);
const NS5: GUID = GUID::from_u128(0x4f6996d5_d7b1_412c_b0ff_063718566907);
const NS7: GUID = GUID::from_u128(0x71b4a60a_fe21_46d8_a39b_8e32ba0c5ecc);
const EXTRA: GUID = GUID::from_u128(0x302d8188_0052_4807_806a_362b628f9ac5);

fn variante(v: &V) -> VARIANT {
    match v {
        V::I(i) => VARIANT::from(*i),
        V::B(b) => VARIANT::from(*b),
        V::T(t) => VARIANT::from(t.as_str()),
    }
}

/// Objeto que atende por nome (IDispatch).
#[derive(Clone)]
pub struct Obj(pub IDispatch);

impl Obj {
    fn invocar(&self, nome: &str, modo: DISPATCH_FLAGS, args: &mut [VARIANT]) -> Result<VARIANT> {
        unsafe {
            let mut id = 0;
            let n = HSTRING::from(nome);
            self.0.GetIDsOfNames(&GUID::zeroed(), &PCWSTR(n.as_ptr()), 1, 0x0400, &mut id)?;
            // O IDispatch recebe os argumentos do último para o primeiro.
            args.reverse();
            let mut por = DISPID_PROPERTYPUT;
            let mut p = DISPPARAMS { rgvarg: args.as_mut_ptr(), cArgs: args.len() as u32, ..Default::default() };
            if modo == DISPATCH_PROPERTYPUT {
                p.rgdispidNamedArgs = &mut por;
                p.cNamedArgs = 1;
            }
            let mut r = VARIANT::default();
            self.0.Invoke(id, &GUID::zeroed(), 0x0400, modo, &p, Some(&mut r), None, None)?;
            Ok(r)
        }
    }

    pub fn por(&self, nome: &str, v: VARIANT) -> Result<()> {
        self.invocar(nome, DISPATCH_PROPERTYPUT, &mut [v]).map(|_| ())
    }

    pub fn pegar(&self, nome: &str) -> Result<VARIANT> {
        self.invocar(nome, DISPATCH_PROPERTYGET, &mut [])
    }

    pub fn chamar(&self, nome: &str, args: &mut [VARIANT]) -> Result<VARIANT> {
        self.invocar(nome, DISPATCH_METHOD, args)
    }

    pub fn inteiro(&self, nome: &str) -> i32 {
        self.pegar(nome).ok().and_then(|v| i32::try_from(&v).ok()).unwrap_or(0)
    }

    fn filho(&self, nome: &str) -> Result<Obj> {
        IDispatch::try_from(&self.pegar(nome)?).map(Obj)
    }
}

/// Interface sem IDispatch, chamada pela posição na tabela.
struct Tab(IUnknown);

impl Tab {
    fn de(o: &impl Interface, iid: &GUID) -> Result<Tab> {
        unsafe {
            let mut p = std::ptr::null_mut();
            o.query(iid, &mut p).ok()?;
            Ok(Tab(IUnknown::from_raw(p)))
        }
    }

    unsafe fn f(&self, i: usize) -> *const c_void {
        unsafe { *(*(self.0.as_raw() as *const *const *const c_void)).add(i) }
    }

    fn por_bool(&self, i: usize, v: bool) -> Result<()> {
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void, VARIANT_BOOL) -> HRESULT = std::mem::transmute(self.f(i));
            f(self.0.as_raw(), v.into()).ok()
        }
    }

    fn numero(&self, i: usize) -> Result<u32> {
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT = std::mem::transmute(self.f(i));
            let mut n = 0;
            f(self.0.as_raw(), &mut n).ok().map(|_| n)
        }
    }

    fn texto(&self, i: usize) -> Result<String> {
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void, *mut BSTR) -> HRESULT = std::mem::transmute(self.f(i));
            let mut b = BSTR::new();
            f(self.0.as_raw(), &mut b).ok().map(|_| b.to_string())
        }
    }

    fn objeto(&self, i: usize) -> Result<Tab> {
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void, *mut Option<IUnknown>) -> HRESULT = std::mem::transmute(self.f(i));
            let mut o = None;
            f(self.0.as_raw(), &mut o).ok()?;
            o.map(Tab).ok_or_else(|| E_FAIL.into())
        }
    }

    fn item(&self, i: usize, n: u32) -> Result<Tab> {
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void, u32, *mut Option<IUnknown>) -> HRESULT = std::mem::transmute(self.f(i));
            let mut o = None;
            f(self.0.as_raw(), n, &mut o).ok()?;
            o.map(Tab).ok_or_else(|| E_FAIL.into())
        }
    }

    fn propriedade(&self, nome: &str, v: &VARIANT) -> Result<()> {
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void, *mut c_void, *const VARIANT) -> HRESULT = std::mem::transmute(self.f(3));
            let n = BSTR::from(nome);
            f(self.0.as_raw(), std::mem::transmute_copy(&n), v).ok()
        }
    }
}

/// Passa o pedido inteiro ao componente. Devolve o que este Windows não aceitou (não vital).
pub fn preparar(raiz: &Obj, p: &Pedido) -> std::result::Result<Vec<&'static str>, String> {
    let erro = |o_que: &str, e: Error| format!("O Windows não aceitou \"{o_que}\": {}", e.message());
    let avancado = ["AdvancedSettings9", "AdvancedSettings8"].iter().find_map(|n| raiz.filho(n).ok());
    let avancado = avancado.ok_or("Este Windows não tem as opções avançadas da Área Remota")?;
    let seguro = raiz.filho("SecuredSettings3").map_err(|e| erro("SecuredSettings3", e))?;
    let transporte = ["TransportSettings4", "TransportSettings3"].iter().find_map(|n| raiz.filho(n).ok());
    let transporte = transporte.ok_or("Este Windows não tem as opções de gateway")?;
    let extra = Tab::de(&raiz.0, &EXTRA);
    let mut fora = Vec::new();
    for x in plano(p) {
        let v = variante(&x.valor);
        let r = match x.onde {
            Onde::Raiz => raiz.por(x.nome, v),
            Onde::Avancado => avancado.por(x.nome, v),
            Onde::Seguro => seguro.por(x.nome, v),
            Onde::Transporte => transporte.por(x.nome, v),
            Onde::Extra => extra.as_ref().map_err(|e| e.clone()).and_then(|t| t.propriedade(x.nome, &v)),
        };
        match r {
            Ok(()) => {}
            Err(e) if x.vital => return Err(erro(x.nome, e)),
            Err(_) => fora.push(x.nome),
        }
    }
    if let Ok(t) = &extra {
        // Escala do Windows remoto igual à deste monitor.
        let _ = t.propriedade("DesktopScaleFactor", &VARIANT::from(p.escala as u32));
        let _ = t.propriedade("DeviceScaleFactor", &VARIANT::from(100u32));
    }
    let o = &p.op;
    let ns = Tab::de(&raiz.0, &NS3).map_err(|e| erro("credenciais", e))?;
    // A senha é sempre pedida pela janela do próprio Windows; aqui ela nunca passa.
    ns.por_bool(19, o.pedir).map_err(|e| erro("PromptForCredentials", e))?;
    ns.por_bool(25, o.futuras).map_err(|e| erro("RedirectDynamicDrives", e))?;
    ns.por_bool(27, o.dispositivos).map_err(|e| erro("RedirectDynamicDevices", e))?;
    let unidades = ns.objeto(30).map_err(|e| erro("unidades", e))?;
    for i in 0..unidades.numero(5).unwrap_or(0) {
        let u = unidades.item(4, i).map_err(|e| erro("unidades", e))?;
        // Unidade que não dá para identificar fica de fora.
        let letra = u.texto(3).ok().and_then(|n| n.chars().next()).map(|c| c.to_ascii_uppercase());
        u.por_bool(4, letra.is_some_and(|l| p.letras.contains(&l))).map_err(|e| erro("unidades", e))?;
    }
    if let Ok(t) = Tab::de(&raiz.0, &NS5) {
        t.por_bool(53, o.tela_cheia && o.monitores_todos).map_err(|e| erro("UseMultimon", e))?;
        t.por_bool(63, true).map_err(|e| erro("AllowPromptingForCredentials", e))?;
    } else if o.monitores_todos {
        fora.push("UseMultimon");
    }
    match Tab::de(&raiz.0, &NS7).and_then(|t| t.objeto(67)) {
        Ok(c) => c.por_bool(9, o.cameras).map_err(|e| erro("câmeras", e))?,
        Err(_) if o.cameras => fora.push("câmeras"),
        Err(_) => {}
    }
    Ok(fora)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::plano::testes::exemplo;

    /// Cria o componente e entrega um pedido completo, sem janela e SEM conectar.
    #[test]
    #[ignore = "usa o componente do Windows, sem conectar"]
    fn componente_aceita_o_pedido() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let o = Obj(CoCreateInstance(&CLASSES[0], None, CLSCTX_INPROC_SERVER).unwrap());
            let mut p = exemplo();
            p.op.gateway_modo = 1;
            p.op.gateway = "gw.exemplo".into();
            p.op.programa = "calc.exe".into();
            p.op.cameras = true;
            p.op.usuario = "ana".into();
            println!("versão {:?}", BSTR::try_from(&o.pegar("Version").unwrap()));
            let r = preparar(&o, &p);
            println!("não aceitos: {r:?}");
            let r2 = preparar(&o, &Pedido { restrito: true, ..p });
            println!("admin restrito: {r2:?}");
            assert_eq!(o.inteiro("Connected"), 0);
            assert!(r.is_ok());
        }
    }
}
