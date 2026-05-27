//! Desktop Fences Manager
//! 桌面图标管理软件主入口

// 防止未使用代码警告（开发阶段）
#![allow(dead_code)]

mod models;
mod ipc;
mod config;
mod database;
mod error;
mod platform;
mod scanner;
mod rule_engine;
mod watcher;

use tauri::Manager;

fn main() {
    // 初始化日志
    tracing_subscriber::fmt::init();

    println!("Desktop Fences Manager 启动中...");
    
    // 初始化 Tauri 应用
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            // 获取应用数据目录
            let app_data_dir = app.path().app_data_dir()
                .expect("无法获取应用数据目录");
            
            // 确保目录存在
            std::fs::create_dir_all(&app_data_dir)
                .expect("无法创建应用数据目录");
            
            // 数据库路径
            let db_path = app_data_dir.join("desktop_fences.db");
            let db_path_str = db_path.to_string_lossy().to_string();
            
            // 初始化数据库
            if let Err(e) = database::get_connection(&db_path_str) {
                tracing::error!("初始化数据库失败: {}", e);
                return Err(Box::new(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    format!("初始化数据库失败: {}", e)
                )) as Box<dyn std::error::Error>);
            }
            
            // 将数据库路径存储在应用状态中
            app.manage(std::sync::Arc::new(db_path_str));
            
            // 获取主窗口并嵌入到桌面层级
            #[cfg(target_os = "windows")]
            {
                use platform::{create_platform, WindowHandle};
                
                let main_window = app.get_webview_window("main")
                    .expect("无法获取主窗口");
                
                // 获取窗口句柄 (HWND)
                let hwnd = main_window.hwnd().expect("无法获取窗口句柄");
                
                // 创建平台适配器
                let platform = match create_platform() {
                    Ok(p) => p,
                    Err(e) => {
                        tracing::error!("创建平台适配器失败: {}", e);
                        return Err(Box::new(std::io::Error::new(
                            std::io::ErrorKind::Other,
                            format!("创建平台适配器失败: {}", e)
                        )) as Box<dyn std::error::Error>);
                    }
                };
                
                // 嵌入窗口到桌面层级
                // HWND 是 *mut c_void，需要转换为 isize
                let hwnd_isize = hwnd.0 as isize;
                match platform.embed(WindowHandle::Windows(hwnd_isize)) {
                    Ok(()) => {
                        tracing::info!("窗口成功嵌入桌面层级");
                    }
                    Err(e) => {
                        tracing::error!("嵌入桌面层级失败: {}", e);
                        // 继续运行，以普通窗口模式显示
                        tracing::warn!("将以普通窗口模式运行");
                    }
                }
                
                // 隐藏系统桌面图标（可选）
                // 注意：这会隐藏系统默认的桌面图标
                // 如果需要恢复，在应用退出时调用 show_system_icons
                if let Err(e) = platform.hide_system_icons() {
                    tracing::warn!("隐藏系统桌面图标失败: {}", e);
                }
            }
            
            tracing::info!("Desktop Fences Manager 初始化完成");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // 图标相关命令
            ipc::commands::update_icon_position,
            ipc::commands::batch_update_icon_positions,
            ipc::commands::get_icon_position,
            ipc::commands::cancel_drag,
            ipc::commands::open_file,
            
            // 栅栏相关命令
            ipc::commands::create_fence,
            ipc::commands::resize_fence,
            ipc::commands::get_fence_resize_config,
            ipc::commands::toggle_fence_collapse,
            ipc::commands::update_fence_position,
        ])
        .run(tauri::generate_context!())
        .expect("启动 Tauri 应用失败");
}
