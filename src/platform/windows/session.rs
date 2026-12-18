use std::mem::size_of;

use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

/// Restituisce da quanti millisecondi non viene rilevato input utente nella sessione corrente.
pub fn idle_duration_ms() -> Option<u64> {
    let mut info = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // SAFETY: GetLastInputInfo è una API documentata che riempie la struct fornita.
    let ok = unsafe { GetLastInputInfo(&mut info) };
    if !ok.as_bool() {
        return None;
    }
    // SAFETY: GetTickCount è una lettura atomica documentata del tick di sistema.
    let now = unsafe { GetTickCount() };
    Some(u64::from(now.wrapping_sub(info.dwTime)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_idle_duration_query_does_not_panic() {
        if let Some(idle) = idle_duration_ms() {
            assert!(idle < 7 * 24 * 3600 * 1000);
        }
    }
}
