//! 待办事项数据模型
//! 
//! 定义待办事项相关的数据结构

use serde::{Deserialize, Serialize};

use super::{Id, Rect, generate_id};

/// 待办事项 ID 类型
pub type TodoId = Id;

/// 待办列表 ID 类型
pub type TodoListId = Id;

/// 待办事项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoItem {
    /// 唯一标识符
    pub id: TodoId,
    
    /// 所属列表 ID
    pub list_id: TodoListId,
    
    /// 任务文本
    pub text: String,
    
    /// 完成状态
    #[serde(default)]
    pub completed: bool,
    
    /// 优先级
    #[serde(default)]
    pub priority: Priority,
}

impl TodoItem {
    /// 创建新待办事项
    pub fn new(list_id: TodoListId, text: String) -> Self {
        Self {
            id: generate_id(),
            list_id,
            text,
            completed: false,
            priority: Priority::Medium,
        }
    }
    
    /// 创建带优先级的待办事项
    pub fn with_priority(list_id: TodoListId, text: String, priority: Priority) -> Self {
        Self {
            id: generate_id(),
            list_id,
            text,
            completed: false,
            priority,
        }
    }
    
    /// 切换完成状态
    pub fn toggle_completed(&mut self) {
        self.completed = !self.completed;
    }
}

/// 优先级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    /// 高优先级
    High,
    
    /// 中优先级（默认）
    #[default]
    Medium,
    
    /// 低优先级
    Low,
}

impl Priority {
    /// 获取优先级数值（用于排序）
    pub fn value(&self) -> u8 {
        match self {
            Priority::High => 3,
            Priority::Medium => 2,
            Priority::Low => 1,
        }
    }
}

/// 待办列表
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoList {
    /// 唯一标识符
    pub id: TodoListId,
    
    /// 标题
    pub title: String,
    
    /// 位置和尺寸
    pub position: Rect,
    
    /// 是否最小化
    #[serde(default)]
    pub is_minimized: bool,
    
    /// 所属显示器 ID
    #[serde(default)]
    pub monitor_id: u32,
    
    /// 排序模式
    #[serde(default)]
    pub sort_mode: TodoSortMode,
    
    /// 过滤模式
    #[serde(default)]
    pub filter_mode: TodoFilterMode,
    
    /// 待办事项列表
    #[serde(default)]
    pub items: Vec<TodoItem>,
}

impl TodoList {
    /// 创建新待办列表
    pub fn new(title: String, position: Rect) -> Self {
        Self {
            id: generate_id(),
            title,
            position,
            is_minimized: false,
            monitor_id: 0,
            sort_mode: TodoSortMode::default(),
            filter_mode: TodoFilterMode::default(),
            items: Vec::new(),
        }
    }
    
    /// 添加待办事项
    pub fn add_item(&mut self, text: String) -> &TodoItem {
        let item = TodoItem::new(self.id.clone(), text);
        self.items.push(item);
        self.items.last().unwrap()
    }
    
    /// 移除待办事项
    pub fn remove_item(&mut self, item_id: &TodoId) -> Option<TodoItem> {
        if let Some(pos) = self.items.iter().position(|item| &item.id == item_id) {
            Some(self.items.remove(pos))
        } else {
            None
        }
    }
    
    /// 获取待办事项
    pub fn get_item(&self, item_id: &TodoId) -> Option<&TodoItem> {
        self.items.iter().find(|item| &item.id == item_id)
    }
    
    /// 获取可变待办事项
    pub fn get_item_mut(&mut self, item_id: &TodoId) -> Option<&mut TodoItem> {
        self.items.iter_mut().find(|item| &item.id == item_id)
    }
    
    /// 获取未完成事项数量
    pub fn uncompleted_count(&self) -> usize {
        self.items.iter().filter(|item| !item.completed).count()
    }
    
    /// 切换最小化状态
    pub fn toggle_minimized(&mut self) {
        self.is_minimized = !self.is_minimized;
    }
    
    /// 应用排序
    pub fn apply_sort(&mut self) {
        match self.sort_mode {
            TodoSortMode::CreatedTime => {
                // 保持原始顺序
            }
            TodoSortMode::Priority => {
                self.items.sort_by(|a, b| {
                    b.priority.value().cmp(&a.priority.value())
                });
            }
            TodoSortMode::CompletionStatus => {
                self.items.sort_by(|a, b| {
                    a.completed.cmp(&b.completed)
                });
            }
        }
    }
    
    /// 应用过滤
    pub fn filter_items(&self) -> Vec<&TodoItem> {
        match self.filter_mode {
            TodoFilterMode::All => {
                self.items.iter().collect()
            }
            TodoFilterMode::Uncompleted => {
                self.items.iter().filter(|item| !item.completed).collect()
            }
        }
    }
}

/// 排序模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TodoSortMode {
    /// 按创建时间排序
    #[default]
    CreatedTime,
    
    /// 按优先级排序
    Priority,
    
    /// 按完成状态排序
    CompletionStatus,
}

/// 过滤模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TodoFilterMode {
    /// 显示全部
    #[default]
    All,
    
    /// 仅显示未完成
    Uncompleted,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_todo_item_creation() {
        let item = TodoItem::new("list-1".to_string(), "完成任务".to_string());
        
        assert!(!item.id.is_empty());
        assert_eq!(item.text, "完成任务");
        assert!(!item.completed);
        assert_eq!(item.priority, Priority::Medium);
    }
    
    #[test]
    fn test_todo_item_toggle() {
        let mut item = TodoItem::new("list-1".to_string(), "任务".to_string());
        
        item.toggle_completed();
        assert!(item.completed);
        
        item.toggle_completed();
        assert!(!item.completed);
    }
    
    #[test]
    fn test_todo_list_operations() {
        let mut list = TodoList::new("我的待办".to_string(), Rect::new(100, 100, 300, 400));
        
        // 添加事项
        let item_id = list.add_item("任务1".to_string()).id.clone();
        assert_eq!(list.items.len(), 1);
        
        // 切换完成状态
        list.get_item_mut(&item_id).unwrap().toggle_completed();
        assert!(list.get_item(&item_id).unwrap().completed);
        
        // 移除事项
        list.remove_item(&item_id);
        assert_eq!(list.items.len(), 0);
    }
    
    #[test]
    fn test_todo_list_sort() {
        let mut list = TodoList::new("测试".to_string(), Rect::new(100, 100, 300, 400));
        
        list.add_item("低优先级".to_string());
        list.items[0].priority = Priority::Low;
        
        list.add_item("高优先级".to_string());
        list.items[1].priority = Priority::High;
        
        list.add_item("中优先级".to_string());
        list.items[2].priority = Priority::Medium;
        
        list.sort_mode = TodoSortMode::Priority;
        list.apply_sort();
        
        assert_eq!(list.items[0].priority, Priority::High);
        assert_eq!(list.items[1].priority, Priority::Medium);
        assert_eq!(list.items[2].priority, Priority::Low);
    }
    
    #[test]
    fn test_todo_list_filter() {
        let mut list = TodoList::new("测试".to_string(), Rect::new(100, 100, 300, 400));
        
        list.add_item("未完成1".to_string());
        list.add_item("已完成".to_string());
        list.items[1].completed = true;
        list.add_item("未完成2".to_string());
        
        list.filter_mode = TodoFilterMode::Uncompleted;
        let filtered = list.filter_items();
        
        assert_eq!(filtered.len(), 2);
    }
}
