//! 数据库连接管理
//! 
//! 提供 SQLite 数据库连接的创建和管理

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use rusqlite::Connection;
use tauri::{AppHandle, Manager};
use directories::ProjectDirs;

use super::schema::DatabaseSchema;
use crate::error::{AppError, Result};

/// 数据库连接封装
pub struct Database {
    /// 数据库连接（使用 Mutex 保证线程安全）
    conn: Arc<Mutex<Connection>>,
    /// 数据库文件路径
    path: PathBuf,
}

impl Database {
    /// 创建新的数据库连接
    /// 
    /// 如果数据库文件不存在，将自动创建并初始化 Schema
    pub fn new(app_handle: &AppHandle) -> Result<Self> {
        // 获取应用数据目录
        let path = Self::get_database_path(app_handle)?;
        
        // 确保目录存在
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        
        tracing::info!("数据库路径: {:?}", path);
        
        // 打开或创建数据库
        let conn = Connection::open(&path)?;
        
        // 初始化 Schema
        DatabaseSchema::initialize(&conn)?;
        
        // 启用 WAL 模式以提升性能
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA cache_size = -64000;  -- 64MB 缓存
            PRAGMA busy_timeout = 5000;  -- 5 秒超时
            "#
        )?;
        
        tracing::info!("数据库初始化完成");
        
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            path,
        })
    }
    
    /// 获取数据库文件路径
    fn get_database_path(_app_handle: &AppHandle) -> Result<PathBuf> {
        // 尝试从应用配置获取数据目录
        if let Some(project_dirs) = ProjectDirs::from("com", "DesktopFences", "Manager") {
            let data_dir = project_dirs.data_dir();
            Ok(data_dir.join("desktop_fences.db"))
        } else {
            // 使用应用数据目录作为回退
            let data_dir = dirs::data_local_dir()
                .ok_or_else(|| AppError::Config("无法获取数据目录".to_string()))?;
            Ok(data_dir.join("DesktopFencesManager").join("desktop_fences.db"))
        }
    }
    
    /// 获取数据库连接
    /// 
    /// 返回 MutexGuard，使用完成后自动释放
    pub fn get_conn(&self) -> std::sync::MutexGuard<Connection> {
        self.conn.lock().unwrap()
    }
    
    /// 获取数据库文件路径
    pub fn path(&self) -> &PathBuf {
        &self.path
    }
    
    /// 执行事务
    /// 
    /// 在事务中执行指定的操作，如果操作失败则自动回滚
    pub fn transaction<F, T>(&self, f: F) -> Result<T>
    where
        F: FnOnce(&rusqlite::Transaction) -> Result<T>,
    {
        let mut conn = self.get_conn();
        let tx = conn.transaction()?;
        
        let result = f(&tx)?;
        tx.commit()?;
        
        Ok(result)
    }
    
    /// 优化数据库
    /// 
    /// 执行 VACUUM 和 ANALYZE 操作
    pub fn optimize(&self) -> Result<()> {
        let conn = self.get_conn();
        conn.execute_batch(
            r#"
            PRAGMA optimize;
            ANALYZE;
            "#
        )?;
        tracing::info!("数据库优化完成");
        Ok(())
    }
    
    /// 创建数据库备份
    /// 
    /// 将当前数据库备份到指定路径
    pub fn backup(&self, backup_path: &PathBuf) -> Result<()> {
        // 简单的文件复制备份
        std::fs::copy(&self.path, backup_path)?;
        tracing::info!("数据库备份完成: {:?}", backup_path);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    
    #[test]
    fn test_database_path() {
        // 测试数据库路径生成逻辑
        let project_dirs = ProjectDirs::from("com", "DesktopFences", "Manager");
        assert!(project_dirs.is_some());
    }
}
