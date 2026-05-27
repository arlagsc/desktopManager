//! 待办事项表操作
//! 
//! 提供待办事项数据的数据库 CRUD 操作

use rusqlite::Connection;
use chrono::Utc;

use crate::error::Result;
use crate::models::{TodoItem, TodoList, TodoId, TodoListId, Priority, Position, Rect};

/// 待办事项数据库操作
pub struct TodoStore;

impl TodoStore {
    // ============ 待办列表操作 ============
    
    /// 创建待办列表
    pub fn create_list(conn: &Connection, list: &TodoList) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        
        conn.execute(
            r#"
            INSERT INTO todo_lists (
                id, title, x, y, width, height, 
                is_minimized, monitor_id, sort_mode, filter_mode, 
                created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
            "#,
            rusqlite::params![
                list.id,
                list.title,
                list.position.x,
                list.position.y,
                list.position.width,
                list.position.height,
                list.is_minimized as i32,
                list.monitor_id,
                serde_json::to_string(&list.sort_mode)?,
                serde_json::to_string(&list.filter_mode)?,
                now,
                now
            ]
        )?;
        
        Ok(())
    }
    
    /// 获取所有待办列表
    pub fn get_all_lists(conn: &Connection) -> Result<Vec<TodoList>> {
        let lists = conn
            .prepare(
                r#"
                SELECT id, title, x, y, width, height, 
                       is_minimized, monitor_id, sort_mode, filter_mode, 
                       created_at, updated_at
                FROM todo_lists
                ORDER BY created_at
                "#
            )?
            .query_map([], |row| {
                let sort_mode_str: String = row.get(8)?;
                let filter_mode_str: String = row.get(9)?;
                
                Ok(TodoList {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    position: Rect::new(row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?),
                    is_minimized: row.get::<_, i32>(6)? != 0,
                    monitor_id: row.get(7)?,
                    sort_mode: serde_json::from_str(&sort_mode_str).unwrap_or_default(),
                    filter_mode: serde_json::from_str(&filter_mode_str).unwrap_or_default(),
                    items: Vec::new(), // 需要单独加载
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        
        Ok(lists)
    }
    
    /// 根据 ID 获取待办列表
    pub fn get_list_by_id(conn: &Connection, id: &TodoListId) -> Result<Option<TodoList>> {
        let result = conn.query_row(
            r#"
            SELECT id, title, x, y, width, height, 
                   is_minimized, monitor_id, sort_mode, filter_mode, 
                   created_at, updated_at
            FROM todo_lists
            WHERE id = ?1
            "#,
            [id],
            |row| {
                let sort_mode_str: String = row.get(8)?;
                let filter_mode_str: String = row.get(9)?;
                
                Ok(TodoList {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    position: Rect::new(row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?),
                    is_minimized: row.get::<_, i32>(6)? != 0,
                    monitor_id: row.get(7)?,
                    sort_mode: serde_json::from_str(&sort_mode_str).unwrap_or_default(),
                    filter_mode: serde_json::from_str(&filter_mode_str).unwrap_or_default(),
                    items: Vec::new(),
                })
            }
        ).ok();
        
        Ok(result)
    }
    
    /// 更新待办列表
    pub fn update_list(conn: &Connection, list: &TodoList) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        
        conn.execute(
            r#"
            UPDATE todo_lists SET
                title = ?2,
                x = ?3, y = ?4, width = ?5, height = ?6,
                is_minimized = ?7, monitor_id = ?8,
                sort_mode = ?9, filter_mode = ?10,
                updated_at = ?11
            WHERE id = ?1
            "#,
            rusqlite::params![
                list.id,
                list.title,
                list.position.x,
                list.position.y,
                list.position.width,
                list.position.height,
                list.is_minimized as i32,
                list.monitor_id,
                serde_json::to_string(&list.sort_mode)?,
                serde_json::to_string(&list.filter_mode)?,
                now
            ]
        )?;
        
        Ok(())
    }
    
    /// 删除待办列表
    pub fn delete_list(conn: &Connection, id: &TodoListId) -> Result<()> {
        conn.execute("DELETE FROM todo_lists WHERE id = ?1", [id])?;
        Ok(())
    }
    
    // ============ 待办事项操作 ============
    
    /// 创建待办事项
    pub fn create_item(conn: &Connection, item: &TodoItem) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        
        conn.execute(
            r#"
            INSERT INTO todo_items (
                id, list_id, text, completed, priority, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            "#,
            rusqlite::params![
                item.id,
                item.list_id,
                item.text,
                item.completed as i32,
                serde_json::to_string(&item.priority)?,
                now,
                now
            ]
        )?;
        
        Ok(())
    }
    
    /// 获取列表中的所有待办事项
    pub fn get_items_by_list(conn: &Connection, list_id: &TodoListId) -> Result<Vec<TodoItem>> {
        let items = conn
            .prepare(
                r#"
                SELECT id, list_id, text, completed, priority, created_at, updated_at
                FROM todo_items
                WHERE list_id = ?1
                ORDER BY created_at
                "#
            )?
            .query_map([list_id], |row| {
                let priority_str: String = row.get(4)?;
                
                Ok(TodoItem {
                    id: row.get(0)?,
                    list_id: row.get(1)?,
                    text: row.get(2)?,
                    completed: row.get::<_, i32>(3)? != 0,
                    priority: serde_json::from_str(&priority_str).unwrap_or_default(),
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        
        Ok(items)
    }
    
    /// 根据 ID 获取待办事项
    pub fn get_item_by_id(conn: &Connection, id: &TodoId) -> Result<Option<TodoItem>> {
        let result = conn.query_row(
            r#"
            SELECT id, list_id, text, completed, priority, created_at, updated_at
            FROM todo_items
            WHERE id = ?1
            "#,
            [id],
            |row| {
                let priority_str: String = row.get(4)?;
                
                Ok(TodoItem {
                    id: row.get(0)?,
                    list_id: row.get(1)?,
                    text: row.get(2)?,
                    completed: row.get::<_, i32>(3)? != 0,
                    priority: serde_json::from_str(&priority_str).unwrap_or_default(),
                })
            }
        ).ok();
        
        Ok(result)
    }
    
    /// 更新待办事项
    pub fn update_item(conn: &Connection, item: &TodoItem) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        
        conn.execute(
            r#"
            UPDATE todo_items SET
                text = ?2,
                completed = ?3,
                priority = ?4,
                updated_at = ?5
            WHERE id = ?1
            "#,
            rusqlite::params![
                item.id,
                item.text,
                item.completed as i32,
                serde_json::to_string(&item.priority)?,
                now
            ]
        )?;
        
        Ok(())
    }
    
    /// 删除待办事项
    pub fn delete_item(conn: &Connection, id: &TodoId) -> Result<()> {
        conn.execute("DELETE FROM todo_items WHERE id = ?1", [id])?;
        Ok(())
    }
    
    /// 更新待办事项完成状态
    pub fn update_item_completed(conn: &Connection, id: &TodoId, completed: bool) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE todo_items SET completed = ?2, updated_at = ?3 WHERE id = ?1",
            rusqlite::params![id, completed as i32, now]
        )?;
        Ok(())
    }
    
    /// 更新待办事项优先级
    pub fn update_item_priority(conn: &Connection, id: &TodoId, priority: Priority) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE todo_items SET priority = ?2, updated_at = ?3 WHERE id = ?1",
            rusqlite::params![id, serde_json::to_string(&priority)?, now]
        )?;
        Ok(())
    }
    
    /// 统计列表中的待办事项数量
    pub fn count_items_by_list(conn: &Connection, list_id: &TodoListId) -> Result<i32> {
        let count: i32 = conn.query_row(
            "SELECT COUNT(*) FROM todo_items WHERE list_id = ?1",
            [list_id],
            |row| row.get(0)
        )?;
        Ok(count)
    }
    
    /// 获取所有待办事项（用于 API）
    pub fn get_all_items(conn: &Connection) -> Result<Vec<TodoItem>> {
        let items = conn
            .prepare(
                r#"
                SELECT id, list_id, text, completed, priority, created_at, updated_at
                FROM todo_items
                ORDER BY created_at
                "#
            )?
            .query_map([], |row| {
                let priority_str: String = row.get(4)?;
                
                Ok(TodoItem {
                    id: row.get(0)?,
                    list_id: row.get(1)?,
                    text: row.get(2)?,
                    completed: row.get::<_, i32>(3)? != 0,
                    priority: serde_json::from_str(&priority_str).unwrap_or_default(),
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        
        Ok(items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use crate::database::schema::DatabaseSchema;
    use crate::models::{generate_id, TodoSortMode, TodoFilterMode};
    
    #[test]
    fn test_todo_list_crud() {
        let conn = Connection::open_in_memory().unwrap();
        DatabaseSchema::initialize(&conn).unwrap();
        
        // 创建待办列表
        let list = TodoList {
            id: generate_id(),
            title: "我的待办".to_string(),
            position: Rect::new(100, 100, 300, 400),
            is_minimized: false,
            monitor_id: 0,
            sort_mode: TodoSortMode::CreatedTime,
            filter_mode: TodoFilterMode::All,
            items: Vec::new(),
        };
        
        TodoStore::create_list(&conn, &list).unwrap();
        
        // 获取待办列表
        let retrieved = TodoStore::get_list_by_id(&conn, &list.id).unwrap().unwrap();
        assert_eq!(list.title, retrieved.title);
        
        // 更新待办列表
        let mut updated_list = retrieved.clone();
        updated_list.title = "更新后的待办".to_string();
        TodoStore::update_list(&conn, &updated_list).unwrap();
        
        let after_update = TodoStore::get_list_by_id(&conn, &list.id).unwrap().unwrap();
        assert_eq!(after_update.title, "更新后的待办");
        
        // 删除待办列表
        TodoStore::delete_list(&conn, &list.id).unwrap();
        let after_delete = TodoStore::get_list_by_id(&conn, &list.id).unwrap();
        assert!(after_delete.is_none());
    }
    
    #[test]
    fn test_todo_item_crud() {
        let conn = Connection::open_in_memory().unwrap();
        DatabaseSchema::initialize(&conn).unwrap();
        
        // 先创建列表
        let list = TodoList {
            id: generate_id(),
            title: "测试列表".to_string(),
            position: Rect::new(100, 100, 300, 400),
            is_minimized: false,
            monitor_id: 0,
            sort_mode: TodoSortMode::CreatedTime,
            filter_mode: TodoFilterMode::All,
            items: Vec::new(),
        };
        TodoStore::create_list(&conn, &list).unwrap();
        
        // 创建待办事项
        let item = TodoItem {
            id: generate_id(),
            list_id: list.id.clone(),
            text: "完成任务".to_string(),
            completed: false,
            priority: Priority::High,
        };
        
        TodoStore::create_item(&conn, &item).unwrap();
        
        // 获取待办事项
        let retrieved = TodoStore::get_item_by_id(&conn, &item.id).unwrap().unwrap();
        assert_eq!(item.text, retrieved.text);
        assert_eq!(item.priority, retrieved.priority);
        
        // 更新完成状态
        TodoStore::update_item_completed(&conn, &item.id, true).unwrap();
        let updated = TodoStore::get_item_by_id(&conn, &item.id).unwrap().unwrap();
        assert!(updated.completed);
        
        // 统计数量
        let count = TodoStore::count_items_by_list(&conn, &list.id).unwrap();
        assert_eq!(count, 1);
    }
}
