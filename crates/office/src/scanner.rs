//! Scanner pelo WIA do Windows, sem a janela dele: lista os aparelhos e digitaliza com as opções da pessoa.
use crate::comum as k;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::Cmd;

const LISTA: &str = r#"$l=New-Object Collections.ArrayList;$m=New-Object -ComObject WIA.DeviceManager;foreach($d in $m.DeviceInfos){if($d.Type -eq 1){$n='Scanner';try{$n=[string]$d.Properties.Item('Name').Value}catch{};[void]$l.Add(@{id=[string]$d.DeviceID;nome=$n})}};$o=@{itens=$l.ToArray()}"#;
/// 3088: alimentador ou vidro. 6146: cor, cinza ou texto. 6147/6148: resolução. 0x80210003: acabou o papel do alimentador.
const LE: &str = r#"Add-Type -AssemblyName System.Drawing;$m=New-Object -ComObject WIA.DeviceManager;$i=$null;foreach($d in $m.DeviceInfos){if($d.DeviceID -eq $a.id){$i=$d}};if($null -eq $i){throw 'o scanner não está mais ligado'};$v=$i.Connect();function Poe($p,$n,$x){foreach($q in $p){if($q.PropertyID -eq $n){try{$q.Value=$x}catch{}}}}
if($a.alimentador){Poe $v.Properties 3088 1}else{Poe $v.Properties 3088 2};$t=$v.Items.Item(1);Poe $t.Properties 6146 ([int]$a.modo);Poe $t.Properties 6147 ([int]$a.dpi);Poe $t.Properties 6148 ([int]$a.dpi)
$l=New-Object Collections.ArrayList;while($l.Count -lt 50){try{$f=$t.Transfer('{B96B3CAB-0728-11D3-9D7B-0000F81EF32E}')}catch{$e=$_.Exception;while($e.InnerException){$e=$e.InnerException};if($l.Count -gt 0 -and $e.HResult -eq -2145320957){break};switch($e.HResult){-2145320957{throw 'não há papel no alimentador'}-2145320954{throw 'o scanner está ocupado'}-2145320955{throw 'o scanner está desligado'}-2145320958{throw 'papel preso no scanner'}default{throw $e.Message}}}
$s=New-Object IO.MemoryStream(,[byte[]]$f.FileData.BinaryData);$b=[Drawing.Image]::FromStream($s);$z=New-Object IO.MemoryStream;if([int]$a.modo -eq 4){$b.Save($z,[Drawing.Imaging.ImageFormat]::Png);$c='png'}else{$b.Save($z,[Drawing.Imaging.ImageFormat]::Jpeg);$c='jpeg'};$b.Dispose();[void]$l.Add('data:image/'+$c+';base64,'+[Convert]::ToBase64String($z.ToArray()));if(-not $a.alimentador){break}};$o=@{paginas=$l.ToArray()}"#;

pub fn comando() -> Cmd {
    so_core::cmd("scanner", "Lista os scanners ligados ao computador ou digitaliza uma folha. Digitalizar só funciona com a janela aberta", json!({"acao":{"type":"string","enum":["lista","digitaliza"]},"id":{"type":"string"},"dpi":{"type":"integer","description":"75 a 1200; padrão 300"},"cor":{"type":"string","enum":["cor","cinza","texto"]},"alimentador":{"type":"boolean","description":"várias folhas"}}), &["acao"], false, |c, a| {
        // Só nos testes sem tela: um aparelho de mentira que devolve sempre a mesma figura.
        let falso = c.headless.then(|| std::env::var_os("SO_SCANNER_TESTE")).flatten();
        if a["acao"] == "lista" { if falso.is_some() { return Ok(json!({"itens":[{"id":"teste","nome":"Scanner de teste"}]})) } let r = crate::banco::externo::ps(LISTA, &json!({})).map_err(|e| anyhow!("o Windows não listou os scanners: {e}"))?; return Ok(json!({"itens":r["itens"].as_array().cloned().unwrap_or_default()})) }
        let dpi = a["dpi"].as_i64().unwrap_or(300); if !(75..=1200).contains(&dpi) { bail!("a resolução vai de 75 a 1200") } let modo = match a["cor"].as_str().unwrap_or("cor") { "cor" => 1, "cinza" => 2, "texto" => 4, x => bail!("cor desconhecida: {x}") }; let id = a["id"].as_str().filter(|x| !x.is_empty()).ok_or_else(|| anyhow!("escolha o scanner"))?;
        if let Some(p) = falso { let (u, _, _) = k::imagem_de(&p.to_string_lossy())?; return Ok(json!({"paginas":vec![u; if a["alimentador"] == true { 2 } else { 1 }],"pedido":{"dpi":dpi,"modo":modo}})) } if c.headless { bail!("digitalizar só funciona com a janela aberta") }
        crate::banco::externo::ps_ate(LE, &json!({"id":id,"dpi":dpi,"modo":modo,"alimentador":a["alimentador"] == true}), 1200)
    })
}
#[cfg(test)]
mod testes { #[test] fn scanner_lista_sem_erro() { let c = so_core::Ctx { dir: std::env::temp_dir(), headless: true }; let r = (super::comando().run)(&c, &serde_json::json!({"acao":"lista"})).unwrap(); assert!(r["itens"].is_array(), "{r}"); assert!((super::comando().run)(&c, &serde_json::json!({"acao":"digitaliza","id":"x"})).is_err()); } }
