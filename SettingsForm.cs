using System.Diagnostics;
using System.Drawing.Drawing2D;

namespace MochiCursor;

public interface ISettingsHost
{
    AppSettings Settings { get; }
    SoundEngine Sound { get; }
    bool Paused { get; }
    void SettingsChanged();
    void TogglePause();
    void DesktopMeow();
}

public sealed class SettingsForm : Form
{
    private readonly ISettingsHost _host;
    private AppSettings S => _host.Settings;

    private readonly PreviewPanel _preview;
    private readonly CatBrain _previewBrain;
    private readonly System.Windows.Forms.Timer _previewTimer = new() { Interval = 15 };
    private readonly Stopwatch _sw = new();
    private readonly ToolTip _tips = new();

    private float _mx = 120f, _my = 210f;
    private bool _leftDown;
    private bool _leftPressed, _leftReleased, _rightPressed, _middlePressed;
    private int _wheel;

    private readonly List<Button> _coatButtons = new();
    private ComboBox _pointerCombo = null!;
    private ComboBox _outlineCombo = null!;
    private CheckBox _shadingCheck = null!;
    private CheckBox _soundCheck = null!;
    private CheckBox _captureCheck = null!;
    private CheckBox _autostartCheck = null!;
    private TrackBar _sizeBar = null!, _speedBar = null!, _sleepBar = null!, _volBar = null!;
    private Label _sizeVal = null!, _speedVal = null!, _sleepVal = null!, _volVal = null!;
    private Button _pauseBtn = null!;
    private Label _hotkeysLabel = null!;
    private readonly System.Windows.Forms.Timer _saveDebounce = new() { Interval = 350 };

    private static string ToHex(Color c) => $"#{c.R:X2}{c.G:X2}{c.B:X2}";

    public SettingsForm(ISettingsHost host)
    {
        _host = host;

        Text = "Mochi Cursor";
        Font = new Font("Segoe UI", 9.5f);
        BackColor = Color.FromArgb(246, 246, 243);
        ForeColor = Color.FromArgb(20, 20, 22);
        FormBorderStyle = FormBorderStyle.FixedSingle;
        MaximizeBox = false;
        MinimizeBox = true;
        StartPosition = FormStartPosition.CenterScreen;
        TopMost = true;
        ClientSize = new Size(900, 602);

        _previewBrain = new CatBrain(_host.Sound, 140f, 220f)
        {
            Arena = new Rectangle(0, 0, 380, 392)
        };
        _preview = new PreviewPanel(_previewBrain, host) { Location = new Point(18, 18), Size = new Size(380, 392) };
        Controls.Add(_preview);

        // Preview draws its own cursor marker (or simulated arrow in Native mode).
        _preview.MouseMove += (_, e) => { _mx = e.X; _my = e.Y; };
        _preview.MouseDown += (_, e) =>
        {
            _preview.Select();
            _mx = e.X; _my = e.Y;
            if (e.Button == MouseButtons.Left) { _leftDown = true; _leftPressed = true; }
            if (e.Button == MouseButtons.Right) _rightPressed = true;
            if (e.Button == MouseButtons.Middle) _middlePressed = true;
        };
        _preview.MouseUp += (_, e) =>
        {
            if (e.Button == MouseButtons.Left) { _leftDown = false; _leftReleased = true; }
        };
        _preview.MouseWheel += (_, e) => _wheel += e.Delta;

        // Demo buttons below preview
        string[] demoNames = { "Meow", "Purr", "Roll", "Dizzy", "Stretch", "Sleep" };
        for (int i = 0; i < demoNames.Length; i++)
        {
            string name = demoNames[i];
            int col = i % 3, row = i / 3;
            var btn = MakePill(name, 18 + col * 129, 420 + row * 40, 122);
            btn.Click += (_, _) =>
            {
                switch (name)
                {
                    case "Meow": _previewBrain.ForceMeow(); break;
                    case "Purr": _previewBrain.ForcePurr(); break;
                    case "Roll": _previewBrain.ForceRoll(); break;
                    case "Dizzy": _previewBrain.ForceDizzy(); break;
                    case "Stretch": _previewBrain.ForceStretch(); break;
                    case "Sleep": _previewBrain.ForceSleep(); break;
                }
            };
        }

        var tip = new Label
        {
            Location = new Point(18, 506),
            Size = new Size(382, 84),
            Font = new Font("Segoe UI", 8.5f),
            ForeColor = Color.FromArgb(95, 95, 100),
            Text = "Playground: move inside the box to lead your cat, click to swat, hold & drag to carry, scroll to roll, shake to make it dizzy. Leave it still and it naps."
        };
        Controls.Add(tip);

        BuildCoatSwatches();

        // Column A
        AddLabel("Pointer marker", 418, 126);
        _pointerCombo = AddCombo(new[] { "Paw print", "Dot", "Cat only", "Keep Windows cursor" }, 418, 148, (int)S.Pointer);
        _pointerCombo.SelectedIndexChanged += (_, _) =>
        {
            S.Pointer = (PointerMode)_pointerCombo.SelectedIndex;
            Changed();
        };

        AddLabel("Outline", 418, 198);
        _outlineCombo = AddCombo(new[] { "Light sticker", "Dark sticker", "None" }, 418, 220, (int)S.Outline);
        _outlineCombo.SelectedIndexChanged += (_, _) =>
        {
            S.Outline = (OutlineStyle)_outlineCombo.SelectedIndex;
            Changed();
        };

        _soundCheck = AddCheck("Sounds enabled", 418, 270, S.SoundEnabled);
        _soundCheck.CheckedChanged += (_, _) =>
        {
            S.SoundEnabled = _soundCheck.Checked;
            _host.Sound.Enabled = S.SoundEnabled;
            Changed();
        };

        _volVal = AddValueLabel("Volume", 418, 304);
        _volBar = AddSlider(0, 100, (int)(S.Volume * 100), 418, 326);
        _volBar.ValueChanged += (_, _) =>
        {
            S.Volume = _volBar.Value / 100f;
            _volVal.Text = $"Volume   {_volBar.Value}%";
            _host.Sound.Volume = S.Volume;
            Changed();
        };

        var testBtn = MakePill("Test meow", 418, 378, 92);
        testBtn.Click += (_, _) => _host.Sound.Play(PetSound.Meow);
        var desktopMeowBtn = MakePill("Meow desktop", 518, 378, 116);
        desktopMeowBtn.Click += (_, _) => _host.DesktopMeow();

        AddLabel("Custom coat", 418, 424);
        var customCoatBtn = MakePill("Pick color…", 418, 446, 216);
        customCoatBtn.Click += (_, _) =>
        {
            using var cd = new ColorDialog { FullOpen = true, Color = S.ActiveCoat.Body };
            if (cd.ShowDialog(this) == DialogResult.OK)
            {
                S.CustomBodyHex = ToHex(cd.Color);
                RefreshCoatButtons();
                Changed();
            }
        };

        // Column B
        _sizeVal = AddValueLabel("Size", 652, 18);
        _sizeBar = AddSlider(50, 250, (int)(S.Size * 100), 652, 40);
        _sizeBar.ValueChanged += (_, _) =>
        {
            S.Size = _sizeBar.Value / 100f;
            _sizeVal.Text = $"Size   {_sizeBar.Value}%";
            Changed();
        };

        _speedVal = AddValueLabel("Follow speed", 652, 86);
        _speedBar = AddSlider(40, 250, (int)(S.Speed * 100), 652, 108);
        _speedBar.ValueChanged += (_, _) =>
        {
            S.Speed = _speedBar.Value / 100f;
            _speedVal.Text = $"Follow speed   {S.Speed:0.00}x";
            Changed();
        };

        _sleepVal = AddValueLabel("Nap after", 652, 154);
        _sleepBar = AddSlider(5, 60, (int)S.SleepDelaySeconds, 652, 176);
        _sleepBar.ValueChanged += (_, _) =>
        {
            S.SleepDelaySeconds = _sleepBar.Value;
            _sleepVal.Text = $"Nap after   {_sleepBar.Value}s idle";
            Changed();
        };

        AddLabel("Eye ring color", 652, 222);
        var eyeBtn = MakePill("Pick…", 652, 244, 110);
        eyeBtn.Click += (_, _) =>
        {
            using var cd = new ColorDialog { FullOpen = true, Color = S.EffectiveEyeRing };
            if (cd.ShowDialog(this) == DialogResult.OK)
            {
                S.CustomEyeRingHex = ToHex(cd.Color);
                Changed();
            }
        };
        var eyeAutoBtn = MakePill("Auto", 770, 244, 98);
        eyeAutoBtn.Click += (_, _) => { S.CustomEyeRingHex = null; Changed(); };

        AddLabel("Marker color", 652, 286);
        var markBtn = MakePill("Pick…", 652, 308, 110);
        markBtn.Click += (_, _) =>
        {
            using var cd = new ColorDialog { FullOpen = true, Color = S.MarkerColor };
            if (cd.ShowDialog(this) == DialogResult.OK)
            {
                S.MarkerColorHex = ToHex(cd.Color);
                Changed();
            }
        };
        var markAutoBtn = MakePill("Amber", 770, 308, 98);
        markAutoBtn.Click += (_, _) => { S.MarkerColorHex = "#E9B53A"; Changed(); };

        _shadingCheck = AddCheck("Soft shading", 652, 350, S.Shading);
        _shadingCheck.CheckedChanged += (_, _) => { S.Shading = _shadingCheck.Checked; Changed(); };

        _captureCheck = AddCheck("Hide cat from screenshots", 652, 380, S.ExcludeFromCapture);
        _captureCheck.CheckedChanged += (_, _) => { S.ExcludeFromCapture = _captureCheck.Checked; Changed(); };

        _autostartCheck = AddCheck("Start with Windows", 652, 410, S.StartWithWindows);
        _autostartCheck.CheckedChanged += (_, _) => { S.StartWithWindows = _autostartCheck.Checked; Changed(); };

        _hotkeysLabel = new Label
        {
            Location = new Point(652, 444),
            Size = new Size(234, 100),
            Font = new Font("Segoe UI", 8f),
            ForeColor = Color.FromArgb(95, 95, 100),
            Text = HotkeyInfo.HelpText
        };
        Controls.Add(_hotkeysLabel);

        // Bottom bar
        var resetBtn = MakePill("Reset defaults", 418, 552, 128);
        resetBtn.Click += (_, _) =>
        {
            var fresh = new AppSettings();
            S.CoatName = fresh.CoatName;
            S.CustomBodyHex = null;
            S.CustomEyeRingHex = null;
            S.Size = fresh.Size;
            S.Speed = fresh.Speed;
            S.Pointer = fresh.Pointer;
            S.Outline = fresh.Outline;
            S.Shading = fresh.Shading;
            S.SoundEnabled = fresh.SoundEnabled;
            S.Volume = fresh.Volume;
            S.SleepDelaySeconds = fresh.SleepDelaySeconds;
            S.MarkerColorHex = fresh.MarkerColorHex;
            S.ExcludeFromCapture = fresh.ExcludeFromCapture;
            SyncControlsFromSettings();
            RefreshCoatButtons();
            Changed();
        };

        _pauseBtn = MakePill(_host.Paused ? "Resume cat" : "Pause cat", 554, 552, 174);
        _pauseBtn.Click += (_, _) =>
        {
            _host.TogglePause();
            _pauseBtn.Text = _host.Paused ? "Resume cat" : "Pause cat";
        };

        var doneBtn = MakePill("Done", 736, 552, 132);
        doneBtn.BackColor = Color.FromArgb(233, 181, 58);
        doneBtn.Click += (_, _) => Close();

        _previewTimer.Tick += (_, _) => TickPreview();
        _saveDebounce.Tick += (_, _) =>
        {
            _saveDebounce.Stop();
            _host.Settings.Save();
        };

        SyncInitialLabels();
    }

    private void SyncInitialLabels()
    {
        _sizeVal.Text = $"Size   {(int)(S.Size * 100)}%";
        _speedVal.Text = $"Follow speed   {S.Speed:0.00}x";
        _sleepVal.Text = $"Nap after   {(int)S.SleepDelaySeconds}s idle";
        _volVal.Text = $"Volume   {(int)(S.Volume * 100)}%";
    }

    private void BuildCoatSwatches()
    {
        var lbl = new Label
        {
            Text = "Coat color",
            Location = new Point(418, 18),
            Size = new Size(216, 20),
            Font = new Font("Segoe UI", 9.5f, FontStyle.Bold)
        };
        Controls.Add(lbl);

        for (int i = 0; i < CoatStyle.Presets.Length; i++)
        {
            var preset = CoatStyle.Presets[i];
            int col = i % 4, row = i / 4;
            var b = new Button
            {
                Location = new Point(418 + col * 54, 42 + row * 40),
                Size = new Size(48, 34),
                BackColor = preset.Body,
                FlatStyle = FlatStyle.Flat,
                Text = ""
            };
            string name = preset.Name;
            b.Click += (_, _) =>
            {
                S.CoatName = name;
                S.CustomBodyHex = null;
                RefreshCoatButtons();
                Changed();
            };
            _tips.SetToolTip(b, preset.Name);
            Controls.Add(b);
            _coatButtons.Add(b);
        }
        RefreshCoatButtons();
    }

    private void RefreshCoatButtons()
    {
        bool custom = !string.IsNullOrWhiteSpace(S.CustomBodyHex);
        for (int i = 0; i < _coatButtons.Count; i++)
        {
            bool sel = !custom && _coatButtons[i].BackColor == CoatStyle.Presets[i].Body && string.Equals(S.CoatName, CoatStyle.Presets[i].Name, StringComparison.OrdinalIgnoreCase);
            _coatButtons[i].FlatAppearance.BorderSize = sel ? 3 : 1;
            _coatButtons[i].FlatAppearance.BorderColor = sel ? Color.FromArgb(233, 181, 58) : Color.FromArgb(150, 150, 150);
        }
    }

    private void SyncControlsFromSettings()
    {
        _pointerCombo.SelectedIndex = (int)S.Pointer;
        _outlineCombo.SelectedIndex = (int)S.Outline;
        _shadingCheck.Checked = S.Shading;
        _soundCheck.Checked = S.SoundEnabled;
        _captureCheck.Checked = S.ExcludeFromCapture;
        _autostartCheck.Checked = S.StartWithWindows;
        _sizeBar.Value = Math.Clamp((int)(S.Size * 100), 50, 250);
        _speedBar.Value = Math.Clamp((int)(S.Speed * 100), 40, 250);
        _sleepBar.Value = Math.Clamp((int)S.SleepDelaySeconds, 5, 60);
        _volBar.Value = Math.Clamp((int)(S.Volume * 100), 0, 100);
        _sizeVal.Text = $"Size   {(int)(S.Size * 100)}%";
        _speedVal.Text = $"Follow speed   {S.Speed:0.00}x";
        _sleepVal.Text = $"Nap after   {(int)S.SleepDelaySeconds}s idle";
        _volVal.Text = $"Volume   {(int)(S.Volume * 100)}%";
        _host.Sound.Volume = S.Volume;
        _host.Sound.Enabled = S.SoundEnabled;
    }

    private void Changed()
    {
        _host.SettingsChanged();
        _saveDebounce.Stop();
        _saveDebounce.Start();
    }

    private Label AddLabel(string text, int x, int y)
    {
        var l = new Label
        {
            Text = text,
            Location = new Point(x, y),
            Size = new Size(220, 20),
            Font = new Font("Segoe UI", 9.5f, FontStyle.Bold)
        };
        Controls.Add(l);
        return l;
    }

    private Label AddValueLabel(string text, int x, int y)
    {
        var l = AddLabel(text, x, y);
        l.Size = new Size(230, 20);
        return l;
    }

    private ComboBox AddCombo(string[] items, int x, int y, int selected)
    {
        var cb = new ComboBox { Location = new Point(x, y), Size = new Size(216, 28), DropDownStyle = ComboBoxStyle.DropDownList };
        cb.Items.AddRange(items);
        cb.SelectedIndex = Math.Clamp(selected, 0, items.Length - 1);
        Controls.Add(cb);
        return cb;
    }

    private CheckBox AddCheck(string text, int x, int y, bool value)
    {
        var c = new CheckBox { Text = text, Location = new Point(x, y), Size = new Size(232, 24), Checked = value };
        Controls.Add(c);
        return c;
    }

    private TrackBar AddSlider(int min, int max, int val, int x, int y)
    {
        var t = new TrackBar
        {
            Minimum = min,
            Maximum = max,
            Value = Math.Clamp(val, min, max),
            Location = new Point(x - 4, y),
            Size = new Size(226, 42),
            TickFrequency = 10,
            AutoSize = false,
            Height = 42
        };
        Controls.Add(t);
        return t;
    }

    private Button MakePill(string text, int x, int y, int w)
    {
        var b = new Button
        {
            Text = text,
            Location = new Point(x, y),
            Size = new Size(w, 32),
            FlatStyle = FlatStyle.Flat,
            BackColor = Color.FromArgb(255, 255, 255),
            TextAlign = ContentAlignment.MiddleCenter,
            Cursor = Cursors.Hand
        };
        b.FlatAppearance.BorderColor = Color.FromArgb(220, 220, 216);
        Controls.Add(b);
        return b;
    }

    protected override void OnShown(EventArgs e)
    {
        base.OnShown(e);
        RefreshCoatButtons();
        _sw.Restart();
        _previewTimer.Start();
    }

    private void TickPreview()
    {
        float dt = (float)_sw.Elapsed.TotalSeconds;
        _sw.Restart();
        if (dt > 0.06f) dt = 0.06f;
        if (dt <= 0f) dt = 1f / 60f;

        _previewBrain.Arena = _preview.ClientRectangle;

        var frame = new InputFrame
        {
            X = _mx,
            Y = _my,
            LeftDown = _leftDown,
            LeftPressed = _leftPressed,
            LeftReleased = _leftReleased,
            RightPressed = _rightPressed,
            MiddlePressed = _middlePressed,
            WheelDelta = _wheel
        };
        _leftPressed = _leftReleased = _rightPressed = _middlePressed = false;
        _wheel = 0;

        _previewBrain.Tick(dt, frame, S);
        _preview.Invalidate();
        _pauseBtn.Text = _host.Paused ? "Resume cat" : "Pause cat";
        _hotkeysLabel.Text = HotkeyInfo.HelpText;
    }

    protected override void OnFormClosed(FormClosedEventArgs e)
    {
        _previewTimer.Stop();
        _previewTimer.Dispose();
        _saveDebounce.Stop();
        _host.Settings.Save();
        base.OnFormClosed(e);
    }

    private sealed class PreviewPanel : Panel
    {
        private readonly CatBrain _brain;
        private readonly ISettingsHost _host;

        public PreviewPanel(CatBrain brain, ISettingsHost host)
        {
            _brain = brain;
            _host = host;
            DoubleBuffered = true;
            BackColor = Color.FromArgb(234, 234, 234);
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer, true);
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            Graphics g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.Clear(Color.FromArgb(234, 234, 234));

            // Subtle dot grid background
            using var dotBrush = new SolidBrush(Color.FromArgb(216, 216, 214));
            for (int y = 20; y < Height; y += 24)
                for (int x = 20; x < Width; x += 24)
                    g.FillEllipse(dotBrush, x - 1, y - 1, 2, 2);

            var settings = _host.Settings;
            CatRenderer.DrawCat(g, _brain.CurrentPose, settings.ActiveCoat, settings.EffectiveEyeRing, settings);
            CatRenderer.DrawParticles(g, _brain.CurrentPose.Particles);

            float mx = _brain.MouseX, my = _brain.MouseY;
            if (_brain.CurrentPose.Mode != PoseMode.Dangle)
                CatRenderer.DrawMarker(g, mx, my, settings.Pointer, settings.MarkerColor, 1f);

            if (settings.Pointer == PointerMode.Native)
            {
                PointF[] arrow =
                {
                    new(mx, my), new(mx, my + 17f), new(mx + 4.5f, my + 12.5f),
                    new(mx + 8f, my + 19f), new(mx + 11f, my + 17.5f), new(mx + 7.5f, my + 11f), new(mx + 13f, my + 11f)
                };
                using var wp = new Pen(Color.White, 3.5f) { LineJoin = LineJoin.Round };
                using var bp = new Pen(Color.Black, 1.4f) { LineJoin = LineJoin.Round };
                using var bb = new SolidBrush(Color.Black);
                g.DrawPolygon(wp, arrow);
                g.FillPolygon(bb, arrow);
                g.DrawPolygon(bp, arrow);
            }

            using var borderPen = new Pen(Color.FromArgb(212, 212, 209), 2f);
            g.DrawRectangle(borderPen, 1, 1, Width - 3, Height - 3);

            base.OnPaint(e);
        }
    }
}
