//! 配置数据模型
//! 
//! 定义配置相关的数据结构（用于数据库存储）

use serde::{Deserialize, Serialize};

/// 配置键值对
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigEntry {
    /// 配置键
    pub key: String,
    
    /// 配置值（JSON 格式）
    pub value: String,
}

impl ConfigEntry {
    /// 创建新配置项
    pub fn new(key: String, value: String) -> Self {
        Self { key, value }
    }
    
    /// 从类型创建配置项
    pub fn from_value<T: Serialize>(key: String, value: &T) -> crate::error::Result<Self> {
        let value_json = serde_json::to_string(value)?;
        Ok(Self { key, value: value_json })
    }
    
    /// 解析配置值
    pub fn parse_value<T: for<'de> Deserialize<'de>>(&self) -> crate::error::Result<T> {
        let value: T = serde_json::from_str(&self.value)?;
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_config_entry_creation() {
        let entry = ConfigEntry::new("test.key".to_string(), "\"value\"".to_string());
        assert_eq!(entry.key, "test.key");
        assert_eq!(entry.value, "\"value\"");
    }
    
    #[test]
    fn test_config_entry_from_value() {
        let data = vec!["a".to_string(), "b".to_string()];
        let entry = ConfigEntry::from_value("test.list".to_string(), &data).unwrap();
        
        let parsed: Vec<String> = entry.parse_value().unwrap();
        assert_eq!(parsed, data);
    }
}
