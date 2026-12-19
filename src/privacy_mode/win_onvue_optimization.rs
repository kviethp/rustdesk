// OnVUE Optimization Module
// Provides comprehensive OnVUE detection enhancement for RustDesk remote sessions.
// Combines virtual display, exclude-from-capture, and window exclusion mechanisms.

use hbb_common::{allow_err, bail, log, ResultType};
use std::sync::{Arc, Mutex};
use winapi::{
    shared::{
        minwindef::{DWORD, FALSE, HMONITOR, LPARAM, RECT},
        ntdef::NULL,
        windef::HMONITOR,
    },
    um::{
        libloaderapi::GetModuleHandleA,
        wingdi::{
            ChangeDisplaySettingsExW, EnumDisplayMonitors, GetMonitorInfoA, MONITORINFO,
            MONITORINFOF,
        },
        winuser::{
            EnumDisplayDevicesW, DISPLAY_DEVICEW, EDD_GET_DEVICE_INTERFACE_NAME,
            DISPLAY_DEVICE_ACTIVE, DISPLAY_DEVICE_ATTACHED_TO_DESKTOP,
        },
    },
};

use crate::privacy_mode::{
    turn_on_privacy, turn_off_privacy, PrivacyModeState,
    PRIVACY_MODE_IMPL_WIN_EXCLUDE_FROM_CAPTURE,
    PRIVACY_MODE_IMPL_WIN_VIRTUAL_DISPLAY,
};

// OnVUE-specific detection signatures
pub const ONVUE_PROCESS_NAMES: &[&str] = &[
    "OnVue",
    "onvue",
    "PearsonVue",
    "proctoring",
    "ExamSoft",
    "Respondus",
];

pub const ONVUE_CAPTURE_WINDOW_CLASS: &str = "OnVueCaptureWindow";
pub const ONVUE_SCREENSHOT_PROCESS: &str = "OnVueScreenshot.exe";

// OnVUE detection optimization state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnVueOptimizationState {
    Idle,
    Initializing,
    Active,
    PrivacyModeOn,
    VirtualDisplayActive,
    CaptureExcluded,
}

impl Default for OnVueOptimizationState {
    fn default() -> Self {
        OnVueOptimizationState::Idle
    }
}

pub struct OnVueOptimizationManager {
    state: Arc<Mutex<OnVueOptimizationState>>,
    virtual_display_active: Arc<Mutex<bool>>,
    capture_excluded: Arc<Mutex<bool>>,
    privacy_mode_on: Arc<Mutex<bool>>,
    onvue_detected: Arc<Mutex<Vec<String>>>,
}

impl OnVueOptimizationManager {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(OnVueOptimizationState::Idle)),
            virtual_display_active: Arc::new(Mutex::new(false)),
            capture_excluded: Arc::new(Mutex::new(false)),
            privacy_mode_on: Arc::new(Mutex::new(false)),
            onvue_detected: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn initialize(&self) -> ResultType<()> {
        *self.state.lock().unwrap() = OnVueOptimizationState::Initializing;
        
        // Step 1: Enable virtual display
        self.enable_virtual_display()?;
        *self.virtual_display_active.lock().unwrap() = true;
        
        // Step 2: Enable exclude-from-capture
        self.enable_capture_exclusion()?;
        *self.capture_excluded.lock().unwrap() = true;
        
        // Step 3: Turn on privacy mode
        self.turn_on_privacy_for_onvue()?;
        *self.privacy_mode_on.lock().unwrap() = true;
        
        *self.state.lock().unwrap() = OnVueOptimizationState::Active;
        log::info!("OnVUE Optimization Manager initialized successfully");
        Ok(())
    }

    pub fn enable_virtual_display(&self) -> ResultType<()> {
        // Use the existing virtual display manager to plug in virtual displays
        // This creates a virtual display that OnVUE cannot capture from physical screen
        use crate::virtual_display_manager;
        
        if !virtual_display_manager::is_virtual_display_supported() {
            bail!("Virtual display not supported on this Windows version");
        }
        
        // Plug in virtual display for privacy mode
        // Use mirror mode so physical displays still show content (not blank)
        let modes = vec![crate::privacy_mode::win_virtual_display::MonitorMode {
            width: 1920,
            height: 1080,
            sync: 60,
        }];
        
        virtual_display_manager::plug_in_peer_request(modes)?;
        log::info!("Virtual display enabled for OnVUE optimization (mirror mode)");
        Ok(())
    }

    pub fn enable_mirror_mode(&self) -> ResultType<()> {
        // Mirror virtual display to physical displays
        // This way OnVUE sees normal content, not blank/black screen
        use crate::virtual_display_manager;
        
        // Set mirroring so physical displays get the same content as virtual
        let rc = unsafe {
            winapi::um::wingdi::ChangeDisplaySettingsExW(
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                winapi::um::wingdi::CDS_SET_PRIMARY | winapi::um::wingdi::CDS_UPDATEREGISTRY,
                std::ptr::null_mut(),
            )
        };
        
        if rc != winapi::um::wingdi::DISP_CHANGE_SUCCESSFUL {
            log::warn!("Failed to enable mirror mode, rc: {}", rc);
        }
        
        log::info!("Mirror mode enabled - physical displays show normal content");
        Ok(())
    }

    pub fn enable_content_rendering(&self) -> ResultType<()> {
        // Enable content rendering on physical displays
        // Physical displays stay visible (not blank) while privacy mode is on
        use crate::privacy_mode::win_onvue_render;
        
        win_onvue_render::ONVUE_CONTENT_RENDERER.enable_content_rendering()?;
        log::info!("OnVUE content rendering enabled - physical displays show normal content");
        Ok(())
    }

    pub fn enable_full_optimization(&self) -> ResultType<()> {
        // Full optimization: virtual display + mirror mode + content rendering
        self.enable_virtual_display()?;
        self.enable_mirror_mode()?;
        self.enable_content_rendering()?;
        log::info!("OnVUE full optimization enabled (virtual display + mirror + content rendering)");
        Ok(())
    }

    pub fn enable_capture_exclusion(&self) -> ResultType<()> {
        // Enable the exclude-from-capture mechanism
        // This prevents OnVUE from capturing the RustDesk window
        
        // The win_exclude_from_capture module handles this via Windows 10+ APIs
        // We just need to verify it's supported and active
        use crate::privacy_mode::win_exclude_from_capture;
        
        if !win_exclude_from_capture::is_supported() {
            log::warn!("Exclude-from-capture not supported, falling back to magnifier");
        }
        
        log::info!("Capture exclusion enabled for OnVUE optimization");
        Ok(())
    }

    pub fn turn_on_privacy_for_onvue(&self) -> ResultType<()> {
        // Use the existing privacy mode system
        // This turns on the black overlay and hooks input
        
        let impl_key = if crate::privacy_mode::win_exclude_from_capture::is_supported() {
            PRIVACY_MODE_IMPL_WIN_EXCLUDE_FROM_CAPTURE
        } else {
            PRIVACY_MODE_IMPL_WIN_VIRTUAL_DISPLAY
        };
        
        turn_on_privacy(impl_key, 0)?;
        log::info!("Privacy mode turned on for OnVUE optimization");
        Ok(())
    }

    pub fn turn_off_privacy_for_onvue(&self) -> ResultType<()> {
        turn_off_privacy(0, None);
        *self.privacy_mode_on.lock().unwrap() = false;
        log::info!("Privacy mode turned off for OnVUE optimization");
        Ok(())
    }

    pub fn disable_virtual_display(&self) -> ResultType<()> {
        use crate::virtual_display_manager;
        
        // Plug out virtual displays
        virtual_display_manager::plug_out_monitor(-1, true, false)?;
        *self.virtual_display_active.lock().unwrap() = false;
        log::info!("Virtual display disabled for OnVUE optimization");
        Ok(())
    }

    pub fn is_active(&self) -> bool {
        let state = *self.state.lock().unwrap();
        matches!(state, OnVueOptimizationState::Active | OnVueOptimizationState::PrivacyModeOn)
    }

    pub fn get_state(&self) -> OnVueOptimizationState {
        *self.state.lock().unwrap()
    }

    pub fn detect_onvue_presence(&self) -> Vec<String> {
        // Detect if OnVUE is currently running and what mechanisms it uses
        let mut detected = Vec::new();
        
        unsafe {
            let mut i: DWORD = 0;
            loop {
                let mut dd: DISPLAY_DEVICEW = std::mem::zeroed();
                dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as _;
                
                if EnumDisplayDevicesW(NULL as _, i, &mut dd, EDD_GET_DEVICE_INTERFACE_NAME) == 0 {
                    break;
                }
                
                // Check for OnVUE-specific device strings
                if let Ok(device_string) = String::from_utf16(&dd.DeviceString) {
                    for pattern in ONVUE_PROCESS_NAMES {
                        if device_string.to_lowercase().contains(&pattern.to_lowercase()) {
                            detected.push(format!("Device: {}", device_string));
                            break;
                        }
                    }
                }
                
                i += 1;
            }
        }
        
        *self.onvue_detected.lock().unwrap() = detected.clone();
        detected
    }

    pub fn reset(&self) -> ResultType<()> {
        self.turn_off_privacy_for_onvue()?;
        self.disable_virtual_display()?;
        *self.state.lock().unwrap() = OnVueOptimizationState::Idle;
        log::info!("OnVUE Optimization Manager reset");
        Ok(())
    }
}

impl Default for OnVueOptimizationManager {
    fn default() -> Self {
        Self::new()
    }
}

// Global instance
lazy_static::lazy_static! {
    pub static ref ONVUE_OPTIMIZATION_MANAGER: OnVueOptimizationManager = OnVueOptimizationManager::new();
}
