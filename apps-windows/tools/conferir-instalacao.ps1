# Mostra o que está instalado: atalhos no Menu Iniciar, executáveis e pasta de dados.
$iniciar = [Environment]::GetFolderPath('Programs')
$destino = Join-Path $env:LOCALAPPDATA 'Programs\AppsLimpos'
$shell = New-Object -ComObject WScript.Shell
Get-ChildItem $iniciar -Recurse -Filter *.lnk | ForEach-Object {
    $alvo = $shell.CreateShortcut($_.FullName).TargetPath
    if ($alvo -like "$destino*") { "Atalho: {0,-40} -> {1}" -f $_.FullName.Substring($iniciar.Length + 1), $alvo }
}
"Executáveis: " + ((Get-ChildItem $destino -Filter *.exe | ForEach-Object Name) -join ', ')
$modelos = Join-Path $destino 'modelos'
if (Test-Path $modelos) { "Modelos: " + ((Get-ChildItem $modelos -File | ForEach-Object { "$($_.Name) ($([math]::Round($_.Length / 1MB, 1)) MB)" }) -join ', ') }
$dados = Join-Path $env:APPDATA 'AppsLimpos'
if (Test-Path $dados) { "Dados: " + ((Get-ChildItem $dados -Recurse -File | ForEach-Object { $_.FullName.Replace($dados + '\', '') }) -join ', ') } else { "Dados: (nenhum ainda)" }

# Registro em "Aplicativos padrão" e "Abrir com".
$reg = Get-ItemProperty 'HKCU:\Software\RegisteredApplications' -ErrorAction SilentlyContinue
foreach ($p in $reg.PSObject.Properties) {
    if ($p.Value -like 'Software\AppsLimpos\*') {
        $tiposApp = (Get-Item "HKCU:\$($p.Value)\FileAssociations" -ErrorAction SilentlyContinue).Property -join ' '
        "Aplicativos padrão: {0,-16} {1}" -f $p.Name, $tiposApp
    }
}
$txt = (Get-Item 'HKCU:\Software\Classes\.txt\OpenWithProgids' -ErrorAction SilentlyContinue).Property -join ', '
"Abrir com (.txt): $txt"
