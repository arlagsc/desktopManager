/**
 * 图标拖拽操作组合式函数
 * 
 * 集成拖拽操作和撤销/重做功能。
 * 
 * **验证: 需求 5.1-5.7**
 */

import { ref, computed, onMounted, onUnmounted } from 'vue';
import { useDragStore, DRAG_CONFIG } from '../stores/drag';
import { useUndoRedoStore } from '../stores/undoRedo';
import { batchUpdateIconPositions, cancelDrag as cancelDragApi, type IconPositionUpdate } from '../services/ipc';
import type { IconId, Position, FenceId, DesktopIcon, Rect } from '../../../types';

/**
 * 图标位置映射
 */
type PositionMap = Map<IconId, Position>;

/**
 * 栅栏 ID 映射
 */
type FenceIdMap = Map<IconId, FenceId | undefined>;

/**
 * 拖拽操作回调
 */
export interface IconDragCallbacks {
  /** 拖拽开始回调 */
  onDragStart?: (iconIds: IconId[]) => void;
  /** 拖拽完成回调 */
  onDragComplete?: (iconIds: IconId[], positions: PositionMap) => void;
  /** 拖拽取消回调 */
  onDragCancel?: (iconIds: IconId[]) => void;
  /** 位置更新回调 */
  onPositionUpdate?: (iconId: IconId, position: Position) => void;
}

/**
 * 使用图标拖拽
 */
export function useIconDrag(
  icons: DesktopIcon[],
  callbacks: IconDragCallbacks = {}
) {
  const dragStore = useDragStore();
  const undoRedoStore = useUndoRedoStore();
  
  // 原始位置（拖拽前）
  const originalPositions = ref<PositionMap>(new Map());
  const originalFenceIds = ref<FenceIdMap>(new Map());
  
  // 拖拽前的位置快照
  const dragStartPositions = ref<PositionMap>(new Map());
  
  /**
   * 开始拖拽
   * 
   * 记录原始位置，进入拖拽模式。
   */
  function startDrag(iconIds: IconId[], startPosition: Position): void {
    // 记录原始位置
    originalPositions.value.clear();
    originalFenceIds.value.clear();
    dragStartPositions.value.clear();
    
    for (const iconId of iconIds) {
      const icon = icons.find(i => i.id === iconId);
      if (icon) {
        originalPositions.value.set(iconId, { ...icon.position });
        originalFenceIds.value.set(iconId, icon.fenceId);
        dragStartPositions.value.set(iconId, { ...icon.position });
      }
    }
    
    // 进入拖拽预览模式
    dragStore.startDragPreview(iconIds, startPosition, originalPositions.value);
    
    // 触发回调
    callbacks.onDragStart?.(iconIds);
  }
  
  /**
   * 更新拖拽位置
   */
  function updateDragPosition(currentPosition: Position): void {
    dragStore.updateDragPosition(currentPosition);
  }
  
  /**
   * 完成拖拽
   * 
   * 计算新位置，保存到数据库，记录撤销历史。
   * 
   * **验证: 需求 5.3, 5.6, 5.7**
   */
  async function completeDrag(): Promise<void> {
    const result = dragStore.completeDrag();
    
    if (!result) {
      return;
    }
    
    const { iconIds, offset, targetFenceId } = result;
    
    // 计算新位置
    const newPositions = new Map<IconId, Position>();
    const newFenceIds = new Map<IconId, FenceId | undefined>();
    
    for (const iconId of iconIds) {
      const oldPos = originalPositions.value.get(iconId);
      if (oldPos) {
        newPositions.set(iconId, {
          x: oldPos.x + offset.x,
          y: oldPos.y + offset.y,
        });
        newFenceIds.set(iconId, targetFenceId);
      }
    }
    
    // 批量更新位置到后端
    const updates: IconPositionUpdate[] = Array.from(newPositions.entries()).map(([iconId, position]) => ({
      iconId,
      position,
      fenceId: newFenceIds.get(iconId),
    }));
    
    const result2 = await batchUpdateIconPositions(updates);
    
    if (!result2.success) {
      console.error('保存图标位置失败:', result2.failedCount);
    }
    
    // 记录撤销历史
    undoRedoStore.recordDragAction(
      iconIds,
      originalPositions.value,
      newPositions,
      Object.fromEntries(originalFenceIds.value) as Record<string, string | undefined>,
      Object.fromEntries(newFenceIds) as Record<string, string | undefined>
    );
    
    // 触发回调
    callbacks.onDragComplete?.(iconIds, newPositions);
    
    // 更新每个图标的位置
    for (const [iconId, position] of newPositions) {
      callbacks.onPositionUpdate?.(iconId, position);
    }
  }
  
  /**
   * 取消拖拽
   * 
   * 恢复图标到原始位置。
   * 
   * **验证: 需求 5.5**
   */
  async function cancelDrag(): Promise<void> {
    const originalPositionsResult = dragStore.cancelDrag();
    
    if (!originalPositionsResult) {
      return;
    }
    
    // 转换为数组格式
    const positionsArray: IconPositionUpdate[] = Array.from(originalPositionsResult.entries()).map(
      ([iconId, position]) => ({
        iconId,
        position,
      })
    );
    
    // 调用后端 API 恢复位置
    await cancelDragApi(positionsArray);
    
    // 触发回调
    callbacks.onDragCancel?.(Array.from(originalPositionsResult.keys()));
    
    // 更新每个图标的位置
    for (const [iconId, position] of originalPositionsResult) {
      callbacks.onPositionUpdate?.(iconId, position);
    }
  }
  
  /**
   * 撤销上一次拖拽操作
   */
  async function undoLastDrag(): Promise<void> {
    const record = undoRedoStore.undo();
    
    if (!record || record.type !== 'drag') {
      return;
    }
    
    const undoData = undoRedoStore.getUndoData<{
      iconIds: IconId[];
      positions: Record<string, Position>;
      fenceIds?: Record<string, FenceId | undefined>;
    }>(record);
    
    // 转换位置映射
    const positionsMap = new Map<IconId, Position>();
    const fenceIdsMap = new Map<IconId, FenceId | undefined>();
    
    for (const iconId of undoData.iconIds) {
      const pos = undoData.positions[iconId];
      if (pos) {
        positionsMap.set(iconId, pos);
        fenceIdsMap.set(iconId, undoData.fenceIds?.[iconId]);
      }
    }
    
    // 批量更新位置
    const updates: IconPositionUpdate[] = Array.from(positionsMap.entries()).map(([iconId, position]) => ({
      iconId,
      position,
      fenceId: fenceIdsMap.get(iconId),
    }));
    
    await batchUpdateIconPositions(updates);
    
    // 触发位置更新回调
    for (const [iconId, position] of positionsMap) {
      callbacks.onPositionUpdate?.(iconId, position);
    }
  }
  
  /**
   * 重做拖拽操作
   */
  async function redoDrag(): Promise<void> {
    const record = undoRedoStore.redo();
    
    if (!record || record.type !== 'drag') {
      return;
    }
    
    const redoData = undoRedoStore.getRedoData<{
      iconIds: IconId[];
      positions: Record<string, Position>;
      fenceIds?: Record<string, FenceId | undefined>;
    }>(record);
    
    // 转换位置映射
    const positionsMap = new Map<IconId, Position>();
    const fenceIdsMap = new Map<IconId, FenceId | undefined>();
    
    for (const iconId of redoData.iconIds) {
      const pos = redoData.positions[iconId];
      if (pos) {
        positionsMap.set(iconId, pos);
        fenceIdsMap.set(iconId, redoData.fenceIds?.[iconId]);
      }
    }
    
    // 批量更新位置
    const updates: IconPositionUpdate[] = Array.from(positionsMap.entries()).map(([iconId, position]) => ({
      iconId,
      position,
      fenceId: fenceIdsMap.get(iconId),
    }));
    
    await batchUpdateIconPositions(updates);
    
    // 触发位置更新回调
    for (const [iconId, position] of positionsMap) {
      callbacks.onPositionUpdate?.(iconId, position);
    }
  }
  
  /**
   * 处理键盘快捷键
   */
  function handleKeyDown(event: KeyboardEvent): void {
    // Ctrl+Z 撤销
    if (event.ctrlKey && event.key === 'z' && !event.shiftKey) {
      event.preventDefault();
      undoLastDrag();
      return;
    }
    
    // Ctrl+Y 或 Ctrl+Shift+Z 重做
    if (
      (event.ctrlKey && event.key === 'y') ||
      (event.ctrlKey && event.shiftKey && event.key === 'z')
    ) {
      event.preventDefault();
      redoDrag();
      return;
    }
    
    // ESC 取消拖拽
    if (event.key === 'Escape' && dragStore.isDragging) {
      event.preventDefault();
      cancelDrag();
      return;
    }
  }
  
  // 生命周期
  onMounted(() => {
    document.addEventListener('keydown', handleKeyDown);
  });
  
  onUnmounted(() => {
    document.removeEventListener('keydown', handleKeyDown);
  });
  
  // 计算属性
  const isDragging = computed(() => dragStore.isDragging);
  const draggedIconIds = computed(() => dragStore.draggedIconIds);
  const canUndo = computed(() => undoRedoStore.canUndo);
  const canRedo = computed(() => undoRedoStore.canRedo);
  
  return {
    // 状态
    isDragging,
    draggedIconIds,
    canUndo,
    canRedo,
    
    // 方法
    startDrag,
    updateDragPosition,
    completeDrag,
    cancelDrag,
    undoLastDrag,
    redoDrag,
  };
}
