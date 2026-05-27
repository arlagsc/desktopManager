//! Desktop Fences Manager 库入口
//!
//! 提供桌面图标管理的核心功能。

// 防止未使用代码警告（开发阶段）
#![allow(dead_code)]

pub mod models;
pub mod ipc;
pub mod config;
pub mod database;
pub mod error;
pub mod platform;
pub mod scanner;
pub mod rule_engine;
pub mod watcher;
pub mod api;

// 重导出常用类型
pub use error::{AppError, Result};
pub use watcher::{FileWatcher, WatcherConfig, WatcherState, WatcherError};
