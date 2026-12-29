using System.Media;

namespace MochiCursor;

public enum PetSound { Meow, Purr, Swat, Pop, Roll, Dizzy }

/// <summary>
/// Synthesizes short PCM sounds in memory (no audio files needed) and plays them with volume caching.
/// </summary>
public sealed class SoundEngine : IDisposable
{
    private const int SampleRate = 22050;
    private readonly Dictionary<PetSound, SoundPlayer[]> _players = new();
    private readonly int[] _rr = new int[16];
    private readonly Dictionary<(PetSound, int), byte[]> _cache = new();
    private float _volume = 0.5f;
    private bool _enabled = true;

    public bool Enabled
    {
        get => _enabled;
        set { _enabled = value; }
    }

    public float Volume
    {
        get => _volume;
        set => _volume = Math.Clamp(value, 0f, 1f);
    }

    public SoundEngine()
    {
        foreach (PetSound kind in Enum.GetValues<PetSound>())
        {
            var arr = new SoundPlayer[3];
            for (int i = 0; i < arr.Length; i++) arr[i] = new SoundPlayer();
            _players[kind] = arr;
        }
    }

    public void Play(PetSound kind)
    {
        if (!_enabled || _volume <= 0.001f) return;
        try
        {
            int bucket = Math.Clamp((int)Math.Round(_volume * 20), 1, 20);
            if (!_cache.TryGetValue((kind, bucket), out byte[]? wav))
            {
                float[] samples = kind switch
                {
                    PetSound.Meow => SynthMeow(0.40, 1.0 + (Random.Shared.NextDouble() - 0.5) * 0.18),
                    PetSound.Purr => SynthPurr(1.25),
                    PetSound.Swat => SynthSwat(),
                    PetSound.Pop => SynthPop(),
                    PetSound.Roll => SynthRoll(),
                    PetSound.Dizzy => SynthDizzy(),
                    _ => SynthPop()
                };
                float gain = bucket / 20f * 0.85f;
                wav = ToWav(samples, gain);
                if (_cache.Count > 160) _cache.Clear();
                _cache[(kind, bucket)] = wav;
            }

            var pool = _players[kind];
            int idx = _rr[(int)kind]++ % pool.Length;
            var p = pool[idx];
            p.Stream = new MemoryStream(wav, writable: false);
            p.Load();
            p.Play();
        }
        catch { }
    }

    private static float[] SynthMeow(double seconds, double pitchMul)
    {
        int n = (int)(SampleRate * seconds);
        float[] outBuf = new float[n];
        double phase = 0;
        double vibPhase = 0;
        for (int i = 0; i < n; i++)
        {
            double t = (double)i / n; // 0..1
            double time = (double)i / SampleRate;

            // Pitch contour: "mee" rises then "ow" falls.
            double contour = t < 0.32
                ? 0.72 + 0.36 * Math.Sin(t / 0.32 * Math.PI * 0.5)
                : 1.08 - 0.52 * Math.Pow((t - 0.32) / 0.68, 1.35);

            vibPhase += 2 * Math.PI * 6.2 / SampleRate;
            double vibDepth = Math.Clamp((t - 0.2) * 3, 0, 1) * 0.022;
            double freq = contour * 760 * pitchMul * (1 + vibDepth * Math.Sin(vibPhase));

            phase += freq / SampleRate;

            // Vowel formants glide from "ee" (F1~320, F2~2300) to "ow" (F1~650, F2~1050).
            double f1 = t < 0.35 ? 380 + (t / 0.35) * 160 : 540 + ((t - 0.35) / 0.65) * 140;
            double f2 = t < 0.35 ? 2350 - (t / 0.35) * 450 : 1900 - ((t - 0.35) / 0.65) * 850;

            double s = 0;
            for (int h = 1; h <= 12; h++)
            {
                double hf = freq * h;
                double g1 = Formant(hf, f1, 240);
                double g2 = 0.75 * Formant(hf, f2, 420);
                double tilt = 1.0 / Math.Pow(h, 1.15);
                double amp = (g1 + g2 + 0.18) * tilt;
                s += amp * Math.Sin(2 * Math.PI * h * phase);
            }

            // Amplitude envelope with soft attack & release.
            double attack = Math.Clamp(time / 0.028, 0, 1);
            double release = Math.Clamp((seconds - time) / 0.075, 0, 1);
            double env = Math.Sin(Math.Clamp(t * 3.2, 0, Math.PI * 0.5)) * attack * release;
            outBuf[i] = (float)(Math.Tanh(s * 0.55) * env);
        }
        return outBuf;
    }

    private static double Formant(double freq, double center, double bw)
    {
        double d = (freq - center) / bw;
        return Math.Exp(-0.5 * d * d) * 2.4;
    }

    private static float[] SynthPurr(double seconds)
    {
        int n = (int)(SampleRate * seconds);
        float[] buf = new float[n];
        double phase = 0;
        double lp = 0, lp2 = 0;
        var rng = new Random(12345);
        for (int i = 0; i < n; i++)
        {
            double t = (double)i / SampleRate;
            // ~26 Hz flutter pulse train
            phase += 25.5 / SampleRate;
            if (phase >= 1.0) phase -= 1.0;
            double pulse = Math.Exp(-phase * 14) * 1.6 - 0.2;
            double noise = (rng.NextDouble() * 2 - 1) * 0.35;
            double raw = pulse * 0.65 + noise;

            // Two-pole low-pass to warm it up
            double a = 1.0 - Math.Exp(-2 * Math.PI * 520 / SampleRate);
            lp += a * (raw - lp);
            lp2 += a * (lp - lp2);

            double breath = 0.65 + 0.35 * Math.Sin(2 * Math.PI * 1.6 * t);
            double fade = Math.Clamp(t / 0.08, 0, 1) * Math.Clamp((seconds - t) / 0.12, 0, 1);
            buf[i] = (float)(Math.Tanh(lp2 * 2.2) * breath * fade);
        }
        return buf;
    }

    private static float[] SynthSwat()
    {
        double seconds = 0.11;
        int n = (int)(SampleRate * seconds);
        float[] buf = new float[n];
        var rng = new Random();
        double bp = 0, lp = 0;
        for (int i = 0; i < n; i++)
        {
            double t = (double)i / SampleRate;
            double noise = rng.NextDouble() * 2 - 1;
            lp += 0.35 * (noise - lp);
            bp = lp - (bp * 0.92);
            double whoosh = bp * Math.Sin(Math.Clamp(t / seconds, 0, 1) * Math.PI);
            double thump = Math.Sin(2 * Math.PI * (210 - 700 * t) * t) * Math.Exp(-t * 55);
            buf[i] = (float)(whoosh * 0.7 + thump * 0.55);
        }
        return buf;
    }

    private static float[] SynthPop()
    {
        double seconds = 0.13;
        int n = (int)(SampleRate * seconds);
        float[] buf = new float[n];
        double phase = 0;
        for (int i = 0; i < n; i++)
        {
            double t = (double)i / SampleRate;
            double f = 340 + 620 * Math.Pow(t / seconds, 0.7);
            phase += f / SampleRate;
            double env = Math.Sin(Math.Clamp(t / seconds, 0, 1) * Math.PI) * Math.Exp(-t * 14);
            buf[i] = (float)(Math.Sin(2 * Math.PI * phase) * env * 0.9);
        }
        return buf;
    }

    private static float[] SynthRoll()
    {
        double seconds = 0.42;
        int n = (int)(SampleRate * seconds);
        float[] buf = new float[n];
        var rng = new Random(77);
        double lp = 0;
        for (int i = 0; i < n; i++)
        {
            double t = (double)i / SampleRate;
            double u = t / seconds;
            double a = 0.08 + 0.25 * Math.Sin(u * Math.PI);
            lp += a * ((rng.NextDouble() * 2 - 1) - lp);
            double bounce = Math.Pow(Math.Abs(Math.Sin(u * Math.PI * 3)), 6) * 0.25;
            buf[i] = (float)((lp * 1.6 + bounce * Math.Sin(2 * Math.PI * 180 * t)) * Math.Sin(u * Math.PI));
        }
        return buf;
    }

    private static float[] SynthDizzy()
    {
        double seconds = 0.55;
        int n = (int)(SampleRate * seconds);
        float[] buf = new float[n];
        double phase = 0;
        for (int i = 0; i < n; i++)
        {
            double t = (double)i / SampleRate;
            double u = t / seconds;
            double f = 920 - 540 * u + 95 * Math.Sin(2 * Math.PI * 18 * t);
            phase += f / SampleRate;
            double env = Math.Clamp(t / 0.02, 0, 1) * Math.Clamp((seconds - t) / 0.08, 0, 1);
            buf[i] = (float)(Math.Sin(2 * Math.PI * phase) * env * 0.65);
        }
        return buf;
    }

    private static byte[] ToWav(float[] samples, float gain)
    {
        int dataSize = samples.Length * 2;
        byte[] wav = new byte[44 + dataSize];
        void WStr(int off, string s) { for (int i = 0; i < s.Length; i++) wav[off + i] = (byte)s[i]; }
        WStr(0, "RIFF");
        BitConverter.GetBytes(36 + dataSize).CopyTo(wav, 4);
        WStr(8, "WAVEfmt ");
        BitConverter.GetBytes(16).CopyTo(wav, 16);
        BitConverter.GetBytes((short)1).CopyTo(wav, 20);
        BitConverter.GetBytes((short)1).CopyTo(wav, 22);
        BitConverter.GetBytes(SampleRate).CopyTo(wav, 24);
        BitConverter.GetBytes(SampleRate * 2).CopyTo(wav, 28);
        BitConverter.GetBytes((short)2).CopyTo(wav, 32);
        BitConverter.GetBytes((short)16).CopyTo(wav, 34);
        WStr(36, "data");
        BitConverter.GetBytes(dataSize).CopyTo(wav, 40);

        for (int i = 0; i < samples.Length; i++)
        {
            int v = (int)(Math.Clamp(samples[i] * gain, -1f, 1f) * short.MaxValue);
            BitConverter.GetBytes((short)v).CopyTo(wav, 44 + i * 2);
        }
        return wav;
    }

    public void Dispose()
    {
        foreach (var pool in _players.Values)
            foreach (var p in pool)
                p.Dispose();
    }
}
