//! 待办事项 API 服务
//!
//! 提供 REST API 接口供外部程序访问待办事项数据。
//!
//! **Feature: desktop-fences-manager**
//! **Requirements: 29.1-31.6**

pub mod server;
pub mod handlers;
pub mod auth;
pub mod sync;

pub use server::TodoApiServer;
pub use handlers::{TodoApiHandlers, ApiResponse};
pub use auth::{ApiKeyAuth, generate_api_key};
pub use sync::{SyncManager, SyncEvent};
