<script setup lang="ts">
/**
 * 拖拽预览组件
 * 
 * 显示拖拽过程中的图标预览，提供视觉反馈。
 * 
 * **验证: 需求 5.1-5.5**
 */

import { computed, ref, watch } from 'vue';
import { useDragStore, DRAG_CONFIG } from '../stores/drag';
import type { IconId, Position, DesktopIcon, Rect } from '../../../types';

// Props
const props = defineProps<{
  /** 所有图标数据 */
  icons: DesktopIcon[];
  /** 栅栏边界列表（用于检测无效放置区域） */
  fenceBounds?: Rect[];
  /** 栅格大小（用于对齐） */
  gridSize?: number;
}>();

// Store
const dragStore = useDragStore();

// 状态
const previewIcons = ref<DesktopIcon[]>([]);

// 计算属性
const isVisible = computed(() => dragStore.isDragging);

const containerStyle = computed(() => {
  if (!isVisible.value) {
    return {
      display: 'none',
    };
  }
  
  const offset = dragStore.dragOffset;
  
  return {
    transform: `translate(${offset.x}px, ${offset.y}px)`,
    pointerEvents: 'none' as const,
  };
});

const isValidDrop = computed(() => {
  if (!dragStore.isDragging) return true;
  
  // 如果有栅栏边界，检查是否在有效区域内
  if (props.fenceBounds && props.fenceBounds.length > 0) {
    const currentPos = dragStore.dragInfo.currentPosition;
    return props.fenceBounds.some(bounds => 
      currentPos.x >= bounds.x &&
      currentPos.x <= bounds.x + bounds.width &&
      currentPos.y >= bounds.y &&
      currentPos.y <= bounds.y + bounds.height
    );
  }
  
  return true;
});

// 监听拖拽状态变化，更新预览图标
watch(
  () => dragStore.draggedIconIds,
  (draggedIds) => {
    if (draggedIds.length === 0) {
      previewIcons.value = [];
      return;
    }
    
    // 过滤出被拖拽的图标
    previewIcons.value = props.icons.filter(icon => 
      draggedIds.includes(icon.id)
    );
  },
  { immediate: true }
);

/**
 * 获取单个预览图标的样式
 */
function getIconStyle(icon: DesktopIcon): Record<string, string> {
  const opacity = isValidDrop.value 
    ? DRAG_CONFIG.PREVIEW_OPACITY 
    : DRAG_CONFIG.INVALID_OPACITY;
  
  return {
    position: 'absolute',
    left: `${icon.position.x}px`,
    top: `${icon.position.y}px`,
    opacity: opacity.toString(),
    border: isValidDrop.value ? 'none' : '2px solid red',
    borderRadius: '4px',
    pointerEvents: 'none',
  };
}
</script>

<template>
  <div 
    v-if="isVisible" 
    class="drag-preview-container"
    :class="{ 'invalid-drop': !isValidDrop }"
    :style="containerStyle"
  >
    <div
      v-for="icon in previewIcons"
      :key="icon.id"
      class="drag-preview-icon"
      :style="getIconStyle(icon)"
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
      </div>
      
      <!-- 文件名标签 -->
      <div class="icon-label">
        {{ icon.name }}
      </div>
    </div>
  </div>
</template>

<style scoped>
.drag-preview-container {
  position: fixed;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  z-index: 10000;
  pointer-events: none;
}

.drag-preview-container.invalid-drop {
  cursor: not-allowed;
}

.drag-preview-icon {
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 80px;
  padding: 4px;
  box-sizing: border-box;
  background-color: rgba(255, 255, 255, 0.9);
  border-radius: 4px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.15);
  transition: opacity 0.15s ease, border-color 0.15s ease;
}

.icon-image {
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

.icon-label {
  margin-top: 4px;
  font-size: 11px;
  color: #333;
  text-align: center;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  max-width: 100%;
}
</style>
