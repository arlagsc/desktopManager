//! 规则引擎模块
//! 
//! 提供文件自动归类规则匹配功能
//! 
//! **验证: 需求 14.1-14.8, 15.1-15.5**

mod matcher;
mod engine;

#[cfg(test)]
mod matcher_proptest;

pub use matcher::*;
pub use engine::*;
