// Tauri IPC 命令定义
// 定义 Rust 后端暴露给前端的命令接口

use serde::{Deserialize, Serialize};

use crate::models::{
    common::{Rect, Position, SortRule, MonitorInfo},
    fence::{Fence, FenceId, CreateFenceRequest},
    icon::{DesktopIcon, IconId, IconPosition},
};
use crate::database::icons::IconPositionStore;

// ============================================
// 栅栏相关命令
// ============================================

/// 获取所有栅栏
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFencesCommand;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFencesResult {
    pub fences: Vec<Fence>,
}

/// 创建栅栏
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFenceCommand {
    pub request: CreateFenceRequest,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFenceResult {
    pub fence_id: FenceId,
    #[serde(default)]
    pub error: Option<String>,
}

/// 更新栅栏
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateFenceCommand {
    pub fence_id: FenceId,
    pub name: Option<String>,
    pub bounds: Option<Rect>,
    pub background_color: Option<String>,
    pub sort_rule: Option<SortRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateFenceResult {
    pub success: bool,
}

/// 删除栅栏
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteFenceCommand {
    pub fence_id: FenceId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteFenceResult {
    pub success: bool,
}

/// 切换栅栏折叠状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToggleFenceCollapseCommand {
    pub fence_id: FenceId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToggleFenceCollapseResult {
    pub is_collapsed: bool,
    pub expanded_height: u32,
}

/// 更新围栏位置结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateFencePositionResult {
    pub success: bool,
    pub new_bounds: Option<Rect>,
    pub error: Option<String>,
}

// ============================================
// 图标相关命令
// ============================================

/// 扫描桌面图标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanDesktopIconsCommand;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanDesktopIconsResult {
    pub icons: Vec<DesktopIcon>,
    pub total_count: usize,
    pub truncated: bool,
}

/// 获取图标信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetIconCommand {
    pub icon_id: IconId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetIconResult {
    pub icon: Option<DesktopIcon>,
}

/// 更新图标位置
/// 
/// 拖拽完成后更新图标位置。
/// 
/// **验证: 需求 5.3, 5.7**
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateIconPositionCommand {
    pub icon_id: IconId,
    pub position: Position,
    pub fence_id: Option<FenceId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateIconPositionResult {
    pub success: bool,
}

/// 批量更新图标位置
/// 
/// 支持同时更新多个图标的位置，用于多图标拖拽。
/// 
/// **验证: 需求 5.6, 5.7**
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchUpdateIconPositionsCommand {
    pub updates: Vec<IconPositionUpdate>,
}

/// 图标位置更新项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IconPositionUpdate {
    pub icon_id: IconId,
    pub position: Position,
    pub fence_id: Option<FenceId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchUpdateIconPositionsResult {
    pub success: bool,
    pub failed_count: usize,
}

/// 打开文件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenFileCommand {
    pub icon_id: IconId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenFileResult {
    pub success: bool,
    pub error: Option<String>,
}

/// 删除文件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteFileCommand {
    pub icon_ids: Vec<IconId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteFileResult {
    pub success: bool,
    pub error: Option<String>,
}

/// 重命名文件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenameFileCommand {
    pub icon_id: IconId,
    pub new_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenameFileResult {
    pub success: bool,
    pub error: Option<String>,
}

// ============================================
// 系统相关命令
// ============================================

/// 获取显示器列表
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMonitorsCommand;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMonitorsResult {
    pub monitors: Vec<MonitorInfo>,
}

/// 刷新桌面
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshDesktopCommand;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshDesktopResult {
    pub success: bool,
}

/// 显示上下文菜单
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShowContextMenuCommand {
    pub icon_id: Option<IconId>,
    pub position: Position,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShowContextMenuResult {
    pub action: Option<String>,
}

// ============================================
// Tauri 命令函数（供 Tauri 调用）
// ============================================

/// 更新图标位置命令
/// 
/// 拖拽完成后更新图标位置。
/// 
/// **验证: 需求 5.3, 5.7**
#[tauri::command]
pub async fn update_icon_position(
    icon_id: IconId,
    position: Position,
    fence_id: Option<FenceId>,
    db_path: &str,
) -> Result<bool, String> {
    // 获取数据库连接
    let conn = crate::database::get_connection(db_path)
        .map_err(|e| e.to_string())?;
    
    // 创建图标位置记录
    let icon_position = IconPosition {
        id: icon_id.clone(),
        file_path: icon_id.clone(), // 简化处理，实际应使用文件路径
        fence_id,
        position,
    };
    
    // 更新数据库
    IconPositionStore::update(&conn, &icon_position)
        .map_err(|e| e.to_string())?;
    
    Ok(true)
}

/// 批量更新图标位置命令
/// 
/// 支持同时更新多个图标的位置，用于多图标拖拽。
/// 
/// **验证: 需求 5.6, 5.7**
#[tauri::command]
pub async fn batch_update_icon_positions(
    updates: Vec<IconPositionUpdate>,
    db_path: &str,
) -> Result<BatchUpdateIconPositionsResult, String> {
    // 获取数据库连接
    let conn = crate::database::get_connection(db_path)
        .map_err(|e| e.to_string())?;
    
    let mut failed_count = 0;
    
    for update in updates {
        let icon_position = IconPosition {
            id: update.icon_id.clone(),
            file_path: update.icon_id.clone(), // 简化处理
            fence_id: update.fence_id,
            position: update.position,
        };
        
        if IconPositionStore::update(&conn, &icon_position).is_err() {
            failed_count += 1;
        }
    }
    
    Ok(BatchUpdateIconPositionsResult {
        success: failed_count == 0,
        failed_count,
    })
}

/// 获取图标位置命令
#[tauri::command]
pub async fn get_icon_position(
    icon_id: IconId,
    db_path: &str,
) -> Result<Option<IconPosition>, String> {
    // 获取数据库连接
    let conn = crate::database::get_connection(db_path)
        .map_err(|e| e.to_string())?;
    
    // 查询图标位置
    let position = IconPositionStore::get_by_path(&conn, &icon_id)
        .map_err(|e| e.to_string())?;
    
    Ok(position)
}

/// 取消拖拽命令
/// 
/// 恢复图标到原始位置。
/// 
/// **验证: 需求 5.5**
#[tauri::command]
pub async fn cancel_drag(
    original_positions: Vec<IconPositionUpdate>,
    db_path: &str,
) -> Result<bool, String> {
    // 获取数据库连接
    let conn = crate::database::get_connection(db_path)
        .map_err(|e| e.to_string())?;
    
    // 恢复每个图标的位置
    for update in original_positions {
        if let Err(e) = IconPositionStore::update_position(
            &conn,
            &update.icon_id,
            update.position.x,
            update.position.y,
        ) {
            tracing::warn!("恢复图标位置失败: {} - {}", update.icon_id, e);
        }
    }
    
    Ok(true)
}

/// 打开文件命令
/// 
/// 使用系统默认程序打开文件或文件夹。
/// 支持快捷方式目标解析。
/// 
/// **验证: 需求 8.1-8.5**
#[tauri::command]
pub async fn open_file(
    icon_id: IconId,
) -> Result<OpenFileResult, String> {
    use std::path::PathBuf;
    use std::process::Command;
    
    // 从 icon_id 解析文件路径（icon_id 存储的是文件路径）
    let path = PathBuf::from(&icon_id);
    
    // 检查文件是否存在
    if !path.exists() {
        return Ok(OpenFileResult {
            success: false,
            error: Some("目标不存在".to_string()),
        });
    }
    
    // 检查是否是快捷方式（.lnk 文件）
    let is_shortcut = path.extension()
        .map(|ext| ext.eq_ignore_ascii_case("lnk"))
        .unwrap_or(false);
    
    // 根据平台打开文件
    #[cfg(target_os = "windows")]
    {
        let result = if is_shortcut {
            // Windows 快捷方式：使用 explorer 打开目标
            Command::new("cmd")
                .args(["/C", "start", "", &path.to_string_lossy()])
                .spawn()
        } else {
            // 普通文件或文件夹：使用 start 命令打开
            Command::new("cmd")
                .args(["/C", "start", "", &path.to_string_lossy()])
                .spawn()
        };
        
        match result {
            Ok(_) => Ok(OpenFileResult {
                success: true,
                error: None,
            }),
            Err(e) => Ok(OpenFileResult {
                success: false,
                error: Some(format!("打开文件失败: {}", e)),
            }),
        }
    }
    
    #[cfg(target_os = "linux")]
    {
        let result = if is_shortcut {
            // Linux .desktop 文件：使用 gtk-launch 或直接执行
            Command::new("gtk-launch")
                .arg(&path)
                .spawn()
                .or_else(|_| {
                    // 回退：使用 xdg-open
                    Command::new("xdg-open")
                        .arg(&path)
                        .spawn()
                })
        } else {
            // 普通文件或文件夹：使用 xdg-open
            Command::new("xdg-open")
                .arg(&path)
                .spawn()
        };
        
        match result {
            Ok(_) => Ok(OpenFileResult {
                success: true,
                error: None,
            }),
            Err(e) => Ok(OpenFileResult {
                success: false,
                error: Some(format!("打开文件失败: {}", e)),
            }),
        }
    }
    
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        Ok(OpenFileResult {
            success: false,
            error: Some("当前平台不支持打开文件".to_string()),
        })
    }
}

/// 创建栅栏命令
/// 
/// 创建新栅栏并保存到数据库。
/// 支持名称验证和唯一性处理。
/// 
/// **验证: 需求 10.1-10.9**
#[tauri::command]
pub async fn create_fence(
    name: String,
    bounds: Rect,
    monitor_id: u32,
    db_path: &str,
) -> Result<CreateFenceResult, String> {
    use crate::models::fence::validate_fence_name;
    use crate::models::fence::ensure_unique_name;
    use crate::database::fences::FenceStore;
    
    // 验证栅栏名称
    if let Err(e) = validate_fence_name(&name) {
        return Ok(CreateFenceResult {
            fence_id: String::new(),
            error: Some(e),
        });
    }
    
    // 获取数据库连接
    let conn = crate::database::get_connection(db_path)
        .map_err(|e| e.to_string())?;
    
    // 获取所有现有栅栏名称
    let existing_fences = FenceStore::get_all(&conn)
        .map_err(|e| e.to_string())?;
    let existing_names: Vec<&str> = existing_fences.iter()
        .map(|f| f.name.as_str())
        .collect();
    
    // 确保名称唯一
    let unique_name = ensure_unique_name(&name, &existing_names);
    
    // 创建栅栏实体
    let fence = Fence::new(unique_name, bounds);
    let fence_id = fence.id.clone();
    
    // 保存到数据库
    if let Err(e) = FenceStore::create(&conn, &fence) {
        return Ok(CreateFenceResult {
            fence_id: String::new(),
            error: Some(format!("创建栅栏失败: {}", e)),
        });
    }
    
    Ok(CreateFenceResult {
        fence_id,
        error: None,
    })
}

/// 围栏缩放配置
/// 
/// 定义围栏缩放的最小/最大尺寸限制。
/// 
/// **验证: 需求 11.4-11.7**
pub const FENCE_RESIZE_CONFIG: FenceResizeConfig = FenceResizeConfig {
    // 最小宽度 120 像素（需求 11.4）
    min_width: 120,
    // 最小高度 80 像素（需求 11.5）
    min_height: 80,
    // 最大宽度（默认 3840，运行时会根据屏幕宽度调整）
    max_width: 3840,
    // 最大高度（默认 2160，运行时会根据屏幕高度调整）
    max_height: 2160,
    // 缩放触发区域阈值 8 像素（需求 11.1）
    edge_threshold: 8,
};

/// 围栏缩放配置结构
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct FenceResizeConfig {
    /// 最小宽度
    pub min_width: u32,
    /// 最小高度
    pub min_height: u32,
    /// 最大宽度
    pub max_width: u32,
    /// 最大高度
    pub max_height: u32,
    /// 边缘检测阈值
    pub edge_threshold: u32,
}

/// 缩放边缘枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResizeEdge {
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// 更新围栏尺寸结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResizeFenceResult {
    pub success: bool,
    pub new_bounds: Option<Rect>,
    pub error: Option<String>,
}

/// 检测缩放边缘
/// 
/// 判断鼠标位置是否在围栏边缘 8 像素范围内。
/// 
/// **验证: 需求 11.1**
pub fn detect_resize_edge(
    fence_bounds: &Rect,
    mouse_x: i32,
    mouse_y: i32,
    threshold: u32,
) -> Option<ResizeEdge> {
    let left = fence_bounds.x;
    let right = fence_bounds.x + fence_bounds.width as i32;
    let top = fence_bounds.y;
    let bottom = fence_bounds.y + fence_bounds.height as i32;
    let threshold = threshold as i32;
    
    // 检测是否在边缘附近
    let near_left = mouse_x >= left - threshold && mouse_x <= left + threshold;
    let near_right = mouse_x >= right - threshold && mouse_x <= right + threshold;
    let near_top = mouse_y >= top - threshold && mouse_y <= top + threshold;
    let near_bottom = mouse_y >= bottom - threshold && mouse_y <= bottom + threshold;
    
    // 判断具体的边缘（角落优先）
    if near_left && near_top {
        Some(ResizeEdge::TopLeft)
    } else if near_right && near_top {
        Some(ResizeEdge::TopRight)
    } else if near_left && near_bottom {
        Some(ResizeEdge::BottomLeft)
    } else if near_right && near_bottom {
        Some(ResizeEdge::BottomRight)
    } else if near_left {
        Some(ResizeEdge::Left)
    } else if near_right {
        Some(ResizeEdge::Right)
    } else if near_top {
        Some(ResizeEdge::Top)
    } else if near_bottom {
        Some(ResizeEdge::Bottom)
    } else {
        None
    }
}

/// 应用尺寸限制
/// 
/// 确保新尺寸在允许范围内。
/// 
/// **验证: 需求 11.4-11.7**
pub fn apply_size_constraints(
    width: u32,
    height: u32,
    config: &FenceResizeConfig,
    screen_width: u32,
    screen_height: u32,
) -> (u32, u32) {
    let max_w = config.max_width.min(screen_width);
    let max_h = config.max_height.min(screen_height);
    
    let constrained_width = width.clamp(config.min_width, max_w);
    let constrained_height = height.clamp(config.min_height, max_h);
    
    (constrained_width, constrained_height)
}

/// 计算缩放后的边界
/// 
/// 根据缩放边缘和鼠标位置计算新的边界。
pub fn calculate_resized_bounds(
    original_bounds: &Rect,
    edge: ResizeEdge,
    mouse_x: i32,
    mouse_y: i32,
    config: &FenceResizeConfig,
    screen_width: u32,
    screen_height: u32,
) -> Rect {
    let mut new_x = original_bounds.x;
    let mut new_y = original_bounds.y;
    let mut new_width = original_bounds.width;
    let mut new_height = original_bounds.height;
    
    // 根据边缘类型计算新尺寸
    match edge {
        ResizeEdge::Left => {
            let delta_x = original_bounds.x - mouse_x;
            new_width = (original_bounds.width as i32 + delta_x) as u32;
            new_x = mouse_x;
        }
        ResizeEdge::Right => {
            new_width = (mouse_x - original_bounds.x) as u32;
        }
        ResizeEdge::Top => {
            let delta_y = original_bounds.y - mouse_y;
            new_height = (original_bounds.height as i32 + delta_y) as u32;
            new_y = mouse_y;
        }
        ResizeEdge::Bottom => {
            new_height = (mouse_y - original_bounds.y) as u32;
        }
        ResizeEdge::TopLeft => {
            let delta_x = original_bounds.x - mouse_x;
            let delta_y = original_bounds.y - mouse_y;
            new_width = (original_bounds.width as i32 + delta_x) as u32;
            new_height = (original_bounds.height as i32 + delta_y) as u32;
            new_x = mouse_x;
            new_y = mouse_y;
        }
        ResizeEdge::TopRight => {
            let delta_y = original_bounds.y - mouse_y;
            new_width = (mouse_x - original_bounds.x) as u32;
            new_height = (original_bounds.height as i32 + delta_y) as u32;
            new_y = mouse_y;
        }
        ResizeEdge::BottomLeft => {
            let delta_x = original_bounds.x - mouse_x;
            new_width = (original_bounds.width as i32 + delta_x) as u32;
            new_height = (mouse_y - original_bounds.y) as u32;
            new_x = mouse_x;
        }
        ResizeEdge::BottomRight => {
            new_width = (mouse_x - original_bounds.x) as u32;
            new_height = (mouse_y - original_bounds.y) as u32;
        }
    }
    
    // 应用尺寸限制
    let (constrained_width, constrained_height) = apply_size_constraints(
        new_width,
        new_height,
        config,
        screen_width,
        screen_height,
    );
    
    // 如果尺寸被约束，调整位置以保持相对位置
    if new_width != constrained_width {
        if matches!(edge, ResizeEdge::Left | ResizeEdge::TopLeft | ResizeEdge::BottomLeft) {
            new_x = original_bounds.x + original_bounds.width as i32 - constrained_width as i32;
        }
    }
    if new_height != constrained_height {
        if matches!(edge, ResizeEdge::Top | ResizeEdge::TopLeft | ResizeEdge::TopRight) {
            new_y = original_bounds.y + original_bounds.height as i32 - constrained_height as i32;
        }
    }
    
    Rect {
        x: new_x,
        y: new_y,
        width: constrained_width,
        height: constrained_height,
    }
}

/// 更新围栏尺寸命令
/// 
/// 调整围栏大小并保存到数据库。
/// 支持最小/最大尺寸限制。
/// 
/// **验证: 需求 11.1-11.9**
#[tauri::command]
pub async fn resize_fence(
    fence_id: FenceId,
    new_bounds: Rect,
    db_path: &str,
) -> Result<ResizeFenceResult, String> {
    use crate::database::fences::FenceStore;
    
    // 获取数据库连接
    let conn = crate::database::get_connection(db_path)
        .map_err(|e| e.to_string())?;
    
    // 获取现有围栏
    let existing_fence = FenceStore::get_by_id(&conn, &fence_id)
        .map_err(|e| e.to_string())?;
    
    let Some(mut fence) = existing_fence else {
        return Ok(ResizeFenceResult {
            success: false,
            new_bounds: None,
            error: Some("围栏不存在".to_string()),
        });
    };
    
    // 应用尺寸限制
    let (constrained_width, constrained_height) = apply_size_constraints(
        new_bounds.width,
        new_bounds.height,
        &FENCE_RESIZE_CONFIG,
        FENCE_RESIZE_CONFIG.max_width,  // TODO: 从显示器获取实际尺寸
        FENCE_RESIZE_CONFIG.max_height,
    );
    
    // 更新围栏边界
    fence.bounds.x = new_bounds.x;
    fence.bounds.y = new_bounds.y;
    fence.bounds.width = constrained_width;
    fence.bounds.height = constrained_height;
    
    // 如果围栏未折叠，更新展开高度
    if !fence.is_collapsed {
        fence.expanded_height = constrained_height;
    }
    
    // 保存到数据库
    if let Err(e) = FenceStore::update(&conn, &fence) {
        return Ok(ResizeFenceResult {
            success: false,
            new_bounds: None,
            error: Some(format!("更新围栏尺寸失败: {}", e)),
        });
    }
    
    Ok(ResizeFenceResult {
        success: true,
        new_bounds: Some(fence.bounds),
        error: None,
    })
}

/// 获取围栏缩放配置命令
#[tauri::command]
pub async fn get_fence_resize_config() -> Result<FenceResizeConfig, String> {
    Ok(FENCE_RESIZE_CONFIG)
}

// ============================================
// 围栏折叠/展开命令（需求 12.1-12.6）
// ============================================

/// 标题栏默认高度
pub const DEFAULT_TITLE_BAR_HEIGHT: u32 = 24;

/// 切换围栏折叠状态命令
/// 
/// 点击折叠按钮时调用，切换围栏的折叠/展开状态。
/// 折叠时保存当前高度，展开时恢复保存的高度。
/// 
/// **验证: 需求 12.1-12.6**
#[tauri::command]
pub async fn toggle_fence_collapse(
    fence_id: FenceId,
    db_path: &str,
) -> Result<ToggleFenceCollapseResult, String> {
    use crate::database::fences::FenceStore;
    
    // 获取数据库连接
    let conn = crate::database::get_connection(db_path)
        .map_err(|e| e.to_string())?;
    
    // 获取现有围栏
    let existing_fence = FenceStore::get_by_id(&conn, &fence_id)
        .map_err(|e| e.to_string())?;
    
    let Some(mut fence) = existing_fence else {
        return Ok(ToggleFenceCollapseResult {
            is_collapsed: false,
            expanded_height: 0,
        });
    };
    
    // 切换折叠状态
    fence.toggle_collapse(DEFAULT_TITLE_BAR_HEIGHT);
    
    // 保存到数据库
    if let Err(e) = FenceStore::update(&conn, &fence) {
        return Err(format!("更新围栏折叠状态失败: {}", e));
    }
    
    Ok(ToggleFenceCollapseResult {
        is_collapsed: fence.is_collapsed,
        expanded_height: fence.expanded_height,
    })
}

// ============================================
// 围栏拖拽移动命令（需求 13.1-13.6）
// ============================================

/// 边界调整配置
pub const BOUNDARY_ADJUSTMENT_CONFIG: BoundaryAdjustmentConfig = BoundaryAdjustmentConfig {
    /// 边距容差（像素）
    margin_tolerance: 0,
};

/// 边界调整配置结构
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct BoundaryAdjustmentConfig {
    /// 边距容差
    pub margin_tolerance: i32,
}

/// 调整围栏位置使其完全在屏幕内
/// 
/// 如果围栏边界超出屏幕可见区域，自动调整位置。
/// 
/// **验证: 需求 13.4**
pub fn adjust_fence_to_screen_bounds(
    fence_bounds: &Rect,
    screen_width: u32,
    screen_height: u32,
    config: &BoundaryAdjustmentConfig,
) -> Rect {
    let mut new_x = fence_bounds.x;
    let mut new_y = fence_bounds.y;
    
    // 检查右边界
    if fence_bounds.x + fence_bounds.width as i32 > screen_width as i32 - config.margin_tolerance {
        new_x = screen_width as i32 - fence_bounds.width as i32 - config.margin_tolerance;
    }
    
    // 检查下边界
    if fence_bounds.y + fence_bounds.height as i32 > screen_height as i32 - config.margin_tolerance {
        new_y = screen_height as i32 - fence_bounds.height as i32 - config.margin_tolerance;
    }
    
    // 检查左边界
    if fence_bounds.x < config.margin_tolerance {
        new_x = config.margin_tolerance;
    }
    
    // 检查上边界
    if fence_bounds.y < config.margin_tolerance {
        new_y = config.margin_tolerance;
    }
    
    Rect {
        x: new_x,
        y: new_y,
        width: fence_bounds.width,
        height: fence_bounds.height,
    }
}

/// 更新围栏位置命令
/// 
/// 拖拽完成后更新围栏位置。
/// 自动调整边界确保围栏完全在屏幕内。
/// 
/// **验证: 需求 13.1-13.6**
#[tauri::command]
pub async fn update_fence_position(
    fence_id: FenceId,
    new_position: Position,
    screen_width: u32,
    screen_height: u32,
    db_path: &str,
) -> Result<UpdateFencePositionResult, String> {
    use crate::database::fences::FenceStore;
    
    // 获取数据库连接
    let conn = crate::database::get_connection(db_path)
        .map_err(|e| e.to_string())?;
    
    // 获取现有围栏
    let existing_fence = FenceStore::get_by_id(&conn, &fence_id)
        .map_err(|e| e.to_string())?;
    
    let Some(mut fence) = existing_fence else {
        return Ok(UpdateFencePositionResult {
            success: false,
            new_bounds: None,
            error: Some("围栏不存在".to_string()),
        });
    };
    
    // 创建新边界
    let new_bounds = Rect {
        x: new_position.x,
        y: new_position.y,
        width: fence.bounds.width,
        height: fence.bounds.height,
    };
    
    // 调整边界确保围栏完全在屏幕内（需求 13.4）
    let adjusted_bounds = adjust_fence_to_screen_bounds(
        &new_bounds,
        screen_width,
        screen_height,
        &BOUNDARY_ADJUSTMENT_CONFIG,
    );
    
    // 更新围栏位置
    fence.bounds.x = adjusted_bounds.x;
    fence.bounds.y = adjusted_bounds.y;
    
    // 保存到数据库（需求 13.5）
    if let Err(e) = FenceStore::update(&conn, &fence) {
        return Ok(UpdateFencePositionResult {
            success: false,
            new_bounds: None,
            error: Some(format!("更新围栏位置失败: {}", e)),
        });
    }
    
    Ok(UpdateFencePositionResult {
        success: true,
        new_bounds: Some(adjusted_bounds),
        error: None,
    })
}

// ============================================
// 数据加载命令（前端启动时调用）
// ============================================

/// 扫描桌面图标结果（用于前端）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanDesktopIconsResponse {
    pub icons: Vec<DesktopIconResponse>,
    pub total_count: usize,
    pub truncated: bool,
}

/// 前端使用的图标数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopIconResponse {
    pub id: String,
    pub path: String,
    pub name: String,
    pub icon_type: String,
    pub position: Position,
    pub size: String,
    pub is_selected: bool,
    pub is_shortcut: bool,
    pub file_size: u64,
    pub modified_at: String,
}

/// 扫描桌面图标命令
/// 
/// 扫描用户桌面目录，返回文件列表。
/// 
/// **验证: 需求 4.1-4.7**
#[tauri::command]
pub async fn scan_desktop_icons() -> Result<ScanDesktopIconsResponse, String> {
    use crate::scanner::FileSystemScanner;
    
    let scanner = FileSystemScanner::new();
    
    let result = scanner.scan_desktop()
        .map_err(|e| format!("扫描桌面失败: {}", e))?;
    
    // 将 FileInfo 转换为前端需要的 DesktopIconResponse
    let grid_spacing = 90; // 图标网格间距
    let icons: Vec<DesktopIconResponse> = result.files
        .iter()
        .enumerate()
        .map(|(i, file)| {
            // 计算网格位置（每行约 10 个图标）
            let col = i % 10;
            let row = i / 10;
            
            let icon_type = if file.is_directory {
                "folder".to_string()
            } else if file.is_shortcut {
                "shortcut".to_string()
            } else {
                "file".to_string()
            };
            
            let modified_at = file.modified_time
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| {
                    chrono::DateTime::from_timestamp(d.as_secs() as i64, 0)
                        .map(|dt| dt.to_rfc3339())
                        .unwrap_or_default()
                })
                .unwrap_or_default();
            
            DesktopIconResponse {
                id: format!("icon-{}", uuid::Uuid::new_v4()),
                path: file.path.to_string_lossy().to_string(),
                name: file.name.clone(),
                icon_type,
                position: Position::new(
                    50 + (col as i32) * grid_spacing,
                    50 + (row as i32) * grid_spacing,
                ),
                size: "medium".to_string(),
                is_selected: false,
                is_shortcut: file.is_shortcut,
                file_size: file.size,
                modified_at,
            }
        })
        .collect();
    
    Ok(ScanDesktopIconsResponse {
        total_count: result.total_count,
        truncated: result.truncated,
        icons,
    })
}

/// 栅栏响应（用于前端）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FenceResponse {
    pub id: String,
    pub name: String,
    pub bounds: FenceBounds,
    pub is_collapsed: bool,
    pub expanded_height: u32,
    pub monitor_id: u32,
    pub icons: Vec<String>,
    pub sort_rule: String,
    pub auto_rules: Vec<String>,
    pub background_color: Option<ColorResponse>,
    pub title_bar_height: u32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FenceBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorResponse {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

/// 获取所有栅栏命令
/// 
/// 从数据库加载所有栅栏数据。
#[tauri::command]
pub async fn get_fences(
    db_path: tauri::State<'_, crate::DbPath>,
) -> Result<Vec<FenceResponse>, String> {
    use crate::database::fences::FenceStore;
    
    let conn = crate::database::get_connection(&db_path.0)
        .map_err(|e| e.to_string())?;
    
    let fences = FenceStore::get_all(&conn)
        .map_err(|e| e.to_string())?;
    
    let now = chrono::Utc::now().to_rfc3339();
    
    let response: Vec<FenceResponse> = fences
        .into_iter()
        .map(|fence| {
            let bg_color = fence.background_color.map(|c| ColorResponse {
                r: c.r,
                g: c.g,
                b: c.b,
                a: c.a,
            });
            
            let sort_rule = serde_json::to_string(&fence.sort_rule)
                .unwrap_or_else(|_| "\"name_asc\"".to_string());
            
            FenceResponse {
                id: fence.id,
                name: fence.name,
                bounds: FenceBounds {
                    x: fence.bounds.x,
                    y: fence.bounds.y,
                    width: fence.bounds.width,
                    height: fence.bounds.height,
                },
                is_collapsed: fence.is_collapsed,
                expanded_height: fence.expanded_height,
                monitor_id: fence.monitor_id,
                icons: fence.icons,
                sort_rule,
                auto_rules: fence.auto_rules,
                background_color: bg_color,
                title_bar_height: DEFAULT_TITLE_BAR_HEIGHT,
                created_at: now.clone(),
                updated_at: now.clone(),
            }
        })
        .collect();
    
    Ok(response)
}

/// 删除栅栏命令
/// 
/// 从数据库中删除指定栅栏。
#[tauri::command]
pub async fn delete_fence(
    fence_id: FenceId,
    db_path: tauri::State<'_, crate::DbPath>,
) -> Result<DeleteFenceResult, String> {
    use crate::database::fences::FenceStore;
    
    let conn = crate::database::get_connection(&db_path.0)
        .map_err(|e| e.to_string())?;
    
    match FenceStore::delete(&conn, &fence_id) {
        Ok(()) => Ok(DeleteFenceResult { success: true }),
        Err(e) => {
            tracing::error!("删除栅栏失败: {}", e);
            Ok(DeleteFenceResult { success: false })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_serialization() {
        let cmd = GetFencesCommand;
        let json = serde_json::to_string(&cmd).unwrap();
        // GetFencesCommand 是一个空结构体，序列化为 null
        assert!(json == "null" || json.contains("GetFencesCommand"));
    }

    #[test]
    fn test_create_fence_command() {
        let cmd = CreateFenceCommand {
            request: CreateFenceRequest::new(
                "工作文档".to_string(),
                Rect::new(100, 100, 200, 150),
                0,
            ),
        };
        
        let json = serde_json::to_string(&cmd).unwrap();
        let parsed: CreateFenceCommand = serde_json::from_str(&json).unwrap();
        
        assert_eq!(parsed.request.name, "工作文档");
    }
    
    #[test]
    fn test_icon_position_update() {
        let update = IconPositionUpdate {
            icon_id: "test-icon-id".to_string(),
            position: Position::new(100, 200),
            fence_id: Some("fence-1".to_string()),
        };
        
        let json = serde_json::to_string(&update).unwrap();
        let parsed: IconPositionUpdate = serde_json::from_str(&json).unwrap();
        
        assert_eq!(parsed.icon_id, "test-icon-id");
        assert_eq!(parsed.position.x, 100);
        assert_eq!(parsed.position.y, 200);
    }
    
    // ========== 属性测试：验证需求 11.1 - 缩放区域检测 ==========
    
    #[test]
    fn test_detect_resize_edge_top() {
        // 测试上边缘检测
        let bounds = Rect::new(100, 100, 200, 150);
        
        // 鼠标在顶部边缘内（8像素范围内）
        let edge = detect_resize_edge(&bounds, 150, 105, 8);
        assert_eq!(edge, Some(ResizeEdge::Top));
        
        // 鼠标在顶部边缘外
        let edge = detect_resize_edge(&bounds, 150, 90, 8);
        assert_eq!(edge, None);
    }
    
    #[test]
    fn test_detect_resize_edge_bottom() {
        // 测试下边缘检测
        let bounds = Rect::new(100, 100, 200, 150);
        
        // 鼠标在底部边缘内
        let edge = detect_resize_edge(&bounds, 150, 245, 8);
        assert_eq!(edge, Some(ResizeEdge::Bottom));
        
        // 鼠标在底部边缘外
        let edge = detect_resize_edge(&bounds, 150, 260, 8);
        assert_eq!(edge, None);
    }
    
    #[test]
    fn test_detect_resize_edge_left() {
        // 测试左边缘检测
        let bounds = Rect::new(100, 100, 200, 150);
        
        // 鼠标在左边缘内
        let edge = detect_resize_edge(&bounds, 95, 175, 8);
        assert_eq!(edge, Some(ResizeEdge::Left));
        
        // 鼠标在左边缘外
        let edge = detect_resize_edge(&bounds, 80, 175, 8);
        assert_eq!(edge, None);
    }
    
    #[test]
    fn test_detect_resize_edge_right() {
        // 测试右边缘检测
        let bounds = Rect::new(100, 100, 200, 150);
        
        // 鼠标在右边缘内
        let edge = detect_resize_edge(&bounds, 295, 175, 8);
        assert_eq!(edge, Some(ResizeEdge::Right));
        
        // 鼠标在右边缘外
        let edge = detect_resize_edge(&bounds, 310, 175, 8);
        assert_eq!(edge, None);
    }
    
    #[test]
    fn test_detect_resize_edge_corners() {
        // 测试角落检测（角落优先）
        let bounds = Rect::new(100, 100, 200, 150);
        let threshold = 8;
        
        // 左上角
        let edge = detect_resize_edge(&bounds, 100, 100, threshold);
        assert_eq!(edge, Some(ResizeEdge::TopLeft));
        
        // 右上角
        let edge = detect_resize_edge(&bounds, 300, 100, threshold);
        assert_eq!(edge, Some(ResizeEdge::TopRight));
        
        // 左下角
        let edge = detect_resize_edge(&bounds, 100, 250, threshold);
        assert_eq!(edge, Some(ResizeEdge::BottomLeft));
        
        // 右下角
        let edge = detect_resize_edge(&bounds, 300, 250, threshold);
        assert_eq!(edge, Some(ResizeEdge::BottomRight));
    }
    
    #[test]
    fn test_detect_resize_edge_outside() {
        // 测试在围栏外部
        let bounds = Rect::new(100, 100, 200, 150);
        
        // 鼠标完全在围栏外部
        let edge = detect_resize_edge(&bounds, 50, 50, 8);
        assert_eq!(edge, None);
        
        // 鼠标在围栏中心（不在边缘）
        let edge = detect_resize_edge(&bounds, 200, 175, 8);
        assert_eq!(edge, None);
    }
    
    // ========== 属性测试：验证需求 11.4-11.7 - 尺寸限制 ==========
    
    #[test]
    fn test_apply_size_constraints_min_width() {
        // 测试最小宽度限制（需求 11.4：最小宽度 120 像素）
        let config = FENCE_RESIZE_CONFIG;
        
        // 尝试设置宽度小于最小值
        let (width, _) = apply_size_constraints(50, 100, &config, 1920, 1080);
        assert_eq!(width, config.min_width, "宽度应被限制为最小值 120");
        
        // 尝试设置宽度等于最小值
        let (width, _) = apply_size_constraints(120, 100, &config, 1920, 1080);
        assert_eq!(width, 120);
    }
    
    #[test]
    fn test_apply_size_constraints_min_height() {
        // 测试最小高度限制（需求 11.5：最小高度 80 像素）
        let config = FENCE_RESIZE_CONFIG;
        
        // 尝试设置高度小于最小值
        let (_, height) = apply_size_constraints(200, 40, &config, 1920, 1080);
        assert_eq!(height, config.min_height, "高度应被限制为最小值 80");
        
        // 尝试设置高度等于最小值
        let (_, height) = apply_size_constraints(200, 80, &config, 1920, 1080);
        assert_eq!(height, 80);
    }
    
    #[test]
    fn test_apply_size_constraints_max_width() {
        // 测试最大宽度限制（需求 11.6：最大宽度不超过屏幕宽度）
        let config = FENCE_RESIZE_CONFIG;
        let screen_width = 1920;
        
        // 尝试设置宽度超过屏幕宽度
        let (width, _) = apply_size_constraints(3000, 100, &config, screen_width, 1080);
        assert_eq!(width, screen_width, "宽度应被限制为屏幕宽度");
        
        // 尝试设置宽度在允许范围内
        let (width, _) = apply_size_constraints(500, 100, &config, screen_width, 1080);
        assert_eq!(width, 500);
    }
    
    #[test]
    fn test_apply_size_constraints_max_height() {
        // 测试最大高度限制（需求 11.7：最大高度不超过屏幕高度）
        let config = FENCE_RESIZE_CONFIG;
        let screen_height = 1080;
        
        // 尝试设置高度超过屏幕高度
        let (_, height) = apply_size_constraints(200, 2000, &config, 1920, screen_height);
        assert_eq!(height, screen_height, "高度应被限制为屏幕高度");
        
        // 尝试设置高度在允许范围内
        let (_, height) = apply_size_constraints(200, 500, &config, 1920, screen_height);
        assert_eq!(height, 500);
    }
    
    #[test]
    fn test_apply_size_constraints_combined() {
        // 测试组合限制
        let config = FENCE_RESIZE_CONFIG;
        
        // 尝试设置宽高都超过限制
        let (width, height) = apply_size_constraints(5000, 3000, &config, 1920, 1080);
        assert_eq!(width, 1920);
        assert_eq!(height, 1080);
        
        // 尝试设置宽高都小于限制
        let (width, height) = apply_size_constraints(50, 30, &config, 1920, 1080);
        assert_eq!(width, 120);
        assert_eq!(height, 80);
    }
    
    // ========== 属性测试：验证需求 11.1-11.7 组合场景 ==========
    
    #[test]
    fn test_resize_edge_detection_properties() {
        // 属性 11：缩放区域检测
        // 对于任意围栏边界 B 和鼠标位置 (x, y)，
        // 如果 detect_resize_edge(B, x, y) 返回 Some(edge)，
        // 则 (x, y) 必须在 B 的边缘 8 像素范围内
        
        let bounds = Rect::new(100, 100, 200, 150);
        let threshold = 8;
        
        // 测试所有返回边缘的位置确实在边缘范围内
        let test_cases = [
            (100, 100, ResizeEdge::TopLeft),     // 左上角
            (300, 100, ResizeEdge::TopRight),    // 右上角
            (100, 250, ResizeEdge::BottomLeft),  // 左下角
            (300, 250, ResizeEdge::BottomRight), // 右下角
            (200, 100, ResizeEdge::Top),         // 上边缘
            (200, 250, ResizeEdge::Bottom),      // 下边缘
            (100, 175, ResizeEdge::Left),        // 左边缘
            (300, 175, ResizeEdge::Right),       // 右边缘
        ];
        
        for (x, y, expected_edge) in test_cases {
            let edge = detect_resize_edge(&bounds, x, y, threshold);
            assert_eq!(edge, Some(expected_edge), "位置 ({}, {}) 应检测为 {:?}", x, y, expected_edge);
        }
    }
    
    #[test]
    fn test_size_limit_properties() {
        // 属性 12-15：尺寸限制属性
        // 对于任意尺寸 (w, h)，apply_size_constraints 应确保：
        // - 结果宽度 >= min_width（属性 12）
        // - 结果高度 >= min_height（属性 13）
        // - 结果宽度 <= screen_width（属性 14）
        // - 结果高度 <= screen_height（属性 15）
        
        let config = FENCE_RESIZE_CONFIG;
        let screen_width = 1920;
        let screen_height = 1080;
        
        // 测试各种边界值
        let test_cases = [
            (0, 0),           // 零值
            (1, 1),           // 最小正数
            (119, 79),        // 略小于最小值
            (120, 80),        // 等于最小值
            (1920, 1080),     // 等于屏幕尺寸
            (1921, 1081),     // 略大于屏幕尺寸
            (10000, 10000),   // 非常大的值
        ];
        
        for (w, h) in test_cases {
            let (result_w, result_h) = apply_size_constraints(w, h, &config, screen_width, screen_height);
            
            assert!(result_w >= config.min_width, 
                "结果宽度 {} 应 >= 最小宽度 {}", result_w, config.min_width);
            assert!(result_h >= config.min_height, 
                "结果高度 {} 应 >= 最小高度 {}", result_h, config.min_height);
            assert!(result_w <= screen_width, 
                "结果宽度 {} 应 <= 屏幕宽度 {}", result_w, screen_width);
            assert!(result_h <= screen_height, 
                "结果高度 {} 应 <= 屏幕高度 {}", result_h, screen_height);
        }
    }
    
    #[test]
    fn test_calculate_resized_bounds_right_edge() {
        // 测试从右边缘缩放
        let original_bounds = Rect::new(100, 100, 200, 150);
        let config = FENCE_RESIZE_CONFIG;
        
        // 向右扩展
        let new_bounds = calculate_resized_bounds(
            &original_bounds,
            ResizeEdge::Right,
            350,  // 鼠标 x 位置
            175,  // 鼠标 y 位置
            &config,
            1920,
            1080
        );
        
        assert_eq!(new_bounds.x, 100);
        assert_eq!(new_bounds.width, 250);
        assert_eq!(new_bounds.y, 100);
        assert_eq!(new_bounds.height, 150);
    }
    
    #[test]
    fn test_calculate_resized_bounds_bottom_right_corner() {
        // 测试从右下角缩放
        let original_bounds = Rect::new(100, 100, 200, 150);
        let config = FENCE_RESIZE_CONFIG;
        
        // 向右下扩展
        let new_bounds = calculate_resized_bounds(
            &original_bounds,
            ResizeEdge::BottomRight,
            350,  // 鼠标 x 位置
            300,  // 鼠标 y 位置
            &config,
            1920,
            1080
        );
        
        assert_eq!(new_bounds.x, 100);
        assert_eq!(new_bounds.width, 250);
        assert_eq!(new_bounds.y, 100);
        assert_eq!(new_bounds.height, 200);
    }
    
    #[test]
    fn test_calculate_resized_bounds_with_constraints() {
        // 测试缩放时应用尺寸限制
        let original_bounds = Rect::new(100, 100, 200, 150);
        let config = FENCE_RESIZE_CONFIG;
        
        // 尝试缩放到小于最小值
        let new_bounds = calculate_resized_bounds(
            &original_bounds,
            ResizeEdge::Right,
            150,  // 只能扩展到 50 宽度
            175,
            &config,
            1920,
            1080
        );
        
        // 宽度应被限制为最小值 120
        assert_eq!(new_bounds.width, config.min_width);
    }
    
    // ========== 属性测试：验证需求 13.4 - 边界调整 ==========
    
    #[test]
    fn test_adjust_fence_to_screen_bounds_right_edge() {
        // 测试右边界超出屏幕
        let fence_bounds = Rect::new(1800, 100, 200, 150);  // 右边界在 2000，超出 1920
        let config = BOUNDARY_ADJUSTMENT_CONFIG;
        
        let adjusted = adjust_fence_to_screen_bounds(&fence_bounds, 1920, 1080, &config);
        
        // 应调整到刚好不超出右边界
        assert_eq!(adjusted.x, 1720);  // 1920 - 200 = 1720
        assert_eq!(adjusted.y, 100);
        assert_eq!(adjusted.width, 200);
        assert_eq!(adjusted.height, 150);
    }
    
    #[test]
    fn test_adjust_fence_to_screen_bounds_bottom_edge() {
        // 测试下边界超出屏幕
        let fence_bounds = Rect::new(100, 1000, 200, 150);  // 下边界在 1150，超出 1080
        let config = BOUNDARY_ADJUSTMENT_CONFIG;
        
        let adjusted = adjust_fence_to_screen_bounds(&fence_bounds, 1920, 1080, &config);
        
        // 应调整到刚好不超出下边界
        assert_eq!(adjusted.x, 100);
        assert_eq!(adjusted.y, 930);  // 1080 - 150 = 930
        assert_eq!(adjusted.width, 200);
        assert_eq!(adjusted.height, 150);
    }
    
    #[test]
    fn test_adjust_fence_to_screen_bounds_left_edge() {
        // 测试左边界超出屏幕
        let fence_bounds = Rect::new(-50, 100, 200, 150);  // 左边界为负数
        let config = BOUNDARY_ADJUSTMENT_CONFIG;
        
        let adjusted = adjust_fence_to_screen_bounds(&fence_bounds, 1920, 1080, &config);
        
        // 应调整到 x = 0
        assert_eq!(adjusted.x, 0);
        assert_eq!(adjusted.y, 100);
    }
    
    #[test]
    fn test_adjust_fence_to_screen_bounds_top_edge() {
        // 测试上边界超出屏幕
        let fence_bounds = Rect::new(100, -50, 200, 150);  // 上边界为负数
        let config = BOUNDARY_ADJUSTMENT_CONFIG;
        
        let adjusted = adjust_fence_to_screen_bounds(&fence_bounds, 1920, 1080, &config);
        
        // 应调整到 y = 0
        assert_eq!(adjusted.x, 100);
        assert_eq!(adjusted.y, 0);
    }
    
    #[test]
    fn test_adjust_fence_to_screen_bounds_within_screen() {
        // 测试围栏完全在屏幕内
        let fence_bounds = Rect::new(100, 100, 200, 150);
        let config = BOUNDARY_ADJUSTMENT_CONFIG;
        
        let adjusted = adjust_fence_to_screen_bounds(&fence_bounds, 1920, 1080, &config);
        
        // 位置应保持不变
        assert_eq!(adjusted.x, 100);
        assert_eq!(adjusted.y, 100);
        assert_eq!(adjusted.width, 200);
        assert_eq!(adjusted.height, 150);
    }
    
    #[test]
    fn test_adjust_fence_to_screen_bounds_corner_case() {
        // 测试角落情况：围栏超出多个边界
        let fence_bounds = Rect::new(-100, -100, 300, 200);  // 左上角都超出
        let config = BOUNDARY_ADJUSTMENT_CONFIG;
        
        let adjusted = adjust_fence_to_screen_bounds(&fence_bounds, 1920, 1080, &config);
        
        assert_eq!(adjusted.x, 0);
        assert_eq!(adjusted.y, 0);
    }
    
    #[test]
    fn test_boundary_adjustment_properties() {
        // 属性 16：围栏边界调整
        // 对于任意围栏边界 B 和屏幕尺寸 (W, H)，
        // adjust_fence_to_screen_bounds(B, W, H) 返回的边界 R 满足：
        // - R.x >= 0
        // - R.y >= 0
        // - R.x + R.width <= W
        // - R.y + R.height <= H
        
        let config = BOUNDARY_ADJUSTMENT_CONFIG;
        let screen_width = 1920;
        let screen_height = 1080;
        
        // 测试各种边界情况
        let test_cases = [
            Rect::new(0, 0, 200, 150),           // 左上角
            Rect::new(1720, 930, 200, 150),      // 右下角刚好在边界
            Rect::new(-1000, -1000, 200, 150),   // 远超左上边界
            Rect::new(10000, 10000, 200, 150),   // 远超右下边界
            Rect::new(500, 500, 200, 150),       // 屏幕中央
        ];
        
        for bounds in test_cases {
            let adjusted = adjust_fence_to_screen_bounds(&bounds, screen_width, screen_height, &config);
            
            assert!(adjusted.x >= 0, 
                "调整后 x ({}) 应 >= 0", adjusted.x);
            assert!(adjusted.y >= 0, 
                "调整后 y ({}) 应 >= 0", adjusted.y);
            assert!(adjusted.x + adjusted.width as i32 <= screen_width as i32, 
                "调整后右边界 ({} + {} = {}) 应 <= {}", 
                adjusted.x, adjusted.width, adjusted.x + adjusted.width as i32, screen_width);
            assert!(adjusted.y + adjusted.height as i32 <= screen_height as i32, 
                "调整后下边界 ({} + {} = {}) 应 <= {}", 
                adjusted.y, adjusted.height, adjusted.y + adjusted.height as i32, screen_height);
        }
    }
}

// ============================================
// 文件操作命令（需求 22.1-22.8）
// ============================================

/// 文件操作结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileOperationResult {
    pub success: bool,
    pub error: Option<String>,
}

/// 删除文件到回收站命令
///
/// 将选中的文件移动到系统回收站。
///
/// **验证: 需求 22.1**
#[tauri::command]
pub async fn delete_files_to_trash(
    file_paths: Vec<String>,
) -> Result<FileOperationResult, String> {
    use std::path::PathBuf;
    
    let mut errors = Vec::new();
    
    for file_path in &file_paths {
        let path = PathBuf::from(file_path);
        
        if !path.exists() {
            errors.push(format!("文件不存在: {}", file_path));
            continue;
        }
        
        // 跨平台删除到回收站
        #[cfg(target_os = "windows")]
        {
            // Windows: 使用 PowerShell 的 MoveToTrash
            let result = std::process::Command::new("powershell")
                .args([
                    "-Command",
                    &format!(
                        "Add-Type -AssemblyName Microsoft.VisualBasic; [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteFile('{}', 'OnlyErrorDialogs', 'SendToRecycleBin')",
                        path.to_string_lossy().replace('\'', "''")
                    ),
                ])
                .output();
            
            if let Err(e) = result {
                errors.push(format!("删除失败: {} - {}", file_path, e));
            }
        }
        
        #[cfg(target_os = "linux")]
        {
            // Linux: 使用 gio trash 或 kioclient
            let result = std::process::Command::new("gio")
                .args(["trash", &path.to_string_lossy()])
                .output()
                .or_else(|_| {
                    // 回退：使用 kioclient (KDE)
                    std::process::Command::new("kioclient")
                        .args(["move", &path.to_string_lossy(), "trash:/"])
                        .output()
                });
            
            if let Err(e) = result {
                errors.push(format!("删除失败: {} - {}", file_path, e));
            }
        }
        
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        {
            errors.push("当前平台不支持回收站操作".to_string());
        }
    }
    
    if errors.is_empty() {
        Ok(FileOperationResult {
            success: true,
            error: None,
        })
    } else {
        Ok(FileOperationResult {
            success: false,
            error: Some(errors.join("; ")),
        })
    }
}

/// 重命名文件命令
///
/// 重命名文件并显示编辑框。
///
/// **验证: 需求 22.2, 22.6**
#[tauri::command]
pub async fn rename_file(
    file_path: String,
    new_name: String,
) -> Result<FileOperationResult, String> {
    use std::path::PathBuf;
    
    let path = PathBuf::from(&file_path);
    
    if !path.exists() {
        return Ok(FileOperationResult {
            success: false,
            error: Some("文件不存在".to_string()),
        });
    }
    
    // 获取父目录和新路径
    let parent = path.parent().ok_or("无法获取父目录")?;
    let new_path = parent.join(&new_name);
    
    // 检查目标文件名是否已存在（需求 22.6）
    if new_path.exists() {
        return Ok(FileOperationResult {
            success: false,
            error: Some("目标文件名已存在".to_string()),
        });
    }
    
    // 执行重命名
    match std::fs::rename(&path, &new_path) {
        Ok(_) => Ok(FileOperationResult {
            success: true,
            error: None,
        }),
        Err(e) => Ok(FileOperationResult {
            success: false,
            error: Some(format!("重命名失败: {}", e)),
        }),
    }
}

/// 复制文件路径到剪贴板命令
///
/// 将选中的文件路径复制到系统剪贴板。
///
/// **验证: 需求 22.3**
#[tauri::command]
pub async fn copy_file_paths_to_clipboard(
    file_paths: Vec<String>,
) -> Result<FileOperationResult, String> {
    let paths_text = file_paths.join("\n");
    
    #[cfg(target_os = "windows")]
    {
        // Windows: 使用 clip 命令
        let result = std::process::Command::new("cmd")
            .args(["/C", "echo", &paths_text, "|", "clip"])
            .output();
        
        match result {
            Ok(_) => Ok(FileOperationResult {
                success: true,
                error: None,
            }),
            Err(e) => Ok(FileOperationResult {
                success: false,
                error: Some(format!("复制失败: {}", e)),
            }),
        }
    }
    
    #[cfg(target_os = "linux")]
    {
        // Linux: 使用 xclip 或 wl-copy
        let result = std::process::Command::new("xclip")
            .args(["-selection", "clipboard"])
            .stdin(std::process::Stdio::piped())
            .spawn();
        
        match result {
            Ok(mut child) => {
                use std::io::Write;
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = stdin.write_all(paths_text.as_bytes());
                }
                let _ = child.wait();
                Ok(FileOperationResult {
                    success: true,
                    error: None,
                })
            }
            Err(e) => Ok(FileOperationResult {
                success: false,
                error: Some(format!("复制失败: {} (确保已安装 xclip)", e)),
            }),
        }
    }
    
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        Ok(FileOperationResult {
            success: false,
            error: Some("当前平台不支持剪贴板操作".to_string()),
        })
    }
}

/// 粘贴文件到目录命令
///
/// 将剪贴板中的文件复制到指定目录。
///
/// **验证: 需求 22.4, 22.7, 22.8**
#[tauri::command]
pub async fn paste_files_to_directory(
    target_directory: String,
) -> Result<FileOperationResult, String> {
    use std::path::PathBuf;
    
    let target_path = PathBuf::from(&target_directory);
    
    if !target_path.exists() || !target_path.is_dir() {
        return Ok(FileOperationResult {
            success: false,
            error: Some("目标目录不存在".to_string()),
        });
    }
    
    #[cfg(target_os = "windows")]
    {
        // Windows: 使用 PowerShell 获取剪贴板内容
        let output = std::process::Command::new("powershell")
            .args(["-Command", "Get-Clipboard"])
            .output();
        
        match output {
            Ok(output) => {
                let clipboard_text = String::from_utf8_lossy(&output.stdout);
                let source_paths: Vec<&str> = clipboard_text
                    .lines()
                    .filter(|line| !line.trim().is_empty() && PathBuf::from(line.trim()).exists())
                    .collect();
                
                // 需求 22.7: 如果剪贴板中无文件路径，不执行任何操作
                if source_paths.is_empty() {
                    return Ok(FileOperationResult {
                        success: true,  // 成功但无操作
                        error: None,
                    });
                }
                
                let mut errors = Vec::new();
                
                for source in source_paths {
                    let source_path = PathBuf::from(source.trim());
                    let file_name = source_path.file_name().unwrap_or_default();
                    let dest_path = target_path.join(file_name);
                    
                    // 需求 22.8: 处理同名文件冲突
                    if dest_path.exists() {
                        errors.push(format!("文件已存在: {}", dest_path.display()));
                        continue;
                    }
                    
                    // 复制文件
                    if let Err(e) = std::fs::copy(&source_path, &dest_path) {
                        errors.push(format!("复制失败: {} - {}", source, e));
                    }
                }
                
                if errors.is_empty() {
                    Ok(FileOperationResult {
                        success: true,
                        error: None,
                    })
                } else {
                    Ok(FileOperationResult {
                        success: false,
                        error: Some(errors.join("; ")),
                    })
                }
            }
            Err(e) => Ok(FileOperationResult {
                success: false,
                error: Some(format!("读取剪贴板失败: {}", e)),
            }),
        }
    }
    
    #[cfg(target_os = "linux")]
    {
        // Linux: 使用 xclip 获取剪贴板内容
        let output = std::process::Command::new("xclip")
            .args(["-selection", "clipboard", "-o"])
            .output();
        
        match output {
            Ok(output) => {
                let clipboard_text = String::from_utf8_lossy(&output.stdout);
                let source_paths: Vec<&str> = clipboard_text
                    .lines()
                    .filter(|line| !line.trim().is_empty() && PathBuf::from(line.trim()).exists())
                    .collect();
                
                if source_paths.is_empty() {
                    return Ok(FileOperationResult {
                        success: true,
                        error: None,
                    });
                }
                
                let mut errors = Vec::new();
                
                for source in source_paths {
                    let source_path = PathBuf::from(source.trim());
                    let file_name = source_path.file_name().unwrap_or_default();
                    let dest_path = target_path.join(file_name);
                    
                    if dest_path.exists() {
                        errors.push(format!("文件已存在: {}", dest_path.display()));
                        continue;
                    }
                    
                    if let Err(e) = std::fs::copy(&source_path, &dest_path) {
                        errors.push(format!("复制失败: {} - {}", source, e));
                    }
                }
                
                if errors.is_empty() {
                    Ok(FileOperationResult {
                        success: true,
                        error: None,
                    })
                } else {
                    Ok(FileOperationResult {
                        success: false,
                        error: Some(errors.join("; ")),
                    })
                }
            }
            Err(e) => Ok(FileOperationResult {
                success: false,
                error: Some(format!("读取剪贴板失败: {}", e)),
            }),
        }
    }
    
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        Ok(FileOperationResult {
            success: false,
            error: Some("当前平台不支持剪贴板操作".to_string()),
        })
    }
}

// ============================================
// 多显示器管理命令（需求 17.1-17.2）
// ============================================

/// 显示器信息结构（扩展）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetailedMonitorInfo {
    /// 显示器唯一标识符
    pub id: u32,
    /// 显示器名称
    pub name: String,
    /// 显示器边界
    pub bounds: Rect,
    /// 是否为主显示器
    pub is_primary: bool,
    /// DPI 缩放比例
    pub scale_factor: f32,
}

/// 获取显示器列表命令
///
/// 返回系统中所有连接的显示器信息。
///
/// **验证: 需求 17.1**
#[tauri::command]
pub async fn get_monitors() -> Result<Vec<DetailedMonitorInfo>, String> {
    #[cfg(target_os = "windows")]
    {
        use crate::platform::get_monitors_windows;
        
        let monitors = get_monitors_windows()
            .map_err(|e| e.to_string())?;
        
        // 转换为 DetailedMonitorInfo
        let detailed: Vec<DetailedMonitorInfo> = monitors
            .into_iter()
            .map(|m| DetailedMonitorInfo {
                id: m.id,
                name: m.name,
                bounds: m.bounds,
                is_primary: m.is_primary,
                scale_factor: m.scale_factor,
            })
            .collect();
        
        Ok(detailed)
    }
    
    #[cfg(target_os = "linux")]
    {
        use crate::platform::get_monitors_linux;
        
        let monitors = get_monitors_linux()
            .map_err(|e| e.to_string())?;
        
        // 转换为 DetailedMonitorInfo
        let detailed: Vec<DetailedMonitorInfo> = monitors
            .into_iter()
            .map(|m| DetailedMonitorInfo {
                id: m.id,
                name: m.name,
                bounds: m.bounds,
                is_primary: m.is_primary,
                scale_factor: m.scale_factor,
            })
            .collect();
        
        Ok(detailed)
    }
    
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        Err("当前平台不支持多显示器查询".to_string())
    }
}

/// 显示器变化事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorChangeEvent {
    /// 变化类型
    pub change_type: MonitorChangeType,
    /// 受影响的显示器
    pub monitor: DetailedMonitorInfo,
}

/// 显示器变化类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MonitorChangeType {
    /// 显示器连接
    Connected,
    /// 显示器断开
    Disconnected,
    /// 显示器配置更改
    ConfigurationChanged,
}

/// 将栅栏移动到主显示器命令
///
/// 当显示器断开连接时，将该显示器上的栅栏移动到主显示器。
///
/// **验证: 需求 17.5**
#[tauri::command]
pub async fn move_fences_to_primary_monitor(
    fence_ids: Vec<String>,
    db_path: &str,
) -> Result<FileOperationResult, String> {
    use crate::database::fences::FenceStore;
    
    // 获取主显示器信息
    #[cfg(target_os = "windows")]
    let primary_monitor = crate::platform::get_primary_monitor_windows()
        .map_err(|e| e.to_string())?;
    
    #[cfg(target_os = "linux")]
    let primary_monitor = crate::platform::get_primary_monitor_linux()
        .map_err(|e| e.to_string())?;
    
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    return Err("当前平台不支持显示器查询".to_string());
    
    // 获取数据库连接
    let conn = crate::database::get_connection(db_path)
        .map_err(|e| e.to_string())?;
    
    let mut errors = Vec::new();
    
    for fence_id in fence_ids {
        // 获取现有围栏
        let existing_fence = FenceStore::get_by_id(&conn, &fence_id)
            .map_err(|e| e.to_string())?;
        
        let Some(mut fence) = existing_fence else {
            errors.push(format!("围栏不存在: {}", fence_id));
            continue;
        };
        
        // 更新围栏位置到主显示器左上角（需求 17.5）
        fence.bounds.x = primary_monitor.bounds.x + 10;
        fence.bounds.y = primary_monitor.bounds.y + 10;
        fence.monitor_id = primary_monitor.id;
        
        // 保存到数据库
        if let Err(e) = FenceStore::update(&conn, &fence) {
            errors.push(format!("更新围栏失败: {} - {}", fence_id, e));
        }
    }
    
    if errors.is_empty() {
        Ok(FileOperationResult {
            success: true,
            error: None,
        })
    } else {
        Ok(FileOperationResult {
            success: false,
            error: Some(errors.join("; ")),
        })
    }
}

// ============================================
// 栅栏跨显示器移动功能（需求 17.3-17.5）
// ============================================

/// 将栅栏移动到指定显示器命令
///
/// 更新栅栏坐标到目标显示器，保持相对位置。
///
/// **验证: 需求 17.3**
#[tauri::command]
pub async fn move_fence_to_monitor(
    fence_id: String,
    target_monitor_id: u32,
    db_path: &str,
) -> Result<UpdateFencePositionResult, String> {
    use crate::database::fences::FenceStore;
    
    // 获取所有显示器
    #[cfg(target_os = "windows")]
    let monitors = crate::platform::get_monitors_windows()
        .map_err(|e| e.to_string())?;
    
    #[cfg(target_os = "linux")]
    let monitors = crate::platform::get_monitors_linux()
        .map_err(|e| e.to_string())?;
    
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    return Err("当前平台不支持显示器查询".to_string());
    
    // 查找目标显示器
    let target_monitor = monitors
        .iter()
        .find(|m| m.id == target_monitor_id)
        .ok_or_else(|| format!("目标显示器不存在: {}", target_monitor_id))?;
    
    // 获取数据库连接
    let conn = crate::database::get_connection(db_path)
        .map_err(|e| e.to_string())?;
    
    // 获取现有围栏
    let existing_fence = FenceStore::get_by_id(&conn, &fence_id)
        .map_err(|e| e.to_string())?;
    
    let Some(mut fence) = existing_fence else {
        return Ok(UpdateFencePositionResult {
            success: false,
            new_bounds: None,
            error: Some("围栏不存在".to_string()),
        });
    };
    
    // 获取当前显示器信息
    let current_monitor = monitors
        .iter()
        .find(|m| m.id == fence.monitor_id);
    
    // 计算新的绝对坐标
    // 如果有当前显示器信息，保持相对位置；否则放置在目标显示器左上角
    let new_bounds = if let Some(current) = current_monitor {
        // 计算在当前显示器上的相对位置
        let relative_x = fence.bounds.x - current.bounds.x;
        let relative_y = fence.bounds.y - current.bounds.y;
        
        // 应用到目标显示器
        let new_x = target_monitor.bounds.x + relative_x;
        let new_y = target_monitor.bounds.y + relative_y;
        
        // 确保不超出目标显示器边界
        let max_x = target_monitor.bounds.x + target_monitor.bounds.width as i32 - fence.bounds.width as i32;
        let max_y = target_monitor.bounds.y + target_monitor.bounds.height as i32 - fence.bounds.height as i32;
        
        let clamped_x = new_x.clamp(target_monitor.bounds.x, max_x);
        let clamped_y = new_y.clamp(target_monitor.bounds.y, max_y);
        
        Rect {
            x: clamped_x,
            y: clamped_y,
            width: fence.bounds.width,
            height: fence.bounds.height,
        }
    } else {
        // 没有当前显示器信息，放置在目标显示器左上角
        Rect {
            x: target_monitor.bounds.x + 10,
            y: target_monitor.bounds.y + 10,
            width: fence.bounds.width,
            height: fence.bounds.height,
        }
    };
    
    // 更新围栏
    fence.bounds = new_bounds;
    fence.monitor_id = target_monitor_id;
    
    // 保存到数据库
    if let Err(e) = FenceStore::update(&conn, &fence) {
        return Ok(UpdateFencePositionResult {
            success: false,
            new_bounds: None,
            error: Some(format!("更新围栏失败: {}", e)),
        });
    }
    
    Ok(UpdateFencePositionResult {
        success: true,
        new_bounds: Some(new_bounds),
        error: None,
    })
}

/// 显示器坐标转换
///
/// 将一个显示器上的坐标转换到另一个显示器。
///
/// **验证: 需求 17.3**
pub fn convert_coordinates_between_monitors(
    x: i32,
    y: i32,
    source_monitor: &crate::models::common::MonitorInfo,
    target_monitor: &crate::models::common::MonitorInfo,
) -> (i32, i32) {
    // 计算相对坐标
    let relative_x = x - source_monitor.bounds.x;
    let relative_y = y - source_monitor.bounds.y;
    
    // 应用到目标显示器
    let new_x = target_monitor.bounds.x + relative_x;
    let new_y = target_monitor.bounds.y + relative_y;
    
    // 确保不超出目标显示器边界
    let max_x = target_monitor.bounds.x + target_monitor.bounds.width as i32 - 1;
    let max_y = target_monitor.bounds.y + target_monitor.bounds.height as i32 - 1;
    
    (
        new_x.clamp(target_monitor.bounds.x, max_x),
        new_y.clamp(target_monitor.bounds.y, max_y),
    )
}

#[cfg(test)]
mod monitor_tests {
    use super::*;
    use crate::models::common::{MonitorInfo, Rect};
    
    #[test]
    fn test_coordinate_conversion_same_monitor() {
        // 测试同一显示器上的坐标转换
        let monitor = MonitorInfo {
            id: 0,
            name: "Primary".to_string(),
            bounds: Rect::new(0, 0, 1920, 1080),
            work_area: Rect::new(0, 0, 1920, 1080),
            is_primary: true,
            scale_factor: 1.0,
        };
        
        let (new_x, new_y) = convert_coordinates_between_monitors(100, 200, &monitor, &monitor);
        
        assert_eq!(new_x, 100);
        assert_eq!(new_y, 200);
    }
    
    #[test]
    fn test_coordinate_conversion_different_monitors() {
        // 测试不同显示器上的坐标转换
        let monitor1 = MonitorInfo {
            id: 0,
            name: "Primary".to_string(),
            bounds: Rect::new(0, 0, 1920, 1080),
            work_area: Rect::new(0, 0, 1920, 1080),
            is_primary: true,
            scale_factor: 1.0,
        };
        
        let monitor2 = MonitorInfo {
            id: 1,
            name: "Secondary".to_string(),
            bounds: Rect::new(1920, 0, 1920, 1080),
            work_area: Rect::new(1920, 0, 1920, 1080),
            is_primary: false,
            scale_factor: 1.0,
        };
        
        // 主显示器上的 (100, 200) 应该转换为副显示器上的 (2020, 200)
        let (new_x, new_y) = convert_coordinates_between_monitors(100, 200, &monitor1, &monitor2);
        
        assert_eq!(new_x, 2020);  // 1920 + 100
        assert_eq!(new_y, 200);
    }
    
    #[test]
    fn test_coordinate_conversion_boundary_clamp() {
        // 测试坐标超出边界时的 clamp
        let monitor1 = MonitorInfo {
            id: 0,
            name: "Small".to_string(),
            bounds: Rect::new(0, 0, 800, 600),
            work_area: Rect::new(0, 0, 800, 600),
            is_primary: true,
            scale_factor: 1.0,
        };
        
        let monitor2 = MonitorInfo {
            id: 1,
            name: "Large".to_string(),
            bounds: Rect::new(800, 0, 1920, 1080),
            work_area: Rect::new(800, 0, 1920, 1080),
            is_primary: false,
            scale_factor: 1.0,
        };
        
        // 小显示器右下角 (799, 599) 转换到大显示器
        let (new_x, new_y) = convert_coordinates_between_monitors(799, 599, &monitor1, &monitor2);
        
        assert_eq!(new_x, 1599);  // 800 + 799
        assert_eq!(new_y, 599);
    }
}
