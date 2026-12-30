# Envia cliques e teclas de verdade para UMA janela de um app (fila de mensagens
# dela, via PostMessage). Não usa o mouse/teclado do sistema, então nada vai
# parar em outra janela, e funciona mesmo com a tela bloqueada.
#
# Uso: .\tools\entrada.ps1 -AttachPid 1234 [-Title "Parte do título"] -Passos "clique:120,300; texto:olá; tecla:Enter; ctrl:b; espera:500"
#   clique:X,Y      coordenadas no print da janela inteira (como o shot.ps1 salva)
#   duplo:X,Y       clique duplo
#   arrasta:X1,Y1,X2,Y2
#   texto:abc       digita (aceita acentos)
#   tecla:Nome      Enter, Tab, Esc, Back, Delete, Left, Right, Up, Down, Home, End, F1..F12, Space
#   ctrl:x / shift:x / ctrlshift:x   tecla com modificadores (x = letra ou nome de tecla)
#   espera:ms
param(
    [Parameter(Mandatory)] [int] $AttachPid,
    [string] $Title,
    [Parameter(Mandatory)] [string] $Passos
)
Add-Type @"
using System;
using System.Runtime.InteropServices;
using System.Threading;
public static class In {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, System.Text.StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr h, ref POINT p);
  [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] static extern uint MapVirtualKeyW(uint c, uint t);
  [DllImport("user32.dll")] static extern short VkKeyScanW(char c);
  [DllImport("user32.dll")] static extern bool AttachThreadInput(uint a, uint b, bool f);
  [DllImport("user32.dll")] static extern bool GetKeyboardState(byte[] k);
  [DllImport("user32.dll")] static extern bool SetKeyboardState(byte[] k);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId();

  public static IntPtr Find(uint pid, string title) {
    IntPtr best = IntPtr.Zero; long area = 0;
    EnumWindows((h, l) => {
      uint p; GetWindowThreadProcessId(h, out p);
      var sb = new System.Text.StringBuilder(256); GetWindowText(h, sb, 256);
      if (p == pid && IsWindowVisible(h) && (title == null || sb.ToString().Contains(title))) {
        RECT r; GetWindowRect(h, out r); long a = (long)(r.R - r.L) * (r.B - r.T);
        if ((r.R - r.L) > 200 && a > area) { area = a; best = h; }
      }
      return true;
    }, IntPtr.Zero);
    return best;
  }

  static IntPtr L(int lo, int hi) { return (IntPtr)((hi << 16) | (lo & 0xFFFF)); }

  // Converte coordenadas do print (janela inteira) para a área cliente.
  public static int[] Client(IntPtr h, int x, int y) {
    RECT r; GetWindowRect(h, out r); POINT o = new POINT(); ClientToScreen(h, ref o);
    return new int[] { x - (o.X - r.L), y - (o.Y - r.T) };
  }

  public static void Move(IntPtr h, int x, int y) { PostMessageW(h, 0x0200, IntPtr.Zero, L(x, y)); }
  public static void Click(IntPtr h, int x, int y, bool dbl) {
    Move(h, x, y); Thread.Sleep(30);
    PostMessageW(h, 0x0201, (IntPtr)1, L(x, y)); Thread.Sleep(30);
    PostMessageW(h, 0x0202, IntPtr.Zero, L(x, y));
    if (dbl) { Thread.Sleep(30); PostMessageW(h, 0x0203, (IntPtr)1, L(x, y)); Thread.Sleep(30); PostMessageW(h, 0x0202, IntPtr.Zero, L(x, y)); }
  }
  public static void Drag(IntPtr h, int x1, int y1, int x2, int y2) {
    Move(h, x1, y1); Thread.Sleep(30);
    PostMessageW(h, 0x0201, (IntPtr)1, L(x1, y1));
    for (int i = 1; i <= 10; i++) { Thread.Sleep(20); PostMessageW(h, 0x0200, (IntPtr)1, L(x1 + (x2 - x1) * i / 10, y1 + (y2 - y1) * i / 10)); }
    Thread.Sleep(30); PostMessageW(h, 0x0202, IntPtr.Zero, L(x2, y2));
  }

  static IntPtr KeyL(uint vk, bool up, bool ext) {
    uint sc = MapVirtualKeyW(vk, 0);
    uint l = 1 | (sc << 16) | (ext ? (1u << 24) : 0) | (up ? (3u << 30) : 0);
    return (IntPtr)unchecked((int)l);
  }
  static bool Ext(uint vk) { return (vk >= 0x21 && vk <= 0x28) || vk == 0x2D || vk == 0x2E; }

  // Mantém o estado das teclas modificadoras na fila da janela enquanto a tecla é processada.
  static void WithMods(IntPtr h, bool ctrl, bool shift, Action a) {
    uint pid; uint target = GetWindowThreadProcessId(h, out pid);
    uint me = GetCurrentThreadId();
    AttachThreadInput(me, target, true);
    byte[] k = new byte[256]; GetKeyboardState(k); byte[] old = (byte[])k.Clone();
    if (ctrl) { k[0x11] = 0x80; k[0xA2] = 0x80; }
    if (shift) { k[0x10] = 0x80; k[0xA0] = 0x80; }
    SetKeyboardState(k);
    if (ctrl) PostMessageW(h, 0x0100, (IntPtr)0x11, KeyL(0x11, false, false));
    if (shift) PostMessageW(h, 0x0100, (IntPtr)0x10, KeyL(0x10, false, false));
    a();
    Thread.Sleep(250);
    if (shift) PostMessageW(h, 0x0101, (IntPtr)0x10, KeyL(0x10, true, false));
    if (ctrl) PostMessageW(h, 0x0101, (IntPtr)0x11, KeyL(0x11, true, false));
    Thread.Sleep(100);
    SetKeyboardState(old);
    AttachThreadInput(me, target, false);
  }

  public static void Key(IntPtr h, uint vk, char ch, bool ctrl, bool shift) {
    Action a = () => {
      PostMessageW(h, 0x0100, (IntPtr)vk, KeyL(vk, false, Ext(vk)));
      if (ch != '\0') PostMessageW(h, 0x0102, (IntPtr)ch, KeyL(vk, false, false));
      Thread.Sleep(20);
      PostMessageW(h, 0x0101, (IntPtr)vk, KeyL(vk, true, Ext(vk)));
    };
    if (ctrl || shift) WithMods(h, ctrl, shift, a); else a();
    Thread.Sleep(40);
  }

  public static void Type(IntPtr h, string s) {
    foreach (char c in s) {
      short vks = VkKeyScanW(c);
      if (vks == -1) {
        // Letra acentuada (no ABNT2 sai por tecla morta): manda a tecla da letra base
        // com o caractere final, como o Windows entrega depois do acento.
        string b = c.ToString().Normalize(System.Text.NormalizationForm.FormD);
        vks = (short)(VkKeyScanW(b[0]) & 0xFF);
        if (vks == 0xFF) vks = 0x41;
      }
      uint vk = (uint)(vks & 0xFF);
      bool shift = vks != -1 && (vks & 0x100) != 0;
      if (shift) {
        WithMods(h, false, true, () => { PostMessageW(h, 0x0100, (IntPtr)vk, KeyL(vk, false, false)); PostMessageW(h, 0x0102, (IntPtr)c, KeyL(vk, false, false)); Thread.Sleep(10); PostMessageW(h, 0x0101, (IntPtr)vk, KeyL(vk, true, false)); });
      } else {
        PostMessageW(h, 0x0100, (IntPtr)vk, KeyL(vk, false, false));
        PostMessageW(h, 0x0102, (IntPtr)c, KeyL(vk, false, false));
        Thread.Sleep(10);
        PostMessageW(h, 0x0101, (IntPtr)vk, KeyL(vk, true, false));
      }
      Thread.Sleep(25);
    }
  }
}
"@
[In]::SetProcessDPIAware() | Out-Null
$h = [In]::Find([uint32]$AttachPid, $(if ($Title) { $Title } else { $null }))
if ($h -eq [IntPtr]::Zero) { Write-Error "janela nao encontrada"; exit 1 }

$teclas = @{
    Enter = 0x0D; Tab = 0x09; Esc = 0x1B; Back = 0x08; Delete = 0x2E; Space = 0x20
    Left = 0x25; Up = 0x26; Right = 0x27; Down = 0x28; Home = 0x24; End = 0x23; PageUp = 0x21; PageDown = 0x22
    Plus = 0xBB; Minus = 0xBD
}
1..12 | ForEach-Object { $teclas["F$_"] = 0x6F + $_ }
function Get-Vk([string] $n) {
    if ($teclas.ContainsKey($n)) { return @([uint32]$teclas[$n], [char]0) }
    $c = [char]$n.ToUpper()[0]
    return @([uint32][int]$c, [char]0)
}
function Get-Pt([string] $s) {
    $v = $s.Split(',') | ForEach-Object { [int]$_.Trim() }
    $out = @()
    for ($i = 0; $i -lt $v.Count; $i += 2) { $out += [In]::Client($h, $v[$i], $v[$i + 1]) }
    return $out
}

foreach ($passo in ($Passos -split ';')) {
    $passo = $passo.Trim(); if (-not $passo) { continue }
    $i = $passo.IndexOf(':'); $cmd = $passo.Substring(0, $i).ToLower(); $arg = $passo.Substring($i + 1)
    switch ($cmd) {
        'clique' { $p = Get-Pt $arg; [In]::Click($h, $p[0], $p[1], $false) }
        'duplo' { $p = Get-Pt $arg; [In]::Click($h, $p[0], $p[1], $true) }
        'arrasta' { $p = Get-Pt $arg; [In]::Drag($h, $p[0], $p[1], $p[2], $p[3]) }
        'texto' { [In]::Type($h, $arg) }
        'tecla' { $k = Get-Vk $arg; $ch = if ($arg -eq 'Enter') { [char]13 } elseif ($arg -eq 'Tab') { [char]9 } elseif ($arg -eq 'Back') { [char]8 } elseif ($arg -eq 'Space') { ' ' } else { [char]0 }; [In]::Key($h, $k[0], $ch, $false, $false) }
        'ctrl' { $k = Get-Vk $arg; [In]::Key($h, $k[0], [char]0, $true, $false) }
        'shift' { $k = Get-Vk $arg; [In]::Key($h, $k[0], [char]0, $false, $true) }
        'ctrlshift' { $k = Get-Vk $arg; [In]::Key($h, $k[0], [char]0, $true, $true) }
        'espera' { Start-Sleep -Milliseconds ([int]$arg) }
        default { Write-Error "passo desconhecido: $passo" }
    }
    Start-Sleep -Milliseconds 60
}
"ok"
