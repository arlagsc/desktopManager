//! 数据库模块
//! 
//! 提供 SQLite 数据库的初始化、连接池管理和基础操作

mod schema;
mod connection;
pub mod fences;
pub mod icons;
pub mod rules;
pub mod todos;
pub mod config;

pub use connection::Database;
pub use schema::DatabaseSchema;

use rusqlite::Connection;
use std::path::Path;
use crate::error::Result;

/// 根据路径获取数据库连接
/// 
/// 用于 Tauri 命令中获取数据库连接
pub fn get_connection(db_path: &str) -> Result<Connection> {
    let path = Path::new(db_path);
    
    // 确保目录存在
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    
    // 打开数据库
    let conn = Connection::open(path)?;
    
    // 初始化 Schema（如果需要）
    DatabaseSchema::initialize(&conn)?;
    
    Ok(conn)
}
