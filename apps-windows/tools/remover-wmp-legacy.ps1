# Remove o Windows Media Player Legacy (recurso opcional do Windows). Precisa de administrador.
# Para reinstalar: Configurações > Sistema > Recursos opcionais > Adicionar > Windows Media Player Legacy.
$caps = Get-WindowsCapability -Online | Where-Object { $_.Name -like 'Media.WindowsMediaPlayer*' }
foreach ($c in $caps) {
    "{0}: {1}" -f $c.Name, $c.State
    if ($c.State -eq 'Installed') {
        Remove-WindowsCapability -Online -Name $c.Name | Out-Null
        "  removido"
    }
}
if (-not $caps) { "Windows Media Player Legacy não encontrado." }
""
Read-Host "Pronto. Pressione Enter para fechar"
