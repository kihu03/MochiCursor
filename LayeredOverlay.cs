using System.Drawing.Drawing2D;
using System.Drawing.Imaging;

namespace MochiCursor;

public sealed class LayeredOverlay : Form
{
    private const int MaxSurface = 1400;
    private const int SW_SHOWNOACTIVATE = 4;
    private const int SW_HIDE = 0;

    private IntPtr _memDc = IntPtr.Zero;
    private IntPtr _hBitmap = IntPtr.Zero;
    private IntPtr _oldObj = IntPtr.Zero;
    private IntPtr _bits = IntPtr.Zero;
    private Bitmap? _dibBitmap;

    private bool _visibleState = false;
    private bool _excludeFromCapture;

    public bool LastPresentOk { get; private set; }
    public int LastPresentError { get; private set; }

    public event Action<int>? HotkeyPressed;
    public event Action? SessionEnding;

    protected override bool ShowWithoutActivation => true;

        protected override CreateParams CreateParams
    {
        get
        {
            CreateParams cp = base.CreateParams;
            cp.ExStyle |= Native.WS_EX_LAYERED | Native.WS_EX_TRANSPARENT | Native.WS_EX_TOOLWINDOW | Native.WS_EX_NOACTIVATE | 0x00000008; // WS_EX_TOPMOST
            return cp;
        }
    }

    public LayeredOverlay()
    {
        FormBorderStyle = FormBorderStyle.None;
        ShowInTaskbar = false;
        TopMost = true;
        StartPosition = FormStartPosition.Manual;
        Location = new Point(-32000, -32000);
        Size = new Size(64, 64);
        BackColor = Color.Black;

        SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint | ControlStyles.Opaque, true);
    }

    protected override void OnHandleCreated(EventArgs e)
    {
        base.OnHandleCreated(e);
        AllocateSurface();
    }

    private void AllocateSurface()
    {
        if (_hBitmap != IntPtr.Zero) return;

        IntPtr screenDc = Native.GetDC(IntPtr.Zero);
        _memDc = Native.CreateCompatibleDC(screenDc);

        var bmi = new Native.BITMAPINFO
        {
            bmiHeader = new Native.BITMAPINFOHEADER
            {
                biSize = 40,
                biWidth = MaxSurface,
                biHeight = -MaxSurface, // top-down
                biPlanes = 1,
                biBitCount = 32,
                biCompression = 0 // BI_RGB
            }
        };

        _hBitmap = Native.CreateDIBSection(screenDc, ref bmi, 0, out _bits, IntPtr.Zero, 0);
        _oldObj = Native.SelectObject(_memDc, _hBitmap);
        _dibBitmap = new Bitmap(MaxSurface, MaxSurface, MaxSurface * 4, PixelFormat.Format32bppPArgb, _bits);

        Native.ReleaseDC(IntPtr.Zero, screenDc);
    }

    public void EnsureShown()
    {
        if (IsHandleCreated)
        {
            if (!_visibleState)
            {
                Native.ShowWindow(Handle, SW_SHOWNOACTIVATE);
                _visibleState = true;
            }
            // Keep topmost without activating/stealing focus (SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE)
            Native.SetWindowPos(Handle, new IntPtr(-1), 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0010);
        }
    }

    public void EnsureHidden()
    {
        if (_visibleState && IsHandleCreated)
        {
            Native.ShowWindow(Handle, SW_HIDE);
            _visibleState = false;
        }
    }

    public void SetExcludeFromCapture(bool exclude)
    {
        if (_excludeFromCapture == exclude || !IsHandleCreated) return;
        if (Native.SetWindowDisplayAffinity(Handle, exclude ? Native.WDA_EXCLUDEFROMCAPTURE : Native.WDA_NONE))
            _excludeFromCapture = exclude;
    }

    public void Present(RectangleF screenBounds, Action<Graphics> draw)
    {
        if (_dibBitmap == null || _memDc == IntPtr.Zero) return;

        int x = (int)MathF.Floor(screenBounds.Left);
        int y = (int)MathF.Floor(screenBounds.Top);
        int w = Math.Clamp((int)MathF.Ceiling(screenBounds.Width) + 2, 16, MaxSurface);
        int h = Math.Clamp((int)MathF.Ceiling(screenBounds.Height) + 2, 16, MaxSurface);

        using (var g = Graphics.FromImage(_dibBitmap))
        {
            g.CompositingMode = CompositingMode.SourceCopy;
            g.Clear(Color.Transparent);
            g.CompositingMode = CompositingMode.SourceOver;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.SetClip(new Rectangle(0, 0, w, h));
            g.TranslateTransform(-x, -y);
            draw(g);
        }

        var ptDst = new Native.POINT(x, y);
        var size = new Native.SIZE(w, h);
        var ptSrc = new Native.POINT(0, 0);
        var blend = new Native.BLENDFUNCTION
        {
            BlendOp = Native.AC_SRC_OVER,
            BlendFlags = 0,
            SourceConstantAlpha = 255,
            AlphaFormat = Native.AC_SRC_ALPHA
        };

        bool ok = Native.UpdateLayeredWindow(Handle, IntPtr.Zero, ref ptDst, ref size, _memDc, ref ptSrc, 0, ref blend, Native.ULW_ALPHA);
        LastPresentOk = ok;
        LastPresentError = ok ? 0 : System.Runtime.InteropServices.Marshal.GetLastWin32Error();
    }

    protected override void WndProc(ref Message m)
    {
        switch (m.Msg)
        {
            case Native.WM_ERASEBKGND:
                m.Result = (IntPtr)1;
                return;
            case Native.WM_PAINT:
                Native.ValidateRect(Handle, IntPtr.Zero);
                m.Result = IntPtr.Zero;
                return;
            case Native.WM_HOTKEY:
                HotkeyPressed?.Invoke(m.WParam.ToInt32());
                return;
            case Native.WM_QUERYENDSESSION:
                SessionEnding?.Invoke();
                break;
            case Native.WM_ENDSESSION:
                SessionEnding?.Invoke();
                break;
        }
        base.WndProc(ref m);
    }

    protected override void OnFormClosing(FormClosingEventArgs e)
    {
        EnsureHidden();
        base.OnFormClosing(e);
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing)
        {
            _dibBitmap?.Dispose();
            _dibBitmap = null;
        }

        if (_memDc != IntPtr.Zero)
        {
            Native.SelectObject(_memDc, _oldObj);
            if (_hBitmap != IntPtr.Zero) Native.DeleteObject(_hBitmap);
            Native.DeleteDC(_memDc);
            _memDc = IntPtr.Zero;
            _hBitmap = IntPtr.Zero;
        }

        base.Dispose(disposing);
    }
}
