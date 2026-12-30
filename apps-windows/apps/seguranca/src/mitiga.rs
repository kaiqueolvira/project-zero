//! Proteções por programa que não cabem nos campos simples do registro (EAF, IAF, ROP, processos
//! filhos), o modo de auditoria e a política em XML. Quem lê e grava é o módulo oficial
//! `ProcessMitigations`, que vem no Windows.
//!
//! O comando do PowerShell é sempre um dos textos fixos daqui: nome de programa e caminho vão por
//! variável de ambiente e nunca viram código. O programa e o módulo vêm da pasta do sistema, com o
//! ambiente limpo, para ninguém trocar o módulo por outro na hora do administrador.

use crate::acoes::{Falha, falha};
use windows::Data::Xml::Dom::{XmlDocument, XmlElement};
use windows::core::{HSTRING, Interface};

pub struct Extra {
    pub nome: &'static str,
    pub texto: &'static str,
    /// Nome no `Set-ProcessMitigation`.
    pub opcao: &'static str,
    /// Onde aparece no XML da política: elemento e atributo.
    pub elemento: &'static str,
    pub atributo: &'static str,
}

const fn x(nome: &'static str, texto: &'static str, opcao: &'static str, elemento: &'static str, atributo: &'static str) -> Extra {
    Extra { nome, texto, opcao, elemento, atributo }
}

/// As que barram. Depois delas, as que só registram.
pub const BARRAM: usize = 6;

pub const EXTRAS: [Extra; 18] = [
    x("Filtrar endereços exportados (EAF)", "Barra código estranho que procura funções nas DLLs do sistema.", "EnableExportAddressFilter", "Payload", "EnableExportAddressFilter"),
    x("Filtrar endereços importados (IAF)", "Barra código estranho que lê a tabela de funções importadas.", "EnableImportAddressFilter", "Payload", "EnableImportAddressFilter"),
    x("Validar integridade da pilha (StackPivot)", "Confere se a pilha não foi trocada antes de funções sensíveis.", "EnableRopStackPivot", "Payload", "EnableRopStackPivot"),
    x("Validar chamadas de API (CallerCheck)", "Confere se funções sensíveis foram chamadas do jeito normal.", "EnableRopCallerCheck", "Payload", "EnableRopCallerCheck"),
    x("Simular execução (SimExec)", "Confere se funções sensíveis voltam para quem as chamou.", "EnableRopSimExec", "Payload", "EnableRopSimExec"),
    x("Não permitir processos filhos", "Impede o programa de abrir outros programas.", "DisallowChildProcessCreation", "ChildProcess", "DisallowChildProcessCreation"),
    x("Código arbitrário (ACG)", "", "AuditDynamicCode", "DynamicCode", "Audit"),
    x("Chamadas do sistema Win32k", "", "AuditSystemCall", "SystemCalls", "Audit"),
    x("Imagens sem assinatura da Microsoft", "", "AuditMicrosoftSigned", "SignedBinaries", "Audit"),
    x("Fontes não confiáveis", "", "AuditFont", "Fonts", "Audit"),
    x("Imagens remotas", "", "AuditRemoteImageLoads", "ImageLoad", "AuditRemoteImageLoads"),
    x("Imagens de baixa integridade", "", "AuditLowLabelImageLoads", "ImageLoad", "AuditLowLabelImageLoads"),
    x("Endereços exportados (EAF)", "", "AuditEnableExportAddressFilter", "Payload", "AuditEnableExportAddressFilter"),
    x("Endereços importados (IAF)", "", "AuditEnableImportAddressFilter", "Payload", "AuditEnableImportAddressFilter"),
    x("Integridade da pilha (StackPivot)", "", "AuditEnableRopStackPivot", "Payload", "AuditEnableRopStackPivot"),
    x("Chamadas de API (CallerCheck)", "", "AuditEnableRopCallerCheck", "Payload", "AuditEnableRopCallerCheck"),
    x("Execução simulada (SimExec)", "", "AuditEnableRopSimExec", "Payload", "AuditEnableRopSimExec"),
    x("Processos filhos", "", "AuditChildProcess", "ChildProcess", "Audit"),
];

/// Programa e, na ordem de `EXTRAS`, o que está ligado.
pub type Programas = Vec<(String, Vec<bool>)>;

const LIGAR: &str = "Set-ProcessMitigation -Name $env:MIT_PROGRAMA -Enable $env:MIT_OPCAO";
const DESLIGAR: &str = "Set-ProcessMitigation -Name $env:MIT_PROGRAMA -Disable $env:MIT_OPCAO";
const IMPORTAR: &str = "Set-ProcessMitigation -PolicyFilePath $env:MIT_ARQUIVO";
const EXPORTAR: &str = "Get-ProcessMitigation -RegistryConfigFilePath $env:MIT_ARQUIVO";

fn comando(texto: &str, vars: &[(&str, &str)]) -> Result<std::process::Command, Falha> {
    use std::os::windows::process::CommandExt;
    let mut b = [0u16; 260];
    let n = unsafe { windows::Win32::System::SystemInformation::GetSystemDirectoryW(Some(&mut b)) } as usize;
    let sistema = std::path::PathBuf::from(String::from_utf16_lossy(b.get(..n).filter(|b| !b.is_empty()).ok_or_else(|| falha("não achei a pasta do sistema"))?));
    let raiz = sistema.parent().ok_or_else(|| falha("não achei a pasta do Windows"))?;
    let casa = sistema.join(r"WindowsPowerShell\v1.0");
    let texto = format!(
        "$ErrorActionPreference='Stop'; [Console]::OutputEncoding=[Text.Encoding]::UTF8; try {{ Import-Module (Join-Path $PSHOME 'Modules\\ProcessMitigations\\ProcessMitigations.psd1'); {texto} | Out-Null }} catch {{ [Console]::Out.Write($_.Exception.Message); exit 1 }}"
    );
    let mut c = std::process::Command::new(casa.join("powershell.exe"));
    c.args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", &texto]).current_dir(&sistema).creation_flags(0x0800_0000);
    c.env_clear().env("SystemRoot", raiz).env("windir", raiz).env("PSModulePath", casa.join("Modules")).env("TEMP", std::env::temp_dir()).env("TMP", std::env::temp_dir());
    c.envs(vars.iter().copied());
    Ok(c)
}

fn rodar(texto: &str, vars: &[(&str, &str)]) -> Result<(), Falha> {
    if crate::travado() {
        return Err(falha("em teste, o PowerShell do Windows não é chamado"));
    }
    terminar(comando(texto, vars)?)
}

fn terminar(mut c: std::process::Command) -> Result<(), Falha> {
    let r = c.stdin(std::process::Stdio::null()).output().map_err(|e| falha(e.to_string()))?;
    if r.status.success() {
        return Ok(());
    }
    let t = String::from_utf8_lossy(&r.stdout).split_whitespace().collect::<Vec<_>>().join(" ");
    Err(falha(if t.is_empty() { "o Windows recusou a mudança".into() } else { t }))
}

/// Só `acoes::executar` chama estas duas.
pub fn mudar(programa: &str, i: usize, liga: bool) -> Result<(), Falha> {
    let e = EXTRAS.get(i).ok_or_else(|| falha("proteção desconhecida"))?;
    rodar(if liga { LIGAR } else { DESLIGAR }, &[("MIT_PROGRAMA", programa), ("MIT_OPCAO", e.opcao)])
}

pub fn importar(arquivo: &str) -> Result<(), Falha> {
    conferir(arquivo)?;
    rodar(IMPORTAR, &[("MIT_ARQUIVO", arquivo)])
}

/// O arquivo é mesmo uma política? Devolve quantos programas ela traz.
pub fn conferir(arquivo: &str) -> Result<usize, Falha> {
    let m = std::fs::metadata(arquivo).map_err(|e| falha(format!("não consegui ler o arquivo: {e}")))?;
    if m.len() > 8 * 1024 * 1024 {
        return Err(falha("o arquivo é grande demais para ser uma política"));
    }
    let b = std::fs::read(arquivo).map_err(|e| falha(format!("não consegui ler o arquivo: {e}")))?;
    let d = documento(&b)?;
    Ok(d.GetElementsByTagName(&HSTRING::from("AppConfig"))?.Length()? as usize)
}

/// Grava a política de agora no arquivo. Só lê o Windows.
pub fn exportar(arquivo: &str) -> Result<(), Falha> {
    // O Windows grava ao lado e só então o arquivo escolhido é trocado.
    let novo = format!("{arquivo}.novo");
    let r = rodar(EXPORTAR, &[("MIT_ARQUIVO", &novo)]).and_then(|_| conferir(&novo)).and_then(|_| std::fs::rename(&novo, arquivo).map_err(|e| falha(e.to_string())));
    if r.is_err() {
        let _ = std::fs::remove_file(&novo);
    }
    r
}

/// Lê as proteções extras de todos os programas (um segundo ou dois: fora da interface).
pub fn ler() -> Result<Programas, Falha> {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!("seguranca-politica-{}-{}.xml", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let r = rodar(EXPORTAR, &[("MIT_ARQUIVO", &p.to_string_lossy())]).and_then(|_| std::fs::read(&p).map_err(|e| falha(e.to_string()))).and_then(|b| programas(&b));
    let _ = std::fs::remove_file(&p);
    r
}

fn documento(b: &[u8]) -> Result<XmlDocument, Falha> {
    let t = match b {
        [0xFF, 0xFE, r @ ..] => String::from_utf16_lossy(&r.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()),
        _ => String::from_utf8_lossy(b).trim_start_matches('\u{feff}').to_string(),
    };
    let d = XmlDocument::new()?;
    // O leitor do Windows recusa DTD, então o arquivo não puxa nada de fora.
    d.LoadXml(&HSTRING::from(t)).map_err(|_| falha("o arquivo não é um XML válido"))?;
    if d.DocumentElement().and_then(|e| e.NodeName()).map(|n| n != "MitigationPolicy").unwrap_or(true) {
        return Err(falha("o arquivo não é uma política de proteção contra exploração"));
    }
    Ok(d)
}

pub fn programas(b: &[u8]) -> Result<Programas, Falha> {
    let apps = documento(b)?.GetElementsByTagName(&HSTRING::from("AppConfig"))?;
    let mut v = Vec::new();
    for i in 0..apps.Length()? {
        let a: XmlElement = apps.Item(i)?.cast()?;
        let nome = a.GetAttribute(&HSTRING::from("Executable"))?.to_string();
        let mut ligadas = Vec::with_capacity(EXTRAS.len());
        for e in &EXTRAS {
            let l = a.GetElementsByTagName(&HSTRING::from(e.elemento))?;
            let t = if l.Length()? > 0 { l.Item(0)?.cast::<XmlElement>()?.GetAttribute(&HSTRING::from(e.atributo))?.to_string() } else { String::new() };
            ligadas.push(t.eq_ignore_ascii_case("true"));
        }
        v.push((nome, ligadas));
    }
    Ok(v)
}

/// As proteções extras de um programa pelo nome (a política pode trazer o caminho inteiro de outro).
pub fn do_programa(l: &Programas, exe: &str) -> Vec<bool> {
    l.iter().find(|x| x.0.eq_ignore_ascii_case(exe)).map_or_else(|| vec![false; EXTRAS.len()], |x| x.1.clone())
}

#[cfg(test)]
mod testes {
    use super::*;

    /// No formato que o conversor do próprio Windows gera (programa inventado).
    const POLITICA: &str = "\u{feff}<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<MitigationPolicy>
  <AppConfig Executable=\"inventado.exe\">
    <DEP Enable=\"true\" EmulateAtlThunks=\"false\" />
    <DynamicCode BlockDynamicCode=\"false\" AllowThreadsToOptOut=\"false\" Audit=\"true\" />
    <Payload EnableExportAddressFilter=\"true\" AuditEnableExportAddressFilter=\"false\" EnableRopStackPivot=\"true\" AuditEnableRopSimExec=\"true\" />
    <ChildProcess DisallowChildProcessCreation=\"true\" Audit=\"false\" />
  </AppConfig>
  <AppConfig Executable=\"outro.exe\"><SEHOP Enable=\"true\" /></AppConfig>
</MitigationPolicy>";

    #[test]
    fn le_a_politica() {
        let v = programas(POLITICA.as_bytes()).unwrap();
        assert_eq!(v.len(), 2);
        let ligadas: Vec<&str> = do_programa(&v, "INVENTADO.exe").iter().zip(&EXTRAS).filter(|x| *x.0).map(|x| x.1.opcao).collect();
        assert_eq!(ligadas, ["EnableExportAddressFilter", "EnableRopStackPivot", "DisallowChildProcessCreation", "AuditDynamicCode", "AuditEnableRopSimExec"]);
        assert!(do_programa(&v, "outro.exe").iter().chain(&do_programa(&v, "nenhum.exe")).all(|x| !x));
    }

    #[test]
    fn recusa_o_que_nao_e_politica() {
        for t in ["", "oi", "<a/>", "<MitigationPolicy>", "<!DOCTYPE x [<!ENTITY a SYSTEM \"file:///c:/x\">]><MitigationPolicy>&a;</MitigationPolicy>"] {
            assert!(programas(t.as_bytes()).is_err(), "{t}");
        }
        let utf16: Vec<u8> = [0xFF, 0xFE].into_iter().chain("<MitigationPolicy/>".encode_utf16().flat_map(u16::to_le_bytes)).collect();
        assert!(programas(&utf16).unwrap().is_empty());
    }

    #[test]
    fn lista_sem_repetir() {
        let mut v: Vec<&str> = EXTRAS.iter().map(|e| e.opcao).collect();
        v.sort_unstable();
        v.dedup();
        assert_eq!(v.len(), EXTRAS.len());
        assert!(EXTRAS.iter().enumerate().all(|(i, e)| e.opcao.starts_with("Audit") == (i >= BARRAM)));
    }

    #[test]
    fn em_teste_nao_chama_o_windows() {
        assert!(mudar("a.exe", 0, true).is_err() && ler().is_err() && exportar(r"C:\nao\existe.xml").is_err());
    }

    /// Prova que o módulo abre com o ambiente limpo e que as opções existem, sem ler nem mudar a
    /// política: usa só o conversor de arquivos e a lista de valores aceitos pelo comando.
    #[test]
    #[ignore = "abre o PowerShell do Windows, sem tocar no registro"]
    fn modulo_do_windows() {
        let d = std::env::temp_dir().join(format!("seguranca-mitiga-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (e, s) = (d.join("ação e espaço.xml"), d.join("saída.xml"));
        std::fs::write(&e, r#"<EMET Version="5.52.0.0"><EMET_Apps><AppConfig Path="C:\Exemplo" Executable="inventado.exe"><Mitigation Name="StackPivot" Enabled="true" /></AppConfig></EMET_Apps></EMET>"#).unwrap();
        let (es, ss) = (e.to_string_lossy().into_owned(), s.to_string_lossy().into_owned());
        terminar(comando("ConvertTo-ProcessMitigationPolicy -EMETFilePath $env:MIT_E -OutputFilePath $env:MIT_S", &[("MIT_E", &es), ("MIT_S", &ss)]).unwrap()).unwrap();
        let v = programas(&std::fs::read(&s).unwrap()).unwrap();
        assert!(v[0].1[2], "StackPivot");
        assert_eq!(conferir(&ss).unwrap(), 1);
        // Toda opção nossa está na lista de valores que o comando aceita.
        let todas = EXTRAS.iter().map(|e| e.opcao).collect::<Vec<_>>().join(",");
        let t = "& { $a=(Get-Command Set-ProcessMitigation).Parameters['Enable'].Attributes | ? { $_.ValidValues }; if ($a) { $f=$env:MIT_T.Split(',') | ? { $a.ValidValues -notcontains $_ }; if ($f) { throw \"faltam: $f\" } } else { throw 'sem lista' } }";
        let r = terminar(comando(t, &[("MIT_T", &todas)]).unwrap());
        std::fs::remove_dir_all(&d).unwrap();
        println!("lista de valores: {r:?}");
        assert!(r.is_ok() || r.unwrap_err().texto == "sem lista");
        // Erro volta como texto legível.
        assert!(!terminar(comando("throw 'não deu'", &[]).unwrap()).unwrap_err().texto.is_empty());
    }
}
