//! 规则匹配属性测试
//!
//! 使用 proptest 验证规则匹配的正确性属性
//!
//! **Feature: desktop-fences-manager**
//! **Property 17-19, 21-23: 规则匹配和优先级属性**
//!
//! **验证: 需求 14.1-14.8**

use proptest::prelude::*;

use crate::models::{FileType, FileTypeRegistry};
use crate::models::common::FileTypeMapping;
use crate::rule_engine::matcher::{FileInfoForMatch, RuleMatcher, is_valid_wildcard_pattern};
use crate::rule_engine::engine::{RuleEngine, RuleEngineConfig, RuleBuilder};
use crate::models::{ClassificationRule, MatchCondition};

// ============================================================================
// 测试策略生成器
// ============================================================================

/// 生成有效的文件扩展名（只包含字母数字）
fn valid_extension_strategy() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9]{1,10}"
}

/// 生成有效的文件名（只包含字母数字、下划线、连字符、点号）
fn valid_filename_strategy() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9_.-]{1,50}"
}

/// 生成文件名和扩展名组合
fn file_with_extension_strategy() -> impl Strategy<Value = (String, Option<String>)> {
    // 生成文件名，可能包含扩展名
    (valid_filename_strategy(), prop::option::of(valid_extension_strategy()))
        .prop_map(|(name, ext)| {
            let full_name = match &ext {
                Some(e) => format!("{}.{}", name, e),
                None => name,
            };
            (full_name, ext)
        })
}

/// 生成 FileType 枚举值
fn file_type_strategy() -> impl Strategy<Value = FileType> {
    prop_oneof![
        Just(FileType::Document),
        Just(FileType::Image),
        Just(FileType::Video),
        Just(FileType::Audio),
        Just(FileType::Archive),
        Just(FileType::Code),
        Just(FileType::Executable),
        Just(FileType::Other),
    ]
}

/// 生成有效的通配符模式
fn wildcard_pattern_strategy() -> impl Strategy<Value = String> {
    // 生成简单的通配符模式：前缀*后缀 或 * 或 *.ext 等
    prop_oneof![
        // 匹配所有
        Just("*".to_string()),
        // 后缀匹配 *.ext
        valid_extension_strategy().prop_map(|ext| format!("*.{}", ext)),
        // 前缀匹配 prefix*
        "[a-zA-Z]{1,10}".prop_map(|prefix| format!("{}*", prefix)),
        // 前后缀匹配 prefix*suffix
        ("[a-zA-Z]{1,5}", "[a-zA-Z]{1,5}").prop_map(|(pre, suf)| format!("{}*{}", pre, suf)),
        // 包含 ? 的模式
        ("[a-zA-Z]{1,3}", "[a-zA-Z]{1,3}").prop_map(|(pre, suf)| format!("{}?{}", pre, suf)),
    ]
}

/// 生成优先级值 (1-100)
fn priority_strategy() -> impl Strategy<Value = u8> {
    1u8..=100u8
}

/// 生成超出范围的优先级值
fn out_of_range_priority_strategy() -> impl Strategy<Value = u8> {
    prop_oneof![
        Just(0u8),           // 低于最小值
        101u8..=200u8, // 高于最大值
    ]
}

// ============================================================================
// 属性 18: 扩展名规则匹配
// ============================================================================

proptest! {
    /// **Property 18: 扩展名规则匹配**
    ///
    /// 对于任意文件扩展名和扩展名匹配规则，正确判断文件是否匹配该规则。
    /// 验证大小写不敏感性。
    ///
    /// **验证: 需求 14.2**
    #[test]
    fn prop_extension_match_case_insensitive(
        ext in valid_extension_strategy(),
        other_ext in valid_extension_strategy()
    ) {
        let mut matcher = RuleMatcher::new();
        
        // 创建扩展名条件（使用小写）
        let condition = MatchCondition::Extension(vec![ext.to_lowercase()]);
        
        // 测试相同扩展名（不同大小写）
        let file_lower = FileInfoForMatch::from_filename(
            &format!("test.{}", ext.to_lowercase()),
            false
        );
        let file_upper = FileInfoForMatch::from_filename(
            &format!("test.{}", ext.to_uppercase()),
            false
        );
        let file_mixed = FileInfoForMatch::from_filename(
            &format!("test.{}", ext.to_string().chars().enumerate()
                .map(|(i, c)| if i % 2 == 0 { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() })
                .collect::<String>()),
            false
        );
        
        // 都应该匹配
        prop_assert!(matcher.matches(&condition, &file_lower),
            "小写扩展名应该匹配: ext={}", ext);
        prop_assert!(matcher.matches(&condition, &file_upper),
            "大写扩展名应该匹配: ext={}", ext);
        prop_assert!(matcher.matches(&condition, &file_mixed),
            "混合大小写扩展名应该匹配: ext={}", ext);
        
        // 测试不同扩展名（确保 ext != other_ext）
        if ext.to_lowercase() != other_ext.to_lowercase() {
            let file_other = FileInfoForMatch::from_filename(
                &format!("test.{}", other_ext),
                false
            );
            prop_assert!(!matcher.matches(&condition, &file_other),
                "不同扩展名不应该匹配: ext={}, other_ext={}", ext, other_ext);
        }
    }
}

proptest! {
    /// **Property 18.1: 多扩展名匹配**
    ///
    /// 对于包含多个扩展名的规则，只要文件扩展名是其中之一就应该匹配。
    ///
    /// **验证: 需求 14.2**
    #[test]
    fn prop_multi_extension_match(
        exts in prop::collection::vec(valid_extension_strategy(), 2..5),
        test_ext in valid_extension_strategy()
    ) {
        let mut matcher = RuleMatcher::new();
        
        // 创建多扩展名条件
        let condition = MatchCondition::Extension(exts.clone());
        
        // 创建测试文件
        let file = FileInfoForMatch::from_filename(
            &format!("test.{}", test_ext),
            false
        );
        
        let should_match = exts.iter()
            .any(|e| e.eq_ignore_ascii_case(&test_ext));
        
        prop_assert_eq!(
            matcher.matches(&condition, &file),
            should_match,
            "多扩展名匹配结果不符合预期: exts={:?}, test_ext={}",
            exts, test_ext
        );
    }
}

// ============================================================================
// 属性 19: 通配符匹配
// ============================================================================

proptest! {
    /// **Property 19: 通配符匹配 - 星号匹配任意字符序列**
    ///
    /// * 通配符应该匹配零个或多个任意字符。
    ///
    /// **验证: 需求 14.3**
    #[test]
    fn prop_wildcard_star_matches_any(
        prefix in "[a-zA-Z]{1,5}",
        middle in "[a-zA-Z]{0,10}",
        suffix in "[a-zA-Z]{1,5}"
    ) {
        let mut matcher = RuleMatcher::new();
        
        // 模式：prefix*suffix
        let pattern = format!("{}*{}", prefix, suffix);
        let condition = MatchCondition::Wildcard(pattern.clone());
        
        // 测试匹配的文件名
        let matching_file = FileInfoForMatch::from_filename(
            &format!("{}{}{}", prefix, middle, suffix),
            false
        );
        prop_assert!(matcher.matches(&condition, &matching_file),
            "prefix+middle+suffix 应该匹配 prefix*suffix: pattern={}, filename={}",
            pattern, matching_file.name);
        
        // 测试无中间部分（* 匹配空）
        let matching_empty = FileInfoForMatch::from_filename(
            &format!("{}{}", prefix, suffix),
            false
        );
        prop_assert!(matcher.matches(&condition, &matching_empty),
            "prefix+suffix 应该匹配 prefix*suffix（*匹配空）: pattern={}, filename={}",
            pattern, matching_empty.name);
    }
}

proptest! {
    /// **Property 19.1: 通配符匹配 - 问号匹配单个字符**
    ///
    /// ? 通配符应该精确匹配一个任意字符。
    ///
    /// **验证: 需求 14.3**
    #[test]
    fn prop_wildcard_question_matches_single(
        prefix in "[a-zA-Z]{1,3}",
        char in "[a-zA-Z]",
        suffix in "[a-zA-Z]{1,3}"
    ) {
        let mut matcher = RuleMatcher::new();
        
        // 模式：prefix?suffix
        let pattern = format!("{}?{}", prefix, suffix);
        let condition = MatchCondition::Wildcard(pattern.clone());
        
        // 测试匹配的文件名（恰好一个字符）
        let matching_file = FileInfoForMatch::from_filename(
            &format!("{}{}{}", prefix, char, suffix),
            false
        );
        prop_assert!(matcher.matches(&condition, &matching_file),
            "prefix+char+suffix 应该匹配 prefix?suffix: pattern={}, filename={}",
            pattern, matching_file.name);
        
        // 测试不匹配的文件名（无中间字符）
        let no_middle = FileInfoForMatch::from_filename(
            &format!("{}{}", prefix, suffix),
            false
        );
        prop_assert!(!matcher.matches(&condition, &no_middle),
            "无中间字符不应该匹配 prefix?suffix: pattern={}, filename={}",
            pattern, no_middle.name);
    }
}

proptest! {
    /// **Property 19.2: 通配符匹配 - * 匹配所有**
    ///
    /// 单独的 * 模式应该匹配任何文件名（包括空字符串）。
    ///
    /// **验证: 需求 14.3**
    #[test]
    fn prop_wildcard_star_matches_all(filename in "[a-zA-Z0-9_.-]{0,50}") {
        let mut matcher = RuleMatcher::new();
        
        let condition = MatchCondition::Wildcard("*".to_string());
        let file = FileInfoForMatch::from_filename(&filename, false);
        
        prop_assert!(matcher.matches(&condition, &file),
            "* 应该匹配任何文件名: filename={}", filename);
    }
}

proptest! {
    /// **Property 19.3: 通配符匹配 - 后缀匹配**
    ///
    /// *.ext 模式应该匹配所有以 .ext 结尾的文件。
    ///
    /// **验证: 需求 14.3**
    #[test]
    fn prop_wildcard_suffix_match(
        name in "[a-zA-Z0-9_]{1,20}",
        ext in valid_extension_strategy()
    ) {
        let mut matcher = RuleMatcher::new();
        
        let pattern = format!("*.{}", ext);
        let condition = MatchCondition::Wildcard(pattern.clone());
        
        // 匹配的文件
        let matching_file = FileInfoForMatch::from_filename(
            &format!("{}.{}", name, ext),
            false
        );
        prop_assert!(matcher.matches(&condition, &matching_file),
            "*.ext 应该匹配 name.ext: pattern={}, filename={}",
            pattern, matching_file.name);
    }
}

// ============================================================================
// 属性 17: 规则匹配正确性（组合条件）
// ============================================================================

proptest! {
    /// **Property 17: 规则匹配正确性 - AND 条件**
    ///
    /// 对于 AND 组合条件，只有当两个子条件都满足时才匹配。
    ///
    /// **验证: 需求 14.1, 14.4**
    #[test]
    fn prop_and_condition_semantics(
        ext1 in valid_extension_strategy(),
        ext2 in valid_extension_strategy()
    ) {
        let mut matcher = RuleMatcher::new();
        
        // AND 条件：扩展名必须是 ext1 且文件类型必须是 Document
        // 注意：这要求 ext1 必须是文档类型扩展名
        let left = MatchCondition::Extension(vec![ext1.clone()]);
        let right = MatchCondition::FileType(FileType::Document);
        let condition = MatchCondition::And {
            left: Box::new(left),
            right: Box::new(right),
        };
        
        // 创建文件
        let file = FileInfoForMatch::from_filename(
            &format!("test.{}", ext1),
            false
        );
        
        // 获取文件的实际类型
        let registry = FileTypeRegistry::new();
        let actual_type = registry.get_file_type(&ext1);
        
        // 只有当 ext1 是文档类型时才应该匹配
        let should_match = actual_type == FileType::Document;
        
        prop_assert_eq!(
            matcher.matches(&condition, &file),
            should_match,
            "AND 条件语义不正确: ext1={}, actual_type={:?}, should_match={}",
            ext1, actual_type, should_match
        );
    }
}

proptest! {
    /// **Property 17.1: 规则匹配正确性 - OR 条件**
    ///
    /// 对于 OR 组合条件，只要任一子条件满足就匹配。
    ///
    /// **验证: 需求 14.1, 14.4**
    #[test]
    fn prop_or_condition_semantics(ext in valid_extension_strategy()) {
        let mut matcher = RuleMatcher::new();
        
        // OR 条件：文件类型是 Image 或 Video
        let left = MatchCondition::FileType(FileType::Image);
        let right = MatchCondition::FileType(FileType::Video);
        let condition = MatchCondition::Or {
            left: Box::new(left),
            right: Box::new(right),
        };
        
        // 创建文件
        let file = FileInfoForMatch::from_filename(
            &format!("test.{}", ext),
            false
        );
        
        // 获取文件的实际类型
        let registry = FileTypeRegistry::new();
        let actual_type = registry.get_file_type(&ext);
        
        // 如果是图片或视频类型，应该匹配
        let should_match = actual_type == FileType::Image || actual_type == FileType::Video;
        
        prop_assert_eq!(
            matcher.matches(&condition, &file),
            should_match,
            "OR 条件语义不正确: ext={}, actual_type={:?}, should_match={}",
            ext, actual_type, should_match
        );
    }
}

proptest! {
    /// **Property 17.2: 规则匹配正确性 - 嵌套组合条件**
    ///
    /// 验证嵌套的 AND/OR 组合条件的语义正确性。
    ///
    /// **验证: 需求 14.1**
    #[test]
    fn prop_nested_condition_semantics(ext in valid_extension_strategy()) {
        let mut matcher = RuleMatcher::new();
        
        // 复杂条件：(Image OR Video) AND Extension(ext)
        // 这要求文件既是图片或视频，又必须是指定扩展名
        let inner_or = MatchCondition::Or {
            left: Box::new(MatchCondition::FileType(FileType::Image)),
            right: Box::new(MatchCondition::FileType(FileType::Video)),
        };
        let condition = MatchCondition::And {
            left: Box::new(inner_or),
            right: Box::new(MatchCondition::Extension(vec![ext.clone()])),
        };
        
        // 创建文件
        let file = FileInfoForMatch::from_filename(
            &format!("test.{}", ext),
            false
        );
        
        // 获取文件的实际类型
        let registry = FileTypeRegistry::new();
        let actual_type = registry.get_file_type(&ext);
        
        // 只有当文件是图片或视频类型时才应该匹配
        let should_match = actual_type == FileType::Image || actual_type == FileType::Video;
        
        prop_assert_eq!(
            matcher.matches(&condition, &file),
            should_match,
            "嵌套条件语义不正确: ext={}, actual_type={:?}, should_match={}",
            ext, actual_type, should_match
        );
    }
}

// ============================================================================
// 属性 21: 规则优先级选择
// ============================================================================

proptest! {
    /// **Property 21: 规则优先级选择**
    ///
    /// 对于任意匹配的归类规则集合，选择优先级数值最高的规则。
    ///
    /// **验证: 需求 14.5**
    #[test]
    fn prop_priority_selection(
        priority1 in priority_strategy(),
        priority2 in priority_strategy(),
        priority3 in priority_strategy()
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let result = rt.block_on(async {
            let engine = RuleEngine::new();
            
            // 创建三个规则，都匹配 .txt 文件
            let rule1 = ClassificationRule::for_extensions(
                "规则1".to_string(),
                vec!["txt".to_string()],
                "fence-1".to_string(),
            ).with_priority(priority1);
            
            let rule2 = ClassificationRule::for_extensions(
                "规则2".to_string(),
                vec!["txt".to_string()],
                "fence-2".to_string(),
            ).with_priority(priority2);
            
            let rule3 = ClassificationRule::for_extensions(
                "规则3".to_string(),
                vec!["txt".to_string()],
                "fence-3".to_string(),
            ).with_priority(priority3);
            
            engine.add_rules(vec![rule1, rule2, rule3]).await;
            
            // 分类文件
            let file = FileInfoForMatch::from_filename("test.txt", false);
            engine.classify_file("/test.txt", &file).await
        });
        
        prop_assert!(result.is_some(), "应该有匹配结果");
        
        let result = result.unwrap();
        let max_priority = priority1.max(priority2).max(priority3);
        
        prop_assert_eq!(
            result.priority, max_priority,
            "应该选择最高优先级的规则: priorities=({}, {}, {}), max={}, selected={}",
            priority1, priority2, priority3, max_priority, result.priority
        );
    }
}

// ============================================================================
// 属性 22: 相同优先级规则选择
// ============================================================================

proptest! {
    /// **Property 22: 相同优先级规则选择**
    ///
    /// 对于优先级相同的匹配规则集合，选择创建时间最早的规则。
    /// 注：当前实现中，相同优先级时返回第一个匹配的规则。
    ///
    /// **验证: 需求 14.6**
    #[test]
    fn prop_same_priority_selection(priority in priority_strategy()) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let result = rt.block_on(async {
            let engine = RuleEngine::new();
            
            // 创建两个相同优先级的规则
            let rule1 = ClassificationRule::for_extensions(
                "规则A".to_string(),
                vec!["txt".to_string()],
                "fence-a".to_string(),
            ).with_priority(priority);
            
            let rule2 = ClassificationRule::for_extensions(
                "规则B".to_string(),
                vec!["txt".to_string()],
                "fence-b".to_string(),
            ).with_priority(priority);
            
            // 先添加 rule1，它应该优先
            engine.add_rule(rule1).await;
            engine.add_rule(rule2).await;
            
            // 分类文件
            let file = FileInfoForMatch::from_filename("test.txt", false);
            engine.classify_file("/test.txt", &file).await
        });
        
        prop_assert!(result.is_some(), "应该有匹配结果");
        
        let result = result.unwrap();
        
        // 相同优先级时，先添加的规则应该被选中
        prop_assert_eq!(
            result.target_fence, "fence-a",
            "相同优先级应选择先添加的规则: priority={}", priority
        );
    }
}

// ============================================================================
// 属性 23: 优先级范围限制
// ============================================================================

proptest! {
    /// **Property 23: 优先级范围限制**
    ///
    /// 对于任意输入优先级值，限制在有效范围（1-100）内。
    ///
    /// **验证: 需求 14.8**
    #[test]
    fn prop_priority_clamp(input_priority in any::<u8>()) {
        let normalized = RuleEngine::normalize_priority(input_priority);
        
        prop_assert!(
            normalized >= 1 && normalized <= 100,
            "规范化后的优先级应该在 1-100 范围内: input={}, normalized={}",
            input_priority, normalized
        );
        
        // 验证 clamp 行为
        if input_priority < 1 {
            prop_assert_eq!(normalized, 1, "小于最小值应该被 clamp 到 1");
        } else if input_priority > 100 {
            prop_assert_eq!(normalized, 100, "大于最大值应该被 clamp 到 100");
        } else {
            prop_assert_eq!(normalized, input_priority, "有效范围内的值应保持不变");
        }
    }
}

proptest! {
    /// **Property 23.1: 优先级验证**
    ///
    /// 验证 RuleEngine::validate_priority 方法的正确性。
    ///
    /// **验证: 需求 14.8**
    #[test]
    fn prop_priority_validation(priority in any::<u8>()) {
        let is_valid = RuleEngine::validate_priority(priority);
        
        prop_assert_eq!(
            is_valid,
            priority >= 1 && priority <= 100,
            "优先级验证结果不正确: priority={}, expected={}",
            priority,
            priority >= 1 && priority <= 100
        );
    }
}

proptest! {
    /// **Property 23.2: 规则创建时优先级自动规范化**
    ///
    /// 创建规则时，超出范围的优先级应该自动被规范化。
    ///
    /// **验证: 需求 14.8**
    #[test]
    fn prop_rule_creation_priority_normalization(input_priority in out_of_range_priority_strategy()) {
        let rule = ClassificationRule::for_extensions(
            "测试规则".to_string(),
            vec!["txt".to_string()],
            "fence-test".to_string(),
        ).with_priority(input_priority);
        
        prop_assert!(
            rule.priority >= 1 && rule.priority <= 100,
            "规则优先级应该被规范化到有效范围: input={}, result={}",
            input_priority, rule.priority
        );
    }
}

// ============================================================================
// 缓存 TTL 和 LRU 淘汰机制测试
// ============================================================================

proptest! {
    /// **Property: 缓存 TTL 过期**
    ///
    /// 缓存条目在 TTL 过期后应该重新计算。
    /// 注：此测试验证基本缓存行为，不涉及时间模拟。
    #[test]
    fn prop_cache_basic_behavior(
        ext in valid_extension_strategy()
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let (result1, cache_size, max_entries, result2) = rt.block_on(async {
            let config = RuleEngineConfig {
                enable_cache: true,
                cache_max_entries: 100,
                cache_ttl_seconds: 300,
                default_fence: None,
            };
            let engine = RuleEngine::with_config(config);
            
            // 添加规则
            let rule = ClassificationRule::for_extensions(
                "测试规则".to_string(),
                vec![ext.clone()],
                "fence-test".to_string(),
            );
            engine.add_rule(rule).await;
            
            // 第一次分类
            let file = FileInfoForMatch::from_filename(
                &format!("test.{}", ext),
                false
            );
            let result1 = engine.classify_file("/test.txt", &file).await;
            
            // 检查缓存统计
            let (cache_size, max_entries) = engine.cache_stats().await;
            
            // 第二次分类应该使用缓存
            let result2 = engine.classify_file("/test.txt", &file).await;
            
            (result1, cache_size, max_entries, result2)
        });
        
        prop_assert_eq!(cache_size, 1, "缓存应该有一个条目");
        prop_assert_eq!(max_entries, 100, "最大缓存条目数应该是 100");
        prop_assert_eq!(result1, result2, "缓存结果应该一致");
    }
}

proptest! {
    /// **Property: 缓存 LRU 淘汰**
    ///
    /// 当缓存达到最大容量时，应该淘汰最旧的条目。
    #[test]
    fn prop_cache_lru_eviction(
        exts in prop::collection::vec(valid_extension_strategy(), 5..10)
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let (cache_size, max_entries) = rt.block_on(async {
            // 创建小容量缓存
            let config = RuleEngineConfig {
                enable_cache: true,
                cache_max_entries: 3, // 只允许 3 个条目
                cache_ttl_seconds: 300,
                default_fence: None,
            };
            let engine = RuleEngine::with_config(config);
            
            // 为每个扩展名添加规则
            for (i, ext) in exts.iter().enumerate() {
                let rule = ClassificationRule::for_extensions(
                    format!("规则{}", i),
                    vec![ext.clone()],
                    format!("fence-{}", i),
                );
                engine.add_rule(rule).await;
            }
            
            // 分类多个文件（超过缓存容量）
            for (i, ext) in exts.iter().enumerate() {
                let file = FileInfoForMatch::from_filename(
                    &format!("file{}.{}", i, ext),
                    false
                );
                let _ = engine.classify_file(&format!("/file{}.{}", i, ext), &file).await;
            }
            
            // 检查缓存大小不超过限制
            engine.cache_stats().await
        });
        
        prop_assert!(
            cache_size <= max_entries,
            "缓存大小不应该超过最大限制: size={}, max={}",
            cache_size, max_entries
        );
    }
}

// ============================================================================
// 文件类型识别属性测试（属性 20）
// ============================================================================

proptest! {
    /// **Property 20: 文件类型识别**
    ///
    /// 对于任意文件扩展名，正确识别文件类型分类。
    /// 确保映射表覆盖常见扩展名。
    ///
    /// **验证: 需求 14.4, 15.2**
    #[test]
    fn prop_file_type_recognition(ext in valid_extension_strategy()) {
        let registry = FileTypeRegistry::new();
        let file_type = registry.get_file_type(&ext);
        
        // 文件类型应该是有效枚举值之一
        let is_valid_type = matches!(
            file_type,
            FileType::Document | FileType::Image | FileType::Video |
            FileType::Audio | FileType::Archive | FileType::Code |
            FileType::Executable | FileType::Other
        );
        
        prop_assert!(is_valid_type, "文件类型应该是有效枚举值: ext={}, type={:?}", ext, file_type);
        
        // 验证大小写不敏感
        let upper_type = registry.get_file_type(&ext.to_uppercase());
        let lower_type = registry.get_file_type(&ext.to_lowercase());
        
        prop_assert_eq!(
            file_type, upper_type,
            "大写扩展名应该得到相同类型: ext={}, upper={}", ext, ext.to_uppercase()
        );
        prop_assert_eq!(
            file_type, lower_type,
            "小写扩展名应该得到相同类型: ext={}, lower={}", ext, ext.to_lowercase()
        );
    }
}

/// **Property 20.1: 默认映射覆盖常见扩展名**
///
/// 验证默认文件类型映射表包含足够多的扩展名。
///
/// **验证: 需求 15.1**
#[test]
fn prop_default_mappings_coverage() {
    use std::collections::HashSet;
    
    let mappings = FileTypeRegistry::get_default_mappings();
    
    // 验证至少有 100 种扩展名
    assert!(
        mappings.len() >= 100,
        "默认映射应该至少包含 100 种扩展名: actual={}",
        mappings.len()
    );
    
    // 验证每种文件类型都有映射
    let types: HashSet<FileType> = mappings.iter()
        .map(|m| m.file_type)
        .collect();
    
    assert!(
        types.contains(&FileType::Document),
        "应该包含文档类型映射"
    );
    assert!(
        types.contains(&FileType::Image),
        "应该包含图片类型映射"
    );
    assert!(
        types.contains(&FileType::Video),
        "应该包含视频类型映射"
    );
    assert!(
        types.contains(&FileType::Audio),
        "应该包含音频类型映射"
    );
    assert!(
        types.contains(&FileType::Archive),
        "应该包含压缩包类型映射"
    );
    assert!(
        types.contains(&FileType::Code),
        "应该包含代码类型映射"
    );
    assert!(
        types.contains(&FileType::Executable),
        "应该包含可执行文件类型映射"
    );
}

// ============================================================================
// 自定义映射属性测试（属性 20.2-20.4）
// ============================================================================

proptest! {
    /// **Property 20.2: 自定义映射添加**
    ///
    /// 添加有效的自定义映射后，应该能够正确识别对应的文件类型。
    /// 验证大小写不敏感的添加和查询。
    ///
    /// **验证: 需求 15.4**
    #[test]
    fn prop_custom_mapping_add(
        ext in "[a-zA-Z0-9]{1,15}",
        file_type in file_type_strategy()
    ) {
        let mut registry = FileTypeRegistry::new();
        
        // 添加自定义映射
        let result = registry.add_mapping(ext.clone(), file_type);
        prop_assert!(result.is_ok(), "添加有效映射应该成功: ext={}", ext);
        
        // 验证可以通过小写查询到
        let retrieved_type = registry.get_file_type(&ext.to_lowercase());
        prop_assert_eq!(
            retrieved_type, file_type,
            "通过小写查询应该得到正确的文件类型: ext={}, expected={:?}, got={:?}",
            ext, file_type, retrieved_type
        );
        
        // 验证可以通过大写查询到（大小写不敏感）
        let retrieved_type_upper = registry.get_file_type(&ext.to_uppercase());
        prop_assert_eq!(
            retrieved_type_upper, file_type,
            "通过大写查询应该得到正确的文件类型: ext={}, expected={:?}, got={:?}",
            ext, file_type, retrieved_type_upper
        );
        
        // 验证映射存在
        prop_assert!(
            registry.has_mapping(&ext),
            "has_mapping 应该返回 true: ext={}", ext
        );
    }
}

proptest! {
    /// **Property 20.3: 自定义映射删除**
    ///
    /// 删除自定义映射后，应该无法再查询到该映射。
    /// 对于已知的默认扩展名，删除后再查询应返回 Other。
    ///
    /// **验证: 需求 15.4**
    #[test]
    fn prop_custom_mapping_remove(ext in "[a-zA-Z0-9]{1,15}") {
        let mut registry = FileTypeRegistry::new();
        
        // 先添加一个映射
        let _ = registry.add_mapping(ext.clone(), FileType::Document);
        prop_assert!(
            registry.has_mapping(&ext),
            "添加后应该存在映射: ext={}", ext
        );
        
        // 删除映射
        let removed = registry.remove_mapping(&ext);
        prop_assert!(
            removed,
            "删除存在的映射应该返回 true: ext={}", ext
        );
        
        // 验证映射已不存在
        prop_assert!(
            !registry.has_mapping(&ext),
            "删除后不应该存在映射: ext={}", ext
        );
        
        // 再次查询应该返回 Other（因为映射已被删除）
        let file_type = registry.get_file_type(&ext);
        prop_assert_eq!(
            file_type, FileType::Other,
            "删除后查询应该返回 Other: ext={}, got={:?}", ext, file_type
        );
        
        // 再次删除应该失败
        let removed_again = registry.remove_mapping(&ext);
        prop_assert!(
            !removed_again,
            "删除不存在的映射应该返回 false: ext={}", ext
        );
    }
}

proptest! {
    /// **Property 20.4: 自定义映射覆盖默认映射**
    ///
    /// 自定义映射可以覆盖默认映射的类型。
    ///
    /// **验证: 需求 15.4**
    #[test]
    fn prop_custom_mapping_override_default(
        file_type in file_type_strategy()
    ) {
        let mut registry = FileTypeRegistry::new();
        
        // 选择一个已知的默认扩展名
        let known_ext = "pdf";
        let original_type = registry.get_file_type(known_ext);
        
        // 覆盖映射
        let result = registry.add_mapping(known_ext.to_string(), file_type);
        prop_assert!(result.is_ok(), "覆盖默认映射应该成功");
        
        // 验证新类型
        let new_type = registry.get_file_type(known_ext);
        prop_assert_eq!(
            new_type, file_type,
            "覆盖后应该返回新类型: ext={}, expected={:?}, got={:?}",
            known_ext, file_type, new_type
        );
        
        // 验证与原始类型不同（除非恰好相同）
        if original_type != file_type {
            prop_assert_ne!(
                new_type, original_type,
                "新类型应该与原始类型不同: ext={}", known_ext
            );
        }
    }
}

proptest! {
    /// **Property 20.5: 批量自定义映射**
    ///
    /// 使用 with_custom_mappings 创建的注册表应该包含所有自定义映射。
    /// 注意：如果扩展名相同（不区分大小写），后添加的会覆盖前一个。
    ///
    /// **验证: 需求 15.4**
    #[test]
    fn prop_custom_mappings_batch(
        mappings in prop::collection::vec(
            (valid_extension_strategy(), file_type_strategy()),
            1..10
        )
    ) {
        // 创建自定义映射列表
        let custom_mappings: Vec<FileTypeMapping> = mappings
            .iter()
            .map(|(ext, ft)| FileTypeMapping::new(ext.clone(), *ft))
            .collect();
        
        // 使用自定义映射创建注册表
        let registry = FileTypeRegistry::with_custom_mappings(custom_mappings.clone());
        
        // 构建期望的映射（处理大小写冲突：后添加的覆盖前面的）
        let mut expected_mappings: std::collections::HashMap<String, FileType> = 
            std::collections::HashMap::new();
        for mapping in &custom_mappings {
            // 扩展名不区分大小写，所以统一转为小写
            expected_mappings.insert(mapping.extension.to_lowercase(), mapping.file_type);
        }
        
        // 验证每个期望的映射都存在
        for (ext_lower, expected_type) in &expected_mappings {
            let retrieved_type = registry.get_file_type(ext_lower);
            prop_assert_eq!(
                retrieved_type, *expected_type,
                "自定义映射应该存在: ext={}, expected={:?}, got={:?}",
                ext_lower, expected_type, retrieved_type
            );
        }
    }
}

/// **Property 20.6: 获取指定类型的扩展名**
///
/// get_extensions_by_type 应该返回所有属于指定类型的扩展名。
///
/// **验证: 需求 15.2**
#[test]
fn prop_get_extensions_by_type() {
    let registry = FileTypeRegistry::new();
    
    // 获取所有文档类型的扩展名
    let doc_extensions = registry.get_extensions_by_type(FileType::Document);
    
    // 验证返回的扩展名确实都是文档类型
    for ext in &doc_extensions {
        let file_type = registry.get_file_type(ext);
        assert_eq!(
            file_type, FileType::Document,
            "get_extensions_by_type 返回的扩展名类型不匹配: ext={}", ext
        );
    }
    
    // 验证至少有一些常见的文档扩展名
    assert!(
        doc_extensions.contains(&"pdf".to_string()) || 
        doc_extensions.contains(&"doc".to_string()) ||
        doc_extensions.contains(&"txt".to_string()),
        "文档类型应该包含常见扩展名"
    );
    
    // 获取图片类型的扩展名
    let image_extensions = registry.get_extensions_by_type(FileType::Image);
    assert!(!image_extensions.is_empty(), "图片类型应该有扩展名");
    
    // 验证图片和文档的扩展名不重叠
    for ext in &image_extensions {
        assert!(
            !doc_extensions.contains(ext),
            "图片和文档扩展名不应该重叠: ext={}", ext
        );
    }
}

/// **Property 20.7: 空扩展名处理**
///
/// 空扩展名应该返回 Other 类型。
///
/// **验证: 需求 15.3**
#[test]
fn prop_empty_extension_handling() {
    let registry = FileTypeRegistry::new();
    
    // 空扩展名应该返回 Other
    let file_type = registry.get_file_type("");
    assert_eq!(
        file_type, FileType::Other,
        "空扩展名应该返回 Other"
    );
    
    // 不应该有空字符串的映射
    assert!(
        !registry.has_mapping(""),
        "不应该有空字符串映射"
    );
}

/// **Property 20.8: 无效扩展名添加被拒绝**
///
/// 包含非法字符的扩展名添加应该失败。
///
/// **验证: 需求 15.5**
#[test]
fn prop_invalid_extension_add_rejected() {
    let mut registry = FileTypeRegistry::new();
    
    // 包含特殊字符的扩展名应该被拒绝
    let invalid_extensions = vec![
        "test.txt",  // 包含点号
        "hello world",  // 包含空格
        "file/name",  // 包含斜杠
        "",  // 空字符串
    ];
    
    for ext in invalid_extensions {
        // 检查是否包含允许的字符（字母数字、下划线、连字符）
        let has_invalid_chars = ext.chars().any(|c| {
            !c.is_alphanumeric() && c != '_' && c != '-'
        });
        
        if ext.is_empty() || has_invalid_chars {
            let result = registry.add_mapping(ext.to_string(), FileType::Document);
            assert!(
                result.is_err() || !registry.has_mapping(ext),
                "无效扩展名应该被拒绝或不存在于映射中: ext={}", ext
            );
        }
    }
}

/// **Property 20.9: 清除自定义映射**
///
/// clear_custom_mappings 应该重置为默认映射。
///
/// **验证: 需求 15.4**
#[test]
fn prop_clear_custom_mappings() {
    let mut registry = FileTypeRegistry::new();
    
    // 添加一些自定义映射
    let _ = registry.add_mapping("custom1".to_string(), FileType::Document);
    let _ = registry.add_mapping("custom2".to_string(), FileType::Image);
    
    // 确认映射存在
    assert!(registry.has_mapping("custom1"));
    assert!(registry.has_mapping("custom2"));
    
    // 清除自定义映射（实际上重置为默认映射）
    registry.clear_custom_mappings();
    
    // 默认映射应该仍然存在
    assert!(registry.has_mapping("pdf"), "默认映射应该存在");
    assert!(registry.has_mapping("jpg"), "默认映射应该存在");
}

// ============================================================================
// 扩展名格式验证属性测试（属性 24）
// ============================================================================

proptest! {
    /// **Property 24: 扩展名格式验证**
    ///
    /// 对于任意输入扩展名字符串，正确判断是否为有效的扩展名格式。
    /// 有效扩展名：非空、只包含字母数字、长度不超过 20。
    ///
    /// **验证: 需求 15.5**
    #[test]
    fn prop_extension_format_validation(ext in "[a-zA-Z0-9]{0,25}") {
        let is_valid = crate::models::common::FileTypeMapping::is_valid_extension(&ext);
        
        let expected_valid = !ext.is_empty() && ext.len() <= 20;
        
        prop_assert_eq!(
            is_valid, expected_valid,
            "扩展名验证结果不正确: ext={}, len={}, is_valid={}",
            ext, ext.len(), is_valid
        );
    }
}

proptest! {
    /// **Property 24.1: 无效扩展名拒绝**
    ///
    /// 包含非法字符的扩展名应该被拒绝。
    ///
    /// **验证: 需求 15.5**
    #[test]
    fn prop_invalid_extension_rejection(
        prefix in "[a-zA-Z0-9]{1,5}",
        special_char in "[!@#$%^&*() ]",
        suffix in "[a-zA-Z0-9]{1,5}"
    ) {
        let invalid_ext = format!("{}{}{}", prefix, special_char, suffix);
        let is_valid = crate::models::common::FileTypeMapping::is_valid_extension(&invalid_ext);
        
        prop_assert!(
            !is_valid,
            "包含特殊字符的扩展名应该无效: ext={}", invalid_ext
        );
    }
}

// ============================================================================
// 规则构建器属性测试
// ============================================================================

proptest! {
    /// **Property: 规则构建器正确性**
    ///
    /// 使用 RuleBuilder 创建的规则应该具有正确的属性。
    #[test]
    fn prop_rule_builder(
        name in "[a-zA-Z0-9_\\u4e00-\\u9fa5]{1,20}",
        ext in valid_extension_strategy(),
        fence in "[a-zA-Z0-9_-]{1,10}",
        priority in priority_strategy()
    ) {
        let rule = RuleBuilder::new(&name)
            .with_extensions(vec![&ext])
            .target_fence(&fence)
            .priority(priority)
            .enabled(true)
            .build();
        
        prop_assert!(rule.is_some(), "规则构建应该成功");
        
        let rule = rule.unwrap();
        prop_assert_eq!(rule.name, name, "规则名称应该正确");
        prop_assert_eq!(rule.target_fence, fence, "目标栅栏应该正确");
        prop_assert_eq!(rule.priority, priority, "优先级应该正确");
        prop_assert!(rule.enabled, "规则应该启用");
    }
}

// ============================================================================
// 单元测试补充
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_file_info_creation() {
        // 测试普通文件
        let file = FileInfoForMatch::from_filename("document.pdf", false);
        assert_eq!(file.name, "document.pdf");
        assert_eq!(file.extension, Some("pdf".to_string()));
        assert!(!file.is_directory);
        
        // 测试目录
        let dir = FileInfoForMatch::from_filename("my_folder", true);
        assert_eq!(dir.extension, None);
        assert!(dir.is_directory);
        
        // 测试无扩展名文件
        let no_ext = FileInfoForMatch::from_filename("README", false);
        assert_eq!(no_ext.extension, None);
    }
    
    #[test]
    fn test_wildcard_pattern_validation() {
        assert!(is_valid_wildcard_pattern("*.txt"));
        assert!(is_valid_wildcard_pattern("*"));
        assert!(is_valid_wildcard_pattern("test*"));
        assert!(is_valid_wildcard_pattern("*test"));
        assert!(!is_valid_wildcard_pattern(""));
    }
    
    #[tokio::test]
    async fn test_cache_disabled() {
        let config = RuleEngineConfig {
            enable_cache: false,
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
        let _ = engine.classify_file("/test.txt", &file).await;
        
        // 缓存禁用时，缓存大小应该为 0
        let (cache_size, _) = engine.cache_stats().await;
        assert_eq!(cache_size, 0, "缓存禁用时应该没有缓存条目");
    }
    
    #[tokio::test]
    async fn test_cache_clear() {
        let engine = RuleEngine::new();
        
        let rule = ClassificationRule::for_extensions(
            "测试".to_string(),
            vec!["txt".to_string()],
            "fence-test".to_string(),
        );
        engine.add_rule(rule).await;
        
        let file = FileInfoForMatch::from_filename("test.txt", false);
        let _ = engine.classify_file("/test.txt", &file).await;
        
        let (cache_size, _) = engine.cache_stats().await;
        assert!(cache_size > 0, "应该有缓存条目");
        
        // 清空缓存
        engine.clear_cache().await;
        
        let (cache_size, _) = engine.cache_stats().await;
        assert_eq!(cache_size, 0, "清空后缓存应该为空");
    }
    
    #[tokio::test]
    async fn test_rule_removal_clears_cache() {
        let engine = RuleEngine::new();
        
        let rule = ClassificationRule::for_extensions(
            "测试".to_string(),
            vec!["txt".to_string()],
            "fence-test".to_string(),
        );
        let rule_id = rule.id.clone();
        engine.add_rule(rule).await;
        
        let file = FileInfoForMatch::from_filename("test.txt", false);
        let _ = engine.classify_file("/test.txt", &file).await;
        
        // 移除规则应该清空缓存
        engine.remove_rule(&rule_id).await;
        
        let (cache_size, _) = engine.cache_stats().await;
        assert_eq!(cache_size, 0, "移除规则后缓存应该被清空");
    }
}
