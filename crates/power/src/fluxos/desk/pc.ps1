# Ajudante dos fluxos de desktop: lê um pedido JSON por linha e responde uma linha. Os dados nunca viram código.
param([string]$cs)
$ErrorActionPreference = 'Stop'; [Console]::InputEncoding = New-Object Text.UTF8Encoding $false; [Console]::OutputEncoding = New-Object Text.UTF8Encoding $false
Add-Type -AssemblyName System.Windows.Forms, System.Drawing, UIAutomationClient, UIAutomationTypes, WindowsBase
Add-Type -Path $cs -ReferencedAssemblies System.Windows.Forms, System.Drawing, System.Core, UIAutomationClient, UIAutomationTypes, WindowsBase
[void][W]::SetProcessDPIAware()
function Quebra($c, $m) { throw (New-Object Falha $c, $m) }
function Grava($b, $p) {
  if ($p.para -eq 'area') { [Windows.Forms.Clipboard]::SetImage($b); $b.Dispose(); return $null }
  $f = @{ bmp = 'Bmp'; emf = 'Emf'; exif = 'Exif'; gif = 'Gif'; jpg = 'Jpeg'; png = 'Png'; tiff = 'Tiff'; wmf = 'Wmf' }[[string]$p.formato]; if (!$f) { $f = 'Png' }
  $b.Save($p.arquivo, [Drawing.Imaging.ImageFormat]::$f); $b.Dispose(); $p.arquivo
}
function Area($p) { # região da tela ou da janela em que procurar
  if ($p.onde -eq 'janela') { $h = if ($p.janela) { [W]::JanelaJa($p.janela) } else { [W]::GetForegroundWindow() }; $d = [W]::Dados($h); return @($d.X, $d.Y, $d.Width, $d.Height) }
  if ($p.onde -eq 'regiao') { return @([int]$p.x1, [int]$p.y1, ([int]$p.x2 - [int]$p.x1), ([int]$p.y2 - [int]$p.y1)) }
  $v = [Windows.Forms.SystemInformation]::VirtualScreen; @($v.X, $v.Y, $v.Width, $v.Height)
}
function Espera-Async($op, $t) { $m = [WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' } | Select-Object -First 1; $k = $m.MakeGenericMethod($t).Invoke($null, @($op)); if (!$k.Wait(60000)) { Quebra 'ocr' 'o reconhecimento demorou demais' }; $k.Result }
function Ocr($arq, $idioma) {
  Add-Type -AssemblyName System.Runtime.WindowsRuntime; [void][Windows.Media.Ocr.OcrEngine, Windows.Foundation, ContentType = WindowsRuntime]; [void][Windows.Graphics.Imaging.BitmapDecoder, Windows.Foundation, ContentType = WindowsRuntime]; [void][Windows.Storage.StorageFile, Windows.Storage, ContentType = WindowsRuntime]
  $m = if ($idioma) { [Windows.Media.Ocr.OcrEngine]::TryCreateFromLanguage((New-Object Windows.Globalization.Language $idioma)) } else { [Windows.Media.Ocr.OcrEngine]::TryCreateFromUserProfileLanguages() }; if (!$m) { Quebra 'ocr' "o Windows não tem o reconhecimento de texto para o idioma $idioma" }
  $a = Espera-Async ([Windows.Storage.StorageFile]::GetFileFromPathAsync($arq)) ([Windows.Storage.StorageFile]); $s = Espera-Async ($a.OpenAsync([Windows.Storage.FileAccessMode]::Read)) ([Windows.Storage.Streams.IRandomAccessStream])
  try { $d = Espera-Async ([Windows.Graphics.Imaging.BitmapDecoder]::CreateAsync($s)) ([Windows.Graphics.Imaging.BitmapDecoder]); $b = Espera-Async ($d.GetSoftwareBitmapAsync()) ([Windows.Graphics.Imaging.SoftwareBitmap]); $r = Espera-Async ($m.RecognizeAsync($b)) ([Windows.Media.Ocr.OcrResult]) } finally { $s.Dispose() }
  @($r.Lines | ForEach-Object { $w = @($_.Words); $x = ($w | ForEach-Object { $_.BoundingRect.X } | Measure-Object -Minimum).Minimum; $y = ($w | ForEach-Object { $_.BoundingRect.Y } | Measure-Object -Minimum).Minimum; $x2 = ($w | ForEach-Object { $_.BoundingRect.X + $_.BoundingRect.Width } | Measure-Object -Maximum).Maximum; $y2 = ($w | ForEach-Object { $_.BoundingRect.Y + $_.BoundingRect.Height } | Measure-Object -Maximum).Maximum; @{ texto = $_.Text; caixa = @([int]$x, [int]$y, [int]($x2 - $x), [int]($y2 - $y)) } })
}
function OcrTela($p) { $a = Area $p; $t = Join-Path $p.temp ('ocr' + [Guid]::NewGuid().ToString('N') + '.png'); $b = [W]::Foto($a[0], $a[1], $a[2], $a[3]); try { $b.Save($t) } finally { $b.Dispose() }; try { $l = Ocr $t $p.idioma } finally { Remove-Item -LiteralPath $t -ErrorAction SilentlyContinue }; foreach ($i in $l) { $i.caixa[0] += $a[0]; $i.caixa[1] += $a[1] }; $l }
function Serv($n) { $s = Get-Service | Where-Object { $_.Name -eq $n -or $_.DisplayName -eq $n } | Select-Object -First 1; $s }
function ServJa($n) { $s = Serv $n; if (!$s) { Quebra 'servico' "serviço não encontrado: $n" }; $s }
function Proc($p) { @(Get-Process | Where-Object { ($p.por -eq 'id' -and $_.Id -eq [int]$p.id) -or ($p.por -ne 'id' -and ($_.ProcessName -eq ($p.nome -replace '\.exe$', ''))) } | Where-Object { !$p.usuario -or (Get-CimInstance Win32_Process -Filter "ProcessId=$($_.Id)" | Invoke-CimMethod -MethodName GetOwner).User -eq $p.usuario }) }
function Chama($o, $n, $a) { , $o.GetType().InvokeMember($n, 'InvokeMethod', $null, $o, [object[]]@($a)) }
function Le($o, $n) { $o.GetType().InvokeMember($n, 'GetProperty', $null, $o, $null) }
function Poe($o, $n, $v) { [void]$o.GetType().InvokeMember($n, 'SetProperty', $null, $o, [object[]]@($v)) }
function SapMotor { try { $r = [Runtime.InteropServices.Marshal]::BindToMoniker('SAPGUI'); $e = $r.GetType().InvokeMember('GetScriptingEngine', 'InvokeMethod', $null, $r, $null) } catch { Quebra 'sap' 'o SAP GUI não está aberto ou o script está desligado nas opções dele' }; if (!$e) { Quebra 'sap' 'o script do SAP GUI está desligado' }; $e }
function SapFilhos($o) { $c = Le $o 'Children'; for ($i = 0; $i -lt (Le $c 'Count'); $i++) { $c.GetType().InvokeMember('ElementAt', 'InvokeMethod', $null, $c, [object[]]@($i)) } }
function SapAcha($s, $id) { try { $e = $s.GetType().InvokeMember('FindById', 'InvokeMethod', $null, $s, [object[]]@($id, $false)) } catch { $e = $null }; if (!$e) { Quebra 'sap' "elemento não encontrado: $id" }; $e }
function SapConfere($s) { $b = $s.GetType().InvokeMember('FindById', 'InvokeMethod', $null, $s, [object[]]@('wnd[0]/sbar', $false)); if ($b -and (Le $b 'MessageType') -in 'E', 'A') { Quebra 'sap' (Le $b 'Text') } }
function Sap($p) {
  if ($p.ordem -eq 'abre') {
    $m = $null; try { $m = SapMotor } catch { if (!$p.programa) { throw }; Start-Process -FilePath $p.programa; $z = [DateTime]::Now.AddSeconds(60); while (!$m) { Start-Sleep -Milliseconds 500; try { $m = SapMotor } catch { if ([DateTime]::Now -gt $z) { throw } } } }
    $c = $m.GetType().InvokeMember('OpenConnection', 'InvokeMethod', $null, $m, [object[]]@($p.sistema, $true)); $s = @(SapFilhos $c)[0]; if (!$s) { Quebra 'sap' 'a conexão não abriu sessão' }
    if ($p.usuario) { if ($p.cliente) { Poe (SapAcha $s 'wnd[0]/usr/txtRSYST-MANDT') 'Text' $p.cliente }; Poe (SapAcha $s 'wnd[0]/usr/txtRSYST-BNAME') 'Text' $p.usuario; Poe (SapAcha $s 'wnd[0]/usr/pwdRSYST-BCODE') 'Text' ([string]$p.senha); if ($p.idioma) { Poe (SapAcha $s 'wnd[0]/usr/txtRSYST-LANGU') 'Text' $p.idioma }; [void](Chama (SapAcha $s 'wnd[0]') 'SendVKey' 0); SapConfere $s }
    return @{ id = (Le $s 'Id'); tipo = 'sap' }
  }
  $m = SapMotor
  if ($p.ordem -eq 'anexa') { foreach ($c in (SapFilhos $m)) { foreach ($s in (SapFilhos $c)) { $i = Le $s 'Info'; if ((!$p.sistema -or (Le $i 'SystemName') -eq $p.sistema) -and (!$p.cliente -or (Le $i 'Client') -eq $p.cliente) -and (!$p.usuario -or (Le $i 'User') -eq $p.usuario) -and (!$p.transacao -or (Le $i 'Transaction') -eq $p.transacao)) { return @{ id = (Le $s 'Id'); tipo = 'sap' } } } }; Quebra 'sap' 'nenhuma sessão aberta combina' }
  $s = SapAcha $m $p.id
  switch ($p.ordem) {
    'nova' { $c = Le $s 'Parent'; $a = @(SapFilhos $c | ForEach-Object { Le $_ 'Id' }); [void](Chama $s 'CreateSession' @()); $z = [DateTime]::Now.AddSeconds(30); while ($true) { $n = @(SapFilhos $c | ForEach-Object { Le $_ 'Id' } | Where-Object { $_ -notin $a }); if ($n) { return @{ id = $n[0]; tipo = 'sap' } }; if ([DateTime]::Now -gt $z) { Quebra 'sap' 'o SAP não abriu outra sessão' }; Start-Sleep -Milliseconds 300 } }
    'transacao' { Poe (SapAcha $s 'wnd[0]/tbar[0]/okcd') 'Text' ($(if ($p.nova) { '/o' } else { '/n' }) + $p.transacao); [void](Chama (SapAcha $s 'wnd[0]') 'SendVKey' 0); SapConfere $s }
    'encerra' { [void](Chama $s 'EndTransaction' @()) }
    'menu' { $o = SapAcha $s 'wnd[0]/mbar'; foreach ($n in $p.caminho) { $o = SapFilhos $o | Where-Object { ((Le $_ 'Text') -replace '&', '') -eq $n } | Select-Object -First 1; if (!$o) { Quebra 'sap' "item de menu não encontrado: $n" } }; [void](Chama $o 'Select' @()); SapConfere $s }
    'navega' { $t = SapAcha $s 'wnd[0]/usr/cntlIMAGE_CONTAINER/shellcont/shell/shellcont[0]/shell'; $k = @(Chama $t 'GetNodesCol' @())[0]; $a = $null; $f = 0; foreach ($n in $p.caminho) { $f++; $achou = $null; $ks = if ($a) { Chama $t 'GetSubNodesCol' $a } else { $k }; for ($i = 0; $i -lt (Le $ks 'Count'); $i++) { $q = $ks.GetType().InvokeMember('ElementAt', 'InvokeMethod', $null, $ks, [object[]]@($i)); if ((Chama $t 'GetNodeTextByKey' $q)[0] -eq $n) { $achou = $q; break } }; if (!$achou) { Quebra 'sap' "item não encontrado: $n" }; $a = $achou; if ($f -lt @($p.caminho).Count) { [void](Chama $t 'ExpandNode' $a) } else { [void](Chama $t 'DoubleClickNode' $a) } }; SapConfere $s }
    'clica' { $e = SapAcha $s $p.elemento; $t = Le $e 'Type'; if ($p.clique -eq 'direito') { [void](Chama $e 'ShowContextMenu' @()) } elseif ($p.clique -eq 'duplo') { [void](Chama $e 'SetFocus' @()); [void](Chama (SapAcha $s 'wnd[0]') 'SendVKey' 2) } elseif ($t -eq 'GuiButton') { [void](Chama $e 'Press' @()) } elseif ($t -in 'GuiTab', 'GuiRadioButton', 'GuiMenu') { [void](Chama $e 'Select' @()) } elseif ($t -eq 'GuiCheckBox') { Poe $e 'Selected' (!(Le $e 'Selected')) } else { [void](Chama $e 'SetFocus' @()) }; SapConfere $s }
    'preenche' { $e = SapAcha $s $p.elemento; if ((Le $e 'Type') -eq 'GuiComboBox') { Poe $e 'Value' $p.texto } else { Poe $e 'Text' ([string]$p.texto) } }
    'detalhe' { $e = SapAcha $s $p.elemento; if ($p.atributo -eq 'tabela') { $cs = Le $e 'ColumnOrder'; $n = for ($i = 0; $i -lt (Le $cs 'Count'); $i++) { $cs.GetType().InvokeMember('ElementAt', 'InvokeMethod', $null, $cs, [object[]]@($i)) }; $l = for ($r = 0; $r -lt (Le $e 'RowCount'); $r++) { , @($n | ForEach-Object { (Chama $e 'GetCellValue' @($r, $_))[0] }) }; @{ colunas = @($n); linhas = @($l) } } else { Le $e @{ texto = 'Text'; tipo = 'Type'; nome = 'Name'; dica = 'Tooltip'; editavel = 'Changeable'; selecionado = 'Selected' }[[string]$p.atributo] } }
    'fecha' { [void](Chama (Le $s 'Parent') 'CloseConnection' @()) }
  }
}
function AccMacro($p) {
  try { $a = New-Object -ComObject Access.Application } catch { Quebra 'macro' 'o Microsoft Access não está instalado neste computador' }
  try { $a.Visible = $false; $a.AutomationSecurity = 1; if ($p.senha) { $a.OpenCurrentDatabase($p.arquivo, $false, $p.senha) } else { $a.OpenCurrentDatabase($p.arquivo) }; if ($p.tipo -eq 'macro') { $a.DoCmd.RunMacro($p.nome); '' } else { [string]$a.GetType().InvokeMember('Run', 'InvokeMethod', $null, $a, [object[]](@($p.nome) + @($p.parametros))) } } catch { Quebra 'macro' $_.Exception.GetBaseException().Message } finally { try { $a.Quit(2) } catch {}; [void][Runtime.InteropServices.Marshal]::ReleaseComObject($a) }
}
function Faz($p) {
  switch ($p.acao) {
    'oi' { $PSVersionTable.PSVersion.ToString() }
    'cria_atalho' {
      $d = $p.pasta; if (!$d) { $d = [Environment]::GetFolderPath('Desktop') }; if (![IO.Directory]::Exists($d)) { Quebra 'arquivo' "a pasta não existe: $d" }; $q = [IO.Path]::Combine($d, "$($p.nome).lnk")
      $w = New-Object -ComObject WScript.Shell; $k = $w.CreateShortcut($q); $k.TargetPath = $p.exe; $k.Arguments = $p.args; $k.Description = $p.descricao; $k.WorkingDirectory = [IO.Path]::GetDirectoryName($p.exe); if ($p.tecla) { $k.Hotkey = $p.tecla }; $k.Save(); @{ arquivo = $q; tecla = $k.Hotkey }
    }
    'diagnostico' {
      $u = $false; $ue = ''; try { $u = $null -ne [Windows.Automation.AutomationElement]::RootElement.Current.ClassName; $ue = 'respondendo' } catch { $ue = $_.Exception.Message }
      $o = ''; try { [void][Windows.Media.Ocr.OcrEngine, Windows.Foundation, ContentType = WindowsRuntime]; $o = ([Windows.Media.Ocr.OcrEngine]::AvailableRecognizerLanguages | ForEach-Object { $_.DisplayName }) -join ', ' } catch { }
      $cs = [IO.Path]::Combine([Runtime.InteropServices.RuntimeEnvironment]::GetRuntimeDirectory(), 'csc.exe'); $id = New-Object Security.Principal.WindowsPrincipal ([Security.Principal.WindowsIdentity]::GetCurrent())
      @{ uia = $u; uia_erro = $ue; ocr = [bool]$o; ocr_idiomas = $o; csc = [IO.File]::Exists($cs); csc_caminho = $cs; interativa = [Environment]::UserInteractive; sessao = [Diagnostics.Process]::GetCurrentProcess().SessionId; admin = $id.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator) }
    }
    # processos, programas e ambiente
    'proc_ha' { [bool](Proc $p) }
    'proc_mata' { $l = Proc $p; if (!$l) { Quebra 'processo' 'processo não encontrado' }; $l | Stop-Process -Force; $l.Count }
    'app' {
      $i = New-Object Diagnostics.ProcessStartInfo $p.programa; $i.Arguments = [string]$p.argumentos; if ($p.pasta) { $i.WorkingDirectory = $p.pasta }; $i.WindowStyle = @{ normal = 'Normal'; oculta = 'Hidden'; minimizada = 'Minimized'; maximizada = 'Maximized' }[[string]$p.estilo]; $i.UseShellExecute = $true
      try { $x = [Diagnostics.Process]::Start($i) } catch { Quebra 'nao_encontrado' "não consegui abrir: $($_.Exception.InnerException.Message)" }; if (!$x) { return @{ id = 0; codigo = $null } }
      if ($p.depois -eq 'carregar') { try { [void]$x.WaitForInputIdle([int]([double]$p.limite * 1000)) } catch { } } $script:apps[$x.Id] = $x; @{ id = $x.Id; codigo = $null }
    }
    'app_fim' { $x = $script:apps[[int]$p.id]; if (!$x -or $x.HasExited) { @{ rodando = $false; codigo = $(if ($x) { $x.ExitCode }) } } else { @{ rodando = $true } } }
    'ping' { $r = (New-Object Net.NetworkInformation.Ping).Send($p.servidor, [int]$p.limite); @{ status = [string]$r.Status; tempo = $r.RoundtripTime } }
    'amb_define' { [Environment]::SetEnvironmentVariable($p.nome, $p.valor, $(if ($p.escopo -eq 'sistema') { 'Machine' } else { 'User' })) }
    'amb_obtem' { $v = if ($p.escopo -eq 'todos') { $a = [Environment]::GetEnvironmentVariable($p.nome, 'User'); if ($null -eq $a) { $a = [Environment]::GetEnvironmentVariable($p.nome, 'Machine') }; if ($null -eq $a) { $a = [Environment]::GetEnvironmentVariable($p.nome) }; $a } else { [Environment]::GetEnvironmentVariable($p.nome, $(if ($p.escopo -eq 'sistema') { 'Machine' } else { 'User' })) }; if ($null -eq $v) { Quebra 'falhou' "a variável de ambiente não existe: $($p.nome)" }; $v }
    'amb_tira' { [Environment]::SetEnvironmentVariable($p.nome, $null, $(if ($p.escopo -eq 'sistema') { 'Machine' } else { 'User' })) }
    # estação de trabalho
    'imprime' { Start-Process -FilePath $p.arquivo -Verb Print -WindowStyle Hidden }
    'imp_padrao' { $i = Get-CimInstance Win32_Printer -Filter 'Default=TRUE' | Select-Object -First 1; if (!$i) { Quebra 'impressora' 'não há impressora padrão' }; $i.Name }
    'imp_define' { $i = Get-CimInstance Win32_Printer | Where-Object { $_.Name -eq $p.nome } | Select-Object -First 1; if (!$i) { Quebra 'impressora' "impressora não encontrada: $($p.nome)" }; [void]($i | Invoke-CimMethod -MethodName SetDefaultPrinter) }
    'mesa' { $s = New-Object -ComObject Shell.Application; if ($p.modo -eq 'restaurar') { $s.UndoMinimizeALL() } else { $s.MinimizeAll() } }
    'bloqueia' { if (![W]::LockWorkStation()) { Quebra 'falhou' 'o Windows não deixou bloquear' } }
    'som' { if ($p.origem -eq 'arquivo') { (New-Object Media.SoundPlayer $p.arquivo).PlaySync() } else { [Media.SystemSounds]::($p.som).Play(); Start-Sleep -Milliseconds 700 } }
    'lixeira' { $r = [W]::SHEmptyRecycleBin([IntPtr]::Zero, $null, 7); if ($r -ne 0 -and $r -ne -2147418113) { Quebra 'falhou' 'não consegui esvaziar a lixeira' } }
    'captura' { $b = switch ($p.tela) { 'principal' { $s = [Windows.Forms.Screen]::PrimaryScreen.Bounds; [W]::Foto($s.X, $s.Y, $s.Width, $s.Height) } 'escolhida' { $l = [Windows.Forms.Screen]::AllScreens; $n = [int]$p.numero; if ($n -lt 1 -or $n -gt $l.Count) { Quebra 'falhou' "não existe a tela $n" }; $s = $l[$n - 1].Bounds; [W]::Foto($s.X, $s.Y, $s.Width, $s.Height) } 'frente' { [W]::FotoJanela([W]::GetForegroundWindow()) } 'janela' { [W]::FotoJanela([W]::JanelaJa($p.janela)) } default { $s = [Windows.Forms.SystemInformation]::VirtualScreen; [W]::Foto($s.X, $s.Y, $s.Width, $s.Height) } }; Grava $b $p }
    'protetor' { $k = 'HKCU:\Control Panel\Desktop'; switch ($p.modo) { 'habilitar' { [void][W]::SystemParametersInfo(17, 1, [IntPtr]::Zero, 3) } 'desabilitar' { [void][W]::SystemParametersInfo(17, 0, [IntPtr]::Zero, 3) } 'iniciar' { [void][W]::PostMessage([IntPtr]0xFFFF, 0x112, [IntPtr]0xF140, [IntPtr]::Zero) } 'parar' { Get-Process | Where-Object { $_.Path -like '*.scr' } | Stop-Process -Force } } }
    'resolucao' { $l = [Windows.Forms.Screen]::AllScreens; $n = [Math]::Max(1, [int]$p.numero); if ($n -gt $l.Count) { Quebra 'falhou' "não existe a tela $n" }; $m = [W]::Modo($l[$n - 1].DeviceName, -1); @{ largura = $m.w; altura = $m.h; bits = $m.bits; frequencia = $m.freq } }
    'resolucao_define' { $l = [Windows.Forms.Screen]::AllScreens; $n = [Math]::Max(1, [int]$p.numero); if ($n -gt $l.Count) { Quebra 'falhou' "não existe a tela $n" }; $m = [W]::Modo($l[$n - 1].DeviceName, -1); $m.w = [int]$p.largura; $m.h = [int]$p.altura; $m.fields = 0x180000; if ($p.bits) { $m.bits = [int]$p.bits; $m.fields = $m.fields -bor 0x40000 }; if ($p.frequencia) { $m.freq = [int]$p.frequencia; $m.fields = $m.fields -bor 0x400000 }; $r = [W]::ChangeDisplaySettingsEx($l[$n - 1].DeviceName, [ref]$m, [IntPtr]::Zero, 1, [IntPtr]::Zero); if ($r -ne 0) { Quebra 'falhou' 'a tela não aceita essa resolução' } }
    'sessao' { $a = switch ($p.modo) { 'sair' { '/l' } 'desligar' { '/s' } 'reiniciar' { '/r' } default { '' } }; if ($p.modo -eq 'suspender' -or $p.modo -eq 'hibernar') { [void][Windows.Forms.Application]::SetSuspendState($(if ($p.modo -eq 'hibernar') { 'Hibernate' } else { 'Suspend' }), [bool]$p.forcar, $false); return }; $l = @($a); if ($a -ne '/l') { $l += '/t', '0' }; if ($p.forcar) { $l += '/f' }; $x = Start-Process shutdown.exe -ArgumentList $l -WindowStyle Hidden -PassThru -Wait; if ($x.ExitCode -ne 0) { Quebra 'falhou' 'o Windows recusou o pedido' } }
    # serviços
    'serv' { $s = Serv $p.nome; if ($s) { @{ existe = $true; estado = [string]$s.Status } } else { @{ existe = $false; estado = '' } } }
    'serv_faz' { $s = ServJa $p.nome; try { switch ($p.modo) { 'iniciar' { if ($s.Status -eq 'Running') { Quebra 'servico' 'o serviço já está em execução' }; $s.Start(); $s.WaitForStatus('Running', '00:00:30') } 'parar' { if ($s.Status -eq 'Stopped') { Quebra 'servico' 'o serviço já está parado' }; $s.Stop(); $s.WaitForStatus('Stopped', '00:00:30') } 'pausar' { $s.Pause(); $s.WaitForStatus('Paused', '00:00:30') } 'retomar' { $s.Continue(); $s.WaitForStatus('Running', '00:00:30') } } } catch [Management.Automation.MethodInvocationException] { Quebra 'servico' "o Windows recusou: $($_.Exception.GetBaseException().Message)" } }
    # janelas
    'jan_lista' { @([W]::Janelas($false) | ForEach-Object { $d = [W]::Dados($_); $d.seletor = [W]::Seletor($_, $null); $d }) }
    'jan_ha' { $h = [W]::Janela($p.janela, $true); @{ aberta = ($h -ne [IntPtr]::Zero); foco = ($h -ne [IntPtr]::Zero -and $h -eq [W]::GetForegroundWindow()) } }
    'jan' { [W]::Dados($(if ($p.janela) { [W]::JanelaJa($p.janela) } else { [W]::GetForegroundWindow() })) }
    'jan_texto' { [W]::Texto([Windows.Automation.AutomationElement]::FromHandle([W]::JanelaJa($p.janela))) }
    'jan_foca' { [W]::Frente([W]::JanelaJa($p.janela)) }
    'jan_estado' { [void][W]::ShowWindow([W]::JanelaJa($p.janela), @{ restaurada = 9; maximizada = 3; minimizada = 6 }[[string]$p.estado]) }
    'jan_visivel' { [void][W]::ShowWindow([W]::JanelaJa($p.janela), $(if ($p.visivel -eq 'ocultar') { 0 } else { 5 })) }
    'jan_move' { if (![W]::SetWindowPos([W]::JanelaJa($p.janela), [IntPtr]::Zero, [int]$p.x, [int]$p.y, 0, 0, 0x15)) { Quebra 'janela' 'não consegui mover a janela' } }
    'jan_tamanho' { if (![W]::SetWindowPos([W]::JanelaJa($p.janela), [IntPtr]::Zero, 0, 0, [int]$p.largura, [int]$p.altura, 0x16)) { Quebra 'janela' 'não consegui mudar o tamanho da janela' } }
    'jan_fecha' { [void][W]::PostMessage([W]::JanelaJa($p.janela), 0x10, [IntPtr]::Zero, [IntPtr]::Zero) }
    'jan_arvore' { @([W]::Arvore([string]$p.janela, 1500)) }
    'sob_mouse' { [W]::SobMouse() }
    # elementos
    'el_ha' { $e = [W]::Elem($p.elemento); if (!$e) { @{ existe = $false } } else { @{ existe = $true; ativo = $e.Current.IsEnabled; marcado = $(try { [W]::Detalhe($e, 'marcado') } catch { $null }) } } }
    'el_texto_ha' { $h = [W]::Janela($p.janela, $true); if ($h -eq [IntPtr]::Zero) { $false } else { [W]::Texto([Windows.Automation.AutomationElement]::FromHandle($h)).IndexOf($p.texto, [StringComparison]::OrdinalIgnoreCase) -ge 0 } }
    'el_conta' {
      $n = 0; if ($p.elemento -match ':eq\(\d+\)\s*$') { if ([W]::Elem($p.elemento)) { $n = 1 } } else { while ($n -lt 50 -and [W]::Elem("$($p.elemento):eq($n)")) { $n++ } }
      if ($n -gt 0) { Add-Type -AssemblyName System.Windows.Forms, System.Drawing; $r = [W]::Elem($p.elemento).Current.BoundingRectangle; if (!$r.IsEmpty) { $q = New-Object Drawing.Rectangle ([int]$r.X), ([int]$r.Y), ([int]$r.Width), ([int]$r.Height); for ($i = 0; $i -lt 6; $i++) { [Windows.Forms.ControlPaint]::DrawReversibleFrame($q, [Drawing.Color]::Red, 'Thick'); Start-Sleep -Milliseconds 180 } } }
      $n
    }
    'el_detalhe' { [W]::Detalhe([W]::ElemJa($p.elemento), $p.atributo) }
    'el_marcados' { , @([W]::Marcados([W]::ElemJa($p.elemento), [bool]$p.radio)) }
    'el_dados' { , [W]::Dados([W]::ElemJa($p.elemento), $p.modo) }
    'el_foca' { [W]::Foco([W]::ElemJa($p.elemento)) }
    'el_preenche' { [W]::Preenche([W]::ElemJa($p.elemento), [string]$p.texto, [bool]$p.acrescenta, [bool]$p.teclas) }
    'el_aciona' { [W]::Aciona([W]::ElemJa($p.elemento)) }
    'el_marca' { [W]::Marcar([W]::ElemJa($p.elemento), [bool]$p.marcado) }
    'el_lista' { , @([W]::Lista([W]::ElemJa($p.elemento), $p.modo, [string[]]@($p.nomes), [int[]]@($p.indices), [bool]$p.regex)) }
    'el_arvore' { [W]::Arvore([W]::ElemJa($p.elemento), [bool]$p.abrir) }
    'el_menu' { [W]::Menu([Windows.Automation.AutomationElement]::FromHandle([W]::JanelaJa($p.janela)), [string[]]@($p.caminho)) }
    'el_foto' { $r = [W]::ElemJa($p.elemento).Current.BoundingRectangle; Grava ([W]::Foto([int]$r.X, [int]$r.Y, [int]$r.Width, [int]$r.Height)) $p }
    'el_mouse' { $r = [W]::ElemJa($p.elemento).Current.BoundingRectangle; $x = $r.X + $r.Width * $p.fx + [int]$p.dx; $y = $r.Y + $r.Height * $p.fy + [int]$p.dy; [W]::Mover([int]$x, [int]$y, 'nada'); if ($p.clique -ne 'nenhum') { Start-Sleep -Milliseconds 60; [W]::Clica($p.clique) } }
    'el_arrasta' { $a = [W]::ElemJa($p.elemento).Current.BoundingRectangle; $b = [W]::ElemJa($p.destino).Current.BoundingRectangle; [W]::Mover([int]($a.X + $a.Width / 2 + $p.dx), [int]($a.Y + $a.Height / 2 + $p.dy), 'nada'); [W]::Clica('esq_aperta'); Start-Sleep -Milliseconds 120; [W]::Mover([int]($b.X + $b.Width / 2 + $p.dx2), [int]($b.Y + $b.Height / 2 + $p.dy2), 'media'); Start-Sleep -Milliseconds 120; [W]::Clica('esq_solta') }
    # imagem e texto na tela
    'quadro' { $s = [Windows.Forms.SystemInformation]::VirtualScreen; [W]::Quadro($s.X, $s.Y, $s.Width, $s.Height) }
    'el_evento' { [W]::Evento([string]$p.elemento, [string]$p.evento, [string]$p.botao, [string]$p.tecla, [string]$p.mods, [int]$p.ms) }
    'imagem' { $a = Area $p; $t = [W]::Foto($a[0], $a[1], $a[2], $a[3]); $i = New-Object Drawing.Bitmap $p.imagem; try { , @([W]::Acha($t, $i, [int]$p.tolerancia, [string]$p.algoritmo) | ForEach-Object { , @(($_[0] + $a[0]), ($_[1] + $a[1]), $_[2], $_[3]) }) } finally { $t.Dispose(); $i.Dispose() } }
    'imagem_arquivo' { $t = New-Object Drawing.Bitmap $p.tela; $i = New-Object Drawing.Bitmap $p.imagem; try { , @([W]::Acha($t, $i, [int]$p.tolerancia, [string]$p.algoritmo)) } finally { $t.Dispose(); $i.Dispose() } }
    'foto_area' { $a = Area $p; $b = [W]::Foto($a[0], $a[1], $a[2], $a[3]); $b.Save($p.arquivo); $b.Dispose() }
    'ocr' { , @($(if ($p.arquivo) { Ocr $p.arquivo $p.idioma } else { OcrTela $p })) }
    'ocr_idiomas' { Add-Type -AssemblyName System.Runtime.WindowsRuntime; [void][Windows.Media.Ocr.OcrEngine, Windows.Foundation, ContentType = WindowsRuntime]; , @([Windows.Media.Ocr.OcrEngine]::AvailableRecognizerLanguages | ForEach-Object { $_.LanguageTag }) }
    # mouse, teclado e área de transferência
    'mouse_pos' { $q = New-Object W+PT; [void][W]::GetCursorPos([ref]$q); if ($p.frente) { $d = [W]::Dados([W]::GetForegroundWindow()); @{ x = $q.X - $d.X; y = $q.Y - $d.Y } } else { @{ x = $q.X; y = $q.Y } } }
    'mouse_move' { $x = [int]$p.x; $y = [int]$p.y; if ($p.relativo -eq 'janela') { $d = [W]::Dados([W]::GetForegroundWindow()); $x += $d.X; $y += $d.Y } elseif ($p.relativo -eq 'atual') { $q = New-Object W+PT; [void][W]::GetCursorPos([ref]$q); $x += $q.X; $y += $q.Y }; [W]::Mover($x, $y, [string]$p.velocidade) }
    'mouse_clica' { if ($p.espera) { Start-Sleep -Milliseconds ([int]$p.espera) }; [W]::Clica($p.clique) }
    'mouse_cursor' { [W]::Cursor($p.forma) }
    'teclas' { [void][W]::LeTeclas($p.teclas); if ($p.janela) { [W]::Frente([W]::JanelaJa($p.janela)); Start-Sleep -Milliseconds 150 }; if ($p.elemento) { [W]::Foco([W]::ElemJa($p.elemento)) }; if ($p.hardware) { [W]::TeclasHw($p.teclas, [int]$p.atraso) } else { [W]::Teclas($p.teclas, [int]$p.atraso) } }
    'teclas_confere' { [W]::LeTeclas($p.teclas).Count }
    'tecla' { foreach ($k in $p.teclas) { [W]::Segura($k, $p.modo -eq 'pressionar') } }
    'trava' { [W]::Trava($p.tecla, $p.modo -eq 'ligar') }
    'bloqueia_entrada' { if (![W]::BlockInput([bool]$p.bloquear) -and $p.bloquear) { Quebra 'acesso_negado' 'bloquear mouse e teclado só funciona com o SuperOffice aberto como administrador' } }
    'atalho' { [W]::Apertadas($p.teclas) }
    'teclado' { [uint32]$x = 0; $t = [W]::GetWindowThreadProcessId([W]::GetForegroundWindow(), [ref]$x); '{0:X8}' -f ([W]::GetKeyboardLayout($t).ToInt64() -band 0xFFFF) }
    'teclado_define' { $h = [W]::LoadKeyboardLayout($p.id, 1); if ($h -eq [IntPtr]::Zero) { Quebra 'falhou' 'teclado desconhecido' }; [void][W]::PostMessage([W]::GetForegroundWindow(), 0x50, [IntPtr]::Zero, $h) }
    'sap' { Sap $p }
    'acc_macro' { AccMacro $p }
    'area_le' { [string](Get-Clipboard -Raw) }
    'area_define' { Set-Clipboard -Value ([string]$p.texto) }
    'area_imagem' { $i = New-Object Drawing.Bitmap $p.arquivo; try { [Windows.Forms.Clipboard]::SetImage($i) } finally { $i.Dispose() } }
    'area_limpa' { [Windows.Forms.Clipboard]::Clear() }
    default { Quebra 'falhou' "pedido desconhecido: $($p.acao)" }
  }
}
$script:apps = @{}
[Console]::Out.WriteLine('{"pronto":true}')
while ($null -ne ($l = [Console]::In.ReadLine())) {
  if (!$l) { continue }
  try { $p = $l | ConvertFrom-Json; if ($p.prazo) { [W]::Espera = [double]$p.prazo }; $v = Faz $p; $o = @{ ok = $true; v = $v } } catch { $e = $_.Exception; while ($e.InnerException -and $e.GetType().Name -ne 'Falha') { $e = $e.InnerException }; $o = @{ ok = $false; cod = $(if ($e.GetType().Name -eq 'Falha') { $e.Cod } else { 'falhou' }); msg = $e.Message } }
  [Console]::Out.WriteLine(($o | ConvertTo-Json -Compress -Depth 8)); [Console]::Out.Flush()
}
