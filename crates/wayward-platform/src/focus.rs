//! Foreground-window helpers for the popup focus handoff.
//!
//! The bar is created with `WS_EX_NOACTIVATE`, so clicking it never takes focus
//! away from the window a tiling manager is managing. The AI popup still needs
//! keyboard input (`r`, `l`/`u`, `Esc`), so the app moves focus to the popup
//! explicitly when it opens and gives it back when the popup closes on purpose.

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId, IsWindow, SetForegroundWindow,
};

fn as_hwnd(hwnd: isize) -> HWND {
    HWND(hwnd as *mut core::ffi::c_void)
}

fn is_alive(hwnd: HWND) -> bool {
    // SAFETY: IsWindow takes a plain window handle and returns BOOL; no pointers.
    unsafe { IsWindow(Some(hwnd)) }.as_bool()
}

fn is_foreground(hwnd: HWND) -> bool {
    // SAFETY: GetForegroundWindow takes no arguments and returns an HWND by value.
    let current = unsafe { GetForegroundWindow() };
    current == hwnd
}

/// HWND of the current foreground window, if there is one.
pub fn foreground_window() -> Option<isize> {
    // SAFETY: GetForegroundWindow takes no arguments and returns an HWND by value.
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.0.is_null() {
        None
    } else {
        Some(hwnd.0 as isize)
    }
}

/// Make `hwnd` the foreground window so it receives keyboard input.
///
/// Tries `SetForegroundWindow` first. When the foreground lock rejects that
/// (our process is not the foreground process and did not receive the last
/// input event), attaches to the current foreground thread's input queue and
/// retries. Returns whether the window ended up in the foreground.
pub fn focus_window(hwnd: isize) -> bool {
    if hwnd == 0 {
        return false;
    }
    let target = as_hwnd(hwnd);
    if !is_alive(target) {
        return false;
    }

    // SAFETY: SetForegroundWindow takes our own window handle and returns BOOL.
    if unsafe { SetForegroundWindow(target) }.as_bool() {
        return true;
    }

    // SAFETY: GetForegroundWindow takes no arguments and returns an HWND by value.
    let foreground = unsafe { GetForegroundWindow() };
    if foreground.0.is_null() {
        return false;
    }

    let mut foreground_pid = 0u32;
    // SAFETY: GetWindowThreadProcessId writes the owning process id into
    // `foreground_pid` and returns the owning thread id by value.
    let foreground_thread =
        unsafe { GetWindowThreadProcessId(foreground, Some(&mut foreground_pid)) };
    // SAFETY: GetCurrentThreadId takes no arguments and returns a thread id by value.
    let current_thread = unsafe { GetCurrentThreadId() };
    if foreground_thread == 0 || foreground_thread == current_thread {
        return false;
    }

    // SAFETY: AttachThreadInput takes plain thread ids and a bool.
    let attached = unsafe { AttachThreadInput(foreground_thread, current_thread, true) }.as_bool();

    // SAFETY: SetForegroundWindow/BringWindowToTop/SetFocus take plain handles and
    // return BOOL/HWND by value; all handles are our own or were just queried.
    let focused = unsafe {
        let _ = SetForegroundWindow(target);
        let _ = BringWindowToTop(target);
        let _ = SetFocus(Some(target));
        is_foreground(target)
    };

    if attached {
        // SAFETY: same as the attach call above, with attach = false to detach.
        unsafe {
            let _ = AttachThreadInput(foreground_thread, current_thread, false);
        }
    }

    focused
}

/// Return focus to `hwnd` if it still exists. Used when the popup closes on
/// purpose (toggle, `Esc`, close request) but not when it lost focus because the
/// user clicked another window.
pub fn restore_focus(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    let target = as_hwnd(hwnd);
    if !is_alive(target) {
        return;
    }
    let _ = focus_window(hwnd);
}
