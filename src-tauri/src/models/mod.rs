// 核心数据模型模块
// 定义 Desktop Fences Manager 的核心数据结构

pub mod fence;
pub mod icon;
pub mod todo;
pub mod rule;
pub mod config;
pub mod common;

// 重导出常用类型
pub use fence::*;
pub use icon::*;
pub use todo::*;
pub use rule::*;
pub use config::*;
pub use common::*;
