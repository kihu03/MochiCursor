using System.Drawing;
using System.Drawing.Drawing2D;

namespace MochiCursor;

public static class CatRenderer
{
    private const float OutlineGrow = 5.2f;

    public static void DrawCat(Graphics g, PoseData pose, CoatStyle coat, Color eyeRing, AppSettings settings)
    {
        GraphicsState saved = g.Save();
        g.SmoothingMode = SmoothingMode.AntiAlias;
        g.PixelOffsetMode = PixelOffsetMode.HighQuality;
        g.CompositingQuality = CompositingQuality.HighQuality;

        // Ground contact shadow (stays on the ground plane even when cat hops)
        if (pose.Mode != PoseMode.Dangle && settings.Shading)
        {
            float hop = MathF.Max(0f, pose.ShadowY - pose.GroundY);
            float shrink = 1f / (1f + hop * 0.012f);
            float w = (pose.Mode == PoseMode.Normal ? 76f * pose.ScaleX : 64f) * pose.Scale * shrink;
            using var sb = new SolidBrush(Color.FromArgb(34, 10, 10, 16));
            g.FillEllipse(sb, pose.GroundX - w / 2, pose.ShadowY - 4f * pose.Scale, w, 10f * pose.Scale);
        }

        if (settings.Outline != OutlineStyle.None)
        {
            Color oc = settings.Outline == OutlineStyle.Light
                ? Color.FromArgb(252, 250, 245)
                : Color.FromArgb(22, 20, 26);
            DrawBody(g, pose, coat, eyeRing, settings, true, oc);
        }
        DrawBody(g, pose, coat, eyeRing, settings, false, Color.Transparent);

        if (pose.OrbitStars > 0.01f && pose.Mode != PoseMode.SideDizzy)
        {
            PointF head = LocalToWorld(pose, GetHeadPos(pose, out _, out _));
            DrawOrbitStars(g, head.X, head.Y - 38f * pose.Scale * pose.ScaleY, pose.Scale, pose.Time, pose.OrbitStars);
        }

        if (pose.Mode == PoseMode.SideDizzy)
        {
            PointF head = LocalToWorld(pose, new PointF(30f, -22f));
            DrawOrbitStars(g, head.X, head.Y - 42f * pose.Scale, pose.Scale, pose.Time, 1f);
        }

        if (pose.SwatProgress >= 0f && pose.SwatProgress < 0.72f)
            DrawSwatTrails(g, pose);

        g.Restore(saved);
    }

    private static PointF LocalToWorld(PoseData p, PointF local)
    {
        // Inverse of the local transforms used in DrawNormalRig
        float cx = 0f, cy = -36f;
        float rad = p.BodyAngleDeg * MathF.PI / 180f;
        float dx = (local.X - cx) * p.ScaleX, dy = (local.Y - cy) * p.ScaleY;
        float rx = dx * MathF.Cos(rad) - dy * MathF.Sin(rad);
        float ry = dx * MathF.Sin(rad) + dy * MathF.Cos(rad);
        return new PointF(p.GroundX + (cx + rx) * p.Facing * p.Scale, p.GroundY + (cy + ry) * p.Scale);
    }

    private static PointF GetHeadPos(PoseData p, out float shX, out float shY)
    {
        shX = 18f;
        shY = -38f + p.ShoulderYOff;
        float hx = Lerp(shX + 12f, shX + 8f, p.SitAmount) + p.HeadOffsetX;
        float hy = shY - 19f + p.HeadOffsetY;
        return new PointF(hx, hy);
    }

    private static void DrawBody(Graphics g, PoseData pose, CoatStyle coat, Color eyeRing, AppSettings settings, bool sil, Color silColor)
    {
        var r = new Rig(g, sil, silColor, OutlineGrow);
        GraphicsState saved = g.Save();

        g.TranslateTransform(pose.GroundX, pose.GroundY);
        g.ScaleTransform(pose.Scale * pose.Facing, pose.Scale);

        switch (pose.Mode)
        {
            case PoseMode.Normal:
                DrawNormalRig(r, pose, coat, eyeRing, settings);
                break;
            case PoseMode.Dangle:
                DrawDangleRig(r, pose, coat, eyeRing, settings);
                break;
            case PoseMode.Curl:
                DrawCurlRig(r, pose, coat, eyeRing, settings);
                break;
            case PoseMode.SideDizzy:
                DrawSideDizzyRig(r, pose, coat, eyeRing, settings);
                break;
        }

        g.Restore(saved);
    }

    private static void DrawNormalRig(Rig r, PoseData p, CoatStyle coat, Color eyeRing, AppSettings settings)
    {
        // Pivot around body mid-spine for squash/stretch and special pitches
        r.G.TranslateTransform(0f, -36f);
        r.G.ScaleTransform(p.ScaleX, p.ScaleY);
        r.G.RotateTransform(p.BodyAngleDeg);
        r.G.TranslateTransform(0f, 36f);

        PointF hip = new(-20f, -38f + p.HipYOff);
        PointF shoulder = new(18f, -38f + p.ShoulderYOff);

        // Tail (behind everything)
        DrawTail(r, p.TailCtrl, 8.2f + p.TailPuff * 4f, 5.0f + p.TailPuff * 2.4f, coat, settings.Shading);

        Color farLegColor = coat.Pattern == CoatPattern.Tuxedo ? Color.FromArgb(205, 206, 214) : coat.Shade;
        Color nearPawColor = coat.Pattern == CoatPattern.Tuxedo ? coat.Belly : coat.Body;
        Color farPawColor = coat.Pattern == CoatPattern.Tuxedo ? Color.FromArgb(214, 215, 222) : coat.Shade;

        // Far legs (front elbows bend back=+1, hind stifles bend forward=-1)
        DrawLeg(r, new PointF(shoulder.X - 7f, shoulder.Y + 4f), p.PawFR, farLegColor, farPawColor, 1f, rim: ShiftBrightness(farLegColor, -0.1f));
        DrawLeg(r, new PointF(hip.X - 8f, hip.Y + 4f), p.PawBR, farLegColor, farPawColor, -1f, rim: ShiftBrightness(farLegColor, -0.1f));

        // Torso
        GraphicsPath torso = BuildTorsoPath(hip, shoulder, p.SitAmount, p.Breath, 18.5f, 17f);
        r.FillPath(torso, coat.Body);

        // Markings clipped to torso
        GraphicsState gs = r.G.Save();
        r.G.SetClip(torso);
        DrawBodyMarkings(r, p, hip, shoulder, coat);
        if (settings.Shading)
        {
            // Soft darker underside along belly
            using var path = new GraphicsPath();
            float by = (hip.Y + shoulder.Y) * 0.5f + 10f;
            path.AddEllipse(hip.X - 24f, by, 50f, 20f);
            using var b = new SolidBrush(WithAlpha(coat.Shade, 110));
            r.G.FillPath(b, path);
        }
        r.G.Restore(gs);

        // Haunch (round thigh curve)
        using (var haunch = new GraphicsPath())
        {
            float hw = 13.5f + p.SitAmount * 2.5f;
            haunch.AddEllipse(hip.X - hw + 1f, hip.Y - 11f, hw * 2f, 24f + p.SitAmount * 2f);
            r.FillPath(haunch, coat.Body);
        }

        // Neck bridge so head never disconnects
        r.FillEllipse(shoulder.X - 5f, shoulder.Y - 18f, 27f, 27f, coat.Body);

        r.ContourPath(torso, InnerLine(coat), 1.5f);

        // Near legs with colored line-art separation
        DrawLeg(r, new PointF(hip.X + 2f, hip.Y + 5f), p.PawBL, coat.Body, nearPawColor, -1f, rim: InnerLine(coat));
        DrawLeg(r, new PointF(shoulder.X + 2f, shoulder.Y + 5f), p.PawFL, coat.Body, nearPawColor, 1f, p.PawAngleFL, rim: InnerLine(coat));

        // Head on top
        PointF hp = GetHeadPos(p, out _, out _);
        DrawHead(r, hp.X, hp.Y, p.HeadTiltDeg, 1f, p, coat, eyeRing, settings, p.EarFlatten);
    }

    private static void DrawDangleRig(Rig r, PoseData p, CoatStyle coat, Color eyeRing, AppSettings settings)
    {
        // Local origin = grip point (cursor); cat hangs below it.
        r.G.RotateTransform(p.SwingDeg);
        r.G.ScaleTransform(p.ScaleX, p.ScaleY);

        float t = p.Time;
        PointF shoulder = new(0f, 40f);
        PointF hip = new(-4f, 80f);

        float sway = MathF.Sin(t * 5.5f) * 7f;
        PointF[] tail =
        {
            new(-10f, 82f),
            new(-28f + sway * 0.4f, 96f),
            new(-42f + sway * 0.8f, 114f),
            new(-48f + sway, 133f),
            new(-40f + sway * 1.1f, 145f)
        };
        DrawTail(r, tail, 7.8f + p.TailPuff * 3f, 4.8f, coat, settings.Shading);

        Color farLegColor = coat.Pattern == CoatPattern.Tuxedo ? Color.FromArgb(205, 206, 214) : coat.Shade;
        Color nearPawColor = coat.Pattern == CoatPattern.Tuxedo ? coat.Belly : coat.Body;
        Color farPawColor = coat.Pattern == CoatPattern.Tuxedo ? Color.FromArgb(214, 215, 222) : coat.Shade;

        // Kicking hind legs dangling below body
        PointF pawBL = new(-22f + MathF.Sin(t * 11f) * 8f, 118f + MathF.Cos(t * 11f) * 5f);
        PointF pawBR = new(16f + MathF.Cos(t * 11f) * 8f, 116f + MathF.Sin(t * 11f) * 5f);
        DrawLeg(r, new PointF(hip.X - 6f, hip.Y), pawBR, farLegColor, farPawColor, -1f, rim: ShiftBrightness(farLegColor, -0.1f));

        // Torso
        GraphicsPath torso = BuildTorsoPath(hip, shoulder, 0f, 0.04f, 19f, 17.5f);
        r.FillPath(torso, coat.Body);
        GraphicsState gs = r.G.Save();
        r.G.SetClip(torso);
        DrawBodyMarkings(r, p, hip, shoulder, coat);
        r.G.Restore(gs);
        r.ContourPath(torso, InnerLine(coat), 1.5f);

        DrawLeg(r, new PointF(hip.X + 4f, hip.Y), pawBL, coat.Body, nearPawColor, -1f, rim: InnerLine(coat));

        // Front legs reach up to grip like holding a bar above the head
        PointF pawFR = new(15f, -10f);
        PointF pawFL = new(-15f, -10f);
        DrawLeg(r, new PointF(shoulder.X + 5f, shoulder.Y - 4f), pawFR, farLegColor, farPawColor, 1f, rim: ShiftBrightness(farLegColor, -0.1f));
        DrawLeg(r, new PointF(shoulder.X - 4f, shoulder.Y - 4f), pawFL, coat.Body, nearPawColor, -1f, rim: InnerLine(coat));

        // Neck bridge
        r.FillEllipse(-15f, 36f, 30f, 26f, coat.Body);

        // Head drawn last so face stays unobstructed between the raised forearms
        DrawHead(r, 0f, 33f, p.HeadTiltDeg + 4f, 0.96f, p, coat, eyeRing, settings, p.EarFlatten);
    }

    private static void DrawCurlRig(Rig r, PoseData p, CoatStyle coat, Color eyeRing, AppSettings settings)
    {
        // Origin at ground center of ball; ball center at (0, -28).
        r.G.TranslateTransform(0f, -28f);
        r.G.ScaleTransform(p.ScaleX, p.ScaleY);
        r.G.RotateTransform(p.RollAngleDeg % 360f);

        Color bodyCol = coat.Body;
        using (var ball = new GraphicsPath())
        {
            ball.AddEllipse(-31f, -31f, 62f, 62f);
            r.FillPath(ball, bodyCol);

            GraphicsState gs = r.G.Save();
            r.G.SetClip(ball);
            if (coat.Pattern == CoatPattern.Tabby || coat.Pattern == CoatPattern.Calico)
            {
                using var s1 = StrokeArc(-24f, -26f, 48f, 46f, 205f, 34f);
                using var s2 = StrokeArc(-24f, -26f, 48f, 46f, 248f, 30f);
                r.StrokePath(s1, 5.2f, coat.Stripe);
                r.StrokePath(s2, 5.2f, coat.Stripe);
            }
            if (coat.Pattern == CoatPattern.Tuxedo || coat.HasBelly)
            {
                r.FillEllipse(-12f, 10f, 34f, 22f, coat.Belly);
            }
            r.G.Restore(gs);
        }

        // Head resting on front paws, tucked into ball
        var hp = new PoseData
        {
            EyeMode = p.EyeMode == EyeMode.Happy ? EyeMode.Happy : EyeMode.Closed,
            MouthOpen = p.MouthOpen,
            LookX = p.LookX,
            LookY = p.LookY,
            Blush = p.Blush,
            EarFlatten = 0.25f + p.EarFlatten * 0.4f,
            EarTwitchL = p.EarTwitchL * 0.4f,
            EarTwitchR = p.EarTwitchR * 0.4f
        };
        DrawHead(r, 11f, -2f, 14f, 0.9f, hp, coat, eyeRing, settings, hp.EarFlatten);

        // Tucked front paws peeking out below chin
        Color pawCol = coat.Pattern == CoatPattern.Tuxedo ? coat.Belly : coat.Body;
        r.FillEllipse(-1f, 12f, 13f, 9f, pawCol);
        r.FillEllipse(9f, 14f, 13f, 9f, pawCol);

        // Tail wrapped around the outside rim
        PointF[] wrap =
        {
            new(-26f, 6f), new(-24f, 21f), new(-8f, 29f), new(12f, 29f), new(26f, 20f)
        };
        DrawTail(r, wrap, 6.6f, 4.6f, coat, settings.Shading);
    }

    private static void DrawSideDizzyRig(Rig r, PoseData p, CoatStyle coat, Color eyeRing, AppSettings settings)
    {
        float t = p.Time;
        PointF hip = new(-22f, -18f);
        PointF shoulder = new(16f, -19f);

        PointF[] tail =
        {
            new(-36f, -14f), new(-50f, -7f), new(-62f, -5f), new(-71f, -9f + MathF.Sin(t * 12f) * 2f), new(-76f, -15f + MathF.Sin(t * 12f) * 3f)
        };
        DrawTail(r, tail, 7.8f, 4.8f, coat, settings.Shading);

        Color farLegColor = coat.Shade;
        // Legs splayed & twitching
        PointF fl = new(34f + MathF.Sin(t * 23f) * 3.5f, -3f);
        PointF fr = new(40f + MathF.Cos(t * 19f) * 3.5f, 1f);
        PointF bl = new(-15f + MathF.Sin(t * 21f) * 3.5f, 0f);
        PointF br = new(-8f + MathF.Cos(t * 25f) * 3.5f, 3f);

        DrawLeg(r, new PointF(shoulder.X - 4f, shoulder.Y + 4f), fr, farLegColor, farLegColor, 1f);
        DrawLeg(r, new PointF(hip.X - 2f, hip.Y + 4f), br, farLegColor, farLegColor, -1f);

        GraphicsPath torso = BuildTorsoPath(hip, shoulder, 0f, 0.05f, 18.5f, 17.5f);
        r.FillPath(torso, coat.Body);

        r.ContourPath(torso, InnerLine(coat), 1.5f);

        Color nearPaw = coat.Pattern == CoatPattern.Tuxedo ? coat.Belly : coat.Body;
        DrawLeg(r, new PointF(hip.X + 4f, hip.Y + 4f), bl, coat.Body, nearPaw, -1f, rim: InnerLine(coat));
        DrawLeg(r, new PointF(shoulder.X + 4f, shoulder.Y + 4f), fl, coat.Body, nearPaw, 1f, rim: InnerLine(coat));

        DrawHead(r, 30f, -22f, p.HeadTiltDeg + 34f, 1f, p, coat, eyeRing, settings, MathF.Max(0.5f, p.EarFlatten));
    }

    // ---------- Shared parts ----------

    private static GraphicsPath BuildTorsoPath(PointF hip, PointF shoulder, float sit, float breath, float rHip = 21.5f, float rShoulder = 19f)
    {
        float dx = shoulder.X - hip.X, dy = shoulder.Y - hip.Y;
        float len = MathF.Sqrt(dx * dx + dy * dy);
        PointF fwd = new(dx / len, dy / len);
        PointF backN = new(fwd.Y, -fwd.X); // perpendicular pointing toward back

        var pts = new PointF[14];
        for (int i = 0; i < pts.Length; i++)
        {
            float th = (float)(i * 2 * Math.PI / pts.Length);
            float c = MathF.Cos(th), s = MathF.Sin(th); // s > 0 = toward back
            float u = (c + 1f) * 0.5f;
            float halfW = Lerp(rHip, rShoulder, u) + breath * 0.35f + sit * (s > 0 ? -1.5f : 1.2f);
            float along = c * (len * 0.5f + 8.5f);
            float midX = (hip.X + shoulder.X) * 0.5f;
            float midY = (hip.Y + shoulder.Y) * 0.5f;
            pts[i] = new PointF(midX + fwd.X * along + backN.X * s * halfW, midY + fwd.Y * along + backN.Y * s * halfW);
        }

        var path = new GraphicsPath();
        path.AddClosedCurve(pts, 0.5f);
        return path;
    }

    private static void DrawBodyMarkings(Rig r, PoseData p, PointF hip, PointF shoulder, CoatStyle coat)
    {
        if (coat.Pattern == CoatPattern.Tuxedo)
        {
            // White chest bib
            r.FillEllipse(shoulder.X - 2f, shoulder.Y - 12f, 32f, 36f, coat.Belly);
        }
        else if (coat.HasBelly && coat.Pattern != CoatPattern.Calico)
        {
            float mx = (hip.X + shoulder.X) * 0.5f, my = (hip.Y + shoulder.Y) * 0.5f;
            r.FillEllipse(mx - 24f, my + 5f, 48f, 26f, coat.Belly);
        }

        if (coat.Pattern == CoatPattern.Tabby)
        {
            for (int i = 0; i < 3; i++)
            {
                float x = Lerp(hip.X + 5f, shoulder.X - 6f, i / 2f);
                float yTop = Lerp(hip.Y, shoulder.Y, (x - hip.X) / MathF.Max(1f, shoulder.X - hip.X)) - 24f;
                using var path = new GraphicsPath();
                path.AddBezier(new PointF(x, yTop), new PointF(x - 2f, yTop + 5f), new PointF(x - 5f, yTop + 9f), new PointF(x - 6f, yTop + 13f));
                r.StrokePath(path, 4.6f, coat.Stripe);
            }
        }
        else if (coat.Pattern == CoatPattern.Calico)
        {
            r.FillEllipse(hip.X - 18f, hip.Y - 26f, 30f, 28f, coat.Stripe);
            r.FillEllipse(shoulder.X - 10f, shoulder.Y - 26f, 24f, 24f, Color.FromArgb(44, 42, 48));
            r.FillEllipse(hip.X - 2f, hip.Y - 24f, 18f, 18f, Color.FromArgb(44, 42, 48));
        }
    }

    private static void DrawLeg(Rig r, PointF hip, PointF target, Color color, Color pawColor, float bend, float pawAngle = 0f, float thickness = 10.2f, Color? rim = null)
    {
        SolveIK(hip, target, bend, out PointF knee, out PointF paw);

        PointF[] pts = { hip, knee, paw };
        if (!r.IsSil && rim.HasValue)
            r.StrokeLines(pts, thickness + 2.6f, rim.Value);
        r.StrokeLines(pts, thickness, color);

        // Rounded paw
        GraphicsState ps = r.G.Save();
        r.G.TranslateTransform(paw.X, paw.Y);
        r.G.RotateTransform(pawAngle);
        r.FillEllipse(-6.8f, -4.8f, 13.8f, 9.8f, pawColor);
        if (!r.IsSil && rim.HasValue)
        {
            using var pp = new GraphicsPath();
            pp.AddEllipse(-6.8f, -4.8f, 13.8f, 9.8f);
            r.ContourPath(pp, rim.Value, 1.3f);
        }
        r.G.Restore(ps);
    }

    private static Color InnerLine(CoatStyle coat)
        => coat.Body.GetBrightness() < 0.17f ? ShiftBrightness(coat.Body, 0.16f) : ShiftBrightness(coat.Body, -0.14f);

    private static void SolveIK(PointF hip, PointF target, float bend, out PointF knee, out PointF paw)
    {
        float dx = target.X - hip.X, dy = target.Y - hip.Y;
        float rawD = MathF.Sqrt(dx * dx + dy * dy);
        if (rawD < 0.001f) { dx = 0f; dy = 1f; rawD = 1f; }

        // Rubber-hose segment lengths scale slightly with reach so poses never look detached.
        float l = Math.Clamp(rawD * 0.518f, 14f, 21f);
        float l1 = l, l2 = l;
        float d = Math.Clamp(rawD, 2f, l1 + l2 - 0.01f);

        float baseAng = MathF.Atan2(dy, dx);
        float cosA = Math.Clamp((l1 * l1 + d * d - l2 * l2) / (2f * l1 * d), -1f, 1f);
        float ang = baseAng + bend * MathF.Acos(cosA);

        knee = new PointF(hip.X + MathF.Cos(ang) * l1, hip.Y + MathF.Sin(ang) * l1);
        paw = new PointF(hip.X + MathF.Cos(baseAng) * d, hip.Y + MathF.Sin(baseAng) * d);
    }

    private static void DrawTail(Rig r, PointF[] ctrl, float r0, float r1, CoatStyle coat, bool shading)
    {
        const int N = 30;
        PointF[] spine = SampleCatmullRom(ctrl, N);
        using var ribbon = BuildRibbon(spine, t => Lerp(r0, r1, t));
        r.FillPath(ribbon, coat.Body);

        if (coat.Pattern == CoatPattern.Tabby || coat.Pattern == CoatPattern.Calico)
        {
            // Tabby rings along tail (calico gets warm patch bands)
            for (int i = 0; i < 3; i++)
            {
                int idx = 9 + i * 7;
                if (idx + 2 >= spine.Length) continue;
                PointF[] seg = { spine[idx - 1], spine[idx], spine[idx + 1], spine[idx + 2] };
                float rad = Lerp(r0, r1, (float)idx / N) + 0.4f;
                using var ring = BuildRibbon(seg, _ => rad);
                r.FillPath(ring, coat.Stripe);
            }
        }
        r.ContourPath(ribbon, InnerLine(coat), 1.3f);
    }

    private static void DrawHead(Rig r, float cx, float cy, float tiltDeg, float headScale, PoseData p, CoatStyle coat, Color eyeRing, AppSettings settings, float earFlatten)
    {
        GraphicsState gs = r.G.Save();
        r.G.TranslateTransform(cx, cy);
        r.G.RotateTransform(tiltDeg);
        r.G.ScaleTransform(headScale, headScale);

        Color faceLine = coat.Body.GetBrightness() < 0.17f ? Color.FromArgb(238, 231, 218) : Color.FromArgb(32, 29, 37);

        // Ears (drawn behind head shape; silhouette pass merges them)
        DrawEar(r, isLeft: true, coat, earFlatten, p.EarTwitchL);
        DrawEar(r, isLeft: false, coat, earFlatten, p.EarTwitchR);

        // Head chubby shape
        PointF[] headPts =
        {
            new(-18f, -18f), new(-4f, -22.5f), new(11f, -21.5f), new(22f, -15f),
            new(26.5f, -3f), new(26f, 8f), new(17f, 18f), new(2f, 22f),
            new(-14f, 19.5f), new(-24.5f, 11f), new(-26.5f, -2f), new(-24f, -12f)
        };
        using var headPath = new GraphicsPath();
        headPath.AddClosedCurve(headPts, 0.5f);
        r.FillPath(headPath, coat.Body);
        r.ContourPath(headPath, InnerLine(coat), 1.5f);

        // Face markings clipped inside head
        GraphicsState hgs = r.G.Save();
        r.G.SetClip(headPath);

        if (coat.Pattern == CoatPattern.Tabby)
        {
            float[] xs = { -6.5f, 1f, 8f };
            foreach (float x in xs)
            {
                using var sp = new GraphicsPath();
                sp.AddLine(x, -22f, x * 0.85f, -13f);
                r.StrokePath(sp, 3.6f, coat.Stripe);
            }
        }
        else if (coat.Pattern == CoatPattern.Calico)
        {
            r.FillEllipse(6f, -24f, 26f, 24f, coat.Stripe);
            r.FillEllipse(-24f, -24f, 17f, 20f, Color.FromArgb(44, 42, 48));
        }
        else if (coat.Pattern == CoatPattern.Tuxedo)
        {
            r.FillEllipse(-11f, 0f, 27f, 25f, coat.Belly);
        }

        if (settings.Shading)
        {
            using var shade = new GraphicsPath();
            shade.AddEllipse(-28f, 13f, 58f, 16f);
            using var sb = new SolidBrush(WithAlpha(coat.Shade, 70));
            r.G.FillPath(sb, shade);
        }
        r.G.Restore(hgs);

        // Blush
        if (p.Blush > 0.01f)
        {
            int a = (int)(135 * Math.Clamp(p.Blush, 0f, 1f));
            using var bb = new SolidBrush(Color.FromArgb(a, 248, 118, 150));
            r.G.FillEllipse(bb, -19f, 4.5f, 10.5f, 6f);
            r.G.FillEllipse(bb, 12.5f, 4.5f, 10.5f, 6f);
        }

        // Eyes
        float lx = p.LookX * 0.55f, ly = p.LookY * 0.55f;
        DrawEye(r, -9.2f + lx * 0.6f, -1.5f + ly * 0.3f, p, eyeRing, faceLine, coat, eyeRing, false);
        DrawEye(r, 11.2f + lx * 0.6f, -1.5f + ly * 0.3f, p, eyeRing, faceLine, coat, eyeRing, true);

        // Nose
        float nx = 1.2f + p.LookX * 0.45f, ny = 6.6f + p.LookY * 0.4f;
        PointF[] nosePts = { new(nx - 2.5f, ny - 1.4f), new(nx + 2.5f, ny - 1.4f), new(nx + 1.1f, ny + 1.5f), new(nx - 1.1f, ny + 1.5f) };
        using (var np = new GraphicsPath())
        {
            np.AddClosedCurve(nosePts, 0.35f);
            r.FillPath(np, Color.FromArgb(244, 137, 158));
        }

        // Mouth
        if (p.MouthOpen < 0.12f)
        {
            PointF[] left = { new(nx, ny + 1.5f), new(nx - 2.0f, ny + 4.6f), new(nx - 4.8f, ny + 2.6f) };
            PointF[] right = { new(nx, ny + 1.5f), new(nx + 2.0f, ny + 4.6f), new(nx + 4.8f, ny + 2.6f) };
            using var pl = CurvePath(left);
            using var pr = CurvePath(right);
            r.StrokePath(pl, 1.8f, faceLine);
            r.StrokePath(pr, 1.8f, faceLine);
        }
        else
        {
            float mo = Math.Clamp(p.MouthOpen, 0f, 1f);
            float mw = 6.5f + 6.5f * mo;
            float mh = 3f + 13f * mo;
            float my = ny + 2f;
            using var mp = new GraphicsPath();
            mp.AddEllipse(nx - mw / 2, my - 1f, mw, mh);
            r.FillPath(mp, Color.FromArgb(62, 30, 40));

            GraphicsState mgs = r.G.Save();
            r.G.SetClip(mp);
            using var tb = new SolidBrush(Color.FromArgb(244, 122, 146));
            r.G.FillEllipse(tb, nx - mw * 0.36f, my + mh * 0.38f, mw * 0.72f, mh * 0.62f);
            r.G.Restore(mgs);
        }

        // Whiskers
        using var wp = new GraphicsPath();
        float ws = p.WhiskerSplay;
        for (int side = -1; side <= 1; side += 2)
        {
            float bx = side < 0 ? -16.5f : 18.5f;
            wp.AddBezier(new PointF(bx, 3.5f), new PointF(bx + side * 5f * ws, 2f), new PointF(bx + side * 9f * ws, 0.5f), new PointF(bx + side * 13f * ws, -1f * ws));
            wp.AddBezier(new PointF(bx, 5.8f), new PointF(bx + side * 5f * ws, 5.8f), new PointF(bx + side * 9f * ws, 6f), new PointF(bx + side * 13.5f * ws, 6f));
            wp.AddBezier(new PointF(bx, 8f), new PointF(bx + side * 5f * ws, 9f), new PointF(bx + side * 9f * ws, 10.5f), new PointF(bx + side * 12f * ws, 12f));
        }
        r.StrokePath(wp, 1.35f, WithAlpha(faceLine, 210));

        r.G.Restore(gs);
    }

    private static void DrawEar(Rig r, bool isLeft, CoatStyle coat, float flatten, float twitch)
    {
        GraphicsState gs = r.G.Save();
        float bx = isLeft ? -14f : 16f;
        float by = -15f;
        r.G.TranslateTransform(bx, by);
        // Airplane ears flatten outward; twitch rotates quickly
        float baseRot = isLeft ? -flatten * 52f : flatten * 52f;
        r.G.RotateTransform(baseRot + twitch);
        r.G.TranslateTransform(-bx, -by);

        PointF[] outer = isLeft
            ? new[] { new PointF(-23f, -10f), new PointF(-24.5f, -24f), new PointF(-20f, -33.5f), new PointF(-12f, -26f), new PointF(-3.5f, -18f) }
            : new[] { new PointF(4f, -18f), new PointF(13f, -26.5f), new PointF(21f, -34f), new PointF(25f, -23.5f), new PointF(23.5f, -10f) };
        using var op = new GraphicsPath();
        op.AddClosedCurve(outer, 0.28f);
        r.FillPath(op, coat.Body);
        r.ContourPath(op, InnerLine(coat), 1.4f);

        PointF[] inner = isLeft
            ? new[] { new PointF(-19.5f, -12f), new PointF(-20.5f, -23f), new PointF(-19f, -28f), new PointF(-13.5f, -22.5f), new PointF(-8f, -16.5f) }
            : new[] { new PointF(8.5f, -16.5f), new PointF(14f, -23f), new PointF(20f, -28.5f), new PointF(21f, -22.5f), new PointF(20f, -12f) };
        using var ip = new GraphicsPath();
        ip.AddClosedCurve(inner, 0.3f);
        r.FillPath(ip, coat.InnerEar);

        r.G.Restore(gs);
    }

    private static void DrawEye(Rig r, float x, float y, PoseData p, Color eyeRing, Color faceLine, CoatStyle coat, Color ring, bool isRight)
    {
        GraphicsState gs = r.G.Save();
        r.G.TranslateTransform(x, y);

        switch (p.EyeMode)
        {
            case EyeMode.Closed:
            {
                PointF[] arc = { new(-5.4f, -1.2f), new(0f, 2.6f), new(5.4f, -1.2f) };
                using var path = CurvePath(arc);
                r.StrokePath(path, 2.4f, faceLine);
                break;
            }
            case EyeMode.Happy:
            {
                PointF[] arc = { new(-5.6f, 1.8f), new(0f, -3.2f), new(5.6f, 1.8f) };
                using var path = CurvePath(arc);
                r.StrokePath(path, 2.7f, faceLine);
                break;
            }
            case EyeMode.Squint:
            {
                float open = Math.Clamp(p.EyeOpen, 0.2f, 1f);
                // Half-lid focused eye: amber sliver + dark curved lid line
                r.G.ScaleTransform(1f, 0.42f * open + 0.12f);
                r.FillEllipse(-6.4f, -6.4f, 12.8f, 12.8f, ring);
                r.FillEllipse(-2.6f, -5f, 5.2f, 10f, Color.FromArgb(22, 20, 26));
                r.G.ScaleTransform(1f, 1f / (0.42f * open + 0.12f));
                using var lid = new GraphicsPath();
                lid.AddBezier(new PointF(-6f, -0.5f), new PointF(-2f, 1.8f), new PointF(2f, 1.8f), new PointF(6f, -0.5f));
                r.StrokePath(lid, 2.2f, faceLine);
                break;
            }
            case EyeMode.Dizzy:
            {
                r.FillEllipse(-6.6f, -6.6f, 13.2f, 13.2f, Color.FromArgb(250, 248, 242));
                using var sp = new GraphicsPath();
                var pts = new List<PointF>();
                for (int i = 0; i <= 34; i++)
                {
                    float th = i * 0.42f + p.Time * 4f;
                    float rad = 0.35f + th * 0.36f;
                    pts.Add(new PointF(MathF.Cos(th) * rad, MathF.Sin(th) * rad));
                }
                sp.AddLines(pts.ToArray());
                r.StrokePath(sp, 1.55f, Color.FromArgb(32, 29, 37));
                break;
            }
            case EyeMode.Wide:
            {
                r.FillEllipse(-7f, -7f, 14f, 14f, Color.FromArgb(252, 251, 248));
                float pr = 3.9f * p.PupilScale;
                r.FillEllipse(-pr + p.LookX * 0.5f, -pr + p.LookY * 0.5f, pr * 2, pr * 2, Color.FromArgb(22, 20, 26));
                r.FillEllipse(-2.5f, -3.5f, 2.8f, 2.8f, Color.White);
                break;
            }
            default: // Normal
            {
                float eo = Math.Clamp(p.EyeOpen, 0.04f, 1f);
                r.G.ScaleTransform(1f, eo);
                r.FillEllipse(-6.8f, -6.8f, 13.6f, 13.6f, ring);
                // Subtle inner ring depth
                r.FillEllipse(-5.6f, -5.6f, 11.2f, 11.2f, ShiftBrightness(ring, -0.08f));
                float rx = Math.Clamp(2.8f * p.PupilScale, 1.8f, 5.2f);
                r.FillEllipse(-rx + p.LookX * 0.35f, -5.4f + p.LookY * 0.3f, rx * 2, 10.8f, Color.FromArgb(20, 19, 25));
                // Highlights
                r.FillEllipse(-3.4f + p.LookX * 0.3f, -4.4f, 3.3f, 3.3f, Color.White);
                r.FillEllipse(1.4f + p.LookX * 0.3f, 2.2f, 1.8f, 1.8f, Color.White);
                r.G.ScaleTransform(1f, 1f / eo);
                if (eo < 0.3f)
                {
                    using var lid = new GraphicsPath();
                    lid.AddLine(-5.8f, 0f, 5.8f, 0f);
                    r.StrokePath(lid, 2f, faceLine);
                }
                break;
            }
        }

        r.G.Restore(gs);
    }

    private static void DrawSwatTrails(Graphics g, PoseData p)
    {
        // Three curved motion lines trailing behind the swatting paw
        PointF paw = p.SwatPaw;
        float alpha = 1f - Math.Abs(p.SwatProgress - 0.42f) / 0.32f;
        if (alpha <= 0.05f) return;
        int a = (int)(235 * Math.Clamp(alpha, 0f, 1f));
        GraphicsState gs = g.Save();

        g.TranslateTransform(p.GroundX, p.GroundY);
        g.ScaleTransform(p.Facing * p.Scale, p.Scale);
        g.ScaleTransform(p.ScaleX, p.ScaleY);

        using var pen = new Pen(Color.FromArgb(a, 245, 185, 52), 3.6f)
        {
            StartCap = LineCap.Round,
            EndCap = LineCap.Round
        };

        for (int i = 0; i < 3; i++)
        {
            float off = (i - 1) * 8f;
            using var path = new GraphicsPath();
            float px = paw.X - 6f, py = paw.Y + off;
            path.AddBezier(new PointF(px - 22f, py - 9f), new PointF(px - 12f, py - 7f), new PointF(px - 4f, py - 2f), new PointF(px + 2f, py + 2f));
            g.DrawPath(pen, path);
        }

        g.Restore(gs);
    }

    private static void DrawOrbitStars(Graphics g, float cx, float cy, float scale, float time, float alpha01)
    {
        GraphicsState gs = g.Save();
        int alpha = (int)(255 * Math.Clamp(alpha01, 0f, 1f));
        for (int i = 0; i < 3; i++)
        {
            float a = time * 5.2f + i * (MathF.PI * 2f / 3f);
            float x = cx + MathF.Cos(a) * 26f * scale;
            float y = cy + MathF.Sin(a) * 7f * scale;
            float s = (7.5f + 1.5f * MathF.Sin(a)) * scale;
            using var path = StarPath(x, y, s, a * 0.5f);
            using var pen = new Pen(Color.FromArgb((int)(alpha * 0.65), 150, 100, 20), 2.4f) { LineJoin = LineJoin.Round };
            g.DrawPath(pen, path);
            using var b = new SolidBrush(Color.FromArgb(alpha, 246, 193, 56));
            g.FillPath(b, path);
        }
        g.Restore(gs);
    }

    public static void DrawParticles(Graphics g, IEnumerable<Particle> particles)
    {
        GraphicsState gs = g.Save();
        g.SmoothingMode = SmoothingMode.AntiAlias;

        foreach (var p in particles)
        {
            float u = Math.Clamp(p.Age / p.Life, 0f, 1f);
            float alpha = p.Kind == ParticleKind.Spark || p.Kind == ParticleKind.Puff
                ? (1f - u)
                : MathF.Sin(MathF.Min(1f, u * 1.25f) * MathF.PI);

            if (alpha <= 0.01f) continue;
            int a = (int)(Math.Clamp(alpha, 0f, 1f) * 255);

            GraphicsState ps = g.Save();
            g.TranslateTransform(p.X, p.Y);
            if (p.Rot != 0f) g.RotateTransform(p.Rot);

            switch (p.Kind)
            {
                case ParticleKind.Z:
                {
                    float s = p.Size * (0.85f + u * 0.45f);
                    PointF[] zPts =
                    {
                        new(-s * 0.42f, -s * 0.5f), new(s * 0.42f, -s * 0.5f),
                        new(-s * 0.42f, s * 0.5f), new(s * 0.42f, s * 0.5f)
                    };
                    using var halo = new Pen(Color.FromArgb((int)(a * 0.85), 255, 255, 255), s * 0.55f + 4f)
                    { LineJoin = LineJoin.Round, StartCap = LineCap.Round, EndCap = LineCap.Round };
                    using var ink = new Pen(Color.FromArgb(a, p.Color), s * 0.52f)
                    { LineJoin = LineJoin.Round, StartCap = LineCap.Round, EndCap = LineCap.Round };
                    g.DrawLines(halo, zPts);
                    g.DrawLines(ink, zPts);
                    break;
                }
                case ParticleKind.Heart:
                {
                    float s = p.Size * (0.7f + 0.4f * MathF.Sin(MathF.Min(1f, u * 2f) * MathF.PI * 0.5f));
                    using var path = new GraphicsPath();
                    path.AddBezier(new PointF(0, s * 0.48f), new PointF(-s * 1.05f, -s * 0.12f), new PointF(-s * 0.58f, -s * 1.02f), new PointF(0, -s * 0.44f));
                    path.AddBezier(new PointF(0, -s * 0.44f), new PointF(s * 0.58f, -s * 1.02f), new PointF(s * 1.05f, -s * 0.12f), new PointF(0, s * 0.48f));
                    using var pen = new Pen(Color.FromArgb((int)(a * 0.9), 255, 255, 255), 3.2f) { LineJoin = LineJoin.Round };
                    using var b = new SolidBrush(Color.FromArgb(a, p.Color));
                    g.DrawPath(pen, path);
                    g.FillPath(b, path);
                    break;
                }
                case ParticleKind.Star:
                {
                    using var path = StarPath(0, 0, p.Size, p.Age * 3f);
                    using var pen = new Pen(Color.FromArgb(a, 255, 255, 255), 3f) { LineJoin = LineJoin.Round };
                    using var b = new SolidBrush(Color.FromArgb(a, 246, 193, 56));
                    g.DrawPath(pen, path);
                    g.FillPath(b, path);
                    break;
                }
                case ParticleKind.Note:
                {
                    float s = p.Size;
                    using var pen = new Pen(Color.FromArgb(a, p.Color), 2.4f) { StartCap = LineCap.Round, EndCap = LineCap.Round };
                    using var wb = new SolidBrush(Color.FromArgb(a, p.Color));
                    using var haloPen = new Pen(Color.FromArgb((int)(a * 0.85), 255, 255, 255), 5.5f) { StartCap = LineCap.Round, EndCap = LineCap.Round };
                    PointF head = new(-s * 0.22f, s * 0.38f);
                    g.FillEllipse(new SolidBrush(Color.FromArgb((int)(a * 0.85), 255, 255, 255)), head.X - s * 0.46f, head.Y - s * 0.32f, s * 0.92f, s * 0.64f);
                    g.DrawLine(haloPen, new PointF(head.X + s * 0.32f, head.Y), new PointF(head.X + s * 0.32f, head.Y - s * 1.25f));
                    g.FillEllipse(wb, head.X - s * 0.36f, head.Y - s * 0.26f, s * 0.72f, s * 0.52f);
                    g.DrawLine(pen, new PointF(head.X + s * 0.32f, head.Y), new PointF(head.X + s * 0.32f, head.Y - s * 1.25f));
                    g.DrawBezier(pen, new PointF(head.X + s * 0.32f, head.Y - s * 1.25f), new PointF(head.X + s * 0.75f, head.Y - s * 1.05f), new PointF(head.X + s * 0.8f, head.Y - s * 0.75f), new PointF(head.X + s * 0.62f, head.Y - s * 0.6f));
                    break;
                }
                case ParticleKind.Spark:
                {
                    float len = p.Size * (0.6f + u * 0.8f);
                    using var pen = new Pen(Color.FromArgb(a, p.Color), 3f) { StartCap = LineCap.Round, EndCap = LineCap.Round };
                    for (int k = 0; k < 4; k++)
                    {
                        float ang = k * MathF.PI * 0.5f + p.Rot + 0.4f;
                        g.DrawLine(pen, MathF.Cos(ang) * len * 0.4f, MathF.Sin(ang) * len * 0.4f, MathF.Cos(ang) * len, MathF.Sin(ang) * len);
                    }
                    break;
                }
                case ParticleKind.Puff:
                {
                    float rad = p.Size * (0.4f + u * 1.5f);
                    using var pen = new Pen(Color.FromArgb((int)(a * 0.75), 250, 248, 242), 3.5f * (1f - u) + 0.5f);
                    g.DrawEllipse(pen, -rad, -rad * 0.55f, rad * 2, rad * 1.1f);
                    break;
                }
            }

            g.Restore(ps);
        }

        g.Restore(gs);
    }

    public static void DrawMarker(Graphics g, float x, float y, PointerMode mode, Color color, float pressScale)
    {
        if (mode is PointerMode.CatOnly or PointerMode.Native) return;

        GraphicsState gs = g.Save();
        g.SmoothingMode = SmoothingMode.AntiAlias;
        g.TranslateTransform(x, y);

        if (mode == PointerMode.Dot)
        {
            float r = 6.2f * pressScale;
            using var halo = new SolidBrush(Color.FromArgb(235, 255, 255, 255));
            using var ink = new SolidBrush(color);
            g.FillEllipse(halo, -r - 3f, -r - 3f, (r + 3f) * 2, (r + 3f) * 2);
            g.FillEllipse(ink, -r, -r, r * 2, r * 2);
            g.Restore(gs);
            return;
        }

        // Paw marker: pad + 4 toe beans, white sticker halo
        g.ScaleTransform(pressScale * 0.8f, pressScale * 0.8f);
        g.RotateTransform(-14f);

        PointF[] PadPts()
        {
            return new[]
            {
                new PointF(-7.2f, 2.5f), new PointF(-5.8f, -1.8f), new PointF(0f, -2.8f), new PointF(5.8f, -1.8f),
                new PointF(7.2f, 2.5f), new PointF(6.5f, 7.5f), new PointF(0f, 8.5f), new PointF(-6.5f, 7.5f)
            };
        }

        RectangleF[] toes =
        {
            new(-10.5f, -6.5f, 5f, 6.4f),
            new(-4.8f, -10.8f, 5.2f, 6.8f),
            new(1.2f, -10.8f, 5.2f, 6.8f),
            new(6.8f, -6.5f, 5f, 6.4f)
        };
        toes[0] = RotateRect(toes[0], -22f);
        toes[3] = RotateRect(toes[3], 22f);

        // Halo pass
        using (var wb = new SolidBrush(Color.FromArgb(250, 252, 250)))
        using (var wp = new Pen(wb, 5.5f) { LineJoin = LineJoin.Round })
        {
            using (var padPath = new GraphicsPath())
            {
                padPath.AddClosedCurve(PadPts(), 0.5f);
                g.DrawPath(wp, padPath);
                g.FillPath(wb, padPath);
            }
            foreach (var tr in toes)
            {
                using var tp = new GraphicsPath();
                tp.AddEllipse(tr);
                g.DrawPath(wp, tp);
                g.FillPath(wb, tp);
            }
        }

        // Color pass
        using (var b = new SolidBrush(color))
        {
            using var pad = new GraphicsPath();
            pad.AddClosedCurve(PadPts(), 0.5f);
            g.FillPath(b, pad);
            foreach (var tr in toes) g.FillEllipse(b, tr);
        }

        g.Restore(gs);
    }

    private static RectangleF RotateRect(RectangleF r, float deg) => r; // toes already angled by layout

    public static RectangleF ComputeSceneBounds(PoseData pose, float markerX, float markerY, PointerMode markerMode)
    {
        float pad = 45f * pose.Scale;
        float halfW = 110f * pose.Scale;
        float topH = 135f * pose.Scale;
        float botH = 40f * pose.Scale;

        float minX = pose.GroundX - halfW - pad, maxX = pose.GroundX + halfW + pad;
        float minY, maxY;

        if (pose.Mode == PoseMode.Dangle)
        {
            minY = pose.GroundY - pad - 30f;
            maxY = pose.GroundY + 170f * pose.Scale + pad;
            // Dangle can swing left/right around grip
            minX = Math.Min(minX, pose.GroundX - 150f * pose.Scale - pad);
            maxX = Math.Max(maxX, pose.GroundX + 150f * pose.Scale + pad);
        }
        else
        {
            minY = pose.GroundY - topH - pad;
            maxY = pose.GroundY + botH + pad;
        }

        if (markerMode is PointerMode.Paw or PointerMode.Dot)
        {
            minX = Math.Min(minX, markerX - 40f);
            maxX = Math.Max(maxX, markerX + 40f);
            minY = Math.Min(minY, markerY - 40f);
            maxY = Math.Max(maxY, markerY + 40f);
        }

        foreach (var p in pose.Particles)
        {
            float s = p.Size * 2.5f + 10f;
            minX = Math.Min(minX, p.X - s);
            maxX = Math.Max(maxX, p.X + s);
            minY = Math.Min(minY, p.Y - s);
            maxY = Math.Max(maxY, p.Y + s);
        }

        return RectangleF.FromLTRB(minX, minY, maxX, maxY);
    }

    // ---------- Geometry helpers ----------

    private sealed class Rig
    {
        public readonly Graphics G;
        private readonly bool _sil;
        private readonly Color _silColor;
        private readonly float _grow;

        public Rig(Graphics g, bool sil, Color silColor, float grow)
        {
            G = g; _sil = sil; _silColor = silColor; _grow = grow;
        }

        public bool IsSil => _sil;

        public void ContourPath(GraphicsPath p, Color line, float width)
        {
            if (_sil) return;
            using var pen = new Pen(line, width) { LineJoin = LineJoin.Round, StartCap = LineCap.Round, EndCap = LineCap.Round };
            G.DrawPath(pen, p);
        }

        public void FillPath(GraphicsPath p, Color c)
        {
            if (_sil)
            {
                using var b = new SolidBrush(_silColor);
                using var pen = new Pen(b, _grow * 2f) { LineJoin = LineJoin.Round, StartCap = LineCap.Round, EndCap = LineCap.Round };
                G.DrawPath(pen, p);
                G.FillPath(b, p);
            }
            else
            {
                using var b = new SolidBrush(c);
                G.FillPath(b, p);
            }
        }

        public void FillEllipse(float x, float y, float w, float h, Color c)
        {
            using var p = new GraphicsPath();
            p.AddEllipse(x, y, w, h);
            FillPath(p, c);
        }

        public void StrokeLines(PointF[] pts, float width, Color c)
        {
            using var pen = _sil
                ? new Pen(_silColor, width + _grow * 2f)
                : new Pen(c, width);
            pen.LineJoin = LineJoin.Round;
            pen.StartCap = LineCap.Round;
            pen.EndCap = LineCap.Round;
            G.DrawLines(pen, pts);
        }

        public void StrokePath(GraphicsPath path, float width, Color c)
        {
            using var pen = _sil
                ? new Pen(_silColor, width + _grow * 2f)
                : new Pen(c, width);
            pen.LineJoin = LineJoin.Round;
            pen.StartCap = LineCap.Round;
            pen.EndCap = LineCap.Round;
            G.DrawPath(pen, path);
        }
    }

    private static GraphicsPath StrokeArc(float x, float y, float w, float h, float start, float sweep)
    {
        var p = new GraphicsPath();
        p.AddArc(x, y, w, h, start, sweep);
        return p;
    }

    private static GraphicsPath CurvePath(PointF[] pts)
    {
        var p = new GraphicsPath();
        if (pts.Length == 3)
        {
            // Exact quadratic Bezier (p0, control=pts[1], p2) converted to cubic
            PointF c1 = new(pts[0].X + 2f / 3f * (pts[1].X - pts[0].X), pts[0].Y + 2f / 3f * (pts[1].Y - pts[0].Y));
            PointF c2 = new(pts[2].X + 2f / 3f * (pts[1].X - pts[2].X), pts[2].Y + 2f / 3f * (pts[1].Y - pts[2].Y));
            p.AddBezier(pts[0], c1, c2, pts[2]);
        }
        else
        {
            p.AddLines(pts);
        }
        return p;
    }

    private static GraphicsPath StarPath(float cx, float cy, float r, float rot)
    {
        var pts = new PointF[10];
        for (int i = 0; i < 10; i++)
        {
            float a = rot - MathF.PI / 2f + i * MathF.PI / 5f;
            float rad = i % 2 == 0 ? r : r * 0.45f;
            pts[i] = new PointF(cx + MathF.Cos(a) * rad, cy + MathF.Sin(a) * rad);
        }
        var p = new GraphicsPath();
        p.AddPolygon(pts);
        return p;
    }

    private static PointF[] SampleCatmullRom(PointF[] ctrl, int samples)
    {
        var result = new PointF[samples + 1];
        int segs = ctrl.Length - 1;
        for (int i = 0; i <= samples; i++)
        {
            float t = (float)i / samples * segs;
            int seg = Math.Min(segs - 1, (int)t);
            float u = t - seg;

            PointF p0 = ctrl[Math.Max(0, seg - 1)];
            PointF p1 = ctrl[seg];
            PointF p2 = ctrl[seg + 1];
            PointF p3 = ctrl[Math.Min(ctrl.Length - 1, seg + 2)];

            float u2 = u * u, u3 = u2 * u;
            float x = 0.5f * ((2 * p1.X) + (-p0.X + p2.X) * u + (2 * p0.X - 5 * p1.X + 4 * p2.X - p3.X) * u2 + (-p0.X + 3 * p1.X - 3 * p2.X + p3.X) * u3);
            float y = 0.5f * ((2 * p1.Y) + (-p0.Y + p2.Y) * u + (2 * p0.Y - 5 * p1.Y + 4 * p2.Y - p3.Y) * u2 + (-p0.Y + 3 * p1.Y - 3 * p2.Y + p3.Y) * u3);
            result[i] = new PointF(x, y);
        }
        return result;
    }

    private static GraphicsPath BuildRibbon(PointF[] spine, Func<float, float> radiusAt)
    {
        int n = spine.Length;
        var left = new List<PointF>(n + 10);
        var right = new List<PointF>(n + 10);

        for (int i = 0; i < n; i++)
        {
            PointF prev = spine[Math.Max(0, i - 1)];
            PointF next = spine[Math.Min(n - 1, i + 1)];
            float dx = next.X - prev.X, dy = next.Y - prev.Y;
            float len = MathF.Sqrt(dx * dx + dy * dy);
            if (len < 0.0001f) { dx = 1f; dy = 0f; len = 1f; }
            float nx = -dy / len, ny = dx / len;
            float r = radiusAt((float)i / (n - 1));
            left.Add(new PointF(spine[i].X + nx * r, spine[i].Y + ny * r));
            right.Add(new PointF(spine[i].X - nx * r, spine[i].Y - ny * r));
        }

        var all = new List<PointF>(left.Count * 2 + 20);
        all.AddRange(left);

        // Tip semicircle
        PointF tip = spine[n - 1];
        float tipR = radiusAt(1f);
        float tipAng = MathF.Atan2(spine[n - 1].Y - spine[n - 2].Y, spine[n - 1].X - spine[n - 2].X);
        for (int i = 0; i <= 6; i++)
        {
            float a = tipAng + MathF.PI * 0.5f - (float)i / 6f * MathF.PI;
            all.Add(new PointF(tip.X + MathF.Cos(a) * tipR, tip.Y + MathF.Sin(a) * tipR));
        }

        for (int i = n - 1; i >= 0; i--) all.Add(right[i]);

        // Root semicircle
        PointF root = spine[0];
        float rootR = radiusAt(0f);
        float rootAng = MathF.Atan2(spine[0].Y - spine[1].Y, spine[0].X - spine[1].X);
        for (int i = 0; i <= 6; i++)
        {
            float a = rootAng - MathF.PI * 0.5f - (float)i / 6f * MathF.PI;
            all.Add(new PointF(root.X + MathF.Cos(a) * rootR, root.Y + MathF.Sin(a) * rootR));
        }

        var path = new GraphicsPath();
        path.AddPolygon(all.ToArray());
        return path;
    }

    private static Color WithAlpha(Color c, int a) => Color.FromArgb(Math.Clamp(a, 0, 255), c);

    private static Color ShiftBrightness(Color c, float delta)
    {
        int Clamp255(int v) => Math.Clamp(v, 0, 255);
        int d = (int)(255 * delta);
        return Color.FromArgb(Clamp255(c.R + d), Clamp255(c.G + d), Clamp255(c.B + d));
    }

    private static float Lerp(float a, float b, float t) => a + (b - a) * t;
    private static PointF LerpPt(PointF a, PointF b, float t) => new(a.X + (b.X - a.X) * t, a.Y + (b.Y - a.Y) * t);
}
