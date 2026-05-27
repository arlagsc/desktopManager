<script setup lang="ts">
/**
 * Desktop Fences Manager 应用入口
 * 
 * 提供桌面图标管理功能，支持栅栏创建、图标拖拽等。
 */

import { onMounted } from 'vue'
import DesktopView from './views/DesktopView.vue'

onMounted(() => {
  console.log('Desktop Fences Manager 已启动')
})
</script>

<template>
  <DesktopView />
</template>

<style>
/* 全局样式重置 */
* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

html, body, #app {
  width: 100%;
  height: 100%;
  overflow: hidden;
}

body {
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, 'Open Sans', 'Helvetica Neue', sans-serif;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
}

/* 透明背景 */
body {
  background-color: transparent;
}
</style>
