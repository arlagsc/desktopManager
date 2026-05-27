//! 配置管理模块
//! 
//! 提供应用配置的加载、保存、验证和管理功能

mod app_config;
mod parser;
mod validator;

pub use app_config::{AppConfig, ConfigManager};
pub use parser::ConfigParser;
pub use validator::{ConfigValidator, ValidationError};
