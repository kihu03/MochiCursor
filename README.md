# MochiCursor

A small 3D cat or Corgi that lives on your desktop and chases the mouse pointer, which becomes a red laser dot. Written in Rust with wgpu. Windows 10/11 for now.

## Use

Run `dist/MochiCursor.exe`. Right-click the tray icon and open **Thú cưng** to switch between **Mèo Mochi** (the default) and **Chó Corgi**. The red-and-white Corgi has a fixed coat. Mochi's coat menu and your previous colour come back when you switch back.

Both pets chase the dot, pounce at clicks, tap nearby targets with a paw, then lie down and sleep when you stop.

- Press next to your pet, hold for a moment, then drag to lift it by the scruff. Let go and it drops.
- Stroke its head slowly or press the middle button to hear Mochi purr or the Corgi pant.
- Right-click for a meow or a bark. Press a volume key to dance. Scroll to somersault while chasing the dot.
- Shake the mouse to make your pet dizzy. Click while it sleeps to startle it awake.

With "Đi lại tự do" in the tray menu your pet goes its own way: it walks about, rests and sometimes visits the pointer. Drag it to put it somewhere else, click to poke it, shake it while it hangs to make it dizzy. The other tricks work with the pointer on the pet.

The overlay never takes focus. It takes clicks only while the pet goes its own way, and only on the pet itself.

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

Use `--demo` or `--demo --corgi` for a scripted pointer that leaves the real cursor and settings alone. Add `--roam` to let the pet go its own way and `--seconds N` to quit automatically. `scripts/probe.py` watches a run from outside.

`--render out.png headings|poses|tricks|coats|laser|overview` writes a test sheet. Prefix `headings`, `poses`, `tricks` or `overview` with `corgi-` for the dog. Use `real-size` to compare both pets at 18, 26 and 36 pixels per unit, the three smallest sizes, on light and dark backgrounds.

Decisions are in `docs/adr`. The earlier 2D C# version is only in the history, at commit `3becba2`.
