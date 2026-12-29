using System.Drawing;
using System.Text.Json;
using Microsoft.Win32;

namespace MochiCursor;

public enum CoatPattern { Solid, Tabby, Tuxedo, Calico }
public enum PointerMode { Paw, Dot, CatOnly, Native }
public enum OutlineStyle { Light, Dark, None }

public sealed class CoatStyle
{
    public required string Name { get; init; }
    public required Color Body { get; init; }
    public required Color Shade { get; init; }
    public required Color Belly { get; init; }
    public required Color Stripe { get; init; }
    public required Color InnerEar { get; init; }
    public required Color EyeRing { get; init; }
    public CoatPattern Pattern { get; init; } = CoatPattern.Solid;
    public bool HasBelly { get; init; }

    public static readonly CoatStyle[] Presets =
    {
        new()
        {
            Name = "Midnight",
            Body = Color.FromArgb(36, 35, 43),
            Shade = Color.FromArgb(23, 22, 29),
            Belly = Color.FromArgb(52, 50, 62),
            Stripe = Color.FromArgb(23, 22, 29),
            InnerEar = Color.FromArgb(198, 118, 132),
            EyeRing = Color.FromArgb(245, 185, 52)
        },
        new()
        {
            Name = "Ginger",
            Body = Color.FromArgb(243, 155, 60),
            Shade = Color.FromArgb(217, 126, 36),
            Belly = Color.FromArgb(255, 228, 190),
            Stripe = Color.FromArgb(199, 108, 24),
            InnerEar = Color.FromArgb(244, 145, 150),
            EyeRing = Color.FromArgb(130, 196, 80),
            Pattern = CoatPattern.Tabby,
            HasBelly = true
        },
        new()
        {
            Name = "Mochi",
            Body = Color.FromArgb(244, 237, 225),
            Shade = Color.FromArgb(217, 205, 187),
            Belly = Color.FromArgb(255, 253, 248),
            Stripe = Color.FromArgb(226, 218, 206),
            InnerEar = Color.FromArgb(247, 160, 172),
            EyeRing = Color.FromArgb(233, 176, 52),
            HasBelly = true
        },
        new()
        {
            Name = "Tuxedo",
            Body = Color.FromArgb(37, 37, 45),
            Shade = Color.FromArgb(24, 24, 31),
            Belly = Color.FromArgb(250, 249, 246),
            Stripe = Color.FromArgb(24, 24, 31),
            InnerEar = Color.FromArgb(210, 128, 142),
            EyeRing = Color.FromArgb(146, 212, 84),
            Pattern = CoatPattern.Tuxedo,
            HasBelly = true
        },
        new()
        {
            Name = "Ash Tabby",
            Body = Color.FromArgb(156, 163, 175),
            Shade = Color.FromArgb(124, 131, 144),
            Belly = Color.FromArgb(236, 238, 242),
            Stripe = Color.FromArgb(92, 98, 112),
            InnerEar = Color.FromArgb(232, 148, 162),
            EyeRing = Color.FromArgb(233, 176, 52),
            Pattern = CoatPattern.Tabby,
            HasBelly = true
        },
        new()
        {
            Name = "Calico",
            Body = Color.FromArgb(249, 246, 240),
            Shade = Color.FromArgb(224, 216, 204),
            Belly = Color.FromArgb(255, 255, 255),
            Stripe = Color.FromArgb(236, 146, 54),
            InnerEar = Color.FromArgb(245, 158, 170),
            EyeRing = Color.FromArgb(120, 190, 95),
            Pattern = CoatPattern.Calico,
            HasBelly = true
        },
        new()
        {
            Name = "Mocha",
            Body = Color.FromArgb(168, 122, 86),
            Shade = Color.FromArgb(134, 94, 62),
            Belly = Color.FromArgb(236, 214, 188),
            Stripe = Color.FromArgb(110, 74, 48),
            InnerEar = Color.FromArgb(232, 142, 152),
            EyeRing = Color.FromArgb(235, 182, 62),
            Pattern = CoatPattern.Tabby,
            HasBelly = true
        },
        new()
        {
            Name = "Sakura",
            Body = Color.FromArgb(246, 184, 203),
            Shade = Color.FromArgb(221, 149, 174),
            Belly = Color.FromArgb(255, 235, 242),
            Stripe = Color.FromArgb(214, 124, 156),
            InnerEar = Color.FromArgb(255, 235, 240),
            EyeRing = Color.FromArgb(112, 176, 210),
            Pattern = CoatPattern.Tabby,
            HasBelly = true
        }
    };

    public static CoatStyle ByName(string? name)
        => Presets.FirstOrDefault(p => string.Equals(p.Name, name, StringComparison.OrdinalIgnoreCase)) ?? Presets[0];
}

public sealed class AppSettings
{
    private static readonly string Folder = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "MochiCursor");
    public static string FilePath => Path.Combine(Folder, "settings.json");

    public string CoatName { get; set; } = "Midnight";
    public string? CustomBodyHex { get; set; }
    public string? CustomEyeRingHex { get; set; }
    public float Size { get; set; } = 1.0f;
    public float Speed { get; set; } = 1.0f;
    public PointerMode Pointer { get; set; } = PointerMode.Paw;
    public OutlineStyle Outline { get; set; } = OutlineStyle.Light;
    public bool Shading { get; set; } = true;
    public string MarkerColorHex { get; set; } = "#E9B53A";
    public bool SoundEnabled { get; set; } = true;
    public float Volume { get; set; } = 0.5f;
    public float SleepDelaySeconds { get; set; } = 16f;
    public bool ExcludeFromCapture { get; set; } = false;
    public bool StartWithWindows { get; set; } = false;

    [System.Text.Json.Serialization.JsonIgnore]
    public CoatStyle ActiveCoat
    {
        get
        {
            var baseCoat = CoatStyle.ByName(CoatName);
            if (string.IsNullOrWhiteSpace(CustomBodyHex)) return baseCoat;
            try
            {
                Color c = ColorTranslator.FromHtml(CustomBodyHex);
                Color Darken(Color col, float f) => Color.FromArgb(
                    Math.Clamp((int)(col.R * f), 0, 255),
                    Math.Clamp((int)(col.G * f), 0, 255),
                    Math.Clamp((int)(col.B * f), 0, 255));
                Color Lighten(Color col, float t) => Color.FromArgb(
                    (int)(col.R + (255 - col.R) * t),
                    (int)(col.G + (255 - col.G) * t),
                    (int)(col.B + (255 - col.B) * t));
                Color stripe = c.GetBrightness() > 0.65f ? Darken(c, 0.8f) : Lighten(c, 0.16f);
                return new CoatStyle
                {
                    Name = "Custom",
                    Body = c,
                    Shade = Darken(c, 0.78f),
                    Belly = Lighten(c, 0.7f),
                    Stripe = stripe,
                    InnerEar = baseCoat.InnerEar,
                    EyeRing = baseCoat.EyeRing,
                    Pattern = baseCoat.Pattern == CoatPattern.Tuxedo ? CoatPattern.Tuxedo : CoatPattern.Tabby,
                    HasBelly = baseCoat.HasBelly || c.GetBrightness() < 0.4f
                };
            }
            catch { return baseCoat; }
        }
    }

    [System.Text.Json.Serialization.JsonIgnore]
    public Color EffectiveEyeRing
    {
        get
        {
            if (!string.IsNullOrWhiteSpace(CustomEyeRingHex))
            {
                try { return ColorTranslator.FromHtml(CustomEyeRingHex); } catch { }
            }
            return ActiveCoat.EyeRing;
        }
    }

    [System.Text.Json.Serialization.JsonIgnore]
    public Color MarkerColor
    {
        get
        {
            try { return ColorTranslator.FromHtml(MarkerColorHex); }
            catch { return Color.FromArgb(233, 181, 58); }
        }
    }

    public static AppSettings Load()
    {
        try
        {
            if (File.Exists(FilePath))
            {
                var s = JsonSerializer.Deserialize<AppSettings>(File.ReadAllText(FilePath));
                if (s != null)
                {
                    s.Size = Math.Clamp(s.Size, 0.5f, 2.5f);
                    s.Speed = Math.Clamp(s.Speed, 0.4f, 2.5f);
                    s.Volume = Math.Clamp(s.Volume, 0f, 1f);
                    s.SleepDelaySeconds = Math.Clamp(s.SleepDelaySeconds, 5f, 120f);
                    return s;
                }
            }
        }
        catch { }
        return new AppSettings();
    }

    public void Save()
    {
        try
        {
            Directory.CreateDirectory(Folder);
            File.WriteAllText(FilePath, JsonSerializer.Serialize(this, new JsonSerializerOptions { WriteIndented = true }));
        }
        catch { }
    }

    public void ApplyAutostart()
    {
        const string runKey = @"Software\Microsoft\Windows\CurrentVersion\Run";
        try
        {
            using var key = Registry.CurrentUser.CreateSubKey(runKey);
            if (key == null) return;
            if (StartWithWindows)
            {
                string exe = Environment.ProcessPath ?? Application.ExecutablePath;
                key.SetValue("MochiCursor", $"\"{exe}\"");
            }
            else
            {
                key.DeleteValue("MochiCursor", false);
            }
        }
        catch { }
    }
}
