/**
 * Tauri IPC 命令和事件类型定义
 * 定义前后端通信接口
 */

import type {
  Position,
  Rect,
  IconSize,
  SortRule,
  MonitorInfo,
  Fence,
  FenceId,
  CreateFenceRequest,
  DesktopIcon,
  IconId,
  TodoItem,
  TodoId,
  TodoList,
  TodoListId,
  CreateTodoRequest,
  UpdateTodoRequest,
  TodoSortMode,
  TodoFilterMode,
  ClassificationRule,
  RuleId,
  CreateRuleRequest,
  UpdateRuleRequest,
  MatchCondition,
  AppConfig,
} from './index';

// ============================================
// 通用响应类型
// ============================================

/**
 * 命令响应包装
 */
export interface CommandResult<T> {
  /** 是否成功 */
  success: boolean;
  /** 响应数据 */
  data?: T;
  /** 错误信息 */
  error?: string;
}

// ============================================
// 栅栏相关命令
// ============================================

export interface GetFencesCommand {
  fences: Fence[];
}

export interface CreateFenceCommand {
  request: CreateFenceRequest;
}

export interface CreateFenceResult {
  fenceId: FenceId;
}

export interface UpdateFenceCommand {
  fenceId: FenceId;
  name?: string;
  bounds?: Rect;
  backgroundColor?: string;
  sortRule?: SortRule;
}

export interface DeleteFenceCommand {
  fenceId: FenceId;
}

export interface ToggleFenceCollapseCommand {
  fenceId: FenceId;
}

export interface ToggleFenceCollapseResult {
  isCollapsed: boolean;
}

// ============================================
// 图标相关命令
// ============================================

export interface ScanDesktopIconsCommand {}

export interface ScanDesktopIconsResult {
  icons: DesktopIcon[];
  totalCount: number;
  truncated: boolean;
}

export interface GetIconCommand {
  iconId: IconId;
}

export interface UpdateIconPositionCommand {
  iconId: IconId;
  position: Position;
  fenceId?: FenceId;
}

export interface BatchUpdateIconPositionsCommand {
  updates: Array<{ iconId: IconId; position: Position; fenceId?: FenceId }>;
}

export interface OpenFileCommand {
  iconId: IconId;
}

export interface DeleteFileCommand {
  iconIds: IconId[];
}

export interface RenameFileCommand {
  iconId: IconId;
  newName: string;
}

// ============================================
// 待办事项相关命令
// ============================================

export interface GetTodoListsCommand {}

export interface GetTodoListsResult {
  lists: TodoList[];
}

export interface CreateTodoListCommand {
  title: string;
  bounds: Rect;
  monitorId: number;
}

export interface CreateTodoListResult {
  listId: TodoListId;
}

export interface UpdateTodoListCommand {
  listId: TodoListId;
  title?: string;
  bounds?: Rect;
  sortMode?: TodoSortMode;
  filterMode?: TodoFilterMode;
}

export interface DeleteTodoListCommand {
  listId: TodoListId;
}

export interface CreateTodoItemCommand {
  request: CreateTodoRequest;
}

export interface CreateTodoItemResult {
  todoId: TodoId;
}

export interface UpdateTodoItemCommand {
  todoId: TodoId;
  request: UpdateTodoRequest;
}

export interface DeleteTodoItemCommand {
  todoId: TodoId;
}

export interface ToggleTodoCompletedCommand {
  todoId: TodoId;
}

export interface ToggleTodoCompletedResult {
  completed: boolean;
}

// ============================================
// 规则相关命令
// ============================================

export interface GetRulesCommand {}

export interface GetRulesResult {
  rules: ClassificationRule[];
}

export interface CreateRuleCommand {
  request: CreateRuleRequest;
}

export interface CreateRuleResult {
  ruleId: RuleId;
}

export interface UpdateRuleCommand {
  ruleId: RuleId;
  request: UpdateRuleRequest;
}

export interface DeleteRuleCommand {
  ruleId: RuleId;
}

// ============================================
// 配置相关命令
// ============================================

export interface GetConfigCommand {}

export interface GetConfigResult {
  config: AppConfig;
}

export interface UpdateConfigCommand {
  config: AppConfig;
}

// ============================================
// 系统相关命令
// ============================================

export interface GetMonitorsCommand {}

export interface GetMonitorsResult {
  monitors: MonitorInfo[];
}

export interface RefreshDesktopCommand {}

export interface ShowContextMenuCommand {
  iconId?: IconId;
  position: Position;
}

// ============================================
// IPC 事件类型
// ============================================

/**
 * 文件系统变更事件
 */
export type FileChangeEvent =
  | { type: 'created'; path: string; icon: DesktopIcon }
  | { type: 'deleted'; path: string; iconId: IconId }
  | { type: 'modified'; path: string; icon: DesktopIcon }
  | { type: 'renamed'; oldPath: string; newPath: string; icon: DesktopIcon };

/**
 * 桌面环境变更事件
 */
export type DesktopEvent =
  | { type: 'monitors_changed'; monitors: MonitorInfo[] }
  | { type: 'work_area_changed'; monitorId: number; oldArea: Rect; newArea: Rect }
  | { type: 'virtual_desktop_changed'; desktopId: number }
  | { type: 'theme_changed'; isDark: boolean };

/**
 * 拖拽事件
 */
export type DragEvent =
  | { type: 'started'; iconIds: IconId[]; startPosition: Position }
  | { type: 'moved'; iconIds: IconId[]; currentPosition: Position }
  | { type: 'ended'; iconIds: IconId[]; endPosition: Position; fenceId?: FenceId }
  | { type: 'cancelled'; iconIds: IconId[] };

/**
 * 选择事件
 */
export type SelectionEvent =
  | { type: 'started'; startPosition: Position }
  | { type: 'updated'; startPosition: Position; endPosition: Position; selectedCount: number }
  | { type: 'ended'; selectedIconIds: IconId[] }
  | { type: 'icon_selection_changed'; iconId: IconId; isSelected: boolean }
  | { type: 'batch_selection_changed'; iconIds: IconId[]; isSelected: boolean }
  | { type: 'cleared' };

/**
 * 错误事件
 */
export interface ErrorEvent {
  code: string;
  message: string;
  details?: string;
  timestamp: string;
}

/**
 * 应用状态事件
 */
export type AppStateEvent =
  | { type: 'started' }
  | { type: 'exiting' }
  | { type: 'config_loaded' }
  | { type: 'config_saved' }
  | { type: 'idle' }
  | { type: 'active' };

/**
 * 统一事件类型
 */
export type AppEvent =
  | { type: 'file_change'; data: FileChangeEvent }
  | { type: 'fence'; data: import('./fence').FenceEvent }
  | { type: 'todo'; data: import('./todo').TodoEvent }
  | { type: 'rule'; data: import('./rule').RuleEvent }
  | { type: 'desktop'; data: DesktopEvent }
  | { type: 'drag'; data: DragEvent }
  | { type: 'selection'; data: SelectionEvent }
  | { type: 'error'; data: ErrorEvent }
  | { type: 'app_state'; data: AppStateEvent };

/**
 * 事件名称常量
 */
export const EVENT_NAMES = {
  // 文件相关
  FILE_CREATED: 'file:created',
  FILE_DELETED: 'file:deleted',
  FILE_MODIFIED: 'file:modified',
  FILE_RENAMED: 'file:renamed',

  // 栅栏相关
  FENCE_CREATED: 'fence:created',
  FENCE_DELETED: 'fence:deleted',
  FENCE_MOVED: 'fence:moved',
  FENCE_RESIZED: 'fence:resized',
  FENCE_COLLAPSED: 'fence:collapsed',

  // 待办事项相关
  TODO_CREATED: 'todo:created',
  TODO_UPDATED: 'todo:updated',
  TODO_DELETED: 'todo:deleted',

  // 桌面环境相关
  DESKTOP_MONITORS_CHANGED: 'desktop:monitors_changed',
  DESKTOP_WORK_AREA_CHANGED: 'desktop:work_area_changed',
  DESKTOP_THEME_CHANGED: 'desktop:theme_changed',

  // 应用状态相关
  APP_STARTED: 'app:started',
  APP_EXITING: 'app:exiting',
  APP_ERROR: 'app:error',
} as const;
