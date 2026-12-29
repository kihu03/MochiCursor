using System.Drawing;
using System.Drawing.Drawing2D;

namespace MochiCursor;

public static class SelfTest
{
    private const float DT = 1f / 60f;

    private static void Step(CatBrain b, AppSettings s, float seconds, Func<float, InputFrame> fn)
    {
        for (float t = 0f; t < seconds; t += DT)
            b.Tick(DT, fn(t), s);
    }

    private static InputFrame Idle(float x, float y) => new() { X = x, Y = y };

    public static void RenderSamples(string path)
    {
        const int W = 1740, H = 1360;
        using var bmp = new Bitmap(W, H, System.Drawing.Imaging.PixelFormat.Format24bppRgb);
        using (var g = Graphics.FromImage(bmp))
        {
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.Clear(Color.FromArgb(224, 224, 222));

            using var titleFont = new Font("Segoe UI", 20f, FontStyle.Bold);
            using var capFont = new Font("Segoe UI", 10f, FontStyle.Bold);
            using var ink = new SolidBrush(Color.FromArgb(20, 20, 22));
            g.DrawString("Mochi Cursor — pose & behavior sheet (brain-driven)", titleFont, ink, 28, 14);

            var scenarios = new (string cap, string coat, bool dark, Action<CatBrain, AppSettings> sim)[]
            {
                ("Standing alert (facing right)", "Midnight", false, (b, s) =>
                {
                    Step(b, s, 0.9f, t => Idle(120 + t * 90, 110));
                    Step(b, s, 0.4f, t => Idle(201, 110));
                }),
                ("Walking left (facing flip)", "Ginger", false, (b, s) =>
                {
                    b.X = 200;
                    Step(b, s, 0.75f, t => Idle(200 - t * 150, 140));
                }),
                ("Sitting with tail wrap", "Mochi", false, (b, s) => Step(b, s, 3.0f, t => Idle(132, 170))),
                ("Swatting at click point", "Sakura", false, (b, s) =>
                {
                    Step(b, s, 0.6f, t => Idle(135, 130));
                    b.ForceSwat(156, 104);
                    Step(b, s, 0.13f, t => Idle(156, 104));
                }),
                ("Meowing on right click", "Tuxedo", false, (b, s) =>
                {
                    Step(b, s, 1.4f, t => Idle(130, 168));
                    b.ForceMeow();
                    Step(b, s, 0.15f, t => Idle(130, 168));
                }),
                ("Purring when petted", "Ash Tabby", false, (b, s) =>
                {
                    Step(b, s, 1.4f, t => Idle(130, 168));
                    b.ForcePurr();
                    Step(b, s, 0.85f, t => Idle(142, 130));
                }),

                ("Stretch & big yawn", "Ginger", false, (b, s) =>
                {
                    Step(b, s, 1.2f, t => Idle(130, 172));
                    b.ForceStretch();
                    Step(b, s, 0.38f, t => Idle(130, 172));
                }),
                ("Sleeping curled with Zzz", "Midnight", true, (b, s) =>
                {
                    Step(b, s, 0.4f, t => Idle(130, 172));
                    b.ForceSleep();
                    Step(b, s, 2.6f, t => Idle(130, 172));
                }),
                ("Rolling when scrolling", "Mocha", false, (b, s) =>
                {
                    Step(b, s, 0.4f, t => Idle(125, 172));
                    b.ForceRoll(1);
                    Step(b, s, 0.42f, t => Idle(125, 172));
                }),
                ("Clinging on drag (dangle)", "Calico", false, (b, s) =>
                {
                    Step(b, s, 0.5f, t => Idle(135, 140));
                    // Press & drag: LeftPressed on first frame, then hold and move horizontally to swing
                    b.Tick(DT, new InputFrame { X = 135, Y = 140, LeftPressed = true, LeftDown = true }, s);
                    Step(b, s, 0.9f, t => new InputFrame
                    {
                        X = 135 + MathF.Sin(t * 5f) * 32f,
                        Y = 60 + MathF.Cos(t * 3f) * 6f,
                        LeftDown = true
                    });
                }),
                ("Dizzy lying with stars", "Midnight", false, (b, s) =>
                {
                    Step(b, s, 0.5f, t => Idle(130, 172));
                    b.ForceDizzy();
                    Step(b, s, 0.9f, t => Idle(130, 172));
                }),
                ("Startled leap on wake click", "Ginger", true, (b, s) =>
                {
                    b.ResetMouseBaseline(130, 176);
                    b.ForceSleep();
                    Step(b, s, 0.4f, t => Idle(130, 176));
                    b.Tick(DT, new InputFrame { X = 130, Y = 176, LeftPressed = true, LeftDown = true }, s);
                    Step(b, s, 0.2f, t => Idle(130, 176));
                }),

                ("Eye ring & face closeup", "Midnight", false, (b, s) =>
                {
                    s.Size = 2.1f;
                    Step(b, s, 0.8f, t => Idle(155, 140));
                }),
                ("Spiral eyes closeup", "Mochi", false, (b, s) =>
                {
                    s.Size = 2.0f;
                    b.ForceDizzy();
                    Step(b, s, 0.5f, t => Idle(135, 170));
                }),
                ("Paw marker on dark", "Midnight", true, (b, s) =>
                {
                    Step(b, s, 1.1f, t => Idle(95, 140));
                    b.ForceMeow();
                    Step(b, s, 0.12f, t => Idle(95, 140));
                }),
                ("Dot marker", "Tuxedo", false, (b, s) =>
                {
                    s.Pointer = PointerMode.Dot;
                    Step(b, s, 1.2f, t => Idle(95, 140));
                }),
                ("Dark outline style", "Ginger", true, (b, s) =>
                {
                    s.Outline = OutlineStyle.Dark;
                    s.Pointer = PointerMode.Dot;
                    Step(b, s, 0.8f, t => Idle(140, 115));
                }),
                ("Volume keys boogie", "Sakura", false, (b, s) =>
                {
                    Step(b, s, 0.5f, t => Idle(130, 172));
                    b.Tick(DT, new InputFrame { X = 130, Y = 172, VolumeKeyPressed = true }, s);
                    Step(b, s, 0.35f, t => Idle(130, 172));
                })
            };

            int cols = 6;
            float tw = 276f, th = 226f;
            float ox = 24f, oy = 62f;

            for (int i = 0; i < scenarios.Length; i++)
            {
                var sc = scenarios[i];
                int col = i % cols, row = i / cols;
                float tx = ox + col * (tw + 10f), ty = oy + row * (th + 4f);

                using var tileBg = new SolidBrush(sc.dark ? Color.FromArgb(44, 44, 50) : Color.FromArgb(246, 246, 243));
                g.FillRectangle(tileBg, tx, ty, tw, th - 28f);

                var settings = new AppSettings
                {
                    CoatName = sc.coat,
                    Size = 1.12f,
                    SleepDelaySeconds = 16f,
                    Pointer = PointerMode.Paw,
                    SoundEnabled = false
                };

                var brain = new CatBrain(null, 110f, 170f) { Arena = new Rectangle(10, 20, (int)tw - 20, (int)(th - 40)) };
                brain.ResetMouseBaseline(110, 170);

                sc.sim(brain, settings);

                GraphicsState gs = g.Save();
                g.SetClip(new RectangleF(tx, ty, tw, th - 28f));
                g.TranslateTransform(tx, ty);

                if (sc.cap.Contains("closeup"))
                {
                    PoseData p = brain.CurrentPose;
                    float headWX = p.Mode == PoseMode.SideDizzy ? p.GroundX + 28f * p.Facing * p.Scale : p.GroundX + 26f * p.Facing * p.Scale;
                    float headWY = p.Mode == PoseMode.SideDizzy ? p.GroundY - 22f * p.Scale : p.GroundY - 58f * p.Scale;
                    g.TranslateTransform(tw / 2f - headWX, th * 0.42f - headWY);
                }

                CatRenderer.DrawCat(g, brain.CurrentPose, settings.ActiveCoat, settings.EffectiveEyeRing, settings);
                CatRenderer.DrawParticles(g, brain.CurrentPose.Particles);
                if (brain.CurrentPose.Mode != PoseMode.Dangle)
                    CatRenderer.DrawMarker(g, brain.MouseX, brain.MouseY, settings.Pointer, settings.MarkerColor, 1f);
                g.Restore(gs);

                g.DrawString($"{sc.cap}  [{brain.State}]", capFont, ink, tx + 6f, ty + th - 26f);
            }
        }

        Directory.CreateDirectory(Path.GetDirectoryName(path) ?? ".");
        bmp.Save(path, System.Drawing.Imaging.ImageFormat.Png);
    }
}
