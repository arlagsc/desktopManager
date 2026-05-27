//! 归类规则表操作
//! 
//! 提供归类规则数据的数据库 CRUD 操作

use rusqlite::Connection;
use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::models::{ClassificationRule, RuleId, MatchCondition, FenceId};

/// 归类规则数据库操作
pub struct RuleStore;

/// 规则存储时的条件序列化结构
#[derive(Debug, Serialize, Deserialize)]
struct ConditionData {
    condition_type: String,
    condition_value: String,
}

impl RuleStore {
    /// 创建归类规则
    pub fn create(conn: &Connection, rule: &ClassificationRule) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let condition_data = Self::serialize_condition(&rule.condition)?;
        
        conn.execute(
            r#"
            INSERT INTO classification_rules (
                id, name, condition_type, condition_value, 
                target_fence_id, priority, enabled, created_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            "#,
            rusqlite::params![
                rule.id,
                rule.name,
                condition_data.condition_type,
                condition_data.condition_value,
                rule.target_fence,
                rule.priority,
                rule.enabled as i32,
                now
            ]
        )?;
        
        Ok(())
    }
    
    /// 获取所有规则
    /// 
    /// 按优先级降序、创建时间升序排列
    /// 
    /// **验证: 需求 14.5, 14.6**
    pub fn get_all(conn: &Connection) -> Result<Vec<ClassificationRule>> {
        let rules = conn
            .prepare(
                r#"
                SELECT id, name, condition_type, condition_value, 
                       target_fence_id, priority, enabled, created_at
                FROM classification_rules
                ORDER BY priority DESC, created_at ASC
                "#
            )?
            .query_map([], |row| {
                let condition_type: String = row.get(2)?;
                let condition_value: String = row.get(3)?;
                let condition = Self::deserialize_condition(&condition_type, &condition_value)
                    .unwrap_or(MatchCondition::Extension(Vec::new()));
                
                let created_at_str: String = row.get(7)?;
                let created_at = chrono::DateTime::parse_from_rfc3339(&created_at_str)
                    .map(|dt| dt.with_timezone(&chrono::Utc))
                    .unwrap_or_else(|_| chrono::Utc::now());
                
                Ok(ClassificationRule {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    condition,
                    target_fence: row.get(4)?,
                    priority: row.get(5)?,
                    enabled: row.get::<_, i32>(6)? != 0,
                    created_at,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        
        Ok(rules)
    }
    
    /// 获取所有启用的规则
    /// 
    /// 按优先级降序、创建时间升序排列
    /// 
    /// **验证: 需求 14.5, 14.6, 14.7**
    pub fn get_enabled(conn: &Connection) -> Result<Vec<ClassificationRule>> {
        let rules = conn
            .prepare(
                r#"
                SELECT id, name, condition_type, condition_value, 
                       target_fence_id, priority, enabled, created_at
                FROM classification_rules
                WHERE enabled = 1
                ORDER BY priority DESC, created_at ASC
                "#
            )?
            .query_map([], |row| {
                let condition_type: String = row.get(2)?;
                let condition_value: String = row.get(3)?;
                let condition = Self::deserialize_condition(&condition_type, &condition_value)
                    .unwrap_or(MatchCondition::Extension(Vec::new()));
                
                let created_at_str: String = row.get(7)?;
                let created_at = chrono::DateTime::parse_from_rfc3339(&created_at_str)
                    .map(|dt| dt.with_timezone(&chrono::Utc))
                    .unwrap_or_else(|_| chrono::Utc::now());
                
                Ok(ClassificationRule {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    condition,
                    target_fence: row.get(4)?,
                    priority: row.get(5)?,
                    enabled: true,
                    created_at,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        
        Ok(rules)
    }
    
    /// 根据 ID 获取规则
    pub fn get_by_id(conn: &Connection, id: &RuleId) -> Result<Option<ClassificationRule>> {
        let result = conn.query_row(
            r#"
            SELECT id, name, condition_type, condition_value, 
                   target_fence_id, priority, enabled, created_at
            FROM classification_rules
            WHERE id = ?1
            "#,
            [id],
            |row| {
                let condition_type: String = row.get(2)?;
                let condition_value: String = row.get(3)?;
                let condition = Self::deserialize_condition(&condition_type, &condition_value)
                    .unwrap_or(MatchCondition::Extension(Vec::new()));
                
                let created_at_str: String = row.get(7)?;
                let created_at = chrono::DateTime::parse_from_rfc3339(&created_at_str)
                    .map(|dt| dt.with_timezone(&chrono::Utc))
                    .unwrap_or_else(|_| chrono::Utc::now());
                
                Ok(ClassificationRule {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    condition,
                    target_fence: row.get(4)?,
                    priority: row.get(5)?,
                    enabled: row.get::<_, i32>(6)? != 0,
                    created_at,
                })
            }
        ).ok();
        
        Ok(result)
    }
    
    /// 更新规则
    pub fn update(conn: &Connection, rule: &ClassificationRule) -> Result<()> {
        let condition_data = Self::serialize_condition(&rule.condition)?;
        
        conn.execute(
            r#"
            UPDATE classification_rules SET
                name = ?2,
                condition_type = ?3,
                condition_value = ?4,
                target_fence_id = ?5,
                priority = ?6,
                enabled = ?7
            WHERE id = ?1
            "#,
            rusqlite::params![
                rule.id,
                rule.name,
                condition_data.condition_type,
                condition_data.condition_value,
                rule.target_fence,
                rule.priority,
                rule.enabled as i32
            ]
        )?;
        
        Ok(())
    }
    
    /// 删除规则
    pub fn delete(conn: &Connection, id: &RuleId) -> Result<()> {
        conn.execute("DELETE FROM classification_rules WHERE id = ?1", [id])?;
        Ok(())
    }
    
    /// 更新规则启用状态
    pub fn update_enabled(conn: &Connection, id: &RuleId, enabled: bool) -> Result<()> {
        conn.execute(
            "UPDATE classification_rules SET enabled = ?2 WHERE id = ?1",
            rusqlite::params![id, enabled as i32]
        )?;
        Ok(())
    }
    
    /// 序列化匹配条件
    fn serialize_condition(condition: &MatchCondition) -> Result<ConditionData> {
        match condition {
            MatchCondition::Extension(exts) => {
                Ok(ConditionData {
                    condition_type: "extension".to_string(),
                    condition_value: serde_json::to_string(exts)?,
                })
            }
            MatchCondition::Wildcard(pattern) => {
                Ok(ConditionData {
                    condition_type: "wildcard".to_string(),
                    condition_value: pattern.clone(),
                })
            }
            MatchCondition::FileType(file_type) => {
                Ok(ConditionData {
                    condition_type: "file_type".to_string(),
                    condition_value: serde_json::to_string(file_type)?,
                })
            }
            MatchCondition::And { .. } | MatchCondition::Or { .. } => {
                // 组合条件使用 JSON 序列化
                Ok(ConditionData {
                    condition_type: "composite".to_string(),
                    condition_value: serde_json::to_string(condition)?,
                })
            }
        }
    }
    
    /// 反序列化匹配条件
    fn deserialize_condition(condition_type: &str, condition_value: &str) -> Result<MatchCondition> {
        match condition_type {
            "extension" => {
                let exts: Vec<String> = serde_json::from_str(condition_value)?;
                Ok(MatchCondition::Extension(exts))
            }
            "wildcard" => {
                Ok(MatchCondition::Wildcard(condition_value.to_string()))
            }
            "file_type" => {
                let file_type: crate::models::FileType = serde_json::from_str(condition_value)?;
                Ok(MatchCondition::FileType(file_type))
            }
            "composite" => {
                let condition: MatchCondition = serde_json::from_str(condition_value)?;
                Ok(condition)
            }
            _ => {
                Err(crate::error::AppError::InvalidInput(
                    format!("未知的条件类型: {}", condition_type)
                ))
            }
        }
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
    fn test_rule_crud() {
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
        
        // 创建规则
        let rule = ClassificationRule {
            id: generate_id(),
            name: "文档归类".to_string(),
            condition: MatchCondition::Extension(vec!["doc".to_string(), "pdf".to_string()]),
            target_fence: fence_id,
            priority: 50,
            enabled: true,
            created_at: chrono::Utc::now(),
        };
        
        RuleStore::create(&conn, &rule).unwrap();
        
        // 获取规则
        let retrieved = RuleStore::get_by_id(&conn, &rule.id).unwrap().unwrap();
        assert_eq!(rule.name, retrieved.name);
        assert_eq!(rule.priority, retrieved.priority);
        
        // 更新规则
        let mut updated_rule = retrieved.clone();
        updated_rule.priority = 80;
        RuleStore::update(&conn, &updated_rule).unwrap();
        
        let after_update = RuleStore::get_by_id(&conn, &rule.id).unwrap().unwrap();
        assert_eq!(after_update.priority, 80);
        
        // 删除规则
        RuleStore::delete(&conn, &rule.id).unwrap();
        let after_delete = RuleStore::get_by_id(&conn, &rule.id).unwrap();
        assert!(after_delete.is_none());
    }
    
    #[test]
    fn test_wildcard_condition() {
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
        
        let rule = ClassificationRule {
            id: generate_id(),
            name: "通配符规则".to_string(),
            condition: MatchCondition::Wildcard("*.txt".to_string()),
            target_fence: fence_id,
            priority: 50,
            enabled: true,
            created_at: chrono::Utc::now(),
        };
        
        RuleStore::create(&conn, &rule).unwrap();
        let retrieved = RuleStore::get_by_id(&conn, &rule.id).unwrap().unwrap();
        
        if let MatchCondition::Wildcard(pattern) = retrieved.condition {
            assert_eq!(pattern, "*.txt");
        } else {
            panic!("条件类型不匹配");
        }
    }
}
