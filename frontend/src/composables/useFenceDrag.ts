/**
 * 围栏拖拽移动状态管理
 * 
 * 管理围栏拖拽移动的状态、边界调整和实时预览。
 * 
 * **验证: 需求 13.1-13.6**
 */

import { ref, computed, onMounted, onUnmounted } from 'vue';
import { fenceMoveIpc, adjustFenceToScreenBounds } from '../services/ipc';

/**
 * 拖拽状态枚举
 */
export type DragState = 'none' | 'dragging';

/**
 * 拖拽信息
 */
export interface DragInfo {
  /** 当前拖拽的围栏 ID */
  fenceId: string;
  /** 原始位置 */
  originalPosition: { x: number; y: number };
  /** 当前预览位置 */
  previewPosition: { x: number; y: number };
  /** 围栏尺寸 */
  size: { width: number; height: number };
  /** 拖拽状态 */
  state: DragState;
  /** 鼠标起始位置 */
  mouseStart: { x: number; y: number };
}

/**
 * 拖拽配置常量
 */
export const DRAG_CONFIG = {
  /** 更新间隔（毫秒）约 60fps */
  UPDATE_INTERVAL: 16,
  /** 预览边框颜色 */
  PREVIEW_BORDER_COLOR: '#4a9eff',
  /** 预览边框宽度 */
  PREVIEW_BORDER_WIDTH: 2,
  /** 双击检测时间窗口（毫秒） */
  DOUBLE_CLICK_WINDOW: 300,
} as const;

/**
 * 围栏拖拽 Store
 */
export function useFenceDrag() {
  // 状态
  const dragInfo = ref<DragInfo | null>(null);
  const screenSize = ref({ width: 1920, height: 1080 });
  
  // 计算属性
  const isDragging = computed(() => 
    dragInfo.value?.state === 'dragging'
  );
  
  const previewPosition = computed(() => 
    dragInfo.value?.previewPosition ?? null
  );

  /**
   * 开始拖拽
   * 
   * 当鼠标在标题栏按下并拖动时调用。
   * 
   * **验证: 需求 13.1, 13.2**
   */
  function startDrag(
    fenceId: string,
    position: { x: number; y: number },
    size: { width: number; height: number },
    mouseStart: { x: number; y: number }
  ): void {
    dragInfo.value = {
      fenceId,
      originalPosition: { ...position },
      previewPosition: { ...position },
      size: { ...size },
      state: 'dragging',
      mouseStart: { ...mouseStart },
    };
  }

  /**
   * 更新拖拽预览
   * 
   * 在拖拽过程中实时更新预览位置。
   * 
   * **验证: 需求 13.2**
   */
  function updateDragPreview(mouseX: number, mouseY: number): void {
    if (!dragInfo.value || dragInfo.value.state !== 'dragging') {
      return;
    }
    
    // 计算新位置
    const deltaX = mouseX - dragInfo.value.mouseStart.x;
    const deltaY = mouseY - dragInfo.value.mouseStart.y;
    
    let newX = dragInfo.value.originalPosition.x + deltaX;
    let newY = dragInfo.value.originalPosition.y + deltaY;
    
    // 应用边界调整（需求 13.4）
    const adjustedBounds = adjustFenceToScreenBounds(
      {
        x: newX,
        y: newY,
        width: dragInfo.value.size.width,
        height: dragInfo.value.size.height,
      },
      screenSize.value.width,
      screenSize.value.height
    );
    
    dragInfo.value.previewPosition = {
      x: adjustedBounds.x,
      y: adjustedBounds.y,
    };
  }

  /**
   * 完成拖拽
   * 
   * 用户释放鼠标时调用，保存新位置。
   * 
   * **验证: 需求 13.3, 13.5**
   */
  async function completeDrag(): Promise<{
    fenceId: string;
    newPosition: { x: number; y: number };
  } | null> {
    if (!dragInfo.value || dragInfo.value.state !== 'dragging') {
      return null;
    }
    
    const fenceId = dragInfo.value.fenceId;
    const newPosition = { ...dragInfo.value.previewPosition };
    
    // 重置状态
    dragInfo.value = null;
    
    // 保存到后端
    try {
      const result = await fenceMoveIpc.updateFencePosition(
        fenceId,
        newPosition,
        screenSize.value.width,
        screenSize.value.height
      );
      
      if (!result.success) {
        console.error('保存围栏位置失败:', result.error);
        return null;
      }
      
      return {
        fenceId,
        newPosition: result.newBounds 
          ? { x: result.newBounds.x, y: result.newBounds.y }
          : newPosition,
      };
    } catch (error) {
      console.error('保存围栏位置失败:', error);
      return null;
    }
  }

  /**
   * 取消拖拽
   */
  function cancelDrag(): void {
    dragInfo.value = null;
  }

  /**
   * 更新屏幕尺寸
   */
  function updateScreenSize(width: number, height: number): void {
    screenSize.value = { width, height };
  }

  // 生命周期
  onMounted(() => {
    // 可以在这里添加初始化逻辑
  });

  return {
    // 状态
    dragInfo,
    screenSize,
    
    // 计算属性
    isDragging,
    previewPosition,
    
    // 方法
    startDrag,
    updateDragPreview,
    completeDrag,
    cancelDrag,
    updateScreenSize,
  };
}

/**
 * 全局拖拽状态单例
 */
let dragInstance: ReturnType<typeof useFenceDrag> | null = null;

/**
 * 获取全局拖拽状态
 */
export function useFenceDragGlobal() {
  if (!dragInstance) {
    dragInstance = useFenceDrag();
  }
  return dragInstance;
}

/**
 * 双击检测器
 * 
 * 用于检测标题栏双击切换折叠状态。
 * 
 * **验证: 需求 12.4**
 */
export function useDoubleClickDetector(
  onDoubleClick: (fenceId: string) => void,
  windowMs: number = DRAG_CONFIG.DOUBLE_CLICK_WINDOW
) {
  const lastClickTime = ref<Map<string, number>>(new Map());
  
  /**
   * 记录点击并检测是否为双击
   */
  function checkAndRecord(fenceId: string): boolean {
    const now = Date.now();
    const lastTime = lastClickTime.value.get(fenceId) ?? 0;
    
    if (now - lastTime <= windowMs) {
      // 是双击，清除记录并触发回调
      lastClickTime.value.delete(fenceId);
      onDoubleClick(fenceId);
      return true;
    }
    
    // 记录本次点击时间
    lastClickTime.value.set(fenceId, now);
    return false;
  }
  
  /**
   * 清除指定围栏的点击记录
   */
  function clear(fenceId: string): void {
    lastClickTime.value.delete(fenceId);
  }
  
  return {
    checkAndRecord,
    clear,
  };
}
