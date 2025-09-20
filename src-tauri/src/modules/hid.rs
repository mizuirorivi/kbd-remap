use anyhow::{Context, Result};
use hidapi::{HidApi, HidDevice};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// 個別のキーの状態
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyState {
    pub scan_code: u8,
    pub usage_id: u16,
    pub is_pressed: bool,
    pub timestamp: u64,
}

/// キーボードの現在の状態
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyboardState {
    pub device_id: String,
    pub active_keys: Vec<KeyState>,
    pub modifier_state: ModifierState,
    pub last_update: u64,
}

/// モディファイアキーの状態
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModifierState {
    pub left_ctrl: bool,
    pub left_shift: bool,
    pub left_alt: bool,
    pub left_gui: bool,
    pub right_ctrl: bool,
    pub right_shift: bool,
    pub right_alt: bool,
    pub right_gui: bool,
}

impl Default for ModifierState {
    fn default() -> Self {
        Self {
            left_ctrl: false,
            left_shift: false,
            left_alt: false,
            left_gui: false,
            right_ctrl: false,
            right_shift: false,
            right_alt: false,
            right_gui: false,
        }
    }
}

/// HIDレポート監視マネージャー
pub struct HidMonitor {
    api: HidApi,
    monitored_devices: Arc<Mutex<HashMap<String, Arc<Mutex<KeyboardState>>>>>,
    is_running: Arc<Mutex<bool>>,
}

impl HidMonitor {
    /// 新しいHID監視インスタンスを作成
    pub fn new() -> Result<Self> {
        let api = HidApi::new().context("Failed to initialize HID API")?;
        
        Ok(Self {
            api,
            monitored_devices: Arc::new(Mutex::new(HashMap::new())),
            is_running: Arc::new(Mutex::new(false)),
        })
    }

    /// 指定されたキーボードの監視を開始
    pub fn start_monitoring(&self, vendor_id: u16, product_id: u16) -> Result<String> {
        let device_id = format!("{:04x}:{:04x}", vendor_id, product_id);
        
        // デバイスを開く
        let device = self.api.open(vendor_id, product_id)
            .context(format!("Failed to open device {}:{:04x}:{:04x}", device_id, vendor_id, product_id))?;
        
        // 初期状態を作成
        let initial_state = KeyboardState {
            device_id: device_id.clone(),
            active_keys: Vec::new(),
            modifier_state: ModifierState::default(),
            last_update: current_timestamp(),
        };
        
        // 監視デバイスリストに追加
        {
            let mut devices = self.monitored_devices.lock().unwrap();
            devices.insert(device_id.clone(), Arc::new(Mutex::new(initial_state)));
        }
        
        // 監視スレッドを開始
        let devices_clone = Arc::clone(&self.monitored_devices);
        let running_clone = Arc::clone(&self.is_running);
        let device_id_clone = device_id.clone();
        
        thread::spawn(move || {
            if let Err(e) = Self::monitor_device_loop(device, device_id_clone, devices_clone, running_clone) {
                eprintln!("Device monitoring error: {}", e);
            }
        });
        
        // 監視フラグを設定
        *self.is_running.lock().unwrap() = true;
        
        Ok(device_id)
    }

    /// デバイス監視ループ（別スレッドで実行）
    fn monitor_device_loop(
        device: HidDevice,
        device_id: String,
        monitored_devices: Arc<Mutex<HashMap<String, Arc<Mutex<KeyboardState>>>>>,
        is_running: Arc<Mutex<bool>>,
    ) -> Result<()> {
        println!("Starting HID monitoring for device: {}", device_id);
        
        // ノンブロッキング読み取り用のタイムアウト設定
        device.set_blocking_mode(false).context("Failed to set non-blocking mode")?;
        
        let mut buffer = [0u8; 64]; // 標準的なHIDレポートサイズ
        let mut last_report = Vec::new();
        
        loop {
            // 実行状態をチェック
            if !*is_running.lock().unwrap() {
                break;
            }
            
            // HIDレポートを読み取り
            match device.read_timeout(&mut buffer, 100) {
                Ok(bytes_read) if bytes_read > 0 => {
                    let report = buffer[..bytes_read].to_vec();
                    
                    // レポートが変化した場合のみ処理
                    if report != last_report {
                        if let Some(state) = Self::parse_keyboard_report(&report) {
                            // デバイス状態を更新
                            if let Some(device_state) = monitored_devices.lock().unwrap().get(&device_id) {
                                let mut current_state = device_state.lock().unwrap();
                                current_state.active_keys = state.active_keys;
                                current_state.modifier_state = state.modifier_state;
                                current_state.last_update = current_timestamp();
                            }
                        }
                        last_report = report;
                    }
                }
                Ok(_) => {
                    // データなし、短時間待機
                    thread::sleep(Duration::from_millis(1));
                }
                Err(e) => {
                    eprintln!("HID read error for {}: {}", device_id, e);
                    thread::sleep(Duration::from_millis(10));
                }
            }
        }
        
        println!("Stopped HID monitoring for device: {}", device_id);
        Ok(())
    }

    /// 標準キーボードHIDレポートを解析
    fn parse_keyboard_report(report: &[u8]) -> Option<KeyboardState> {
        if report.len() < 8 {
            return None; // 標準キーボードレポートは最低8バイト
        }
        
        // 標準USBキーボードレポート構造:
        // Byte 0: モディファイア (Ctrl, Shift, Alt, GUI)
        // Byte 1: 予約 (通常は0)
        // Byte 2-7: キー配列 (最大6キー同時押し)
        
        let modifier_byte = report[0];
        let key_bytes = &report[2..8];
        
        // モディファイア状態を解析
        let modifier_state = ModifierState {
            left_ctrl:  (modifier_byte & 0x01) != 0,
            left_shift: (modifier_byte & 0x02) != 0,
            left_alt:   (modifier_byte & 0x04) != 0,
            left_gui:   (modifier_byte & 0x08) != 0,
            right_ctrl: (modifier_byte & 0x10) != 0,
            right_shift:(modifier_byte & 0x20) != 0,
            right_alt:  (modifier_byte & 0x40) != 0,
            right_gui:  (modifier_byte & 0x80) != 0,
        };
        
        // アクティブなキーを解析
        let mut active_keys = Vec::new();
        let timestamp = current_timestamp();
        
        for &usage_id in key_bytes.iter() {
            if usage_id != 0 && usage_id != 0x01 { // 0x01は「エラー」コード
                active_keys.push(KeyState {
                    scan_code: usage_id, // HID Usage IDを使用
                    usage_id: usage_id as u16,
                    is_pressed: true,
                    timestamp,
                });
            }
        }
        
        Some(KeyboardState {
            device_id: String::new(), // 呼び出し元で設定
            active_keys,
            modifier_state,
            last_update: timestamp,
        })
    }

    /// 監視を停止
    pub fn stop_monitoring(&self) {
        *self.is_running.lock().unwrap() = false;
    }
}

impl Drop for HidMonitor {
    fn drop(&mut self) {
        self.stop_monitoring();
    }
}

/// 現在のタイムスタンプを取得（ミリ秒）
fn current_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}


/// すべての検出されたキーを保存するための構造体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedKeyRegistry {
    pub device_id: String,
    pub detected_keys: HashMap<u16, DetectedKeyInfo>,
    pub last_update: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedKeyInfo {
    pub usage_id: u16,
    pub name: String,
    pub first_seen: u64,
    pub last_pressed: Option<u64>,
    pub press_count: u32,
    pub is_known: bool, // 既知のキーかどうか
}