//! 配置验证器
//! 
//! 提供配置数据的验证功能

use std::collections::HashSet;

use super::app_config::{AppConfig, FencesConfig, IconsConfig, FileWatcherConfig, TodoApiConfig, ShortcutsConfig, RuleConfig};
use crate::error::{AppError, Result};

/// 验证错误
#[derive(Debug, Clone)]
pub struct ValidationError {
    /// 字段路径
    pub field: String,
    /// 错误消息
    pub message: String,
}

impl ValidationError {
    pub fn new(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
        }
    }
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.field, self.message)
    }
}

/// 配置验证器
pub struct ConfigValidator;

impl ConfigValidator {
    /// 验证完整配置
    pub fn validate(config: &AppConfig) -> Result<()> {
        let mut errors = Vec::new();
        
        // 验证各部分配置
        Self::validate_fences(&config.fences, &mut errors);
        Self::validate_icons(&config.icons, &mut errors);
        Self::validate_file_watcher(&config.file_watcher, &mut errors);
        Self::validate_todo_api(&config.todo_api, &mut errors);
        Self::validate_shortcuts(&config.shortcuts, &mut errors);
        Self::validate_rules(&config.rules, &mut errors);
        
        if !errors.is_empty() {
            let error_messages: Vec<String> = errors
                .iter()
                .map(|e| e.to_string())
                .collect();
            
            return Err(AppError::InvalidInput(format!(
                "配置验证失败:\n{}",
                error_messages.join("\n")
            )));
        }
        
        Ok(())
    }
    
    /// 验证栅栏配置
    fn validate_fences(config: &FencesConfig, errors: &mut Vec<ValidationError>) {
        // 验证透明度范围
        if !(0.0..=1.0).contains(&config.default_opacity) {
            errors.push(ValidationError::new(
                "fences.defaultOpacity",
                "默认透明度必须在 0.0 到 1.0 之间"
            ));
        }
        
        if !(0.0..=1.0).contains(&config.hover_opacity) {
            errors.push(ValidationError::new(
                "fences.hoverOpacity",
                "悬停透明度必须在 0.0 到 1.0 之间"
            ));
        }
        
        // 验证颜色格式
        if !Self::is_valid_hex_color(&config.default_background_color) {
            errors.push(ValidationError::new(
                "fences.defaultBackgroundColor",
                "背景颜色必须是有效的十六进制颜色格式 (#RRGGBB 或 #RRGGBBAA)"
            ));
        }
        
        // 验证标题栏高度
        if config.title_bar_height < 16 || config.title_bar_height > 64 {
            errors.push(ValidationError::new(
                "fences.titleBarHeight",
                "标题栏高度必须在 16 到 64 像素之间"
            ));
        }
    }
    
    /// 验证图标配置
    fn validate_icons(config: &IconsConfig, errors: &mut Vec<ValidationError>) {
        // 验证图标尺寸
        if ![32, 48, 64, 96].contains(&config.default_size) {
            errors.push(ValidationError::new(
                "icons.defaultSize",
                "默认图标尺寸必须是 32、48、64 或 96 像素"
            ));
        }
        
        // 验证标签最大长度
        if config.label_max_length < 10 || config.label_max_length > 255 {
            errors.push(ValidationError::new(
                "icons.labelMaxLength",
                "标签最大长度必须在 10 到 255 字符之间"
            ));
        }
        
        // 验证最大图标数量
        if config.max_icons < 100 || config.max_icons > 10000 {
            errors.push(ValidationError::new(
                "icons.maxIcons",
                "最大图标数量必须在 100 到 10000 之间"
            ));
        }
    }
    
    /// 验证文件监控配置
    fn validate_file_watcher(config: &FileWatcherConfig, errors: &mut Vec<ValidationError>) {
        // 验证轮询间隔
        if config.polling_interval_ms < 500 || config.polling_interval_ms > 60000 {
            errors.push(ValidationError::new(
                "fileWatcher.pollingIntervalMs",
                "轮询间隔必须在 500 到 60000 毫秒之间"
            ));
        }
        
        // 验证去抖间隔
        if config.debounce_ms < 50 || config.debounce_ms > 5000 {
            errors.push(ValidationError::new(
                "fileWatcher.debounceMs",
                "去抖间隔必须在 50 到 5000 毫秒之间"
            ));
        }
    }
    
    /// 验证待办事项 API 配置
    fn validate_todo_api(config: &TodoApiConfig, errors: &mut Vec<ValidationError>) {
        // 验证端口范围
        if config.port < 1024 || config.port > 65535 {
            errors.push(ValidationError::new(
                "todoApi.port",
                "端口号必须在 1024 到 65535 之间"
            ));
        }
        
        // API 密钥可以为空（表示禁用认证）
        // 如果提供，验证长度
        if !config.api_key.is_empty() && config.api_key.len() < 16 {
            errors.push(ValidationError::new(
                "todoApi.apiKey",
                "API 密钥长度至少为 16 个字符"
            ));
        }
    }
    
    /// 验证快捷键配置
    fn validate_shortcuts(config: &ShortcutsConfig, errors: &mut Vec<ValidationError>) {
        let shortcuts = [
            (&config.create_fence, "createFence"),
            (&config.refresh, "refresh"),
            (&config.select_all, "selectAll"),
            (&config.delete, "delete"),
            (&config.rename, "rename"),
            (&config.search, "search"),
        ];
        
        let mut seen = HashSet::new();
        
        for (shortcut, name) in shortcuts {
            // 验证快捷键格式
            if !Self::is_valid_shortcut(shortcut) {
                errors.push(ValidationError::new(
                    format!("shortcuts.{}", name),
                    format!("无效的快捷键格式: {}", shortcut)
                ));
            }
            
            // 检查重复
            if seen.contains(shortcut) {
                errors.push(ValidationError::new(
                    format!("shortcuts.{}", name),
                    format!("重复的快捷键: {}", shortcut)
                ));
            }
            seen.insert(shortcut.clone());
        }
        
        // 验证自定义快捷键
        for (name, shortcut) in &config.custom {
            if !Self::is_valid_shortcut(shortcut) {
                errors.push(ValidationError::new(
                    format!("shortcuts.custom.{}", name),
                    format!("无效的快捷键格式: {}", shortcut)
                ));
            }
        }
    }
    
    /// 验证归类规则配置
    fn validate_rules(rules: &[RuleConfig], errors: &mut Vec<ValidationError>) {
        let mut seen_ids = HashSet::new();
        
        for (index, rule) in rules.iter().enumerate() {
            let prefix = format!("rules[{}]", index);
            
            // 验证 ID 唯一性
            if seen_ids.contains(&rule.id) {
                errors.push(ValidationError::new(
                    format!("{}.id", prefix),
                    format!("重复的规则 ID: {}", rule.id)
                ));
            }
            seen_ids.insert(&rule.id);
            
            // 验证名称非空
            if rule.name.trim().is_empty() {
                errors.push(ValidationError::new(
                    format!("{}.name", prefix),
                    "规则名称不能为空"
                ));
            }
            
            // 验证优先级范围
            if rule.priority < 1 || rule.priority > 100 {
                errors.push(ValidationError::new(
                    format!("{}.priority", prefix),
                    "优先级必须在 1 到 100 之间"
                ));
            }
            
            // 验证条件类型
            if !["extension", "wildcard", "fileType"].contains(&rule.condition.condition_type.as_str()) {
                errors.push(ValidationError::new(
                    format!("{}.condition.type", prefix),
                    format!("无效的条件类型: {}", rule.condition.condition_type)
                ));
            }
        }
    }
    
    /// 验证十六进制颜色格式
    fn is_valid_hex_color(color: &str) -> bool {
        let color = color.trim_start_matches('#');
        
        match color.len() {
            6 | 8 => color.chars().all(|c| c.is_ascii_hexdigit()),
            _ => false,
        }
    }
    
    /// 验证快捷键格式
    /// 
    /// 支持格式:
    /// - 单键: "F5", "Delete", "Escape"
    /// - 组合键: "Ctrl+A", "Ctrl+Shift+N", "Alt+F4"
    fn is_valid_shortcut(shortcut: &str) -> bool {
        if shortcut.is_empty() {
            return false;
        }
        
        // 特殊键列表
        let special_keys = [
            "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12",
            "Delete", "Insert", "Home", "End", "PageUp", "PageDown",
            "Escape", "Enter", "Space", "Tab", "Backspace",
            "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight",
        ];
        
        // 修饰键列表
        let modifiers = ["Ctrl", "Alt", "Shift", "Meta"];
        
        let parts: Vec<&str> = shortcut.split('+').collect();
        
        // 单键
        if parts.len() == 1 {
            let key = parts[0];
            // 单字符或特殊键
            return key.len() == 1 && key.chars().next().unwrap().is_ascii_uppercase()
                || special_keys.contains(&key);
        }
        
        // 组合键
        if parts.len() >= 2 && parts.len() <= 4 {
            // 所有部分（除最后一个）都必须是修饰键
            for part in &parts[..parts.len() - 1] {
                if !modifiers.contains(part) {
                    return false;
                }
            }
            
            // 最后一个部分必须是键
            let key = parts.last().unwrap();
            return key.len() == 1 && key.chars().next().unwrap().is_ascii_uppercase()
                || special_keys.contains(key);
        }
        
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_validate_valid_config() {
        let config = AppConfig::default_config();
        assert!(ConfigValidator::validate(&config).is_ok());
    }
    
    #[test]
    fn test_validate_invalid_opacity() {
        let mut config = AppConfig::default_config();
        config.fences.default_opacity = 1.5; // 超出范围
        
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
    }
    
    #[test]
    fn test_validate_invalid_port() {
        let mut config = AppConfig::default_config();
        config.todo_api.port = 80; // 低于 1024
        
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
    }
    
    #[test]
    fn test_validate_hex_color() {
        assert!(ConfigValidator::is_valid_hex_color("#FF0000"));
        assert!(ConfigValidator::is_valid_hex_color("#FF0000FF"));
        assert!(ConfigValidator::is_valid_hex_color("FF0000"));
        assert!(!ConfigValidator::is_valid_hex_color("#FFF")); // 太短
        assert!(!ConfigValidator::is_valid_hex_color("#GGGGGG")); // 无效字符
    }
    
    #[test]
    fn test_validate_shortcut() {
        assert!(ConfigValidator::is_valid_shortcut("F5"));
        assert!(ConfigValidator::is_valid_shortcut("Delete"));
        assert!(ConfigValidator::is_valid_shortcut("Ctrl+A"));
        assert!(ConfigValidator::is_valid_shortcut("Ctrl+Shift+N"));
        assert!(ConfigValidator::is_valid_shortcut("Alt+F4"));
        
        assert!(!ConfigValidator::is_valid_shortcut(""));
        assert!(!ConfigValidator::is_valid_shortcut("Invalid+Key"));
        assert!(!ConfigValidator::is_valid_shortcut("a")); // 小写
    }
    
    #[test]
    fn test_validate_icon_size() {
        let mut config = AppConfig::default_config();
        
        // 有效尺寸
        for &size in &[32, 48, 64, 96] {
            config.icons.default_size = size;
            assert!(ConfigValidator::validate(&config).is_ok());
        }
        
        // 无效尺寸
        config.icons.default_size = 50;
        assert!(ConfigValidator::validate(&config).is_err());
    }
    
    #[test]
    fn test_validate_duplicate_shortcuts() {
        let mut config = AppConfig::default_config();
        config.shortcuts.refresh = "Ctrl+A".to_string(); // 与 select_all 重复
        
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
    }
}
