//! Axum HTTP 服务器
//!
//! 实现待办事项 REST API 服务。
//!
//! **验证: 需求 29.1, 29.10, 30.1-30.2**

use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::Mutex;
use axum::{
    Router,
    routing::{get, post, put, delete},
    http::{Method, header},
    Json,
};
use tower_http::cors::{CorsLayer, Any};
use serde::{Deserialize, Serialize};

use crate::error::Result;
use super::handlers::TodoApiHandlers;
use super::auth::ApiKeyAuth;
use super::sync::SyncManager;

/// API 服务器状态
#[derive(Clone)]
pub struct ApiState {
    /// 数据库路径
    pub db_path: Arc<String>,
    /// API 密钥认证
    pub auth: Arc<ApiKeyAuth>,
    /// 同步管理器
    pub sync_manager: Arc<Mutex<SyncManager>>,
}

/// 待办事项 API 服务器
pub struct TodoApiServer {
    /// 监听地址
    addr: SocketAddr,
    /// 服务器状态
    state: ApiState,
}

impl TodoApiServer {
    /// 创建新的 API 服务器
    pub fn new(port: u16, db_path: String, api_key: Option<String>) -> Self {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        
        let state = ApiState {
            db_path: Arc::new(db_path),
            auth: Arc::new(ApiKeyAuth::new(api_key)),
            sync_manager: Arc::new(Mutex::new(SyncManager::new())),
        };
        
        Self { addr, state }
    }
    
    /// 获取 API 地址
    pub fn address(&self) -> String {
        format!("http://{}", self.addr)
    }
    
    /// 启动服务器
    pub async fn start(self) -> Result<()> {
        // 配置 CORS
        let cors = CorsLayer::new()
            .allow_origin(Any)
            .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
            .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]);
        
        // 构建路由
        let app = Router::new()
            // 待办事项路由
            .route("/api/todos", get(TodoApiHandlers::get_all_todos))
            .route("/api/todos", post(TodoApiHandlers::create_todo))
            .route("/api/todos/:id", get(TodoApiHandlers::get_todo_by_id))
            .route("/api/todos/:id", put(TodoApiHandlers::update_todo))
            .route("/api/todos/:id", delete(TodoApiHandlers::delete_todo))
            // 同步路由
            .route("/api/sync/events", get(TodoApiHandlers::get_sync_events))
            // 健康检查
            .route("/api/health", get(health_check))
            .layer(cors)
            .with_state(self.state);
        
        // 启动服务器
        tracing::info!("API 服务器启动在 {}", self.addr);
        
        let listener = tokio::net::TcpListener::bind(self.addr).await?;
        axum::serve(listener, app).await?;
        
        Ok(())
    }
}

/// 健康检查端点
async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_server_creation() {
        let server = TodoApiServer::new(8080, ":memory:".to_string(), None);
        assert_eq!(server.address(), "http://127.0.0.1:8080");
    }
}
