using System.Drawing;

namespace MochiCursor;

public enum PoseMode { Normal, Dangle, Curl, SideDizzy }
public enum EyeMode { Normal, Closed, Happy, Squint, Dizzy, Wide }
public enum ParticleKind { Z, Heart, Star, Note, Spark, Puff }

public sealed class Particle
{
    public ParticleKind Kind;
    public float X, Y, Vx, Vy;
    public float Age, Life = 1f;
    public float Size = 10f;
    public float Rot;
    public Color Color = Color.FromArgb(233, 181, 58);
}

public sealed class PoseData
{
    public PoseMode Mode = PoseMode.Normal;

    // Screen position of local origin (ground point under body for Normal; grip point for Dangle; ball center-bottom for Curl).
    public float GroundX, GroundY;
    public float ShadowY; // ground line for contact shadow (excludes jump hop)
    public float Scale = 1f;
    public float ScaleX = 1f, ScaleY = 1f;
    public int Facing = 1;

    // Body posture offsets in local coords (local origin = ground, -Y up, +X forward).
    public float HipYOff;       // rest hip y = -27
    public float ShoulderYOff;  // rest shoulder y = -27
    public float StretchX = 1f; // horizontal body stretch
    public float SitAmount;     // 0 stand .. 1 sit
    public float StretchAmount; // downward-dog stretch
    public float CrouchAmount;  // swat anticipation crouch
    public float BodyAngleDeg;  // extra body pitch for special moves
    public float Breath;        // 0..1 breathing cycle

    // Head & face
    public float HeadX = 31f, HeadY = -50f;
    public float HeadTiltDeg;
    public float HeadOffsetX, HeadOffsetY;
    public float LookX, LookY;  // -1..1 gaze offset
    public float EyeOpen = 1f;  // 0..1 blink factor
    public EyeMode EyeMode = EyeMode.Normal;
    public float PupilScale = 1f;
    public float MouthOpen;     // 0..1
    public float Blush;         // 0..1
    public float EarFlatten;    // 0..1
    public float EarTwitchL, EarTwitchR; // degrees
    public float WhiskerSplay = 1f;

    // Paws in local coords
    public PointF PawFL = new(19f, 0f);
    public PointF PawFR = new(10f, 0f);
    public PointF PawBL = new(-20f, 0f);
    public PointF PawBR = new(-30f, 0f);
    public float PawAngleFL, PawAngleFR;

    // Tail control points in local space (root first)
    public PointF[] TailCtrl =
    {
        new(-36f, -28f), new(-46f, -38f), new(-54f, -52f), new(-52f, -66f), new(-44f, -70f)
    };
    public float TailPuff;

    // Effects
    public float SwatProgress = -1f; // 0..1 during a swat
    public PointF SwatPaw = new(24f, -34f); // current local position of swatting paw
    public float RollAngleDeg;
    public float SwingDeg;           // pendulum angle in Dangle
    public float OrbitStars;         // 0..1 alpha of orbiting dizzy stars
    public float Time;

    public List<Particle> Particles = new();
}
