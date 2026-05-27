/**
 * 键盘快捷键管理
 * 
 * 处理全局和局部快捷键。
 * 
 * **验证: 需求 23.1-23.6**
 */

import { ref, onMounted, onUnmounted, computed } from 'vue';
import { useSelectionStore } from '../stores/selection';
import { fileIpc } from '../services/ipc';

/**
 * 快捷键配置
 */
export interface ShortcutConfig {
  /** 全选 */
  selectAll: string;
  /** 删除选中 */
  deleteSelected: string;
  /** 重命名 */
  rename: string;
  /** 刷新 */
  refresh: string;
  /** 搜索 */
  search: string;
  /** 复制路径 */
  copyPath: string;
  /** 粘贴 */
  paste: string;
}

/**
 * 默认快捷键配置
 */
export const DEFAULT_SHORTCUTS: ShortcutConfig = {
  selectAll: 'Control+a',
  deleteSelected: 'Delete',
  rename: 'F2',
  refresh: 'F5',
  search: 'Control+f',
  copyPath: 'Control+c',
  paste: 'Control+v',
};

/**
 * 快捷键处理函数类型
 */
type ShortcutHandler = (event: KeyboardEvent) => void | Promise<void>;

/**
 * 快捷键映射
 */
interface ShortcutMapping {
  key: string;
  ctrl: boolean;
  shift: boolean;
  alt: boolean;
  handler: ShortcutHandler;
}

/**
 * 解析快捷键字符串
 */
function parseShortcut(shortcut: string): { key: string; ctrl: boolean; shift: boolean; alt: boolean } {
  const parts = shortcut.toLowerCase().split('+');
  const key = parts[parts.length - 1];
  const ctrl = parts.includes('control') || parts.includes('ctrl');
  const shift = parts.includes('shift');
  const alt = parts.includes('alt');
  
  return { key, ctrl, shift, alt };
}

/**
 * 检查键盘事件是否匹配快捷键
 */
function matchesShortcut(event: KeyboardEvent, mapping: ShortcutMapping): boolean {
  const keyMatches = event.key.toLowerCase() === mapping.key.toLowerCase() ||
                     event.code.toLowerCase() === mapping.key.toLowerCase();
  const ctrlMatches = event.ctrlKey === mapping.ctrl;
  const shiftMatches = event.shiftKey === mapping.shift;
  const altMatches = event.altKey === mapping.alt;
  
  return keyMatches && ctrlMatches && shiftMatches && altMatches;
}

/**
 * 快捷键状态
 */
export interface KeyboardState {
  /** 是否显示搜索框 */
  isSearchVisible: boolean;
  /** 是否正在重命名 */
  isRenaming: boolean;
  /** 搜索关键词 */
  searchQuery: string;
}

/**
 * 键盘快捷键 Composable
 * 
 * **验证: 需求 23.1-23.6**
 */
export function useKeyboard(customShortcuts?: Partial<ShortcutConfig>) {
  const shortcuts = { ...DEFAULT_SHORTCUTS, ...customShortcuts };
  const selectionStore = useSelectionStore();
  
  // 状态
  const isSearchVisible = ref(false);
  const isRenaming = ref(false);
  const searchQuery = ref('');
  
  // 快捷键映射列表
  const mappings: ShortcutMapping[] = [];
  
  /**
   * 注册快捷键处理
   */
  function registerShortcut(
    shortcut: string,
    handler: ShortcutHandler
  ): void {
    const parsed = parseShortcut(shortcut);
    mappings.push({
      ...parsed,
      handler,
    });
  }
  
  /**
   * 全选处理 (需求 23.1)
   */
  const handleSelectAll: ShortcutHandler = (event) => {
    event.preventDefault();
    // 发出全选事件，由父组件处理
    window.dispatchEvent(new CustomEvent('keyboard:select-all'));
  };
  
  /**
   * 删除选中处理 (需求 23.2)
   */
  const handleDelete: ShortcutHandler = async (event) => {
    event.preventDefault();
    
    const selectedIds = Array.from(selectionStore.selectedIconIds);
    if (selectedIds.length === 0) return;
    
    // 发出删除事件
    window.dispatchEvent(new CustomEvent('keyboard:delete', {
      detail: { iconIds: selectedIds }
    }));
  };
  
  /**
   * 重命名处理 (需求 23.3)
   */
  const handleRename: ShortcutHandler = (event) => {
    event.preventDefault();
    
    const selectedIds = Array.from(selectionStore.selectedIconIds);
    if (selectedIds.length !== 1) return;
    
    isRenaming.value = true;
    window.dispatchEvent(new CustomEvent('keyboard:rename', {
      detail: { iconId: selectedIds[0] }
    }));
  };
  
  /**
   * 刷新处理 (需求 23.4)
   */
  const handleRefresh: ShortcutHandler = (event) => {
    event.preventDefault();
    window.dispatchEvent(new CustomEvent('keyboard:refresh'));
  };
  
  /**
   * 搜索处理 (需求 24.1)
   */
  const handleSearch: ShortcutHandler = (event) => {
    event.preventDefault();
    isSearchVisible.value = !isSearchVisible.value;
    
    if (!isSearchVisible.value) {
      searchQuery.value = '';
    }
  };
  
  /**
   * 复制路径处理 (需求 22.3)
   */
  const handleCopyPath: ShortcutHandler = async (event) => {
    event.preventDefault();
    
    const selectedIds = Array.from(selectionStore.selectedIconIds);
    if (selectedIds.length === 0) return;
    
    await fileIpc.copyFilePathsToClipboard(selectedIds);
  };
  
  /**
   * 粘贴处理 (需求 22.4)
   */
  const handlePaste: ShortcutHandler = async (event) => {
    event.preventDefault();
    window.dispatchEvent(new CustomEvent('keyboard:paste'));
  };
  
  /**
   * ESC 键处理
   */
  const handleEscape: ShortcutHandler = (event) => {
    if (isSearchVisible.value) {
      isSearchVisible.value = false;
      searchQuery.value = '';
      return;
    }
    
    if (isRenaming.value) {
      isRenaming.value = false;
      return;
    }
    
    // 取消选择
    selectionStore.clearSelection();
  };
  
  /**
   * 键盘事件处理
   */
  const handleKeyDown = (event: KeyboardEvent) => {
    // 检查是否在输入框中
    const target = event.target as HTMLElement;
    if (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA') {
      // ESC 键仍然生效
      if (event.key === 'Escape') {
        handleEscape(event);
      }
      return;
    }
    
    // 检查自定义快捷键映射
    for (const mapping of mappings) {
      if (matchesShortcut(event, mapping)) {
        mapping.handler(event);
        return;
      }
    }
    
    // 内置快捷键
    if (event.key === 'Escape') {
      handleEscape(event);
    }
  };
  
  // 注册默认快捷键
  registerShortcut(shortcuts.selectAll, handleSelectAll);
  registerShortcut(shortcuts.deleteSelected, handleDelete);
  registerShortcut(shortcuts.rename, handleRename);
  registerShortcut(shortcuts.refresh, handleRefresh);
  registerShortcut(shortcuts.search, handleSearch);
  registerShortcut(shortcuts.copyPath, handleCopyPath);
  registerShortcut(shortcuts.paste, handlePaste);
  
  // 生命周期
  onMounted(() => {
    window.addEventListener('keydown', handleKeyDown);
  });
  
  onUnmounted(() => {
    window.removeEventListener('keydown', handleKeyDown);
  });
  
  return {
    // 状态
    isSearchVisible,
    isRenaming,
    searchQuery,
    
    // 方法
    registerShortcut,
    
    // 配置
    shortcuts: computed(() => shortcuts),
  };
}

/**
 * 导出快捷键配置类型
 */
export type { ShortcutConfig as KeyboardShortcutConfig };
