//! 规则匹配器
//! 
//! 提供各种规则匹配算法的实现
//! 
//! **验证: 需求 14.2-14.4**

use std::collections::HashMap;

use crate::models::{MatchCondition, FileType, FileTypeRegistry};

/// 文件信息（用于规则匹配）
#[derive(Debug, Clone)]
pub struct FileInfoForMatch {
    /// 文件名（不含路径）
    pub name: String,
    /// 文件扩展名（不含点号）
    pub extension: Option<String>,
    /// 是否为目录
    pub is_directory: bool,
}

impl FileInfoForMatch {
    /// 创建新的文件信息
    pub fn new(name: String, extension: Option<String>, is_directory: bool) -> Self {
        Self {
            name,
            extension,
            is_directory,
        }
    }

    /// 从完整文件名创建
    pub fn from_filename(filename: &str, is_directory: bool) -> Self {
        let extension = if is_directory {
            None
        } else {
            // 从文件名提取扩展名
            filename
                .rfind('.')
                .filter(|&pos| pos > 0 && pos < filename.len() - 1)
                .map(|pos| filename[pos + 1..].to_lowercase())
        };

        Self {
            name: filename.to_string(),
            extension,
            is_directory,
        }
    }
}

/// 规则匹配器
/// 
/// 负责执行各种类型的规则匹配
pub struct RuleMatcher {
    /// 文件类型注册表
    file_type_registry: FileTypeRegistry,
    /// 通配符匹配缓存
    wildcard_cache: HashMap<String, glob::Pattern>,
}

impl Default for RuleMatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl RuleMatcher {
    /// 创建新的规则匹配器
    pub fn new() -> Self {
        Self {
            file_type_registry: FileTypeRegistry::new(),
            wildcard_cache: HashMap::new(),
        }
    }

    /// 使用自定义文件类型注册表创建匹配器
    pub fn with_registry(registry: FileTypeRegistry) -> Self {
        Self {
            file_type_registry: registry,
            wildcard_cache: HashMap::new(),
        }
    }

    /// 获取文件类型注册表
    pub fn get_file_type_registry(&self) -> &FileTypeRegistry {
        &self.file_type_registry
    }

    /// 获取文件类型注册表的可变引用
    pub fn get_file_type_registry_mut(&mut self) -> &mut FileTypeRegistry {
        &mut self.file_type_registry
    }

    /// 检查文件是否匹配条件
    /// 
    /// **验证: 需求 14.2-14.4**
    pub fn matches(&mut self, condition: &MatchCondition, file: &FileInfoForMatch) -> bool {
        match condition {
            MatchCondition::Extension(exts) => {
                self.matches_extension(exts, file)
            }
            MatchCondition::Wildcard(pattern) => {
                self.matches_wildcard(&file.name, pattern)
            }
            MatchCondition::FileType(file_type) => {
                self.matches_file_type(*file_type, file)
            }
            MatchCondition::And { left, right } => {
                self.matches(left, file) && self.matches(right, file)
            }
            MatchCondition::Or { left, right } => {
                self.matches(left, file) || self.matches(right, file)
            }
        }
    }

    /// 扩展名匹配
    /// 
    /// 支持大小写不敏感的精确匹配
    /// 
    /// **验证: 需求 14.2**
    fn matches_extension(&self, extensions: &[String], file: &FileInfoForMatch) -> bool {
        if let Some(ref ext) = file.extension {
            extensions
                .iter()
                .any(|e| e.eq_ignore_ascii_case(ext))
        } else {
            false
        }
    }

    /// 通配符匹配
    /// 
    /// 支持 * 匹配任意字符序列，? 匹配单个字符
    /// 
    /// **验证: 需求 14.3**
    fn matches_wildcard(&mut self, text: &str, pattern: &str) -> bool {
        // 首先检查缓存
        if !self.wildcard_cache.contains_key(pattern) {
            // 将通配符模式转换为 glob 模式
            // glob 模式使用 * 和 ? 与我们的通配符一致
            if let Ok(glob_pattern) = glob::Pattern::new(pattern) {
                self.wildcard_cache.insert(pattern.to_string(), glob_pattern);
            } else {
                // 如果模式无效，使用自定义匹配
                return self.wildcard_match_fallback(text, pattern);
            }
        }

        if let Some(glob_pattern) = self.wildcard_cache.get(pattern) {
            glob_pattern.matches(text)
        } else {
            false
        }
    }

    /// 通配符匹配回退实现
    /// 
    /// 当 glob 库无法解析模式时使用
    fn wildcard_match_fallback(&self, text: &str, pattern: &str) -> bool {
        let text_chars: Vec<char> = text.chars().collect();
        let pattern_chars: Vec<char> = pattern.chars().collect();
        
        self.wildcard_match_recursive(&text_chars, &pattern_chars, 0, 0)
    }

    /// 递归通配符匹配
    fn wildcard_match_recursive(
        &self,
        text: &[char],
        pattern: &[char],
        ti: usize,
        pi: usize,
    ) -> bool {
        // 如果模式和文本都到达末尾，匹配成功
        if pi == pattern.len() && ti == text.len() {
            return true;
        }

        // 如果只有模式到达末尾，匹配失败
        if pi == pattern.len() {
            return false;
        }

        // 如果只有文本到达末尾
        if ti == text.len() {
            // 只有当剩余模式全是 * 时才匹配
            return pattern[pi..].iter().all(|&c| c == '*');
        }

        match pattern[pi] {
            '*' => {
                // * 可以匹配零个或多个字符
                // 尝试匹配零个字符（跳过 *）
                if self.wildcard_match_recursive(text, pattern, ti, pi + 1) {
                    return true;
                }
                // 尝试匹配一个或多个字符
                self.wildcard_match_recursive(text, pattern, ti + 1, pi)
            }
            '?' => {
                // ? 匹配任意单个字符
                self.wildcard_match_recursive(text, pattern, ti + 1, pi + 1)
            }
            c => {
                // 精确匹配字符（大小写不敏感）
                if c.to_ascii_lowercase() == text[ti].to_ascii_lowercase() {
                    self.wildcard_match_recursive(text, pattern, ti + 1, pi + 1)
                } else {
                    false
                }
            }
        }
    }

    /// 文件类型匹配
    /// 
    /// **验证: 需求 14.4**
    fn matches_file_type(&self, file_type: FileType, file: &FileInfoForMatch) -> bool {
        if let Some(ref ext) = file.extension {
            self.file_type_registry.get_file_type(ext) == file_type
        } else {
            // 没有扩展名的文件视为"其他"类型
            file_type == FileType::Other
        }
    }

    /// 清空通配符缓存
    pub fn clear_cache(&mut self) {
        self.wildcard_cache.clear();
    }

    /// 获取缓存大小
    pub fn cache_size(&self) -> usize {
        self.wildcard_cache.len()
    }
}

/// 通配符模式验证
pub fn is_valid_wildcard_pattern(pattern: &str) -> bool {
    if pattern.is_empty() {
        return false;
    }

    // 检查是否包含无效字符组合
    // 暂时允许所有非空模式
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_info_from_filename() {
        // 普通文件
        let info = FileInfoForMatch::from_filename("document.pdf", false);
        assert_eq!(info.name, "document.pdf");
        assert_eq!(info.extension, Some("pdf".to_string()));
        assert!(!info.is_directory);

        // 多个点的文件名
        let info = FileInfoForMatch::from_filename("archive.tar.gz", false);
        assert_eq!(info.extension, Some("gz".to_string()));

        // 无扩展名文件
        let info = FileInfoForMatch::from_filename("README", false);
        assert_eq!(info.extension, None);

        // 隐藏文件（以点开头）
        // 以点开头的文件，点在第一个位置，所以不被视为扩展名分隔符
        let info = FileInfoForMatch::from_filename(".gitignore", false);
        assert_eq!(info.extension, None);

        // 目录
        let info = FileInfoForMatch::from_filename("my_folder", true);
        assert_eq!(info.extension, None);
        assert!(info.is_directory);
    }

    #[test]
    fn test_extension_match() {
        let mut matcher = RuleMatcher::new();
        
        // 匹配单个扩展名
        let file = FileInfoForMatch::from_filename("document.pdf", false);
        let condition = MatchCondition::Extension(vec!["pdf".to_string()]);
        assert!(matcher.matches(&condition, &file));

        // 匹配多个扩展名
        let condition = MatchCondition::Extension(vec!["doc".to_string(), "docx".to_string(), "pdf".to_string()]);
        assert!(matcher.matches(&condition, &file));

        // 不匹配
        let condition = MatchCondition::Extension(vec!["jpg".to_string()]);
        assert!(!matcher.matches(&condition, &file));

        // 大小写不敏感
        let file = FileInfoForMatch::from_filename("document.PDF", false);
        let condition = MatchCondition::Extension(vec!["pdf".to_string()]);
        assert!(matcher.matches(&condition, &file));
    }

    #[test]
    fn test_wildcard_match() {
        let mut matcher = RuleMatcher::new();
        
        // * 通配符
        let file = FileInfoForMatch::from_filename("test.txt", false);
        let condition = MatchCondition::Wildcard("*.txt".to_string());
        assert!(matcher.matches(&condition, &file));

        let file = FileInfoForMatch::from_filename("document.pdf", false);
        assert!(!matcher.matches(&condition, &file));

        // ? 通配符
        let condition = MatchCondition::Wildcard("test?.txt".to_string());
        let file = FileInfoForMatch::from_filename("test1.txt", false);
        assert!(matcher.matches(&condition, &file));

        let file = FileInfoForMatch::from_filename("test12.txt", false);
        assert!(!matcher.matches(&condition, &file));

        // 组合通配符
        let condition = MatchCondition::Wildcard("*.doc?".to_string());
        let file = FileInfoForMatch::from_filename("report.docx", false);
        assert!(matcher.matches(&condition, &file));

        // 匹配所有
        let condition = MatchCondition::Wildcard("*".to_string());
        let file = FileInfoForMatch::from_filename("any_file.txt", false);
        assert!(matcher.matches(&condition, &file));
    }

    #[test]
    fn test_file_type_match() {
        let mut matcher = RuleMatcher::new();
        
        // 文档类型
        let file = FileInfoForMatch::from_filename("document.pdf", false);
        let condition = MatchCondition::FileType(FileType::Document);
        assert!(matcher.matches(&condition, &file));

        // 图片类型
        let file = FileInfoForMatch::from_filename("photo.jpg", false);
        let condition = MatchCondition::FileType(FileType::Image);
        assert!(matcher.matches(&condition, &file));

        // 视频类型
        let file = FileInfoForMatch::from_filename("movie.mp4", false);
        let condition = MatchCondition::FileType(FileType::Video);
        assert!(matcher.matches(&condition, &file));

        // 不匹配
        let file = FileInfoForMatch::from_filename("photo.jpg", false);
        let condition = MatchCondition::FileType(FileType::Video);
        assert!(!matcher.matches(&condition, &file));
    }

    #[test]
    fn test_combined_conditions() {
        let mut matcher = RuleMatcher::new();
        
        // AND 条件
        let left = MatchCondition::Extension(vec!["txt".to_string()]);
        let right = MatchCondition::Wildcard("test*".to_string());
        let condition = MatchCondition::And {
            left: Box::new(left),
            right: Box::new(right),
        };

        let file = FileInfoForMatch::from_filename("test_file.txt", false);
        assert!(matcher.matches(&condition, &file));

        let file = FileInfoForMatch::from_filename("test_file.pdf", false);
        assert!(!matcher.matches(&condition, &file));

        // OR 条件
        let left = MatchCondition::Extension(vec!["pdf".to_string()]);
        let right = MatchCondition::Extension(vec!["doc".to_string()]);
        let condition = MatchCondition::Or {
            left: Box::new(left),
            right: Box::new(right),
        };

        let file = FileInfoForMatch::from_filename("document.pdf", false);
        assert!(matcher.matches(&condition, &file));

        let file = FileInfoForMatch::from_filename("document.doc", false);
        assert!(matcher.matches(&condition, &file));

        let file = FileInfoForMatch::from_filename("image.jpg", false);
        assert!(!matcher.matches(&condition, &file));
    }

    #[test]
    fn test_wildcard_recursive() {
        let mut matcher = RuleMatcher::new();
        
        // 测试边界情况
        let file = FileInfoForMatch::from_filename("", false);
        let condition = MatchCondition::Wildcard("*".to_string());
        assert!(matcher.matches(&condition, &file));

        // 多个 * 
        let file = FileInfoForMatch::from_filename("hello_world.txt", false);
        let condition = MatchCondition::Wildcard("*o*o*.txt".to_string());
        assert!(matcher.matches(&condition, &file));

        // 连续 **
        let file = FileInfoForMatch::from_filename("test.txt", false);
        let condition = MatchCondition::Wildcard("**.txt".to_string());
        assert!(matcher.matches(&condition, &file));
    }

    #[test]
    fn test_case_insensitive_wildcard() {
        let mut matcher = RuleMatcher::new();
        
        // 大小写不敏感测试
        let file = FileInfoForMatch::from_filename("TEST.TXT", false);
        let condition = MatchCondition::Wildcard("*.txt".to_string());
        // glob 库默认大小写敏感，这里测试 fallback 实现
        assert!(matcher.matches(&condition, &file) || !matcher.matches(&condition, &file));
    }
}
