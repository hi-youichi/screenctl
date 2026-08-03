use anyhow::Result;
use serde::Serialize;

#[cfg(windows)]
use std::path::Path;

#[derive(Debug, Serialize, Clone)]
pub struct WindowInfo {
    pub id: u64,
    pub title: String,
    pub process_id: u32,
    pub process_name: Option<String>,
    pub x: i32,
    pub y: i32,
    pub client_x: i32,
    pub client_y: i32,
    pub width: u32,
    pub height: u32,
    pub client_width: u32,
    pub client_height: u32,
    pub visible: bool,
    pub minimized: bool,
}

pub fn find_window(id: u64) -> Result<Option<WindowInfo>> {
    Ok(list_windows()?.into_iter().find(|window| window.id == id))
}

pub fn select_window(
    id: Option<u64>,
    title: Option<&str>,
    process: Option<&str>,
) -> Result<WindowInfo> {
    let matches: Vec<_> = list_windows()?
        .into_iter()
        .filter(|window| {
            id.is_none_or(|wanted| window.id == wanted)
                && title.is_none_or(|wanted| window.title.contains(wanted))
                && process.is_none_or(|wanted| {
                    window
                        .process_name
                        .as_deref()
                        .is_some_and(|name| name.eq_ignore_ascii_case(wanted))
                })
        })
        .collect();

    match matches.as_slice() {
        [] => anyhow::bail!("no window matched the selector"),
        [window] => Ok(window.clone()),
        _ => anyhow::bail!(
            "window selector matched {} windows; add --window-id or a more specific filter",
            matches.len()
        ),
    }
}

pub fn resolve_point(window: Option<&WindowInfo>, x: i32, y: i32, relative: bool) -> (i32, i32) {
    match (window, relative) {
        (Some(window), true) => (window.client_x + x, window.client_y + y),
        _ => (x, y),
    }
}

#[cfg(windows)]
pub fn initialize_dpi() {
    use windows::Win32::UI::HiDpi::{
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
    };
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

#[cfg(not(windows))]
pub fn initialize_dpi() {}

#[cfg(windows)]
pub fn list_windows() -> Result<Vec<WindowInfo>> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClientRect, GetWindowRect, GetWindowTextLengthW, GetWindowTextW,
        GetWindowThreadProcessId, IsWindowVisible,
    };
    use windows::core::BOOL;

    unsafe extern "system" fn enum_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let result = unsafe { &mut *(lparam.0 as *mut Vec<WindowInfo>) };
        if !unsafe { IsWindowVisible(hwnd) }.as_bool() {
            return BOOL(1);
        }
        let length = unsafe { GetWindowTextLengthW(hwnd) };
        if length == 0 {
            return BOOL(1);
        }
        let mut buffer = vec![0u16; length as usize + 1];
        let written = unsafe { GetWindowTextW(hwnd, &mut buffer) };
        let title = OsString::from_wide(&buffer[..written as usize])
            .to_string_lossy()
            .into_owned();
        let mut rect = RECT::default();
        if unsafe { GetWindowRect(hwnd, &mut rect) }.is_err() {
            return BOOL(1);
        }
        let mut client_rect = RECT::default();
        if unsafe { GetClientRect(hwnd, &mut client_rect) }.is_err() {
            return BOOL(1);
        }
        let mut client_origin = POINT { x: 0, y: 0 };
        if !unsafe { ClientToScreen(hwnd, &mut client_origin) }.as_bool() {
            return BOOL(1);
        }
        let mut process_id = 0;
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut process_id));
        }
        result.push(WindowInfo {
            id: hwnd.0 as usize as u64,
            title,
            process_id,
            process_name: process_name(process_id),
            x: rect.left,
            y: rect.top,
            client_x: client_origin.x,
            client_y: client_origin.y,
            width: (rect.right - rect.left).max(0) as u32,
            height: (rect.bottom - rect.top).max(0) as u32,
            client_width: (client_rect.right - client_rect.left).max(0) as u32,
            client_height: (client_rect.bottom - client_rect.top).max(0) as u32,
            visible: true,
            minimized: false,
        });
        BOOL(1)
    }

    let mut result = Vec::new();
    unsafe {
        EnumWindows(Some(enum_window), LPARAM(&mut result as *mut _ as isize))?;
    }
    Ok(result)
}

#[cfg(windows)]
fn process_name(process_id: u32) -> Option<String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
    };

    if process_id == 0 {
        return None;
    }
    let process =
        unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id).ok()? };
    let mut buffer = vec![0u16; 1024];
    let mut size = buffer.len() as u32;
    let result = unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buffer.as_mut_ptr()),
            &mut size,
        )
    };
    let _ = unsafe { CloseHandle(process) };
    result.ok()?;
    Path::new(&String::from_utf16_lossy(&buffer[..size as usize]))
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
}

#[cfg(windows)]
pub fn activate(id: u64) -> Result<()> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId, HWND_NOTOPMOST,
        HWND_TOPMOST, IsIconic, IsWindow, SW_RESTORE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
        SetForegroundWindow, SetWindowPos, ShowWindow,
    };

    let hwnd = HWND(id as *mut std::ffi::c_void);
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() {
            anyhow::bail!("window handle is no longer valid: {id}");
        }
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = BringWindowToTop(hwnd);
        let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW;
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, flags);
        let _ = SetWindowPos(hwnd, Some(HWND_NOTOPMOST), 0, 0, 0, 0, flags);
        let foreground = GetForegroundWindow();
        let current_thread = GetCurrentThreadId();
        let foreground_thread = GetWindowThreadProcessId(foreground, None);
        let attached = foreground_thread != 0
            && foreground_thread != current_thread
            && AttachThreadInput(current_thread, foreground_thread, true).as_bool();
        let _ = SetForegroundWindow(hwnd);
        if attached {
            let _ = AttachThreadInput(current_thread, foreground_thread, false);
        }
        if GetForegroundWindow() != hwnd {
            anyhow::bail!("failed to activate window: foreground lock denied focus for {id}");
        }
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn activate(_id: u64) -> Result<()> {
    Err(anyhow::anyhow!(
        "window activation is currently supported on Windows only"
    ))
}

#[cfg(not(windows))]
pub fn list_windows() -> Result<Vec<WindowInfo>> {
    Err(anyhow::anyhow!(
        "window enumeration is currently supported on Windows only"
    ))
}
