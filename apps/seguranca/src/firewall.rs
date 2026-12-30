//! Firewall do Windows por INetFwPolicy2: leitura dos perfis e das regras de entrada, e as mudanças
//! da lista fechada (só na cópia elevada).

use crate::acoes::Acao;
use crate::dados::{AppFw, Perfil};
use std::collections::BTreeMap;
use windows::Win32::Foundation::VARIANT_BOOL;
use windows::Win32::NetworkManagement::WindowsFirewall::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, IDispatch};
use windows::Win32::System::Ole::IEnumVARIANT;
use windows::Win32::System::Variant::{VARIANT, VT_DISPATCH};
use windows::Win32::UI::Shell::SHLoadIndirectString;
use windows::core::{BSTR, HSTRING, Interface, Result};

fn politica() -> Result<INetFwPolicy2> {
    unsafe { CoCreateInstance(&NetFwPolicy2, None, CLSCTX_INPROC_SERVER) }
}

pub fn perfis() -> Result<Vec<Perfil>> {
    unsafe {
        let p = politica()?;
        let ativos = p.CurrentProfileTypes()?;
        [1, 2, 4]
            .into_iter()
            .map(|id| {
                let t = NET_FW_PROFILE_TYPE2(id);
                Ok(Perfil {
                    id,
                    ligado: p.get_FirewallEnabled(t)?.as_bool(),
                    bloquear_tudo: p.get_BlockAllInboundTraffic(t)?.as_bool(),
                    entrada_bloqueada: p.get_DefaultInboundAction(t)? == NET_FW_ACTION_BLOCK,
                    avisar: !p.get_NotificationsDisabled(t)?.as_bool(),
                    ativo: ativos & id != 0,
                })
            })
            .collect()
    }
}

/// "@FirewallAPI.dll,-28502" → "Compartilhamento de Arquivo e Impressora".
fn nome_legivel(t: &str) -> String {
    if !t.starts_with('@') {
        return t.to_string();
    }
    let mut b = [0u16; 512];
    match unsafe { SHLoadIndirectString(&HSTRING::from(t), &mut b, None) } {
        Ok(()) => String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]),
        Err(_) => t.to_string(),
    }
}

fn cada_regra(p: &INetFwPolicy2, mut f: impl FnMut(&INetFwRule) -> Result<()>) -> Result<()> {
    unsafe {
        let e: IEnumVARIANT = p.Rules()?._NewEnum()?.cast()?;
        loop {
            let mut v = [VARIANT::default()];
            let mut n = 0;
            if e.Next(&mut v, &mut n).is_err() || n == 0 {
                return Ok(());
            }
            let a = &v[0].Anonymous.Anonymous;
            if a.vt == VT_DISPATCH {
                let d: &Option<IDispatch> = &a.Anonymous.pdispVal;
                if let Some(r) = d.as_ref().and_then(|d| d.cast::<INetFwRule>().ok()) {
                    f(&r)?;
                }
            }
        }
    }
}

/// Uma regra resumida: grupo, nome, ligada, perfis.
type Resumo = (String, String, bool, i32);

/// Junta as regras de entrada que permitem, por grupo (ou nome, sem grupo), como na tela
/// "Aplicativos permitidos" do Windows.
fn juntar(regras: impl Iterator<Item = Resumo>, legivel: impl Fn(&str) -> String) -> Vec<AppFw> {
    let mut m: BTreeMap<String, AppFw> = BTreeMap::new();
    for (grupo, nome, ligada, perfis) in regras {
        let chave = if grupo.is_empty() { format!("r:{nome}") } else { format!("g:{grupo}") };
        let a = m.entry(chave.clone()).or_insert_with(|| AppFw { nome: legivel(if grupo.is_empty() { &nome } else { &grupo }), chave, ..Default::default() });
        a.privada |= ligada && perfis & 2 != 0;
        a.publica |= ligada && perfis & 4 != 0;
    }
    let mut v: Vec<AppFw> = m.into_values().collect();
    v.sort_by_key(|a| a.nome.to_lowercase());
    v
}

pub fn apps() -> Result<Vec<AppFw>> {
    let mut v: Vec<Resumo> = Vec::new();
    unsafe {
        cada_regra(&politica()?, |r| {
            if r.Direction()? == NET_FW_RULE_DIR_IN && r.Action()? == NET_FW_ACTION_ALLOW {
                v.push((r.Grouping().unwrap_or_default().to_string(), r.Name()?.to_string(), r.Enabled()?.as_bool(), r.Profiles()?));
            }
            Ok(())
        })?;
    }
    Ok(juntar(v.into_iter(), nome_legivel))
}

/// Perfis de uma regra sem grupo depois de ligar/desligar um deles: (ligada, perfis).
fn perfis_novos(ligada: bool, perfis: i32, perfil: i32, por: bool) -> (bool, i32) {
    let atuais = if ligada { perfis & 7 } else { 0 };
    let n = if por { atuais | perfil } else { atuais & !perfil };
    if n == 0 { (false, perfis) } else { (true, n) }
}

/// Aplica uma ação do firewall. Só `acoes::executar` chama, depois da trava e da validação.
pub fn mudar(a: &Acao) -> Result<()> {
    if crate::travado() {
        return Err(windows::core::Error::new(windows::Win32::Foundation::E_ABORT, "em teste, o firewall não é mudado"));
    }
    let vb = VARIANT_BOOL::from;
    unsafe {
        let p = politica()?;
        match a {
            Acao::FwLigado(id, v) => p.put_FirewallEnabled(NET_FW_PROFILE_TYPE2(*id), vb(*v)),
            Acao::FwBloquear(id, v) => p.put_BlockAllInboundTraffic(NET_FW_PROFILE_TYPE2(*id), vb(*v)),
            Acao::FwAvisar(id, v) => p.put_NotificationsDisabled(NET_FW_PROFILE_TYPE2(*id), vb(!*v)),
            Acao::FwPadroes => p.RestoreLocalFirewallDefaults(),
            Acao::FwPermitirApp(exe, privada, publica) => {
                let r: INetFwRule = CoCreateInstance(&NetFwRule, None, CLSCTX_INPROC_SERVER)?;
                let nome = std::path::Path::new(exe).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                r.SetName(&BSTR::from(nome))?;
                r.SetDescription(&BSTR::from("Permitido pelo painel Segurança do Windows (Apps Limpos)"))?;
                r.SetApplicationName(&BSTR::from(exe.as_str()))?;
                r.SetDirection(NET_FW_RULE_DIR_IN)?;
                r.SetAction(NET_FW_ACTION_ALLOW)?;
                r.SetProfiles(if *privada { 2 } else { 0 } | if *publica { 4 } else { 0 })?;
                r.SetEnabled(vb(true))?;
                p.Rules()?.Add(&r)
            }
            Acao::FwRegra(chave, perfil, v) => {
                let Some((tipo, nome)) = chave.split_once(':') else { return Ok(()) };
                if tipo == "g" {
                    return p.EnableRuleGroup(*perfil, &BSTR::from(nome), vb(*v));
                }
                cada_regra(&p, |r| {
                    if r.Name()?.to_string() == nome && r.Direction()? == NET_FW_RULE_DIR_IN && r.Action()? == NET_FW_ACTION_ALLOW && r.Grouping().unwrap_or_default().is_empty() {
                        let (ligada, perfis) = perfis_novos(r.Enabled()?.as_bool(), r.Profiles()?, *perfil, *v);
                        r.SetProfiles(perfis)?;
                        r.SetEnabled(vb(ligada))?;
                    }
                    Ok(())
                })
            }
            _ => Err(windows::core::Error::new(windows::Win32::Foundation::E_INVALIDARG, "ação que não é do firewall")),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn junta_por_grupo() {
        let s = |t: &str| t.to_string();
        let v = juntar([(s("@g"), s("a"), true, 2), (s("@g"), s("b"), false, 4), (s(""), s("Zoo"), true, 6), (s("@g"), s("c"), true, 1)].into_iter(), |t| t.replace('@', "nome "));
        assert_eq!(v.len(), 2);
        assert_eq!((v[0].nome.as_str(), v[0].chave.as_str(), v[0].privada, v[0].publica), ("nome g", "g:@g", true, false));
        assert_eq!((v[1].chave.as_str(), v[1].privada, v[1].publica), ("r:Zoo", true, true));
    }

    #[test]
    fn perfis_de_uma_regra() {
        assert_eq!(perfis_novos(true, 6, 4, false), (true, 2));
        assert_eq!(perfis_novos(true, 2, 2, false), (false, 2));
        assert_eq!(perfis_novos(false, 6, 2, true), (true, 2)); // estava desligada: liga só o pedido
        assert_eq!(perfis_novos(true, i32::MAX, 4, false), (true, 3));
    }
}
