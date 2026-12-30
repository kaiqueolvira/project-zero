//! O firewall do Windows por INetFwPolicy2: ler perfis e regras e, só na cópia elevada, mudar.

use crate::regra::*;
use crate::wmi::{REDE, Wmi};
use serde::{Deserialize, Serialize};
use windows::Win32::Foundation::VARIANT_BOOL;
use windows::Win32::NetworkManagement::WindowsFirewall::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, IDispatch, SAFEARRAY};
use windows::Win32::System::Ole::*;
use windows::Win32::System::Variant::*;
use windows::Win32::UI::Shell::SHLoadIndirectString;
use windows::core::{BSTR, HSTRING, Interface, Result};

/// O que dá para mudar em um perfil.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Perfil {
    /// 1 domínio, 2 particular, 4 público.
    pub id: i32,
    pub ligado: bool,
    /// 0 bloquear (padrão), 1 bloquear todas, 2 permitir.
    pub entrada: i32,
    pub permitir_saida: bool,
    pub avisar: bool,
    pub responder_unicast: bool,
    /// Placas de rede fora da proteção deste perfil.
    pub excluidas: Vec<String>,
    pub log: Log,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Log {
    pub arquivo: String,
    pub limite_kb: u32,
    pub descartados: bool,
    pub aceitos: bool,
}

/// Regra de segurança de conexão (IPsec), como o Windows devolve.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Consec {
    pub nome: String,
    pub descricao: String,
    pub ligada: bool,
    pub perfis: i32,
    pub ponto1: String,
    pub ponto2: String,
    pub entrada: i64,
    pub saida: i64,
    pub tunel: bool,
    pub tunel_local: String,
    pub tunel_remoto: String,
}

/// Associação de segurança ativa (modo principal ou rápido).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Associacao {
    pub rapida: bool,
    pub local: String,
    pub remoto: String,
    pub detalhe: String,
}

fn politica() -> Result<INetFwPolicy2> {
    unsafe { CoCreateInstance(&NetFwPolicy2, None, CLSCTX_INPROC_SERVER) }
}

/// "@FirewallAPI.dll,-28502" → "Compartilhamento de Arquivo e Impressora".
pub fn legivel(t: &str) -> String {
    if !t.starts_with('@') {
        return t.to_string();
    }
    let mut b = [0u16; 1024];
    match unsafe { SHLoadIndirectString(&HSTRING::from(t), &mut b, None) } {
        Ok(()) => String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]),
        Err(_) => t.to_string(),
    }
}

/// Lista de nomes dentro de um VARIANT (vetor de VARIANTs com texto).
unsafe fn nomes(v: &VARIANT) -> Vec<String> {
    unsafe {
        let a = &v.Anonymous.Anonymous;
        if a.vt.0 != VT_ARRAY.0 | VT_VARIANT.0 {
            return Vec::new();
        }
        let p = a.Anonymous.parray;
        let (Ok(i), Ok(f)) = (SafeArrayGetLBound(p, 1), SafeArrayGetUBound(p, 1)) else { return Vec::new() };
        (i..=f)
            .filter_map(|k| {
                let mut x = VARIANT::default();
                SafeArrayGetElement(p, &k, &mut x as *mut VARIANT as *mut _).ok()?;
                BSTR::try_from(&x).ok().map(|b| b.to_string())
            })
            .collect()
    }
}

unsafe fn de_nomes(n: &[String]) -> Result<VARIANT> {
    unsafe {
        if n.is_empty() {
            return Ok(VARIANT::default());
        }
        let p: *mut SAFEARRAY = SafeArrayCreateVector(VT_VARIANT, 0, n.len() as u32);
        if p.is_null() {
            return Err(windows::core::Error::from_win32());
        }
        for (i, t) in n.iter().enumerate() {
            let x = VARIANT::from(t.as_str());
            if let Err(e) = SafeArrayPutElement(p, &(i as i32), &x as *const VARIANT as *const _) {
                let _ = SafeArrayDestroy(p);
                return Err(e);
            }
        }
        let mut v = VARIANT::default();
        let a: &mut VARIANT_0_0 = &mut v.Anonymous.Anonymous;
        a.vt = VARENUM(VT_ARRAY.0 | VT_VARIANT.0);
        a.Anonymous.parray = p;
        Ok(v)
    }
}

/// Os três perfis e quais estão em uso agora.
pub fn perfis() -> Result<(Vec<Perfil>, i32)> {
    // O registro em arquivo não está na API do firewall, só no WMI.
    let logs = Wmi::abrir(REDE).and_then(|w| w.consultar("SELECT InstanceID, LogFileName, LogMaxSizeKilobytes, LogBlocked, LogAllowed FROM MSFT_NetFirewallProfile"));
    let logs = logs.unwrap_or_default();
    unsafe {
        let p = politica()?;
        let v = [(DOMINIO, "Domain"), (PARTICULAR, "Private"), (PUBLICO, "Public")]
            .into_iter()
            .map(|(id, nome)| {
                let t = NET_FW_PROFILE_TYPE2(id);
                let l = logs.iter().find(|l| l.texto("InstanceID").is_some_and(|i| i.ends_with(nome)));
                Ok(Perfil {
                    id,
                    ligado: p.get_FirewallEnabled(t)?.as_bool(),
                    entrada: if p.get_BlockAllInboundTraffic(t)?.as_bool() {
                        1
                    } else if p.get_DefaultInboundAction(t)? == NET_FW_ACTION_ALLOW {
                        2
                    } else {
                        0
                    },
                    permitir_saida: p.get_DefaultOutboundAction(t)? == NET_FW_ACTION_ALLOW,
                    avisar: !p.get_NotificationsDisabled(t)?.as_bool(),
                    responder_unicast: !p.get_UnicastResponsesToMulticastBroadcastDisabled(t)?.as_bool(),
                    excluidas: p.get_ExcludedInterfaces(t).map(|v| nomes(&v)).unwrap_or_default(),
                    log: l
                        .map(|l| Log {
                            arquivo: l.texto("LogFileName").unwrap_or_default(),
                            limite_kb: l.int("LogMaxSizeKilobytes").unwrap_or(4096) as u32,
                            descartados: l.int("LogBlocked") == Some(1),
                            aceitos: l.int("LogAllowed") == Some(1),
                        })
                        .unwrap_or_default(),
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok((v, p.CurrentProfileTypes()?))
    }
}

fn cada_regra(p: &INetFwPolicy2, mut f: impl FnMut(&INetFwRule3) -> Result<()>) -> Result<()> {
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
                if let Some(r) = d.as_ref().and_then(|d| d.cast::<INetFwRule3>().ok()) {
                    f(&r)?;
                }
            }
        }
    }
}

fn ler(r: &INetFwRule3) -> Result<Regra> {
    let t = |b: Result<BSTR>| b.map(|b| b.to_string()).unwrap_or_default();
    unsafe {
        Ok(Regra {
            nome: r.Name()?.to_string(),
            descricao: t(r.Description()),
            grupo: t(r.Grouping()),
            entrada: r.Direction()? == NET_FW_RULE_DIR_IN,
            ligada: r.Enabled()?.as_bool(),
            permitir: r.Action()? == NET_FW_ACTION_ALLOW,
            perfis: r.Profiles()?,
            programa: t(r.ApplicationName()),
            servico: t(r.ServiceName()),
            pacote: t(r.LocalAppPackageId()),
            protocolo: r.Protocol()?,
            portas_locais: t(r.LocalPorts()),
            portas_remotas: t(r.RemotePorts()),
            icmp: t(r.IcmpTypesAndCodes()),
            locais: t(r.LocalAddresses()),
            remotos: t(r.RemoteAddresses()),
            tipos_interface: t(r.InterfaceTypes()),
            interfaces: r.Interfaces().map(|v| nomes(&v)).unwrap_or_default(),
            borda: r.EdgeTraversalOptions().unwrap_or(0),
            seguranca: r.SecureFlags().unwrap_or(0),
            dono: t(r.LocalUserOwner()),
            usuarios_locais: t(r.LocalUserAuthorizedList()),
            usuarios_remotos: t(r.RemoteUserAuthorizedList()),
            computadores: t(r.RemoteMachineAuthorizedList()),
        })
    }
}

pub fn regras() -> Result<Vec<Regra>> {
    let mut v = Vec::new();
    cada_regra(&politica()?, |r| {
        // Uma regra corrompida não pode esconder as outras.
        if let Ok(r) = ler(r) {
            v.push(r);
        }
        Ok(())
    })?;
    v.sort_by_cached_key(|r| r.nome.to_lowercase());
    Ok(v)
}

/// Escreve em `r` o que muda de `velha` para `nova`, na ordem que o Windows aceita.
unsafe fn escrever(r: &INetFwRule3, velha: &Regra, nova: &Regra) -> Result<()> {
    let b = |t: &str| BSTR::from(t);
    let vb = VARIANT_BOOL::from;
    unsafe {
        if velha.nome != nova.nome {
            r.SetName(&b(&nova.nome))?;
        }
        if velha.descricao != nova.descricao {
            r.SetDescription(&b(&nova.descricao))?;
        }
        if velha.programa != nova.programa {
            r.SetApplicationName(&b(&nova.programa))?;
        }
        if velha.servico != nova.servico {
            r.SetServiceName(&b(&nova.servico))?;
        }
        if velha.pacote != nova.pacote {
            r.SetLocalAppPackageId(&b(&nova.pacote))?;
        }
        let protocolo = velha.protocolo != nova.protocolo;
        if protocolo {
            // Portas e ICMP do protocolo antigo impedem a troca.
            if velha.tem_portas() {
                r.SetLocalPorts(&b("*"))?;
                r.SetRemotePorts(&b("*"))?;
            }
            if velha.tem_icmp() {
                r.SetIcmpTypesAndCodes(&b("*"))?;
            }
            r.SetProtocol(nova.protocolo)?;
        }
        if nova.tem_portas() && (protocolo || velha.portas_locais != nova.portas_locais) {
            r.SetLocalPorts(&b(&nova.portas_locais))?;
        }
        if nova.tem_portas() && (protocolo || velha.portas_remotas != nova.portas_remotas) {
            r.SetRemotePorts(&b(&nova.portas_remotas))?;
        }
        if nova.tem_icmp() && (protocolo || velha.icmp != nova.icmp) {
            r.SetIcmpTypesAndCodes(&b(&nova.icmp))?;
        }
        if velha.locais != nova.locais {
            r.SetLocalAddresses(&b(&nova.locais))?;
        }
        if velha.remotos != nova.remotos {
            r.SetRemoteAddresses(&b(&nova.remotos))?;
        }
        if velha.tipos_interface != nova.tipos_interface {
            r.SetInterfaceTypes(&b(&nova.tipos_interface))?;
        }
        if velha.interfaces != nova.interfaces {
            r.SetInterfaces(&de_nomes(&nova.interfaces)?)?;
        }
        if velha.perfis != nova.perfis {
            r.SetProfiles(nova.perfis)?;
        }
        if velha.grupo != nova.grupo {
            r.SetGrouping(&b(&nova.grupo))?;
        }
        // Autorização remota só vale com "permitir se for segura": a ordem depende do sentido.
        if nova.seguranca == 0 {
            if !velha.usuarios_remotos.is_empty() {
                r.SetRemoteUserAuthorizedList(&b(""))?;
            }
            if !velha.computadores.is_empty() {
                r.SetRemoteMachineAuthorizedList(&b(""))?;
            }
        }
        if velha.permitir != nova.permitir && nova.permitir {
            r.SetAction(NET_FW_ACTION_ALLOW)?;
        }
        if velha.seguranca != nova.seguranca {
            r.SetSecureFlags(nova.seguranca)?;
        }
        if velha.permitir != nova.permitir && !nova.permitir {
            r.SetAction(NET_FW_ACTION_BLOCK)?;
        }
        if nova.seguranca != 0 && velha.usuarios_remotos != nova.usuarios_remotos {
            r.SetRemoteUserAuthorizedList(&b(&nova.usuarios_remotos))?;
        }
        if nova.seguranca != 0 && velha.computadores != nova.computadores {
            r.SetRemoteMachineAuthorizedList(&b(&nova.computadores))?;
        }
        if velha.usuarios_locais != nova.usuarios_locais {
            r.SetLocalUserAuthorizedList(&b(&nova.usuarios_locais))?;
        }
        if velha.borda != nova.borda {
            r.SetEdgeTraversalOptions(nova.borda)?;
        }
        if velha.ligada != nova.ligada {
            r.SetEnabled(vb(nova.ligada))?;
        }
        Ok(())
    }
}

fn travado() -> Result<()> {
    if crate::travado() {
        return Err(windows::core::Error::new(windows::Win32::Foundation::E_ABORT, "em teste, o firewall não é mudado"));
    }
    Ok(())
}

fn sumiu() -> windows::core::Error {
    windows::core::Error::new(windows::Win32::Foundation::E_FAIL, "a regra mudou ou foi apagada por outro programa; atualize a lista")
}

pub fn criar(nova: &Regra) -> Result<()> {
    travado()?;
    unsafe {
        let r: INetFwRule3 = CoCreateInstance::<_, INetFwRule>(&NetFwRule, None, CLSCTX_INPROC_SERVER)?.cast()?;
        r.SetDirection(if nova.entrada { NET_FW_RULE_DIR_IN } else { NET_FW_RULE_DIR_OUT })?;
        let vazia = ler(&r)?;
        escrever(&r, &vazia, nova)?;
        politica()?.Rules()?.Add(&r)
    }
}

pub fn salvar(id: &str, nova: &Regra) -> Result<()> {
    travado()?;
    let mut achou = false;
    cada_regra(&politica()?, |r| {
        if achou {
            return Ok(());
        }
        let velha = ler(r)?;
        if velha.id() != id {
            return Ok(());
        }
        achou = true;
        unsafe {
            escrever(r, &velha, nova).inspect_err(|_| {
                // Falhou no meio: volta ao que era antes, para não deixar meia regra.
                if let Ok(meio) = ler(r) {
                    let _ = escrever(r, &meio, &velha);
                }
            })
        }
    })?;
    if achou { Ok(()) } else { Err(sumiu()) }
}

/// Tira da lista de pedidos a regra com esse id (cada pedido vale para uma regra só).
fn pediu(faltam: &mut Vec<String>, r: &INetFwRule3) -> bool {
    let Ok(id) = ler(r).map(|r| r.id()) else { return false };
    faltam.iter().position(|x| *x == id).map(|i| faltam.swap_remove(i)).is_some()
}

pub fn ligar(ids: &[String], sim: bool) -> Result<()> {
    travado()?;
    let mut faltam = ids.to_vec();
    cada_regra(&politica()?, |r| if pediu(&mut faltam, r) { unsafe { r.SetEnabled(VARIANT_BOOL::from(sim)) } } else { Ok(()) })?;
    if faltam.is_empty() { Ok(()) } else { Err(sumiu()) }
}

pub fn predefinidas(ids: &[String], permitir: bool) -> Result<()> {
    travado()?;
    let mut faltam = ids.to_vec();
    cada_regra(&politica()?, |r| {
        if pediu(&mut faltam, r) {
            let velha = ler(r)?;
            let seguranca = if permitir { velha.seguranca } else { 0 };
            unsafe { escrever(r, &velha, &Regra { permitir, seguranca, ligada: true, ..velha.clone() })? }
        }
        Ok(())
    })?;
    if faltam.is_empty() { Ok(()) } else { Err(sumiu()) }
}

pub fn excluir(ids: &[String]) -> Result<()> {
    travado()?;
    let p = politica()?;
    let mut faltam = ids.to_vec();
    let mut alvos = Vec::new();
    cada_regra(&p, |r| {
        if pediu(&mut faltam, r) {
            alvos.push(r.clone());
        }
        Ok(())
    })?;
    unsafe {
        let regras = p.Rules()?;
        for r in alvos {
            // O Windows só apaga pelo nome, e nomes se repetem: um nome único acerta a regra certa.
            let nome = r.Name()?;
            let unico = BSTR::from(format!("AppsLimpos-excluir-{:032x}", windows::core::GUID::new()?.to_u128()));
            r.SetName(&unico)?;
            if let Err(e) = regras.Remove(&unico) {
                let _ = r.SetName(&nome);
                return Err(e);
            }
        }
    }
    if faltam.is_empty() { Ok(()) } else { Err(sumiu()) }
}

/// Aplica as opções de um perfil que mudaram (menos o registro em arquivo, que é pelo netsh).
pub fn perfil(novo: &Perfil) -> Result<()> {
    travado()?;
    let (todos, _) = perfis()?;
    let Some(v) = todos.iter().find(|p| p.id == novo.id) else { return Err(sumiu()) };
    let vb = VARIANT_BOOL::from;
    unsafe {
        let p = politica()?;
        let t = NET_FW_PROFILE_TYPE2(novo.id);
        if v.entrada != novo.entrada {
            p.put_DefaultInboundAction(t, if novo.entrada == 2 { NET_FW_ACTION_ALLOW } else { NET_FW_ACTION_BLOCK })?;
            p.put_BlockAllInboundTraffic(t, vb(novo.entrada == 1))?;
        }
        if v.permitir_saida != novo.permitir_saida {
            p.put_DefaultOutboundAction(t, if novo.permitir_saida { NET_FW_ACTION_ALLOW } else { NET_FW_ACTION_BLOCK })?;
        }
        if v.avisar != novo.avisar {
            p.put_NotificationsDisabled(t, vb(!novo.avisar))?;
        }
        if v.responder_unicast != novo.responder_unicast {
            p.put_UnicastResponsesToMulticastBroadcastDisabled(t, vb(!novo.responder_unicast))?;
        }
        if v.excluidas != novo.excluidas {
            p.put_ExcludedInterfaces(t, &de_nomes(&novo.excluidas)?)?;
        }
        if v.ligado != novo.ligado {
            p.put_FirewallEnabled(t, vb(novo.ligado))?;
        }
    }
    Ok(())
}

/// Nomes das placas de rede, para "conexões protegidas".
pub fn placas() -> Vec<String> {
    let l = Wmi::abrir(REDE).and_then(|w| w.consultar("SELECT Name FROM MSFT_NetAdapter")).unwrap_or_default();
    l.iter().filter_map(|l| l.texto("Name")).collect()
}

pub fn restaurar() -> Result<()> {
    travado()?;
    unsafe { politica()?.RestoreLocalFirewallDefaults() }
}

/// Regras IPsec. O Windows só as mostra para administradores.
pub fn consec() -> Result<Vec<Consec>> {
    let w = Wmi::abrir(REDE)?;
    let regras = w.consultar("SELECT InstanceID, DisplayName, Description, Enabled, Profiles, InboundSecurity, OutboundSecurity, Mode, LocalTunnelEndpoint, RemoteTunnelEndpoint FROM MSFT_NetConSecRule")?;
    let filtros = w.consultar("SELECT InstanceID, LocalAddress, RemoteAddress FROM MSFT_NetAddressFilter").unwrap_or_default();
    let ends = |id: &str, campo: &str| {
        let f = filtros.iter().find(|f| f.texto("InstanceID").as_deref() == Some(id));
        f.map(|f| f.textos(campo).join(", ")).filter(|t| !t.is_empty()).unwrap_or_else(|| "Não informado".into())
    };
    Ok(regras
        .iter()
        .map(|r| {
            let id = r.texto("InstanceID").unwrap_or_default();
            Consec {
                nome: legivel(&r.texto("DisplayName").unwrap_or_default()),
                descricao: legivel(&r.texto("Description").unwrap_or_default()),
                ligada: r.int("Enabled") == Some(1),
                perfis: r.int("Profiles").map_or(TODOS, |p| if p == 0 { TODOS } else { p as i32 }),
                ponto1: ends(&id, "LocalAddress"),
                ponto2: ends(&id, "RemoteAddress"),
                entrada: r.int("InboundSecurity").unwrap_or(0),
                saida: r.int("OutboundSecurity").unwrap_or(0),
                tunel: r.int("Mode") == Some(1),
                tunel_local: r.textos("LocalTunnelEndpoint").join(", "),
                tunel_remoto: r.textos("RemoteTunnelEndpoint").join(", "),
            }
        })
        .collect())
}

pub fn associacoes() -> Result<Vec<Associacao>> {
    let w = Wmi::abrir(REDE)?;
    let mut v = Vec::new();
    for (classe, rapida) in [("MSFT_NetMainModeSA", false), ("MSFT_NetQuickModeSA", true)] {
        for l in w.consultar(&format!("SELECT * FROM {classe}"))? {
            let t = |n: &str| l.texto(n).unwrap_or_default();
            let i = |n: &str| l.int(n).map(|x| x.to_string()).unwrap_or_default();
            v.push(Associacao {
                rapida,
                local: t("LocalEndpoint"),
                remoto: t("RemoteEndpoint"),
                detalhe: if rapida {
                    format!("protocolo {}, portas {} e {}", i("IpProtocol"), i("LocalPort"), i("RemotePort"))
                } else {
                    format!("{} com {}", t("LocalFirstId"), t("RemoteFirstId"))
                },
            });
        }
    }
    Ok(v)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nomes_de_interface_vao_e_voltam() {
        let n = vec!["Wi-Fi".to_string(), "Ethernet 2".to_string()];
        unsafe {
            assert_eq!(nomes(&de_nomes(&n).unwrap()), n);
            assert!(nomes(&de_nomes(&[]).unwrap()).is_empty());
        }
    }

    #[test]
    fn em_teste_nada_muda() {
        let r = Regra { nome: "x".into(), ..Regra::nova(true) };
        assert!(criar(&r).is_err() && salvar("0", &r).is_err() && ligar(&[], true).is_err());
        assert!(excluir(&["0".into()]).is_err() && restaurar().is_err() && perfil(&Perfil::default()).is_err());
    }

    /// Monta a regra só na memória (nunca a adiciona): confere a ordem das escritas.
    #[test]
    #[ignore = "usa o componente do firewall, sem adicionar nada"]
    fn regra_so_na_memoria() {
        let _c = crate::wmi::Com::novo();
        let mut n = Regra { nome: "prova".into(), protocolo: TCP, portas_locais: "80,443".into(), perfis: 2, borda: 1, ..Regra::nova(true) };
        n.programa = r"C:\x\a.exe".into();
        n = n.validar().unwrap();
        unsafe {
            let r: INetFwRule3 = CoCreateInstance::<_, INetFwRule>(&NetFwRule, None, CLSCTX_INPROC_SERVER).unwrap().cast().unwrap();
            r.SetDirection(NET_FW_RULE_DIR_IN).unwrap();
            escrever(&r, &ler(&r).unwrap(), &n).unwrap();
            let l = ler(&r).unwrap();
            assert_eq!((l.nome.as_str(), l.protocolo, l.portas_locais.as_str(), l.perfis, l.borda), ("prova", TCP, "80,443", 2, 1));
            // Troca para ICMP e volta para "qualquer".
            let m = Regra { protocolo: ICMP4, icmp: "8:0".into(), ..n.clone() }.validar().unwrap();
            escrever(&r, &l, &m).unwrap();
            assert_eq!(ler(&r).unwrap().icmp, "8:0");
            let s = Regra { protocolo: QUALQUER, borda: 0, seguranca: 2, usuarios_remotos: "O:LSD:(A;;CC;;;S-1-5-32-544)".into(), ..m.clone() }.validar().unwrap();
            escrever(&r, &ler(&r).unwrap(), &s).unwrap();
            assert_eq!(ler(&r).unwrap().seguranca, 2);
            escrever(&r, &ler(&r).unwrap(), &Regra { permitir: false, seguranca: 0, usuarios_remotos: String::new(), ..s }).unwrap();
            assert!(!ler(&r).unwrap().permitir);
        }
    }

    /// Só leitura do firewall deste computador; mostra apenas contagens.
    #[test]
    #[ignore = "lê o firewall de verdade (só leitura)"]
    fn leitura_de_verdade() {
        let _c = crate::wmi::Com::novo();
        let (p, ativos) = perfis().unwrap();
        assert_eq!(p.len(), 3);
        let r = regras().unwrap();
        let ids: std::collections::HashSet<String> = r.iter().map(|r| r.id()).collect();
        println!("perfis em uso {ativos}, {} regras, {} impressões digitais", r.len(), ids.len());
        println!("logs: {:?}", p.iter().map(|p| (p.log.limite_kb, !p.log.arquivo.is_empty())).collect::<Vec<_>>());
        // Toda regra que o Windows tem passa na nossa validação de portas e endereços?
        let ruins: Vec<String> = r.iter().filter_map(|x| x.clone().validar().err()).collect();
        println!("não aceitas pela validação: {} {:?}", ruins.len(), ruins.iter().take(8).collect::<Vec<_>>());
        println!("consec sem administrador: {:?}", consec().map(|c| c.len()).map_err(|e| e.message()));
        assert!(!r.is_empty());
    }
}
