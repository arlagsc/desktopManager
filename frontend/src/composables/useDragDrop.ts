/**
 * 图标拖拽组合式函数
 * 
 * 提供图标拖拽的事件处理和状态管理。
 * 
 * **验证: 需求 5.1-5.7**
 */

import { ref, computed, onMounted, onUnmounted } from 'vue';
import { useDragStore, DRAG_CONFIG } from '../stores/drag';
import type { IconId, Position, FenceId, Rect } from '../../../types';

/**
 * 拖拽事件回调
 */
export interface DragDropCallbacks {
  /** 拖拽开始回调 */
  onDragStart?: (iconIds: IconId[], startPosition: Position) => void;
  /** 拖拽移动回调 */
  onDragMove?: (iconIds: IconId[], currentPosition: Position, offset: { x: number; y: number }) => void;
  /** 拖拽完成回调 */
  onDragComplete?: (
    iconIds: IconId[],
    offset: { x: number; y: number },
    targetFenceId?: FenceId
  ) => void;
  /** 拖拽取消回调 */
  onDragCancel?: (originalPositions: Map<IconId, Position>) => void;
}

/**
 * 栅栏信息
 */
interface FenceInfo {
  id: FenceId;
  bounds: Rect;
}

/**
 * 使用拖拽功能
 */
export function useDragDrop(callbacks: DragDropCallbacks = {}) {
  const dragStore = useDragStore();
  
  // 拖拽起始位置
  const mouseDownPosition = ref<Position | null>(null);
  // 当前选中的图标
  const selectedIconIds = ref<IconId[]>([]);
  // 原始位置记录
  const originalPositions = ref<Map<IconId, Position>>(new Map());
  // 栅栏列表（用于检测悬停）
  const fences = ref<FenceInfo[]>([]);
  
  /**
   * 设置选中的图标
   */
  function setSelectedIcons(iconIds: IconId[], positions: Map<IconId, Position>): void {
    selectedIconIds.value = iconIds;
    originalPositions.value = new Map(positions);
  }
  
  /**
   * 设置栅栏列表
   */
  function setFences(fenceList: FenceInfo[]): void {
    fences.value = fenceList;
  }
  
  /**
   * 处理鼠标按下事件
   * 
   * 记录起始位置，准备开始拖拽。
   */
  function handleMouseDown(event: MouseEvent, iconIds: IconId[]): void {
    // 只处理左键
    if (event.button !== 0) {
      return;
    }
    
    // 防止默认行为（如文本选择）
    event.preventDefault();
    
    // 记录鼠标按下位置
    mouseDownPosition.value = {
      x: event.clientX,
      y: event.clientY,
    };
    
    // 设置选中的图标
    selectedIconIds.value = iconIds;
  }
  
  /**
   * 处理鼠标移动事件
   * 
   * 检测是否进入拖拽模式，并更新拖拽位置。
   * 
   * **验证: 需求 5.1, 5.2**
   */
  function handleMouseMove(event: MouseEvent): void {
    const currentPosition: Position = {
      x: event.clientX,
      y: event.clientY,
    };
    
    // 如果鼠标没有按下，忽略
    if (!mouseDownPosition.value) {
      return;
    }
    
    // 如果拖拽还没开始，检查是否超过阈值
    if (!dragStore.isDragging) {
      const dx = Math.abs(currentPosition.x - mouseDownPosition.value.x);
      const dy = Math.abs(currentPosition.y - mouseDownPosition.value.y);
      
      if (dx > DRAG_CONFIG.DRAG_THRESHOLD || dy > DRAG_CONFIG.DRAG_THRESHOLD) {
        // 进入拖拽预览模式
        dragStore.startDragPreview(
          selectedIconIds.value,
          mouseDownPosition.value,
          originalPositions.value
        );
        
        // 触发拖拽开始回调
        callbacks.onDragStart?.(selectedIconIds.value, mouseDownPosition.value);
      }
    } else {
      // 更新拖拽位置
      dragStore.updateDragPosition(currentPosition);
      
      // 检测悬停的栅栏
      const hoverFence = findFenceAtPosition(currentPosition);
      dragStore.setHoverFence(hoverFence?.id);
      
      // 触发拖拽移动回调
      callbacks.onDragMove?.(
        dragStore.draggedIconIds,
        currentPosition,
        dragStore.dragOffset
      );
    }
  }
  
  /**
   * 处理鼠标释放事件
   * 
   * 完成或取消拖拽操作。
   * 
   * **验证: 需求 5.3, 5.4**
   */
  function handleMouseUp(event: MouseEvent): void {
    // 重置鼠标按下状态
    mouseDownPosition.value = null;
    
    if (!dragStore.isDragging) {
      return;
    }
    
    // 完成拖拽
    const result = dragStore.completeDrag();
    
    if (result) {
      // 触发拖拽完成回调
      callbacks.onDragComplete?.(
        result.iconIds,
        result.offset,
        result.targetFenceId
      );
    }
  }
  
  /**
   * 处理键盘事件
   * 
   * 按 ESC 键取消拖拽。
   * 
   * **验证: 需求 5.5**
   */
  function handleKeyDown(event: KeyboardEvent): void {
    if (event.key === 'Escape' && dragStore.isDragging) {
      // 取消拖拽
      const originalPositions = dragStore.cancelDrag();
      
      if (originalPositions) {
        // 触发取消回调
        callbacks.onDragCancel?.(originalPositions);
      }
      
      // 重置鼠标状态
      mouseDownPosition.value = null;
    }
  }
  
  /**
   * 处理右键点击
   * 
   * 右键点击取消当前拖拽。
   * 
   * **验证: 需求 5.5**
   */
  function handleContextMenu(event: MouseEvent): void {
    if (dragStore.isDragging) {
      event.preventDefault();
      
      // 取消拖拽
      const originalPositions = dragStore.cancelDrag();
      
      if (originalPositions) {
        callbacks.onDragCancel?.(originalPositions);
      }
      
      // 重置鼠标状态
      mouseDownPosition.value = null;
    }
  }
  
  /**
   * 查找指定位置的栅栏
   */
  function findFenceAtPosition(position: Position): FenceInfo | undefined {
    return fences.value.find(fence => {
      const { bounds } = fence;
      return (
        position.x >= bounds.x &&
        position.x <= bounds.x + bounds.width &&
        position.y >= bounds.y &&
        position.y <= bounds.y + bounds.height
      );
    });
  }
  
  // 计算属性
  const isDragging = computed(() => dragStore.isDragging);
  const draggedIconIds = computed(() => dragStore.draggedIconIds);
  const isValidDropZone = computed(() => dragStore.isValidDropZone());
  
  // 组件挂载时添加事件监听
  onMounted(() => {
    document.addEventListener('mousemove', handleMouseMove);
    document.addEventListener('mouseup', handleMouseUp);
    document.addEventListener('keydown', handleKeyDown);
    document.addEventListener('contextmenu', handleContextMenu);
  });
  
  // 组件卸载时移除事件监听
  onUnmounted(() => {
    document.removeEventListener('mousemove', handleMouseMove);
    document.removeEventListener('mouseup', handleMouseUp);
    document.removeEventListener('keydown', handleKeyDown);
    document.removeEventListener('contextmenu', handleContextMenu);
  });
  
  return {
    // 状态
    isDragging,
    draggedIconIds,
    isValidDropZone,
    
    // 方法
    setSelectedIcons,
    setFences,
    handleMouseDown,
    handleMouseMove,
    handleMouseUp,
    handleKeyDown,
    handleContextMenu,
  };
}
