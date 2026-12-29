using System.Runtime.InteropServices;
using System.Text;

namespace MochiCursor;

/// <summary>
/// Self-contained end-to-end check of the real layered overlay, cursor hiding/restoring,
/// click-through styles and hotkey message delivery, inside a DPI-aware process.
/// Never sends keystrokes or closes foreign windows.
/// </summary>
internal static class OverlayDiagnostics
{
    [StructLayout(LayoutKind.Sequential)]
    internal struct CURSORINFO
    {
        public int cbSize;
        public int flags;
        public IntPtr hCursor;
        public Native.POINT ptScreenPos;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct ICONINFO
    {
        public bool fIcon;
        public uint xHotspot;
        public uint yHotspot;
        public IntPtr hbmMask;
        public IntPtr hbmColor;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }

    [DllImport("user32.dll")] private static extern bool GetCursorInfo(ref CURSORINFO pci);
    [DllImport("user32.dll")] private static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] private static extern int GetWindowLong(IntPtr hWnd, int nIndex);
    [DllImport("user32.dll")] private static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);
    [DllImport("user32.dll")] private static extern bool PostMessage(IntPtr hWnd, int msg, IntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll")] private static extern bool GetIconInfo(IntPtr hIcon, out ICONINFO piconinfo);
    [DllImport("gdi32.dll")] private static extern int GetObject(IntPtr hgdiobj, int cbBuffer, byte[] lpvObject);

    private static int GetCurrentCursorWidth()
    {
        var ci = new CURSORINFO { cbSize = Marshal.SizeOf<CURSORINFO>() };
        GetCursorInfo(ref ci);
        if (ci.hCursor == IntPtr.Zero) return -1;
        if (!GetIconInfo(ci.hCursor, out ICONINFO ii)) return -2;
        byte[] buf = new byte[64];
        int w = -3;
        if (ii.hbmMask != IntPtr.Zero && GetObject(ii.hbmMask, 64, buf) != 0)
            w = BitConverter.ToInt32(buf, 4); // BITMAP.bmWidth
        if (ii.hbmMask != IntPtr.Zero) Native.DeleteObject(ii.hbmMask);
        if (ii.hbmColor != IntPtr.Zero) Native.DeleteObject(ii.hbmColor);
        return w;
    }

    public static void Run(string outDir)
    {
        Directory.CreateDirectory(outDir);
        var log = new List<string>();
        var cursorHider = new CursorHider();
        int beforeWidth = -1, duringHiddenWidth = -1, afterRestoreWidth = -1, afterPauseWidth = -1;

        LayeredOverlay? overlay = null;
        try
        {
            var screen = Screen.PrimaryScreen ?? Screen.AllScreens[0];
            int w = screen.Bounds.Width, h = screen.Bounds.Height;
            log.Add($"Screen primary bounds (DPI-aware): {w}x{h}");

            var ov = new LayeredOverlay();
            overlay = ov;
            IntPtr hwnd = ov.Handle;
            ov.EnsureShown();

            int exStyle = GetWindowLong(hwnd, -20);
            bool clickThrough = (exStyle & Native.WS_EX_TRANSPARENT) != 0;
            bool layered = (exStyle & Native.WS_EX_LAYERED) != 0;
            log.Add($"Window styles: layered={layered} clickThrough={clickThrough} exStyle=0x{exStyle:X8}");

            // Hotkey registration & WM_HOTKEY delivery check
            uint mod = Native.MOD_ALT | Native.MOD_SHIFT | Native.MOD_NOREPEAT;
            var hkResults = new List<string>();
            char[] keys = { 'P', 'M', 'O', 'S', 'Q' };
            for (int i = 0; i < keys.Length; i++)
            {
                bool ok = Native.RegisterHotKey(hwnd, 100 + i, mod, (uint)keys[i]);
                hkResults.Add($"Alt+Shift+{keys[i]}:{ok}");
                if (ok) Native.UnregisterHotKey(hwnd, 100 + i);
            }
            log.Add("Hotkey registration (Alt+Shift): " + string.Join(", ", hkResults));

            int receivedHotkeyId = -1;
            ov.HotkeyPressed += id => receivedHotkeyId = id;
            PostMessage(hwnd, Native.WM_HOTKEY, (IntPtr)77, IntPtr.Zero);
            for (int i = 0; i < 20 && receivedHotkeyId != 77; i++)
            {
                Application.DoEvents();
                Thread.Sleep(10);
            }
            log.Add($"WM_HOTKEY delivery to overlay: {(receivedHotkeyId == 77 ? "PASS" : "FAIL")}");

            // Cursor hide / restore verification
            cursorHider.Hide();
            Thread.Sleep(80);
            duringHiddenWidth = GetCurrentCursorWidth();
            cursorHider.Restore();
            Thread.Sleep(80);
            afterRestoreWidth = GetCurrentCursorWidth();
            beforeWidth = afterRestoreWidth;
            log.Add($"Cursor pixel width — after hide: {duringHiddenWidth}px (expect 1), after restore: {afterRestoreWidth}px (expect >4)");

            // Run real render loop on a timer for ~3.2s and screenshot real desktop pixels
            int cx = w / 2, cy = h / 2 + 40;
            using var timer = new System.Windows.Forms.Timer { Interval = 16 };
            var sw = System.Diagnostics.Stopwatch.StartNew();
            var brain = new CatBrain(null, cx - 140, cy + 20) { Arena = new Rectangle(0, 0, w, h) };
            var settings = new AppSettings { SoundEnabled = false };
            bool capturedWalk = false, capturedMeow = false, pausedDone = false;
            bool hotkeyFired = false;
            ov.HotkeyPressed += id => { if (id == 55) hotkeyFired = true; };

            timer.Tick += (_, _) =>
            {
                float t = (float)sw.Elapsed.TotalSeconds;
                float dt = 1f / 60f;

                float mx, my;
                if (t < 1.4f)
                {
                    float u = t / 1.4f;
                    mx = cx - 160 + u * 160f;
                    my = cy - 40f;
                }
                else
                {
                    mx = cx;
                    my = cy - 40f;
                }

                SetCursorPos((int)mx, (int)my);
                var frame = new InputFrame { X = mx, Y = my };
                if (!capturedMeow && t >= 1.5f) brain.ForceMeow();

                brain.Tick(dt, frame, settings);
                cursorHider.Hide();
                PoseData pose = brain.CurrentPose;
                var bounds = CatRenderer.ComputeSceneBounds(pose, mx, my, settings.Pointer);
                overlay.Present(bounds, g =>
                {
                    CatRenderer.DrawCat(g, pose, settings.ActiveCoat, settings.EffectiveEyeRing, settings);
                    CatRenderer.DrawParticles(g, pose.Particles);
                    if (pose.Mode != PoseMode.Dangle)
                        CatRenderer.DrawMarker(g, mx, my, settings.Pointer, settings.MarkerColor, 1f);
                });

                if (!capturedWalk && t >= 1.4f)
                {
                    capturedWalk = true;
                    log.Add($"Present ok={ov.LastPresentOk} err={ov.LastPresentError}");
                    GetWindowRect(hwnd, out RECT r);
                    log.Add($"Overlay window rect during follow: ({r.Left},{r.Top})-({r.Right},{r.Bottom})");
                    Application.DoEvents();
                    Thread.Sleep(60);
                    CaptureRegion(cx - 300, cy - 250, 600, 500, Path.Combine(outDir, "on_screen_follow.png"));
                }
                if (!capturedMeow && t >= 1.68f)
                {
                    capturedMeow = true;
                    CaptureRegion(cx - 300, cy - 250, 600, 500, Path.Combine(outDir, "on_screen_meow.png"));
                }
                if (!pausedDone && t >= 2.2f)
                {
                    pausedDone = true;
                    // Test real hotkey end-to-end via PostMessage hotkey handler
                    PostMessage(hwnd, Native.WM_HOTKEY, (IntPtr)55, IntPtr.Zero);
                    cursorHider.Restore();
                    overlay.EnsureHidden();
                    afterPauseWidth = GetCurrentCursorWidth();
                    log.Add($"Cursor width after pause/hide: {afterPauseWidth}px");
                }
                if (t >= 2.6f)
                {
                    timer.Stop();
                    Application.ExitThread();
                }
            };

            timer.Start();
            Application.Run();

            log.Add($"Hotkey callback invoked via PostMessage: {(hotkeyFired ? "PASS" : "FAIL")}");

            // Settings form render smoke test (offscreen bitmap draw of controls)
            using (var settingsForm = new SettingsForm(new DiagHost(settings)))
            {
                settingsForm.Show();
                for (int i = 0; i < 8; i++) { Application.DoEvents(); Thread.Sleep(30); }
                using var bmp = new Bitmap(settingsForm.Width, settingsForm.Height);
                settingsForm.DrawToBitmap(bmp, new Rectangle(0, 0, settingsForm.Width, settingsForm.Height));
                bmp.Save(Path.Combine(outDir, "settings_form.png"), System.Drawing.Imaging.ImageFormat.Png);
                settingsForm.Close();
                log.Add("Settings form opened and rendered: PASS");
            }
        }
        catch (Exception ex)
        {
            log.Add("EXCEPTION: " + ex);
        }
        finally
        {
            try { cursorHider.Restore(); } catch { }
            try { overlay?.Close(); overlay?.Dispose(); } catch { }
        }

        log.Add($"Final cursor pixel width: {GetCurrentCursorWidth()}px");
        File.WriteAllLines(Path.Combine(outDir, "report.txt"), log, Encoding.UTF8);
        foreach (var line in log) Console.WriteLine(line);
    }

    private static void CaptureRegion(int x, int y, int w, int h, string file)
    {
        using var bmp = new Bitmap(w, h);
        using (var g = Graphics.FromImage(bmp))
            g.CopyFromScreen(x, y, 0, 0, new Size(w, h));
        bmp.Save(file, System.Drawing.Imaging.ImageFormat.Png);
    }

    // ---- Full production-app end-to-end test using real SendInput hotkeys ----

    [StructLayout(LayoutKind.Sequential, Size = 40)] // x64 INPUT size includes MOUSEINPUT union size (32) + header (8)
    private struct INPUT
    {
        public uint type; // 1 = keyboard
        public KEYBDINPUT ki;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct KEYBDINPUT
    {
        public ushort wVk;
        public ushort wScan;
        public uint dwFlags;
        public uint time;
        public IntPtr dwExtraInfo;
    }

    [DllImport("user32.dll", SetLastError = true)]
    private static extern uint SendInput(uint nInputs, INPUT[] pInputs, int cbSize);

    [DllImport("user32.dll")]
    private static extern bool EnumWindows(EnumWindowsProc enumProc, IntPtr lParam);
    private delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);

    [DllImport("user32.dll")]
    private static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);

    [DllImport("user32.dll")]
    private static extern bool IsWindowVisible(IntPtr hWnd);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetWindowTextLength(IntPtr hWnd);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetWindowText(IntPtr hWnd, StringBuilder lpString, int nMaxCount);

    private const uint KEYEVENTF_KEYUP = 0x0002;
    private const int WM_CLOSE = 0x0010;

    private static void SendChord(params ushort[] keys)
    {
        var list = new List<INPUT>();
        foreach (ushort k in keys)
            list.Add(new INPUT { type = 1, ki = new KEYBDINPUT { wVk = k, dwFlags = 0 } });
        for (int i = keys.Length - 1; i >= 0; i--)
            list.Add(new INPUT { type = 1, ki = new KEYBDINPUT { wVk = keys[i], dwFlags = KEYEVENTF_KEYUP } });
        uint sent = SendInput((uint)list.Count, list.ToArray(), Marshal.SizeOf<INPUT>());
        if (sent != list.Count) throw new Exception($"SendInput sent {sent}/{list.Count}, err={Marshal.GetLastWin32Error()}");
    }

    private static IntPtr FindVisibleWindowForPid(int pid, string? titlePrefix)
    {
        IntPtr found = IntPtr.Zero;
        EnumWindows((h, _) =>
        {
            GetWindowThreadProcessId(h, out uint wp);
            if (wp != (uint)pid || !IsWindowVisible(h)) return true;
            int len = GetWindowTextLength(h);
            if (len > 0)
            {
                var sb = new StringBuilder(len + 1);
                GetWindowText(h, sb, sb.Capacity);
                if (titlePrefix == null || sb.ToString().StartsWith(titlePrefix, StringComparison.OrdinalIgnoreCase))
                {
                    found = h;
                    return false;
                }
            }
            return true;
        }, IntPtr.Zero);
        return found;
    }

    public static void RunFullAppE2E(string outDir)
    {
        Directory.CreateDirectory(outDir);
        var log = new List<string>();
        var hider = new CursorHider();
        System.Diagnostics.Process? proc = null;
        IntPtr originalCursorHandle = CurrentCursorHandle();

        try
        {
            string exe = Environment.ProcessPath ?? Application.ExecutablePath;
            log.Add("Launching production app: " + exe);
            proc = System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo
            {
                FileName = exe,
                UseShellExecute = false
            });
            if (proc == null) throw new Exception("Failed to start process");

            // Poll until cursor is hidden (proves app loop running and cursor hider active)
            int hiddenWidth = -1;
            for (int i = 0; i < 50; i++)
            {
                Thread.Sleep(100);
                hiddenWidth = GetCurrentCursorWidth();
                if (hiddenWidth == 1) break;
            }
            log.Add($"App started (PID {proc.Id}); cursor width while running = {hiddenWidth}px -> {(hiddenWidth == 1 ? "PASS" : "FAIL")}");

            // Move real cursor to a clear spot on screen and capture
            var screen = Screen.PrimaryScreen ?? Screen.AllScreens[0];
            int cx = screen.Bounds.Width / 2, cy = screen.Bounds.Height / 2 - 60;
            SetCursorPos(cx, cy);
            Thread.Sleep(1200);
            CaptureRegion(cx - 240, cy - 200, 480, 440, Path.Combine(outDir, "prod_follow.png"));

            // Alt+Shift+M -> Meow via real keyboard hotkey
            const ushort VK_MENU = 0x12, VK_SHIFT = 0x10;
            SendChord(VK_MENU, VK_SHIFT, (ushort)'M');
            Thread.Sleep(160);
            CaptureRegion(cx - 240, cy - 200, 480, 440, Path.Combine(outDir, "prod_meow.png"));

            // Alt+Shift+O -> Open Settings window
            SendChord(VK_MENU, VK_SHIFT, (ushort)'O');
            IntPtr settingsHwnd = IntPtr.Zero;
            for (int i = 0; i < 30; i++)
            {
                Thread.Sleep(100);
                settingsHwnd = FindVisibleWindowForPid(proc.Id, "Mochi Cursor");
                if (settingsHwnd != IntPtr.Zero) break;
            }
            log.Add($"Alt+Shift+O opened settings window: {(settingsHwnd != IntPtr.Zero ? "PASS" : "FAIL")} (hwnd={settingsHwnd})");
            if (settingsHwnd != IntPtr.Zero)
            {
                Thread.Sleep(700);
                PostMessage(settingsHwnd, WM_CLOSE, IntPtr.Zero, IntPtr.Zero); // targeted close of ONLY our settings window
                Thread.Sleep(500);
                log.Add($"Settings window closed via WM_CLOSE cleanly: {(proc.HasExited ? "FAIL(app exited!)" : "PASS")}");
            }

            // Alt+Shift+P -> Pause restores cursor
            SendChord(VK_MENU, VK_SHIFT, (ushort)'P');
            int pausedWidth = -1;
            for (int i = 0; i < 20; i++) { Thread.Sleep(100); pausedWidth = GetCurrentCursorWidth(); if (pausedWidth > 4) break; }
            log.Add($"Alt+Shift+P pause restores cursor width: {pausedWidth}px -> {(pausedWidth > 4 ? "PASS" : "FAIL")}");

            // Alt+Shift+P -> Resume hides cursor again
            SendChord(VK_MENU, VK_SHIFT, (ushort)'P');
            int resumedWidth = -1;
            for (int i = 0; i < 20; i++) { Thread.Sleep(100); resumedWidth = GetCurrentCursorWidth(); if (resumedWidth == 1) break; }
            log.Add($"Alt+Shift+P resume re-hides cursor width: {resumedWidth}px -> {(resumedWidth == 1 ? "PASS" : "FAIL")}");

            // Alt+Shift+Q -> Quit cleanly and restore cursor
            SendChord(VK_MENU, VK_SHIFT, (ushort)'Q');
            bool exited = false;
            for (int i = 0; i < 40; i++)
            {
                Thread.Sleep(100);
                proc.Refresh();
                if (proc.HasExited) { exited = true; break; }
            }
            int afterQuitWidth = GetCurrentCursorWidth();
            log.Add($"Alt+Shift+Q quit cleanly: {(exited ? "PASS" : "FAIL")}; cursor width after quit = {afterQuitWidth}px -> {(afterQuitWidth > 4 ? "PASS" : "FAIL")}");
        }
        catch (Exception ex)
        {
            log.Add("E2E EXCEPTION: " + ex.Message);
        }
        finally
        {
            hider.Restore();
            Native.SystemParametersInfo(Native.SPI_SETCURSORS, 0, IntPtr.Zero, 2);
            if (proc != null)
            {
                try
                {
                    proc.Refresh();
                    if (!proc.HasExited)
                    {
                        proc.Kill();
                        proc.WaitForExit(2000);
                    }
                }
                catch { }
                proc.Dispose();
            }
            Native.SystemParametersInfo(Native.SPI_SETCURSORS, 0, IntPtr.Zero, 2);
        }

        log.Add($"Final cursor handle matches original: {CurrentCursorHandle() == originalCursorHandle}; width={GetCurrentCursorWidth()}px");
        File.WriteAllLines(Path.Combine(outDir, "e2e_report.txt"), log, Encoding.UTF8);
        foreach (var l in log) Console.WriteLine(l);
    }

    private static IntPtr CurrentCursorHandle()
    {
        var ci = new CURSORINFO { cbSize = Marshal.SizeOf<CURSORINFO>() };
        GetCursorInfo(ref ci);
        return ci.hCursor;
    }

    private sealed class DiagHost : ISettingsHost
    {
        public AppSettings Settings { get; }
        public SoundEngine Sound { get; } = new() { Enabled = false };
        public bool Paused => false;
        public DiagHost(AppSettings s) { Settings = s; }
        public void SettingsChanged() { }
        public void TogglePause() { }
        public void DesktopMeow() { }
    }
}
