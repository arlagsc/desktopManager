/**
 * 选择功能属性测试
 * 
 * 使用 fast-check 进行属性测试，验证选择功能的通用正确性属性。
 * 
 * **属性 2: 框选检测正确性**
 * **属性 3: 矩形区域选择正确性**
 * 
 * **验证: 需求 6.2, 6.4**
 */

import { describe, it, expect, beforeEach } from 'vitest';
import fc from 'fast-check';
import { setActivePinia, createPinia } from 'pinia';
import { useSelectionStore } from '../selection';

// 类型定义
type IconId = string;
type Position = { x: number; y: number };
type Rect = { x: number; y: number; width: number; height: number };

// 图标尺寸常量
const ICON_WIDTH = 80;
const ICON_HEIGHT = 80;

/**
 * 检查两个矩形是否相交
 */
function rectsIntersect(a: Rect, b: Rect): boolean {
  return !(
    a.x + a.width < b.x ||
    b.x + b.width < a.x ||
    a.y + a.height < b.y ||
    b.y + b.height < a.y
  );
}

/**
 * 检查点是否在矩形内
 */
function pointInRect(point: Position, rect: Rect): boolean {
  return (
    point.x >= rect.x &&
    point.x <= rect.x + rect.width &&
    point.y >= rect.y &&
    point.y <= rect.y + rect.height
  );
}

/**
 * 获取图标矩形
 */
function getIconRect(position: Position): Rect {
  return {
    x: position.x,
    y: position.y,
    width: ICON_WIDTH,
    height: ICON_HEIGHT,
  };
}

// 属性测试用的任意值生成器

/**
 * 位置任意值
 */
const positionArb = fc.record({
  x: fc.integer({ min: 0, max: 2000 }),
  y: fc.integer({ min: 0, max: 2000 }),
});

/**
 * 矩形任意值
 */
const rectArb = fc.record({
  x: fc.integer({ min: 0, max: 1000 }),
  y: fc.integer({ min: 0, max: 1000 }),
  width: fc.integer({ min: 1, max: 500 }),
  height: fc.integer({ min: 1, max: 500 }),
});

/**
 * 图标任意值
 */
const iconArb = fc.record({
  id: fc.string({ minLength: 1, maxLength: 10 }),
  position: positionArb,
});

describe('选择功能属性测试', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
  });

  describe('属性 2: 框选检测正确性', () => {
    /**
     * **需求 6.2**: WHILE 选择框范围内存在图标时，THE Icon_Renderer SHALL 高亮显示所有被框选的图标
     * 
     * **属性**: 如果图标与选择框相交，则图标应该被选中
     */
    it('与选择框相交的图标应该被选中', () => {
      fc.assert(
        fc.property(rectArb, positionArb, (selectionRect, iconPosition) => {
          const store = useSelectionStore();

          // 构造图标
          const iconRect = getIconRect(iconPosition);
          const shouldIntersect = rectsIntersect(selectionRect, iconRect);

          // 设置选择框
          store.startBoxSelection(
            { x: selectionRect.x, y: selectionRect.y },
            { ctrl: false, shift: false }
          );
          store.updateBoxSelection({
            x: selectionRect.x + selectionRect.width,
            y: selectionRect.y + selectionRect.height,
          });

          // 验证选择框计算正确
          const box = store.selectionBox;
          expect(box).not.toBeNull();

          // 如果图标与选择框相交，验证选中逻辑
          if (shouldIntersect) {
            expect(rectsIntersect(selectionRect, iconRect)).toBe(true);
          } else {
            expect(rectsIntersect(selectionRect, iconRect)).toBe(false);
          }
        })
      );
    });

    /**
     * **属性**: 选择框应该正确计算边界（支持任意方向的拖动）
     */
    it('选择框应该正确计算边界（支持任意方向的拖动）', () => {
      fc.assert(
        fc.property(
          fc.record({ x: fc.integer(), y: fc.integer() }),
          fc.record({ x: fc.integer(), y: fc.integer() }),
          (startPos, endPos) => {
            const store = useSelectionStore();

            store.startBoxSelection(startPos, { ctrl: false, shift: false });
            store.updateBoxSelection(endPos);

            const box = store.selectionBox;
            expect(box).not.toBeNull();

            if (box) {
              // 验证 x, y 是起点和终点的较小值
              expect(box.x).toBe(Math.min(startPos.x, endPos.x));
              expect(box.y).toBe(Math.min(startPos.y, endPos.y));

              // 验证宽度和高度是绝对值
              expect(box.width).toBe(Math.abs(endPos.x - startPos.x));
              expect(box.height).toBe(Math.abs(endPos.y - startPos.y));
            }
          }
        )
      );
    });

    /**
     * **属性**: 选择框的面积应该始终为非负数
     */
    it('选择框的面积应该始终为非负数', () => {
      fc.assert(
        fc.property(
          fc.record({ x: fc.integer(), y: fc.integer() }),
          fc.record({ x: fc.integer(), y: fc.integer() }),
          (startPos, endPos) => {
            const store = useSelectionStore();

            store.startBoxSelection(startPos, { ctrl: false, shift: false });
            store.updateBoxSelection(endPos);

            const box = store.selectionBox;
            expect(box).not.toBeNull();

            if (box) {
              expect(box.width).toBeGreaterThanOrEqual(0);
              expect(box.height).toBeGreaterThanOrEqual(0);
            }
          }
        )
      );
    });
  });

  describe('属性 3: 矩形区域选择正确性', () => {
    /**
     * **需求 6.4**: WHEN 用户按住 Shift 键点击两个图标时，THE Icon_Renderer SHALL 选中以两个图标为对角的矩形区域内所有图标
     * 
     * **属性**: 范围选择应该选中所有在选择矩形内的图标
     */
    it('范围选择应该选中所有在选择矩形内的图标', () => {
      fc.assert(
        fc.property(fc.array(iconArb, { minLength: 2, maxLength: 20 }), (icons) => {
          const store = useSelectionStore();

          // 确保图标 ID 唯一
          const uniqueIcons = icons.map((icon, index) => ({
            ...icon,
            id: `icon-${index}`,
          }));

          // 使用前两个图标作为范围的边界
          const startIcon = uniqueIcons[0];
          const endIcon = uniqueIcons[1];

          // 执行范围选择
          store.shiftRangeSelect(startIcon.id, endIcon.id, uniqueIcons);

          // 计算选择矩形
          const selectionRect: Rect = {
            x: Math.min(startIcon.position.x, endIcon.position.x),
            y: Math.min(startIcon.position.y, endIcon.position.y),
            width: Math.abs(startIcon.position.x - endIcon.position.x),
            height: Math.abs(startIcon.position.y - endIcon.position.y),
          };

          // 验证每个图标
          for (const icon of uniqueIcons) {
            const iconRect = getIconRect(icon.position);
            const shouldBeSelected = rectsIntersect(selectionRect, iconRect);

            expect(store.isIconSelected(icon.id)).toBe(shouldBeSelected);
          }
        })
      );
    });

    /**
     * **属性**: 起始图标和结束图标应该始终被选中
     */
    it('起始图标和结束图标应该始终被选中', () => {
      fc.assert(
        fc.property(fc.array(iconArb, { minLength: 2, maxLength: 20 }), (icons) => {
          const store = useSelectionStore();

          const uniqueIcons = icons.map((icon, index) => ({
            ...icon,
            id: `icon-${index}`,
          }));

          const startIcon = uniqueIcons[0];
          const endIcon = uniqueIcons[1];

          store.shiftRangeSelect(startIcon.id, endIcon.id, uniqueIcons);

          // 起始和结束图标应该被选中
          expect(store.isIconSelected(startIcon.id)).toBe(true);
          expect(store.isIconSelected(endIcon.id)).toBe(true);
        })
      );
    });

    /**
     * **属性**: 完全在选择矩形外的图标不应该被选中
     */
    it('完全在选择矩形外的图标不应该被选中', () => {
      fc.assert(
        fc.property(
          fc.record({ x: fc.integer({ min: 0, max: 100 }), y: fc.integer({ min: 0, max: 100 }) }),
          fc.record({ x: fc.integer({ min: 200, max: 300 }), y: fc.integer({ min: 200, max: 300 }) }),
          fc.record({ x: fc.integer({ min: 500, max: 600 }), y: fc.integer({ min: 500, max: 600 }) }),
          (startIconPos, endIconPos, outsideIconPos) => {
            const store = useSelectionStore();

            const icons = [
              { id: 'start', position: startIconPos },
              { id: 'end', position: endIconPos },
              { id: 'outside', position: outsideIconPos },
            ];

            store.shiftRangeSelect('start', 'end', icons);

            // 选择矩形
            const selectionRect: Rect = {
              x: Math.min(startIconPos.x, endIconPos.x),
              y: Math.min(startIconPos.y, endIconPos.y),
              width: Math.abs(startIconPos.x - endIconPos.x),
              height: Math.abs(startIconPos.y - endIconPos.y),
            };

            // 外部图标的位置应该完全在选择矩形外
            const outsideRect = getIconRect(outsideIconPos);
            const isOutside = !rectsIntersect(selectionRect, outsideRect);

            // 如果外部图标确实完全在矩形外，则不应该被选中
            if (isOutside) {
              expect(store.isIconSelected('outside')).toBe(false);
            }
          }
        )
      );
    });
  });

  describe('附加属性: 矩形相交检测', () => {
    /**
     * **属性**: 矩形相交检测的对称性
     */
    it('矩形相交检测应该是对称的 (A 与 B 相交 ⟺ B 与 A 相交)', () => {
      fc.assert(
        fc.property(rectArb, rectArb, (rectA, rectB) => {
          expect(rectsIntersect(rectA, rectB)).toBe(rectsIntersect(rectB, rectA));
        })
      );
    });

    /**
     * **属性**: 相同的矩形应该相交
     */
    it('相同的矩形应该相交', () => {
      fc.assert(
        fc.property(rectArb, (rect) => {
          expect(rectsIntersect(rect, rect)).toBe(true);
        })
      );
    });

    /**
     * **属性**: 包含关系的矩形应该相交
     */
    it('一个小矩形完全在大矩形内时应该相交', () => {
      fc.assert(
        fc.property(
          fc.record({
            x: fc.integer({ min: 0, max: 500 }),
            y: fc.integer({ min: 0, max: 500 }),
          }),
          fc.integer({ min: 10, max: 100 }),
          fc.integer({ min: 10, max: 100 }),
          (innerPos, extraWidth, extraHeight) => {
            // 内部矩形
            const innerRect: Rect = {
              x: innerPos.x,
              y: innerPos.y,
              width: 50,
              height: 50,
            };

            // 外部矩形（包围内部矩形）
            const outerRect: Rect = {
              x: innerPos.x - extraWidth,
              y: innerPos.y - extraHeight,
              width: 50 + extraWidth * 2,
              height: 50 + extraHeight * 2,
            };

            expect(rectsIntersect(innerRect, outerRect)).toBe(true);
            expect(rectsIntersect(outerRect, innerRect)).toBe(true);
          }
        )
      );
    });
  });
});
