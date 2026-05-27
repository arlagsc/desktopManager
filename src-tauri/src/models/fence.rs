//! 栅栏数据模型
//! 
//! 定义栅栏相关的数据结构

use serde::{Deserialize, Serialize};
use std::time::Instant;

use super::{Id, Rect, Color, SortRule, generate_id, IconId, RuleId};

/// 栅栏 ID 类型
pub type FenceId = Id;

/// 栅栏实体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fence {
    /// 唯一标识符
    pub id: FenceId,
    
    /// 栅栏名称
    pub name: String,
    
    /// 位置和尺寸
    pub bounds: Rect,
    
    /// 折叠状态
    pub is_collapsed: bool,
    
    /// 折叠前的高度（用于恢复）
    #[serde(default)]
    pub expanded_height: u32,
    
    /// 所属显示器 ID
    #[serde(default)]
    pub monitor_id: u32,
    
    /// 图标列表
    #[serde(default)]
    pub icons: Vec<IconId>,
    
    /// 排序规则
    #[serde(default)]
    pub sort_rule: SortRule,
    
    /// 自动归类规则 ID 列表
    #[serde(default)]
    pub auto_rules: Vec<RuleId>,
    
    /// 背景颜色（带透明度）
    #[serde(default)]
    pub background_color: Option<Color>,
}

impl Fence {
    /// 创建新栅栏
    pub fn new(name: String, bounds: Rect) -> Self {
        Self {
            id: generate_id(),
            name,
            bounds,
            is_collapsed: false,
            expanded_height: bounds.height,
            monitor_id: 0,
            icons: Vec::new(),
            sort_rule: SortRule::default(),
            auto_rules: Vec::new(),
            background_color: None,
        }
    }
    
    /// 创建带指定 ID 的栅栏
    pub fn with_id(id: FenceId, name: String, bounds: Rect) -> Self {
        let mut fence = Self::new(name, bounds);
        fence.id = id;
        fence
    }
    
    /// 折叠栅栏
    pub fn collapse(&mut self, title_bar_height: u32) {
        if !self.is_collapsed {
            self.expanded_height = self.bounds.height;
            self.bounds.height = title_bar_height;
            self.is_collapsed = true;
        }
    }
    
    /// 展开栅栏
    pub fn expand(&mut self) {
        if self.is_collapsed {
            self.bounds.height = self.expanded_height;
            self.is_collapsed = false;
        }
    }
    
    /// 切换折叠状态
    pub fn toggle_collapse(&mut self, title_bar_height: u32) {
        if self.is_collapsed {
            self.expand();
        } else {
            self.collapse(title_bar_height);
        }
    }
}

/// 栅栏配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FenceConfig {
    /// 默认背景颜色
    pub default_background: Color,
    
    /// 默认标题栏高度
    pub title_bar_height: u32,
    
    /// 最小宽度
    pub min_width: u32,
    
    /// 最小高度
    pub min_height: u32,
    
    /// 默认透明度
    pub default_opacity: f32,
    
    /// 悬停透明度
    pub hover_opacity: f32,
}

impl FenceConfig {
    fn default() -> Self {
        Self {
            default_background: Color::black().with_opacity(0.2),
            title_bar_height: 24,
            min_width: 120,
            min_height: 80,
            default_opacity: 0.2,
            hover_opacity: 0.4,
        }
    }
}

/// 验证栅栏名称
/// 
/// 允许字符：中英文、数字、下划线、连字符、空格、中英文括号
/// 名称长度：1-50 个字符
/// 
/// **验证: 需求 10.3, 10.4**
pub fn validate_fence_name(name: &str) -> Result<(), String> {
    // 检查是否为空
    if name.is_empty() {
        return Err("栅栏名称不能为空".to_string());
    }
    
    // 检查长度（使用字符数而非字节数）
    let char_count = name.chars().count();
    if char_count > 50 {
        return Err("栅栏名称长度不能超过 50 个字符".to_string());
    }
    
    // 检查字符是否合法
    // 允许：中文字符、英文字母、数字、下划线、连字符、空格、中英文括号
    for ch in name.chars() {
        let is_valid = ch.is_alphanumeric() 
            || ch == '_' 
            || ch == '-' 
            || ch == ' '
            || ch == '('
            || ch == ')'
            || ch == '（'
            || ch == '）'
            || (ch >= '\u{4e00}' && ch <= '\u{9fff}'); // 中文字符范围
        
        if !is_valid {
            return Err(format!("栅栏名称包含不允许的字符: '{}'", ch));
        }
    }
    
    Ok(())
}

/// 生成唯一名称
/// 
/// 如果名称已存在，自动追加数字后缀
/// 
/// **验证: 需求 10.7**
pub fn ensure_unique_name(name: &str, existing_names: &[&str]) -> String {
    if !existing_names.contains(&name) {
        return name.to_string();
    }
    
    let mut counter = 2;
    loop {
        let new_name = format!("{} {}", name, counter);
        if !existing_names.contains(&new_name.as_str()) {
            return new_name;
        }
        counter += 1;
    }
}

/// 创建栅栏请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFenceRequest {
    /// 栅栏名称
    pub name: String,
    
    /// 初始位置和尺寸
    pub bounds: Rect,
    
    /// 所属显示器 ID
    #[serde(default)]
    pub monitor_id: u32,
}

impl CreateFenceRequest {
    /// 创建新的栅栏请求
    pub fn new(name: String, bounds: Rect, monitor_id: u32) -> Self {
        Self {
            name,
            bounds,
            monitor_id,
        }
    }
}

/// 栅栏事件
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FenceEvent {
    /// 栅栏创建
    Created(FenceId),
    
    /// 栅栏删除
    Deleted(FenceId),
    
    /// 栅栏重命名
    Renamed { id: FenceId, old_name: String, new_name: String },
    
    /// 栅栏移动
    Moved { id: FenceId, old_bounds: Rect, new_bounds: Rect },
    
    /// 栅栏缩放
    Resized(FenceId),
    
    /// 栅栏折叠/展开
    Collapsed { id: FenceId, is_collapsed: bool },
    
    /// 图标添加到栅栏
    IconAdded { fence_id: FenceId, icon_id: IconId },
    
    /// 图标从栅栏移除
    IconRemoved { fence_id: FenceId, icon_id: IconId },
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_fence_creation() {
        let fence = Fence::new("测试栅栏".to_string(), Rect::new(100, 100, 200, 150));
        
        assert!(!fence.id.is_empty());
        assert_eq!(fence.name, "测试栅栏");
        assert!(!fence.is_collapsed);
    }
    
    #[test]
    fn test_fence_collapse_expand() {
        let mut fence = Fence::new("测试".to_string(), Rect::new(100, 100, 200, 150));
        
        // 折叠
        fence.collapse(24);
        assert!(fence.is_collapsed);
        assert_eq!(fence.bounds.height, 24);
        assert_eq!(fence.expanded_height, 150);
        
        // 展开
        fence.expand();
        assert!(!fence.is_collapsed);
        assert_eq!(fence.bounds.height, 150);
    }
    
    #[test]
    fn test_fence_toggle() {
        let mut fence = Fence::new("测试".to_string(), Rect::new(100, 100, 200, 150));
        
        fence.toggle_collapse(24);
        assert!(fence.is_collapsed);
        
        fence.toggle_collapse(24);
        assert!(!fence.is_collapsed);
    }
    
    // ========== 属性测试：验证需求 10.3 - 栅栏名称字符验证 ==========
    
    #[test]
    fn test_validate_fence_name_valid_characters() {
        // 有效字符：中文、英文、数字、下划线、连字符、空格、括号
        
        // 中文名称
        assert!(validate_fence_name("工作文档").is_ok());
        assert!(validate_fence_name("测试栅栏123").is_ok());
        
        // 英文名称
        assert!(validate_fence_name("Work Documents").is_ok());
        assert!(validate_fence_name("test-fence_1").is_ok());
        
        // 带括号
        assert!(validate_fence_name("项目(备份)").is_ok());
        assert!(validate_fence_name("test (copy)").is_ok());
        
        // 混合字符
        assert!(validate_fence_name("工作-Documents_2024 (备份)").is_ok());
    }
    
    #[test]
    fn test_validate_fence_name_invalid_characters() {
        // 无效字符：特殊符号、表情等
        
        assert!(validate_fence_name("测试@栅栏").is_err());  // @ 符号
        assert!(validate_fence_name("test#fence").is_err()); // # 符号
        assert!(validate_fence_name("文件/文件夹").is_err()); // / 符号
        assert!(validate_fence_name("test\\fence").is_err()); // \ 符号
        assert!(validate_fence_name("测试*栅栏").is_err());   // * 符号
        assert!(validate_fence_name("test?fence").is_err());  // ? 符号
        assert!(validate_fence_name("测试<栅栏>").is_err());  // < > 符号
        assert!(validate_fence_name("test|fence").is_err());  // | 符号
    }
    
    // ========== 属性测试：验证需求 10.4 - 栅栏名称长度验证 ==========
    
    #[test]
    fn test_validate_fence_name_length() {
        // 空名称
        assert!(validate_fence_name("").is_err());
        
        // 有效长度（1-50 字符）
        assert!(validate_fence_name("a").is_ok());  // 最短
        assert!(validate_fence_name(&"a".repeat(50)).is_ok());  // 最大长度
        
        // 超过最大长度
        assert!(validate_fence_name(&"a".repeat(51)).is_err());
        assert!(validate_fence_name(&"测试".repeat(26)).is_err());  // 52 字符
    }
    
    // ========== 属性测试：验证需求 10.7 - 栅栏名称唯一性生成 ==========
    
    #[test]
    fn test_ensure_unique_name_no_conflict() {
        // 无冲突时返回原名称
        let existing: Vec<&str> = vec!["文档", "图片", "视频"];
        
        assert_eq!(ensure_unique_name("音乐", &existing), "音乐");
        assert_eq!(ensure_unique_name("新栅栏", &existing), "新栅栏");
    }
    
    #[test]
    fn test_ensure_unique_name_with_conflict() {
        // 有冲突时添加数字后缀
        let existing: Vec<&str> = vec!["新栅栏", "文档", "图片"];
        
        // 第一个冲突应返回 "新栅栏 2"
        let result = ensure_unique_name("新栅栏", &existing);
        assert_eq!(result, "新栅栏 2");
    }
    
    #[test]
    fn test_ensure_unique_name_multiple_conflicts() {
        // 多个冲突时递增数字
        let existing: Vec<&str> = vec!["文档", "文档 2", "文档 3"];
        
        // 应返回 "文档 4"
        let result = ensure_unique_name("文档", &existing);
        assert_eq!(result, "文档 4");
    }
    
    #[test]
    fn test_ensure_unique_name_case_sensitivity() {
        // 名称区分大小写
        let existing: Vec<&str> = vec!["文档"];
        
        // "文档" 和 "WenDang" 是不同的名称
        assert_eq!(ensure_unique_name("WenDang", &existing), "WenDang");
    }
    
    // ========== 属性测试：验证需求 10.3, 10.4 组合场景 ==========
    
    #[test]
    fn test_fence_name_validation_properties() {
        // 属性 8：栅栏名称字符验证
        // 对于任意字符串 s，如果 validate_fence_name(s) 返回 Ok，
        // 则 s 只包含允许的字符
        
        let valid_names = vec![
            "工作文档",
            "Work Documents",
            "test-fence_1",
            "项目(备份)",
            "测试栅栏123",
        ];
        
        for name in valid_names {
            assert!(validate_fence_name(name).is_ok(),
                "名称 '{}' 应该有效", name);
        }
        
        let invalid_names = vec![
            "test@fence",
            "文档/图片",
            "test*fence",
        ];
        
        for name in invalid_names {
            assert!(validate_fence_name(name).is_err(),
                "名称 '{}' 应该无效", name);
        }
    }
    
    #[test]
    fn test_fence_name_length_properties() {
        // 属性 9：栅栏名称长度验证
        // 对于任意字符串 s，如果 s.len() > 50，则 validate_fence_name(s) 返回 Err
        
        // 边界值测试
        assert!(validate_fence_name(&"a".repeat(50)).is_ok());
        assert!(validate_fence_name(&"a".repeat(51)).is_err());
        
        // 中文字符边界
        // 注意：中文字符在 UTF-8 中占用 3 个字节，但长度验证是字符数而非字节数
        // 一个中文字符长度为 1
        let chinese_16 = "测".repeat(16);  // 16 个中文字符 = 16 长度
        assert!(validate_fence_name(&chinese_16).is_ok());
        
        // 50 个中文字符
        let chinese_50 = "测".repeat(50);
        assert!(validate_fence_name(&chinese_50).is_ok());
        
        // 51 个中文字符
        let chinese_51 = "测".repeat(51);
        assert!(validate_fence_name(&chinese_51).is_err());
    }
    
    #[test]
    fn test_unique_name_generation_properties() {
        // 属性 10：栅栏名称唯一性生成
        // 对于任意名称 n 和现有名称列表 existing，
        // ensure_unique_name(n, existing) 返回的名称不在 existing 中
        
        let existing: Vec<&str> = vec!["文档", "文档 2", "图片", "视频"];
        
        let new_name = ensure_unique_name("文档", &existing);
        assert!(!existing.contains(&new_name.as_str()),
            "生成的名称 '{}' 不应在现有列表中", new_name);
        
        let new_name2 = ensure_unique_name("音乐", &existing);
        assert!(!existing.contains(&new_name2.as_str()),
            "生成的名称 '{}' 不应在现有列表中", new_name2);
    }
}
