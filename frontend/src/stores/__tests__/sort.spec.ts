/**
 * 排序功能单元测试
 * 
 * 测试图标排序功能的各个场景。
 * 
 * **验证: 需求 7.1-7.6**
 */

import { describe, it, expect, beforeEach } from 'vitest';
import { setActivePinia, createPinia } from 'pinia';
import {
  useSortStore,
  sortIcons,
  compareNames,
  compareTypes,
  compareSizes,
  compareModifiedTimes,
  getFileExtension,
  DEFAULT_SORT_CONFIG,
  type SortConfig,
} from '../sort';
import type { DesktopIcon } from '../../../../types';

// 辅助函数：创建测试图标
function createTestIcon(
  id: string,
  name: string,
  fileSize: number,
  modifiedAt: string
): DesktopIcon {
  return {
    id,
    path: `/test/${name}`,
    name,
    iconType: 'file',
    position: { x: 0, y: 0 },
    size: 'medium',
    isSelected: false,
    isShortcut: false,
    fileSize,
    modifiedAt,
  };
}

describe('排序功能', () => {
  describe('getFileExtension', () => {
    it('应该正确提取文件扩展名', () => {
      expect(getFileExtension('test.txt')).toBe('txt');
      expect(getFileExtension('document.pdf')).toBe('pdf');
      expect(getFileExtension('image.PNG')).toBe('png');
    });

    it('应该处理无扩展名的文件', () => {
      expect(getFileExtension('README')).toBe('');
      // .gitignore 文件名以点开头，在当前实现中第一个字符是点，返回空字符串
      expect(getFileExtension('.gitignore')).toBe('');
    });

    it('应该处理多个点的文件名', () => {
      expect(getFileExtension('file.tar.gz')).toBe('gz');
      expect(getFileExtension('archive.7z')).toBe('7z');
    });
  });

  describe('compareNames', () => {
    it('应该正确比较文件名（升序）', () => {
      expect(compareNames('apple', 'banana')).toBeLessThan(0);
      expect(compareNames('banana', 'apple')).toBeGreaterThan(0);
      expect(compareNames('apple', 'apple')).toBe(0);
    });

    it('应该不区分大小写', () => {
      expect(compareNames('Apple', 'banana')).toBeLessThan(0);
      expect(compareNames('APPLE', 'apple')).toBe(0);
    });

    it('应该支持中文排序', () => {
      expect(compareNames('文件A', '文件B')).toBeLessThan(0);
      expect(compareNames('张三', '李四')).not.toBe(0);
    });
  });

  describe('compareTypes', () => {
    it('应该先按扩展名排序', () => {
      // pdf < txt (按字母顺序)
      expect(compareTypes('pdf', 'txt', 'a', 'b')).toBeLessThan(0);
      expect(compareTypes('txt', 'pdf', 'a', 'b')).toBeGreaterThan(0);
    });

    it('相同扩展名应该按文件名排序', () => {
      expect(compareTypes('txt', 'txt', 'apple', 'banana')).toBeLessThan(0);
      expect(compareTypes('txt', 'txt', 'banana', 'apple')).toBeGreaterThan(0);
    });

    it('空扩展名应该排在前面', () => {
      expect(compareTypes('', 'txt', 'a', 'b')).toBeLessThan(0);
    });
  });

  describe('compareSizes', () => {
    it('应该按大小降序排列（大文件在前）', () => {
      // compareSizes 返回 bSize - aSize，所以大文件在前
      expect(compareSizes(500, 1000, 'a', 'b')).toBeGreaterThan(0);
      expect(compareSizes(1000, 500, 'a', 'b')).toBeLessThan(0);
    });

    it('相同大小应该按文件名排序', () => {
      expect(compareSizes(100, 100, 'apple', 'banana')).toBeLessThan(0);
      expect(compareSizes(100, 100, 'banana', 'apple')).toBeGreaterThan(0);
    });
  });

  describe('compareModifiedTimes', () => {
    it('应该按时间降序排列（最新文件在前）', () => {
      const newer = '2024-01-02T00:00:00Z';
      const older = '2024-01-01T00:00:00Z';
      // compareModifiedTimes 返回 timeB - timeA，所以最新文件在前
      expect(compareModifiedTimes(older, newer, 'a', 'b')).toBeGreaterThan(0);
      expect(compareModifiedTimes(newer, older, 'a', 'b')).toBeLessThan(0);
    });

    it('相同时间应该按文件名排序', () => {
      const sameTime = '2024-01-01T00:00:00Z';
      expect(compareModifiedTimes(sameTime, sameTime, 'apple', 'banana')).toBeLessThan(0);
    });
  });

  describe('sortIcons', () => {
    const testIcons: DesktopIcon[] = [
      createTestIcon('1', 'banana.txt', 500, '2024-01-02T00:00:00Z'),
      createTestIcon('2', 'apple.txt', 1000, '2024-01-01T00:00:00Z'),
      createTestIcon('3', 'cherry.pdf', 500, '2024-01-03T00:00:00Z'),
    ];

    it('应该按名称升序排序', () => {
      const config: SortConfig = { sortBy: 'name', direction: 'asc' };
      const sorted = sortIcons(testIcons, config);
      
      expect(sorted[0].name).toBe('apple.txt');
      expect(sorted[1].name).toBe('banana.txt');
      expect(sorted[2].name).toBe('cherry.pdf');
    });

    it('应该按名称降序排序', () => {
      const config: SortConfig = { sortBy: 'name', direction: 'desc' };
      const sorted = sortIcons(testIcons, config);
      
      expect(sorted[0].name).toBe('cherry.pdf');
      expect(sorted[1].name).toBe('banana.txt');
      expect(sorted[2].name).toBe('apple.txt');
    });

    it('应该按类型排序', () => {
      const config: SortConfig = { sortBy: 'type', direction: 'asc' };
      const sorted = sortIcons(testIcons, config);
      
      // pdf 排在 txt 前面
      expect(sorted[0].name).toBe('cherry.pdf');
      expect(sorted[1].name).toBe('apple.txt'); // 相同扩展名按名称
      expect(sorted[2].name).toBe('banana.txt');
    });

    it('应该按大小降序排序', () => {
      const config: SortConfig = { sortBy: 'size', direction: 'desc' };
      const sorted = sortIcons(testIcons, config);
      
      expect(sorted[0].fileSize).toBe(1000);
      expect(sorted[1].fileSize).toBe(500);
      expect(sorted[2].fileSize).toBe(500);
    });

    it('应该按修改时间降序排序', () => {
      const config: SortConfig = { sortBy: 'modifiedAt', direction: 'desc' };
      const sorted = sortIcons(testIcons, config);
      
      expect(sorted[0].name).toBe('cherry.pdf'); // 2024-01-03
      expect(sorted[1].name).toBe('banana.txt'); // 2024-01-02
      expect(sorted[2].name).toBe('apple.txt');  // 2024-01-01
    });

    it('不应该修改原数组', () => {
      const original = [...testIcons];
      const config: SortConfig = { sortBy: 'name', direction: 'asc' };
      sortIcons(testIcons, config);
      
      expect(testIcons).toEqual(original);
    });
  });

  describe('Sort Store', () => {
    beforeEach(() => {
      setActivePinia(createPinia());
    });

    it('应该正确初始化为默认配置', () => {
      const store = useSortStore();
      
      expect(store.sortBy).toBe(DEFAULT_SORT_CONFIG.sortBy);
      expect(store.direction).toBe(DEFAULT_SORT_CONFIG.direction);
    });

    it('应该能够设置排序方式', () => {
      const store = useSortStore();
      
      store.setSortBy('type');
      expect(store.sortBy).toBe('type');
      expect(store.direction).toBe('asc'); // type 默认升序
    });

    it('点击相同排序方式应该切换方向', () => {
      const store = useSortStore();
      
      // 初始状态是 'name' 和 'asc'
      expect(store.sortBy).toBe('name');
      expect(store.direction).toBe('asc');
      
      store.setSortBy('name');
      expect(store.direction).toBe('desc');
      
      store.setSortBy('name');
      expect(store.direction).toBe('asc');
    });

    it('应该能够设置排序方向', () => {
      const store = useSortStore();
      
      store.setDirection('desc');
      expect(store.direction).toBe('desc');
    });

    it('应该能够切换排序方向', () => {
      const store = useSortStore();
      
      expect(store.direction).toBe('asc');
      store.toggleDirection();
      expect(store.direction).toBe('desc');
      store.toggleDirection();
      expect(store.direction).toBe('asc');
    });

    it('应该能够重置为默认配置', () => {
      const store = useSortStore();
      
      store.setSortBy('size');
      store.setDirection('desc');
      
      store.reset();
      
      expect(store.sortBy).toBe(DEFAULT_SORT_CONFIG.sortBy);
      expect(store.direction).toBe(DEFAULT_SORT_CONFIG.direction);
    });

    it('config 计算属性应该返回正确的配置', () => {
      const store = useSortStore();
      
      store.setSortBy('modifiedAt');
      store.setDirection('asc');
      
      expect(store.config).toEqual({
        sortBy: 'modifiedAt',
        direction: 'asc',
      });
    });

    it('按大小排序时默认降序', () => {
      const store = useSortStore();
      
      store.setSortBy('size');
      expect(store.direction).toBe('desc');
    });

    it('按修改时间排序时默认降序', () => {
      const store = useSortStore();
      
      store.setSortBy('modifiedAt');
      expect(store.direction).toBe('desc');
    });
  });
});
