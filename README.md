# Mochi Cursor

A small desktop cat that follows your mouse pointer around your Windows desktop — inspired by the idea of [catcursor.space](https://www.catcursor.space/), built from scratch with **100% original procedural artwork, animations and code** (no assets, sprites or code copied).

Built with C# on .NET 10 (WinForms + GDI+ per-pixel alpha layered window). **Zero NuGet packages required.**

## What it does

- **Follows your pointer** across your whole desktop (all monitors, above other windows, and **click-through** — it never intercepts your clicks).
- **Swats** when you click (alternating paws, swipe trails & sparks). Rapid clicks chain into combos.
- **Holds on** when you press & hold or drag: the cat clings to your cursor with both front paws and swings like a pendulum with movement. Release and it drops down with a landing squash.
- **Rolls into a ball** when you scroll the mouse wheel.
- **Gets dizzy** when you shake the mouse fast: wobbles, tips onto its side with spiral eyes and orbiting stars, then gets back up.
- **Naps** when you leave it alone: curls up, wraps its tail around itself, breathes and floats little `Z`s. Move the mouse to wake it with a big stretch & yawn; click it while it sleeps to startle it into a leap!
- **Meows** on right-click (with synthesized "mee-ow" audio, mouth animation, head tilt and a heart).
- **Purrs** when you gently pet its head while it's sitting (or middle-click): `^ ^` eyes, blush, hearts and purring sound.
- **Reacts to volume keys** with a happy dance and music notes.
- **Pointer marker**: a paw print or dot marks the exact spot you click (so precision clicking is effortless), or choose "Cat only" / "Keep Windows cursor".

## Hotkeys (work anywhere)

Default hotkeys avoid `Ctrl+Shift` (terminal Copy/Paste) and `Alt+F4`, and if one is already taken by another app, Mochi Cursor automatically falls back to `Ctrl+Alt+Shift+…` or `Ctrl+Alt+…` per action. Menus and the settings window always show the **actually registered** hotkeys.

| Default hotkey | Action |
| --- | --- |
| `Alt+Shift+P` | Pause / resume (instantly restores your normal Windows cursor when paused) |
| `Alt+Shift+O` | Open settings & interactive preview playground |
| `Alt+Shift+M` | Make the cat meow on your desktop |
| `Alt+Shift+S` | Toggle sounds on/off |
| `Alt+Shift+Q` | Quit cleanly (restores normal cursor) |

You can also left-click the tray icon for settings or right-click it for quick actions (colors, size, pointer mode, sounds, quit).

## Customization

- 8 coat presets (Midnight, Ginger, Mochi, Tuxedo, Ash Tabby, Calico, Mocha, Sakura) plus any **custom fur color**, eye-ring color and marker color.
- Size, follow speed, nap delay, outline style (light sticker / dark sticker / none), soft shading on/off.
- Synthesized sounds (meow, purr, swat, pop, roll, dizzy) — generated in code, no audio files. Volume & mute controls.
- Optional **Start with Windows** and **Hide cat from screenshots** (`SetWindowDisplayAffinity`).
- Settings persist in `%LOCALAPPDATA%\MochiCursor\settings.json`.

## Build & run

```powershell
cd D:\Hobby\MochiCursor
dotnet build -c Release
.\bin\Release\net10.0-windows\MochiCursor.exe
```

Or publish a self-contained single-file `.exe` you can put anywhere:

```powershell
dotnet publish -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -o publish
.\publish\MochiCursor.exe
```

### Safety notes on cursor hiding

- The normal Windows cursor is hidden using `SetSystemCursor` with a transparent cursor and restored via `SystemParametersInfo(SPI_SETCURSORS)` (reloads your configured cursor scheme) when pausing, quitting, switching to "Keep Windows cursor", on session end/logoff, and in global unhandled-exception handlers.
- If anything ever feels stuck, press `Alt+Shift+Q` (quits) or `Alt+Shift+P` (pauses) — both restore the cursor immediately — or click Quit in the tray icon menu. Restarting Windows Explorer or signing out/in also resets system cursors.
