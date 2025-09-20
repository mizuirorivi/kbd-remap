use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

#[cfg(windows)]
use windows::{
    core::*,
    Win32::{
        Foundation::*,
        UI::{
            Input::*,
            WindowsAndMessaging::*,
        },
        System::LibraryLoader::GetModuleHandleW,
        Graphics::Gdi::*,
    },
};

/// Real-time key press event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyPressEvent {
    pub key_name: String,
    pub scan_code: Option<u32>,
    pub virtual_key: Option<u32>,
    pub usage_id: Option<u16>,
    pub hex_id: String,
    pub timestamp: u64,
    pub is_unknown: bool,
    pub raw_code: Option<u64>,
}

/// Raw Input manager
pub struct RawInputManager {
    #[cfg(windows)]
    window_handle: Arc<Mutex<Option<isize>>>,
}

impl RawInputManager {
    pub fn new() -> Self {
        Self {
            #[cfg(windows)]
            window_handle: Arc::new(Mutex::new(None)),
        }
    }

    /// Start Raw Input loop
    #[cfg(windows)]
    pub fn run_raw_input_loop(
        app_handle: AppHandle,
        window_label: String,
        detected_keys: Arc<Mutex<HashMap<String, KeyPressEvent>>>,
        is_running: Arc<Mutex<bool>>,
        window_handle: Arc<Mutex<Option<isize>>>,
    ) -> std::result::Result<(), String> {
        unsafe {
            let class_name = w!("KeyListenerClass");
            let h_instance = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW failed: {}", e))?;

            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(Self::window_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: h_instance.into(),
                hIcon: HICON::default(),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                hbrBackground: HBRUSH::default(),
                lpszMenuName: PCWSTR::null(),
                lpszClassName: class_name,
                hIconSm: HICON::default(),
            };

            if RegisterClassExW(&wc) == 0 {
                let error = GetLastError();
                if error.0 != ERROR_CLASS_ALREADY_EXISTS.0 {
                    return Err(format!("RegisterClassExW failed: {:?}", error));
                }
            }

            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                class_name,
                w!("KeyListener"),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                None,
                None,
                h_instance,
                None,
            ).map_err(|e| format!("CreateWindowExW failed: {:?}", e))?;

            *window_handle.lock().unwrap() = Some(hwnd.0 as isize);

            let rid = [RAWINPUTDEVICE {
                usUsagePage: 0x01,
                usUsage: 0x06,
                dwFlags: RIDEV_INPUTSINK,
                hwndTarget: hwnd,
            }];

            if !RegisterRawInputDevices(&rid, std::mem::size_of::<RAWINPUTDEVICE>() as u32).is_ok() {
                return Err(format!("RegisterRawInputDevices failed: {:?}", GetLastError()));
            }

            println!("✅ Raw Input devices registered successfully");

            let _ = SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(Box::new((app_handle, window_label, detected_keys))) as isize);

            let mut msg = MSG::default();
            println!("🔄 Starting Raw Input message loop...");

            while *is_running.lock().unwrap() {
                let bret = GetMessageW(&mut msg, hwnd, 0, 0);
                if bret.0 == -1 {
                    return Err(format!("GetMessageW failed: {:?}", GetLastError()));
                } else if bret.0 == 0 {
                    break;
                }

                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            println!("🔚 Raw Input message loop ended");
            Ok(())
        }
    }

    #[cfg(windows)]
    extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        unsafe {
            match msg {
                WM_INPUT => {
                    Self::handle_raw_input(hwnd, lparam);
                    LRESULT(0)
                }
                WM_DESTROY => {
                    PostQuitMessage(0);
                    LRESULT(0)
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }
    }

    #[cfg(windows)]
    unsafe fn handle_raw_input(hwnd: HWND, lparam: LPARAM) {
        let mut size = 0u32;
        GetRawInputData(
            HRAWINPUT(lparam.0 as *mut std::ffi::c_void),
            RID_INPUT,
            None,
            &mut size,
            std::mem::size_of::<RAWINPUTHEADER>() as u32,
        );

        if size == 0 {
            return;
        }

        let mut buffer = vec![0u8; size as usize];
        let result = GetRawInputData(
            HRAWINPUT(lparam.0 as *mut std::ffi::c_void),
            RID_INPUT,
            Some(buffer.as_mut_ptr() as *mut _),
            &mut size,
            std::mem::size_of::<RAWINPUTHEADER>() as u32,
        );

        if result == u32::MAX {
            println!("❌ GetRawInputData failed: {:?}", GetLastError());
            return;
        }

        let raw_input = &*(buffer.as_ptr() as *const RAWINPUT);
        
        if raw_input.header.dwType == RIM_TYPEKEYBOARD.0 {
            Self::process_keyboard_input(hwnd, &raw_input.data.keyboard);
        }
    }

    #[cfg(windows)]
    unsafe fn process_keyboard_input(hwnd: HWND, keyboard: &RAWKEYBOARD) {
        let user_data = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut (AppHandle, String, Arc<Mutex<HashMap<String, KeyPressEvent>>>);
        if user_data.is_null() {
            return;
        }

        let (app_handle, window_label, detected_keys) = &*user_data;

        let is_key_down = keyboard.Flags & (RI_KEY_BREAK as u16) == 0;
        
        if is_key_down {
            let virtual_key = keyboard.VKey;
            let scan_code = keyboard.MakeCode;
            
            let key_event = Self::create_key_event(virtual_key, scan_code);
            
            println!("🎯 Raw Input key event: {} (VK: 0x{:02X}, SC: 0x{:02X})", 
                     key_event.key_name, virtual_key, scan_code);

            if let Some(window) = app_handle.get_webview_window(window_label) {
                if let Err(e) = window.emit("key_events", &vec![&key_event]) {
                    println!("❌ Failed to emit key event: {}", e);
                } else {
                    println!("✅ Key event emitted: {}", key_event.key_name);
                }
            }

            let mut keys = detected_keys.lock().unwrap();
            keys.insert(key_event.hex_id.clone(), key_event);
            
            if keys.len() > 100 {
                let oldest_key = keys.iter()
                    .min_by_key(|(_, event)| event.timestamp)
                    .map(|(k, _)| k.clone());
                if let Some(key_to_remove) = oldest_key {
                    keys.remove(&key_to_remove);
                }
            }
        }
    }

    pub fn create_key_event(virtual_key: u16, scan_code: u16) -> KeyPressEvent {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        let key_name = Self::virtual_key_to_name(virtual_key);
        let usage_id = Self::virtual_key_to_usage_id(virtual_key);
        
        KeyPressEvent {
            key_name: key_name.clone(),
            scan_code: Some(scan_code as u32),
            virtual_key: Some(virtual_key as u32),
            usage_id,
            hex_id: format!("0x{:04X}", virtual_key),
            timestamp,
            is_unknown: key_name.starts_with("VK_"),
            raw_code: Some(virtual_key as u64),
        }
    }
    
    pub fn virtual_key_to_name(vk: u16) -> String {
        match vk {
            0x08 => "Backspace".to_string(),
            0x09 => "Tab".to_string(),
            0x0D => "Enter".to_string(),
            0x10 => "Shift".to_string(),
            0x11 => "Ctrl".to_string(),
            0x12 => "Alt".to_string(),
            0x1B => "Escape".to_string(),
            0x20 => "Space".to_string(),
            0x25 => "Left".to_string(),
            0x26 => "Up".to_string(),
            0x27 => "Right".to_string(),
            0x28 => "Down".to_string(),
            0x30..=0x39 => (((vk - 0x30) as u8 + b'0') as char).to_string(),
            0x41..=0x5A => (((vk - 0x41) as u8 + b'A') as char).to_string(),
            0x70..=0x87 => format!("F{}", vk - 0x6F),
            _ => format!("VK_{:02X}", vk),
        }
    }

    pub fn virtual_key_to_usage_id(vk: u16) -> Option<u16> {
        match vk {
            0x41..=0x5A => Some(0x04 + (vk - 0x41)), // A-Z
            0x31..=0x39 => Some(0x1E + (vk - 0x31)), // 1-9
            0x30 => Some(0x27), // 0
            0x0D => Some(0x28), // Enter
            0x1B => Some(0x29), // Escape
            0x08 => Some(0x2A), // Backspace
            0x09 => Some(0x2B), // Tab
            0x20 => Some(0x2C), // Space
            0x70..=0x7B => Some(0x3A + (vk - 0x70)), // F1-F12
            _ => None,
        }
    }

    #[cfg(windows)]
    pub fn stop_monitoring(&self) {
        if let Some(hwnd_value) = *self.window_handle.lock().unwrap() {
            unsafe {
                let hwnd = HWND(hwnd_value as *mut std::ffi::c_void);
                PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)).ok();
            }
        }
    }
}

#[cfg(not(windows))]
impl RawInputManager {
    pub fn run_raw_input_loop(
        _app_handle: AppHandle,
        _window_label: String,
        _detected_keys: Arc<Mutex<HashMap<String, KeyPressEvent>>>,
        _is_running: Arc<Mutex<bool>>,
        _window_handle: Arc<Mutex<Option<isize>>>,
    ) -> std::result::Result<(), String> {
        Err("Raw Input is only supported on Windows".to_string())
    }

    pub fn stop_monitoring(&self) {}
}