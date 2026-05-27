//! 配置解析器
//! 
//! 提供 JSON 配置文件的解析和生成功能

use std::path::Path;
use std::io::{Read, Write};
use serde::{de::DeserializeOwned, Serialize};

use crate::error::{AppError, Result};

/// 配置解析器
/// 
/// 负责解析 JSON 格式的配置文件，并提供格式化输出功能
pub struct ConfigParser;

impl ConfigParser {
    /// 从文件解析配置
    /// 
    /// 读取指定路径的 JSON 文件并解析为配置对象
    /// 
    /// # 参数
    /// - `path`: 配置文件路径
    /// 
    /// # 返回
    /// - 成功返回解析后的配置对象
    /// - 失败返回包含错误类型和位置信息的错误
    pub fn parse_file<T: DeserializeOwned>(path: &Path) -> Result<T> {
        // 检查文件是否存在
        if !path.exists() {
            return Err(AppError::Config(format!(
                "配置文件不存在: {:?}",
                path
            )));
        }
        
        // 读取文件内容
        let mut file = std::fs::File::open(path)?;
        let mut content = String::new();
        file.read_to_string(&mut content)?;
        
        // 解析 JSON
        Self::parse_str(&content)
    }
    
    /// 从字符串解析配置
    /// 
    /// 解析 JSON 格式的字符串为配置对象
    /// 
    /// # 参数
    /// - `content`: JSON 格式的配置字符串
    /// 
    /// # 返回
    /// - 成功返回解析后的配置对象
    /// - 失败返回包含错误类型和位置信息的错误
    pub fn parse_str<T: DeserializeOwned>(content: &str) -> Result<T> {
        serde_json::from_str(content).map_err(|e| {
            // 提供更详细的错误信息
            let error_msg = if e.is_syntax() {
                let (line, column) = Self::get_error_position(content, &e);
                format!(
                    "JSON 语法错误 (行 {}, 列 {}): {}",
                    line, column, e
                )
            } else {
                format!("JSON 解析错误: {}", e)
            };
            
            AppError::Config(error_msg)
        })
    }
    
    /// 保存配置到文件
    /// 
    /// 将配置对象序列化为 JSON 并保存到指定文件
    /// 
    /// # 参数
    /// - `path`: 配置文件路径
    /// - `config`: 配置对象
    /// 
    /// # 格式
    /// - UTF-8 编码
    /// - 2 个空格缩进
    /// - 包含尾部换行符
    pub fn save_file<T: Serialize>(path: &Path, config: &T) -> Result<()> {
        // 确保目录存在
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        
        // 序列化为 JSON
        let content = Self::to_string(config)?;
        
        // 写入文件
        let mut file = std::fs::File::create(path)?;
        file.write_all(content.as_bytes())?;
        
        Ok(())
    }
    
    /// 将配置序列化为字符串
    /// 
    /// # 格式
    /// - UTF-8 编码
    /// - 2 个空格缩进
    /// - 包含尾部换行符
    pub fn to_string<T: Serialize>(config: &T) -> Result<String> {
        let mut content = serde_json::to_string_pretty(config)?;
        content.push('\n'); // 添加尾部换行符
        Ok(content)
    }
    
    /// 验证往返一致性
    /// 
    /// 对配置对象执行 序列化 -> 解析 -> 再序列化 操作，
    /// 验证结果是否产生字段值和类型完全相同的等效对象
    /// 
    /// # 参数
    /// - `config`: 要验证的配置对象
    /// 
    /// # 返回
    /// - 成功返回 true
    /// - 失败返回 false
    pub fn verify_round_trip<T: Serialize + DeserializeOwned + PartialEq>(config: &T) -> bool {
        // 第一次序列化
        let json1 = match serde_json::to_string(config) {
            Ok(j) => j,
            Err(_) => return false,
        };
        
        // 解析回来
        let parsed: T = match serde_json::from_str(&json1) {
            Ok(p) => p,
            Err(_) => return false,
        };
        
        // 验证是否相等
        if config != &parsed {
            return false;
        }
        
        // 第二次序列化
        let json2 = match serde_json::to_string(&parsed) {
            Ok(j) => j,
            Err(_) => return false,
        };
        
        // 验证两次序列化结果是否一致
        json1 == json2
    }
    
    /// 获取 JSON 错误的行列位置
    fn get_error_position(content: &str, error: &serde_json::Error) -> (usize, usize) {
        // 从错误信息中尝试提取位置
        let error_str = error.to_string();
        
        // 默认返回第1行第1列
        let mut line = 1;
        let mut column = 1;
        
        // 简单解析错误消息中的行号
        if let Some(pos) = error_str.find("line ") {
            let rest = &error_str[pos + 5..];
            if let Some(end) = rest.find(',') {
                if let Ok(l) = rest[..end].parse::<usize>() {
                    line = l;
                }
            }
        }
        
        if let Some(pos) = error_str.find("column ") {
            let rest = &error_str[pos + 7..];
            if let Some(end) = rest.find(|c: char| !c.is_ascii_digit()) {
                if let Ok(c) = rest[..end].parse::<usize>() {
                    column = c;
                }
            }
        }
        
        (line, column)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    use serde::{Deserialize, Serialize};
    
    #[derive(Debug, Serialize, Deserialize, PartialEq)]
    struct TestConfig {
        name: String,
        value: i32,
        nested: NestedConfig,
    }
    
    #[derive(Debug, Serialize, Deserialize, PartialEq)]
    struct NestedConfig {
        enabled: bool,
        items: Vec<String>,
    }
    
    #[test]
    fn test_parse_valid_json() {
        let json = r#"
        {
            "name": "test",
            "value": 42,
            "nested": {
                "enabled": true,
                "items": ["a", "b", "c"]
            }
        }
        "#;
        
        let config: TestConfig = ConfigParser::parse_str(json).unwrap();
        assert_eq!(config.name, "test");
        assert_eq!(config.value, 42);
        assert!(config.nested.enabled);
    }
    
    #[test]
    fn test_parse_invalid_json() {
        let json = r#"
        {
            "name": "test",
            "value": "not a number"
        }
        "#;
        
        let result: Result<TestConfig> = ConfigParser::parse_str(json);
        assert!(result.is_err());
        
        if let Err(AppError::Config(msg)) = result {
            assert!(msg.contains("解析错误") || msg.contains("类型"));
        }
    }
    
    #[test]
    fn test_save_and_load_file() {
        let config = TestConfig {
            name: "test".to_string(),
            value: 42,
            nested: NestedConfig {
                enabled: true,
                items: vec!["a".to_string(), "b".to_string()],
            },
        };
        
        let mut temp_file = NamedTempFile::new().unwrap();
        let path = temp_file.path();
        
        // 保存
        ConfigParser::save_file(path, &config).unwrap();
        
        // 加载
        let loaded: TestConfig = ConfigParser::parse_file(path).unwrap();
        assert_eq!(config, loaded);
    }
    
    #[test]
    fn test_round_trip_verification() {
        let config = TestConfig {
            name: "test".to_string(),
            value: 42,
            nested: NestedConfig {
                enabled: true,
                items: vec!["a".to_string()],
            },
        };
        
        assert!(ConfigParser::verify_round_trip(&config));
    }
    
    #[test]
    fn test_utf8_encoding() {
        let config = TestConfig {
            name: "中文测试".to_string(),
            value: 42,
            nested: NestedConfig {
                enabled: true,
                items: vec!["你好".to_string(), "世界".to_string()],
            },
        };
        
        let json = ConfigParser::to_string(&config).unwrap();
        assert!(json.contains("中文测试"));
        assert!(json.contains("你好"));
        
        let parsed: TestConfig = ConfigParser::parse_str(&json).unwrap();
        assert_eq!(config, parsed);
    }
    
    #[test]
    fn test_pretty_print_format() {
        let config = TestConfig {
            name: "test".to_string(),
            value: 42,
            nested: NestedConfig {
                enabled: true,
                items: vec![],
            },
        };
        
        let json = ConfigParser::to_string(&config).unwrap();
        
        // 验证使用 2 空格缩进
        assert!(json.contains("  \"name\""));
        assert!(json.ends_with('\n'));
    }
    
    #[test]
    fn test_file_not_found() {
        let result: Result<TestConfig> = ConfigParser::parse_file(Path::new("/nonexistent/path.json"));
        assert!(result.is_err());
        
        if let Err(AppError::Config(msg)) = result {
            assert!(msg.contains("不存在"));
        }
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;
    use serde::{Deserialize, Serialize};
    
    /// **Feature: desktop-fences-manager, Property 26: 配置序列化往返**
    /// 
    /// 对于任意有效的配置对象，序列化后再反序列化产生字段值和类型完全相同的等效对象。
    /// **验证: 需求 25.5**
    
    // 测试用的配置结构体，涵盖各种数据类型
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    struct ArbitraryConfig {
        name: String,
        value: i32,
        enabled: bool,
        opacity: f32,
        items: Vec<String>,
        nested: Option<NestedArbitrary>,
    }
    
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    struct NestedArbitrary {
        key: String,
        count: u64,
    }
    
    // 为 ArbitraryConfig 实现 Arbitrary trait
    impl Arbitrary for ArbitraryConfig {
        type Parameters = ();
        type Strategy = BoxedStrategy<Self>;
        
        fn arbitrary_with(_args: Self::Parameters) -> Self::Strategy {
            (
                // 生成合理的字符串（限制长度和字符范围以确保 JSON 有效）
                "[a-zA-Z0-9_\\-\\u4e00-\\u9fa5]{0,50}",
                // i32 值范围
                any::<i32>(),
                // 布尔值
                any::<bool>(),
                // 透明度值 (0.0 - 1.0)
                0.0f32..1.0f32,
                // 字符串向量
                proptest::collection::vec("[a-zA-Z0-9_]{0,20}", 0..10),
                // 可选的嵌套结构
                proptest::option::of((
                    "[a-zA-Z0-9_]{0,20}",
                    any::<u64>(),
                ).prop_map(|(key, count)| NestedArbitrary { key, count })),
            )
                .prop_map(|(name, value, enabled, opacity, items, nested)| {
                    ArbitraryConfig {
                        name,
                        value,
                        enabled,
                        opacity,
                        items,
                        nested,
                    }
                })
                .boxed()
        }
    }
    
    proptest! {
        /// 属性 26: 配置序列化往返
        /// 
        /// 验证对于任意有效的配置对象，序列化后再反序列化产生字段值和类型完全相同的等效对象。
        /// 这确保了配置持久化和加载的一致性。
        /// **验证: 需求 25.5**
        #[test]
        fn prop_26_config_round_trip(config: ArbitraryConfig) {
            // 第一次序列化
            let json1 = ConfigParser::to_string(&config)
                .expect("序列化不应失败");
            
            // 反序列化
            let parsed: ArbitraryConfig = ConfigParser::parse_str(&json1)
                .expect("反序列化不应失败");
            
            // 验证字段值完全相同（使用引用避免移动问题）
            prop_assert_eq!(&config.name, &parsed.name);
            prop_assert_eq!(&config.value, &parsed.value);
            prop_assert_eq!(&config.enabled, &parsed.enabled);
            // 对于浮点数，由于 JSON 序列化可能有精度损失，使用近似比较
            prop_assert!((config.opacity - parsed.opacity).abs() < 1e-6);
            prop_assert_eq!(&config.items, &parsed.items);
            prop_assert_eq!(&config.nested, &parsed.nested);
            
            // 第二次序列化，验证序列化结果一致
            let json2 = ConfigParser::to_string(&parsed)
                .expect("第二次序列化不应失败");
            prop_assert_eq!(json1, json2);
        }
        
        /// 属性 26 扩展：验证序列化结果包含 UTF-8 编码的中文字符
        /// **验证: 需求 25.5**
        #[test]
        fn prop_26_utf8_encoding(name in "[a-zA-Z0-9_\\u4e00-\\u9fa5]{1,20}") {
            let config = ArbitraryConfig {
                name: name.clone(),
                value: 42,
                enabled: true,
                opacity: 0.5,
                items: vec![],
                nested: None,
            };
            
            let json = ConfigParser::to_string(&config)
                .expect("序列化不应失败");
            
            // 验证中文字符被正确编码
            prop_assert!(json.contains(&name), "JSON 应包含原始中文字符");
            
            // 反序列化并验证
            let parsed: ArbitraryConfig = ConfigParser::parse_str(&json)
                .expect("反序列化不应失败");
            prop_assert_eq!(name, parsed.name);
        }
        
        /// 属性 26 扩展：验证 2 空格缩进格式
        /// **验证: 需求 25.3**
        #[test]
        fn prop_26_pretty_print_format(config: ArbitraryConfig) {
            let json = ConfigParser::to_string(&config)
                .expect("序列化不应失败");
            
            // 验证使用 2 空格缩进（检查嵌套对象的缩进）
            if config.nested.is_some() || !config.items.is_empty() {
                // 嵌套结构应该有缩进
                prop_assert!(
                    json.contains("  \"") || json.contains("  ["),
                    "JSON 应使用 2 空格缩进"
                );
            }
            
            // 验证尾部换行符
            prop_assert!(json.ends_with('\n'), "JSON 应以换行符结尾");
        }
        
        /// 属性 26 扩展：验证文件保存和加载的往返一致性
        /// **验证: 需求 25.5**
        #[test]
        fn prop_26_file_round_trip(config: ArbitraryConfig) {
            use tempfile::NamedTempFile;
            
            let temp_file = NamedTempFile::new().expect("创建临时文件失败");
            let path = temp_file.path();
            
            // 保存到文件
            ConfigParser::save_file(path, &config)
                .expect("保存文件不应失败");
            
            // 从文件加载
            let loaded: ArbitraryConfig = ConfigParser::parse_file(path)
                .expect("加载文件不应失败");
            
            // 验证一致性
            prop_assert_eq!(config.name, loaded.name);
            prop_assert_eq!(config.value, loaded.value);
            prop_assert_eq!(config.enabled, loaded.enabled);
            prop_assert!((config.opacity - loaded.opacity).abs() < 1e-6);
            prop_assert_eq!(config.items, loaded.items);
            prop_assert_eq!(config.nested, loaded.nested);
        }
    }
}
