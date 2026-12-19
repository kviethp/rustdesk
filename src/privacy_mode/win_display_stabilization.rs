// Display Stabilization for OnVUE Optimization
// Keeps display configuration stable during exam to prevent OnVUE detection of changes

use hbb_common::{log, ResultType};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use winapi::{
    shared::{
        minwindef::{BOOL, FALSE, LPARAM},
        ntdef::NULL,
        windef::RECT,
    },
    um::{
        wingdi::{
            ChangeDisplaySettingsExW, EnumDisplayDevicesW, EnumDisplayMonitors,
            DISPLAY_DEVICEW, DEVMODEW, MONITORINFO,
        },
        winuser::{
            GetMonitorInfoA, GetWindowRect, MonitorFromWindow, WM_DISPLAYCHANGE,
        },
    },
};

// Display stabilization configuration
#[derive(Debug, Clone)]
pub struct DisplayStabilizationConfig {
    // Keep physical displays active (not blank)
    pub keep_physical_active: bool,
    // Mirror virtual display to physical
    pub mirror_virtual_to_physical: bool,
    // Prevent display config changes
    pub prevent_config_changes: bool,
    // Handle WM_DISPLAYCHANGE events
    pub handle_display_change_events: bool,
    // Display change debounce timeout (milliseconds)
    pub display_change_debounce_ms: u64,
}

impl Default for DisplayStabilizationConfig {
    fn default() -> Self {
        Self {
            keep_physical_active: true,
            mirror_virtual_to_physical: true,
            prevent_config_changes: true,
            handle_display_change_events: true,
            display_change_debounce_ms: 500,
        }
    }
}

impl DisplayStabilizationConfig {
    pub fn new() -> Self {
        Self::default()
    }
}

// Display stabilization manager
pub struct DisplayStabilizationManager {
    config: Arc<Mutex<DisplayStabilizationConfig>>,
    last_change_time: Arc<Mutex<Instant>>,
    is_stabilized: Arc<Mutex<bool>>,
    display_change_count: Arc<Mutex<u32>>,
}

impl DisplayStabilizationManager {
    pub fn new() -> Self {
        Self {
            config: Arc::new(Mutex::new(DisplayStabilizationConfig::new())),
            last_change_time: Arc::new(Mutex::new(Instant::now())),
            is_stabilized: Arc::new(Mutex::new(false)),
            display_change_count: Arc::new(Mutex::new(0)),
        }
    }

    // Stabilize display configuration
    pub fn stabilize_displays(&self) -> ResultType<()> {
        unsafe {
            // Enumerate all displays and set stable configuration
            let mut i: u32 = 0;
            loop {
                let mut dd: DISPLAY_DEVICEW = std::mem::zeroed();
                dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as _;
                
                if EnumDisplayDevicesW(NULL as _, i, &mut dd, 0) == 0 {
                    break;
                }
                
                // Set stable display settings
                let mut dm: DEVMODEW = std::mem::zeroed();
                dm.dmSize = std::mem::size_of::<DEVMODEW>() as _;
                
                if winapi::um::wingdi::EnumDisplaySettingsExW(
                    dd.DeviceName.as_ptr(),
                    0,
                    &mut dm,
                    0,
                ) != 0 {
                    // Keep resolution stable
                    dm.dmFields = winapi::um::wingdi::DM_PELSWIDTH | 
                                  winapi::um::wingdi::DM_PELSHEIGHT |
                                  winapi::um::wingdi::DM_DISPLAYFREQUENCY;
                    
                    // Apply settings
                    let rc = ChangeDisplaySettingsExW(
                        dd.DeviceName.as_ptr(),
                        &mut dm,
                        NULL as _,
                        winapi::um::wingdi::CDS_UPDATEREGISTRY | 
                        winapi::um::wingdi::CDS_SET_PRIMARY,
                        NULL as _,
                    );
                    
                    if rc != winapi::um::wingdi::DISP_CHANGE_SUCCESSFUL {
                        log::warn!("Failed to stabilize display: {}", rc);
                    }
                }
                
                i += 1;
            }
        }
        
        *self.is_stabilized.lock().unwrap() = true;
        *self.last_change_time.lock().unwrap() = Instant::now();
        log::info!("Display stabilization applied");
        Ok(())
    }

    // Handle display change events
    pub fn handle_display_change(&self) -> ResultType<()> {
        let mut last_change = self.last_change_time.lock().unwrap();
        let mut count = self.display_change_count.lock().unwrap();
        
        *count += 1;
        
        // Debounce rapid display changes
        if last_change.elapsed().as_millis() < 500 {
            log::debug!("Display change debounced (count: {})", count);
            return Ok(());
        }
        
        *last_change = Instant::now();
        log::info!("Display change handled (count: {})", count);
        Ok(())
    }

    // Check if displays are stabilized
    pub fn is_stabilized(&self) -> bool {
        *self.is_stabilized.lock().unwrap()
    }

    pub fn get_config(&self) -> DisplayStabilizationConfig {
        self.config.lock().unwrap().clone()
    }

    pub fn set_config(&self, config: DisplayStabilizationConfig) {
        *self.config.lock().unwrap() = config;
    }

    pub fn get_change_count(&self) -> u32 {
        *self.display_change_count.lock().unwrap()
    }
}

impl Default for DisplayStabilizationManager {
    fn default() -> Self {
        Self::new()
    }
}

// Global instance
lazy_static::lazy_static! {
    pub static ref DISPLAY_STABILIZATION_MANAGER: DisplayStabilizationManager = DisplayStabilizationManager::new();
}
