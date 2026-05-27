/**
 * 排序功能属性测试
 * 
 * 使用 fast-check 验证排序功能的正确性属性。
 * 
 * **Feature: desktop-fences-manager**
 * **Property 4-7: 排序属性测试**
 * 
 * **验证: 需求 7.1-7.4**
 */

import { describe, it, expect } from 'vitest';
import fc from 'fast-check';
import {
  compareNames,
  compareTypes,
  compareSizes,
  compareModifiedTimes,
  sortIcons,
  type SortConfig,
} from '../sort';
import type { DesktopIcon } from '../../../../types';

// ============================================================================
// 测试数据生成器
// ============================================================================

/** 生成有效的文件名 */
const filenameArb = fc.string({ minLength: 1, maxLength: 50 });

/** 生成文件大小 */
const fileSizeArb = fc.integer({ min: 0, max: Number.MAX_SAFE_INTEGER });

/** 生成 ISO 格式的时间字符串 */
const isoTimeArb = fc.date().map(d => d.toISOString());

/** 生成排序配置 */
const sortConfigArb: fc.Arbitrary<SortConfig> = fc.record({
  sortBy: fc.constantFrom('name', 'type', 'size', 'modifiedAt') as fc.Arbitrary<SortConfig['sortBy']>,
  direction: fc.constantFrom('asc', 'desc') as fc.Arbitrary<SortConfig['direction']>,
});

/** 创建测试图标 */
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

// ============================================================================
// 属性 4: 按名称排序正确性
// ============================================================================

describe('Property 4: 按名称排序正确性', () => {
  it('应该满足排序的自反性（a 与自身比较结果为 0）', () => {
    fc.assert(
      fc.property(filenameArb, (name) => {
        expect(compareNames(name, name)).toBe(0);
      })
    );
  });

  it('应该满足排序的反对称性（如果 a = b，则 b = a）', () => {
    fc.assert(
      fc.property(filenameArb, filenameArb, (a, b) => {
        const ab = compareNames(a, b);
        const ba = compareNames(b, a);

        // 如果 a == b（忽略大小写），则两个方向的比较结果应该都是 0
        if (ab === 0) {
          expect(ba).toBe(0);
        } else {
          // 如果 a != b，则两个方向的比较结果应该符号相反
          expect(ab * ba).toBeLessThanOrEqual(0);
        }
      })
    );
  });

  it('排序后数组长度应该保持不变', () => {
    fc.assert(
      fc.property(
        fc.array(fc.tuple(filenameArb, fileSizeArb, isoTimeArb), {
          minLength: 0,
          maxLength: 100,
        }),
        fc.constantFrom('asc', 'desc'),
        (items, direction) => {
          const icons = items.map(([name, size, time], i) =>
            createTestIcon(`id-${i}`, name, size, time)
          );

          const sorted = sortIcons(icons, { sortBy: 'name', direction });

          expect(sorted.length).toBe(icons.length);
        }
      )
    );
  });

  it('排序后数组元素应该完全相同（只是顺序改变）', () => {
    fc.assert(
      fc.property(
        fc.array(fc.tuple(filenameArb, fileSizeArb, isoTimeArb), {
          minLength: 0,
          maxLength: 50,
        }),
        fc.constantFrom('asc', 'desc'),
        (items, direction) => {
          const icons = items.map(([name, size, time], i) =>
            createTestIcon(`id-${i}`, name, size, time)
          );

          const sorted = sortIcons(icons, { sortBy: 'name', direction });

          // 检查所有原始图标都在排序后的数组中
          const originalIds = new Set(icons.map(i => i.id));
          const sortedIds = new Set(sorted.map(i => i.id));

          expect(sortedIds).toEqual(originalIds);
        }
      )
    );
  });
});

// ============================================================================
// 属性 5: 按类型排序正确性
// ============================================================================

describe('Property 5: 按类型排序正确性', () => {
  it('排序后数组长度和元素应该保持不变', () => {
    fc.assert(
      fc.property(
        fc.array(filenameArb, { minLength: 0, maxLength: 50 }),
        fc.constantFrom('asc', 'desc'),
        (names, direction) => {
          const icons = names.map((name, i) =>
            createTestIcon(`id-${i}`, name, 1000, '2024-01-01T00:00:00Z')
          );

          const sorted = sortIcons(icons, { sortBy: 'type', direction });

          expect(sorted.length).toBe(icons.length);

          const originalIds = new Set(icons.map(i => i.id));
          const sortedIds = new Set(sorted.map(i => i.id));
          expect(sortedIds).toEqual(originalIds);
        }
      )
    );
  });
});

// ============================================================================
// 属性 6: 按大小排序正确性
// ============================================================================

describe('Property 6: 按大小排序正确性', () => {
  it('排序后数组长度和元素应该保持不变', () => {
    fc.assert(
      fc.property(
        fc.array(fc.tuple(filenameArb, fileSizeArb), { minLength: 0, maxLength: 50 }),
        fc.constantFrom('asc', 'desc'),
        (items, direction) => {
          const icons = items.map(([name, size], i) =>
            createTestIcon(`id-${i}`, name, size, '2024-01-01T00:00:00Z')
          );

          const sorted = sortIcons(icons, { sortBy: 'size', direction });

          expect(sorted.length).toBe(icons.length);

          const originalIds = new Set(icons.map(i => i.id));
          const sortedIds = new Set(sorted.map(i => i.id));
          expect(sortedIds).toEqual(originalIds);
        }
      )
    );
  });
});

// ============================================================================
// 属性 7: 按修改时间排序正确性
// ============================================================================

describe('Property 7: 按修改时间排序正确性', () => {
  it('排序后数组长度和元素应该保持不变', () => {
    fc.assert(
      fc.property(
        fc.array(fc.tuple(filenameArb, isoTimeArb), { minLength: 0, maxLength: 50 }),
        fc.constantFrom('asc', 'desc'),
        (items, direction) => {
          const icons = items.map(([name, time], i) =>
            createTestIcon(`id-${i}`, name, 1000, time)
          );

          const sorted = sortIcons(icons, { sortBy: 'modifiedAt', direction });

          expect(sorted.length).toBe(icons.length);

          const originalIds = new Set(icons.map(i => i.id));
          const sortedIds = new Set(sorted.map(i => i.id));
          expect(sortedIds).toEqual(originalIds);
        }
      )
    );
  });
});

// ============================================================================
// 通用排序属性
// ============================================================================

describe('通用排序属性', () => {
  it('任意排序配置下，排序后数组长度应该保持不变', () => {
    fc.assert(
      fc.property(
        fc.array(
          fc.tuple(filenameArb, fileSizeArb, isoTimeArb),
          { minLength: 0, maxLength: 50 }
        ),
        sortConfigArb,
        (items, config) => {
          const icons = items.map(([name, size, time], i) =>
            createTestIcon(`id-${i}`, name, size, time)
          );

          const sorted = sortIcons(icons, config);

          expect(sorted.length).toBe(icons.length);
        }
      )
    );
  });

  it('任意排序配置下，排序后元素应该完全相同', () => {
    fc.assert(
      fc.property(
        fc.array(
          fc.tuple(filenameArb, fileSizeArb, isoTimeArb),
          { minLength: 0, maxLength: 50 }
        ),
        sortConfigArb,
        (items, config) => {
          const icons = items.map(([name, size, time], i) =>
            createTestIcon(`id-${i}`, name, size, time)
          );

          const sorted = sortIcons(icons, config);

          const originalIds = new Set(icons.map(i => i.id));
          const sortedIds = new Set(sorted.map(i => i.id));

          expect(sortedIds).toEqual(originalIds);
        }
      )
    );
  });

  it('对已排序的数组再次排序应该得到相同结果（幂等性）', () => {
    fc.assert(
      fc.property(
        fc.array(
          fc.tuple(filenameArb, fileSizeArb, isoTimeArb),
          { minLength: 0, maxLength: 20 }
        ),
        sortConfigArb,
        (items, config) => {
          const icons = items.map(([name, size, time], i) =>
            createTestIcon(`id-${i}`, name, size, time)
          );

          const sorted1 = sortIcons(icons, config);
          const sorted2 = sortIcons(sorted1, config);

          // 两次排序的结果应该完全相同
          expect(sorted1.map(i => i.id)).toEqual(sorted2.map(i => i.id));
        }
      )
    );
  });
});
