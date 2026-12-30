# Módulos de ações: compila, descreve, roda, assina e empacota. O pedido chega em JSON pela entrada padrão.
$ErrorActionPreference = 'Stop'; [Console]::InputEncoding = New-Object Text.UTF8Encoding $false; [Console]::OutputEncoding = New-Object Text.UTF8Encoding $false
function Diz($o) { [Console]::Out.WriteLine([string][char]1 + ($o | ConvertTo-Json -Compress -Depth 8)) }
function Entra($p) {
  $v = $p.valor; switch ($p.tipo) {
    'Int32' { [int]$v } 'Int64' { [long]$v } 'Double' { [double]$v } 'Decimal' { [decimal]$v } 'Boolean' { if ($v -is [string]) { $v -in 'true', 'True', '1' } else { [bool]$v } }
    'DateTime' { if ($v.data) { [datetime]$v.data } else { [datetime]$v } }
    'List' { $l = New-Object 'Collections.Generic.List[string]'; foreach ($i in @($v)) { $l.Add([string]$i) }; , $l }
    'DataTable' { $t = New-Object Data.DataTable; foreach ($c in $v.colunas) { [void]$t.Columns.Add([string]$c, [object]) }; foreach ($l in $v.linhas) { $r = $t.NewRow(); for ($i = 0; $i -lt $v.colunas.Count; $i++) { $r[$i] = if ($null -eq $l[$i]) { [DBNull]::Value } else { $l[$i].PSObject.BaseObject } }; $t.Rows.Add($r) }; , $t }
    'Object' { $v } default { [string]$v }
  }
}
function Sai($v) {
  if ($null -eq $v -or $v -is [DBNull]) { return $null }
  if ($v -is [Data.DataTable]) { $c = @($v.Columns | ForEach-Object { $_.ColumnName }); $l = New-Object Collections.ArrayList; foreach ($r in $v.Rows) { [void]$l.Add(@($r.ItemArray | ForEach-Object { if ($_ -is [DBNull]) { $null } else { $_ } })) }; return @{ colunas = $c; linhas = $l } }
  if ($v -is [datetime]) { return @{ data = $v.ToString('yyyy-MM-ddTHH:mm:ss') } }
  if ($v -is [Collections.IEnumerable] -and $v -isnot [string]) { return , @($v | ForEach-Object { $_ }) }
  $v
}
function Compila($fontes, $saida, $refs, $recursos) {
  $o = New-Object CodeDom.Compiler.CompilerParameters; $o.GenerateInMemory = $false; $o.OutputAssembly = $saida
  [void]$o.ReferencedAssemblies.AddRange([string[]](@('System.dll', 'System.Core.dll', 'System.Data.dll', 'System.Xml.dll', 'System.Xml.Linq.dll', 'System.Drawing.dll', 'System.Net.Http.dll', 'System.Windows.Forms.dll', 'Microsoft.CSharp.dll') + @($refs | Where-Object { $_ }))); foreach ($x in $recursos) { [void]$o.EmbeddedResources.Add($x) }
  $r = (New-Object Microsoft.CSharp.CSharpCodeProvider).CompileAssemblyFromFile($o, [string[]]$fontes)
  if ($r.Errors.HasErrors) { throw 'o codigo nao compila: ' + (@($r.Errors | Where-Object { !$_.IsWarning } | Select-Object -First 8 | ForEach-Object { "$([IO.Path]::GetFileName($_.FileName)), linha $($_.Line): $($_.ErrorText)" }) -join '; ') }
}
function Sdk { if (!(Test-Path -LiteralPath $e.sdk)) { $t = $e.sdk + '.' + $PID + '.dll'; Compila @($e.sdkcs) $t @() @(); try { [IO.File]::Move($t, $e.sdk) } catch { Remove-Item -LiteralPath $t -Force } }; $script:asdk = [Reflection.Assembly]::Load([IO.File]::ReadAllBytes($e.sdk)) }
$script:prontas = @{}
function Carrega($dl) {
  $script:ls = @(foreach ($d in $dl) { $x = [Reflection.Assembly]::Load([IO.File]::ReadAllBytes($d)); $script:prontas[$x.GetName().Name] = $x; $x })
}
function Atr($m, $n) { foreach ($a in $m.GetCustomAttributes($true)) { if ($a.GetType().Name -eq $n) { return $a } } }
function Acoes { foreach ($a in $script:ls) { try { $ts = $a.GetTypes() } catch [Reflection.ReflectionTypeLoadException] { $ts = @($_.Exception.Types | Where-Object { $_ }) }; foreach ($t in $ts) { if (!$t.IsAbstract) { $t } } } }
function Texto($t, $k) {
  foreach ($n in $t.Assembly.GetManifestResourceNames()) { if ($n -notlike '*.resources') { continue }; if (!$script:cache.ContainsKey($t.Assembly.FullName + $n)) { $h = @{}; $r = New-Object Resources.ResourceReader ($t.Assembly.GetManifestResourceStream($n)); foreach ($x in $r) { $h[[string]$x.Key] = $x.Value }; $r.Close(); $script:cache[$t.Assembly.FullName + $n] = $h } }
  foreach ($p in 'pt-BR', 'pt', '') { foreach ($n in $t.Assembly.GetManifestResourceNames()) { if ($n -notlike '*.resources') { continue }; $fala = $n -match '\.(pt-BR|pt)\.resources$'; if (($p -and $n -like "*.$p.resources") -or (!$p -and !$fala)) { $v = $script:cache[$t.Assembly.FullName + $n][$k]; if ($v) { return [string]$v } } } }
  $null
}
$script:cache = @{}
function Um($a) { foreach ($x in $a) { if ($x) { return [string]$x } }; '' }
function Propriedade($t, $id, $p, $n) {
  $a = Atr $p $n; if (!$a) { return }; $q = [Nullable]::GetUnderlyingType($p.PropertyType); if (!$q) { $q = $p.PropertyType }; $o = @{ nome = $p.Name; rotulo = Um @((Texto $t "$($id)_$($p.Name)_FriendlyName"), $a.FriendlyName, $p.Name); descricao = Um @((Texto $t "$($id)_$($p.Name)_Description"), $a.Description); ordem = $a.Order; tipo = $q.FullName }
  if ($n -eq 'InputArgumentAttribute') { $o.obrigatorio = [bool]$a.Required; $d = Atr $p 'DefaultValueAttribute'; if ($d) { $o.padrao = if ($d.Value -is [Enum]) { $d.Value.ToString() } else { $d.Value }; $o.obrigatorio = $false } }
  if ($q.IsEnum) { $o.tipo = 'enum'; $o.opcoes = @([Enum]::GetNames($q) | ForEach-Object { @{ value = $_; label = Um @((Texto $t "$($q.Name)_$($_)_FriendlyName"), (Texto $t "$($id)_$($p.Name)_$_"), $_) } }) }
  $o
}
function Descreve {
  $l = New-Object Collections.ArrayList; $base = $script:asdk.GetType('Microsoft.PowerPlatform.PowerAutomate.Desktop.Actions.SDK.ActionBase'); $sel = $script:asdk.GetType('Microsoft.PowerPlatform.PowerAutomate.Desktop.Actions.SDK.SeletorBase'); $ts = @(Acoes)
  foreach ($t in $ts) {
    if (!$base.IsAssignableFrom($t)) { continue }; $a = Atr $t 'ActionAttribute'; $id = if ($a -and $a.Id) { $a.Id } else { $t.Name }; $c = Atr $t 'ConditionActionAttribute'
    $ss = @(foreach ($s in $ts) { if ($sel.IsAssignableFrom($s) -and $s.BaseType.IsGenericType -and $s.BaseType.GetGenericArguments()[0] -eq $t) { $x = [Activator]::CreateInstance($s); @{ classe = $s.FullName; nome = Um @((Texto $t "$($x.Nome)_FriendlyName"), $x.Nome, $s.Name); descricao = Um @((Texto $t "$($x.Nome)_Description")); fixas = $x.Fixas; escondidas = @($x.Escondidas) } } })
    $ps = $t.GetProperties(); [void]$l.Add(@{ classe = $t.FullName; id = $id; nome = Um @((Texto $t "$($id)_FriendlyName"), $a.FriendlyName, $id); descricao = Um @((Texto $t "$($id)_Description"), $a.Description); categoria = Um @((Texto $t "Category_$($a.Category -replace '\.', '_')"), $a.Category); ordem = [int]$a.Order; condicional = if ($c) { $c.ResultPropertyName } else { $null }
      erros = @($t.GetCustomAttributes($true) | Where-Object { $_.GetType().Name -eq 'ThrowsAttribute' } | ForEach-Object { @{ value = $_.Name; label = Um @((Texto $t "$($id)_Error_$($_.Name)_FriendlyName"), (Texto $t "$($_.Name)_FriendlyName"), $_.FriendlyName, $_.Name) } })
      entradas = @($ps | ForEach-Object { Propriedade $t $id $_ 'InputArgumentAttribute' } | Sort-Object { $_.ordem }); saidas = @($ps | Where-Object { !$c -or $_.Name -ne $c.ResultPropertyName } | ForEach-Object { Propriedade $t $id $_ 'OutputArgumentAttribute' } | Sort-Object { $_.ordem }); seletores = $ss })
  }
  @($l)
}
function Vira($v, $t) {
  $q = [Nullable]::GetUnderlyingType($t); if ($q) { if ($null -eq $v -or "$v" -eq '') { return $null }; $t = $q }
  if ($t.IsEnum) { return [Enum]::Parse($t, [string]$v, $true) }; if ($t -eq [Data.DataTable]) { return , (Entra @{ tipo = 'DataTable'; valor = $v }) }; if ($t -eq [datetime]) { return Entra @{ tipo = 'DateTime'; valor = $v } }
  if ($t -eq [bool]) { return Entra @{ tipo = 'Boolean'; valor = $v } }; if ($t -eq [Security.SecureString]) { $s = New-Object Security.SecureString; foreach ($c in ([string]$v).ToCharArray()) { $s.AppendChar($c) }; return $s }
  if ($t.IsGenericType -and $t.GetGenericTypeDefinition() -eq [Collections.Generic.List`1]) { $l = [Activator]::CreateInstance($t); foreach ($i in @($v)) { [void]$l.Add((Vira $i $t.GetGenericArguments()[0])) }; return , $l }
  if ($t -eq [object]) { return $v }; if ($t -eq [string]) { return [string]$v }; [Convert]::ChangeType($v, $t, [Globalization.CultureInfo]::InvariantCulture)
}
function Certifica { New-Object Security.Cryptography.X509Certificates.X509Certificate2 ($e.pfx, $e.senha, 'Exportable') }
try {
  $linha = [Console]::In.ReadLine(); $e = $linha | ConvertFrom-Json
  # as DLLs do módulo pedem o SDK e umas às outras pelo nome
  $busca = [ResolveEventHandler] { param($s, $a) $n = (New-Object Reflection.AssemblyName $a.Name).Name; if ($n -eq $script:asdk.GetName().Name) { return $script:asdk }; $script:prontas[$n] }; if ($e.sdk) { Sdk; [AppDomain]::CurrentDomain.add_AssemblyResolve($busca) }
  switch ($e.faz) {
    'compila' {
      $rs = @(foreach ($x in $e.resx) { Add-Type -AssemblyName System.Windows.Forms; $f = $x -replace '\.resx$', '.resources'; $r = New-Object Resources.ResXResourceReader $x; $w = New-Object Resources.ResourceWriter $f; foreach ($i in $r) { $w.AddResource([string]$i.Key, [string]$i.Value) }; $w.Close(); $r.Close(); $f })
      Compila $e.fontes $e.saida (@($e.sdk) + @($e.refs)) $rs; Carrega (@($e.saida) + @($e.refs | Where-Object { $_ })); Diz @{ ok = $true; v = @(Descreve) }
    }
    'descreve' { Carrega $e.dlls; Diz @{ ok = $true; v = @(Descreve) } }
    'roda' {
      Carrega $e.dlls; $t = $null; foreach ($a in $script:ls) { if (!$t) { $t = $a.GetType($e.classe) } }; if (!$t) { throw "a acao $($e.classe) nao esta no modulo" }; $o = [Activator]::CreateInstance($t)
      foreach ($q in $t.GetProperties()) { $x = Atr $q 'DefaultValueAttribute'; if ($x -and $q.CanWrite) { $q.SetValue($o, $x.Value, $null) } }
      foreach ($p in $e.entradas) { $q = $t.GetProperty($p.nome); if ($q) { $q.SetValue($o, (Vira $p.valor $q.PropertyType), $null) } }
      try { [void]$t.GetMethod('Execute').Invoke($o, @([Activator]::CreateInstance($script:asdk.GetType('Microsoft.PowerPlatform.PowerAutomate.Desktop.Actions.SDK.ActionContext')))) } catch { $x = $_.Exception; while ($x.InnerException -and $x.GetType().Name -ne 'ActionException') { $x = $x.InnerException }; Diz @{ ok = $false; erro = $x.Message; cod = if ($x.ErrorName) { $x.ErrorName } else { $null } }; exit }
      $f = @{}; foreach ($n in $e.saidas) { $f[$n] = Sai ($t.GetProperty($n).GetValue($o, $null)) }; Diz @{ ok = $true; v = $f }
    }
    'certificado' { $k = [Security.Cryptography.RSA]::Create(2048); $r = New-Object Security.Cryptography.X509Certificates.CertificateRequest ("CN=" + ($e.nome -replace '[,+"\\<>;=]', ' ')), $k, ([Security.Cryptography.HashAlgorithmName]::SHA256), ([Security.Cryptography.RSASignaturePadding]::Pkcs1); $u = New-Object Security.Cryptography.OidCollection; [void]$u.Add((New-Object Security.Cryptography.Oid '1.3.6.1.5.5.7.3.3')); $r.CertificateExtensions.Add((New-Object Security.Cryptography.X509Certificates.X509EnhancedKeyUsageExtension $u, $false)); $r.CertificateExtensions.Add((New-Object Security.Cryptography.X509Certificates.X509KeyUsageExtension ([Security.Cryptography.X509Certificates.X509KeyUsageFlags]::DigitalSignature), $true)); $c = $r.CreateSelfSigned([DateTimeOffset]::Now.AddDays(-1), [DateTimeOffset]::Now.AddYears(5)); [IO.File]::WriteAllBytes($e.pfx, $c.Export('Pfx', $e.senha)); Diz @{ ok = $true; v = $c.Thumbprint } }
    'pacote' {
      if ($e.pfx) { $c = Certifica; foreach ($d in $e.dlls) { $s = Set-AuthenticodeSignature -FilePath $d -Certificate $c -HashAlgorithm SHA256; if (!$s.SignerCertificate) { throw "nao assinou: $($s.StatusMessage)" } } }
      $m = [IO.Path]::GetDirectoryName($e.saida); $l = @('.OPTION EXPLICIT', ".Set CabinetNameTemplate=$([IO.Path]::GetFileName($e.saida))", ".Set DiskDirectoryTemplate=`"$m`"", '.Set CompressionType=LZX', '.Set Cabinet=on', '.Set Compress=on', '.Set CabinetFileCountThreshold=0', '.Set FolderFileCountThreshold=0', '.Set FolderSizeThreshold=0', '.Set MaxCabinetSize=0', '.Set MaxDiskFileCount=0', '.Set MaxDiskSize=0') + @($e.dlls | ForEach-Object { "`"$_`" `"$([IO.Path]::GetFileName($_))`"" }); $q = $e.saida + '.ddf'; [IO.File]::WriteAllLines($q, $l, [Text.Encoding]::Default)
      $x = & "$env:SystemRoot\System32\makecab.exe" /V0 /F $q; if ($LASTEXITCODE -ne 0) { throw "o pacote nao foi criado: $x" }; if ($e.pfx) { [void](Set-AuthenticodeSignature -FilePath $e.saida -Certificate (Certifica) -HashAlgorithm SHA256) }; Diz @{ ok = $true; v = @($e.dlls | ForEach-Object { $s = $null; for ($i = 0; $i -lt 15; $i++) { $s = Get-AuthenticodeSignature -FilePath $_; if ($s.SignerCertificate -or !$e.pfx) { break }; Start-Sleep -Milliseconds 200 }; if ($s.SignerCertificate) { $s.SignerCertificate.Subject } elseif ($e.pfx) { throw "a assinatura nao ficou em $($_): $($s.StatusMessage)" } else { '' } }) }
    }
    'script' {
      if (!(Test-Path -LiteralPath $e.dll)) { $t = "$($e.dll).$PID.dll"; Compila @($e.prel, $e.fonte) $t @() @(); try { [IO.File]::Move($t, $e.dll) } catch { Remove-Item -LiteralPath $t -Force } }
      if ($e.pedido) { $a = [Reflection.Assembly]::Load([IO.File]::ReadAllBytes($e.dll)); $o = New-Object IO.StreamWriter ([Console]::OpenStandardOutput()), (New-Object Text.UTF8Encoding $false); $k = $a.GetType('SoContexto'); $k::Roda([string]($e.pedido | ConvertTo-Json -Compress -Depth 6), [Console]::In, $o) } else { Diz @{ ok = $true; v = $null } }
    }
    'abre' { $x = & "$env:SystemRoot\System32\expand.exe" '-F:*' $e.cab $e.saida; if ($LASTEXITCODE -ne 0) { throw 'o pacote .cab esta danificado' }
      # com um arquivo só, o expand dá a ele o nome do pacote
      $u = @(Get-ChildItem -LiteralPath $e.saida -File); $c = [IO.Path]::GetFileName($e.cab); if ($u.Count -eq 1 -and $u[0].Name -eq $c) { $n = @(& "$env:SystemRoot\System32\expand.exe" -D $e.cab | Where-Object { $_ -like "*$c`: *" } | ForEach-Object { ($_ -split "$([regex]::Escape($c)): ")[-1].Trim() })[0]; if ($n -and $n -ne $c) { Rename-Item -LiteralPath $u[0].FullName ([IO.Path]::GetFileName($n)) } }
      Diz @{ ok = $true; v = $null } }
  }
} catch { $x = $_.Exception; while ($x.InnerException) { $x = $x.InnerException }; Diz @{ ok = $false; erro = $x.Message } }
