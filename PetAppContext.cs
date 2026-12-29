using System.Diagnostics;
using System.Drawing.Drawing2D;

namespace MochiCursor;

public sealed class PetAppContext : ApplicationContext, ISettingsHost
{
    private const int HK_PAUSE = 1;
    private const int HK_MEOW = 2;
    private const int HK_SETTINGS = 3;
    private const int HK_SOUND = 4;
    private const int HK_QUIT = 5;

    private readonly AppSettings _settings;
    public AppSettings Settings => _settings;

    private readonly SoundEngine _sound;
    public SoundEngine Sound => _sound;

    private readonly InputMonitor _input = new();
    private readonly CursorHider _cursorHider = new();
    private readonly CatBrain _brain;
    private readonly LayeredOverlay _overlay;
    private readonly NotifyIcon _tray;
    private readonly ContextMenuStrip _menu;
    private readonly System.Windows.Forms.Timer _timer = new() { Interval = 16 };
    private readonly Stopwatch _stopwatch = new();
    private SettingsForm? _settingsForm;
    private Icon? _trayIcon;
    private bool _paused;
    private bool _exiting;
    private float _markerScale = 1f, _markerScaleVel;

    public bool Paused => _paused;

    public PetAppContext()
    {
        _settings = AppSettings.Load();
        _sound = new SoundEngine { Enabled = _settings.SoundEnabled, Volume = _settings.Volume };
        _brain = new CatBrain(_sound);

        Native.GetCursorPos(out Native.POINT p);
        _brain.X = p.X - 30f;
        _brain.Y = p.Y + 40f;
        _brain.ResetMouseBaseline(p.X, p.Y);
        _brain.Arena = SystemInformation.VirtualScreen;

        _overlay = new LayeredOverlay();
        _ = _overlay.Handle; // force handle creation

        _overlay.HotkeyPressed += OnHotkey;
        _overlay.SessionEnding += () => _cursorHider.Restore();

        _input.Start();
        RegisterHotkeys();

        _menu = BuildTrayMenu();
        _tray = new NotifyIcon
        {
            Text = "Mochi Cursor",
            ContextMenuStrip = _menu,
            Visible = true
        };
        UpdateTrayIcon();
        _tray.MouseClick += (_, e) =>
        {
            if (e.Button == MouseButtons.Left) OpenSettings();
        };

        _timer.Tick += (_, _) => Tick();
        AppDomain.CurrentDomain.ProcessExit += (_, _) => _cursorHider.Restore();
        Application.ApplicationExit += (_, _) => _cursorHider.Restore();

        Native.timeBeginPeriod(1);
        _settings.ApplyAutostart();
        _overlay.SetExcludeFromCapture(_settings.ExcludeFromCapture);
        _overlay.EnsureShown();

        _stopwatch.Restart();
        _timer.Start();
    }

    public bool HotkeysRegistered { get; private set; }

    private void RegisterHotkeys()
    {
        HotkeyInfo.Pause = RegisterOne(HK_PAUSE, 'P', "Alt+Shift+P") ?? "Tray menu";
        HotkeyInfo.Meow = RegisterOne(HK_MEOW, 'M', "Alt+Shift+M") ?? "Menu button";
        HotkeyInfo.Settings = RegisterOne(HK_SETTINGS, 'O', "Alt+Shift+O") ?? "Tray icon";
        HotkeyInfo.Sound = RegisterOne(HK_SOUND, 'S', "Alt+Shift+S") ?? "Tray menu";
        HotkeyInfo.Quit = RegisterOne(HK_QUIT, 'Q', "Alt+Shift+Q") ?? "Tray menu";
        HotkeysRegistered = true;
    }

    private string? RegisterOne(int id, char key, string primaryLabel)
    {
        uint[] mods = { Native.MOD_ALT | Native.MOD_SHIFT | Native.MOD_NOREPEAT, Native.MOD_CONTROL | Native.MOD_ALT | Native.MOD_SHIFT | Native.MOD_NOREPEAT, Native.MOD_CONTROL | Native.MOD_ALT | Native.MOD_NOREPEAT };
        string[] prefixes = { "Alt+Shift", "Ctrl+Alt+Shift", "Ctrl+Alt" };
        for (int i = 0; i < mods.Length; i++)
        {
            if (Native.RegisterHotKey(_overlay.Handle, id, mods[i], (uint)key))
                return i == 0 ? primaryLabel : prefixes[i] + "+" + key;
        }
        return null;
    }

    private void UnregisterHotkeys()
    {
        for (int i = 1; i <= 5; i++) Native.UnregisterHotKey(_overlay.Handle, i);
    }

    private void OnHotkey(int id)
    {
        switch (id)
        {
            case HK_PAUSE: TogglePause(); break;
            case HK_MEOW: DoDesktopMeow(); break;
            case HK_SETTINGS: OpenSettings(); break;
            case HK_SOUND:
                _settings.SoundEnabled = !_settings.SoundEnabled;
                _sound.Enabled = _settings.SoundEnabled;
                _settings.Save();
                break;
            case HK_QUIT: ExitApp(); break;
        }
    }

    private void Tick()
    {
        float dt = (float)_stopwatch.Elapsed.TotalSeconds;
        _stopwatch.Restart();
        if (dt > 0.06f) dt = 0.06f;
        if (dt <= 0f || _paused) return;

        InputFrame f = _input.Poll();

        // Marker click bounce spring
        if (f.LeftPressed || f.RightPressed) _markerScaleVel += 5.5f;
        _markerScaleVel += (-260f * (_markerScale - 1f) - 15f * _markerScaleVel) * dt;
        _markerScale += _markerScaleVel * dt;

        _brain.Arena = SystemInformation.VirtualScreen;
        _brain.Tick(dt, f, _settings);

        bool wantHide = _settings.Pointer != PointerMode.Native;
        if (wantHide && !_cursorHider.IsHidden) _cursorHider.Hide();
        else if (!wantHide && _cursorHider.IsHidden) _cursorHider.Restore();

        _overlay.SetExcludeFromCapture(_settings.ExcludeFromCapture);
        _overlay.EnsureShown();

        PoseData pose = _brain.CurrentPose;
        RectangleF bounds = CatRenderer.ComputeSceneBounds(pose, f.X, f.Y, _settings.Pointer);
        CoatStyle coat = _settings.ActiveCoat;
        Color eyeRing = _settings.EffectiveEyeRing;

        _overlay.Present(bounds, g =>
        {
            CatRenderer.DrawCat(g, pose, coat, eyeRing, _settings);
            CatRenderer.DrawParticles(g, pose.Particles);
            if (pose.Mode != PoseMode.Dangle)
                CatRenderer.DrawMarker(g, f.X, f.Y, _settings.Pointer, _settings.MarkerColor, _markerScale);
        });
    }

    public void SettingsChanged()
    {
        _sound.Enabled = _settings.SoundEnabled;
        _sound.Volume = _settings.Volume;
        _overlay.SetExcludeFromCapture(_settings.ExcludeFromCapture);
        UpdateTrayIcon();
    }

    public void TogglePause()
    {
        _paused = !_paused;
        if (_paused)
        {
            _cursorHider.Restore();
            _overlay.EnsureHidden();
            _tray.Text = "Mochi Cursor (paused)";
        }
        else
        {
            Native.GetCursorPos(out Native.POINT p);
            _brain.ResetMouseBaseline(p.X, p.Y);
            _stopwatch.Restart();
            _tray.Text = "Mochi Cursor — " + HotkeyInfo.Pause + " to pause";
        }
    }

    public void DesktopMeow() => DoDesktopMeow();

    private void DoDesktopMeow()
    {
        if (_paused) return;
        Native.GetCursorPos(out Native.POINT p);
        _brain.MouseX = p.X;
        _brain.MouseY = p.Y;
        _brain.ForceMeow();
    }

    private ContextMenuStrip BuildTrayMenu()
    {
        var menu = new ContextMenuStrip { Font = new Font("Segoe UI", 9f) };
        menu.Opening += (_, _) => RebuildMenuItems(menu);
        RebuildMenuItems(menu);
        return menu;
    }

    private void RebuildMenuItems(ContextMenuStrip menu)
    {
        menu.Items.Clear();

        var header = new ToolStripMenuItem("Mochi Cursor — Settings") { Font = new Font("Segoe UI", 9.5f, FontStyle.Bold) };
        header.Click += (_, _) => OpenSettings();
        menu.Items.Add(header);
        menu.Items.Add(new ToolStripSeparator());

        var pauseItem = new ToolStripMenuItem(_paused ? $"Resume cat   ({HotkeyInfo.Pause})" : $"Pause cat   ({HotkeyInfo.Pause})");
        pauseItem.Click += (_, _) => TogglePause();
        menu.Items.Add(pauseItem);

        menu.Items.Add(MakeAction($"Meow   ({HotkeyInfo.Meow})", DoDesktopMeow));
        menu.Items.Add(MakeAction("Roll", () => { if (!_paused) _brain.ForceRoll(1); }));
        menu.Items.Add(MakeAction("Stretch & yawn", () => { if (!_paused) _brain.ForceStretch(); }));
        menu.Items.Add(new ToolStripSeparator());

        var coatMenu = new ToolStripMenuItem("Cat color");
        foreach (var preset in CoatStyle.Presets)
        {
            var captured = preset;
            bool sel = string.IsNullOrEmpty(_settings.CustomBodyHex) && string.Equals(_settings.CoatName, preset.Name, StringComparison.OrdinalIgnoreCase);
            var item = new ToolStripMenuItem(preset.Name) { Checked = sel };
            item.Click += (_, _) =>
            {
                _settings.CoatName = captured.Name;
                _settings.CustomBodyHex = null;
                SettingsChanged();
                _settings.Save();
            };
            coatMenu.DropDownItems.Add(item);
        }
        coatMenu.DropDownItems.Add(new ToolStripSeparator());
        coatMenu.DropDownItems.Add(MakeAction("Custom color…", () =>
        {
            using var cd = new ColorDialog { FullOpen = true, Color = _settings.ActiveCoat.Body };
            if (cd.ShowDialog() == DialogResult.OK)
            {
                _settings.CustomBodyHex = $"#{cd.Color.R:X2}{cd.Color.G:X2}{cd.Color.B:X2}";
                SettingsChanged();
                _settings.Save();
            }
        }));
        menu.Items.Add(coatMenu);

        var sizeMenu = new ToolStripMenuItem("Size");
        foreach (float sz in new[] { 0.6f, 0.8f, 1.0f, 1.25f, 1.5f, 2.0f })
        {
            float captured = sz;
            var item = new ToolStripMenuItem($"{(int)(sz * 100)}%") { Checked = Math.Abs(_settings.Size - sz) < 0.03f };
            item.Click += (_, _) =>
            {
                _settings.Size = captured;
                SettingsChanged();
                _settings.Save();
            };
            sizeMenu.DropDownItems.Add(item);
        }
        menu.Items.Add(sizeMenu);

        var ptrMenu = new ToolStripMenuItem("Pointer marker");
        string[] ptrNames = { "Paw print", "Dot", "Cat only", "Keep Windows cursor" };
        for (int i = 0; i < ptrNames.Length; i++)
        {
            int idx = i;
            var item = new ToolStripMenuItem(ptrNames[i]) { Checked = (int)_settings.Pointer == i };
            item.Click += (_, _) =>
            {
                _settings.Pointer = (PointerMode)idx;
                SettingsChanged();
                _settings.Save();
            };
            ptrMenu.DropDownItems.Add(item);
        }
        menu.Items.Add(ptrMenu);

        var soundItem = new ToolStripMenuItem("Sounds") { Checked = _settings.SoundEnabled };
        soundItem.Click += (_, _) =>
        {
            _settings.SoundEnabled = !_settings.SoundEnabled;
            _sound.Enabled = _settings.SoundEnabled;
            _settings.Save();
        };
        menu.Items.Add(soundItem);

        menu.Items.Add(new ToolStripSeparator());
        menu.Items.Add(MakeAction($"Settings…   ({HotkeyInfo.Settings})", OpenSettings));
        menu.Items.Add(MakeAction($"Quit   ({HotkeyInfo.Quit})", ExitApp));
    }

    private static ToolStripMenuItem MakeAction(string text, Action onClick)
    {
        var item = new ToolStripMenuItem(text);
        item.Click += (_, _) => onClick();
        return item;
    }

    private void UpdateTrayIcon()
    {
        try
        {
            CoatStyle coat = _settings.ActiveCoat;
            Color ring = _settings.EffectiveEyeRing;
            using var bmp = new Bitmap(32, 32);
            using (var g = Graphics.FromImage(bmp))
            {
                g.SmoothingMode = SmoothingMode.AntiAlias;
                g.Clear(Color.Transparent);
                using var bodyBrush = new SolidBrush(coat.Body);
                PointF[] ears = { new(4, 15), new(5, 3), new(12, 9), new(20, 9), new(27, 3), new(28, 15) };
                g.FillPolygon(bodyBrush, ears);
                g.FillEllipse(bodyBrush, 4, 8, 24, 20);
                using var eyeBrush = new SolidBrush(ring);
                g.FillEllipse(eyeBrush, 9, 15, 5, 6);
                g.FillEllipse(eyeBrush, 19, 15, 5, 6);
            }
            IntPtr h = bmp.GetHicon();
            var tmp = Icon.FromHandle(h);
            Icon clone = (Icon)tmp.Clone();
            tmp.Dispose();
            Native.DestroyIcon(h);

            var old = _trayIcon;
            _trayIcon = clone;
            _tray.Icon = clone;
            old?.Dispose();
        }
        catch { }
    }

    private void OpenSettings()
    {
        if (_settingsForm != null && !_settingsForm.IsDisposed)
        {
            if (_settingsForm.WindowState == FormWindowState.Minimized)
                _settingsForm.WindowState = FormWindowState.Normal;
            _settingsForm.Activate();
            _settingsForm.BringToFront();
            return;
        }

        _settingsForm = new SettingsForm(this);
        _settingsForm.FormClosed += (_, _) => _settingsForm = null;
        _settingsForm.Show();
        _settingsForm.Activate();
    }

    public void ForceRestoreCursor() => _cursorHider.Restore();

    public void ExitApp()
    {
        if (_exiting) return;
        _exiting = true;

        _timer.Stop();
        _cursorHider.Restore();

        if (_settingsForm != null && !_settingsForm.IsDisposed)
            _settingsForm.Close();

        UnregisterHotkeys();
        _input.Dispose();
        _sound.Dispose();
        _settings.Save();

        _tray.Visible = false;
        _tray.Dispose();
        _trayIcon?.Dispose();
        _menu.Dispose();

        Native.timeEndPeriod(1);
        _overlay.Close();
        _overlay.Dispose();

        ExitThread();
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing) _cursorHider.Restore();
        base.Dispose(disposing);
    }
}
