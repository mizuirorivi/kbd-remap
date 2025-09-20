use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use std::thread;
use tauri::AppHandle;

use crate::modules::rawinput::{RawInputManager, KeyPressEvent};

/// キーリスナー管理
pub struct KeyListener {
    detected_keys: Arc<Mutex<HashMap<String, KeyPressEvent>>>,
    is_running: Arc<Mutex<bool>>,
    raw_input_manager: Arc<RawInputManager>,
    #[cfg(windows)]
    window_handle: Arc<Mutex<Option<isize>>>,
}

impl KeyListener {
    pub fn new() -> Self {
        Self {
            detected_keys: Arc::new(Mutex::new(HashMap::new())),
            is_running: Arc::new(Mutex::new(false)),
            raw_input_manager: Arc::new(RawInputManager::new()),
            #[cfg(windows)]
            window_handle: Arc::new(Mutex::new(None)),
        }
    }

    /// Tauriウィンドウに直接イベントを送信するキーリスナーを開始（Raw Input版）
    pub fn start_listening_for_window(&self, app_handle: AppHandle, window_label: String) -> std::result::Result<(), String> {
        let detected_keys = Arc::clone(&self.detected_keys);
        let is_running = Arc::clone(&self.is_running);
        #[cfg(windows)]
        let window_handle = Arc::clone(&self.window_handle);
        
        // 既に実行中の場合は停止してから開始
        if *is_running.lock().unwrap() {
            println!("⚠️ Raw Input listener is already running, stopping first...");
            self.stop_listening();
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        
        println!("🔧 Starting Raw Input listener for window: {}", window_label);
        *is_running.lock().unwrap() = true;

        thread::spawn(move || {
            #[cfg(windows)]
            {
                if let Err(e) = RawInputManager::run_raw_input_loop(app_handle, window_label, detected_keys, is_running, window_handle) {
                    println!("❌ Raw Input loop error: {}", e);
                }
            }
            #[cfg(not(windows))]
            {
                println!("❌ Raw Input is only supported on Windows");
            }
        });

        Ok(())
    }

    pub fn stop_listening(&self) {
        *self.is_running.lock().unwrap() = false;
        
        // Raw Input監視を停止
        self.raw_input_manager.stop_monitoring();
        
        println!("🛑 Raw Input listener stopped");
    }

    pub fn get_detected_keys(&self) -> HashMap<String, KeyPressEvent> {
        self.detected_keys.lock().unwrap().clone()
    }

    pub fn clear_detected_keys(&self) {
        self.detected_keys.lock().unwrap().clear();
    }
}

#[cfg(not(windows))]
impl KeyListener {
    pub fn start_listening_for_window(&self, _app_handle: AppHandle, _window_label: String) -> std::result::Result<(), String> {
        Err("Raw Input is only supported on Windows".to_string())
    }

    pub fn stop_listening(&self) {}
    
    pub fn get_detected_keys(&self) -> HashMap<String, KeyPressEvent> {
        HashMap::new()
    }

    pub fn clear_detected_keys(&self) {}
}