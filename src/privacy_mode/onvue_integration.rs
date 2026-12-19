// OnVUE Optimization Integration Module
// Coordinates all optimization mechanisms for comprehensive OnVUE detection enhancement

use hbb_common::{log, ResultType};
use std::sync::{Arc, Mutex};

use super::{
    win_onvue_optimization::OnVueOptimizationManager,
    win_window_exclusion::WindowExclusionManager,
    onvue_config::{OnVueOptimizationConfig, OptimizationMode},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptimizationStatus {
    NotActive,
    Initializing,
    PrivacyModeActive,
    VirtualDisplayActive,
    CaptureExcluded,
    WindowExcluded,
    FullOptimization,
}

impl Default for OptimizationStatus {
    fn default() -> Self {
        OptimizationStatus::NotActive
    }
}

pub struct OnVueOptimizationIntegration {
    status: Arc<Mutex<OptimizationStatus>>,
    optimization_manager: Arc<OnVueOptimizationManager>,
    window_exclusion: Arc<WindowExclusionManager>,
    config: Arc<Mutex<OnVueOptimizationConfig>>,
}

impl OnVueOptimizationIntegration {
    pub fn new() -> Self {
        Self {
            status: Arc::new(Mutex::new(OptimizationStatus::NotActive)),
            optimization_manager: Arc::new(OnVueOptimizationManager::new()),
            window_exclusion: Arc::new(WindowExclusionManager::new()),
            config: Arc::new(Mutex::new(OnVueOptimizationConfig::new())),
        }
    }

    pub fn enable_full_optimization(&self) -> ResultType<()> {
        *self.status.lock().unwrap() = OptimizationStatus::Initializing;
        
        // 1. Enable virtual display
        if self.config.lock().unwrap().enable_virtual_display {
            self.optimization_manager.enable_virtual_display()?;
            log::info!("Virtual display enabled for OnVUE optimization");
        }
        
        // 2. Enable exclude-from-capture
        if self.config.lock().unwrap().enable_exclude_from_capture {
            self.optimization_manager.enable_capture_exclusion()?;
            log::info!("Capture exclusion enabled for OnVUE optimization");
        }
        
        // 3. Turn on privacy mode
        self.optimization_manager.turn_on_privacy_for_onvue()?;
        log::info!("Privacy mode activated for OnVUE optimization");
        
        // 4. Exclude RustDesk window from capture
        if self.config.lock().unwrap().enable_window_exclusion {
            self.window_exclusion.exclude_rustdesk_window()?;
            log::info!("RustDesk window excluded from OnVUE capture");
        }
        
        *self.status.lock().unwrap() = OptimizationStatus::FullOptimization;
        log::info!("OnVUE Full Optimization enabled successfully");
        Ok(())
    }

    pub fn disable_full_optimization(&self) -> ResultType<()> {
        self.optimization_manager.turn_off_privacy_for_onvue()?;
        self.optimization_manager.disable_virtual_display()?;
        log::info!("OnVUE Full Optimization disabled");
        *self.status.lock().unwrap() = OptimizationStatus::NotActive;
        Ok(())
    }

    pub fn get_status(&self) -> OptimizationStatus {
        *self.status.lock().unwrap()
    }

    pub fn is_active(&self) -> bool {
        matches!(
            *self.status.lock().unwrap(),
            OptimizationStatus::PrivacyModeActive
                | OptimizationStatus::VirtualDisplayActive
                | OptimizationStatus::CaptureExcluded
                | OptimizationStatus::WindowExcluded
                | OptimizationStatus::FullOptimization
        )
    }

    pub fn update_config(&self, config: OnVueOptimizationConfig) {
        *self.config.lock().unwrap() = config;
    }

    pub fn get_config(&self) -> OnVueOptimizationConfig {
        self.config.lock().unwrap().clone()
    }

    pub fn toggle_privacy_mode(&self) -> ResultType<()> {
        if self.is_active() {
            self.disable_full_optimization()?;
        } else {
            self.enable_full_optimization()?;
        }
        Ok(())
    }
}

impl Default for OnVueOptimizationIntegration {
    fn default() -> Self {
        Self::new()
    }
}

// Global instance
lazy_static::lazy_static! {
    pub static ref ONVUE_OPTIMIZATION_INTEGRATION: OnVueOptimizationIntegration = 
        OnVueOptimizationIntegration::new();
}
