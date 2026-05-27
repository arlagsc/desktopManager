/**
 * 围栏缩放状态管理
 * 
 * 管理围栏缩放的状态、边缘检测和实时预览。
 * 
 * **验证: 需求 11.1-11.9**
 */

import { ref, computed, onMounted, onUnmounted } from 'vue';
import { fenceIpc, detectResizeEdge, calculateResizedBounds } from '../services/ipc';
import type { ResizeEdge, FenceResizeConfig } from '../services/ipc';

/**
 * 缩放状态枚举
 */
export type ResizeState = 'none' | 'detecting' | 'resizing';

/**
 * 缩放信息
 */
export interface ResizeInfo {
  /** 当前缩放的围栏 ID */
  fenceId: string;
  /** 原始边界 */
  originalBounds: { x: number; y: number; width: number; height: number };
  /** 当前预览边界 */
  previewBounds: { x: number; y: number; width: number; height: number };
  /** 缩放边缘 */
  edge: ResizeEdge;
  /** 缩放状态 */
  state: ResizeState;
}

/**
 * 缩放配置常量
 */
export const RESIZE_CONFIG = {
  /** 更新间隔（毫秒）约 60fps */
  UPDATE_INTERVAL: 16,
  /** 预览边框颜色 */
  PREVIEW_BORDER_COLOR: '#4a9eff',
  /** 预览边框宽度 */
  PREVIEW_BORDER_WIDTH: 2,
} as const;

/**
 * 创建初始缩放信息
 */
function createInitialResizeInfo(): ResizeInfo | null {
  return null;
}

/**
 * 围栏缩放 Store
 */
export function useFenceResize() {
  // 状态
  const resizeInfo = ref<ResizeInfo | null>(createInitialResizeInfo());
  const config = ref<FenceResizeConfig>({
    minWidth: 120,
    minHeight: 80,
    maxWidth: 3840,
    maxHeight: 2160,
    edgeThreshold: 8,
  });
  const screenSize = ref({ width: 1920, height: 1080 });
  
  // 计算属性
  const isResizing = computed(() => 
    resizeInfo.value?.state === 'resizing'
  );
  
  const previewBounds = computed(() => 
    resizeInfo.value?.previewBounds ?? null
  );

  /**
   * 初始化配置
   */
  async function initializeConfig(): Promise<void> {
    try {
      const serverConfig = await fenceIpc.getFenceResizeConfig();
      config.value = serverConfig;
    } catch (error) {
      console.error('获取缩放配置失败，使用默认配置:', error);
    }
  }

  /**
   * 检测鼠标是否在缩放区域
   * 
   * 判断鼠标位置是否在围栏边缘 8 像素范围内。
   * 
   * **验证: 需求 11.1**
   */
  function detectResizeZone(
    fenceId: string,
    fenceBounds: { x: number; y: number; width: number; height: number },
    mouseX: number,
    mouseY: number
  ): ResizeEdge | null {
    return detectResizeEdge(fenceBounds, mouseX, mouseY, config.value.edgeThreshold);
  }

  /**
   * 获取缩放光标样式
   */
  function getResizeCursor(edge: ResizeEdge | null): string {
    if (!edge) return 'default';
    
    switch (edge) {
      case 'top':
      case 'bottom':
        return 'ns-resize';
      case 'left':
      case 'right':
        return 'ew-resize';
      case 'top_left':
      case 'bottom_right':
        return 'nwse-resize';
      case 'top_right':
      case 'bottom_left':
        return 'nesw-resize';
      default:
        return 'default';
    }
  }

  /**
   * 开始缩放
   * 
   * 当鼠标按下并拖动边缘区域时调用。
   * 
   * **验证: 需求 11.1, 11.2**
   */
  function startResize(
    fenceId: string,
    originalBounds: { x: number; y: number; width: number; height: number },
    edge: ResizeEdge
  ): void {
    resizeInfo.value = {
      fenceId,
      originalBounds: { ...originalBounds },
      previewBounds: { ...originalBounds },
      edge,
      state: 'resizing',
    };
  }

  /**
   * 更新缩放预览
   * 
   * 在缩放过程中实时更新预览边界。
   * 
   * **验证: 需求 11.2**
   */
  function updateResizePreview(mouseX: number, mouseY: number): void {
    if (!resizeInfo.value || resizeInfo.value.state !== 'resizing') {
      return;
    }
    
    const newBounds = calculateResizedBounds(
      resizeInfo.value.originalBounds,
      resizeInfo.value.edge,
      mouseX,
      mouseY,
      config.value,
      screenSize.value.width,
      screenSize.value.height
    );
    
    resizeInfo.value.previewBounds = newBounds;
  }

  /**
   * 完成缩放
   * 
   * 用户释放鼠标时调用，保存新尺寸。
   * 
   * **验证: 需求 11.3, 11.8**
   */
  async function completeResize(): Promise<{
    fenceId: string;
    newBounds: { x: number; y: number; width: number; height: number };
  } | null> {
    if (!resizeInfo.value || resizeInfo.value.state !== 'resizing') {
      return null;
    }
    
    const fenceId = resizeInfo.value.fenceId;
    const newBounds = { ...resizeInfo.value.previewBounds };
    
    // 重置状态
    resizeInfo.value = null;
    
    // 保存到后端
    try {
      const result = await fenceIpc.resizeFence(fenceId, newBounds);
      
      if (!result.success) {
        console.error('保存围栏尺寸失败:', result.error);
        return null;
      }
      
      return {
        fenceId,
        newBounds: result.newBounds ?? newBounds,
      };
    } catch (error) {
      console.error('保存围栏尺寸失败:', error);
      return null;
    }
  }

  /**
   * 取消缩放
   */
  function cancelResize(): void {
    resizeInfo.value = null;
  }

  /**
   * 更新屏幕尺寸
   */
  function updateScreenSize(width: number, height: number): void {
    screenSize.value = { width, height };
  }

  // 生命周期
  onMounted(() => {
    initializeConfig();
  });

  return {
    // 状态
    resizeInfo,
    config,
    screenSize,
    
    // 计算属性
    isResizing,
    previewBounds,
    
    // 方法
    initializeConfig,
    detectResizeZone,
    getResizeCursor,
    startResize,
    updateResizePreview,
    completeResize,
    cancelResize,
    updateScreenSize,
  };
}

/**
 * 全局缩放状态单例
 */
let resizeInstance: ReturnType<typeof useFenceResize> | null = null;

/**
 * 获取全局缩放状态
 */
export function useFenceResizeGlobal() {
  if (!resizeInstance) {
    resizeInstance = useFenceResize();
  }
  return resizeInstance;
}
