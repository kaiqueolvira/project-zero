//! Leitura do estado real (sem mudar nada). Cada área roda em uma thread própria.

use crate::dados::*;
use crate::reg::{self, CU, LM};
use crate::wmi::{self, Com, Linha, Wmi};
use crate::{eventos, exploracao, firewall};
use windows::core::Result;

pub const CHAVE_EDGE: &str = r"Software\Microsoft\Edge\SmartScreenEnabled";
pub const CHAVE_EDGE_PUA: &str = r"Software\Microsoft\Edge\SmartScreenPuaEnabled";
pub const CHAVE_LOJA: &str = r"Software\Microsoft\Windows\CurrentVersion\AppHost";

/// Uma parte pronta do estado, para juntar na thread da tela.
pub type Parte = Box<dyn FnOnce(&mut Estado) + Send>;

/// Dispara as leituras; `entregar` é chamado uma vez por área, fora da thread da tela.
pub fn ler_tudo(entregar: impl Fn(Parte) + Send + Clone + 'static) {
    let areas: [fn() -> Parte; 5] = [parte_defender, parte_firewall, parte_registro, parte_saude, parte_central];
    for f in areas {
        let e = entregar.clone();
        std::thread::spawn(move || {
            let _com = Com::novo();
            e(f());
        });
    }
}

pub const PARTES: usize = 5;

fn um(w: &Wmi, wql: &str) -> Result<Linha> {
    w.consultar(wql)?.into_iter().next().ok_or_else(|| windows::core::Error::new(windows::Win32::Foundation::E_FAIL, "o Windows não devolveu nada"))
}

fn data(l: &Linha, n: &str) -> Option<String> {
    l.texto(n).and_then(|t| data_wmi(&t)).map(|d| d.0)
}

fn antivirus(l: &Linha) -> Antivirus {
    let b = |n| l.bool(n).unwrap_or(false);
    let t = |n| l.texto(n).unwrap_or_default();
    Antivirus {
        ligado: b("AntivirusEnabled") && b("AMServiceEnabled"),
        modo: t("AMRunningMode"),
        tempo_real: b("RealTimeProtectionEnabled"),
        adulteracao: l.bool("IsTamperProtected"),
        versao_defs: t("AntivirusSignatureVersion"),
        defs_em: data(l, "AntivirusSignatureLastUpdated"),
        defs_velhas: b("DefenderSignaturesOutOfDate"),
        versao_motor: t("AMEngineVersion"),
        versao_app: t("AMProductVersion"),
        rapida_fim: data(l, "QuickScanEndTime"),
        completa_fim: data(l, "FullScanEndTime"),
        controle_inteligente: t("SmartAppControlState"),
        reiniciar: b("RebootRequired"),
    }
}

/// O Defender troca a lista por um aviso em inglês quando falta administrador.
fn lista(l: &Linha, n: &str) -> Lido<Vec<String>> {
    let v = l.textos(n);
    if v.iter().any(|t| t.starts_with("N/A")) { Lido::SemAdmin } else { Lido::Valor(v) }
}

fn exclusoes(l: &Linha) -> Lido<Vec<(TipoExclusao, String)>> {
    let mut v = Vec::new();
    for (t, n) in [(TipoExclusao::Pasta, "ExclusionPath"), (TipoExclusao::Extensao, "ExclusionExtension"), (TipoExclusao::Processo, "ExclusionProcess")] {
        match lista(l, n) {
            Lido::Valor(x) => v.extend(x.into_iter().map(|p| (t, p))),
            outro => return if outro == Lido::SemAdmin { Lido::SemAdmin } else { Lido::Erro("resposta estranha".into()) },
        }
    }
    Lido::Valor(v)
}

fn ameacas(w: &Wmi) -> Result<Vec<Ameaca>> {
    Ok(w.consultar("SELECT * FROM MSFT_MpThreat")?
        .iter()
        .map(|l| Ameaca {
            id: l.int("ThreatID").unwrap_or(0),
            nome: l.texto("ThreatName").unwrap_or_default(),
            gravidade: l.int("SeverityID").unwrap_or(0),
            categoria: l.int("CategoryID").unwrap_or(0),
            ativa: l.bool("IsActive").unwrap_or(false),
            executou: l.bool("DidThreatExecute").unwrap_or(false),
            itens: l.textos("Resources"),
        })
        .collect())
}

fn deteccoes(w: &Wmi, am: &[Ameaca]) -> Result<Vec<Deteccao>> {
    let mut v: Vec<Deteccao> = w
        .consultar("SELECT * FROM MSFT_MpThreatDetection")?
        .iter()
        .map(|l| {
            let id = l.int("ThreatID").unwrap_or(0);
            let a = am.iter().find(|a| a.id == id);
            let (quando, epoca) = l.texto("InitialDetectionTime").and_then(|t| data_wmi(&t)).unwrap_or_default();
            Deteccao {
                id: l.texto("DetectionID").unwrap_or_default(),
                ameaca: id,
                nome: a.map_or_else(|| format!("Ameaça {id}"), |a| a.nome.clone()),
                gravidade: a.map_or(0, |a| a.gravidade),
                estado: l.int("ThreatStatusID").unwrap_or(0),
                quando,
                epoca,
                itens: l.textos("Resources"),
                programa: l.texto("ProcessName").unwrap_or_default(),
            }
        })
        .collect();
    v.sort_by_key(|d| -d.epoca);
    Ok(v)
}

fn tpm_detalhes() -> Result<Vec<(String, String)>> {
    let l = um(&Wmi::abrir(wmi::TPM)?, "SELECT * FROM Win32_Tpm")?;
    let sn = |n: &str| l.bool(n).map(|b| if b { "Sim" } else { "Não" }.to_string());
    let campos = [
        ("Fabricante", l.texto("ManufacturerIdTxt")),
        ("Versão do fabricante", l.texto("ManufacturerVersion")),
        ("Versão da especificação", l.texto("SpecVersion")),
        ("Habilitado", sn("IsEnabled_InitialValue")),
        ("Ativado", sn("IsActivated_InitialValue")),
        ("Com proprietário", sn("IsOwned_InitialValue")),
    ];
    Ok(campos.into_iter().filter_map(|(n, v)| Some((n.to_string(), v?.trim().to_string()))).collect())
}

/// As listas reservadas do Defender, com o que o usuário atual puder ver.
pub fn reservado() -> Reservado {
    let w = match Wmi::abrir(wmi::DEFENDER) {
        Ok(w) => w,
        Err(e) => {
            let m = texto_erro(&e);
            return Reservado {
                ameacas: Lido::Erro(m.clone()),
                deteccoes: Lido::Erro(m.clone()),
                exclusoes: Lido::Erro(m.clone()),
                pastas: Lido::Erro(m.clone()),
                apps_permitidos: Lido::Erro(m.clone()),
                permitidas: Lido::Erro(m),
                tpm: tpm_detalhes().into(),
            };
        }
    };
    let am: Lido<Vec<Ameaca>> = ameacas(&w).into();
    let vazio = Vec::new();
    let nomes = am.valor().unwrap_or(&vazio);
    let det = deteccoes(&w, nomes).into();
    let (exc, pastas, apps, permitidas) = match um(&w, "SELECT * FROM MSFT_MpPreference") {
        Ok(p) => {
            let nome = |id: i64| nomes.iter().find(|a| a.id == id).map_or_else(String::new, |a| a.nome.clone());
            let ids = p.ints("ThreatIDDefaultAction_Ids");
            let ac = p.ints("ThreatIDDefaultAction_Actions");
            let perm = ids.iter().zip(ac).filter(|(_, a)| *a == 6).map(|(i, _)| (*i, nome(*i))).collect();
            // Sem administrador a lista pode vir como aviso em texto.
            let perm = match lista(&p, "ThreatIDDefaultAction_Ids") {
                Lido::SemAdmin => Lido::SemAdmin,
                _ => Lido::Valor(perm),
            };
            (exclusoes(&p), lista(&p, "ControlledFolderAccessProtectedFolders"), lista(&p, "ControlledFolderAccessAllowedApplications"), perm)
        }
        Err(e) => {
            let m = texto_erro(&e);
            (Lido::Erro(m.clone()), Lido::Erro(m.clone()), Lido::Erro(m.clone()), Lido::Erro(m))
        }
    };
    Reservado { ameacas: am, deteccoes: det, exclusoes: exc, pastas, apps_permitidos: apps, permitidas, tpm: tpm_detalhes().into() }
}

fn parte_defender() -> Parte {
    let ler = || -> Result<(Antivirus, Preferencias)> {
        let w = Wmi::abrir(wmi::DEFENDER)?;
        let a = antivirus(&um(&w, "SELECT * FROM MSFT_MpComputerStatus")?);
        let p = um(&w, "SELECT * FROM MSFT_MpPreference")?;
        let u = |n: &str| p.int(n).unwrap_or(0) as u8;
        let pref = Preferencias {
            nuvem: u("MAPSReporting"),
            amostras: u("SubmitSamplesConsent"),
            pua: u("PUAProtection"),
            pastas_controladas: u("EnableControlledFolderAccess"),
            dev_drive: p.int("PerformanceModeStatus").map(|v| v as u8),
            pastas_padrao: lista(&p, "ControlledFolderAccessDefaultProtectedFolders").valor().cloned().unwrap_or_default(),
        };
        Ok((a, pref))
    };
    let (av, pref): (Lido<Antivirus>, Lido<Preferencias>) = match ler() {
        Ok((a, p)) => (Lido::Valor(a), Lido::Valor(p)),
        Err(e) if negado(e.code().0 as u32) => (Lido::SemAdmin, Lido::SemAdmin),
        Err(e) => (Lido::Erro(texto_erro(&e)), Lido::Erro(texto_erro(&e))),
    };
    let r = reservado();
    let ev = eventos::do_defender(300).into();
    Box::new(move |e| {
        e.av = av;
        e.pref = pref;
        e.reservado.trocar(r);
        e.eventos = ev;
    })
}

fn parte_firewall() -> Parte {
    let perfis = firewall::perfis().into();
    let apps = firewall::apps().into();
    let redes: Lido<_> = Wmi::abrir(wmi::REDE)
        .and_then(|w| w.consultar("SELECT Name, NetworkCategory FROM MSFT_NetConnectionProfile"))
        .map(|v| v.iter().map(|l| (l.texto("Name").unwrap_or_default(), l.int("NetworkCategory").unwrap_or(-1))).collect())
        .into();
    Box::new(move |e| {
        e.perfis = perfis;
        e.apps_fw = apps;
        e.redes = redes;
    })
}

/// 0 desligado, 1 avisar, 2 bloquear. Valor ausente é o padrão do Windows: avisar.
pub fn nivel_smart(v: Option<&str>) -> u8 {
    match v {
        Some(t) if t.eq_ignore_ascii_case("off") => 0,
        Some(t) if t.eq_ignore_ascii_case("block") || t.eq_ignore_ascii_case("requireadmin") => 2,
        _ => 1,
    }
}

fn sid_atual() -> Result<String> {
    use windows::Win32::Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree};
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    unsafe {
        let mut h = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut h)?;
        // u64 garante o alinhamento de TOKEN_USER.
        let mut b = [0u64; 32];
        let mut n = 0;
        let r = GetTokenInformation(h, TokenUser, Some(b.as_mut_ptr() as *mut _), size_of_val(&b) as u32, &mut n);
        let _ = CloseHandle(h);
        r?;
        let u = &*(b.as_ptr() as *const TOKEN_USER);
        let mut s = windows::core::PWSTR::null();
        ConvertSidToStringSidW(u.User.Sid, &mut s)?;
        let t = s.to_string().unwrap_or_default();
        let _ = LocalFree(Some(HLOCAL(s.0 as *mut _)));
        Ok(t)
    }
}

fn conta() -> Conta {
    let bruto = |chave: &str, nome: &str| sid_atual().and_then(|s| reg::dword(LM, &format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\{chave}\{s}"), nome));
    let fatores = bruto(r"WinBio\AccountInfo", "EnrolledFactors").map(|v| v.unwrap_or(0));
    Conta {
        pin: bruto(r"Authentication\Credential Providers\{D6886603-9D2F-4EB2-B667-1971041FA96B}", "LogonCredsAvailable").map(|v| v == Some(1)).into(),
        rosto: fatores.clone().map(|f| f & 2 != 0).into(),
        digital: fatores.map(|f| f & 8 != 0).into(),
        bloqueio_dinamico: reg::dword(CU, r"Software\Microsoft\Windows NT\CurrentVersion\Winlogon", "EnableGoodbye").map(|v| v == Some(1)).into(),
    }
}

fn mit_programas() -> Result<Vec<(String, Vec<u8>)>> {
    let mut v = Vec::new();
    for n in reg::subchaves(LM, exploracao::CHAVE_PROGRAMAS)? {
        if let Ok(Some((_, b))) = reg::bruto(LM, &format!("{}\\{n}", exploracao::CHAVE_PROGRAMAS), exploracao::VALOR) {
            v.push((n, b));
        }
    }
    v.sort_by_key(|x| x.0.to_lowercase());
    Ok(v)
}

#[repr(C)]
#[derive(Default)]
struct TpmInfo {
    estrutura: u32,
    versao: u32,
    interface: u32,
    revisao: u32,
}

#[link(name = "tbs", kind = "raw-dylib")]
unsafe extern "system" {
    fn Tbsi_GetDeviceInfo(tam: u32, info: *mut TpmInfo) -> u32;
}

/// Versão do TPM pelo serviço base (não precisa de administrador). `None`: não há TPM.
fn tpm() -> Lido<Option<String>> {
    let mut i = TpmInfo::default();
    match unsafe { Tbsi_GetDeviceInfo(size_of::<TpmInfo>() as u32, &mut i) } {
        0 => Lido::Valor(Some(match i.versao {
            1 => "1.2".into(),
            2 => "2.0".into(),
            n => format!("desconhecida ({n})"),
        })),
        0x8028_400F => Lido::Valor(None), // TBS_E_TPM_NOT_FOUND
        n => Lido::Erro(format!("0x{n:08X}")),
    }
}

fn parte_registro() -> Parte {
    const CC: &str = r"SYSTEM\CurrentControlSet\Control";
    let lm = |k: &str, n: &str| -> Lido<Option<u32>> { reg::dword(LM, &format!("{CC}\\{k}"), n).into() };
    let reputacao = Reputacao {
        apps: reg::texto(LM, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer", "SmartScreenEnabled").into(),
        apps_politica: reg::dword(LM, r"SOFTWARE\Policies\Microsoft\Windows\System", "EnableSmartScreen").ok().flatten(),
        edge: reg::dword(CU, CHAVE_EDGE, "").into(),
        edge_pua: reg::dword(CU, CHAVE_EDGE_PUA, "").into(),
        loja: reg::dword(CU, CHAVE_LOJA, "EnableWebContentEvaluation").into(),
        controle: lm(r"CI\Policy", "VerifiedAndReputablePolicyState"),
    };
    let sistema = reg::bruto(LM, exploracao::CHAVE_SISTEMA, exploracao::VALOR).map(|v| v.map(|x| x.1).unwrap_or_default()).into();
    let programas = mit_programas().into();
    let guarda = Wmi::abrir(wmi::GUARDA).and_then(|w| um(&w, "SELECT * FROM Win32_DeviceGuard"));
    // 3 e 6 estão na lista da Microsoft para AvailableSecurityProperties. Sem lista nenhuma, não se sabe.
    let tem = |n: i64| match &guarda {
        Ok(l) => match l.ints("AvailableSecurityProperties") {
            v if v.is_empty() => Lido::Erro("sem resposta".into()),
            v => Lido::Valor(v.contains(&n)),
        },
        Err(e) if negado(e.code().0 as u32) => Lido::SemAdmin,
        Err(e) => Lido::Erro(texto_erro(e)),
    };
    let (tem_dma, tem_smm) = (tem(3), tem(6));
    let (hvci, cred, vbs) = match guarda {
        Ok(l) => {
            let s = l.ints("SecurityServicesRunning");
            (Lido::Valor(s.contains(&2)), Lido::Valor(s.contains(&1)), l.int("VirtualizationBasedSecurityStatus").map_or(Lido::Erro("sem resposta".into()), Lido::Valor))
        }
        Err(e) if negado(e.code().0 as u32) => (Lido::SemAdmin, Lido::SemAdmin, Lido::SemAdmin),
        Err(e) => (Lido::Erro(texto_erro(&e)), Lido::Erro(texto_erro(&e)), Lido::Erro(texto_erro(&e))),
    };
    let disp = Dispositivo {
        hvci_rodando: hvci,
        hvci_ligado: lm(r"DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity", "Enabled"),
        vbs,
        credenciais: cred,
        tem_dma,
        tem_smm,
        lsa: lm("Lsa", "RunAsPPL"),
        lista_drivers: lm(r"CI\Config", "VulnerableDriverBlocklistEnable"),
        boot_seguro: lm(r"SecureBoot\State", "UEFISecureBootEnabled"),
        tpm: tpm(),
    };
    let conta = conta();
    let avisos = NOTIFICACOES
        .iter()
        .map(|(_, maquina, sub, nome, ..)| reg::dword(if *maquina { LM } else { CU }, &format!("{CHAVE_CENTRAL}\\{sub}"), nome).map(|v| v.unwrap_or(0) == 0))
        .collect::<Result<Vec<bool>>>()
        .into();
    Box::new(move |e| {
        e.reputacao = reputacao;
        e.mit_sistema = sistema;
        e.mit_programas = programas;
        e.disp = disp;
        e.conta = conta;
        e.avisos = avisos;
    })
}

fn discos() -> Result<Vec<Disco>> {
    use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives};
    let mapa = unsafe { GetLogicalDrives() };
    let mut v = Vec::new();
    for i in 0..26u8 {
        if mapa & (1 << i) == 0 {
            continue;
        }
        let letra = format!("{}:", (b'A' + i) as char);
        let raiz = windows::core::HSTRING::from(format!("{letra}\\"));
        // 3 = disco fixo (DRIVE_FIXED)
        if unsafe { GetDriveTypeW(&raiz) } != 3 {
            continue;
        }
        let (mut livre, mut total) = (0, 0);
        if unsafe { GetDiskFreeSpaceExW(&raiz, None, Some(&mut total), Some(&mut livre)) }.is_ok() {
            v.push(Disco { letra, livre, total });
        }
    }
    Ok(v)
}

fn bateria() -> Result<Bateria> {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s)? };
    Ok(Bateria {
        existe: s.BatteryFlag != 255 && s.BatteryFlag & 128 == 0,
        porcento: (s.BatteryLifePercent <= 100).then_some(s.BatteryLifePercent),
        na_tomada: s.ACLineStatus == 1,
        economia: s.SystemStatusFlag == 1,
    })
}

fn servico_hora(w: &Wmi) -> Result<(bool, bool)> {
    let l = um(w, "SELECT State, StartMode FROM Win32_Service WHERE Name='w32time'")?;
    Ok((l.texto("State").as_deref() == Some("Running"), l.texto("StartMode").as_deref() == Some("Disabled")))
}

fn parte_saude() -> Parte {
    let w = Wmi::abrir(wmi::CIM);
    let com = |f: &dyn Fn(&Wmi) -> Result<usize>| -> Lido<usize> {
        match &w {
            Ok(w) => f(w).into(),
            Err(e) => Lido::Erro(texto_erro(e)),
        }
    };
    let s = Saude {
        discos: discos().into(),
        bateria: bateria().into(),
        hora: match &w {
            Ok(w) => servico_hora(w).into(),
            Err(e) => Lido::Erro(texto_erro(e)),
        },
        falhas: eventos::falhas_de_apps().into(),
        // 22 = desativado pela pessoa, 45 = desconectado: não são defeito.
        drivers: com(&|w| Ok(w.consultar("SELECT ConfigManagerErrorCode FROM Win32_PnPEntity WHERE ConfigManagerErrorCode <> 0 AND ConfigManagerErrorCode <> 22 AND ConfigManagerErrorCode <> 45")?.len())),
    };
    Box::new(move |e| e.saude = s)
}

fn parte_central() -> Parte {
    use windows::Win32::System::SecurityCenter::*;
    let ler = || -> Result<Vec<Provedor>> {
        let w = Wmi::abrir(wmi::CENTRAL)?;
        let mut v = Vec::new();
        for (classe, tipo) in [("AntiVirusProduct", "Antivírus"), ("FirewallProduct", "Firewall"), ("AntiSpywareProduct", "Antispyware")] {
            for l in w.consultar(&format!("SELECT displayName, productState FROM {classe}"))? {
                let (estado, atual) = estado_provedor(l.int("productState").unwrap_or(0) as u32);
                v.push(Provedor { nome: l.texto("displayName").unwrap_or_default(), tipo, estado, atualizado: (classe != "FirewallProduct").then_some(atual) });
            }
        }
        Ok(v)
    };
    let provedores = ler().into();
    let itens = [
        ("Antivírus", WSC_SECURITY_PROVIDER_ANTIVIRUS),
        ("Firewall", WSC_SECURITY_PROVIDER_FIREWALL),
        ("Atualizações automáticas", WSC_SECURITY_PROVIDER_AUTOUPDATE_SETTINGS),
        ("Configurações de Internet", WSC_SECURITY_PROVIDER_INTERNET_SETTINGS),
        ("Controle de Conta de Usuário", WSC_SECURITY_PROVIDER_USER_ACCOUNT_CONTROL),
        ("Serviço da Central de Segurança", WSC_SECURITY_PROVIDER_SERVICE),
    ];
    let central = itens
        .into_iter()
        .map(|(n, p)| {
            let mut h = WSC_SECURITY_PROVIDER_HEALTH::default();
            unsafe { WscGetSecurityProviderHealth(p.0 as u32, &mut h) }.map(|_| (n, h.0))
        })
        .collect::<Result<Vec<_>>>()
        .into();
    Box::new(move |e| {
        e.provedores = provedores;
        e.central = central;
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Leitura de verdade desta máquina: só tipos, contagens e estados; nenhum nome ou caminho.
    /// `cargo test -p seguranca --target-dir target\novos -- --ignored --nocapture leitura_real`
    #[test]
    #[ignore]
    fn leitura_real() {
        let _com = Com::novo();
        let t = std::time::Instant::now();
        let mut e = Estado::default();
        for (n, f) in [("defender", parte_defender as fn() -> Parte), ("firewall", parte_firewall), ("registro", parte_registro), ("saúde", parte_saude), ("central", parte_central)] {
            let i = std::time::Instant::now();
            f()(&mut e);
            println!("{n}: {} ms", i.elapsed().as_millis());
        }
        fn conta<T>(l: &Lido<Vec<T>>) -> String {
            l.valor().map_or_else(|| l.falta(), |v| format!("{} itens", v.len()))
        }
        println!("antivírus: {:?}", e.av);
        println!("preferências: {:?}", e.pref.valor().map(|p| (p.nuvem, p.amostras, p.pua, p.pastas_controladas, p.dev_drive, p.pastas_padrao.len())));
        let r = &e.reservado;
        println!("ameaças {} | detecções {} | exclusões {}", conta(&r.ameacas), conta(&r.deteccoes), conta(&r.exclusoes));
        println!("pastas {} | apps {} | permitidas {} | tpm {}", conta(&r.pastas), conta(&r.apps_permitidos), conta(&r.permitidas), conta(&r.tpm));
        println!("eventos {} {:?}", conta(&e.eventos), e.eventos.valor().map(|v| v.iter().fold(std::collections::BTreeMap::new(), |mut m, x| { *m.entry(x.numero).or_insert(0) += 1; m })));
        println!("perfis {:?}", e.perfis);
        println!("redes {} | apps do firewall {}", conta(&e.redes), conta(&e.apps_fw));
        println!("reputação {:?}", e.reputacao);
        println!("mitigação do sistema {:?} | programas {}", e.mit_sistema.valor(), conta(&e.mit_programas));
        println!("dispositivo {:?}", e.disp);
        println!("saúde {:?}", (&e.saude.discos.valor().map(Vec::len), &e.saude.bateria, &e.saude.hora, &e.saude.falhas, &e.saude.drivers));
        println!("conta {:?}", e.conta);
        println!("provedores {} | central {:?} | avisos {:?}", conta(&e.provedores), e.central, e.avisos);
        println!("total {} ms", t.elapsed().as_millis());
        assert!(e.av.valor().is_some() && e.perfis.valor().is_some());
    }

    #[test]
    fn smartscreen() {
        assert_eq!([nivel_smart(None), nivel_smart(Some("Off")), nivel_smart(Some("RequireAdmin")), nivel_smart(Some("Warn"))], [1, 0, 2, 1]);
    }
}
