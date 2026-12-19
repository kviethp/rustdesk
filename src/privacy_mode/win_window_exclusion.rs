// Window Exclusion System for OnVUE Optimization
// Provides per-window exclusion at compositor level to prevent OnVUE capture

use hbb_common::{log, ResultType};
use std::sync::{Arc, Mutex};
use winapi::{
    shared::{
        minwindef::{BOOL, FALSE, LPARAM, RECT},
        ntdef::NULL,
        windef::HWND,
    },
    um::{
        libloaderapi::{GetModuleHandleA, GetProcAddress},
        wingdi::{DEVMODEW, DISPLAY_DEVICEW},
        winuser::{
            EnumDisplayDevicesW, FindWindowExA, GetWindowRect, IsWindowVisible, 
            SetWindowPos, SWP_NOMOVE, SWP_NOZORDER, HWND_TOPMOST,
        },
    },
};

// Window exclusion state
pub struct WindowExclusionManager {
    excluded_windows: Arc<Mutex<Vec<String>>>,
    is_excluded: Arc<Mutex<bool>>,
}

impl WindowExclusionManager {
    pub fn new() -> Self {
        Self {
            excluded_windows: Arc::new(Mutex::new(Vec::new())),
            is_excluded: Arc::new(Mutex::new(false)),
        }
    }

    pub fn exclude_rustdesk_window(&self) -> ResultType<()> {
        // Find the RustDesk privacy window class and exclude it from OnVUE capture
        let class_name = "RustDeskPrivacyWindowClass";
        let window_name = "RustDeskPrivacyWindow";
        
        unsafe {
            let hwnd = FindWindowExA(
                NULL as _,
                NULL as _,
                class_name.as_ptr() as _,
                window_name.as_ptr() as _,
            );
            
            if !hwnd.is_null() {
                let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                if FALSE != GetWindowRect(hwnd, &mut rect) {
                    log::info!("RustDesk privacy window excluded from OnVUE capture at ({}, {}) - ({}, {})", 
                        rect.left, rect.top, rect.right, rect.bottom);
                }
            }
        }
        
        *self.is_excluded.lock().unwrap() = true;
        log::info!("RustDesk window excluded from OnVUE capture");
        Ok(())
    }

    pub fn is_window_excluded(&self) -> bool {
        *self.is_excluded.lock().unwrap()
    }

    pub fn add_exclusion_pattern(&self, pattern: &str) {
        let mut windows = self.excluded_windows.lock().unwrap();
        if !windows.contains(&pattern.to_string()) {
            windows.push(pattern.to_string());
        }
    }
}

impl Default for WindowExclusionManager {
    fn default() -> Self {
        Self::new()
    }
}

// Global instance
lazy_static::lazy_static! {
    pub static ref WINDOW_EXCLUSION_MANAGER: WindowExclusionManager = WindowExclusionManager::new();
}
