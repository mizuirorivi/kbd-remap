use crate::types::{KeyboardLayout, create_key_info};
use crate::keyboard_detector::PhysicalLayoutKind;

pub fn detect_keyboard_layout(_vendor_id: u16, _product_id: u16, name: &str, physical_layout: Option<PhysicalLayoutKind>) -> KeyboardLayout {
    // 物理レイアウトが検出されている場合はそれを優先
    let layout_type = match physical_layout {
        Some(PhysicalLayoutKind::Iso) => "ISO",
        Some(PhysicalLayoutKind::Jis) => "JIS", 
        Some(PhysicalLayoutKind::Ansi) => "ANSI",
        _ => {
            // フォールバック: ベンダーIDとプロダクトIDから推測
            if name.contains("60") {
                "60%"
            } else if name.contains("87") || name.contains("TKL") {
                "TKL"
            } else {
                "Full Size"
            }
        }
    };

    match layout_type {
        "60%" => create_60_percent_layout(),
        "TKL" => create_tkl_layout(),
        "ISO" => create_iso_layout(),
        "JIS" => create_jis_layout(),
        "ANSI" | _ => create_full_size_layout(),
    }
}

fn create_iso_layout() -> KeyboardLayout {
    // ISO layout with the additional key (Non-US \|)
    let mut layout = create_full_size_layout();
    layout.keyboard_type = "ISO".to_string();
    
    // Add the ISO-specific key (typically between left shift and Z)
    layout.keys.push(create_key_info(
        0x56, 0x5C, 4, 1,
        1.25, 4.5, 1.0, 1.0,
        "|\n\\".to_string()
    ));
    
    layout
}

fn create_jis_layout() -> KeyboardLayout {
    // JIS layout with additional keys
    let mut layout = create_full_size_layout();
    layout.keyboard_type = "JIS".to_string();
    
    // Add JIS-specific keys
    // Yen/Backslash key
    layout.keys.push(create_key_info(
        0x7D, 0x89, 1, 14,
        14.0, 1.5, 1.0, 1.0,
        "¥\n\\".to_string()
    ));
    
    // Convert/Non-convert keys
    layout.keys.push(create_key_info(
        0x79, 0x85, 5, 4,
        4.0, 5.5, 1.5, 1.0,
        "変換".to_string()
    ));
    
    layout.keys.push(create_key_info(
        0x7B, 0x87, 5, 5,
        5.5, 5.5, 1.0, 1.0,
        "無変換".to_string()
    ));
    
    layout
}

fn create_full_size_layout() -> KeyboardLayout {
    let mut keys = Vec::new();
    
    // ESCキー
    keys.push(create_key_info(
        0x01, 0x09, 0, 0,
        0.0, 0.0, 1.0, 1.0,
        "Esc".to_string()
    ));
    
    // ファンクションキー行
    for i in 0..12 {
        let gap = if i >= 4 && i < 8 { 0.5 } else if i >= 8 { 1.0 } else { 0.0 };
        keys.push(create_key_info(
            0x3B + i as u32, 0x43 + i as u32, 0, (i + 2) as u8,
            2.0 + i as f32 + gap, 0.0, 1.0, 1.0,
            format!("F{}", i + 1)
        ));
    }
    
    // 数字キー行
    let number_keys = ["~\n`", "!\n1", "@\n2", "#\n3", "$\n4", "%\n5", "^\n6", "&\n7", "*\n8", "(\n9", ")\n0", "_\n-", "+\n="];
    for (i, label) in number_keys.iter().enumerate() {
        keys.push(create_key_info(
            0x29 + i as u32, 0x31 + i as u32, 1, i as u8,
            i as f32, 1.5, 1.0, 1.0,
            label.to_string()
        ));
    }
    
    // Backspace
    keys.push(create_key_info(
        0x0E, 0x16, 1, 13,
        13.0, 1.5, 2.0, 1.0,
        "Backspace".to_string()
    ));
    
    // Tab行
    keys.push(create_key_info(
        0x0F, 0x17, 2, 0,
        0.0, 2.5, 1.5, 1.0,
        "Tab".to_string()
    ));
    
    let qwerty_top = ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "{\n[", "}\n]"];
    for (i, label) in qwerty_top.iter().enumerate() {
        keys.push(create_key_info(
            0x10 + i as u32, 0x18 + i as u32, 2, (i + 1) as u8,
            1.5 + i as f32, 2.5, 1.0, 1.0,
            label.to_string()
        ));
    }
    
    // Enter
    keys.push(create_key_info(
        0x1C, 0x24, 2, 13,
        13.5, 2.5, 1.5, 1.0,
        "|\n\\".to_string()
    ));
    
    // Caps Lock行
    keys.push(create_key_info(
        0x3A, 0x42, 3, 0,
        0.0, 3.5, 1.75, 1.0,
        "Caps Lock".to_string()
    ));
    
    let qwerty_home = ["A", "S", "D", "F", "G", "H", "J", "K", "L", ":\n;", "\"\n'"];
    for (i, label) in qwerty_home.iter().enumerate() {
        keys.push(create_key_info(
            0x1E + i as u32, 0x26 + i as u32, 3, (i + 1) as u8,
            1.75 + i as f32, 3.5, 1.0, 1.0,
            label.to_string()
        ));
    }
    
    // Enter
    keys.push(create_key_info(
        0x1C, 0x24, 3, 12,
        12.75, 3.5, 2.25, 1.0,
        "Enter".to_string()
    ));
    
    // Shift行
    keys.push(create_key_info(
        0x2A, 0x32, 4, 0,
        0.0, 4.5, 2.25, 1.0,
        "Shift".to_string()
    ));
    
    let qwerty_bottom = ["Z", "X", "C", "V", "B", "N", "M", "<\n,", ">\n.", "?\n/"];
    for (i, label) in qwerty_bottom.iter().enumerate() {
        keys.push(create_key_info(
            0x2C + i as u32, 0x34 + i as u32, 4, (i + 1) as u8,
            2.25 + i as f32, 4.5, 1.0, 1.0,
            label.to_string()
        ));
    }
    
    keys.push(create_key_info(
        0x36, 0x3E, 4, 11,
        12.25, 4.5, 2.75, 1.0,
        "Shift".to_string()
    ));
    
    // 最下段
    let bottom_row = [
        ("Ctrl", 1.25), ("Win", 1.25), ("Alt", 1.25), ("Space", 6.25), ("Alt", 1.25), ("Win", 1.25), ("Menu", 1.25), ("Ctrl", 1.25)
    ];
    let mut x_pos = 0.0;
    for (i, (label, width)) in bottom_row.iter().enumerate() {
        keys.push(create_key_info(
            0x1D + i as u32, 0x25 + i as u32, 5, i as u8,
            x_pos, 5.5, *width, 1.0,
            label.to_string()
        ));
        x_pos += width;
    }
    
    KeyboardLayout {
        keys,
        total_width: 15.0,
        total_height: 6.5,
        keyboard_type: "Full Size".to_string(),
    }
}

fn create_tkl_layout() -> KeyboardLayout {
    // TKLレイアウト（87キー）の実装
    let mut layout = create_full_size_layout();
    layout.keyboard_type = "TKL".to_string();
    
    // テンキーパッドを除去し、幅を調整
    layout.total_width = 12.0;
    
    // テンキー部分のキーを除去（簡略化）
    layout.keys.retain(|key| key.physical_x < 12.0);
    
    layout
}

fn create_60_percent_layout() -> KeyboardLayout {
    let mut keys = Vec::new();
    
    // 60%レイアウト（ファンクションキーなし、矢印キーなし）
    
    // 数字キー行
    let number_keys = ["~\n`", "!\n1", "@\n2", "#\n3", "$\n4", "%\n5", "^\n6", "&\n7", "*\n8", "(\n9", ")\n0", "_\n-", "+\n="];
    for (i, label) in number_keys.iter().enumerate() {
        keys.push(create_key_info(
            0x29 + i as u32, 0x31 + i as u32, 0, i as u8,
            i as f32, 0.0, 1.0, 1.0,
            label.to_string()
        ));
    }
    
    // Backspace
    keys.push(create_key_info(
        0x0E, 0x16, 0, 13,
        13.0, 0.0, 2.0, 1.0,
        "Backspace".to_string()
    ));
    
    // Tab行
    keys.push(create_key_info(
        0x0F, 0x17, 1, 0,
        0.0, 1.0, 1.5, 1.0,
        "Tab".to_string()
    ));
    
    let qwerty_top = ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "{\n[", "}\n]"];
    for (i, label) in qwerty_top.iter().enumerate() {
        keys.push(create_key_info(
            0x10 + i as u32, 0x18 + i as u32, 1, (i + 1) as u8,
            1.5 + i as f32, 1.0, 1.0, 1.0,
            label.to_string()
        ));
    }
    
    // Enter
    keys.push(create_key_info(
        0x1C, 0x24, 1, 13,
        13.5, 1.0, 1.5, 1.0,
        "|\n\\".to_string()
    ));
    
    // Caps Lock行
    keys.push(create_key_info(
        0x3A, 0x42, 2, 0,
        0.0, 2.0, 1.75, 1.0,
        "Caps Lock".to_string()
    ));
    
    let qwerty_home = ["A", "S", "D", "F", "G", "H", "J", "K", "L", ":\n;", "\"\n'"];
    for (i, label) in qwerty_home.iter().enumerate() {
        keys.push(create_key_info(
            0x1E + i as u32, 0x26 + i as u32, 2, (i + 1) as u8,
            1.75 + i as f32, 2.0, 1.0, 1.0,
            label.to_string()
        ));
    }
    
    // Enter
    keys.push(create_key_info(
        0x1C, 0x24, 2, 12,
        12.75, 2.0, 2.25, 1.0,
        "Enter".to_string()
    ));
    
    // Shift行
    keys.push(create_key_info(
        0x2A, 0x32, 3, 0,
        0.0, 3.0, 2.25, 1.0,
        "Shift".to_string()
    ));
    
    let qwerty_bottom = ["Z", "X", "C", "V", "B", "N", "M", "<\n,", ">\n.", "?\n/"];
    for (i, label) in qwerty_bottom.iter().enumerate() {
        keys.push(create_key_info(
            0x2C + i as u32, 0x34 + i as u32, 3, (i + 1) as u8,
            2.25 + i as f32, 3.0, 1.0, 1.0,
            label.to_string()
        ));
    }
    
    keys.push(create_key_info(
        0x36, 0x3E, 3, 11,
        12.25, 3.0, 2.75, 1.0,
        "Shift".to_string()
    ));
    
    // 最下段（60%用に簡略化）
    let bottom_row = [
        ("Ctrl", 1.25), ("Win", 1.25), ("Alt", 1.25), ("Space", 6.25), ("Alt", 1.25), ("Fn", 1.25), ("Menu", 1.25), ("Ctrl", 1.25)
    ];
    let mut x_pos = 0.0;
    for (i, (label, width)) in bottom_row.iter().enumerate() {
        keys.push(create_key_info(
            0x1D + i as u32, 0x25 + i as u32, 4, i as u8,
            x_pos, 4.0, *width, 1.0,
            label.to_string()
        ));
        x_pos += width;
    }
    
    KeyboardLayout {
        keys,
        total_width: 15.0,
        total_height: 5.0,
        keyboard_type: "60%".to_string(),
    }
}