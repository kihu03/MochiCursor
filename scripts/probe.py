"""Watch a running MochiCursor from outside: window flags, movement, CPU, cursor.

python -X utf8 scripts/probe.py [--shots DIR] -- MochiCursor.exe --demo --seconds 26
Reads only Mochi's own windows; it never captures the desktop or sends input.
"""
import ctypes as C, ctypes.wintypes as W, os, struct, subprocess, sys, time, zlib

u, g, k = C.windll.user32, C.windll.gdi32, C.windll.kernel32
u.SetProcessDpiAwarenessContext(C.c_void_p(-4))
for f, r, a in [
    (u.GetWindowLongPtrW, C.c_ssize_t, [W.HWND, C.c_int]),
    (u.GetForegroundWindow, W.HWND, []),
    (u.GetDC, W.HDC, [W.HWND]),
    (u.ReleaseDC, C.c_int, [W.HWND, W.HDC]),
    (g.CreateCompatibleDC, W.HDC, [W.HDC]),
    (g.CreateDIBSection, W.HBITMAP, [W.HDC, C.c_void_p, W.UINT, C.POINTER(C.c_void_p), W.HANDLE, W.DWORD]),
    (g.SelectObject, W.HGDIOBJ, [W.HDC, W.HGDIOBJ]),
    (g.DeleteObject, W.BOOL, [W.HGDIOBJ]),
    (g.DeleteDC, W.BOOL, [W.HDC]),
    (u.PrintWindow, W.BOOL, [W.HWND, W.HDC, W.UINT]),
    (u.LoadCursorW, W.HANDLE, [W.HANDLE, C.c_void_p]),
    (u.DrawIconEx, W.BOOL, [W.HDC, C.c_int, C.c_int, W.HANDLE, C.c_int, C.c_int, W.UINT, W.HBRUSH, W.UINT]),
    (k.OpenProcess, W.HANDLE, [W.DWORD, W.BOOL, W.DWORD]),
    (k.GetProcessTimes, W.BOOL, [W.HANDLE] + [C.c_void_p] * 4),
]:
    f.restype, f.argtypes = r, a


def windows(pid):
    found = []

    def each(h, _):
        p = W.DWORD()
        u.GetWindowThreadProcessId(W.HWND(h), C.byref(p))
        if p.value == pid and u.IsWindowVisible(W.HWND(h)):
            r = W.RECT()
            u.GetWindowRect(W.HWND(h), C.byref(r))
            found.append((h, (r.left, r.top, r.right - r.left, r.bottom - r.top)))
        return True

    u.EnumWindows(C.WINFUNCTYPE(W.BOOL, W.HWND, W.LPARAM)(each), 0)
    return found


def pixels(w, h, paint, gray=0):
    head = struct.pack("<IiiHHIIiiII", 40, w, -h, 1, 32, 0, 0, 0, 0, 0, 0)
    bits, dc = C.c_void_p(), g.CreateCompatibleDC(None)
    bmp = g.CreateDIBSection(dc, head, 0, C.byref(bits), None, 0)
    old = g.SelectObject(dc, bmp)
    C.memset(bits, gray, w * h * 4)
    paint(dc)
    g.GdiFlush()
    data = C.string_at(bits, w * h * 4)
    g.SelectObject(dc, old)
    g.DeleteObject(bmp)
    g.DeleteDC(dc)
    return data


def png(path, w, h, bgra):
    rows = b"".join(
        b"\0" + bytes(c for x in range(w) for c in bgra[(y * w + x) * 4 : (y * w + x) * 4 + 3][::-1])
        for y in range(h)
    )
    chunk = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)))
        f.write(chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))


def cursors():
    """Pixels of the shared arrow, hand, app-starting and text cursors."""
    return [
        pixels(64, 64, lambda dc: u.DrawIconEx(dc, 0, 0, u.LoadCursorW(None, i), 0, 0, 0, None, 3), 90)
        for i in (32512, 32649, 32650, 32513)
    ]


def cpu(handle):
    t = [C.c_ulonglong() for _ in range(4)]
    k.GetProcessTimes(handle, *[C.byref(x) for x in t])
    return (t[2].value + t[3].value) / 1e7


def main():
    args = sys.argv[1:]
    cut = args.index("--")
    shots = args[args.index("--shots") + 1] if "--shots" in args[:cut] else None
    before = cursors()
    front = u.GetForegroundWindow()
    p = subprocess.Popen(args[cut + 1 :], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8")
    handle = k.OpenProcess(0x1000, False, p.pid)
    start, last_cpu, last_t, seen, stolen, step = time.time(), 0.0, time.time(), {}, 0, 0
    while p.poll() is None:
        time.sleep(0.05)
        now = time.time()
        f, owner = u.GetForegroundWindow(), W.DWORD()
        u.GetWindowThreadProcessId(f, C.byref(owner))
        stolen += owner.value == p.pid
        if now - last_t >= 2:
            step += 1
            c, ws = cpu(handle), windows(p.pid)
            for h, _ in ws:
                seen[h] = u.GetWindowLongPtrW(h, -20)
            changed = "".join("X" if a != b else "." for a, b in zip(before, cursors()))
            print(f"{now - start:5.1f}s  CPU {(c - last_cpu) / (now - last_t) / os.cpu_count() * 100:5.2f}% of machine  cursors {changed}  {[r for _, r in ws]}")
            last_cpu, last_t = c, now
            if shots and ws:
                for n, (h, (_, _, w, t)) in enumerate(ws):
                    data = pixels(w, t, lambda dc: u.PrintWindow(h, dc, 2))
                    png(os.path.join(shots, f"overlay-{step:02}-{n}.png"), w, t, data)
            if step == 2:
                q = subprocess.run(["powershell", "-NoProfile", "-Command", f"$p=Get-Process -Id {p.pid}; '{{0:N0}} MB private, {{1:N0}} MB working set, {{2}} handles' -f ($p.PrivateMemorySize64/1MB),($p.WorkingSet64/1MB),$p.HandleCount"], capture_output=True, text=True)
                print("       ", q.stdout.strip())
    print("exit", p.returncode, "|", p.stdout.read().strip())
    need = 0x80000 | 0x20 | 0x8000000 | 0x80 | 0x8
    print("flags layered+transparent+noactivate+toolwindow+topmost:", [f"{s:#x} {'ok' if s & need == need else 'MISSING'}" for s in seen.values()])
    print("took focus:", stolen, "| cursors restored:", cursors() == before)


main()
