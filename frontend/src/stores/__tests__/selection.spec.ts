/**
 * 选择 Store 单元测试
 * 
 * 测试图标多选功能的各个场景。
 * 
 * **验证: 需求 6.1-6.6**
 */

import { describe, it, expect, beforeEach } from 'vitest';
import { setActivePinia, createPinia } from 'pinia';
import { useSelectionStore } from '../selection';

// 定义测试所需的类型
type IconId = string;
type Position = { x: number; y: number };

describe('Selection Store', () => {
  beforeEach(() => {
    // 创建新的 Pinia 实例
    setActivePinia(createPinia());
  });

  describe('基本选择功能', () => {
    it('应该正确初始化为空选择状态', () => {
      const store = useSelectionStore();
      
      expect(store.hasSelection).toBe(false);
      expect(store.selectionCount).toBe(0);
      expect(store.selectedIconIds.size).toBe(0);
    });

    it('应该能够选中单个图标', () => {
      const store = useSelectionStore();
      const iconId: IconId = 'icon-1';
      
      store.selectIcon(iconId);
      
      expect(store.isIconSelected(iconId)).toBe(true);
      expect(store.selectionCount).toBe(1);
    });

    it('选中单个图标时应该清除之前的选择', () => {
      const store = useSelectionStore();
      
      store.selectIcon('icon-1');
      store.selectIcon('icon-2');
      
      expect(store.isIconSelected('icon-1')).toBe(false);
      expect(store.isIconSelected('icon-2')).toBe(true);
      expect(store.selectionCount).toBe(1);
    });
  });

  describe('Ctrl+点击切换选择', () => {
    it('应该能够切换图标选中状态', () => {
      const store = useSelectionStore();
      
      // 选中图标
      store.toggleIconSelection('icon-1');
      expect(store.isIconSelected('icon-1')).toBe(true);
      
      // 再次切换，取消选中
      store.toggleIconSelection('icon-1');
      expect(store.isIconSelected('icon-1')).toBe(false);
    });

    it('切换选择时应该保留其他已选图标', () => {
      const store = useSelectionStore();
      
      store.selectIcons(['icon-1', 'icon-2']);
      
      // 切换 icon-3 选中
      store.toggleIconSelection('icon-3');
      expect(store.isIconSelected('icon-1')).toBe(true);
      expect(store.isIconSelected('icon-2')).toBe(true);
      expect(store.isIconSelected('icon-3')).toBe(true);
      
      // 切换 icon-1 取消选中
      store.toggleIconSelection('icon-1');
      expect(store.isIconSelected('icon-1')).toBe(false);
      expect(store.isIconSelected('icon-2')).toBe(true);
      expect(store.isIconSelected('icon-3')).toBe(true);
    });
  });

  describe('多选功能', () => {
    it('应该能够选中多个图标', () => {
      const store = useSelectionStore();
      const iconIds: IconId[] = ['icon-1', 'icon-2', 'icon-3'];
      
      store.selectIcons(iconIds);
      
      expect(store.selectionCount).toBe(3);
      iconIds.forEach(id => {
        expect(store.isIconSelected(id)).toBe(true);
      });
    });

    it('应该能够添加选中图标', () => {
      const store = useSelectionStore();
      
      store.selectIcons(['icon-1']);
      store.selectIcons(['icon-2'], 'add');
      
      expect(store.selectionCount).toBe(2);
      expect(store.isIconSelected('icon-1')).toBe(true);
      expect(store.isIconSelected('icon-2')).toBe(true);
    });

    it('应该能够取消选中图标', () => {
      const store = useSelectionStore();
      
      store.selectIcons(['icon-1', 'icon-2', 'icon-3']);
      store.deselectIcons(['icon-2']);
      
      expect(store.selectionCount).toBe(2);
      expect(store.isIconSelected('icon-1')).toBe(true);
      expect(store.isIconSelected('icon-2')).toBe(false);
      expect(store.isIconSelected('icon-3')).toBe(true);
    });

    it('应该能够清除所有选择', () => {
      const store = useSelectionStore();
      
      store.selectIcons(['icon-1', 'icon-2', 'icon-3']);
      store.clearSelection();
      
      expect(store.hasSelection).toBe(false);
      expect(store.selectionCount).toBe(0);
    });
  });

  describe('框选功能', () => {
    it('应该能够开始框选', () => {
      const store = useSelectionStore();
      const startPos: Position = { x: 100, y: 100 };
      
      store.startBoxSelection(startPos, { ctrl: false, shift: false });
      
      expect(store.selectionMode).toBe('box');
      expect(store.selectionStart).toEqual(startPos);
      expect(store.selectionCurrent).toEqual(startPos);
    });

    it('框选时应该更新选择框位置', () => {
      const store = useSelectionStore();
      const startPos: Position = { x: 100, y: 100 };
      const currentPos: Position = { x: 200, y: 200 };
      
      store.startBoxSelection(startPos, { ctrl: false, shift: false });
      store.updateBoxSelection(currentPos);
      
      expect(store.selectionCurrent).toEqual(currentPos);
      expect(store.selectionBox).toEqual({
        x: 100,
        y: 100,
        width: 100,
        height: 100,
      });
    });

    it('框选时应该计算正确的选择框（支持反向拖动）', () => {
      const store = useSelectionStore();
      const startPos: Position = { x: 200, y: 200 };
      const currentPos: Position = { x: 100, y: 100 };
      
      store.startBoxSelection(startPos, { ctrl: false, shift: false });
      store.updateBoxSelection(currentPos);
      
      expect(store.selectionBox).toEqual({
        x: 100,
        y: 100,
        width: 100,
        height: 100,
      });
    });

    it('结束框选时应该返回选中的图标', () => {
      const store = useSelectionStore();
      
      // 模拟框选流程：开始框选 -> 选择图标 -> 结束框选
      store.startBoxSelection({ x: 100, y: 100 }, { ctrl: false, shift: false });
      
      // 在框选过程中选择图标（模拟 updateSelectionInBox 的行为）
      store.selectIcons(['icon-1', 'icon-2']);
      
      const selectedIds = store.endBoxSelection();
      
      expect(selectedIds).toEqual(['icon-1', 'icon-2']);
      expect(store.selectionMode).toBe('none');
    });

    it('开始框选时应该清除之前的选择（无修饰键）', () => {
      const store = useSelectionStore();
      
      store.selectIcons(['icon-1']);
      store.startBoxSelection({ x: 100, y: 100 }, { ctrl: false, shift: false });
      
      expect(store.selectionCount).toBe(0);
    });

    it('开始框选时应该保留之前的选择（按住 Ctrl）', () => {
      const store = useSelectionStore();
      
      store.selectIcons(['icon-1']);
      store.startBoxSelection({ x: 100, y: 100 }, { ctrl: true, shift: false });
      
      expect(store.isIconSelected('icon-1')).toBe(true);
    });
  });

  describe('Shift 范围选择', () => {
    it('应该能够选择范围内的图标', () => {
      const store = useSelectionStore();
      
      const icons = [
        { id: 'icon-1' as IconId, position: { x: 100, y: 100 } },
        { id: 'icon-2' as IconId, position: { x: 200, y: 100 } },
        { id: 'icon-3' as IconId, position: { x: 100, y: 200 } },
        { id: 'icon-4' as IconId, position: { x: 200, y: 200 } },
        { id: 'icon-5' as IconId, position: { x: 500, y: 500 } }, // 范围外
      ];
      
      store.shiftRangeSelect('icon-1', 'icon-4', icons);
      
      expect(store.isIconSelected('icon-1')).toBe(true);
      expect(store.isIconSelected('icon-2')).toBe(true);
      expect(store.isIconSelected('icon-3')).toBe(true);
      expect(store.isIconSelected('icon-4')).toBe(true);
      expect(store.isIconSelected('icon-5')).toBe(false);
    });
  });

  describe('全选功能', () => {
    it('应该能够全选所有图标', () => {
      const store = useSelectionStore();
      const iconIds: IconId[] = ['icon-1', 'icon-2', 'icon-3'];
      
      store.selectAll(iconIds);
      
      expect(store.selectionCount).toBe(3);
      iconIds.forEach(id => {
        expect(store.isIconSelected(id)).toBe(true);
      });
    });
  });

  describe('获取选中图标', () => {
    it('应该返回正确的选中图标列表', () => {
      const store = useSelectionStore();
      
      store.selectIcons(['icon-1', 'icon-2', 'icon-3']);
      const selectedIds = store.getSelectedIconIds();
      
      expect(selectedIds).toHaveLength(3);
      expect(selectedIds).toContain('icon-1');
      expect(selectedIds).toContain('icon-2');
      expect(selectedIds).toContain('icon-3');
    });
  });
});
