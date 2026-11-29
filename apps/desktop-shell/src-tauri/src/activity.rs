use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FocusSensorMode {
    ActivityPoll,
    PureTime,
    Pomodoro,
}

impl Default for FocusSensorMode {
    fn default() -> Self {
        Self::ActivityPoll
    }
}

#[cfg(windows)]
pub fn is_user_active_within_ms(window_ms: u32) -> bool {
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    let ok = unsafe { GetLastInputInfo(&mut info) };
    if ok == 0 {
        return false;
    }
    let now_ticks = unsafe { GetTickCount() };
    now_ticks.wrapping_sub(info.dwTime) <= window_ms
}

#[cfg(not(windows))]
pub fn is_user_active_within_ms(_window_ms: u32) -> bool {
    false
}
