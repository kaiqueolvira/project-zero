//! O que sai do app: arquivos lidos por macro, programas, DLL, COM, DDE, objeto aberto no programa dele e modo do teclado (IME).
//! Tudo aqui só roda com a janela aberta e depois do sim da pessoa (ui/comum/fora.js). Pelo MCP e sem tela é recusado.
use crate::comum as k;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{Cmd, Ctx};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{mpsc, Mutex};
use std::time::Duration;

fn t<'a>(v: &'a Value, c: &str) -> &'a str { v[c].as_str().unwrap_or("") }
/// Só nos testes automáticos sem tela: libera o que não abre janela nem programa.
fn teste(c: &Ctx) -> bool { c.headless && std::env::var_os("SO_FORA_TESTE").is_some() && (cfg!(test) || std::env::args().nth(1).is_some_and(|x| x == "serve")) }
/// Anota o que teria sido aberto; é o que os testes conferem.
fn anota(c: &Ctx, v: &Value) -> Result<()> { let mut f = std::fs::OpenOptions::new().create(true).append(true).open(c.dir.join(".fora.log"))?; writeln!(f, "{v}")?; Ok(()) }

pub fn comando() -> Cmd {
    so_core::cmd("fora", "Uso interno das macros: arquivos, programas, DLL, COM e DDE. Roda código de fora do app, então só funciona com a janela aberta e o sim da pessoa na tela; pelo MCP é sempre recusado",
        json!({"acao":{"type":"string","enum":["disco","executar","dll","com","dde","ole_abre","ole_volta","ime","suplementos_com"]},"op":{"type":"string"},"args":{"type":"object"}}), &["acao"], true, |c, a| {
            let (ac, x) = (t(a, "acao"), &a["args"]); if ac == "suplementos_com" { return suplementos() }
            if c.headless && !teste(c) { bail!("isto roda código de fora do app: só com a janela aberta e o sim da pessoa na tela") }
            match ac { "disco" => disco(c, t(a, "op"), x), "executar" => executar(c, x), "dll" => fala(&DLL, DLL_PS, x), "com" => fala(&COM, COM_PS, x), "dde" => dde(x.clone()), "ole_abre" => ole_abre(c, x), "ole_volta" => ole_volta(c, x), "ime" => ime(c, x), _ => bail!("ação desconhecida: {ac}") }
        })
}

// ---------- arquivos ----------
fn pasta(c: &Ctx) -> PathBuf { if c.headless { return c.dir.clone() } std::env::var_os("USERPROFILE").map(PathBuf::from).map(|p| { let d = p.join("Documents"); if d.is_dir() { d } else { p } }).unwrap_or_else(|| c.dir.clone()) }
fn caminho(c: &Ctx, s: &str) -> Result<PathBuf> {
    let s = s.trim(); if s.is_empty() || s.contains('\0') { bail!("52: ") } if s.starts_with(r"\\.\") || s.starts_with(r"\\?\") { bail!("52: {s}") }
    let p = Path::new(s); let base = p.file_stem().map(|x| x.to_string_lossy().trim_end_matches(':').to_uppercase()).unwrap_or_default(); let disp = matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL") || (base.len() == 4 && (base.starts_with("COM") || base.starts_with("LPT")) && base.as_bytes()[3].is_ascii_digit()); if disp { bail!("52: {s} é um dispositivo") }
    Ok(if p.is_absolute() { p.into() } else { pasta(c).join(p) })
}
fn er(e: std::io::Error, p: &Path) -> anyhow::Error { use std::io::ErrorKind as E; let n = match e.kind() { E::NotFound => if p.parent().is_some_and(|q| !q.exists()) { 76 } else { 53 }, E::PermissionDenied => 70, E::AlreadyExists => 58, _ => 75 }; anyhow!("{n}: {}", p.display()) }
/// Nome contra um padrão com * e ?, sem diferenciar maiúsculas.
fn casa(p: &[char], n: &[char]) -> bool { match (p.first(), n.first()) { (None, None) => true, (Some('*'), _) => casa(&p[1..], n) || (!n.is_empty() && casa(p, &n[1..])), (Some('?'), Some(_)) => casa(&p[1..], &n[1..]), (Some(a), Some(b)) if a == b => casa(&p[1..], &n[1..]), _ => false } }
fn varre(p: &Path, dirs: bool, so: bool) -> Vec<PathBuf> {
    let (dir, pad) = if p.is_dir() && p.to_string_lossy().ends_with(['\\', '/']) { (p.to_path_buf(), "*".to_string()) } else { (p.parent().map(Path::to_path_buf).unwrap_or_default(), p.file_name().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default()) }; let pad: Vec<char> = if pad == "*.*" { vec!['*'] } else { pad.chars().collect() };
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| { let d = e.path().is_dir(); (if so { d } else { dirs || !d }) && casa(&pad, &e.file_name().to_string_lossy().to_lowercase().chars().collect::<Vec<_>>()) }).map(|e| e.path()).collect(); v.sort(); v
}
fn curinga(p: &Path) -> bool { p.file_name().is_some_and(|n| n.to_string_lossy().contains(['*', '?'])) }
fn para(d: PathBuf, o: &Path) -> PathBuf { if d.is_dir() { d.join(o.file_name().unwrap_or_default()) } else { d } }
fn copia_dir(a: &Path, b: &Path) -> std::io::Result<()> { std::fs::create_dir_all(b)?; for e in std::fs::read_dir(a)? { let e = e?; let q = b.join(e.file_name()); if e.file_type()?.is_dir() { copia_dir(&e.path(), &q)? } else { std::fs::copy(e.path(), q)?; } } Ok(()) }
#[link(name = "kernel32")] extern "system" { fn GetFileAttributesW(p: *const u16) -> u32; fn SetFileAttributesW(p: *const u16, a: u32) -> i32; }
fn lg(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
fn disco(c: &Ctx, op: &str, a: &Value) -> Result<Value> {
    if op == "pasta" { return Ok(json!(pasta(c).to_string_lossy())) }
    if op == "ambiente" { let n = &a["nome"]; if let Some(i) = n.as_u64() { return Ok(json!(std::env::vars_os().nth((i as usize).saturating_sub(1)).map(|(k, v)| format!("{}={}", k.to_string_lossy(), v.to_string_lossy())).unwrap_or_default())) } return Ok(json!(std::env::var_os(t(a, "nome")).map(|x| x.to_string_lossy().into_owned()).unwrap_or_default())) }
    let p = caminho(c, t(a, "caminho"))?; let dst = || caminho(c, t(a, "destino")); let ok = Ok(json!({})); let e = |x| er(x, &p);
    let limite = |p: &Path| -> Result<()> { if std::fs::metadata(p).is_ok_and(|m| m.len() > 200 << 20) { bail!("7: arquivo maior que 200 MB") } Ok(()) };
    match op {
        "le" => { limite(&p)?; match std::fs::read(&p) { Ok(d) => Ok(json!({"dados":k::para_b64(&d)})), Err(x) if x.kind() == std::io::ErrorKind::NotFound && a["falta"] == true => Ok(json!({"dados":""})), Err(x) => Err(e(x)) } }
        "leTexto" => { limite(&p)?; let d = match std::fs::read(&p) { Ok(d) => d, Err(x) if x.kind() == std::io::ErrorKind::NotFound && a["falta"] == true => vec![], Err(x) => return Err(e(x)) }; let s = if d.starts_with(&[0xFF, 0xFE]) { encoding_rs::UTF_16LE.decode(&d).0 } else if d.starts_with(&[0xEF, 0xBB, 0xBF]) { encoding_rs::UTF_8.decode(&d).0 } else { encoding_rs::WINDOWS_1252.decode(&d).0 }; Ok(json!({"texto":s})) }
        "grava" => { std::fs::write(&p, k::de_b64(t(a, "dados"))?).map_err(e)?; ok }
        "acrescenta" => { let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&p).map_err(e)?; f.write_all(&k::de_b64(t(a, "dados"))?).map_err(e)?; ok }
        "gravaTexto" => { let s = t(a, "texto"); let d = if a["cod"].as_i64().unwrap_or(0) != 0 || a["cod"] == true || a["cod"].as_str().is_some_and(|c| c.starts_with("utf-16") || c == "unicode") { [0xFF, 0xFE].into_iter().chain(s.encode_utf16().flat_map(u16::to_le_bytes)).collect() } else { encoding_rs::WINDOWS_1252.encode(s).0.into_owned() }; std::fs::write(&p, d).map_err(e)?; ok }
        "existe" => Ok(json!(if curinga(&p) { !varre(&p, false, false).is_empty() } else if a["pasta"] == true { p.is_dir() } else { p.is_file() })),
        "lista" => { let r = a["atributo"].as_i64().unwrap_or(0) & 16 != 0; Ok(json!(varre(&p, r, a["so"] == true).iter().filter_map(|q| q.file_name()).map(|n| n.to_string_lossy().into_owned()).collect::<Vec<_>>())) }
        "tamanho" => Ok(json!(std::fs::metadata(&p).map_err(e)?.len())),
        "data" => { let m = std::fs::metadata(&p).map_err(e)?.modified().map_err(e)?; Ok(json!(chrono::DateTime::<chrono::Local>::from(m).format("%Y-%m-%d %H:%M:%S").to_string())) }
        "atributos" => { let r = unsafe { GetFileAttributesW(lg(&p.to_string_lossy()).as_ptr()) }; if r == u32::MAX { return Err(e(std::io::Error::last_os_error())) } Ok(json!(r & 0x37)) }
        "atributo" => { let v = a["atributo"].as_u64().or(a["valor"].as_u64()).unwrap_or(0) as u32 & 0x27; if unsafe { SetFileAttributesW(lg(&p.to_string_lossy()).as_ptr(), if v == 0 { 0x80 } else { v }) } == 0 { return Err(e(std::io::Error::last_os_error())) } ok }
        "apaga" => { let v = if curinga(&p) { varre(&p, false, false) } else { vec![p.clone()] }; if v.is_empty() { bail!("53: {}", p.display()) } for q in v { std::fs::remove_file(&q).map_err(|x| er(x, &q))? } ok }
        "cria" => { std::fs::create_dir(&p).map_err(|x| if x.kind() == std::io::ErrorKind::AlreadyExists { anyhow!("75: {}", p.display()) } else { e(x) })?; ok }
        "tira" => { if !p.is_dir() { bail!("76: {}", p.display()) } if p.parent().is_none() { bail!("70: ") } if a["tudo"] == true { std::fs::remove_dir_all(&p) } else { std::fs::remove_dir(&p) }.map_err(e)?; ok }
        "copia" => { let d = dst()?; let v = if curinga(&p) { varre(&p, false, false) } else { vec![p.clone()] }; if v.is_empty() { bail!("53: {}", p.display()) } for o in v { let q = para(d.clone(), &o); if q == o { bail!("70: {}", q.display()) } if a["por"] == false && q.exists() { bail!("58: {}", q.display()) } if o.is_dir() { if q.starts_with(&o) { bail!("70: {}", q.display()) } copia_dir(&o, &q).map_err(|x| er(x, &o))? } else { std::fs::copy(&o, &q).map_err(|x| er(x, &o))?; } } ok }
        "move" => { let q = dst()?; let q = if a["em"] == true || t(a, "destino").ends_with(['\\', '/']) { para(q, &p) } else { q }; if q.exists() { bail!("58: {}", q.display()) } if !p.exists() { bail!("53: {}", p.display()) } if std::fs::rename(&p, &q).is_err() { if p.is_dir() { bail!("75: {}", p.display()) } std::fs::copy(&p, &q).map_err(e)?; std::fs::remove_file(&p).map_err(e)? } ok }
        _ => bail!("5: {op}"),
    }
}

// ---------- programas ----------
/// Separa o programa dos argumentos como o Windows: entre aspas, ou o caminho mais curto que existe, ou a primeira palavra.
pub fn separa(l: &str) -> (String, String) {
    let l = l.trim(); if let Some(r) = l.strip_prefix('"') { let (p, r) = r.split_once('"').unwrap_or((r, "")); return (p.into(), r.trim_start().into()) }
    if l.contains(['\\', '/']) { for (i, _) in l.match_indices(' ').chain([(l.len(), "")]) { let p = &l[..i]; if Path::new(p).is_file() || Path::new(&format!("{p}.exe")).is_file() { return (p.into(), l[i..].trim_start().into()) } } }
    match l.split_once(' ') { Some((p, r)) => (p.into(), r.trim_start().into()), None => (l.into(), String::new()) }
}
fn executar(c: &Ctx, a: &Value) -> Result<Value> {
    let (p, r) = separa(t(a, "comando")); if p.is_empty() || p.contains('\0') { bail!("5: escreva o programa") }
    if c.headless { anota(c, &json!({"executar":p,"args":r,"estilo":a["estilo"]}))?; return Ok(json!({"so_registrado":true,"pid":1})) }
    let mut m = Command::new(&p); #[cfg(windows)] { use std::os::windows::process::CommandExt; if !r.is_empty() { m.raw_arg(&r); } if a["estilo"].as_i64() == Some(0) { m.creation_flags(0x0800_0000); } }
    let f = m.stdin(Stdio::null()).spawn().map_err(|e| anyhow!("53: não consegui abrir {p}: {e}"))?; Ok(json!({"pid":f.id()}))
}

// ---------- processo separado para COM e DLL: se o código de fora travar ou cair, o app continua ----------
struct Filho { p: Child, i: ChildStdin, r: mpsc::Receiver<String> }
impl Drop for Filho { fn drop(&mut self) { let _ = self.p.kill(); let _ = self.p.wait(); } }
static COM: Mutex<Option<Filho>> = Mutex::new(None);
static DLL: Mutex<Option<Filho>> = Mutex::new(None);
const CAB: &str = "$ErrorActionPreference='Stop';$ProgressPreference='SilentlyContinue';Add-Type -AssemblyName System.Web.Extensions;$J=New-Object Web.Script.Serialization.JavaScriptSerializer;$J.MaxJsonLength=[int]::MaxValue;$u=New-Object Text.UTF8Encoding $false;$ent=New-Object IO.StreamReader([Console]::OpenStandardInput(),$u);$sai=New-Object IO.StreamWriter([Console]::OpenStandardOutput(),$u);$sai.AutoFlush=$true;";
const LACO: &str = "while($null -ne ($l=$ent.ReadLine())){try{$a=$J.DeserializeObject($l);$r=$null;. $faz}catch{$e=$_.Exception;while($e.InnerException){$e=$e.InnerException};$r=@{erro=$e.Message;hr=$e.HResult}};try{$s=$J.Serialize($r)}catch{$s=$J.Serialize(@{erro=[string]$_.Exception.Message})};$sai.WriteLine($s)}";
fn nasce(corpo: &str) -> Result<Filho> {
    let u: Vec<u8> = format!("{CAB}{corpo}{LACO}").encode_utf16().flat_map(u16::to_le_bytes).collect(); let mut c = Command::new("powershell.exe"); c.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-EncodedCommand", &k::para_b64(&u)]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
    let mut p = c.spawn().map_err(|e| anyhow!("não consegui usar o PowerShell do Windows: {e}"))?; let i = p.stdin.take().unwrap(); let o = p.stdout.take().unwrap(); let (tx, r) = mpsc::channel(); std::thread::spawn(move || for l in BufReader::new(o).lines().map_while(Result::ok) { if tx.send(l).is_err() { break } }); Ok(Filho { p, i, r })
}
fn fala(f: &Mutex<Option<Filho>>, corpo: &str, a: &Value) -> Result<Value> {
    let mut g = f.lock().unwrap_or_else(|e| e.into_inner()); if t(a, "op") == "fim" { *g = None; return Ok(json!({})) }
    if g.as_mut().is_some_and(|x| !matches!(x.p.try_wait(), Ok(None))) { *g = None } if g.is_none() { *g = Some(nasce(corpo)?) }
    let x = g.as_mut().unwrap(); let mut l = serde_json::to_vec(a)?; l.push(b'\n'); let envio = x.i.write_all(&l).and_then(|_| x.i.flush());
    let r = envio.map_err(|_| ()).and_then(|_| x.r.recv_timeout(Duration::from_secs(600)).map_err(|_| ())); let Ok(s) = r else { *g = None; bail!("o código de fora parou de responder; o app continua") };
    let v: Value = serde_json::from_str(&s).map_err(|_| anyhow!("resposta inesperada do código de fora"))?; if let Some(e) = v["erro"].as_str() { let hr = v["hr"].as_i64().unwrap_or(0) as u32; let n = match hr { 0x8002_0006 | 0x8002_0003 => 438, 0x8004_0154 | 0x8007_0002 | 0x800A_01AD | 0x800401F3 => 429, 0x8002_000E => 450, 0x8002_0005 => 13, _ if hr >> 16 == 0x800A => hr & 0xFFFF, _ => 440 }; bail!("{n}: {}", e.trim()) } Ok(v)
}
/// Automação COM por nome (late binding). Objetos ficam no processo separado; aqui passa só o número deles.
const COM_PS: &str = r#"Add-Type -AssemblyName Microsoft.VisualBasic;$O=New-Object 'Collections.Generic.Dictionary[int,object]';$script:n=0
function V($x){if($null -eq $x -or $x -is [DBNull]){return @{v=$null}};$b=$x.psobject.BaseObject;if($b -is [string] -or $b -is [bool]){return @{v=$b}};if($b -is [datetime]){return @{d=$b.ToString('yyyy-MM-dd HH:mm:ss')}};if($b -is [decimal]){return @{v=[double]$b}};if($b -is [enum]){return @{v=[int]$b}};if($b.GetType().IsPrimitive){return @{v=$b}};if($b -is [array]){$l=New-Object Collections.ArrayList;foreach($i in $b){[void]$l.Add((V $i))};$d=New-Object Collections.ArrayList;for($i=0;$i -lt $b.Rank;$i++){[void]$d.Add(@($b.GetLowerBound($i),$b.GetUpperBound($i)))};return @{mat=$l.ToArray();dims=$d.ToArray()}};$script:n++;$O[$script:n]=$b;$t='Object';try{$t=[Microsoft.VisualBasic.Information]::TypeName($b) -creplace '^_|^I(?=[A-Z][a-z])',''}catch{};return @{obj=$script:n;tipo=$t}}
function P($x,[ref]$s){if($x -is [Collections.IDictionary]){if($x.ContainsKey('obj')){$s.Value=$O[[int]$x['obj']];return};if($x.ContainsKey('d')){$s.Value=[datetime]::Parse($x['d'],[Globalization.CultureInfo]::InvariantCulture);return};if($x.ContainsKey('falta')){$s.Value=[Reflection.Missing]::Value;return};if($x.ContainsKey('mat')){$d=$x['dims'];$m=$x['mat'];if($d.Count -eq 2){$h=[int]$d[0][1]-[int]$d[0][0]+1;$w=[int]$d[1][1]-[int]$d[1][0]+1;$z=[Array]::CreateInstance([object],[int[]]@($h,$w));for($i=0;$i -lt $h;$i++){for($j=0;$j -lt $w;$j++){$q=$null;P $m[$i*$w+$j] ([ref]$q);$z.SetValue($q,$i,$j)}}}else{$z=New-Object 'object[]' $m.Count;for($i=0;$i -lt $m.Count;$i++){$q=$null;P $m[$i] ([ref]$q);$z[$i]=$q}};$s.Value=$z;return}};if($x -is [decimal]){$s.Value=[double]$x}else{$s.Value=$x}}
$faz={switch($a['op']){
'cria'{$y=[Type]::GetTypeFromProgID($a['progid'],$true);$z=[Activator]::CreateInstance($y);$r=V $z}
'ativo'{if($a['progid'] -match '[\\/]'){$z=[Runtime.InteropServices.Marshal]::BindToMoniker($a['progid'])}else{$z=[Runtime.InteropServices.Marshal]::GetActiveObject($a['progid'])};$r=V $z}
'solta'{foreach($i in $a['ids']){if($O.ContainsKey([int]$i)){$z=$O[[int]$i];[void]$O.Remove([int]$i);if([Runtime.InteropServices.Marshal]::IsComObject($z)){[void][Runtime.InteropServices.Marshal]::ReleaseComObject($z)}}};$r=@{}}
'cada'{$l=New-Object Collections.ArrayList;foreach($i in $O[[int]$a['id']]){if($l.Count -ge 100000){break};[void]$l.Add((V $i))};$r=@{itens=$l.ToArray()}}
default{$z=$O[[int]$a['id']];if($null -eq $z){throw 'o objeto já foi solto'};$c=$a['args'];$v=New-Object 'object[]' $c.Count;for($i=0;$i -lt $c.Count;$i++){$q=$null;P $c[$i] ([ref]$q);if($null -ne $q){$v[$i]=$q.psobject.BaseObject}};$nm=$a['nome'];if(-not $nm){$nm='[DISPID=0]'};$ns=$null;if($a['nomes'] -and $a['nomes'].Count){$ns=[string[]]$a['nomes']}
if($a['op'] -eq 'poe'){$f=[Reflection.BindingFlags]'SetProperty';if($a['ref']){$f=[Reflection.BindingFlags]'PutRefDispProperty'};[void]$z.GetType().InvokeMember($nm,$f,$null,$z,$v);$r=@{}}else{$y=$z.GetType().InvokeMember($nm,[Reflection.BindingFlags]'InvokeMethod,GetProperty',$null,$z,$v,$null,$null,$ns);$r=V $y}}}};"#;
/// Função de DLL pelo nome: os textos e os números por referência vão em memória própria e voltam depois.
const DLL_PS: &str = r#"$T=@{};$M=[Runtime.InteropServices.Marshal];$ab=[AppDomain]::CurrentDomain.DefineDynamicAssembly((New-Object Reflection.AssemblyName 'F'),'Run');$mb=$ab.DefineDynamicModule('F');$N=@{'byte'=[byte];'i1'=[sbyte];'integer'=[int16];'u2'=[uint16];'boolean'=[int16];'long'=[int32];'u4'=[uint32];'longlong'=[int64];'longptr'=[int64];'single'=[single];'double'=[double];'ptr'=[IntPtr]}
$faz={$ps=$a['args'];$q=$ps.Count;$tp=New-Object 'Type[]' $q;$v=New-Object 'object[]' $q;$mem=@{};try{for($i=0;$i -lt $q;$i++){$p=$ps[$i];$k=$p['tp'];if($k -eq 'string' -or $k -eq 'wstring'){$tp[$i]=[IntPtr];if($null -eq $p['v']){$v[$i]=[IntPtr]::Zero;continue};$s=[string]$p['v'];$b=if($k -eq 'wstring'){[Text.Encoding]::Unicode.GetBytes($s)}else{[Text.Encoding]::Default.GetBytes($s)};$h=$M::AllocHGlobal([Math]::Max($b.Length+8,65600));$z=New-Object byte[] ([Math]::Max($b.Length+8,65600));$M::Copy($z,0,$h,$z.Length);$M::Copy($b,0,$h,$b.Length);$mem[$i]=$h;if($p['ref']){$h2=$M::AllocHGlobal(8);$M::WriteIntPtr($h2,$h);$mem["r$i"]=$h2;$v[$i]=$h2}else{$v[$i]=$h}}else{$y=$N[$k];if($null -eq $y){throw "tipo sem suporte: $k"};$l=@($p['v']);if($p['mat'] -or $p['ref']){$tp[$i]=[IntPtr];$w=$M::SizeOf([type]$y);$h=$M::AllocHGlobal([Math]::Max($w*$l.Count,16));$x=[Array]::CreateInstance($y,$l.Count);for($j=0;$j -lt $l.Count;$j++){$x[$j]=[Convert]::ChangeType($(if($null -eq $l[$j]){0}elseif($l[$j] -is [bool]){-[int]$l[$j]}else{$l[$j]}),$y)};$by=New-Object byte[] ($w*$l.Count);[Buffer]::BlockCopy($x,0,$by,0,$by.Length);$M::Copy($by,0,$h,$by.Length);$mem[$i]=$h;$v[$i]=$h}else{$tp[$i]=$y;$e=$p['v'];if($null -eq $e){$e=0};if($e -is [bool]){$e=-[int]$e};$v[$i]=if($k -eq 'ptr'){[IntPtr][int64]$e}else{[Convert]::ChangeType($e,$y)}}}}
$rt=$a['ret'];$ry=switch($rt){'string'{[IntPtr]}'wstring'{[IntPtr]}''{[void]}'any'{[int32]}default{$N[$rt]}};if($null -eq $ry){throw "retorno sem suporte: $rt"};$ch=$a['dll']+'|'+$a['funcao']+'|'+$rt+'|'+(($tp|%{$_.Name}) -join ',');if(-not $T.ContainsKey($ch)){$tb=$mb.DefineType('T'+$T.Count,'Public,Class');$f=$a['funcao'];$me=$tb.DefineMethod('F','Public,Static,PinvokeImpl',$ry,$tp);$dt=[Runtime.InteropServices.DllImportAttribute];$cs=[Reflection.FieldInfo[]]@($dt.GetField('EntryPoint'),$dt.GetField('SetLastError'),$dt.GetField('ExactSpelling'));$me.SetCustomAttribute((New-Object Reflection.Emit.CustomAttributeBuilder($dt.GetConstructor([string]),[object[]]@($a['dll']),$cs,[object[]]@($f,$true,$true))));$me.SetImplementationFlags('PreserveSig');$T[$ch]=$tb.CreateType().GetMethod('F')};$x=$T[$ch].Invoke($null,$v);$le=$M::GetLastWin32Error()
$vo=New-Object 'object[]' $q;for($i=0;$i -lt $q;$i++){$p=$ps[$i];$k=$p['tp'];$vo[$i]=$p['v'];if(-not $mem.ContainsKey($i)){continue};$h=$mem[$i];if($k -eq 'string' -or $k -eq 'wstring'){if($p['ref']){$h=$M::ReadIntPtr($mem["r$i"])};$o=if($k -eq 'wstring'){$M::PtrToStringUni($h)}else{$M::PtrToStringAnsi($h)};$g=([string]$p['v']).Length;if($a['fixa'] -and $o.Length -lt $g){$o=$o+[string][char]0+([string]$p['v']).Substring($o.Length+1)};$vo[$i]=$o}else{$y=$N[$k];$l=@($p['v']);$w=$M::SizeOf([type]$y);$by=New-Object byte[] ($w*$l.Count);$M::Copy($h,$by,0,$by.Length);$xx=[Array]::CreateInstance($y,$l.Count);[Buffer]::BlockCopy($by,0,$xx,0,$by.Length);if($p['mat']){$vo[$i]=$xx}elseif($k -eq 'boolean'){$vo[$i]=($xx[0] -ne 0)}else{$vo[$i]=$xx[0]}}}
if($rt -eq 'string'){$x=if($x -eq [IntPtr]::Zero){$null}else{$M::PtrToStringAnsi($x)}}elseif($rt -eq 'wstring'){$x=if($x -eq [IntPtr]::Zero){$null}else{$M::PtrToStringUni($x)}}elseif($rt -eq 'boolean'){$x=($x -ne 0)}elseif($x -is [IntPtr]){$x=$x.ToInt64()};for($i=0;$i -lt $q;$i++){if($null -ne $vo[$i]){$vo[$i]=$vo[$i].psobject.BaseObject}};$r=@{valor=$(if($null -ne $x){$x.psobject.BaseObject});args=[object[]]$vo.psobject.BaseObject;erro_win=[int]$le}}finally{foreach($h in $mem.Values){$M::FreeHGlobal($h)}}};"#;

// ---------- DDE ----------
type H = isize;
#[link(name = "user32")] extern "system" {
    fn DdeInitializeW(i: *mut u32, cb: extern "system" fn(u32, u32, H, H, H, H, usize, usize) -> H, cmd: u32, r: u32) -> u32; fn DdeUninitialize(i: u32) -> i32; fn DdeCreateStringHandleW(i: u32, s: *const u16, cp: i32) -> H; fn DdeFreeStringHandle(i: u32, h: H) -> i32;
    fn DdeConnect(i: u32, s: H, t: H, c: *const u8) -> H; fn DdeDisconnect(c: H) -> i32; fn DdeClientTransaction(d: *const u8, n: u32, c: H, i: H, f: u32, ty: u32, ms: u32, r: *mut u32) -> H; fn DdeAccessData(h: H, n: *mut u32) -> *const u8; fn DdeUnaccessData(h: H) -> i32; fn DdeFreeDataHandle(h: H) -> i32; fn DdeGetLastError(i: u32) -> u32;
    fn GetGUIThreadInfo(t: u32, g: *mut Gui) -> i32; fn SendMessageTimeoutW(h: H, m: u32, w: usize, l: isize, f: u32, ms: u32, r: *mut usize) -> isize;
}
#[link(name = "imm32")] extern "system" { fn ImmGetDefaultIMEWnd(h: H) -> H; }
#[repr(C)] struct Gui { tam: u32, fl: u32, ativa: H, foco: H, cap: H, menu: H, mov: H, car: H, r: [i32; 4] }
extern "system" fn nada(_: u32, _: u32, _: H, _: H, _: H, _: H, _: usize, _: usize) -> H { 0 }
type Pedido = (Value, mpsc::Sender<Result<Value>>);
static DDE: Mutex<Option<mpsc::Sender<Pedido>>> = Mutex::new(None);
/// As conversas DDE pertencem à linha de execução que as abriu: um trabalhador só, que fica vivo.
fn dde(a: Value) -> Result<Value> {
    let mut g = DDE.lock().unwrap_or_else(|e| e.into_inner()); let (tx, rx) = mpsc::channel(); let p = (a, tx);
    let p = match g.as_ref() { Some(s) => match s.send(p) { Ok(()) => None, Err(e) => Some(e.0) }, None => Some(p) };
    if let Some(p) = p { let (s, r) = mpsc::channel::<Pedido>(); std::thread::spawn(move || trabalha(r)); let _ = s.send(p); *g = Some(s) } rx.recv_timeout(Duration::from_secs(330)).map_err(|_| anyhow!("285: o outro programa não respondeu"))?
}
fn trabalha(r: mpsc::Receiver<Pedido>) {
    let mut i = 0u32; let ini = unsafe { DdeInitializeW(&mut i, nada, 0x10 | 0x3C_0000, 0) }; let mut cs: std::collections::BTreeMap<i64, H> = Default::default(); let mut ult = 0;
    while let Ok((a, tx)) = r.recv() { let v = if ini != 0 { Err(anyhow!("282: o DDE não iniciou ({ini})")) } else { conversa(i, &mut cs, &mut ult, &a) }; let _ = tx.send(v); } unsafe { for c in cs.values() { DdeDisconnect(*c); } DdeUninitialize(i); }
}
fn conversa(i: u32, cs: &mut std::collections::BTreeMap<i64, H>, ult: &mut i64, a: &Value) -> Result<Value> {
    let sh = |s: &str| unsafe { DdeCreateStringHandleW(i, lg(s).as_ptr(), 1200) }; let ms = (a["espera"].as_f64().unwrap_or(30.0).clamp(1.0, 300.0) * 1000.0) as u32; let canal = || cs.get(&a["canal"].as_i64().unwrap_or(0)).copied().ok_or_else(|| anyhow!("281: não há esse canal DDE aberto"));
    let falha = |q: &str| { let e = unsafe { DdeGetLastError(i) }; anyhow!("{}: {q} (código {e:#x})", match e { 0x4009 | 0x4000 | 0x4004 | 0x4002 => 286, 0x400A => 282, _ => 285 }) };
    match t(a, "op") {
        "inicia" => { let (s, p) = (sh(t(a, "programa")), sh(t(a, "topico"))); let c = unsafe { let c = DdeConnect(i, s, p, std::ptr::null()); DdeFreeStringHandle(i, s); DdeFreeStringHandle(i, p); c }; if c == 0 { bail!("282: nenhum programa respondeu a {}|{}", t(a, "programa"), t(a, "topico")) } *ult += 1; cs.insert(*ult, c); Ok(json!({"canal":*ult})) }
        "pede" => { let c = canal()?; let it = sh(t(a, "item")); for f in [13u32, 1] { let h = unsafe { DdeClientTransaction(std::ptr::null(), 0, c, it, f, 0x20B0, ms, std::ptr::null_mut()) }; if h == 0 { continue } let v = unsafe { let mut n = 0; let p = DdeAccessData(h, &mut n); let d = if p.is_null() { vec![] } else { std::slice::from_raw_parts(p, n as usize).to_vec() }; DdeUnaccessData(h); DdeFreeDataHandle(h); DdeFreeStringHandle(i, it); d }; let s = if f == 13 { String::from_utf16_lossy(&v.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect::<Vec<_>>()) } else { encoding_rs::WINDOWS_1252.decode(&v).0.into_owned() }; return Ok(json!({"valor":s.split('\0').next().unwrap_or("")})) } let e = falha("o outro programa não mandou o dado"); unsafe { DdeFreeStringHandle(i, it); } Err(e) }
        o @ ("poe" | "executa") => { let c = canal()?; let d: Vec<u8> = lg(t(a, "texto")).iter().flat_map(|x| x.to_le_bytes()).collect(); let (it, f, ty) = if o == "poe" { (sh(t(a, "item")), 13, 0x4090) } else { (0, 0, 0x4050) }; let mut h = unsafe { DdeClientTransaction(d.as_ptr(), d.len() as u32, c, it, f, ty, ms, std::ptr::null_mut()) }; if h == 0 && o == "poe" { let q = encoding_rs::WINDOWS_1252.encode(t(a, "texto")).0.iter().copied().chain([0]).collect::<Vec<_>>(); h = unsafe { DdeClientTransaction(q.as_ptr(), q.len() as u32, c, it, 1, ty, ms, std::ptr::null_mut()) } } let e = falha("o outro programa não aceitou"); if it != 0 { unsafe { DdeFreeStringHandle(i, it); } } if h == 0 { return Err(e) } Ok(json!({})) }
        "termina" => { let n = a["canal"].as_i64().unwrap_or(0); if let Some(c) = cs.remove(&n) { unsafe { DdeDisconnect(c); } } Ok(json!({})) }
        "terminaTudo" => { for c in std::mem::take(cs).into_values() { unsafe { DdeDisconnect(c); } } Ok(json!({})) } o => bail!("5: {o}"),
    }
}

// ---------- objeto aberto no programa dele ----------
const NAO: [&str; 34] = ["exe", "com", "bat", "cmd", "ps1", "vbs", "vbe", "js", "jse", "wsf", "wsh", "msi", "msp", "scr", "pif", "lnk", "url", "hta", "cpl", "reg", "dll", "jar", "msc", "inf", "application", "gadget", "appref-ms", "iso", "img", "vhd", "vhdx", "chm", "settingcontent-ms", "library-ms"];
fn pasta_ole(c: &Ctx) -> PathBuf { if c.headless { c.dir.join(".objetos") } else { std::env::temp_dir().join("SuperOffice-objetos") } }
fn ole_abre(c: &Ctx, a: &Value) -> Result<Value> {
    let n: String = t(a, "nome").chars().map(|x| if x.is_control() || "\\/:*?\"<>|".contains(x) { '_' } else { x }).collect::<String>().trim_matches(['.', ' ']).to_string(); let ext = n.rsplit_once('.').map(|x| x.1.to_lowercase()).unwrap_or_default(); if ext.is_empty() { bail!("o objeto não tem extensão, então não dá para saber o programa dele") } if NAO.contains(&ext.as_str()) { bail!("este objeto é um programa ou atalho e não abre por aqui") }
    let d = k::de_b64(t(a, "dados"))?; let q = pasta_ole(c).join(uuid_curto()); std::fs::create_dir_all(&q)?; let p = q.join(&n); std::fs::write(&p, &d)?;
    if c.headless { anota(c, &json!({"ole":n}))?; } else { Command::new("rundll32.exe").arg("url.dll,FileProtocolHandler").arg(&p).spawn().map_err(|e| anyhow!("não consegui abrir o programa do objeto: {e}"))?; } Ok(json!({"caminho":p.to_string_lossy()}))
}
fn uuid_curto() -> String { use std::sync::atomic::{AtomicU32, Ordering}; static N: AtomicU32 = AtomicU32::new(0); format!("{:x}-{}-{}", chrono::Local::now().timestamp_millis(), std::process::id(), N.fetch_add(1, Ordering::Relaxed)) }
/// Lê de volta a cópia que o outro programa gravou; com 'fim', apaga a cópia.
fn ole_volta(c: &Ctx, a: &Value) -> Result<Value> {
    let p = PathBuf::from(t(a, "caminho")); if !p.starts_with(pasta_ole(c)) || p.components().any(|x| matches!(x, std::path::Component::ParentDir)) { bail!("este arquivo não é uma cópia aberta pelo app") }
    if a["descartar"] == true { let _ = std::fs::remove_dir_all(p.parent().unwrap_or(&p)); return Ok(json!({})) } let d = std::fs::read(&p).map_err(|e| if e.raw_os_error() == Some(32) { anyhow!("o arquivo ainda está em uso: salve e feche no outro programa") } else { anyhow!("não li a cópia: {e}") })?;
    if a["fim"] == true { let _ = std::fs::remove_dir_all(p.parent().unwrap_or(&p)); } Ok(json!({"dados":k::para_b64(&d)}))
}
/// Tira um arquivo de dentro do campo Objeto OLE do Access (cabeçalho próprio + OLE 1.0). Devolve nome e conteúdo.
pub fn ole1(d: &[u8]) -> Option<(String, Vec<u8>)> {
    let u16_ = |i: usize| Some(u16::from_le_bytes(d.get(i..i + 2)?.try_into().ok()?) as usize); let u32_ = |i: usize| Some(u32::from_le_bytes(d.get(i..i + 4)?.try_into().ok()?) as usize); let ini = if u16_(0)? == 0x1C15 { u16_(2)? } else { 0 };
    let mut i = ini; let _v = u32_(i)?; let f = u32_(i + 4)?; if f != 2 { return None } i += 8; let mut st = |i: &mut usize| -> Option<String> { let n = u32_(*i)?; *i += 4; let s = d.get(*i..*i + n)?; *i += n; Some(encoding_rs::WINDOWS_1252.decode(s).0.trim_end_matches('\0').to_string()) }; let cls = st(&mut i)?; st(&mut i)?; st(&mut i)?; let n = u32_(i)?; i += 4; let x = d.get(i..(i + n).min(d.len()))?; let c = cls.to_lowercase();
    if c == "package" { return pacote(x) } if x.starts_with(b"BM") { return Some(("imagem.bmp".into(), x.to_vec())) }
    if x.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) { if let Ok(mut q) = cfb::CompoundFile::open(std::io::Cursor::new(x)) { use std::io::Read; for (nm, pk) in [("Package", true), ("CONTENTS", false), ("\u{1}Ole10Native", false)] { if let Ok(mut s) = q.open_stream(format!("/{nm}")) { let mut v = vec![]; s.read_to_end(&mut v).ok()?; if nm.ends_with("Native") { return pacote(v.get(4..)?) } let e = if pk { if c.starts_with("excel") { "xlsx" } else if c.starts_with("powerpoint") { "pptx" } else { "docx" } } else if v.starts_with(b"%PDF") { "pdf" } else if v.starts_with(b"BM") { "bmp" } else { "bin" }; return Some((format!("objeto.{e}"), v)) } } }
        let e = if c.starts_with("word") { "doc" } else if c.starts_with("excel") { "xls" } else if c.starts_with("powerpoint") { "ppt" } else if c.starts_with("visio") { "vsd" } else { "ole" }; return Some((format!("objeto.{e}"), x.to_vec())) }
    let e = if x.starts_with(&[0xFF, 0xD8]) { "jpg" } else if x.starts_with(b"\x89PNG") { "png" } else if x.starts_with(b"GIF8") { "gif" } else if x.starts_with(b"%PDF") { "pdf" } else { "bin" }; Some((format!("objeto.{e}"), x.to_vec()))
}
fn pacote(x: &[u8]) -> Option<(String, Vec<u8>)> { let mut i = 2; let mut z = |i: &mut usize| -> Option<String> { let f = x.get(*i..)?.iter().position(|b| *b == 0)?; let s = encoding_rs::WINDOWS_1252.decode(&x[*i..*i + f]).0.into_owned(); *i += f + 1; Some(s) }; let r = z(&mut i)?; let o = z(&mut i)?; i += 4; let n = u32::from_le_bytes(x.get(i..i + 4)?.try_into().ok()?) as usize; i += 4 + n; let n = u32::from_le_bytes(x.get(i..i + 4)?.try_into().ok()?) as usize; i += 4; let d = x.get(i..i + n)?.to_vec(); let b = |s: &str| s.rsplit(['\\', '/']).next().unwrap_or("").to_string(); Some((if b(&r).contains('.') { b(&r) } else { b(&o) }, d)) }

// ---------- modo do teclado (IME) ----------
/// Modos do Access → aberto, conversão do Windows. 0 = sem controle.
fn modo_ime(m: i64) -> Option<(bool, Option<usize>)> { Some(match m { 1 => (true, None), 2 | 3 => (false, None), 4 => (true, Some(0x19)), 5 => (true, Some(0x1B)), 6 => (true, Some(0x13)), 7 => (true, Some(0x18)), 8 => (true, Some(0x10)), 9 => (true, Some(0x09)), 10 => (true, Some(0x01)), _ => return None }) }
fn ime(c: &Ctx, a: &Value) -> Result<Value> {
    let Some((ab, conv)) = modo_ime(a["modo"].as_i64().unwrap_or(0)) else { return Ok(json!({"mudou":false})) }; let fr = a["frase"].as_i64().map(|f| match f { 1 => 2usize, 2 => 4, 3 => 0, _ => 1 });
    if c.headless { anota(c, &json!({"ime":{"aberto":ab,"conversao":conv,"frase":fr}}))?; return Ok(json!({"so_registrado":true})) }
    let mut g: Gui = unsafe { std::mem::zeroed() }; g.tam = std::mem::size_of::<Gui>() as u32; let h = unsafe { if GetGUIThreadInfo(0, &mut g) == 0 { 0 } else { ImmGetDefaultIMEWnd(if g.foco != 0 { g.foco } else { g.ativa }) } }; if h == 0 { return Ok(json!({"mudou":false})) }
    let envia = |q: usize, v: usize| { let mut r = 0; unsafe { SendMessageTimeoutW(h, 0x283, q, v as isize, 2, 300, &mut r) != 0 } }; let mut ok = envia(6, ab as usize); if let Some(v) = conv { ok &= envia(2, v) } if let Some(f) = fr.filter(|_| ab) { ok &= envia(4, f) } Ok(json!({"mudou":ok}))
}

// ---------- suplementos COM instalados ----------
/// Só lê o registro do Windows: quais suplementos COM existem para os programas do Office e o que cada um pede.
fn suplementos() -> Result<Value> {
    let r = crate::banco::externo::ps("$l=New-Object Collections.ArrayList;foreach($h in 'HKCU:\\Software','HKLM:\\Software','HKLM:\\Software\\WOW6432Node'){foreach($p in 'Word','Excel','PowerPoint','Access','Publisher'){$k=\"$h\\Microsoft\\Office\\$p\\Addins\";if(Test-Path $k){foreach($i in Get-ChildItem $k){$v=Get-ItemProperty $i.PSPath;[void]$l.Add(@{programa=$p;id=$i.PSChildName;nome=[string]$v.FriendlyName;descricao=[string]$v.Description;carga=[int]$v.LoadBehavior;vsto=[bool]$v.Manifest})}}}};$o=@{itens=$l.ToArray()}", &json!({}))?; Ok(json!({"itens":r["itens"].as_array().cloned().unwrap_or_default()}))
}

#[cfg(test)]
mod testes {
    use super::*;
    fn cx() -> Ctx { let d = std::env::temp_dir().join(format!("so-fora-{}", uuid_curto())); std::fs::create_dir_all(&d).unwrap(); Ctx { dir: d, headless: true } }
    #[test]
    fn fora_disco() {
        let c = cx(); let d = |o: &str, a: Value| disco(&c, o, &a); d("grava", json!({"caminho":"a.txt","dados":k::para_b64(b"oi")})).unwrap(); d("acrescenta", json!({"caminho":"a.txt","dados":k::para_b64(b" la")})).unwrap(); assert_eq!(d("leTexto", json!({"caminho":"a.txt"})).unwrap()["texto"], "oi la");
        d("cria", json!({"caminho":"p"})).unwrap(); d("copia", json!({"caminho":"*.txt","destino":"p"})).unwrap(); assert_eq!(d("lista", json!({"caminho":"p\\*.*"})).unwrap(), json!(["a.txt"])); assert_eq!(d("lista", json!({"caminho":"*","atributo":16,"so":true})).unwrap(), json!(["p"])); d("move", json!({"caminho":"a.txt","destino":"b.txt"})).unwrap(); assert!(d("le", json!({"caminho":"a.txt"})).unwrap_err().to_string().starts_with("53:")); assert!(d("grava", json!({"caminho":"x\\y.txt","dados":""})).unwrap_err().to_string().starts_with("76:")); d("atributo", json!({"caminho":"b.txt","atributo":1})).unwrap(); assert_eq!(d("atributos", json!({"caminho":"b.txt"})).unwrap().as_u64().unwrap() & 1, 1); d("atributo", json!({"caminho":"b.txt","atributo":0})).unwrap(); d("apaga", json!({"caminho":"b.*"})).unwrap(); d("tira", json!({"caminho":"p","tudo":true})).unwrap(); for x in ["LPT1:", "con", r"\\.\PhysicalDrive0"] { assert!(d("grava", json!({"caminho":x,"dados":""})).is_err(), "{x}") } std::fs::remove_dir_all(&c.dir).unwrap();
        assert_eq!(separa(r#""C:\a b\x.exe" /k 1"#), (r"C:\a b\x.exe".into(), "/k 1".into())); assert_eq!(separa(r"C:\Windows\System32\cmd.exe /c x").1, "/c x");
    }
    #[test]
    fn fora_dll() {
        let f = |a: Value| fala(&DLL, DLL_PS, &a); let r = f(json!({"dll":"kernel32","funcao":"MulDiv","ret":"long","args":[{"tp":"long","v":21},{"tp":"long","v":4},{"tp":"long","v":2}]})).unwrap(); assert_eq!(r["valor"], 42);
        let r = f(json!({"dll":"kernel32","funcao":"GetWindowsDirectoryA","ret":"long","args":[{"tp":"string","v":" ".repeat(260)},{"tp":"long","v":260}]})).unwrap(); assert!(r["args"][0].as_str().unwrap().to_lowercase().ends_with("windows"), "{r}"); let r = f(json!({"dll":"kernel32","funcao":"lstrlenW","ret":"long","args":[{"tp":"wstring","v":"ação"}]})).unwrap(); assert_eq!(r["valor"], 4);
        let r = f(json!({"dll":"kernel32","funcao":"QueryPerformanceFrequency","ret":"long","args":[{"tp":"longlong","ref":true,"v":0}]})).unwrap(); assert!(r["args"][0].as_f64().unwrap() > 1000.0, "{r}"); let r = f(json!({"dll":"oleaut32","funcao":"VarR8Round","ret":"long","args":[{"tp":"double","v":2.345},{"tp":"long","v":1},{"tp":"double","ref":true,"v":0}]})).unwrap(); assert_eq!(r["args"][2], 2.3); assert!(f(json!({"dll":"naoexiste","funcao":"X","ret":"long","args":[]})).is_err());
        // uma DLL que derruba o processo não derruba o app
        assert!(f(json!({"dll":"kernel32","funcao":"ExitProcess","ret":"","args":[{"tp":"long","v":3}]})).is_err()); assert_eq!(f(json!({"dll":"kernel32","funcao":"MulDiv","ret":"long","args":[{"tp":"long","v":2},{"tp":"long","v":3},{"tp":"long","v":1}]})).unwrap()["valor"], 6); *DLL.lock().unwrap() = None;
    }
    #[test]
    fn fora_com() {
        let f = |a: Value| fala(&COM, COM_PS, &a); let o = f(json!({"op":"cria","progid":"Scripting.Dictionary"})).unwrap(); let id = o["obj"].clone(); assert_eq!(o["tipo"], "Dictionary"); f(json!({"op":"pega","id":id,"nome":"Add","args":["a",{"d":"2026-05-04 00:00:00"}]})).unwrap(); f(json!({"op":"poe","id":id,"nome":"Item","args":["b",2.5]})).unwrap(); assert_eq!(f(json!({"op":"pega","id":id,"nome":"Count","args":[]})).unwrap()["v"], 2); assert_eq!(f(json!({"op":"pega","id":id,"nome":"","args":["b"]})).unwrap()["v"], 2.5); assert_eq!(f(json!({"op":"pega","id":id,"nome":"Item","args":["a"]})).unwrap()["d"], "2026-05-04 00:00:00"); assert_eq!(f(json!({"op":"pega","id":id,"nome":"Keys","args":[]})).unwrap()["mat"][1]["v"], "b"); assert_eq!(f(json!({"op":"cada","id":id})).unwrap()["itens"].as_array().unwrap().len(), 2);
        assert!(f(json!({"op":"pega","id":id,"nome":"NaoTem","args":[]})).unwrap_err().to_string().starts_with("438:")); let e = f(json!({"op":"cria","progid":"Nao.Existe.Isto"})).unwrap_err().to_string(); assert!(e.starts_with("429:"), "{e}"); f(json!({"op":"solta","ids":[id]})).unwrap(); assert!(f(json!({"op":"pega","id":id,"nome":"Count","args":[]})).is_err()); *COM.lock().unwrap() = None;
    }
    #[link(name = "user32")] extern "system" { fn DdeNameService(i: u32, h: H, r: H, c: u32) -> H; fn DdeCreateDataHandle(i: u32, d: *const u8, n: u32, o: u32, it: H, f: u32, c: u32) -> H; fn DdeQueryStringW(i: u32, h: H, s: *mut u16, n: u32, cp: i32) -> u32; fn PeekMessageW(m: *mut u8, h: H, a: u32, b: u32, r: u32) -> i32; fn DispatchMessageW(m: *const u8) -> isize; }
    static SRV: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); static LOG: Mutex<Vec<String>> = Mutex::new(vec![]);
    extern "system" fn serve(ty: u32, f: u32, _: H, _: H, it: H, d: H, _: usize, _: usize) -> H {
        let i = SRV.load(std::sync::atomic::Ordering::SeqCst); let tx = |h: H| unsafe { let mut n = 0; let p = DdeAccessData(h, &mut n); let s = String::from_utf16_lossy(&std::slice::from_raw_parts(p, n as usize).chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect::<Vec<_>>()); DdeUnaccessData(h); s.trim_end_matches('\0').to_string() };
        match ty { 0x1062 => 1, 0x20B0 if f == 13 => { let mut b = [0u16; 64]; let n = unsafe { DdeQueryStringW(i, it, b.as_mut_ptr(), 64, 1200) } as usize; let s = lg(&format!("valor de {}", String::from_utf16_lossy(&b[..n]))); unsafe { DdeCreateDataHandle(i, s.as_ptr().cast(), (s.len() * 2) as u32, 0, it, f, 0) } } 0x4090 | 0x4050 => { LOG.lock().unwrap().push(tx(d)); 0x8000 } _ => 0 }
    }
    #[test]
    fn fora_dde() {
        use std::sync::atomic::{AtomicBool, Ordering::SeqCst}; static FIM: AtomicBool = AtomicBool::new(false); let (tx, rx) = mpsc::channel(); let h = std::thread::spawn(move || unsafe { let mut i = 0; assert_eq!(DdeInitializeW(&mut i, serve, 0, 0), 0); SRV.store(i, SeqCst); let n = DdeCreateStringHandleW(i, lg("SoTesteDde").as_ptr(), 1200); DdeNameService(i, n, 0, 1); tx.send(()).unwrap(); let mut m = [0u8; 64]; while !FIM.load(SeqCst) { while PeekMessageW(m.as_mut_ptr(), 0, 0, 0, 1) != 0 { DispatchMessageW(m.as_ptr()); } std::thread::sleep(Duration::from_millis(3)); } DdeUninitialize(i); }); rx.recv().unwrap();
        let c = dde(json!({"op":"inicia","programa":"SoTesteDde","topico":"Folha"})).unwrap()["canal"].clone(); assert_eq!(dde(json!({"op":"pede","canal":c,"item":"L1C1"})).unwrap()["valor"], "valor de L1C1"); dde(json!({"op":"poe","canal":c,"item":"L2","texto":"ação"})).unwrap(); dde(json!({"op":"executa","canal":c,"texto":"[ABRIR]"})).unwrap(); assert_eq!(*LOG.lock().unwrap(), ["ação", "[ABRIR]"]); dde(json!({"op":"termina","canal":c})).unwrap(); assert!(dde(json!({"op":"pede","canal":c,"item":"x"})).unwrap_err().to_string().starts_with("281:")); assert!(dde(json!({"op":"inicia","programa":"NinguemAqui","topico":"x"})).unwrap_err().to_string().starts_with("282:")); FIM.store(true, SeqCst); h.join().unwrap();
    }
    #[test]
    fn fora_ole1() {
        let st = |s: &str| [((s.len() + 1) as u32).to_le_bytes().to_vec(), s.bytes().chain([0]).collect()].concat(); let obj = |c: &str, d: &[u8]| { let mut v = vec![0x15, 0x1C, 20, 0]; v.resize(20, 0); v.extend(0x501u32.to_le_bytes()); v.extend(2u32.to_le_bytes()); v.extend(st(c)); v.extend(0u32.to_le_bytes()); v.extend(0u32.to_le_bytes()); v.extend((d.len() as u32).to_le_bytes()); v.extend(d); v };
        assert_eq!(ole1(&obj("Paint.Picture", b"BM123")), Some(("imagem.bmp".into(), b"BM123".to_vec()))); let mut p = vec![2, 0]; p.extend(b"nota.txt\0C:\\x\\nota.txt\0"); p.extend([0, 0, 3, 0]); p.extend(3u32.to_le_bytes()); p.extend(b"C:\0"); p.extend(4u32.to_le_bytes()); p.extend(b"oi!!"); assert_eq!(ole1(&obj("Package", &p)), Some(("nota.txt".into(), b"oi!!".to_vec()))); assert_eq!(ole1(b"qualquer coisa"), None); assert_eq!(modo_ime(4), Some((true, Some(0x19)))); assert_eq!(modo_ime(0), None);
    }
}
