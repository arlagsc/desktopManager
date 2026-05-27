// Tauri IPC 事件定义
// 定义 Rust 后端推送给前端的事件

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

use crate::models::{
    common::{Position, Rect, MonitorInfo},
    fence::FenceId,
    icon::{IconId, DesktopIcon},
};

/// 文件系统变更事件
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FileChangeEvent {
    /// 文件创建
    Created {
        path: String,
        icon: DesktopIcon,
    },
    /// 文件删除
    Deleted {
        path: String,
        icon_id: IconId,
    },
    /// 文件修改
    Modified {
        path: String,
        icon: DesktopIcon,
    },
    /// 文件重命名
    Renamed {
        old_path: String,
        new_path: String,
        icon: DesktopIcon,
    },
}

/// 桌面环境变更事件
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DesktopEvent {
    /// 显示器配置变更
    MonitorsChanged {
        monitors: Vec<MonitorInfo>,
    },
    /// 桌面区域变更
    WorkAreaChanged {
        monitor_id: u32,
        old_area: Rect,
        new_area: Rect,
    },
    /// 虚拟桌面切换
    VirtualDesktopChanged {
        desktop_id: u32,
    },
    /// 系统主题变更
    ThemeChanged {
        is_dark: bool,
    },
}

/// 拖拽事件
/// 
/// **验证: 需求 5.1-5.7**
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DragEvent {
    /// 开始拖拽
    Started {
        icon_ids: Vec<IconId>,
        start_position: Position,
    },
    /// 拖拽移动
    Moved {
        icon_ids: Vec<IconId>,
        current_position: Position,
    },
    /// 拖拽结束
    Ended {
        icon_ids: Vec<IconId>,
        end_position: Position,
        fence_id: Option<FenceId>,
    },
    /// 拖拽取消
    Cancelled {
        icon_ids: Vec<IconId>,
    },
}

/// 选择事件
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SelectionEvent {
    /// 开始框选
    Started {
        start_position: Position,
    },
    /// 框选更新
    Updated {
        start_position: Position,
        current_position: Position,
    },
    /// 框选结束
    Ended {
        selected_icon_ids: Vec<IconId>,
    },
    /// 选择变更
    Changed {
        selected_icon_ids: Vec<IconId>,
    },
}

/// 错误事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorEvent {
    /// 错误代码
    pub code: String,
    /// 错误消息
    pub message: String,
    /// 错误详情
    pub details: Option<String>,
    /// 时间戳
    pub timestamp: DateTime<Utc>,
}

impl ErrorEvent {
    /// 创建新的错误事件
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            details: None,
            timestamp: Utc::now(),
        }
    }
    
    /// 添加详情
    pub fn with_details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }
}

/// 应用事件
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AppEvent {
    /// 文件变更
    File(FileChangeEvent),
    /// 桌面变更
    Desktop(DesktopEvent),
    /// 拖拽事件
    Drag(DragEvent),
    /// 选择事件
    Selection(SelectionEvent),
    /// 错误事件
    Error(ErrorEvent),
}

/// 事件载荷
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventPayload {
    /// 事件 ID
    pub id: String,
    /// 事件数据
    pub event: AppEvent,
    /// 时间戳
    pub timestamp: DateTime<Utc>,
}

impl EventPayload {
    /// 创建新的事件载荷
    pub fn new(event: AppEvent) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            event,
            timestamp: Utc::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::common::Position;
    
    #[test]
    fn test_drag_event_serialization() {
        let event = DragEvent::Started {
            icon_ids: vec!["icon-1".to_string(), "icon-2".to_string()],
            start_position: Position::new(100, 100),
        };
        
        let json = serde_json::to_string(&event).unwrap();
        let parsed: DragEvent = serde_json::from_str(&json).unwrap();
        
        match parsed {
            DragEvent::Started { icon_ids, start_position } => {
                assert_eq!(icon_ids.len(), 2);
                assert_eq!(start_position.x, 100);
            }
            _ => panic!("Expected Started variant"),
        }
    }
    
    #[test]
    fn test_error_event() {
        let error = ErrorEvent::new("ERR_001", "测试错误")
            .with_details("详细错误信息");
        
        assert_eq!(error.code, "ERR_001");
        assert_eq!(error.message, "测试错误");
        assert!(error.details.is_some());
    }
}
