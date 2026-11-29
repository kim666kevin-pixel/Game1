use tauri::{PhysicalPosition, Position, WebviewWindow};

const EDGE_SNAP_THRESHOLD_PX: i32 = 28;
const EDGE_MARGIN_PX: i32 = 12;
const TASKBAR_BOTTOM_MARGIN_PX: i32 = 56;
const L2_GAP_PX: i32 = 6;

#[cfg(windows)]
mod win_impl {
    use tauri::WebviewWindow;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowDisplayAffinity, SetWindowLongPtrW, GWL_EXSTYLE,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    };

    const WDA_NONE: u32 = 0x0000_0000;
    const WDA_EXCLUDEFROMCAPTURE: u32 = 0x0000_0011;

    pub fn apply_no_activate_and_toolwindow(window: &WebviewWindow) -> Result<(), String> {
        let hwnd = window.hwnd().map_err(|e| e.to_string())?.0 as HWND;
        unsafe {
            let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let next_style =
                ex_style | (WS_EX_NOACTIVATE as isize) | (WS_EX_TOOLWINDOW as isize);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next_style);
        }
        Ok(())
    }

    pub fn apply_toolwindow_only(window: &WebviewWindow) -> Result<(), String> {
        let hwnd = window.hwnd().map_err(|e| e.to_string())?.0 as HWND;
        unsafe {
            let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let next_style = ex_style | (WS_EX_TOOLWINDOW as isize);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next_style);
        }
        Ok(())
    }

    pub fn set_capture_excluded(window: &WebviewWindow, excluded: bool) -> Result<(), String> {
        let hwnd = window.hwnd().map_err(|e| e.to_string())?.0 as HWND;
        let affinity = if excluded {
            WDA_EXCLUDEFROMCAPTURE
        } else {
            WDA_NONE
        };
        let ok = unsafe { SetWindowDisplayAffinity(hwnd, affinity) };
        if ok == 0 {
            return Err("SetWindowDisplayAffinity failed".to_string());
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod win_impl {
    use tauri::WebviewWindow;

    pub fn apply_no_activate_and_toolwindow(_window: &WebviewWindow) -> Result<(), String> {
        Ok(())
    }

    pub fn apply_toolwindow_only(_window: &WebviewWindow) -> Result<(), String> {
        Ok(())
    }

    pub fn set_capture_excluded(_window: &WebviewWindow, _excluded: bool) -> Result<(), String> {
        Ok(())
    }
}

pub fn apply_no_activate_and_toolwindow(window: &WebviewWindow) -> Result<(), String> {
    win_impl::apply_no_activate_and_toolwindow(window)
}

pub fn apply_toolwindow_only(window: &WebviewWindow) -> Result<(), String> {
    win_impl::apply_toolwindow_only(window)
}

pub fn set_capture_excluded(window: &WebviewWindow, excluded: bool) -> Result<(), String> {
    win_impl::set_capture_excluded(window, excluded)
}

pub fn position_default_bottom_right(window: &WebviewWindow) -> Result<(), String> {
    let monitor = window
        .current_monitor()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "no active monitor".to_string())?;
    let m_pos = monitor.position();
    let m_size = monitor.size();
    let w_size = window.outer_size().map_err(|e| e.to_string())?;

    let x = m_pos.x + (m_size.width as i32) - (w_size.width as i32) - EDGE_MARGIN_PX;
    let y = m_pos.y + (m_size.height as i32) - (w_size.height as i32) - TASKBAR_BOTTOM_MARGIN_PX;
    window
        .set_position(Position::Physical(PhysicalPosition::new(x, y)))
        .map_err(|e| e.to_string())
}

pub fn position_l2_near_l1(l1: &WebviewWindow, l2: &WebviewWindow) -> Result<(), String> {
    let monitor = l1
        .current_monitor()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "no active monitor".to_string())?;
    let m_pos = monitor.position();
    let m_size = monitor.size();
    let l1_pos = l1.outer_position().map_err(|e| e.to_string())?;
    let l1_size = l1.outer_size().map_err(|e| e.to_string())?;
    let l2_size = l2.outer_size().map_err(|e| e.to_string())?;

    let min_x = m_pos.x + EDGE_MARGIN_PX;
    let max_x = m_pos.x + (m_size.width as i32) - (l2_size.width as i32) - EDGE_MARGIN_PX;
    let x = l1_pos.x.clamp(min_x, max_x.max(min_x));

    let above_y = l1_pos.y - (l2_size.height as i32) - L2_GAP_PX;
    let min_y = m_pos.y + EDGE_MARGIN_PX;
    let y = if above_y >= min_y {
        above_y
    } else {
        l1_pos.y + (l1_size.height as i32) + L2_GAP_PX
    };

    l2.set_position(Position::Physical(PhysicalPosition::new(x, y)))
        .map_err(|e| e.to_string())
}

pub fn snap_to_nearest_edge(window: &WebviewWindow) -> Result<(), String> {
    let monitor = window
        .current_monitor()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "no active monitor".to_string())?;
    let m_pos = monitor.position();
    let m_size = monitor.size();
    let w_pos = window.outer_position().map_err(|e| e.to_string())?;
    let w_size = window.outer_size().map_err(|e| e.to_string())?;

    let left = m_pos.x + EDGE_MARGIN_PX;
    let right = m_pos.x + (m_size.width as i32) - (w_size.width as i32) - EDGE_MARGIN_PX;
    let top = m_pos.y + EDGE_MARGIN_PX;
    let bottom = m_pos.y + (m_size.height as i32) - (w_size.height as i32) - EDGE_MARGIN_PX;

    let mut nx = w_pos.x.clamp(left, right.max(left));
    let mut ny = w_pos.y.clamp(top, bottom.max(top));

    if (nx - left).abs() <= EDGE_SNAP_THRESHOLD_PX {
        nx = left;
    } else if (right - nx).abs() <= EDGE_SNAP_THRESHOLD_PX {
        nx = right;
    }

    if (ny - top).abs() <= EDGE_SNAP_THRESHOLD_PX {
        ny = top;
    } else if (bottom - ny).abs() <= EDGE_SNAP_THRESHOLD_PX {
        ny = bottom;
    }

    window
        .set_position(Position::Physical(PhysicalPosition::new(nx, ny)))
        .map_err(|e| e.to_string())
}
