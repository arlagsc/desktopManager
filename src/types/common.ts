/**
 * 通用数据类型定义
 * 包含位置、尺寸、颜色等基础类型
 */

/**
 * 位置坐标
 */
export interface Position {
  /** X 坐标 */
  x: number;
  /** Y 坐标 */
  y: number;
}

/**
 * 创建位置对象
 */
export function position(x: number, y: number): Position {
  return { x, y };
}

/**
 * 原点位置
 */
export const ORIGIN: Position = { x: 0, y: 0 };

/**
 * 矩形区域
 */
export interface Rect {
  /** X 坐标 */
  x: number;
  /** Y 坐标 */
  y: number;
  /** 宽度 */
  width: number;
  /** 高度 */
  height: number;
}

/**
 * 创建矩形对象
 */
export function rect(x: number, y: number, width: number, height: number): Rect {
  return { x, y, width, height };
}

/**
 * 检查点是否在矩形内
 */
export function rectContainsPoint(rect: Rect, point: Position): boolean {
  return (
    point.x >= rect.x &&
    point.x <= rect.x + rect.width &&
    point.y >= rect.y &&
    point.y <= rect.y + rect.height
  );
}

/**
 * 检查两个矩形是否相交
 */
export function rectsIntersect(a: Rect, b: Rect): boolean {
  return (
    a.x < b.x + b.width &&
    a.x + a.width > b.x &&
    a.y < b.y + b.height &&
    a.y + a.height > b.y
  );
}

/**
 * RGBA 颜色
 */
export interface Color {
  /** 红色分量 (0-255) */
  r: number;
  /** 绿色分量 (0-255) */
  g: number;
  /** 蓝色分量 (0-255) */
  b: number;
  /** Alpha 透明度 (0-255) */
  a: number;
}

/**
 * 创建颜色对象
 */
export function color(r: number, g: number, b: number, a: number = 255): Color {
  return { r, g, b, a };
}

/**
 * 从十六进制字符串创建颜色
 * 支持格式: "#RRGGBB", "#RRGGBBAA", "RRGGBB", "RRGGBBAA"
 */
export function colorFromHex(hex: string): Color | null {
  const cleaned = hex.replace('#', '');
  
  if (cleaned.length === 6) {
    const r = parseInt(cleaned.slice(0, 2), 16);
    const g = parseInt(cleaned.slice(2, 4), 16);
    const b = parseInt(cleaned.slice(4, 6), 16);
    if (isNaN(r) || isNaN(g) || isNaN(b)) return null;
    return { r, g, b, a: 255 };
  }
  
  if (cleaned.length === 8) {
    const r = parseInt(cleaned.slice(0, 2), 16);
    const g = parseInt(cleaned.slice(2, 4), 16);
    const b = parseInt(cleaned.slice(4, 6), 16);
    const a = parseInt(cleaned.slice(6, 8), 16);
    if (isNaN(r) || isNaN(g) || isNaN(b) || isNaN(a)) return null;
    return { r, g, b, a };
  }
  
  return null;
}

/**
 * 颜色转十六进制字符串
 */
export function colorToHex(color: Color): string {
  const hex = (n: number) => n.toString(16).padStart(2, '0').toUpperCase();
  if (color.a === 255) {
    return `#${hex(color.r)}${hex(color.g)}${hex(color.b)}`;
  }
  return `#${hex(color.r)}${hex(color.g)}${hex(color.b)}${hex(color.a)}`;
}

/**
 * 预定义颜色
 */
export const COLORS = {
  BLACK: color(0, 0, 0),
  WHITE: color(255, 255, 255),
  TRANSPARENT: color(0, 0, 0, 0),
};

/**
 * 图标尺寸枚举
 */
export type IconSize = 'small' | 'medium' | 'large' | 'extra_large';

/**
 * 图标尺寸像素映射
 */
export const ICON_SIZE_PIXELS: Record<IconSize, number> = {
  small: 32,
  medium: 48,
  large: 64,
  extra_large: 96,
};

/**
 * 获取图标尺寸像素值
 */
export function getIconSizePixels(size: IconSize): number {
  return ICON_SIZE_PIXELS[size];
}

/**
 * 从像素值获取图标尺寸
 */
export function getIconSizeFromPixels(pixels: number): IconSize {
  if (pixels <= 39) return 'small';
  if (pixels <= 55) return 'medium';
  if (pixels <= 79) return 'large';
  return 'extra_large';
}

/**
 * 显示器信息
 */
export interface MonitorInfo {
  /** 显示器 ID */
  id: number;
  /** 显示器名称 */
  name: string;
  /** 显示器边界 */
  bounds: Rect;
  /** 工作区域（排除任务栏等） */
  workArea: Rect;
  /** 是否为主显示器 */
  isPrimary: boolean;
  /** 缩放比例 (DPI) */
  scaleFactor: number;
}

/**
 * 排序规则枚举
 */
export type SortRule =
  | 'name_asc'
  | 'name_desc'
  | 'type_asc'
  | 'type_desc'
  | 'size_asc'
  | 'size_desc'
  | 'modified_asc'
  | 'modified_desc';

/**
 * 默认排序规则
 */
export const DEFAULT_SORT_RULE: SortRule = 'name_asc';
