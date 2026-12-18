// Master Integration Module for OnVUE Bypass
// Coordinates all obfuscation and bypass mechanisms into a unified system

use hbb_common::{log, ResultType};
use std::sync::{Arc, Mutex};

use super::{
    win_device_string::DEVICE_STRING_CACHE as device_cache,
    win_window_class::WINDOW_CLASS_CACHE as window_cache,
    win_screen_capture::SCREEN_CAPTURE_MANAGER as capture_manager,
    win_process_obfuscation::PROCESS_OBFUSCATION_CACHE as process_cache,
    win_input_obfuscation::INPUT_OBFUSCATION_MANAGER as input_manager,
    win_display_stabilization::DISPLAY_STABILIZATION_MANAGER as display_manager,
};

// Complete bypass configuration
#[derive(Debug, Clone)]
pub struct OnVueBypassConfig {
    // Enable/disable each module
    pub device_string_obfuscation: bool,
    pub window_class_obfuscation: bool,
    pub screen_capture_bypass: bool,
    pub process_obfuscation: bool,
    pub input_obfuscation: bool,
    pub display_stabilization: bool,
    pub mirror_mode: bool,
    pub content_rendering: bool,
}

impl Default for OnVueBypassConfig {
    fn default() -> Self {
        Self {
            device_string_obfuscation: true,
            window_class_obfuscation: true,
            screen_capture_bypass: true,
            process_obfuscation: true,
            input_obfuscation: true,
            display_stabilization: true,
            mirror_mode: true,
            content_rendering: true,
        }
    }
}

impl OnVueBypassConfig {
    pub fn new() -> Self {
        Self::default()
    }

    // Check if any module is enabled
    pub fn is_any_enabled(&self) -> bool {
        self.device_string_obfuscation
            || self.window_class_obfuscation
            || self.screen_capture_bypass
            || self.process_obfuscation
            || self.input_obfuscation
            || self.display_stabilization
            || self.mirror_mode
            || self.content_rendering
    }
}

// Master bypass manager
pub struct OnVueBypassManager {
    config: Arc<Mutex<OnVueBypassConfig>>,
    is_active: Arc<Mutex<bool>>,
    is_initialized: Arc<Mutex<bool>>,
}

impl OnVueBypassManager {
    pub fn new() -> Self {
        Self {
            config: Arc::new(Mutex::new(OnVueBypassConfig::new())),
            is_active: Arc::new(Mutex::new(false)),
            is_initialized: Arc::new(Mutex::new(false)),
        }
    }

    // Initialize all bypass modules
    pub fn initialize(&self) -> ResultType<()> {
        log::info!("Initializing OnVUE bypass system...");
        
        let config = self.config.lock().unwrap();
        
        // Initialize each enabled module
        if config.device_string_obfuscation {
            device_cache.obfuscate_all()?;
            log::info!("  ✓ Device string obfuscation initialized");
        }
        
        if config.window_class_obfuscation {
            window_cache.obfuscate_all_windows()?;
            log::info!("  ✓ Window class obfuscation initialized");
        }
        
        if config.screen_capture_bypass {
            capture_manager.exclude_all_windows()?;
            log::info!("  ✓ Screen capture bypass initialized");
        }
        
        if config.process_obfuscation {
            process_cache.obfuscate_all()?;
            log::info!("  ✓ Process obfuscation initialized");
        }
        
        if config.input_obfuscation {
            input_manager.apply_obfuscation()?;
            log::info!("  ✓ Input obfuscation initialized");
        }
        
        if config.display_stabilization {
            display_manager.stabilize_displays()?;
            log::info!("  ✓ Display stabilization initialized");
        }
        
        *self.is_active.lock().unwrap() = true;
        *self.is_initialized.lock().unwrap() = true;
        
        log::info!("OnVUE bypass system fully initialized");
        Ok(())
    }

    // Activate all bypass modules
    pub fn activate(&self) -> ResultType<()> {
        if *self.is_active.lock().unwrap() {
            log::debug!("OnVUE bypass already active");
            return Ok(());
        }
        
        log::info!("Activating OnVUE bypass system...");
        
        // Activate each module
        if self.config.lock().unwrap().device_string_obfuscation {
            device_cache.obfuscate_all()?;
        }
        
        if self.config.lock().unwrap().window_class_obfuscation {
            window_cache.obfuscate_all_windows()?;
        }
        
        if self.config.lock().unwrap().screen_capture_bypass {
            capture_manager.exclude_all_windows()?;
        }
        
        if self.config.lock().unwrap().process_obfuscation {
            process_cache.obfuscate_all()?;
        }
        
        *self.is_active.lock().unwrap() = true;
        log::info!("OnVUE bypass system activated");
        Ok(())
    }

    // Deactivate all bypass modules
    pub fn deactivate(&self) -> ResultType<()> {
        if !*self.is_active.lock().unwrap() {
            log::debug!("OnVUE bypass already inactive");
            return Ok(());
        }
        
        log::info!("Deactivating OnVUE bypass system...");
        
        // Deactivate each module
        capture_manager.remove_exclusions()?;
        
        *self.is_active.lock().unwrap() = false;
        log::info!("OnVUE bypass system deactivated");
        Ok(())
    }

    // Check if the system is active
    pub fn is_active(&self) -> bool {
        *self.is_active.lock().unwrap()
    }

    // Get status report of all modules
    pub fn get_status_report(&self) -> String {
        let config = self.config.lock().unwrap();
        format!(
            "OnVUE Bypass Status:\n\
             Device String Obfuscation: {}\n\
             Window Class Obfuscation: {}\n\
             Screen Capture Bypass: {}\n\
             Process Obfuscation: {}\n\
             Input Obfuscation: {}\n\
             Display Stabilization: {}\n\
             Mirror Mode: {}\n\
             Content Rendering: {}\n\
             Overall Active: {}",
            config.device_string_obfuscation,
            config.window_class_obfuscation,
            config.screen_capture_bypass,
            config.process_obfuscation,
            config.input_obfuscation,
            config.display_stabilization,
            config.mirror_mode,
            config.content_rendering,
            *self.is_active.lock().unwrap(),
        )
    }

    pub fn get_config(&self) -> OnVueBypassConfig {
        self.config.lock().unwrap().clone()
    }

    pub fn set_config(&self, config: OnVueBypassConfig) {
        *self.config.lock().unwrap() = config;
    }
}

impl Default for OnVueBypassManager {
    fn default() -> Self {
        Self::new()
    }
}

// Global instance
lazy_static::lazy_static! {
    pub static ref ONVUE_BYPASS_MANAGER: OnVueBypassManager = OnVueBypassManager::new();
}
