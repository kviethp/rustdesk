// OnVUE Bypass Test Module
// Provides verification and testing capabilities for the bypass system

use hbb_common::{log, ResultType};
use std::sync::{Arc, Mutex};

use super::{
    onvue_integration::{OnVueBypassIntegration, BypassStatus},
    onvue_config::OnVueBypassConfig,
    win_onvue_bypass::OnVueBypassManager,
    win_window_exclusion::WindowExclusionManager,
};

#[derive(Debug, Clone)]
pub struct TestResult {
    pub name: String,
    pub passed: bool,
    pub message: String,
}

impl TestResult {
    fn pass(name: &str, message: &str) -> Self {
        Self {
            name: name.to_string(),
            passed: true,
            message: message.to_string(),
        }
    }

    fn fail(name: &str, message: &str) -> Self {
        Self {
            name: name.to_string(),
            passed: false,
            message: message.to_string(),
        }
    }
}

pub struct OnVueBypassTester {
    integration: Arc<OnVueBypassIntegration>,
    bypass_manager: Arc<OnVueBypassManager>,
    window_exclusion: Arc<WindowExclusionManager>,
}

impl OnVueBypassTester {
    pub fn new() -> Self {
        Self {
            integration: Arc::new(OnVueBypassIntegration::new()),
            bypass_manager: Arc::new(OnVueBypassManager::new()),
            window_exclusion: Arc::new(WindowExclusionManager::new()),
        }
    }

    pub fn run_all_tests(&self) -> Vec<TestResult> {
        let mut results = Vec::new();
        
        results.push(self.test_virtual_display());
        results.push(self.test_capture_exclusion());
        results.push(self.test_privacy_mode());
        results.push(self.test_window_exclusion());
        results.push(self.test_full_bypass());
        results.push(self.test_config_loading());
        
        for r in &results {
            let status = if r.passed { "PASS" } else { "FAIL" };
            log::info!("[{}] {} - {}", status, r.name, r.message);
        }
        
        results
    }

    fn test_virtual_display(&self) -> TestResult {
        match self.bypass_manager.enable_virtual_display() {
            Ok(_) => TestResult::pass("Virtual Display", "Virtual display enabled successfully"),
            Err(e) => TestResult::fail("Virtual Display", &format!("Failed: {}", e)),
        }
    }

    fn test_capture_exclusion(&self) -> TestResult {
        match self.bypass_manager.enable_capture_exclusion() {
            Ok(_) => TestResult::pass("Capture Exclusion", "Capture exclusion enabled successfully"),
            Err(e) => TestResult::fail("Capture Exclusion", &format!("Failed: {}", e)),
        }
    }

    fn test_privacy_mode(&self) -> TestResult {
        match self.bypass_manager.turn_on_privacy_for_onvue() {
            Ok(_) => TestResult::pass("Privacy Mode", "Privacy mode turned on successfully"),
            Err(e) => TestResult::fail("Privacy Mode", &format!("Failed: {}", e)),
        }
    }

    fn test_window_exclusion(&self) -> TestResult {
        match self.window_exclusion.exclude_rustdesk_window() {
            Ok(_) => TestResult::pass("Window Exclusion", "RustDesk window excluded successfully"),
            Err(e) => TestResult::fail("Window Exclusion", &format!("Failed: {}", e)),
        }
    }

    fn test_full_bypass(&self) -> TestResult {
        match self.integration.enable_full_bypass() {
            Ok(_) => {
                let status = self.integration.get_status();
                if matches!(status, BypassStatus::FullBypass) {
                    TestResult::pass("Full Bypass", "All bypass mechanisms active")
                } else {
                    TestResult::fail("Full Bypass", &format!("Unexpected status: {:?}", status))
                }
            }
            Err(e) => TestResult::fail("Full Bypass", &format!("Failed: {}", e)),
        }
    }

    fn test_config_loading(&self) -> TestResult {
        let config = self.integration.get_config();
        if config.enable_virtual_display && config.enable_exclude_from_capture {
            TestResult::pass("Config Loading", "Configuration loaded correctly")
        } else {
            TestResult::fail("Config Loading", "Configuration mismatch")
        }
    }

    pub fn get_summary(&self) -> String {
        let status = self.integration.get_status();
        format!("OnVUE Bypass Status: {:?}\nActive: {}", status, self.integration.is_active())
    }
}

impl Default for OnVueBypassTester {
    fn default() -> Self {
        Self::new()
    }
}
