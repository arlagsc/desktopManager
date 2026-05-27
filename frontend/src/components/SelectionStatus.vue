<script setup lang="ts">
/**
 * 选中状态提示组件
 * 
 * 显示当前选中图标的数量状态提示。
 * 
 * **验证: 需求 6.6**
 */

import { computed } from 'vue';
import { useSelectionStore } from '../stores/selection';

// Props - 允许外部控制显示
const props = withDefaults(
  defineProps<{
    /** 是否显示提示 */
    show?: boolean;
  }>(),
  {
    show: true,
  }
);

// Store
const selectionStore = useSelectionStore();

// 计算属性
const isVisible = computed(() => {
  return props.show && selectionStore.hasSelection;
});

const statusText = computed(() => {
  const count = selectionStore.selectionCount;
  return `已选中 ${count} 个图标`;
});
</script>

<template>
  <Transition name="fade">
    <div v-if="isVisible" class="selection-status">
      <span class="status-icon">✓</span>
      <span class="status-text">{{ statusText }}</span>
    </div>
  </Transition>
</template>

<style scoped>
.selection-status {
  position: fixed;
  bottom: 20px;
  left: 50%;
  transform: translateX(-50%);
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 16px;
  background-color: rgba(0, 120, 215, 0.9);
  color: white;
  border-radius: 20px;
  font-size: 13px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.15);
  z-index: 10000;
  pointer-events: none;
}

.status-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 18px;
  height: 18px;
  background-color: rgba(255, 255, 255, 0.2);
  border-radius: 50%;
  font-size: 12px;
}

.status-text {
  white-space: nowrap;
}

/* 过渡动画 */
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.2s ease, transform 0.2s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
  transform: translateX(-50%) translateY(10px);
}

/* 深色模式 */
@media (prefers-color-scheme: dark) {
  .selection-status {
    background-color: rgba(0, 120, 215, 0.95);
  }
}
</style>
