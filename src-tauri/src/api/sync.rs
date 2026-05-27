//! 数据同步模块
//!
//! 实现 UI 和 API 之间的数据同步机制。
//!
//! **验证: 需求 31.1-31.6**

use std::sync::Arc;
use tokio::sync::{broadcast, Mutex};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc, Duration};

/// 同步事件类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncEventType {
    /// 创建
    Create,
    /// 更新
    Update,
    /// 删除
    Delete,
}

/// 同步事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncEvent {
    /// 事件 ID
    pub id: String,
    /// 事件类型
    pub event_type: String,
    /// 资源类型
    pub resource: String,
    /// 资源 ID
    pub resource_id: String,
    /// 事件数据
    pub data: serde_json::Value,
    /// 时间戳
    pub timestamp: String,
    /// 来源（UI 或 API）
    pub source: String,
}

impl SyncEvent {
    /// 创建新的同步事件
    pub fn new(
        event_type: &str,
        resource: &str,
        resource_id: &str,
        data: serde_json::Value,
        source: &str,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            event_type: event_type.to_string(),
            resource: resource.to_string(),
            resource_id: resource_id.to_string(),
            data,
            timestamp: chrono::Utc::now().to_rfc3339(),
            source: source.to_string(),
        }
    }
}

/// 同步管理器
pub struct SyncManager {
    /// 事件广播器
    event_sender: broadcast::Sender<SyncEvent>,
    /// 操作日志（用于API查询）
    pub operation_log: Vec<SyncEvent>,
    /// 事件日志（保留 7 天）
    event_log: Arc<Mutex<Vec<SyncEvent>>>,
    /// 最大日志条目数
    max_log_entries: usize,
}

impl SyncManager {
    /// 创建新的同步管理器
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(100);
        
        Self {
            event_sender: sender,
            operation_log: Vec::new(),
            event_log: Arc::new(Mutex::new(Vec::new())),
            max_log_entries: 1000,
        }
    }
    
    /// 记录操作（用于API处理器）
    pub fn log_operation(&mut self, event_type: &str, data: serde_json::Value) {
        let event = SyncEvent::new(event_type, "todo_item", "", data, "api");
        self.operation_log.push(event.clone());
        
        // 只保留最近 7 天的日志
        let seven_days_ago = chrono::Utc::now() - chrono::Duration::days(7);
        self.operation_log.retain(|e| {
            chrono::DateTime::parse_from_rfc3339(&e.timestamp)
                .map(|dt| dt.with_timezone(&chrono::Utc) > seven_days_ago)
                .unwrap_or(true)
        });
    }
    
    /// 发布同步事件
    ///
    /// **验证: 需求 31.1, 31.3**
    pub async fn publish_event(&self, event: SyncEvent) {
        // 添加到日志
        {
            let mut log = self.event_log.lock().await;
            log.push(event.clone());
            
            // 清理旧日志
            self.cleanup_old_logs(&mut log).await;
        }
        
        // 广播事件
        let _ = self.event_sender.send(event);
    }
    
    /// 订阅同步事件
    ///
    /// **验证: 需求 31.2, 31.4**
    pub fn subscribe(&self) -> broadcast::Receiver<SyncEvent> {
        self.event_sender.subscribe()
    }
    
    /// 获取事件日志
    ///
    /// **验证: 需求 31.5**
    pub async fn get_event_log(&self, since: Option<DateTime<Utc>>) -> Vec<SyncEvent> {
        let log = self.event_log.lock().await;
        
        match since {
            Some(since_time) => {
                log.iter()
                    .filter(|event| {
                        chrono::DateTime::parse_from_rfc3339(&event.timestamp)
                            .map(|dt| dt.with_timezone(&chrono::Utc) > since_time)
                            .unwrap_or(true)
                    })
                    .cloned()
                    .collect()
            }
            None => log.clone(),
        }
    }
    
    /// 清理旧日志
    async fn cleanup_old_logs(&self, log: &mut Vec<SyncEvent>) {
        // 移除超过 7 天的事件
        let seven_days_ago = Utc::now() - Duration::days(7);
        log.retain(|event| {
            chrono::DateTime::parse_from_rfc3339(&event.timestamp)
                .map(|dt| dt.with_timezone(&chrono::Utc) > seven_days_ago)
                .unwrap_or(true)
        });
        
        // 如果还是太多，移除最旧的
        if log.len() > self.max_log_entries {
            let remove_count = log.len() - self.max_log_entries;
            log.drain(0..remove_count);
        }
    }
}

impl Default for SyncManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_sync_event_creation() {
        let event = SyncEvent::new(
            "create",
            "todo_item",
            "item-123",
            serde_json::json!({ "text": "测试" }),
            "ui",
        );
        
        assert_eq!(event.resource, "todo_item");
        assert_eq!(event.resource_id, "item-123");
        assert_eq!(event.source, "ui");
    }
    
    #[test]
    fn test_sync_manager_log_operation() {
        let mut manager = SyncManager::new();
        
        manager.log_operation("create", serde_json::json!({"id": "test"}));
        assert_eq!(manager.operation_log.len(), 1);
    }
    
    #[tokio::test]
    async fn test_sync_manager_publish_and_subscribe() {
        let manager = SyncManager::new();
        let mut receiver = manager.subscribe();
        
        let event = SyncEvent::new(
            "create",
            "todo_item",
            "item-1",
            serde_json::json!({}),
            "test",
        );
        
        manager.publish_event(event.clone()).await;
        
        let received = receiver.recv().await.expect("应该收到事件");
        assert_eq!(received.id, event.id);
    }
    
    #[tokio::test]
    async fn test_sync_manager_event_log() {
        let manager = SyncManager::new();
        
        let event = SyncEvent::new(
            "update",
            "todo_item",
            "item-1",
            serde_json::json!({}),
            "test",
        );
        
        manager.publish_event(event).await;
        
        let log = manager.get_event_log(None).await;
        assert_eq!(log.len(), 1);
    }
}
