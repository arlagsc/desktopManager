/**
 * 图标搜索过滤功能
 * 
 * 支持模糊匹配和精确匹配。
 * 
 * **验证: 需求 24.1-24.7**
 */

import { ref, computed, watch } from 'vue';

/**
 * 搜索模式
 */
export type SearchMode = 'fuzzy' | 'exact';

/**
 * 搜索配置
 */
export interface SearchConfig {
  /** 搜索模式 */
  mode: SearchMode;
  /** 是否区分大小写 */
  caseSensitive: boolean;
  /** 最小搜索字符数 */
  minChars: number;
  /** 搜索延迟（毫秒） */
  debounceMs: number;
}

/**
 * 默认搜索配置
 */
export const DEFAULT_SEARCH_CONFIG: SearchConfig = {
  mode: 'fuzzy',
  caseSensitive: false,
  minChars: 1,
  debounceMs: 150,
};

/**
 * 图标数据接口
 */
export interface SearchableIcon {
  id: string;
  name: string;
  path: string;
  extension?: string;
}

/**
 * 搜索结果
 */
export interface SearchResult {
  icon: SearchableIcon;
  score: number;
  matches: number[];
}

/**
 * 计算模糊匹配分数
 * 
 * 使用简单的子序列匹配算法。
 * 返回分数越高表示匹配越好。
 */
function fuzzyMatch(pattern: string, text: string): { score: number; matches: number[] } {
  let patternIdx = 0;
  let score = 0;
  const matches: number[] = [];
  
  for (let i = 0; i < text.length && patternIdx < pattern.length; i++) {
    if (text[i] === pattern[patternIdx]) {
      matches.push(i);
      patternIdx++;
      
      // 连续匹配加分
      if (matches.length > 1 && matches[matches.length - 1] === matches[matches.length - 2] + 1) {
        score += 2;
      } else {
        score += 1;
      }
    }
  }
  
  // 未完全匹配
  if (patternIdx < pattern.length) {
    return { score: 0, matches: [] };
  }
  
  // 首字母匹配加分
  if (matches[0] === 0) {
    score += 5;
  }
  
  return { score, matches };
}

/**
 * 精确匹配
 */
function exactMatch(pattern: string, text: string): { score: number; matches: number[] } {
  const index = text.indexOf(pattern);
  
  if (index === -1) {
    return { score: 0, matches: [] };
  }
  
  const matches: number[] = [];
  for (let i = index; i < index + pattern.length; i++) {
    matches.push(i);
  }
  
  // 计算分数：位置越靠前分数越高
  const score = 100 - index;
  
  return { score, matches };
}

/**
 * 搜索过滤 Composable
 * 
 * **验证: 需求 24.1-24.7**
 */
export function useSearch(config: Partial<SearchConfig> = {}) {
  const searchConfig = { ...DEFAULT_SEARCH_CONFIG, ...config };
  
  // 状态
  const query = ref('');
  const isVisible = ref(false);
  const isSearching = ref(false);
  const searchMode = ref<SearchMode>(searchConfig.mode);
  
  // 搜索图标列表（由外部设置）
  const icons = ref<SearchableIcon[]>([]);
  
  // 去抖定时器
  let debounceTimer: ReturnType<typeof setTimeout> | null = null;
  
  /**
   * 执行搜索
   */
  const searchResults = computed<SearchResult[]>(() => {
    const searchQuery = query.value.trim();
    
    // 搜索框未显示或查询为空，返回所有图标
    if (!isVisible.value || searchQuery.length < searchConfig.minChars) {
      return icons.value.map(icon => ({
        icon,
        score: 0,
        matches: [],
      }));
    }
    
    // 准备查询字符串
    const pattern = searchConfig.caseSensitive 
      ? searchQuery 
      : searchQuery.toLowerCase();
    
    const results: SearchResult[] = [];
    
    for (const icon of icons.value) {
      const text = searchConfig.caseSensitive 
        ? icon.name 
        : icon.name.toLowerCase();
      
      // 选择匹配算法
      const matchResult = searchMode.value === 'fuzzy'
        ? fuzzyMatch(pattern, text)
        : exactMatch(pattern, text);
      
      if (matchResult.score > 0) {
        results.push({
          icon,
          score: matchResult.score,
          matches: matchResult.matches,
        });
      }
    }
    
    // 按分数排序
    results.sort((a, b) => b.score - a.score);
    
    return results;
  });
  
  /**
   * 过滤后的图标 ID 列表
   */
  const filteredIconIds = computed<string[]>(() => {
    return searchResults.value.map(result => result.icon.id);
  });
  
  /**
   * 是否有搜索结果
   */
  const hasResults = computed(() => {
    return searchResults.value.length > 0;
  });
  
  /**
   * 结果数量
   */
  const resultCount = computed(() => {
    return searchResults.value.length;
  });
  
  /**
   * 切换搜索模式
   */
  function toggleSearchMode(): void {
    searchMode.value = searchMode.value === 'fuzzy' ? 'exact' : 'fuzzy';
  }
  
  /**
   * 显示搜索框
   */
  function showSearch(): void {
    isVisible.value = true;
  }
  
  /**
   * 隐藏搜索框
   */
  function hideSearch(): void {
    isVisible.value = false;
    query.value = '';
  }
  
  /**
   * 清空搜索
   */
  function clearSearch(): void {
    query.value = '';
  }
  
  /**
   * 设置图标列表
   */
  function setIcons(newIcons: SearchableIcon[]): void {
    icons.value = newIcons;
  }
  
  /**
   * 检查图标是否匹配搜索
   */
  function isIconMatch(iconId: string): boolean {
    if (!isVisible.value || query.value.trim().length < searchConfig.minChars) {
      return true;
    }
    return filteredIconIds.value.includes(iconId);
  }
  
  /**
   * 获取图标的匹配位置
   */
  function getIconMatches(iconId: string): number[] {
    if (!isVisible.value || query.value.trim().length < searchConfig.minChars) {
      return [];
    }
    
    const result = searchResults.value.find(r => r.icon.id === iconId);
    return result?.matches ?? [];
  }
  
  // 监听查询变化，设置搜索状态
  watch(query, (newQuery) => {
    if (debounceTimer) {
      clearTimeout(debounceTimer);
    }
    
    isSearching.value = true;
    
    debounceTimer = setTimeout(() => {
      isSearching.value = false;
    }, searchConfig.debounceMs);
  });
  
  return {
    // 状态
    query,
    isVisible,
    isSearching,
    searchMode,
    
    // 计算属性
    searchResults,
    filteredIconIds,
    hasResults,
    resultCount,
    
    // 方法
    toggleSearchMode,
    showSearch,
    hideSearch,
    clearSearch,
    setIcons,
    isIconMatch,
    getIconMatches,
    
    // 配置
    config: searchConfig,
  };
}

/**
 * 导出类型
 */
export type { SearchConfig as IconSearchConfig };
