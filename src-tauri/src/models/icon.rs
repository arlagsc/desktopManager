//! 图标数据模型
//! 
//! 定义桌面图标相关的数据结构

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use super::{Id, Position, IconSize, generate_id, FileType};

/// 图标 ID 类型
pub type IconId = Id;

/// 桌面图标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopIcon {
    /// 唯一标识符
    pub id: IconId,
    
    /// 文件路径
    pub path: PathBuf,
    
    /// 显示名称
    pub name: String,
    
    /// 图标类型
    #[serde(default)]
    pub icon_type: IconType,
    
    /// 位置
    pub position: Position,
    
    /// 图标尺寸
    #[serde(default)]
    pub size: IconSize,
    
    /// 是否选中
    #[serde(default)]
    pub is_selected: bool,
    
    /// 是否是快捷方式
    #[serde(default)]
    pub is_shortcut: bool,
}

impl DesktopIcon {
    /// 创建新图标
    pub fn new(path: PathBuf, name: String, position: Position) -> Self {
        let is_shortcut = path.extension()
            .map(|ext| ext.eq_ignore_ascii_case("lnk"))
            .unwrap_or(false);
        
        Self {
            id: generate_id(),
            path,
            name,
            icon_type: IconType::File,
            position,
            size: IconSize::default(),
            is_selected: false,
            is_shortcut,
        }
    }
    
    /// 获取文件扩展名
    pub fn extension(&self) -> Option<String> {
        self.path
            .extension()
            .map(|ext| ext.to_string_lossy().to_lowercase())
    }
}

/// 图标类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum IconType {
    /// 文件
    #[default]
    File,
    
    /// 文件夹
    Folder,
    
    /// 快捷方式
    Shortcut,
    
    /// 系统图标（回收站、此电脑等）
    System,
}

/// 图标位置记录（用于持久化）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IconPosition {
    /// 唯一标识符
    pub id: Id,
    
    /// 文件路径
    pub file_path: String,
    
    /// 所属栅栏 ID
    #[serde(default)]
    pub fence_id: Option<Id>,
    
    /// 位置
    pub position: Position,
}

impl IconPosition {
    /// 创建新图标位置
    pub fn new(file_path: String, position: Position) -> Self {
        Self {
            id: generate_id(),
            file_path,
            fence_id: None,
            position,
        }
    }
    
    /// 创建带栅栏 ID 的图标位置
    pub fn with_fence(file_path: String, position: Position, fence_id: Id) -> Self {
        Self {
            id: generate_id(),
            file_path,
            fence_id: Some(fence_id),
            position,
        }
    }
}

/// 文件信息
#[derive(Debug, Clone)]
pub struct FileInfo {
    /// 文件路径
    pub path: PathBuf,
    
    /// 文件名
    pub name: String,
    
    /// 扩展名
    pub extension: Option<String>,
    
    /// 文件大小（字节）
    pub size: u64,
    
    /// 修改时间
    pub modified_time: std::time::SystemTime,
    
    /// 创建时间
    pub created_time: std::time::SystemTime,
    
    /// 是否是目录
    pub is_directory: bool,
    
    /// 是否是快捷方式
    pub is_shortcut: bool,
    
    /// 图标类型
    pub icon_type: IconType,
    
    /// 文件类型分类
    pub file_type: FileType,
}

impl FileInfo {
    /// 从路径创建文件信息
    pub fn from_path(path: &PathBuf) -> std::io::Result<Self> {
        let metadata = std::fs::metadata(path)?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        
        let extension = path
            .extension()
            .map(|ext| ext.to_string_lossy().to_lowercase());
        
        let is_shortcut = extension
            .as_ref()
            .map(|ext| ext == "lnk")
            .unwrap_or(false);
        
        let is_directory = metadata.is_dir();
        
        // 判断图标类型
        let icon_type = if is_directory {
            IconType::Folder
        } else if is_shortcut {
            IconType::Shortcut
        } else {
            IconType::File
        };
        
        // 判断文件类型分类
        let file_type = if is_directory {
            FileType::Other
        } else if let Some(ref ext) = extension {
            FileType::from_extension(ext)
        } else {
            FileType::Other
        };
        
        // 获取创建时间（如果可用，否则使用当前时间）
        let created_time = metadata.created()
            .unwrap_or_else(|_| std::time::SystemTime::now());
        
        Ok(Self {
            path: path.clone(),
            name,
            extension,
            size: metadata.len(),
            modified_time: metadata.modified()?,
            created_time,
            is_directory,
            is_shortcut,
            icon_type,
            file_type,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::FileTypeRegistry;
    use crate::models::common::FileTypeMapping;
    
    #[test]
    fn test_desktop_icon_creation() {
        let icon = DesktopIcon::new(
            PathBuf::from("/path/to/file.txt"),
            "file.txt".to_string(),
            Position::new(100, 100),
        );
        
        assert!(!icon.id.is_empty());
        assert_eq!(icon.name, "file.txt");
        assert!(!icon.is_shortcut);
    }
    
    #[test]
    fn test_shortcut_detection() {
        let icon = DesktopIcon::new(
            PathBuf::from("/path/to/shortcut.lnk"),
            "shortcut.lnk".to_string(),
            Position::new(100, 100),
        );
        
        assert!(icon.is_shortcut);
    }
    
    #[test]
    fn test_file_type_detection() {
        assert_eq!(FileType::from_extension("doc"), FileType::Document);
        assert_eq!(FileType::from_extension("pdf"), FileType::Document);
        assert_eq!(FileType::from_extension("jpg"), FileType::Image);
        assert_eq!(FileType::from_extension("png"), FileType::Image);
        assert_eq!(FileType::from_extension("mp4"), FileType::Video);
        assert_eq!(FileType::from_extension("mp3"), FileType::Audio);
        assert_eq!(FileType::from_extension("zip"), FileType::Archive);
        assert_eq!(FileType::from_extension("py"), FileType::Code);
        assert_eq!(FileType::from_extension("exe"), FileType::Executable);
        assert_eq!(FileType::from_extension("unknown"), FileType::Other);
    }
    
    #[test]
    fn test_file_type_case_insensitive() {
        assert_eq!(FileType::from_extension("DOC"), FileType::Document);
        assert_eq!(FileType::from_extension("JPG"), FileType::Image);
        assert_eq!(FileType::from_extension("MP4"), FileType::Video);
    }
    
    // ========== 新增测试：验证需求 15.1 - 100+ 扩展名支持 ==========
    
    #[test]
    fn test_file_type_mappings_count() {
        // 验证默认映射至少有 100 种扩展名
        let mappings = FileTypeRegistry::get_default_mappings();
        assert!(mappings.len() >= 100, 
            "默认映射应该至少有 100 种扩展名，当前有 {}", mappings.len());
    }
    
    #[test]
    fn test_document_extensions() {
        // 测试文档类型扩展名
        let doc_extensions = vec![
            "doc", "docx", "pdf", "txt", "rtf", "odt", "xls", "xlsx", 
            "ppt", "pptx", "md", "csv", "epub", "mobi",
        ];
        for ext in doc_extensions {
            assert_eq!(FileType::from_extension(ext), FileType::Document,
                "扩展名 '{}' 应该被识别为文档类型", ext);
        }
    }
    
    #[test]
    fn test_image_extensions() {
        // 测试图片类型扩展名
        let img_extensions = vec![
            "jpg", "jpeg", "png", "gif", "bmp", "svg", "webp", "ico", 
            "tiff", "psd", "heic", "avif",
        ];
        for ext in img_extensions {
            assert_eq!(FileType::from_extension(ext), FileType::Image,
                "扩展名 '{}' 应该被识别为图片类型", ext);
        }
    }
    
    #[test]
    fn test_video_extensions() {
        // 测试视频类型扩展名
        let video_extensions = vec![
            "mp4", "avi", "mkv", "mov", "wmv", "flv", "webm", "m4v", 
            "mpeg", "m2ts", "3gp", "ogv", "rmvb",
        ];
        for ext in video_extensions {
            assert_eq!(FileType::from_extension(ext), FileType::Video,
                "扩展名 '{}' 应该被识别为视频类型", ext);
        }
    }
    
    #[test]
    fn test_audio_extensions() {
        // 测试音频类型扩展名
        let audio_extensions = vec![
            "mp3", "wav", "flac", "aac", "ogg", "wma", "m4a", "opus",
            "aiff", "ape", "mid", "ac3",
        ];
        for ext in audio_extensions {
            assert_eq!(FileType::from_extension(ext), FileType::Audio,
                "扩展名 '{}' 应该被识别为音频类型", ext);
        }
    }
    
    #[test]
    fn test_archive_extensions() {
        // 测试压缩包类型扩展名
        let archive_extensions = vec![
            "zip", "rar", "7z", "tar", "gz", "bz2", "xz", "lzma", 
            "arj", "cab", "iso", "img",
        ];
        for ext in archive_extensions {
            assert_eq!(FileType::from_extension(ext), FileType::Archive,
                "扩展名 '{}' 应该被识别为压缩包类型", ext);
        }
    }
    
    #[test]
    fn test_code_extensions() {
        // 测试代码类型扩展名
        // 注意：某些扩展名（如 ts、sh）可能在多个类别中有歧义，这里选择明确的扩展名
        let code_extensions = vec![
            "py", "js", "jsx", "tsx", "cpp", "c", "h", "java", 
            "go", "rs", "rb", "php", "cs", "swift", "kt", "vue", "svelte",
            "html", "css", "scss", "lua", "sql",
        ];
        for ext in code_extensions {
            assert_eq!(FileType::from_extension(ext), FileType::Code,
                "扩展名 '{}' 应该被识别为代码类型", ext);
        }
    }
    
    #[test]
    fn test_executable_extensions() {
        // 测试可执行文件类型扩展名
        let exe_extensions = vec![
            "exe", "msi", "app", "dmg", "deb", 
            "rpm", "apk", "flatpak", "snap",
        ];
        for ext in exe_extensions {
            assert_eq!(FileType::from_extension(ext), FileType::Executable,
                "扩展名 '{}' 应该被识别为可执行文件类型", ext);
        }
    }
    
    #[test]
    fn test_ambiguous_extensions() {
        // 测试有歧义的扩展名
        // ts 在当前实现中被识别为代码类型（TypeScript）
        assert_eq!(FileType::from_extension("ts"), FileType::Code,
            "ts 扩展名在当前实现中被识别为代码类型（TypeScript）");
        
        // sh 在当前实现中被识别为代码类型（shell 脚本）
        assert_eq!(FileType::from_extension("sh"), FileType::Code,
            "sh 扩展名在当前实现中被识别为代码类型（shell 脚本）");
        
        // bat 在当前实现中被识别为代码类型（批处理脚本）
        assert_eq!(FileType::from_extension("bat"), FileType::Code,
            "bat 扩展名在当前实现中被识别为代码类型（批处理脚本）");
    }
    
    // ========== 新增测试：验证需求 15.5 - 扩展名格式验证 ==========
    
    #[test]
    fn test_valid_extension_format() {
        // 有效扩展名
        assert!(FileTypeMapping::is_valid_extension("doc"));
        assert!(FileTypeMapping::is_valid_extension("docx"));
        assert!(FileTypeMapping::is_valid_extension("a"));
        assert!(FileTypeMapping::is_valid_extension("abc123"));
        assert!(FileTypeMapping::is_valid_extension("ABC"));
    }
    
    #[test]
    fn test_invalid_extension_format() {
        // 无效扩展名
        assert!(!FileTypeMapping::is_valid_extension(""));  // 空字符串
        assert!(!FileTypeMapping::is_valid_extension("doc.pdf"));  // 包含点
        assert!(!FileTypeMapping::is_valid_extension("doc-pdf"));  // 包含连字符
        assert!(!FileTypeMapping::is_valid_extension("doc_pdf"));  // 包含下划线
        assert!(!FileTypeMapping::is_valid_extension(&"a".repeat(21)));  // 超过 20 字符
    }
    
    // ========== 新增测试：验证需求 15.4 - 自定义类型映射 ==========
    
    #[test]
    fn test_file_type_registry_basic() {
        let registry = FileTypeRegistry::new();
        
        // 默认映射
        assert_eq!(registry.get_file_type("doc"), FileType::Document);
        assert_eq!(registry.get_file_type("jpg"), FileType::Image);
        assert_eq!(registry.get_file_type("unknown"), FileType::Other);
    }
    
    #[test]
    fn test_custom_mapping_override() {
        let mut registry = FileTypeRegistry::new();
        
        // 默认情况下 doc 是文档类型
        assert_eq!(registry.get_file_type("doc"), FileType::Document);
        
        // 添加自定义映射，将 doc 映射到代码类型
        let mapping = FileTypeMapping::new("doc".to_string(), FileType::Code);
        let result = registry.add_custom_mapping(mapping);
        assert!(result.is_ok());
        
        // 现在 doc 应该是代码类型
        assert_eq!(registry.get_file_type("doc"), FileType::Code);
        
        // 其他扩展名不受影响
        assert_eq!(registry.get_file_type("docx"), FileType::Document);
    }
    
    #[test]
    fn test_custom_mapping_case_insensitive() {
        let mut registry = FileTypeRegistry::new();
        
        // 添加小写的自定义映射
        let mapping = FileTypeMapping::new("doc".to_string(), FileType::Code);
        registry.add_custom_mapping(mapping).unwrap();
        
        // 大写扩展名也应该匹配
        assert_eq!(registry.get_file_type("DOC"), FileType::Code);
        assert_eq!(registry.get_file_type("Doc"), FileType::Code);
    }
    
    #[test]
    fn test_custom_mapping_invalid_extension() {
        let mut registry = FileTypeRegistry::new();
        
        // 无效扩展名应该返回错误
        let mapping = FileTypeMapping::new("".to_string(), FileType::Document);
        let result = registry.add_custom_mapping(mapping);
        assert!(result.is_err());
        
        let mapping = FileTypeMapping::new("doc.pdf".to_string(), FileType::Document);
        let result = registry.add_custom_mapping(mapping);
        assert!(result.is_err());
    }
    
    #[test]
    fn test_remove_custom_mapping() {
        let mut registry = FileTypeRegistry::new();
        
        // 添加自定义映射
        let mapping = FileTypeMapping::new("custom".to_string(), FileType::Code);
        registry.add_custom_mapping(mapping).unwrap();
        assert_eq!(registry.get_file_type("custom"), FileType::Code);
        
        // 移除映射
        let removed = registry.remove_custom_mapping("custom");
        assert_eq!(removed, Some(FileType::Code));
        
        // 移除后应该返回 Other
        assert_eq!(registry.get_file_type("custom"), FileType::Other);
    }
    
    #[test]
    fn test_get_custom_mappings() {
        let mut registry = FileTypeRegistry::new();
        
        // 初始映射数量
        let initial_count = registry.get_custom_mappings().len();
        
        // 添加两个自定义映射
        registry.add_custom_mapping(
            FileTypeMapping::new("abc".to_string(), FileType::Code)
        ).unwrap();
        registry.add_custom_mapping(
            FileTypeMapping::new("xyz".to_string(), FileType::Document)
        ).unwrap();
        
        let custom = registry.get_custom_mappings();
        assert_eq!(custom.len(), initial_count + 2);
        
        // 清除所有映射并重新加载默认
        registry.clear_custom_mappings();
        // 清除后会恢复默认映射
        assert!(registry.get_custom_mappings().len() >= 100);
    }
    
    #[test]
    fn test_registry_with_custom_mappings() {
        let mappings = vec![
            FileTypeMapping::new("abc".to_string(), FileType::Code),
            FileTypeMapping::new("xyz".to_string(), FileType::Document),
        ];
        
        let registry = FileTypeRegistry::with_custom_mappings(mappings);
        
        assert_eq!(registry.get_file_type("abc"), FileType::Code);
        assert_eq!(registry.get_file_type("xyz"), FileType::Document);
        // 验证自定义映射已添加（总数应该大于默认映射数量）
        assert!(registry.get_custom_mappings().len() >= 100);
    }
}
