<script setup lang="ts">
/**
 * 桌面管理主视图
 * 
 * 显示栅栏和图标，支持右键创建栅栏。
 * 
 * **验证: 需求 1-31 的前端集成**
 */

import { ref, onMounted, onUnmounted, computed } from 'vue'
import FenceContainer from '../components/FenceContainer.vue'
import DesktopIcon from '../components/DesktopIcon.vue'
import ContextMenu from '../components/ContextMenu.vue'
import { createFence } from '../services/ipc'
import type { Fence, DesktopIcon as IDesktopIcon } from '../../../types'

// 状态
const fences = ref<Fence[]>([])
const icons = ref<IDesktopIcon[]>([])
const isLoading = ref(true)

// 右键菜单状态
const contextMenuVisible = ref(false)
const contextMenuPosition = ref({ x: 0, y: 0 })

// 当前显示器 ID（简化处理，实际应从后端获取）
const currentMonitorId = ref(0)

// 屏幕尺寸
const screenSize = computed(() => ({
  width: window.innerWidth,
  height: window.innerHeight
}))

/**
 * 处理桌面右键菜单
 * 
 * 在空白区域右键显示创建栅栏选项。
 * 
 * **验证: 需求 10.1**
 */
function handleContextMenu(event: MouseEvent): void {
  // 检查是否点击在空白区域（不在栅栏或图标上）
  const target = event.target as HTMLElement
  if (target.closest('.fence-container') || target.closest('.desktop-icon')) {
    return
  }
  
  event.preventDefault()
  contextMenuPosition.value = { x: event.clientX, y: event.clientY }
  contextMenuVisible.value = true
}

/**
 * 关闭右键菜单
 */
function closeContextMenu(): void {
  contextMenuVisible.value = false
}

/**
 * 创建新栅栏
 * 
 * **验证: 需求 10.1-10.9**
 */
function handleCreateFence(): void {
  // 生成唯一 ID
  const fenceId = `fence-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`
  const name = '新栅栏'
  const bounds = {
    x: contextMenuPosition.value.x,
    y: contextMenuPosition.value.y,
    width: 200,
    height: 150
  }
  
  // 直接在前端创建栅栏（快速原型，不调用后端）
  const newFence: Fence = {
    id: fenceId,
    name,
    bounds,
    isCollapsed: false,
    expandedHeight: bounds.height,
    monitorId: currentMonitorId.value,
    icons: [],
    sortRule: 'name_asc',
    autoRules: [],
    backgroundColor: { r: 0, g: 0, b: 0, a: 51 },
    titleBarHeight: 24,
    createdAt: new Date().toISOString(),
    updatedAt: new Date().toISOString()
  }
  
  fences.value.push(newFence)
  console.log('已创建新栅栏:', newFence)
  
  closeContextMenu()
}

/**
 * 处理栅栏缩放完成
 */
function handleFenceResize(fenceId: string, newBounds: { x: number; y: number; width: number; height: number }): void {
  const fence = fences.value.find(f => f.id === fenceId)
  if (fence) {
    fence.bounds = newBounds
  }
}

/**
 * 处理栅栏移动完成
 */
function handleFenceMove(fenceId: string, newPosition: { x: number; y: number }): void {
  const fence = fences.value.find(f => f.id === fenceId)
  if (fence) {
    fence.bounds.x = newPosition.x
    fence.bounds.y = newPosition.y
  }
}

/**
 * 处理栅栏折叠状态变化
 */
function handleFenceCollapse(fenceId: string, isCollapsed: boolean): void {
  const fence = fences.value.find(f => f.id === fenceId)
  if (fence) {
    fence.isCollapsed = isCollapsed
  }
}

/**
 * 处理栅栏点击
 */
function handleFenceClick(fenceId: string): void {
  console.log('点击栅栏:', fenceId)
}

// 生命周期
onMounted(async () => {
  // 加载初始数据
  isLoading.value = true
  
  try {
    // TODO: 从后端加载栅栏列表
    // TODO: 从后端扫描桌面图标
    
    // 创建示例栅栏（演示用）
    fences.value = [
      {
        id: 'demo-fence-1',
        name: '文档',
        bounds: { x: 50, y: 50, width: 200, height: 150 },
        isCollapsed: false,
        expandedHeight: 150,
        monitorId: 0,
        icons: [],
        sortRule: 'name_asc',
        autoRules: [],
        backgroundColor: { r: 0, g: 0, b: 0, a: 51 },
        titleBarHeight: 24,
        createdAt: new Date().toISOString(),
        updatedAt: new Date().toISOString()
      },
      {
        id: 'demo-fence-2',
        name: '常用工具',
        bounds: { x: 50, y: 250, width: 200, height: 150 },
        isCollapsed: false,
        expandedHeight: 150,
        monitorId: 0,
        icons: [],
        sortRule: 'name_asc',
        autoRules: [],
        backgroundColor: { r: 0, g: 0, b: 0, a: 51 },
        titleBarHeight: 24,
        createdAt: new Date().toISOString(),
        updatedAt: new Date().toISOString()
      }
    ]
    
    // 创建示例图标（演示用）
    icons.value = [
      {
        id: 'demo-icon-1',
        path: 'C:\\Users\\Public\\Desktop\\example.txt',
        name: '示例文档.txt',
        iconType: 'file',
        position: { x: 300, y: 100 },
        size: 'medium',
        isSelected: false,
        isShortcut: false,
        fileSize: 1024,
        modifiedAt: new Date().toISOString()
      },
      {
        id: 'demo-icon-2',
        path: 'C:\\Users\\Public\\Desktop\\folder',
        name: '示例文件夹',
        iconType: 'folder',
        position: { x: 300, y: 200 },
        size: 'medium',
        isSelected: false,
        isShortcut: false,
        fileSize: 0,
        modifiedAt: new Date().toISOString()
      }
    ]
    
  } catch (error) {
    console.error('加载数据失败:', error)
  } finally {
    isLoading.value = false
  }
})

// 全局事件监听
onMounted(() => {
  document.addEventListener('contextmenu', handleContextMenu)
})

onUnmounted(() => {
  document.removeEventListener('contextmenu', handleContextMenu)
})
</script>

<template>
  <div class="desktop-view">
    <!-- 加载状态 -->
    <div v-if="isLoading" class="loading-overlay">
      <div class="loading-text">加载中...</div>
    </div>
    
    <!-- 桌面背景 -->
    <div class="desktop-background"></div>
    
    <!-- 栅栏列表 -->
    <FenceContainer
      v-for="fence in fences"
      :key="fence.id"
      :fence="fence"
      @resize="handleFenceResize"
      @move="handleFenceMove"
      @collapse="handleFenceCollapse"
      @click="handleFenceClick"
    />
    
    <!-- 图标列表 -->
    <DesktopIcon
      v-for="icon in icons"
      :key="icon.id"
      :icon="icon"
    />
    
    <!-- 右键上下文菜单 -->
    <ContextMenu
      :visible="contextMenuVisible"
      :x="contextMenuPosition.x"
      :y="contextMenuPosition.y"
      type="desktop"
      @close="closeContextMenu"
      @createFence="handleCreateFence"
    />
  </div>
</template>

<style scoped>
.desktop-view {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  overflow: hidden;
  user-select: none;
}

.desktop-background {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background-color: transparent;
  pointer-events: none;
}

.loading-overlay {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  background-color: rgba(0, 0, 0, 0.5);
  z-index: 10000;
}

.loading-text {
  font-size: 24px;
  color: #fff;
}
</style>
