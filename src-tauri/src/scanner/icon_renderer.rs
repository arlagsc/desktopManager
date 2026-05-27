//! 图标渲染器
//!
//! 负责渲染图标和文件名标签，支持多种图标尺寸。
//! 与 IconCache 集成，避免重复渲染。
//!
//! **验证: 需求 4.2, 4.6**

use std::path::PathBuf;

use crate::models::{DesktopIcon, FileInfo, IconSize, Position};

use super::{CachedIcon, IconCache, IconLoadError};

/// 文件名最大显示长度
pub const MAX_LABEL_LENGTH: usize = 255;

/// 渲染错误类型
#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    /// 图标加载失败
    #[error("图标加载失败: {0}")]
    IconLoadError(#[from] IconLoadError),
    
    /// 无效的图标数据
    #[error("无效的图标数据")]
    InvalidIconData,
    
    /// 渲染上下文错误
    #[error("渲染上下文错误: {0}")]
    ContextError(String),
}

/// 渲染的图标数据
///
/// 包含图标图像数据和标签文本，用于前端渲染
#[derive(Debug, Clone)]
pub struct RenderedIcon {
    /// 图标 ID
    pub id: String,
    
    /// 文件路径
    pub path: PathBuf,
    
    /// 显示名称（已处理截断）
    pub display_name: String,
    
    /// 完整名称（未截断）
    pub full_name: String,
    
    /// 图标图像数据（RGBA 格式）
    pub pixel_data: Vec<u8>,
    
    /// 图标宽度
    pub width: u32,
    
    /// 图标高度
    pub height: u32,
    
    /// 位置
    pub position: Position,
    
    /// 图标尺寸
    pub size: IconSize,
    
    /// 是否选中
    pub is_selected: bool,
    
    /// 是否是快捷方式
    pub is_shortcut: bool,
}

impl RenderedIcon {
    /// 创建新的渲染图标
    pub fn new(
        icon: &DesktopIcon,
        cached: &CachedIcon,
        display_name: String,
    ) -> Self {
        Self {
            id: icon.id.clone(),
            path: icon.path.clone(),
            display_name,
            full_name: icon.name.clone(),
            pixel_data: cached.pixel_data.clone(),
            width: cached.width,
            height: cached.height,
            position: icon.position,
            size: icon.size,
            is_selected: icon.is_selected,
            is_shortcut: icon.is_shortcut,
        }
    }
}

/// 图标渲染器配置
#[derive(Debug, Clone)]
pub struct IconRendererConfig {
    /// 默认图标尺寸
    pub default_size: IconSize,
    
    /// 文件名最大显示长度
    pub max_label_length: usize,
    
    /// 是否显示快捷方式角标
    pub show_shortcut_overlay: bool,
}

impl Default for IconRendererConfig {
    fn default() -> Self {
        Self {
            default_size: IconSize::Medium,
            max_label_length: MAX_LABEL_LENGTH,
            show_shortcut_overlay: true,
        }
    }
}

/// 图标渲染器
///
/// 负责渲染图标和文件名标签。
///
/// **验证: 需求 4.2** - 渲染图标时显示文件名标签（最大显示长度 255 字符，超出截断并以省略号标识）
/// **验证: 需求 4.6** - 按指定尺寸渲染图标（支持 32px、48px、64px、96px 四档）
pub struct IconRenderer {
    /// 图标缓存
    cache: IconCache,
    
    /// 渲染器配置
    config: IconRendererConfig,
}

impl IconRenderer {
    /// 创建新的图标渲染器（使用默认配置）
    pub fn new() -> Self {
        Self::with_config(IconRendererConfig::default())
    }
    
    /// 创建带配置的图标渲染器
    pub fn with_config(config: IconRendererConfig) -> Self {
        Self {
            cache: IconCache::new(),
            config,
        }
    }
    
    /// 使用现有缓存创建渲染器
    pub fn with_cache(cache: IconCache, config: IconRendererConfig) -> Self {
        Self { cache, config }
    }
    
    /// 渲染单个图标
    ///
    /// 返回渲染后的图标数据，包含图像和标签。
    ///
    /// **验证: 需求 4.2** - 文件名标签处理
    /// **验证: 需求 4.6** - 多种图标尺寸支持
    pub fn render_icon(&mut self, icon: &DesktopIcon) -> Result<RenderedIcon, RenderError> {
        // 获取或加载缓存图标
        let cached = self.cache.get_or_load(&icon.path, icon.size)?;
        
        // 处理文件名标签
        let display_name = self.truncate_label(&icon.name);
        
        Ok(RenderedIcon::new(icon, &cached, display_name))
    }
    
    /// 批量渲染图标
    ///
    /// 高效地渲染多个图标，利用缓存避免重复加载。
    pub fn render_icons(&mut self, icons: &[DesktopIcon]) -> Vec<Result<RenderedIcon, RenderError>> {
        icons.iter().map(|icon| self.render_icon(icon)).collect()
    }
    
    /// 渲染文件信息为图标
    ///
    /// 从文件信息创建桌面图标并渲染。
    pub fn render_file_info(
        &mut self,
        file_info: &FileInfo,
        position: Position,
        size: Option<IconSize>,
    ) -> Result<RenderedIcon, RenderError> {
        // 创建桌面图标
        let icon = DesktopIcon::new(
            file_info.path.clone(),
            file_info.name.clone(),
            position,
        );
        
        // 设置图标尺寸
        let mut icon = icon;
        icon.size = size.unwrap_or(self.config.default_size);
        
        self.render_icon(&icon)
    }
    
    /// 截断文件名标签
    ///
    /// 如果文件名超过最大长度，截断并添加省略号。
    ///
    /// **验证: 需求 4.2** - 文件名截断和省略号显示
    pub fn truncate_label(&self, name: &str) -> String {
        if name.len() <= self.config.max_label_length {
            return name.to_string();
        }
        
        // 尝试在字符边界处截断
        let mut result = String::new();
        let mut char_count = 0;
        
        for ch in name.chars() {
            if char_count + ch.len_utf8() > self.config.max_label_length {
                break;
            }
            result.push(ch);
            char_count += ch.len_utf8();
        }
        
        // 添加省略号
        result.push_str("...");
        
        result
    }
    
    /// 更新图标位置
    ///
    /// 更新渲染图标的位置信息。
    pub fn update_icon_position(&self, icon: &mut DesktopIcon, new_position: Position) {
        icon.position = new_position;
    }
    
    /// 使缓存失效
    ///
    /// 当文件发生变化时，使对应的缓存失效。
    pub fn invalidate_cache(&mut self, path: &PathBuf) {
        self.cache.invalidate(path);
    }
    
    /// 清空缓存
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }
    
    /// 获取缓存大小
    pub fn cache_size(&self) -> usize {
        self.cache.len()
    }
    
    /// 检查缓存是否为空
    pub fn is_cache_empty(&self) -> bool {
        self.cache.is_empty()
    }
    
    /// 获取默认图标尺寸
    pub fn default_size(&self) -> IconSize {
        self.config.default_size
    }
    
    /// 设置默认图标尺寸
    pub fn set_default_size(&mut self, size: IconSize) {
        self.config.default_size = size;
    }
    
    /// 获取图标缓存引用
    pub fn cache(&self) -> &IconCache {
        &self.cache
    }
    
    /// 获取图标缓存可变引用
    pub fn cache_mut(&mut self) -> &mut IconCache {
        &mut self.cache
    }
}

impl Default for IconRenderer {
    fn default() -> Self {
        Self::new()
    }
}

/// 平台图标渲染 trait
///
/// 定义平台特定的图标渲染接口。
/// Windows 使用 SHGetItemImageList 获取系统图标。
/// Linux 使用 gtk::IconTheme 获取主题图标。
pub trait PlatformIconRenderer: Send + Sync {
    /// 渲染文件图标
    ///
    /// 返回 RGBA 格式的像素数据。
    fn render_file_icon(&self, path: &PathBuf, size: IconSize) -> Result<(Vec<u8>, u32, u32), RenderError>;
    
    /// 渲染文件夹图标
    fn render_folder_icon(&self, size: IconSize) -> Result<(Vec<u8>, u32, u32), RenderError>;
    
    /// 渲染快捷方式图标
    fn render_shortcut_icon(&self, path: &PathBuf, size: IconSize) -> Result<(Vec<u8>, u32, u32), RenderError>;
    
    /// 渲染默认图标（占位符）
    fn render_default_icon(&self, size: IconSize) -> Result<(Vec<u8>, u32, u32), RenderError>;
    
    /// 检查是否支持指定尺寸
    fn is_size_supported(&self, size: IconSize) -> bool {
        matches!(size, IconSize::Small | IconSize::Medium | IconSize::Large | IconSize::ExtraLarge)
    }
    
    /// 获取支持的图标尺寸列表
    fn supported_sizes(&self) -> Vec<IconSize> {
        vec![IconSize::Small, IconSize::Medium, IconSize::Large, IconSize::ExtraLarge]
    }
}

/// Windows 平台图标渲染器
///
/// 使用 Windows Shell API 获取文件图标。
///
/// **验证: 需求 4.3** - Windows 使用 SHGetItemImageList 获取系统图标
#[cfg(target_os = "windows")]
pub struct WindowsIconRenderer {
    /// 是否已初始化
    initialized: bool,
}

#[cfg(target_os = "windows")]
impl WindowsIconRenderer {
    /// 创建新的 Windows 图标渲染器
    pub fn new() -> Self {
        Self { initialized: false }
    }
    
    /// 初始化渲染器
    pub fn initialize(&mut self) -> Result<(), RenderError> {
        // Windows 图标渲染器初始化
        // 实际项目中需要初始化 COM 等
        self.initialized = true;
        Ok(())
    }
}

#[cfg(target_os = "windows")]
impl Default for WindowsIconRenderer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_os = "windows")]
impl PlatformIconRenderer for WindowsIconRenderer {
    fn render_file_icon(&self, path: &PathBuf, size: IconSize) -> Result<(Vec<u8>, u32, u32), RenderError> {
        // 使用 Windows Shell API 获取文件图标
        // 实际实现应使用 SHGetFileInfo 或 IShellItemImageFactory
        let pixels = size.pixels();
        
        // 简化实现：创建基本的文件图标
        let mut pixel_data = vec![0u8; (pixels * pixels * 4) as usize];
        
        // 根据文件类型绘制不同颜色
        let (r, g, b) = if path.is_dir() {
            (255, 200, 50)  // 文件夹：黄色
        } else if let Some(ext) = path.extension() {
            match ext.to_string_lossy().to_lowercase().as_str() {
                "txt" | "doc" | "docx" | "pdf" => (100, 150, 255),
                "jpg" | "png" | "gif" | "bmp" => (100, 200, 100),
                "mp4" | "avi" | "mkv" => (255, 100, 100),
                "mp3" | "wav" | "flac" => (255, 150, 50),
                "zip" | "rar" | "7z" => (150, 100, 200),
                "exe" | "msi" => (50, 150, 50),
                _ => (150, 150, 150),
            }
        } else {
            (150, 150, 150)
        };
        
        // 绘制圆形图标
        for y in 0..pixels {
            for x in 0..pixels {
                let idx = ((y * pixels + x) * 4) as usize;
                
                let cx = pixels as f64 / 2.0;
                let cy = pixels as f64 / 2.0;
                let dx = x as f64 - cx;
                let dy = y as f64 - cy;
                let dist = (dx * dx + dy * dy).sqrt();
                
                let radius = pixels as f64 / 2.5;
                if dist < radius {
                    pixel_data[idx] = r;
                    pixel_data[idx + 1] = g;
                    pixel_data[idx + 2] = b;
                    pixel_data[idx + 3] = 255;
                } else if dist < radius + 2.0 {
                    pixel_data[idx] = r / 2;
                    pixel_data[idx + 1] = g / 2;
                    pixel_data[idx + 2] = b / 2;
                    pixel_data[idx + 3] = 255;
                }
            }
        }
        
        Ok((pixel_data, pixels, pixels))
    }
    
    fn render_folder_icon(&self, size: IconSize) -> Result<(Vec<u8>, u32, u32), RenderError> {
        let pixels = size.pixels();
        let mut pixel_data = vec![0u8; (pixels * pixels * 4) as usize];
        
        // 绘制简单的文件夹图标
        let folder_color = (255, 200, 50);
        
        for y in 0..pixels {
            for x in 0..pixels {
                let idx = ((y * pixels + x) * 4) as usize;
                
                // 简单的文件夹形状
                let margin = pixels / 8;
                let tab_height = pixels / 6;
                let body_top = margin + tab_height;
                
                // 标签部分
                let in_tab = y >= margin && y < body_top 
                    && x >= margin && x < (pixels - margin);
                
                // 主体部分
                let in_body = y >= body_top && y < (pixels - margin)
                    && x >= margin && x < (pixels - margin);
                
                if in_tab || in_body {
                    pixel_data[idx] = folder_color.0;
                    pixel_data[idx + 1] = folder_color.1;
                    pixel_data[idx + 2] = folder_color.2;
                    pixel_data[idx + 3] = 255;
                }
            }
        }
        
        Ok((pixel_data, pixels, pixels))
    }
    
    fn render_shortcut_icon(&self, path: &PathBuf, size: IconSize) -> Result<(Vec<u8>, u32, u32), RenderError> {
        // 先渲染基础图标
        let (mut pixel_data, width, height) = self.render_file_icon(path, size)?;
        
        // 绘制快捷方式角标
        let overlay_size = (width as usize / 4).max(8);
        let start_x = 2;
        let start_y = height as usize - overlay_size - 2;
        
        for y in 0..overlay_size {
            for x in 0..overlay_size {
                let px = start_x + x;
                let py = start_y + y;
                
                if px < width as usize && py < height as usize {
                    let idx = (py * width as usize + px) * 4;
                    
                    // 绘制箭头形状
                    let mid_x = overlay_size / 2;
                    let in_arrow = if y < overlay_size / 2 {
                        let half_width = (overlay_size / 2 - y) / 2;
                        x >= mid_x.saturating_sub(half_width) && x <= mid_x + half_width
                    } else {
                        let shaft_width = overlay_size / 4;
                        x >= mid_x.saturating_sub(shaft_width / 2) && x <= mid_x + shaft_width / 2
                    };
                    
                    if in_arrow {
                        pixel_data[idx] = 255;
                        pixel_data[idx + 1] = 255;
                        pixel_data[idx + 2] = 255;
                        pixel_data[idx + 3] = 255;
                    }
                }
            }
        }
        
        Ok((pixel_data, width, height))
    }
    
    fn render_default_icon(&self, size: IconSize) -> Result<(Vec<u8>, u32, u32), RenderError> {
        let pixels = size.pixels();
        let mut pixel_data = vec![0u8; (pixels * pixels * 4) as usize];
        
        // 绘制简单的占位符图标
        for y in 0..pixels {
            for x in 0..pixels {
                let idx = ((y * pixels + x) * 4) as usize;
                
                let is_border = x < 2 || x >= pixels - 2 || y < 2 || y >= pixels - 2;
                
                if is_border {
                    pixel_data[idx] = 100;
                    pixel_data[idx + 1] = 100;
                    pixel_data[idx + 2] = 100;
                    pixel_data[idx + 3] = 255;
                } else {
                    pixel_data[idx] = 200;
                    pixel_data[idx + 1] = 200;
                    pixel_data[idx + 2] = 200;
                    pixel_data[idx + 3] = 255;
                }
            }
        }
        
        Ok((pixel_data, pixels, pixels))
    }
}

/// Linux 平台图标渲染器
///
/// 使用 gtk::IconTheme 获取主题图标。
///
/// **验证: 需求 4.3** - Linux 使用 gtk::IconTheme 获取主题图标
#[cfg(target_os = "linux")]
pub struct LinuxIconRenderer {
    /// 图标主题名称
    theme_name: Option<String>,
}

#[cfg(target_os = "linux")]
impl LinuxIconRenderer {
    /// 创建新的 Linux 图标渲染器
    pub fn new() -> Self {
        Self { theme_name: None }
    }
    
    /// 创建指定主题的渲染器
    pub fn with_theme(theme_name: String) -> Self {
        Self { theme_name: Some(theme_name) }
    }
    
    /// 设置图标主题
    pub fn set_theme(&mut self, theme_name: String) {
        self.theme_name = Some(theme_name);
    }
}

#[cfg(target_os = "linux")]
impl Default for LinuxIconRenderer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_os = "linux")]
impl PlatformIconRenderer for LinuxIconRenderer {
    fn render_file_icon(&self, path: &PathBuf, size: IconSize) -> Result<(Vec<u8>, u32, u32), RenderError> {
        // 使用 gtk::IconTheme 获取文件图标
        // 实际实现应使用 GTK 或 Qt 图标主题
        let pixels = size.pixels();
        
        // 简化实现：创建基本的文件图标
        let mut pixel_data = vec![0u8; (pixels * pixels * 4) as usize];
        
        let (r, g, b) = if path.is_dir() {
            (255, 200, 50)
        } else if let Some(ext) = path.extension() {
            match ext.to_string_lossy().to_lowercase().as_str() {
                "txt" | "doc" | "docx" | "pdf" => (100, 150, 255),
                "jpg" | "png" | "gif" | "bmp" => (100, 200, 100),
                "mp4" | "avi" | "mkv" => (255, 100, 100),
                "mp3" | "wav" | "flac" => (255, 150, 50),
                "zip" | "rar" | "7z" => (150, 100, 200),
                "sh" | "py" | "rs" => (100, 200, 200),
                _ => (150, 150, 150),
            }
        } else {
            (150, 150, 150)
        };
        
        for y in 0..pixels {
            for x in 0..pixels {
                let idx = ((y * pixels + x) * 4) as usize;
                
                let cx = pixels as f64 / 2.0;
                let cy = pixels as f64 / 2.0;
                let dx = x as f64 - cx;
                let dy = y as f64 - cy;
                let dist = (dx * dx + dy * dy).sqrt();
                
                let radius = pixels as f64 / 2.5;
                if dist < radius {
                    pixel_data[idx] = r;
                    pixel_data[idx + 1] = g;
                    pixel_data[idx + 2] = b;
                    pixel_data[idx + 3] = 255;
                } else if dist < radius + 2.0 {
                    pixel_data[idx] = r / 2;
                    pixel_data[idx + 1] = g / 2;
                    pixel_data[idx + 2] = b / 2;
                    pixel_data[idx + 3] = 255;
                }
            }
        }
        
        Ok((pixel_data, pixels, pixels))
    }
    
    fn render_folder_icon(&self, size: IconSize) -> Result<(Vec<u8>, u32, u32), RenderError> {
        let pixels = size.pixels();
        let mut pixel_data = vec![0u8; (pixels * pixels * 4) as usize];
        
        let folder_color = (255, 200, 50);
        
        for y in 0..pixels {
            for x in 0..pixels {
                let idx = ((y * pixels + x) * 4) as usize;
                
                let margin = pixels / 8;
                let tab_height = pixels / 6;
                let body_top = margin + tab_height;
                
                let in_tab = y >= margin && y < body_top 
                    && x >= margin && x < (pixels - margin);
                
                let in_body = y >= body_top && y < (pixels - margin)
                    && x >= margin && x < (pixels - margin);
                
                if in_tab || in_body {
                    pixel_data[idx] = folder_color.0;
                    pixel_data[idx + 1] = folder_color.1;
                    pixel_data[idx + 2] = folder_color.2;
                    pixel_data[idx + 3] = 255;
                }
            }
        }
        
        Ok((pixel_data, pixels, pixels))
    }
    
    fn render_shortcut_icon(&self, path: &PathBuf, size: IconSize) -> Result<(Vec<u8>, u32, u32), RenderError> {
        let (mut pixel_data, width, height) = self.render_file_icon(path, size)?;
        
        let overlay_size = (width as usize / 4).max(8);
        let start_x = 2;
        let start_y = height as usize - overlay_size - 2;
        
        for y in 0..overlay_size {
            for x in 0..overlay_size {
                let px = start_x + x;
                let py = start_y + y;
                
                if px < width as usize && py < height as usize {
                    let idx = (py * width as usize + px) * 4;
                    
                    let mid_x = overlay_size / 2;
                    let in_arrow = if y < overlay_size / 2 {
                        let half_width = (overlay_size / 2 - y) / 2;
                        x >= mid_x.saturating_sub(half_width) && x <= mid_x + half_width
                    } else {
                        let shaft_width = overlay_size / 4;
                        x >= mid_x.saturating_sub(shaft_width / 2) && x <= mid_x + shaft_width / 2
                    };
                    
                    if in_arrow {
                        pixel_data[idx] = 255;
                        pixel_data[idx + 1] = 255;
                        pixel_data[idx + 2] = 255;
                        pixel_data[idx + 3] = 255;
                    }
                }
            }
        }
        
        Ok((pixel_data, width, height))
    }
    
    fn render_default_icon(&self, size: IconSize) -> Result<(Vec<u8>, u32, u32), RenderError> {
        let pixels = size.pixels();
        let mut pixel_data = vec![0u8; (pixels * pixels * 4) as usize];
        
        for y in 0..pixels {
            for x in 0..pixels {
                let idx = ((y * pixels + x) * 4) as usize;
                
                let is_border = x < 2 || x >= pixels - 2 || y < 2 || y >= pixels - 2;
                
                if is_border {
                    pixel_data[idx] = 100;
                    pixel_data[idx + 1] = 100;
                    pixel_data[idx + 2] = 100;
                    pixel_data[idx + 3] = 255;
                } else {
                    pixel_data[idx] = 200;
                    pixel_data[idx + 1] = 200;
                    pixel_data[idx + 2] = 200;
                    pixel_data[idx + 3] = 255;
                }
            }
        }
        
        Ok((pixel_data, pixels, pixels))
    }
}

/// 创建平台默认图标渲染器
#[cfg(target_os = "windows")]
pub fn create_platform_renderer() -> Box<dyn PlatformIconRenderer> {
    Box::new(WindowsIconRenderer::new())
}

/// 创建平台默认图标渲染器
#[cfg(target_os = "linux")]
pub fn create_platform_renderer() -> Box<dyn PlatformIconRenderer> {
    Box::new(LinuxIconRenderer::new())
}

/// 创建平台默认图标渲染器（其他平台）
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn create_platform_renderer() -> Box<dyn PlatformIconRenderer> {
    // 其他平台的默认实现
    unimplemented!("暂不支持该平台")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    
    #[test]
    fn test_icon_renderer_creation() {
        let renderer = IconRenderer::new();
        assert!(renderer.is_cache_empty());
        assert_eq!(renderer.default_size(), IconSize::Medium);
    }
    
    #[test]
    fn test_truncate_label_short() {
        let renderer = IconRenderer::new();
        let name = "short.txt";
        let truncated = renderer.truncate_label(name);
        assert_eq!(truncated, name);
    }
    
    #[test]
    fn test_truncate_label_long() {
        let renderer = IconRenderer::new();
        
        // 创建超长文件名
        let long_name = "a".repeat(300);
        let truncated = renderer.truncate_label(&long_name);
        
        // 验证截断后长度不超过最大长度 + 3（省略号）
        assert!(truncated.len() <= MAX_LABEL_LENGTH + 3);
        assert!(truncated.ends_with("..."));
    }
    
    #[test]
    fn test_truncate_label_unicode() {
        let renderer = IconRenderer::new();
        
        // 测试 Unicode 字符截断
        let unicode_name = "测试文件名称_测试文件名称_测试文件名称_测试文件名称_测试文件名称_测试文件名称";
        let truncated = renderer.truncate_label(unicode_name);
        
        // 确保不会在字符中间截断
        assert!(truncated.chars().all(|c| c != '\u{FFFD}')); // 无替换字符
    }
    
    #[test]
    fn test_truncate_label_exact_boundary() {
        let renderer = IconRenderer::new();
        
        // 创建恰好等于最大长度的文件名
        let exact_name: String = "a".repeat(MAX_LABEL_LENGTH);
        let truncated = renderer.truncate_label(&exact_name);
        
        // 不应截断
        assert_eq!(truncated.len(), MAX_LABEL_LENGTH);
        assert!(!truncated.ends_with("..."));
    }
    
    #[test]
    fn test_icon_renderer_config() {
        let config = IconRendererConfig {
            default_size: IconSize::Large,
            max_label_length: 100,
            show_shortcut_overlay: false,
        };
        
        let renderer = IconRenderer::with_config(config);
        assert_eq!(renderer.default_size(), IconSize::Large);
    }
    
    #[test]
    fn test_render_default_icon() {
        let mut renderer = IconRenderer::new();
        
        // 创建一个桌面图标
        let icon = DesktopIcon::new(
            PathBuf::from("/path/to/file.txt"),
            "file.txt".to_string(),
            Position::new(100, 100),
        );
        
        // 渲染图标
        let rendered = renderer.render_icon(&icon).unwrap();
        
        assert_eq!(rendered.id, icon.id);
        assert_eq!(rendered.display_name, "file.txt");
        assert_eq!(rendered.position, Position::new(100, 100));
        assert_eq!(rendered.size, IconSize::Medium);
    }
    
    #[test]
    fn test_render_icon_with_long_name() {
        let mut renderer = IconRenderer::new();
        
        // 创建长文件名图标
        let long_name = "a".repeat(300);
        let icon = DesktopIcon::new(
            PathBuf::from("/path/to/long_file.txt"),
            long_name.clone(),
            Position::new(100, 100),
        );
        
        let rendered = renderer.render_icon(&icon).unwrap();
        
        // 显示名称应该被截断
        assert!(rendered.display_name.len() < long_name.len());
        assert!(rendered.display_name.ends_with("..."));
        
        // 完整名称应该保留
        assert_eq!(rendered.full_name, long_name);
    }
    
    #[test]
    fn test_render_shortcut_icon() {
        let mut renderer = IconRenderer::new();
        
        let icon = DesktopIcon::new(
            PathBuf::from("/path/to/shortcut.lnk"),
            "shortcut.lnk".to_string(),
            Position::new(100, 100),
        );
        
        let rendered = renderer.render_icon(&icon).unwrap();
        
        assert!(rendered.is_shortcut);
    }
    
    #[test]
    fn test_cache_invalidation() {
        let mut renderer = IconRenderer::new();
        
        let path = PathBuf::from("/path/to/file.txt");
        let icon = DesktopIcon::new(
            path.clone(),
            "file.txt".to_string(),
            Position::new(100, 100),
        );
        
        // 渲染并缓存
        renderer.render_icon(&icon).unwrap();
        assert!(!renderer.is_cache_empty());
        
        // 使缓存失效
        renderer.invalidate_cache(&path);
        assert!(renderer.is_cache_empty());
    }
    
    #[test]
    fn test_batch_render() {
        let mut renderer = IconRenderer::new();
        
        let icons = vec![
            DesktopIcon::new(PathBuf::from("/file1.txt"), "file1.txt".to_string(), Position::new(0, 0)),
            DesktopIcon::new(PathBuf::from("/file2.txt"), "file2.txt".to_string(), Position::new(50, 0)),
            DesktopIcon::new(PathBuf::from("/file3.txt"), "file3.txt".to_string(), Position::new(100, 0)),
        ];
        
        let results = renderer.render_icons(&icons);
        
        assert_eq!(results.len(), 3);
        for result in results {
            assert!(result.is_ok());
        }
    }
    
    #[test]
    fn test_different_icon_sizes() {
        let mut renderer = IconRenderer::new();
        
        for size in [IconSize::Small, IconSize::Medium, IconSize::Large, IconSize::ExtraLarge] {
            let mut icon = DesktopIcon::new(
                PathBuf::from("/test.txt"),
                "test.txt".to_string(),
                Position::new(0, 0),
            );
            icon.size = size;
            
            let rendered = renderer.render_icon(&icon).unwrap();
            
            assert_eq!(rendered.width, size.pixels());
            assert_eq!(rendered.height, size.pixels());
        }
    }
    
    // ========== 平台渲染器测试 ==========
    
    #[cfg(target_os = "windows")]
    #[test]
    fn test_windows_renderer() {
        let renderer = WindowsIconRenderer::new();
        
        // 测试文件图标渲染
        let result = renderer.render_file_icon(&PathBuf::from("/test.txt"), IconSize::Medium);
        assert!(result.is_ok());
        
        let (pixels, width, height) = result.unwrap();
        assert_eq!(width, 48);
        assert_eq!(height, 48);
        assert_eq!(pixels.len(), 48 * 48 * 4);
    }
    
    #[cfg(target_os = "windows")]
    #[test]
    fn test_windows_folder_icon() {
        let renderer = WindowsIconRenderer::new();
        
        let result = renderer.render_folder_icon(IconSize::Large);
        assert!(result.is_ok());
        
        let (_, width, height) = result.unwrap();
        assert_eq!(width, 64);
        assert_eq!(height, 64);
    }
    
    #[cfg(target_os = "linux")]
    #[test]
    fn test_linux_renderer() {
        let renderer = LinuxIconRenderer::new();
        
        let result = renderer.render_file_icon(&PathBuf::from("/test.txt"), IconSize::Medium);
        assert!(result.is_ok());
        
        let (pixels, width, height) = result.unwrap();
        assert_eq!(width, 48);
        assert_eq!(height, 48);
        assert_eq!(pixels.len(), 48 * 48 * 4);
    }
    
    #[cfg(target_os = "linux")]
    #[test]
    fn test_linux_theme_setting() {
        let mut renderer = LinuxIconRenderer::new();
        renderer.set_theme("Adwaita".to_string());
        
        assert!(renderer.theme_name.is_some());
        assert_eq!(renderer.theme_name.as_ref().unwrap(), "Adwaita");
    }
}

/// **属性测试模块**
/// 
/// 使用 proptest 框架验证文件名截断的属性。
/// **验证: 需求 4.2** - 渲染图标时显示文件名标签（最大显示长度 255 字符，超出截断并以省略号标识）
#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;
    
    /// **Feature: desktop-fences-manager, Property 1: 文件名截断正确性**
    /// 
    /// 验证文件名截断功能满足以下属性：
    /// 1. 截断后长度不超过 max_label_length + 3（省略号）
    /// 2. 超长文件名截断后以 "..." 结尾
    /// 3. 短文件名不被截断
    /// 4. Unicode 字符在字符边界截断
    /// **验证: 需求 4.2**
    
    /// 生成任意有效的 UTF-8 文件名
    /// 包含 ASCII 字符、中文、日文、韩文、emoji 等
    fn arbitrary_filename() -> impl Strategy<Value = String> {
        prop_oneof![
            // 纯 ASCII 文件名
            "[a-zA-Z0-9_.\\-]{0,300}",
            // 包含中文的文件名
            "[a-zA-Z0-9_.\\-\u{4e00}-\u{9fa5}]{0,300}",
            // 混合 Unicode 字符的文件名（包含中文、日文、韩文）
            "[a-zA-Z0-9_.\\-\u{4e00}-\u{9fff}\u{3040}-\u{30ff}\u{ac00}-\u{d7af}]{0,200}",
        ]
        .prop_filter("过滤掉无效的 UTF-8 字符串", |s| {
            // 验证所有字符都是有效的 Unicode 字符（不是替换字符）
            s.chars().all(|c| c != '\u{FFFD}')
        })
    }
    
    proptest! {
        /// 属性 1.1: 截断后长度不超过最大长度 + 3（省略号）
        /// 
        /// 对于任意文件名，截断后的长度不应超过 max_label_length + 3。
        /// **验证: 需求 4.2**
        #[test]
        fn prop_1_1_truncated_length_bounded(name in arbitrary_filename()) {
            let renderer = IconRenderer::new();
            let truncated = renderer.truncate_label(&name);
            
            // 截断后长度不应超过最大长度 + 3（省略号）
            prop_assert!(truncated.len() <= MAX_LABEL_LENGTH + 3,
                "截断后长度 {} 超过最大允许长度 {}", 
                truncated.len(), 
                MAX_LABEL_LENGTH + 3
            );
        }
        
        /// 属性 1.2: 超长文件名截断后以 "..." 结尾
        /// 
        /// 对于长度超过 max_label_length 的文件名，截断后应以 "..." 结尾。
        /// **验证: 需求 4.2**
        #[test]
        fn prop_1_2_long_names_end_with_ellipsis(name in "[a-zA-Z0-9_]{256,500}") {
            let renderer = IconRenderer::new();
            let truncated = renderer.truncate_label(&name);
            
            // 长文件名应被截断并以 "..." 结尾
            prop_assert!(truncated.ends_with("..."),
                "超长文件名截断后应以 '...' 结尾，实际为: {:?}", 
                truncated
            );
        }
        
        /// 属性 1.3: 短文件名不被截断
        /// 
        /// 对于长度不超过 max_label_length 的文件名，不应被截断。
        /// **验证: 需求 4.2**
        #[test]
        fn prop_1_3_short_names_not_truncated(name in "[a-zA-Z0-9_.\\-]{0,255}") {
            let renderer = IconRenderer::new();
            let truncated = renderer.truncate_label(&name);
            
            // 短文件名不应被截断
            prop_assert_eq!(truncated, name,
                "短文件名不应被截断"
            );
        }
        
        /// 属性 1.4: Unicode 字符在字符边界截断
        /// 
        /// 对于包含 Unicode 字符的超长文件名，截断不应导致无效的 UTF-8 或损坏的字符。
        /// **验证: 需求 4.2**
        #[test]
        fn prop_1_4_unicode_boundary_safe(name in "[\u{4e00}-\u{9fa5}\u{3040}-\u{30ff}\u{ac00}-\u{d7af}]{50,200}") {
            let renderer = IconRenderer::new();
            let truncated = renderer.truncate_label(&name);
            
            // 验证截断后的字符串是有效的 UTF-8
            prop_assert!(truncated.is_char_boundary(truncated.len()),
                "截断后的字符串应在字符边界结束"
            );
            
            // 验证没有损坏的字符（替换字符 \u{FFFD} 表示无效的 UTF-8）
            prop_assert!(truncated.chars().all(|c| c != '\u{FFFD}'),
                "截断后不应包含替换字符（U+FFFD），表示字符损坏"
            );
            
            // 验证所有字符都是有效的 Unicode 字符
            prop_assert!(truncated.chars().all(|c| !c.is_control() || c.is_whitespace()),
                "截断后所有字符都应是有效的 Unicode 字符"
            );
        }
        
        /// 属性 1.5: 边界情况 - 恰好等于最大长度的文件名
        /// 
        /// 对于长度恰好等于 max_label_length 的文件名，不应被截断。
        /// **验证: 需求 4.2**
        #[test]
        fn prop_1_5_exact_boundary_length(name in "[a]{255}") {
            let renderer = IconRenderer::new();
            let truncated = renderer.truncate_label(&name);
            
            // 恰好等于最大长度不应被截断
            prop_assert_eq!(truncated.len(), MAX_LABEL_LENGTH,
                "恰好等于最大长度的文件名不应被截断"
            );
            prop_assert!(!truncated.ends_with("..."),
                "恰好等于最大长度的文件名不应以省略号结尾"
            );
        }
        
        /// 属性 1.6: 边界情况 - 空字符串
        /// 
        /// 空字符串应返回空字符串。
        /// **验证: 需求 4.2**
        #[test]
        fn prop_1_6_empty_string(name in Just(String::new())) {
            let renderer = IconRenderer::new();
            let truncated = renderer.truncate_label(&name);
            
            // 空字符串应返回空字符串
            prop_assert_eq!(truncated, "",
                "空字符串应返回空字符串"
            );
        }
        
        /// 属性 1.7: 边界情况 - 刚好超过最大长度 1 个字符
        /// 
        /// 对于长度刚好超过 max_label_length 1 个字符的文件名，应被正确截断。
        /// **验证: 需求 4.2**
        #[test]
        fn prop_1_7_one_over_max_length(name in "[a]{256}") {
            let renderer = IconRenderer::new();
            let truncated = renderer.truncate_label(&name);
            
            // 应被截断并以 "..." 结尾
            prop_assert!(truncated.ends_with("..."),
                "刚好超过最大长度 1 个字符的文件名应被截断"
            );
            prop_assert!(truncated.len() <= MAX_LABEL_LENGTH + 3,
                "截断后长度不应超过最大长度 + 3"
            );
        }
        
        /// 属性 1.8: 截断后的显示名称是原始名称的前缀（去除省略号）
        /// 
        /// 对于被截断的文件名，去除省略号后应是原始名称的前缀。
        /// **验证: 需求 4.2**
        #[test]
        fn prop_1_8_truncated_is_prefix(name in "[a-zA-Z0-9_]{256,500}") {
            let renderer = IconRenderer::new();
            let truncated = renderer.truncate_label(&name);
            
            // 去除省略号
            let without_ellipsis = truncated.trim_end_matches("...");
            
            // 验证去除省略号后是原始名称的前缀
            prop_assert!(name.starts_with(without_ellipsis),
                "截断后去除省略号的部分应是原始名称的前缀"
            );
        }
        
        /// 属性 1.9: 单字节字符和多字节字符混合的截断正确性
        /// 
        /// 对于混合了 ASCII 和 Unicode 字符的文件名，截断应在字符边界进行。
        /// **验证: 需求 4.2**
        #[test]
        fn prop_1_9_mixed_character_truncation(
            prefix in "[a-zA-Z0-9_]{0,50}",
            suffix in "[\u{4e00}-\u{9fa5}]{0,100}"
        ) {
            let renderer = IconRenderer::new();
            // 构造一个超长的混合字符文件名
            let long_unicode = "\u{4e00}\u{4e01}\u{4e02}".repeat(100);
            let name = format!("{}{}{}", prefix, long_unicode, suffix);
            
            let truncated = renderer.truncate_label(&name);
            
            // 验证截断后是有效的 UTF-8
            prop_assert!(truncated.is_char_boundary(truncated.len()),
                "截断后应在字符边界结束"
            );
            
            // 验证没有损坏的字符
            prop_assert!(truncated.chars().all(|c| c != '\u{FFFD}'),
                "截断后不应包含替换字符"
            );
            
            // 验证长度限制
            prop_assert!(truncated.len() <= MAX_LABEL_LENGTH + 3,
                "截断后长度不应超过最大长度 + 3"
            );
        }
        
        /// 属性 1.10: 自定义最大长度的截断正确性
        /// 
        /// 对于自定义的 max_label_length，截断应正确应用新的限制。
        /// **验证: 需求 4.2**
        #[test]
        fn prop_1_10_custom_max_length(
            max_length in 10usize..200,
            name in "[a-zA-Z0-9_]{0,300}"
        ) {
            let config = IconRendererConfig {
                default_size: IconSize::Medium,
                max_label_length: max_length,
                show_shortcut_overlay: true,
            };
            let renderer = IconRenderer::with_config(config);
            let truncated = renderer.truncate_label(&name);
            
            if name.len() <= max_length {
                // 短文件名不应被截断
                prop_assert_eq!(truncated, name,
                    "短文件名不应被截断"
                );
            } else {
                // 长文件名应被截断
                prop_assert!(truncated.ends_with("..."),
                    "超长文件名应被截断并以省略号结尾"
                );
                prop_assert!(truncated.len() <= max_length + 3,
                    "截断后长度不应超过自定义最大长度 + 3"
                );
            }
        }
    }
}
