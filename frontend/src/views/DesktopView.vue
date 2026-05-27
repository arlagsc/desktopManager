<script setup lang="ts">
/**
 * 桌面管理主视图
 * 
 * 显示栅栏和图标，支持右键创建栅栏。
 * 启动时从后端加载真实桌面数据。
 * 
 * **验证: 需求 1-31 的前端集成**
 */

import { ref, onMounted, onUnmounted, computed } from 'vue'
import FenceContainer from '../components/FenceContainer.vue'
import DesktopIcon from '../components/DesktopIcon.vue'
import ContextMenu from '../components/ContextMenu.vue'
import { createFence, scanDesktopIcons, getFences } from '../services/ipc'
import type { FenceData } from '../services/ipc'

// DesktopIcon 接口（前端使用）
interface IDesktopIcon {
  id: string
  path: string
  name: string
  iconType: string
  position: { x: number; y: number }
  size: string
  isSelected: boolean
  isShortcut: boolean
  fileSize: number
  modifiedAt: string
}

// Fence 接口（前端使用）
interface IFence {
  id: string
  name: string
  bounds: { x: number; y: number; width: number; height: number }
  isCollapsed: boolean
  expandedHeight: number
  monitorId: number
  icons: string[]
  sortRule: string
  autoRules: string[]
  backgroundColor: { r: number; g: number; b: number; a: number }
  titleBarHeight: number
  createdAt: string
  updatedAt: string
}

// 状态
const fences = ref<IFence[]>([])
const icons = ref<IDesktopIcon[]>([])
const isLoading = ref(true)
const loadError = ref<string | null>(null)

// 右键菜单状态
const contextMenuVisible = ref(false)
const contextMenuPosition = ref({ x: 0, y: 0 })

// 当前显示器 ID
const currentMonitorId = ref(0)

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
 * 调用后端 IPC 创建栅栏，然后刷新栅栏列表。
 * 
 * **验证: 需求 10.1-10.9**
 */
async function handleCreateFence(): Promise<void> {
  const name = '新栅栏'
  const bounds = {
    x: contextMenuPosition.value.x,
    y: contextMenuPosition.value.y,
    width: 200,
    height: 150
  }
  
  // 调用后端创建栅栏
  const result = await createFence(name, bounds, currentMonitorId.value)
  
  if (result.fenceId) {
    // 在前端添加新栅栏
    const newFence: IFence = {
      id: result.fenceId,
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
    console.log('已创建新栅栏:', newFence.id)
  } else {
    console.error('创建栅栏失败:', result.error)
  }
  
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

/**
 * 将 FenceData（后端响应）转换为前端 IFence
 */
function mapFenceData(data: FenceData): IFence {
  return {
    id: data.id,
    name: data.name,
    bounds: data.bounds,
    isCollapsed: data.isCollapsed,
    expandedHeight: data.expandedHeight,
    monitorId: data.monitorId,
    icons: data.icons || [],
    sortRule: data.sortRule || 'name_asc',
    autoRules: data.autoRules || [],
    backgroundColor: data.backgroundColor || { r: 0, g: 0, b: 0, a: 51 },
    titleBarHeight: data.titleBarHeight || 24,
    createdAt: data.createdAt,
    updatedAt: data.updatedAt,
  }
}

/**
 * 加载初始数据
 */
async function loadData(): Promise<void> {
  isLoading.value = true
  loadError.value = null
  
  try {
    // 并行加载栅栏和图标数据
    const [fenceDataList, scanResult] = await Promise.all([
      getFences(),
      scanDesktopIcons(),
    ])
    
    // 转换栅栏数据
    fences.value = fenceDataList.map(mapFenceData)
    
    // 转换图标数据
    icons.value = scanResult.icons.map(icon => ({
      id: icon.id,
      path: icon.path,
      name: icon.name,
      iconType: icon.iconType,
      position: icon.position,
      size: icon.size || 'medium',
      isSelected: false,
      isShortcut: icon.isShortcut,
      fileSize: icon.fileSize,
      modifiedAt: icon.modifiedAt,
    }))
    
    if (scanResult.truncated) {
      console.warn(`桌面文件数量超过限制，仅显示 ${scanResult.icons.length}/${scanResult.totalCount} 个`)
    }
    
    console.log(`已加载 ${fences.value.length} 个栅栏，${icons.value.length} 个图标`)
    
  } catch (error) {
    console.error('加载数据失败:', error)
    loadError.value = String(error)
    
    // 如果后端不可用（开发模式），使用演示数据
    if (fences.value.length === 0 && icons.value.length === 0) {
      console.warn('后端不可用，使用演示数据')
      loadDemoData()
    }
  } finally {
    isLoading.value = false
  }
}

/**
 * 加载演示数据（后端不可用时的降级方案）
 */
function loadDemoData(): void {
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
}

// 生命周期
onMounted(async () => {
  await loadData()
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
      <div class="loading-spinner">
        <div class="spinner"></div>
        <div class="loading-text">加载桌面...</div>
      </div>
    </div>
    
    <!-- 错误提示 -->
    <div v-if="loadError && !isLoading" class="error-toast">
      <span>⚠️ {{ loadError }}</span>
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
  background-color: rgba(0, 0, 0, 0.3);
  z-index: 10000;
}

.loading-spinner {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
}

.spinner {
  width: 40px;
  height: 40px;
  border: 3px solid rgba(255, 255, 255, 0.2);
  border-top: 3px solid #4a9eff;
  border-radius: 50%;
  animation: spin 0.8s linear infinite;
}

@keyframes spin {
  0% { transform: rotate(0deg); }
  100% { transform: rotate(360deg); }
}

.loading-text {
  font-size: 16px;
  color: rgba(255, 255, 255, 0.8);
  font-weight: 500;
}

.error-toast {
  position: fixed;
  bottom: 60px;
  left: 50%;
  transform: translateX(-50%);
  background-color: rgba(220, 50, 50, 0.9);
  color: white;
  padding: 8px 20px;
  border-radius: 8px;
  font-size: 13px;
  z-index: 9999;
  backdrop-filter: blur(8px);
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.3);
  animation: toast-in 0.3s ease;
}

@keyframes toast-in {
  from {
    opacity: 0;
    transform: translateX(-50%) translateY(10px);
  }
  to {
    opacity: 1;
    transform: translateX(-50%) translateY(0);
  }
}
</style>
