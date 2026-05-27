//! 配置表操作
//! 
//! 提供应用配置的数据库 CRUD 操作

use rusqlite::Connection;
use serde::de::DeserializeOwned;
use serde::Serialize;
use chrono::Utc;

use crate::error::Result;

/// 配置键值存储操作
pub struct ConfigStore;

impl ConfigStore {
    /// 获取配置值
    pub fn get<T: DeserializeOwned>(conn: &Connection, key: &str) -> Result<Option<T>> {
        let value: Option<String> = conn.query_row(
            "SELECT value FROM app_config WHERE key = ?1",
            [key],
            |row| row.get(0)
        ).ok();
        
        match value {
            Some(v) => {
                let parsed: T = serde_json::from_str(&v)?;
                Ok(Some(parsed))
            }
            None => Ok(None),
        }
    }
    
    /// 设置配置值
    pub fn set<T: Serialize>(conn: &Connection, key: &str, value: &T) -> Result<()> {
        let value_json = serde_json::to_string(value)?;
        let now = Utc::now().to_rfc3339();
        
        conn.execute(
            r#"
            INSERT INTO app_config (key, value, updated_at) 
            VALUES (?1, ?2, ?3)
            ON CONFLICT(key) DO UPDATE SET 
                value = excluded.value,
                updated_at = excluded.updated_at
            "#,
            rusqlite::params![key, value_json, now]
        )?;
        
        Ok(())
    }
    
    /// 删除配置值
    pub fn delete(conn: &Connection, key: &str) -> Result<()> {
        conn.execute("DELETE FROM app_config WHERE key = ?1", [key])?;
        Ok(())
    }
    
    /// 获取所有配置键
    pub fn get_all_keys(conn: &Connection) -> Result<Vec<String>> {
        let keys: Vec<String> = conn
            .prepare("SELECT key FROM app_config ORDER BY key")?
            .query_map([], |row| row.get(0))?
            .filter_map(|r| r.ok())
            .collect();
        
        Ok(keys)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use crate::database::schema::DatabaseSchema;
    use serde::{Deserialize, Serialize};
    
    #[derive(Debug, Serialize, Deserialize, PartialEq)]
    struct TestConfig {
        name: String,
        value: i32,
    }
    
    #[test]
    fn test_config_store() {
        let conn = Connection::open_in_memory().unwrap();
        DatabaseSchema::initialize(&conn).unwrap();
        
        // 测试设置和获取
        let config = TestConfig {
            name: "test".to_string(),
            value: 42,
        };
        
        ConfigStore::set(&conn, "test_key", &config).unwrap();
        
        let retrieved: TestConfig = ConfigStore::get(&conn, "test_key")
            .unwrap()
            .unwrap();
        
        assert_eq!(config, retrieved);
    }
    
    #[test]
    fn test_config_missing() {
        let conn = Connection::open_in_memory().unwrap();
        DatabaseSchema::initialize(&conn).unwrap();
        
        let result: Option<TestConfig> = ConfigStore::get(&conn, "nonexistent").unwrap();
        assert!(result.is_none());
    }
}
