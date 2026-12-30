# MochiCursor

A small 3D cat that lives on your desktop and chases the mouse pointer, which becomes a red laser dot. Written in Rust with wgpu. Windows 10/11 for now.

## Use

Run `dist/MochiCursor.exe`. Mochi runs right behind the dot without ever covering it, pounces at your clicks or taps them with a paw when they are close, and lies down and sleeps when you stop. It also has tricks:

- Press next to Mochi, hold for a moment, then drag: the dot lifts it by the scruff. Let go and it drops.
- Stroke its head slowly, or press the middle button: it purrs.
- Right-click: it meows. Volume keys: it dances. Wheel: it somersaults, one after another while you scroll, and keeps up with the dot.
- Shake the mouse: it gets dizzy. Click while it sleeps: it jumps up.

With "Đi lại tự do" in the tray menu Mochi goes its own way: it walks about, rests and sometimes visits the pointer. Drag it to put it somewhere else, click to poke it, shake it while it hangs to make it dizzy. The other tricks work with the pointer on Mochi.

The overlay never takes focus. It takes clicks only while Mochi goes its own way, and only on Mochi itself.

Right-click the tray icon for roaming, coat, size, white outline, laser dot, sound, start with Windows, pause and quit.

- `Alt+Shift+P`: pause. Hides Mochi and brings back the normal cursor.
- `Alt+Shift+Q`: quit.

If another program owns a hotkey, a fallback is used; the menu shows the one in effect. Settings are in `%LOCALAPPDATA%/MochiCursor/settings-3d.json`.

### The normal cursor did not come back

This only happens if the program is killed. Start it again, or run `MochiCursor.exe --restore-cursor`. Signing out also resets it.

## Build

`powershell -ExecutionPolicy Bypass -File scripts/check.ps1` runs the format check, lints, tests and release build, then copies the program to `dist`. The tests need a GPU or a software adapter. Without MSVC, use the `x86_64-pc-windows-gnu` toolchain and an msys2 `dlltool`.

## Code

- `mochi-core`: behaviour, tricks, rig, sounds and settings. No OS or GPU calls.
- `mochi-render`: draws a pose into a premultiplied BGRA image.
- `mochi-app`: the program. Everything Windows-specific is in `src/platform/windows`. Another desktop adds a sibling module with `run` and `restore_cursor`.

Useful switches: `--demo` uses a scripted pointer and leaves the real cursor and settings alone, `--roam` lets the demo's Mochi go its own way, `--seconds N` quits by itself, and `--render out.png headings|poses|tricks|coats|laser|overview` writes a test sheet. `scripts/probe.py` watches a run from outside.

Decisions are in `docs/adr`. The earlier 2D C# version is on branch `main`.
