// 通用数据类型定义
// 包含位置、尺寸、颜色等基础类型

use serde::{Deserialize, Serialize};
use std::fmt;

/// 唯一标识符类型
pub type Id = String;

/// 生成新的唯一标识符
pub fn generate_id() -> Id {
    uuid::Uuid::new_v4().to_string()
}

/// 位置坐标
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Position {
    /// X 坐标
    pub x: i32,
    /// Y 坐标
    pub y: i32,
}

impl Position {
    /// 创建新位置
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// 原点位置
    pub fn origin() -> Self {
        Self { x: 0, y: 0 }
    }

    /// 计算两点之间的距离
    pub fn distance_to(&self, other: &Position) -> f64 {
        let dx = (self.x - other.x) as f64;
        let dy = (self.y - other.y) as f64;
        (dx * dx + dy * dy).sqrt()
    }

    /// 检查点是否在指定矩形范围内
    pub fn is_in_rect(&self, rect: &Rect) -> bool {
        self.x >= rect.x
            && self.x <= rect.x + rect.width as i32
            && self.y >= rect.y
            && self.y <= rect.y + rect.height as i32
    }
}

/// 矩形区域（位置 + 尺寸）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    /// X 坐标
    pub x: i32,
    /// Y 坐标
    pub y: i32,
    /// 宽度
    pub width: u32,
    /// 高度
    pub height: u32,
}

impl Rect {
    /// 创建新矩形
    pub fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// 从位置和尺寸创建
    pub fn from_position_size(position: Position, width: u32, height: u32) -> Self {
        Self {
            x: position.x,
            y: position.y,
            width,
            height,
        }
    }

    /// 获取左上角位置
    pub fn position(&self) -> Position {
        Position::new(self.x, self.y)
    }

    /// 获取右下角位置
    pub fn bottom_right(&self) -> Position {
        Position::new(
            self.x + self.width as i32,
            self.y + self.height as i32,
        )
    }

    /// 获取中心点
    pub fn center(&self) -> Position {
        Position::new(
            self.x + (self.width / 2) as i32,
            self.y + (self.height / 2) as i32,
        )
    }

    /// 检查点是否在矩形内
    pub fn contains_point(&self, point: &Position) -> bool {
        point.is_in_rect(self)
    }

    /// 检查是否与另一个矩形相交
    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.x + other.width as i32
            && self.x + self.width as i32 > other.x
            && self.y < other.y + other.height as i32
            && self.y + self.height as i32 > other.y
    }

    /// 获取两个矩形的交集
    pub fn intersection(&self, other: &Rect) -> Option<Rect> {
        if !self.intersects(other) {
            return None;
        }

        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let right = (self.x + self.width as i32).min(other.x + other.width as i32);
        let bottom = (self.y + self.height as i32).min(other.y + other.height as i32);

        Some(Rect::new(x, y, (right - x) as u32, (bottom - y) as u32))
    }
}

/// RGBA 颜色
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Color {
    /// 红色分量 (0-255)
    pub r: u8,
    /// 绿色分量 (0-255)
    pub g: u8,
    /// 蓝色分量 (0-255)
    pub b: u8,
    /// Alpha 透明度 (0-255, 0 表示完全透明)
    pub a: u8,
}

impl Color {
    /// 创建新颜色
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// 从 RGB 创建不透明颜色
    pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// 从十六进制字符串创建颜色
    /// 支持格式: "#RRGGBB", "#RRGGBBAA", "RRGGBB", "RRGGBBAA"
    pub fn from_hex(hex: &str) -> Option<Self> {
        let hex = hex.trim_start_matches('#');
        
        match hex.len() {
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                Some(Self::from_rgb(r, g, b))
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
                Some(Self::new(r, g, b, a))
            }
            _ => None,
        }
    }

    /// 转换为十六进制字符串
    pub fn to_hex(&self) -> String {
        if self.a == 255 {
            format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
        } else {
            format!("#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a)
        }
    }

    /// 获取透明度 (0.0 - 1.0)
    pub fn opacity(&self) -> f32 {
        self.a as f32 / 255.0
    }

    /// 设置透明度 (0.0 - 1.0)
    pub fn with_opacity(mut self, opacity: f32) -> Self {
        self.a = (opacity * 255.0).round() as u8;
        self
    }

    /// 黑色
    pub fn black() -> Self {
        Self::from_rgb(0, 0, 0)
    }

    /// 白色
    pub fn white() -> Self {
        Self::from_rgb(255, 255, 255)
    }

    /// 透明
    pub fn transparent() -> Self {
        Self::new(0, 0, 0, 0)
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_hex())
    }
}

/// 图标尺寸
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IconSize {
    /// 32 像素
    Small,
    /// 48 像素（默认）
    Medium,
    /// 64 像素
    Large,
    /// 96 像素
    ExtraLarge,
}

impl IconSize {
    /// 获取像素尺寸
    pub fn pixels(&self) -> u32 {
        match self {
            IconSize::Small => 32,
            IconSize::Medium => 48,
            IconSize::Large => 64,
            IconSize::ExtraLarge => 96,
        }
    }

    /// 从像素值获取尺寸枚举
    pub fn from_pixels(pixels: u32) -> Self {
        match pixels {
            0..=39 => IconSize::Small,
            40..=55 => IconSize::Medium,
            56..=79 => IconSize::Large,
            _ => IconSize::ExtraLarge,
        }
    }
}

impl Default for IconSize {
    fn default() -> Self {
        IconSize::Medium
    }
}

/// 显示器信息
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MonitorInfo {
    /// 显示器 ID
    pub id: u32,
    /// 显示器名称
    pub name: String,
    /// 显示器边界
    pub bounds: Rect,
    /// 工作区域（排除任务栏等）
    pub work_area: Rect,
    /// 是否为主显示器
    pub is_primary: bool,
    /// 缩放比例 (DPI)
    pub scale_factor: f32,
}

/// 排序规则
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortRule {
    /// 按名称排序
    NameAsc,
    /// 按名称降序
    NameDesc,
    /// 按类型排序
    TypeAsc,
    /// 按类型降序
    TypeDesc,
    /// 按大小排序
    SizeAsc,
    /// 按大小降序
    SizeDesc,
    /// 按修改时间排序
    ModifiedAsc,
    /// 按修改时间降序
    ModifiedDesc,
}

impl Default for SortRule {
    fn default() -> Self {
        SortRule::NameAsc
    }
}

/// 文件类型分类
/// 
/// 用于自动归类规则中的文件类型匹配
/// 
/// **验证: 需求 15.2**
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileType {
    /// 文档类型 (.doc, .docx, .pdf, .txt 等)
    Document,
    /// 图片类型 (.jpg, .png, .gif 等)
    Image,
    /// 视频类型 (.mp4, .avi, .mov 等)
    Video,
    /// 音频类型 (.mp3, .wav, .flac 等)
    Audio,
    /// 压缩包类型 (.zip, .rar, .7z 等)
    Archive,
    /// 代码类型 (.py, .js, .cpp 等)
    Code,
    /// 可执行文件类型 (.exe, .msi 等)
    Executable,
    /// 其他类型
    Other,
}

impl Default for FileType {
    fn default() -> Self {
        FileType::Other
    }
}

impl FileType {
    /// 根据扩展名判断文件类型
    /// 
    /// 支持超过 100 种常见文件扩展名的识别。
    /// 遇到未知扩展名时返回 `FileType::Other`。
    /// 
    /// **验证: 需求 15.1-15.3**
    pub fn from_extension(extension: &str) -> Self {
        FileTypeRegistry::new().get_file_type(extension)
    }
}

impl fmt::Display for FileType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileType::Document => write!(f, "文档"),
            FileType::Image => write!(f, "图片"),
            FileType::Video => write!(f, "视频"),
            FileType::Audio => write!(f, "音频"),
            FileType::Archive => write!(f, "压缩包"),
            FileType::Code => write!(f, "代码"),
            FileType::Executable => write!(f, "可执行文件"),
            FileType::Other => write!(f, "其他"),
        }
    }
}

/// 文件类型映射项
/// 
/// **验证: 需求 15.1**
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileTypeMapping {
    /// 扩展名（不含点号）
    pub extension: String,
    /// 文件类型
    pub file_type: FileType,
}

impl FileTypeMapping {
    /// 创建新的文件类型映射
    pub fn new(extension: impl Into<String>, file_type: FileType) -> Self {
        Self {
            extension: extension.into(),
            file_type,
        }
    }

    /// 验证扩展名格式是否有效
    /// 
    /// 只接受字母数字组成的扩展名
    /// 
    /// **验证: 需求 15.5**
    pub fn is_valid_extension(extension: &str) -> bool {
        if extension.is_empty() {
            return false;
        }
        
        // 扩展名长度不超过 20 个字符
        if extension.len() > 20 {
            return false;
        }

        // 只接受字母数字
        extension.chars().all(|c| c.is_alphanumeric())
    }
}

/// 文件类型注册表
/// 
/// 管理扩展名到文件类型的映射关系
/// 
/// **验证: 需求 15.1, 15.2, 15.3, 15.4, 15.5**
#[derive(Debug, Clone)]
pub struct FileTypeRegistry {
    /// 扩展名到文件类型的映射
    mappings: std::collections::HashMap<String, FileType>,
}

impl Default for FileTypeRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl FileTypeRegistry {
    /// 创建新的文件类型注册表（包含默认映射）
    pub fn new() -> Self {
        Self {
            mappings: Self::get_default_mappings()
                .into_iter()
                .map(|m| (m.extension, m.file_type))
                .collect(),
        }
    }

    /// 创建空的文件类型注册表
    pub fn empty() -> Self {
        Self {
            mappings: std::collections::HashMap::new(),
        }
    }

    /// 获取默认文件类型映射表
    /// 
    /// 返回至少 100 种常见文件扩展名的映射
    /// 
    /// **验证: 需求 15.1**
    pub fn get_default_mappings() -> Vec<FileTypeMapping> {
        let mut mappings = Vec::new();

        // 文档类型
        let doc_extensions = [
            "doc", "docx", "pdf", "txt", "rtf", "odt", "ods", "odp",
            "xls", "xlsx", "xlsb", "xlsm",
            "ppt", "pptx", "pptm",
            "docm", "dotx", "dotm",
            "xps", "epub", "mobi", "azw", "azw3",
            "pages", "numbers", "keynote",
            "wps", "et", "dps",
            "md", "rst", "tex", "bib",
            "csv", "tsv",
        ];
        for ext in doc_extensions {
            mappings.push(FileTypeMapping::new(ext, FileType::Document));
        }

        // 图片类型
        let image_extensions = [
            "jpg", "jpeg", "png", "gif", "bmp", "svg", "webp", "ico",
            "tiff", "tif", "psd", "raw", "heic", "heif",
            "ai", "eps", "indd",
            "sketch", "fig", "xd",
            "avif", "jxl", "bpg",
            "hdr", "exr",
        ];
        for ext in image_extensions {
            mappings.push(FileTypeMapping::new(ext, FileType::Image));
        }

        // 视频类型
        let video_extensions = [
            "mp4", "avi", "mkv", "mov", "wmv", "flv", "webm",
            "m4v", "mpeg", "mpg", "mpe", "m2v",
            "vob", "ogv", "rm", "rmvb",
            "asf", "asx",
            "3gp", "3g2",
            "ts", "mts", "m2ts",
            "divx", "xvid",
        ];
        for ext in video_extensions {
            mappings.push(FileTypeMapping::new(ext, FileType::Video));
        }

        // 音频类型
        let audio_extensions = [
            "mp3", "wav", "flac", "aac", "ogg", "wma", "m4a",
            "opus", "ape", "alac",
            "aiff", "aif",
            "mid", "midi",
            "ac3", "dts",
            "amr", "awb",
            "ra", "ram",
        ];
        for ext in audio_extensions {
            mappings.push(FileTypeMapping::new(ext, FileType::Audio));
        }

        // 压缩包类型
        let archive_extensions = [
            "zip", "rar", "7z", "tar", "gz", "bz2",
            "xz", "lzma", "lz",
            "tgz", "tbz2", "txz",
            "iso", "img", "bin", "nrg", "mdf",
            "cab", "arj",
            "ace", "uue",
            "zst", "zstd",
        ];
        for ext in archive_extensions {
            mappings.push(FileTypeMapping::new(ext, FileType::Archive));
        }

        // 代码类型
        let code_extensions = [
            "py", "pyw", "pyx",
            "js", "jsx", "mjs", "cjs",
            "ts", "tsx",
            "cpp", "cxx", "cc", "c", "h", "hpp", "hxx",
            "java", "jar", "kt", "kts",
            "go", "mod", "sum",
            "rs", "toml",
            "rb", "rake", "gemspec",
            "php", "phtml",
            "cs", "vb",
            "swift", "m", "mm",
            "scala", "sc",
            "lua", "tcl",
            "perl", "pl", "pm",
            "r", "rmd",
            "sql", "ddl", "dml",
            "sh", "bash", "zsh", "fish",
            "ps1", "psm1", "psd1",
            "bat", "cmd",
            "vue", "svelte",
            "html", "htm", "xhtml",
            "css", "scss", "sass", "less",
            "xml", "xsl", "xslt",
            "json", "yaml", "yml",
            "proto", "graphql", "gql",
            "clj", "cljs", "edn",
            "ex", "exs",
            "erl", "hrl",
            "hs", "lhs",
            "ml", "mli",
            "nim", "nims",
            "v", "sv", "vh",
            "dockerfile", "containerfile",
            "makefile", "cmake",
        ];
        for ext in code_extensions {
            mappings.push(FileTypeMapping::new(ext, FileType::Code));
        }

        // 可执行文件类型
        let executable_extensions = [
            "exe", "msi", "msp",
            "app", "dmg", "pkg",
            "deb", "rpm", "apk", "flatpak", "snap",
            "appimage",
            "com",
            "run",
            "bin", "elf",
        ];
        for ext in executable_extensions {
            mappings.push(FileTypeMapping::new(ext, FileType::Executable));
        }

        mappings
    }

    /// 根据扩展名获取文件类型
    /// 
    /// 如果扩展名不在映射表中，返回 FileType::Other
    /// 
    /// **验证: 需求 15.3**
    pub fn get_file_type(&self, extension: &str) -> FileType {
        let ext_lower = extension.to_lowercase();
        self.mappings
            .get(&ext_lower)
            .copied()
            .unwrap_or(FileType::Other)
    }

    /// 添加或更新文件类型映射
    /// 
    /// 如果映射已存在，会覆盖旧映射
    /// 
    /// **验证: 需求 15.4**
    pub fn add_mapping(&mut self, extension: String, file_type: FileType) -> Result<(), String> {
        // 验证扩展名格式
        if extension.is_empty() {
            return Err("扩展名不能为空".to_string());
        }

        // 检查是否包含非法字符
        let valid_chars = extension.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-');
        if !valid_chars {
            return Err(format!("扩展名 '{}' 包含非法字符", extension));
        }

        // 转换为小写存储
        self.mappings.insert(extension.to_lowercase(), file_type);
        Ok(())
    }

    /// 移除文件类型映射
    pub fn remove_mapping(&mut self, extension: &str) -> bool {
        self.mappings.remove(&extension.to_lowercase()).is_some()
    }

    /// 检查扩展名是否存在映射
    pub fn has_mapping(&self, extension: &str) -> bool {
        self.mappings.contains_key(&extension.to_lowercase())
    }

    /// 获取所有映射
    pub fn get_all_mappings(&self) -> &std::collections::HashMap<String, FileType> {
        &self.mappings
    }

    /// 获取指定类型的所有扩展名
    pub fn get_extensions_by_type(&self, file_type: FileType) -> Vec<String> {
        self.mappings
            .iter()
            .filter(|(_, &ft)| ft == file_type)
            .map(|(ext, _)| ext.clone())
            .collect()
    }

    /// 验证扩展名格式是否有效
    /// 
    /// **验证: 需求 15.5**
    pub fn is_valid_extension(extension: &str) -> bool {
        if extension.is_empty() {
            return false;
        }
        
        // 扩展名长度不超过 20 个字符
        if extension.len() > 20 {
            return false;
        }

        extension.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-')
    }

    /// 添加自定义映射
    /// 
    /// 使用 FileTypeMapping 对象添加映射
    /// 
    /// **验证: 需求 15.4**
    pub fn add_custom_mapping(&mut self, mapping: FileTypeMapping) -> Result<(), String> {
        if !Self::is_valid_extension(&mapping.extension) {
            return Err(format!("无效的扩展名格式: '{}'", mapping.extension));
        }
        self.mappings.insert(mapping.extension.to_lowercase(), mapping.file_type);
        Ok(())
    }

    /// 移除自定义映射
    /// 
    /// 返回被移除的文件类型，如果映射不存在则返回 None
    pub fn remove_custom_mapping(&mut self, extension: &str) -> Option<FileType> {
        self.mappings.remove(&extension.to_lowercase())
    }

    /// 获取所有自定义映射
    /// 
    /// 返回所有当前映射（包括默认映射和自定义映射）
    pub fn get_custom_mappings(&self) -> Vec<FileTypeMapping> {
        self.mappings
            .iter()
            .map(|(ext, &ft)| FileTypeMapping::new(ext.clone(), ft))
            .collect()
    }

    /// 清除所有自定义映射
    /// 
    /// 重置为默认映射
    pub fn clear_custom_mappings(&mut self) {
        // 重新加载默认映射
        self.mappings = Self::get_default_mappings()
            .into_iter()
            .map(|m| (m.extension, m.file_type))
            .collect();
    }

    /// 使用自定义映射创建注册表
    /// 
    /// 在默认映射基础上添加自定义映射
    pub fn with_custom_mappings(mappings: Vec<FileTypeMapping>) -> Self {
        let mut registry = Self::new();
        for mapping in mappings {
            let _ = registry.add_custom_mapping(mapping);
        }
        registry
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_position_distance() {
        let p1 = Position::new(0, 0);
        let p2 = Position::new(3, 4);
        assert!((p1.distance_to(&p2) - 5.0).abs() < 0.001);
    }

    #[test]
    fn test_rect_contains() {
        let rect = Rect::new(10, 10, 100, 100);
        assert!(rect.contains_point(&Position::new(50, 50)));
        assert!(!rect.contains_point(&Position::new(5, 5)));
    }

    #[test]
    fn test_color_from_hex() {
        let color = Color::from_hex("#FF0000").unwrap();
        assert_eq!(color.r, 255);
        assert_eq!(color.g, 0);
        assert_eq!(color.b, 0);
        assert_eq!(color.a, 255);

        let color = Color::from_hex("#00FF0080").unwrap();
        assert_eq!(color.g, 255);
        assert_eq!(color.a, 128);
    }

    #[test]
    fn test_icon_size_pixels() {
        assert_eq!(IconSize::Small.pixels(), 32);
        assert_eq!(IconSize::Medium.pixels(), 48);
        assert_eq!(IconSize::Large.pixels(), 64);
        assert_eq!(IconSize::ExtraLarge.pixels(), 96);
    }
    
    #[test]
    fn test_file_type_from_extension() {
        assert_eq!(FileType::from_extension("doc"), FileType::Document);
        assert_eq!(FileType::from_extension("jpg"), FileType::Image);
        assert_eq!(FileType::from_extension("mp4"), FileType::Video);
        assert_eq!(FileType::from_extension("unknown"), FileType::Other);
    }
}
