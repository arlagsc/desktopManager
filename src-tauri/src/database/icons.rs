//! 图标位置表操作
//! 
//! 提供图标位置数据的数据库 CRUD 操作

use rusqlite::Connection;
use chrono::Utc;

use crate::error::Result;
use crate::models::{IconPosition, IconId, Position, FenceId};

/// 图标位置数据库操作
pub struct IconPositionStore;

impl IconPositionStore {
    /// 创建图标位置记录
    pub fn create(conn: &Connection, icon: &IconPosition) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        
        conn.execute(
            r#"
            INSERT INTO icon_positions (id, file_path, fence_id, x, y, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            "#,
            rusqlite::params![
                icon.id,
                icon.file_path,
                icon.fence_id,
                icon.position.x,
                icon.position.y,
                now,
                now
            ]
        )?;
        
        Ok(())
    }
    
    /// 获取所有图标位置
    pub fn get_all(conn: &Connection) -> Result<Vec<IconPosition>> {
        let icons = conn
            .prepare(
                r#"
                SELECT id, file_path, fence_id, x, y, created_at, updated_at
                FROM icon_positions
                ORDER BY file_path
                "#
            )?
            .query_map([], |row| {
                Ok(IconPosition {
                    id: row.get(0)?,
                    file_path: row.get(1)?,
                    fence_id: row.get(2)?,
                    position: Position::new(row.get(3)?, row.get(4)?),
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        
        Ok(icons)
    }
    
    /// 根据文件路径获取图标位置
    pub fn get_by_path(conn: &Connection, file_path: &str) -> Result<Option<IconPosition>> {
        let result = conn.query_row(
            r#"
            SELECT id, file_path, fence_id, x, y, created_at, updated_at
            FROM icon_positions
            WHERE file_path = ?1
            "#,
            [file_path],
            |row| {
                Ok(IconPosition {
                    id: row.get(0)?,
                    file_path: row.get(1)?,
                    fence_id: row.get(2)?,
                    position: Position::new(row.get(3)?, row.get(4)?),
                })
            }
        ).ok();
        
        Ok(result)
    }
    
    /// 根据栅栏 ID 获取图标位置列表
    pub fn get_by_fence(conn: &Connection, fence_id: &FenceId) -> Result<Vec<IconPosition>> {
        let icons = conn
            .prepare(
                r#"
                SELECT id, file_path, fence_id, x, y, created_at, updated_at
                FROM icon_positions
                WHERE fence_id = ?1
                ORDER BY file_path
                "#
            )?
            .query_map([fence_id], |row| {
                Ok(IconPosition {
                    id: row.get(0)?,
                    file_path: row.get(1)?,
                    fence_id: row.get(2)?,
                    position: Position::new(row.get(3)?, row.get(4)?),
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        
        Ok(icons)
    }
    
    /// 更新图标位置
    pub fn update(conn: &Connection, icon: &IconPosition) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        
        conn.execute(
            r#"
            UPDATE icon_positions SET
                fence_id = ?2,
                x = ?3, y = ?4,
                updated_at = ?5
            WHERE file_path = ?1
            "#,
            rusqlite::params![
                icon.file_path,
                icon.fence_id,
                icon.position.x,
                icon.position.y,
                now
            ]
        )?;
        
        Ok(())
    }
    
    /// 更新图标位置坐标
    pub fn update_position(conn: &Connection, file_path: &str, x: i32, y: i32) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE icon_positions SET x = ?2, y = ?3, updated_at = ?4 WHERE file_path = ?1",
            rusqlite::params![file_path, x, y, now]
        )?;
        Ok(())
    }
    
    /// 更新图标所属栅栏
    pub fn update_fence(conn: &Connection, file_path: &str, fence_id: Option<&FenceId>) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE icon_positions SET fence_id = ?2, updated_at = ?3 WHERE file_path = ?1",
            rusqlite::params![file_path, fence_id, now]
        )?;
        Ok(())
    }
    
    /// 删除图标位置记录
    pub fn delete(conn: &Connection, file_path: &str) -> Result<()> {
        conn.execute("DELETE FROM icon_positions WHERE file_path = ?1", [file_path])?;
        Ok(())
    }
    
    /// 删除栅栏关联的所有图标位置
    pub fn delete_by_fence(conn: &Connection, fence_id: &FenceId) -> Result<()> {
        conn.execute("DELETE FROM icon_positions WHERE fence_id = ?1", [fence_id])?;
        Ok(())
    }
    
    /// 清空所有图标位置记录
    pub fn clear_all(conn: &Connection) -> Result<()> {
        conn.execute("DELETE FROM icon_positions", [])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use crate::database::schema::DatabaseSchema;
    use crate::database::fences::FenceStore;
    use crate::models::{generate_id, Fence, Rect};
    
    #[test]
    fn test_icon_position_crud() {
        let conn = Connection::open_in_memory().unwrap();
        DatabaseSchema::initialize(&conn).unwrap();
        
        // 先创建一个栅栏（外键约束）
        let fence_id = generate_id();
        let fence = Fence {
            id: fence_id.clone(),
            name: "测试栅栏".to_string(),
            bounds: Rect::new(0, 0, 200, 200),
            is_collapsed: false,
            expanded_height: 200,
            monitor_id: 0,
            icons: vec![],
            sort_rule: crate::models::SortRule::NameAsc,
            auto_rules: vec![],
            background_color: None,
        };
        FenceStore::create(&conn, &fence).unwrap();
        
        // 创建图标位置
        let icon = IconPosition {
            id: generate_id(),
            file_path: "/path/to/file.txt".to_string(),
            fence_id: Some(fence_id),
            position: Position::new(10, 20),
        };
        
        IconPositionStore::create(&conn, &icon).unwrap();
        
        // 获取图标位置
        let retrieved = IconPositionStore::get_by_path(&conn, &icon.file_path).unwrap().unwrap();
        assert_eq!(icon.file_path, retrieved.file_path);
        assert_eq!(icon.position.x, retrieved.position.x);
        
        // 更新位置
        IconPositionStore::update_position(&conn, &icon.file_path, 100, 200).unwrap();
        let updated = IconPositionStore::get_by_path(&conn, &icon.file_path).unwrap().unwrap();
        assert_eq!(updated.position.x, 100);
        assert_eq!(updated.position.y, 200);
        
        // 删除图标位置
        IconPositionStore::delete(&conn, &icon.file_path).unwrap();
        let after_delete = IconPositionStore::get_by_path(&conn, &icon.file_path).unwrap();
        assert!(after_delete.is_none());
    }
}
