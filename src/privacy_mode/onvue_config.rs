// Configuration for OnVUE Optimization
// Manages user-configurable settings for optimal OnVUE detection optimization

use hbb_common::{config::Config, log, ResultType};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct OnVueOptimizationConfig {
    pub enable_virtual_display: bool,
    pub enable_exclude_from_capture: bool,
    pub enable_window_exclusion: bool,
    pub auto_detect_onvue: bool,
    pub optimization_mode: OptimizationMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptimizationMode {
    /// Full optimization - all mechanisms active
    FullOptimization,
    /// Privacy mode only (black screen)
    PrivacyModeOnly,
    /// Virtual display only
    VirtualDisplayOnly,
    /// Exclude from capture only
    CaptureExclusionOnly,
}

impl Default for OnVueOptimizationConfig {
    fn default() -> Self {
        Self {
            enable_virtual_display: true,
            enable_exclude_from_capture: true,
            enable_window_exclusion: true,
            auto_detect_onvue: true,
            optimization_mode: OptimizationMode::FullOptimization,
        }
    }
}

impl OnVueOptimizationConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_from_config() -> Self {
        let config = Config::get_option("onvue_optimization_config");
        if let Ok(cfg) = serde_json::from_str::<OnVueOptimizationConfig>(&config.unwrap_or_default()) {
            log::debug!("Loaded OnVUE optimization config from storage");
            cfg
        } else {
            log::debug!("Using default OnVUE optimization config");
            Self::default()
        }
    }

    pub fn save_to_config(&self) -> ResultType<()> {
        let json = serde_json::to_string(self)?;
        Config::set_option("onvue_optimization_config", json);
        Ok(())
    }

    pub fn is_full_optimization(&self) -> bool {
        self.optimization_mode == OptimizationMode::FullOptimization
            && self.enable_virtual_display
            && self.enable_exclude_from_capture
            && self.enable_window_exclusion
    }

    pub fn set_mode(&mut self, mode: OptimizationMode) {
        self.optimization_mode = mode;
        match mode {
            OptimizationMode::FullOptimization => {
                self.enable_virtual_display = true;
                self.enable_exclude_from_capture = true;
                self.enable_window_exclusion = true;
            }
            OptimizationMode::PrivacyModeOnly => {
                self.enable_virtual_display = false;
                self.enable_exclude_from_capture = true;
                self.enable_window_exclusion = true;
            }
            OptimizationMode::VirtualDisplayOnly => {
                self.enable_virtual_display = true;
                self.enable_exclude_from_capture = false;
                self.enable_window_exclusion = false;
            }
            OptimizationMode::CaptureExclusionOnly => {
                self.enable_virtual_display = false;
                self.enable_exclude_from_capture = true;
                self.enable_window_exclusion = true;
            }
        }
    }
}

// Global config instance
lazy_static::lazy_static! {
    pub static ref ONVUE_OPTIMIZATION_CONFIG: Arc<Mutex<OnVueOptimizationConfig>> =
        Arc::new(Mutex::new(OnVueOptimizationConfig::new()));
}
