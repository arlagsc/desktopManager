//! 应用配置定义
//! 
//! 定义应用的 JSON 配置文件结构

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};
use directories::ProjectDirs;

use crate::error::{AppError, Result};
use super::{ConfigParser, ConfigValidator};

/// 应用配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    /// 配置版本
    pub version: String,
    
    /// 窗口配置
    pub window: WindowConfig,
    
    /// 栅栏配置
    pub fences: FencesConfig,
    
    /// 图标配置
    pub icons: IconsConfig,
    
    /// 文件监控配置
    pub file_watcher: FileWatcherConfig,
    
    /// 待办事项 API 配置
    pub todo_api: TodoApiConfig,
    
    /// 快捷键配置
    pub shortcuts: ShortcutsConfig,
    
    /// 归类规则（运行时规则配置）
    #[serde(default)]
    pub rules: Vec<RuleConfig>,
}

impl AppConfig {
    /// 当前配置版本
    pub const CURRENT_VERSION: &str = "1.0.0";
    
    /// 创建默认配置
    pub fn default_config() -> Self {
        Self {
            version: Self::CURRENT_VERSION.to_string(),
            window: WindowConfig::default(),
            fences: FencesConfig::default(),
            icons: IconsConfig::default(),
            file_watcher: FileWatcherConfig::default(),
            todo_api: TodoApiConfig::default(),
            shortcuts: ShortcutsConfig::default(),
            rules: Vec::new(),
        }
    }
}

/// 窗口配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowConfig {
    /// 是否透明背景
    pub transparent: bool,
    
    /// 是否点击穿透
    pub click_through: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            transparent: true,
            click_through: true,
        }
    }
}

/// 栅栏配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FencesConfig {
    /// 默认透明度 (0.0 - 1.0)
    pub default_opacity: f32,
    
    /// 悬停透明度 (0.0 - 1.0)
    pub hover_opacity: f32,
    
    /// 默认背景颜色
    pub default_background_color: String,
    
    /// 标题栏高度
    pub title_bar_height: u32,
}

impl Default for FencesConfig {
    fn default() -> Self {
        Self {
            default_opacity: 0.2,
            hover_opacity: 0.4,
            default_background_color: "#000000".to_string(),
            title_bar_height: 24,
        }
    }
}

/// 图标配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IconsConfig {
    /// 默认图标尺寸 (32, 48, 64, 96)
    pub default_size: u32,
    
    /// 文件名标签最大长度
    pub label_max_length: u32,
    
    /// 最大图标数量
    pub max_icons: u32,
}

impl Default for IconsConfig {
    fn default() -> Self {
        Self {
            default_size: 48,
            label_max_length: 255,
            max_icons: 1000,
        }
    }
}

/// 文件监控配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileWatcherConfig {
    /// 是否启用文件监控
    pub enabled: bool,
    
    /// 轮询间隔（毫秒）
    pub polling_interval_ms: u32,
    
    /// 去抖间隔（毫秒）
    pub debounce_ms: u32,
}

impl Default for FileWatcherConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            polling_interval_ms: 2000,
            debounce_ms: 200,
        }
    }
}

/// 待办事项 API 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodoApiConfig {
    /// 是否启用 API 服务
    pub enabled: bool,
    
    /// 监听端口
    pub port: u16,
    
    /// API 密钥
    pub api_key: String,
}

impl Default for TodoApiConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            port: 8080,
            api_key: String::new(),
        }
    }
}

/// 快捷键配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutsConfig {
    /// 创建栅栏快捷键
    pub create_fence: String,
    
    /// 刷新快捷键
    pub refresh: String,
    
    /// 全选快捷键
    pub select_all: String,
    
    /// 删除快捷键
    pub delete: String,
    
    /// 重命名快捷键
    pub rename: String,
    
    /// 搜索快捷键
    pub search: String,
    
    /// 自定义快捷键
    #[serde(default)]
    pub custom: HashMap<String, String>,
}

impl Default for ShortcutsConfig {
    fn default() -> Self {
        Self {
            create_fence: "Ctrl+Shift+N".to_string(),
            refresh: "F5".to_string(),
            select_all: "Ctrl+A".to_string(),
            delete: "Delete".to_string(),
            rename: "F2".to_string(),
            search: "Ctrl+F".to_string(),
            custom: HashMap::new(),
        }
    }
}

/// 归类规则配置（用于 JSON 配置文件）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleConfig {
    /// 规则 ID
    pub id: String,
    
    /// 规则名称
    pub name: String,
    
    /// 匹配条件
    pub condition: RuleCondition,
    
    /// 目标栅栏 ID
    pub target_fence: String,
    
    /// 优先级 (1-100)
    pub priority: u8,
    
    /// 是否启用
    pub enabled: bool,
}

/// 规则匹配条件
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleCondition {
    /// 条件类型: extension, wildcard, fileType
    #[serde(rename = "type")]
    pub condition_type: String,
    
    /// 条件值
    pub value: serde_json::Value,
}

/// 配置管理器
pub struct ConfigManager {
    /// 应用配置
    config: AppConfig,
    
    /// 配置文件路径
    config_path: PathBuf,
    
    /// 备份文件路径列表
    backup_paths: Vec<PathBuf>,
}

impl ConfigManager {
    /// 创建配置管理器
    pub fn new(app_handle: &AppHandle) -> Result<Self> {
        let config_path = Self::get_config_path(app_handle)?;
        
        // 确保配置目录存在
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        
        // 加载或创建配置
        let config = Self::load_or_create_config(&config_path)?;
        
        // 准备备份路径
        let backup_paths = Self::get_backup_paths(&config_path);
        
        Ok(Self {
            config,
            config_path,
            backup_paths,
        })
    }
    
    /// 获取配置文件路径
    fn get_config_path(_app_handle: &AppHandle) -> Result<PathBuf> {
        if let Some(project_dirs) = ProjectDirs::from("com", "DesktopFences", "Manager") {
            let config_dir = project_dirs.config_dir();
            Ok(config_dir.join("config.json"))
        } else {
            // 使用应用数据目录作为回退
            let data_dir = dirs::data_local_dir()
                .ok_or_else(|| AppError::Config("无法获取数据目录".to_string()))?;
            Ok(data_dir.join("DesktopFencesManager").join("config.json"))
        }
    }
    
    /// 获取备份文件路径列表
    fn get_backup_paths(config_path: &PathBuf) -> Vec<PathBuf> {
        (1..=3)
            .map(|i| config_path.with_extension(format!("json.bak{}", i)))
            .collect()
    }
    
    /// 加载或创建配置
    fn load_or_create_config(config_path: &PathBuf) -> Result<AppConfig> {
        if config_path.exists() {
            match ConfigParser::parse_file(config_path) {
                Ok(config) => {
                    tracing::info!("配置文件加载成功: {:?}", config_path);
                    Ok(config)
                }
                Err(e) => {
                    tracing::warn!("配置文件解析失败，尝试恢复备份: {}", e);
                    Ok(Self::try_restore_from_backup(config_path)
                        .unwrap_or_else(|_| {
                            tracing::warn!("备份恢复失败，使用默认配置");
                            AppConfig::default_config()
                        }))
                }
            }
        } else {
            tracing::info!("配置文件不存在，创建默认配置");
            let config = AppConfig::default_config();
            Ok(config)
        }
    }
    
    /// 尝试从备份恢复配置
    fn try_restore_from_backup(config_path: &PathBuf) -> Result<AppConfig> {
        let backup_paths = Self::get_backup_paths(config_path);
        
        for backup_path in backup_paths {
            if backup_path.exists() {
                if let Ok(config) = ConfigParser::parse_file(&backup_path) {
                    tracing::info!("从备份恢复配置: {:?}", backup_path);
                    return Ok(config);
                }
            }
        }
        
        Err(AppError::Config("所有备份文件都无法恢复".to_string()))
    }
    
    /// 获取配置
    pub fn get(&self) -> &AppConfig {
        &self.config
    }
    
    /// 获取可变配置引用
    pub fn get_mut(&mut self) -> &mut AppConfig {
        &mut self.config
    }
    
    /// 更新配置
    pub fn update(&mut self, config: AppConfig) -> Result<()> {
        // 验证配置
        ConfigValidator::validate(&config)?;
        
        self.config = config;
        Ok(())
    }
    
    /// 保存配置
    pub fn save(&self) -> Result<()> {
        // 创建备份
        self.create_backup()?;
        
        // 保存配置
        ConfigParser::save_file(&self.config_path, &self.config)?;
        
        tracing::info!("配置保存成功: {:?}", self.config_path);
        Ok(())
    }
    
    /// 创建配置备份
    fn create_backup(&self) -> Result<()> {
        // 移动现有备份文件
        for i in (2..=3).rev() {
            let src = self.config_path.with_extension(format!("json.bak{}", i));
            let dst = self.config_path.with_extension(format!("json.bak{}", i + 1));
            
            if src.exists() {
                std::fs::rename(&src, &dst)?;
            }
        }
        
        // 创建新备份
        if self.config_path.exists() {
            let backup_path = self.config_path.with_extension("json.bak1");
            std::fs::copy(&self.config_path, &backup_path)?;
        }
        
        Ok(())
    }
    
    /// 重置为默认配置
    pub fn reset_to_default(&mut self) -> Result<()> {
        self.config = AppConfig::default_config();
        self.save()
    }
    
    /// 获取配置文件路径
    pub fn config_path(&self) -> &PathBuf {
        &self.config_path
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_default_config() {
        let config = AppConfig::default_config();
        assert_eq!(config.version, AppConfig::CURRENT_VERSION);
        assert!(config.window.transparent);
        assert_eq!(config.icons.default_size, 48);
    }
    
    #[test]
    fn test_config_serialization() {
        let config = AppConfig::default_config();
        let json = serde_json::to_string_pretty(&config).unwrap();
        
        let parsed: AppConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(config.version, parsed.version);
        assert_eq!(config.icons.default_size, parsed.icons.default_size);
    }
    
    #[test]
    fn test_shortcuts_default() {
        let shortcuts = ShortcutsConfig::default();
        assert_eq!(shortcuts.create_fence, "Ctrl+Shift+N");
        assert_eq!(shortcuts.refresh, "F5");
    }
}
