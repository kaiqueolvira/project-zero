//! As mudanças que o app sabe fazer: uma lista FECHADA. Cada ação vira argumentos (para a cópia
//! elevada), é relida com validação e só então executada. Nada aqui monta linha de shell.
//!
//! NÃO TESTADO DE VERDADE: por segurança do dono, nenhuma destas ações foi executada no
//! desenvolvimento. Os testes conferem a validação e os parâmetros montados.

use crate::dados::*;
use crate::exploracao;
use crate::mitiga;
use crate::reg::{self, Gravar};
use crate::wmi::{self, Valor, Wmi};
use windows::Win32::System::Registry::HKEY;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trato {
    Quarentena,
    Remover,
    Permitir,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Acao {
    LerAdmin,
    VerificarRapida,
    VerificarCompleta,
    VerificarPasta(String),
    VerificarOffline,
    Cancelar,
    Atualizar,
    TempoReal(bool),
    Nuvem(bool),
    Amostras(u8),
    DevDrive(bool),
    Exclusao(TipoExclusao, String, bool),
    PastasControladas(bool),
    PastaProtegida(String, bool),
    AppPermitido(String, bool),
    Tratar(i64, Trato),
    DesfazerPermissao(i64),
    Restaurar(i64),
    FwLigado(i32, bool),
    FwBloquear(i32, bool),
    FwAvisar(i32, bool),
    FwPermitirApp(String, bool, bool),
    FwRegra(String, i32, bool),
    FwPadroes,
    SmartApps(u8),
    SmartEdge(bool),
    SmartEdgePua(bool),
    SmartLoja(bool),
    Pua(u8),
    MitSistema(usize, u8),
    MitPrograma(String, usize, u8),
    MitApagar(String),
    /// Programa, posição em `mitiga::EXTRAS`, ligada?
    MitExtra(String, usize, bool),
    /// Aplica uma política em XML.
    MitImportar(String),
    Memoria(bool),
    ListaDrivers(bool),
    Avisos(usize, bool),
}

const CHAVE_HVCI: &str = r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity";
const CHAVE_CI: &str = r"SYSTEM\CurrentControlSet\Control\CI\Config";
const CHAVE_EXPLORER: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer";

/// Caminho completo local ou de rede, sem curingas nem caracteres que virem outra coisa.
pub fn caminho_valido(p: &str) -> bool {
    let b = p.as_bytes();
    let local = b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\';
    let rede = p.strip_prefix(r"\\").is_some_and(|r| !r.starts_with(['?', '.', '\\']) && r.contains('\\'));
    (local || rede)
        && p.chars().count() <= 1024
        && !p.chars().any(|c| c.is_control() || "\"<>|?*".contains(c))
        && !p.chars().skip(2).any(|c| c == ':')
        && !p.split('\\').any(|s| s == "..")
}

fn nome_exe(p: &str) -> bool {
    p.len() > 4
        && p.len() <= 128
        && p.to_ascii_lowercase().ends_with(".exe")
        && !p.starts_with(['.', ' ', '-'])
        && p.chars().all(|c| c.is_alphanumeric() || " ._-()+".contains(c))
}

/// Confere o texto de uma exclusão; devolve o erro para mostrar no campo.
pub fn validar_exclusao(t: TipoExclusao, v: &str) -> Result<(), &'static str> {
    match t {
        TipoExclusao::Pasta if caminho_valido(v) => Ok(()),
        TipoExclusao::Pasta => Err("Use um caminho completo, como C:\\Projetos"),
        TipoExclusao::Extensao => {
            let e = v.strip_prefix('.').unwrap_or(v);
            if !e.is_empty() && e.len() <= 16 && e.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { Ok(()) } else { Err("Use só a extensão, como .log") }
        }
        TipoExclusao::Processo if nome_exe(v) || (caminho_valido(v) && v.to_ascii_lowercase().ends_with(".exe")) => Ok(()),
        TipoExclusao::Processo => Err("Use o nome do programa, como app.exe"),
    }
}

pub fn exe_valido(v: &str) -> bool {
    nome_exe(v)
}

fn caminho_exe(p: &str) -> bool {
    caminho_valido(p) && p.to_ascii_lowercase().ends_with(".exe")
}

fn regra_valida(c: &str) -> bool {
    c.chars().count() <= 512 && !c.chars().any(char::is_control) && (c.starts_with("g:") || c.starts_with("r:")) && c.len() > 2
}

fn b(v: bool) -> String {
    if v { "1" } else { "0" }.into()
}

impl Acao {
    /// Argumentos para a cópia elevada (e também o identificador das linhas da tela).
    pub fn args(&self) -> Vec<String> {
        use Acao::*;
        let s = |t: &str| t.to_string();
        match self {
            LerAdmin => vec![s("ler-admin")],
            VerificarRapida => vec![s("verificar-rapida")],
            VerificarCompleta => vec![s("verificar-completa")],
            VerificarPasta(p) => vec![s("verificar-pasta"), p.clone()],
            VerificarOffline => vec![s("verificar-offline")],
            Cancelar => vec![s("cancelar")],
            Atualizar => vec![s("atualizar")],
            TempoReal(v) => vec![s("tempo-real"), b(*v)],
            Nuvem(v) => vec![s("nuvem"), b(*v)],
            Amostras(v) => vec![s("amostras"), v.to_string()],
            DevDrive(v) => vec![s("dev-drive"), b(*v)],
            Exclusao(t, p, v) => {
                let t = match t {
                    TipoExclusao::Pasta => "pasta",
                    TipoExclusao::Extensao => "extensao",
                    TipoExclusao::Processo => "processo",
                };
                vec![s("exclusao"), s(t), p.clone(), b(*v)]
            }
            PastasControladas(v) => vec![s("pastas-controladas"), b(*v)],
            PastaProtegida(p, v) => vec![s("pasta-protegida"), p.clone(), b(*v)],
            AppPermitido(p, v) => vec![s("app-permitido"), p.clone(), b(*v)],
            Tratar(id, t) => {
                let t = match t {
                    Trato::Quarentena => "quarentena",
                    Trato::Remover => "remover",
                    Trato::Permitir => "permitir",
                };
                vec![s("tratar"), id.to_string(), s(t)]
            }
            DesfazerPermissao(id) => vec![s("desfazer-permissao"), id.to_string()],
            Restaurar(id) => vec![s("restaurar"), id.to_string()],
            FwLigado(p, v) => vec![s("fw-ligado"), p.to_string(), b(*v)],
            FwBloquear(p, v) => vec![s("fw-bloquear"), p.to_string(), b(*v)],
            FwAvisar(p, v) => vec![s("fw-avisar"), p.to_string(), b(*v)],
            FwPermitirApp(p, a, u) => vec![s("fw-permitir-app"), p.clone(), b(*a), b(*u)],
            FwRegra(c, p, v) => vec![s("fw-regra"), c.clone(), p.to_string(), b(*v)],
            FwPadroes => vec![s("fw-padroes")],
            SmartApps(v) => vec![s("smart-apps"), v.to_string()],
            SmartEdge(v) => vec![s("smart-edge"), b(*v)],
            SmartEdgePua(v) => vec![s("smart-edge-pua"), b(*v)],
            SmartLoja(v) => vec![s("smart-loja"), b(*v)],
            Pua(v) => vec![s("pua"), v.to_string()],
            MitSistema(i, v) => vec![s("mit-sistema"), i.to_string(), v.to_string()],
            MitPrograma(e, i, v) => vec![s("mit-programa"), e.clone(), i.to_string(), v.to_string()],
            MitApagar(e) => vec![s("mit-apagar"), e.clone()],
            MitExtra(e, i, v) => vec![s("mit-extra"), e.clone(), i.to_string(), b(*v)],
            MitImportar(p) => vec![s("mit-importar"), p.clone()],
            Memoria(v) => vec![s("memoria"), b(*v)],
            ListaDrivers(v) => vec![s("lista-drivers"), b(*v)],
            Avisos(i, v) => vec![s("avisos"), i.to_string(), b(*v)],
        }
    }

    /// Lê e valida. Qualquer coisa fora da lista, a mais, a menos ou fora da faixa vira `None`.
    pub fn ler(a: &[String]) -> Option<Acao> {
        use Acao::*;
        let v: Vec<&str> = a.iter().map(String::as_str).collect();
        let sn = |t: &str| match t {
            "1" => Some(true),
            "0" => Some(false),
            _ => None,
        };
        let ate = |t: &str, max: u8| t.parse::<u8>().ok().filter(|n| *n <= max);
        let perfil = |t: &str| t.parse::<i32>().ok().filter(|p| matches!(p, 1 | 2 | 4));
        let id = |t: &str| t.parse::<i64>().ok().filter(|n| *n > 0);
        let cam = |t: &str| caminho_valido(t).then(|| t.to_string());
        let r = match v[..] {
            ["ler-admin"] => LerAdmin,
            ["verificar-rapida"] => VerificarRapida,
            ["verificar-completa"] => VerificarCompleta,
            ["verificar-pasta", p] => VerificarPasta(cam(p)?),
            ["verificar-offline"] => VerificarOffline,
            ["cancelar"] => Cancelar,
            ["atualizar"] => Atualizar,
            ["tempo-real", x] => TempoReal(sn(x)?),
            ["nuvem", x] => Nuvem(sn(x)?),
            ["amostras", x] => Amostras(ate(x, 3)?),
            ["dev-drive", x] => DevDrive(sn(x)?),
            ["exclusao", t, p, x] => {
                let t = match t {
                    "pasta" => TipoExclusao::Pasta,
                    "extensao" => TipoExclusao::Extensao,
                    "processo" => TipoExclusao::Processo,
                    _ => return None,
                };
                let x = sn(x)?;
                // Para tirar, aceita o que já está lá (pode ter curinga), sem caractere de controle.
                if x {
                    validar_exclusao(t, p).ok()?;
                } else if p.is_empty() || p.len() > 2048 || p.chars().any(char::is_control) {
                    return None;
                }
                Exclusao(t, p.to_string(), x)
            }
            ["pastas-controladas", x] => PastasControladas(sn(x)?),
            ["pasta-protegida", p, x] => PastaProtegida(cam(p)?, sn(x)?),
            ["app-permitido", p, x] => AppPermitido(caminho_exe(p).then(|| p.to_string())?, sn(x)?),
            ["tratar", i, t] => Tratar(
                id(i)?,
                match t {
                    "quarentena" => Trato::Quarentena,
                    "remover" => Trato::Remover,
                    "permitir" => Trato::Permitir,
                    _ => return None,
                },
            ),
            ["desfazer-permissao", i] => DesfazerPermissao(id(i)?),
            ["restaurar", i] => Restaurar(id(i)?),
            ["fw-ligado", p, x] => FwLigado(perfil(p)?, sn(x)?),
            ["fw-bloquear", p, x] => FwBloquear(perfil(p)?, sn(x)?),
            ["fw-avisar", p, x] => FwAvisar(perfil(p)?, sn(x)?),
            ["fw-permitir-app", p, a, u] => {
                let (a, u) = (sn(a)?, sn(u)?);
                if !caminho_exe(p) || !(a || u) {
                    return None;
                }
                FwPermitirApp(p.to_string(), a, u)
            }
            ["fw-regra", c, p, x] => FwRegra(regra_valida(c).then(|| c.to_string())?, perfil(p)?, sn(x)?),
            ["fw-padroes"] => FwPadroes,
            ["smart-apps", x] => SmartApps(ate(x, 2)?),
            ["smart-edge", x] => SmartEdge(sn(x)?),
            ["smart-edge-pua", x] => SmartEdgePua(sn(x)?),
            ["smart-loja", x] => SmartLoja(sn(x)?),
            ["pua", x] => Pua(ate(x, 2)?),
            ["mit-sistema", i, x] => {
                let i: usize = i.parse().ok()?;
                exploracao::mitigacao(i)?.sistema?;
                MitSistema(i, ate(x, 2)?)
            }
            ["mit-programa", e, i, x] => {
                let i: usize = i.parse().ok()?;
                exploracao::mitigacao(i)?;
                MitPrograma(nome_exe(e).then(|| e.to_string())?, i, ate(x, 2)?)
            }
            ["mit-extra", e, i, x] => MitExtra(nome_exe(e).then(|| e.to_string())?, i.parse().ok().filter(|i| *i < mitiga::EXTRAS.len())?, sn(x)?),
            ["mit-importar", p] => MitImportar((caminho_valido(p) && p.to_ascii_lowercase().ends_with(".xml")).then(|| p.to_string())?),
            ["mit-apagar", e] => MitApagar(nome_exe(e).then(|| e.to_string())?),
            ["memoria", x] => Memoria(sn(x)?),
            ["lista-drivers", x] => ListaDrivers(sn(x)?),
            ["avisos", i, x] => Avisos(i.parse().ok().filter(|i| *i < NOTIFICACOES.len())?, sn(x)?),
            _ => return None,
        };
        Some(r)
    }

    /// Precisa da cópia elevada? As demais tentam primeiro sem administrador.
    pub fn exige_admin(&self) -> bool {
        use Acao::*;
        match self {
            VerificarRapida | VerificarCompleta | VerificarPasta(_) | Atualizar | SmartEdge(_) | SmartEdgePua(_) | SmartLoja(_) => false,
            Avisos(i, _) => NOTIFICACOES[*i].1,
            _ => true,
        }
    }

    /// Muda algo que só a política em XML mostra?
    pub fn mexe_na_politica(&self) -> bool {
        matches!(self, Acao::MitExtra(..) | Acao::MitImportar(_) | Acao::MitApagar(_))
    }

    pub fn e_verificacao(&self) -> bool {
        matches!(self, Acao::VerificarRapida | Acao::VerificarCompleta | Acao::VerificarPasta(_))
    }

    /// A Proteção contra Adulteração barra programas que tentam isto.
    pub fn barrada_por_adulteracao(&self) -> bool {
        matches!(self, Acao::TempoReal(false) | Acao::Nuvem(false))
    }
}

/// Um passo no WMI do Defender.
#[derive(Debug, PartialEq)]
pub struct Chamada {
    pub classe: &'static str,
    pub metodo: &'static str,
    pub params: Vec<(&'static str, Valor)>,
}

/// Os passos WMI de uma ação (vazio: a ação usa outro caminho).
pub fn chamadas(a: &Acao) -> Vec<Chamada> {
    use Acao::*;
    let c = |classe, metodo, params| Chamada { classe, metodo, params };
    let pref = |n: &'static str, v: Valor| vec![c("MSFT_MpPreference", "Set", vec![(n, v)])];
    let lista = |n: &'static str, v: &str, por: bool| {
        vec![c("MSFT_MpPreference", if por { "Add" } else { "Remove" }, vec![(n, Valor::Textos(vec![v.to_string()]))])]
    };
    let regra = |id: i64, n: u8| vec![("ThreatIDDefaultAction_Ids", Valor::I64s(vec![id])), ("ThreatIDDefaultAction_Actions", Valor::U8s(vec![n]))];
    match a {
        VerificarRapida => vec![c("MSFT_MpScan", "Start", vec![("ScanType", Valor::U8(1))])],
        VerificarCompleta => vec![c("MSFT_MpScan", "Start", vec![("ScanType", Valor::U8(2))])],
        VerificarPasta(p) => vec![c("MSFT_MpScan", "Start", vec![("ScanType", Valor::U8(3)), ("ScanPath", Valor::Texto(p.clone()))])],
        VerificarOffline => vec![c("MSFT_MpWDOScan", "Start", vec![])],
        Atualizar => vec![c("MSFT_MpSignature", "Update", vec![])],
        TempoReal(v) => pref("DisableRealtimeMonitoring", Valor::Bool(!v)),
        Nuvem(v) => pref("MAPSReporting", Valor::U8(if *v { 2 } else { 0 })),
        Amostras(v) => pref("SubmitSamplesConsent", Valor::U8(*v)),
        DevDrive(v) => pref("PerformanceModeStatus", Valor::U8(!*v as u8)), // 0 = ligado
        Pua(v) => pref("PUAProtection", Valor::U8(*v)),
        PastasControladas(v) => pref("EnableControlledFolderAccess", Valor::U8(*v as u8)),
        Exclusao(t, p, por) => match t {
            TipoExclusao::Pasta => lista("ExclusionPath", p, *por),
            TipoExclusao::Extensao => lista("ExclusionExtension", p, *por),
            TipoExclusao::Processo => lista("ExclusionProcess", p, *por),
        },
        PastaProtegida(p, por) => lista("ControlledFolderAccessProtectedFolders", p, *por),
        AppPermitido(p, por) => lista("ControlledFolderAccessAllowedApplications", p, *por),
        Tratar(id, Trato::Permitir) => vec![c("MSFT_MpPreference", "Add", regra(*id, 6))],
        // Define a ação desta ameaça, manda o Defender agir e tira a regra, para não virar permanente.
        Tratar(id, t) => {
            let n = if *t == Trato::Quarentena { 2 } else { 3 };
            vec![c("MSFT_MpPreference", "Add", regra(*id, n)), c("MSFT_MpThreat", "Remove", vec![]), c("MSFT_MpPreference", "Remove", regra(*id, n))]
        }
        DesfazerPermissao(id) => vec![c("MSFT_MpPreference", "Remove", regra(*id, 6))],
        _ => vec![],
    }
}

/// Gravação no registro de uma ação simples: (raiz, chave, nome, valor).
pub fn gravacao(a: &Acao) -> Option<(HKEY, String, &'static str, Gravar)> {
    use Acao::*;
    let cu = |k: &str, v: bool| Some((reg::CU, k.to_string(), "", Gravar::Dword(v as u32)));
    match a {
        SmartApps(v) => Some((reg::LM, CHAVE_EXPLORER.into(), "SmartScreenEnabled", Gravar::Texto(["Off", "Warn", "Block"][*v as usize]))),
        SmartEdge(v) => cu(crate::leitura::CHAVE_EDGE, *v),
        SmartEdgePua(v) => cu(crate::leitura::CHAVE_EDGE_PUA, *v),
        SmartLoja(v) => Some((reg::CU, crate::leitura::CHAVE_LOJA.into(), "EnableWebContentEvaluation", Gravar::Dword(*v as u32))),
        Memoria(v) => Some((reg::LM, CHAVE_HVCI.into(), "Enabled", Gravar::Dword(*v as u32))),
        ListaDrivers(v) => Some((reg::LM, CHAVE_CI.into(), "VulnerableDriverBlocklistEnable", Gravar::Dword(*v as u32))),
        Avisos(i, ligar) => {
            let (_, maquina, sub, nome, ..) = NOTIFICACOES[*i];
            Some((if maquina { reg::LM } else { reg::CU }, format!("{CHAVE_CENTRAL}\\{sub}"), nome, Gravar::Dword(!ligar as u32)))
        }
        _ => None,
    }
}

/// Valor novo do `MitigationOptions`: tudo no padrão apaga o valor.
pub fn mitigacao_nova(atual: Option<(u32, Vec<u8>)>, ix: usize, v: u8, sistema: bool) -> Gravar {
    let (tipo, bytes) = atual.unwrap_or((if sistema { 3 } else { 11 }, Vec::new()));
    let n = exploracao::com_campo(&bytes, ix, v);
    if n.iter().all(|x| *x == 0) {
        Gravar::Apagar
    } else if tipo == 11 && n.len() == 8 {
        Gravar::Qword(n)
    } else {
        Gravar::Binario(n)
    }
}

/// Argumentos do MpCmdRun (o WMI não tem cancelar nem restaurar).
pub fn mpcmdrun_restaurar(nome: &str, itens: &[String]) -> Vec<Vec<String>> {
    let s = |t: &str| t.to_string();
    let arquivos: Vec<&str> = itens.iter().filter_map(|r| arquivo_do_recurso(r)).filter(|p| caminho_valido(p)).collect();
    if arquivos.is_empty() {
        return vec![vec![s("-Restore"), s("-Name"), s(nome)]];
    }
    arquivos.into_iter().map(|p| vec![s("-Restore"), s("-FilePath"), s(p)]).collect()
}

/// Resultado de uma ação: código (HRESULT/Win32) e texto para mostrar.
#[derive(Clone, Debug, PartialEq)]
pub struct Falha {
    pub codigo: u32,
    pub texto: String,
}

impl From<windows::core::Error> for Falha {
    fn from(e: windows::core::Error) -> Self {
        Falha { codigo: e.code().0 as u32, texto: texto_erro(&e) }
    }
}

pub fn falha(t: impl Into<String>) -> Falha {
    Falha { codigo: 0x8000_4005, texto: t.into() }
}

fn rodar_mpcmdrun(args: &[String]) -> Result<(), Falha> {
    use std::os::windows::process::CommandExt;
    // O caminho vem do HKLM (só o administrador escreve lá), não do ambiente.
    let pasta = reg::texto(reg::LM, r"SOFTWARE\Microsoft\Windows Defender", "InstallLocation")?.ok_or_else(|| falha("não achei a pasta do Defender"))?;
    let exe = std::path::Path::new(&pasta).join("MpCmdRun.exe");
    let r = std::process::Command::new(exe).args(args).creation_flags(0x0800_0000).output().map_err(|e| falha(e.to_string()))?;
    if r.status.success() {
        return Ok(());
    }
    let t = String::from_utf8_lossy(&r.stdout);
    let ultima = t.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string();
    Err(falha(format!("o Defender respondeu {} {ultima}", r.status.code().unwrap_or(-1))))
}

/// PONTO ÚNICO de toda mudança no Windows. Em teste (palco ou `cargo test`) recusa tudo.
pub fn executar(a: &Acao) -> Result<(), Falha> {
    if crate::travado() {
        return Err(falha("em teste, nenhuma mudança é feita"));
    }
    // Só valores que passam pela mesma validação da cópia elevada.
    if Acao::ler(&a.args()).as_ref() != Some(a) {
        return Err(falha("parâmetros recusados"));
    }
    let passos = chamadas(a);
    if !passos.is_empty() {
        let w = Wmi::abrir(wmi::DEFENDER)?;
        let mut erro = None;
        for (i, p) in passos.iter().enumerate() {
            // Se o primeiro passo falha, para; depois dele sempre chega ao último, que desfaz a regra.
            let r = match w.chamar(p.classe, p.metodo, &p.params) {
                Ok(0) => Ok(()),
                Ok(n) => Err(Falha { codigo: n, texto: texto_erro(&windows::core::HRESULT(n as i32).into()) }),
                Err(e) => Err(e.into()),
            };
            if let Err(e) = r {
                erro.get_or_insert(e);
                if i == 0 {
                    break;
                }
            }
        }
        return erro.map_or(Ok(()), Err);
    }
    if let Some((raiz, chave, nome, v)) = gravacao(a) {
        return Ok(reg::gravar(raiz, &chave, nome, &v)?);
    }
    match a {
        Acao::Cancelar => rodar_mpcmdrun(&["-Scan".into(), "-Cancel".into()]),
        Acao::Restaurar(id) => {
            let r = crate::leitura::reservado();
            let d = r.deteccoes.valor().and_then(|v| v.iter().filter(|d| d.ameaca == *id).max_by_key(|d| d.epoca)).ok_or_else(|| falha("não achei essa ameaça no histórico"))?;
            mpcmdrun_restaurar(&d.nome, &d.itens).iter().try_for_each(|a| rodar_mpcmdrun(a))
        }
        Acao::MitSistema(i, v) => {
            let n = mitigacao_nova(reg::bruto(reg::LM, exploracao::CHAVE_SISTEMA, exploracao::VALOR)?, *i, *v, true);
            Ok(reg::gravar(reg::LM, exploracao::CHAVE_SISTEMA, exploracao::VALOR, &n)?)
        }
        Acao::MitPrograma(e, i, v) => {
            let k = format!("{}\\{e}", exploracao::CHAVE_PROGRAMAS);
            let n = mitigacao_nova(reg::bruto(reg::LM, &k, exploracao::VALOR)?, *i, *v, false);
            Ok(reg::gravar(reg::LM, &k, exploracao::VALOR, &n)?)
        }
        Acao::MitApagar(e) => {
            // Junto vai o modo de auditoria, que fica num valor ao lado.
            let k = format!("{}\\{e}", exploracao::CHAVE_PROGRAMAS);
            Ok(["MitigationAuditOptions", exploracao::VALOR].iter().try_for_each(|v| reg::gravar(reg::LM, &k, v, &Gravar::Apagar))?)
        }
        Acao::MitExtra(e, i, v) => mitiga::mudar(e, *i, *v),
        Acao::MitImportar(p) => mitiga::importar(p),
        Acao::LerAdmin => Ok(()),
        _ => Ok(crate::firewall::mudar(a)?),
    }
}

/// O estado relido confirma a mudança? `None`: não dá para conferir só pela leitura.
pub fn confirmada(a: &Acao, e: &Estado) -> Option<bool> {
    use Acao::*;
    let av = e.av.valor();
    let p = e.pref.valor();
    let r = &e.reservado;
    let tem = |l: &Lido<Vec<String>>, x: &str| l.valor().map(|v| v.iter().any(|y| y.trim_end_matches('\\').eq_ignore_ascii_case(x.trim_end_matches('\\'))));
    let perfil = |id: i32| e.perfis.valor().and_then(|v| v.iter().find(|p| p.id == id));
    match a {
        TempoReal(v) => av.map(|x| x.tempo_real == *v),
        Nuvem(v) => p.map(|x| (x.nuvem > 0) == *v),
        Amostras(v) => p.map(|x| x.amostras == *v),
        DevDrive(v) => p.and_then(|x| x.dev_drive).map(|d| (d == 0) == *v),
        Pua(v) => p.map(|x| x.pua == *v),
        PastasControladas(v) => p.map(|x| (x.pastas_controladas == 1) == *v),
        Exclusao(t, x, por) => r.exclusoes.valor().map(|v| {
            let limpo = |s: &str| s.trim_start_matches('.').to_lowercase();
            v.iter().any(|(tt, y)| tt == t && limpo(y) == limpo(x)) == *por
        }),
        PastaProtegida(x, por) => tem(&r.pastas, x).map(|t| t == *por),
        AppPermitido(x, por) => tem(&r.apps_permitidos, x).map(|t| t == *por),
        Tratar(id, Trato::Permitir) => r.permitidas.valor().map(|v| v.iter().any(|x| x.0 == *id)),
        DesfazerPermissao(id) => r.permitidas.valor().map(|v| !v.iter().any(|x| x.0 == *id)),
        Tratar(id, _) => r.ameacas.valor().map(|v| !v.iter().any(|x| x.id == *id && x.ativa)),
        FwLigado(id, v) => perfil(*id).map(|x| x.ligado == *v),
        FwBloquear(id, v) => perfil(*id).map(|x| x.bloquear_tudo == *v),
        FwAvisar(id, v) => perfil(*id).map(|x| x.avisar == *v),
        FwRegra(c, p, v) => e.apps_fw.valor().and_then(|l| l.iter().find(|x| x.chave == *c)).map(|x| if *p == 4 { x.publica } else { x.privada } == *v),
        SmartApps(v) => e.reputacao.apps.valor().map(|x| crate::leitura::nivel_smart(x.as_deref()) == *v),
        SmartEdge(v) => e.reputacao.edge.valor().map(|x| *x == Some(*v as u32)),
        SmartEdgePua(v) => e.reputacao.edge_pua.valor().map(|x| *x == Some(*v as u32)),
        SmartLoja(v) => e.reputacao.loja.valor().map(|x| *x == Some(*v as u32)),
        MitSistema(i, v) => e.mit_sistema.valor().map(|x| exploracao::campo(x, *i) == *v),
        MitPrograma(n, i, v) => e.mit_programas.valor().map(|l| l.iter().find(|x| x.0.eq_ignore_ascii_case(n)).map_or(0, |x| exploracao::campo(&x.1, *i)) == *v),
        MitExtra(n, i, v) => e.mit_extras.valor().map(|l| mitiga::do_programa(l, n)[*i] == *v),
        MitApagar(n) => e.mit_programas.valor().map(|l| !l.iter().any(|x| x.0.eq_ignore_ascii_case(n))),
        Memoria(v) => e.disp.hvci_ligado.valor().map(|x| *x == Some(*v as u32)),
        ListaDrivers(v) => e.disp.lista_drivers.valor().map(|x| *x == Some(*v as u32)),
        Avisos(i, v) => e.avisos.valor().and_then(|x| x.get(*i)).map(|x| x == v),
        _ => None,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn a(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn todas() -> Vec<Acao> {
        use Acao::*;
        let p = || r"C:\Pasta com espaço\".to_string();
        let e = || r"C:\Apps\a b.exe".to_string();
        vec![
            LerAdmin, VerificarRapida, VerificarCompleta, VerificarPasta(p()), VerificarOffline, Cancelar, Atualizar,
            TempoReal(false), TempoReal(true), Nuvem(false), Amostras(2), DevDrive(true),
            Exclusao(TipoExclusao::Pasta, p(), true), Exclusao(TipoExclusao::Extensao, ".log".into(), true),
            Exclusao(TipoExclusao::Processo, "a.exe".into(), false), PastasControladas(true), PastaProtegida(p(), true),
            AppPermitido(e(), false), Tratar(42, Trato::Quarentena), Tratar(42, Trato::Remover), Tratar(42, Trato::Permitir),
            DesfazerPermissao(42), Restaurar(42), FwLigado(4, false), FwBloquear(2, true), FwAvisar(1, false),
            FwPermitirApp(e(), true, false), FwRegra("g:@FirewallAPI.dll,-28502".into(), 2, true), FwPadroes, SmartApps(1),
            SmartEdge(true), SmartEdgePua(false), SmartLoja(true), Pua(1), MitSistema(10, 2), MitPrograma("a.exe".into(), 9, 1),
            MitApagar("a.exe".into()), Memoria(true), ListaDrivers(false), Avisos(3, true),
        ]
    }

    #[test]
    fn argumentos_ida_e_volta() {
        for x in todas() {
            assert_eq!(Acao::ler(&x.args()), Some(x.clone()), "{x:?}");
        }
    }

    #[test]
    fn recusa_o_que_nao_esta_na_lista() {
        for r in [
            &[][..], &["cmd"], &["tempo-real"], &["tempo-real", "sim"], &["tempo-real", "0", "x"], &["amostras", "4"],
            &["verificar-pasta", "relativa"], &["verificar-pasta", "C:\\a\" -x"], &["verificar-pasta", r"C:\..\x"], &["verificar-pasta", r"\\?\C:\x"],
            &["verificar-pasta", r"C:\a:fluxo"], &["exclusao", "pasta", r"C:\*", "1"], &["exclusao", "extensao", "a b", "1"],
            &["exclusao", "ip", "1.1.1.1", "1"], &["app-permitido", r"C:\a.bat", "1"], &["tratar", "-1", "remover"], &["tratar", "1", "apagar"],
            &["fw-ligado", "7", "0"], &["fw-permitir-app", r"C:\a.exe", "0", "0"], &["fw-regra", "nome", "2", "1"],
            &["mit-sistema", "9", "1"], &["mit-sistema", "10", "3"], &["mit-programa", r"..\a.exe", "1", "1"], &["avisos", "7", "1"],
        ] {
            assert_eq!(Acao::ler(&a(r)), None, "{r:?}");
        }
    }

    #[test]
    fn parametros_do_defender() {
        let um = |x: &Acao| chamadas(x).remove(0);
        assert_eq!(um(&Acao::TempoReal(false)).params, [("DisableRealtimeMonitoring", Valor::Bool(true))]);
        assert_eq!(um(&Acao::Nuvem(true)).params, [("MAPSReporting", Valor::U8(2))]);
        assert_eq!(um(&Acao::DevDrive(true)).params, [("PerformanceModeStatus", Valor::U8(0))]);
        let c = um(&Acao::VerificarPasta(r"C:\X".into()));
        assert_eq!((c.classe, c.metodo), ("MSFT_MpScan", "Start"));
        assert_eq!(c.params, [("ScanType", Valor::U8(3)), ("ScanPath", Valor::Texto(r"C:\X".into()))]);
        let c = um(&Acao::Exclusao(TipoExclusao::Extensao, "log".into(), false));
        assert_eq!((c.metodo, &c.params[0]), ("Remove", &("ExclusionExtension", Valor::Textos(vec!["log".into()]))));
        // quarentena: regra, ação e regra desfeita
        let q = chamadas(&Acao::Tratar(7, Trato::Quarentena));
        assert_eq!(q.iter().map(|c| c.metodo).collect::<Vec<_>>(), ["Add", "Remove", "Remove"]);
        assert_eq!(q[0].params, q[2].params);
        assert_eq!(q[0].params[1].1, Valor::U8s(vec![2]));
        assert_eq!(chamadas(&Acao::Tratar(7, Trato::Permitir))[0].params[1].1, Valor::U8s(vec![6]));
        // todos os parâmetros viram VARIANT
        for x in todas() {
            for c in chamadas(&x) {
                for (_, v) in &c.params {
                    wmi::variante(v).unwrap();
                }
            }
        }
    }

    #[test]
    fn gravacoes_do_registro() {
        assert_eq!(gravacao(&Acao::SmartApps(0)).unwrap().3, Gravar::Texto("Off"));
        assert_eq!(gravacao(&Acao::Memoria(true)).unwrap().3, Gravar::Dword(1));
        // o valor do Windows é "desligado", ao contrário do interruptor
        let g = gravacao(&Acao::Avisos(0, true)).unwrap();
        assert_eq!((g.0, g.2, g.3), (reg::LM, "DisableEnhancedNotifications", Gravar::Dword(0)));
        assert_eq!(gravacao(&Acao::Avisos(5, false)).unwrap().0, reg::CU);
        assert_eq!(mitigacao_nova(None, 10, 0, true), Gravar::Apagar);
        assert_eq!(mitigacao_nova(None, 0, 1, false), Gravar::Qword(vec![1, 0, 0, 0, 0, 0, 0, 0]));
        assert!(matches!(mitigacao_nova(Some((3, vec![0; 24])), 0, 1, true), Gravar::Binario(b) if b.len() == 24));
    }

    #[test]
    fn restaurar_usa_arquivo_ou_nome() {
        assert_eq!(mpcmdrun_restaurar("X:Y/Z", &a(&[r"file:_C:\a.exe", "regkey:_HKLM"])), [a(&["-Restore", "-FilePath", r"C:\a.exe"])]);
        assert_eq!(mpcmdrun_restaurar("X:Y/Z", &[]), [a(&["-Restore", "-Name", "X:Y/Z"])]);
    }

    #[test]
    fn em_teste_nada_executa() {
        for x in todas() {
            assert!(executar(&x).is_err(), "{x:?}");
        }
    }

    #[test]
    fn toda_acao_tem_um_caminho() {
        for x in todas() {
            let fw = x.args()[0].starts_with("fw-");
            let outro = matches!(x, Acao::LerAdmin | Acao::Cancelar | Acao::Restaurar(_) | Acao::MitSistema(..) | Acao::MitPrograma(..) | Acao::MitApagar(_));
            let n = [!chamadas(&x).is_empty(), gravacao(&x).is_some(), fw, outro].iter().filter(|v| **v).count();
            assert_eq!(n, 1, "{x:?}");
        }
    }
}
