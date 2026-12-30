#Requires -RunAsAdministrator
# Confere com o chkdsk os discos de target\chkdsk, feitos por chkdsk.py.
# Abre cada um só para leitura, usa apenas a letra que ele recebeu e o desmonta no fim.
$ErrorActionPreference = 'Stop'
$pasta = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\target\chkdsk'))
$resultado = [ordered]@{}
foreach ($nome in 'fat32-normal', 'fat32-consertado', 'exfat-normal', 'exfat-consertado') {
    $vhd = Join-Path $pasta "$nome.vhd"
    $r = [ordered]@{ codigo = $null; texto = ''; arquivos = [ordered]@{}; erro = $null }
    $montado = $false
    try {
        if ((Get-DiskImage -ImagePath $vhd).Attached) { throw 'já estava montado; não mexi' }
        Mount-DiskImage -ImagePath $vhd -Access ReadOnly | Out-Null
        $montado = $true
        $letra = $null
        for ($i = 0; $i -lt 40 -and -not $letra; $i++) {
            Start-Sleep -Milliseconds 250
            $disco = Get-DiskImage -ImagePath $vhd | Get-Disk
            # Segurança: precisa ser o nosso arquivo, e não outro disco.
            if ($disco.Location -ne $vhd) { throw "disco inesperado: $($disco.Location)" }
            $letra = ($disco | Get-Partition | Where-Object DriveLetter | Select-Object -First 1).DriveLetter
        }
        if (-not $letra) { throw 'o Windows não deu uma letra ao disco' }
        # Sem /f, o chkdsk só olha.
        $r.texto = (& "$env:SystemRoot\System32\chkdsk.exe" "${letra}:" | Out-String)
        $r.codigo = $LASTEXITCODE
        $raiz = "${letra}:\"
        Get-ChildItem -LiteralPath $raiz -Recurse -File -Force | ForEach-Object {
            $r.arquivos[$_.FullName.Substring($raiz.Length)] = (Get-FileHash -LiteralPath $_.FullName).Hash
        }
    } catch { $r.erro = "$_" }
    finally { if ($montado) { Dismount-DiskImage -ImagePath $vhd | Out-Null } }
    $resultado[$nome] = $r
    Write-Host "== $nome == código $($r.codigo) $($r.erro)"
    Write-Host $r.texto
}
$resultado | ConvertTo-Json -Depth 5 | Set-Content -Encoding utf8 (Join-Path $pasta 'resultado.json')
Write-Host "Resultado guardado em $pasta\resultado.json"
