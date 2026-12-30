# Tira um print da janela de um processo (para revisar a interface).
# Uso: .\tools\shot.ps1 -Exe caminho\app.exe -Out saida.png [-Wait 3] [-Keep]
#      .\tools\shot.ps1 -AttachPid 1234 -Out saida.png   (processo já aberto; não é fechado)
param(
    [string] $Exe,
    [int] $AttachPid = 0,
    [Parameter(Mandatory)] [string] $Out,
    [string[]] $AppArgs = @(),
    [int] $Wait = 3,
    [switch] $Keep,
    [switch] $SemFoco,
    [switch] $Smallest,
    [string] $Title
)
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class W {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out RECT r, int s);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc f, IntPtr l);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, System.Text.StringBuilder s, int n);
  public static string TitleFilter = null;
  public static bool PickSmallest = false;
  public static IntPtr Biggest(uint pid) {
    IntPtr best = IntPtr.Zero; long area = PickSmallest ? long.MaxValue : 0;
    EnumWindows((h, l) => {
      uint p; GetWindowThreadProcessId(h, out p);
      var sb = new System.Text.StringBuilder(256); GetWindowText(h, sb, 256);
      if (p == pid && IsWindowVisible(h) && (TitleFilter == null || sb.ToString().Contains(TitleFilter))) {
        RECT r; DwmGetWindowAttribute(h, 9, out r, 16);
        long a = (long)(r.R - r.L) * (r.B - r.T);
        bool big = (r.R - r.L) > 200;
        if (big && (PickSmallest ? a < area : a > area)) { area = a; best = h; }
      }
      return true;
    }, IntPtr.Zero);
    return best;
  }
}
"@
[W]::SetProcessDPIAware() | Out-Null
[W]::PickSmallest = [bool]$Smallest
if ($Title) { [W]::TitleFilter = $Title }
$p = if ($AttachPid) { Get-Process -Id $AttachPid; $Keep = $true } elseif ($AppArgs.Count) { Start-Process -FilePath $Exe -ArgumentList $AppArgs -PassThru } else { Start-Process -FilePath $Exe -PassThru }
# Espera a janela principal aparecer (até 60 s), depois mais $Wait s para desenhar.
$h = [IntPtr]::Zero
for ($i = 0; $i -lt 120; $i++) {
    Start-Sleep -Milliseconds 500
    $c = [W]::Biggest([uint32]$p.Id)
    if ($c -ne [IntPtr]::Zero) {
        $rr = New-Object W+RECT
        [W]::DwmGetWindowAttribute($c, 9, [ref]$rr, 16) | Out-Null
        if (($rr.R - $rr.L) -gt 200) { $h = $c; break }
    }
}
Start-Sleep -Seconds $Wait
if ($h -eq 0) { Write-Error "janela nao encontrada"; if (-not $Keep) { $p | Stop-Process }; exit 1 }
if (-not $SemFoco) { [W]::SetForegroundWindow($h) | Out-Null }
Start-Sleep -Milliseconds 600
# PrintWindow desenha só a janela do app (nada do resto da tela entra no print).
$r = New-Object W+RECT
[W]::GetWindowRect($h, [ref]$r) | Out-Null
$w = $r.R - $r.L; $hh = $r.B - $r.T
$bmp = New-Object System.Drawing.Bitmap $w, $hh
$g = [System.Drawing.Graphics]::FromImage($bmp)
$hdc = $g.GetHdc()
[W]::PrintWindow($h, $hdc, 2) | Out-Null
$g.ReleaseHdc($hdc)
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose()
if ($Keep) { "pid=$($p.Id)" } else { $p | Stop-Process -Force }
"ok $w x $hh -> $Out"
