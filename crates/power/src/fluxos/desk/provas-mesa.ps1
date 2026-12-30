# Só para teste: roda um comando numa área de trabalho separada do Windows, que não aparece na tela de ninguém.
param([string]$comando)
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class L {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] public struct SI { public int cb; public string r, desk, title; public int x, y, xs, ys, xc, yc, fill, flags; public short show, r2; public IntPtr r3, i, o, e; }
  [StructLayout(LayoutKind.Sequential)] public struct PI { public IntPtr p, t; public int pid, tid; }
  [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)] public static extern IntPtr CreateDesktop(string n, IntPtr a, IntPtr b, int f, uint acc, IntPtr s);
  [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] public static extern bool CreateProcess(string a, System.Text.StringBuilder c, IntPtr p, IntPtr t, bool h, uint f, IntPtr e, string d, ref SI s, out PI o);
  [DllImport("kernel32.dll")] public static extern IntPtr GetStdHandle(int n);
  [DllImport("kernel32.dll")] public static extern uint WaitForSingleObject(IntPtr h, uint t);
  [DllImport("kernel32.dll")] public static extern bool SetHandleInformation(IntPtr h, uint m, uint f);
  public static void Vai(string c) { var n = "so" + Guid.NewGuid().ToString("N").Substring(0, 8); if (CreateDesktop(n, IntPtr.Zero, IntPtr.Zero, 0, 0x10000000, IntPtr.Zero) == IntPtr.Zero) throw new Exception("sem area de trabalho"); var s = new SI(); s.cb = Marshal.SizeOf(s); s.desk = "WinSta0\\" + n; s.flags = 0x100; s.i = GetStdHandle(-10); s.o = GetStdHandle(-11); s.e = GetStdHandle(-12); foreach (var h in new[] { s.i, s.o, s.e }) SetHandleInformation(h, 1, 1); PI p; if (!CreateProcess(null, new System.Text.StringBuilder(c), IntPtr.Zero, IntPtr.Zero, true, 0x08000000, IntPtr.Zero, null, ref s, out p)) throw new Exception("nao abriu"); WaitForSingleObject(p.p, 0xFFFFFFFF); }
}
'@
[L]::Vai($comando)
