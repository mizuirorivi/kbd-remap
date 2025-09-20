use serde::{Deserialize, Serialize};
use crate::keyboard_detector::{LayoutDetection, PhysicalLayoutKind};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct KeyInfo {
    pub scan_code: u32,
    pub key_code: u32,
    pub row: u8,
    pub col: u8,
    pub physical_x: f32,
    pub physical_y: f32,
    pub width: f32,
    pub height: f32,
    pub label: String,
    pub usage_id: Option<u16>, // HID Usage ID
    pub is_detected: bool,     // HIDレポートから実際に検出されたかどうか
    pub is_unknown: bool,      // わからないキーかどうか
}

/// 物理的に存在するボタン情報
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PhysicalButton {
    pub usage_id: u16,
    pub name: String,
    pub is_present: bool,
    pub last_seen: Option<u64>,
    pub press_count: u32,
    pub is_known: bool, // 既知のキーかどうか
    pub hex_id: String, // 16進数のID表示
}

/// 実際のキーボードの物理構造
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ActualKeyboardStructure {
    pub device_id: String,
    pub detected_buttons: Vec<PhysicalButton>,
    pub total_buttons: usize,
    pub discovery_method: String,
    pub confidence: f32,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct KeyboardLayout {
    pub keys: Vec<KeyInfo>,
    pub total_width: f32,
    pub total_height: f32,
    pub keyboard_type: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Keyboard {
    pub id: String,
    pub name: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub layout: Option<KeyboardLayout>,
    pub physical_layout: Option<PhysicalLayoutKind>,
    pub layout_detection: Option<LayoutDetection>,
    pub actual_structure: Option<ActualKeyboardStructure>,
}

// KeyInfo作成のヘルパー関数
pub fn create_key_info(scan_code: u32, key_code: u32, row: u8, col: u8, physical_x: f32, physical_y: f32, width: f32, height: f32, label: String) -> KeyInfo {
    KeyInfo {
        scan_code,
        key_code,
        row,
        col,
        physical_x,
        physical_y,
        width,
        height,
        label,
        usage_id: None,      // デフォルトでは不明
        is_detected: false,  // 静的レイアウトなので未検出
        is_unknown: false,   // 既知のキーとして扱う
    }
}