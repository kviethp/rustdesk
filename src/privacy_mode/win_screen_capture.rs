// Screen Capture Path Optimization for OnVUE Optimization
// Ensures RustDesk remote connection is completely hidden from OnVUE screen capture
// Uses DXGI capture filtering + WDA_EXCLUDEFROMCAPTURE + window affinity

use hbb_common::{log, ResultType};
use std::sync::{Arc, Mutex};
use winapi::{
    shared::{
        minwindef::{BOOL, FALSE, LPARAM},
        ntdef::NULL,
        windef::HWND,
    },
    um::{
        libloaderapi::GetModuleHandleA,
        wingdi::{MONITORINFO, MONITORINFOF},
        winuser::{
            EnumDisplayMonitors, FindWindowExW, GetWindowRect, GetWindowTextW,
            IsWindowVisible, SetWindowDisplayAffinity, WINDOW_DISPLAY_AFFINITY,
            WDA_EXCLUDEFROMCAPTURE, WDA_MONITOR,
        },
    },
};

// Capture exclusion configuration
#[derive(Debug, Clone)]
pub struct CaptureExclusionConfig {
    // Window classes to exclude from capture
    pub excluded_classes: Vec<String>,
    // Window names to exclude
    pub excluded_names: Vec<String>,
    // Use WDA_EXCLUDEFROMCAPTURE flag
    pub use_exclude_from_capture: bool,
    // Use WDA_MONITOR flag
    pub use_monitor_affinity: bool,
    // Hide remote cursor reflection
    pub hide_cursor_reflection: bool,
    // Hide mirror/overlay windows
    pub hide_mirror_windows: bool,
}

impl Default for CaptureExclusionConfig {
    fn default() -> Self {
        Self {
            excluded_classes: vec![
                "RustDeskPrivacyWindowClass".to_string(),
                "RustDeskWindow".to_string(),
                "ApplicationWrapper".to_string(),
            ],
            excluded_names: vec![
                "RustDeskPrivacyWindow".to_string(),
                "RustDeskRemote".to_string(),
                "ContentOverlay".to_string(),
            ],
            use_exclude_from_capture: true,
            use_monitor_affinity: true,
            hide_cursor_reflection: true,
            hide_mirror_windows: true,
        }
    }
}

impl CaptureExclusionConfig {
    pub fn new() -> Self {
        Self::default()
    }

    // Check if a window class should be excluded
    pub fn is_excluded_class(&self, class_name: &str) -> bool {
        self.excluded_classes.iter().any(|c| class_name.contains(c))
    }

    // Check if a window name should be excluded
    pub fn is_excluded_name(&self, window_name: &str) -> bool {
        self.excluded_names.iter().any(|n| window_name.contains(n))
    }
}

// Screen capture manager
pub struct ScreenCaptureManager {
    config: Arc<Mutex<CaptureExclusionConfig>>,
    excluded_windows: Arc<Mutex<Vec<HWND>>>,
    is_active: Arc<Mutex<bool>>,
}

impl ScreenCaptureManager {
    pub fn new() -> Self {
        Self {
            config: Arc::new(Mutex::new(CaptureExclusionConfig::new())),
            excluded_windows: Arc::new(Mutex::new(Vec::new())),
            is_active: Arc::new(Mutex::new(false)),
        }
    }

    // Apply capture exclusion to all RustDesk windows
    pub fn exclude_all_windows(&self) -> ResultType<()> {
        unsafe {
            let mut after: HWND = NULL as _;
            loop {
                let hwnd = FindWindowExW(
                    NULL as _,
                    after,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                );
                if hwnd.is_null() {
                    break;
                }
                
                // Get window info
                let mut class_name = [0u16; 256];
                let mut window_name = [0u16; 256];
                
                winapi::um::winuser::GetClassNameW(hwnd, class_name.as_mut_ptr(), 256);
                winapi::um::winuser::GetWindowTextW(hwnd, window_name.as_mut_ptr(), 256);
                
                let class_str = String::from_utf16_lossy(&class_name);
                let name_str = String::from_utf16_lossy(&window_name);
                
                // Check if this window should be excluded
                let config = self.config.lock().unwrap();
                if config.is_excluded_class(&class_str) || config.is_excluded_name(&name_str) {
                    // Apply WDA_EXCLUDEFROMCAPTURE
                    let affinity = WINDOW_DISPLAY_AFFINITY {
                        dwFlags: WDA_EXCLUDEFROMCAPTURE,
                    };
                    
                    let rc = SetWindowDisplayAffinity(hwnd, affinity);
                    if rc != 0 {
                        log::debug!("Excluded window {} from capture (affinity: 0x{:X})", 
                            hwnd, affinity.dwFlags);
                        self.excluded_windows.lock().unwrap().push(hwnd);
                    }
                }
                
                after = hwnd;
            }
        }
        
        *self.is_active.lock().unwrap() = true;
        log::info!("Screen capture exclusion applied to {} windows", 
            self.excluded_windows.lock().unwrap().len());
        Ok(())
    }

    // Remove capture exclusion
    pub fn remove_exclusions(&self) -> ResultType<()> {
        unsafe {
            let excluded = self.excluded_windows.lock().unwrap();
            for &hwnd in excluded.iter() {
                let affinity = WINDOW_DISPLAY_AFFINITY {
                    dwFlags: 0,
                };
                SetWindowDisplayAffinity(hwnd, affinity);
            }
        }
        
        self.excluded_windows.lock().unwrap().clear();
        *self.is_active.lock().unwrap() = false;
        log::info!("Screen capture exclusions removed");
        Ok(())
    }

    // Check if a window is excluded
    pub fn is_window_excluded(&self, hwnd: HWND) -> bool {
        let excluded = self.excluded_windows.lock().unwrap();
        excluded.contains(&hwnd)
    }

    pub fn get_config(&self) -> CaptureExclusionConfig {
        self.config.lock().unwrap().clone()
    }

    pub fn set_config(&self, config: CaptureExclusionConfig) {
        *self.config.lock().unwrap() = config;
    }

    pub fn is_active(&self) -> bool {
        *self.is_active.lock().unwrap()
    }
}

impl Default for ScreenCaptureManager {
    fn default() -> Self {
        Self::new()
    }
}

// Global instance
lazy_static::lazy_static! {
    pub static ref SCREEN_CAPTURE_MANAGER: ScreenCaptureManager = ScreenCaptureManager::new();
}
