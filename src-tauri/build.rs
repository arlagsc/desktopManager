fn main() {
    // 获取 manifest 目录（src-tauri）
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let icon_path = std::path::Path::new(&manifest_dir).join("icons/icon.ico");
    
    println!("cargo:warning=检查图标路径: {:?}", icon_path);
    println!("cargo:warning=图标文件存在: {}", icon_path.exists());
    
    // 设置 Windows 资源编译的搜索路径
    if icon_path.exists() {
        // 将图标路径的父目录设置为资源搜索路径
        if let Some(parent) = icon_path.parent() {
            println!("cargo:rustc-env=TAURI_WINDOWS_ICON_PATH={}", parent.display());
        }
    }
    
    // 调用 tauri_build
    tauri_build::build()
}
