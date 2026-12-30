//! Elevação pontual: o app reabre a si mesmo com `runas` só para UMA ação da lista fechada.
//! A resposta volta por um pipe local; a cópia elevada não tem janela e sai em seguida.

use crate::acoes::{self, Acao, Reservado};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, HANDLE, WIN32_ERROR};
use windows::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_INBOUND};
use windows::Win32::System::Pipes::*;
use windows::Win32::System::Threading::{GetProcessId, INFINITE, WaitForSingleObject};
use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::core::{HSTRING, PCWSTR, w};

pub const ARG: &str = "--elevado";
const PIPE: &str = r"\\.\pipe\AppsLimpos-firewall-";
const MAX_RESPOSTA: u64 = 8 * 1024 * 1024;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Resposta {
    pub erro: Option<String>,
    pub reservado: Reservado,
}

/// Põe um argumento entre aspas do jeito que o Windows separa (CommandLineToArgvW).
pub fn aspas(a: &str) -> String {
    let mut r = String::from("\"");
    let mut barras = 0;
    for c in a.chars() {
        match c {
            '\\' => barras += 1,
            '"' => {
                r.extend(std::iter::repeat_n('\\', barras * 2 + 1));
                r.push('"');
                barras = 0;
                continue;
            }
            _ => {
                r.extend(std::iter::repeat_n('\\', barras));
                barras = 0;
                r.push(c);
                continue;
            }
        }
    }
    r.extend(std::iter::repeat_n('\\', barras * 2));
    r.push('"');
    r
}

fn codigo_valido(c: &str) -> bool {
    c.len() == 32 && c.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Lado elevado: `--elevado <código> <ação em JSON>`. Devolve o código de saída.
pub fn filho(args: &[String]) -> i32 {
    let [codigo, json] = args else { return 2 };
    if crate::travado() || !codigo_valido(codigo) {
        return 2;
    }
    // Valida tudo de novo: quem chamou não é confiável só por ter chamado.
    let Ok(acao) = serde_json::from_str::<Acao>(json).map_err(|e| e.to_string()).and_then(Acao::validar) else { return 2 };
    let _com = crate::wmi::Com::novo();
    let r = match acoes::executar(&acao) {
        Ok(reservado) => Resposta { erro: None, reservado },
        Err(e) => Resposta { erro: Some(e), ..Default::default() },
    };
    // Só o pipe do app, e sem deixar o outro lado agir em nome do administrador.
    use std::os::windows::fs::OpenOptionsExt;
    let pipe = std::fs::OpenOptions::new().write(true).security_qos_flags(0x0001_0000 /* SECURITY_IDENTIFICATION */).open(format!("{PIPE}{codigo}"));
    let enviado = pipe.and_then(|mut p| p.write_all(&serde_json::to_vec(&r).unwrap_or_default()));
    if enviado.is_err() { 3 } else { r.erro.is_some() as i32 }
}

fn codigo_novo() -> Result<String, String> {
    let g = windows::core::GUID::new().map_err(|e| e.message())?;
    Ok(format!("{:032x}", g.to_u128()))
}

/// Lado normal: pede o UAC, espera a cópia terminar e devolve a resposta. Bloqueia a thread.
/// `Err` traz o motivo; o que o firewall recusou vem em `Resposta::erro`.
pub fn pedir(acao: &Acao) -> Result<Resposta, String> {
    let erro = |t: &str| t.to_string();
    if crate::travado() {
        return Err(erro("em teste, o administrador não é pedido"));
    }
    let json = serde_json::to_string(acao).map_err(|e| e.to_string())?;
    // Limite da linha de comando do Windows, com folga para as aspas.
    if json.len() > 14_000 {
        return Err(erro("são regras demais de uma vez; escolha menos"));
    }
    let codigo = codigo_novo()?;
    let nome = format!("{PIPE}{codigo}");
    let pipe = unsafe {
        CreateNamedPipeW(
            &HSTRING::from(nome.as_str()),
            PIPE_ACCESS_INBOUND | FILE_FLAG_FIRST_PIPE_INSTANCE,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            1,
            0,
            64 * 1024,
            0,
            None,
        )
    };
    if pipe.is_invalid() {
        return Err(windows::core::Error::from_win32().message());
    }
    let exe = std::env::current_exe().map_err(|e| erro(&e.to_string()))?;
    let linha: Vec<String> = [ARG.to_string(), codigo, json].iter().map(|a| aspas(a)).collect();
    let (exe, linha) = (HSTRING::from(exe.as_os_str()), HSTRING::from(linha.join(" ")));
    let mut s = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(exe.as_ptr()),
        lpParameters: PCWSTR(linha.as_ptr()),
        nShow: 0,
        ..Default::default()
    };
    if let Err(e) = unsafe { ShellExecuteExW(&mut s) } {
        unsafe {
            let _ = CloseHandle(pipe);
        }
        return Err(if WIN32_ERROR::from_error(&e) == Some(ERROR_CANCELLED) { "Você não autorizou como administrador".into() } else { e.message() });
    }
    let processo = s.hProcess;
    let pid = unsafe { GetProcessId(processo) };
    let cru = pipe.0 as usize;
    // Lê em outra thread: se a cópia morrer sem conectar, esta desbloqueia a leitura.
    let leitor = std::thread::spawn(move || {
        use std::os::windows::io::FromRawHandle;
        let h = HANDLE(cru as *mut _);
        let mut b = Vec::new();
        unsafe {
            // "Já conectado" devolve erro, mas dá para ler do mesmo jeito.
            let _ = ConnectNamedPipe(h, None);
            let mut quem = 0;
            let certo = GetNamedPipeClientProcessId(h, &mut quem).is_ok() && quem == pid;
            let f = std::fs::File::from_raw_handle(h.0 as _);
            if certo {
                let _ = f.take(MAX_RESPOSTA).read_to_end(&mut b);
            }
        }
        b
    });
    unsafe {
        WaitForSingleObject(processo, INFINITE);
        let _ = CloseHandle(processo);
    }
    // Se ninguém conectou, conecta e fecha só para soltar o leitor (falha se já foi usado).
    drop(std::fs::OpenOptions::new().write(true).open(&nome));
    let b = leitor.join().unwrap_or_default();
    serde_json::from_slice(&b).map_err(|_| erro("a parte com administrador saiu sem responder"))
}

#[cfg(test)]
mod testes {
    use super::*;
    use windows::Win32::UI::Shell::CommandLineToArgvW;

    #[test]
    fn aspas_como_o_windows_separa() {
        let v = [r"C:\Pasta com espaço\", r#"a"b\"#, "", r"\\srv\x", r#"\\"#, "g:@FirewallAPI.dll,-28502", "%PATH% & calc"];
        let linha = format!("x.exe {}", v.iter().map(|a| aspas(a)).collect::<Vec<_>>().join(" "));
        let mut n = 0;
        let r: Vec<String> = unsafe {
            let p = CommandLineToArgvW(&HSTRING::from(linha), &mut n);
            (0..n as usize).map(|i| (*p.add(i)).to_string().unwrap()).collect()
        };
        assert_eq!(&r[1..], &v);
    }

    #[test]
    fn codigo_do_pipe() {
        assert!(codigo_valido(&codigo_novo().unwrap()));
        assert!(!codigo_valido(r"..\outro") && !codigo_valido(""));
        assert_eq!(filho(&["x".into(), "\"Restaurar\"".into()]), 2);
    }

    #[test]
    fn em_teste_nao_pede_uac() {
        assert!(pedir(&Acao::LerReservado).is_err());
    }
}
