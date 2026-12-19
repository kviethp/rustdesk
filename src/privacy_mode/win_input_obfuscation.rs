// Input Obfuscation for OnVUE Optimization
// Adds random delays and smooth cursor movement to prevent remote input pattern detection

use hbb_common::{log, ResultType};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// Input obfuscation configuration
#[derive(Debug, Clone)]
pub struct InputObfuscationConfig {
    // Random delay range for mouse/keyboard events (milliseconds)
    pub min_delay_ms: u64,
    pub max_delay_ms: u64,
    // Smooth cursor movement threshold
    pub smooth_cursor_threshold: f64,
    // Hide remote cursor visual feedback
    pub hide_remote_cursor: bool,
    // Block clipboard reflection
    pub block_clipboard_reflection: bool,
    // Cursor movement smoothing
    pub cursor_smoothing: bool,
}

impl Default for InputObfuscationConfig {
    fn default() -> Self {
        Self {
            min_delay_ms: 1,
            max_delay_ms: 3,
            smooth_cursor_threshold: 2.0,
            hide_remote_cursor: true,
            block_clipboard_reflection: true,
            cursor_smoothing: true,
        }
    }
}

impl InputObfuscationConfig {
    pub fn new() -> Self {
        Self::default()
    }

    // Generate random delay within configured range
    pub fn get_random_delay(&self) -> Duration {
        let delay_ms = fastrand::u64(self.min_delay_ms..=self.max_delay_ms);
        Duration::from_millis(delay_ms)
    }

    // Check if cursor movement should be smoothed
    pub fn should_smooth_cursor(&self, distance: f64) -> bool {
        self.cursor_smoothing && distance < self.smooth_cursor_threshold
    }
}

// Input obfuscation manager
pub struct InputObfuscationManager {
    config: Arc<Mutex<InputObfuscationConfig>>,
    last_input_time: Arc<Mutex<Instant>>,
    is_active: Arc<Mutex<bool>>,
}

impl InputObfuscationManager {
    pub fn new() -> Self {
        Self {
            config: Arc::new(Mutex::new(InputObfuscationConfig::new())),
            last_input_time: Arc::new(Mutex::new(Instant::now()),),
            is_active: Arc::new(Mutex::new(false)),
        }
    }

    // Apply input obfuscation to mouse/keyboard events
    pub fn apply_obfuscation(&self) -> ResultType<()> {
        let delay = self.config.lock().unwrap().get_random_delay();
        
        std::thread::sleep(delay);
        
        *self.last_input_time.lock().unwrap() = Instant::now();
        *self.is_active.lock().unwrap() = true;
        
        log::debug!("Input obfuscation applied with delay: {:?}", delay);
        Ok(())
    }

    // Smooth cursor movement
    pub fn smooth_cursor_movement(&self, from_x: f64, from_y: f64, to_x: f64, to_y: f64) -> (f64, f64) {
        let config = self.config.lock().unwrap();
        
        if !config.cursor_smoothing {
            return (to_x, to_y);
        }
        
        let distance = ((to_x - from_x).powi(2) + (to_y - from_y).powi(2)).sqrt();
        
        if config.should_smooth_cursor(distance) {
            // Apply smoothing factor
            let smooth_factor = 0.9;
            let smoothed_x = from_x + (to_x - from_x) * smooth_factor;
            let smoothed_y = from_y + (to_y - from_y) * smooth_factor;
            
            log::debug!("Smoothed cursor movement: ({}, {}) → ({}, {})", 
                from_x, from_y, smoothed_x, smoothed_y);
            
            (smoothed_x, smoothed_y)
        } else {
            (to_x, to_y)
        }
    }

    // Block clipboard reflection
    pub fn block_clipboard_reflection(&self) -> ResultType<()> {
        unsafe {
            // Open clipboard and set ownership to prevent reflection
            let result = winapi::um::winuser::OpenClipboard(NULL as _);
            if result != 0 {
                // Clear clipboard contents
                winapi::um::winuser::EmptyClipboard();
                winapi::um::winuser::CloseClipboard();
                
                log::debug!("Clipboard reflection blocked");
            }
        }
        
        Ok(())
    }

    pub fn get_config(&self) -> InputObfuscationConfig {
        self.config.lock().unwrap().clone()
    }

    pub fn set_config(&self, config: InputObfuscationConfig) {
        *self.config.lock().unwrap() = config;
    }

    pub fn is_active(&self) -> bool {
        *self.is_active.lock().unwrap()
    }
}

impl Default for InputObfuscationManager {
    fastrand::use_fastrand;
    
    fn default() -> Self {
        Self::new()
    }
}

// Global instance
lazy_static::lazy_static! {
    pub static ref INPUT_OBFUSCATION_MANAGER: InputObfuscationManager = InputObfuscationManager::new();
}
