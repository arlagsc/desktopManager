/**
 * 栅栏数据类型定义
 */

import type { Rect, Color, SortRule } from './common';
import type { IconId } from './icon';

/**
 * 栅栏 ID 类型
 */
export type FenceId = string;

/**
 * 缩放边缘枚举
 */
export type ResizeEdge =
  | 'top'
  | 'bottom'
  | 'left'
  | 'right'
  | 'top_left'
  | 'top_right'
  | 'bottom_left'
  | 'bottom_right';

/**
 * 栅栏实体
 */
export interface Fence {
  /** 唯一标识符 */
  id: FenceId;
  /** 栅栏名称 */
  name: string;
  /** 位置和尺寸 */
  bounds: Rect;
  /** 折叠状态 */
  isCollapsed: boolean;
  /** 折叠前的高度 */
  expandedHeight: number;
  /** 所属显示器 ID */
  monitorId: number;
  /** 图标 ID 列表 */
  icons: IconId[];
  /** 排序规则 */
  sortRule: SortRule;
  /** 自动归类规则 ID 列表 */
  autoRules: string[];
  /** 背景颜色 */
  backgroundColor: Color;
  /** 标题栏高度 */
  titleBarHeight: number;
  /** 创建时间 */
  createdAt: string;
  /** 更新时间 */
  updatedAt: string;
}

/**
 * 创建栅栏
 */
export function createFence(
  name: string,
  bounds: Rect,
  monitorId: number
): Omit<Fence, 'id' | 'createdAt' | 'updatedAt'> {
  return {
    name,
    bounds,
    isCollapsed: false,
    expandedHeight: bounds.height,
    monitorId,
    icons: [],
    sortRule: 'name_asc',
    autoRules: [],
    backgroundColor: { r: 0, g: 0, b: 0, a: 51 }, // 20% 透明度
    titleBarHeight: 24,
  };
}

/**
 * 获取当前高度
 */
export function getCurrentHeight(fence: Fence): number {
  return fence.isCollapsed ? fence.titleBarHeight : fence.bounds.height;
}

/**
 * 栅栏配置
 */
export interface FenceConfig {
  /** 默认背景颜色 */
  defaultBackground: Color;
  /** 默认标题栏高度 */
  titleBarHeight: number;
  /** 最小宽度 */
  minWidth: number;
  /** 最小高度 */
  minHeight: number;
  /** 最大宽度 */
  maxWidth: number;
  /** 最大高度 */
  maxHeight: number;
  /** 默认透明度 */
  defaultOpacity: number;
  /** 悬停透明度 */
  hoverOpacity: number;
}

/**
 * 默认栅栏配置
 */
export const DEFAULT_FENCE_CONFIG: FenceConfig = {
  defaultBackground: { r: 0, g: 0, b: 0, a: 255 },
  titleBarHeight: 24,
  minWidth: 120,
  minHeight: 80,
  maxWidth: 3840,
  maxHeight: 2160,
  defaultOpacity: 0.2,
  hoverOpacity: 0.4,
};

/**
 * 创建栅栏请求
 */
export interface CreateFenceRequest {
  /** 栅栏名称 */
  name: string;
  /** 初始位置和尺寸 */
  bounds: Rect;
  /** 所属显示器 ID */
  monitorId: number;
}

/**
 * 栅栏事件
 */
export type FenceEvent =
  | { type: 'created'; id: FenceId; fence: Fence }
  | { type: 'deleted'; id: FenceId }
  | { type: 'moved'; id: FenceId; oldPosition: [number, number]; newPosition: [number, number] }
  | { type: 'resized'; id: FenceId; oldBounds: Rect; newBounds: Rect }
  | { type: 'collapsed'; id: FenceId; isCollapsed: boolean }
  | { type: 'renamed'; id: FenceId; oldName: string; newName: string }
  | { type: 'icon_added'; fenceId: FenceId; iconId: IconId }
  | { type: 'icon_removed'; fenceId: FenceId; iconId: IconId };

/**
 * 检查点是否在标题栏区域
 */
export function isInTitleBar(fence: Fence, x: number, y: number): boolean {
  return (
    x >= fence.bounds.x &&
    x <= fence.bounds.x + fence.bounds.width &&
    y >= fence.bounds.y &&
    y <= fence.bounds.y + fence.titleBarHeight
  );
}

/**
 * 检测缩放边缘
 */
export function getResizeEdge(fence: Fence, x: number, y: number, threshold: number = 8): ResizeEdge | null {
  const left = fence.bounds.x;
  const right = fence.bounds.x + fence.bounds.width;
  const top = fence.bounds.y;
  const bottom = fence.bounds.y + fence.bounds.height;

  const nearLeft = x >= left - threshold && x <= left + threshold;
  const nearRight = x >= right - threshold && x <= right + threshold;
  const nearTop = y >= top - threshold && y <= top + threshold;
  const nearBottom = y >= bottom - threshold && y <= bottom + threshold;

  if (nearLeft && nearTop) return 'top_left';
  if (nearRight && nearTop) return 'top_right';
  if (nearLeft && nearBottom) return 'bottom_left';
  if (nearRight && nearBottom) return 'bottom_right';
  if (nearLeft) return 'left';
  if (nearRight) return 'right';
  if (nearTop) return 'top';
  if (nearBottom) return 'bottom';
  
  return null;
}

/**
 * 验证栅栏名称
 * 允许字符：中英文、数字、下划线、连字符、空格、括号
 */
export function validateFenceName(name: string): { valid: boolean; error?: string } {
  if (name.length === 0) {
    return { valid: false, error: '栅栏名称不能为空' };
  }
  if (name.length > 50) {
    return { valid: false, error: '栅栏名称长度不能超过 50 个字符' };
  }
  
  // 正则：允许中英文、数字、下划线、连字符、空格、中英文括号
  const validPattern = /^[\u4e00-\u9fa5a-zA-Z0-9_\- ()（）]+$/;
  if (!validPattern.test(name)) {
    return { valid: false, error: '栅栏名称只能包含中英文字符、数字、下划线、连字符、空格和括号' };
  }
  
  return { valid: true };
}

/**
 * 生成唯一名称
 */
export function ensureUniqueName(name: string, existingNames: string[]): string {
  if (!existingNames.includes(name)) {
    return name;
  }
  
  let counter = 2;
  while (existingNames.includes(`${name} ${counter}`)) {
    counter++;
  }
  
  return `${name} ${counter}`;
}
