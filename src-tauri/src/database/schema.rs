//! 数据库 Schema 定义
//! 
//! 包含所有数据库表的创建语句和版本管理

use rusqlite::Connection;
use crate::error::Result;

/// 数据库 Schema 版本
pub const SCHEMA_VERSION: i32 = 1;

/// 数据库 Schema 管理器
pub struct DatabaseSchema;

impl DatabaseSchema {
    /// 初始化数据库 Schema
    /// 
    /// 创建所有必要的表和索引
    pub fn initialize(conn: &Connection) -> Result<()> {
        // 启用外键约束
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        
        // 创建版本表
        Self::create_version_table(conn)?;
        
        // 获取当前版本
        let current_version = Self::get_version(conn)?;
        
        // 根据版本执行迁移
        if current_version < SCHEMA_VERSION {
            Self::run_migrations(conn, current_version)?;
        }
        
        Ok(())
    }
    
    /// 创建版本表
    fn create_version_table(conn: &Connection) -> Result<()> {
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS schema_version (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            "#
        )?;
        Ok(())
    }
    
    /// 获取当前 Schema 版本
    fn get_version(conn: &Connection) -> Result<i32> {
        let version: Option<i32> = conn.query_row(
            "SELECT MAX(version) FROM schema_version",
            [],
            |row| row.get(0)
        ).unwrap_or(None);
        
        Ok(version.unwrap_or(0))
    }
    
    /// 运行数据库迁移
    fn run_migrations(conn: &Connection, from_version: i32) -> Result<()> {
        // 版本 1: 创建所有基础表
        if from_version < 1 {
            Self::migration_v1(conn)?;
        }
        
        Ok(())
    }
    
    /// 版本 1 迁移：创建所有基础表
    fn migration_v1(conn: &Connection) -> Result<()> {
        conn.execute_batch(
            r#"
            -- 栅栏表
            CREATE TABLE IF NOT EXISTS fences (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                x INTEGER NOT NULL,
                y INTEGER NOT NULL,
                width INTEGER NOT NULL,
                height INTEGER NOT NULL,
                is_collapsed INTEGER NOT NULL DEFAULT 0,
                expanded_height INTEGER,
                monitor_id INTEGER NOT NULL DEFAULT 0,
                background_color TEXT,
                sort_rule TEXT NOT NULL DEFAULT 'name_asc',
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            -- 图标位置表
            CREATE TABLE IF NOT EXISTS icon_positions (
                id TEXT PRIMARY KEY,
                file_path TEXT NOT NULL UNIQUE,
                fence_id TEXT,
                x INTEGER NOT NULL,
                y INTEGER NOT NULL,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (fence_id) REFERENCES fences(id) ON DELETE SET NULL
            );

            -- 归类规则表
            CREATE TABLE IF NOT EXISTS classification_rules (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                condition_type TEXT NOT NULL,
                condition_value TEXT NOT NULL,
                target_fence_id TEXT NOT NULL,
                priority INTEGER NOT NULL DEFAULT 50,
                enabled INTEGER NOT NULL DEFAULT 1,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (target_fence_id) REFERENCES fences(id) ON DELETE CASCADE
            );

            -- 待办事项列表表
            CREATE TABLE IF NOT EXISTS todo_lists (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                x INTEGER NOT NULL,
                y INTEGER NOT NULL,
                width INTEGER NOT NULL,
                height INTEGER NOT NULL,
                is_minimized INTEGER NOT NULL DEFAULT 0,
                monitor_id INTEGER NOT NULL DEFAULT 0,
                sort_mode TEXT NOT NULL DEFAULT 'created_time',
                filter_mode TEXT NOT NULL DEFAULT 'all',
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            -- 待办事项表
            CREATE TABLE IF NOT EXISTS todo_items (
                id TEXT PRIMARY KEY,
                list_id TEXT NOT NULL,
                text TEXT NOT NULL,
                completed INTEGER NOT NULL DEFAULT 0,
                priority TEXT NOT NULL DEFAULT 'medium',
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (list_id) REFERENCES todo_lists(id) ON DELETE CASCADE
            );

            -- 配置表
            CREATE TABLE IF NOT EXISTS app_config (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL,
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            -- 索引
            CREATE INDEX IF NOT EXISTS idx_icon_positions_fence ON icon_positions(fence_id);
            CREATE INDEX IF NOT EXISTS idx_icon_positions_path ON icon_positions(file_path);
            CREATE INDEX IF NOT EXISTS idx_classification_rules_fence ON classification_rules(target_fence_id);
            CREATE INDEX IF NOT EXISTS idx_todo_items_list ON todo_items(list_id);
            CREATE INDEX IF NOT EXISTS idx_todo_items_completed ON todo_items(completed);

            -- 记录版本
            INSERT INTO schema_version (version) VALUES (1);
            "#
        )?;
        
        tracing::info!("数据库 Schema v1 初始化完成");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    
    #[test]
    fn test_schema_initialization() {
        let conn = Connection::open_in_memory().unwrap();
        DatabaseSchema::initialize(&conn).unwrap();
        
        // 验证版本
        let version: i32 = conn.query_row(
            "SELECT MAX(version) FROM schema_version",
            [],
            |row| row.get::<_, Option<i32>>(0)
        ).unwrap().unwrap_or(0);
        
        assert_eq!(version, SCHEMA_VERSION);
    }
    
    #[test]
    fn test_tables_created() {
        let conn = Connection::open_in_memory().unwrap();
        DatabaseSchema::initialize(&conn).unwrap();
        
        // 验证所有表都已创建
        let tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();
        
        assert!(tables.contains(&"fences".to_string()));
        assert!(tables.contains(&"icon_positions".to_string()));
        assert!(tables.contains(&"classification_rules".to_string()));
        assert!(tables.contains(&"todo_lists".to_string()));
        assert!(tables.contains(&"todo_items".to_string()));
        assert!(tables.contains(&"app_config".to_string()));
    }
}
