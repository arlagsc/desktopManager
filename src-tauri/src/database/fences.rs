//! 栅栏表操作
//! 
//! 提供栅栏数据的数据库 CRUD 操作

use rusqlite::Connection;
use chrono::{DateTime, Utc};

use crate::error::Result;
use crate::models::{Fence, FenceId, Rect};

/// 栅栏数据库操作
pub struct FenceStore;

impl FenceStore {
    /// 创建栅栏
    pub fn create(conn: &Connection, fence: &Fence) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let background_color = fence.background_color.as_ref().map(|c| c.to_hex());
        
        conn.execute(
            r#"
            INSERT INTO fences (
                id, name, x, y, width, height, 
                is_collapsed, expanded_height, monitor_id, 
                background_color, sort_rule, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
            "#,
            rusqlite::params![
                fence.id,
                fence.name,
                fence.bounds.x,
                fence.bounds.y,
                fence.bounds.width,
                fence.bounds.height,
                fence.is_collapsed as i32,
                fence.expanded_height,
                fence.monitor_id,
                background_color,
                serde_json::to_string(&fence.sort_rule)?,
                now,
                now
            ]
        )?;
        
        Ok(())
    }
    
    /// 获取所有栅栏
    pub fn get_all(conn: &Connection) -> Result<Vec<Fence>> {
        let fences = conn
            .prepare(
                r#"
                SELECT id, name, x, y, width, height, 
                       is_collapsed, expanded_height, monitor_id, 
                       background_color, sort_rule, created_at, updated_at
                FROM fences
                ORDER BY created_at
                "#
            )?
            .query_map([], |row| {
                let sort_rule_str: String = row.get(10)?;
                let sort_rule: crate::models::SortRule = 
                    serde_json::from_str(&sort_rule_str).unwrap_or_default();
                
                let background_color_str: Option<String> = row.get(9)?;
                let background_color = background_color_str
                    .and_then(|s| crate::models::Color::from_hex(&s));
                
                Ok(Fence {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    bounds: Rect::new(row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?),
                    is_collapsed: row.get::<_, i32>(6)? != 0,
                    expanded_height: row.get(7)?,
                    monitor_id: row.get(8)?,
                    background_color,
                    sort_rule,
                    icons: Vec::new(),
                    auto_rules: Vec::new(),
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        
        Ok(fences)
    }
    
    /// 根据 ID 获取栅栏
    pub fn get_by_id(conn: &Connection, id: &FenceId) -> Result<Option<Fence>> {
        let result = conn.query_row(
            r#"
            SELECT id, name, x, y, width, height, 
                   is_collapsed, expanded_height, monitor_id, 
                   background_color, sort_rule, created_at, updated_at
            FROM fences
            WHERE id = ?1
            "#,
            [id],
            |row| {
                let sort_rule_str: String = row.get(10)?;
                let sort_rule: crate::models::SortRule = 
                    serde_json::from_str(&sort_rule_str).unwrap_or_default();
                
                let background_color_str: Option<String> = row.get(9)?;
                let background_color = background_color_str
                    .and_then(|s| crate::models::Color::from_hex(&s));
                
                Ok(Fence {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    bounds: Rect::new(row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?),
                    is_collapsed: row.get::<_, i32>(6)? != 0,
                    expanded_height: row.get(7)?,
                    monitor_id: row.get(8)?,
                    background_color,
                    sort_rule,
                    icons: Vec::new(),
                    auto_rules: Vec::new(),
                })
            }
        ).ok();
        
        Ok(result)
    }
    
    /// 更新栅栏
    pub fn update(conn: &Connection, fence: &Fence) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let background_color = fence.background_color.as_ref().map(|c| c.to_hex());
        
        conn.execute(
            r#"
            UPDATE fences SET
                name = ?2,
                x = ?3, y = ?4, width = ?5, height = ?6,
                is_collapsed = ?7, expanded_height = ?8,
                monitor_id = ?9, background_color = ?10,
                sort_rule = ?11, updated_at = ?12
            WHERE id = ?1
            "#,
            rusqlite::params![
                fence.id,
                fence.name,
                fence.bounds.x,
                fence.bounds.y,
                fence.bounds.width,
                fence.bounds.height,
                fence.is_collapsed as i32,
                fence.expanded_height,
                fence.monitor_id,
                background_color,
                serde_json::to_string(&fence.sort_rule)?,
                now
            ]
        )?;
        
        Ok(())
    }
    
    /// 删除栅栏
    pub fn delete(conn: &Connection, id: &FenceId) -> Result<()> {
        conn.execute("DELETE FROM fences WHERE id = ?1", [id])?;
        Ok(())
    }
    
    /// 更新栅栏位置
    pub fn update_position(conn: &Connection, id: &FenceId, x: i32, y: i32) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE fences SET x = ?2, y = ?3, updated_at = ?4 WHERE id = ?1",
            rusqlite::params![id, x, y, now]
        )?;
        Ok(())
    }
    
    /// 更新栅栏尺寸
    pub fn update_size(conn: &Connection, id: &FenceId, width: u32, height: u32) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE fences SET width = ?2, height = ?3, updated_at = ?4 WHERE id = ?1",
            rusqlite::params![id, width, height, now]
        )?;
        Ok(())
    }
    
    /// 更新折叠状态
    pub fn update_collapsed(conn: &Connection, id: &FenceId, is_collapsed: bool) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE fences SET is_collapsed = ?2, updated_at = ?3 WHERE id = ?1",
            rusqlite::params![id, is_collapsed as i32, now]
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use crate::database::schema::DatabaseSchema;
    use crate::models::{generate_id, SortRule};
    
    #[test]
    fn test_fence_crud() {
        let conn = Connection::open_in_memory().unwrap();
        DatabaseSchema::initialize(&conn).unwrap();
        
        // 创建栅栏
        let fence = Fence {
            id: generate_id(),
            name: "测试栅栏".to_string(),
            bounds: Rect::new(100, 100, 200, 150),
            is_collapsed: false,
            expanded_height: 150,
            monitor_id: 0,
            background_color: None,
            sort_rule: SortRule::NameAsc,
            icons: Vec::new(),
            auto_rules: Vec::new(),
        };
        
        FenceStore::create(&conn, &fence).unwrap();
        
        // 获取栅栏
        let retrieved = FenceStore::get_by_id(&conn, &fence.id).unwrap().unwrap();
        assert_eq!(fence.id, retrieved.id);
        assert_eq!(fence.name, retrieved.name);
        
        // 更新栅栏
        let mut updated_fence = retrieved.clone();
        updated_fence.name = "更新后的栅栏".to_string();
        FenceStore::update(&conn, &updated_fence).unwrap();
        
        let after_update = FenceStore::get_by_id(&conn, &fence.id).unwrap().unwrap();
        assert_eq!(after_update.name, "更新后的栅栏");
        
        // 获取所有栅栏
        let all_fences = FenceStore::get_all(&conn).unwrap();
        assert_eq!(all_fences.len(), 1);
        
        // 删除栅栏
        FenceStore::delete(&conn, &fence.id).unwrap();
        let after_delete = FenceStore::get_by_id(&conn, &fence.id).unwrap();
        assert!(after_delete.is_none());
    }
}
