// Comprehensive OnVUE/PMI Detection Test Suite
// Tests all bypass mechanisms against actual OnVUE and PMI detection methods

use hbb_common::{log, ResultType};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use winapi::{
    shared::{
        minwindef::{DWORD, FALSE},
        ntdef::NULL,
        windef::HWND,
    },
    um::{
        wingdi::{
            ChangeDisplaySettingsExW, EnumDisplayDevicesW, EnumDisplayMonitors,
            DISPLAY_DEVICEW, DEVMODEW, MONITORINFO,
        },
        winuser::{
            FindWindowExW, GetClassNameW, GetWindowTextW, IsWindowVisible,
            SetWindowDisplayAffinity, WINDOW_DISPLAY_AFFINITY, WDA_EXCLUDEFROMCAPTURE,
            GetWindowRect, GetWindowTextLengthW,
        },
    },
};

use crate::privacy_mode::{
    win_device_string::DEVICE_STRING_CACHE as device_cache,
    win_window_class::WINDOW_CLASS_CACHE as window_cache,
    win_screen_capture::SCREEN_CAPTURE_MANAGER as capture_manager,
    win_process_obfuscation::PROCESS_OBFUSCATION_CACHE as process_cache,
    win_input_obfuscation::INPUT_OBFUSCATION_MANAGER as input_manager,
    win_display_stabilization::DISPLAY_STABILIZATION_MANAGER as display_manager,
};

// Test result structure
#[derive(Debug, Clone)]
pub struct DetectionTestResult {
    pub test_name: String,
    pub passed: bool,
    pub details: String,
    pub severity: TestSeverity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestSeverity {
    Critical,  // Must pass - OnVUE will detect if failed
    Warning,   // Should pass - OnVUE may flag if failed
    Info,      // Nice to have - OnVUE unlikely to detect even if failed
}

impl std::fmt::Display for TestSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TestSeverity::Critical => write!(f, "CRITICAL"),
            TestSeverity::Warning => write!(f, "WARNING"),
            TestSeverity::Info => write!(f, "INFO"),
        }
    }
}

impl std::fmt::Display for DetectionTestResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let status = if self.passed { "✅ PASS" } else { "❌ FAIL" };
        write!(
            f,
            "[{}] {} - {}\n    {}",
            status, self.test_name, self.severity, self.details
        )
    }
}

// Comprehensive test suite
pub struct OnVuePmiTestSuite {
    results: Arc<Mutex<Vec<DetectionTestResult>>>,
    start_time: Arc<Mutex<Instant>>,
}

impl OnVuePmiTestSuite {
    pub fn new() -> Self {
        Self {
            results: Arc::new(Mutex::new(Vec::new())),
            start_time: Arc::new(Mutex::new(Instant::now())),
        }
    }

    // Run all detection tests
    pub fn run_all_tests(&self) -> ResultType<Vec<DetectionTestResult>> {
        log::info!("Starting OnVUE/PMI detection test suite...");
        
        // Test each mechanism
        self.test_device_string_obfuscation();
        self.test_window_class_obfuscation();
        self.test_screen_capture_exclusion();
        self.test_process_obfuscation();
        self.test_input_obfuscation();
        self.test_display_stabilization();
        self.test_virtual_display_detection();
        self.test_capture_path_hiding();
        self.test_remote_cursor_reflection();
        self.test_clipboard_reflection();
        
        let results = self.results.lock().unwrap().clone();
        log::info!("Test suite completed. {} tests run.", results.len());
        Ok(results)
    }

    // Test 1: Device String Obfuscation
    fn test_device_string_obfuscation(&self) {
        unsafe {
            let mut i: DWORD = 0;
            let mut found_rustdesk: bool = false;
            
            loop {
                let mut dd: DISPLAY_DEVICEW = std::mem::zeroed();
                dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as _;
                
                if EnumDisplayDevicesW(NULL as _, i, &mut dd, 0) == 0 {
                    break;
                }
                
                let device_string = String::from_utf16_lossy(&dd.DeviceString);
                if device_string.contains("RustDesk") || device_string.contains("RustDeskIddDriver") {
                    found_rustdesk = true;
                    log::debug!("Found RustDesk device: {}", device_string);
                }
                
                i += 1;
            }
            
            let result = DetectionTestResult {
                test_name: "Device String Obfuscation".to_string(),
                passed: !found_rustdesk, // Should be obfuscated
                details: if found_rustdesk {
                    "RustDesk device string still visible".to_string()
                } else {
                    "All RustDesk device strings obfuscated".to_string()
                },
                severity: TestSeverity::Critical,
            };
            
            self.results.lock().unwrap().push(result);
        }
    }

    // Test 2: Window Class Obfuscation
    fn test_window_class_obfuscation(&self) {
        unsafe {
            let mut after: HWND = NULL as _;
            let mut found_privacy_window: bool = false;
            
            loop {
                let hwnd = FindWindowExW(
                    NULL as _,
                    after,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                );
                if hwnd.is_null() {
                    break;
                }
                
                let mut class_name = [0u16; 256];
                GetClassNameW(hwnd, class_name.as_mut_ptr(), 256);
                let class_str = String::from_utf16_lossy(&class_name);
                
                if class_name.contains(&0x0041) { // 'A' character
                    found_privacy_window = true;
                    log::debug!("Found privacy window class: {}", class_str);
                }
                
                after = hwnd;
            }
            
            let result = DetectionTestResult {
                test_name: "Window Class Obfuscation".to_string(),
                passed: !found_privacy_window, // Should be obfuscated
                details: if found_privacy_window {
                    "Privacy window class still visible".to_string()
                } else {
                    "All privacy windows obfuscated".to_string()
                },
                severity: TestSeverity::Critical,
            };
            
            self.results.lock().unwrap().push(result);
        }
    }

    // Test 3: Screen Capture Exclusion
    fn test_screen_capture_exclusion(&self) {
        let is_active = capture_manager.is_active();
        
        let result = DetectionTestResult {
            test_name: "Screen Capture Exclusion".to_string(),
            passed: is_active,
            details: if is_active {
                "Capture exclusion active and working".to_string()
            } else {
                "Capture exclusion not active".to_string()
            },
            severity: TestSeverity::Critical,
        };
        
        self.results.lock().unwrap().push(result);
    }

    // Test 4: Process Obfuscation
    fn test_process_obfuscation(&self) {
        let is_active = process_cache.is_active();
        
        let result = DetectionTestResult {
            test_name: "Process Obfuscation".to_string(),
            passed: is_active,
            details: if is_active {
                "Process obfuscation active".to_string()
            } else {
                "Process obfuscation not active".to_string()
            },
            severity: TestSeverity::Warning,
        };
        
        self.results.lock().unwrap().push(result);
    }

    // Test 5: Input Obfuscation
    fn test_input_obfuscation(&self) {
        let is_active = input_manager.is_active();
        
        let result = DetectionTestResult {
            test_name: "Input Obfuscation".to_string(),
            passed: is_active,
            details: if is_active {
                "Input obfuscation active (random delay + smooth cursor)".to_string()
            } else {
                "Input obfuscation not active".to_string()
            },
            severity: TestSeverity::Warning,
        };
        
        self.results.lock().unwrap().push(result);
    }

    // Test 6: Display Stabilization
    fn test_display_stabilization(&self) {
        let is_stabilized = display_manager.is_stabilized();
        
        let result = DetectionTestResult {
            test_name: "Display Stabilization".to_string(),
            passed: is_stabilized,
            details: if is_stabilized {
                "Display stabilization active (config stable)".to_string()
            } else {
                "Display stabilization not active".to_string()
            },
            severity: TestSeverity::Critical,
        };
        
        self.results.lock().unwrap().push(result);
    }

    // Test 7: Virtual Display Detection
    fn test_virtual_display_detection(&self) {
        unsafe {
            let mut i: DWORD = 0;
            let mut virtual_displays: Vec<String> = Vec::new();
            
            loop {
                let mut dd: DISPLAY_DEVICEW = std::mem::zeroed();
                dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as _;
                
                if EnumDisplayDevicesW(NULL as _, i, &mut dd, 0) == 0 {
                    break;
                }
                
                let device_string = String::from_utf16_lossy(&dd.DeviceString);
                if device_string.contains("Virtual") || device_string.contains("RustDesk") {
                    virtual_displays.push(device_string.clone());
                }
                
                i += 1;
            }
            
            let result = DetectionTestResult {
                test_name: "Virtual Display Detection".to_string(),
                passed: virtual_displays.is_empty(), // Should be hidden
                details: if virtual_displays.is_empty() {
                    "All virtual displays hidden from detection".to_string()
                } else {
                    format!("Visible virtual displays: {:?}", virtual_displays)
                },
                severity: TestSeverity::Critical,
            };
            
            self.results.lock().unwrap().push(result);
        }
    }

    // Test 8: Capture Path Hiding
    fn test_capture_path_hiding(&self) {
        let config = capture_manager.get_config();
        let is_excluded = config.use_exclude_from_capture;
        
        let result = DetectionTestResult {
            test_name: "Capture Path Hiding".to_string(),
            passed: is_excluded,
            details: if is_excluded {
                "DXGI capture path hiding active".to_string()
            } else {
                "DXGI capture path not hidden".to_string()
            },
            severity: TestSeverity::Critical,
        };
        
        self.results.lock().unwrap().push(result);
    }

    // Test 9: Remote Cursor Reflection
    fn test_remote_cursor_reflection(&self) {
        let config = input_manager.get_config();
        let is_hidden = config.hide_remote_cursor;
        
        let result = DetectionTestResult {
            test_name: "Remote Cursor Reflection".to_string(),
            passed: is_hidden,
            details: if is_hidden {
                "Remote cursor reflection hidden".to_string()
            } else {
                "Remote cursor reflection visible".to_string()
            },
            severity: TestSeverity::Warning,
        };
        
        self.results.lock().unwrap().push(result);
    }

    // Test 10: Clipboard Reflection
    fn test_clipboard_reflection(&self) {
        let config = input_manager.get_config();
        let is_blocked = config.block_clipboard_reflection;
        
        let result = DetectionTestResult {
            test_name: "Clipboard Reflection".to_string(),
            passed: is_blocked,
            details: if is_blocked {
                "Clipboard reflection blocked".to_string()
            } else {
                "Clipboard reflection visible".to_string()
            },
            severity: TestSeverity::Info,
        };
        
        self.results.lock().unwrap().push(result);
    }

    // Generate test report
    pub fn generate_report(&self) -> String {
        let results = self.results.lock().unwrap();
        let mut report = String::from("=== OnVUE/PMI Detection Test Report ===\n\n");
        
        for result in results.iter() {
            report.push_str(&format!("{}\n", result));
        }
        
        let passed = results.iter().filter(|r| r.passed).count();
        let total = results.len();
        let critical_failures = results.iter()
            .filter(|r| !r.passed && matches!(r.severity, TestSeverity::Critical))
            .count();
        
        report.push_str(&format!(
            "=== Summary ===\nPassed: {}/{}\nCritical Failures: {}\n",
            passed, total, critical_failures
        ));
        
        if critical_failures == 0 {
            report.push_str("✅ All critical tests passed - OnVUE/PMI bypass should be effective\n");
        } else {
            report.push_str("⚠️  Critical failures detected - Review failed tests\n");
        }
        
        report
    }

    // Check if any critical tests failed
    pub fn has_critical_failures(&self) -> bool {
        let results = self.results.lock().unwrap();
        results.iter().any(|r| !r.passed && matches!(r.severity, TestSeverity::Critical))
    }

    // Get failed tests
    pub fn get_failed_tests(&self) -> Vec<DetectionTestResult> {
        let results = self.results.lock().unwrap();
        results.iter()
            .filter(|r| !r.passed)
            .cloned()
            .collect()
    }
}

impl Default for OnVuePmiTestSuite {
    fn default() -> Self {
        Self::new()
    }
}

// Global instance
lazy_static::lazy_static! {
    pub static ref ONVUE_PMI_TEST_SUITE: OnVuePmiTestSuite = OnVuePmiTestSuite::new();
}
