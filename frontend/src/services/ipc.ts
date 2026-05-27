/**
 * Tauri IPC 服务
 * 
 * 封装与 Rust 后端的通信接口。
 * 
 * **验证: 需求 5.3, 5.5, 5.6, 5.7**
 */

import { invoke } from '@tauri-apps/api/core';
import type { IconId, Position, FenceId } from '../../../types';

/**
 * 更新图标位置结果
 */
export interface UpdateIconPositionResult {
  success: boolean;
}

/**
 * 图标位置更新项
 */
export interface IconPositionUpdate {
  iconId: IconId;
  position: Position;
  fenceId?: FenceId;
}

/**
 * 批量更新图标位置结果
 */
export interface BatchUpdateIconPositionsResult {
  success: boolean;
  failedCount: number;
}

/**
 * 图标位置记录
 */
export interface IconPosition {
  id: string;
  filePath: string;
  fenceId?: FenceId;
  position: Position;
}

/**
 * 更新单个图标位置
 * 
 * 拖拽完成后调用，保存图标的新位置。
 * 
 * **验证: 需求 5.3, 5.7**
 */
export async function updateIconPosition(
  iconId: IconId,
  position: Position,
  fenceId?: FenceId
): Promise<UpdateIconPositionResult> {
  try {
    const result = await invoke<boolean>('update_icon_position', {
      iconId,
      position,
      fenceId,
    });
    
    return { success: result };
  } catch (error) {
    console.error('更新图标位置失败:', error);
    return { success: false };
  }
}

/**
 * 批量更新图标位置
 * 
 * 多图标拖拽完成后调用，一次性更新所有图标位置。
 * 
 * **验证: 需求 5.6, 5.7**
 */
export async function batchUpdateIconPositions(
  updates: IconPositionUpdate[]
): Promise<BatchUpdateIconPositionsResult> {
  try {
    const result = await invoke<BatchUpdateIconPositionsResult>(
      'batch_update_icon_positions',
      { updates }
    );
    
    return result;
  } catch (error) {
    console.error('批量更新图标位置失败:', error);
    return { success: false, failedCount: updates.length };
  }
}

/**
 * 获取图标位置
 */
export async function getIconPosition(iconId: IconId): Promise<IconPosition | null> {
  try {
    const result = await invoke<IconPosition | null>('get_icon_position', {
      iconId,
    });
    
    return result;
  } catch (error) {
    console.error('获取图标位置失败:', error);
    return null;
  }
}

/**
 * 取消拖拽
 * 
 * 恢复图标到原始位置。
 * 
 * **验证: 需求 5.5**
 */
export async function cancelDrag(
  originalPositions: IconPositionUpdate[]
): Promise<boolean> {
  try {
    const result = await invoke<boolean>('cancel_drag', {
      originalPositions,
    });
    
    return result;
  } catch (error) {
    console.error('取消拖拽失败:', error);
    return false;
  }
}

/**
 * 打开文件结果
 */
export interface OpenFileResult {
  success: boolean;
  error?: string;
}

/**
 * 打开文件
 * 
 * 使用系统默认程序打开文件或文件夹。
 * 支持快捷方式目标解析。
 * 
 * **验证: 需求 8.1-8.5**
 */
export async function openFile(iconId: IconId): Promise<OpenFileResult> {
  try {
    const result = await invoke<OpenFileResult>('open_file', {
      iconId,
    });
    
    return result;
  } catch (error) {
    console.error('打开文件失败:', error);
    return { success: false, error: String(error) };
  }
}

/**
 * 创建栅栏结果
 */
export interface CreateFenceResult {
  fenceId: string;
  error?: string;
}

/**
 * 创建栅栏
 * 
 * 创建新栅栏并保存到数据库。
 * 支持名称验证和唯一性处理。
 * 
 * **验证: 需求 10.1-10.9**
 */
export async function createFence(
  name: string,
  bounds: { x: number; y: number; width: number; height: number },
  monitorId: number
): Promise<CreateFenceResult> {
  try {
    const result = await invoke<CreateFenceResult>('create_fence', {
      name,
      bounds,
      monitorId,
      dbPath: 'desktop_fences.db', // 使用默认数据库路径
    });
    
    return result;
  } catch (error) {
    console.error('创建栅栏失败:', error);
    return { fenceId: '', error: String(error) };
  }
}

/**
 * 缩放边缘枚举
 */
export type ResizeEdge =
  | 'top'
  | 'bottom'
  | 'left'
  | 'right'
  | 'top_left'
  | 'top_right'
  | 'bottom_left'
  | 'bottom_right';

/**
 * 围栏缩放配置
 */
export interface FenceResizeConfig {
  /** 最小宽度 */
  minWidth: number;
  /** 最小高度 */
  minHeight: number;
  /** 最大宽度 */
  maxWidth: number;
  /** 最大高度 */
  maxHeight: number;
  /** 边缘检测阈值 */
  edgeThreshold: number;
}

/**
 * 更新围栏尺寸结果
 */
export interface ResizeFenceResult {
  success: boolean;
  newBounds?: { x: number; y: number; width: number; height: number };
  error?: string;
}

/**
 * 获取围栏缩放配置
 * 
 * 获取围栏缩放的最小/最大尺寸限制。
 * 
 * **验证: 需求 11.4-11.7**
 */
export async function getFenceResizeConfig(): Promise<FenceResizeConfig> {
  try {
    const result = await invoke<FenceResizeConfig>('get_fence_resize_config');
    return result;
  } catch (error) {
    console.error('获取围栏缩放配置失败:', error);
    // 返回默认配置
    return {
      minWidth: 120,
      minHeight: 80,
      maxWidth: 3840,
      maxHeight: 2160,
      edgeThreshold: 8,
    };
  }
}

/**
 * 检测缩放边缘
 * 
 * 判断鼠标位置是否在围栏边缘 8 像素范围内。
 * 前端实现，避免频繁 IPC 调用。
 * 
 * **验证: 需求 11.1**
 */
export function detectResizeEdge(
  fenceBounds: { x: number; y: number; width: number; height: number },
  mouseX: number,
  mouseY: number,
  threshold: number = 8
): ResizeEdge | null {
  const left = fenceBounds.x;
  const right = fenceBounds.x + fenceBounds.width;
  const top = fenceBounds.y;
  const bottom = fenceBounds.y + fenceBounds.height;
  
  const nearLeft = mouseX >= left - threshold && mouseX <= left + threshold;
  const nearRight = mouseX >= right - threshold && mouseX <= right + threshold;
  const nearTop = mouseY >= top - threshold && mouseY <= top + threshold;
  const nearBottom = mouseY >= bottom - threshold && mouseY <= bottom + threshold;
  
  // 角落优先
  if (nearLeft && nearTop) return 'top_left';
  if (nearRight && nearTop) return 'top_right';
  if (nearLeft && nearBottom) return 'bottom_left';
  if (nearRight && nearBottom) return 'bottom_right';
  if (nearLeft) return 'left';
  if (nearRight) return 'right';
  if (nearTop) return 'top';
  if (nearBottom) return 'bottom';
  
  return null;
}

/**
 * 应用尺寸限制
 * 
 * 确保新尺寸在允许范围内。
 * 前端实现，用于实时预览。
 * 
 * **验证: 需求 11.4-11.7**
 */
export function applySizeConstraints(
  width: number,
  height: number,
  config: FenceResizeConfig,
  screenWidth: number,
  screenHeight: number
): { width: number; height: number } {
  const maxWidth = Math.min(config.maxWidth, screenWidth);
  const maxHeight = Math.min(config.maxHeight, screenHeight);
  
  const constrainedWidth = Math.max(config.minWidth, Math.min(width, maxWidth));
  const constrainedHeight = Math.max(config.minHeight, Math.min(height, maxHeight));
  
  return { width: constrainedWidth, height: constrainedHeight };
}

/**
 * 计算缩放后的边界
 * 
 * 根据缩放边缘和鼠标位置计算新的边界。
 * 前端实现，用于实时预览。
 */
export function calculateResizedBounds(
  originalBounds: { x: number; y: number; width: number; height: number },
  edge: ResizeEdge,
  mouseX: number,
  mouseY: number,
  config: FenceResizeConfig,
  screenWidth: number,
  screenHeight: number
): { x: number; y: number; width: number; height: number } {
  let newX = originalBounds.x;
  let newY = originalBounds.y;
  let newWidth = originalBounds.width;
  let newHeight = originalBounds.height;
  
  // 根据边缘类型计算新尺寸
  switch (edge) {
    case 'left': {
      const deltaX = originalBounds.x - mouseX;
      newWidth = originalBounds.width + deltaX;
      newX = mouseX;
      break;
    }
    case 'right': {
      newWidth = mouseX - originalBounds.x;
      break;
    }
    case 'top': {
      const deltaY = originalBounds.y - mouseY;
      newHeight = originalBounds.height + deltaY;
      newY = mouseY;
      break;
    }
    case 'bottom': {
      newHeight = mouseY - originalBounds.y;
      break;
    }
    case 'top_left': {
      const deltaX = originalBounds.x - mouseX;
      const deltaY = originalBounds.y - mouseY;
      newWidth = originalBounds.width + deltaX;
      newHeight = originalBounds.height + deltaY;
      newX = mouseX;
      newY = mouseY;
      break;
    }
    case 'top_right': {
      const deltaY = originalBounds.y - mouseY;
      newWidth = mouseX - originalBounds.x;
      newHeight = originalBounds.height + deltaY;
      newY = mouseY;
      break;
    }
    case 'bottom_left': {
      const deltaX = originalBounds.x - mouseX;
      newWidth = originalBounds.width + deltaX;
      newHeight = mouseY - originalBounds.y;
      newX = mouseX;
      break;
    }
    case 'bottom_right': {
      newWidth = mouseX - originalBounds.x;
      newHeight = mouseY - originalBounds.y;
      break;
    }
  }
  
  // 确保尺寸为正数
  newWidth = Math.max(1, newWidth);
  newHeight = Math.max(1, newHeight);
  
  // 应用尺寸限制
  const { width: constrainedWidth, height: constrainedHeight } = applySizeConstraints(
    newWidth,
    newHeight,
    config,
    screenWidth,
    screenHeight
  );
  
  // 如果尺寸被约束，调整位置以保持相对位置
  if (newWidth !== constrainedWidth) {
    if (edge === 'left' || edge === 'top_left' || edge === 'bottom_left') {
      newX = originalBounds.x + originalBounds.width - constrainedWidth;
    }
  }
  if (newHeight !== constrainedHeight) {
    if (edge === 'top' || edge === 'top_left' || edge === 'top_right') {
      newY = originalBounds.y + originalBounds.height - constrainedHeight;
    }
  }
  
  return {
    x: newX,
    y: newY,
    width: constrainedWidth,
    height: constrainedHeight,
  };
}

/**
 * 更新围栏尺寸
 * 
 * 调整围栏大小并保存到数据库。
 * 支持最小/最大尺寸限制。
 * 
 * **验证: 需求 11.1-11.9**
 */
export async function resizeFence(
  fenceId: string,
  newBounds: { x: number; y: number; width: number; height: number }
): Promise<ResizeFenceResult> {
  try {
    const result = await invoke<ResizeFenceResult>('resize_fence', {
      fenceId,
      newBounds,
    });
    
    return result;
  } catch (error) {
    console.error('更新围栏尺寸失败:', error);
    return { success: false, error: String(error) };
  }
}

/**
 * 导出所有 IPC 函数
 */
export const iconIpc = {
  updateIconPosition,
  batchUpdateIconPositions,
  getIconPosition,
  cancelDrag,
  openFile,
};

/**
 * 导出栅栏 IPC 函数
 */
export const fenceIpc = {
  createFence,
  resizeFence,
  getFenceResizeConfig,
};

// ============================================
// 数据加载功能（启动时调用）
// ============================================

/**
 * 扫描桌面图标结果
 */
export interface ScanDesktopIconsResult {
  icons: {
    id: string;
    path: string;
    name: string;
    iconType: string;
    position: { x: number; y: number };
    size: string;
    isSelected: boolean;
    isShortcut: boolean;
    fileSize: number;
    modifiedAt: string;
  }[];
  totalCount: number;
  truncated: boolean;
}

/**
 * 栅栏响应数据
 */
export interface FenceData {
  id: string;
  name: string;
  bounds: { x: number; y: number; width: number; height: number };
  isCollapsed: boolean;
  expandedHeight: number;
  monitorId: number;
  icons: string[];
  sortRule: string;
  autoRules: string[];
  backgroundColor: { r: number; g: number; b: number; a: number } | null;
  titleBarHeight: number;
  createdAt: string;
  updatedAt: string;
}

/**
 * 扫描桌面图标
 * 
 * 启动时扫描桌面目录，获取所有文件和文件夹。
 * 
 * **验证: 需求 4.1-4.7**
 */
export async function scanDesktopIcons(): Promise<ScanDesktopIconsResult> {
  try {
    const result = await invoke<ScanDesktopIconsResult>('scan_desktop_icons');
    return result;
  } catch (error) {
    console.error('扫描桌面图标失败:', error);
    return { icons: [], totalCount: 0, truncated: false };
  }
}

/**
 * 获取所有栅栏
 * 
 * 从数据库加载所有栅栏配置。
 */
export async function getFences(): Promise<FenceData[]> {
  try {
    const result = await invoke<FenceData[]>('get_fences');
    return result;
  } catch (error) {
    console.error('获取栅栏列表失败:', error);
    return [];
  }
}

/**
 * 删除栅栏
 */
export async function deleteFence(fenceId: string): Promise<{ success: boolean }> {
  try {
    const result = await invoke<{ success: boolean }>('delete_fence', { fenceId });
    return result;
  } catch (error) {
    console.error('删除栅栏失败:', error);
    return { success: false };
  }
}

/**
 * 导出数据加载 IPC 函数
 */
export const dataIpc = {
  scanDesktopIcons,
  getFences,
  deleteFence,
};

// ============================================
// 围栏折叠/展开功能（需求 12.1-12.6）
// ============================================

/**
 * 切换围栏折叠状态结果
 */
export interface ToggleFenceCollapseResult {
  isCollapsed: boolean;
  expandedHeight: number;
}

/**
 * 切换围栏折叠状态
 * 
 * 点击折叠按钮时调用，切换围栏的折叠/展开状态。
 * 折叠时保存当前高度，展开时恢复保存的高度。
 * 
 * **验证: 需求 12.1-12.6**
 */
export async function toggleFenceCollapse(
  fenceId: string
): Promise<ToggleFenceCollapseResult> {
  try {
    const result = await invoke<ToggleFenceCollapseResult>('toggle_fence_collapse', {
      fenceId,
    });
    
    return result;
  } catch (error) {
    console.error('切换围栏折叠状态失败:', error);
    return { isCollapsed: false, expandedHeight: 0 };
  }
}

// ============================================
// 围栏拖拽移动功能（需求 13.1-13.6）
// ============================================

/**
 * 更新围栏位置结果
 */
export interface UpdateFencePositionResult {
  success: boolean;
  newBounds?: { x: number; y: number; width: number; height: number };
  error?: string;
}

/**
 * 边界调整配置
 */
export interface BoundaryAdjustmentConfig {
  marginTolerance: number;
}

/**
 * 调整围栏位置使其完全在屏幕内
 * 
 * 如果围栏边界超出屏幕可见区域，自动调整位置。
 * 前端实现，用于实时预览。
 * 
 * **验证: 需求 13.4**
 */
export function adjustFenceToScreenBounds(
  fenceBounds: { x: number; y: number; width: number; height: number },
  screenWidth: number,
  screenHeight: number,
  config: BoundaryAdjustmentConfig = { marginTolerance: 0 }
): { x: number; y: number; width: number; height: number } {
  let newX = fenceBounds.x;
  let newY = fenceBounds.y;
  
  // 检查右边界
  if (fenceBounds.x + fenceBounds.width > screenWidth - config.marginTolerance) {
    newX = screenWidth - fenceBounds.width - config.marginTolerance;
  }
  
  // 检查下边界
  if (fenceBounds.y + fenceBounds.height > screenHeight - config.marginTolerance) {
    newY = screenHeight - fenceBounds.height - config.marginTolerance;
  }
  
  // 检查左边界
  if (fenceBounds.x < config.marginTolerance) {
    newX = config.marginTolerance;
  }
  
  // 检查上边界
  if (fenceBounds.y < config.marginTolerance) {
    newY = config.marginTolerance;
  }
  
  return {
    x: newX,
    y: newY,
    width: fenceBounds.width,
    height: fenceBounds.height,
  };
}

/**
 * 更新围栏位置
 * 
 * 拖拽完成后更新围栏位置。
 * 自动调整边界确保围栏完全在屏幕内。
 * 
 * **验证: 需求 13.1-13.6**
 */
export async function updateFencePosition(
  fenceId: string,
  newPosition: { x: number; y: number },
  screenWidth: number,
  screenHeight: number
): Promise<UpdateFencePositionResult> {
  try {
    const result = await invoke<UpdateFencePositionResult>('update_fence_position', {
      fenceId,
      newPosition,
      screenWidth,
      screenHeight,
    });
    
    return result;
  } catch (error) {
    console.error('更新围栏位置失败:', error);
    return { success: false, error: String(error) };
  }
}

/**
 * 导出围栏移动 IPC 函数
 */
export const fenceMoveIpc = {
  toggleFenceCollapse,
  updateFencePosition,
};

// ============================================
// 文件操作功能（需求 22.1-22.8）
// ============================================

/**
 * 文件操作结果
 */
export interface FileOperationResult {
  success: boolean;
  error?: string;
}

/**
 * 删除文件到回收站
 * 
 * 将选中的文件移动到系统回收站。
 * 
 * **验证: 需求 22.1**
 */
export async function deleteFilesToTrash(
  filePaths: string[]
): Promise<FileOperationResult> {
  try {
    const result = await invoke<FileOperationResult>('delete_files_to_trash', {
      filePaths,
    });
    
    return result;
  } catch (error) {
    console.error('删除文件失败:', error);
    return { success: false, error: String(error) };
  }
}

/**
 * 重命名文件
 * 
 * 重命名文件并检查冲突。
 * 
 * **验证: 需求 22.2, 22.6**
 */
export async function renameFile(
  filePath: string,
  newName: string
): Promise<FileOperationResult> {
  try {
    const result = await invoke<FileOperationResult>('rename_file', {
      filePath,
      newName,
    });
    
    return result;
  } catch (error) {
    console.error('重命名文件失败:', error);
    return { success: false, error: String(error) };
  }
}

/**
 * 复制文件路径到剪贴板
 * 
 * 将选中的文件路径复制到系统剪贴板。
 * 
 * **验证: 需求 22.3**
 */
export async function copyFilePathsToClipboard(
  filePaths: string[]
): Promise<FileOperationResult> {
  try {
    const result = await invoke<FileOperationResult>('copy_file_paths_to_clipboard', {
      filePaths,
    });
    
    return result;
  } catch (error) {
    console.error('复制路径失败:', error);
    return { success: false, error: String(error) };
  }
}

/**
 * 粘贴文件到目录
 * 
 * 将剪贴板中的文件复制到指定目录。
 * 
 * **验证: 需求 22.4, 22.7, 22.8**
 */
export async function pasteFilesToDirectory(
  targetDirectory: string
): Promise<FileOperationResult> {
  try {
    const result = await invoke<FileOperationResult>('paste_files_to_directory', {
      targetDirectory,
    });
    
    return result;
  } catch (error) {
    console.error('粘贴文件失败:', error);
    return { success: false, error: String(error) };
  }
}

/**
 * 导出文件操作 IPC 函数
 */
export const fileIpc = {
  deleteFilesToTrash,
  renameFile,
  copyFilePathsToClipboard,
  pasteFilesToDirectory,
};

// ============================================
// 多显示器管理功能（需求 17.1-17.5）
// ============================================

/**
 * 显示器信息（扩展）
 */
export interface DetailedMonitorInfo {
  /** 显示器唯一标识符 */
  id: number;
  /** 显示器名称 */
  name: string;
  /** 显示器边界 */
  bounds: { x: number; y: number; width: number; height: number };
  /** 是否为主显示器 */
  isPrimary: boolean;
  /** DPI 缩放比例 */
  scaleFactor: number;
}

/**
 * 显示器变化类型
 */
export type MonitorChangeType = 
  | 'connected'
  | 'disconnected'
  | 'configuration_changed';

/**
 * 显示器变化事件
 */
export interface MonitorChangeEvent {
  /** 变化类型 */
  changeType: MonitorChangeType;
  /** 受影响的显示器 */
  monitor: DetailedMonitorInfo;
}

/**
 * 获取显示器列表
 * 
 * 返回系统中所有连接的显示器信息。
 * 
 * **验证: 需求 17.1**
 */
export async function getMonitors(): Promise<DetailedMonitorInfo[]> {
  try {
    const result = await invoke<DetailedMonitorInfo[]>('get_monitors');
    return result;
  } catch (error) {
    console.error('获取显示器列表失败:', error);
    return [];
  }
}

/**
 * 将栅栏移动到主显示器
 * 
 * 当显示器断开连接时，将该显示器上的栅栏移动到主显示器。
 * 
 * **验证: 需求 17.5**
 */
export async function moveFencesToPrimaryMonitor(
  fenceIds: string[]
): Promise<FileOperationResult> {
  try {
    const result = await invoke<FileOperationResult>('move_fences_to_primary_monitor', {
      fenceIds,
    });
    
    return result;
  } catch (error) {
    console.error('移动栅栏失败:', error);
    return { success: false, error: String(error) };
  }
}

/**
 * 导出显示器管理 IPC 函数
 */
export const monitorIpc = {
  getMonitors,
  moveFencesToPrimaryMonitor,
};

// ============================================
// 栅栏跨显示器移动功能（需求 17.3-17.5）
// ============================================

/**
 * 将栅栏移动到指定显示器
 * 
 * 更新栅栏坐标到目标显示器，保持相对位置。
 * 
 * **验证: 需求 17.3**
 */
export async function moveFenceToMonitor(
  fenceId: string,
  targetMonitorId: number
): Promise<UpdateFencePositionResult> {
  try {
    const result = await invoke<UpdateFencePositionResult>('move_fence_to_monitor', {
      fenceId,
      targetMonitorId,
    });
    
    return result;
  } catch (error) {
    console.error('移动栅栏到显示器失败:', error);
    return { success: false, error: String(error) };
  }
}

/**
 * 显示器坐标转换
 * 
 * 将一个显示器上的坐标转换到另一个显示器。
 * 前端实现，用于实时预览。
 * 
 * **验证: 需求 17.3**
 */
export function convertCoordinatesBetweenMonitors(
  x: number,
  y: number,
  sourceMonitor: { bounds: { x: number; y: number; width: number; height: number } },
  targetMonitor: { bounds: { x: number; y: number; width: number; height: number } }
): { x: number; y: number } {
  // 计算相对坐标
  const relativeX = x - sourceMonitor.bounds.x;
  const relativeY = y - sourceMonitor.bounds.y;
  
  // 应用到目标显示器
  let newX = targetMonitor.bounds.x + relativeX;
  let newY = targetMonitor.bounds.y + relativeY;
  
  // 确保不超出目标显示器边界
  const maxX = targetMonitor.bounds.x + targetMonitor.bounds.width - 1;
  const maxY = targetMonitor.bounds.y + targetMonitor.bounds.height - 1;
  
  newX = Math.max(targetMonitor.bounds.x, Math.min(newX, maxX));
  newY = Math.max(targetMonitor.bounds.y, Math.min(newY, maxY));
  
  return { x: newX, y: newY };
}

/**
 * 导出跨显示器移动 IPC 函数
 */
export const crossMonitorIpc = {
  moveFenceToMonitor,
  convertCoordinatesBetweenMonitors,
};

// ============================================
// 待办事项 IPC 服务（需求 26.1-28.7）
// ============================================

/**
 * 优先级类型
 */
export type Priority = 'high' | 'medium' | 'low';

/**
 * 待办事项
 */
export interface TodoItem {
  id: string;
  listId: string;
  text: string;
  completed: boolean;
  priority: Priority;
}

/**
 * 待办列表
 */
export interface TodoList {
  id: string;
  title: string;
  position: { x: number; y: number; width: number; height: number };
  isMinimized: boolean;
  monitorId: number;
  sortMode: 'created_time' | 'priority' | 'completion_status';
  filterMode: 'all' | 'uncompleted';
  items: TodoItem[];
}

/**
 * 创建待办列表结果
 */
export interface CreateTodoListResult {
  listId: string;
  error?: string;
}

/**
 * 待办事项操作结果
 */
export interface TodoOperationResult {
  success: boolean;
  error?: string;
}

/**
 * 获取所有待办列表
 */
export async function getTodoLists(): Promise<TodoList[]> {
  try {
    const result = await invoke<TodoList[]>('get_todo_lists');
    return result;
  } catch (error) {
    console.error('获取待办列表失败:', error);
    return [];
  }
}

/**
 * 创建待办列表
 */
export async function createTodoList(
  title: string,
  position: { x: number; y: number; width: number; height: number }
): Promise<CreateTodoListResult> {
  try {
    const result = await invoke<CreateTodoListResult>('create_todo_list', {
      title,
      position,
    });
    return result;
  } catch (error) {
    console.error('创建待办列表失败:', error);
    return { listId: '', error: String(error) };
  }
}

/**
 * 更新待办列表
 */
export async function updateTodoList(
  listId: string,
  updates: Partial<TodoList>
): Promise<TodoOperationResult> {
  try {
    const result = await invoke<TodoOperationResult>('update_todo_list', {
      listId,
      updates,
    });
    return result;
  } catch (error) {
    console.error('更新待办列表失败:', error);
    return { success: false, error: String(error) };
  }
}

/**
 * 删除待办列表
 */
export async function deleteTodoList(listId: string): Promise<TodoOperationResult> {
  try {
    const result = await invoke<TodoOperationResult>('delete_todo_list', {
      listId,
    });
    return result;
  } catch (error) {
    console.error('删除待办列表失败:', error);
    return { success: false, error: String(error) };
  }
}

/**
 * 添加待办事项
 */
export async function addTodoItem(
  listId: string,
  text: string,
  priority: Priority = 'medium'
): Promise<TodoOperationResult> {
  try {
    const result = await invoke<TodoOperationResult>('add_todo_item', {
      listId,
      text,
      priority,
    });
    return result;
  } catch (error) {
    console.error('添加待办事项失败:', error);
    return { success: false, error: String(error) };
  }
}

/**
 * 更新待办事项
 */
export async function updateTodoItem(
  itemId: string,
  updates: Partial<TodoItem>
): Promise<TodoOperationResult> {
  try {
    const result = await invoke<TodoOperationResult>('update_todo_item', {
      itemId,
      updates,
    });
    return result;
  } catch (error) {
    console.error('更新待办事项失败:', error);
    return { success: false, error: String(error) };
  }
}

/**
 * 删除待办事项
 */
export async function deleteTodoItem(itemId: string): Promise<TodoOperationResult> {
  try {
    const result = await invoke<TodoOperationResult>('delete_todo_item', {
      itemId,
    });
    return result;
  } catch (error) {
    console.error('删除待办事项失败:', error);
    return { success: false, error: String(error) };
  }
}

/**
 * 切换待办事项完成状态
 */
export async function toggleTodoItemCompleted(itemId: string): Promise<TodoOperationResult> {
  try {
    const result = await invoke<TodoOperationResult>('toggle_todo_item_completed', {
      itemId,
    });
    return result;
  } catch (error) {
    console.error('切换待办事项状态失败:', error);
    return { success: false, error: String(error) };
  }
}

/**
 * 导出待办事项 IPC 函数
 */
export const todoIpc = {
  getTodoLists,
  createTodoList,
  updateTodoList,
  deleteTodoList,
  addTodoItem,
  updateTodoItem,
  deleteTodoItem,
  toggleTodoItemCompleted,
};
