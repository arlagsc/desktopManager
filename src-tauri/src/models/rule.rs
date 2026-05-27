//! 规则数据模型
//! 
//! 定义自动归类规则相关的数据结构

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

use super::{Id, generate_id, FenceId, FileType};

/// 规则 ID 类型
pub type RuleId = Id;

/// 归类规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassificationRule {
    /// 规则 ID
    pub id: RuleId,
    
    /// 规则名称
    pub name: String,
    
    /// 匹配条件
    pub condition: MatchCondition,
    
    /// 目标栅栏 ID
    pub target_fence: FenceId,
    
    /// 优先级（1-100，越高越优先）
    /// 
    /// **验证: 需求 14.5, 14.8**
    #[serde(default = "default_priority")]
    pub priority: u8,
    
    /// 是否启用
    /// 
    /// **验证: 需求 14.7**
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    
    /// 创建时间
    /// 
    /// 用于相同优先级规则的排序
    /// 
    /// **验证: 需求 14.6**
    #[serde(default = "Utc::now")]
    pub created_at: DateTime<Utc>,
}

fn default_priority() -> u8 {
    50
}

fn default_enabled() -> bool {
    true
}

impl ClassificationRule {
    /// 创建新规则
    pub fn new(name: String, condition: MatchCondition, target_fence: FenceId) -> Self {
        Self {
            id: generate_id(),
            name,
            condition,
            target_fence,
            priority: 50,
            enabled: true,
            created_at: Utc::now(),
        }
    }
    
    /// 创建扩展名匹配规则
    pub fn for_extensions(name: String, extensions: Vec<String>, target_fence: FenceId) -> Self {
        Self::new(name, MatchCondition::Extension(extensions), target_fence)
    }
    
    /// 创建通配符匹配规则
    pub fn for_wildcard(name: String, pattern: String, target_fence: FenceId) -> Self {
        Self::new(name, MatchCondition::Wildcard(pattern), target_fence)
    }
    
    /// 创建文件类型匹配规则
    pub fn for_file_type(name: String, file_type: FileType, target_fence: FenceId) -> Self {
        Self::new(name, MatchCondition::FileType(file_type), target_fence)
    }
    
    /// 设置优先级
    /// 
    /// **验证: 需求 14.5, 14.8**
    pub fn with_priority(mut self, priority: u8) -> Self {
        self.priority = priority.clamp(1, 100);
        self
    }
    
    /// 设置启用状态
    /// 
    /// **验证: 需求 14.7**
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    
    /// 设置创建时间
    pub fn with_created_at(mut self, created_at: DateTime<Utc>) -> Self {
        self.created_at = created_at;
        self
    }
    
    /// 验证优先级是否在有效范围内
    /// 
    /// **验证: 需求 14.8**
    pub fn is_priority_valid(&self) -> bool {
        self.priority >= 1 && self.priority <= 100
    }
    
    /// 规范化优先级值
    /// 
    /// 将超出范围的优先级值限制在有效范围内
    pub fn normalize_priority(&mut self) {
        self.priority = self.priority.clamp(1, 100);
    }
}

/// 匹配条件
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchCondition {
    /// 扩展名匹配（精确匹配）
    Extension(Vec<String>),
    
    /// 文件名通配符匹配
    Wildcard(String),
    
    /// 文件类型匹配
    FileType(FileType),
    
    /// 组合条件（AND）
    And { left: Box<MatchCondition>, right: Box<MatchCondition> },
    
    /// 组合条件（OR）
    Or { left: Box<MatchCondition>, right: Box<MatchCondition> },
}

impl MatchCondition {
    /// 创建扩展名条件
    pub fn extension(exts: Vec<&str>) -> Self {
        MatchCondition::Extension(exts.iter().map(|s| s.to_string()).collect())
    }
    
    /// 创建通配符条件
    pub fn wildcard(pattern: &str) -> Self {
        MatchCondition::Wildcard(pattern.to_string())
    }
    
    /// 创建文件类型条件
    pub fn file_type(file_type: FileType) -> Self {
        MatchCondition::FileType(file_type)
    }
    
    /// 创建 AND 组合条件
    pub fn and(left: MatchCondition, right: MatchCondition) -> Self {
        MatchCondition::And { left: Box::new(left), right: Box::new(right) }
    }
    
    /// 创建 OR 组合条件
    pub fn or(left: MatchCondition, right: MatchCondition) -> Self {
        MatchCondition::Or { left: Box::new(left), right: Box::new(right) }
    }
}

/// 文件类型映射
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileTypeMapping {
    /// 扩展名
    pub extension: String,
    
    /// 文件类型
    pub file_type: FileType,
}

impl FileTypeMapping {
    /// 创建新映射
    pub fn new(extension: String, file_type: FileType) -> Self {
        Self { extension, file_type }
    }
}

/// 获取默认文件类型映射表
/// 
/// 注意：此函数已废弃，请使用 `FileTypeRegistry::get_default_mappings()`
/// 
/// **验证: 需求 15.1**
#[deprecated(since = "0.2.0", note = "请使用 FileTypeRegistry::get_default_mappings()")]
pub fn get_default_type_mappings() -> Vec<FileTypeMapping> {
    // 委托给 FileTypeRegistry
    crate::models::FileTypeRegistry::get_default_mappings()
        .into_iter()
        .map(|m| FileTypeMapping::new(m.extension, m.file_type))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::FileTypeRegistry;
    
    #[test]
    fn test_rule_creation() {
        let rule = ClassificationRule::for_extensions(
            "文档规则".to_string(),
            vec!["doc".to_string(), "pdf".to_string()],
            "fence-1".to_string(),
        );
        
        assert!(!rule.id.is_empty());
        assert_eq!(rule.name, "文档规则");
        assert_eq!(rule.priority, 50);
        assert!(rule.enabled);
    }
    
    #[test]
    fn test_rule_with_priority() {
        let rule = ClassificationRule::for_extensions(
            "高优先级规则".to_string(),
            vec!["exe".to_string()],
            "fence-1".to_string(),
        ).with_priority(90);
        
        assert_eq!(rule.priority, 90);
    }
    
    #[test]
    fn test_rule_priority_clamp() {
        let rule = ClassificationRule::for_extensions(
            "规则".to_string(),
            vec!["txt".to_string()],
            "fence-1".to_string(),
        ).with_priority(150); // 超过最大值
        
        assert_eq!(rule.priority, 100);
    }
    
    #[test]
    fn test_match_condition_helpers() {
        let ext_cond = MatchCondition::extension(vec!["doc", "pdf"]);
        if let MatchCondition::Extension(exts) = ext_cond {
            assert_eq!(exts.len(), 2);
        } else {
            panic!("条件类型不匹配");
        }
        
        let wildcard_cond = MatchCondition::wildcard("*.txt");
        if let MatchCondition::Wildcard(pattern) = wildcard_cond {
            assert_eq!(pattern, "*.txt");
        } else {
            panic!("条件类型不匹配");
        }
        
        let file_type_cond = MatchCondition::file_type(FileType::Image);
        if let MatchCondition::FileType(ft) = file_type_cond {
            assert_eq!(ft, FileType::Image);
        } else {
            panic!("条件类型不匹配");
        }
    }
    
    #[test]
    fn test_combined_conditions() {
        let left = MatchCondition::extension(vec!["doc"]);
        let right = MatchCondition::file_type(FileType::Document);
        
        let and_cond = MatchCondition::and(left.clone(), right.clone());
        if let MatchCondition::And { left: l, right: r } = and_cond {
            assert!(matches!(*l, MatchCondition::Extension(_)));
            assert!(matches!(*r, MatchCondition::FileType(_)));
        } else {
            panic!("条件类型不匹配");
        }
        
        let or_cond = MatchCondition::or(left, right);
        if let MatchCondition::Or { left: l, right: r } = or_cond {
            assert!(matches!(*l, MatchCondition::Extension(_)));
            assert!(matches!(*r, MatchCondition::FileType(_)));
        } else {
            panic!("条件类型不匹配");
        }
    }
    
    #[test]
    fn test_default_type_mappings_from_registry() {
        // 使用新的 FileTypeRegistry 获取默认映射
        let mappings = FileTypeRegistry::get_default_mappings();
        
        // 验证至少有 100 种扩展名映射
        assert!(mappings.len() >= 100, 
            "默认映射应该至少有 100 种扩展名，当前有 {}", mappings.len());
        
        // 验证一些常见扩展名
        let doc_mapping = mappings.iter().find(|m| m.extension == "doc");
        assert!(doc_mapping.is_some());
        assert_eq!(doc_mapping.unwrap().file_type, FileType::Document);
        
        let jpg_mapping = mappings.iter().find(|m| m.extension == "jpg");
        assert!(jpg_mapping.is_some());
        assert_eq!(jpg_mapping.unwrap().file_type, FileType::Image);
    }
    
    #[test]
    fn test_file_type_mapping_creation() {
        let mapping = FileTypeMapping::new("custom".to_string(), FileType::Code);
        assert_eq!(mapping.extension, "custom");
        assert_eq!(mapping.file_type, FileType::Code);
    }
}
