//! 错误类型定义
//! 
//! 定义应用中使用的统一错误类型
//!
//! **验证: 需求 21.1-21.3**

use serde::Serialize;
use thiserror::Error;
use std::backtrace::Backtrace;
use std::fmt;

/// 错误严重程度
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorSeverity {
    /// 关键错误 - 需要退出应用
    Critical,
    /// 错误 - 需要用户干预
    Error,
    /// 警告 - 可以继续运行
    Warning,
    /// 信息 - 仅记录
    Info,
}

/// 应用错误类型
#[derive(Debug, Error)]
pub enum AppError {
    /// 配置错误
    #[error("配置错误: {0}")]
    Config(String),
    
    /// 数据库错误
    #[error("数据库错误: {0}")]
    Database(String),
    
    /// IO 错误
    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),
    
    /// JSON 解析错误
    #[error("JSON 解析错误: {0}")]
    Json(#[from] serde_json::Error),
    
    /// 无效输入
    #[error("无效输入: {0}")]
    InvalidInput(String),
    
    /// 未找到资源
    #[error("未找到资源: {0}")]
    NotFound(String),
    
    /// 操作失败
    #[error("操作失败: {0}")]
    OperationFailed(String),
    
    /// 平台不支持
    #[error("平台不支持: {0}")]
    PlatformNotSupported(String),
    
    /// 窗口操作失败
    #[error("窗口操作失败: {0}")]
    WindowOperation(String),
    
    /// 监控错误
    #[error("文件监控错误: {0}")]
    Watcher(String),
    
    /// 渲染错误
    #[error("渲染错误: {0}")]
    Render(String),
    
    /// 超时错误
    #[error("操作超时: {0}")]
    Timeout(String),
}

impl AppError {
    /// 获取错误严重程度
    ///
    /// **验证: 需求 21.1-21.2**
    pub fn severity(&self) -> ErrorSeverity {
        match self {
            // 关键错误 - 需要退出应用
            AppError::Database(_) => ErrorSeverity::Critical,
            AppError::Config(_) if self.is_critical_config_error() => ErrorSeverity::Critical,
            
            // 错误 - 需要用户干预
            AppError::Io(_) => ErrorSeverity::Error,
            AppError::WindowOperation(_) => ErrorSeverity::Error,
            AppError::Watcher(_) => ErrorSeverity::Error,
            
            // 警告 - 可以继续运行
            AppError::Config(_) => ErrorSeverity::Warning,
            AppError::InvalidInput(_) => ErrorSeverity::Warning,
            AppError::NotFound(_) => ErrorSeverity::Warning,
            AppError::OperationFailed(_) => ErrorSeverity::Warning,
            AppError::Render(_) => ErrorSeverity::Warning,
            AppError::Timeout(_) => ErrorSeverity::Warning,
            
            // 平台不支持 - 信息级别
            AppError::PlatformNotSupported(_) => ErrorSeverity::Info,
            AppError::Json(_) => ErrorSeverity::Warning,
        }
    }
    
    /// 判断配置错误是否关键
    fn is_critical_config_error(&self) -> bool {
        match self {
            AppError::Config(msg) => {
                msg.contains("权限") || msg.contains("无法访问") || msg.contains("损坏")
            }
            _ => false,
        }
    }
    
    /// 获取用户友好的错误消息
    ///
    /// **验证: 需求 21.3**
    pub fn user_friendly_message(&self) -> String {
        match self {
            AppError::Config(_) => "配置文件出现问题，请检查设置".to_string(),
            AppError::Database(_) => "数据库连接失败，请重启应用".to_string(),
            AppError::Io(_) => "文件操作失败，请检查磁盘空间和权限".to_string(),
            AppError::Json(_) => "数据格式错误，请检查文件内容".to_string(),
            AppError::InvalidInput(_) => "输入内容无效，请检查后重试".to_string(),
            AppError::NotFound(_) => "找不到指定的资源".to_string(),
            AppError::OperationFailed(_) => "操作未能完成，请稍后重试".to_string(),
            AppError::PlatformNotSupported(_) => "当前平台不支持此功能".to_string(),
            AppError::WindowOperation(_) => "窗口操作失败，请重试".to_string(),
            AppError::Watcher(_) => "文件监控出现问题，已切换到轮询模式".to_string(),
            AppError::Render(_) => "界面渲染出现问题，正在尝试恢复".to_string(),
            AppError::Timeout(_) => "操作超时，请稍后重试".to_string(),
        }
    }
    
    /// 是否可恢复
    pub fn is_recoverable(&self) -> bool {
        matches!(
            self.severity(),
            ErrorSeverity::Warning | ErrorSeverity::Info
        )
    }
    
    /// 是否需要重试
    pub fn should_retry(&self) -> bool {
        matches!(
            self,
            AppError::Timeout(_) | AppError::Io(_) | AppError::Watcher(_)
        )
    }
    
    /// 获取错误代码
    pub fn error_code(&self) -> &'static str {
        match self {
            AppError::Config(_) => "E001",
            AppError::Database(_) => "E002",
            AppError::Io(_) => "E003",
            AppError::Json(_) => "E004",
            AppError::InvalidInput(_) => "E005",
            AppError::NotFound(_) => "E006",
            AppError::OperationFailed(_) => "E007",
            AppError::PlatformNotSupported(_) => "E008",
            AppError::WindowOperation(_) => "E009",
            AppError::Watcher(_) => "E010",
            AppError::Render(_) => "E011",
            AppError::Timeout(_) => "E012",
        }
    }
}

/// 错误响应结构（用于 API 响应）
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    /// 错误代码
    pub code: String,
    /// 错误消息
    pub message: String,
    /// 严重程度
    pub severity: ErrorSeverity,
    /// 是否可恢复
    pub recoverable: bool,
    /// 详细信息
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

impl From<rusqlite::Error> for AppError {
    fn from(err: rusqlite::Error) -> Self {
        AppError::Database(err.to_string())
    }
}

impl From<AppError> for ErrorResponse {
    fn from(err: AppError) -> Self {
        ErrorResponse {
            code: err.error_code().to_string(),
            message: err.user_friendly_message(),
            severity: err.severity(),
            recoverable: err.is_recoverable(),
            details: None,
        }
    }
}

/// 结果类型别名
pub type Result<T> = std::result::Result<T, AppError>;

/// 错误处理助手
pub struct ErrorHandler;

impl ErrorHandler {
    /// 处理错误，返回是否应该继续运行
    ///
    /// **验证: 需求 21.1-21.3**
    pub fn handle(error: &AppError) -> bool {
        let severity = error.severity();
        
        // 记录错误日志
        match severity {
            ErrorSeverity::Critical => {
                tracing::error!("[{}] 关键错误: {}", error.error_code(), error);
                // 关键错误应退出应用
                false
            }
            ErrorSeverity::Error => {
                tracing::error!("[{}] 错误: {}", error.error_code(), error);
                true
            }
            ErrorSeverity::Warning => {
                tracing::warn!("[{}] 警告: {}", error.error_code(), error);
                true
            }
            ErrorSeverity::Info => {
                tracing::info!("[{}] 信息: {}", error.error_code(), error);
                true
            }
        }
    }
    
    /// 尝试恢复操作
    ///
    /// **验证: 需求 21.3, 19.5**
    pub fn try_recover<T, F>(operation: F, max_retries: u32) -> Result<T>
    where
        F: Fn() -> Result<T>,
    {
        let mut attempts = 0;
        let mut last_error = None;
        
        while attempts < max_retries {
            match operation() {
                Ok(result) => return Ok(result),
                Err(e) => {
                    if !e.should_retry() {
                        return Err(e);
                    }
                    
                    attempts += 1;
                    last_error = Some(e);
                    
                    if attempts < max_retries {
                        tracing::warn!(
                            "操作失败，尝试重试 ({}/{}): {}",
                            attempts, max_retries,
                            last_error.as_ref().unwrap()
                        );
                        
                        // 短暂等待后重试
                        std::thread::sleep(std::time::Duration::from_millis(100 * attempts as u64));
                    }
                }
            }
        }
        
        Err(last_error.unwrap_or(AppError::OperationFailed("重试次数已用尽".to_string())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_error_severity() {
        let error = AppError::Database("连接失败".to_string());
        assert_eq!(error.severity(), ErrorSeverity::Critical);
        
        let error = AppError::NotFound("文件".to_string());
        assert_eq!(error.severity(), ErrorSeverity::Warning);
        
        let error = AppError::PlatformNotSupported("功能".to_string());
        assert_eq!(error.severity(), ErrorSeverity::Info);
    }
    
    #[test]
    fn test_error_recovery() {
        let error = AppError::Timeout("操作超时".to_string());
        assert!(error.is_recoverable());
        assert!(error.should_retry());
        
        let error = AppError::Database("错误".to_string());
        assert!(!error.is_recoverable());
        assert!(!error.should_retry());
    }
    
    #[test]
    fn test_user_friendly_message() {
        let error = AppError::Database("连接失败".to_string());
        assert!(error.user_friendly_message().contains("数据库"));
        
        let error = AppError::PlatformNotSupported("功能".to_string());
        assert!(error.user_friendly_message().contains("平台"));
    }
    
    #[test]
    fn test_error_handler() {
        let error = AppError::Database("连接失败".to_string());
        assert!(!ErrorHandler::handle(&error));
        
        let error = AppError::NotFound("文件".to_string());
        assert!(ErrorHandler::handle(&error));
    }
    
    #[test]
    fn test_error_codes() {
        assert_eq!(AppError::Config("".to_string()).error_code(), "E001");
        assert_eq!(AppError::Database("".to_string()).error_code(), "E002");
        assert_eq!(AppError::Timeout("".to_string()).error_code(), "E012");
    }
}
