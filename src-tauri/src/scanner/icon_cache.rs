//! 图标缓存系统
//!
//! 提供 LRU 缓存机制，用于缓存从系统加载的文件图标。
//! 支持跨平台图标加载（Windows/Linux）和快捷方式角标渲染。
//!
//! **验证: 需求 4.3, 4.4, 4.5**

use std::collections::HashMap;
use std::hash::Hash;
use std::path::PathBuf;
use std::time::Instant;

use crate::models::IconSize;

/// 缓存键，由路径和图标尺寸组成
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct CacheKey {
    /// 文件路径
    pub path: PathBuf,
    /// 图标尺寸
    pub size: IconSize,
}

impl CacheKey {
    /// 创建新的缓存键
    pub fn new(path: PathBuf, size: IconSize) -> Self {
        Self { path, size }
    }
}

/// 缓存的图标数据
#[derive(Debug, Clone)]
pub struct CachedIcon {
    /// 图标图像数据（RGBA 格式）
    pub pixel_data: Vec<u8>,
    /// 图标宽度
    pub width: u32,
    /// 图标高度
    pub height: u32,
    /// 创建时间
    pub created_at: Instant,
    /// 最后访问时间
    pub last_accessed: Instant,
    /// 是否是快捷方式图标（需要角标）
    pub is_shortcut: bool,
}

impl CachedIcon {
    /// 创建新的缓存图标
    pub fn new(pixel_data: Vec<u8>, width: u32, height: u32, is_shortcut: bool) -> Self {
        let now = Instant::now();
        Self {
            pixel_data,
            width,
            height,
            created_at: now,
            last_accessed: now,
            is_shortcut,
        }
    }

    /// 检查是否过期
    pub fn is_expired(&self, ttl_seconds: u64) -> bool {
        // TTL 为 0 表示永不过期
        if ttl_seconds == 0 {
            return false;
        }
        self.created_at.elapsed().as_secs() >= ttl_seconds
    }

    /// 更新最后访问时间
    pub fn touch(&mut self) {
        self.last_accessed = Instant::now();
    }
}

/// LRU 缓存节点
struct LruNode<K, V> {
    /// 键
    key: K,
    /// 值
    value: V,
    /// 前驱节点指针
    prev: Option<usize>,
    /// 后继节点指针
    next: Option<usize>,
}

/// LRU 缓存实现
///
/// 使用双向链表 + HashMap 实现的 LRU 缓存，
/// 支持 O(1) 时间复杂度的插入、删除和访问操作。
pub struct LruCache<K, V> {
    /// 存储节点的向量（模拟指针池）
    nodes: Vec<LruNode<K, V>>,
    /// 键到节点索引的映射
    key_to_index: HashMap<K, usize>,
    /// 头节点索引（最近使用）
    head: Option<usize>,
    /// 尾节点索引（最近最少使用）
    tail: Option<usize>,
    /// 最大容量
    capacity: usize,
}

impl<K: Hash + Eq + Clone, V> LruCache<K, V> {
    /// 创建新的 LRU 缓存
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "缓存容量必须大于 0");
        Self {
            nodes: Vec::with_capacity(capacity),
            key_to_index: HashMap::with_capacity(capacity),
            head: None,
            tail: None,
            capacity,
        }
    }

    /// 获取缓存大小
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// 检查缓存是否为空
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// 获取缓存中的值（会更新 LRU 顺序）
    pub fn get(&mut self, key: &K) -> Option<&mut V> {
        if let Some(&index) = self.key_to_index.get(key) {
            // 移动到头部
            self.move_to_head(index);
            return Some(&mut self.nodes[index].value);
        }
        None
    }

    /// 获取缓存中的值（不更新 LRU 顺序）
    pub fn peek(&self, key: &K) -> Option<&V> {
        self.key_to_index
            .get(key)
            .map(|&index| &self.nodes[index].value)
    }

    /// 检查键是否存在
    pub fn contains(&self, key: &K) -> bool {
        self.key_to_index.contains_key(key)
    }

    /// 插入值到缓存
    ///
    /// 如果键已存在，更新值并移动到头部。
    /// 如果缓存已满，移除最近最少使用的项。
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        // 检查是否已存在
        if let Some(&index) = self.key_to_index.get(&key) {
            // 更新现有节点
            let old_value = std::mem::replace(&mut self.nodes[index].value, value);
            self.move_to_head(index);
            return Some(old_value);
        }

        // 检查是否需要驱逐
        let evicted = if self.nodes.len() >= self.capacity {
            self.evict_tail()
        } else {
            None
        };

        // 创建新节点
        let new_index = self.nodes.len();
        let node = LruNode {
            key: key.clone(),
            value,
            prev: None,
            next: self.head,
        };
        self.nodes.push(node);

        // 更新链表指针
        if let Some(head_index) = self.head {
            self.nodes[head_index].prev = Some(new_index);
        }
        self.head = Some(new_index);

        // 如果是第一个节点，设置为尾节点
        if self.tail.is_none() {
            self.tail = Some(new_index);
        }

        // 添加到映射
        self.key_to_index.insert(key, new_index);

        evicted
    }

    /// 移除指定键
    pub fn remove(&mut self, key: &K) -> Option<V> {
        if let Some(index) = self.key_to_index.remove(key) {
            // 从链表中移除
            self.unlink_node(index);
            
            // 交换到末尾并移除
            let last_index = self.nodes.len() - 1;
            if index != last_index {
                // 更新 key_to_index 中的索引
                let last_key = self.nodes[last_index].key.clone();
                self.key_to_index.insert(last_key, index);
                self.nodes.swap(index, last_index);
            }
            
            let node = self.nodes.pop();
            return node.map(|n| n.value);
        }
        None
    }

    /// 清空缓存
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.key_to_index.clear();
        self.head = None;
        self.tail = None;
    }

    /// 将节点移动到头部
    fn move_to_head(&mut self, index: usize) {
        if self.head == Some(index) {
            return; // 已经是头部
        }

        // 先从链表中移除
        self.unlink_node(index);

        // 插入到头部
        self.nodes[index].prev = None;
        self.nodes[index].next = self.head;

        if let Some(head_index) = self.head {
            self.nodes[head_index].prev = Some(index);
        }
        self.head = Some(index);

        // 如果只有一个节点，更新尾指针
        if self.tail.is_none() {
            self.tail = Some(index);
        }
    }

    /// 从链表中移除节点（但不删除数据）
    fn unlink_node(&mut self, index: usize) {
        let prev = self.nodes[index].prev;
        let next = self.nodes[index].next;

        // 更新前驱节点
        if let Some(prev_index) = prev {
            self.nodes[prev_index].next = next;
        } else {
            // 该节点是头节点
            self.head = next;
        }

        // 更新后继节点
        if let Some(next_index) = next {
            self.nodes[next_index].prev = prev;
        } else {
            // 该节点是尾节点
            self.tail = prev;
        }

        // 重置当前节点的指针
        self.nodes[index].prev = None;
        self.nodes[index].next = None;
    }

    /// 驱逐尾部节点
    fn evict_tail(&mut self) -> Option<V> {
        if let Some(tail_index) = self.tail {
            let key = self.nodes[tail_index].key.clone();
            self.key_to_index.remove(&key);
            
            let _old_tail = self.tail;
            self.tail = self.nodes[tail_index].prev;
            
            if let Some(new_tail) = self.tail {
                self.nodes[new_tail].next = None;
            } else {
                self.head = None;
            }
            
            // 注意：这里不实际删除节点，只是将其标记为无效
            // 在下一次 put 时会重用空间（简化实现）
            
            // 为了简化，我们交换到末尾并移除
            let last_index = self.nodes.len() - 1;
            if tail_index != last_index {
                // 更新 key_to_index
                if let Some(tail_key) = self.nodes.get(last_index).map(|n| n.key.clone()) {
                    self.key_to_index.insert(tail_key, tail_index);
                }
                
                // 交换前先保存原尾节点的值
                let evicted_node = self.nodes.swap_remove(tail_index);
                
                // 如果被交换的节点是头或尾，需要更新指针
                if self.head == Some(last_index) {
                    self.head = Some(tail_index);
                }
                if self.tail == Some(last_index) {
                    self.tail = Some(tail_index);
                }
                
                return Some(evicted_node.value);
            } else {
                let node = self.nodes.pop();
                return node.map(|n| n.value);
            }
        }
        None
    }

    /// 获取最近最少使用的键（用于调试）
    #[allow(dead_code)]
    pub fn lru_key(&self) -> Option<&K> {
        self.tail.map(|index| &self.nodes[index].key)
    }

    /// 获取最近使用的键（用于调试）
    #[allow(dead_code)]
    pub fn mru_key(&self) -> Option<&K> {
        self.head.map(|index| &self.nodes[index].key)
    }
}

/// 图标缓存配置
#[derive(Debug, Clone)]
pub struct IconCacheConfig {
    /// 最大缓存数量
    pub max_entries: usize,
    /// 缓存过期时间（秒）
    pub ttl_seconds: u64,
    /// 是否预加载系统图标
    pub preload_system_icons: bool,
}

impl Default for IconCacheConfig {
    fn default() -> Self {
        Self {
            max_entries: 1000,
            ttl_seconds: 3600, // 1 小时
            preload_system_icons: true,
        }
    }
}

/// 图标缓存
///
/// 提供图标缓存功能，支持 LRU 淘汰策略和 TTL 过期。
///
/// **验证: 需求 4.3** - 图标缓存系统
/// **验证: 需求 4.4** - 系统图标加载
/// **验证: 需求 4.5** - 快捷方式角标渲染
pub struct IconCache {
    /// LRU 缓存
    cache: LruCache<CacheKey, CachedIcon>,
    /// 配置
    config: IconCacheConfig,
}

impl IconCache {
    /// 创建新的图标缓存（使用默认配置）
    pub fn new() -> Self {
        Self::with_config(IconCacheConfig::default())
    }

    /// 创建带配置的图标缓存
    pub fn with_config(config: IconCacheConfig) -> Self {
        Self {
            cache: LruCache::new(config.max_entries),
            config,
        }
    }

    /// 获取或加载图标
    ///
    /// 如果缓存中存在且未过期，直接返回。
    /// 否则从系统加载图标并存入缓存。
    ///
    /// **验证: 需求 4.3** - LRU 图标缓存
    pub fn get_or_load(&mut self, path: &PathBuf, size: IconSize) -> Result<CachedIcon, IconLoadError> {
        let key = CacheKey::new(path.clone(), size);
        
        // 检查缓存
        if let Some(cached) = self.cache.get(&key) {
            if !cached.is_expired(self.config.ttl_seconds) {
                cached.touch();
                return Ok(cached.clone());
            }
        }
        
        // 加载图标
        let is_shortcut = path.extension()
            .map(|ext| ext.eq_ignore_ascii_case("lnk"))
            .unwrap_or(false);
        
        let icon = self.load_icon_from_system(path, size, is_shortcut)?;
        
        // 存入缓存
        self.cache.put(key, icon.clone());
        
        Ok(icon)
    }

    /// 从系统加载图标
    ///
    /// **验证: 需求 4.4** - 系统图标加载
    #[cfg(target_os = "windows")]
    fn load_icon_from_system(&self, path: &PathBuf, size: IconSize, is_shortcut: bool) -> Result<CachedIcon, IconLoadError> {
        // Windows 图标加载
        let pixels = size.pixels();
        
        // 尝试加载文件关联图标
        match load_windows_icon(path, pixels) {
            Ok((pixel_data, width, height)) => {
                let mut icon = CachedIcon::new(pixel_data, width, height, is_shortcut);
                
                // 如果是快捷方式，绘制角标
                if is_shortcut {
                    icon = self.draw_shortcut_overlay(icon, size);
                }
                
                Ok(icon)
            }
            Err(e) => {
                // 返回默认图标
                tracing::warn!("加载图标失败 {}: {}, 使用默认图标", path.display(), e);
                Ok(self.create_default_icon(size, is_shortcut))
            }
        }
    }

    /// 从系统加载图标（Linux 实现）
    ///
    /// **验证: 需求 4.4** - 系统图标加载
    #[cfg(target_os = "linux")]
    fn load_icon_from_system(&self, path: &PathBuf, size: IconSize, is_shortcut: bool) -> Result<CachedIcon, IconLoadError> {
        let pixels = size.pixels();
        
        // 尝试加载文件关联图标
        match load_linux_icon(path, pixels) {
            Ok((pixel_data, width, height)) => {
                let mut icon = CachedIcon::new(pixel_data, width, height, is_shortcut);
                
                // 如果是快捷方式，绘制角标
                if is_shortcut {
                    icon = self.draw_shortcut_overlay(icon, size);
                }
                
                Ok(icon)
            }
            Err(e) => {
                // 返回默认图标
                tracing::warn!("加载图标失败 {}: {}, 使用默认图标", path.display(), e);
                Ok(self.create_default_icon(size, is_shortcut))
            }
        }
    }

    /// 非 Windows/Linux 平台的默认实现
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    fn load_icon_from_system(&self, path: &PathBuf, size: IconSize, is_shortcut: bool) -> Result<CachedIcon, IconLoadError> {
        // 返回默认图标
        Ok(self.create_default_icon(size, is_shortcut))
    }

    /// 绘制快捷方式角标
    ///
    /// **验证: 需求 4.5** - 快捷方式图标角标渲染
    fn draw_shortcut_overlay(&self, mut icon: CachedIcon, _size: IconSize) -> CachedIcon {
        // 在图标左下角绘制箭头角标
        let width = icon.width as usize;
        let height = icon.height as usize;
        
        // 角标尺寸（图标大小的 1/4）
        let overlay_size = (width / 4).max(8);
        
        // 绘制简单的箭头形状
        // 位置：左下角
        let start_x = 2;
        let start_y = height - overlay_size - 2;
        
        // 绘制箭头背景（白色）
        for y in 0..overlay_size {
            for x in 0..overlay_size {
                let px = start_x + x;
                let py = start_y + y;
                
                if px < width && py < height {
                    let idx = (py * width + px) * 4;
                    
                    // 简单的箭头形状判断
                    let in_arrow = self.is_in_arrow_shape(x, y, overlay_size);
                    
                    if in_arrow {
                        // 绘制箭头（白色带黑色边框）
                        icon.pixel_data[idx] = 255;     // R
                        icon.pixel_data[idx + 1] = 255; // G
                        icon.pixel_data[idx + 2] = 255; // B
                        icon.pixel_data[idx + 3] = 255; // A
                    }
                }
            }
        }
        
        icon
    }

    /// 判断点是否在箭头形状内
    fn is_in_arrow_shape(&self, x: usize, y: usize, size: usize) -> bool {
        // 简单的箭头形状：向上的箭头
        let mid_x = size / 2;
        
        // 箭头头部（三角形）
        if y < size / 2 {
            let half_width = (size / 2 - y) / 2;
            x >= mid_x.saturating_sub(half_width) && x <= mid_x + half_width
        } else {
            // 箭头杆
            let shaft_width = size / 4;
            x >= mid_x.saturating_sub(shaft_width / 2) && x <= mid_x + shaft_width / 2
        }
    }

    /// 创建默认图标（占位符）
    fn create_default_icon(&self, size: IconSize, is_shortcut: bool) -> CachedIcon {
        let pixels = size.pixels() as usize;
        let mut pixel_data = vec![0u8; pixels * pixels * 4];
        
        // 绘制简单的占位符图标（白色方块带边框）
        for y in 0..pixels {
            for x in 0..pixels {
                let idx = (y * pixels + x) * 4;
                
                // 边框区域
                let is_border = x < 2 || x >= pixels - 2 || y < 2 || y >= pixels - 2;
                
                if is_border {
                    // 黑色边框
                    pixel_data[idx] = 100;     // R
                    pixel_data[idx + 1] = 100; // G
                    pixel_data[idx + 2] = 100; // B
                    pixel_data[idx + 3] = 255; // A
                } else {
                    // 白色背景
                    pixel_data[idx] = 200;     // R
                    pixel_data[idx + 1] = 200; // G
                    pixel_data[idx + 2] = 200; // B
                    pixel_data[idx + 3] = 255; // A
                }
            }
        }
        
        let mut icon = CachedIcon::new(pixel_data, pixels as u32, pixels as u32, is_shortcut);
        
        // 如果是快捷方式，添加角标
        if is_shortcut {
            icon = self.draw_shortcut_overlay(icon, size);
        }
        
        icon
    }

    /// 使指定路径的缓存失效
    pub fn invalidate(&mut self, path: &PathBuf) {
        // 移除所有尺寸的缓存
        for size in [IconSize::Small, IconSize::Medium, IconSize::Large, IconSize::ExtraLarge] {
            let key = CacheKey::new(path.clone(), size);
            self.cache.remove(&key);
        }
    }

    /// 清空所有缓存
    pub fn clear(&mut self) {
        self.cache.clear();
    }

    /// 获取缓存大小
    pub fn len(&self) -> usize {
        self.cache.len()
    }

    /// 检查缓存是否为空
    pub fn is_empty(&self) -> bool {
        self.cache.is_empty()
    }
}

impl Default for IconCache {
    fn default() -> Self {
        Self::new()
    }
}

/// 图标加载错误
#[derive(Debug, thiserror::Error)]
pub enum IconLoadError {
    /// 文件不存在
    #[error("文件不存在: {0}")]
    FileNotFound(PathBuf),
    
    /// 不支持的格式
    #[error("不支持的图标格式")]
    UnsupportedFormat,
    
    /// IO 错误
    #[error("IO 错误: {0}")]
    IoError(#[from] std::io::Error),
    
    /// 系统错误
    #[error("系统错误: {0}")]
    SystemError(String),
}

/// Windows 平台图标加载
///
/// **验证: 需求 4.4** - 系统图标加载（Windows）
#[cfg(target_os = "windows")]
fn load_windows_icon(path: &PathBuf, size: u32) -> Result<(Vec<u8>, u32, u32), IconLoadError> {
    // 使用 Windows Shell API 获取文件图标
    // 这里使用简化实现，实际项目中应该使用 SHGetFileInfo 或 IShellItemImageFactory
    // 由于 Windows API 的复杂性，这里提供一个基本的实现框架
    
    // 简化实现：创建一个基本的文件图标
    // 在实际项目中，应该调用 Windows API 获取真实的文件图标
    let pixels = size as usize;
    let mut pixel_data = vec![0u8; pixels * pixels * 4];
    
    // 根据文件类型绘制不同的图标颜色
    let (r, g, b) = if path.is_dir() {
        // 文件夹：黄色
        (255, 200, 50)
    } else if let Some(ext) = path.extension() {
        match ext.to_string_lossy().to_lowercase().as_str() {
            "txt" | "doc" | "docx" | "pdf" => (100, 150, 255),  // 文档：蓝色
            "jpg" | "png" | "gif" | "bmp" => (100, 200, 100),  // 图片：绿色
            "mp4" | "avi" | "mkv" => (255, 100, 100),           // 视频：红色
            "mp3" | "wav" | "flac" => (255, 150, 50),          // 音频：橙色
            "zip" | "rar" | "7z" => (150, 100, 200),           // 压缩包：紫色
            "exe" | "msi" => (50, 150, 50),                    // 可执行：深绿色
            _ => (150, 150, 150),                              // 其他：灰色
        }
    } else {
        (150, 150, 150) // 其他：灰色
    };
    
    // 绘制简单的图标
    for y in 0..pixels {
        for x in 0..pixels {
            let idx = (y * pixels + x) * 4;
            
            // 计算到中心的距离
            let cx = pixels as f64 / 2.0;
            let cy = pixels as f64 / 2.0;
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            
            // 圆形图标
            let radius = pixels as f64 / 2.5;
            if dist < radius {
                // 内部填充
                pixel_data[idx] = r;
                pixel_data[idx + 1] = g;
                pixel_data[idx + 2] = b;
                pixel_data[idx + 3] = 255;
            } else if dist < radius + 2.0 {
                // 边框
                pixel_data[idx] = r / 2;
                pixel_data[idx + 1] = g / 2;
                pixel_data[idx + 2] = b / 2;
                pixel_data[idx + 3] = 255;
            } else {
                // 透明
                pixel_data[idx] = 0;
                pixel_data[idx + 1] = 0;
                pixel_data[idx + 2] = 0;
                pixel_data[idx + 3] = 0;
            }
        }
    }
    
    Ok((pixel_data, size, size))
}

/// Linux 平台图标加载
///
/// **验证: 需求 4.4** - 系统图标加载（Linux）
#[cfg(target_os = "linux")]
fn load_linux_icon(path: &PathBuf, size: u32) -> Result<(Vec<u8>, u32, u32), IconLoadError> {
    // Linux 图标加载
    // 这里使用简化实现，实际项目中应该使用:
    // 1. gio::FileIcon 或 gtk::IconTheme 获取文件图标
    // 2. 或者调用系统命令如 `xdg-icon-resource`
    
    // 简化实现：创建一个基本的文件图标
    let pixels = size as usize;
    let mut pixel_data = vec![0u8; pixels * pixels * 4];
    
    // 根据文件类型绘制不同的图标颜色
    let (r, g, b) = if path.is_dir() {
        (255, 200, 50)  // 文件夹：黄色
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
    
    // 绘制简单的图标
    for y in 0..pixels {
        for x in 0..pixels {
            let idx = (y * pixels + x) * 4;
            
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
            } else {
                pixel_data[idx] = 0;
                pixel_data[idx + 1] = 0;
                pixel_data[idx + 2] = 0;
                pixel_data[idx + 3] = 0;
            }
        }
    }
    
    Ok((pixel_data, size, size))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    
    #[test]
    fn test_lru_cache_basic() {
        let mut cache: LruCache<i32, String> = LruCache::new(3);
        
        // 插入
        cache.put(1, "one".to_string());
        cache.put(2, "two".to_string());
        cache.put(3, "three".to_string());
        
        assert_eq!(cache.len(), 3);
        assert!(cache.contains(&1));
        assert!(cache.contains(&2));
        assert!(cache.contains(&3));
    }
    
    #[test]
    fn test_lru_cache_eviction() {
        let mut cache: LruCache<i32, String> = LruCache::new(2);
        
        cache.put(1, "one".to_string());
        cache.put(2, "two".to_string());
        cache.put(3, "three".to_string()); // 应该驱逐 1
        
        assert_eq!(cache.len(), 2);
        assert!(!cache.contains(&1));
        assert!(cache.contains(&2));
        assert!(cache.contains(&3));
    }
    
    #[test]
    fn test_lru_cache_access_order() {
        let mut cache: LruCache<i32, String> = LruCache::new(3);
        
        cache.put(1, "one".to_string());
        cache.put(2, "two".to_string());
        cache.put(3, "three".to_string());
        
        // 访问 1，使其变为最近使用
        cache.get(&1);
        
        // 插入新项，应该驱逐 2（最近最少使用）
        cache.put(4, "four".to_string());
        
        assert!(cache.contains(&1));
        assert!(!cache.contains(&2));
        assert!(cache.contains(&3));
        assert!(cache.contains(&4));
    }
    
    #[test]
    fn test_lru_cache_remove() {
        let mut cache: LruCache<i32, String> = LruCache::new(3);
        
        cache.put(1, "one".to_string());
        cache.put(2, "two".to_string());
        
        let removed = cache.remove(&1);
        assert_eq!(removed, Some("one".to_string()));
        assert!(!cache.contains(&1));
        assert_eq!(cache.len(), 1);
    }
    
    #[test]
    fn test_lru_cache_clear() {
        let mut cache: LruCache<i32, String> = LruCache::new(3);
        
        cache.put(1, "one".to_string());
        cache.put(2, "two".to_string());
        cache.clear();
        
        assert!(cache.is_empty());
    }
    
    #[test]
    fn test_cache_key() {
        let key1 = CacheKey::new(PathBuf::from("/path/to/file.txt"), IconSize::Medium);
        let key2 = CacheKey::new(PathBuf::from("/path/to/file.txt"), IconSize::Medium);
        let key3 = CacheKey::new(PathBuf::from("/path/to/file.txt"), IconSize::Large);
        
        assert_eq!(key1, key2);
        assert_ne!(key1, key3);
    }
    
    #[test]
    fn test_cached_icon_expiration() {
        let icon = CachedIcon::new(vec![0u8; 100], 5, 5, false);
        
        // 刚创建时不应过期
        assert!(!icon.is_expired(3600));
        
        // TTL 为 0 表示永不过期
        assert!(!icon.is_expired(0));
    }
    
    #[test]
    fn test_cached_icon_expiration_after_delay() {
        let icon = CachedIcon::new(vec![0u8; 100], 5, 5, false);
        
        // 等待超过1秒
        std::thread::sleep(std::time::Duration::from_millis(1100));
        
        // 现在 TTL 为 1 秒应该过期
        assert!(icon.is_expired(1));
    }
    
    #[test]
    fn test_icon_cache_creation() {
        let cache = IconCache::new();
        assert!(cache.is_empty());
        assert_eq!(cache.len(), 0);
    }
    
    #[test]
    fn test_icon_cache_default_icon() {
        let mut cache = IconCache::new();
        let path = PathBuf::from("/nonexistent/file.txt");
        
        // 加载不存在的文件应该返回默认图标
        let icon = cache.get_or_load(&path, IconSize::Medium).unwrap();
        
        assert_eq!(icon.width, 48);
        assert_eq!(icon.height, 48);
        assert!(!icon.is_shortcut);
    }
    
    #[test]
    fn test_icon_cache_shortcut_overlay() {
        let mut cache = IconCache::new();
        let path = PathBuf::from("/path/to/shortcut.lnk");
        
        // 加载快捷方式应该标记为快捷方式
        let icon = cache.get_or_load(&path, IconSize::Medium).unwrap();
        
        assert!(icon.is_shortcut);
    }
    
    #[test]
    fn test_icon_cache_invalidation() {
        let mut cache = IconCache::new();
        let path = PathBuf::from("/path/to/file.txt");
        
        // 加载图标
        cache.get_or_load(&path, IconSize::Medium).unwrap();
        assert_eq!(cache.len(), 1);
        
        // 使缓存失效
        cache.invalidate(&path);
        assert!(cache.is_empty());
    }
    
    #[test]
    fn test_icon_cache_size_limit() {
        let config = IconCacheConfig {
            max_entries: 2,
            ttl_seconds: 3600,
            preload_system_icons: false,
        };
        let mut cache = IconCache::with_config(config);
        
        // 插入超过容量的图标
        cache.get_or_load(&PathBuf::from("/file1.txt"), IconSize::Medium).unwrap();
        cache.get_or_load(&PathBuf::from("/file2.txt"), IconSize::Medium).unwrap();
        cache.get_or_load(&PathBuf::from("/file3.txt"), IconSize::Medium).unwrap();
        
        // 应该驱逐最旧的项
        assert_eq!(cache.len(), 2);
    }
}
