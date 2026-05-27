//! 规则引擎
//! 
//! 提供文件自动归类的核心逻辑
//! 
//! **验证: 需求 14.1-14.8**

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::models::{ClassificationRule, RuleId, FenceId, MatchCondition, FileType, FileTypeRegistry};
use crate::error::{AppError, Result};
use super::matcher::{RuleMatcher, FileInfoForMatch};

/// 规则匹配结果
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchResult {
    /// 匹配的规则 ID
    pub rule_id: RuleId,
    /// 目标栅栏 ID
    pub target_fence: FenceId,
    /// 规则名称
    pub rule_name: String,
    /// 规则优先级
    pub priority: u8,
}

/// 规则引擎配置
#[derive(Debug, Clone)]
pub struct RuleEngineConfig {
    /// 是否启用规则缓存
    pub enable_cache: bool,
    /// 缓存最大条目数
    pub cache_max_entries: usize,
    /// 缓存过期时间（秒）
    pub cache_ttl_seconds: u64,
    /// 默认栅栏 ID（当没有规则匹配时使用）
    pub default_fence: Option<FenceId>,
}

impl Default for RuleEngineConfig {
    fn default() -> Self {
        Self {
            enable_cache: true,
            cache_max_entries: 1000,
            cache_ttl_seconds: 300, // 5 分钟
            default_fence: None,
        }
    }
}

/// 规则引擎
/// 
/// 负责管理归类规则并执行文件分类
/// 
/// **验证: 需求 14.1-14.8**
pub struct RuleEngine {
    /// 归类规则列表
    rules: Arc<RwLock<HashMap<RuleId, ClassificationRule>>>,
    /// 规则匹配器
    matcher: Arc<RwLock<RuleMatcher>>,
    /// 引擎配置
    config: RuleEngineConfig,
    /// 匹配结果缓存（文件路径 -> 匹配结果）
    cache: Arc<RwLock<HashMap<String, CachedMatch>>>,
}

/// 缓存的匹配结果
#[derive(Debug, Clone)]
struct CachedMatch {
    /// 匹配结果
    result: Option<MatchResult>,
    /// 缓存时间
    cached_at: DateTime<Utc>,
}

impl Default for RuleEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl RuleEngine {
    /// 创建新的规则引擎
    pub fn new() -> Self {
        Self::with_config(RuleEngineConfig::default())
    }

    /// 使用自定义配置创建规则引擎
    pub fn with_config(config: RuleEngineConfig) -> Self {
        Self {
            rules: Arc::new(RwLock::new(HashMap::new())),
            matcher: Arc::new(RwLock::new(RuleMatcher::new())),
            config,
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 添加规则
    pub async fn add_rule(&self, rule: ClassificationRule) {
        let mut rules = self.rules.write().await;
        rules.insert(rule.id.clone(), rule);
        
        // 清空缓存（规则变化后缓存失效）
        if self.config.enable_cache {
            self.cache.write().await.clear();
        }
    }

    /// 批量添加规则
    pub async fn add_rules(&self, new_rules: Vec<ClassificationRule>) {
        let mut rules = self.rules.write().await;
        for rule in new_rules {
            rules.insert(rule.id.clone(), rule);
        }
        
        // 清空缓存
        if self.config.enable_cache {
            self.cache.write().await.clear();
        }
    }

    /// 移除规则
    pub async fn remove_rule(&self, rule_id: &RuleId) -> Option<ClassificationRule> {
        let mut rules = self.rules.write().await;
        let removed = rules.remove(rule_id);
        
        if removed.is_some() && self.config.enable_cache {
            self.cache.write().await.clear();
        }
        
        removed
    }

    /// 获取所有规则
    pub async fn get_rules(&self) -> Vec<ClassificationRule> {
        let rules = self.rules.read().await;
        rules.values().cloned().collect()
    }

    /// 获取规则数量
    pub async fn rule_count(&self) -> usize {
        self.rules.read().await.len()
    }

    /// 清空所有规则
    pub async fn clear_rules(&self) {
        self.rules.write().await.clear();
        
        if self.config.enable_cache {
            self.cache.write().await.clear();
        }
    }

    /// 设置默认栅栏
    pub fn set_default_fence(&mut self, fence_id: Option<FenceId>) {
        self.config.default_fence = fence_id;
    }

    /// 获取文件类型注册表
    pub async fn get_file_type_registry(&self) -> FileTypeRegistry {
        let matcher = self.matcher.read().await;
        matcher.get_file_type_registry().clone()
    }

    /// 更新文件类型映射
    pub async fn add_file_type_mapping(&self, extension: String, file_type: FileType) -> Result<()> {
        let mut matcher = self.matcher.write().await;
        matcher.get_file_type_registry_mut().add_mapping(extension, file_type)
            .map_err(|e| AppError::InvalidInput(e))
    }

    /// 分类文件
    /// 
    /// 根据规则匹配结果返回目标栅栏 ID
    /// 
    /// **验证: 需求 14.1, 14.5-14.8**
    pub async fn classify_file(&self, file_path: &str, file: &FileInfoForMatch) -> Option<MatchResult> {
        // 检查缓存
        if self.config.enable_cache {
            let cache = self.cache.read().await;
            if let Some(cached) = cache.get(file_path) {
                let now = Utc::now();
                let elapsed = (now - cached.cached_at).num_seconds() as u64;
                if elapsed < self.config.cache_ttl_seconds {
                    return cached.result.clone();
                }
            }
        }

        // 执行匹配
        let result = self.do_classify(file).await;

        // 缓存结果
        if self.config.enable_cache {
            let mut cache = self.cache.write().await;
            
            // 检查缓存大小限制
            if cache.len() >= self.config.cache_max_entries {
                // 简单的 LRU：移除最旧的条目
                let oldest_key = cache
                    .iter()
                    .min_by_key(|(_, v)| v.cached_at)
                    .map(|(k, _)| k.clone());
                
                if let Some(key) = oldest_key {
                    cache.remove(&key);
                }
            }
            
            cache.insert(file_path.to_string(), CachedMatch {
                result: result.clone(),
                cached_at: Utc::now(),
            });
        }

        result
    }

    /// 执行实际的分类逻辑
    /// 
    /// **验证: 需求 14.1, 14.5-14.8**
    async fn do_classify(&self, file: &FileInfoForMatch) -> Option<MatchResult> {
        let rules = self.rules.read().await;
        let mut matcher = self.matcher.write().await;

        // 收集所有匹配的规则
        let mut matching_rules: Vec<&ClassificationRule> = rules
            .values()
            .filter(|r| r.enabled && matcher.matches(&r.condition, file))
            .collect();

        if matching_rules.is_empty() {
            // 没有匹配的规则，返回默认栅栏
            return self.config.default_fence.as_ref().map(|fence_id| MatchResult {
                rule_id: "default".to_string(),
                target_fence: fence_id.clone(),
                rule_name: "默认栅栏".to_string(),
                priority: 0,
            });
        }

        // 按优先级排序
        // 
        // **验证: 需求 14.5, 14.6**
        // 1. 先按优先级降序（高优先级优先）
        // 2. 相同优先级时按创建时间升序（先创建的优先）
        matching_rules.sort_by(|a, b| {
            // 先按优先级降序
            b.priority
                .cmp(&a.priority)
                // 优先级相同时按创建时间升序（先创建的优先）
                .then_with(|| a.created_at.cmp(&b.created_at))
        });

        // 返回最高优先级的规则
        matching_rules.first().map(|rule| MatchResult {
            rule_id: rule.id.clone(),
            target_fence: rule.target_fence.clone(),
            rule_name: rule.name.clone(),
            priority: rule.priority,
        })
    }

    /// 批量分类文件
    pub async fn classify_files(&self, files: &[(String, FileInfoForMatch)]) -> HashMap<String, Option<MatchResult>> {
        let mut results = HashMap::new();
        
        for (file_path, file_info) in files {
            let result = self.classify_file(file_path, file_info).await;
            results.insert(file_path.clone(), result);
        }
        
        results
    }

    /// 清空缓存
    pub async fn clear_cache(&self) {
        if self.config.enable_cache {
            self.cache.write().await.clear();
        }
    }

    /// 获取缓存统计信息
    pub async fn cache_stats(&self) -> (usize, usize) {
        if self.config.enable_cache {
            let cache = self.cache.read().await;
            (cache.len(), self.config.cache_max_entries)
        } else {
            (0, 0)
        }
    }

    /// 验证规则优先级范围
    /// 
    /// **验证: 需求 14.8**
    pub fn validate_priority(priority: u8) -> bool {
        // 优先级范围 1-100
        priority >= 1 && priority <= 100
    }

    /// 规范化优先级值
    /// 
    /// 将超出范围的优先级值限制在有效范围内
    pub fn normalize_priority(priority: u8) -> u8 {
        priority.clamp(1, 100)
    }

    /// 检测规则冲突
    /// 
    /// 返回可能产生冲突的规则列表
    /// 
    /// 冲突定义：两个规则匹配相同文件但目标栅栏不同
    /// 
    /// **验证: 需求 14.5-14.7**
    pub async fn detect_conflicts(&self) -> Vec<RuleConflict> {
        let rules = self.rules.read().await;
        let mut conflicts = Vec::new();
        
        // 收集所有启用的规则
        let enabled_rules: Vec<&ClassificationRule> = rules
            .values()
            .filter(|r| r.enabled)
            .collect();
        
        // 检测每对规则之间的冲突
        for i in 0..enabled_rules.len() {
            for j in (i + 1)..enabled_rules.len() {
                let rule_a = enabled_rules[i];
                let rule_b = enabled_rules[j];
                
                // 检查条件是否可能重叠
                if self.conditions_overlap(&rule_a.condition, &rule_b.condition) {
                    // 检查目标栅栏是否不同
                    if rule_a.target_fence != rule_b.target_fence {
                        // 检查优先级是否相同（相同优先级时更可能产生冲突）
                        let conflict_type = if rule_a.priority == rule_b.priority {
                            ConflictType::SamePriority
                        } else {
                            ConflictType::ConditionOverlap
                        };
                        
                        conflicts.push(RuleConflict {
                            rule_id_a: rule_a.id.clone(),
                            rule_id_b: rule_b.id.clone(),
                            rule_name_a: rule_a.name.clone(),
                            rule_name_b: rule_b.name.clone(),
                            priority_a: rule_a.priority,
                            priority_b: rule_b.priority,
                            target_fence_a: rule_a.target_fence.clone(),
                            target_fence_b: rule_b.target_fence.clone(),
                            conflict_type,
                            suggestion: self.generate_conflict_suggestion(rule_a, rule_b),
                        });
                    }
                }
            }
        }
        
        conflicts
    }

    /// 检查两个条件是否可能重叠
    /// 
    /// 注意：这是一个同步方法，使用 try_read 避免死锁
    fn conditions_overlap(&self, cond_a: &MatchCondition, cond_b: &MatchCondition) -> bool {
        match (cond_a, cond_b) {
            // 两个扩展名条件：检查是否有交集
            (MatchCondition::Extension(exts_a), MatchCondition::Extension(exts_b)) => {
                exts_a.iter().any(|e| exts_b.iter().any(|eb| e.eq_ignore_ascii_case(eb)))
            }
            
            // 扩展名和文件类型：检查扩展名是否属于该文件类型
            (MatchCondition::Extension(exts), MatchCondition::FileType(ft))
            | (MatchCondition::FileType(ft), MatchCondition::Extension(exts)) => {
                // 尝试获取文件类型注册表，如果失败则保守估计可能重叠
                if let Ok(matcher) = self.matcher.try_read() {
                    exts.iter().any(|ext| matcher.get_file_type_registry().get_file_type(ext) == *ft)
                } else {
                    // 无法获取锁时，保守估计可能重叠
                    true
                }
            }
            
            // 两个文件类型条件：检查是否相同
            (MatchCondition::FileType(ft_a), MatchCondition::FileType(ft_b)) => {
                ft_a == ft_b
            }
            
            // 通配符条件与其他条件：保守估计，认为可能重叠
            (MatchCondition::Wildcard(_), _) | (_, MatchCondition::Wildcard(_)) => {
                // 简化处理：认为通配符可能与其他任何条件重叠
                true
            }
            
            // 组合条件：递归检查
            (MatchCondition::And { left, right }, other)
            | (other, MatchCondition::And { left, right }) => {
                self.conditions_overlap(left, other) || self.conditions_overlap(right, other)
            }
            
            (MatchCondition::Or { left, right }, other)
            | (other, MatchCondition::Or { left, right }) => {
                self.conditions_overlap(left, other) || self.conditions_overlap(right, other)
            }
        }
    }

    /// 生成冲突解决建议
    fn generate_conflict_suggestion(&self, rule_a: &ClassificationRule, rule_b: &ClassificationRule) -> String {
        if rule_a.priority == rule_b.priority {
            format!(
                "规则 '{}' 和 '{}' 优先级相同（{}），建议调整优先级以避免歧义。\
                 当前 '{}' 会优先匹配（创建时间更早）。",
                rule_a.name, rule_b.name, rule_a.priority,
                if rule_a.created_at < rule_b.created_at { rule_a.name.as_str() } else { rule_b.name.as_str() }
            )
        } else {
            let (higher, _lower) = if rule_a.priority > rule_b.priority {
                (&rule_a.name, &rule_b.name)
            } else {
                (&rule_b.name, &rule_a.name)
            };
            format!(
                "规则 '{}' 和 '{}' 条件可能重叠。\
                 当前 '{}' 优先级更高，会优先匹配。",
                rule_a.name, rule_b.name, higher
            )
        }
    }

    /// 更新规则启用状态
    /// 
    /// **验证: 需求 14.7**
    pub async fn set_rule_enabled(&self, rule_id: &RuleId, enabled: bool) -> Result<()> {
        let mut rules = self.rules.write().await;
        
        if let Some(rule) = rules.get_mut(rule_id) {
            rule.enabled = enabled;
            
            // 清空缓存
            if self.config.enable_cache {
                self.cache.write().await.clear();
            }
            
            Ok(())
        } else {
            Err(AppError::NotFound(format!("规则不存在: {}", rule_id)))
        }
    }

    /// 更新规则优先级
    /// 
    /// **验证: 需求 14.5, 14.8**
    pub async fn set_rule_priority(&self, rule_id: &RuleId, priority: u8) -> Result<()> {
        let mut rules = self.rules.write().await;
        
        if let Some(rule) = rules.get_mut(rule_id) {
            rule.priority = Self::normalize_priority(priority);
            
            // 清空缓存
            if self.config.enable_cache {
                self.cache.write().await.clear();
            }
            
            Ok(())
        } else {
            Err(AppError::NotFound(format!("规则不存在: {}", rule_id)))
        }
    }

    /// 批量更新规则启用状态
    /// 
    /// **验证: 需求 14.7**
    pub async fn set_rules_enabled(&self, rule_ids: &[RuleId], enabled: bool) -> Result<usize> {
        let mut rules = self.rules.write().await;
        let mut count = 0;
        
        for rule_id in rule_ids {
            if let Some(rule) = rules.get_mut(rule_id) {
                rule.enabled = enabled;
                count += 1;
            }
        }
        
        if count > 0 && self.config.enable_cache {
            self.cache.write().await.clear();
        }
        
        Ok(count)
    }

    /// 获取规则优先级排序后的列表
    /// 
    /// **验证: 需求 14.5, 14.6**
    pub async fn get_sorted_rules(&self) -> Vec<ClassificationRule> {
        let rules = self.rules.read().await;
        let mut sorted: Vec<ClassificationRule> = rules.values().cloned().collect();
        
        // 按优先级降序，创建时间升序排序
        sorted.sort_by(|a, b| {
            b.priority
                .cmp(&a.priority)
                .then_with(|| a.created_at.cmp(&b.created_at))
        });
        
        sorted
    }
}

/// 规则冲突信息
/// 
/// **验证: 需求 14.5-14.7**
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleConflict {
    /// 规则 A ID
    pub rule_id_a: RuleId,
    /// 规则 B ID
    pub rule_id_b: RuleId,
    /// 规则 A 名称
    pub rule_name_a: String,
    /// 规则 B 名称
    pub rule_name_b: String,
    /// 规则 A 优先级
    pub priority_a: u8,
    /// 规则 B 优先级
    pub priority_b: u8,
    /// 规则 A 目标栅栏
    pub target_fence_a: FenceId,
    /// 规则 B 目标栅栏
    pub target_fence_b: FenceId,
    /// 冲突类型
    pub conflict_type: ConflictType,
    /// 解决建议
    pub suggestion: String,
}

/// 冲突类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictType {
    /// 相同优先级（可能产生歧义）
    SamePriority,
    /// 条件重叠
    ConditionOverlap,
}

/// 规则构建器
/// 
/// 便捷地创建归类规则
pub struct RuleBuilder {
    name: String,
    condition: Option<MatchCondition>,
    target_fence: Option<FenceId>,
    priority: u8,
    enabled: bool,
}

impl RuleBuilder {
    /// 创建新的规则构建器
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            condition: None,
            target_fence: None,
            priority: 50,
            enabled: true,
        }
    }

    /// 设置扩展名匹配条件
    pub fn with_extensions(mut self, extensions: Vec<&str>) -> Self {
        self.condition = Some(MatchCondition::Extension(
            extensions.iter().map(|s| s.to_string()).collect()
        ));
        self
    }

    /// 设置通配符匹配条件
    pub fn with_wildcard(mut self, pattern: impl Into<String>) -> Self {
        self.condition = Some(MatchCondition::Wildcard(pattern.into()));
        self
    }

    /// 设置文件类型匹配条件
    pub fn with_file_type(mut self, file_type: FileType) -> Self {
        self.condition = Some(MatchCondition::FileType(file_type));
        self
    }

    /// 设置自定义匹配条件
    pub fn with_condition(mut self, condition: MatchCondition) -> Self {
        self.condition = Some(condition);
        self
    }

    /// 设置目标栅栏
    pub fn target_fence(mut self, fence_id: impl Into<String>) -> Self {
        self.target_fence = Some(fence_id.into());
        self
    }

    /// 设置优先级
    pub fn priority(mut self, priority: u8) -> Self {
        self.priority = RuleEngine::normalize_priority(priority);
        self
    }

    /// 设置启用状态
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// 构建规则
    pub fn build(self) -> Option<ClassificationRule> {
        let condition = self.condition?;
        let target_fence = self.target_fence?;

        Some(ClassificationRule {
            id: crate::models::generate_id(),
            name: self.name,
            condition,
            target_fence,
            priority: self.priority,
            enabled: self.enabled,
            created_at: Utc::now(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_rule_engine_basic() {
        let engine = RuleEngine::new();
        
        // 添加规则
        let rule = ClassificationRule::for_extensions(
            "文档规则".to_string(),
            vec!["pdf".to_string(), "doc".to_string()],
            "fence-docs".to_string(),
        ).with_priority(50);
        
        engine.add_rule(rule).await;
        
        // 分类文件
        let file = FileInfoForMatch::from_filename("document.pdf", false);
        let result = engine.classify_file("/path/to/document.pdf", &file).await;
        
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.target_fence, "fence-docs");
        assert_eq!(result.priority, 50);
    }

    #[tokio::test]
    async fn test_rule_priority() {
        let engine = RuleEngine::new();
        
        // 添加两个规则，优先级不同
        let rule1 = ClassificationRule::for_extensions(
            "低优先级".to_string(),
            vec!["pdf".to_string()],
            "fence-low".to_string(),
        ).with_priority(30);
        
        let rule2 = ClassificationRule::for_extensions(
            "高优先级".to_string(),
            vec!["pdf".to_string()],
            "fence-high".to_string(),
        ).with_priority(80);
        
        engine.add_rule(rule1).await;
        engine.add_rule(rule2).await;
        
        // 分类文件
        let file = FileInfoForMatch::from_filename("document.pdf", false);
        let result = engine.classify_file("/path/to/document.pdf", &file).await.unwrap();
        
        // 应该匹配高优先级规则
        assert_eq!(result.target_fence, "fence-high");
        assert_eq!(result.priority, 80);
    }

    #[tokio::test]
    async fn test_default_fence() {
        let mut engine = RuleEngine::new();
        engine.set_default_fence(Some("default-fence".to_string()));
        
        // 没有匹配规则时使用默认栅栏
        let file = FileInfoForMatch::from_filename("unknown.xyz", false);
        let result = engine.classify_file("/path/to/unknown.xyz", &file).await.unwrap();
        
        assert_eq!(result.target_fence, "default-fence");
        assert_eq!(result.rule_name, "默认栅栏");
    }

    #[tokio::test]
    async fn test_wildcard_rule() {
        let engine = RuleEngine::new();
        
        let rule = ClassificationRule::for_wildcard(
            "文本文件".to_string(),
            "*.txt".to_string(),
            "fence-text".to_string(),
        );
        
        engine.add_rule(rule).await;
        
        // 匹配
        let file = FileInfoForMatch::from_filename("notes.txt", false);
        let result = engine.classify_file("/path/to/notes.txt", &file).await;
        assert!(result.is_some());
        
        // 不匹配
        let file = FileInfoForMatch::from_filename("document.pdf", false);
        let result = engine.classify_file("/path/to/document.pdf", &file).await;
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_file_type_rule() {
        let engine = RuleEngine::new();
        
        let rule = ClassificationRule::for_file_type(
            "图片文件".to_string(),
            FileType::Image,
            "fence-images".to_string(),
        );
        
        engine.add_rule(rule).await;
        
        // 匹配图片
        let file = FileInfoForMatch::from_filename("photo.jpg", false);
        let result = engine.classify_file("/path/to/photo.jpg", &file).await.unwrap();
        assert_eq!(result.target_fence, "fence-images");
        
        let file = FileInfoForMatch::from_filename("screenshot.png", false);
        let result = engine.classify_file("/path/to/screenshot.png", &file).await.unwrap();
        assert_eq!(result.target_fence, "fence-images");
    }

    #[tokio::test]
    async fn test_combined_rule() {
        let engine = RuleEngine::new();
        
        // AND 规则：文件名以 "report" 开头 AND 是 PDF 文件
        let condition = MatchCondition::and(
            MatchCondition::wildcard("report*"),
            MatchCondition::extension(vec!["pdf"]),
        );
        
        let rule = ClassificationRule::new(
            "报表文档".to_string(),
            condition,
            "fence-reports".to_string(),
        );
        
        engine.add_rule(rule).await;
        
        // 匹配
        let file = FileInfoForMatch::from_filename("report_2024.pdf", false);
        let result = engine.classify_file("/path/to/report_2024.pdf", &file).await;
        assert!(result.is_some());
        
        // 只匹配文件名
        let file = FileInfoForMatch::from_filename("report_draft.doc", false);
        let result = engine.classify_file("/path/to/report_draft.doc", &file).await;
        assert!(result.is_none());
        
        // 只匹配扩展名
        let file = FileInfoForMatch::from_filename("document.pdf", false);
        let result = engine.classify_file("/path/to/document.pdf", &file).await;
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_cache() {
        let config = RuleEngineConfig {
            enable_cache: true,
            cache_max_entries: 100,
            cache_ttl_seconds: 300,
            default_fence: None,
        };
        let engine = RuleEngine::with_config(config);
        
        let rule = ClassificationRule::for_extensions(
            "测试".to_string(),
            vec!["txt".to_string()],
            "fence-test".to_string(),
        );
        engine.add_rule(rule).await;
        
        let file = FileInfoForMatch::from_filename("test.txt", false);
        
        // 第一次分类
        let result1 = engine.classify_file("/path/to/test.txt", &file).await;
        
        // 检查缓存
        let (cache_size, _) = engine.cache_stats().await;
        assert_eq!(cache_size, 1);
        
        // 第二次分类（应该从缓存读取）
        let result2 = engine.classify_file("/path/to/test.txt", &file).await;
        assert_eq!(result1, result2);
    }

    #[tokio::test]
    async fn test_rule_builder() {
        let rule = RuleBuilder::new("文档规则")
            .with_extensions(vec!["pdf", "doc", "docx"])
            .target_fence("fence-docs")
            .priority(70)
            .enabled(true)
            .build();
        
        assert!(rule.is_some());
        let rule = rule.unwrap();
        assert_eq!(rule.name, "文档规则");
        assert_eq!(rule.target_fence, "fence-docs");
        assert_eq!(rule.priority, 70);
        assert!(rule.enabled);
    }

    #[test]
    fn test_validate_priority() {
        assert!(RuleEngine::validate_priority(1));
        assert!(RuleEngine::validate_priority(50));
        assert!(RuleEngine::validate_priority(100));
        assert!(!RuleEngine::validate_priority(0));
    }

    #[test]
    fn test_normalize_priority() {
        assert_eq!(RuleEngine::normalize_priority(0), 1);
        assert_eq!(RuleEngine::normalize_priority(50), 50);
        assert_eq!(RuleEngine::normalize_priority(150), 100);
    }

    #[tokio::test]
    async fn test_batch_classify() {
        let engine = RuleEngine::new();
        
        // 添加多个规则
        engine.add_rule(ClassificationRule::for_extensions(
            "文档".to_string(),
            vec!["pdf".to_string()],
            "fence-docs".to_string(),
        )).await;
        
        engine.add_rule(ClassificationRule::for_extensions(
            "图片".to_string(),
            vec!["jpg".to_string(), "png".to_string()],
            "fence-images".to_string(),
        )).await;
        
        // 批量分类
        let files = vec![
            ("/path/to/doc.pdf".to_string(), FileInfoForMatch::from_filename("doc.pdf", false)),
            ("/path/to/photo.jpg".to_string(), FileInfoForMatch::from_filename("photo.jpg", false)),
            ("/path/to/unknown.xyz".to_string(), FileInfoForMatch::from_filename("unknown.xyz", false)),
        ];
        
        let results = engine.classify_files(&files).await;
        
        assert_eq!(results.len(), 3);
        assert!(results["/path/to/doc.pdf"].is_some());
        assert!(results["/path/to/photo.jpg"].is_some());
        assert!(results["/path/to/unknown.xyz"].is_none());
    }

    /// 测试相同优先级规则按创建时间排序
    /// 
    /// **验证: 需求 14.6**
    #[tokio::test]
    async fn test_same_priority_creation_time_ordering() {
        let engine = RuleEngine::new();
        
        // 创建两个相同优先级但不同创建时间的规则
        let earlier_time = Utc::now() - chrono::Duration::seconds(10);
        let later_time = Utc::now();
        
        let rule1 = ClassificationRule::for_extensions(
            "先创建的规则".to_string(),
            vec!["pdf".to_string()],
            "fence-first".to_string(),
        )
        .with_priority(50)
        .with_created_at(earlier_time);
        
        let rule2 = ClassificationRule::for_extensions(
            "后创建的规则".to_string(),
            vec!["pdf".to_string()],
            "fence-second".to_string(),
        )
        .with_priority(50)
        .with_created_at(later_time);
        
        engine.add_rule(rule1).await;
        engine.add_rule(rule2).await;
        
        // 分类文件
        let file = FileInfoForMatch::from_filename("document.pdf", false);
        let result = engine.classify_file("/path/to/document.pdf", &file).await.unwrap();
        
        // 应该匹配先创建的规则（创建时间早的优先）
        assert_eq!(result.target_fence, "fence-first");
        assert_eq!(result.rule_name, "先创建的规则");
    }

    /// 测试规则启用/禁用功能
    /// 
    /// **验证: 需求 14.7**
    #[tokio::test]
    async fn test_rule_enable_disable() {
        let engine = RuleEngine::new();
        
        let rule = ClassificationRule::for_extensions(
            "文档规则".to_string(),
            vec!["pdf".to_string()],
            "fence-docs".to_string(),
        ).with_priority(50);
        
        engine.add_rule(rule.clone()).await;
        
        // 验证规则启用
        let file = FileInfoForMatch::from_filename("document.pdf", false);
        let result = engine.classify_file("/path/to/document.pdf", &file).await;
        assert!(result.is_some());
        
        // 禁用规则
        engine.set_rule_enabled(&rule.id, false).await.unwrap();
        
        // 验证规则不再匹配
        let result = engine.classify_file("/path/to/document.pdf", &file).await;
        assert!(result.is_none());
        
        // 重新启用规则
        engine.set_rule_enabled(&rule.id, true).await.unwrap();
        
        // 验证规则再次匹配
        let result = engine.classify_file("/path/to/document.pdf", &file).await;
        assert!(result.is_some());
    }

    /// 测试规则冲突检测
    /// 
    /// **验证: 需求 14.5-14.7**
    #[tokio::test]
    async fn test_conflict_detection() {
        let engine = RuleEngine::new();
        
        // 添加两个相同条件但目标栅栏不同的规则
        let rule1 = ClassificationRule::for_extensions(
            "文档归档A".to_string(),
            vec!["pdf".to_string()],
            "fence-a".to_string(),
        ).with_priority(50);
        
        let rule2 = ClassificationRule::for_extensions(
            "文档归档B".to_string(),
            vec!["pdf".to_string()],
            "fence-b".to_string(),
        ).with_priority(50);
        
        engine.add_rule(rule1).await;
        engine.add_rule(rule2).await;
        
        // 检测冲突
        let conflicts = engine.detect_conflicts().await;
        
        // 应该检测到冲突
        assert!(!conflicts.is_empty());
        
        // 验证冲突信息
        let conflict = &conflicts[0];
        assert_eq!(conflict.conflict_type, ConflictType::SamePriority);
        assert!(conflict.suggestion.contains("优先级相同"));
    }

    /// 测试批量更新规则启用状态
    /// 
    /// **验证: 需求 14.7**
    #[tokio::test]
    async fn test_batch_enable_disable() {
        let engine = RuleEngine::new();
        
        let rule1 = ClassificationRule::for_extensions(
            "规则1".to_string(),
            vec!["pdf".to_string()],
            "fence-a".to_string(),
        );
        let rule2 = ClassificationRule::for_extensions(
            "规则2".to_string(),
            vec!["jpg".to_string()],
            "fence-b".to_string(),
        );
        let rule3 = ClassificationRule::for_extensions(
            "规则3".to_string(),
            vec!["txt".to_string()],
            "fence-c".to_string(),
        );
        
        let rule1_id = rule1.id.clone();
        let rule2_id = rule2.id.clone();
        let rule3_id = rule3.id.clone();
        
        engine.add_rule(rule1).await;
        engine.add_rule(rule2).await;
        engine.add_rule(rule3).await;
        
        // 批量禁用两个规则
        let count = engine.set_rules_enabled(&[rule1_id.clone(), rule2_id.clone()], false).await.unwrap();
        assert_eq!(count, 2);
        
        // 验证规则状态
        let rules = engine.get_rules().await;
        let rule1_state = rules.iter().find(|r| r.id == rule1_id).unwrap();
        let rule2_state = rules.iter().find(|r| r.id == rule2_id).unwrap();
        let rule3_state = rules.iter().find(|r| r.id == rule3_id).unwrap();
        
        assert!(!rule1_state.enabled);
        assert!(!rule2_state.enabled);
        assert!(rule3_state.enabled);
    }

    /// 测试规则优先级更新
    /// 
    /// **验证: 需求 14.5, 14.8**
    #[tokio::test]
    async fn test_update_rule_priority() {
        let engine = RuleEngine::new();
        
        let rule = ClassificationRule::for_extensions(
            "文档规则".to_string(),
            vec!["pdf".to_string()],
            "fence-docs".to_string(),
        ).with_priority(50);
        
        let rule_id = rule.id.clone();
        engine.add_rule(rule).await;
        
        // 更新优先级
        engine.set_rule_priority(&rule_id, 80).await.unwrap();
        
        // 验证优先级已更新
        let rules = engine.get_rules().await;
        let updated_rule = rules.iter().find(|r| r.id == rule_id).unwrap();
        assert_eq!(updated_rule.priority, 80);
    }

    /// 测试获取排序后的规则列表
    /// 
    /// **验证: 需求 14.5, 14.6**
    #[tokio::test]
    async fn test_get_sorted_rules() {
        let engine = RuleEngine::new();
        
        let earlier_time = Utc::now() - chrono::Duration::seconds(10);
        let later_time = Utc::now();
        
        // 添加不同优先级和创建时间的规则
        engine.add_rule(
            ClassificationRule::for_extensions("低优先级".to_string(), vec!["a".to_string()], "fence-a".to_string())
                .with_priority(30)
                .with_created_at(earlier_time)
        ).await;
        
        engine.add_rule(
            ClassificationRule::for_extensions("高优先级后创建".to_string(), vec!["b".to_string()], "fence-b".to_string())
                .with_priority(80)
                .with_created_at(later_time)
        ).await;
        
        engine.add_rule(
            ClassificationRule::for_extensions("高优先级先创建".to_string(), vec!["c".to_string()], "fence-c".to_string())
                .with_priority(80)
                .with_created_at(earlier_time)
        ).await;
        
        let sorted = engine.get_sorted_rules().await;
        
        // 验证排序顺序
        assert_eq!(sorted[0].name, "高优先级先创建"); // 高优先级 + 先创建
        assert_eq!(sorted[1].name, "高优先级后创建"); // 高优先级 + 后创建
        assert_eq!(sorted[2].name, "低优先级");       // 低优先级
    }

    /// 测试优先级范围限制
    /// 
    /// **验证: 需求 14.8**
    #[test]
    fn test_priority_range_validation() {
        // 测试有效优先级
        assert!(RuleEngine::validate_priority(1));
        assert!(RuleEngine::validate_priority(100));
        assert!(RuleEngine::validate_priority(50));
        
        // 测试无效优先级
        assert!(!RuleEngine::validate_priority(0));
        assert!(!RuleEngine::validate_priority(101)); // 超过 100 应该无效
    }
}
