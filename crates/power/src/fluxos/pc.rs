//! Ações que mexem no computador. Só são chamadas com o fluxo autorizado pela pessoa e com a janela real aberta (nunca em teste ou MCP).
use super::Cam;
use crate::txt;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use std::{io::Write, process::{Command, Stdio}};

/// Script fixo: os dados chegam por JSON na entrada padrão, nunca misturados ao código.
const PS: &str = r#"$ErrorActionPreference='Stop';[Console]::InputEncoding=[Text.Encoding]::UTF8;[Console]::OutputEncoding=[Text.Encoding]::UTF8;$p=[Console]::In.ReadToEnd()|ConvertFrom-Json;Add-Type -AssemblyName System.Windows.Forms,System.Drawing
Add-Type 'using System;using System.Runtime.InteropServices;public class U{[DllImport("user32.dll")]public static extern bool SetForegroundWindow(IntPtr h);[DllImport("user32.dll")]public static extern bool ShowWindow(IntPtr h,int n);[DllImport("user32.dll")]public static extern bool SetCursorPos(int x,int y);[DllImport("user32.dll")]public static extern void mouse_event(uint f,int x,int y,uint d,IntPtr e);[DllImport("user32.dll")]public static extern bool SetProcessDPIAware();}'
[void][U]::SetProcessDPIAware()
switch($p.acao){
'janela'{$z=(Get-Date).AddSeconds([double]$p.prazo);do{$w=Get-Process|Where-Object{$_.MainWindowHandle -ne 0 -and $_.MainWindowTitle.ToLower().Contains($p.titulo.ToLower())}|Select-Object -First 1;if($w){break};Start-Sleep -Milliseconds 300}while((Get-Date) -lt $z);if(!$w){throw 'janela nao encontrada'};[void][U]::ShowWindow($w.MainWindowHandle,9);[void][U]::SetForegroundWindow($w.MainWindowHandle);$w.MainWindowTitle}
'digitar'{foreach($c in $p.texto.ToCharArray()){$s=[string]$c;if('+^%~(){}[]'.Contains($s)){$s='{'+$s+'}'}elseif($s -eq "`n"){$s='{ENTER}'}elseif($s -eq "`r"){continue};[Windows.Forms.SendKeys]::SendWait($s)}}
'teclas'{[Windows.Forms.SendKeys]::SendWait($p.teclas)}
'mouse'{[void][U]::SetCursorPos([int]$p.x,[int]$p.y);Start-Sleep -Milliseconds 60;$n=@{esquerdo=1;direito=1;duplo=2;nenhum=0}[$p.botao];$d=if($p.botao -eq 'direito'){8,16}else{2,4};for($i=0;$i -lt $n;$i++){[U]::mouse_event($d[0],0,0,0,[IntPtr]::Zero);[U]::mouse_event($d[1],0,0,0,[IntPtr]::Zero)}}
'copiar_area'{Set-Clipboard -Value $p.texto}
'ler_area'{Get-Clipboard -Raw}
'captura'{$b=[Windows.Forms.SystemInformation]::VirtualScreen;$i=New-Object Drawing.Bitmap $b.Width,$b.Height;$g=[Drawing.Graphics]::FromImage($i);$g.CopyFromScreen($b.Location,[Drawing.Point]::Empty,$b.Size);$i.Save($p.destino,[Drawing.Imaging.ImageFormat]::Png)}
}"#;
fn oculto(c: &mut Command) -> &mut Command { #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); } c }
fn roda(c: &mut Command, entrada: Option<&str>) -> Result<Value> {
    let mut f = oculto(c).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| anyhow!("não consegui abrir: {e}"))?; if let Some(mut i) = f.stdin.take() { if let Some(e) = entrada { let _ = i.write_all(e.as_bytes()); } } let o = f.wait_with_output()?; let t = |b: &[u8]| String::from_utf8_lossy(b).trim_end().chars().take(200_000).collect::<String>(); Ok(json!({"codigo": o.status.code(), "saida": t(&o.stdout), "erro": t(&o.stderr)}))
}
pub fn faz(tipo: &str, p: &Value, cam: &Cam) -> Result<Value> {
    match tipo {
        "programa" => { let e = txt(p, "programa"); let q = std::path::Path::new(e); if !q.is_absolute() || !q.is_file() { bail!("informe o caminho completo de um programa que existe") } if !q.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe")) { bail!("só programas .exe") } let mut c = Command::new(q); c.args(txt(p, "argumentos").lines().filter(|l| !l.is_empty())); if super::expr::bool_(&p["esperar"])? { roda(&mut c, None) } else { let f = c.spawn().map_err(|e| anyhow!("não consegui abrir: {e}"))?; Ok(json!({"pid": f.id()})) } }
        "script" => { let mut c = Command::new("powershell.exe"); c.args(["-NoProfile", "-NonInteractive", "-Command", &format!("[Console]::OutputEncoding=[Text.Encoding]::UTF8;$entrada=$env:SO_ENTRADA;{}", txt(p, "script"))]).env("SO_ENTRADA", super::expr::texto(&p["entrada"])).current_dir(&cam.base); let r = roda(&mut c, None)?; if r["codigo"] != 0 { bail!("o script terminou com erro: {}", txt(&r, "erro")) } Ok(r) }
        "abrir_arquivo" => { let q = cam.existe(txt(p, "caminho"))?; oculto(Command::new("explorer.exe").arg(&q)).spawn()?; Ok(Value::Null) }
        _ => { let mut e = p.clone(); e["acao"] = json!(tipo); let mut dst = None; if tipo == "captura" { let q = cam.resolve(txt(p, "caminho"))?; if let Some(d) = q.parent() { std::fs::create_dir_all(d)? } e["destino"] = json!(q.to_string_lossy()); dst = Some(q) } let r = roda(Command::new("powershell.exe").args(["-NoProfile", "-NonInteractive", "-STA", "-Command", PS]), Some(&e.to_string()))?; if r["codigo"] != 0 { bail!("{}", txt(&r, "erro").lines().next().unwrap_or("falhou")) } Ok(match (tipo, dst) { (_, Some(q)) => cam.info(&q)?, ("janela", _) => json!({"titulo": r["saida"]}), ("ler_area", _) => json!({"texto": r["saida"]}), _ => Value::Null }) }
    }
}
