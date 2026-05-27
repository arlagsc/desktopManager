/**
 * 图标选择状态管理
 * 
 * 管理图标的多选状态、框选、Ctrl+点击切换和 Shift+范围选择。
 * 
 * **验证: 需求 6.1-6.6**
 */

import { defineStore } from 'pinia';
import { ref, computed } from 'vue';

// 内联类型定义，避免跨目录导入问题
type IconId = string;
interface Position {
  x: number;
  y: number;
}
interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

/**
 * 选择框
 */
export interface SelectionBox {
  /** 起始位置 */
  start: Position;
  /** 结束位置 */
  end: Position;
}

/**
 * 选择框转矩形
 */
function selectionBoxToRect(box: SelectionBox): Rect {
  const x = Math.min(box.start.x, box.end.x);
  const y = Math.min(box.start.y, box.end.y);
  const width = Math.abs(box.start.x - box.end.x);
  const height = Math.abs(box.start.y - box.end.y);
  
  return { x, y, width, height };
}

/**
 * 选择模式枚举
 */
export type SelectionMode = 'none' | 'box' | 'range';

/**
 * 选择修饰键状态
 */
export interface SelectionModifiers {
  /** Ctrl 键是否按下 */
  ctrl: boolean;
  /** Shift 键是否按下 */
  shift: boolean;
}

/**
 * 选择配置
 */
export const SELECTION_CONFIG = {
  /** 进入框选模式的移动阈值（像素） */
  SELECTION_THRESHOLD: 5,
  /** 选择框边框颜色 */
  BOX_BORDER_COLOR: 'rgba(0, 120, 215, 0.8)',
  /** 选择框背景颜色 */
  BOX_BACKGROUND_COLOR: 'rgba(0, 120, 215, 0.1)',
  /** 选中图标背景颜色 */
  SELECTED_BACKGROUND_COLOR: 'rgba(0, 120, 215, 0.2)',
  /** 选中图标边框颜色 */
  SELECTED_BORDER_COLOR: 'rgba(0, 120, 215, 0.5)',
} as const;

/**
 * 图标选择 Store
 */
export const useSelectionStore = defineStore('selection', () => {
  // 状态
  /** 当前选中的图标 ID 集合 */
  const selectedIconIds = ref<Set<IconId>>(new Set());
  
  /** 选择框起始位置 */
  const selectionStart = ref<Position | null>(null);
  
  /** 选择框当前位置 */
  const selectionCurrent = ref<Position | null>(null);
  
  /** 当前选择模式 */
  const selectionMode = ref<SelectionMode>('none');
  
  /** Shift 选择时的起始图标 ID */
  const shiftStartIconId = ref<IconId | null>(null);

  // 计算属性
  /** 是否有选中的图标 */
  const hasSelection = computed(() => selectedIconIds.value.size > 0);
  
  /** 选中图标数量 */
  const selectionCount = computed(() => selectedIconIds.value.size);
  
  /** 当前选择框矩形 */
  const selectionBox = computed<Rect | null>(() => {
    if (!selectionStart.value || !selectionCurrent.value) {
      return null;
    }
    return selectionBoxToRect({
      start: selectionStart.value,
      end: selectionCurrent.value,
    });
  });
  
  /** 是否正在框选 */
  const isBoxSelecting = computed(() => selectionMode.value === 'box');

  /**
   * 检查图标是否被选中
   */
  function isIconSelected(iconId: IconId): boolean {
    return selectedIconIds.value.has(iconId);
  }

  /**
   * 选中单个图标
   * 
   * 清除之前的选择，只选中指定图标。
   * 
   * **验证: 需求 6.5**
   */
  function selectIcon(iconId: IconId): void {
    selectedIconIds.value.clear();
    selectedIconIds.value.add(iconId);
  }

  /**
   * 切换图标选中状态
   * 
   * 用于 Ctrl+点击切换选择。
   * 
   * **验证: 需求 6.3**
   */
  function toggleIconSelection(iconId: IconId): void {
    if (selectedIconIds.value.has(iconId)) {
      selectedIconIds.value.delete(iconId);
    } else {
      selectedIconIds.value.add(iconId);
    }
  }

  /**
   * 选中多个图标
   */
  function selectIcons(iconIds: IconId[], mode: 'replace' | 'add' | 'toggle' = 'replace'): void {
    if (mode === 'replace') {
      selectedIconIds.value.clear();
    }
    
    for (const iconId of iconIds) {
      if (mode === 'toggle') {
        if (selectedIconIds.value.has(iconId)) {
          selectedIconIds.value.delete(iconId);
        } else {
          selectedIconIds.value.add(iconId);
        }
      } else {
        selectedIconIds.value.add(iconId);
      }
    }
  }

  /**
   * 取消选中图标
   */
  function deselectIcons(iconIds: IconId[]): void {
    for (const iconId of iconIds) {
      selectedIconIds.value.delete(iconId);
    }
  }

  /**
   * 清除所有选择
   * 
   * **验证: 需求 6.5**
   */
  function clearSelection(): void {
    selectedIconIds.value.clear();
    shiftStartIconId.value = null;
  }

  /**
   * 开始框选
   * 
   * 用户按下鼠标左键并拖动空白区域超过阈值时调用。
   * 
   * **验证: 需求 6.1**
   */
  function startBoxSelection(
    startPosition: Position,
    modifiers: SelectionModifiers
  ): void {
    selectionStart.value = { ...startPosition };
    selectionCurrent.value = { ...startPosition };
    
    // 如果没有按 Ctrl 或 Shift，清除之前的选择
    if (!modifiers.ctrl && !modifiers.shift) {
      clearSelection();
    }
    
    selectionMode.value = 'box';
  }

  /**
   * 更新框选位置
   * 
   * **验证: 需求 6.2**
   */
  function updateBoxSelection(currentPosition: Position): void {
    if (selectionMode.value !== 'box' || !selectionStart.value) {
      return;
    }
    
    selectionCurrent.value = { ...currentPosition };
  }

  /**
   * 结束框选
   * 
   * 返回被选中的图标 ID 列表。
   */
  function endBoxSelection(): IconId[] {
    const result = Array.from(selectedIconIds.value);
    
    // 重置选择框状态
    selectionStart.value = null;
    selectionCurrent.value = null;
    selectionMode.value = 'none';
    
    return result;
  }

  /**
   * 取消框选
   */
  function cancelBoxSelection(): void {
    selectionStart.value = null;
    selectionCurrent.value = null;
    selectionMode.value = 'none';
  }

  /**
   * Shift 范围选择
   * 
   * 选中以两个图标为对角的矩形区域内所有图标。
   * 
   * **验证: 需求 6.4**
   */
  function shiftRangeSelect(
    startIconId: IconId,
    endIconId: IconId,
    allIcons: Array<{ id: IconId; position: Position }>
  ): void {
    const startIcon = allIcons.find(icon => icon.id === startIconId);
    const endIcon = allIcons.find(icon => icon.id === endIconId);
    
    if (!startIcon || !endIcon) {
      return;
    }
    
    // 计算选择矩形
    const rect: Rect = {
      x: Math.min(startIcon.position.x, endIcon.position.x),
      y: Math.min(startIcon.position.y, endIcon.position.y),
      width: Math.abs(startIcon.position.x - endIcon.position.x),
      height: Math.abs(startIcon.position.y - endIcon.position.y),
    };
    
    // 找到矩形范围内的所有图标
    const iconWidth = 80;  // 图标默认宽度
    const iconHeight = 80; // 图标默认高度
    
    const iconsInRange = allIcons.filter(icon => {
      const iconRect: Rect = {
        x: icon.position.x,
        y: icon.position.y,
        width: iconWidth,
        height: iconHeight,
      };
      return rectsIntersect(rect, iconRect);
    });
    
    // 选中这些图标
    selectIcons(iconsInRange.map(icon => icon.id), 'replace');
  }

  /**
   * 处理图标点击
   * 
   * 根据修饰键状态决定选择行为。
   */
  function handleIconClick(
    iconId: IconId,
    modifiers: SelectionModifiers,
    allIcons?: Array<{ id: IconId; position: Position }>
  ): void {
    if (modifiers.ctrl) {
      // Ctrl+点击：切换选择状态
      toggleIconSelection(iconId);
    } else if (modifiers.shift && shiftStartIconId.value && allIcons) {
      // Shift+点击：范围选择
      shiftRangeSelect(shiftStartIconId.value, iconId, allIcons);
    } else {
      // 普通点击：只选中当前图标
      selectIcon(iconId);
      shiftStartIconId.value = iconId;
    }
  }

  /**
   * 处理空白区域点击
   * 
   * **验证: 需求 6.5**
   */
  function handleEmptyAreaClick(): void {
    clearSelection();
  }

  /**
   * 全选
   * 
   * **验证: 需求 23.1 (Ctrl+A 全选)**
   */
  function selectAll(iconIds: IconId[]): void {
    selectedIconIds.value = new Set(iconIds);
  }

  /**
   * 获取选中图标 ID 列表
   */
  function getSelectedIconIds(): IconId[] {
    return Array.from(selectedIconIds.value);
  }

  return {
    // 状态
    selectedIconIds,
    selectionStart,
    selectionCurrent,
    selectionMode,
    shiftStartIconId,
    
    // 计算属性
    hasSelection,
    selectionCount,
    selectionBox,
    isBoxSelecting,
    
    // 方法
    isIconSelected,
    selectIcon,
    toggleIconSelection,
    selectIcons,
    deselectIcons,
    clearSelection,
    startBoxSelection,
    updateBoxSelection,
    endBoxSelection,
    cancelBoxSelection,
    shiftRangeSelect,
    handleIconClick,
    handleEmptyAreaClick,
    selectAll,
    getSelectedIconIds,
  };
});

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
