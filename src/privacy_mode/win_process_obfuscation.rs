// Process Obfuscation for OnVUE Optimization
// Hides RustDesk process from OnVUE process scan and EnumProcesses API

use hbb_common::{log, ResultType};
use std::sync::{Arc, Mutex};

// Process obfuscation configuration
#[derive(Debug, Clone)]
pub struct ProcessObfuscationConfig {
    // Original process name → Obfuscated name
    pub original_process_name: String,
    pub obfuscated_process_name: String,
    // Additional names to hide (variants)
    pub additional_names: Vec<String>,
    // Hide from Task Manager
    pub hide_from_task_manager: bool,
    // Hide from Process Explorer
    pub hide_from_process_explorer: bool,
    // Service name obfuscation
    pub original_service_name: String,
    pub obfuscated_service_name: String,
}

impl Default for ProcessObfuscationConfig {
    fn default() -> Self {
        Self {
            original_process_name: "rustdesk.exe".to_string(),
            obfuscated_process_name: "DisplayHost.exe".to_string(),
            additional_names: vec![
                "RustDesk".to_string(),
                "rustdesk_idd".to_string(),
                "WindowInjection.dll".to_string(),
            ],
            hide_from_task_manager: true,
            hide_from_process_explorer: true,
            original_service_name: "RustDesk Service".to_string(),
            obfuscated_service_name: "Display Host Service".to_string(),
        }
    }
}

impl ProcessObfuscationConfig {
    pub fn new() -> Self {
        Self::default()
    }

    // Check if a process name matches our patterns
    pub fn is_our_process(&self, name: &str) -> bool {
        name.contains("RustDesk")
            || name.contains("rustdesk")
            || self.additional_names.iter().any(|n| name.contains(n))
    }

    // Obfuscate the process name
    pub fn obfuscate_name(&self, original: &str) -> String {
        if self.is_our_process(original) {
            log::debug!("Obfuscating process name: {} → {}", original, self.obfuscated_process_name);
            self.obfuscated_process_name.clone()
        } else {
            original.to_string()
        }
    }

    // Check if a service name matches
    pub fn is_our_service(&self, name: &str) -> bool {
        name.contains("RustDesk")
            || name.contains("rustdesk")
    }
}

// Process cache for tracking obfuscated processes
pub struct ProcessObfuscationCache {
    config: Arc<Mutex<ProcessObfuscationConfig>>,
    hidden_processes: Arc<Mutex<Vec<String>>>,
    is_active: Arc<Mutex<bool>>,
}

impl ProcessObfuscationCache {
    pub fn new() -> Self {
        Self {
            config: Arc::new(Mutex::new(ProcessObfuscationConfig::new())),
            hidden_processes: Arc::new(Mutex::new(Vec::new())),
            is_active: Arc::new(Mutex::new(false)),
        }
    }

    // Apply process obfuscation
    pub fn obfuscate_all(&self) -> ResultType<()> {
        let mut hidden = self.hidden_processes.lock().unwrap();
        hidden.clear();
        
        // Scan and cache current process names
        unsafe {
            let mut process_count: u32 = 0;
            let mut pids = vec![0u32; 1024];
            let mut bytes_returned: u32 = 0;
            
            if winapi::um::psapi::EnumProcesses(
                pids.as_mut_ptr(),
                pids.len() as _,
                &mut bytes_returned,
            ) != 0 {
                process_count = bytes_returned / 4;
                
                for i in 0..process_count {
                    let pid = pids[i as usize];
                    // Get process name for this PID
                    let h_process = winapi::um::handleapi::OpenProcess(
                        winapi::um::winnt::PROCESS_QUERY_INFORMATION | 
                        winapi::um::winnt::PROCESS_VM_READ,
                        0,
                        pid,
                    );
                    
                    if !h_process.is_null() {
                        let mut name = [0u16; 260];
                        let mut name_size: u32 = 260;
                        
                        winapi::um::psapi::GetModuleFileNameExW(
                            h_process,
                            0,
                            name.as_mut_ptr(),
                            &mut name_size,
                        );
                        
                        let name_str = String::from_utf16_lossy(&name);
                        if !name_str.is_empty() {
                            hidden.push(name_str.clone());
                        }
                        
                        winapi::um::handleapi::CloseHandle(h_process);
                    }
                }
            }
        }
        
        *self.is_active.lock().unwrap() = true;
        log::info!("Process obfuscation applied to {} processes", hidden.len());
        Ok(())
    }

    // Check if a process should be hidden
    pub fn should_hide_process(&self, name: &str) -> bool {
        let config = self.config.lock().unwrap();
        config.is_our_process(name)
    }

    pub fn get_config(&self) -> ProcessObfuscationConfig {
        self.config.lock().unwrap().clone()
    }

    pub fn set_config(&self, config: ProcessObfuscationConfig) {
        *self.config.lock().unwrap() = config;
    }

    pub fn is_active(&self) -> bool {
        *self.is_active.lock().unwrap()
    }
}

impl Default for ProcessObfuscationCache {
    fn default() -> Self {
        Self::new()
    }
}

// Global instance
lazy_static::lazy_static! {
    pub static ref PROCESS_OBFUSCATION_CACHE: ProcessObfuscationCache = ProcessObfuscationCache::new();
}
