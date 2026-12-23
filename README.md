# Drop

Live wallpapers, desktop widgets, a dynamic island and a restyled taskbar for Windows 10 and 11.

**[Download Drop-Setup.exe](https://github.com/Rohan-270607/Drop/releases/latest/download/Drop-Setup.exe)**

It installs for your account only and never asks for administrator rights. The installer isn't
code-signed yet, so Windows may say "Windows protected your PC". Choose **More info**, then
**Run anyway**.

## What's inside

| Folder | What it is |
| --- | --- |
| `core-rs` | The engine: wallpapers, widgets and the island. Rust and Direct2D, always running. |
| `tb-tap` | The helper that styles the Windows taskbar. C++20. |
| `studio` | The settings app. Tauri, React and Tailwind. Uses no memory once closed. |
| `shared-rs`, `shared` | Settings and message formats used by both. |
| `backend`, `supabase` | Optional cloud library: database, functions and publishing tools. |
| `core` | The first C++ engine, kept for reference. |
| `scripts` | Release build, installer and tests. |

Read [AGENTS.md](AGENTS.md) before changing the engine. It lists the rules the code follows.

## Try Studio in a browser

You need Node.js 22 or newer.

```powershell
cd studio
npm install
npm run dev
```

Open http://localhost:1420. Changes are simulated, because the browser can't reach the engine.

## Build the installer

You need Rust, Node.js, NSIS, and Visual Studio 2022 with the C++ desktop tools and CMake.

```powershell
./scripts/build_release.ps1
```

The result is `dist\Drop-Setup.exe`. GitHub Actions runs the same script on every push, and
publishes the installer as a release when you push a tag such as `v1.0.1`.
