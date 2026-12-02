# wayward

A native status bar for Windows 10/11, written in Rust with `iced`
(tiny-skia renderer, no webview). It reserves screen space with the
AppBar API — the same mechanism Zebar and the Windows taskbar use —
so it coexists with tiling window managers such as GlazeWM and
komorebi.

## What you get

- A frameless bar at the top or bottom of the primary monitor.
- Modules: clock, CPU, RAM, battery, volume, network, active window, and an
  AI usage icon that opens a keyboard-navigable popup.
- Theme and layout driven by a single TOML file that is hot-reloaded
  (see `config/wayward.toml` for the full option list).
- No taskbar button, no Alt+Tab entry, no focus stealing, near-zero idle
  CPU.

## Run

The binary is called `wayward.exe` (it used to be `wayward-app.exe`;
older instructions may refer to the old name).

### From this tree

```powershell
# The toolchain on this machine is in a custom location:
$bin = "G:\Temp\rust\rustup\toolchains\stable-x86_64-pc-windows-msvc\bin"
$env:PATH = "$bin;$env:PATH"; $env:RUSTC = "$bin\rustc.exe"
& "$bin\cargo.exe" build -p wayward-app
& "G:\Temp\rust\target\debug\wayward.exe"
```

On first run it creates `~\.config\.wayward\wayward.toml` from the
bundled template and never overwrites an existing file.

### With a custom config location

```powershell
$env:WAYWARD_CONFIG_DIR = "G:\Temp\tmp\mywayward"
& "G:\Temp\rust\target\debug\wayward.exe"
```

### CLI flags

All of these exit immediately after doing their job; the bar only
starts when you pass no arguments.

| Flag | Effect |
|---|---|
| `--config-path` | Print the config folder and exit. |
| `--open-config` | Open the config folder in Explorer and exit. |
| `--wm-rules glazewm` | Print a GlazeWM ignore rule and exit. |
| `--wm-rules komorebi` | Print a komorebi ignore rule and exit. |
| `--set-credential <provider>` | Read a secret from stdin into the Windows Credential Manager. |
| `--delete-credential <provider>` | Remove a previously stored credential. |

### Stopping the bar

- In the launching console, `Ctrl+C` claims the process and runs
  `ABM_REMOVE` so the work area is released.
- Killing the process (`taskkill /F /IM wayward.exe`) also releases the
  work area through the `Drop` guard.
- There is no tray icon and no in-app menu yet; that is part of the
  later milestones.

## Tiling window managers

wayward is an AppBar and is created *hidden* until its tool-window
style is in place, so GlazeWM, komorebi, FancyWM and Whim skip it
without any configuration. Details, a manual checklist, and optional
belt-and-braces ignore rules are in [`docs/interop.md`](docs/interop.md).

## Layout of the repository

```
wayward/
├─ Cargo.toml            workspace
├─ config/wayward.toml   bundled default config (copied on first run)
├─ crates/
│  ├─ wayward-core/      module trait, config, theme (no Win32, no iced)
│  ├─ wayward-modules/   clock, cpu, ram, battery, volume, network, window title
│  ├─ wayward-ai/       AI usage providers (mock, local logs, official APIs)
│  ├─ wayward-platform/  all Win32: AppBar, DPI, subclassing, focus
│  └─ wayward-app/       iced app, views, popups, main()
├─ docs/                interop, ADRs, agent docs
└─ scripts/             smoke test, guardrails
```

## Scripts

```powershell
./scripts/smoke.ps1       # launch on a throwaway config, assert geometry + clean exit
./scripts/guardrails.ps1  # mechanical bans (no hardcoded view colors, ...)
```

## Status

Milestones 1–7 are in; the settings GUI (milestone 8) and
multi-monitor support (milestone 9) are not started.
