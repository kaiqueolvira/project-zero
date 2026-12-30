# Instala os apps (versão release) em %LOCALAPPDATA%\Programs\AppsLimpos e cria
# os atalhos no Menu Iniciar. Não precisa de administrador.
#
# Uso:  .\tools\instalar.ps1            instala/atualiza
#       .\tools\instalar.ps1 -Remover   tira os atalhos e os executáveis (os dados ficam)
#       .\tools\instalar.ps1 -Pular camera   atualiza os outros; a cópia instalada desse fica como está
#       .\tools\instalar.ps1 -So clima,fotos   instala só esses; não fecha nem copia os outros
#       .\tools\instalar.ps1 -SoAtalhos   só refaz os atalhos; não fecha nem copia nenhum app
param([switch] $Remover, [switch] $SoAtalhos, [string[]] $Pular = @(), [string[]] $So = @())

$ErrorActionPreference = 'Stop'
$raiz = Split-Path $PSScriptRoot -Parent
$destino = Join-Path $env:LOCALAPPDATA 'Programs\AppsLimpos'
$iniciar = [Environment]::GetFolderPath('Programs')

$apps = [ordered]@{
    'bloco-de-notas' = 'Bloco de Notas'
    'calculadora'    = 'Calculadora'
    'camera'         = 'Câmera'
    'captura'        = 'Ferramenta de Captura'
    'media-player'   = 'Media Player'
    'notas-adesivas' = 'Notas Autoadesivas'
    'relogio'        = 'Relógio'
    'lupa'            = 'Lupa'
    'narrador'        = 'Narrador'
    'teclado-virtual' = 'Teclado Virtual'
    'acesso-voz'      = 'Acesso de Voz'
    'legendas'        = 'Legendas ao Vivo'
    'paint'           = 'Paint'
    'executar'        = 'Executar'
    'seguranca'       = 'Segurança do Windows'
    'firewall'        = 'Firewall'
    'area-remota'     = 'Área Remota'
    'fotos'           = 'Fotos'
    'gravador-de-som' = 'Gravador de Som'
    'clima'           = 'Clima'
    'noticias'        = 'Notícias'
    'game-bar'        = 'Game Bar'
    'mapa-caracteres' = 'Mapa de Caracteres'
    'wordpad'         = 'WordPad'
    'leitor-pdf'      = 'Leitor de PDF'
    'scanner'         = 'Scanner'
    'gravador-de-passos' = 'Gravador de Passos'
    'tela-sem-fio'    = 'Tela sem Fio'
}

# Pasta do Menu Iniciar, igual à do original do Windows. Accessibility já existe no
# perfil e aparece como "Acessibilidade". Quem não está aqui fica solto na lista.
$pastas = @{
    'lupa'            = 'Accessibility'
    'narrador'        = 'Accessibility'
    'teclado-virtual' = 'Accessibility'
    'acesso-voz'      = 'Accessibility'
    'legendas'        = 'Accessibility'
    'firewall'        = 'Administrative Tools'
    'area-remota'     = 'Accessories'
    'executar'        = 'System Tools'
    'mapa-caracteres' = 'Accessories\System Tools'
    'wordpad'         = 'Accessories'
    'scanner'         = 'Accessories'
    'gravador-de-passos' = 'Accessories'
}

# Tipos de arquivo que cada app abre: aparecem em Configurações > Aplicativos >
# Aplicativos padrão e no "Abrir com". O Windows não deixa um programa se tornar
# padrão sozinho; a escolha final é sua, nas Configurações.
$tipos = @{
    'bloco-de-notas' = @('.txt', '.log', '.ini', '.cfg', '.md', '.csv', '.json', '.xml')
    'media-player'   = @('.mp3', '.flac', '.wav', '.ogg', '.oga', '.m4a', '.aac',
                         '.mp4', '.m4v', '.mkv', '.avi', '.wmv', '.mov', '.webm')
    'paint'          = @('.png', '.jpg', '.jpeg', '.bmp', '.dib', '.gif', '.tif', '.tiff', '.webp')
    'area-remota'    = @('.rdp')
    'fotos'          = @('.png', '.jpg', '.jpeg', '.bmp', '.dib', '.gif', '.tif', '.tiff', '.webp', '.ico',
                         '.heic', '.heif', '.avif')
    'wordpad'        = @('.rtf', '.docx', '.odt')
    'leitor-pdf'     = @('.pdf', '.xps', '.oxps')
}
$classes = 'HKCU:\Software\Classes'

# Cria a chave só se faltar. (New-Item -Force recriaria a chave e apagaria os
# valores de outros programas, como os "Abrir com" do .txt.)
function Garantir-Chave($caminho) {
    if (-not (Test-Path $caminho)) { New-Item $caminho -Force | Out-Null }
}

function Registrar-Tipos($id, $nome, $exts) {
    $exe = Join-Path $destino "$id.exe"
    $progId = "AppsLimpos.$id"
    $abrir = "`"$exe`" `"%1`""
    Garantir-Chave "$classes\$progId\shell\open\command"
    Set-ItemProperty "$classes\$progId" '(default)' "Arquivo ($nome)"
    Garantir-Chave "$classes\$progId\DefaultIcon"
    Set-ItemProperty "$classes\$progId\DefaultIcon" '(default)' "$exe,0"
    Set-ItemProperty "$classes\$progId\shell\open\command" '(default)' $abrir

    $app = "$classes\Applications\$id.exe"
    Garantir-Chave "$app\shell\open\command"
    Garantir-Chave "$app\SupportedTypes"
    Set-ItemProperty $app 'FriendlyAppName' $nome
    Set-ItemProperty "$app\shell\open\command" '(default)' $abrir

    $cap = "HKCU:\Software\AppsLimpos\$id\Capabilities"
    Garantir-Chave "$cap\FileAssociations"
    Set-ItemProperty $cap 'ApplicationName' $nome
    Set-ItemProperty $cap 'ApplicationDescription' "$nome — sem telemetria, sem IA"
    foreach ($e in $exts) {
        Set-ItemProperty "$cap\FileAssociations" $e $progId
        Set-ItemProperty "$app\SupportedTypes" $e ''
        Garantir-Chave "$classes\$e\OpenWithProgids"
        Set-ItemProperty "$classes\$e\OpenWithProgids" $progId ([byte[]]@()) -Type Binary
    }
    Garantir-Chave 'HKCU:\Software\RegisteredApplications'
    Set-ItemProperty 'HKCU:\Software\RegisteredApplications' $nome "Software\AppsLimpos\$id\Capabilities"
}

function Remover-Tipos($id, $nome, $exts) {
    $progId = "AppsLimpos.$id"
    Remove-Item "$classes\$progId" -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item "$classes\Applications\$id.exe" -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item "HKCU:\Software\AppsLimpos\$id" -Recurse -Force -ErrorAction SilentlyContinue
    Remove-ItemProperty 'HKCU:\Software\RegisteredApplications' -Name $nome -ErrorAction SilentlyContinue
    foreach ($e in $exts) {
        Remove-ItemProperty "$classes\$e\OpenWithProgids" -Name $progId -ErrorAction SilentlyContinue
    }
}

# O atalho aponta para um executável desta pasta?
function E-Nosso($lnk) {
    (Test-Path $lnk) -and $shell.CreateShortcut($lnk).TargetPath.StartsWith("$destino\", 'OrdinalIgnoreCase')
}

# Caminho do atalho. Se já existir um com esse nome apontando para outro programa,
# usa um nome próprio em vez de passar por cima do seu.
function Caminho-Atalho($id) {
    $pasta = if ($pastas[$id]) { Join-Path $iniciar $pastas[$id] } else { $iniciar }
    $lnk = Join-Path $pasta "$($apps[$id]).lnk"
    if ((Test-Path $lnk) -and -not (E-Nosso $lnk)) { return Join-Path $pasta "$($apps[$id]) (Apps Limpos).lnk" }
    $lnk
}

# Tira o atalho que versões antigas deixavam solto na raiz (só se for nosso).
function Tirar-Solto($id) {
    if (-not $pastas[$id]) { return }
    foreach ($n in "$($apps[$id]).lnk", "$($apps[$id]) (Apps Limpos).lnk") {
        $velho = Join-Path $iniciar $n
        if (E-Nosso $velho) { Remove-Item $velho }
    }
}

function Criar-Atalho($id) {
    $caminho = Caminho-Atalho $id
    New-Item -ItemType Directory -Force (Split-Path $caminho) | Out-Null
    $lnk = $shell.CreateShortcut($caminho)
    $lnk.TargetPath = Join-Path $destino "$id.exe"
    $lnk.WorkingDirectory = $destino
    $lnk.IconLocation = "$(Join-Path $destino "$id.exe"),0"
    $lnk.Description = "$($apps[$id]) — sem telemetria, sem IA"
    $lnk.Save()
    if (E-Nosso $caminho) { Tirar-Solto $id }
}

function Avisar-Shell {
    # Avisa o Explorer que as associações mudaram (SHCNE_ASSOCCHANGED).
    Add-Type -Namespace AppsLimpos -Name Shell -MemberDefinition '[DllImport("shell32.dll")] public static extern void SHChangeNotify(int e, uint f, IntPtr a, IntPtr b);'
    [AppsLimpos.Shell]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)
}

foreach ($id in $Pular) { if (-not $apps.Contains($id)) { throw "App desconhecido em -Pular: $id" } }
# Vindo de "powershell -File", a lista chega como um texto só.
$So = @($So | ForEach-Object { $_ -split "," } | ForEach-Object { $_.Trim() } | Where-Object { $_ })
foreach ($id in $So) { if (-not $apps.Contains($id)) { throw "App desconhecido em -So: $id" } }
if ($So -and $Remover) { throw 'Use -So ou -Remover, não os dois.' }
# Com -So, todos os outros ficam exatamente como estão.
if ($So) { $Pular = @($apps.Keys | Where-Object { $_ -notin $So }) }

$shell = New-Object -ComObject WScript.Shell

if ($SoAtalhos) {
    foreach ($id in $apps.Keys) {
        if ($id -in $Pular -or -not (Test-Path (Join-Path $destino "$id.exe"))) { continue }
        Criar-Atalho $id
        Write-Host ("OK  {0}" -f (Caminho-Atalho $id))
    }
    Avisar-Shell
    return
}

# Fecha cópias instaladas que estejam abertas (só as desta pasta).
$executarAberto = [bool](Get-Process executar -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($destino, 'OrdinalIgnoreCase') })
$relogioAberto = [bool](Get-Process relogio -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($destino, 'OrdinalIgnoreCase') })
Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($destino, 'OrdinalIgnoreCase') } | ForEach-Object {
    if ($So -and $_.ProcessName -notin $So) { return }
    Write-Host "Fechando $($_.ProcessName)..."
    $_ | Stop-Process -Force
}
Start-Sleep -Milliseconds 500

if ($Remover) {
    foreach ($id in $apps.Keys) {
        $lnk = Caminho-Atalho $id
        if (E-Nosso $lnk) { Remove-Item $lnk }
        Tirar-Solto $id
    }
    Remove-Item $destino -Recurse -Force -ErrorAction SilentlyContinue
    # Inícios automáticos que os próprios apps ligaram (só os que apontam para esta pasta).
    $run = Get-Item 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -ErrorAction SilentlyContinue
    foreach ($v in @($run.Property)) {
        if ("$($run.GetValue($v))".Trim('"').StartsWith($destino, 'OrdinalIgnoreCase')) { Remove-ItemProperty $run.PSPath -Name $v }
    }
    foreach ($id in $tipos.Keys) { Remover-Tipos $id $apps[$id] $tipos[$id] }
    Remove-Item 'HKCU:\Software\Classes\AppUserModelId\AppsLimpos.Relogio' -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\AppsLimpos.Relogio' -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item 'HKCU:\Software\AppsLimpos' -Recurse -Force -ErrorAction SilentlyContinue
    Avisar-Shell
    Write-Host "Removido. Os dados continuam em $env:APPDATA\AppsLimpos."
    return
}

New-Item -ItemType Directory -Force $destino | Out-Null
foreach ($id in $apps.Keys) {
    if ($So -and $id -in $Pular) { continue }
    if ($id -in $Pular) { Write-Host "Pulado: $($apps[$id]) (a cópia instalada não muda)"; continue }
    $exe = Join-Path $raiz "target\release\$id.exe"
    if (-not (Test-Path $exe)) { Write-Warning "Falta $exe (rode: cargo build --release --workspace)"; continue }
    Copy-Item $exe $destino -Force
    Criar-Atalho $id
    Write-Host ("OK  {0,-22} -> {1}" -f $apps[$id], (Join-Path $destino "$id.exe"))
}
# Modelo de fala em português das Legendas e do Acesso de Voz (190 MB, só copia se mudou).
$modelos = Join-Path $raiz 'assets\modelos'
if ((Test-Path $modelos) -and (-not $So -or 'legendas' -in $So -or 'acesso-voz' -in $So)) {
    $paraModelos = Join-Path $destino 'modelos'
    New-Item -ItemType Directory -Force $paraModelos | Out-Null
    foreach ($f in Get-ChildItem $modelos -File) {
        $la = Join-Path $paraModelos $f.Name
        if ((Test-Path $la) -and (Get-FileHash $la).Hash -eq (Get-FileHash $f.FullName).Hash) { continue }
        Copy-Item $f.FullName $la -Force
    }
    Write-Host 'Modelo de fala em português copiado.'
}
foreach ($id in $tipos.Keys) {
    if ($So -and $id -notin $So) { continue }
    if (Test-Path (Join-Path $destino "$id.exe")) { Registrar-Tipos $id $apps[$id] $tipos[$id] }
}
Avisar-Shell
Write-Host "Tipos de arquivo registrados (o que cada app abre)."
Write-Host "Para torná-los padrão: Configurações > Aplicativos > Aplicativos padrão."

if ($relogioAberto -and (-not $So -or 'relogio' -in $So)) {
    # O Relógio estava na bandeja cuidando dos alarmes: volta para lá.
    Start-Process (Join-Path $destino 'relogio.exe') -ArgumentList '--bandeja'
    Write-Host 'Relógio reaberto na bandeja.'
}
if ($executarAberto -and (-not $So -or 'executar' -in $So)) {
    # Estava em segundo plano cuidando do Win+R.
    Start-Process (Join-Path $destino 'executar.exe') -ArgumentList '--residente'
    Write-Host 'Executar reaberto em segundo plano.'
}
Write-Host "`nPronto. Os apps aparecem no Menu Iniciar (pesquise pelo nome)."
