//! Puts the guest's browser window out of sight, so the meeting is only seen inside SpareSeat.

/// Moves every window of this process off the desktop and out of the taskbar. The page goes on as if it were seen.
#[cfg(windows)]
pub fn put(pid: u32) {
    each(pid, |w| unsafe {
        let style = GetWindowLongPtrW(w, GWL_EXSTYLE);
        let wanted = (style | WS_EX_TOOLWINDOW.0 as isize) & !(WS_EX_APPWINDOW.0 as isize);
        let mut r = RECT::default();
        let _ = GetWindowRect(w, &mut r);
        if r.left > FAR + 1000 {
            let _ = SetWindowPos(w, None, FAR, FAR, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
        if style != wanted {
            // The taskbar only notices the new kind of window when it appears again.
            let _ = ShowWindow(w, SW_HIDE);
            SetWindowLongPtrW(w, GWL_EXSTYLE, wanted);
            let _ = ShowWindow(w, SW_SHOWNOACTIVATE);
        }
    });
}
#[cfg(windows)]
pub fn bring(pid: u32) {
    each(pid, |w| unsafe {
        let style = GetWindowLongPtrW(w, GWL_EXSTYLE);
        let _ = ShowWindow(w, SW_HIDE);
        SetWindowLongPtrW(w, GWL_EXSTYLE, (style | WS_EX_APPWINDOW.0 as isize) & !(WS_EX_TOOLWINDOW.0 as isize));
        let _ = SetWindowPos(w, None, 40, 40, 0, 0, SWP_NOSIZE | SWP_NOZORDER);
        let _ = ShowWindow(w, SW_SHOW);
        let _ = SetForegroundWindow(w);
    });
}
/// True when no window of this process is left on the desktop.
#[cfg(windows)]
pub fn is_put(pid: u32) -> bool {
    let mut away = true;
    each(pid, |w| unsafe {
        let mut r = RECT::default();
        let _ = GetWindowRect(w, &mut r);
        away &= r.left <= FAR + 1000 && GetWindowLongPtrW(w, GWL_EXSTYLE) & WS_EX_TOOLWINDOW.0 as isize != 0;
    });
    away
}
#[cfg(windows)]
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, RECT},
        UI::WindowsAndMessaging::*,
    },
    core::BOOL,
};
#[cfg(windows)]
const FAR: i32 = -30000;
/// The browser's own windows that are open, large ones and small ones.
#[cfg(windows)]
fn each(pid: u32, mut f: impl FnMut(HWND)) {
    unsafe extern "system" fn add(w: HWND, list: LPARAM) -> BOOL {
        // Safe: the address is the list below, which lives until the walk is over.
        unsafe { (*(list.0 as *mut Vec<HWND>)).push(w) };
        true.into()
    }
    let mut list = Vec::<HWND>::new();
    // Safe: plain questions about windows. A window that is gone by now is only skipped.
    unsafe {
        let _ = EnumWindows(Some(add), LPARAM(&raw mut list as isize));
        list.retain(|w| {
            let (mut owner, mut name) = (0, [0u16; 32]);
            GetWindowThreadProcessId(*w, Some(&mut owner));
            let n = GetClassNameW(*w, &mut name) as usize;
            owner == pid && IsWindowVisible(*w).as_bool() && String::from_utf16_lossy(&name[..n]).starts_with("Chrome_WidgetWin")
        });
    }
    list.into_iter().for_each(&mut f);
}

#[cfg(target_os = "macos")]
fn app(pid: u32) -> Option<objc2::rc::Retained<objc2_app_kit::NSRunningApplication>> {
    objc2_app_kit::NSRunningApplication::runningApplicationWithProcessIdentifier(pid as i32)
}
#[cfg(target_os = "macos")]
pub fn put(pid: u32) {
    if let Some(a) = app(pid) {
        a.hide();
    }
}
#[cfg(target_os = "macos")]
pub fn bring(pid: u32) {
    if let Some(a) = app(pid) {
        a.unhide();
        a.activateWithOptions(objc2_app_kit::NSApplicationActivationOptions::ActivateAllWindows);
    }
}
#[cfg(target_os = "macos")]
pub fn is_put(pid: u32) -> bool {
    app(pid).is_some_and(|a| a.isHidden())
}

/// Takes the windows away the way their own program would, so neither the desktop nor the taskbar knows them any more.
#[cfg(target_os = "linux")]
pub fn put(pid: u32) {
    let _ = each(pid, |c, root, w| {
        c.unmap_window(w)?;
        // The rules for window managers ask for this message too.
        let gone = UnmapNotifyEvent { response_type: UNMAP_NOTIFY_EVENT, sequence: 0, event: root, window: w, from_configure: false };
        c.send_event(false, root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, gone)?;
        Ok(())
    });
}
#[cfg(target_os = "linux")]
pub fn bring(pid: u32) {
    let _ = each(pid, |c, _, w| {
        c.map_window(w)?;
        c.configure_window(w, &ConfigureWindowAux::new().x(40).y(40).stack_mode(StackMode::ABOVE))?;
        Ok(())
    });
}
#[cfg(target_os = "linux")]
pub fn is_put(pid: u32) -> bool {
    let (mut any, mut seen) = (false, false);
    let walked = each(pid, |c, _, w| {
        any = true;
        seen |= c.get_window_attributes(w)?.reply()?.map_state != MapState::UNMAPPED;
        Ok(())
    });
    walked.is_ok() && any && !seen
}
#[cfg(target_os = "linux")]
use x11rb::{
    connection::Connection,
    protocol::xproto::{AtomEnum, ConfigureWindowAux, ConnectionExt, EventMask, MapState, StackMode, UNMAP_NOTIFY_EVENT, UnmapNotifyEvent, Window},
    rust_connection::RustConnection,
};
/// The large windows of this process. Browsers keep small unseen ones too, which stay as they are.
#[cfg(target_os = "linux")]
fn each(pid: u32, mut f: impl FnMut(&RustConnection, Window, Window) -> std::result::Result<(), Box<dyn std::error::Error>>) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let (c, screen) = x11rb::connect(None)?;
    let root = c.setup().roots[screen].root;
    let owner = c.intern_atom(false, b"_NET_WM_PID")?.reply()?.atom;
    let mut todo = vec![root];
    while let Some(w) = todo.pop() {
        // Window managers put a frame around each window, so the search goes down.
        let Ok(tree) = c.query_tree(w)?.reply() else { continue };
        for w in tree.children {
            let mine = c.get_property(false, w, owner, AtomEnum::CARDINAL, 0, 1)?.reply().is_ok_and(|p| p.value32().and_then(|mut v| v.next()) == Some(pid));
            let large = c.get_geometry(w)?.reply().is_ok_and(|g| g.width > 200 && g.height > 200);
            if !mine {
                todo.push(w);
            } else if large && !c.get_window_attributes(w)?.reply()?.override_redirect {
                f(&c, root, w)?;
            }
        }
    }
    // An answer means that everything before it has happened.
    c.get_input_focus()?.reply()?;
    Ok(())
}
