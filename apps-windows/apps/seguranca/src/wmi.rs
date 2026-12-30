//! Cliente WMI pequeno (IWbemServices): consultas e chamadas de método, sem PowerShell.

use std::collections::HashMap;
use windows::Win32::Foundation::VARIANT_BOOL;
use windows::Win32::System::Com::*;
use windows::Win32::System::Ole::*;
use windows::Win32::System::Variant::*;
use windows::Win32::System::Wmi::*;
use windows::core::{BSTR, Error, HRESULT, HSTRING, PCWSTR, Result};

pub const DEFENDER: &str = r"root\Microsoft\Windows\Defender";
pub const TPM: &str = r"root\cimv2\Security\MicrosoftTpm";
pub const GUARDA: &str = r"root\Microsoft\Windows\DeviceGuard";
pub const CENTRAL: &str = r"root\SecurityCenter2";
pub const REDE: &str = r"root\StandardCimv2";
pub const CIM: &str = r"root\cimv2";

/// Valor lido do WMI ou mandado para um método.
#[derive(Clone, Debug, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Int(i64),
    U8(u8),
    Texto(String),
    Textos(Vec<String>),
    Ints(Vec<i64>),
    U8s(Vec<u8>),
    /// sint64[]: no WMI viaja como lista de textos.
    I64s(Vec<i64>),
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
    pub fn bool(&self, n: &str) -> Option<bool> {
        if let Valor::Bool(b) = self.v(n) { Some(*b) } else { None }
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
    pub fn ints(&self, n: &str) -> Vec<i64> {
        match self.v(n) {
            Valor::Ints(v) => v.clone(),
            Valor::Textos(t) => t.iter().filter_map(|x| x.parse().ok()).collect(),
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

    /// Chama um método estático de classe e devolve o `ReturnValue` (0 = certo).
    pub fn chamar(&self, classe: &str, metodo: &str, params: &[(&str, Valor)]) -> Result<u32> {
        if crate::travado() {
            return Err(Error::new(windows::Win32::Foundation::E_ABORT, "em teste, nenhuma ação é mandada ao Defender"));
        }
        unsafe {
            let mut c = None;
            self.0.GetObject(&BSTR::from(classe), WBEM_FLAG_RETURN_WBEM_COMPLETE, None, Some(&mut c), None)?;
            let c = c.ok_or_else(|| Error::new(HRESULT(WBEM_E_NOT_FOUND.0), "classe não encontrada"))?;
            let (mut assinatura, mut saida) = (None, None);
            c.GetMethod(&HSTRING::from(metodo), 0, &mut assinatura, &mut saida)?;
            let entrada = match assinatura {
                Some(a) => {
                    let i = a.SpawnInstance(0)?;
                    for (nome, valor) in params {
                        i.Put(&HSTRING::from(*nome), 0, &variante(valor)?, 0)?;
                    }
                    Some(i)
                }
                None => None,
            };
            let mut res = None;
            self.0.ExecMethod(&BSTR::from(classe), &BSTR::from(metodo), WBEM_FLAG_RETURN_WBEM_COMPLETE, None, entrada.as_ref(), Some(&mut res), None)?;
            match res {
                Some(r) => Ok(ler_objeto(&r)?.int("ReturnValue").unwrap_or(0) as u32),
                None => Ok(0),
            }
        }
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

unsafe fn vetor(vt: VARENUM, n: usize, por: impl Fn(*mut SAFEARRAY, i32) -> Result<()>) -> Result<VARIANT> {
    unsafe {
        let p = SafeArrayCreateVector(vt, 0, n as u32);
        if p.is_null() {
            return Err(Error::from_win32());
        }
        for i in 0..n {
            if let Err(e) = por(p, i as i32) {
                let _ = SafeArrayDestroy(p);
                return Err(e);
            }
        }
        let mut v = VARIANT::default();
        let a: &mut VARIANT_0_0 = &mut v.Anonymous.Anonymous;
        a.vt = VARENUM(VT_ARRAY.0 | vt.0);
        a.Anonymous.parray = p;
        Ok(v)
    }
}

/// `Valor` → VARIANT, no formato que o WMI espera para cada tipo CIM.
pub fn variante(v: &Valor) -> Result<VARIANT> {
    let textos = |t: &[String]| unsafe {
        vetor(VT_BSTR, t.len(), |p, i| {
            let b = BSTR::from(t[i as usize].as_str());
            SafeArrayPutElement(p, &i, b.as_ptr() as *const _)
        })
    };
    Ok(match v {
        Valor::Nulo => VARIANT::default(),
        Valor::Bool(b) => {
            let mut x = VARIANT::default();
            unsafe {
                let a: &mut VARIANT_0_0 = &mut x.Anonymous.Anonymous;
                a.vt = VT_BOOL;
                a.Anonymous.boolVal = VARIANT_BOOL::from(*b);
            }
            x
        }
        Valor::Int(i) => VARIANT::from(*i as i32),
        Valor::U8(b) => VARIANT::from(*b),
        Valor::Texto(t) => VARIANT::from(t.as_str()),
        Valor::Textos(t) => textos(t)?,
        Valor::I64s(t) => textos(&t.iter().map(i64::to_string).collect::<Vec<_>>())?,
        Valor::Ints(t) => unsafe {
            vetor(VT_I4, t.len(), |p, i| {
                let x = t[i as usize] as i32;
                SafeArrayPutElement(p, &i, &x as *const i32 as *const _)
            })?
        },
        Valor::U8s(t) => unsafe { vetor(VT_UI1, t.len(), |p, i| SafeArrayPutElement(p, &i, &t[i as usize] as *const u8 as *const _))? },
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn variante_ida_e_volta() {
        let ida = |v: Valor| unsafe { valor(&variante(&v).unwrap()) };
        assert_eq!(ida(Valor::Bool(true)), Valor::Bool(true));
        assert_eq!(ida(Valor::Texto("a\"b".into())), Valor::Texto("a\"b".into()));
        let t = Valor::Textos(vec![r"C:\Dev".into(), "ç".into()]);
        assert_eq!(ida(t.clone()), t);
        // sint64[] viaja como textos e uint8[] como bytes, que é o que o WMI aceita.
        assert_eq!(ida(Valor::I64s(vec![2147519003])), Valor::Textos(vec!["2147519003".into()]));
        assert_eq!(ida(Valor::U8s(vec![6, 2])), Valor::Ints(vec![6, 2]));
        assert_eq!(ida(Valor::U8(3)), Valor::Int(3));
    }
}
