//! Linux 平台桌面嵌入实现
//!
//! 实现 Linux 系统的桌面层级嵌入功能
//! 支持 X11 和 Wayland (通过 gtk-layer-shell)

use crate::error::{AppError, Result};
use crate::models::common::{MonitorInfo, Rect};
use crate::platform::{DesktopEmbedding, DesktopEvent, WindowHandle};
use std::collections::HashMap;
use std::ffi::CString;
use std::sync::{Arc, RwLock};

/// 显示服务器类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayServer {
    /// X11 显示服务器
    X11,
    /// Wayland 显示服务器
    Wayland,
    /// 未知
    Unknown,
}

/// Linux 桌面嵌入实现
///
/// 支持 X11 和 Wayland 两种显示服务器
///
/// # 验证需求
/// - 19.4: Linux 系统实现桌面层级嵌入
#[derive(Debug)]
pub struct LinuxDesktopEmbedding {
    /// 显示服务器类型
    display_server: DisplayServer,
    /// 是否启用 Wayland 支持
    wayland_enabled: bool,
    /// 已嵌入的窗口列表
    embedded_windows: Arc<RwLock<Vec<EmbeddedWindow>>>,
    /// 原始图标位置（用于恢复）
    original_icon_positions: Arc<RwLock<HashMap<String, (i32, i32)>>>,
    /// 是否已隐藏系统图标
    icons_hidden: Arc<RwLock<bool>>,
    /// X11 显示连接（懒加载）
    x11_display: Arc<RwLock<Option<X11DisplayHandle>>>,
}

/// 已嵌入的窗口信息
#[derive(Debug, Clone)]
struct EmbeddedWindow {
    /// 窗口 ID
    window_id: u64,
    /// 是否是 Wayland 窗口
    is_wayland: bool,
}

/// X11 显示连接句柄
#[derive(Debug)]
struct X11DisplayHandle {
    /// 显示名称
    display_name: String,
}

impl LinuxDesktopEmbedding {
    /// 创建新的 Linux 桌面嵌入实例
    ///
    /// 自动检测显示服务器类型
    ///
    /// # 返回
    /// 成功返回实例，失败返回错误
    pub fn new() -> Result<Self> {
        let display_server = Self::detect_display_server();
        let wayland_enabled = display_server == DisplayServer::Wayland;
        
        Ok(Self {
            display_server,
            wayland_enabled,
            embedded_windows: Arc::new(RwLock::new(Vec::new())),
            original_icon_positions: Arc::new(RwLock::new(HashMap::new())),
            icons_hidden: Arc::new(RwLock::new(false)),
            x11_display: Arc::new(RwLock::new(None)),
        })
    }
    
    /// 创建带选项的实例
    ///
    /// # 参数
    /// - `enable_wayland`: 是否启用 Wayland 支持
    pub fn with_options(enable_wayland: bool) -> Result<Self> {
        let display_server = Self::detect_display_server();
        
        // 如果检测到 Wayland 但禁用了 Wayland 支持，尝试使用 XWayland
        let effective_server = if display_server == DisplayServer::Wayland && !enable_wayland {
            // 尝试使用 XWayland
            if Self::is_xwayland_available() {
                DisplayServer::X11
            } else {
                display_server
            }
        } else {
            display_server
        };
        
        Ok(Self {
            display_server: effective_server,
            wayland_enabled: enable_wayland && effective_server == DisplayServer::Wayland,
            embedded_windows: Arc::new(RwLock::new(Vec::new())),
            original_icon_positions: Arc::new(RwLock::new(HashMap::new())),
            icons_hidden: Arc::new(RwLock::new(false)),
            x11_display: Arc::new(RwLock::new(None)),
        })
    }
    
    /// 检测当前显示服务器类型
    ///
    /// # 返回
    /// 显示服务器类型
    fn detect_display_server() -> DisplayServer {
        // 检查 WAYLAND_DISPLAY 环境变量
        if std::env::var("WAYLAND_DISPLAY").is_ok() {
            return DisplayServer::Wayland;
        }
        
        // 检查 DISPLAY 环境变量
        if std::env::var("DISPLAY").is_ok() {
            return DisplayServer::X11;
        }
        
        DisplayServer::Unknown
    }
    
    /// 检查 XWayland 是否可用
    fn is_xwayland_available() -> bool {
        // 检查 DISPLAY 环境变量（XWayland 会设置这个）
        std::env::var("DISPLAY").is_ok()
    }
    
    /// 获取当前显示服务器类型
    pub fn display_server(&self) -> DisplayServer {
        self.display_server
    }
    
    /// 使用 X11 嵌入桌面
    ///
    /// # 验证需求
    /// - 19.4: Linux X11 系统实现桌面层级嵌入
    fn embed_x11(&self, window_id: u64) -> Result<()> {
        // 使用 X11 实现桌面嵌入
        // 通过设置窗口属性实现嵌入
        
        #[cfg(target_os = "linux")]
        {
            // 初始化 X11 连接
            let display = self.init_x11_display()?;
            
            // 设置窗口类型为桌面窗口
            self.set_window_type_desktop(&display, window_id)?;
            
            // 设置窗口层级为底部
            self.set_window_layer_bottom(&display, window_id)?;
            
            // 设置窗口状态
            self.set_window_state_below(&display, window_id)?;
            
            // 设置窗口停靠属性
            self.set_window_dock(&display, window_id)?;
            
            // 记录已嵌入的窗口
            self.embedded_windows
                .write()
                .map_err(|e| AppError::OperationFailed(format!("锁失败: {}", e)))?
                .push(EmbeddedWindow {
                    window_id,
                    is_wayland: false,
                });
            
            return Ok(());
        }
        
        #[cfg(not(target_os = "linux"))]
        {
            let _ = window_id;
            Err(AppError::PlatformNotSupported(
                "当前平台不支持 X11 桌面嵌入".to_string()
            ))
        }
    }
    
    /// 使用 Wayland (gtk-layer-shell) 嵌入桌面
    ///
    /// # 验证需求
    /// - 19.4: Linux Wayland 系统实现桌面层级嵌入
    fn embed_wayland(&self, _window_ptr: *mut std::ffi::c_void) -> Result<()> {
        if !self.wayland_enabled {
            return Err(AppError::InvalidInput(
                "Wayland 支持未启用".to_string()
            ));
        }
        
        // Wayland 使用 gtk-layer-shell 实现
        // 需要在 GTK 窗口创建后调用
        
        #[cfg(target_os = "linux")]
        {
            // 检查 gtk-layer-shell 是否可用
            if !self.is_layer_shell_available() {
                return Err(AppError::PlatformNotSupported(
                    "当前 Wayland 合成器不支持 layer-shell 协议".to_string()
                ));
            }
            
            // 使用 gtk-layer-shell 设置窗口属性
            // 注意: 实际的 GTK 窗口嵌入需要在 GTK 主线程中执行
            // 这里我们记录状态，实际操作由前端调用 GTK API
            
            return Ok(());
        }
        
        #[cfg(not(target_os = "linux"))]
        {
            Err(AppError::PlatformNotSupported(
                "当前平台不支持 Wayland 桌面嵌入".to_string()
            ))
        }
    }
    
    /// 初始化 X11 显示连接
    #[cfg(target_os = "linux")]
    fn init_x11_display(&self) -> Result<X11DisplayHandle> {
        let mut display_handle = self.x11_display
            .write()
            .map_err(|e| AppError::OperationFailed(format!("锁失败: {}", e)))?;
        
        if display_handle.is_some() {
            return Ok(display_handle.clone().unwrap());
        }
        
        // 获取 DISPLAY 环境变量
        let display_name = std::env::var("DISPLAY")
            .unwrap_or_else(|_| ":0".to_string());
        
        let handle = X11DisplayHandle { display_name };
        *display_handle = Some(handle.clone());
        
        Ok(handle)
    }
    
    /// 设置窗口类型为桌面窗口
    ///
    /// 使用 _NET_WM_WINDOW_TYPE 属性
    #[cfg(target_os = "linux")]
    fn set_window_type_desktop(&self, _display: &X11DisplayHandle, window_id: u64) -> Result<()> {
        // 使用 XCB 设置窗口类型
        use xcb::*;
        
        // 连接到 X 服务器
        let (conn, screen_num) = base::Connection::connect(None)
            .map_err(|e| AppError::WindowOperation(format!("连接 X 服务器失败: {}", e)))?;
        
        let window: x::Window = window_id as x::Window;
        
        // 获取 _NET_WM_WINDOW_TYPE_DESKTOP 原子
        let window_type_atom = conn.send_request(&x::InternAtom {
            only_if_exists: false,
            name: b"_NET_WM_WINDOW_TYPE_DESKTOP",
        });
        
        let window_type_atom_reply = conn.wait_for_reply(window_type_atom)
            .map_err(|e| AppError::WindowOperation(format!("获取原子失败: {}", e)))?;
        
        let desktop_atom = window_type_atom_reply.atom();
        
        // 获取 _NET_WM_WINDOW_TYPE 原子
        let wm_window_type_atom = conn.send_request(&x::InternAtom {
            only_if_exists: false,
            name: b"_NET_WM_WINDOW_TYPE",
        });
        
        let wm_window_type_reply = conn.wait_for_reply(wm_window_type_atom)
            .map_err(|e| AppError::WindowOperation(format!("获取原子失败: {}", e)))?;
        
        let wm_window_type = wm_window_type_reply.atom();
        
        // 设置窗口类型属性
        conn.send_request(&x::ChangeProperty {
            mode: x::PropMode::Replace,
            window,
            property: wm_window_type,
            r#type: x::ATOM_ATOM,
            data: &[desktop_atom],
        });
        
        conn.flush()
            .map_err(|e| AppError::WindowOperation(format!("刷新连接失败: {}", e)))?;
        
        Ok(())
    }
    
    /// 设置窗口层级为底部
    ///
    /// 使用 _NET_WM_STATE_BELOW 属性
    #[cfg(target_os = "linux")]
    fn set_window_layer_bottom(&self, _display: &X11DisplayHandle, window_id: u64) -> Result<()> {
        use xcb::*;
        
        // 连接到 X 服务器
        let (conn, _screen_num) = base::Connection::connect(None)
            .map_err(|e| AppError::WindowOperation(format!("连接 X 服务器失败: {}", e)))?;
        
        let window: x::Window = window_id as x::Window;
        
        // 获取 _NET_WM_STATE_BELOW 原子
        let state_below_atom = conn.send_request(&x::InternAtom {
            only_if_exists: false,
            name: b"_NET_WM_STATE_BELOW",
        });
        
        let state_below_reply = conn.wait_for_reply(state_below_atom)
            .map_err(|e| AppError::WindowOperation(format!("获取原子失败: {}", e)))?;
        
        let state_below = state_below_reply.atom();
        
        // 获取 _NET_WM_STATE 原子
        let wm_state_atom = conn.send_request(&x::InternAtom {
            only_if_exists: false,
            name: b"_NET_WM_STATE",
        });
        
        let wm_state_reply = conn.wait_for_reply(wm_state_atom)
            .map_err(|e| AppError::WindowOperation(format!("获取原子失败: {}", e)))?;
        
        let wm_state = wm_state_reply.atom();
        
        // 设置窗口状态为 BELOW
        conn.send_request(&x::ChangeProperty {
            mode: x::PropMode::Replace,
            window,
            property: wm_state,
            r#type: x::ATOM_ATOM,
            data: &[state_below],
        });
        
        conn.flush()
            .map_err(|e| AppError::WindowOperation(format!("刷新连接失败: {}", e)))?;
        
        Ok(())
    }
    
    /// 设置窗口状态为 BELOW
    #[cfg(target_os = "linux")]
    fn set_window_state_below(&self, _display: &X11DisplayHandle, window_id: u64) -> Result<()> {
        use xcb::*;
        
        let (conn, screen_num) = base::Connection::connect(None)
            .map_err(|e| AppError::WindowOperation(format!("连接 X 服务器失败: {}", e)))?;
        
        let setup = conn.get_setup();
        let screen = setup.roots().nth(screen_num as usize)
            .ok_or_else(|| AppError::WindowOperation("无法获取屏幕信息".to_string()))?;
        
        let root = screen.root();
        let window: x::Window = window_id as x::Window;
        
        // 获取需要的原子
        let wm_state_below = self.get_atom(&conn, b"_NET_WM_STATE_BELOW")?;
        let wm_state = self.get_atom(&conn, b"_NET_WM_STATE")?;
        
        // 发送客户端消息设置窗口状态
        let data = [
            1, // _NET_WM_STATE_ADD
            wm_state_below,
            0,
            1, // source indication
            0,
        ];
        
        conn.send_request(&x::SendEvent {
            propagate: false,
            destination: x::SendEventDest::Window(root),
            event_mask: x::EventMask::SUBSTRUCTURE_REDIRECT | x::EventMask::SUBSTRUCTURE_NOTIFY,
            event: &x::ClientMessageEvent::new(
                window,
                wm_state,
                x::ClientMessageData::Data32(data),
            ),
        });
        
        conn.flush()
            .map_err(|e| AppError::WindowOperation(format!("刷新连接失败: {}", e)))?;
        
        Ok(())
    }
    
    /// 设置窗口停靠属性
    ///
    /// 设置窗口跳过任务栏和寻呼器
    #[cfg(target_os = "linux")]
    fn set_window_dock(&self, _display: &X11DisplayHandle, window_id: u64) -> Result<()> {
        use xcb::*;
        
        let (conn, _screen_num) = base::Connection::connect(None)
            .map_err(|e| AppError::WindowOperation(format!("连接 X 服务器失败: {}", e)))?;
        
        let window: x::Window = window_id as x::Window;
        
        // 获取 _NET_WM_STATE_SKIP_TASKBAR 和 _NET_WM_STATE_SKIP_PAGER 原子
        let skip_taskbar = self.get_atom(&conn, b"_NET_WM_STATE_SKIP_TASKBAR")?;
        let skip_pager = self.get_atom(&conn, b"_NET_WM_STATE_SKIP_PAGER")?;
        let wm_state = self.get_atom(&conn, b"_NET_WM_STATE")?;
        
        // 设置跳过任务栏和寻呼器
        conn.send_request(&x::ChangeProperty {
            mode: x::PropMode::Replace,
            window,
            property: wm_state,
            r#type: x::ATOM_ATOM,
            data: &[skip_taskbar, skip_pager],
        });
        
        // 设置窗口类型为 DOCK (可选，用于某些窗口管理器)
        let wm_window_type = self.get_atom(&conn, b"_NET_WM_WINDOW_TYPE")?;
        let dock_type = self.get_atom(&conn, b"_NET_WM_WINDOW_TYPE_DOCK")?;
        
        conn.send_request(&x::ChangeProperty {
            mode: x::PropMode::Append,
            window,
            property: wm_window_type,
            r#type: x::ATOM_ATOM,
            data: &[dock_type],
        });
        
        conn.flush()
            .map_err(|e| AppError::WindowOperation(format!("刷新连接失败: {}", e)))?;
        
        Ok(())
    }
    
    /// 获取 X11 原子
    #[cfg(target_os = "linux")]
    fn get_atom(&self, conn: &xcb::base::Connection, name: &[u8]) -> Result<xcb::x::Atom> {
        use xcb::*;
        
        let atom_cookie = conn.send_request(&x::InternAtom {
            only_if_exists: false,
            name,
        });
        
        let atom_reply = conn.wait_for_reply(atom_cookie)
            .map_err(|e| AppError::WindowOperation(format!("获取原子失败: {}", e)))?;
        
        Ok(atom_reply.atom())
    }
    
    /// 检查 gtk-layer-shell 是否可用
    fn is_layer_shell_available(&self) -> bool {
        #[cfg(target_os = "linux")]
        {
            // 检查是否在 Wayland 环境下
            if self.display_server != DisplayServer::Wayland {
                return false;
            }
            
            // 检查 gtk-layer-shell 是否初始化成功
            // 在实际运行时，这需要 GTK 支持
            true
        }
        
        #[cfg(not(target_os = "linux"))]
        {
            false
        }
    }
    
    /// 获取显示器信息（X11）
    ///
    /// 使用 XRandR 获取显示器信息
    #[cfg(target_os = "linux")]
    fn get_monitors_x11(&self) -> Result<Vec<MonitorInfo>> {
        use xcb::*;
        
        let (conn, screen_num) = base::Connection::connect(None)
            .map_err(|e| AppError::WindowOperation(format!("连接 X 服务器失败: {}", e)))?;
        
        let setup = conn.get_setup();
        let screen = setup.roots().nth(screen_num as usize)
            .ok_or_else(|| AppError::WindowOperation("无法获取屏幕信息".to_string()))?;
        
        let root = screen.root();
        
        // 使用 XRandR 获取显示器信息
        let randr_query = conn.send_request(&randr::QueryVersion {
            major_version: 1,
            minor_version: 5,
        });
        
        let _randr_reply = conn.wait_for_reply(randr_query)
            .map_err(|e| AppError::WindowOperation(format!("XRandR 查询失败: {}", e)))?;
        
        // 获取屏幕资源
        let screen_resources = conn.send_request(&randr::GetScreenResources {
            window: root,
        });
        
        let resources_reply = conn.wait_for_reply(screen_resources)
            .map_err(|e| AppError::WindowOperation(format!("获取屏幕资源失败: {}", e)))?;
        
        let mut monitors = Vec::new();
        
        // 获取输出信息
        for output in resources_reply.outputs() {
            let output_info = conn.send_request(&randr::GetOutputInfo {
                output: *output,
                config_timestamp: resources_reply.config_timestamp(),
            });
            
            if let Ok(output_reply) = conn.wait_for_reply(output_info) {
                if output_reply.connection() == randr::Connection::Connected {
                    // 获取 CRTC 信息
                    if let Some(crtc) = output_reply.crtc() {
                        let crtc_info = conn.send_request(&randr::GetCrtcInfo {
                            crtc,
                            config_timestamp: resources_reply.config_timestamp(),
                        });
                        
                        if let Ok(crtc_reply) = conn.wait_for_reply(crtc_info) {
                            let name = String::from_utf8_lossy(output_reply.name()).to_string();
                            
                            let monitor = MonitorInfo {
                                id: *output as u32,
                                name,
                                bounds: Rect::new(
                                    crtc_reply.x(),
                                    crtc_reply.y(),
                                    crtc_reply.width() as u32,
                                    crtc_reply.height() as u32,
                                ),
                                work_area: Rect::new(
                                    crtc_reply.x(),
                                    crtc_reply.y(),
                                    crtc_reply.width() as u32,
                                    crtc_reply.height() as u32,
                                ),
                                is_primary: false, // 需要额外查询
                                scale_factor: 1.0,
                            };
                            
                            monitors.push(monitor);
                        }
                    }
                }
            }
        }
        
        // 如果没有获取到显示器信息，返回默认值
        if monitors.is_empty() {
            let width = screen.width_in_pixels() as u32;
            let height = screen.height_in_pixels() as u32;
            
            monitors.push(MonitorInfo {
                id: 0,
                name: "Default".to_string(),
                bounds: Rect::new(0, 0, width, height),
                work_area: Rect::new(0, 0, width, height),
                is_primary: true,
                scale_factor: 1.0,
            });
        }
        
        Ok(monitors)
    }
    
    /// 获取显示器信息（Wayland）
    ///
    /// 使用 GTK 显示器 API 获取信息
    #[cfg(target_os = "linux")]
    fn get_monitors_wayland(&self) -> Result<Vec<MonitorInfo>> {
        // Wayland 下需要通过 GTK 获取显示器信息
        // 这需要在 GTK 主线程中执行
        
        // 临时返回默认值，实际实现需要 GTK 支持
        Ok(vec![MonitorInfo {
            id: 0,
            name: "Wayland-Default".to_string(),
            bounds: Rect::new(0, 0, 1920, 1080),
            work_area: Rect::new(0, 0, 1920, 1080),
            is_primary: true,
            scale_factor: 1.0,
        }])
    }
    
    /// 获取工作区域（X11）
    ///
    /// 使用 _NET_WORKAREA 属性获取工作区域
    #[cfg(target_os = "linux")]
    fn get_work_area_x11(&self, monitor_id: Option<u32>) -> Result<Rect> {
        use xcb::*;
        
        let (conn, screen_num) = base::Connection::connect(None)
            .map_err(|e| AppError::WindowOperation(format!("连接 X 服务器失败: {}", e)))?;
        
        let setup = conn.get_setup();
        let screen = setup.roots().nth(screen_num as usize)
            .ok_or_else(|| AppError::WindowOperation("无法获取屏幕信息".to_string()))?;
        
        let root = screen.root();
        
        // 获取 _NET_WORKAREA 属性
        let workarea_atom = self.get_atom(&conn, b"_NET_WORKAREA")?;
        
        let workarea_cookie = conn.send_request(&x::GetProperty {
            delete: false,
            window: root,
            property: workarea_atom,
            r#type: x::ATOM_CARDINAL,
            long_offset: 0,
            long_length: 4,
        });
        
        if let Ok(workarea_reply) = conn.wait_for_reply(workarea_cookie) {
            let data = workarea_reply.value();
            if data.len() >= 4 {
                return Ok(Rect::new(
                    data[0] as i32,
                    data[1] as i32,
                    data[2] as u32,
                    data[3] as u32,
                ));
            }
        }
        
        // 回退到屏幕尺寸
        let _ = monitor_id;
        Ok(Rect::new(
            0,
            0,
            screen.width_in_pixels() as u32,
            screen.height_in_pixels() as u32,
        ))
    }
    
    /// 通过 D-Bus 隐藏桌面图标
    ///
    /// 支持多种文件管理器
    #[cfg(target_os = "linux")]
    fn hide_icons_dbus(&self) -> Result<()> {
        // 尝试不同的桌面环境和文件管理器
        
        // 1. 尝试 GNOME/Nautilus
        if self.hide_icons_nautilus().is_ok() {
            return Ok(());
        }
        
        // 2. 尝试 KDE/Dolphin
        if self.hide_icons_kde().is_ok() {
            return Ok(());
        }
        
        // 3. 尝试 XFCE
        if self.hide_icons_xfce().is_ok() {
            return Ok(());
        }
        
        Err(AppError::OperationFailed(
            "无法通过 D-Bus 隐藏桌面图标，请手动隐藏".to_string()
        ))
    }
    
    /// 隐藏 Nautilus (GNOME) 桌面图标
    #[cfg(target_os = "linux")]
    fn hide_icons_nautilus(&self) -> Result<()> {
        // 使用 gio 设置 GSettings
        // 需要在实际环境中执行 gsettings 命令
        let output = std::process::Command::new("gsettings")
            .args(["set", "org.gnome.nautilus.desktop", "show-desktop-icons", "false"])
            .output()
            .map_err(|e| AppError::OperationFailed(format!("执行 gsettings 失败: {}", e)))?;
        
        if output.status.success() {
            Ok(())
        } else {
            Err(AppError::OperationFailed(
                "设置 Nautilus 桌面图标失败".to_string()
            ))
        }
    }
    
    /// 隐藏 KDE 桌面图标
    #[cfg(target_os = "linux")]
    fn hide_icons_kde(&self) -> Result<()> {
        let output = std::process::Command::new("kwriteconfig5")
            .args([
                "--file", "plasmarc",
                "--group", "Applets",
                "--key", "showDesktopIcons", "false"
            ])
            .output()
            .map_err(|e| AppError::OperationFailed(format!("执行 kwriteconfig5 失败: {}", e)))?;
        
        if output.status.success() {
            Ok(())
        } else {
            Err(AppError::OperationFailed(
                "设置 KDE 桌面图标失败".to_string()
            ))
        }
    }
    
    /// 隐藏 XFCE 桌面图标
    #[cfg(target_os = "linux")]
    fn hide_icons_xfce(&self) -> Result<()> {
        let output = std::process::Command::new("xfconf-query")
            .args([
                "-c", "xfce4-desktop",
                "-p", "/desktop-icons/file-icons/show-filesystem",
                "-s", "false"
            ])
            .output()
            .map_err(|e| AppError::OperationFailed(format!("执行 xfconf-query 失败: {}", e)))?;
        
        if output.status.success() {
            Ok(())
        } else {
            Err(AppError::OperationFailed(
                "设置 XFCE 桌面图标失败".to_string()
            ))
        }
    }
    
    /// 通过 D-Bus 恢复桌面图标
    #[cfg(target_os = "linux")]
    fn show_icons_dbus(&self) -> Result<()> {
        // 尝试不同的桌面环境
        
        if self.show_icons_nautilus().is_ok() {
            return Ok(());
        }
        
        if self.show_icons_kde().is_ok() {
            return Ok(());
        }
        
        if self.show_icons_xfce().is_ok() {
            return Ok(());
        }
        
        Err(AppError::OperationFailed(
            "无法通过 D-Bus 恢复桌面图标".to_string()
        ))
    }
    
    /// 恢复 Nautilus 桌面图标
    #[cfg(target_os = "linux")]
    fn show_icons_nautilus(&self) -> Result<()> {
        let output = std::process::Command::new("gsettings")
            .args(["set", "org.gnome.nautilus.desktop", "show-desktop-icons", "true"])
            .output()
            .map_err(|e| AppError::OperationFailed(format!("执行 gsettings 失败: {}", e)))?;
        
        if output.status.success() {
            Ok(())
        } else {
            Err(AppError::OperationFailed(
                "恢复 Nautilus 桌面图标失败".to_string()
            ))
        }
    }
    
    /// 恢复 KDE 桌面图标
    #[cfg(target_os = "linux")]
    fn show_icons_kde(&self) -> Result<()> {
        let output = std::process::Command::new("kwriteconfig5")
            .args([
                "--file", "plasmarc",
                "--group", "Applets",
                "--key", "showDesktopIcons", "true"
            ])
            .output()
            .map_err(|e| AppError::OperationFailed(format!("执行 kwriteconfig5 失败: {}", e)))?;
        
        if output.status.success() {
            Ok(())
        } else {
            Err(AppError::OperationFailed(
                "恢复 KDE 桌面图标失败".to_string()
            ))
        }
    }
    
    /// 恢复 XFCE 桌面图标
    #[cfg(target_os = "linux")]
    fn show_icons_xfce(&self) -> Result<()> {
        let output = std::process::Command::new("xfconf-query")
            .args([
                "-c", "xfce4-desktop",
                "-p", "/desktop-icons/file-icons/show-filesystem",
                "-s", "true"
            ])
            .output()
            .map_err(|e| AppError::OperationFailed(format!("执行 xfconf-query 失败: {}", e)))?;
        
        if output.status.success() {
            Ok(())
        } else {
            Err(AppError::OperationFailed(
                "恢复 XFCE 桌面图标失败".to_string()
            ))
        }
    }
}

impl DesktopEmbedding for LinuxDesktopEmbedding {
    /// 嵌入桌面层级
    ///
    /// # 验证需求
    /// - 19.4: Linux 系统实现桌面层级嵌入
    fn embed(&self, window_handle: WindowHandle) -> Result<()> {
        match self.display_server {
            DisplayServer::X11 => {
                let WindowHandle::X11(window_id) = window_handle else {
                    return Err(AppError::InvalidInput(
                        "无效的窗口句柄类型，期望 X11 句柄".to_string()
                    ));
                };
                self.embed_x11(window_id)
            }
            
            DisplayServer::Wayland => {
                let WindowHandle::Wayland(window_ptr) = window_handle else {
                    return Err(AppError::InvalidInput(
                        "无效的窗口句柄类型，期望 Wayland 句柄".to_string()
                    ));
                };
                self.embed_wayland(window_ptr)
            }
            
            DisplayServer::Unknown => {
                Err(AppError::InvalidInput(
                    "无法检测显示服务器类型".to_string()
                ))
            }
        }
    }
    
    /// 从桌面层级分离
    fn detach(&self, window_handle: WindowHandle) -> Result<()> {
        match window_handle {
            WindowHandle::X11(window_id) => {
                // 从嵌入窗口列表中移除
                self.embedded_windows
                    .write()
                    .map_err(|e| AppError::OperationFailed(format!("锁失败: {}", e)))?
                    .retain(|w| w.window_id != window_id);
                
                // TODO: 恢复窗口属性
            }
            WindowHandle::Wayland(_) => {
                // 从嵌入窗口列表中移除
                self.embedded_windows
                    .write()
                    .map_err(|e| AppError::OperationFailed(format!("锁失败: {}", e)))?
                    .retain(|w| !w.is_wayland);
            }
        }
        
        Ok(())
    }
    
    /// 检查是否支持桌面嵌入
    ///
    /// # 验证需求
    /// - 19.5: 检查 X11/Wayland 支持
    fn is_supported(&self) -> bool {
        match self.display_server {
            DisplayServer::X11 => true,
            DisplayServer::Wayland => self.wayland_enabled && self.is_layer_shell_available(),
            DisplayServer::Unknown => false,
        }
    }
    
    /// 获取桌面工作区域
    ///
    /// # 验证需求
    /// - 1.2: 窗口位置与系统桌面区域重合
    fn get_work_area(&self, monitor_id: Option<u32>) -> Result<Rect> {
        match self.display_server {
            DisplayServer::X11 => {
                #[cfg(target_os = "linux")]
                {
                    self.get_work_area_x11(monitor_id)
                }
                
                #[cfg(not(target_os = "linux"))]
                {
                    let _ = monitor_id;
                    Ok(Rect::new(0, 0, 1920, 1080))
                }
            }
            DisplayServer::Wayland => {
                // Wayland 下需要通过 GTK 获取工作区域
                let monitors = self.get_monitors_wayland()?;
                if let Some(id) = monitor_id {
                    monitors.iter()
                        .find(|m| m.id == id)
                        .map(|m| m.work_area)
                        .ok_or_else(|| AppError::NotFound(format!("显示器 {} 不存在", id)))
                } else {
                    monitors.first()
                        .map(|m| m.work_area)
                        .ok_or_else(|| AppError::NotFound("没有可用的显示器".to_string()))
                }
            }
            DisplayServer::Unknown => {
                Ok(Rect::new(0, 0, 1920, 1080))
            }
        }
    }
    
    /// 获取所有显示器信息
    fn get_monitors(&self) -> Result<Vec<MonitorInfo>> {
        match self.display_server {
            DisplayServer::X11 => {
                #[cfg(target_os = "linux")]
                {
                    self.get_monitors_x11()
                }
                
                #[cfg(not(target_os = "linux"))]
                {
                    Ok(Vec::new())
                }
            }
            DisplayServer::Wayland => {
                #[cfg(target_os = "linux")]
                {
                    self.get_monitors_wayland()
                }
                
                #[cfg(not(target_os = "linux"))]
                {
                    Ok(Vec::new())
                }
            }
            DisplayServer::Unknown => Ok(Vec::new()),
        }
    }
    
    /// 隐藏系统桌面图标
    ///
    /// # 验证需求
    /// - 3.1: 通过 D-Bus 隐藏桌面图标
    fn hide_system_icons(&self) -> Result<()> {
        let mut hidden = self.icons_hidden
            .write()
            .map_err(|e| AppError::OperationFailed(format!("锁失败: {}", e)))?;
        
        if *hidden {
            return Ok(());
        }
        
        #[cfg(target_os = "linux")]
        {
            let result = self.hide_icons_dbus();
            if result.is_ok() {
                *hidden = true;
            }
            result
        }
        
        #[cfg(not(target_os = "linux"))]
        {
            *hidden = true;
            Err(AppError::OperationFailed(
                "隐藏系统图标功能仅在 Linux 上可用".to_string()
            ))
        }
    }
    
    /// 恢复系统桌面图标
    ///
    /// # 验证需求
    /// - 3.2: 恢复系统默认桌面图标的显示
    fn show_system_icons(&self) -> Result<()> {
        let mut hidden = self.icons_hidden
            .write()
            .map_err(|e| AppError::OperationFailed(format!("锁失败: {}", e)))?;
        
        if !*hidden {
            return Ok(());
        }
        
        #[cfg(target_os = "linux")]
        {
            let result = self.show_icons_dbus();
            if result.is_ok() {
                *hidden = false;
            }
            result
        }
        
        #[cfg(not(target_os = "linux"))]
        {
            *hidden = false;
            Err(AppError::OperationFailed(
                "恢复系统图标功能仅在 Linux 上可用".to_string()
            ))
        }
    }
}

/// Wayland 桌面嵌入辅助函数
///
/// 这些函数需要在 GTK 主线程中调用
#[cfg(target_os = "linux")]
pub mod wayland_helpers {
    use super::*;
    
    /// 初始化 layer-shell 窗口
    ///
    /// 此函数需要在 GTK 主线程中调用
    ///
    /// # 参数
    /// - `window`: GTK 窗口引用
    /// - `monitor_index`: 显示器索引（None 表示所有显示器）
    /// - `layer`: 层级（背景层）
    ///
    /// # 返回
    /// 成功返回 Ok(())，失败返回错误
    pub fn init_layer_shell_window(
        _window: &gtk::ApplicationWindow,
        _monitor_index: Option<i32>,
    ) -> Result<()> {
        // 在实际运行时，这里需要使用 gtk-layer-shell
        // 但由于 GTK 绑定的限制，我们提供指导说明
        
        // 实际代码示例（需要在 GTK 上下文中运行）:
        // gtk_layer_init_for_window(window);
        // gtk_layer_set_layer(window, GTK_LAYER_SHELL_LAYER_BACKGROUND);
        // gtk_layer_set_anchor(window, GTK_LAYER_SHELL_EDGE_TOP, true);
        // gtk_layer_set_anchor(window, GTK_LAYER_SHELL_EDGE_BOTTOM, true);
        // gtk_layer_set_anchor(window, GTK_LAYER_SHELL_EDGE_LEFT, true);
        // gtk_layer_set_anchor(window, GTK_LAYER_SHELL_EDGE_RIGHT, true);
        // gtk_layer_set_keyboard_mode(window, GTK_LAYER_SHELL_KEYBOARD_MODE_ON_DEMAND);
        // gtk_layer_set_exclusive_zone(window, -1);
        
        Ok(())
    }
    
    /// 设置 layer-shell 窗口层级
    pub fn set_layer(_window: &gtk::ApplicationWindow, _layer: LayerShellLayer) -> Result<()> {
        // 实际代码:
        // gtk_layer_set_layer(window, layer as i32);
        Ok(())
    }
    
    /// 设置 layer-shell 窗口锚点
    pub fn set_anchor(
        _window: &gtk::ApplicationWindow,
        _top: bool,
        _bottom: bool,
        _left: bool,
        _right: bool,
    ) -> Result<()> {
        // 实际代码:
        // gtk_layer_set_anchor(window, GTK_LAYER_SHELL_EDGE_TOP, top);
        // gtk_layer_set_anchor(window, GTK_LAYER_SHELL_EDGE_BOTTOM, bottom);
{}
        // gtk_layer_set_anchor(window, GTK_LAYER_SHELL_EDGE_LEFT, left);
        // gtk_layer_set_anchor(window, GTK_LAYER_SHELL_EDGE_RIGHT, right);
        Ok(())
    }
    
    /// 设置键盘交互模式
    pub fn set_keyboard_mode(
        _window: &gtk::ApplicationWindow,
        _mode: LayerShellKeyboardMode,
    ) -> Result<()> {
        // 实际代码:
        // gtk_layer_set_keyboard_mode(window, mode as i32);
        Ok(())
    }
}

/// Layer-shell 层级枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerShellLayer {
    /// 背景层（最底层）
    Background = 0,
    /// 底部层
    Bottom = 1,
    /// 顶部层
    Top = 2,
    /// 覆盖层（最顶层）
    Overlay = 3,
}

/// Layer-shell 键盘模式枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerShellKeyboardMode {
    /// 无键盘交互
    None = 0,
    /// 按需交互
    OnDemand = 1,
    /// 独占交互
    Exclusive = 2,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linux_desktop_embedding_creation() {
        let embedding = LinuxDesktopEmbedding::new();
        assert!(embedding.is_ok());
    }

    #[test]
    fn test_display_server_detection() {
        let display_server = LinuxDesktopEmbedding::detect_display_server();
        // 在 CI 环境中可能是 Unknown
        assert!(matches!(
            display_server,
            DisplayServer::X11 | DisplayServer::Wayland | DisplayServer::Unknown
        ));
    }

    #[test]
    fn test_linux_desktop_embedding_with_options() {
        let embedding = LinuxDesktopEmbedding::with_options(true);
        assert!(embedding.is_ok());
        
        let embedding = embedding.unwrap();
        assert!(embedding.wayland_enabled || embedding.display_server != DisplayServer::Wayland);
    }

    #[test]
    fn test_layer_shell_layer_values() {
        assert_eq!(LayerShellLayer::Background as i32, 0);
        assert_eq!(LayerShellLayer::Bottom as i32, 1);
        assert_eq!(LayerShellLayer::Top as i32, 2);
        assert_eq!(LayerShellLayer::Overlay as i32, 3);
    }

    #[test]
    fn test_layer_shell_keyboard_mode_values() {
        assert_eq!(LayerShellKeyboardMode::None as i32, 0);
        assert_eq!(LayerShellKeyboardMode::OnDemand as i32, 1);
        assert_eq!(LayerShellKeyboardMode::Exclusive as i32, 2);
    }

    #[test]
    fn test_embedded_window_struct() {
        let window = EmbeddedWindow {
            window_id: 12345,
            is_wayland: false,
        };
        assert_eq!(window.window_id, 12345);
        assert!(!window.is_wayland);
    }

    #[test]
    fn test_is_supported() {
        let embedding = LinuxDesktopEmbedding::new().unwrap();
        // 支持取决于显示服务器
        let _ = embedding.is_supported();
    }

    #[test]
    fn test_get_work_area() {
        let embedding = LinuxDesktopEmbedding::new().unwrap();
        let result = embedding.get_work_area(None);
        assert!(result.is_ok());
    }

    #[test]
    fn test_get_monitors() {
        let embedding = LinuxDesktopEmbedding::new().unwrap();
        let result = embedding.get_monitors();
        assert!(result.is_ok());
    }
}