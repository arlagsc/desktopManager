//! API 请求处理器
//!
//! 实现 REST API 端点处理逻辑。
//!
//! **验证: 需求 29.2-29.8**

use axum::{
    extract::{Path, State, Query},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use rusqlite::Connection;

use crate::models::{TodoItem, TodoList, Priority};
use crate::database::todos::TodoStore;
use super::server::ApiState;
use super::sync::SyncEvent;

/// API 响应包装
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    /// 是否成功
    pub success: bool,
    /// 数据
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    /// 错误信息
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }
    
    pub fn error(message: &str) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message.to_string()),
        }
    }
}

/// 创建待办事项请求
#[derive(Debug, Deserialize)]
pub struct CreateTodoRequest {
    /// 待办文本
    pub text: String,
    /// 优先级
    #[serde(default)]
    pub priority: Priority,
    /// 所属列表 ID
    #[serde(default)]
    pub list_id: Option<String>,
}

/// 更新待办事项请求
#[derive(Debug, Deserialize)]
pub struct UpdateTodoRequest {
    /// 待办文本
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// 完成状态
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed: Option<bool>,
    /// 优先级
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<Priority>,
}

/// 同步事件查询参数
#[derive(Debug, Deserialize)]
pub struct SyncQuery {
    /// 起始时间
    pub since: Option<String>,
    /// 事件类型
    pub event_type: Option<String>,
}

/// 待办事项 API 处理器
pub struct TodoApiHandlers;

impl TodoApiHandlers {
    /// 获取所有待办事项
    ///
    /// GET /api/todos
    ///
    /// **验证: 需求 29.2**
    pub async fn get_all_todos(
        State(state): State<ApiState>,
    ) -> Result<Json<ApiResponse<Vec<TodoItem>>>, (StatusCode, Json<ApiResponse<()>>)> {
        let conn = Connection::open(&*state.db_path)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse::error(&format!("数据库连接失败: {}", e))),
                )
            })?;
        
        let items = TodoStore::get_all_items(&conn)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse::error(&format!("查询失败: {}", e))),
                )
            })?;
        
        Ok(Json(ApiResponse::success(items)))
    }
    
    /// 根据 ID 获取待办事项
    ///
    /// GET /api/todos/:id
    ///
    /// **验证: 需求 29.3**
    pub async fn get_todo_by_id(
        State(state): State<ApiState>,
        Path(id): Path<String>,
    ) -> Result<Json<ApiResponse<TodoItem>>, (StatusCode, Json<ApiResponse<()>>)> {
        let conn = Connection::open(&*state.db_path)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse::error(&format!("数据库连接失败: {}", e))),
                )
            })?;
        
        match TodoStore::get_item_by_id(&conn, &id) {
            Ok(Some(item)) => Ok(Json(ApiResponse::success(item))),
            Ok(None) => Err((
                StatusCode::NOT_FOUND,
                Json(ApiResponse::error("待办事项未找到")),
            )),
            Err(e) => Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error(&format!("查询失败: {}", e))),
            )),
        }
    }
    
    /// 创建待办事项
    ///
    /// POST /api/todos
    ///
    /// **验证: 需求 29.4**
    pub async fn create_todo(
        State(state): State<ApiState>,
        Json(request): Json<CreateTodoRequest>,
    ) -> Result<Json<ApiResponse<TodoItem>>, (StatusCode, Json<ApiResponse<()>>)> {
        let conn = Connection::open(&*state.db_path)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse::error(&format!("数据库连接失败: {}", e))),
                )
            })?;
        
        // 获取或创建默认列表
        let list_id = match request.list_id {
            Some(id) => id,
            None => {
                let lists = TodoStore::get_all_lists(&conn)
                    .map_err(|e| {
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(ApiResponse::error(&format!("查询列表失败: {}", e))),
                        )
                    })?;
                
                if let Some(list) = lists.first() {
                    list.id.clone()
                } else {
                    // 创建默认列表
                    let default_list = TodoList::new(
                        "默认列表".to_string(),
                        crate::models::Rect::new(100, 100, 300, 400),
                    );
                    TodoStore::create_list(&conn, &default_list)
                        .map_err(|e| {
                            (
                                StatusCode::INTERNAL_SERVER_ERROR,
                                Json(ApiResponse::error(&format!("创建列表失败: {}", e))),
                            )
                        })?;
                    default_list.id
                }
            }
        };
        
        // 创建待办事项
        let item = TodoItem::with_priority(list_id, request.text, request.priority);
        TodoStore::create_item(&conn, &item)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse::error(&format!("创建事项失败: {}", e))),
                )
            })?;
        
        // 记录同步事件
        let mut sync = state.sync_manager.lock().await;
        sync.log_operation("create", serde_json::to_value(&item).unwrap());
        
        Ok(Json(ApiResponse::success(item)))
    }
    
    /// 更新待办事项
    ///
    /// PUT /api/todos/:id
    ///
    /// **验证: 需求 29.5**
    pub async fn update_todo(
        State(state): State<ApiState>,
        Path(id): Path<String>,
        Json(request): Json<UpdateTodoRequest>,
    ) -> Result<Json<ApiResponse<TodoItem>>, (StatusCode, Json<ApiResponse<()>>)> {
        let conn = Connection::open(&*state.db_path)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse::error(&format!("数据库连接失败: {}", e))),
                )
            })?;
        
        // 获取现有事项
        let mut item = TodoStore::get_item_by_id(&conn, &id)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse::error(&format!("查询失败: {}", e))),
                )
            })?
            .ok_or((
                StatusCode::NOT_FOUND,
                Json(ApiResponse::error("待办事项未找到")),
            ))?;
        
        // 应用更新
        if let Some(text) = request.text {
            item.text = text;
        }
        if let Some(completed) = request.completed {
            item.completed = completed;
        }
        if let Some(priority) = request.priority {
            item.priority = priority;
        }
        
        // 保存更新
        TodoStore::update_item(&conn, &item)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse::error(&format!("更新失败: {}", e))),
                )
            })?;
        
        // 记录同步事件
        let mut sync = state.sync_manager.lock().await;
        sync.log_operation("update", serde_json::to_value(&item).unwrap());
        
        Ok(Json(ApiResponse::success(item)))
    }
    
    /// 删除待办事项
    ///
    /// DELETE /api/todos/:id
    ///
    /// **验证: 需求 29.6**
    pub async fn delete_todo(
        State(state): State<ApiState>,
        Path(id): Path<String>,
    ) -> Result<Json<ApiResponse<()>>, (StatusCode, Json<ApiResponse<()>>)> {
        let conn = Connection::open(&*state.db_path)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse::error(&format!("数据库连接失败: {}", e))),
                )
            })?;
        
        TodoStore::delete_item(&conn, &id)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse::error(&format!("删除失败: {}", e))),
                )
            })?;
        
        // 记录同步事件
        let mut sync = state.sync_manager.lock().await;
        sync.log_operation("delete", serde_json::json!({ "id": id }));
        
        Ok(Json(ApiResponse::success(())))
    }
    
    /// 获取同步事件
    ///
    /// GET /api/sync/events
    ///
    /// **验证: 需求 31.5**
    pub async fn get_sync_events(
        State(state): State<ApiState>,
        Query(query): Query<SyncQuery>,
    ) -> Result<Json<ApiResponse<Vec<SyncEvent>>>, (StatusCode, Json<ApiResponse<()>>)> {
        let sync = state.sync_manager.lock().await;
        
        let events: Vec<_> = sync.operation_log.iter()
            .filter(|event| {
                // 过滤事件类型
                if let Some(ref event_type) = query.event_type {
                    if &event.event_type != event_type {
                        return false;
                    }
                }
                
                // 过滤时间
                if let Some(ref since) = query.since {
                    if event.timestamp < *since {
                        return false;
                    }
                }
                
                true
            })
            .cloned()
            .collect();
        
        Ok(Json(ApiResponse::success(events)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_api_response_success() {
        let response: ApiResponse<String> = ApiResponse::success("test".to_string());
        assert!(response.success);
        assert_eq!(response.data, Some("test".to_string()));
        assert!(response.error.is_none());
    }
    
    #[test]
    fn test_api_response_error() {
        let response: ApiResponse<String> = ApiResponse::error("出错了");
        assert!(!response.success);
        assert!(response.data.is_none());
        assert_eq!(response.error, Some("出错了".to_string()));
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;
    use serde_json;
    
    /// 属性 27: API 响应格式属性测试
    /// 
    /// 验证:
    /// - 成功响应必须包含 success: true 和 data
    /// - 错误响应必须包含 success: false 和 error
    /// - 响应序列化为有效的 JSON
    /// - data 和 error 不会同时出现
    
    proptest! {
        /// 测试成功响应格式
        #[test]
        fn prop_27_success_response_format(data in ".*") {
            let response: ApiResponse<String> = ApiResponse::success(data.clone());
            
            // 成功响应必须有 success: true
            prop_assert!(response.success);
            
            // 成功响应必须有 data
            prop_assert!(response.data.is_some());
            prop_assert_eq!(response.data.as_ref().unwrap(), &data);
            
            // 成功响应不能有 error
            prop_assert!(response.error.is_none());
            
            // 必须能序列化为有效 JSON
            let json = serde_json::to_string(&response).unwrap();
            prop_assert!(json.contains("\"success\":true"));
            // 验证JSON可以正确解析并包含正确的data字段
            let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
            prop_assert!(parsed["success"].as_bool().unwrap());
            prop_assert_eq!(parsed["data"].as_str().unwrap(), data);
        }
        
        /// 测试错误响应格式
        #[test]
        fn prop_27_error_response_format(message in ".*") {
            let response: ApiResponse<String> = ApiResponse::error(&message);
            
            // 错误响应必须有 success: false
            prop_assert!(!response.success);
            
            // 错误响应必须有 error
            prop_assert!(response.error.is_some());
            prop_assert_eq!(response.error.as_ref().unwrap(), &message);
            
            // 错误响应不能有 data
            prop_assert!(response.data.is_none());
            
            // 必须能序列化为有效 JSON
            let json = serde_json::to_string(&response).unwrap();
            prop_assert!(json.contains("\"success\":false"));
            // 验证JSON可以正确解析并包含正确的error字段
            let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
            prop_assert!(!parsed["success"].as_bool().unwrap());
            prop_assert_eq!(parsed["error"].as_str().unwrap(), message);
        }
        
        /// 测试响应的 JSON 结构
        #[test]
        fn prop_27_response_json_structure(
            is_success: bool,
            data in ".*",
            error in ".*"
        ) {
            let response: ApiResponse<String> = if is_success {
                ApiResponse::success(data)
            } else {
                ApiResponse::error(&error)
            };
            
            // 验证序列化
            let json = serde_json::to_string(&response).unwrap();
            let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
            
            // 必须包含 success 字段
            prop_assert!(parsed.get("success").is_some());
            
            // success 和 data/error 必须一致
            if is_success {
                prop_assert!(parsed["success"].as_bool().unwrap());
                prop_assert!(parsed.get("data").is_some());
                prop_assert!(!parsed.as_object().unwrap().contains_key("error"));
            } else {
                prop_assert!(!parsed["success"].as_bool().unwrap());
                prop_assert!(parsed.get("error").is_some());
                prop_assert!(!parsed.as_object().unwrap().contains_key("data"));
            }
        }
        
        /// 测试 data 和 error 互斥
        #[test]
        fn prop_27_data_error_exclusive(
            data in ".*",
            error in ".*"
        ) {
            // 成功响应
            let success_response: ApiResponse<String> = ApiResponse::success(data);
            prop_assert!(success_response.data.is_some() ^ success_response.error.is_some());
            
            // 错误响应
            let error_response: ApiResponse<String> = ApiResponse::error(&error);
            prop_assert!(error_response.data.is_some() ^ error_response.error.is_some());
        }
    }
}
