/**
 * 规则引擎数据类型定义
 */

import type { FileType } from './icon';
import type { FenceId } from './fence';

/**
 * 规则 ID 类型
 */
export type RuleId = string;

/**
 * 匹配条件
 */
export type MatchCondition =
  | { type: 'extension'; extensions: string[] }
  | { type: 'wildcard'; pattern: string }
  | { type: 'file_type'; fileType: FileType }
  | { type: 'and'; left: MatchCondition; right: MatchCondition }
  | { type: 'or'; left: MatchCondition; right: MatchCondition };

/**
 * 创建扩展名匹配条件
 */
export function extensionCondition(...extensions: string[]): MatchCondition {
  return {
    type: 'extension',
    extensions: extensions.map((e) => e.toLowerCase().replace(/^\./, '')),
  };
}

/**
 * 创建通配符匹配条件
 */
export function wildcardCondition(pattern: string): MatchCondition {
  return { type: 'wildcard', pattern };
}

/**
 * 创建文件类型匹配条件
 */
export function fileTypeCondition(fileType: FileType): MatchCondition {
  return { type: 'file_type', fileType };
}

/**
 * 创建 AND 组合条件
 */
export function andCondition(left: MatchCondition, right: MatchCondition): MatchCondition {
  return { type: 'and', left, right };
}

/**
 * 创建 OR 组合条件
 */
export function orCondition(left: MatchCondition, right: MatchCondition): MatchCondition {
  return { type: 'or', left, right };
}

/**
 * 归类规则
 */
export interface ClassificationRule {
  /** 规则 ID */
  id: RuleId;
  /** 规则名称 */
  name: string;
  /** 匹配条件 */
  condition: MatchCondition;
  /** 目标栅栏 ID */
  targetFence: FenceId;
  /** 优先级（1-100） */
  priority: number;
  /** 是否启用 */
  enabled: boolean;
  /** 创建时间 */
  createdAt: string;
  /** 更新时间 */
  updatedAt: string;
}

/**
 * 默认优先级
 */
export const DEFAULT_RULE_PRIORITY = 50;

/**
 * 创建归类规则
 */
export function createRule(
  name: string,
  condition: MatchCondition,
  targetFence: FenceId,
  priority: number = DEFAULT_RULE_PRIORITY
): Omit<ClassificationRule, 'id' | 'createdAt' | 'updatedAt'> {
  return {
    name,
    condition,
    targetFence,
    priority: Math.max(1, Math.min(100, priority)),
    enabled: true,
  };
}

/**
 * 创建规则请求
 */
export interface CreateRuleRequest {
  /** 规则名称 */
  name: string;
  /** 匹配条件 */
  condition: MatchCondition;
  /** 目标栅栏 ID */
  targetFence: FenceId;
  /** 优先级 */
  priority?: number;
}

/**
 * 更新规则请求
 */
export interface UpdateRuleRequest {
  /** 规则名称 */
  name?: string;
  /** 匹配条件 */
  condition?: MatchCondition;
  /** 目标栅栏 ID */
  targetFence?: FenceId;
  /** 优先级 */
  priority?: number;
  /** 是否启用 */
  enabled?: boolean;
}

/**
 * 规则事件
 */
export type RuleEvent =
  | { type: 'created'; rule: ClassificationRule }
  | { type: 'updated'; ruleId: RuleId; changes: UpdateRuleRequest }
  | { type: 'deleted'; ruleId: RuleId }
  | { type: 'toggled'; ruleId: RuleId; enabled: boolean };

/**
 * 冲突类型
 * 
 * **验证: 需求 14.5-14.7**
 */
export type ConflictType = 'same_priority' | 'condition_overlap';

/**
 * 规则冲突信息
 * 
 * **验证: 需求 14.5-14.7**
 */
export interface RuleConflict {
  /** 规则 A ID */
  ruleIdA: RuleId;
  /** 规则 B ID */
  ruleIdB: RuleId;
  /** 规则 A 名称 */
  ruleNameA: string;
  /** 规则 B 名称 */
  ruleNameB: string;
  /** 规则 A 优先级 */
  priorityA: number;
  /** 规则 B 优先级 */
  priorityB: number;
  /** 规则 A 目标栅栏 */
  targetFenceA: FenceId;
  /** 规则 B 目标栅栏 */
  targetFenceB: FenceId;
  /** 冲突类型 */
  conflictType: ConflictType;
  /** 解决建议 */
  suggestion: string;
}

/**
 * 验证扩展名格式
 */
export function validateExtension(extension: string): { valid: boolean; normalized?: string; error?: string } {
  const normalized = extension.toLowerCase().replace(/^\./, '');
  
  if (normalized.length === 0) {
    return { valid: false, error: '扩展名不能为空' };
  }
  
  if (normalized.length > 20) {
    return { valid: false, error: '扩展名长度不能超过 20 个字符' };
  }
  
  const validPattern = /^[a-zA-Z0-9_-]+$/;
  if (!validPattern.test(normalized)) {
    return { valid: false, error: '扩展名只能包含字母、数字、下划线和连字符' };
  }
  
  return { valid: true, normalized };
}

/**
 * 批量验证和标准化扩展名
 */
export function normalizeExtensions(extensions: string[]): string[] {
  return extensions
    .map((e) => validateExtension(e))
    .filter((result) => result.valid)
    .map((result) => result.normalized!);
}

/**
 * 预定义规则模板
 */
export const RULE_TEMPLATES: Array<{ name: string; condition: MatchCondition; description: string }> = [
  {
    name: '文档归档',
    condition: fileTypeCondition('document'),
    description: '自动归类所有文档类型文件',
  },
  {
    name: '图片归档',
    condition: fileTypeCondition('image'),
    description: '自动归类所有图片类型文件',
  },
  {
    name: '视频归档',
    condition: fileTypeCondition('video'),
    description: '自动归类所有视频类型文件',
  },
  {
    name: '代码归档',
    condition: fileTypeCondition('code'),
    description: '自动归类所有代码文件',
  },
  {
    name: '下载文件',
    condition: extensionCondition('zip', 'rar', '7z', 'exe', 'msi'),
    description: '自动归类下载的压缩包和安装程序',
  },
];
