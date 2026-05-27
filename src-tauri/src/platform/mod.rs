//! 平台抽象层
//!
//! 提供跨平台的桌面嵌入功能抽象

mod desktop_embedding;
mod factory;

pub use desktop_embedding::{DesktopEmbedding, DesktopEvent, WindowHandle};
pub use factory::{
    create_platform, create_platform_with_fallback, Platform, PlatformCapabilities,
};

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "linux")]
pub use linux::{
    wayland_helpers, DisplayServer, LayerShellKeyboardMode, LayerShellLayer,
    LinuxDesktopEmbedding,
};

#[cfg(target_os = "linux")]
pub use factory::create_platform_with_options;

// ============================================
// 多显示器管理功能（需求 17.1-17.5）
// ============================================

use crate::error::Result;
use crate::models::common::MonitorInfo;

/// 获取显示器列表（Windows 实现）
///
/// **验证: 需求 17.1**
#[cfg(target_os = "windows")]
pub fn get_monitors_windows() -> Result<Vec<MonitorInfo>> {
    let embedding = windows::WindowsDesktopEmbedding::new()?;
    embedding.get_monitors()
}

/// 获取主显示器信息（Windows 实现）
///
/// **验证: 需求 17.5**
#[cfg(target_os = "windows")]
pub fn get_primary_monitor_windows() -> Result<MonitorInfo> {
    let embedding = windows::WindowsDesktopEmbedding::new()?;
    let monitors = embedding.get_monitors()?;
    
    monitors
        .into_iter()
        .find(|m| m.is_primary)
        .ok_or_else(|| crate::error::AppError::OperationFailed("未找到主显示器".to_string()))
}

/// 获取显示器列表（Linux 实现）
///
/// **验证: 需求 17.1**
#[cfg(target_os = "linux")]
pub fn get_monitors_linux() -> Result<Vec<MonitorInfo>> {
    use x11::xlib::*;
    use std::ptr;
    
    unsafe {
        let display = XOpenDisplay(ptr::null());
        if display.is_null() {
            return Err(crate::error::AppError::OperationFailed(
                "无法打开 X11 显示".to_string()
            ));
        }
        
        let screen = XDefaultScreen(display);
        let root = XRootWindow(display, screen);
        
        // 获取屏幕尺寸
        let width = XDisplayWidth(display, screen);
        let height = XDisplayHeight(display, screen);
        
        XCloseDisplay(display);
        
        // 简化实现：返回单个主显示器
        Ok(vec![MonitorInfo {
            id: 0,
            name: "Primary".to_string(),
            bounds: crate::models::common::Rect::new(0, 0, width as u32, height as u32),
            work_area: crate::models::common::Rect::new(0, 0, width as u32, height as u32),
            is_primary: true,
            scale_factor: 1.0,
        }])
    }
}

/// 获取主显示器信息（Linux 实现）
///
/// **验证: 需求 17.5**
#[cfg(target_os = "linux")]
pub fn get_primary_monitor_linux() -> Result<MonitorInfo> {
    let monitors = get_monitors_linux()?;
    
    monitors
        .into_iter()
        .find(|m| m.is_primary)
        .ok_or_else(|| crate::error::AppError::OperationFailed("未找到主显示器".to_string()))
}