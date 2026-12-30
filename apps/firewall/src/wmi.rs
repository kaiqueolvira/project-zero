//! Cliente WMI pequeno (IWbemServices), só para consultas.

use std::collections::HashMap;
use windows::Win32::System::Com::*;
use windows::Win32::System::Ole::*;
use windows::Win32::System::Variant::*;
use windows::Win32::System::Wmi::*;
use windows::core::{BSTR, Error, HRESULT, PCWSTR, Result};

pub const REDE: &str = r"root\StandardCimv2";

/// Valor lido do WMI.
#[derive(Clone, Debug, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Int(i64),
    Texto(String),
    Textos(Vec<String>),
    Ints(Vec<i64>),
}

/// COM ligado nesta thread (as leituras rodam em threads próprias).
pub struct Com(bool);

impl Com {
    pub fn novo() -> Com {
        Com(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() }
        }
    }
}

#[derive(Debug, Default)]
pub struct Linha(HashMap<String, Valor>);

impl Linha {
    fn v(&self, n: &str) -> &Valor {
        self.0.get(n).unwrap_or(&Valor::Nulo)
    }
    pub fn int(&self, n: &str) -> Option<i64> {
        match self.v(n) {
            Valor::Int(i) => Some(*i),
            Valor::Texto(t) => t.parse().ok(),
            _ => None,
        }
    }
    pub fn texto(&self, n: &str) -> Option<String> {
        if let Valor::Texto(t) = self.v(n) { Some(t.clone()) } else { None }
    }
    pub fn textos(&self, n: &str) -> Vec<String> {
        match self.v(n) {
            Valor::Textos(t) => t.clone(),
            Valor::Texto(t) => vec![t.clone()],
            _ => Vec::new(),
        }
    }
}

pub struct Wmi(IWbemServices);

impl Wmi {
    pub fn abrir(espaco: &str) -> Result<Wmi> {
        unsafe {
            let loc: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
            let vazio = BSTR::new();
            let s = loc.ConnectServer(&BSTR::from(espaco), &vazio, &vazio, &vazio, WBEM_FLAG_CONNECT_USE_MAX_WAIT.0, &vazio, None)?;
            CoSetProxyBlanket(
                &s,
                10, // RPC_C_AUTHN_WINNT
                0, // RPC_C_AUTHZ_NONE
                PCWSTR::null(),
                RPC_C_AUTHN_LEVEL_PKT_PRIVACY,
                RPC_C_IMP_LEVEL_IMPERSONATE,
                None,
                EOAC_NONE,
            )?;
            Ok(Wmi(s))
        }
    }

    pub fn consultar(&self, wql: &str) -> Result<Vec<Linha>> {
        let mut v = Vec::new();
        unsafe {
            let e = self.0.ExecQuery(&BSTR::from("WQL"), &BSTR::from(wql), WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY, None)?;
            loop {
                let mut o = [None];
                let mut n = 0;
                // 20 s por item: um provedor travado não prende a thread para sempre.
                let hr = e.Next(20_000, &mut o, &mut n);
                hr.ok()?;
                if hr.0 == WBEM_S_TIMEDOUT.0 {
                    return Err(Error::new(HRESULT(WBEM_S_TIMEDOUT.0), "o Windows demorou demais para responder"));
                }
                let Some(o) = o[0].take().filter(|_| n > 0) else { break };
                v.push(ler_objeto(&o)?);
            }
        }
        Ok(v)
    }
}

unsafe fn ler_objeto(o: &IWbemClassObject) -> Result<Linha> {
    unsafe {
        let mut m = HashMap::new();
        o.BeginEnumeration(WBEM_FLAG_NONSYSTEM_ONLY.0)?;
        loop {
            let mut nome = BSTR::new();
            let mut v = VARIANT::default();
            let (mut t, mut f) = (0, 0);
            o.Next(0, &mut nome, &mut v, &mut t, &mut f)?;
            if nome.is_empty() {
                break;
            }
            m.insert(nome.to_string(), valor(&v));
        }
        let _ = o.EndEnumeration();
        Ok(Linha(m))
    }
}

/// VARIANT → `Valor`.
pub unsafe fn valor(v: &VARIANT) -> Valor {
    unsafe {
        let a: &VARIANT_0_0 = &v.Anonymous.Anonymous;
        let d = &a.Anonymous;
        let vt = a.vt.0;
        if vt & VT_ARRAY.0 != 0 {
            return lista(d.parray, vt & !VT_ARRAY.0);
        }
        match VARENUM(vt) {
            VT_BOOL => Valor::Bool(d.boolVal.as_bool()),
            VT_UI1 => Valor::Int(d.bVal as i64),
            VT_I2 => Valor::Int(d.iVal as i64),
            VT_UI2 => Valor::Int(d.uiVal as i64),
            VT_I4 => Valor::Int(d.lVal as i64),
            VT_UI4 => Valor::Int(d.ulVal as i64),
            VT_I8 => Valor::Int(d.llVal),
            VT_BSTR => Valor::Texto(d.bstrVal.to_string()),
            _ => Valor::Nulo,
        }
    }
}

unsafe fn lista(p: *const SAFEARRAY, vt: u16) -> Valor {
    unsafe {
        if p.is_null() {
            return Valor::Nulo;
        }
        let (Ok(ini), Ok(fim)) = (SafeArrayGetLBound(p, 1), SafeArrayGetUBound(p, 1)) else { return Valor::Nulo };
        if VARENUM(vt) == VT_BSTR {
            let mut r = Vec::new();
            for i in ini..=fim {
                let mut b = BSTR::new();
                if SafeArrayGetElement(p, &i, &mut b as *mut BSTR as *mut _).is_ok() {
                    r.push(b.to_string());
                }
            }
            return Valor::Textos(r);
        }
        let tam = SafeArrayGetElemsize(p);
        if !matches!(VARENUM(vt), VT_UI1 | VT_I2 | VT_UI2 | VT_I4 | VT_UI4) || tam > 4 {
            return Valor::Nulo;
        }
        let mut r = Vec::new();
        for i in ini..=fim {
            let mut x = 0i64;
            if SafeArrayGetElement(p, &i, &mut x as *mut i64 as *mut _).is_ok() {
                r.push(x);
            }
        }
        Valor::Ints(r)
    }
}
