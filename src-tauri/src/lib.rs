use std::sync::{Arc, OnceLock};
use tauri::{Emitter, Manager};

// モジュール定義
mod keyboard_detector;
mod modules;
mod key_listener;
mod types;
mod keyboard_layouts;

// インポート
use keyboard_detector::detect_keyboards_with_layout;
use modules::hid::{HidMonitor, KeyboardState};
use key_listener::KeyListener;
use types::{Keyboard, ActualKeyboardStructure};
use keyboard_layouts::detect_keyboard_layout;

// グローバルなKeyListenerインスタンス（Raw Input版）
static GLOBAL_KEY_LISTENER: OnceLock<Arc<KeyListener>> = OnceLock::new();

/// Tauri Command: キーボード一覧を取得
#[tauri::command]
async fn get_keyboards() -> Result<Vec<Keyboard>, String> {
    println!("🔍 Getting keyboards with layout detection...");
    
    let keyboards_with_layout = detect_keyboards_with_layout()
        .map_err(|e| format!("Failed to detect keyboards: {}", e))?;
    
    let mut keyboards = Vec::new();
    
    for detected_keyboard in keyboards_with_layout {
        let layout = detect_keyboard_layout(
            detected_keyboard.vendor_id,
            detected_keyboard.product_id,
            &detected_keyboard.name,
            detected_keyboard.layout_detection.as_ref().map(|d| d.kind.clone())
        );
        
        let keyboard = Keyboard {
            id: detected_keyboard.id.clone(),
            name: detected_keyboard.name.clone(),
            vendor_id: detected_keyboard.vendor_id,
            product_id: detected_keyboard.product_id,
            layout: Some(layout),
            physical_layout: detected_keyboard.layout_detection.as_ref().map(|d| d.kind.clone()),
            layout_detection: detected_keyboard.layout_detection,
            actual_structure: None,
        };
        
        keyboards.push(keyboard);
    }
    
    println!("✅ Found {} keyboards", keyboards.len());
    Ok(keyboards)
}

/// Tauri Command: ボタン検出を開始
#[tauri::command]
async fn start_button_discovery(device_id: String) -> Result<String, String> {
    println!("🔍 Starting button discovery for device: {}", device_id);
    
    let monitor = HidMonitor::new().map_err(|e| format!("Failed to create HidMonitor: {}", e))?;
    let parts: Vec<&str> = device_id.split(':').collect();
    if parts.len() != 2 {
        return Err("Invalid device_id format, expected 'vendor_id:product_id'".to_string());
    }
    let vendor_id = u16::from_str_radix(parts[0], 16).map_err(|_| "Invalid vendor_id")?;
    let product_id = u16::from_str_radix(parts[1], 16).map_err(|_| "Invalid product_id")?;
    monitor.start_monitoring(vendor_id, product_id)
        .map_err(|e| format!("Failed to start monitoring: {}", e))?;
    
    Ok(format!("Button discovery started for {}", device_id))
}

/// Tauri Command: 検出されたボタンを取得
#[tauri::command]
async fn get_detected_buttons(device_id: String) -> Result<ActualKeyboardStructure, String> {
    println!("📊 Getting detected buttons for device: {}", device_id);
    
    // TODO: Implement button detection functionality
    // For now, return empty structure
    Ok(ActualKeyboardStructure {
        device_id: device_id.clone(),
        detected_buttons: Vec::new(),
        total_buttons: 0,
        discovery_method: "HID Report Analysis (Not Implemented)".to_string(),
        confidence: 0.0,
    })
}

/// Tauri Command: リアルタイムキー状態を取得
#[tauri::command]
async fn get_live_key_state(device_id: String) -> Result<KeyboardState, String> {
    println!("⚡ Getting live key state for device: {}", device_id);
    
    // TODO: Implement keyboard state functionality
    // For now, return empty state
    Ok(KeyboardState {
        device_id: device_id.clone(),
        active_keys: Vec::new(),
        modifier_state: crate::modules::hid::ModifierState::default(),
        last_update: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64,
    })
}

/// Tauri Command: キーモニターウィンドウを開く
#[tauri::command]
async fn open_key_monitor_window(app: tauri::AppHandle, device_id: String) -> Result<String, String> {
    println!("🖥️ Opening key monitor window for device: {}", device_id);
    
    let window_label = format!("key_monitor_{}", device_id);
    
    // 既存のウィンドウがあるかチェック
    if let Some(existing_window) = app.get_webview_window(&window_label) {
        existing_window.set_focus().map_err(|e| format!("Failed to focus existing window: {}", e))?;
        return Ok("Focused existing window".to_string());
    }
    
    // 新しいウィンドウを作成
    let _window = tauri::WebviewWindowBuilder::new(&app, &window_label, tauri::WebviewUrl::App("key-monitor.html".parse().unwrap()))
        .title(&format!("Key Monitor - {}", device_id))
        .inner_size(800.0, 600.0)
        .resizable(true)
        .build()
        .map_err(|e| format!("Failed to create key monitor window: {}", e))?;
    
    println!("✅ Key monitor window created successfully");
    
    // デバイス情報をウィンドウに送信
    let device_info = serde_json::json!({
        "device_id": device_id,
        "name": format!("Device {}", device_id)
    });
    
    app.emit_to(&window_label, "device_info", &device_info).map_err(|e| {
        println!("❌ Failed to emit device_info: {}", e);
        format!("Failed to emit device info: {}", e)
    })?;
    println!("✅ device_info emitted successfully");
    
    // キー監視を自動開始
    match start_key_monitoring(app.clone(), device_id.clone()).await {
        Ok(_) => println!("Key monitoring started successfully"),
        Err(e) => println!("Warning: Failed to start key monitoring: {}", e),
    }
    
    Ok(format!("Opened key monitor window for {}", device_id))
}

/// Tauri Command: キー監視を開始
#[tauri::command]
async fn start_key_monitoring(app: tauri::AppHandle, device_id: String) -> Result<String, String> {
    println!("🚀 Starting Raw Input key monitoring for device: {}", device_id);
    
    // グローバルなKeyListenerを取得または作成（Raw Input版）
    let listener = GLOBAL_KEY_LISTENER.get_or_init(|| {
        println!("🔧 Creating new global KeyListener instance (Raw Input)");
        Arc::new(KeyListener::new())
    }).clone();
    
    println!("🎯 KeyListener instance obtained for device: {}", device_id);
    
    // Raw InputベースのKeyListenerでキー監視を開始
    let window_label = format!("key_monitor_{}", device_id);
    println!("🎧 About to call Raw Input start_listening_for_window...");
    match listener.start_listening_for_window(app.clone(), window_label.clone()) {
        Ok(()) => {
            println!("✅ Raw Input listener started successfully");
        }
        Err(e) => {
            println!("❌ Raw Input listener failed: {}", e);
            return Err(format!("Failed to start Raw Input listening: {}", e));
        }
    }
    
    println!("⏰ Sleeping for 1 second to allow Raw Input listener to initialize...");
    std::thread::sleep(std::time::Duration::from_millis(1000));
    
    Ok(format!("Key monitoring started for {}", device_id))
}

/// Tauri Command: 検出されたキー一覧ウィンドウを開く
#[tauri::command]
async fn open_detected_keys_window(app: tauri::AppHandle, device_id: String, title: String, url: String) -> Result<String, String> {
    println!("Opening detected keys window for device: {}", device_id);
    
    let window_label = format!("detected_keys_{}", device_id);
    
    // 既存のウィンドウがあるかチェック
    if let Some(existing_window) = app.get_webview_window(&window_label) {
        existing_window.set_focus().map_err(|e| format!("Failed to focus existing window: {}", e))?;
        return Ok("Focused existing window".to_string());
    }
    
    // 新しいウィンドウを作成
    let _window = tauri::WebviewWindowBuilder::new(&app, &window_label, tauri::WebviewUrl::App(url.parse().unwrap()))
        .title(&title)
        .inner_size(500.0, 600.0)
        .resizable(true)
        .build()
        .map_err(|e| format!("Failed to create detected keys window: {}", e))?;
    
    Ok(format!("Opened detected keys window for {}", device_id))
}

/// Tauri アプリケーションのエントリーポイント
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_keyboards,
            start_button_discovery,
            get_detected_buttons,
            get_live_key_state,
            open_key_monitor_window,
            start_key_monitoring,
            open_detected_keys_window
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}