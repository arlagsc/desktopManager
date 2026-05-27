<script setup lang="ts">
/**
 * 围栏容器组件
 * 
 * 渲染围栏标题栏和内容区域，支持缩放、折叠/展开和拖拽移动交互。
 * 支持透明背景过渡和自定义背景颜色。
 * 支持右键上下文菜单。
 * 
 * **验证: 需求 2.2-2.6, 11.1-11.9, 12.1-12.6, 13.1-13.6, 9.1-9.7**
 */

import { ref, computed, onMounted, onUnmounted } from 'vue';
import { useFenceResizeGlobal } from '../composables/useFenceResize';
import { useFenceDragGlobal, useDoubleClickDetector, DRAG_CONFIG } from '../composables/useFenceDrag';
import { fenceMoveIpc } from '../services/ipc';
import ContextMenu from './ContextMenu.vue';
import type { Fence, ResizeEdge } from '../../../types';

/**
 * 默认透明度配置
 * 
 * **验证: 需求 2.2, 2.3**
 */
const OPACITY_CONFIG = {
  /** 默认透明度 20% (alpha = 51) */
  DEFAULT_ALPHA: 51,
  /** 悬停透明度 40% (alpha = 102) */
  HOVER_ALPHA: 102,
  /** 过渡时间 200ms */
  TRANSITION_DURATION: 200,
} as const;

// Props
const props = defineProps<{
  /** 围栏数据 */
  fence: Fence;
  /** 是否选中 */
  isSelected?: boolean;
  /** 自定义背景颜色（十六进制格式，如 #1a1a2e） */
  customBackgroundColor?: string;
}>();

// Emits
const emit = defineEmits<{
  /** 缩放完成事件 */
  (e: 'resize', fenceId: string, newBounds: { x: number; y: number; width: number; height: number }): void;
  /** 移动完成事件 */
  (e: 'move', fenceId: string, newPosition: { x: number; y: number }): void;
  /** 折叠状态变化事件 */
  (e: 'collapse', fenceId: string, isCollapsed: boolean): void;
  /** 点击事件 */
  (e: 'click', fenceId: string): void;
}>();

// 状态
const fenceRef = ref<HTMLElement | null>(null);
const resizeStore = useFenceResizeGlobal();
const dragStore = useFenceDragGlobal();

// 悬停状态（需求 2.3, 2.6）
const isHovered = ref(false);

// 计算属性
const currentHeight = computed(() => 
  props.fence.isCollapsed ? props.fence.titleBarHeight : props.fence.bounds.height
);

/**
 * 计算背景颜色
 * 
 * 根据悬停状态和自定义颜色计算背景。
 * 
 * **验证: 需求 2.2-2.4, 2.6**
 */
const backgroundColor = computed(() => {
  // 根据悬停状态确定 alpha 值
  const alpha = isHovered.value ? OPACITY_CONFIG.HOVER_ALPHA : OPACITY_CONFIG.DEFAULT_ALPHA;
  
  // 如果有自定义背景颜色，使用自定义颜色
  if (props.customBackgroundColor) {
    // 解析十六进制颜色
    const hex = props.customBackgroundColor.replace('#', '');
    const r = parseInt(hex.substring(0, 2), 16);
    const g = parseInt(hex.substring(2, 4), 16);
    const b = parseInt(hex.substring(4, 6), 16);
    return `rgba(${r}, ${g}, ${b}, ${(alpha / 255).toFixed(2)})`;
  }
  
  // 默认使用黑色背景
  return `rgba(0, 0, 0, ${(alpha / 255).toFixed(2)})`;
});

/**
 * 计算标题栏背景颜色
 * 
 * 标题栏使用稍深的不透明度以提高可读性。
 */
const titleBarBackgroundColor = computed(() => {
  const alpha = isHovered.value ? 0.5 : 0.3;
  
  if (props.customBackgroundColor) {
    const hex = props.customBackgroundColor.replace('#', '');
    const r = parseInt(hex.substring(0, 2), 16);
    const g = parseInt(hex.substring(2, 4), 16);
    const b = parseInt(hex.substring(4, 6), 16);
    return `rgba(${r}, ${g}, ${b}, ${alpha})`;
  }
  
  return `rgba(0, 0, 0, ${alpha})`;
});

const containerStyle = computed(() => {
  // 如果正在拖拽，使用预览位置
  if (dragStore.isDragging.value && dragStore.previewPosition.value) {
    return {
      left: `${dragStore.previewPosition.value.x}px`,
      top: `${dragStore.previewPosition.value.y}px`,
      width: `${props.fence.bounds.width}px`,
      height: `${currentHeight.value}px`,
    };
  }
  
  return {
    left: `${props.fence.bounds.x}px`,
    top: `${props.fence.bounds.y}px`,
    width: `${props.fence.bounds.width}px`,
    height: `${currentHeight.value}px`,
  };
});

const currentCursor = ref<string>('default');

// 鼠标位置状态
const mouseState = ref<{
  isDown: boolean;
  startX: number;
  startY: number;
  detectedEdge: ResizeEdge | null;
  isOnTitleBar: boolean;
}>({
  isDown: false,
  startX: 0,
  startY: 0,
  detectedEdge: null,
  isOnTitleBar: false,
});

// 双击检测器（需求 12.4）
const doubleClickDetector = useDoubleClickDetector(async (fenceId: string) => {
  // 双击标题栏切换折叠状态
  const result = await fenceMoveIpc.toggleFenceCollapse(fenceId);
  emit('collapse', fenceId, result.isCollapsed);
});

/**
 * 处理鼠标移动
 * 
 * 检测是否在缩放区域或拖拽移动。
 * 
 * **验证: 需求 11.1, 13.2**
 */
function handleMouseMove(event: MouseEvent): void {
  if (!fenceRef.value) return;
  
  const rect = fenceRef.value.getBoundingClientRect();
  const mouseX = event.clientX;
  const mouseY = event.clientY;
  
  // 如果正在缩放，更新缩放预览
  if (resizeStore.isResizing.value) {
    resizeStore.updateResizePreview(mouseX, mouseY);
    return;
  }
  
  // 如果正在拖拽，更新拖拽预览（需求 13.2）
  if (dragStore.isDragging.value) {
    dragStore.updateDragPreview(mouseX, mouseY);
    return;
  }
  
  // 检测缩放区域
  const edge = resizeStore.detectResizeZone(
    props.fence.id,
    {
      x: rect.left,
      y: rect.top,
      width: rect.width,
      height: rect.height,
    },
    mouseX,
    mouseY
  );
  
  // 更新光标
  currentCursor.value = resizeStore.getResizeCursor(edge);
  mouseState.value.detectedEdge = edge;
}

/**
 * 处理鼠标按下
 * 
 * 开始缩放或拖拽操作。
 * 
 * **验证: 需求 11.1, 13.1**
 */
function handleMouseDown(event: MouseEvent): void {
  if (!fenceRef.value) return;
  
  // 如果在缩放区域，开始缩放
  if (mouseState.value.detectedEdge) {
    event.preventDefault();
    event.stopPropagation();
    
    mouseState.value.isDown = true;
    mouseState.value.startX = event.clientX;
    mouseState.value.startY = event.clientY;
    
    const rect = fenceRef.value.getBoundingClientRect();
    resizeStore.startResize(
      props.fence.id,
      {
        x: rect.left,
        y: rect.top,
        width: rect.width,
        height: rect.height,
      },
      mouseState.value.detectedEdge
    );
    return;
  }
  
  // 如果在标题栏，开始拖拽（需求 13.1）
  if (mouseState.value.isOnTitleBar) {
    event.preventDefault();
    event.stopPropagation();
    
    mouseState.value.isDown = true;
    mouseState.value.startX = event.clientX;
    mouseState.value.startY = event.clientY;
    
    dragStore.startDrag(
      props.fence.id,
      { x: props.fence.bounds.x, y: props.fence.bounds.y },
      { width: props.fence.bounds.width, height: currentHeight.value },
      { x: event.clientX, y: event.clientY }
    );
  }
}

/**
 * 处理鼠标释放
 * 
 * 完成缩放或拖拽操作。
 * 
 * **验证: 需求 11.3, 11.8, 13.3, 13.5**
 */
async function handleMouseUp(event: MouseEvent): Promise<void> {
  if (!mouseState.value.isDown) return;
  
  mouseState.value.isDown = false;
  
  // 完成缩放
  if (resizeStore.isResizing.value) {
    const result = await resizeStore.completeResize();
    if (result) {
      emit('resize', result.fenceId, result.newBounds);
    }
    return;
  }
  
  // 完成拖拽（需求 13.3, 13.5）
  if (dragStore.isDragging.value) {
    const result = await dragStore.completeDrag();
    if (result) {
      emit('move', result.fenceId, result.newPosition);
    }
  }
}

/**
 * 处理鼠标进入围栏
 * 
 * 开始透明度过渡。
 * 
 * **验证: 需求 2.3**
 */
function handleMouseEnter(): void {
  isHovered.value = true;
}

/**
 * 处理鼠标离开围栏
 * 
 * 恢复默认透明度。
 * 
 * **验证: 需求 2.6**
 */
function handleMouseLeave(): void {
  isHovered.value = false;
}

/**
 * 处理点击
 */
function handleClick(event: MouseEvent): void {
  // 如果点击的是缩放区域或正在拖拽，不触发选择
  if (mouseState.value.detectedEdge || dragStore.isDragging.value) return;
  
  emit('click', props.fence.id);
}

/**
 * 处理标题栏鼠标进入
 */
function handleTitleBarMouseEnter(): void {
  mouseState.value.isOnTitleBar = true;
  // 如果不在缩放区域，显示移动光标
  if (!mouseState.value.detectedEdge) {
    currentCursor.value = 'move';
  }
}

/**
 * 处理标题栏鼠标离开
 */
function handleTitleBarMouseLeave(): void {
  mouseState.value.isOnTitleBar = false;
  if (!mouseState.value.detectedEdge) {
    currentCursor.value = 'default';
  }
}

/**
 * 处理标题栏点击
 * 
 * 检测双击切换折叠状态。
 * 
 * **验证: 需求 12.4**
 */
function handleTitleBarClick(event: MouseEvent): void {
  // 检测双击
  const isDoubleClick = doubleClickDetector.checkAndRecord(props.fence.id);
  
  // 如果不是双击，且不在缩放区域，开始拖拽准备
  if (!isDoubleClick && !mouseState.value.detectedEdge) {
    // 拖拽由 mousedown 处理
  }
}

/**
 * 处理折叠按钮点击
 * 
 * **验证: 需求 12.1, 12.2**
 */
async function handleCollapseButtonClick(event: MouseEvent): Promise<void> {
  event.stopPropagation();
  
  const result = await fenceMoveIpc.toggleFenceCollapse(props.fence.id);
  emit('collapse', props.fence.id, result.isCollapsed);
}

/**
 * 右键菜单状态
 */
const contextMenuVisible = ref(false);
const contextMenuPosition = ref({ x: 0, y: 0 });

/**
 * 处理围栏右键菜单
 * 
 * **验证: 需求 9.1**
 */
function handleContextMenu(event: MouseEvent): void {
  event.preventDefault();
  event.stopPropagation();
  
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
 * 处理菜单创建栅栏操作
 */
function handleMenuCreateFence(): void {
  // 由父组件处理
  emit('click', props.fence.id);
}

// 全局事件监听
onMounted(() => {
  document.addEventListener('mousemove', handleMouseMove);
  document.addEventListener('mouseup', handleMouseUp);
  
  // 更新屏幕尺寸
  resizeStore.updateScreenSize(window.innerWidth, window.innerHeight);
  dragStore.updateScreenSize(window.innerWidth, window.innerHeight);
});

onUnmounted(() => {
  document.removeEventListener('mousemove', handleMouseMove);
  document.removeEventListener('mouseup', handleMouseUp);
});
</script>

<template>
  <div
    ref="fenceRef"
    class="fence-container"
    :class="{ 
      'fence-selected': isSelected,
      'fence-collapsed': fence.isCollapsed,
      'fence-resizing': resizeStore.isResizing.value
    }"
    :style="{
      ...containerStyle,
      backgroundColor: backgroundColor,
    }"
    @mousemove="handleMouseMove"
    @mousedown="handleMouseDown"
    @click="handleClick"
    @mouseenter="handleMouseEnter"
    @mouseleave="handleMouseLeave"
    @contextmenu="handleContextMenu"
  >
    <!-- 标题栏 -->
    <div 
      class="fence-title-bar"
      :style="{ 
        height: `${fence.titleBarHeight}px`,
        backgroundColor: titleBarBackgroundColor,
      }"
      @click="handleTitleBarClick"
      @mouseenter="handleTitleBarMouseEnter"
      @mouseleave="handleTitleBarMouseLeave"
    >
      <span class="fence-title">{{ fence.name }}</span>
      
      <!-- 折叠按钮 -->
      <button 
        class="fence-collapse-btn"
        :title="fence.isCollapsed ? '展开' : '折叠'"
        @click="handleCollapseButtonClick"
      >
        <span v-if="fence.isCollapsed">▼</span>
        <span v-else>▲</span>
      </button>
    </div>
    
    <!-- 内容区域 -->
    <div 
      v-if="!fence.isCollapsed"
      class="fence-content"
      :style="{ height: `${currentHeight - fence.titleBarHeight}px` }"
    >
      <!-- 图标将在这里渲染 -->
      <slot></slot>
    </div>
    
    <!-- 缩放预览边框 -->
    <div
      v-if="resizeStore.isResizing.value && resizeStore.previewBounds.value"
      class="fence-resize-preview"
      :style="{
        left: `${resizeStore.previewBounds.value.x - fence.bounds.x}px`,
        top: `${resizeStore.previewBounds.value.y - fence.bounds.y}px`,
        width: `${resizeStore.previewBounds.value.width}px`,
        height: `${resizeStore.previewBounds.value.height}px`,
      }"
    ></div>
    
    <!-- 缩放区域指示器 -->
    <div class="resize-zones" :style="{ cursor: currentCursor }">
      <!-- 四个边 -->
      <div class="resize-zone resize-zone-top"></div>
      <div class="resize-zone resize-zone-bottom"></div>
      <div class="resize-zone resize-zone-left"></div>
      <div class="resize-zone resize-zone-right"></div>
      <!-- 四个角 -->
      <div class="resize-zone resize-zone-top-left"></div>
      <div class="resize-zone resize-zone-top-right"></div>
      <div class="resize-zone resize-zone-bottom-left"></div>
      <div class="resize-zone resize-zone-bottom-right"></div>
    </div>
  </div>
  
  <!-- 右键上下文菜单 -->
  <ContextMenu
    :visible="contextMenuVisible"
    :x="contextMenuPosition.x"
    :y="contextMenuPosition.y"
    type="fence"
    :fence-id="fence.id"
    @close="closeContextMenu"
    @create-fence="handleMenuCreateFence"
  />
</template>

<style scoped>
.fence-container {
  position: absolute;
  border-radius: 8px;
  overflow: hidden;
  /* 需求 2.3, 2.6: 200ms 过渡 */
  transition: background-color 200ms ease;
  user-select: none;
}

.fence-container.fence-selected {
  border: 2px solid #4a9eff;
}

.fence-container.fence-resizing {
  pointer-events: none;
}

.fence-title-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 8px;
  cursor: move;
  /* 标题栏背景也需要过渡 */
  transition: background-color 200ms ease;
}

.fence-title {
  font-size: 14px;
  font-weight: 500;
  color: #ffffff;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.fence-collapse-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 20px;
  height: 20px;
  padding: 0;
  border: none;
  background: transparent;
  color: #ffffff;
  cursor: pointer;
  font-size: 12px;
}

.fence-collapse-btn:hover {
  background-color: rgba(255, 255, 255, 0.1);
  border-radius: 4px;
}

.fence-content {
  padding: 8px;
  overflow: auto;
}

/* 缩放预览边框 */
.fence-resize-preview {
  position: absolute;
  border: 2px dashed #4a9eff;
  background-color: rgba(74, 158, 255, 0.1);
  pointer-events: none;
  z-index: 100;
}

/* 缩放区域指示器（仅用于光标样式） */
.resize-zones {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  pointer-events: none;
}

.resize-zone {
  position: absolute;
  pointer-events: auto;
}

/* 边缘区域 */
.resize-zone-top {
  top: 0;
  left: 8px;
  right: 8px;
  height: 8px;
}

.resize-zone-bottom {
  bottom: 0;
  left: 8px;
  right: 8px;
  height: 8px;
}

.resize-zone-left {
  left: 0;
  top: 8px;
  bottom: 8px;
  width: 8px;
}

.resize-zone-right {
  right: 0;
  top: 8px;
  bottom: 8px;
  width: 8px;
}

/* 角落区域 */
.resize-zone-top-left {
  top: 0;
  left: 0;
  width: 8px;
  height: 8px;
}

.resize-zone-top-right {
  top: 0;
  right: 0;
  width: 8px;
  height: 8px;
}

.resize-zone-bottom-left {
  bottom: 0;
  left: 0;
  width: 8px;
  height: 8px;
}

.resize-zone-bottom-right {
  bottom: 0;
  right: 0;
  width: 8px;
  height: 8px;
}
</style>
