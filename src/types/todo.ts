/**
 * 待办事项数据类型定义
 */

import type { Rect } from './common';

/**
 * 待办事项 ID 类型
 */
export type TodoId = string;

/**
 * 待办列表 ID 类型
 */
export type TodoListId = string;

/**
 * 优先级枚举
 */
export type Priority = 'high' | 'medium' | 'low';

/**
 * 优先级配置
 */
export const PRIORITY_CONFIG: Record<Priority, { value: number; color: string; label: string }> = {
  high: { value: 3, color: '#FF4444', label: '高' },
  medium: { value: 2, color: '#FFA500', label: '中' },
  low: { value: 1, color: '#4CAF50', label: '低' },
};

/**
 * 待办事项实体
 */
export interface TodoItem {
  /** 唯一标识符 */
  id: TodoId;
  /** 任务文本 */
  text: string;
  /** 完成状态 */
  completed: boolean;
  /** 优先级 */
  priority: Priority;
  /** 创建时间 */
  createdAt: string;
  /** 更新时间 */
  updatedAt: string;
  /** 所属列表 ID */
  listId: TodoListId;
}

/**
 * 创建待办事项
 */
export function createTodoItem(
  text: string,
  listId: TodoListId,
  priority: Priority = 'medium'
): Omit<TodoItem, 'id' | 'createdAt' | 'updatedAt'> {
  return {
    text,
    completed: false,
    priority,
    listId,
  };
}

/**
 * 排序模式
 */
export type TodoSortMode = 'created_time' | 'priority' | 'completion_status';

/**
 * 过滤模式
 */
export type TodoFilterMode = 'all' | 'uncompleted';

/**
 * 待办列表实体
 */
export interface TodoList {
  /** 唯一标识符 */
  id: TodoListId;
  /** 列表标题 */
  title: string;
  /** 待办事项列表 */
  items: TodoItem[];
  /** 位置和尺寸 */
  bounds: Rect;
  /** 是否最小化 */
  isMinimized: boolean;
  /** 所属显示器 ID */
  monitorId: number;
  /** 排序模式 */
  sortMode: TodoSortMode;
  /** 过滤模式 */
  filterMode: TodoFilterMode;
  /** 创建时间 */
  createdAt: string;
  /** 更新时间 */
  updatedAt: string;
}

/**
 * 最大待办事项数量
 */
export const MAX_TODO_ITEMS = 100;

/**
 * 创建待办列表
 */
export function createTodoList(
  title: string,
  bounds: Rect,
  monitorId: number
): Omit<TodoList, 'id' | 'items' | 'createdAt' | 'updatedAt'> {
  return {
    title,
    bounds,
    isMinimized: false,
    monitorId,
    sortMode: 'created_time',
    filterMode: 'all',
  };
}

/**
 * 待办列表统计
 */
export interface TodoListStats {
  /** 总数 */
  total: number;
  /** 已完成数 */
  completed: number;
  /** 未完成数 */
  uncompleted: number;
}

/**
 * 计算待办列表统计
 */
export function calculateTodoStats(items: TodoItem[]): TodoListStats {
  const total = items.length;
  const completed = items.filter((item) => item.completed).length;
  return {
    total,
    completed,
    uncompleted: total - completed,
  };
}

/**
 * 获取过滤后的待办事项
 */
export function getFilteredItems(list: TodoList): TodoItem[] {
  let items = [...list.items];

  // 应用过滤
  if (list.filterMode === 'uncompleted') {
    items = items.filter((item) => !item.completed);
  }

  // 应用排序
  items.sort((a, b) => {
    switch (list.sortMode) {
      case 'created_time':
        return new Date(a.createdAt).getTime() - new Date(b.createdAt).getTime();
      
      case 'priority':
        return PRIORITY_CONFIG[b.priority].value - PRIORITY_CONFIG[a.priority].value;
      
      case 'completion_status':
        // 未完成的排在前面，同状态按优先级排
        if (a.completed !== b.completed) {
          return a.completed ? 1 : -1;
        }
        return PRIORITY_CONFIG[b.priority].value - PRIORITY_CONFIG[a.priority].value;
      
      default:
        return 0;
    }
  });

  return items;
}

/**
 * 创建待办事项请求
 */
export interface CreateTodoRequest {
  /** 任务文本 */
  text: string;
  /** 优先级 */
  priority?: Priority;
  /** 所属列表 ID */
  listId: TodoListId;
}

/**
 * 更新待办事项请求
 */
export interface UpdateTodoRequest {
  /** 任务文本 */
  text?: string;
  /** 完成状态 */
  completed?: boolean;
  /** 优先级 */
  priority?: Priority;
}

/**
 * 待办事项事件
 */
export type TodoEvent =
  | { type: 'created'; listId: TodoListId; item: TodoItem }
  | { type: 'updated'; listId: TodoListId; itemId: TodoId; changes: UpdateTodoRequest }
  | { type: 'deleted'; listId: TodoListId; itemId: TodoId }
  | { type: 'completed_changed'; listId: TodoListId; itemId: TodoId; completed: boolean }
  | { type: 'list_created'; list: TodoList }
  | { type: 'list_deleted'; listId: TodoListId }
  | { type: 'list_renamed'; listId: TodoListId; oldTitle: string; newTitle: string };
