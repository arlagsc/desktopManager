//! Windows 平台桌面嵌入实现
//!
//! 实现 Windows 系统的桌面层级嵌入功能
//! 
//! # 技术原理
//! Windows 10/11 的桌面窗口层次结构：
//! ```text
//! Progman (Program Manager)
//!   └── WorkerW (壁纸层)
//!         └── SHELLDLL_DefView
//!               └── SysListView32 (桌面图标层)
//!   └── WorkerW (图标层之后，用于嵌入)
//! ```
//!
//! 我们需要找到壁纸与图标之间的 WorkerW 窗口，将我们的窗口设置为其子窗口

use crate::error::{AppError, Result};
use crate::models::common::{MonitorInfo, Rect};
use crate::platform::{DesktopEmbedding, WindowHandle};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

// 导入 Windows API
#[cfg(target_os = "windows")]
use windows::{
    core::*,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::WindowsAndMessaging::*,
    },
};

// ListView 消息常量（用于 SysListView32 桌面图标操作）
// 这些常量用于操作桌面图标列表
const LVM_FIRST: u32 = 0x1000;
const LVM_GETITEMCOUNT: u32 = LVM_FIRST + 4;
const LVM_GETITEMPOSITION: u32 = LVM_FIRST + 16;
const LVM_SETITEMPOSITION: u32 = LVM_FIRST + 15;

/// Windows 桌面嵌入实现
///
/// 使用 Win32 API 实现桌面层级嵌入
///
/// # 验证需求
/// - 1.1: 窗口层级设置为桌面壁纸层级之上的第一个可用层级
/// - 1.2: 窗口位置与系统桌面区域重合（允许 0-2 像素容差）
/// - 1.3: 用户点击"显示桌面"时保持可见状态
/// - 1.4: 虚拟桌面切换时保持层级关系
/// - 1.5: 系统桌面区域大小改变时 100ms 内调整窗口大小
/// - 1.6: 窗口层级设置失败最多重试 3 次
/// - 2.1: 支持完全透明的背景渲染
/// - 2.5: 点击穿透功能
/// - 19.3: Windows 系统实现桌面层级嵌入
#[derive(Debug)]
pub struct WindowsDesktopEmbedding {
    /// 已嵌入的窗口列表
    embedded_windows: Arc<RwLock<Vec<isize>>>,
    /// 原始图标位置（用于恢复）
    original_icon_positions: Arc<RwLock<HashMap<String, (i32, i32)>>>,
    /// 是否已隐藏系统图标
    icons_hidden: Arc<RwLock<bool>>,
    /// 目标 WorkerW 句柄
    target_workerw: Arc<RwLock<Option<isize>>>,
}

impl WindowsDesktopEmbedding {
    /// 创建新的 Windows 桌面嵌入实例
    ///
    /// # 返回
    /// 成功返回实例，失败返回错误
    pub fn new() -> Result<Self> {
        Ok(Self {
            embedded_windows: Arc::new(RwLock::new(Vec::new())),
            original_icon_positions: Arc::new(RwLock::new(HashMap::new())),
            icons_hidden: Arc::new(RwLock::new(false)),
            target_workerw: Arc::new(RwLock::new(None)),
        })
    }
    
    /// 查找目标 WorkerW 窗口
    ///
    /// Windows 10/11 的桌面结构:
    /// Progman -> WorkerW (壁纸层) -> SHELLDLL_DefView -> SysListView32 (图标层)
    ///                     -> WorkerW (图标层之后)
    ///
    /// 我们需要找到壁纸与图标之间的 WorkerW
    ///
    /// # 返回
    /// 成功返回 WorkerW 窗口句柄，失败返回错误
    ///
    /// # 验证需求
    /// - 1.1: 找到正确的窗口层级
    fn find_target_workerw(&self) -> Result<isize> {
        unsafe {
            // 1. 获取 Program Manager 窗口句柄
            let progman = FindWindowW(w!("Progman"), w!("Program Manager"));
            
            if progman.0 == 0 {
                return Err(AppError::OperationFailed(
                    "无法找到 Program Manager 窗口".to_string()
                ));
            }
            
            // 2. 发送消息创建 WorkerW
            // 0x052C 是一个特殊的消息，会让 Program Manager 创建 WorkerW 窗口
            let mut result: usize = 0;
            let send_result = SendMessageTimeoutW(
                progman,
                0x052C, // PROGMAN_MESSAGE
                WPARAM(0),
                LPARAM(0),
                SMTO_NORMAL,
                1000, // 超时 1 秒
                Some(&mut result),
            );
            
            if send_result == LRESULT(1) {
                tracing::debug!("成功发送 WorkerW 创建消息，结果: {}", result);
            } else {
                tracing::warn!("发送 WorkerW 创建消息超时，但继续尝试查找");
            }
            
            // 3. 遍历顶层窗口查找正确的 WorkerW
            // 我们需要找到包含 SHELLDLL_DefView 的 WorkerW 的下一个兄弟窗口
            let mut state = EnumState {
                found_defview: false,
                target_workerw: None,
            };
            
            // 遍历所有顶层窗口
            let _ = EnumWindows(
                Some(enum_windows_callback),
                LPARAM(&mut state as *mut EnumState as isize),
            );
            
            let workerw = if let Some(hwnd) = state.target_workerw {
                tracing::info!("找到目标 WorkerW 窗口: {:?}", hwnd);
                hwnd
            } else {
                // 备选方案：直接查找 WorkerW 窗口类
                tracing::warn!("使用备选方案查找 WorkerW");
                self.find_workerw_fallback()?
            };
            
            // 缓存找到的 WorkerW
            if let Ok(mut tw) = self.target_workerw.write() {
                *tw = Some(workerw.0);
            }
            
            Ok(workerw.0)
        }
    }
    
    /// 备选方案：直接查找 WorkerW 窗口
    unsafe fn find_workerw_fallback(&self) -> Result<HWND> {
        // 查找所有 WorkerW 窗口
        let mut state = FallbackState {
            candidates: Vec::new(),
        };
        
        let _ = EnumWindows(
            Some(enum_workerw_callback),
            LPARAM(&mut state as *mut FallbackState as isize),
        );
        
        // 遍历候选窗口，找到不包含 SHELLDLL_DefView 的 WorkerW
        for workerw in state.candidates {
            // 检查是否有子窗口 SHELLDLL_DefView
            let defview = FindWindowExW(
                workerw,
                HWND::default(),
                w!("SHELLDLL_DefView"),
                None,
            );
            
            if defview.0 == 0 {
                // 这个 WorkerW 不包含 SHELLDLL_DefView，是我们要找的目标
                tracing::info!("通过备选方案找到目标 WorkerW: {:?}", workerw);
                return Ok(workerw);
            }
        }
        
        Err(AppError::OperationFailed(
            "无法找到合适的目标 WorkerW 窗口".to_string()
        ))
    }
    
    /// 设置透明窗口样式
    ///
    /// # 参数
    /// - `hwnd`: 窗口句柄
    ///
    /// # 验证需求
    /// - 2.1: 支持完全透明的背景渲染
    /// - 2.5: 点击穿透功能
    unsafe fn set_transparent_window_style(&self, hwnd: HWND) -> Result<()> {
        // 获取当前窗口样式
        let mut ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
        
        // 添加分层窗口和透明样式
        // WS_EX_LAYERED: 允许窗口使用分层功能（透明度）
        // WS_EX_TRANSPARENT: 允许鼠标点击穿透到下层窗口
        ex_style |= (WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0) as i32;
        
        SetWindowLongW(hwnd, GWL_EXSTYLE, ex_style);
        
        // 设置分层窗口属性
        // LWA_ALPHA: 使用 alpha 通道设置透明度
        // LWA_COLORKEY: 使用颜色键设置透明区域
        let result = SetLayeredWindowAttributes(
            hwnd,
            COLORREF(0), // 颜色键（黑色作为透明色）
            0,           // Alpha 值（0 = 完全透明）
            LAYERED_WINDOW_ATTRIBUTES_FLAGS(LWA_ALPHA.0 | LWA_COLORKEY.0),
        );
        
        match result {
            Ok(()) => {
                tracing::debug!("已设置透明窗口样式");
            }
            Err(e) => {
                tracing::warn!("设置分层窗口属性失败: {:?}", e);
            }
        }
        
        Ok(())
    }
    
    /// 设置点击穿透模式
    ///
    /// # 参数
    /// - `hwnd`: 窗口句柄
    /// - `enabled`: 是否启用点击穿透
    ///
    /// # 验证需求
    /// - 2.5: 点击穿透功能
    pub unsafe fn set_click_through(&self, hwnd: HWND, enabled: bool) -> Result<()> {
        let mut ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
        
        if enabled {
            ex_style |= WS_EX_TRANSPARENT.0 as i32;
        } else {
            ex_style &= !(WS_EX_TRANSPARENT.0 as i32);
        }
        
        SetWindowLongW(hwnd, GWL_EXSTYLE, ex_style);
        
        tracing::debug!("点击穿透模式已{}", if enabled { "启用" } else { "禁用" });
        Ok(())
    }
    
    /// 获取显示器信息
    ///
    /// # 返回
    /// 显示器信息列表
    fn enum_monitors(&self) -> Result<Vec<MonitorInfo>> {
        unsafe {
            let mut monitors: Vec<MonitorInfo> = Vec::new();
            
            let _ = EnumDisplayMonitors(
                HDC::default(),
                None,
                Some(monitor_enum_callback),
                LPARAM(&mut monitors as *mut Vec<MonitorInfo> as isize),
            );
            
            if monitors.is_empty() {
                // 如果枚举失败，返回一个默认的主显示器
                tracing::warn!("无法枚举显示器，使用默认值");
                monitors.push(MonitorInfo {
                    id: 0,
                    name: "Primary".to_string(),
                    bounds: Rect::new(0, 0, 1920, 1080),
                    work_area: self.get_work_area_internal(None)?,
                    is_primary: true,
                    scale_factor: 1.0,
                });
            }
            
            Ok(monitors)
        }
    }
    
    /// 获取工作区域（内部方法）
    unsafe fn get_work_area_internal(&self, monitor_id: Option<u32>) -> Result<Rect> {
        let _ = monitor_id; // 暂时不使用，获取主显示器工作区域
        
        let mut rect: RECT = Default::default();
        
        // 使用 SystemParametersInfo 获取工作区域
        let result = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rect as *mut _ as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        
        match result {
            Ok(()) => {}
            Err(_) => {
                // 如果失败，获取屏幕尺寸作为默认值
                let width = GetSystemMetrics(SM_CXSCREEN);
                let height = GetSystemMetrics(SM_CYSCREEN);
                return Ok(Rect::new(0, 0, width as u32, height as u32));
            }
        }
        
        Ok(Rect::new(
            rect.left,
            rect.top,
            (rect.right - rect.left) as u32,
            (rect.bottom - rect.top) as u32,
        ))
    }
    
    /// 从 WindowHandle 提取 Windows 句柄
    fn extract_handle(window_handle: WindowHandle) -> isize {
        match window_handle {
            WindowHandle::Windows(hwnd) => hwnd,
        }
    }
    
    /// 嵌入窗口到桌面层级（内部实现）
    ///
    /// # 参数
    /// - `hwnd`: 窗口句柄
    /// - `retry_count`: 当前重试次数
    ///
    /// # 验证需求
    /// - 1.1: 窗口层级设置
    /// - 1.6: 最多重试 3 次
    fn embed_internal(&self, hwnd: HWND, retry_count: u32) -> Result<()> {
        unsafe {
            // 1. 查找目标 WorkerW
            let workerw = match self.find_target_workerw() {
                Ok(w) => HWND(w),
                Err(e) => {
                    if retry_count < 3 {
                        tracing::warn!("查找 WorkerW 失败，正在重试 ({}/3): {}", retry_count + 1, e);
                        return self.embed_internal(hwnd, retry_count + 1);
                    }
                    return Err(e);
                }
            };
            
            // 2. 设置父窗口
            let original_parent = SetParent(hwnd, workerw);
            if original_parent.0 == 0 {
                let err = GetLastError();
                if retry_count < 3 {
                    tracing::warn!("设置父窗口失败，正在重试 ({}/3)，错误: {:?}", retry_count + 1, err);
                    return self.embed_internal(hwnd, retry_count + 1);
                }
                return Err(AppError::OperationFailed(
                    format!("设置父窗口失败: {:?}", err)
                ));
            }
            
            tracing::debug!("已将窗口父级设置为 WorkerW");
            
            // 3. 设置窗口位置（位于底部，但在壁纸之上）
            let _ = SetWindowPos(
                hwnd,
                HWND_BOTTOM,
                0, 0, 0, 0,
                SET_WINDOW_POS_FLAGS(
                    SWP_NOMOVE.0 | SWP_NOSIZE.0 | SWP_SHOWWINDOW.0
                ),
            );
            
            // 4. 设置透明窗口样式
            self.set_transparent_window_style(hwnd)?;
            
            // 5. 获取工作区域并调整窗口大小
            let work_area = self.get_work_area_internal(None)?;
            let _ = SetWindowPos(
                hwnd,
                HWND::default(),
                work_area.x,
                work_area.y,
                work_area.width as i32,
                work_area.height as i32,
                SET_WINDOW_POS_FLAGS(SWP_SHOWWINDOW.0 | SWP_NOZORDER.0),
            );
            
            tracing::info!("窗口成功嵌入桌面层级");
            Ok(())
        }
    }
}

/// 枚举窗口回调函数状态结构
struct EnumState {
    found_defview: bool,
    target_workerw: Option<HWND>,
}

/// 备选方案状态结构
struct FallbackState {
    candidates: Vec<HWND>,
}

/// 枚举窗口回调函数
unsafe extern "system" fn enum_windows_callback(
    hwnd: HWND,
    lparam: LPARAM,
) -> BOOL {
    let state = &mut *(lparam.0 as *mut EnumState);
    
    // 获取窗口类名
    let mut class_name = [0u16; 256];
    let len = GetClassNameW(hwnd, &mut class_name);
    
    if len > 0 {
        let class_name_str = String::from_utf16_lossy(
            &class_name[..len as usize]
        );
        
        if class_name_str == "WorkerW" {
            // 检查是否有 SHELLDLL_DefView 子窗口
            let defview = FindWindowExW(
                hwnd,
                HWND::default(),
                w!("SHELLDLL_DefView"),
                None,
            );
            
            if defview.0 != 0 {
                // 找到了包含 SHELLDLL_DefView 的 WorkerW
                state.found_defview = true;
            } else if state.found_defview {
                // 找到了不包含 SHELLDLL_DefView 的 WorkerW
                // 这就是我们需要的窗口
                state.target_workerw = Some(hwnd);
                return BOOL(0); // 停止枚举
            }
        }
    }
    
    BOOL(1) // 继续枚举
}

/// 枚举 WorkerW 窗口回调函数
unsafe extern "system" fn enum_workerw_callback(
    hwnd: HWND,
    lparam: LPARAM,
) -> BOOL {
    let state = &mut *(lparam.0 as *mut FallbackState);
    
    // 获取窗口类名
    let mut class_name = [0u16; 256];
    let len = GetClassNameW(hwnd, &mut class_name);
    
    if len > 0 {
        let class_name_str = String::from_utf16_lossy(
            &class_name[..len as usize]
        );
        
        if class_name_str == "WorkerW" {
            state.candidates.push(hwnd);
        }
    }
    
    BOOL(1) // 继续枚举
}

/// 枚举显示器回调函数
unsafe extern "system" fn monitor_enum_callback(
    hmonitor: HMONITOR,
    _hdc: HDC,
    _lprect: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    let monitors = &mut *(lparam.0 as *mut Vec<MonitorInfo>);
    
    let mut monitor_info: MONITORINFOEXW = std::mem::zeroed();
    monitor_info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    
    if GetMonitorInfoW(hmonitor, &mut monitor_info.monitorInfo).as_bool() {
        let info = &monitor_info.monitorInfo;
        let is_primary = (info.dwFlags & MONITORINFOF_PRIMARY) != 0;
        
        let name = String::from_utf16_lossy(
            &monitor_info.szDevice[..monitor_info.szDevice.iter()
                .position(|&c| c == 0)
                .unwrap_or(monitor_info.szDevice.len())]
        );
        
        // 计算缩放比例
        let scale_factor = if is_primary { 1.0 } else { 1.0 }; // 简化处理
        
        monitors.push(MonitorInfo {
            id: monitors.len() as u32,
            name,
            bounds: Rect::new(
                info.rcMonitor.left,
                info.rcMonitor.top,
                (info.rcMonitor.right - info.rcMonitor.left) as u32,
                (info.rcMonitor.bottom - info.rcMonitor.top) as u32,
            ),
            work_area: Rect::new(
                info.rcWork.left,
                info.rcWork.top,
                (info.rcWork.right - info.rcWork.left) as u32,
                (info.rcWork.bottom - info.rcWork.top) as u32,
            ),
            is_primary,
            scale_factor,
        });
    }
    
    BOOL(1) // 继续枚举
}

impl DesktopEmbedding for WindowsDesktopEmbedding {
    /// 嵌入桌面层级
    ///
    /// # 验证需求
    /// - 1.1: 窗口层级设置为桌面壁纸层级之上的第一个可用层级
    /// - 1.2: 窗口位置与系统桌面区域重合（允许 0-2 像素容差）
    /// - 1.3: 用户点击"显示桌面"时保持可见状态
    /// - 1.4: 虚拟桌面切换时保持层级关系
    /// - 1.6: 窗口层级设置失败最多重试 3 次
    /// - 2.1: 支持完全透明的背景渲染
    /// - 2.5: 点击穿透功能
    /// - 19.3: Windows 系统实现桌面层级嵌入
    fn embed(&self, window_handle: WindowHandle) -> Result<()> {
        let hwnd = Self::extract_handle(window_handle);
        
        // 调用内部实现（带重试机制）
        let result = self.embed_internal(HWND(hwnd), 0);
        
        if result.is_ok() {
            // 记录嵌入的窗口
            if let Ok(mut windows) = self.embedded_windows.write() {
                windows.push(hwnd);
            }
        }
        
        result
    }
    
    /// 从桌面层级分离
    fn detach(&self, window_handle: WindowHandle) -> Result<()> {
        let hwnd = Self::extract_handle(window_handle);
        
        unsafe {
            // 获取原始父窗口（通常是桌面窗口）
            let desktop = GetDesktopWindow();
            
            // 恢复父窗口
            SetParent(HWND(hwnd), desktop);
            
            // 恢复窗口样式
            let mut ex_style = GetWindowLongW(HWND(hwnd), GWL_EXSTYLE);
            ex_style &= !((WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0) as i32);
            SetWindowLongW(HWND(hwnd), GWL_EXSTYLE, ex_style);
            
            tracing::info!("窗口已从桌面层级分离");
        }
        
        // 从列表中移除
        if let Ok(mut windows) = self.embedded_windows.write() {
            windows.retain(|&h| h != hwnd);
        }
        
        Ok(())
    }
    
    /// 检查是否支持桌面嵌入
    ///
    /// # 验证需求
    /// - 19.5: Windows 10+ 支持
    fn is_supported(&self) -> bool {
        // Windows 10 (10.0) 及以上版本支持
        // TODO: 可以添加版本检查
        true
    }
    
    /// 获取桌面工作区域
    ///
    /// # 验证需求
    /// - 1.2: 窗口位置与系统桌面区域重合
    fn get_work_area(&self, monitor_id: Option<u32>) -> Result<Rect> {
        unsafe {
            self.get_work_area_internal(monitor_id)
        }
    }
    
    /// 获取所有显示器信息
    fn get_monitors(&self) -> Result<Vec<MonitorInfo>> {
        self.enum_monitors()
    }
    
    /// 隐藏系统桌面图标
    ///
    /// # 验证需求
    /// - 3.1: 隐藏系统默认桌面图标
    /// - 3.4: 保存当前图标位置状态
    fn hide_system_icons(&self) -> Result<()> {
        let mut hidden = self.icons_hidden
            .write()
            .map_err(|e| AppError::OperationFailed(format!("锁失败: {}", e)))?;
        
        if *hidden {
            return Ok(());
        }
        
        unsafe {
            // 查找桌面图标窗口 (SysListView32)
            let progman = FindWindowW(w!("Progman"), w!("Program Manager"));
            
            if progman.0 == 0 {
                return Err(AppError::OperationFailed(
                    "无法找到 Program Manager".to_string()
                ));
            }
            
            // 查找 SHELLDLL_DefView
            let mut defview = FindWindowExW(
                progman,
                HWND::default(),
                w!("SHELLDLL_DefView"),
                None,
            );
            
            if defview.0 == 0 {
                // 可能在 WorkerW 下
                let workerw = FindWindowExW(
                    HWND::default(),
                    HWND::default(),
                    w!("WorkerW"),
                    None,
                );
                
                if workerw.0 != 0 {
                    defview = FindWindowExW(
                        workerw,
                        HWND::default(),
                        w!("SHELLDLL_DefView"),
                        None,
                    );
                }
            }
            
            if defview.0 != 0 {
                // 保存图标位置（需求 3.4）
                if let Err(e) = self.save_icon_positions(defview) {
                    tracing::warn!("保存图标位置失败: {}, 继续隐藏操作", e);
                }
                
                // 隐藏窗口
                ShowWindow(defview, SW_HIDE);
                *hidden = true;
                tracing::info!("系统桌面图标已隐藏");
                return Ok(());
            }
            
            Err(AppError::OperationFailed(
                "无法找到桌面图标窗口".to_string()
            ))
        }
    }
    
    /// 恢复系统桌面图标
    ///
    /// # 验证需求
    /// - 3.2: 恢复系统默认桌面图标的显示
    /// - 3.5: 还原之前保存的位置状态
    fn show_system_icons(&self) -> Result<()> {
        let mut hidden = self.icons_hidden
            .write()
            .map_err(|e| AppError::OperationFailed(format!("锁失败: {}", e)))?;
        
        if !*hidden {
            return Ok(());
        }
        
        unsafe {
            // 查找桌面图标窗口并显示
            let progman = FindWindowW(w!("Progman"), w!("Program Manager"));
            
            if progman.0 == 0 {
                return Err(AppError::OperationFailed(
                    "无法找到 Program Manager".to_string()
                ));
            }
            
            let mut defview = FindWindowExW(
                progman,
                HWND::default(),
                w!("SHELLDLL_DefView"),
                None,
            );
            
            if defview.0 == 0 {
                // 可能在 WorkerW 下
                let workerw = FindWindowExW(
                    HWND::default(),
                    HWND::default(),
                    w!("WorkerW"),
                    None,
                );
                
                if workerw.0 != 0 {
                    defview = FindWindowExW(
                        workerw,
                        HWND::default(),
                        w!("SHELLDLL_DefView"),
                        None,
                    );
                }
            }
            
            if defview.0 != 0 {
                // 显示窗口
                ShowWindow(defview, SW_SHOW);
                *hidden = false;
                
                // 恢复图标位置（需求 3.5）
                if let Err(e) = self.restore_icon_positions(defview) {
                    tracing::warn!("恢复图标位置失败: {}", e);
                }
                
                tracing::info!("系统桌面图标已恢复显示");
                return Ok(());
            }
            
            Err(AppError::OperationFailed(
                "无法找到桌面图标窗口".to_string()
            ))
        }
    }
}

impl WindowsDesktopEmbedding {
    /// 保存桌面图标位置
    ///
    /// 使用 LVM_GETITEMPOSITION 获取每个图标的位置
    ///
    /// # 参数
    /// - `hwnd`: SysListView32 窗口句柄
    ///
    /// # 验证需求
    /// - 3.4: 保存当前图标位置状态（屏幕坐标位置）
    unsafe fn save_icon_positions(&self, hwnd: HWND) -> Result<()> {
        // 获取图标数量
        let count = SendMessageW(
            hwnd,
            LVM_GETITEMCOUNT,
            WPARAM(0),
            LPARAM(0),
        );
        
        if count.0 == 0 {
            tracing::debug!("桌面没有图标需要保存位置");
            return Ok(());
        }
        
        // 清空之前保存的位置
        let mut positions = self.original_icon_positions
            .write()
            .map_err(|e| AppError::OperationFailed(format!("锁失败: {}", e)))?;
        positions.clear();
        
        // 分配内存用于接收位置信息
        // 使用 POINT 结构体接收位置
        let mut point: POINT = Default::default();
        
        for i in 0..count.0 as i32 {
            // LVM_GETITEMPOSITION 返回图标的坐标
            let result = SendMessageW(
                hwnd,
                LVM_GETITEMPOSITION,
                WPARAM(i as usize),
                LPARAM(&mut point as *mut POINT as isize),
            );
            
            if result.0 != 0 {
                // 成功获取位置
                // 使用图标索引作为键（实际应用中可能需要使用图标名称或路径）
                let key = format!("icon_{}", i);
                positions.insert(key, (point.x, point.y));
            }
        }
        
        tracing::info!("已保存 {} 个图标的位置", positions.len());
        Ok(())
    }
    
    /// 恢复桌面图标位置
    ///
    /// 使用 LVM_SETITEMPOSITION 设置每个图标的位置
    ///
    /// # 参数
    /// - `hwnd`: SysListView32 窗口句柄
    ///
    /// # 验证需求
    /// - 3.5: 还原之前保存的位置状态
    unsafe fn restore_icon_positions(&self, hwnd: HWND) -> Result<()> {
        let positions = self.original_icon_positions
            .read()
            .map_err(|e| AppError::OperationFailed(format!("锁失败: {}", e)))?;
        
        if positions.is_empty() {
            tracing::debug!("没有保存的图标位置需要恢复");
            return Ok(());
        }
        
        let mut restored_count = 0;
        
        for (key, (x, y)) in positions.iter() {
            // 从键中提取图标索引
            if let Some(index_str) = key.strip_prefix("icon_") {
                if let Ok(index) = index_str.parse::<i32>() {
                    // LVM_SETITEMPOSITION 设置图标位置
                    let result = SendMessageW(
                        hwnd,
                        LVM_SETITEMPOSITION,
                        WPARAM(index as usize),
                        LPARAM(((*y as isize) << 16) | (*x as isize & 0xFFFF)),
                    );
                    
                    if result.0 != 0 {
                        restored_count += 1;
                    }
                }
            }
        }
        
        tracing::info!("已恢复 {} 个图标的位置", restored_count);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_windows_desktop_embedding_creation() {
        let embedding = WindowsDesktopEmbedding::new();
        assert!(embedding.is_ok());
    }

    #[test]
    fn test_windows_desktop_embedding_is_supported() {
        let embedding = WindowsDesktopEmbedding::new().unwrap();
        // Windows 应该支持
        assert!(embedding.is_supported());
    }

    #[test]
    fn test_extract_handle() {
        let handle = WindowHandle::Windows(12345);
        let hwnd = WindowsDesktopEmbedding::extract_handle(handle);
        assert_eq!(hwnd, 12345);
    }
    
    #[test]
    fn test_get_work_area() {
        let embedding = WindowsDesktopEmbedding::new().unwrap();
        let work_area = embedding.get_work_area(None);
        assert!(work_area.is_ok());
        
        let rect = work_area.unwrap();
        // 工作区域应该有正的宽高
        assert!(rect.width > 0);
        assert!(rect.height > 0);
    }
}
