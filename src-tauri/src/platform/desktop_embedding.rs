//! 桌面层级嵌入抽象 trait
//!
//! 定义跨平台桌面嵌入功能的接口

use crate::error::Result;
use crate::models::common::{MonitorInfo, Rect};
use std::fmt::Debug;

/// 窗口句柄
///
/// 封装不同平台的窗口句柄类型
#[derive(Debug, Clone, Copy)]
pub enum WindowHandle {
    /// Windows HWND
    #[cfg(target_os = "windows")]
    Windows(isize),
    
    /// X11 窗口 ID
    #[cfg(target_os = "linux")]
    X11(u64),
    
    /// Wayland/GTK 窗口指针（不透明句柄）
    #[cfg(target_os = "linux")]
    Wayland(*mut std::ffi::c_void),
}

// 实现 Send 和 Sync 以支持跨线程使用
#[cfg(target_os = "linux")]
unsafe impl Send for WindowHandle {}
#[cfg(target_os = "linux")]
unsafe impl Sync for WindowHandle {}

/// 桌面事件类型
#[derive(Debug, Clone)]
pub enum DesktopEvent {
    /// 桌面区域大小改变
    WorkAreaChanged {
        /// 显示器 ID
        monitor_id: u32,
        /// 新的工作区域
        new_area: Rect,
    },
    /// 显示器连接
    MonitorConnected(MonitorInfo),
    /// 显示器断开
    MonitorDisconnected {
        /// 显示器 ID
        monitor_id: u32,
    },
    /// 虚拟桌面切换
    VirtualDesktopChanged {
        /// 新的虚拟桌面 ID
        desktop_id: u32,
    },
    /// 桌面图标变化
    IconsChanged,
}

/// 桌面层级嵌入 trait
///
/// 定义跨平台桌面嵌入功能的接口
///
/// # 验证需求
/// - 19.3: Windows 系统实现桌面层级嵌入
/// - 19.4: Linux 系统实现桌面层级嵌入
pub trait DesktopEmbedding: Send + Sync + Debug {
    /// 嵌入桌面层级
    ///
    /// 将窗口嵌入到桌面壁纸和图标层之间
    ///
    /// # 参数
    /// - `window_handle`: 窗口句柄
    ///
    /// # 返回
    /// 成功返回 Ok(())，失败返回错误
    ///
    /// # 验证需求
    /// - 1.1: 窗口层级设置为桌面壁纸层级之上的第一个可用层级
    /// - 19.3: Windows 系统实现桌面层级嵌入
    /// - 19.4: Linux 系统实现桌面层级嵌入
    fn embed(&self, window_handle: WindowHandle) -> Result<()>;
    
    /// 从桌面层级分离
    ///
    /// 将窗口从桌面层级中分离，恢复为普通窗口
    ///
    /// # 参数
    /// - `window_handle`: 窗口句柄
    ///
    /// # 返回
    /// 成功返回 Ok(())，失败返回错误
    fn detach(&self, window_handle: WindowHandle) -> Result<()>;
    
    /// 检查是否支持桌面嵌入
    ///
    /// # 返回
    /// 支持返回 true，否则返回 false
    ///
    /// # 验证需求
    /// - 19.5: 当前系统不支持桌面层级嵌入时返回 false
    fn is_supported(&self) -> bool;
    
    /// 获取桌面工作区域
    ///
    /// 获取指定显示器的工作区域（排除任务栏等）
    ///
    /// # 参数
    /// - `monitor_id`: 显示器 ID，None 表示主显示器
    ///
    /// # 返回
    /// 成功返回工作区域矩形，失败返回错误
    ///
    /// # 验证需求
    /// - 1.2: 窗口位置与系统桌面区域重合（允许 0-2 像素容差）
    fn get_work_area(&self, monitor_id: Option<u32>) -> Result<Rect>;
    
    /// 获取所有显示器信息
    ///
    /// # 返回
    /// 成功返回显示器信息列表，失败返回错误
    ///
    /// # 验证需求
    /// - 17.1: 为每个显示器创建独立的栅栏管理区域
    fn get_monitors(&self) -> Result<Vec<MonitorInfo>>;
    
    /// 隐藏系统桌面图标
    ///
    /// # 返回
    /// 成功返回 Ok(())，失败返回错误
    ///
    /// # 验证需求
    /// - 3.1: 隐藏系统默认桌面图标
    fn hide_system_icons(&self) -> Result<()>;
    
    /// 恢复系统桌面图标
    ///
    /// # 返回
    /// 成功返回 Ok(())，失败返回错误
    ///
    /// # 验证需求
    /// - 3.2: 恢复系统默认桌面图标的显示
    fn show_system_icons(&self) -> Result<()>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_desktop_event_debug() {
        let event = DesktopEvent::WorkAreaChanged {
            monitor_id: 0,
            new_area: Rect::new(0, 0, 1920, 1080),
        };
        assert!(format!("{:?}", event).contains("WorkAreaChanged"));
    }

    #[test]
    fn test_window_handle_debug() {
        #[cfg(target_os = "windows")]
        {
            let handle = WindowHandle::Windows(12345);
            assert!(format!("{:?}", handle).contains("Windows"));
        }
    }
}
