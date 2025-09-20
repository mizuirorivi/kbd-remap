use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[cfg(windows)]
use std::{
    ffi::{OsStr, OsString},
    os::windows::ffi::OsStrExt,
};

#[cfg(windows)]
use windows:: {
    core::PCWSTR,
    Win32::{
        Devices::HumanInterfaceDevice::*,
        Foundation::*,
        Storage::FileSystem::*,
        UI::Input::KeyboardAndMouse::*,
    },
};

/// Physical keyboard layout types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PhysicalLayoutKind {
    Ansi,    // US ANSI layout
    Iso,     // ISO international layout  
    Jis,     // Japanese JIS layout
    Unknown, // Cannot determine
}

/// Layout detection result with confidence and evidence
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutDetection {
    pub kind: PhysicalLayoutKind,
    pub confidence: f32,
    pub evidence: Vec<String>,
    pub method: String,
}

/// Extended keyboard information with physical layout detection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedKeyboard {
    pub id: String,
    pub name: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub device_path: Option<String>,
    pub layout_detection: Option<LayoutDetection>,
}

impl DetectedKeyboard {
    pub fn new(id: String, name: String, vendor_id: u16, product_id: u16) -> Self {
        Self {
            id,
            name,
            vendor_id,
            product_id,
            device_path: None,
            layout_detection: None,
        }
    }

    /// Detect physical layout using multi-level fallback approach
    pub fn detect_physical_layout(&mut self) -> Result<()> {
        // Level 3: HID descriptor usage enumeration (main method)
        if let Some(detection) = self.try_level3_hid_usage_scan()? {
            self.layout_detection = Some(detection);
            return Ok(());
        }

        // Level 1: Heuristics based on name and vendor
        if let Some(detection) = self.try_level1_heuristics()? {
            self.layout_detection = Some(detection);
            return Ok(());
        }

        // Level 0: OS logical layout (last resort)
        if let Some(detection) = self.try_level0_os_logical_layout()? {
            self.layout_detection = Some(detection);
            return Ok(());
        }

        // If all methods fail
        self.layout_detection = Some(LayoutDetection {
            kind: PhysicalLayoutKind::Unknown,
            confidence: 0.0,
            evidence: vec!["All detection methods failed".to_string()],
            method: "Fallback".to_string(),
        });

        Ok(())
    }

    /// Level 3: HID descriptor usage enumeration (main detection method)
    #[cfg(windows)]
    fn try_level3_hid_usage_scan(&self) -> Result<Option<LayoutDetection>> {
        if let Some(path_str) = &self.device_path {
            let path = OsString::from(path_str);
            if let Ok(usages) = collect_keyboard_usages(&path) {
                if !usages.is_empty() {
                    let detection = analyze_usages_for_layout(&usages);
                    if detection.confidence > 0.6 {
                        return Ok(Some(detection));
                    }
                }
            }
        }
        
        Ok(None)
    }

    #[cfg(not(windows))]
    fn try_level3_hid_usage_scan(&self) -> Result<Option<LayoutDetection>> {
        Ok(None)
    }

    /// Level 1: Heuristics based on name and vendor
    #[cfg(windows)]
    fn try_level1_heuristics(&self) -> Result<Option<LayoutDetection>> {
        let mut evidence = Vec::new();
        let mut confidence = 0.4f32;
        evidence.push("Heuristic analysis based on name/vendor".to_string());
        
        let mut layout_kind = PhysicalLayoutKind::Ansi;

        if self.name.to_lowercase().contains("jis") || self.name.to_lowercase().contains("jp") {
            evidence.push("Product name suggests JIS".to_string());
            confidence += 0.15;
            layout_kind = PhysicalLayoutKind::Jis;
        } else if self.name.to_lowercase().contains("iso") || self.name.to_lowercase().contains("uk") {
            evidence.push("Product name suggests ISO".to_string());
            confidence += 0.15;
            layout_kind = PhysicalLayoutKind::Iso;
        }

        Ok(Some(LayoutDetection {
            kind: layout_kind,
            confidence,
            evidence,
            method: "Name/Vendor Heuristics".to_string(),
        }))
    }

    #[cfg(not(windows))]
    fn try_level1_heuristics(&self) -> Result<Option<LayoutDetection>> {
        Ok(None)
    }

    /// Level 0: OS logical layout detection
    #[cfg(windows)]
    fn try_level0_os_logical_layout(&self) -> Result<Option<LayoutDetection>> {
        unsafe {
            let mut evidence = Vec::new();
            let confidence = 0.2f32;
            
            let layout_handle = GetKeyboardLayout(0);
            let layout_id = layout_handle.0 as u32;
            evidence.push(format!("OS Keyboard Layout ID: 0x{:08X}", layout_id));

            let layout_kind = match layout_id & 0xFFFF {
                0x0411 => PhysicalLayoutKind::Jis,
                0x0809 | 0x0407 | 0x040C | 0x0410 | 0x0413 | 0x041D | 0x0406 | 0x0414 | 0x041F => PhysicalLayoutKind::Iso,
                _ => PhysicalLayoutKind::Ansi,
            };
            evidence.push(format!("Inferred {:?} from OS logical layout", layout_kind));

            Ok(Some(LayoutDetection {
                kind: layout_kind,
                confidence,
                evidence,
                method: "OS Logical Layout".to_string(),
            }))
        }
    }

    #[cfg(not(windows))]
    fn try_level0_os_logical_layout(&self) -> Result<Option<LayoutDetection>> {
        Ok(None)
    }
}


#[cfg(windows)]
fn collect_keyboard_usages(device_path: &OsStr) -> Result<HashSet<(u16, u16)>> {
    unsafe {
        let wide_path: Vec<u16> = device_path.encode_wide().chain(std::iter::once(0)).collect();
        
        let handle = CreateFileW(
            PCWSTR(wide_path.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            HANDLE::default(),
        )?;

        let mut preparsed_data: PHIDP_PREPARSED_DATA = Default::default();
        if !HidD_GetPreparsedData(handle, &mut preparsed_data).as_bool() {
            let err = GetLastError();
            let _ = CloseHandle(handle);
            return Err(anyhow!("HidD_GetPreparsedData failed: {}", err.0));
        }

        let mut caps = HIDP_CAPS::default();
        if HidP_GetCaps(preparsed_data, &mut caps) != HIDP_STATUS_SUCCESS {
            let _ = HidD_FreePreparsedData(preparsed_data);
            let _ = CloseHandle(handle);
            return Err(anyhow!("HidP_GetCaps failed"));
        }

        let mut usages = HashSet::new();
        
        // Collect from ButtonCaps (Input)
        if caps.NumberInputButtonCaps > 0 {
            let mut button_caps_vec = vec![HIDP_BUTTON_CAPS::default(); caps.NumberInputButtonCaps as usize];
            let mut caps_len = caps.NumberInputButtonCaps;

            if HidP_GetButtonCaps(
                HidP_Input,
                button_caps_vec.as_mut_ptr(),
                &mut caps_len,
                preparsed_data,
            ) == HIDP_STATUS_SUCCESS {
                for cap in &button_caps_vec {
                    let page = cap.UsagePage;
                    if cap.IsRange.as_bool() {
                        for usage in cap.Anonymous.Range.UsageMin..=cap.Anonymous.Range.UsageMax {
                            if is_usage_allowed(page, usage) {
                                usages.insert((page, usage));
                            }
                        }
                    } else {
                        let usage = cap.Anonymous.NotRange.Usage;
                        if is_usage_allowed(page, usage) {
                            usages.insert((page, usage));
                        }
                    }
                }
            }
        }

        // Collect from ValueCaps (Input) - for Consumer controls
        if caps.NumberInputValueCaps > 0 {
            let mut value_caps_vec = vec![HIDP_VALUE_CAPS::default(); caps.NumberInputValueCaps as usize];
            let mut caps_len = caps.NumberInputValueCaps;

            if HidP_GetValueCaps(
                HidP_Input,
                value_caps_vec.as_mut_ptr(),
                &mut caps_len,
                preparsed_data,
            ) == HIDP_STATUS_SUCCESS {
                for cap in &value_caps_vec {
                    let page = cap.UsagePage;
                    if cap.IsRange.as_bool() {
                        for usage in cap.Anonymous.Range.UsageMin..=cap.Anonymous.Range.UsageMax {
                            if is_usage_allowed(page, usage) {
                                usages.insert((page, usage));
                            }
                        }
                    } else {
                        let usage = cap.Anonymous.NotRange.Usage;
                        if is_usage_allowed(page, usage) {
                            usages.insert((page, usage));
                        }
                    }
                }
            }
        }

        let _ = HidD_FreePreparsedData(preparsed_data);
        let _ = CloseHandle(handle);
        
        Ok(usages)
    }
}

#[cfg(windows)]
fn analyze_usages_for_layout(usages: &HashSet<(u16, u16)>) -> LayoutDetection {
    let mut evidence = Vec::new();
    let mut iso_score = 0.0f32;
    let mut jis_score = 0.0f32;

    // ISO indicator: Keyboard Non-US \ (usage page 0x07, usage 0x31)
    if usages.contains(&(0x07, 0x31)) {
        evidence.push("ISO Indicator (Non-US ): 0x07, 0x31".to_string());
        iso_score += 0.8;
    }

    // JIS indicators
    let international_keys = [(0x07, 0x87), (0x07, 0x88), (0x07, 0x89), (0x07, 0x8a), (0x07, 0x8b)];
    let lang_keys = [(0x07, 0x90), (0x07, 0x91), (0x07, 0x92), (0x07, 0x93), (0x07, 0x94)];
    let international_count = international_keys.iter().filter(|u| usages.contains(u)).count() as f32;
    let lang_count = lang_keys.iter().filter(|u| usages.contains(u)).count() as f32;
    if international_count >= 3.0 || lang_count >= 2.0 {
        evidence.push(format!("JIS Indicators (intl={}, lang={})", international_count, lang_count));
        jis_score += 0.8;
    }

    // Add all valid usages to evidence (keyboard, consumer, system)
    for (page, usage) in usages {
        // Skip layout indicators for keyboard page that we already processed
        if *page == 0x07 {
            let is_layout_indicator = (*usage == 0x31) || 
                international_keys.contains(&(*page, *usage)) || 
                lang_keys.contains(&(*page, *usage));
            
            if !is_layout_indicator {
                evidence.push(format!("Usage Found: Page=0x{:02X}, ID=0x{:02X}", page, usage));
            }
        } else {
            // For non-keyboard pages, add all valid usages
            evidence.push(format!("Usage Found: Page=0x{:02X}, ID=0x{:02X}", page, usage));
        }
    }

    let (kind, confidence) = if jis_score > 0.7 {
        (PhysicalLayoutKind::Jis, 0.95)
    } else if iso_score > 0.7 {
        (PhysicalLayoutKind::Iso, 0.95)
    } else {
        (PhysicalLayoutKind::Ansi, 0.7)
    };

    LayoutDetection {
        kind,
        confidence,
        evidence,
        method: "HID Usage Analysis".to_string(),
    }
}

/// Detect keyboards with physical layout analysis
pub fn detect_keyboards_with_layout() -> Result<Vec<DetectedKeyboard>> {
    use hidapi::HidApi;
    
    let api = HidApi::new().context("Failed to initialize HID API")?;
    let mut keyboards = Vec::new();
    
    for device in api.device_list() {
        if device.usage_page() == 0x01 && device.usage() == 0x06 {
            let mut keyboard = DetectedKeyboard::new(
                format!("{:04x}:{:04x}", device.vendor_id(), device.product_id()),
                device.product_string().unwrap_or("Unknown Keyboard").to_string(),
                device.vendor_id(),
                device.product_id(),
            );
            
            #[cfg(windows)]
            {
                keyboard.device_path = Some(device.path().to_string_lossy().to_string());
            }
            
            if let Err(e) = keyboard.detect_physical_layout() {
                eprintln!("Warning: Layout detection failed for {}: {:#}", keyboard.name, e);
            }
            
            keyboards.push(keyboard);
        }
    }
    
    Ok(keyboards)
}

/// Filter valid usages by page and ID
fn is_usage_allowed(page: u16, usage: u16) -> bool {
    match page {
        0x07 => is_valid_keyboard_usage(usage),
        0x0C => is_valid_consumer_usage(usage),
        0x01 => is_valid_system_usage(usage),
        // Allow all other pages with basic filtering
        _ => is_valid_generic_usage(page, usage),
    }
}

/// Basic filtering for non-standard usage pages
fn is_valid_generic_usage(page: u16, usage: u16) -> bool {
    // Skip obviously invalid ranges
    #[allow(unused_comparisons)]
    if usage == 0x00 || usage > 0xFFFFu16 { return false; }
    
    // Allow most usage pages but filter out some problematic ones
    match page {
        // Skip some vendor-specific or problematic pages
        0xFF00..=0xFFFF => false, // Vendor-defined pages
        _ => true, // Allow everything else
    }
}

/// Filter valid keyboard usages (0x07 page) to exclude reserved ranges
fn is_valid_keyboard_usage(usage: u16) -> bool {
    match usage {
        // Main keyboard keys: A-Z, 1-0, punctuation, function keys, arrows, etc.
        0x04..=0x73 => true,
        // International keys (INTL1-5 for JIS layout support)
        0x87..=0x8B => true,
        // Language keys (LANG1-5 for JIS layout support)
        0x90..=0x94 => true,
        // Modifier keys (Left/Right Ctrl, Shift, Alt, GUI)
        0xE0..=0xE7 => true,
        // All other ranges are reserved or vendor-specific
        _ => false,
    }
}

/// Filter valid consumer usages (0x0C page) for media controls
fn is_valid_consumer_usage(usage: u16) -> bool {
    match usage {
        0xE2 => true, // Mute
        0xE9 => true, // Volume Up
        0xEA => true, // Volume Down
        0xB5 => true, // Next Track
        0xB6 => true, // Previous Track
        0xB7 => true, // Stop
        0xCD => true, // Play/Pause
        _ => false,
    }
}

/// Filter valid system usages (0x01 page) for power controls
fn is_valid_system_usage(usage: u16) -> bool {
    match usage {
        0x81 => true, // Power
        0x82 => true, // Sleep
        0x83 => true, // Wake
        _ => false,
    }
}
