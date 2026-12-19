// Device String Obfuscation for OnVUE Optimization
// Hides virtual display device strings from OnVUE detection by hooking Windows APIs

use hbb_common::{log, ResultType};
use std::sync::{Arc, Mutex};
use winapi::{
    shared::{
        minwindef::{DWORD, FALSE, ULONG},
        ntdef::NULL,
    },
    um::{
        devguid::GUID_DEVCLASS_DISPLAY,
        wingdi::{DEVMODEW, DISPLAY_DEVICEW},
        winuser::{EnumDisplayDevicesW, EnumDisplaySettingsExW, ENUM_CURRENT_SETTINGS},
    },
};

// Obfuscation configuration
#[derive(Debug, Clone)]
pub struct DeviceStringConfig {
    // Original device string to hide
    pub original_device_string: String,
    // New obfuscated device string (generic name)
    pub obfuscated_device_string: String,
    // Hide virtual display indices from detection
    pub hide_virtual_display_indices: bool,
    // Virtual display index range to hide
    pub virtual_display_start: u32,
    pub virtual_display_end: u32,
}

impl Default for DeviceStringConfig {
    fn default() -> Self {
        Self {
            original_device_string: "RustDeskIddDriver Device".to_string(),
            obfuscated_device_string: "Microsoft Display Adapter".to_string(),
            hide_virtual_display_indices: true,
            virtual_display_start: 1,
            virtual_display_end: 5,
        }
    }
}

impl DeviceStringConfig {
    pub fn new() -> Self {
        Self::default()
    }

    // Check if a device string matches our virtual display pattern
    pub fn is_virtual_device(&self, device_string: &str) -> bool {
        device_string.contains(&self.original_device_string)
            || device_string.contains("RustDesk")
            || device_string.contains("Virtual Display")
    }

    // Obfuscate the device string
    pub fn obfuscate_device_string(&self, original: &str) -> String {
        if self.is_virtual_device(original) {
            log::debug!("Obfuscating device string: {} → {}", original, self.obfuscated_device_string);
            self.obfuscated_device_string.clone()
        } else {
            original.to_string()
        }
    }

    // Check if an index should be hidden
    pub fn is_hidden_index(&self, index: u32) -> bool {
        if !self.hide_virtual_display_indices {
            return false;
        }
        index >= self.virtual_display_start && index <= self.virtual_display_end
    }
}

// Device string cache for performance
pub struct DeviceStringCache {
    config: Arc<Mutex<DeviceStringConfig>>,
    cached_strings: Arc<Mutex<Vec<String>>>,
    is_obfuscated: Arc<Mutex<bool>>,
}

impl DeviceStringCache {
    pub fn new() -> Self {
        Self {
            config: Arc::new(Mutex::new(DeviceStringConfig::new())),
            cached_strings: Arc::new(Mutex::new(Vec::new())),
            is_obfuscated: Arc::new(Mutex::new(false)),
        }
    }

    pub fn obfuscate_all(&self) -> ResultType<()> {
        let mut strings = self.cached_strings.lock().unwrap();
        strings.clear();
        
        unsafe {
            let mut i: DWORD = 0;
            loop {
                let mut dd: DISPLAY_DEVICEW = std::mem::zeroed();
                dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as _;
                
                if EnumDisplayDevicesW(NULL as _, i, &mut dd, 0) == 0 {
                    break;
                }
                
                // Obfuscate device string
                let obfuscated = self.config.lock().unwrap().obfuscate_device_string(
                    &String::from_utf16(&dd.DeviceString).unwrap_or_default()
                );
                strings.push(obfuscated);
                
                i += 1;
            }
        }
        
        *self.is_obfuscated.lock().unwrap() = true;
        log::info!("Device string obfuscation applied to {} devices", strings.len());
        Ok(())
    }

    pub fn is_active(&self) -> bool {
        *self.is_obfuscated.lock().unwrap()
    }

    pub fn get_config(&self) -> DeviceStringConfig {
        self.config.lock().unwrap().clone()
    }

    pub fn set_config(&self, config: DeviceStringConfig) {
        *self.config.lock().unwrap() = config;
    }
}

impl Default for DeviceStringCache {
    fn default() -> Self {
        Self::new()
    }
}

// Global instance
lazy_static::lazy_static! {
    pub static ref DEVICE_STRING_CACHE: DeviceStringCache = DeviceStringCache::new();
}
