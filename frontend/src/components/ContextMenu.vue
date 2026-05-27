<script setup lang="ts">
/**
 * 右键上下文菜单组件
 * 
 * 支持图标右键菜单和桌面右键菜单。
 * 显示打开、删除、重命名、属性等菜单项。
 * 
 * **验证: 需求 9.1-9.7**
 */

import { ref, computed, onMounted, onUnmounted, watch } from 'vue';
import { fileIpc } from '../services/ipc';
import { useSelectionStore } from '../stores/selection';
import type { DesktopIcon as IDesktopIcon, FenceId } from '../../../types';

/**
 * 菜单项定义
 */
export interface MenuItem {
  /** 菜单项唯一标识 */
  id: string;
  /** 显示文本 */
  label: string;
  /** 图标（可选） */
  icon?: string;
  /** 是否禁用 */
  disabled?: boolean;
  /** 分隔线 */
  divider?: boolean;
  /** 子菜单 */
  children?: MenuItem[];
  /** 快捷键提示 */
  shortcut?: string;
}

// Props
const props = defineProps<{
  /** 是否显示菜单 */
  visible: boolean;
  /** 菜单位置 X */
  x: number;
  /** 菜单位置 Y */
  y: number;
  /** 菜单类型 */
  type: 'icon' | 'desktop' | 'fence';
  /** 关联的图标（图标菜单时） */
  icon?: IDesktopIcon;
  /** 关联的栅栏 ID（栅栏菜单时） */
  fenceId?: FenceId;
}>();

// Emits
const emit = defineEmits<{
  /** 关闭菜单 */
  (e: 'close'): void;
  /** 打开文件 */
  (e: 'open', iconId: string): void;
  /** 删除文件 */
  (e: 'delete', iconIds: string[]): void;
  /** 重命名文件 */
  (e: 'rename', iconId: string): void;
  /** 显示属性 */
  (e: 'properties', iconId: string): void;
  /** 刷新桌面 */
  (e: 'refresh'): void;
  /** 粘贴文件 */
  (e: 'paste', targetPath?: string): void;
  /** 显示设置 */
  (e: 'openSettings'): void;
  /** 创建栅栏 */
  (e: 'createFence'): void;
}>();

// Store
const selectionStore = useSelectionStore();

// 状态
const menuRef = ref<HTMLElement | null>(null);
const activeSubmenu = ref<string | null>(null);
const isRenaming = ref(false);
const renameValue = ref('');

/**
 * 计算图标菜单项
 * 
 * **验证: 需求 9.1**
 */
const iconMenuItems = computed<MenuItem[]>(() => {
  const selectedCount = selectionStore.selectedIconIds.length;
  const isMultiple = selectedCount > 1;
  
  return [
    {
      id: 'open',
      label: '打开',
      icon: 'open',
      shortcut: 'Enter',
    },
    {
      id: 'divider-1',
      label: '',
      divider: true,
    },
    {
      id: 'cut',
      label: '剪切',
      icon: 'cut',
      shortcut: 'Ctrl+X',
      disabled: true, // TODO: 实现剪切功能
    },
    {
      id: 'copy',
      label: '复制',
      icon: 'copy',
      shortcut: 'Ctrl+C',
      disabled: true, // TODO: 实现复制功能
    },
    {
      id: 'paste',
      label: '粘贴',
      icon: 'paste',
      shortcut: 'Ctrl+V',
    },
    {
      id: 'divider-2',
      label: '',
      divider: true,
    },
    {
      id: 'delete',
      label: isMultiple ? `删除 (${selectedCount} 项)` : '删除',
      icon: 'delete',
      shortcut: 'Delete',
    },
    {
      id: 'rename',
      label: '重命名',
      icon: 'rename',
      shortcut: 'F2',
      disabled: isMultiple, // 多选时禁用重命名
    },
    {
      id: 'divider-3',
      label: '',
      divider: true,
    },
    {
      id: 'copy-path',
      label: '复制路径',
      icon: 'copy-path',
    },
    {
      id: 'properties',
      label: '属性',
      icon: 'properties',
      shortcut: 'Alt+Enter',
    },
  ];
});

/**
 * 计算桌面菜单项
 * 
 * **验证: 需求 9.2**
 */
const desktopMenuItems = computed<MenuItem[]>(() => [
  {
    id: 'view',
    label: '查看',
    icon: 'view',
    children: [
      { id: 'view-large', label: '大图标' },
      { id: 'view-medium', label: '中等图标' },
      { id: 'view-small', label: '小图标' },
    ],
  },
  {
    id: 'sort',
    label: '排序方式',
    icon: 'sort',
    children: [
      { id: 'sort-name', label: '名称' },
      { id: 'sort-type', label: '类型' },
      { id: 'sort-size', label: '大小' },
      { id: 'sort-date', label: '修改日期' },
    ],
  },
  {
    id: 'refresh',
    label: '刷新',
    icon: 'refresh',
    shortcut: 'F5',
  },
  {
    id: 'divider-1',
    label: '',
    divider: true,
  },
  {
    id: 'paste',
    label: '粘贴',
    icon: 'paste',
    shortcut: 'Ctrl+V',
  },
  {
    id: 'divider-2',
    label: '',
    divider: true,
  },
  {
    id: 'create-fence',
    label: '新建栅栏',
    icon: 'fence',
  },
  {
    id: 'settings',
    label: '显示设置',
    icon: 'settings',
  },
]);

/**
 * 计算栅栏菜单项
 */
const fenceMenuItems = computed<MenuItem[]>(() => [
  {
    id: 'edit-fence',
    label: '编辑栅栏',
    icon: 'edit',
  },
  {
    id: 'rename-fence',
    label: '重命名栅栏',
    icon: 'rename',
  },
  {
    id: 'divider-1',
    label: '',
    divider: true,
  },
  {
    id: 'delete-fence',
    label: '删除栅栏',
    icon: 'delete',
  },
  {
    id: 'divider-2',
    label: '',
    divider: true,
  },
  {
    id: 'fence-settings',
    label: '栅栏设置',
    icon: 'settings',
  },
]);

/**
 * 当前菜单项
 */
const menuItems = computed<MenuItem[]>(() => {
  switch (props.type) {
    case 'icon':
      return iconMenuItems.value;
    case 'desktop':
      return desktopMenuItems.value;
    case 'fence':
      return fenceMenuItems.value;
    default:
      return [];
  }
});

/**
 * 计算菜单位置样式
 * 确保菜单不超出屏幕边界
 */
const menuStyle = computed(() => {
  if (!menuRef.value) {
    return {
      left: `${props.x}px`,
      top: `${props.y}px`,
    };
  }
  
  const menuWidth = 200; // 菜单宽度估算
  const menuHeight = menuItems.value.length * 32; // 每项约 32px 高度
  const padding = 8;
  
  let x = props.x;
  let y = props.y;
  
  // 确保不超出右边界
  if (x + menuWidth + padding > window.innerWidth) {
    x = window.innerWidth - menuWidth - padding;
  }
  
  // 确保不超出下边界
  if (y + menuHeight + padding > window.innerHeight) {
    y = window.innerHeight - menuHeight - padding;
  }
  
  // 确保不超出左边界和上边界
  x = Math.max(padding, x);
  y = Math.max(padding, y);
  
  return {
    left: `${x}px`,
    top: `${y}px`,
  };
});

/**
 * 处理菜单项点击
 * 
 * **验证: 需求 9.1-9.7**
 */
async function handleItemClick(item: MenuItem): Promise<void> {
  if (item.disabled || item.divider || item.children) {
    return;
  }
  
  switch (item.id) {
    case 'open':
      if (props.icon) {
        emit('open', props.icon.id);
      }
      break;
      
    case 'delete':
      if (selectionStore.selectedIconIds.length > 0) {
        emit('delete', selectionStore.selectedIconIds);
      } else if (props.icon) {
        emit('delete', [props.icon.id]);
      }
      break;
      
    case 'rename':
      if (props.icon) {
        startRename();
      }
      break;
      
    case 'properties':
      if (props.icon) {
        emit('properties', props.icon.id);
      }
      break;
      
    case 'copy-path':
      if (props.icon) {
        await fileIpc.copyFilePathsToClipboard([props.icon.path]);
      }
      break;
      
    case 'paste':
      emit('paste', props.icon?.path);
      break;
      
    case 'refresh':
      emit('refresh');
      break;
      
    case 'settings':
      emit('openSettings');
      break;
      
    case 'create-fence':
      emit('createFence');
      break;
      
    case 'edit-fence':
    case 'rename-fence':
    case 'delete-fence':
    case 'fence-settings':
      // TODO: 实现栅栏编辑功能
      console.log(`栅栏操作: ${item.id}`);
      break;
      
    default:
      console.log(`菜单项点击: ${item.id}`);
  }
  
  emit('close');
}

/**
 * 开始重命名
 */
function startRename(): void {
  if (!props.icon) return;
  
  isRenaming.value = true;
  renameValue.value = props.icon.name;
  
  // 聚焦输入框
  setTimeout(() => {
    const input = document.querySelector('.rename-input') as HTMLInputElement;
    if (input) {
      input.focus();
      input.select();
    }
  }, 0);
}

/**
 * 完成重命名
 */
async function finishRename(): Promise<void> {
  if (!props.icon || !renameValue.value.trim()) {
    cancelRename();
    return;
  }
  
  const newName = renameValue.value.trim();
  
  if (newName !== props.icon.name) {
    const result = await fileIpc.renameFile(props.icon.path, newName);
    
    if (result.success) {
      emit('rename', props.icon.id);
    } else {
      console.error('重命名失败:', result.error);
      // TODO: 显示错误提示
    }
  }
  
  isRenaming.value = false;
  emit('close');
}

/**
 * 取消重命名
 */
function cancelRename(): void {
  isRenaming.value = false;
  renameValue.value = '';
}

/**
 * 处理重命名键盘事件
 */
function handleRenameKeydown(event: KeyboardEvent): void {
  if (event.key === 'Enter') {
    finishRename();
  } else if (event.key === 'Escape') {
    cancelRename();
    emit('close');
  }
}

/**
 * 处理鼠标进入菜单项（显示子菜单）
 */
function handleItemMouseEnter(item: MenuItem): void {
  if (item.children) {
    activeSubmenu.value = item.id;
  } else {
    activeSubmenu.value = null;
  }
}

/**
 * 处理鼠标离开菜单
 */
function handleMouseLeave(): void {
  activeSubmenu.value = null;
}

/**
 * 点击菜单外部关闭
 */
function handleClickOutside(event: MouseEvent): void {
  if (menuRef.value && !menuRef.value.contains(event.target as Node)) {
    emit('close');
  }
}

// 监听器
watch(() => props.visible, (visible) => {
  if (visible) {
    isRenaming.value = false;
    activeSubmenu.value = null;
    // 延迟添加点击监听，避免立即关闭
    setTimeout(() => {
      document.addEventListener('click', handleClickOutside);
    }, 0);
  } else {
    document.removeEventListener('click', handleClickOutside);
  }
});

// 生命周期
onUnmounted(() => {
  document.removeEventListener('click', handleClickOutside);
});
</script>

<template>
  <Teleport to="body">
    <div
      v-if="visible"
      ref="menuRef"
      class="context-menu"
      :style="menuStyle"
      @mouseleave="handleMouseLeave"
    >
      <!-- 重命名输入框 -->
      <div v-if="isRenaming" class="rename-container">
        <input
          v-model="renameValue"
          class="rename-input"
          type="text"
          @keydown="handleRenameKeydown"
          @blur="finishRename"
        />
      </div>
      
      <!-- 菜单项列表 -->
      <template v-else>
        <div
          v-for="item in menuItems"
          :key="item.id"
          class="menu-item"
          :class="{
            'menu-item-disabled': item.disabled,
            'menu-item-divider': item.divider,
            'menu-item-has-children': item.children,
          }"
          @click="handleItemClick(item)"
          @mouseenter="handleItemMouseEnter(item)"
        >
          <!-- 分隔线 -->
          <template v-if="item.divider">
            <div class="divider-line"></div>
          </template>
          
          <!-- 普通菜单项 -->
          <template v-else>
            <span class="menu-item-icon" v-if="item.icon">
              <!-- 图标占位，实际使用时替换为图标组件 -->
              <span class="icon-placeholder">{{ item.icon.charAt(0).toUpperCase() }}</span>
            </span>
            <span class="menu-item-label">{{ item.label }}</span>
            <span class="menu-item-shortcut" v-if="item.shortcut">{{ item.shortcut }}</span>
            <span class="menu-item-arrow" v-if="item.children">▶</span>
            
            <!-- 子菜单 -->
            <div
              v-if="item.children && activeSubmenu === item.id"
              class="submenu"
            >
              <div
                v-for="subItem in item.children"
                :key="subItem.id"
                class="menu-item submenu-item"
                @click.stop="handleItemClick(subItem)"
              >
                <span class="menu-item-label">{{ subItem.label }}</span>
              </div>
            </div>
          </template>
        </div>
      </template>
    </div>
  </Teleport>
</template>

<style scoped>
.context-menu {
  position: fixed;
  min-width: 180px;
  max-width: 280px;
  background-color: rgba(30, 30, 30, 0.95);
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 8px;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.4);
  padding: 4px 0;
  z-index: 10000;
  backdrop-filter: blur(10px);
  animation: menu-fade-in 0.15s ease;
}

@keyframes menu-fade-in {
  from {
    opacity: 0;
    transform: scale(0.95);
  }
  to {
    opacity: 1;
    transform: scale(1);
  }
}

.menu-item {
  display: flex;
  align-items: center;
  padding: 6px 12px;
  cursor: pointer;
  user-select: none;
  position: relative;
}

.menu-item:hover:not(.menu-item-disabled):not(.menu-item-divider) {
  background-color: rgba(74, 158, 255, 0.3);
}

.menu-item-disabled {
  opacity: 0.5;
  cursor: default;
}

.menu-item-divider {
  padding: 4px 0;
  cursor: default;
}

.divider-line {
  width: 100%;
  height: 1px;
  background-color: rgba(255, 255, 255, 0.1);
}

.menu-item-icon {
  width: 20px;
  height: 20px;
  margin-right: 8px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.icon-placeholder {
  font-size: 12px;
  font-weight: bold;
  color: #fff;
}

.menu-item-label {
  flex: 1;
  font-size: 13px;
  color: #fff;
}

.menu-item-shortcut {
  font-size: 11px;
  color: rgba(255, 255, 255, 0.5);
  margin-left: 16px;
}

.menu-item-arrow {
  font-size: 10px;
  color: rgba(255, 255, 255, 0.5);
  margin-left: 8px;
}

/* 子菜单 */
.submenu {
  position: absolute;
  left: 100%;
  top: 0;
  min-width: 150px;
  background-color: rgba(30, 30, 30, 0.95);
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 8px;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.4);
  padding: 4px 0;
  z-index: 10001;
}

.submenu-item {
  padding: 6px 12px;
}

/* 重命名输入框 */
.rename-container {
  padding: 8px;
}

.rename-input {
  width: 100%;
  padding: 6px 8px;
  font-size: 13px;
  border: 1px solid rgba(74, 158, 255, 0.5);
  border-radius: 4px;
  background-color: rgba(0, 0, 0, 0.3);
  color: #fff;
  outline: none;
}

.rename-input:focus {
  border-color: rgba(74, 158, 255, 1);
}

/* 深色模式适配 */
@media (prefers-color-scheme: dark) {
  .context-menu {
    background-color: rgba(30, 30, 30, 0.95);
  }
}
</style>
