/**
 * 应用配置数据类型定义
 */

import type { Color, IconSize } from './common';
import type { ClassificationRule } from './rule';

/**
 * 窗口配置
 */
export interface WindowConfig {
  /** 是否透明背景 */
  transparent: boolean;
  /** 是否启用点击穿透 */
  clickThrough: boolean;
}

/**
 * 默认窗口配置
 */
export const DEFAULT_WINDOW_CONFIG: WindowConfig = {
  transparent: true,
  clickThrough: true,
};

/**
 * 栅栏配置
 */
export interface FencesConfig {
  /** 默认透明度 (0.0 - 1.0) */
  defaultOpacity: number;
  /** 悬停透明度 (0.0 - 1.0) */
  hoverOpacity: number;
  /** 默认背景颜色 */
  defaultBackgroundColor: Color;
  /** 标题栏高度 */
  titleBarHeight: number;
}

/**
 * 默认栅栏配置
 */
export const DEFAULT_FENCES_CONFIG: FencesConfig = {
  defaultOpacity: 0.2,
  hoverOpacity: 0.4,
  defaultBackgroundColor: { r: 0, g: 0, b: 0, a: 255 },
  titleBarHeight: 24,
};

/**
 * 图标配置
 */
export interface IconsConfig {
  /** 默认图标尺寸 */
  defaultSize: IconSize;
  /** 标签最大长度 */
  labelMaxLength: number;
  /** 最大图标数量 */
  maxIcons: number;
}

/**
 * 默认图标配置
 */
export const DEFAULT_ICONS_CONFIG: IconsConfig = {
  defaultSize: 'medium',
  labelMaxLength: 255,
  maxIcons: 1000,
};

/**
 * 文件监控配置
 */
export interface FileWatcherConfig {
  /** 是否启用监控 */
  enabled: boolean;
  /** 轮询间隔（毫秒） */
  pollingIntervalMs: number;
  /** 事件去抖时间（毫秒） */
  debounceMs: number;
}

/**
 * 默认文件监控配置
 */
export const DEFAULT_FILE_WATCHER_CONFIG: FileWatcherConfig = {
  enabled: true,
  pollingIntervalMs: 2000,
  debounceMs: 200,
};

/**
 * Todo API 配置
 */
export interface TodoApiConfig {
  /** 是否启用 API 服务 */
  enabled: boolean;
  /** 监听端口 */
  port: number;
  /** API 密钥 */
  apiKey: string;
}

/**
 * 默认 Todo API 配置
 */
export const DEFAULT_TODO_API_CONFIG: TodoApiConfig = {
  enabled: true,
  port: 8080,
  apiKey: '',
};

/**
 * 快捷键配置
 */
export interface ShortcutsConfig {
  /** 创建栅栏 */
  createFence: string;
  /** 刷新 */
  refresh: string;
  /** 全选 */
  selectAll: string;
  /** 删除 */
  delete: string;
  /** 重命名 */
  rename: string;
  /** 搜索 */
  search: string;
  /** 自定义快捷键 */
  custom: Record<string, string>;
}

/**
 * 默认快捷键配置
 */
export const DEFAULT_SHORTCUTS_CONFIG: ShortcutsConfig = {
  createFence: 'Ctrl+Shift+N',
  refresh: 'F5',
  selectAll: 'Ctrl+A',
  delete: 'Delete',
  rename: 'F2',
  search: 'Ctrl+F',
  custom: {},
};

/**
 * 最大自定义快捷键数量
 */
export const MAX_CUSTOM_SHORTCUTS = 20;

/**
 * 应用配置
 */
export interface AppConfig {
  /** 配置版本 */
  version: string;
  /** 窗口配置 */
  window: WindowConfig;
  /** 栅栏配置 */
  fences: FencesConfig;
  /** 图标配置 */
  icons: IconsConfig;
  /** 文件监控配置 */
  fileWatcher: FileWatcherConfig;
  /** Todo API 配置 */
  todoApi: TodoApiConfig;
  /** 快捷键配置 */
  shortcuts: ShortcutsConfig;
  /** 归类规则列表 */
  rules: ClassificationRule[];
}

/**
 * 默认应用配置
 */
export const DEFAULT_APP_CONFIG: AppConfig = {
  version: '1.0.0',
  window: DEFAULT_WINDOW_CONFIG,
  fences: DEFAULT_FENCES_CONFIG,
  icons: DEFAULT_ICONS_CONFIG,
  fileWatcher: DEFAULT_FILE_WATCHER_CONFIG,
  todoApi: DEFAULT_TODO_API_CONFIG,
  shortcuts: DEFAULT_SHORTCUTS_CONFIG,
  rules: [],
};

/**
 * 配置验证结果
 */
export interface ConfigValidation {
  /** 是否有效 */
  isValid: boolean;
  /** 错误信息列表 */
  errors: string[];
  /** 警告信息列表 */
  warnings: string[];
}

/**
 * 验证配置
 */
export function validateConfig(config: AppConfig): ConfigValidation {
  const errors: string[] = [];
  const warnings: string[] = [];

  // 验证端口
  if (config.todoApi.port < 1024 || config.todoApi.port > 65535) {
    errors.push(`端口号 ${config.todoApi.port} 无效，必须在 1024-65535 范围内`);
  }

  // 验证透明度范围
  if (config.fences.defaultOpacity < 0 || config.fences.defaultOpacity > 1) {
    errors.push('默认透明度必须在 0.0-1.0 范围内');
  }

  if (config.fences.hoverOpacity < 0 || config.fences.hoverOpacity > 1) {
    errors.push('悬停透明度必须在 0.0-1.0 范围内');
  }

  // 验证自定义快捷键数量
  const customCount = Object.keys(config.shortcuts.custom).length;
  if (customCount > MAX_CUSTOM_SHORTCUTS) {
    warnings.push(`自定义快捷键数量超过限制 (${customCount})，将忽略多余的快捷键`);
  }

  // 验证规则数量
  if (config.rules.length > 100) {
    warnings.push('归类规则数量较多，可能影响性能');
  }

  return {
    isValid: errors.length === 0,
    errors,
    warnings,
  };
}

/**
 * 生成随机 API 密钥
 */
export function generateApiKey(): string {
  const timestamp = Date.now();
  const random = Math.random().toString(36).substring(2, 10);
  return `sk_${timestamp.toString(16)}_${random}`;
}

/**
 * 检查是否为系统保留快捷键
 */
export function isSystemShortcut(shortcut: string): boolean {
  const systemShortcuts = ['Ctrl+C', 'Ctrl+V', 'Ctrl+X', 'Ctrl+Z', 'Ctrl+Y', 'Alt+F4'];
  return systemShortcuts.includes(shortcut);
}
