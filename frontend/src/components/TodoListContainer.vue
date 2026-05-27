<template>
  <div
    class="todo-list"
    :style="containerStyle"
    @mouseenter="handleMouseEnter"
    @mouseleave="handleMouseLeave"
  >
    <!-- 标题栏 -->
    <div class="todo-list-header" @mousedown="startDrag">
      <span class="todo-list-title">{{ title }}</span>
      <div class="todo-list-actions">
        <span class="todo-count" v-if="!isMinimized">
          {{ uncompletedCount }}/{{ items.length }}
        </span>
        <button
          class="todo-action-btn"
          @click.stop="toggleMinimize"
          :title="isMinimized ? '展开' : '最小化'"
        >
          {{ isMinimized ? '▼' : '▲' }}
        </button>
      </div>
    </div>
    
    <!-- 待办事项列表 -->
    <div class="todo-list-content" v-show="!isMinimized">
      <!-- 新建事项输入框 -->
      <div class="todo-new-item">
        <input
          ref="newItemInput"
          v-model="newItemText"
          @keyup.enter="addItem"
          @keyup.escape="cancelAdd"
          placeholder="添加新事项..."
          class="todo-input"
        />
      </div>
      
      <!-- 事项列表 -->
      <ul class="todo-items">
        <li
          v-for="item in displayItems"
          :key="item.id"
          class="todo-item"
          :class="{
            'completed': item.completed,
            'priority-high': item.priority === 'high',
            'priority-medium': item.priority === 'medium',
            'priority-low': item.priority === 'low',
          }"
        >
          <!-- 完成状态复选框 -->
          <input
            type="checkbox"
            :checked="item.completed"
            @change="toggleItemCompleted(item.id)"
            class="todo-checkbox"
          />
          
          <!-- 事项文本 -->
          <span
            v-if="editingItemId !== item.id"
            class="todo-item-text"
            @dblclick="startEditItem(item.id)"
          >
            {{ item.text }}
          </span>
          
          <!-- 编辑输入框 -->
          <input
            v-else
            ref="editInput"
            v-model="editingItemText"
            @keyup.enter="saveEditItem"
            @keyup.escape="cancelEdit"
            @blur="saveEditItem"
            class="todo-edit-input"
          />
          
          <!-- 优先级选择 -->
          <select
            :value="item.priority"
            @change="updateItemPriority(item.id, $event.target.value)"
            class="todo-priority-select"
          >
            <option value="high">高</option>
            <option value="medium">中</option>
            <option value="low">低</option>
          </select>
          
          <!-- 删除按钮 -->
          <button
            class="todo-delete-btn"
            @click="deleteItem(item.id)"
            title="删除"
          >
            ×
          </button>
        </li>
      </ul>
      
      <!-- 空状态 -->
      <div v-if="items.length === 0" class="todo-empty">
        暂无待办事项
      </div>
      
      <!-- 工具栏 -->
      <div class="todo-toolbar">
        <button @click="setFilterMode('all')" :class="{ active: filterMode === 'all' }">
          全部
        </button>
        <button @click="setFilterMode('uncompleted')" :class="{ active: filterMode === 'uncompleted' }">
          未完成
        </button>
        <select v-model="sortMode" @change="applySort" class="todo-sort-select">
          <option value="created_time">按创建时间</option>
          <option value="priority">按优先级</option>
          <option value="completion_status">按完成状态</option>
        </select>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, nextTick, onMounted } from 'vue';

/**
 * 待办事项接口
 */
interface TodoItem {
  id: string;
  listId: string;
  text: string;
  completed: boolean;
  priority: 'high' | 'medium' | 'low';
}

/**
 * Props
 */
const props = defineProps<{
  /** 列表 ID */
  listId: string;
  /** 标题 */
  title: string;
  /** 位置 */
  position: { x: number; y: number; width: number; height: number };
  /** 是否最小化 */
  isMinimized?: boolean;
  /** 待办事项列表 */
  items: TodoItem[];
  /** 过滤模式 */
  filterMode?: 'all' | 'uncompleted';
  /** 排序模式 */
  sortMode?: 'created_time' | 'priority' | 'completion_status';
}>();

/**
 * Emits
 */
const emit = defineEmits<{
  (e: 'update:position', position: { x: number; y: number }): void;
  (e: 'update:minimized', isMinimized: boolean): void;
  (e: 'add-item', text: string, priority: 'high' | 'medium' | 'low'): void;
  (e: 'update-item', itemId: string, updates: Partial<TodoItem>): void;
  (e: 'delete-item', itemId: string): void;
  (e: 'update-filter-mode', mode: 'all' | 'uncompleted'): void;
  (e: 'update-sort-mode', mode: 'created_time' | 'priority' | 'completion_status'): void;
}>();

// 状态
const newItemText = ref('');
const editingItemId = ref<string | null>(null);
const editingItemText = ref('');
const isHovered = ref(false);
const isDragging = ref(false);
const dragStartPos = ref({ x: 0, y: 0 });

// 引用
const newItemInput = ref<HTMLInputElement | null>(null);
const editInput = ref<HTMLInputElement | null>(null);

// 本地状态
const isMinimized = ref(props.isMinimized ?? false);
const filterMode = ref(props.filterMode ?? 'all');
const sortMode = ref(props.sortMode ?? 'created_time');

// 计算属性
const containerStyle = computed(() => ({
  left: `${props.position.x}px`,
  top: `${props.position.y}px`,
  width: `${props.position.width}px`,
  minHeight: isMinimized.value ? '32px' : `${props.position.height}px`,
}));

const uncompletedCount = computed(() => {
  return props.items.filter(item => !item.completed).length;
});

const displayItems = computed(() => {
  let items = [...props.items];
  
  // 应用过滤
  if (filterMode.value === 'uncompleted') {
    items = items.filter(item => !item.completed);
  }
  
  // 应用排序
  switch (sortMode.value) {
    case 'priority':
      items.sort((a, b) => {
        const priorityOrder = { high: 3, medium: 2, low: 1 };
        return priorityOrder[b.priority] - priorityOrder[a.priority];
      });
      break;
    case 'completion_status':
      items.sort((a, b) => {
        if (a.completed === b.completed) return 0;
        return a.completed ? 1 : -1;
      });
      break;
    // created_time 保持原顺序
  }
  
  return items;
});

// 方法
function handleMouseEnter() {
  isHovered.value = true;
}

function handleMouseLeave() {
  isHovered.value = false;
}

function toggleMinimize() {
  isMinimized.value = !isMinimized.value;
  emit('update:minimized', isMinimized.value);
}

function startDrag(event: MouseEvent) {
  if ((event.target as HTMLElement).tagName === 'BUTTON') return;
  
  isDragging.value = true;
  dragStartPos.value = {
    x: event.clientX - props.position.x,
    y: event.clientY - props.position.y,
  };
  
  document.addEventListener('mousemove', onDrag);
  document.addEventListener('mouseup', stopDrag);
}

function onDrag(event: MouseEvent) {
  if (!isDragging.value) return;
  
  const newX = event.clientX - dragStartPos.value.x;
  const newY = event.clientY - dragStartPos.value.y;
  
  emit('update:position', { x: newX, y: newY });
}

function stopDrag() {
  isDragging.value = false;
  document.removeEventListener('mousemove', onDrag);
  document.removeEventListener('mouseup', stopDrag);
}

function addItem() {
  const text = newItemText.value.trim();
  if (!text) return;
  
  emit('add-item', text, 'medium');
  newItemText.value = '';
}

function cancelAdd() {
  newItemText.value = '';
  newItemInput.value?.blur();
}

function startEditItem(itemId: string) {
  editingItemId.value = itemId;
  const item = props.items.find(i => i.id === itemId);
  if (item) {
    editingItemText.value = item.text;
    nextTick(() => {
      editInput.value?.focus();
    });
  }
}

function saveEditItem() {
  if (editingItemId.value && editingItemText.value.trim()) {
    emit('update-item', editingItemId.value, { text: editingItemText.value.trim() });
  }
  cancelEdit();
}

function cancelEdit() {
  editingItemId.value = null;
  editingItemText.value = '';
}

function toggleItemCompleted(itemId: string) {
  const item = props.items.find(i => i.id === itemId);
  if (item) {
    emit('update-item', itemId, { completed: !item.completed });
  }
}

function updateItemPriority(itemId: string, priority: string) {
  emit('update-item', itemId, { priority: priority as 'high' | 'medium' | 'low' });
}

function deleteItem(itemId: string) {
  emit('delete-item', itemId);
}

function setFilterMode(mode: 'all' | 'uncompleted') {
  filterMode.value = mode;
  emit('update-filter-mode', mode);
}

function applySort() {
  emit('update-sort-mode', sortMode.value);
}

// 同步 props
watch(() => props.isMinimized, (val) => {
  isMinimized.value = val ?? false;
});

watch(() => props.filterMode, (val) => {
  filterMode.value = val ?? 'all';
});

watch(() => props.sortMode, (val) => {
  sortMode.value = val ?? 'created_time';
});
</script>

<style scoped>
.todo-list {
  position: absolute;
  background: rgba(30, 30, 30, 0.95);
  border-radius: 8px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
  overflow: hidden;
  transition: min-height 0.2s ease;
}

.todo-list-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 12px;
  background: rgba(60, 60, 60, 0.8);
  cursor: move;
  user-select: none;
}

.todo-list-title {
  font-weight: 500;
  color: #fff;
  font-size: 14px;
}

.todo-list-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.todo-count {
  font-size: 12px;
  color: #aaa;
}

.todo-action-btn {
  background: none;
  border: none;
  color: #aaa;
  cursor: pointer;
  padding: 2px 6px;
  font-size: 12px;
  border-radius: 4px;
}

.todo-action-btn:hover {
  background: rgba(255, 255, 255, 0.1);
  color: #fff;
}

.todo-list-content {
  padding: 8px;
}

.todo-new-item {
  margin-bottom: 8px;
}

.todo-input {
  width: 100%;
  padding: 6px 8px;
  background: rgba(50, 50, 50, 0.8);
  border: 1px solid rgba(100, 100, 100, 0.5);
  border-radius: 4px;
  color: #fff;
  font-size: 13px;
}

.todo-input:focus {
  outline: none;
  border-color: rgba(0, 120, 215, 0.5);
}

.todo-items {
  list-style: none;
  padding: 0;
  margin: 0;
  max-height: 300px;
  overflow-y: auto;
}

.todo-item {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 4px;
  border-radius: 4px;
  margin-bottom: 4px;
}

.todo-item:hover {
  background: rgba(255, 255, 255, 0.05);
}

.todo-item.completed .todo-item-text {
  text-decoration: line-through;
  color: #888;
}

.todo-item.priority-high {
  border-left: 3px solid #ff6b6b;
}

.todo-item.priority-medium {
  border-left: 3px solid #ffd93d;
}

.todo-item.priority-low {
  border-left: 3px solid #6bcb77;
}

.todo-checkbox {
  cursor: pointer;
}

.todo-item-text {
  flex: 1;
  color: #ddd;
  font-size: 13px;
  cursor: default;
}

.todo-edit-input {
  flex: 1;
  padding: 2px 4px;
  background: rgba(60, 60, 60, 0.8);
  border: 1px solid rgba(100, 100, 100, 0.5);
  border-radius: 2px;
  color: #fff;
  font-size: 13px;
}

.todo-priority-select {
  background: rgba(50, 50, 50, 0.8);
  border: 1px solid rgba(100, 100, 100, 0.5);
  border-radius: 4px;
  color: #ccc;
  font-size: 11px;
  padding: 2px 4px;
  cursor: pointer;
}

.todo-delete-btn {
  background: none;
  border: none;
  color: #888;
  cursor: pointer;
  font-size: 16px;
  padding: 0 4px;
  line-height: 1;
}

.todo-delete-btn:hover {
  color: #ff6b6b;
}

.todo-empty {
  text-align: center;
  color: #888;
  padding: 20px;
  font-size: 13px;
}

.todo-toolbar {
  display: flex;
  gap: 4px;
  padding-top: 8px;
  border-top: 1px solid rgba(100, 100, 100, 0.3);
  margin-top: 8px;
}

.todo-toolbar button {
  padding: 4px 8px;
  background: rgba(50, 50, 50, 0.8);
  border: 1px solid rgba(100, 100, 100, 0.5);
  border-radius: 4px;
  color: #ccc;
  font-size: 12px;
  cursor: pointer;
}

.todo-toolbar button.active {
  background: rgba(0, 120, 215, 0.3);
  border-color: rgba(0, 120, 215, 0.5);
  color: #fff;
}

.todo-sort-select {
  margin-left: auto;
  background: rgba(50, 50, 50, 0.8);
  border: 1px solid rgba(100, 100, 100, 0.5);
  border-radius: 4px;
  color: #ccc;
  font-size: 12px;
  padding: 4px;
  cursor: pointer;
}
</style>
