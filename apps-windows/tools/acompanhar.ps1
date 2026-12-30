# Painel ao vivo: qual app ja compilou, qual falta e qual ja esta instalado. So le, nao muda nada.
#   powershell -ExecutionPolicy Bypass -File .\tools\acompanhar.ps1        (Ctrl+C sai)
#   -Uma mostra uma vez e termina.
param([switch]$Uma, [int]$Segundos = 20)

[Console]::OutputEncoding = [Text.Encoding]::UTF8
$raiz = Split-Path $PSScriptRoot -Parent
$marcas = Join-Path $raiz 'target\novos\debug\.fingerprint'
$final = Join-Path $raiz 'target\release'
$inst = Join-Path $env:LOCALAPPDATA 'Programs\AppsLimpos'
$apps = @(
    @('bloco-de-notas', 'Bloco de Notas'), @('calculadora', 'Calculadora'), @('relogio', 'Relógio'),
    @('camera', 'Câmera'), @('captura', 'Ferramenta de Captura'), @('media-player', 'Media Player'),
    @('notas-adesivas', 'Notas Autoadesivas'), @('lupa', 'Lupa'), @('narrador', 'Narrador'),
    @('teclado-virtual', 'Teclado Virtual'), @('acesso-voz', 'Acesso de Voz'), @('legendas', 'Legendas ao Vivo'),
    @('paint', 'Paint'), @('executar', 'Executar'), @('seguranca', 'Segurança do Windows'),
    @('firewall', 'Firewall'), @('area-remota', 'Área Remota'),
    @('fotos', 'Fotos'), @('gravador-de-som', 'Gravador de Som'), @('clima', 'Clima'),
    @('noticias', 'Notícias'), @('game-bar', 'Game Bar'), @('mapa-caracteres', 'Mapa de Caracteres'),
    @('wordpad', 'WordPad'), @('leitor-pdf', 'Leitor de PDF'), @('scanner', 'Scanner'),
    @('gravador-de-passos', 'Gravador de Passos'), @('tela-sem-fio', 'Tela sem Fio'))
$e = [char]27
$verde = "$e[32m"; $amarelo = "$e[33m"; $ciano = "$e[36m"; $cinza = "$e[90m"; $forte = "$e[1m"; $nada = "$e[0m"

function Get-UltimaMudanca([string]$pasta) {
    $m = [DateTime]::MinValue
    foreach ($f in [IO.Directory]::EnumerateFiles($pasta, '*', 'AllDirectories')) {
        if ($f -notmatch '\.(rs|slint|toml|txt)$') { continue }
        $t = [IO.File]::GetLastWriteTime($f)
        if ($t -gt $m) { $m = $t }
    }
    $m
}

function Get-Hora([string]$p) { if ([IO.File]::Exists($p)) { [IO.File]::GetLastWriteTime($p) } else { [DateTime]::MinValue } }

function Get-Quadro {
    # Os compiladores deste projeto que estao rodando agora.
    $agora = @(Get-CimInstance Win32_Process -Filter "Name='rustc.exe'" -Property CommandLine -ErrorAction SilentlyContinue |
        Where-Object { $_.CommandLine -like '*apps-rust*' } |
        ForEach-Object { if ($_.CommandLine -match '--crate-name (\S+)') { $Matches[1] } } | Select-Object -Unique)
    # Mudou a base, todo app precisa compilar de novo.
    $base = Get-UltimaMudanca (Join-Path $raiz 'fluent')
    $c = Get-Hora (Join-Path $raiz 'Cargo.toml')
    if ($c -gt $base) { $base = $c }
    $n = @{ cod = 0; fim = 0; inst = 0 }
    $linhas = foreach ($a in $apps) {
        $id = $a[0]
        $fonte = Get-UltimaMudanca (Join-Path $raiz "apps\$id")
        if ($base -gt $fonte) { $fonte = $base }
        $ok = [DateTime]::MinValue; $tentou = [DateTime]::MinValue
        if ([IO.Directory]::Exists($marcas)) {
            foreach ($d in [IO.Directory]::GetDirectories($marcas, "$id-*")) {
                foreach ($k in "bin-$id", "test-bin-$id") {
                    if (-not [IO.File]::Exists("$d\dep-$k") -and -not [IO.File]::Exists("$d\$k.json") -and -not [IO.File]::Exists("$d\output-$k")) { continue }
                    $ini = Get-Hora "$d\invoked.timestamp"
                    if ($ini -gt $tentou) { $tentou = $ini }
                    # Vale a hora em que COMECOU: o que mudou no meio ainda nao esta compilado.
                    if ([IO.File]::Exists("$d\$k.json") -and (Get-Hora "$d\$k.json") -ge $ini -and $ini -gt $ok) { $ok = $ini }
                }
            }
        }
        $rodando = $agora -contains $id.Replace('-', '_')
        $exe = Join-Path $final "$id.exe"
        $hf = Get-Hora $exe
        $pronto = $hf -gt $fonte
        $cod = $pronto -or $ok -gt $fonte
        $posto = Join-Path $inst "$id.exe"
        $instalado = $pronto -and [IO.File]::Exists($posto) -and (Get-Hora $posto) -eq $hf
        if ($cod) { $n.cod++ }; if ($pronto) { $n.fim++ }; if ($instalado) { $n.inst++ }
        if ($rodando) { $s = "$ciano compilando agora " }
        elseif ($cod) { $s = "$verde compilou         " }
        elseif ($tentou -gt $fonte) { $s = "$amarelo não terminou     " }
        else { $s = "$cinza na fila          " }
        $f = if ($pronto) { "$verde pronta   " } else { "$cinza falta    " }
        $i = if ($instalado) { "$verde nova     " } elseif ([IO.File]::Exists($posto)) { "$cinza antiga   " } else { "$cinza não      " }
        ' {0,-23}{1}{2}{3}{4}' -f $a[1], $s, $f, $i, $nada
    }
    $q = [Math]::Round(20 * $n.cod / $apps.Count)
    $livre = (Get-CimInstance Win32_OperatingSystem -Property FreePhysicalMemory).FreePhysicalMemory / 1MB
    $faz = if ($agora.Count) { ($agora | Select-Object -First 4) -join ', ' } else { 'nenhuma compilação deste projeto' }
    @(
        "$forte Apps Limpos$nada   $(Get-Date -Format 'HH:mm:ss')   atualiza a cada $Segundos s   Ctrl+C sai", '',
        " Código $verde$('█' * $q)$cinza$('░' * (20 - $q))$nada $($n.cod)/$($apps.Count)   Final $($n.fim)/$($apps.Count)   Instalado $($n.inst)/$($apps.Count)", '',
        "$forte App                     Código           Final     No seu PC$nada") + $linhas + @(
        '', " Agora: $faz", " Memória livre: $('{0:N1}' -f $livre) GB", "$cinza Compilar não é passar nos testes: isso a sub conversa avisa.$nada")
}

if ($Uma) { Get-Quadro; return }
Clear-Host
while ($true) {
    $t = (Get-Quadro | ForEach-Object { "$_$e[K" }) -join "`r`n"
    [Console]::Write("$e[H$t`r`n$e[J")
    Start-Sleep -Seconds $Segundos
}
