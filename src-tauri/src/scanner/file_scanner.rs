//! 文件系统扫描器
//!
//! 扫描桌面目录，提取文件元数据，支持最大文件数量限制
//! 
//! **验证: 需求 4.1, 4.7**

use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::io;
use thiserror::Error;

use crate::models::{FileInfo, FileType, IconType};

/// 最大文件数量限制
pub const MAX_FILES: usize = 1000;

/// 扫描错误类型
#[derive(Debug, Error)]
pub enum ScanError {
    /// 路径不存在
    #[error("路径不存在: {0}")]
    PathNotFound(PathBuf),
    
    /// 路径不是目录
    #[error("路径不是目录: {0}")]
    NotADirectory(PathBuf),
    
    /// IO 错误
    #[error("IO 错误: {0}")]
    IoError(#[from] io::Error),
    
    /// 权限错误
    #[error("权限不足，无法访问: {0}")]
    PermissionDenied(PathBuf),
}

/// 扫描结果
#[derive(Debug, Clone)]
pub struct ScanResult {
    /// 扫描到的文件列表
    pub files: Vec<FileInfo>,
    
    /// 是否达到最大文件数量限制
    pub truncated: bool,
    
    /// 实际文件总数（可能超过 MAX_FILES）
    pub total_count: usize,
}

impl ScanResult {
    /// 创建新的扫描结果
    pub fn new(files: Vec<FileInfo>, truncated: bool, total_count: usize) -> Self {
        Self {
            files,
            truncated,
            total_count,
        }
    }
    
    /// 创建空的结果
    pub fn empty() -> Self {
        Self {
            files: Vec::new(),
            truncated: false,
            total_count: 0,
        }
    }
}

/// 扫描配置
#[derive(Debug, Clone)]
pub struct ScanConfig {
    /// 最大扫描文件数量
    pub max_files: usize,
    
    /// 是否包含隐藏文件
    pub include_hidden: bool,
    
    /// 是否包含系统文件
    pub include_system: bool,
}

impl Default for ScanConfig {
    fn default() -> Self {
        Self {
            max_files: MAX_FILES,
            include_hidden: false,
            include_system: false,
        }
    }
}

impl ScanConfig {
    /// 创建新的扫描配置
    pub fn new(max_files: usize) -> Self {
        Self {
            max_files,
            ..Default::default()
        }
    }
}

/// 文件系统扫描器
pub struct FileSystemScanner {
    /// 扫描配置
    config: ScanConfig,
}

impl FileSystemScanner {
    /// 创建新的扫描器（使用默认配置）
    pub fn new() -> Self {
        Self {
            config: ScanConfig::default(),
        }
    }
    
    /// 创建带配置的扫描器
    pub fn with_config(config: ScanConfig) -> Self {
        Self { config }
    }
    
    /// 扫描指定目录
    /// 
    /// 返回扫描结果，包含文件列表和是否截断的信息
    /// 
    /// **验证: 需求 4.1** - 扫描桌面目录并渲染最多 1000 个文件和文件夹图标
    /// **验证: 需求 4.7** - 如果桌面目录文件数量超过 1000 个，仅渲染前 1000 个文件并在日志中记录警告
    pub fn scan_directory<P: AsRef<Path>>(&self, path: P) -> Result<ScanResult, ScanError> {
        let path = path.as_ref();
        
        // 验证路径存在且是目录
        if !path.exists() {
            return Err(ScanError::PathNotFound(path.to_path_buf()));
        }
        
        if !path.is_dir() {
            return Err(ScanError::NotADirectory(path.to_path_buf()));
        }
        
        let mut files = Vec::with_capacity(self.config.max_files.min(1000));
        let mut total_count = 0;
        let mut truncated = false;
        
        // 读取目录
        let entries = match std::fs::read_dir(path) {
            Ok(entries) => entries,
            Err(e) => {
                if e.kind() == io::ErrorKind::PermissionDenied {
                    return Err(ScanError::PermissionDenied(path.to_path_buf()));
                }
                return Err(ScanError::IoError(e));
            }
        };
        
        for entry in entries {
            // 检查是否达到最大数量限制
            if files.len() >= self.config.max_files {
                truncated = true;
                // 继续计数以获取总数
                total_count += 1;
                continue;
            }
            
            match entry {
                Ok(entry) => {
                    // 跳过隐藏文件（如果配置要求）
                    if !self.config.include_hidden {
                        if let Ok(name) = entry.file_name().into_string() {
                            if name.starts_with('.') {
                                continue;
                            }
                        }
                    }
                    
                    // 提取文件信息
                    match self.extract_file_info(&entry) {
                        Some(info) => {
                            files.push(info);
                            total_count += 1;
                        }
                        None => {
                            // 跳过无法访问的文件
                            continue;
                        }
                    }
                }
                Err(e) => {
                    // 记录错误但继续扫描
                    tracing::warn!("读取目录项失败: {}", e);
                    continue;
                }
            }
        }
        
        // 如果截断，记录警告日志
        if truncated {
            tracing::warn!(
                "桌面目录文件数量超过 {} 个，仅渲染前 {} 个文件",
                self.config.max_files,
                self.config.max_files
            );
        }
        
        Ok(ScanResult::new(files, truncated, total_count))
    }
    
    /// 从目录项提取文件信息
    fn extract_file_info(&self, entry: &std::fs::DirEntry) -> Option<FileInfo> {
        let path = entry.path();
        
        // 获取文件名
        let name = entry.file_name()
            .to_string_lossy()
            .to_string();
        
        // 获取元数据
        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(e) => {
                tracing::debug!("获取文件元数据失败 {}: {}", path.display(), e);
                return None;
            }
        };
        
        // 获取扩展名
        let extension = path
            .extension()
            .map(|ext| ext.to_string_lossy().to_lowercase());
        
        // 判断文件类型
        let icon_type = if metadata.is_dir() {
            IconType::Folder
        } else if extension.as_ref().map(|e| e == "lnk").unwrap_or(false) {
            IconType::Shortcut
        } else {
            IconType::File
        };
        
        // 获取文件大小
        let size = metadata.len();
        
        // 获取修改时间
        let modified_time = metadata.modified()
            .unwrap_or_else(|_| SystemTime::now());
        
        // 获取创建时间（如果可用）
        let created_time = metadata.created()
            .unwrap_or_else(|_| SystemTime::now());
        
        // 判断是否为快捷方式
        let is_shortcut = extension.as_ref()
            .map(|e| e == "lnk")
            .unwrap_or(false);
        
        // 判断文件类型分类
        let file_type = if metadata.is_dir() {
            FileType::Other
        } else if let Some(ref ext) = extension {
            FileType::from_extension(ext)
        } else {
            FileType::Other
        };
        
        Some(FileInfo {
            path,
            name,
            extension,
            size,
            modified_time,
            created_time,
            is_directory: metadata.is_dir(),
            is_shortcut,
            icon_type,
            file_type,
        })
    }
    
    /// 获取桌面目录路径
    /// 
    /// 跨平台获取用户桌面目录路径
    pub fn get_desktop_path() -> Option<PathBuf> {
        dirs::desktop_dir()
    }
    
    /// 扫描桌面目录
    /// 
    /// 便捷方法，自动获取桌面路径并扫描
    pub fn scan_desktop(&self) -> Result<ScanResult, ScanError> {
        let desktop_path = Self::get_desktop_path()
            .ok_or_else(|| ScanError::PathNotFound(PathBuf::from("无法获取桌面目录路径")))?;
        
        self.scan_directory(desktop_path)
    }
}

impl Default for FileSystemScanner {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use tempfile::tempdir;
    
    #[test]
    fn test_scan_empty_directory() {
        let dir = tempdir().unwrap();
        let scanner = FileSystemScanner::new();
        let result = scanner.scan_directory(dir.path()).unwrap();
        
        assert_eq!(result.files.len(), 0);
        assert!(!result.truncated);
        assert_eq!(result.total_count, 0);
    }
    
    #[test]
    fn test_scan_directory_with_files() {
        let dir = tempdir().unwrap();
        
        // 创建一些测试文件
        File::create(dir.path().join("file1.txt")).unwrap();
        File::create(dir.path().join("file2.pdf")).unwrap();
        fs::create_dir(dir.path().join("folder1")).unwrap();
        
        let scanner = FileSystemScanner::new();
        let result = scanner.scan_directory(dir.path()).unwrap();
        
        assert_eq!(result.files.len(), 3);
        assert!(!result.truncated);
        assert_eq!(result.total_count, 3);
        
        // 验证文件类型识别
        let file_names: Vec<&str> = result.files.iter()
            .map(|f| f.name.as_str())
            .collect();
        assert!(file_names.contains(&"file1.txt"));
        assert!(file_names.contains(&"file2.pdf"));
        assert!(file_names.contains(&"folder1"));
    }
    
    #[test]
    fn test_max_files_limit() {
        let dir = tempdir().unwrap();
        
        // 创建超过限制数量的文件
        let config = ScanConfig::new(10);
        let scanner = FileSystemScanner::with_config(config);
        
        for i in 0..15 {
            File::create(dir.path().join(format!("file{}.txt", i))).unwrap();
        }
        
        let result = scanner.scan_directory(dir.path()).unwrap();
        
        assert_eq!(result.files.len(), 10);
        assert!(result.truncated);
        assert_eq!(result.total_count, 15);
    }
    
    #[test]
    fn test_default_max_files() {
        // 验证默认最大文件数量为 1000
        let config = ScanConfig::default();
        assert_eq!(config.max_files, MAX_FILES);
        assert_eq!(MAX_FILES, 1000);
    }
    
    #[test]
    fn test_scan_nonexistent_directory() {
        let scanner = FileSystemScanner::new();
        let result = scanner.scan_directory("/nonexistent/path");
        
        assert!(result.is_err());
        match result.unwrap_err() {
            ScanError::PathNotFound(_) => (),
            _ => panic!("期望 PathNotFound 错误"),
        }
    }
    
    #[test]
    fn test_file_type_detection() {
        let dir = tempdir().unwrap();
        
        // 创建不同类型的文件
        File::create(dir.path().join("document.pdf")).unwrap();
        File::create(dir.path().join("image.png")).unwrap();
        File::create(dir.path().join("video.mp4")).unwrap();
        File::create(dir.path().join("audio.mp3")).unwrap();
        File::create(dir.path().join("archive.zip")).unwrap();
        File::create(dir.path().join("code.rs")).unwrap();
        File::create(dir.path().join("executable.exe")).unwrap();
        File::create(dir.path().join("shortcut.lnk")).unwrap();
        
        let scanner = FileSystemScanner::new();
        let result = scanner.scan_directory(dir.path()).unwrap();
        
        // 验证文件类型识别
        for file in &result.files {
            match file.name.as_str() {
                "document.pdf" => assert_eq!(file.file_type, FileType::Document),
                "image.png" => assert_eq!(file.file_type, FileType::Image),
                "video.mp4" => assert_eq!(file.file_type, FileType::Video),
                "audio.mp3" => assert_eq!(file.file_type, FileType::Audio),
                "archive.zip" => assert_eq!(file.file_type, FileType::Archive),
                "code.rs" => assert_eq!(file.file_type, FileType::Code),
                "executable.exe" => assert_eq!(file.file_type, FileType::Executable),
                "shortcut.lnk" => {
                    assert_eq!(file.icon_type, IconType::Shortcut);
                    assert!(file.is_shortcut);
                }
                _ => {}
            }
        }
    }
    
    #[test]
    fn test_folder_detection() {
        let dir = tempdir().unwrap();
        
        // 创建文件夹
        fs::create_dir(dir.path().join("my_folder")).unwrap();
        
        let scanner = FileSystemScanner::new();
        let result = scanner.scan_directory(dir.path()).unwrap();
        
        assert_eq!(result.files.len(), 1);
        let folder = &result.files[0];
        assert!(folder.is_directory);
        assert_eq!(folder.icon_type, IconType::Folder);
    }
    
    #[test]
    fn test_hidden_files_excluded() {
        let dir = tempdir().unwrap();
        
        // 创建普通文件和隐藏文件
        File::create(dir.path().join("visible.txt")).unwrap();
        File::create(dir.path().join(".hidden")).unwrap();
        
        let scanner = FileSystemScanner::new();
        let result = scanner.scan_directory(dir.path()).unwrap();
        
        // 默认不包含隐藏文件
        assert_eq!(result.files.len(), 1);
        assert_eq!(result.files[0].name, "visible.txt");
    }
    
    #[test]
    fn test_hidden_files_included() {
        let dir = tempdir().unwrap();
        
        // 创建普通文件和隐藏文件
        File::create(dir.path().join("visible.txt")).unwrap();
        File::create(dir.path().join(".hidden")).unwrap();
        
        let config = ScanConfig {
            max_files: MAX_FILES,
            include_hidden: true,
            include_system: false,
        };
        let scanner = FileSystemScanner::with_config(config);
        let result = scanner.scan_directory(dir.path()).unwrap();
        
        // 包含隐藏文件
        assert_eq!(result.files.len(), 2);
    }
    
    #[test]
    fn test_file_metadata_extraction() {
        let dir = tempdir().unwrap();
        
        // 创建测试文件并写入内容
        let file_path = dir.path().join("test.txt");
        use std::io::Write;
        let mut file = File::create(&file_path).unwrap();
        file.write_all(b"Hello, World!").unwrap();
        file.flush().unwrap(); // 确保数据写入磁盘
        drop(file); // 关闭文件
        
        let scanner = FileSystemScanner::new();
        let result = scanner.scan_directory(dir.path()).unwrap();
        
        assert_eq!(result.files.len(), 1);
        let file_info = &result.files[0];
        
        assert_eq!(file_info.name, "test.txt");
        assert_eq!(file_info.extension, Some("txt".to_string()));
        assert_eq!(file_info.size, 13); // "Hello, World!" 长度为 13
        assert!(!file_info.is_directory);
        assert!(!file_info.is_shortcut);
    }
}
