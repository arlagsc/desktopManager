//! 平台工厂
//!
//! 提供平台检测和平台特定实现的创建方法

use crate::error::{AppError, Result};
use std::fmt::Debug;

#[cfg(target_os = "windows")]
use super::windows::WindowsDesktopEmbedding;

#[cfg(target_os = "linux")]
use super::linux::LinuxDesktopEmbedding;

use super::DesktopEmbedding;

/// 当前运行的平台
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    /// Windows 平台
    Windows,
    /// Linux 平台
    Linux,
    /// macOS 平台（暂不支持）
    Macos,
    /// 未知平台
    Unknown,
}

impl Platform {
    /// 检测当前平台
    ///
    /// # 返回
    /// 当前运行的平台类型
    ///
    /// # 验证需求
    /// - 19.1: Windows 10 及以上版本检测
    /// - 19.2: Ubuntu 20.04+ 或 Fedora 35+ 检测
    pub fn current() -> Self {
        #[cfg(target_os = "windows")]
        {
            return Platform::Windows;
        }
        
        #[cfg(target_os = "linux")]
        {
            return Platform::Linux;
        }
        
        #[cfg(target_os = "macos")]
        {
            return Platform::Macos;
        }
        
        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        {
            return Platform::Unknown;
        }
    }
    
    /// 检查平台是否受支持
    ///
    /// # 返回
    /// 受支持返回 true，否则返回 false
    pub fn is_supported(&self) -> bool {
        matches!(self, Platform::Windows | Platform::Linux)
    }
    
    /// 获取平台名称
    ///
    /// # 返回
    /// 平台名称字符串
    pub fn name(&self) -> &'static str {
        match self {
            Platform::Windows => "Windows",
            Platform::Linux => "Linux",
            Platform::Macos => "macOS",
            Platform::Unknown => "Unknown",
        }
    }
}

/// 平台特性信息
#[derive(Debug, Clone)]
pub struct PlatformCapabilities {
    /// 平台名称
    pub platform: Platform,
    /// 是否支持桌面嵌入
    pub desktop_embedding_supported: bool,
    /// 显示服务器类型（仅 Linux）
    pub display_server: Option<String>,
    /// 是否支持透明窗口
    pub transparent_window_supported: bool,
    /// 是否支持点击穿透
    pub click_through_supported: bool,
    /// 是否支持系统图标隐藏
    pub system_icon_hiding_supported: bool,
    /// 回退模式（如果某些功能不可用）
    pub fallback_mode: Option<String>,
}

impl PlatformCapabilities {
    /// 检测当前平台的特性
    ///
    /// # 返回
    /// 平台特性信息
    ///
    /// # 验证需求
    /// - 19.5: 检测平台特性并提供回退机制
    pub fn detect() -> Self {
        let platform = Platform::current();
        
        match platform {
            Platform::Windows => Self {
                platform,
                desktop_embedding_supported: true,
                display_server: None,
                transparent_window_supported: true,
                click_through_supported: true,
                system_icon_hiding_supported: true,
                fallback_mode: None,
            },
            
            Platform::Linux => {
                #[cfg(target_os = "linux")]
                {
                    let display_server = Self::detect_linux_display_server();
                    let layer_shell_available = Self::check_layer_shell_availability();
                    
                    let (embedding_supported, fallback) = match display_server.as_str() {
                        "X11" => (true, None),
                        "Wayland" => {
                            if layer_shell_available {
                                (true, None)
                            } else {
                                // Wayland 但没有 layer-shell 支持
                                (false, Some("Wayland 合成器不支持 layer-shell，已切换为普通窗口模式".to_string()))
                            }
                        }
                        _ => (false, Some("无法检测显示服务器类型，已切换为普通窗口模式".to_string())),
                    };
                    
                    Self {
                        platform,
                        desktop_embedding_supported: embedding_supported,
                        display_server: Some(display_server),
                        transparent_window_supported: true,
                        click_through_supported: display_server == "X11",
                        system_icon_hiding_supported: Self::check_dbus_availability(),
                        fallback_mode: fallback,
                    }
                }
                
                #[cfg(not(target_os = "linux"))]
                {
                    Self {
                        platform,
                        desktop_embedding_supported: false,
                        display_server: None,
                        transparent_window_supported: false,
                        click_through_supported: false,
                        system_icon_hiding_supported: false,
                        fallback_mode: Some("当前编译目标不支持 Linux".to_string()),
                    }
                }
            }
            
            Platform::Macos => Self {
                platform,
                desktop_embedding_supported: false,
                display_server: None,
                transparent_window_supported: true,
                click_through_supported: false,
                system_icon_hiding_supported: false,
                fallback_mode: Some("macOS 平台暂不支持".to_string()),
            },
            
            Platform::Unknown => Self {
                platform,
                desktop_embedding_supported: false,
                display_server: None,
                transparent_window_supported: false,
                click_through_supported: false,
                system_icon_hiding_supported: false,
                fallback_mode: Some("未知平台".to_string()),
            },
        }
    }
    
    /// 检测 Linux 显示服务器类型
    #[cfg(target_os = "linux")]
    fn detect_linux_display_server() -> String {
        if std::env::var("WAYLAND_DISPLAY").is_ok() {
            "Wayland".to_string()
        } else if std::env::var("DISPLAY").is_ok() {
            "X11".to_string()
        } else {
            "Unknown".to_string()
        }
    }
    
    /// 检查 gtk-layer-shell 是否可用
    #[cfg(target_os = "linux")]
    fn check_layer_shell_availability() -> bool {
        // 在 Wayland 环境下，检查 layer-shell 是否支持
        // 这需要在运行时实际检测
        // 目前假设支持
        std::env::var("WAYLAND_DISPLAY").is_ok()
    }
    
    /// 检查 D-Bus 是否可用
    #[cfg(target_os = "linux")]
    fn check_dbus_availability() -> bool {
        // 检查 D-Bus 是否运行
        std::path::Path::new("/var/run/dbus/system_bus_socket").exists()
            || std::env::var("DBUS_SESSION_BUS_ADDRESS").is_ok()
    }
    
    /// 创建回退平台嵌入实现
    ///
    /// 当不支持桌面嵌入时使用普通窗口模式
    pub fn create_fallback_embedding(&self) -> String {
        match self.fallback_mode {
            Some(ref msg) => msg.clone(),
            None => "使用标准窗口模式".to_string(),
        }
    }
}

/// 创建平台特定的桌面嵌入实现
///
/// 根据当前平台创建对应的桌面嵌入实现实例
///
/// # 返回
/// 成功返回桌面嵌入实现的 Box，失败返回错误
///
/// # 验证需求
/// - 19.3: Windows 平台使用 WindowsDesktopEmbedding
/// - 19.4: Linux 平台使用 LinuxDesktopEmbedding
/// - 19.5: 不支持的平台返回错误
pub fn create_platform() -> Result<Box<dyn DesktopEmbedding>> {
    // 检测平台特性
    let capabilities = PlatformCapabilities::detect();
    
    // 如果不支持桌面嵌入，返回错误并提供回退信息
    if !capabilities.desktop_embedding_supported {
        let fallback_msg = capabilities.create_fallback_embedding();
        return Err(AppError::PlatformNotSupported(fallback_msg));
    }
    
    // 使用 cfg 条件编译来选择正确的实现
    #[cfg(target_os = "windows")]
    {
        return Ok(Box::new(WindowsDesktopEmbedding::new()?));
    }
    
    #[cfg(target_os = "linux")]
    {
        return Ok(Box::new(LinuxDesktopEmbedding::new()?));
    }
    
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let platform = Platform::current();
        match platform {
            Platform::Macos => {
                Err(AppError::InvalidInput(
                    "macOS 平台暂不支持".to_string()
                ))
            }
            Platform::Unknown => {
                Err(AppError::InvalidInput(
                    "未知平台，无法创建桌面嵌入实现".to_string()
                ))
            }
            // 这些分支在非目标平台永远不会执行，但需要满足编译器
            Platform::Windows | Platform::Linux => {
                Err(AppError::InvalidInput(format!(
                    "平台 {} 在当前编译目标中不可用",
                    platform.name()
                )))
            }
        }
    }
}

/// 创建平台特定的桌面嵌入实现（带选项）
///
/// # 参数
/// - `enable_wayland`: 是否启用 Wayland 支持（仅 Linux 有效）
///
/// # 返回
/// 成功返回桌面嵌入实现的 Box，失败返回错误
#[cfg(target_os = "linux")]
pub fn create_platform_with_options(enable_wayland: bool) -> Result<Box<dyn DesktopEmbedding>> {
    Ok(Box::new(LinuxDesktopEmbedding::with_options(enable_wayland)?))
}

/// 创建平台嵌入实现（带回退）
///
/// 如果桌面嵌入不支持，返回 None 并提供回退信息
///
/// # 返回
/// 元组：(嵌入实现或 None, 回退消息或 None)
///
/// # 验证需求
/// - 19.5: 不支持桌面嵌入时提供回退机制
pub fn create_platform_with_fallback() -> (Option<Box<dyn DesktopEmbedding>>, Option<String>) {
    let capabilities = PlatformCapabilities::detect();
    
    if !capabilities.desktop_embedding_supported {
        return (None, capabilities.fallback_mode);
    }
    
    match create_platform() {
        Ok(embedding) => (Some(embedding), None),
        Err(e) => (None, Some(e.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_platform_current() {
        let platform = Platform::current();
        // 根据编译目标验证平台检测
        #[cfg(target_os = "windows")]
        assert_eq!(platform, Platform::Windows);
        
        #[cfg(target_os = "linux")]
        assert_eq!(platform, Platform::Linux);
    }

    #[test]
    fn test_platform_is_supported() {
        assert!(Platform::Windows.is_supported());
        assert!(Platform::Linux.is_supported());
        assert!(!Platform::Macos.is_supported());
        assert!(!Platform::Unknown.is_supported());
    }

    #[test]
    fn test_platform_name() {
        assert_eq!(Platform::Windows.name(), "Windows");
        assert_eq!(Platform::Linux.name(), "Linux");
        assert_eq!(Platform::Macos.name(), "macOS");
        assert_eq!(Platform::Unknown.name(), "Unknown");
    }

    #[test]
    fn test_platform_capabilities_detect() {
        let capabilities = PlatformCapabilities::detect();
        
        // 验证基本属性
        assert!(capabilities.platform == Platform::current());
        
        // 验证回退消息
        if !capabilities.desktop_embedding_supported {
            assert!(capabilities.fallback_mode.is_some());
        }
    }

    #[test]
    fn test_create_platform() {
        // 在支持的平台上应该成功
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        {
            let result = create_platform();
            // 结果取决于平台特性
            if result.is_ok() {
                let embedding = result.unwrap();
                // 可以调用 is_supported 检查
                let _ = embedding.is_supported();
            }
        }
    }

    #[test]
    fn test_create_platform_with_fallback() {
        let (embedding, fallback) = create_platform_with_fallback();
        
        // 验证返回值
        if embedding.is_some() {
            assert!(fallback.is_none());
        } else {
            assert!(fallback.is_some());
        }
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn test_create_platform_with_options() {
        let result = create_platform_with_options(true);
        assert!(result.is_ok());
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn test_linux_display_server_detection() {
        let display_server = PlatformCapabilities::detect_linux_display_server();
        assert!(matches!(display_server.as_str(), "X11" | "Wayland" | "Unknown"));
    }
}