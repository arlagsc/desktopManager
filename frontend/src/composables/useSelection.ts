/**
 * 图标选择功能组合式函数
 * 
 * 处理框选、Ctrl+点击、Shift+点击和 Ctrl+A 全选等选择逻辑。
 * 
 * **验证: 需求 6.1-6.6, 23.1**
 */

import { ref, onMounted, onUnmounted, computed } from 'vue';
import { useSelectionStore, SELECTION_CONFIG, type SelectionModifiers } from '../stores/selection';
import type { IconId, Position } from '../../../types';

/**
 * 图标数据接口
 */
export interface IconData {
  id: IconId;
  position: Position;
}

/**
 * 配置选项
 */
export interface UseSelectionOptions {
  /** 获取所有图标的函数 */
  getIcons: () => IconData[];
  /** 获取容器元素的函数 */
  getContainer?: () => HTMLElement | null;
  /** 选择变更回调 */
  onSelectionChange?: (iconIds: IconId[]) => void;
}

/**
 * 选择功能组合式函数
 */
export function useSelection(options: UseSelectionOptions) {
  const { getIcons, getContainer, onSelectionChange } = options;
  
  // Store
  const selectionStore = useSelectionStore();
  
  // 状态
  const isMouseDown = ref(false);
  const mouseDownPosition = ref<Position | null>(null);
  const mouseDownTarget = ref<EventTarget | null>(null);
  
  /**
   * 获取当前修饰键状态
   */
  function getModifiers(event: MouseEvent | KeyboardEvent): SelectionModifiers {
    return {
      ctrl: event.ctrlKey || event.metaKey, // 支持 macOS 的 Command 键
      shift: event.shiftKey,
    };
  }
  
  /**
   * 处理鼠标按下事件
   * 
   * 在空白区域按下鼠标时，准备开始框选。
   */
  function handleMouseDown(event: MouseEvent): void {
    // 只处理左键
    if (event.button !== 0) {
      return;
    }
    
    const target = event.target as HTMLElement;
    
    // 检查是否点击在空白区域（不是图标）
    const isClickOnIcon = target.closest('.desktop-icon') !== null;
    
    if (isClickOnIcon) {
      // 点击在图标上，不处理框选
      return;
    }
    
    // 记录鼠标按下状态
    isMouseDown.value = true;
    mouseDownPosition.value = { x: event.clientX, y: event.clientY };
    mouseDownTarget.value = event.target;
    
    // 如果没有按 Ctrl 或 Shift，清除选择
    const modifiers = getModifiers(event);
    if (!modifiers.ctrl && !modifiers.shift) {
      selectionStore.clearSelection();
    }
  }
  
  /**
   * 处理鼠标移动事件
   * 
   * 如果移动超过阈值，开始框选。
   */
  function handleMouseMove(event: MouseEvent): void {
    if (!isMouseDown.value || !mouseDownPosition.value) {
      return;
    }
    
    const currentPos = { x: event.clientX, y: event.clientY };
    
    // 计算移动距离
    const dx = Math.abs(currentPos.x - mouseDownPosition.value.x);
    const dy = Math.abs(currentPos.y - mouseDownPosition.value.y);
    
    // 检查是否超过阈值
    if (dx > SELECTION_CONFIG.SELECTION_THRESHOLD || dy > SELECTION_CONFIG.SELECTION_THRESHOLD) {
      // 开始框选
      if (selectionStore.selectionMode !== 'box') {
        selectionStore.startBoxSelection(mouseDownPosition.value, getModifiers(event));
      }
      
      // 更新框选位置
      selectionStore.updateBoxSelection(currentPos);
      
      // 检测框选范围内的图标
      updateSelectionInBox();
    }
  }
  
  /**
   * 处理鼠标释放事件
   */
  function handleMouseUp(event: MouseEvent): void {
    if (!isMouseDown.value) {
      return;
    }
    
    // 如果正在进行框选，结束框选
    if (selectionStore.isBoxSelecting) {
      const selectedIds = selectionStore.endBoxSelection();
      onSelectionChange?.(selectedIds);
    }
    
    // 重置状态
    isMouseDown.value = false;
    mouseDownPosition.value = null;
    mouseDownTarget.value = null;
  }
  
  /**
   * 更新框选范围内的图标选择状态
   */
  function updateSelectionInBox(): void {
    const box = selectionStore.selectionBox;
    if (!box) {
      return;
    }
    
    const icons = getIcons();
    const iconWidth = 80;
    const iconHeight = 80;
    
    // 找到与选择框相交的图标
    const iconsInBox: IconId[] = [];
    
    for (const icon of icons) {
      const iconRect = {
        x: icon.position.x,
        y: icon.position.y,
        width: iconWidth,
        height: iconHeight,
      };
      
      if (rectsIntersect(box, iconRect)) {
        iconsInBox.push(icon.id);
      }
    }
    
    // 更新选择状态（使用 replace 模式会清除之前的选择）
    selectionStore.selectIcons(iconsInBox, 'replace');
  }
  
  /**
   * 处理图标点击
   * 
   * **验证: 需求 6.3, 6.4**
   */
  function handleIconClick(iconId: IconId, event: MouseEvent): void {
    const modifiers = getModifiers(event);
    const icons = getIcons();
    
    selectionStore.handleIconClick(iconId, modifiers, icons);
    onSelectionChange?.(selectionStore.getSelectedIconIds());
  }
  
  /**
   * 处理键盘事件
   * 
   * **验证: 需求 23.1 (Ctrl+A 全选)**
   */
  function handleKeyDown(event: KeyboardEvent): void {
    // Ctrl+A 全选
    if ((event.ctrlKey || event.metaKey) && event.key === 'a') {
      event.preventDefault();
      const icons = getIcons();
      selectionStore.selectAll(icons.map(icon => icon.id));
      onSelectionChange?.(selectionStore.getSelectedIconIds());
    }
    
    // Escape 取消选择
    if (event.key === 'Escape') {
      selectionStore.clearSelection();
      selectionStore.cancelBoxSelection();
      onSelectionChange?.([]);
    }
  }
  
  /**
   * 检查两个矩形是否相交
   */
  function rectsIntersect(a: { x: number; y: number; width: number; height: number }, b: { x: number; y: number; width: number; height: number }): boolean {
    return !(
      a.x + a.width < b.x ||
      b.x + b.width < a.x ||
      a.y + a.height < b.y ||
      b.y + b.height < a.y
    );
  }
  
  // 事件监听
  onMounted(() => {
    const container = getContainer?.() || document;
    
    container.addEventListener('mousedown', handleMouseDown as EventListener);
    document.addEventListener('mousemove', handleMouseMove as EventListener);
    document.addEventListener('mouseup', handleMouseUp as EventListener);
    document.addEventListener('keydown', handleKeyDown as EventListener);
  });
  
  onUnmounted(() => {
    const container = getContainer?.() || document;
    
    container.removeEventListener('mousedown', handleMouseDown as EventListener);
    document.removeEventListener('mousemove', handleMouseMove as EventListener);
    document.removeEventListener('mouseup', handleMouseUp as EventListener);
    document.removeEventListener('keydown', handleKeyDown as EventListener);
  });
  
  return {
    // 状态
    isMouseDown,
    selectionStore,
    
    // 方法
    handleIconClick,
    handleMouseDown,
    handleMouseMove,
    handleMouseUp,
    handleKeyDown,
  };
}

/**
 * 导出类型
 */
export type UseSelectionReturn = ReturnType<typeof useSelection>;
