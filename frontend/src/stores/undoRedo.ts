/**
 * 撤销/重做状态管理
 * 
 * 管理操作历史的撤销和重做。
 * 
 * **验证: 需求 5 (支持撤销拖拽操作)**
 */

import { defineStore } from 'pinia';
import { ref, computed } from 'vue';

/**
 * 操作类型
 */
export type ActionType = 'drag' | 'delete' | 'rename' | 'create';

/**
 * 操作记录
 */
export interface ActionRecord {
  /** 操作 ID */
  id: string;
  /** 操作类型 */
  type: ActionType;
  /** 操作描述 */
  description: string;
  /** 操作时间 */
  timestamp: number;
  /** 撤销数据 */
  undoData: unknown;
  /** 重做数据 */
  redoData: unknown;
}

/**
 * 撤销/重做配置
 */
export const UNDO_REDO_CONFIG = {
  /** 最大历史记录数量 */
  MAX_HISTORY_SIZE: 100,
} as const;

/**
 * 生成唯一 ID
 */
function generateId(): string {
  return `${Date.now()}-${Math.random().toString(36).substr(2, 9)}`;
}

/**
 * 撤销/重做 Store
 */
export const useUndoRedoStore = defineStore('undoRedo', () => {
  // 状态
  const history = ref<ActionRecord[]>([]);
  const currentIndex = ref(-1);
  
  // 计算属性
  const canUndo = computed(() => currentIndex.value >= 0);
  const canRedo = computed(() => currentIndex.value < history.value.length - 1);
  const undoCount = computed(() => currentIndex.value + 1);
  const redoCount = computed(() => history.value.length - currentIndex.value - 1);
  
  /**
   * 记录拖拽操作
   * 
   * **验证: 需求 5.7**
   */
  function recordDragAction(
    iconIds: string[],
    oldPositions: Map<string, { x: number; y: number }>,
    newPositions: Map<string, { x: number; y: number }>,
    oldFenceIds?: Map<string, string | undefined>,
    newFenceIds?: Map<string, string | undefined>
  ): void {
    const record: ActionRecord = {
      id: generateId(),
      type: 'drag',
      description: `移动 ${iconIds.length} 个图标`,
      timestamp: Date.now(),
      undoData: {
        iconIds,
        positions: Object.fromEntries(oldPositions),
        fenceIds: oldFenceIds ? Object.fromEntries(oldFenceIds) : undefined,
      },
      redoData: {
        iconIds,
        positions: Object.fromEntries(newPositions),
        fenceIds: newFenceIds ? Object.fromEntries(newFenceIds) : undefined,
      },
    };
    
    pushAction(record);
  }
  
  /**
   * 推入操作记录
   */
  function pushAction(record: ActionRecord): void {
    // 如果当前不在历史末尾，删除后面的记录
    if (currentIndex.value < history.value.length - 1) {
      history.value = history.value.slice(0, currentIndex.value + 1);
    }
    
    // 添加新记录
    history.value.push(record);
    
    // 限制历史记录数量
    if (history.value.length > UNDO_REDO_CONFIG.MAX_HISTORY_SIZE) {
      history.value.shift();
    } else {
      currentIndex.value++;
    }
  }
  
  /**
   * 撤销操作
   * 
   * 返回撤销数据，由调用者执行实际撤销操作。
   * 
   * **验证: 需求 5.5**
   */
  function undo(): ActionRecord | null {
    if (!canUndo.value) {
      return null;
    }
    
    const record = history.value[currentIndex.value];
    currentIndex.value--;
    
    return record;
  }
  
  /**
   * 重做操作
   * 
   * 返回重做数据，由调用者执行实际重做操作。
   */
  function redo(): ActionRecord | null {
    if (!canRedo.value) {
      return null;
    }
    
    currentIndex.value++;
    const record = history.value[currentIndex.value];
    
    return record;
  }
  
  /**
   * 清空历史
   */
  function clearHistory(): void {
    history.value = [];
    currentIndex.value = -1;
  }
  
  /**
   * 获取撤销数据
   */
  function getUndoData<T>(record: ActionRecord): T {
    return record.undoData as T;
  }
  
  /**
   * 获取重做数据
   */
  function getRedoData<T>(record: ActionRecord): T {
    return record.redoData as T;
  }
  
  return {
    // 状态
    history,
    currentIndex,
    
    // 计算属性
    canUndo,
    canRedo,
    undoCount,
    redoCount,
    
    // 方法
    recordDragAction,
    pushAction,
    undo,
    redo,
    clearHistory,
    getUndoData,
    getRedoData,
  };
});

/**
 * 拖拽操作数据类型
 */
export interface DragActionData {
  iconIds: string[];
  positions: Record<string, { x: number; y: number }>;
  fenceIds?: Record<string, string | undefined>;
}
