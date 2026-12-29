using System.Drawing;

namespace MochiCursor;

public enum CatState { Follow, Swat, Dangle, Drop, Roll, Dizzy, Sleep, Stretch, Meow, Purr, Boogie, Startled }

public sealed class CatBrain
{
    public CatState State { get; private set; } = CatState.Follow;
    public float X = 400, Y = 300;
    public float VX, VY;
    public int Facing = 1;
    public float MouseX = 400, MouseY = 300;
    public Rectangle Arena = new(0, 0, 1920, 1080);
    public PoseData CurrentPose => _pose;

    private readonly SoundEngine? _sound;
    private AppSettings _settings = new();

    private float _time;
    private float _stateTime;
    private float _timeSinceInput = 2f;
    private float _prevMouseX, _prevMouseY;
    private float _mouseVX, _mouseVY;
    private float _mouseSpeed;

    // Gait & posture smoothing
    private float _gaitPhase;
    private float _walkBlend;
    private float _sitAmount;
    private float _stretchAmount;
    private float _lookX, _lookY;
    private float _headTiltExtra;
    private float _breathPhase;
    private float _hopOffset;

    // Springs & micro animations
    private float _squash, _squashVel;
    private float _blinkTimer = 2.4f, _blinkProgress = -1f;
    private float _earTimer = 3f, _earTwitchL, _earTwitchR;
    private float _tailPuff;

    // Action state variables
    private float _swatWX, _swatWY;
    private PointF _swatPawLocal = new(24f, -34f);
    private float _pressX, _pressY, _pressHoldTime;
    private int _swatCount;
    private bool _swatHitDone;
    private float _rollDir = 1f;
    private float _rollAngle;
    private float _dropTargetY;
    private float _swingDeg, _swingVel;
    private float _petAccum;
    private float _purrCooldown;
    private float _meowCooldown;
    private float _sleepZTimer;
    private float _heartTimer;
    private float _noteTimer;
    private float _wheelAccum;
    private float _rollCooldown;

    // Shake detection
    private readonly List<double> _reversals = new();
    private int _lastMoveDirX;

    private readonly List<Particle> _particles = new();
    private readonly PoseData _pose = new();

    public float BlinkOverride = -1f; // >=0 forces EyeOpen for tests

    public CatBrain(SoundEngine? sound = null, float startX = 400, float startY = 300)
    {
        _sound = sound;
        X = startX; Y = startY;
        MouseX = startX; MouseY = startY;
        _prevMouseX = startX; _prevMouseY = startY;
    }

    private void Enter(CatState s)
    {
        State = s;
        _stateTime = 0f;
    }

    public void ResetMouseBaseline(float mx, float my)
    {
        _prevMouseX = mx; _prevMouseY = my;
        MouseX = mx; MouseY = my;
    }

    public void ForceMeow()
    {
        if (State == CatState.Sleep) WakeFromSleep(false);
        if (State == CatState.Dangle) return;
        Enter(CatState.Meow);
        _sound?.Play(PetSound.Meow);
        SpawnParticle(ParticleKind.Heart, X + 18 * Facing, Y - 70, size: 11f);
    }

    public void ForcePurr()
    {
        if (State == CatState.Dangle) return;
        if (State == CatState.Sleep) WakeFromSleep(false);
        Enter(CatState.Purr);
        _purrCooldown = 4f;
        _sound?.Play(PetSound.Purr);
    }

    public void ForceStretch()
    {
        if (State == CatState.Dangle) return;
        Enter(CatState.Stretch);
    }

    public void ForceSleep()
    {
        if (State == CatState.Dangle) return;
        Enter(CatState.Sleep);
        _sitAmount = 1f;
        _walkBlend = 0f;
        _timeSinceInput = Math.Max(_timeSinceInput, _settings.SleepDelaySeconds + 1);
        _sleepZTimer = 0.2f;
        _mouseVX = _mouseVY = _mouseSpeed = 0f;
    }

    public void ForceDizzy()
    {
        if (State == CatState.Dangle) Enter(CatState.Follow);
        EnterDizzy();
    }

    public void ForceRoll(int dir = 1)
    {
        if (State == CatState.Dangle) return;
        _rollDir = dir >= 0 ? 1f : -1f;
        Enter(CatState.Roll);
        _rollCooldown = 0.5f;
        _sound?.Play(PetSound.Roll);
    }

    public void ForceSwat(float x, float y)
    {
        if (State == CatState.Sleep) WakeFromSleep(true);
        StartSwat(x, y);
    }

    private void WakeFromSleep(bool startle)
    {
        if (startle)
        {
            Enter(CatState.Startled);
            _squashVel += 4.2f;
            _tailPuff = 1f;
            _sound?.Play(PetSound.Meow);
        }
        else
        {
            Enter(CatState.Stretch);
        }
    }

    private void StartSwat(float wx, float wy)
    {
        _swatWX = wx;
        _swatWY = wy;
        _swatCount++;
        _swatHitDone = false;
        Enter(CatState.Swat);
        Facing = wx >= X ? 1 : -1;
    }

    private void EnterDangle(float gx, float gy)
    {
        Enter(CatState.Dangle);
        X = gx; Y = gy;
        _swingDeg = 0f;
        _swingVel = Math.Clamp(_mouseVX * 0.05f, -120f, 120f);
        _sound?.Play(PetSound.Pop);
        SpawnParticle(ParticleKind.Heart, X, Y - 30, size: 10f);
    }

    private void EnterDizzy()
    {
        Enter(CatState.Dizzy);
        _reversals.Clear();
        _sound?.Play(PetSound.Dizzy);
    }

    public void Tick(float dt, InputFrame input, AppSettings settings)
    {
        if (dt <= 0f) return;
        dt = Math.Min(dt, 0.05f);
        _settings = settings;
        _time += dt;
        _stateTime += dt;
        _breathPhase += dt;

        MouseX = input.X; MouseY = input.Y;
        float mdx = input.X - _prevMouseX;
        float mdy = input.Y - _prevMouseY;
        float mDist = MathF.Sqrt(mdx * mdx + mdy * mdy);
        _prevMouseX = input.X; _prevMouseY = input.Y;

        if (dt > 0.0001f)
        {
            _mouseVX = Lerp(_mouseVX, mdx / dt, 0.5f);
            _mouseVY = Lerp(_mouseVY, mdy / dt, 0.5f);
        }
        _mouseSpeed = MathF.Sqrt(_mouseVX * _mouseVX + _mouseVY * _mouseVY);

        bool anyInput = mDist > 2.5f || input.LeftPressed || input.LeftReleased || input.RightPressed || input.MiddlePressed || input.WheelDelta != 0 || input.VolumeKeyPressed;
        if (anyInput) _timeSinceInput = 0f; else _timeSinceInput += dt;

        // Cooldowns & continuous micro animations
        _purrCooldown = Math.Max(0f, _purrCooldown - dt);
        _meowCooldown = Math.Max(0f, _meowCooldown - dt);
        _rollCooldown = Math.Max(0f, _rollCooldown - dt);
        _tailPuff = Math.Max(0f, _tailPuff - dt * 2.2f);
        _earTwitchL *= MathF.Exp(-dt * 14f);
        _earTwitchR *= MathF.Exp(-dt * 14f);
        _earTimer -= dt;
        if (_earTimer <= 0f)
        {
            _earTimer = 2f + (float)Random.Shared.NextDouble() * 4f;
            if (State == CatState.Follow)
            {
                if (Random.Shared.Next(2) == 0) _earTwitchL = 22f; else _earTwitchR = -20f;
            }
        }

        // Blink
        if (_blinkProgress >= 0f)
        {
            _blinkProgress += dt / 0.14f;
            if (_blinkProgress >= 1f) _blinkProgress = -1f;
        }
        else
        {
            _blinkTimer -= dt;
            if (_blinkTimer <= 0f)
            {
                _blinkTimer = 2.2f + (float)Random.Shared.NextDouble() * 3.2f;
                if (State != CatState.Sleep) _blinkProgress = 0f;
            }
        }

        // Squash spring
        _squashVel += (-240f * _squash - 14f * _squashVel) * dt;
        _squash += _squashVel * dt;
        _squash = Math.Clamp(_squash, -0.28f, 0.32f);

        // Shake detector (direction reversals at high speed)
        if (MathF.Abs(_mouseVX) > 850f && dt > 0f)
        {
            int dir = _mouseVX > 0 ? 1 : -1;
            if (_lastMoveDirX != 0 && dir != _lastMoveDirX)
                _reversals.Add(_time);
            _lastMoveDirX = dir;
        }
        _reversals.RemoveAll(t => _time - t > 0.95);
        if (_reversals.Count >= 5 && State != CatState.Dizzy && State != CatState.Dangle)
        {
            if (State == CatState.Sleep) WakeFromSleep(true);
            else EnterDizzy();
        }

        // Wheel rolling
        if (input.WheelDelta != 0) _wheelAccum += input.WheelDelta;
        _wheelAccum *= MathF.Exp(-dt * 5f);
        if (MathF.Abs(_wheelAccum) >= 120f && _rollCooldown <= 0f && State != CatState.Dangle)
        {
            ForceRoll(_wheelAccum < 0 ? 1 : -1);
            _wheelAccum = 0f;
        }

        // Global reactions (respect higher-priority states)
        if (input.RightPressed && State != CatState.Dangle && State != CatState.Dizzy && State != CatState.Swat && _meowCooldown <= 0f)
        {
            ForceMeow();
            _meowCooldown = 0.45f;
        }
        if (input.MiddlePressed && State != CatState.Dangle)
        {
            ForcePurr();
        }
        if (input.VolumeKeyPressed && State != CatState.Dangle)
        {
            if (State == CatState.Sleep) WakeFromSleep(false);
            if (State != CatState.Dizzy) Enter(CatState.Boogie);
            _sound?.Play(PetSound.Purr);
        }
        if (input.LeftPressed)
        {
            _pressX = input.X; _pressY = input.Y; _pressHoldTime = 0f;
            if (State == CatState.Sleep)
            {
                WakeFromSleep(true);
            }
            else if (State != CatState.Dangle && State != CatState.Dizzy)
            {
                StartSwat(input.X, input.Y);
            }
        }
        else if (input.LeftDown)
        {
            _pressHoldTime += dt;
        }

        // Dangle initiation: hold left button briefly or drag it away from press point
        if (input.LeftDown && State != CatState.Dangle && State != CatState.Drop && State != CatState.Sleep && State != CatState.Dizzy && State != CatState.Startled)
        {
            float dFromPress = MathF.Sqrt((input.X - _pressX) * (input.X - _pressX) + (input.Y - _pressY) * (input.Y - _pressY));
            if (_pressHoldTime > 0.26f || dFromPress > 28f)
            {
                EnterDangle(input.X, input.Y);
            }
        }

        // State logic
        float speed = 0f;
        bool overridePaws = false;
        PointF pawFL = new(18, -4), pawFR = new(9, -4), pawBL = new(-20, -4), pawBR = new(-29, -4);
        float hipYOff = 0f, shoulderYOff = 0f, crouch = 0f, stretch = 0f;
        EyeMode eyeMode = EyeMode.Normal;
        float mouthOpen = 0f, blush = 0f, earFlatten = 0f;
        float pupilScale = 1f, whiskerSplay = 1f;
        float headTilt = 0f, headOffX = 0f, headOffY = 0f;
        float swatProg = -1f, swingDeg = 0f, orbitStars = 0f;
        PoseMode mode = PoseMode.Normal;
        PointF[] tail = DefaultHappyTail(hipYOff, speed);

        switch (State)
        {
            case CatState.Follow:
            {
                Vector2Off(settings.Pointer, out float tx, out float ty);
                float dx = tx - X, dy = ty - Y;
                float dist = MathF.Sqrt(dx * dx + dy * dy);
                float maxSpd = 940f * settings.Speed;
                float dz = settings.Pointer == PointerMode.Native ? 8f : 5f;
                float desiredSpd = dist > dz ? Math.Clamp((dist - dz) * 7.5f, 0f, maxSpd) : 0f;
                float dvx = dist > 0.01f ? dx / dist * desiredSpd : 0f;
                float dvy = dist > 0.01f ? dy / dist * desiredSpd : 0f;
                float k = 1f - MathF.Exp(-11f * dt);
                VX = Lerp(VX, dvx, k);
                VY = Lerp(VY, dvy, k);
                X += VX * dt;
                Y += VY * dt;

                speed = MathF.Sqrt(VX * VX + VY * VY);
                if (MathF.Abs(VX) > 32f)
                {
                    int nf = VX > 0 ? 1 : -1;
                    if (nf != Facing) _squashVel += 0.9f;
                    Facing = nf;
                }

                float targetWalk = Math.Clamp(speed / 65f, 0f, 1f);
                _walkBlend = Lerp(_walkBlend, targetWalk, 1f - MathF.Exp(-12f * dt));
                _gaitPhase = (_gaitPhase + dt * (1.6f + speed * 0.0078f)) % 1f;

                bool wantSit = speed < 14f && _timeSinceInput > 0.85f;
                _sitAmount = Lerp(_sitAmount, wantSit ? 1f : 0f, 1f - MathF.Exp(-(wantSit ? 5f : 11f) * dt));
                _stretchAmount = Lerp(_stretchAmount, 0f, 1f - MathF.Exp(-12f * dt));

                // Random stretch & yawn while sitting idle
                if (_sitAmount > 0.85f && _stateTime > 5f && Random.Shared.NextDouble() < dt * 0.09)
                {
                    Enter(CatState.Stretch);
                    break;
                }

                // Sleep after idle delay
                if (_timeSinceInput > settings.SleepDelaySeconds && settings.SleepDelaySeconds > 0)
                {
                    Enter(CatState.Sleep);
                    _sleepZTimer = 0.3f;
                    VX = VY = 0f;
                    break;
                }

                // Petting detection: gentle strokes on an already-resting cat's head
                float headSX = X + 26 * Facing * settings.Size;
                float headSY = Y - 58 * settings.Size;
                float dh = MathF.Sqrt((input.X - headSX) * (input.X - headSX) + (input.Y - headSY) * (input.Y - headSY));
                if (_sitAmount > 0.5f && dh < 30f * settings.Size && _mouseSpeed > 8f && _mouseSpeed < 150f)
                    _petAccum += dt;
                else
                    _petAccum = Math.Max(0f, _petAccum - dt * 2f);
                if (_petAccum > 1.15f && _purrCooldown <= 0f)
                {
                    _petAccum = -2.5f;
                    ForcePurr();
                }

                ComputeWalkPose(walk: _walkBlend, sit: _sitAmount, out pawFL, out pawFR, out pawBL, out pawBR, out hipYOff, out shoulderYOff);
                tail = BuildTailForMove(speed, hipYOff, _sitAmount);
                mouthOpen = _timeSinceInput < 0.6f ? 0f : mouthOpen;
                break;
            }

            case CatState.Swat:
            {
                const float dur = 0.34f;
                float t = Math.Clamp(_stateTime / dur, 0f, 1f);
                swatProg = t;
                ComputeWalkPose(_walkBlend * 0.5f, 0f, out pawFL, out pawFR, out pawBL, out pawBR, out hipYOff, out shoulderYOff);
                float scale = settings.Size;
                float lx = (_swatWX - X) * Facing / scale;
                float ly = (_swatWY - Y - _hopOffset) / scale;
                lx = Math.Clamp(lx, -14f, 68f);
                ly = Math.Clamp(ly, -88f, 4f);

                bool nearPaw = (_swatCount % 2 == 1);
                PointF rest = nearPaw ? pawFL : pawFR;
                PointF windup = new(lx - 14f, ly - 12f);
                PointF strike = new(lx + 12f, ly + 3f);

                PointF p;
                if (t < 0.26f)
                {
                    float u = EaseOut(t / 0.26f);
                    p = LerpPt(rest, windup, u);
                    crouch = u * 0.7f;
                    earFlatten = u * 0.55f;
                }
                else if (t < 0.62f)
                {
                    float u = EaseOut((t - 0.26f) / 0.36f);
                    p = LerpPt(windup, strike, u);
                    crouch = 0.7f - u * 0.3f;
                    earFlatten = 0.75f;
                    if (!_swatHitDone)
                    {
                        _swatHitDone = true;
                        _squashVel -= 2.2f;
                        _sound?.Play(PetSound.Swat);
                        for (int i = 0; i < 4; i++)
                            SpawnParticle(ParticleKind.Spark, _swatWX, _swatWY, size: 9f + i * 2f);
                    }
                }
                else
                {
                    float u = EaseInOut((t - 0.62f) / 0.38f);
                    p = LerpPt(strike, rest, u);
                    crouch = 0.4f * (1f - u);
                    earFlatten = 0.75f * (1f - u);
                }

                if (nearPaw) pawFL = p; else pawFR = p;
                _swatPawLocal = p;
                overridePaws = true;
                eyeMode = EyeMode.Squint;
                hipYOff += crouch * 4f;
                shoulderYOff += crouch * 5f;
                headOffY += crouch * 4f;
                tail = BuildLashingTail(hipYOff, _time * 20f);
                if (t >= 1f) { Enter(CatState.Follow); _sitAmount = 0f; }
                break;
            }

            case CatState.Dangle:
            {
                // Paws cling 1:1 to the pointer; body swings below it like a pendulum.
                X = input.X;
                Y = input.Y;
                VX = Lerp(VX, _mouseVX, 0.35f);
                VY = Lerp(VY, _mouseVY, 0.35f);

                float targetSwing = Math.Clamp(VX * 0.042f, -38f, 38f);
                _swingVel += ((-85f * (_swingDeg - targetSwing)) - 7.5f * _swingVel) * dt;
                _swingDeg += _swingVel * dt;
                swingDeg = _swingDeg;
                mode = PoseMode.Dangle;

                eyeMode = EyeMode.Normal;
                pupilScale = 1.25f;
                mouthOpen = 0.16f + 0.08f * MathF.Sin(_time * 8f);
                earFlatten = 0.25f;
                _sitAmount = 0f;
                _walkBlend = 0f;

                if (input.LeftReleased || !input.LeftDown)
                {
                    Enter(CatState.Drop);
                    // Cat's feet while hanging are ~122 local units below grip point.
                    X = input.X;
                    Y = input.Y + 122f * settings.Size * _pose.ScaleY;
                    VX = _mouseVX * 0.35f;
                    VY = 30f;
                    _dropTargetY = Math.Min(Y + 16f, Arena.Bottom - 8);
                    _squashVel += 2.0f;
                    _hopOffset = 0f;
                }
                break;
            }

            case CatState.Drop:
            {
                VY += 2200f * dt;
                X += VX * dt;
                Y += VY * dt;
                float targetY = Math.Min(_dropTargetY, Arena.Bottom - 8);
                mode = PoseMode.Normal;
                eyeMode = EyeMode.Wide;
                pawFL = new PointF(22f, -8f); pawFR = new PointF(28f, -10f);
                pawBL = new PointF(-18f, -6f); pawBR = new PointF(-26f, -8f);
                overridePaws = true;
                tail = BuildStartledTail(0f);

                if (Y >= targetY || _stateTime > 1.4f)
                {
                    Y = targetY;
                    _squashVel -= 3.4f;
                    SpawnParticle(ParticleKind.Puff, X - 22, Y, size: 10f);
                    SpawnParticle(ParticleKind.Puff, X + 22, Y, size: 10f);
                    Enter(CatState.Follow);
                    VY = 0f;
                }
                break;
            }

            case CatState.Roll:
            {
                mode = PoseMode.Curl;
                eyeMode = EyeMode.Happy;
                const float rollDur = 1.0f;
                float u = Math.Clamp(_stateTime / rollDur, 0f, 1f);
                float speedShape = (MathF.PI * 0.5f) * MathF.Sin(u * MathF.PI); // integrates to 1 over [0,1]
                _rollAngle += _rollDir * 720f * speedShape * dt; // two exact turns, smooth start & stop
                X += _rollDir * 420f * speedShape * dt;
                if (X < Arena.Left + 45) { X = Arena.Left + 45; _rollDir = 1f; }
                if (X > Arena.Right - 45) { X = Arena.Right - 45; _rollDir = -1f; }
                _hopOffset = -MathF.Abs(MathF.Sin(u * MathF.PI * 4f)) * 6f * MathF.Sin(u * MathF.PI);

                if (_stateTime >= rollDur)
                {
                    _hopOffset = 0f;
                    _squashVel += 2.2f;
                    _rollAngle = 0f;
                    Enter(CatState.Follow);
                    _sitAmount = 0f;
                    _sound?.Play(PetSound.Pop);
                }
                break;
            }

            case CatState.Dizzy:
            {
                eyeMode = EyeMode.Dizzy;
                blush = 0.2f;
                if (_stateTime < 0.32f)
                {
                    mode = PoseMode.Normal;
                    X += MathF.Sin(_time * 62f) * 1.8f;
                    headTilt = MathF.Sin(_time * 48f) * 24f;
                    earFlatten = 0.7f;
                    orbitStars = _stateTime / 0.32f;
                    pawFL = new PointF(24f, -3f); pawFR = new PointF(30f, -3f);
                    pawBL = new PointF(-14f, -3f); pawBR = new PointF(-8f, -3f);
                    overridePaws = true;
                }
                else if (_stateTime < 2.15f)
                {
                    mode = PoseMode.SideDizzy;
                    orbitStars = 1f;
                    headTilt = 18f;
                }
                else
                {
                    mode = PoseMode.Normal;
                    float u = (_stateTime - 2.15f) / 0.45f;
                    headTilt = MathF.Sin(_time * 38f) * 14f * (1f - u);
                    orbitStars = 1f - u;
                    earFlatten = 0.3f * (1f - u);
                    if (_stateTime >= 2.6f) { Enter(CatState.Follow); orbitStars = 0f; }
                }
                tail = BuildLashingTail(0f, _time * 10f);
                break;
            }

            case CatState.Sleep:
            {
                mode = PoseMode.Curl;
                eyeMode = EyeMode.Closed;
                VX = VY = 0f;
                mouthOpen = 0.05f + 0.05f * MathF.Sin(_breathPhase * 2.1f);

                _sleepZTimer -= dt;
                if (_sleepZTimer <= 0f)
                {
                    _sleepZTimer = 1.1f;
                    SpawnParticle(ParticleKind.Z, X + 18 * Facing * settings.Size, Y - 60 * settings.Size, size: 14f * settings.Size);
                }

                if (_stateTime > 0.25f && mDist > 2.5f)
                {
                    WakeFromSleep(false);
                }
                break;
            }

            case CatState.Stretch:
            {
                float t = Math.Clamp(_stateTime / 1.05f, 0f, 1f);
                float s = MathF.Sin(Math.Clamp(t / 0.78f, 0f, 1f) * MathF.PI);
                if (t < 0.78f) s = EaseInOut(Math.Clamp(t / 0.24f, 0f, 1f)) * (1f - 0.15f * EaseInOut(Math.Clamp((t - 0.24f) / 0.54f, 0f, 1f)));
                else s = 0.85f * (1f - EaseInOut((t - 0.78f) / 0.22f));

                stretch = s;
                _stretchAmount = s;
                ComputeWalkPose(0f, 0f, out pawFL, out pawFR, out pawBL, out pawBR, out hipYOff, out shoulderYOff);
                hipYOff -= 10f * s;
                shoulderYOff += 17f * s;
                pawFL = new PointF(18f + 33f * s, -4f);
                pawFR = new PointF(12f + 36f * s, -4f);
                pawBL = new PointF(-20f - 5f * s, -4f);
                pawBR = new PointF(-28f - 5f * s, -4f);
                overridePaws = true;
                headOffY += 4f * s;
                headTilt = 8f * s;
                eyeMode = EyeMode.Squint;
                mouthOpen = 0.95f * MathF.Sin(Math.Clamp((t - 0.1f) / 0.55f, 0f, 1f) * MathF.PI);
                earFlatten = 0.35f * s;

                // Tail straight up with happy hook during stretch
                PointF root = new(-34f, -38f + hipYOff);
                tail = new[]
                {
                    root,
                    new PointF(-40f, root.Y - 16f),
                    new PointF(-42f, root.Y - 34f),
                    new PointF(-40f, root.Y - 50f),
                    new PointF(-33f + MathF.Sin(_time * 10f) * 2f, root.Y - 55f)
                };

                if (_stateTime >= 1.05f)
                {
                    _stretchAmount = 0f;
                    Enter(CatState.Follow);
                    _timeSinceInput = 0f;
                }
                break;
            }

            case CatState.Meow:
            {
                float t = Math.Clamp(_stateTime / 0.48f, 0f, 1f);
                mouthOpen = MeowMouthCurve(t);
                headTilt = -13f * MathF.Sin(t * MathF.PI * 0.85f) + 4f * t;
                blush = 0.55f * MathF.Sin(t * MathF.PI);
                _sitAmount = Lerp(_sitAmount, 1f, 1f - MathF.Exp(-10f * dt));
                VX *= MathF.Exp(-12f * dt); VY *= MathF.Exp(-12f * dt);
                X += VX * dt; Y += VY * dt;
                ComputeWalkPose(0f, _sitAmount, out pawFL, out pawFR, out pawBL, out pawBR, out hipYOff, out shoulderYOff);
                tail = BuildTailForMove(0f, hipYOff, _sitAmount * 0.5f);
                if (_stateTime >= 0.48f) Enter(CatState.Follow);
                break;
            }

            case CatState.Purr:
            {
                float t = Math.Clamp(_stateTime / 1.9f, 0f, 1f);
                eyeMode = EyeMode.Happy;
                blush = MathF.Sin(Math.Clamp(t * 1.4f, 0f, 1f) * MathF.PI * 0.5f) * (t > 0.75f ? (1f - t) / 0.25f : 1f);
                mouthOpen = 0.12f;
                headTilt = -6f + MathF.Sin(_time * 3.2f) * 3f;
                // Gentle nuzzle toward cursor
                float toMx = input.X - X;
                headOffX = Math.Clamp(toMx * Facing * 0.08f, -4f, 5f);
                headOffY = 2.5f + MathF.Sin(_time * 28f) * 0.45f; // tiny vibration
                _sitAmount = Lerp(_sitAmount, 1f, 1f - MathF.Exp(-10f * dt));
                VX *= MathF.Exp(-12f * dt); VY *= MathF.Exp(-12f * dt);
                ComputeWalkPose(0f, _sitAmount, out pawFL, out pawFR, out pawBL, out pawBR, out hipYOff, out shoulderYOff);
                tail = BuildTailForMove(0f, hipYOff, _sitAmount * 0.6f);

                _heartTimer -= dt;
                if (_heartTimer <= 0f)
                {
                    _heartTimer = 0.48f;
                    SpawnParticle(ParticleKind.Heart, X + (20 + (float)Random.Shared.NextDouble() * 18) * Facing, Y - 74 * settings.Size, size: 10f + (float)Random.Shared.NextDouble() * 4f);
                }
                if (_stateTime >= 1.9f) Enter(CatState.Follow);
                break;
            }

            case CatState.Boogie:
            {
                float t = Math.Clamp(_stateTime / 1.35f, 0f, 1f);
                _hopOffset = -MathF.Abs(MathF.Sin(_time * 15f)) * 14f;
                headTilt = MathF.Sin(_time * 15f) * 16f;
                eyeMode = EyeMode.Happy;
                mouthOpen = 0.2f;
                blush = 0.4f;
                ComputeWalkPose(0f, 0f, out pawFL, out pawFR, out pawBL, out pawBR, out hipYOff, out shoulderYOff);
                pawFL = new PointF(20f, -4f - MathF.Abs(MathF.Sin(_time * 15f)) * 12f);
                pawFR = new PointF(24f, -4f - MathF.Abs(MathF.Cos(_time * 15f)) * 12f);
                overridePaws = true;
                tail = BuildTailForMove(180f, hipYOff, 0f);

                _noteTimer -= dt;
                if (_noteTimer <= 0f)
                {
                    _noteTimer = 0.26f;
                    SpawnParticle(ParticleKind.Note, X + (float)(Random.Shared.NextDouble() - 0.5) * 50, Y - 78, size: 13f);
                }
                if (_stateTime >= 1.35f) { _hopOffset = 0f; Enter(CatState.Follow); }
                break;
            }

            case CatState.Startled:
            {
                float t = Math.Clamp(_stateTime / 0.62f, 0f, 1f);
                _hopOffset = -MathF.Sin(t * MathF.PI) * 38f;
                eyeMode = EyeMode.Wide;
                pupilScale = 0.72f;
                mouthOpen = 0.7f * MathF.Sin(t * MathF.PI);
                earFlatten = 0f;
                _tailPuff = Math.Max(_tailPuff, 1f - t * 0.6f);
                pawFL = new PointF(28f, -6f - MathF.Sin(t * MathF.PI) * 16f);
                pawFR = new PointF(8f, -6f - MathF.Sin(t * MathF.PI) * 18f);
                pawBL = new PointF(-30f, -4f - MathF.Sin(t * MathF.PI) * 10f);
                pawBR = new PointF(-36f, -4f - MathF.Sin(t * MathF.PI) * 8f);
                overridePaws = true;
                tail = BuildStartledTail(hipYOff);
                if (_stateTime >= 0.62f)
                {
                    _hopOffset = 0f;
                    _squashVel -= 3f;
                    SpawnParticle(ParticleKind.Puff, X - 20, Y, size: 9f);
                    SpawnParticle(ParticleKind.Puff, X + 20, Y, size: 9f);
                    Enter(CatState.Follow);
                    _timeSinceInput = 0f;
                }
                break;
            }
        }

        ClampArena(settings);

        // Smooth gaze toward pointer (in cat local forward terms)
        float hxScreen = X + 26f * Facing * settings.Size;
        float hyScreen = Y - 58f * settings.Size + _hopOffset;
        float gdx = input.X - hxScreen, gdy = input.Y - hyScreen;
        float gd = MathF.Sqrt(gdx * gdx + gdy * gdy);
        float targetLookX = gd > 1f ? Math.Clamp(gdx / gd * MathF.Min(1f, gd / 70f), -1f, 1f) * Facing * 2.3f : 0f;
        float targetLookY = gd > 1f ? Math.Clamp(gdy / gd * MathF.Min(1f, gd / 70f), -1f, 1f) * 2f : 0f;
        float lk = 1f - MathF.Exp(-10f * dt);
        _lookX = Lerp(_lookX, targetLookX, lk);
        _lookY = Lerp(_lookY, targetLookY, lk);
        _headTiltExtra = Lerp(_headTiltExtra, headTilt, 1f - MathF.Exp(-14f * dt));

        // Blink factor
        float eyeOpen = 1f;
        if (_blinkProgress >= 0f) eyeOpen = 1f - MathF.Sin(_blinkProgress * MathF.PI);
        if (BlinkOverride >= 0f) eyeOpen = BlinkOverride;
        if (eyeMode != EyeMode.Normal && eyeMode != EyeMode.Wide) eyeOpen = 1f;

        // Fill pose
        _pose.Mode = mode;
        _pose.Facing = Facing;
        _pose.Scale = settings.Size;
        _pose.ScaleX = MathF.Max(0.6f, 1f - _squash * 0.65f);
        _pose.ScaleY = MathF.Max(0.6f, 1f + _squash * 0.85f + (mode == PoseMode.Curl ? MathF.Sin(_breathPhase * (State == CatState.Sleep ? 2.1f : 5f)) * 0.035f : MathF.Sin(_breathPhase * 3.1f) * 0.012f));

        if (mode == PoseMode.Dangle)
        {
            _pose.GroundX = X;
            _pose.GroundY = Y;
            _pose.ShadowY = Y;
            _pose.SwingDeg = swingDeg;
            _pose.ScaleY = 1f + Math.Clamp((MathF.Abs(VX) + MathF.Abs(VY)) / 2200f, 0f, 0.22f);
            _pose.ScaleX = 1f / _pose.ScaleY;
        }
        else
        {
            _pose.GroundX = X;
            _pose.GroundY = Y + _hopOffset;
            _pose.ShadowY = Y;
        }

        _pose.HipYOff = hipYOff;
        _pose.ShoulderYOff = shoulderYOff;
        _pose.SitAmount = _sitAmount;
        _pose.StretchAmount = stretch;
        _pose.CrouchAmount = crouch;
        _pose.Breath = MathF.Sin(_breathPhase * 3f);
        _pose.HeadOffsetX = headOffX + MathF.Sin(_gaitPhase * MathF.PI * 2f) * 1.5f * _walkBlend;
        _pose.HeadOffsetY = headOffY - MathF.Abs(MathF.Sin(_gaitPhase * MathF.PI * 2f)) * 3.5f * _walkBlend;
        _pose.HeadTiltDeg = _headTiltExtra + MathF.Sin(_gaitPhase * MathF.PI * 2f) * 3f * _walkBlend;
        _pose.LookX = _lookX;
        _pose.LookY = _lookY;
        _pose.EyeOpen = eyeOpen;
        _pose.EyeMode = eyeMode;
        _pose.PupilScale = pupilScale;
        _pose.MouthOpen = mouthOpen;
        _pose.Blush = blush;
        _pose.EarFlatten = earFlatten;
        _pose.EarTwitchL = _earTwitchL;
        _pose.EarTwitchR = _earTwitchR;
        _pose.WhiskerSplay = whiskerSplay;
        _pose.PawFL = pawFL; _pose.PawFR = pawFR; _pose.PawBL = pawBL; _pose.PawBR = pawBR;
        _pose.TailCtrl = tail;
        _pose.TailPuff = _tailPuff;
        _pose.SwatProgress = swatProg;
        _pose.SwatPaw = _swatPawLocal;
        _pose.RollAngleDeg = _rollAngle;
        _pose.OrbitStars = orbitStars;
        _pose.Time = _time;

        UpdateParticles(dt, settings);
        _pose.Particles = _particles;
        _ = overridePaws;
    }

    private void Vector2Off(PointerMode mode, out float tx, out float ty)
    {
        if (mode == PointerMode.Native)
        {
            tx = MouseX - 46f * _settings.Size * Facing;
            ty = MouseY + 28f * _settings.Size;
        }
        else
        {
            // Cat follows behind the marker: marker sits on the floor in front of its front paws.
            tx = MouseX - 34f * _settings.Size * Facing;
            ty = MouseY + 18f * _settings.Size;
        }
    }

    private static float SafeClamp(float v, float min, float max)
        => max < min ? (min + max) * 0.5f : Math.Clamp(v, min, max);

    private void ClampArena(AppSettings s)
    {
        if (State == CatState.Dangle)
        {
            X = SafeClamp(X, Arena.Left + 32f * s.Size, Arena.Right - 32f * s.Size);
            Y = SafeClamp(Y, Arena.Top + 18f, Arena.Bottom - 172f * s.Size);
        }
        else
        {
            X = SafeClamp(X, Arena.Left + 72f * s.Size, Arena.Right - 76f * s.Size);
            Y = SafeClamp(Y, Arena.Top + 96f * s.Size, Arena.Bottom - 4);
        }
    }

    private void ComputeWalkPose(float walk, float sit, out PointF fl, out PointF fr, out PointF bl, out PointF br, out float hipYOff, out float shoulderYOff)
    {
        hipYOff = 15f * sit;
        shoulderYOff = -6f * sit;

        PointF Stand(PointF standP, PointF sitP, float off, bool front)
        {
            PointF rest = LerpPt(standP, sitP, sit);
            float strideHalf = 4f + 12f * walk;
            float stepH = 2f + 11f * walk;
            float p = (_gaitPhase + off) % 1f;
            if (p < 0f) p += 1f;
            float lx, ly;
            if (p < 0.4f)
            {
                float u = p / 0.4f;
                lx = Lerp(-strideHalf, strideHalf, EaseInOut(u));
                ly = -MathF.Sin(u * MathF.PI) * stepH;
            }
            else
            {
                float u = (p - 0.4f) / 0.6f;
                lx = Lerp(strideHalf, -strideHalf, u);
                ly = 0f;
            }
            PointF gait = new((front ? 14f : -24f) + lx, -4f + ly);
            return LerpPt(rest, gait, walk);
        }

        // Lateral-sequence walk order: BL -> FL -> BR -> FR
        bl = Stand(new PointF(-20, -4), new PointF(-25, -4), 0.0f, false);
        fl = Stand(new PointF(18, -4), new PointF(20, -4), 0.28f, true);
        br = Stand(new PointF(-28, -4), new PointF(-32, -4), 0.5f, false);
        fr = Stand(new PointF(9, -4), new PointF(26, -4), 0.78f, true);
    }

    private PointF[] DefaultHappyTail(float hipYOff, float speed)
    {
        PointF root = new(-34f, -38f + hipYOff + 3f);
        float sway = MathF.Sin(_time * 3.2f);
        float tipX = -44f + sway * 4.5f;
        return new[]
        {
            root,
            new PointF(-45f, root.Y - 13f),
            new PointF(-55f, root.Y - 29f),
            new PointF(-55f + sway * 2f, root.Y - 44f),
            new PointF(tipX, root.Y - 51f + MathF.Cos(_time * 3.2f) * 1.5f)
        };
    }

    private PointF[] BuildTailForMove(float speed, float hipYOff, float sit)
    {
        PointF[] happy = DefaultHappyTail(hipYOff, speed);
        float runF = Math.Clamp(speed / 480f, 0f, 1f);
        if (runF > 0.01f)
        {
            PointF root = happy[0];
            float wave = MathF.Sin(_time * 14f);
            var run = new[]
            {
                root,
                new PointF(-47f, root.Y - 5f + wave * 2f),
                new PointF(-62f, root.Y - 9f + wave * 5f),
                new PointF(-76f, root.Y - 13f + wave * 7f),
                new PointF(-88f, root.Y - 18f + wave * 8f)
            };
            for (int i = 0; i < happy.Length; i++) happy[i] = LerpPt(happy[i], run[i], runF);
        }
        float sitW = Math.Clamp(sit * (1f - _walkBlend), 0f, 1f);
        if (sitW > 0.01f)
        {
            float sway = MathF.Sin(_time * 1.8f) * 2.5f;
            PointF root = happy[0];
            var wrap = new[]
            {
                root,
                new PointF(-45f, -14f + hipYOff * 0.2f),
                new PointF(-40f, -3f),
                new PointF(-22f + sway, -2.5f),
                new PointF(-8f + sway * 1.3f, -5f)
            };
            for (int i = 0; i < happy.Length; i++) happy[i] = LerpPt(happy[i], wrap[i], sitW);
        }
        return happy;
    }

    private PointF[] BuildLashingTail(float hipYOff, float phase)
    {
        PointF root = new(-34f, -38f + hipYOff + 3f);
        float s1 = MathF.Sin(phase), s2 = MathF.Sin(phase - 0.9f);
        return new[]
        {
            root,
            new PointF(-46f, root.Y - 10f + s1 * 3f),
            new PointF(-58f, root.Y - 20f + s1 * 9f),
            new PointF(-68f, root.Y - 28f + s2 * 13f),
            new PointF(-76f, root.Y - 32f + s2 * 16f)
        };
    }

    private PointF[] BuildStartledTail(float hipYOff)
    {
        PointF root = new(-34f, -38f + hipYOff + 3f);
        return new[]
        {
            root,
            new PointF(-45f, root.Y - 14f),
            new PointF(-52f, root.Y - 32f),
            new PointF(-50f, root.Y - 52f),
            new PointF(-42f, root.Y - 62f)
        };
    }

    private static float MeowMouthCurve(float t)
    {
        if (t < 0.3f) return EaseOut(t / 0.3f);
        if (t < 0.48f) return Lerp(1f, 0.5f, (t - 0.3f) / 0.18f);
        if (t < 0.62f) return Lerp(0.5f, 0.85f, (t - 0.48f) / 0.14f);
        return 0.85f * (1f - EaseInOut((t - 0.62f) / 0.38f));
    }

    private void SpawnParticle(ParticleKind kind, float x, float y, float size)
    {
        float jitter = (float)(Random.Shared.NextDouble() - 0.5) * 8f;
        var p = new Particle
        {
            Kind = kind,
            X = x + jitter,
            Y = y,
            Size = size,
            Life = kind switch
            {
                ParticleKind.Z => 2.5f,
                ParticleKind.Heart => 1.4f,
                ParticleKind.Spark => 0.38f,
                ParticleKind.Note => 1.3f,
                ParticleKind.Puff => 0.45f,
                _ => 1f
            },
            Color = kind switch
            {
                ParticleKind.Heart => Color.FromArgb(238, 110, 138),
                ParticleKind.Spark => Color.FromArgb(245, 185, 52),
                ParticleKind.Note => Color.FromArgb(90, 120, 220),
                ParticleKind.Z => Color.FromArgb(120, 140, 200),
                _ => Color.White
            }
        };
        switch (kind)
        {
            case ParticleKind.Z: p.Vx = 6f * Facing; p.Vy = -24f; break;
            case ParticleKind.Heart: p.Vx = (float)(Random.Shared.NextDouble() - 0.5) * 12f; p.Vy = -36f; break;
            case ParticleKind.Spark:
                float ang = (float)(Random.Shared.NextDouble() * Math.PI * 2);
                float sp = 60f + (float)Random.Shared.NextDouble() * 80f;
                p.Vx = MathF.Cos(ang) * sp; p.Vy = MathF.Sin(ang) * sp;
                break;
            case ParticleKind.Note: p.Vx = (float)(Random.Shared.NextDouble() - 0.5) * 20f; p.Vy = -42f; break;
            case ParticleKind.Puff: p.Vx = (x < X ? -1 : 1) * 28f; p.Vy = -10f; break;
        }
        _particles.Add(p);
        if (_particles.Count > 80) _particles.RemoveAt(0);
    }

    private void UpdateParticles(float dt, AppSettings s)
    {
        for (int i = _particles.Count - 1; i >= 0; i--)
        {
            var p = _particles[i];
            p.Age += dt;
            if (p.Age >= p.Life) { _particles.RemoveAt(i); continue; }
            p.X += p.Vx * dt;
            p.Y += p.Vy * dt;
            if (p.Kind == ParticleKind.Z) p.X += MathF.Sin(p.Age * 4f) * 12f * dt;
            if (p.Kind == ParticleKind.Heart) p.X += MathF.Sin(p.Age * 6f) * 16f * dt;
            if (p.Kind == ParticleKind.Spark) { p.Vx *= MathF.Exp(-dt * 8f); p.Vy *= MathF.Exp(-dt * 8f); }
            p.Rot = p.Kind == ParticleKind.Z ? MathF.Sin(p.Age * 3f) * 12f : p.Rot;
        }
    }

    public void ClearParticles() => _particles.Clear();

    private static float Lerp(float a, float b, float t) => a + (b - a) * Math.Clamp(t, 0f, 1f);
    private static PointF LerpPt(PointF a, PointF b, float t) => new(a.X + (b.X - a.X) * t, a.Y + (b.Y - a.Y) * t);
    private static float EaseOut(float u) { u = Math.Clamp(u, 0f, 1f); return 1f - (1f - u) * (1f - u) * (1f - u); }
    private static float EaseInOut(float u) { u = Math.Clamp(u, 0f, 1f); return u < 0.5f ? 2f * u * u : 1f - MathF.Pow(-2f * u + 2f, 2f) / 2f; }

    public static PointF LerpPoint(PointF a, PointF b, float t) => LerpPt(a, b, t);
}
