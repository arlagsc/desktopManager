<script setup lang="ts">
/**
 * 桌面图标组件
 * 
 * 显示单个桌面图标，支持点击选中、双击打开和拖拽移动。
 * 支持 Ctrl+点击切换选择、Shift+范围选择。
 * 支持右键上下文菜单。
 * 
 * **验证: 需求 5.1-5.7, 6.3, 6.4, 9.1-9.7**
 */

import { ref, computed, onMounted, onUnmounted } from 'vue';
import { useDragStore, DRAG_CONFIG } from '../stores/drag';
import { useSelectionStore, SELECTION_CONFIG } from '../stores/selection';
import { batchUpdateIconPositions, cancelDrag } from '../services/ipc';
import ContextMenu from './ContextMenu.vue';
import type { DesktopIcon as IDesktopIcon, Position, FenceId } from '../../../types';

// Props
const props = defineProps<{
  /** 图标数据 */
  icon: IDesktopIcon;
  /** 栅栏 ID（如果在栅栏内） */
  fenceId?: FenceId;
  /** 是否选中（外部传入） */
  isSelected?: boolean;
  /** 栅格大小 */
  gridSize?: number;
}>();

// Emits
const emit = defineEmits<{
  /** 点击事件 */
  click: [iconId: string, event: MouseEvent];
  /** 双击事件 */
  doubleClick: [iconId: string, event: MouseEvent];
  /** 选中状态变更 */
  select: [iconId: string, selected: boolean];
  /** 拖拽开始 */
  dragStart: [iconId: string, position: Position];
  /** 拖拽完成 */
  dragComplete: [iconId: string, offset: { x: number; y: number }];
  /** 位置更新 */
  positionUpdate: [iconId: string, position: Position];
}>();

// Store
const dragStore = useDragStore();
const selectionStore = useSelectionStore();

// 状态
const elementRef = ref<HTMLElement | null>(null);
const isDragging = computed(() => dragStore.isIconDragging(props.icon.id));
const dragOffset = computed(() => dragStore.getIconDragOffset(props.icon.id));

// 内部选中状态（优先使用 Store 中的状态）
const isIconSelected = computed(() => {
  // 优先使用 Store 中的选择状态
  if (selectionStore.hasSelection) {
    return selectionStore.isIconSelected(props.icon.id);
  }
  // 回退到 props 传入的状态
  return props.isSelected ?? false;
});

// 样式
const iconStyle = computed(() => {
  const baseStyle: Record<string, string> = {
    left: `${props.icon.position.x}px`,
    top: `${props.icon.position.y}px`,
  };
  
  if (isDragging.value && dragOffset.value) {
    baseStyle.transform = `translate(${dragOffset.value.x}px, ${dragOffset.value.y}px)`;
    baseStyle.opacity = DRAG_CONFIG.PREVIEW_OPACITY.toString();
    baseStyle.zIndex = '1000';
  }
  
  return baseStyle;
});

// 类名
const iconClass = computed(() => ({
  'desktop-icon': true,
  'selected': isIconSelected.value,
  'dragging': isDragging.value,
}));

/**
 * 处理鼠标按下事件
 * 
   * 支持 Ctrl+点击切换选择、Shift+范围选择。
 */
function handleMouseDown(event: MouseEvent): void {
  // 只处理左键
  if (event.button !== 0) {
    return;
  }
  
  // 阻止默认行为和事件冒泡
  event.preventDefault();
  event.stopPropagation();
  
  const modifiers = {
    ctrl: event.ctrlKey || event.metaKey,
    shift: event.shiftKey,
  };
  
  // 处理选择逻辑
  if (modifiers.ctrl) {
    // Ctrl+点击：切换选择状态
    selectionStore.toggleIconSelection(props.icon.id);
  } else if (modifiers.shift) {
    // Shift+点击：范围选择（由父组件处理）
    emit('select', props.icon.id, true);
  } else {
    // 普通点击
    if (!isIconSelected.value) {
      // 如果当前图标未选中，只选中当前图标
      selectionStore.selectIcon(props.icon.id);
    }
    // 如果当前图标已选中，保持多选状态，准备拖拽
  }
  
  // 触发拖拽开始（支持多选拖拽）
  emit('dragStart', props.icon.id, {
    x: event.clientX,
    y: event.clientY,
  });
}

/**
 * 处理点击事件
 */
function handleClick(event: MouseEvent): void {
  emit('click', props.icon.id, event);
}

/**
 * 处理双击事件
 * 
 * 使用系统默认程序打开文件。
 * 
 * **验证: 需求 8.1-8.5**
 */
async function handleDoubleClick(event: MouseEvent): Promise<void> {
  emit('doubleClick', props.icon.id, event);
  
  // 使用 IPC 打开文件
  try {
    const { openFile } = await import('../services/ipc');
    const result = await openFile(props.icon.id);
    
    if (!result.success) {
      // 显示错误提示
      console.error('打开文件失败:', result.error);
      // TODO: 显示错误对话框（需要实现对话框组件）
    }
  } catch (error) {
    console.error('调用打开文件命令失败:', error);
  }
}

/**
 * 右键菜单状态
 */
const contextMenuVisible = ref(false);
const contextMenuPosition = ref({ x: 0, y: 0 });

/**
 * 处理右键菜单
 * 
 * **验证: 需求 9.1**
 */
function handleContextMenu(event: MouseEvent): void {
  event.preventDefault();
  event.stopPropagation();
  
  // 如果当前图标未选中，选中它
  if (!isIconSelected.value) {
    selectionStore.selectIcon(props.icon.id);
  }
  
  contextMenuPosition.value = { x: event.clientX, y: event.clientY };
  contextMenuVisible.value = true;
}

/**
 * 关闭右键菜单
 */
function closeContextMenu(): void {
  contextMenuVisible.value = false;
}

/**
 * 处理菜单打开操作
 */
function handleMenuOpen(iconId: string): void {
  emit('doubleClick', iconId, new MouseEvent('dblclick'));
}

/**
 * 处理菜单删除操作
 */
async function handleMenuDelete(iconIds: string[]): Promise<void> {
  const { deleteFilesToTrash } = await import('../services/ipc');
  const filePaths = iconIds.map(id => {
    // 从 Store 获取图标数据
    // 注意：这里简化处理，实际应从父组件获取完整图标数据
    if (id === props.icon.id) {
      return props.icon.filePath;
    }
    return '';
  }).filter(Boolean);
  
  if (filePaths.length > 0) {
    const result = await deleteFilesToTrash(filePaths);
    if (!result.success) {
      console.error('删除文件失败:', result.error);
    }
  }
}

/**
 * 处理菜单重命名操作
 */
function handleMenuRename(iconId: string): void {
  // 重命名由 ContextMenu 组件内部处理
  // 这里可以触发额外的刷新逻辑
}

/**
 * 处理菜单属性操作
 */
function handleMenuProperties(iconId: string): void {
  // TODO: 实现属性对话框
  console.log('显示属性:', iconId);
}

// 生命周期
onMounted(() => {
  // 可以添加其他初始化逻辑
});

onUnmounted(() => {
  // 清理逻辑
});
</script>

<template>
  <div
    ref="elementRef"
    :class="iconClass"
    :style="iconStyle"
    @mousedown="handleMouseDown"
    @click="handleClick"
    @dblclick="handleDoubleClick"
    @contextmenu="handleContextMenu"
  >
    <!-- 图标图像 -->
    <div class="icon-image">
      <img
        v-if="icon.iconType"
        :src="`/icons/${icon.iconType}.svg`"
        :alt="icon.name"
        class="icon-img"
      />
      <div v-else class="icon-placeholder">
        {{ icon.name.charAt(0).toUpperCase() }}
      </div>
      
      <!-- 快捷方式角标 -->
      <div v-if="icon.isShortcut" class="shortcut-badge">
        <svg viewBox="0 0 16 16" class="shortcut-icon">
          <path d="M4 12l8-8M8 4h4v4" stroke="currentColor" stroke-width="2" fill="none" />
        </svg>
      </div>
    </div>
    
    <!-- 文件名标签 -->
    <div class="icon-label">
      {{ icon.name }}
    </div>
  </div>
  
  <!-- 右键上下文菜单 -->
  <ContextMenu
    :visible="contextMenuVisible"
    :x="contextMenuPosition.x"
    :y="contextMenuPosition.y"
    type="icon"
    :icon="icon"
    @close="closeContextMenu"
    @open="handleMenuOpen"
    @delete="handleMenuDelete"
    @rename="handleMenuRename"
    @properties="handleMenuProperties"
  />
</template>

<style scoped>
.desktop-icon {
  position: absolute;
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 80px;
  padding: 4px;
  box-sizing: border-box;
  cursor: pointer;
  user-select: none;
  transition: background-color 0.15s ease, border-color 0.15s ease;
  border-radius: 4px;
  border: 2px solid transparent;
}

.desktop-icon:hover {
  background-color: rgba(0, 120, 215, 0.1);
}

.desktop-icon.selected {
  background-color: rgba(0, 120, 215, 0.2);
  border-color: rgba(0, 120, 215, 0.5);
}

.desktop-icon.selected:hover {
  background-color: rgba(0, 120, 215, 0.25);
}

.desktop-icon.dragging {
  pointer-events: none;
  z-index: 1000;
}

.icon-image {
  position: relative;
  width: 48px;
  height: 48px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.icon-img {
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
}

.icon-placeholder {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  background-color: #e0e0e0;
  border-radius: 4px;
  font-size: 24px;
  font-weight: bold;
  color: #666;
}

.shortcut-badge {
  position: absolute;
  left: 0;
  bottom: 0;
  width: 16px;
  height: 16px;
  background-color: white;
  border-radius: 2px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.shortcut-icon {
  width: 12px;
  height: 12px;
  color: #666;
}

.icon-label {
  margin-top: 4px;
  font-size: 11px;
  color: #333;
  text-align: center;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  max-width: 100%;
  text-shadow: 0 0 4px white;
}

/* 深色模式适配 */
@media (prefers-color-scheme: dark) {
  .icon-label {
    color: #fff;
    text-shadow: 0 0 4px black;
  }
  
  .desktop-icon:hover {
    background-color: rgba(255, 255, 255, 0.1);
  }
  
  .desktop-icon.selected {
    background-color: rgba(255, 255, 255, 0.2);
  }
}
</style>
