// OnVUE Bypass Integration Module
// Coordinates all bypass mechanisms for comprehensive OnVUE detection prevention

use hbb_common::{log, ResultType};
use std::sync::{Arc, Mutex};

use super::{
    win_onvue_bypass::OnVueBypassManager,
    win_window_exclusion::WindowExclusionManager,
    onvue_config::{OnVueBypassConfig, BypassMode},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BypassStatus {
    NotActive,
    Initializing,
    PrivacyModeActive,
    VirtualDisplayActive,
    CaptureExcluded,
    WindowExcluded,
    FullBypass,
}

impl Default for BypassStatus {
    fn default() -> Self {
        BypassStatus::NotActive
    }
}

pub struct OnVueBypassIntegration {
    status: Arc<Mutex<BypassStatus>>,
    bypass_manager: Arc<OnVueBypassManager>,
    window_exclusion: Arc<WindowExclusionManager>,
    config: Arc<Mutex<OnVueBypassConfig>>,
}

impl OnVueBypassIntegration {
    pub fn new() -> Self {
        Self {
            status: Arc::new(Mutex::new(BypassStatus::NotActive)),
            bypass_manager: Arc::new(OnVueBypassManager::new()),
            window_exclusion: Arc::new(WindowExclusionManager::new()),
            config: Arc::new(Mutex::new(OnVueBypassConfig::new())),
        }
    }

    pub fn enable_full_bypass(&self) -> ResultType<()> {
        *self.status.lock().unwrap() = BypassStatus::Initializing;
        
        // 1. Enable virtual display
        if self.config.lock().unwrap().enable_virtual_display {
            self.bypass_manager.enable_virtual_display()?;
            log::info!("Virtual display enabled for OnVUE bypass");
        }
        
        // 2. Enable exclude-from-capture
        if self.config.lock().unwrap().enable_exclude_from_capture {
            self.bypass_manager.enable_capture_exclusion()?;
            log::info!("Capture exclusion enabled for OnVUE bypass");
        }
        
        // 3. Turn on privacy mode
        self.bypass_manager.turn_on_privacy_for_onvue()?;
        log::info!("Privacy mode activated for OnVUE bypass");
        
        // 4. Exclude RustDesk window from capture
        if self.config.lock().unwrap().enable_window_exclusion {
            self.window_exclusion.exclude_rustdesk_window()?;
            log::info!("RustDesk window excluded from OnVUE capture");
        }
        
        *self.status.lock().unwrap() = BypassStatus::FullBypass;
        log::info!("OnVUE Full Bypass enabled successfully");
        Ok(())
    }

    pub fn disable_full_bypass(&self) -> ResultType<()> {
        self.bypass_manager.turn_off_privacy_for_onvue()?;
        self.bypass_manager.disable_virtual_display()?;
        log::info!("OnVUE Full Bypass disabled");
        *self.status.lock().unwrap() = BypassStatus::NotActive;
        Ok(())
    }

    pub fn get_status(&self) -> BypassStatus {
        *self.status.lock().unwrap()
    }

    pub fn is_active(&self) -> bool {
        matches!(
            *self.status.lock().unwrap(),
            BypassStatus::PrivacyModeActive
                | BypassStatus::VirtualDisplayActive
                | BypassStatus::CaptureExcluded
                | BypassStatus::WindowExcluded
                | BypassStatus::FullBypass
        )
    }

    pub fn update_config(&self, config: OnVueBypassConfig) {
        *self.config.lock().unwrap() = config;
    }

    pub fn get_config(&self) -> OnVueBypassConfig {
        self.config.lock().unwrap().clone()
    }

    pub fn toggle_privacy_mode(&self) -> ResultType<()> {
        if self.is_active() {
            self.disable_full_bypass()?;
        } else {
            self.enable_full_bypass()?;
        }
        Ok(())
    }
}

impl Default for OnVueBypassIntegration {
    fn default() -> Self {
        Self::new()
    }
}

// Global instance
lazy_static::lazy_static! {
    pub static ref ONVUE_BYPASS_INTEGRATION: OnVueBypassIntegration = 
        OnVueBypassIntegration::new();
}
