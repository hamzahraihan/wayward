# Tiling window managers

wayward is a native AppBar, the same mechanism Zebar (GlazeWM's bar) uses. That
is what makes it work with i3-style tiling window managers on Windows:
GlazeWM, komorebi, FancyWM, Whim and friends all tile into the monitor's
*working area*, and an AppBar shrinks that working area.

Hyprland is Linux-only and therefore out of scope. The Windows equivalents are
GlazeWM, komorebi, FancyWM and Whim.

## The contract

wayward relies on four properties, all of them in `wayward-platform`:

1. **The bar reserves work area.** `SHAppBarMessage(ABM_NEW)` then
   `ABM_QUERYPOS`/`ABM_SETPOS`; `ABM_REMOVE` runs on exit, including via the
   `Drop` guard and the console handler. A tiling WM re-reads `rcWork`, so
   tiled windows stop below (or above) the bar with the configured outer gap.
2. **The bar is never managed.** It has `WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`.
   GlazeWM's `manage_window` rejects windows with any of `WS_CHILD`,
   `WS_EX_TOOLWINDOW` or `WS_EX_NOACTIVATE`; komorebi's `has_filtered_style`
   filters exactly the same three. Both therefore ignore the bar and the AI
   popup.
3. **The bar never takes focus.** `WM_MOUSEACTIVATE` returns `MA_NOACTIVATE`,
   so clicking the bar does not pull keyboard focus off the window the WM is
   managing, and the WM's focus border stays put.
4. **The popup borrows focus and gives it back.** Opening the AI popup
   remembers the foreground window, calls `SetForegroundWindow` on the popup
   (the click gives us the right to do so) and, on a deliberate close (`Esc`,
   click the AI icon again, `r`-style footer close), hands focus back to the
   window that had it. Closing because the user clicked another window does
   not steal focus back.

The AppBar geometry is also idempotent: `ABM_SETPOS` is skipped when the
computed rectangle is unchanged, and `WM_SETTINGCHANGE` is only acted on when
`wparam == SPI_SETWORKAREA`. Without that, registering the bar broadcasts
`SPI_SETWORKAREA`, the tiling WM re-tiles, we re-apply, and the two ping-pong.

### Why the windows are created hidden and shown by us

A WM inspects a window once, when it first becomes visible, so the styles have
to be in place *before* the first show. Neither framework lets us do that
through the normal path:

- winit's `skip_taskbar` only calls `ITaskbarList::DeleteTab`; it never sets
  `WS_EX_TOOLWINDOW`.
- `WindowState::apply_diff` writes an **absolute** `GWL_EXSTYLE` computed from
  winit's own flags whenever visibility, level or any other flag changes. Any
  style bits we add are wiped the next time winit shows or re-levels a window.

So both windows are created with `visible: false`, `attach()` stamps the styles
and reserves the strip, and then the platform layer reveals the window itself:
`ShowWindow(SW_SHOWNA)` for the bar (show without activating, so the launch
focus is never stolen) and `ShowWindow(SW_SHOW)` plus `SetForegroundWindow` for
the popup, which needs activation to receive keys. iced keeps rendering and
routing input for the window regardless of winit's own `VISIBLE` flag.

This matters for a WM that polls styles: if the bar is shown by winit first, it
may be tiled before the style lands, and once GlazeWM has a container for a
window it keeps it. Styling after the show is not sufficient.

## Optional rules

Both WMs already skip `WS_EX_TOOLWINDOW` windows, so no configuration is
required. If you want a guarantee that survives a future WM change, print a
rule and merge it into your config:

```powershell
wayward --wm-rules glazewm    # YAML for ~/.glzr/glazewm/config.yaml
wayward --wm-rules komorebi   # JSON for komorebi.json
```

GlazeWM matches the process name without the extension (`wayward`); komorebi
matches the executable (`wayward.exe`).

## Things to know

- **Zebar.** Do not run Zebar and wayward at the same time; two AppBars stack
  and the work area shrinks twice. Disable Zebar's autostart.
- **Fullscreen.** GlazeWM's fullscreen state maximizes inside the working
  area, so the bar stays visible. A true fullscreen app (games, video players)
  triggers `ABN_FULLSCREENAPP` and wayward hides until it exits.
- **Workspaces.** The bar belongs to no workspace, so switching workspaces
  keeps it on screen.
- **Native virtual desktops.** The bar lives on the desktop where it started;
  Win+Ctrl+Left/Right hides it. That is a known limitation, not WM-specific.
- **Multi-monitor.** The bar is primary-monitor only for now. Other monitors
  keep their full working area.

## Manual checklist

With GlazeWM or komorebi running, on a build from this tree:

1. Launch `wayward.exe`. The bar appears at the configured edge and tiled
   windows open inside the space that is left.
2. `alt+1` / `alt+2` between workspaces: the bar stays and does not move.
3. Click the AI icon. The popup opens under the bar, `r` refreshes, `l`/`u`
   toggle, `Esc` closes, and focus returns to the window you were in.
4. Click an empty part of the bar. The WM's focused-window border does not
   move and the previously focused window keeps keyboard input.
5. Move the mouse over the bar with `focus_follows_cursor: true`: focus does
   not jump to the bar.
6. `taskkill /F /IM wayward.exe`: the work area grows back and the WM re-tiles
   the remaining windows.

`./scripts/smoke.ps1` automates the WM-independent parts: reserved work area,
extended styles, foreground unchanged after a bar click, and a clean
`ABM_REMOVE`.
