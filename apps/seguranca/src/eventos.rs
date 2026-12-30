//! Log de eventos do Windows (wevtapi): histórico do Defender e falhas de aplicativos.
//! As quatro funções são ligadas direto para não recompilar o crate `windows` com mais um recurso.

use crate::dados::{Evento, TipoEvento};
use chrono::{DateTime, Local};
use std::ffi::c_void;
use windows::core::{Error, HSTRING, PCWSTR};

#[link(name = "wevtapi", kind = "raw-dylib")]
unsafe extern "system" {
    fn EvtQuery(sessao: isize, canal: PCWSTR, consulta: PCWSTR, flags: u32) -> isize;
    fn EvtNext(res: isize, n: u32, ev: *mut isize, espera: u32, flags: u32, veio: *mut u32) -> i32;
    fn EvtRender(ctx: isize, ev: isize, flags: u32, tam: u32, buf: *mut c_void, usado: *mut u32, props: *mut u32) -> i32;
    fn EvtClose(h: isize) -> i32;
}

/// Eventos mais novos primeiro, em XML.
fn consultar(canal: &str, consulta: &str, max: usize) -> Result<Vec<String>, Error> {
    unsafe {
        // canal (0x1) + do mais novo para o mais antigo (0x200)
        let q = EvtQuery(0, PCWSTR(HSTRING::from(canal).as_ptr()), PCWSTR(HSTRING::from(consulta).as_ptr()), 0x201);
        if q == 0 {
            return Err(Error::from_win32());
        }
        let mut v = Vec::new();
        while v.len() < max {
            let (mut ev, mut n) = ([0isize; 16], 0u32);
            if EvtNext(q, 16, ev.as_mut_ptr(), 5000, 0, &mut n) == 0 || n == 0 {
                break;
            }
            for e in &ev[..n as usize] {
                let (mut usado, mut props) = (0u32, 0u32);
                EvtRender(0, *e, 1, 0, std::ptr::null_mut(), &mut usado, &mut props);
                let mut b = vec![0u16; usado as usize / 2 + 1];
                if EvtRender(0, *e, 1, usado, b.as_mut_ptr() as *mut _, &mut usado, &mut props) != 0 {
                    let fim = b.iter().position(|c| *c == 0).unwrap_or(b.len());
                    v.push(String::from_utf16_lossy(&b[..fim]));
                }
                EvtClose(*e);
            }
        }
        EvtClose(q);
        Ok(v)
    }
}

const NUMEROS: [u32; 18] = [1000, 1001, 1002, 1005, 1116, 1117, 1118, 1119, 1121, 1122, 1123, 1124, 1127, 2000, 2001, 5001, 5007, 5013];

pub fn do_defender(max: usize) -> Result<Vec<Evento>, Error> {
    let ids: Vec<String> = NUMEROS.iter().map(|n| format!("EventID={n}")).collect();
    let xml = consultar("Microsoft-Windows-Windows Defender/Operational", &format!("*[System[({})]]", ids.join(" or ")), max)?;
    Ok(xml.iter().filter_map(|x| ler_xml(x)).collect())
}

/// Quantas vezes algum programa parou de funcionar nos últimos 7 dias.
pub fn falhas_de_apps() -> Result<usize, Error> {
    let q = "*[System[Provider[@Name='Application Error'] and EventID=1000 and TimeCreated[timediff(@SystemTime) <= 604800000]]]";
    Ok(consultar("Application", q, 500)?.len())
}

fn entre<'a>(x: &'a str, a: &str, b: &str) -> Option<&'a str> {
    let i = x.find(a)? + a.len();
    let f = x[i..].find(b)? + i;
    Some(&x[i..f])
}

fn limpo(t: &str) -> String {
    t.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&#10;", " ").replace("&#13;", "").replace("&amp;", "&").trim().to_string()
}

/// Valor de `<Data Name='x'>…</Data>`.
fn campo(x: &str, nome: &str) -> String {
    [format!("<Data Name='{nome}'>"), format!("<Data Name=\"{nome}\">")]
        .iter()
        .find_map(|a| entre(x, a, "</Data>"))
        .map(limpo)
        .unwrap_or_default()
}

pub fn ler_xml(x: &str) -> Option<Evento> {
    let i = x.find("<EventID")?;
    let numero: u32 = entre(&x[i..], ">", "<")?.trim().parse().ok()?;
    let hora = entre(x, "SystemTime='", "'").or_else(|| entre(x, "SystemTime=\"", "\""))?;
    let quando = DateTime::parse_from_rfc3339(hora).ok()?.with_timezone(&Local);
    let c = |n: &str| campo(x, n);
    let juntar = |v: &[(&str, String)]| {
        v.iter().filter(|(_, t)| !t.is_empty()).map(|(n, t)| if n.is_empty() { t.clone() } else { format!("{n}: {t}") }).collect::<Vec<_>>().join("\n")
    };
    use TipoEvento::*;
    let verif = || juntar(&[("Tipo", c("Scan Parameters")), ("Pastas", c("Scan Resources"))]);
    let ameaca = || {
        juntar(&[
            ("Gravidade", c("Severity Name")),
            ("Categoria", c("Category Name")),
            ("Ação", c("Action Name")),
            ("Itens afetados", c("Path").replace("; ", "\n")),
            ("Programa", c("Process Name")),
            ("Erro", if c("Error Code") == "0x00000000" { String::new() } else { c("Error Description") }),
        ])
    };
    let bloqueio = || juntar(&[("Alvo", c("Path")), ("Programa", c("Process Name")), ("Regra", c("ID"))]);
    let (tipo, titulo, detalhe) = match numero {
        1000 => (Verificacao, "Verificação iniciada".into(), verif()),
        1001 => (Verificacao, "Verificação concluída".into(), verif()),
        1002 => (Verificacao, "Verificação interrompida".into(), verif()),
        1005 => (Verificacao, "A verificação falhou".into(), juntar(&[("Erro", c("Error Description"))])),
        1116 => (Ameaca, format!("Ameaça encontrada: {}", c("Threat Name")), ameaca()),
        1117 => (Ameaca, format!("Ação tomada: {}", c("Threat Name")), ameaca()),
        1118 | 1119 => (Ameaca, format!("A ação falhou: {}", c("Threat Name")), ameaca()),
        1121 => (Bloqueio, "Ação de risco bloqueada".into(), bloqueio()),
        1122 => (Bloqueio, "Ação de risco registrada (só auditoria)".into(), bloqueio()),
        1123 | 1127 => (Bloqueio, "Acesso a pasta protegida bloqueado".into(), bloqueio()),
        1124 => (Bloqueio, "Acesso a pasta protegida registrado (só auditoria)".into(), bloqueio()),
        2000 => (Sistema, "Inteligência de segurança atualizada".into(), juntar(&[("Versão", c("Current security intelligence Version")), ("Versão", c("Current Signature Version"))])),
        2001 => (Sistema, "A atualização da inteligência de segurança falhou".into(), juntar(&[("Erro", c("Error Description"))])),
        5001 => (Sistema, "Proteção em tempo real desligada".into(), String::new()),
        5007 => (Sistema, "Configuração do Defender alterada".into(), juntar(&[("Antes", c("Old Value")), ("Depois", c("New Value"))])),
        5013 => (Sistema, "Mudança barrada pela proteção contra adulteração".into(), juntar(&[("", c("Value"))])),
        _ => return None,
    };
    Some(Evento { numero, tipo, titulo, detalhe, quando: quando.format("%d/%m/%Y %H:%M").to_string(), epoca: quando.timestamp(), id: c("Scan ID") })
}

/// A verificação mais nova ainda não tem fim registrado? (só vale nas últimas 24 h)
pub fn verificacao_aberta(ev: &[Evento], agora: i64) -> Option<&Evento> {
    let e = ev.iter().find(|e| matches!(e.numero, 1000 | 1001 | 1002 | 1005))?;
    (e.numero == 1000 && agora - e.epoca < 86_400).then_some(e)
}

#[cfg(test)]
mod testes {
    use super::*;

    const X: &str = "<Event xmlns='x'><System><Provider Name='P'/><EventID>1116</EventID><TimeCreated SystemTime='2025-12-20T13:05:00.1234567Z'/></System><EventData><Data Name='Threat Name'>Teste:Win32/Exemplo&amp;1</Data><Data Name='Severity Name'>Grave</Data><Data Name='Path'>file:_C:\\a.txt</Data></EventData></Event>";

    #[test]
    fn le_ameaca() {
        let e = ler_xml(X).unwrap();
        assert_eq!(e.numero, 1116);
        assert_eq!(e.titulo, "Ameaça encontrada: Teste:Win32/Exemplo&1");
        assert!(e.detalhe.contains("Gravidade: Grave") && e.detalhe.contains("C:\\a.txt"));
        assert!(e.tipo == TipoEvento::Ameaca);
    }

    #[test]
    fn verificacao_em_andamento() {
        let f = |numero, epoca| Evento { numero, epoca, ..Default::default() };
        assert!(verificacao_aberta(&[f(2000, 9), f(1000, 5)], 10).is_some());
        assert!(verificacao_aberta(&[f(1001, 9), f(1000, 5)], 10).is_none());
        assert!(verificacao_aberta(&[f(1000, 5)], 90_000).is_none());
    }
}
