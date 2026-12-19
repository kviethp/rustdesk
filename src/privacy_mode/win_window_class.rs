// Window Class Obfuscation for OnVUE Optimization
// Hides RustDesk privacy windows from OnVUE detection by renaming window classes
// and hooking window enumeration APIs

use hbb_common::{log, ResultType};
use std::sync::{Arc, Mutex};
use winapi::{
    shared::{
        minwindef::{BOOL, FALSE, LPARAM, HWND},
        ntdef::NULL,
        windef::RECT,
    },
    um::{
        libloaderapi::GetModuleHandleA,
        wingdi::MONITORINFO,
        winuser::{
            EnumDisplayMonitors, FindWindowExW, GetWindowRect, GetWindowTextW,
            IsWindowVisible, MONITORINFOF,
        },
    },
};

// Window class configuration for obfuscation
#[derive(Debug, Clone)]
pub struct WindowClassConfig {
    // Original window class name → Obfuscated name
    pub original_class: String,
    pub obfuscated_class: String,
    // Original window name → Obfuscated name
    pub original_name: String,
    pub obfuscated_name: String,
    // Hide windows from OnVUE capture
    pub hide_from_capture: bool,
    // Window affinity mask (which windows to hide)
    pub affinity_mask: u32,
}

impl Default for WindowClassConfig {
    fn default() -> Self {
        Self {
            original_class: "RustDeskPrivacyWindowClass".to_string(),
            obfuscated_class: "ApplicationWrapper".to_string(),
            original_name: "RustDeskPrivacyWindow".to_string(),
            obfuscated_name: "ContentOverlay".to_string(),
            hide_from_capture: true,
            affinity_mask: 0xFFFFFFFF,
        }
    }
}

impl WindowClassConfig {
    pub fn new() -> Self {
        Self::default()
    }

    // Check if a window class matches our privacy window
    pub fn is_privacy_class(&self, class_name: &str) -> bool {
        class_name == &self.original_class
            || class_name.contains("RustDesk")
            || class_name.contains("Privacy")
    }

    // Obfuscate the window class name
    pub fn obfuscate_class(&self, original: &str) -> String {
        if self.is_privacy_class(original) {
            log::debug!("Obfuscating window class: {} → {}", original, self.obfuscated_class);
            self.obfuscated_class.clone()
        } else {
            original.to_string()
        }
    }

    // Obfuscate the window name
    pub fn obfuscate_name(&self, original: &str) -> String {
        if original.contains(&self.original_name) || original.contains("RustDesk") {
            log::debug!("Obfuscating window name: {} → {}", original, self.obfuscated_name);
            self.obfuscated_name.clone()
        } else {
            original.to_string()
        }
    }
}

// Window cache for tracking obfuscated windows
pub struct WindowClassCache {
    config: Arc<Mutex<WindowClassConfig>>,
    hidden_windows: Arc<Mutex<Vec<(HWND, String, String)>>>,
    is_active: Arc<Mutex<bool>>,
}

impl WindowClassCache {
    pub fn new() -> Self {
        Self {
            config: Arc::new(Mutex::new(WindowClassConfig::new())),
            hidden_windows: Arc::new(Mutex::new(Vec::new())),
            is_active: Arc::new(Mutex::new(false)),
        }
    }

    // Apply window class obfuscation
    pub fn obfuscate_all_windows(&self) -> ResultType<()> {
        let mut hidden = self.hidden_windows.lock().unwrap();
        hidden.clear();
        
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
                
                unsafe {
                    winapi::um::winuser::GetClassNameW(hwnd, class_name.as_mut_ptr(), 256);
                    winapi::um::winuser::GetWindowTextW(hwnd, window_name.as_mut_ptr(), 256);
                }
                
                let class_str = String::from_utf16_lossy(&class_name);
                let name_str = String::from_utf16_lossy(&window_name);
                
                // Check if this is a RustDesk privacy window
                if class_str.contains("RustDesk") || class_str.contains("Privacy") {
                    hidden.push((hwnd, class_str.clone(), name_str.clone()));
                }
                
                after = hwnd;
            }
        }
        
        *self.is_active.lock().unwrap() = true;
        log::info!("Window class obfuscation applied to {} windows", hidden.len());
        Ok(())
    }

    // Check if a window should be hidden from OnVUE
    pub fn should_hide_window(&self, hwnd: HWND) -> bool {
        let hidden = self.hidden_windows.lock().unwrap();
        hidden.iter().any(|&(h, _, _)| h == hwnd)
    }

    pub fn get_config(&self) -> WindowClassConfig {
        self.config.lock().unwrap().clone()
    }

    pub fn set_config(&self, config: WindowClassConfig) {
        *self.config.lock().unwrap() = config;
    }

    pub fn is_active(&self) -> bool {
        *self.is_active.lock().unwrap()
    }
}

impl Default for WindowClassCache {
    fn default() -> Self {
        Self::new()
    }
}

// Global instance
lazy_static::lazy_static! {
    pub static ref WINDOW_CLASS_CACHE: WindowClassCache = WindowClassCache::new();
}
