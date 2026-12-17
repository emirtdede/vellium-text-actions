[CmdletBinding()]
param(
    [string] $Wallpaper = "win11-dark-obsidian.png",
    [ValidateSet("Horizontal", "Radial", "VerticalList", "VerticalStack")]
    [string] $Layout = "VerticalList",
    [ValidateSet("Glass", "Amoled", "White", "Mica", "Acrylic", "Gray")]
    [string] $Theme = "Glass",
    [ValidateSet("Light", "Dark", "Auto")]
    [string] $NotepadMode = "Auto",
    [switch] $OpenMore,
    [string] $OutputPath = "",
    [string] $Binary = "target\release\vellium-text-actions.exe",
    [switch] $Suite,
    [string] $SuiteOutputDir = ""
)

$ErrorActionPreference = "Stop"

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$wallpaperDir = Join-Path $repoRoot "tests\fixtures\wallpapers"
$exePath = if ([IO.Path]::IsPathRooted($Binary)) {
    $Binary
} else {
    Join-Path $repoRoot $Binary
}
$exePath = (Resolve-Path -LiteralPath $exePath).Path
$regPath = "HKCU:\Software\Vellium\Vellium Text Actions"

Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
Add-Type -ReferencedAssemblies System.Drawing, System.Windows.Forms -TypeDefinition @"
using System;
using System.Text;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Windows.Forms;
using System.Runtime.InteropServices;

public static class NotepadTestStage {
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left; public int Top; public int Right; public int Bottom; }

    public delegate bool EnumWindowsProc(IntPtr hwnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc cb, IntPtr lParam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
    [DllImport("user32.dll")] public static extern bool AttachThreadInput(uint idAttach, uint idAttachTo, bool fAttach);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr hwnd);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetClassNameW(IntPtr hwnd, StringBuilder sb, int max);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr ctx);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extra);
    [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);

    public static void ForceForeground(IntPtr hwnd) {
        IntPtr fg = GetForegroundWindow();
        uint dummy;
        uint fgThread = fg != IntPtr.Zero ? GetWindowThreadProcessId(fg, out dummy) : 0;
        uint curThread = GetCurrentThreadId();
        if (fgThread != 0 && fgThread != curThread) AttachThreadInput(curThread, fgThread, true);
        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd);
        if (fgThread != 0 && fgThread != curThread) AttachThreadInput(curThread, fgThread, false);
    }

    public static IntPtr FindWindowByPidAndClass(uint targetPid, string cls) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((hwnd, _) => {
            uint pid; GetWindowThreadProcessId(hwnd, out pid);
            if (pid == targetPid) {
                var sb = new StringBuilder(128); GetClassNameW(hwnd, sb, sb.Capacity);
                if (sb.ToString() == cls) { found = hwnd; return false; }
            }
            return true;
        }, IntPtr.Zero);
        return found;
    }

    public static void ClickAt(int x, int y) {
        SetCursorPos(x, y);
        System.Threading.Thread.Sleep(60);
        mouse_event(0x0002, 0, 0, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(45);
        mouse_event(0x0004, 0, 0, 0, UIntPtr.Zero);
    }

    public static void TriggerHotkey() {
        keybd_event(0x11, 0, 0, UIntPtr.Zero);
        keybd_event(0x12, 0, 0, UIntPtr.Zero);
        keybd_event(0x10, 0, 0, UIntPtr.Zero);
        keybd_event(0x20, 0, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(50);
        keybd_event(0x20, 0, 2, UIntPtr.Zero);
        keybd_event(0x10, 0, 2, UIntPtr.Zero);
        keybd_event(0x12, 0, 2, UIntPtr.Zero);
        keybd_event(0x11, 0, 2, UIntPtr.Zero);
    }

    private static GraphicsPath RoundedRect(Rectangle r, int radius) {
        var gp = new GraphicsPath();
        int d = radius * 2;
        gp.AddArc(r.Left, r.Top, d, d, 180, 90);
        gp.AddArc(r.Right - d, r.Top, d, d, 270, 90);
        gp.AddArc(r.Right - d, r.Bottom - d, d, d, 0, 90);
        gp.AddArc(r.Left, r.Bottom - d, d, d, 90, 90);
        gp.CloseFigure();
        return gp;
    }

    private static Bitmap PrepareWallpaper(string wallpaperPath, int w, int h) {
        var dest = new Bitmap(w, h, System.Drawing.Imaging.PixelFormat.Format32bppArgb);
        using (var src = Image.FromFile(wallpaperPath))
        using (var g = Graphics.FromImage(dest)) {
            g.SmoothingMode = SmoothingMode.HighQuality;
            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
            g.PixelOffsetMode = PixelOffsetMode.HighQuality;
            double scale = Math.Max((double)w / src.Width, (double)h / src.Height);
            int sw = (int)Math.Round(src.Width * scale);
            int sh = (int)Math.Round(src.Height * scale);
            int sx = (w - sw) / 2;
            int sy = (h - sh) / 2;
            g.DrawImage(src, new Rectangle(sx, sy, sw, sh));
        }
        return dest;
    }

    public static Form CreateNotepadStage(string wallpaperPath, bool darkMode, int editorOffsetX, out RichTextBox editorBox, out Bitmap wallpaperBmp) {
        const int stageW = 1280;
        const int stageH = 760;
        var bg = PrepareWallpaper(wallpaperPath, stageW, stageH);
        wallpaperBmp = bg;

        var screen = Screen.PrimaryScreen.WorkingArea;
        int stageLeft = Math.Max(screen.Left, screen.Left + (screen.Width - stageW) / 2);
        int stageTop = Math.Max(screen.Top, screen.Top + (screen.Height - stageH) / 2);

        var f = new Form();
        f.FormBorderStyle = FormBorderStyle.None;
        f.StartPosition = FormStartPosition.Manual;
        f.Bounds = new Rectangle(stageLeft, stageTop, stageW, stageH);
        f.TopMost = true;
        f.ShowInTaskbar = false;
        f.Tag = bg;
        typeof(Control).GetProperty("DoubleBuffered",
            System.Reflection.BindingFlags.Instance | System.Reflection.BindingFlags.NonPublic)
            .SetValue(f, true, null);

        // Windows 11 Notepad window bounds centered (or slightly offset left when showcasing side panels)
        int winW = 760;
        int winH = 476;
        int winX = (stageW - winW) / 2 + editorOffsetX;
        int winY = (stageH - winH) / 2;
        var win = new Rectangle(winX, winY, winW, winH);

        // Authentic Windows 11 Notepad Dark / Light palette
        Color titleBg     = darkMode ? Color.FromArgb(32, 32, 32)   : Color.FromArgb(243, 243, 243);
        Color menuBg      = darkMode ? Color.FromArgb(44, 44, 44)   : Color.FromArgb(249, 249, 249);
        Color editorBg    = darkMode ? Color.FromArgb(39, 39, 39)   : Color.FromArgb(255, 255, 255);
        Color statusBg    = darkMode ? Color.FromArgb(32, 32, 32)   : Color.FromArgb(243, 243, 243);
        Color tabActiveBg = darkMode ? Color.FromArgb(44, 44, 44)   : Color.FromArgb(249, 249, 249);
        Color borderCol   = darkMode ? Color.FromArgb(58, 255, 255, 255) : Color.FromArgb(54, 0, 0, 0);
        Color divCol      = darkMode ? Color.FromArgb(26, 255, 255, 255) : Color.FromArgb(24, 0, 0, 0);
        Color textPrimary = darkMode ? Color.FromArgb(243, 243, 243) : Color.FromArgb(26, 26, 26);
        Color textMuted   = darkMode ? Color.FromArgb(182, 182, 182) : Color.FromArgb(92, 92, 92);
        Color glyphCol    = darkMode ? Color.FromArgb(224, 224, 224) : Color.FromArgb(42, 42, 42);

        f.Paint += (s, e) => {
            var g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.TextRenderingHint = System.Drawing.Text.TextRenderingHint.ClearTypeGridFit;
            g.DrawImageUnscaled(bg, 0, 0);

            // Soft multi-pass Windows 11 elevation shadow
            for (int i = 7; i >= 1; i--) {
                var sh = new Rectangle(win.X - i * 2, win.Y + i * 3, win.Width + i * 4, win.Height + i * 4);
                using (var sp = RoundedRect(sh, 10 + i))
                using (var sb = new SolidBrush(Color.FromArgb(darkMode ? 24 : 14, 0, 0, 0))) {
                    g.FillPath(sb, sp);
                }
            }

            using (var wp = RoundedRect(win, 10)) {
                g.SetClip(wp);

                // Editor body fill
                using (var bodyBr = new SolidBrush(editorBg)) {
                    g.FillRectangle(bodyBr, win);
                }

                // 1. Tabbed titlebar (40px)
                var titleRect = new Rectangle(win.X, win.Y, win.Width, 40);
                using (var tbBr = new SolidBrush(titleBg)) {
                    g.FillRectangle(tbBr, titleRect);
                }

                // Windows 11 Notepad icon (left of tab)
                int ix = win.X + 16;
                int iy = win.Y + 12;
                using (var padBody = new SolidBrush(Color.FromArgb(28, 134, 206)))
                using (var padTop = new SolidBrush(Color.FromArgb(14, 86, 150)))
                using (var padLine = new Pen(Color.FromArgb(215, 240, 255), 1.2f))
                using (var padPath = RoundedRect(new Rectangle(ix, iy + 2, 14, 15), 2)) {
                    g.FillPath(padBody, padPath);
                    g.FillRectangle(padTop, ix + 1, iy, 12, 4);
                    g.DrawLine(padLine, ix + 3, iy + 8, ix + 11, iy + 8);
                    g.DrawLine(padLine, ix + 3, iy + 12, ix + 9, iy + 12);
                }

                // Active Notepad tab ("Notlar.txt") seamlessly merging into menu bar
                var tabRect = new Rectangle(win.X + 42, win.Y + 7, 212, 34);
                using (var tp = RoundedRect(tabRect, 7))
                using (var tabBr = new SolidBrush(tabActiveBg))
                using (var tabPen = new Pen(divCol, 1f)) {
                    g.FillPath(tabBr, tp);
                    g.DrawPath(tabPen, tp);
                }
                using (var tabFont = new Font("Segoe UI Variable", 9.0f, FontStyle.Regular))
                using (var tabTxt = new SolidBrush(textPrimary)) {
                    g.DrawString("Notlar.txt", tabFont, tabTxt, win.X + 56, win.Y + 15);
                }
                // Tab close x
                using (var xPen = new Pen(textMuted, 1.15f)) {
                    int cx = win.X + 234;
                    int cy = win.Y + 23;
                    g.DrawLine(xPen, cx - 3, cy - 3, cx + 3, cy + 3);
                    g.DrawLine(xPen, cx + 3, cy - 3, cx - 3, cy + 3);
                }
                // New tab "+" icon right beside tab
                using (var plusPen = new Pen(glyphCol, 1.2f)) {
                    int px = win.X + 270;
                    int py = win.Y + 23;
                    g.DrawLine(plusPen, px - 4, py, px + 4, py);
                    g.DrawLine(plusPen, px, py - 4, px, py + 4);
                }

                // Window caption buttons (- [] x)
                using (var capPen = new Pen(glyphCol, 1.15f)) {
                    int cy = win.Y + 20;
                    g.DrawLine(capPen, win.Right - 114, cy, win.Right - 104, cy);
                    g.DrawRectangle(capPen, win.Right - 72, cy - 5, 9, 9);
                    g.DrawLine(capPen, win.Right - 30, cy - 5, win.Right - 21, cy + 4);
                    g.DrawLine(capPen, win.Right - 21, cy - 5, win.Right - 30, cy + 4);
                }

                // 2. Classic Windows 11 Notepad menu bar (34px)
                var menuRect = new Rectangle(win.X, win.Y + 40, win.Width, 34);
                using (var mBr = new SolidBrush(menuBg)) {
                    g.FillRectangle(mBr, menuRect);
                }
                using (var mFont = new Font("Segoe UI Variable", 9.5f, FontStyle.Regular))
                using (var mTxt = new SolidBrush(textPrimary)) {
                    g.DrawString("Dosya", mFont, mTxt, win.X + 16, win.Y + 49);
                    g.DrawString("Düzenle", mFont, mTxt, win.X + 72, win.Y + 49);
                    g.DrawString("Görünüm", mFont, mTxt, win.X + 144, win.Y + 49);
                }
                // Minimal Settings gear icon on right edge of menu bar
                using (var gearPen = new Pen(textMuted, 1.2f)) {
                    int gx = win.Right - 24;
                    int gy = win.Y + 57;
                    g.DrawEllipse(gearPen, gx - 4.5f, gy - 4.5f, 9f, 9f);
                    g.DrawEllipse(gearPen, gx - 1.8f, gy - 1.8f, 3.6f, 3.6f);
                    for (int t = 0; t < 8; t++) {
                        double a = t * Math.PI / 4.0;
                        float x1 = gx + (float)(Math.Cos(a) * 4.5);
                        float y1 = gy + (float)(Math.Sin(a) * 4.5);
                        float x2 = gx + (float)(Math.Cos(a) * 6.4);
                        float y2 = gy + (float)(Math.Sin(a) * 6.4);
                        g.DrawLine(gearPen, x1, y1, x2, y2);
                    }
                }
                using (var dPen = new Pen(divCol, 1f)) {
                    g.DrawLine(dPen, win.X, win.Y + 74, win.Right, win.Y + 74);
                }

                // 3. Authentic Windows 11 Notepad bottom status bar (30px)
                int sbY = win.Bottom - 30;
                var sbRect = new Rectangle(win.X, sbY, win.Width, 30);
                using (var sbBr = new SolidBrush(statusBg)) {
                    g.FillRectangle(sbBr, sbRect);
                }
                using (var dPen = new Pen(divCol, 1f)) {
                    g.DrawLine(dPen, win.X, sbY, win.Right, sbY);
                    // Vertical separators in status bar
                    foreach (int sx in new int[] { win.X + 128, win.Right - 270, win.Right - 208, win.Right - 84 }) {
                        g.DrawLine(dPen, sx, sbY + 7, sx, win.Bottom - 7);
                    }
                }
                using (var sFont = new Font("Segoe UI Variable", 8.5f, FontStyle.Regular))
                using (var sTxt = new SolidBrush(textMuted)) {
                    g.DrawString("Sat 3, Stn 34", sFont, sTxt, win.X + 16, sbY + 7);
                    g.DrawString("172 karakter", sFont, sTxt, win.X + 142, sbY + 7);
                    g.DrawString("%100", sFont, sTxt, win.Right - 256, sbY + 7);
                    g.DrawString("Windows (CRLF)", sFont, sTxt, win.Right - 194, sbY + 7);
                    g.DrawString("UTF-8", sFont, sTxt, win.Right - 68, sbY + 7);
                }

                g.ResetClip();

                // Crisp outer frame stroke
                using (var rim = new Pen(borderCol, 1f)) {
                    g.DrawPath(rim, wp);
                }
            }
        };

        var rtb = new RichTextBox();
        rtb.BorderStyle = BorderStyle.None;
        rtb.BackColor = editorBg;
        rtb.ForeColor = textPrimary;
        rtb.Font = new Font("Consolas", 12.0f, FontStyle.Regular);
        rtb.Bounds = new Rectangle(win.X + 20, win.Y + 90, win.Width - 40, win.Height - 134);
        rtb.ScrollBars = RichTextBoxScrollBars.None;
        rtb.HideSelection = false;
        rtb.Text =
            "Vellium Text Actions - Notlar\r\n" +
            "\r\n" +
            "Metni seçtiğinde araç çubuğu imlecin hemen yanında açılır.\r\n" +
            "Kopyala, ara, çevir veya dönüştür işlemlerini tek tıkla uygula.\r\n" +
            "\r\n" +
            "Desteklenen düzenler: Yatay, Dikey (liste), Dikey (sütun), Yuvarlak.";
        f.Controls.Add(rtb);
        editorBox = rtb;
        return f;
    }

    public static void CaptureStage(Form form, string outPath) {
        System.Threading.Thread.Sleep(350);
        var rc = form.Bounds;
        using (var bmp = new Bitmap(rc.Width, rc.Height, System.Drawing.Imaging.PixelFormat.Format32bppArgb))
        using (var g = Graphics.FromImage(bmp)) {
            g.CopyFromScreen(rc.Left, rc.Top, 0, 0, rc.Size, CopyPixelOperation.SourceCopy);
            bmp.Save(outPath, System.Drawing.Imaging.ImageFormat.Png);
        }
    }
}
"@

[NotepadTestStage]::SetProcessDpiAwarenessContext([IntPtr](-4)) | Out-Null

function Stop-App {
    Get-Process -Name "vellium-text-actions" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 350
}

function Resolve-WallpaperPath([string]$name) {
    if ([IO.Path]::IsPathRooted($name) -and (Test-Path -LiteralPath $name)) {
        return $name
    }
    $candidate = Join-Path $wallpaperDir $name
    if (Test-Path -LiteralPath $candidate) { return $candidate }
    $first = Get-ChildItem -LiteralPath $wallpaperDir -File -Include *.png,*.jpg,*.jpeg,*.webp -ErrorAction SilentlyContinue | Sort-Object Name | Select-Object -First 1
    if ($null -ne $first) { return $first.FullName }
    throw "No wallpaper found in $wallpaperDir"
}

function Get-LayoutId([string]$name) {
    switch ($name) {
        "Horizontal"    { return [uint32]0 }
        "Radial"        { return [uint32]1 }
        "VerticalList"  { return [uint32]2 }
        "VerticalStack" { return [uint32]3 }
        default         { throw "Unknown layout: $name" }
    }
}

function Get-ThemeId([string]$name) {
    switch ($name) {
        "Glass"   { return [uint32]0 }
        "Amoled"  { return [uint32]1 }
        "White"   { return [uint32]2 }
        "Mica"    { return [uint32]3 }
        "Acrylic" { return [uint32]4 }
        "Gray"    { return [uint32]5 }
        default   { throw "Unknown theme: $name" }
    }
}

function Set-StagePrefs([uint32]$layoutId, [uint32]$themeId, [string]$lang = "tr") {
    # Curated 6 default actions (Cut, Copy, Paste, Search, Translate, More)
    [uint32]$bits = 0xB7
    $bits = $bits -bor (($layoutId -band 1) -shl 12)
    $bits = $bits -bor ((($layoutId -shr 1) -band 1) -shl 31)
    $bits = $bits -bor (($themeId -band 7) -shl 26)
    $signed = [BitConverter]::ToInt32([BitConverter]::GetBytes($bits), 0)
    if (-not (Test-Path $regPath)) { New-Item -Path $regPath -Force | Out-Null }
    Set-ItemProperty -Path $regPath -Name "Preferences" -Value $signed -Type DWord
    Set-ItemProperty -Path $regPath -Name "Language" -Value $lang -Type String
    Set-ItemProperty -Path $regPath -Name "PreviewBackdrop" -Value 0 -Type DWord
}

function Invoke-StageCapture(
    [string]$wpName,
    [string]$layoutName,
    [string]$themeName,
    [string]$modeName,
    [bool]$openMorePanel,
    [string]$outFile
) {
    $wpPath = Resolve-WallpaperPath $wpName
    $darkMode = switch ($modeName) {
        "Dark"  { $true }
        "Light" { $false }
        default { -not ($wpPath -match "light") }
    }
    $layoutId = Get-LayoutId $layoutName
    $themeId = Get-ThemeId $themeName

    Stop-App
    Set-StagePrefs $layoutId $themeId "tr"

    $proc = Start-Process -FilePath $exePath -ArgumentList "--background" -WorkingDirectory (Split-Path $exePath) -PassThru
    $rtb = $null
    $wpBmp = $null
    $offsetX = if ($openMorePanel -and ($layoutId -eq 2 -or $layoutId -eq 3)) { -90 } else { 0 }
    $form = [NotepadTestStage]::CreateNotepadStage($wpPath, $darkMode, $offsetX, [ref]$rtb, [ref]$wpBmp)
    try {
        $tb = [IntPtr]::Zero
        for ($i = 0; $i -lt 50; $i++) {
            Start-Sleep -Milliseconds 80
            $tb = [NotepadTestStage]::FindWindowByPidAndClass([uint32]$proc.Id, "VelliumTextActionsToolbar")
            if ($tb -ne [IntPtr]::Zero) { break }
        }
        if ($tb -eq [IntPtr]::Zero) { throw "Toolbar HWND not found for $layoutName/$themeName" }

        $form.Show()
        [System.Windows.Forms.Application]::DoEvents()
        [NotepadTestStage]::ForceForeground($form.Handle)
        $rtb.Focus() | Out-Null
        [System.Windows.Forms.Application]::DoEvents()
        Start-Sleep -Milliseconds 220

        # Select realistic Turkish phrase inside Windows 11 Notepad
        $phrase = if ($layoutId -eq 2 -or $layoutId -eq 3) { "araç çubuğu" } else { "araç çubuğu imlecin hemen yanında" }
        $idx = $rtb.Text.IndexOf($phrase)
        if ($idx -lt 0) { $idx = 0; $phrase = "Vellium Text Actions" }
        $rtb.Select($idx, $phrase.Length)
        [System.Windows.Forms.Application]::DoEvents()
        Start-Sleep -Milliseconds 120

        # Place cursor cleanly near end of selection (for vertical) or center (for horizontal/radial)
        $charIdx = if ($layoutId -eq 2 -or $layoutId -eq 3) { $idx + $phrase.Length } else { $idx + [int]($phrase.Length / 2) }
        $localPt = $rtb.GetPositionFromCharIndex($charIdx)
        $screenPt = $rtb.PointToScreen((New-Object System.Drawing.Point ($localPt.X + 8), ($localPt.Y + 10)))
        [NotepadTestStage]::SetCursorPos($screenPt.X, $screenPt.Y) | Out-Null
        Start-Sleep -Milliseconds 70
        [NotepadTestStage]::TriggerHotkey()

        $vis = $false
        for ($i = 0; $i -lt 45; $i++) {
            Start-Sleep -Milliseconds 80
            if ([NotepadTestStage]::IsWindowVisible($tb)) { $vis = $true; break }
        }
        if (-not $vis) { throw "Toolbar did not appear for $layoutName/$themeName" }
        Start-Sleep -Milliseconds 300

        $r = New-Object NotepadTestStage+RECT
        [void][NotepadTestStage]::GetWindowRect($tb, [ref]$r)
        $rowCount = 6

        if ($openMorePanel -and ($layoutId -eq 2 -or $layoutId -eq 3)) {
            $rowH = ($r.Bottom - $r.Top - 12) / $rowCount
            $cx = [int](($r.Left + $r.Right) / 2)
            $moreY = [int]($r.Top + 6 + $rowH * ($rowCount - 0.5))
            [NotepadTestStage]::ClickAt($cx, $moreY)
            Start-Sleep -Milliseconds 360
            $r2 = New-Object NotepadTestStage+RECT
            [void][NotepadTestStage]::GetWindowRect($tb, [ref]$r2)
            [NotepadTestStage]::SetCursorPos(($r2.Right - 140), ($r2.Top + 22)) | Out-Null
            Start-Sleep -Milliseconds 140
        } elseif ($layoutId -eq 2 -or $layoutId -eq 3) {
            $rowH = ($r.Bottom - $r.Top - 12) / $rowCount
            $cx = [int](($r.Left + $r.Right) / 2)
            $copyY = [int]($r.Top + 6 + $rowH * 1.5)
            [NotepadTestStage]::SetCursorPos($cx, $copyY) | Out-Null
            Start-Sleep -Milliseconds 140
        } elseif ($layoutId -eq 0) {
            $cellW = ($r.Right - $r.Left - 16) / $rowCount
            $copyX = [int]($r.Left + 8 + $cellW * 1.5)
            $cy = [int](($r.Top + $r.Bottom) / 2)
            [NotepadTestStage]::SetCursorPos($copyX, $cy) | Out-Null
            Start-Sleep -Milliseconds 140
        } else {
            # Radial wheel: hover top-right wedge (Copy, 60 deg clockwise from 12 o'clock)
            $cx = ($r.Left + $r.Right) / 2.0
            $cy = ($r.Top + $r.Bottom) / 2.0
            $rad = ($r.Right - $r.Left) * 0.34
            $hx = [int]($cx + [Math]::Sin([Math]::PI / 3.0) * $rad)
            $hy = [int]($cy - [Math]::Cos([Math]::PI / 3.0) * $rad)
            [NotepadTestStage]::SetCursorPos($hx, $hy) | Out-Null
            Start-Sleep -Milliseconds 140
        }

        $outDir = Split-Path -Parent $outFile
        if ($outDir -and -not (Test-Path $outDir)) { New-Item -ItemType Directory -Path $outDir -Force | Out-Null }
        [NotepadTestStage]::CaptureStage($form, $outFile)
        Write-Output "CAPTURED=$outFile"
    } finally {
        $form.Close()
        $form.Dispose()
        if ($null -ne $wpBmp) { $wpBmp.Dispose() }
        Stop-App
    }
}

$backupNames = @("Preferences", "Language", "AccentColor", "TransformMask", "TransformOrder", "MoreMask", "MoreOrder", "PreviewBackdrop", "Theme")
$backup = @{}
if (Test-Path $regPath) {
    $props = Get-ItemProperty -Path $regPath -ErrorAction SilentlyContinue
    foreach ($n in $backupNames) {
        if ($null -ne $props.$n) { $backup[$n] = $props.$n }
    }
}

try {
    if ($Suite) {
        $dir = if ($SuiteOutputDir) { $SuiteOutputDir } else { Join-Path $repoRoot "dist\visual-proof" }
        New-Item -ItemType Directory -Path $dir -Force | Out-Null
        Invoke-StageCapture "win11-dark-obsidian.png"  "VerticalList"  "Glass"   "Dark"  $true  (Join-Path $dir "stage_01_dark_obsidian_vlist_sidepanel.png")
        Invoke-StageCapture "win11-dark-blue.png"      "VerticalStack" "Acrylic" "Dark"  $true  (Join-Path $dir "stage_02_dark_blue_vstack_sidepanel.png")
        Invoke-StageCapture "win11-dark-gold.jpg"      "Radial"        "Glass"   "Dark"  $false (Join-Path $dir "stage_03_dark_gold_radial.png")
        Invoke-StageCapture "win11-light-blue.jpg"     "Horizontal"    "White"   "Light" $false (Join-Path $dir "stage_04_light_blue_horizontal.png")
        Invoke-StageCapture "win11-light-rose.png"     "VerticalList"  "White"   "Light" $true  (Join-Path $dir "stage_05_light_rose_vlist_sidepanel.png")
        Invoke-StageCapture "win11-dark-prism.jpg"     "Horizontal"    "Glass"   "Dark"  $false (Join-Path $dir "stage_06_dark_prism_horizontal.png")
        Write-Output "VISUAL_STAGE_SUITE_OK"
    } else {
        $out = if ($OutputPath) { $OutputPath } else { Join-Path $repoRoot "dist\visual-proof\stage_capture.png" }
        Invoke-StageCapture $Wallpaper $Layout $Theme $NotepadMode $OpenMore.IsPresent $out
    }
} finally {
    Stop-App
    if (-not (Test-Path $regPath)) { New-Item -Path $regPath -Force | Out-Null }
    foreach ($n in $backupNames) {
        if ($backup.ContainsKey($n)) {
            $val = $backup[$n]
            if ($val -is [string]) {
                Set-ItemProperty -Path $regPath -Name $n -Value $val -Type String
            } elseif ($val -is [byte[]]) {
                Set-ItemProperty -Path $regPath -Name $n -Value $val -Type Binary
            } else {
                $u32 = [uint32]$val
                $signed = [BitConverter]::ToInt32([BitConverter]::GetBytes($u32), 0)
                Set-ItemProperty -Path $regPath -Name $n -Value $signed -Type DWord
            }
        } else {
            Remove-ItemProperty -Path $regPath -Name $n -ErrorAction SilentlyContinue
        }
    }
}
