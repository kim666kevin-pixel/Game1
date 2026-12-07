use tauri::{Monitor, PhysicalPosition, Position, WebviewWindow};

const EDGE_SNAP_THRESHOLD_PX: i32 = 28;
const EDGE_MARGIN_PX: i32 = 12;
const L2_GAP_PX: i32 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WorkArea {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SizeI32 {
    pub width: i32,
    pub height: i32,
}

fn monitor_work_area(monitor: &Monitor) -> WorkArea {
    let wa = monitor.work_area();
    WorkArea {
        x: wa.position.x,
        y: wa.position.y,
        width: wa.size.width as i32,
        height: wa.size.height as i32,
    }
}

pub(crate) fn compute_default_l1_position(work_area: WorkArea, window_size: SizeI32) -> (i32, i32) {
    let min_x = work_area.x + EDGE_MARGIN_PX;
    let max_x = (work_area.x + work_area.width - window_size.width - EDGE_MARGIN_PX).max(min_x);
    let min_y = work_area.y + EDGE_MARGIN_PX;
    let max_y = (work_area.y + work_area.height - window_size.height - EDGE_MARGIN_PX).max(min_y);
    (max_x, max_y)
}

pub(crate) fn compute_l2_position(
    work_area: WorkArea,
    l1_pos: (i32, i32),
    l1_size: SizeI32,
    l2_size: SizeI32,
) -> (i32, i32) {
    let min_x = work_area.x + EDGE_MARGIN_PX;
    let max_x = (work_area.x + work_area.width - l2_size.width - EDGE_MARGIN_PX).max(min_x);
    let x = l1_pos.0.clamp(min_x, max_x);

    let min_y = work_area.y + EDGE_MARGIN_PX;
    let max_y = (work_area.y + work_area.height - l2_size.height - EDGE_MARGIN_PX).max(min_y);
    let above_y = l1_pos.1 - l2_size.height - L2_GAP_PX;
    let below_y = l1_pos.1 + l1_size.height + L2_GAP_PX;
    let raw_y = if above_y >= min_y { above_y } else { below_y };
    let y = raw_y.clamp(min_y, max_y);
    (x, y)
}

pub(crate) fn compute_snapped_edge_position(
    work_area: WorkArea,
    w_pos: (i32, i32),
    w_size: SizeI32,
) -> (i32, i32) {
    let left = work_area.x + EDGE_MARGIN_PX;
    let right = (work_area.x + work_area.width - w_size.width - EDGE_MARGIN_PX).max(left);
    let top = work_area.y + EDGE_MARGIN_PX;
    let bottom = (work_area.y + work_area.height - w_size.height - EDGE_MARGIN_PX).max(top);

    let mut nx = w_pos.0.clamp(left, right);
    let mut ny = w_pos.1.clamp(top, bottom);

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

    (nx, ny)
}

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
    let work_area = monitor_work_area(&monitor);
    let w_size = window.outer_size().map_err(|e| e.to_string())?;

    let (x, y) = compute_default_l1_position(
        work_area,
        SizeI32 {
            width: w_size.width as i32,
            height: w_size.height as i32,
        },
    );
    window
        .set_position(Position::Physical(PhysicalPosition::new(x, y)))
        .map_err(|e| e.to_string())
}

pub fn position_l2_near_l1(l1: &WebviewWindow, l2: &WebviewWindow) -> Result<(), String> {
    let monitor = l1
        .current_monitor()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "no active monitor".to_string())?;
    let work_area = monitor_work_area(&monitor);
    let l1_pos = l1.outer_position().map_err(|e| e.to_string())?;
    let l1_size = l1.outer_size().map_err(|e| e.to_string())?;
    let l2_size = l2.outer_size().map_err(|e| e.to_string())?;

    let (x, y) = compute_l2_position(
        work_area,
        (l1_pos.x, l1_pos.y),
        SizeI32 {
            width: l1_size.width as i32,
            height: l1_size.height as i32,
        },
        SizeI32 {
            width: l2_size.width as i32,
            height: l2_size.height as i32,
        },
    );

    l2.set_position(Position::Physical(PhysicalPosition::new(x, y)))
        .map_err(|e| e.to_string())
}

pub fn snap_to_nearest_edge(window: &WebviewWindow) -> Result<(), String> {
    let monitor = window
        .current_monitor()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "no active monitor".to_string())?;
    let work_area = monitor_work_area(&monitor);
    let w_pos = window.outer_position().map_err(|e| e.to_string())?;
    let w_size = window.outer_size().map_err(|e| e.to_string())?;

    let (nx, ny) = compute_snapped_edge_position(
        work_area,
        (w_pos.x, w_pos.y),
        SizeI32 {
            width: w_size.width as i32,
            height: w_size.height as i32,
        },
    );

    window
        .set_position(Position::Physical(PhysicalPosition::new(nx, ny)))
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn win32_dpi_workarea_and_l2_bottom_clamp() {
        // 100%, 150%, 200% DPI scenarios with bottom taskbar and right-docked taskbar
        let scenarios = [
            // 100% DPI (1920x1080, 40px bottom taskbar)
            (
                WorkArea {
                    x: 0,
                    y: 0,
                    width: 1920,
                    height: 1040,
                },
                SizeI32 {
                    width: 320,
                    height: 48,
                },
                SizeI32 {
                    width: 360,
                    height: 420,
                },
            ),
            // 150% DPI (2560x1440, 60px bottom taskbar)
            (
                WorkArea {
                    x: 0,
                    y: 0,
                    width: 2560,
                    height: 1380,
                },
                SizeI32 {
                    width: 480,
                    height: 72,
                },
                SizeI32 {
                    width: 540,
                    height: 630,
                },
            ),
            // 200% DPI (3840x2160, 80px bottom taskbar)
            (
                WorkArea {
                    x: 0,
                    y: 0,
                    width: 3840,
                    height: 2080,
                },
                SizeI32 {
                    width: 640,
                    height: 96,
                },
                SizeI32 {
                    width: 720,
                    height: 840,
                },
            ),
            // 200% DPI with right-docked taskbar (96px right taskbar) & secondary monitor offset
            (
                WorkArea {
                    x: 1920,
                    y: 0,
                    width: 3744,
                    height: 2160,
                },
                SizeI32 {
                    width: 640,
                    height: 96,
                },
                SizeI32 {
                    width: 720,
                    height: 840,
                },
            ),
        ];

        for (wa, l1_size, l2_size) in scenarios {
            let (l1_x, l1_y) = compute_default_l1_position(wa, l1_size);
            assert!(l1_x >= wa.x + EDGE_MARGIN_PX);
            assert!(l1_x + l1_size.width <= wa.x + wa.width - EDGE_MARGIN_PX);
            assert!(l1_y >= wa.y + EDGE_MARGIN_PX);
            assert!(
                l1_y + l1_size.height <= wa.y + wa.height - EDGE_MARGIN_PX,
                "L1 must stay strictly inside work_area above taskbar"
            );

            // Normal bottom-right L1 -> L2 expands upwards inside work_area
            let (l2_x, l2_y) = compute_l2_position(wa, (l1_x, l1_y), l1_size, l2_size);
            assert!(l2_x >= wa.x + EDGE_MARGIN_PX);
            assert!(l2_x + l2_size.width <= wa.x + wa.width - EDGE_MARGIN_PX);
            assert!(l2_y >= wa.y + EDGE_MARGIN_PX);
            assert!(l2_y + l2_size.height <= wa.y + wa.height - EDGE_MARGIN_PX);
            assert!(l2_y < l1_y, "L2 should open above L1 when at bottom");

            // L1 near top -> L2 flips downward, clamped to bottom work_area edge
            let top_l1_y = wa.y + EDGE_MARGIN_PX;
            let (_, flipped_y) = compute_l2_position(wa, (l1_x, top_l1_y), l1_size, l2_size);
            assert!(flipped_y >= wa.y + EDGE_MARGIN_PX);
            assert!(flipped_y + l2_size.height <= wa.y + wa.height - EDGE_MARGIN_PX);
            assert!(flipped_y > top_l1_y, "L2 should flip below L1 near top");

            // Extreme short work_area where below_y would overflow bottom -> must clamp to work_bottom - l2_height - margin
            let tight_wa = WorkArea {
                x: wa.x,
                y: wa.y,
                width: wa.width,
                height: l2_size.height + EDGE_MARGIN_PX * 2 + 40,
            };
            let (_, clamped_y) =
                compute_l2_position(tight_wa, (l1_x, tight_wa.y + 30), l1_size, l2_size);
            assert_eq!(
                clamped_y,
                tight_wa.y + tight_wa.height - l2_size.height - EDGE_MARGIN_PX,
                "L2 downward flip must clamp to work_bottom - l2_height - margin"
            );
        }
    }
}
