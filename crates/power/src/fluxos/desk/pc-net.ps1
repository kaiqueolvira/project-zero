# Compila e roda o trecho C# ou VB.NET da ação Executar script .NET. Os parâmetros chegam em JSON pela entrada padrão.
param([string]$fonte)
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
try {
  $e = [Console]::In.ReadToEnd() | ConvertFrom-Json; $src = [IO.File]::ReadAllText($fonte)
  $o = New-Object CodeDom.Compiler.CompilerParameters; $o.GenerateInMemory = $true; [void]$o.ReferencedAssemblies.AddRange([string[]](@('System.dll', 'System.Core.dll', 'System.Data.dll', 'System.Xml.dll', 'System.Data.DataSetExtensions.dll') + @($e.refs | Where-Object { $_ })))
  $c = if ($e.vb) { New-Object Microsoft.VisualBasic.VBCodeProvider } else { New-Object Microsoft.CSharp.CSharpCodeProvider }; $r = $c.CompileAssemblyFromSource($o, $src)
  if ($r.Errors.HasErrors) { $m = @($r.Errors | Where-Object { !$_.IsWarning } | Select-Object -First 5 | ForEach-Object { "linha $($_.Line): $($_.ErrorText)" }) -join '; '; Diz @{ ok = $false; erro = "o codigo nao compila: $m" }; exit }
  $d = New-Object 'Collections.Generic.Dictionary[string,object]'; foreach ($p in $e.pars) { if ($p.direcao -ne 'saida') { $x = Entra $p; $d[$p.nome] = $(if ($null -eq $x) { $null } else { , $x.PSObject.BaseObject }) } }
  $arg = New-Object object[] 1; $arg[0] = $d.PSObject.BaseObject
  $s = $r.CompiledAssembly.GetType('SoTrecho').GetMethod('Vai').Invoke($null, $arg); $f = @{}; foreach ($k in $s.Keys) { $f[$k] = Sai $s[$k] }; Diz @{ ok = $true; v = $f }
} catch { $x = $_.Exception; while ($x.InnerException) { $x = $x.InnerException }; Diz @{ ok = $false; erro = $x.Message } }
