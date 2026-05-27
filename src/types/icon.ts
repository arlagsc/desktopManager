/**
 * 桌面图标数据类型定义
 */

import type { Position, IconSize, Rect } from './common';

/**
 * 图标 ID 类型
 */
export type IconId = string;

/**
 * 图标类型枚举
 */
export type IconType = 'file' | 'folder' | 'shortcut' | 'unknown';

/**
 * 文件类型分类
 */
export type FileType =
  | 'document'
  | 'image'
  | 'video'
  | 'audio'
  | 'archive'
  | 'code'
  | 'executable'
  | 'folder'
  | 'other';

/**
 * 文件类型图标名称映射
 */
export const FILE_TYPE_ICONS: Record<FileType, string> = {
  document: 'document',
  image: 'image',
  video: 'video',
  audio: 'audio',
  archive: 'archive',
  code: 'code',
  executable: 'executable',
  folder: 'folder',
  other: 'file',
};

/**
 * 文件类型扩展名映射
 * 
 * 支持超过 100 种常见文件扩展名。
 * 
 * **验证: 需求 15.1**
 */
export const FILE_TYPE_EXTENSIONS: Partial<Record<string, FileType>> = {
  // 文档类型 (30+ 扩展名)
  doc: 'document', docx: 'document', docm: 'document', dot: 'document', dotx: 'document',
  pdf: 'document',
  txt: 'document', rtf: 'document', md: 'document', markdown: 'document', rst: 'document', tex: 'document',
  odt: 'document', ott: 'document', fodt: 'document',
  xls: 'document', xlsx: 'document', xlsm: 'document', xlt: 'document', xltx: 'document', ods: 'document',
  ppt: 'document', pptx: 'document', pptm: 'document', pps: 'document', ppsx: 'document', odp: 'document',
  csv: 'document', tsv: 'document',
  epub: 'document', mobi: 'document', azw: 'document', azw3: 'document',
  wps: 'document', wpt: 'document', xps: 'document', oxps: 'document',
  
  // 图片类型 (20+ 扩展名)
  jpg: 'image', jpeg: 'image', jpe: 'image', jfif: 'image', pjp: 'image', pjpeg: 'image',
  png: 'image', bmp: 'image', dib: 'image',
  gif: 'image',
  tiff: 'image', tif: 'image',
  webp: 'image',
  ico: 'image',
  svg: 'image', svgz: 'image',
  raw: 'image', cr2: 'image', nef: 'image', arw: 'image', dng: 'image',
  psd: 'image', psb: 'image', ai: 'image', eps: 'image',
  heic: 'image', heif: 'image', avif: 'image', wbmp: 'image',
  
  // 视频类型 (20+ 扩展名)
  mp4: 'video', m4v: 'video', m4p: 'video',
  avi: 'video', divx: 'video',
  mkv: 'video', mk3d: 'video',
  mov: 'video', qt: 'video',
  wmv: 'video', asf: 'video',
  flv: 'video', f4v: 'video', f4p: 'video',
  webm: 'video',
  mpeg: 'video', mpg: 'video', mpe: 'video', m1v: 'video', m2v: 'video',
  vob: 'video',
  ts: 'video', m2ts: 'video', mts: 'video',
  '3gp': 'video', '3g2': 'video',
  ogv: 'video', rm: 'video', rmvb: 'video', swf: 'video',
  
  // 音频类型 (15+ 扩展名)
  mp3: 'audio',
  wav: 'audio', wave: 'audio',
  flac: 'audio',
  aac: 'audio', m4a: 'audio', m4b: 'audio', m4p: 'audio', m4r: 'audio',
  ogg: 'audio', oga: 'audio', opus: 'audio',
  wma: 'audio',
  aiff: 'audio', aif: 'audio', aifc: 'audio',
  ape: 'audio',
  alac: 'audio',
  mid: 'audio', midi: 'audio',
  wv: 'audio', tta: 'audio', ac3: 'audio', dts: 'audio',
  
  // 压缩包类型 (15+ 扩展名)
  zip: 'archive', zipx: 'archive',
  rar: 'archive', r00: 'archive',
  '7z': 'archive',
  tar: 'archive',
  gz: 'archive', gzip: 'archive', tgz: 'archive',
  bz: 'archive', bz2: 'archive', bzip2: 'archive', tbz: 'archive', tbz2: 'archive',
  xz: 'archive', txz: 'archive',
  lz: 'archive', lzma: 'archive', lzo: 'archive', lz4: 'archive',
  z: 'archive', taz: 'archive',
  arj: 'archive',
  cab: 'archive', iso: 'archive', img: 'archive',
  
  // 代码类型 (30+ 扩展名)
  py: 'code', pyw: 'code', pyi: 'code', pyx: 'code',
  js: 'code', mjs: 'code', cjs: 'code', jsx: 'code',
  ts: 'code', tsx: 'code', mts: 'code',
  c: 'code', cpp: 'code', cc: 'code', cxx: 'code',
  h: 'code', hpp: 'code', hh: 'code', hxx: 'code',
  m: 'code', mm: 'code',
  java: 'code', kt: 'code', kts: 'code', scala: 'code', groovy: 'code',
  go: 'code',
  rs: 'code',
  rb: 'code', rake: 'code', gemspec: 'code',
  php: 'code', phtml: 'code',
  cs: 'code', csx: 'code',
  swift: 'code',
  vue: 'code', svelte: 'code',
  html: 'code', htm: 'code', xhtml: 'code',
  css: 'code', scss: 'code', sass: 'code', less: 'code',
  sh: 'code', bash: 'code', zsh: 'code', fish: 'code',
  lua: 'code', pl: 'code', pm: 'code', r: 'code',
  ex: 'code', exs: 'code', erl: 'code',
  hs: 'code', lhs: 'code',
  clj: 'code', cljs: 'code',
  vim: 'code', sql: 'code',
  json: 'code', xml: 'code',
  
  // 可执行文件类型 (10+ 扩展名)
  exe: 'executable', com: 'executable',
  msi: 'executable', msp: 'executable',
  bat: 'executable', cmd: 'executable',
  vbs: 'executable', vbe: 'executable', wsf: 'executable', wsh: 'executable',
  app: 'executable', dmg: 'executable', pkg: 'executable',
  deb: 'executable', rpm: 'executable', apk: 'executable', flatpak: 'executable', snap: 'executable',
  jar: 'executable', war: 'executable', ear: 'executable',
  run: 'executable', bin: 'executable',
};

/**
 * 从扩展名获取文件类型
 */
export function getFileTypeFromExtension(extension: string | undefined): FileType {
  if (!extension) return 'other';
  const ext = extension.toLowerCase();
  return FILE_TYPE_EXTENSIONS[ext] || 'other';
}

/**
 * 桌面图标实体
 */
export interface DesktopIcon {
  /** 唯一标识符 */
  id: IconId;
  /** 文件路径 */
  path: string;
  /** 文件名（显示名称） */
  name: string;
  /** 图标类型 */
  iconType: IconType;
  /** 位置坐标 */
  position: Position;
  /** 图标尺寸 */
  size: IconSize;
  /** 是否被选中 */
  isSelected: boolean;
  /** 是否为快捷方式 */
  isShortcut: boolean;
  /** 文件大小（字节） */
  fileSize: number;
  /** 最后修改时间 */
  modifiedAt: string;
  /** 所属栅栏 ID */
  fenceId?: string;
}

/**
 * 创建桌面图标
 */
export function createDesktopIcon(
  path: string,
  name: string,
  position: Position,
  options: Partial<Omit<DesktopIcon, 'id' | 'path' | 'name' | 'position'>> = {}
): Omit<DesktopIcon, 'id'> {
  return {
    path,
    name,
    iconType: 'unknown',
    position,
    size: 'medium',
    isSelected: false,
    isShortcut: false,
    fileSize: 0,
    modifiedAt: new Date().toISOString(),
    ...options,
  };
}

/**
 * 获取显示名称（截断后）
 * 最大显示长度 255 字符，超出截断并以省略号标识
 */
export function getDisplayName(name: string, maxLength: number = 255): string {
  if (name.length <= maxLength) {
    return name;
  }
  return name.slice(0, maxLength - 3) + '...';
}

/**
 * 文件信息（用于扫描结果）
 */
export interface FileInfo {
  /** 文件路径 */
  path: string;
  /** 文件名 */
  name: string;
  /** 文件扩展名 */
  extension?: string;
  /** 文件类型 */
  fileType: FileType;
  /** 文件大小（字节） */
  size: number;
  /** 是否为文件夹 */
  isDir: boolean;
  /** 是否为快捷方式 */
  isShortcut: boolean;
  /** 最后修改时间 */
  modifiedAt: string;
  /** 创建时间 */
  createdAt: string;
}

/**
 * 拖拽状态
 */
export type DragState = 'none' | 'dragging' | 'preview';

/**
 * 拖拽信息
 */
export interface DragInfo {
  /** 被拖拽的图标 ID 列表 */
  iconIds: IconId[];
  /** 拖拽起始位置 */
  startPosition: Position;
  /** 当前位置 */
  currentPosition: Position;
  /** 拖拽状态 */
  state: DragState;
}

/**
 * 创建拖拽信息
 */
export function createDragInfo(iconIds: IconId[], startPosition: Position): DragInfo {
  return {
    iconIds,
    startPosition,
    currentPosition: startPosition,
    state: 'preview',
  };
}

/**
 * 计算拖拽偏移量
 */
export function getDragOffset(dragInfo: DragInfo): { x: number; y: number } {
  return {
    x: dragInfo.currentPosition.x - dragInfo.startPosition.x,
    y: dragInfo.currentPosition.y - dragInfo.startPosition.y,
  };
}

/**
 * 选择框
 */
export interface SelectionBox {
  /** 起始位置 */
  start: Position;
  /** 结束位置 */
  end: Position;
}

/**
 * 创建选择框
 */
export function createSelectionBox(start: Position): SelectionBox {
  return { start, end: start };
}

/**
 * 选择框转矩形
 */
export function selectionBoxToRect(box: SelectionBox): Rect {
  const x = Math.min(box.start.x, box.end.x);
  const y = Math.min(box.start.y, box.end.y);
  const width = Math.abs(box.start.x - box.end.x);
  const height = Math.abs(box.start.y - box.end.y);
  
  return { x, y, width, height };
}

/**
 * 文件类型映射条目
 * 
 * 表示一个扩展名到文件类型的映射关系。
 * 
 * **验证: 需求 15.4-15.5**
 */
export interface FileTypeMapping {
  /** 扩展名（不含点，如 "doc"） */
  extension: string;
  /** 对应的文件类型 */
  fileType: FileType;
}

/**
 * 创建文件类型映射
 */
export function createFileTypeMapping(extension: string, fileType: FileType): FileTypeMapping {
  return { extension: extension.toLowerCase(), fileType };
}

/**
 * 验证扩展名格式是否有效
 * 
 * 有效扩展名：只包含字母、数字，长度 1-20，不为空
 * 
 * **验证: 需求 15.5**
 */
export function isValidExtension(extension: string): boolean {
  if (extension.length === 0 || extension.length > 20) {
    return false;
  }
  // 只允许字母和数字
  return /^[a-zA-Z0-9]+$/.test(extension);
}

/**
 * 文件类型注册表
 * 
 * 管理扩展名到文件类型的映射关系，支持自定义映射覆盖默认映射。
 * 
 * **验证: 需求 15.1, 15.4**
 */
export class FileTypeRegistry {
  private customMappings: Map<string, FileType> = new Map();

  /**
   * 创建新的文件类型注册表
   */
  constructor() {}

  /**
   * 从自定义映射创建注册表
   */
  static withCustomMappings(mappings: FileTypeMapping[]): FileTypeRegistry {
    const registry = new FileTypeRegistry();
    for (const mapping of mappings) {
      registry.addCustomMapping(mapping);
    }
    return registry;
  }

  /**
   * 添加自定义映射
   * 
   * 如果映射已存在，将覆盖旧映射。
   * 如果扩展名格式无效，返回 false。
   * 
   * **验证: 需求 15.4-15.5**
   */
  addCustomMapping(mapping: FileTypeMapping): boolean {
    if (!isValidExtension(mapping.extension)) {
      return false;
    }
    this.customMappings.set(mapping.extension.toLowerCase(), mapping.fileType);
    return true;
  }

  /**
   * 移除自定义映射
   * 
   * 返回被移除的映射，如果不存在则返回 undefined
   */
  removeCustomMapping(extension: string): FileType | undefined {
    return this.customMappings.delete(extension.toLowerCase()) 
      ? FILE_TYPE_EXTENSIONS[extension.toLowerCase()] 
      : undefined;
  }

  /**
   * 获取扩展名对应的文件类型
   * 
   * 优先使用自定义映射，如果没有则使用默认映射。
   * 
   * **验证: 需求 15.1-15.3**
   */
  getFileType(extension: string): FileType {
    const ext = extension.toLowerCase();
    
    // 首先检查自定义映射
    if (this.customMappings.has(ext)) {
      return this.customMappings.get(ext)!;
    }
    
    // 使用默认映射
    return getFileTypeFromExtension(ext);
  }

  /**
   * 获取所有默认文件类型映射
   * 
   * **验证: 需求 15.1**
   */
  static getDefaultMappings(): FileTypeMapping[] {
    return Object.entries(FILE_TYPE_EXTENSIONS)
      .filter((_, fileType): fileType is FileType => fileType !== undefined)
      .map(([extension, fileType]) => createFileTypeMapping(extension, fileType));
  }

  /**
   * 获取自定义映射列表
   */
  getCustomMappings(): FileTypeMapping[] {
    return Array.from(this.customMappings.entries())
      .map(([extension, fileType]) => createFileTypeMapping(extension, fileType));
  }

  /**
   * 清除所有自定义映射
   */
  clearCustomMappings(): void {
    this.customMappings.clear();
  }

  /**
   * 检查是否存在自定义映射
   */
  hasCustomMapping(extension: string): boolean {
    return this.customMappings.has(extension.toLowerCase());
  }
}
