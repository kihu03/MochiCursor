namespace MochiCursor;

public sealed class InputFrame
{
    public float X, Y;
    public bool LeftDown, RightDown, MiddleDown;
    public bool LeftPressed, LeftReleased, RightPressed, MiddlePressed;
    public int WheelDelta;
    public bool VolumeKeyPressed;
}

public sealed class InputMonitor : IDisposable
{
    private Native.LowLevelMouseProc? _hookProc;
    private IntPtr _hook = IntPtr.Zero;
    private int _pendingWheel;
    private readonly object _sync = new();

    private bool _prevL, _prevR, _prevM;
    private bool _prevVol;

    public void Start()
    {
        if (_hook != IntPtr.Zero) return;
        _hookProc = HookCallback;
        IntPtr mod = Native.GetModuleHandle(null);
        _hook = Native.SetWindowsHookEx(Native.WH_MOUSE_LL, _hookProc, mod, 0);
    }

    public InputFrame Poll()
    {
        Native.GetCursorPos(out Native.POINT p);
        bool l = (Native.GetAsyncKeyState(Native.VK_LBUTTON) & 0x8000) != 0;
        bool r = (Native.GetAsyncKeyState(Native.VK_RBUTTON) & 0x8000) != 0;
        bool m = (Native.GetAsyncKeyState(Native.VK_MBUTTON) & 0x8000) != 0;
        bool vol = ((Native.GetAsyncKeyState(Native.VK_VOLUME_UP) & 0x8000) != 0)
                || ((Native.GetAsyncKeyState(Native.VK_VOLUME_DOWN) & 0x8000) != 0)
                || ((Native.GetAsyncKeyState(Native.VK_VOLUME_MUTE) & 0x8000) != 0);

        int wheel;
        lock (_sync)
        {
            wheel = _pendingWheel;
            _pendingWheel = 0;
        }

        var frame = new InputFrame
        {
            X = p.X,
            Y = p.Y,
            LeftDown = l,
            RightDown = r,
            MiddleDown = m,
            LeftPressed = l && !_prevL,
            LeftReleased = !l && _prevL,
            RightPressed = r && !_prevR,
            MiddlePressed = m && !_prevM,
            WheelDelta = wheel,
            VolumeKeyPressed = vol && !_prevVol
        };

        _prevL = l; _prevR = r; _prevM = m; _prevVol = vol;
        return frame;
    }

    private IntPtr HookCallback(int nCode, IntPtr wParam, IntPtr lParam)
    {
        if (nCode >= 0)
        {
            int msg = wParam.ToInt32();
            if (msg == Native.WM_MOUSEWHEEL || msg == Native.WM_MOUSEHWHEEL)
            {
                var data = System.Runtime.InteropServices.Marshal.PtrToStructure<Native.MSLLHOOKSTRUCT>(lParam);
                short delta = (short)((data.mouseData >> 16) & 0xFFFF);
                lock (_sync) _pendingWheel += delta;
            }
        }
        return Native.CallNextHookEx(_hook, nCode, wParam, lParam);
    }

    public void Dispose()
    {
        if (_hook != IntPtr.Zero)
        {
            Native.UnhookWindowsHookEx(_hook);
            _hook = IntPtr.Zero;
        }
        _hookProc = null;
    }
}
