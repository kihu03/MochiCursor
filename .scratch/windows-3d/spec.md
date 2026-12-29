# Mochi 3D for Windows: first version

Build the real desktop app in D:/Hobby/MochiCursor on branch `windows-3d` (already checked out). Kihu approved your prototype `mochi-3d-proto-2.html` as the look, approved Rust + wgpu, and approved the scope below. Read `docs/adr/0001-rust-wgpu.md` and `docs/adr/0002-laser-pointer.md` first. The prototype is on branch `prototype/mochi-3d` in `prototype/`; the old C# app on `main` is a reference for Win32 details, not for behaviour or looks.

## What the user gets
1. A 3D Mochi cat on the desktop, matching the approved prototype: same shapes, materials, five coats, poses and motion, continuous 360 degree heading. Port it faithfully; do not redesign it. The page-only camera tricks for stage edges may go, but the pounce must stay readable from every heading.
2. The pointer becomes a red laser dot that the cat chases. The user's words: "like a laser dot (must be clear)". A bright, near-white core, saturated red body and a soft glow, with enough contrast to spot at once on white, black, red and busy backgrounds. The hotspot is the exact centre. Size follows DPI. See ADR 0002 for which cursors change and how they are restored.
3. (Superseded by ADR 0004: the cat now keeps its paws right beside the dot.) The cat follows the laser and stops close by without covering the dot or what is being clicked. Head and eyes track the dot. Left click makes it pounce at the click point; idle makes it loaf, then curl up and sleep; movement wakes it. Heading must never oscillate after the pointer stops.
4. The overlay is transparent, topmost, click-through, never takes focus and is absent from the taskbar and Alt+Tab. It works across several monitors, including negative coordinates and mixed DPI, and stays out of the way of exclusive full-screen apps.
5. Tray icon and menu in Vietnamese with full diacritics: coat, size (at least 3 steps), white outline, laser dot on/off, pause/resume, start with Windows (off by default), quit. Global hotkeys Alt+Shift+P (pause) and Alt+Shift+Q (quit), with the old app's fallback when taken; the menu shows the hotkeys actually registered.
6. Settings persist in %LOCALAPPDATA%/MochiCursor/settings-3d.json. A missing or corrupt file falls back to defaults. Do not touch the old settings.json. A second launch does not start a second cat.

Out of scope now: drag-cling, scroll-roll, dizzy, volume dance, petting, sounds, a settings window, Linux code. Do not add them.

## Structure
- A Cargo workspace. `mochi-core`: pure Rust, no OS or GPU calls; behaviour state machine, rig and pose maths, settings model. `mochi-render`: wgpu, turns a pose into an image or surface. `mochi-app`: the binary, with everything Windows-specific behind one platform module, so an agent can later add a Niri layer (layer-shell, no global cursor position guaranteed) without editing core or render.
- `mochi-core` and `mochi-render` must hold no Windows assumptions. Core takes pointer events and time as input.
- You choose how frames reach the screen (DirectComposition, or offscreen render plus UpdateLayeredWindow). Decide by measurement and record it as ADR 0003.
- Remove the C# sources on this branch once the new app works; they stay on `main`.
- Keep dependencies few and mainstream. README in English, short, covering build, run, hotkeys and cursor recovery. Prose in ADRs in Vietnamese.

## Toolchain (verified today)
Rust 1.101 GNU via scoop, no MSVC. In a shell opened before the install, set:
`CARGO_HOME=C:/Users/DPC00218/scoop/persist/rustup-gnu/.cargo`, `RUSTUP_HOME=C:/Users/DPC00218/scoop/persist/rustup-gnu/.rustup`, and put `C:/Users/DPC00218/scoop/persist/rustup-gnu/.cargo/bin` and `C:/Users/DPC00218/scoop/apps/msys2/current/ucrt64/bin` on PATH. Without the second, builds fail with "dlltool.exe: program not found"; the copy bundled with rustup does not work. wgpu 31 built this way and saw the RTX 3050 through Vulkan and DX12. The final exe must run without msys2 or Rust on PATH; check that. Do not install system tools or change user environment variables; if you need one, ask.

## Safety: this is the user's work machine and they are using it now
- Do not inject mouse or keyboard input. Provide a `--demo` mode that drives a scripted pointer inside the app and leaves the system cursor alone.
- Test the real cursor replacement only in short runs (under 10 seconds) that restore it, and confirm the restore afterwards. Provide `--restore-cursor`. Never leave the app, a hook or a changed cursor behind when you finish.
- Do not capture the desktop: it may show work content. Provide `--render <file.png>` that writes the cat and laser over plain test backgrounds, and judge from that or from the overlay's own pixels.
- Do not enable start with Windows on the real machine. Test the registry code against a separate test key, then delete the key.
- Commit locally as the repo identity (Kihu, already set). Do not change the global git config, add a remote or push. Work only in this repo and your temp files.

## Quality gate
Add `scripts/check.ps1` that runs format check, clippy with warnings as errors, tests and a release build, and finds the toolchain itself. Write core behaviour tests first (red, then green), at the public boundary of `mochi-core`:
- pointer moves 20/40/60/100/300 px then stops, 8 directions, 30/60/144 Hz: no heading reversal and the cat comes to rest;
- the resting cat does not cover the pointer;
- a click makes the lead paw land on the click point at every heading;
- idle leads to loaf, then sleep; movement wakes it;
- negative coordinates and a pointer jump between monitors;
- settings: round trip, missing and corrupt file.

## Performance
It runs all day. Targets on this machine: smooth at the display refresh rate while moving; when asleep or paused, a lower frame rate or no redraw. Report CPU and GPU use and memory while walking and while asleep, measured on the release build. The aim is under 2% total CPU while walking and close to zero asleep; if you miss it, say what costs the most.

## Report in worker_done
- What works, with evidence per numbered item above, and what you could not verify.
- Path of the release exe and its size; commits made.
- PNGs from `--render` in `.scratch/windows-3d/evidence/`: 8 headings, all poses including the pounce phases, five coats, and the laser dot at 100% and 200% scale on white, black, red and busy backgrounds. Compare the cat side by side with the prototype and state any difference.
- check.ps1 result, performance numbers, frame presentation choice.
- Confirmation that no process, hook, changed cursor or registry value is left behind.
