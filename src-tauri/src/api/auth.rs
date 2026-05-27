//! API 认证模块
//!
//! 实现 X-API-Key 认证中间件。
//!
//! **验证: 需求 29.9, 30.6-30.7**

use rand::Rng;
use serde::{Deserialize, Serialize};

/// API 密钥认证
#[derive(Debug, Clone)]
pub struct ApiKeyAuth {
    /// API 密钥
    api_key: Option<String>,
}

impl ApiKeyAuth {
    /// 创建新的认证实例
    pub fn new(api_key: Option<String>) -> Self {
        Self { api_key }
    }
    
    /// 验证 API 密钥
    ///
    /// **验证: 需求 30.6, 30.7**
    pub fn validate(&self, provided_key: Option<&str>) -> bool {
        match (&self.api_key, provided_key) {
            // 空密钥拒绝所有请求
            (None, _) => false,
            (Some(_), None) => false,
            (Some(expected), Some(provided)) => expected == provided,
        }
    }
    
    /// 获取当前 API 密钥
    pub fn get_key(&self) -> Option<&str> {
        self.api_key.as_deref()
    }
    
    /// 设置新的 API 密钥
    pub fn set_key(&mut self, key: String) {
        self.api_key = Some(key);
    }
    
    /// 清除 API 密钥
    pub fn clear_key(&mut self) {
        self.api_key = None;
    }
}

/// 生成随机 API 密钥
///
/// 生成一个 32 字节的随机十六进制字符串。
///
/// **验证: 需求 30.6**
pub fn generate_api_key() -> String {
    let mut rng = rand::thread_rng();
    let mut key = [0u8; 32];
    rng.fill(&mut key);
    
    hex::encode(key)
}

/// API 密钥响应
#[derive(Debug, Serialize, Deserialize)]
pub struct ApiKeyResponse {
    /// API 密钥
    pub api_key: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_auth_validate_with_key() {
        let auth = ApiKeyAuth::new(Some("secret-key".to_string()));
        
        assert!(auth.validate(Some("secret-key")));
        assert!(!auth.validate(Some("wrong-key")));
        assert!(!auth.validate(None));
    }
    
    #[test]
    fn test_auth_validate_without_key() {
        let auth = ApiKeyAuth::new(None);
        
        // 空密钥拒绝所有请求
        assert!(!auth.validate(Some("any-key")));
        assert!(!auth.validate(None));
    }
    
    #[test]
    fn test_generate_api_key() {
        let key1 = generate_api_key();
        let key2 = generate_api_key();
        
        // 密钥应该是 64 个字符（32 字节的十六进制）
        assert_eq!(key1.len(), 64);
        assert_eq!(key2.len(), 64);
        
        // 每次生成的密钥应该不同
        assert_ne!(key1, key2);
    }
    
    #[test]
    fn test_set_and_clear_key() {
        let mut auth = ApiKeyAuth::new(None);
        
        auth.set_key("new-key".to_string());
        assert!(auth.validate(Some("new-key")));
        
        auth.clear_key();
        assert!(!auth.validate(Some("new-key")));
    }
}
