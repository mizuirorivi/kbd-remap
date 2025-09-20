use tauri_build::{Attributes, WindowsAttributes};

fn main() {
    // manifest は Tauri 側で注入（重複させない）
    let win = WindowsAttributes::new().app_manifest(include_str!("app.manifest"));
    let attrs = Attributes::new().windows_attributes(win);
    tauri_build::try_build(attrs).expect("tauri build script failed");

    // ★ winres を使うなら、ICON/RT_MANIFEST は入れないこと！
    // （今回は ICON を Tauri に任せるので winres 自体を外してOK）
    
    println!("cargo:rerun-if-changed=app.manifest");
}
