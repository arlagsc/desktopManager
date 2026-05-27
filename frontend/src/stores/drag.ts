/**
 * 图标拖拽状态管理
 * 
 * 管理图标拖拽的状态、位置计算和取消操作。
 * 
 * **验证: 需求 5.1-5.7**
 */

import { defineStore } from 'pinia';
import { ref, computed } from 'vue';
import type { IconId, Position, FenceId } from '../../../types';

/**
 * 拖拽状态枚举
 */
export type DragState = 'none' | 'preview' | 'dragging' | 'cancelled';

/**
 * 拖拽信息
 */
export interface DragInfo {
  /** 被拖拽的图标 ID 列表 */
  iconIds: IconId[];
  /** 拖拽起始位置 */
  startPosition: Position;
  /** 当前鼠标位置 */
  currentPosition: Position;
  /** 拖拽状态 */
  state: DragState;
  /** 原始位置记录（用于取消恢复） */
  originalPositions: Map<IconId, Position>;
  /** 当前悬停的栅栏 ID */
  hoverFenceId?: FenceId;
}

/**
 * 拖拽配置
 */
export const DRAG_CONFIG = {
  /** 进入拖拽模式的移动阈值（像素） */
  DRAG_THRESHOLD: 5,
  /** 拖拽预览透明度 */
  PREVIEW_OPACITY: 0.7,
  /** 无效区域透明度 */
  INVALID_OPACITY: 0.5,
  /** 更新间隔（毫秒） */
  UPDATE_INTERVAL: 16, // ~60fps
  /** 最大同时拖拽图标数量 */
  MAX_DRAG_ICONS: 50,
} as const;

/**
 * 创建初始拖拽信息
 */
function createInitialDragInfo(): DragInfo {
  return {
    iconIds: [],
    startPosition: { x: 0, y: 0 },
    currentPosition: { x: 0, y: 0 },
    state: 'none',
    originalPositions: new Map(),
  };
}

/**
 * 图标拖拽 Store
 */
export const useDragStore = defineStore('drag', () => {
  // 状态
  const dragInfo = ref<DragInfo>(createInitialDragInfo());
  
  // 计算属性
  const isDragging = computed(() => 
    dragInfo.value.state === 'dragging' || dragInfo.value.state === 'preview'
  );
  
  const draggedIconIds = computed(() => 
    dragInfo.value.state !== 'none' ? dragInfo.value.iconIds : []
  );
  
  const dragOffset = computed(() => ({
    x: dragInfo.value.currentPosition.x - dragInfo.value.startPosition.x,
    y: dragInfo.value.currentPosition.y - dragInfo.value.startPosition.y,
  }));

  /**
   * 开始拖拽预览
   * 
   * 当鼠标按下并移动超过阈值时调用。
   * 
   * **验证: 需求 5.1**
   */
  function startDragPreview(
    iconIds: IconId[],
    startPosition: Position,
    originalPositions: Map<IconId, Position>
  ): void {
    // 限制最大拖拽图标数量
    const limitedIconIds = iconIds.slice(0, DRAG_CONFIG.MAX_DRAG_ICONS);
    
    dragInfo.value = {
      iconIds: limitedIconIds,
      startPosition: { ...startPosition },
      currentPosition: { ...startPosition },
      state: 'preview',
      originalPositions: new Map(originalPositions),
    };
  }

  /**
   * 更新拖拽位置
   * 
   * 在拖拽过程中实时更新鼠标位置。
   * 
   * **验证: 需求 5.2**
   */
  function updateDragPosition(currentPosition: Position): void {
    if (dragInfo.value.state === 'none' || dragInfo.value.state === 'cancelled') {
      return;
    }
    
    dragInfo.value.currentPosition = { ...currentPosition };
    
    // 如果还在预览状态，检查是否超过阈值
    if (dragInfo.value.state === 'preview') {
      const dx = Math.abs(currentPosition.x - dragInfo.value.startPosition.x);
      const dy = Math.abs(currentPosition.y - dragInfo.value.startPosition.y);
      
      if (dx > DRAG_CONFIG.DRAG_THRESHOLD || dy > DRAG_CONFIG.DRAG_THRESHOLD) {
        dragInfo.value.state = 'dragging';
      }
    }
  }

  /**
   * 设置悬停栅栏
   */
  function setHoverFence(fenceId: FenceId | undefined): void {
    dragInfo.value.hoverFenceId = fenceId;
  }

  /**
   * 完成拖拽
   * 
   * 用户释放鼠标时调用，返回拖拽结果。
   * 
   * **验证: 需求 5.3, 5.7**
   */
  function completeDrag(): {
    iconIds: IconId[];
    offset: { x: number; y: number };
    targetFenceId?: FenceId;
  } | null {
    if (dragInfo.value.state !== 'dragging') {
      cancelDrag();
      return null;
    }
    
    const result = {
      iconIds: [...dragInfo.value.iconIds],
      offset: { ...dragOffset.value },
      targetFenceId: dragInfo.value.hoverFenceId,
    };
    
    // 重置状态
    dragInfo.value = createInitialDragInfo();
    
    return result;
  }

  /**
   * 取消拖拽
   * 
   * 按 ESC 键或右键点击时取消拖拽。
   * 
   * **验证: 需求 5.5**
   */
  function cancelDrag(): Map<IconId, Position> | null {
    if (dragInfo.value.state === 'none') {
      return null;
    }
    
    // 返回原始位置以便恢复
    const originalPositions = new Map(dragInfo.value.originalPositions);
    
    // 重置状态
    dragInfo.value = createInitialDragInfo();
    
    return originalPositions;
  }

  /**
   * 检查图标是否正在被拖拽
   */
  function isIconDragging(iconId: IconId): boolean {
    return dragInfo.value.iconIds.includes(iconId) && isDragging.value;
  }

  /**
   * 获取图标拖拽偏移量
   */
  function getIconDragOffset(iconId: IconId): { x: number; y: number } | null {
    if (!isIconDragging(iconId)) {
      return null;
    }
    return { ...dragOffset.value };
  }

  /**
   * 检查是否在有效放置区域
   */
  function isValidDropZone(): boolean {
    // 如果在栅栏内，则有效
    // 如果在栅栏外，根据配置决定是否允许
    return dragInfo.value.hoverFenceId !== undefined;
  }

  return {
    // 状态
    dragInfo,
    
    // 计算属性
    isDragging,
    draggedIconIds,
    dragOffset,
    
    // 方法
    startDragPreview,
    updateDragPosition,
    setHoverFence,
    completeDrag,
    cancelDrag,
    isIconDragging,
    getIconDragOffset,
    isValidDropZone,
  };
});
