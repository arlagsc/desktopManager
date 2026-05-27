/**
 * 图标排序功能
 * 
 * 提供多种排序方式和排序 Store。
 * 
 * **验证: 需求 7.1-7.6**
 */

import { defineStore } from 'pinia';
import { ref, computed } from 'vue';
import type { DesktopIcon, IconId, FileType } from '../../../types';

/**
 * 排序方式枚举
 */
export type SortBy = 'name' | 'type' | 'size' | 'modifiedAt';

/**
 * 排序方向
 */
export type SortDirection = 'asc' | 'desc';

/**
 * 排序配置
 */
export interface SortConfig {
  /** 排序方式 */
  sortBy: SortBy;
  /** 排序方向 */
  direction: SortDirection;
}

/**
 * 排序配置默认值
 */
export const DEFAULT_SORT_CONFIG: SortConfig = {
  sortBy: 'name',
  direction: 'asc',
};

/**
 * 获取文件扩展名
 */
export function getFileExtension(filename: string): string {
  const lastDot = filename.lastIndexOf('.');
  if (lastDot === -1 || lastDot === 0) {
    return '';
  }
  return filename.slice(lastDot + 1).toLowerCase();
}

/**
 * 比较文件名（不区分大小写）
 * 
 * **验证: 需求 7.1**
 */
export function compareNames(a: string, b: string): number {
  return a.localeCompare(b, undefined, { sensitivity: 'base' });
}

/**
 * 比较文件类型（按扩展名分组）
 * 
 * **验证: 需求 7.2**
 */
export function compareTypes(
  aExt: string,
  bExt: string,
  aName: string,
  bName: string
): number {
  // 先按扩展名排序
  const extCompare = aExt.localeCompare(bExt, undefined, { sensitivity: 'base' });
  if (extCompare !== 0) {
    return extCompare;
  }
  // 相同扩展名按文件名排序
  return compareNames(aName, bName);
}

/**
 * 比较文件大小
 * 
 * **验证: 需求 7.3**
 */
export function compareSizes(
  aSize: number,
  bSize: number,
  aName: string,
  bName: string
): number {
  // 默认降序（大文件在前）
  if (aSize !== bSize) {
    return bSize - aSize;
  }
  // 相同大小按文件名排序
  return compareNames(aName, bName);
}

/**
 * 比较修改时间
 * 
 * **验证: 需求 7.4**
 */
export function compareModifiedTimes(
  aTime: string,
  bTime: string,
  aName: string,
  bName: string
): number {
  // 默认降序（最新文件在前）
  const timeA = new Date(aTime).getTime();
  const timeB = new Date(bTime).getTime();
  
  if (timeA !== timeB) {
    return timeB - timeA;
  }
  // 相同时间按文件名排序
  return compareNames(aName, bName);
}

/**
 * 对图标数组进行排序
 * 
 * 根据 SortConfig 对图标进行排序，返回新的排序后的数组。
 * 
 * **验证: 需求 7.1-7.6**
 */
export function sortIcons(icons: DesktopIcon[], config: SortConfig): DesktopIcon[] {
  const { sortBy, direction } = config;
  
  // 创建副本避免修改原数组
  const sorted = [...icons];
  
  sorted.sort((a, b) => {
    let result: number;
    
    switch (sortBy) {
      case 'name':
        result = compareNames(a.name, b.name);
        break;
        
      case 'type':
        result = compareTypes(
          getFileExtension(a.name),
          getFileExtension(b.name),
          a.name,
          b.name
        );
        break;
        
      case 'size':
        result = compareSizes(a.fileSize, b.fileSize, a.name, b.name);
        break;
        
      case 'modifiedAt':
        result = compareModifiedTimes(a.modifiedAt, b.modifiedAt, a.name, b.name);
        break;
        
      default:
        result = compareNames(a.name, b.name);
    }
    
    // 根据排序方向调整结果
    // 注意：按大小和修改时间排序时，默认已经是降序
    // 所以升序时需要反转
    if (sortBy === 'size' || sortBy === 'modifiedAt') {
      return direction === 'asc' ? -result : result;
    }
    
    // 按名称和类型排序时，默认是升序
    return direction === 'asc' ? result : -result;
  });
  
  return sorted;
}

/**
 * 获取排序后的图标位置
 * 
 * 根据排序结果重新计算图标位置（网格布局）。
 */
export function getSortedIconPositions(
  icons: DesktopIcon[],
  config: SortConfig,
  containerWidth: number,
  iconWidth: number = 80,
  iconHeight: number = 80,
  gap: number = 10,
  startX: number = 10,
  startY: number = 10
): Map<IconId, { x: number; y: number }> {
  const sorted = sortIcons(icons, config);
  const positions = new Map<IconId, { x: number; y: number }>();
  
  const iconsPerRow = Math.floor((containerWidth - startX) / (iconWidth + gap));
  
  sorted.forEach((icon, index) => {
    const row = Math.floor(index / iconsPerRow);
    const col = index % iconsPerRow;
    
    positions.set(icon.id, {
      x: startX + col * (iconWidth + gap),
      y: startY + row * (iconHeight + gap),
    });
  });
  
  return positions;
}

/**
 * 排序 Store
 * 
 * 管理排序配置和状态。
 * 
 * **验证: 需求 7.1-7.6**
 */
export const useSortStore = defineStore('sort', () => {
  // 状态
  const sortBy = ref<SortBy>(DEFAULT_SORT_CONFIG.sortBy);
  const direction = ref<SortDirection>(DEFAULT_SORT_CONFIG.direction);
  
  // 计算属性
  const config = computed<SortConfig>(() => ({
    sortBy: sortBy.value,
    direction: direction.value,
  }));
  
  /**
   * 设置排序方式
   */
  function setSortBy(newSortBy: SortBy): void {
    if (sortBy.value === newSortBy) {
      // 如果点击相同的排序方式，切换方向
      toggleDirection();
    } else {
      // 切换排序方式时，重置为默认方向
      sortBy.value = newSortBy;
      // 按名称和类型默认升序，按大小和修改时间默认降序
      direction.value = newSortBy === 'size' || newSortBy === 'modifiedAt' ? 'desc' : 'asc';
    }
  }
  
  /**
   * 设置排序方向
   */
  function setDirection(newDirection: SortDirection): void {
    direction.value = newDirection;
  }
  
  /**
   * 切换排序方向
   * 
   * **验证: 需求 7.6**
   */
  function toggleDirection(): void {
    direction.value = direction.value === 'asc' ? 'desc' : 'asc';
  }
  
  /**
   * 重置为默认配置
   */
  function reset(): void {
    sortBy.value = DEFAULT_SORT_CONFIG.sortBy;
    direction.value = DEFAULT_SORT_CONFIG.direction;
  }
  
  /**
   * 设置完整配置
   */
  function setConfig(newConfig: Partial<SortConfig>): void {
    if (newConfig.sortBy !== undefined) {
      sortBy.value = newConfig.sortBy;
    }
    if (newConfig.direction !== undefined) {
      direction.value = newConfig.direction;
    }
  }
  
  return {
    // 状态
    sortBy,
    direction,
    
    // 计算属性
    config,
    
    // 方法
    setSortBy,
    setDirection,
    toggleDirection,
    reset,
    setConfig,
  };
});
