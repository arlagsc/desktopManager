<script setup lang="ts">
/**
 * 选择框组件
 * 
 * 显示框选时的选择框矩形。
 * 
 * **验证: 需求 6.1-6.2**
 */

import { computed } from 'vue';
import { useSelectionStore, SELECTION_CONFIG } from '../stores/selection';

// Store
const selectionStore = useSelectionStore();

// 计算属性
const boxStyle = computed(() => {
  const box = selectionStore.selectionBox;
  
  if (!box) {
    return {
      display: 'none',
    };
  }
  
  return {
    display: 'block',
    left: `${box.x}px`,
    top: `${box.y}px`,
    width: `${box.width}px`,
    height: `${box.height}px`,
    border: `1px solid ${SELECTION_CONFIG.BOX_BORDER_COLOR}`,
    backgroundColor: SELECTION_CONFIG.BOX_BACKGROUND_COLOR,
  };
});

const isVisible = computed(() => selectionStore.isBoxSelecting);
</script>

<template>
  <div
    v-if="isVisible"
    class="selection-box"
    :style="boxStyle"
  />
</template>

<style scoped>
.selection-box {
  position: absolute;
  pointer-events: none;
  z-index: 9999;
}
</style>
