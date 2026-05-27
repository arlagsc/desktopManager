//! 文件系统扫描器和图标渲染模块
//! 
//! 负责扫描桌面目录、提取文件元数据、缓存图标和渲染图标。
//! 
//! ## 模块组成
//! 
//! - `file_scanner`: 文件系统扫描器，扫描目录获取文件列表
//! - `icon_cache`: 图标缓存系统，LRU 缓存机制
//! - `icon_renderer`: 图标渲染器，渲染图标和文件名标签
//!
//! **验证: 需求 4.1-4.7**

mod file_scanner;
mod icon_cache;
mod icon_renderer;

pub use file_scanner::*;
pub use icon_cache::*;
pub use icon_renderer::*;
