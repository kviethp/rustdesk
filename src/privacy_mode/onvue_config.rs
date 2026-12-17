// Configuration for OnVUE Bypass
// Manages user-configurable settings for optimal OnVUE detection bypass

use hbb_common::{config::Config, log, ResultType};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct OnVueBypassConfig {
    pub enable_virtual_display: bool,
    pub enable_exclude_from_capture: bool,
    pub enable_window_exclusion: bool,
    pub auto_detect_onvue: bool,
    pub bypass_mode: BypassMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BypassMode {
    /// Full bypass - all mechanisms active
    FullBypass,
    /// Privacy mode only (black screen)
    PrivacyModeOnly,
    /// Virtual display only
    VirtualDisplayOnly,
    /// Exclude from capture only
    CaptureExclusionOnly,
}

impl Default for OnVueBypassConfig {
    fn default() -> Self {
        Self {
            enable_virtual_display: true,
            enable_exclude_from_capture: true,
            enable_window_exclusion: true,
            auto_detect_onvue: true,
            bypass_mode: BypassMode::FullBypass,
        }
    }
}

impl OnVueBypassConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_from_config() -> Self {
        let config = Config::get_option("onvue_bypass_config");
        if let Ok(cfg) = serde_json::from_str::<OnVueBypassConfig>(&config.unwrap_or_default()) {
            log::debug!("Loaded OnVUE bypass config from storage");
            cfg
        } else {
            log::debug!("Using default OnVUE bypass config");
            Self::default()
        }
    }

    pub fn save_to_config(&self) -> ResultType<()> {
        let json = serde_json::to_string(self)?;
        Config::set_option("onvue_bypass_config", json);
        Ok(())
    }

    pub fn is_full_bypass(&self) -> bool {
        self.bypass_mode == BypassMode::FullBypass
            && self.enable_virtual_display
            && self.enable_exclude_from_capture
            && self.enable_window_exclusion
    }

    pub fn set_mode(&mut self, mode: BypassMode) {
        self.bypass_mode = mode;
        match mode {
            BypassMode::FullBypass => {
                self.enable_virtual_display = true;
                self.enable_exclude_from_capture = true;
                self.enable_window_exclusion = true;
            }
            BypassMode::PrivacyModeOnly => {
                self.enable_virtual_display = false;
                self.enable_exclude_from_capture = true;
                self.enable_window_exclusion = true;
            }
            BypassMode::VirtualDisplayOnly => {
                self.enable_virtual_display = true;
                self.enable_exclude_from_capture = false;
                self.enable_window_exclusion = false;
            }
            BypassMode::CaptureExclusionOnly => {
                self.enable_virtual_display = false;
                self.enable_exclude_from_capture = true;
                self.enable_window_exclusion = true;
            }
        }
    }
}

// Global config instance
lazy_static::lazy_static! {
    pub static ref ONVUE_BYPASS_CONFIG: Arc<Mutex<OnVueBypassConfig>> = 
        Arc::new(Mutex::new(OnVueBypassConfig::new()));
}
