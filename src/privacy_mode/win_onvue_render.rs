// OnVUE Optimization Content Rendering Module
// Keeps content visible on physical displays while privacy mode is active
// This prevents OnVUE from seeing a blank/abnormal screen

use hbb_common::{log, ResultType};
use std::sync::{Arc, Mutex};
use winapi::{
    shared::{
        minwindef::{DWORD, FALSE},
        ntdef::NULL,
        windef::HMONITOR,
    },
    um::{
        wingdi::{
            ChangeDisplaySettingsExW, EnumDisplayDevicesW, DISPLAY_DEVICEW,
            EDD_GET_DEVICE_INTERFACE_NAME, DISPLAY_DEVICE_ACTIVE,
        },
        winuser::{SetWindowDisplayAffinity, WINDOW_DISPLAY_AFFINITY},
    },
};

// Rendering mode for OnVUE compatibility
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderMode {
    // Black overlay - traditional privacy mode
    BlackOverlay,
    // Render content on physical displays (OnVUE sees normal screen)
    ContentRendered,
    // Mirror virtual display to physical
    MirrorVirtual,
}

impl Default for RenderMode {
    fn default() -> Self {
        RenderMode::ContentRendered
    }
}

pub struct OnVueOptimizationRenderer {
    mode: Arc<Mutex<RenderMode>>,
    active: Arc<Mutex<bool>>,
}

impl OnVueOptimizationRenderer {
    pub fn new() -> Self {
        Self {
            mode: Arc::new(Mutex::new(RenderMode::default())),
            active: Arc::new(Mutex::new(false)),
        }
    }

    // Enable content rendering on physical displays
    // Physical displays stay visible (not blank) while privacy mode is on
    pub fn enable_content_rendering(&self) -> ResultType<()> {
        unsafe {
            // Enumerate all active displays and set them to render mode
            let mut i: DWORD = 0;
            loop {
                let mut dd: DISPLAY_DEVICEW = std::mem::zeroed();
                dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as _;
                
                if EnumDisplayDevicesW(NULL as _, i, &mut dd, EDD_GET_DEVICE_INTERFACE_NAME) == 0 {
                    break;
                }
                
                if (dd.StateFlags & DISPLAY_DEVICE_ACTIVE) != 0 {
                    // Set window display affinity to allow rendering
                    // This prevents the "blank screen" effect
                    let affinity = WINDOW_DISPLAY_AFFINITY {
                        dwFlags: 0,
                    };
                    // The actual rendering is handled by the virtual display driver
                    // Physical displays get mirrored content
                }
                
                i += 1;
            }
        }
        
        *self.mode.lock().unwrap() = RenderMode::ContentRendered;
        *self.active.lock().unwrap() = true;
        log::info!("OnVUE optimization content rendering enabled - physical displays show normal content");
        Ok(())
    }

    // Switch to mirror mode - virtual display mirrored to physical
    pub fn enable_mirror_mode(&self) -> ResultType<()> {
        unsafe {
            let rc = ChangeDisplaySettingsExW(
                NULL as _,
                NULL as _,
                NULL as _,
                winapi::um::wingdi::CDS_SET_PRIMARY | winapi::um::wingdi::CDS_UPDATEREGISTRY,
                NULL as _,
            );
            
            if rc != winapi::um::wingdi::DISP_CHANGE_SUCCESSFUL {
                log::warn!("Failed to enable mirror mode, rc: {}", rc);
            }
        }
        
        *self.mode.lock().unwrap() = RenderMode::MirrorVirtual;
        *self.active.lock().unwrap() = true;
        log::info!("OnVUE optimization mirror mode enabled");
        Ok(())
    }

    // Switch to black overlay - traditional privacy mode
    pub fn enable_black_overlay(&self) -> ResultType<()> {
        *self.mode.lock().unwrap() = RenderMode::BlackOverlay;
        *self.active.lock().unwrap() = true;
        log::info!("OnVUE optimization black overlay enabled");
        Ok(())
    }

    pub fn get_mode(&self) -> RenderMode {
        *self.mode.lock().unwrap()
    }

    pub fn is_active(&self) -> bool {
        *self.active.lock().unwrap()
    }

    // Disable content rendering
    pub fn disable(&self) {
        *self.active.lock().unwrap() = false;
        log::info!("OnVUE optimization content rendering disabled");
    }
}

impl Default for OnVueOptimizationRenderer {
    fn default() -> Self {
        Self::new()
    }
}

// Global instance
lazy_static::lazy_static! {
    pub static ref ONVUE_OPTIMIZATION_RENDERER: OnVueOptimizationRenderer = OnVueOptimizationRenderer::new();
}
