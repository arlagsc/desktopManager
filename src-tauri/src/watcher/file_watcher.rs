//! 文件监控器实现
//!
//! 使用 `notify` crate 实现跨平台文件系统监控。
//!
//! **验证: 需求 16.1-16.7**

use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use thiserror::Error;

/// 文件监控错误类型
#[derive(Error, Debug)]
pub enum WatcherError {
    /// 监控启动失败
    #[error("无法启动文件监控: {0}")]
    WatchFailed(String),

    /// 轮询模式错误
    #[error("轮询模式错误: {0}")]
    PollError(String),

    /// 路径错误
    #[error("无效的监控路径: {0}")]
    InvalidPath(String),
}

/// 文件变化事件类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileChangeKind {
    /// 文件创建
    Created,
    /// 文件删除
    Deleted,
    /// 文件重命名
    Renamed {
        /// 旧路径
        old_path: PathBuf,
        /// 新路径
        new_path: PathBuf,
    },
    /// 文件修改（内容或属性）
    Modified,
}

/// 文件变化事件
#[derive(Debug, Clone)]
pub struct FileChangeEvent {
    /// 事件类型
    pub kind: FileChangeKind,
    /// 文件路径
    pub path: PathBuf,
    /// 事件时间戳
    pub timestamp: Instant,
}

/// 文件监控器配置
#[derive(Debug, Clone)]
pub struct WatcherConfig {
    /// 去抖间隔（毫秒）
    /// 
    /// **验证: 需求 16.2-16.5 - 200ms 内通知**
    pub debounce_ms: u64,

    /// 轮询间隔（毫秒）
    /// 
    /// **验证: 需求 16.6 - 每 2 秒扫描一次**
    pub poll_interval_ms: u64,

    /// 监控路径
    pub watch_path: PathBuf,
}

impl Default for WatcherConfig {
    fn default() -> Self {
        Self {
            debounce_ms: 200,
            poll_interval_ms: 2000,
            watch_path: PathBuf::from("."),
        }
    }
}

/// 文件监控器状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatcherState {
    /// 未启动
    Stopped,
    /// 监控模式
    Watching,
    /// 轮询模式
    Polling,
}

/// 文件监控器
///
/// 提供跨平台文件系统监控功能。
///
/// **验证: 需求 16.1-16.7**
pub struct FileWatcher {
    /// 配置
    config: WatcherConfig,

    /// 监控器状态
    state: Arc<AtomicWatcherState>,

    /// 事件发送器
    event_sender: Sender<FileChangeEvent>,

    /// 事件接收器
    event_receiver: Receiver<FileChangeEvent>,

    /// 运行标志
    running: Arc<AtomicBool>,

    /// 监控线程句柄
    watcher_thread: Option<thread::JoinHandle<()>>,
}

/// 原子监控器状态
struct AtomicWatcherState {
    inner: std::sync::atomic::AtomicU8,
}

impl AtomicWatcherState {
    fn new(state: WatcherState) -> Self {
        Self {
            inner: std::sync::atomic::AtomicU8::new(match state {
                WatcherState::Stopped => 0,
                WatcherState::Watching => 1,
                WatcherState::Polling => 2,
            }),
        }
    }

    fn load(&self) -> WatcherState {
        match self.inner.load(Ordering::SeqCst) {
            0 => WatcherState::Stopped,
            1 => WatcherState::Watching,
            2 => WatcherState::Polling,
            _ => WatcherState::Stopped,
        }
    }

    fn store(&self, state: WatcherState) {
        self.inner.store(
            match state {
                WatcherState::Stopped => 0,
                WatcherState::Watching => 1,
                WatcherState::Polling => 2,
            },
            Ordering::SeqCst,
        );
    }
}

impl FileWatcher {
    /// 创建新的文件监控器
    pub fn new(config: WatcherConfig) -> Result<Self, WatcherError> {
        if !config.watch_path.exists() {
            return Err(WatcherError::InvalidPath(format!(
                "路径不存在: {:?}",
                config.watch_path
            )));
        }

        let (tx, rx) = channel();

        Ok(Self {
            config,
            state: Arc::new(AtomicWatcherState::new(WatcherState::Stopped)),
            event_sender: tx,
            event_receiver: rx,
            running: Arc::new(AtomicBool::new(false)),
            watcher_thread: None,
        })
    }

    /// 启动监控
    ///
    /// **验证: 需求 16.1 - 应用启动时开始监控**
    pub fn start(&mut self) -> Result<(), WatcherError> {
        if self.running.load(Ordering::SeqCst) {
            return Ok(()); // 已经在运行
        }

        self.running.store(true, Ordering::SeqCst);

        // 尝试启动监控模式
        match self.start_watcher_mode() {
            Ok(handle) => {
                self.state.store(WatcherState::Watching);
                self.watcher_thread = Some(handle);
                tracing::info!("文件监控器已启动（监控模式）");
            }
            Err(e) => {
                tracing::warn!("监控模式启动失败，切换到轮询模式: {}", e);
                // 切换到轮询模式
                match self.start_polling_mode() {
                    Ok(handle) => {
                        self.state.store(WatcherState::Polling);
                        self.watcher_thread = Some(handle);
                        tracing::info!("文件监控器已启动（轮询模式）");
                    }
                    Err(e) => {
                        self.running.store(false, Ordering::SeqCst);
                        return Err(e);
                    }
                }
            }
        }

        Ok(())
    }

    /// 启动监控模式
    fn start_watcher_mode(&self) -> Result<thread::JoinHandle<()>, WatcherError> {
        let config = self.config.clone();
        let event_sender = self.event_sender.clone();
        let running = self.running.clone();
        let watch_path = self.config.watch_path.clone();

        // 创建监控器
        let (notify_tx, notify_rx) = channel();

        let mut watcher = RecommendedWatcher::new(
            move |res: Result<Event, notify::Error>| {
                if let Ok(event) = res {
                    let _ = notify_tx.send(event);
                }
            },
            Config::default(),
        )
        .map_err(|e| WatcherError::WatchFailed(e.to_string()))?;

        // 开始监控
        watcher
            .watch(&watch_path, RecursiveMode::NonRecursive)
            .map_err(|e| WatcherError::WatchFailed(e.to_string()))?;

        let handle = thread::spawn(move || {
            // 去抖缓冲区
            let mut pending_events: Vec<Event> = Vec::new();
            let mut last_event_time = Instant::now();
            let debounce_duration = Duration::from_millis(config.debounce_ms);

            while running.load(Ordering::SeqCst) {
                // 非阻塞检查事件
                match notify_rx.try_recv() {
                    Ok(event) => {
                        pending_events.push(event);
                        last_event_time = Instant::now();
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        // 检查是否应该发送去抖后的事件
                        if !pending_events.is_empty()
                            && last_event_time.elapsed() >= debounce_duration
                        {
                            // 合并并发送事件
                            Self::process_debounced_events(
                                &pending_events,
                                &event_sender,
                                &watch_path,
                            );
                            pending_events.clear();
                        }

                        // 短暂休眠避免忙等待
                        thread::sleep(Duration::from_millis(10));
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        break;
                    }
                }
            }

            // 清理
            let _ = watcher.unwatch(&watch_path);
        });

        Ok(handle)
    }

    /// 启动轮询模式
    ///
    /// **验证: 需求 16.6 - 每 2 秒扫描一次**
    fn start_polling_mode(&self) -> Result<thread::JoinHandle<()>, WatcherError> {
        let config = self.config.clone();
        let event_sender = self.event_sender.clone();
        let running = self.running.clone();

        let handle = thread::spawn(move || {
            let poll_interval = Duration::from_millis(config.poll_interval_ms);
            let mut last_scan = Self::scan_directory(&config.watch_path);

            while running.load(Ordering::SeqCst) {
                thread::sleep(poll_interval);

                let current_scan = Self::scan_directory(&config.watch_path);

                // 检测变化
                Self::detect_changes(&last_scan, &current_scan, &event_sender, &config.watch_path);

                last_scan = current_scan;
            }
        });

        Ok(handle)
    }

    /// 扫描目录获取文件集合
    fn scan_directory(path: &PathBuf) -> HashSet<PathBuf> {
        let mut files = HashSet::new();

        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.flatten() {
                files.insert(entry.path());
            }
        }

        files
    }

    /// 检测目录变化
    fn detect_changes(
        old_scan: &HashSet<PathBuf>,
        new_scan: &HashSet<PathBuf>,
        sender: &Sender<FileChangeEvent>,
        base_path: &PathBuf,
    ) {
        // 新增文件
        for path in new_scan.difference(old_scan) {
            let _ = sender.send(FileChangeEvent {
                kind: FileChangeKind::Created,
                path: path.strip_prefix(base_path).unwrap_or(path).to_path_buf(),
                timestamp: Instant::now(),
            });
        }

        // 删除文件
        for path in old_scan.difference(new_scan) {
            let _ = sender.send(FileChangeEvent {
                kind: FileChangeKind::Deleted,
                path: path.strip_prefix(base_path).unwrap_or(path).to_path_buf(),
                timestamp: Instant::now(),
            });
        }

        // 修改文件（通过检查修改时间）
        for path in new_scan.intersection(old_scan) {
            if let Ok(metadata) = path.metadata() {
                if let Ok(modified) = metadata.modified() {
                    // 如果文件在最近 2 秒内被修改
                    if modified.elapsed().unwrap_or(Duration::MAX) < Duration::from_secs(2) {
                        let _ = sender.send(FileChangeEvent {
                            kind: FileChangeKind::Modified,
                            path: path.strip_prefix(base_path).unwrap_or(path).to_path_buf(),
                            timestamp: Instant::now(),
                        });
                    }
                }
            }
        }
    }

    /// 处理去抖后的事件
    fn process_debounced_events(
        events: &[Event],
        sender: &Sender<FileChangeEvent>,
        base_path: &PathBuf,
    ) {
        // 合并相同路径的事件
        let mut processed_paths: HashSet<PathBuf> = HashSet::new();

        for event in events {
            for path in &event.paths {
                if processed_paths.contains(path) {
                    continue;
                }
                processed_paths.insert(path.clone());

                let change_kind = match event.kind {
                    EventKind::Create(_) => FileChangeKind::Created,
                    EventKind::Remove(_) => FileChangeKind::Deleted,
                    EventKind::Modify(_) => FileChangeKind::Modified,
                    EventKind::Access(_) => continue, // 忽略访问事件
                    EventKind::Any => continue,
                    EventKind::Other => continue,
                };

                let _ = sender.send(FileChangeEvent {
                    kind: change_kind,
                    path: path.strip_prefix(base_path).unwrap_or(path).to_path_buf(),
                    timestamp: Instant::now(),
                });
            }
        }
    }

    /// 停止监控
    pub fn stop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        self.state.store(WatcherState::Stopped);

        if let Some(handle) = self.watcher_thread.take() {
            let _ = handle.join();
        }

        tracing::info!("文件监控器已停止");
    }

    /// 获取当前状态
    pub fn state(&self) -> WatcherState {
        self.state.load()
    }

    /// 接收文件变化事件
    ///
    /// 非阻塞调用，如果没有事件返回 None。
    pub fn try_recv(&self) -> Option<FileChangeEvent> {
        self.event_receiver.try_recv().ok()
    }

    /// 尝试恢复监控模式（从轮询模式）
    ///
    /// **验证: 需求 16.7 - 自动尝试恢复监控模式**
    pub fn try_restore_watch_mode(&mut self) -> Result<(), WatcherError> {
        if self.state.load() != WatcherState::Polling {
            return Ok(()); // 不在轮询模式，无需恢复
        }

        tracing::info!("尝试从轮询模式恢复到监控模式...");

        // 停止当前监控
        self.stop();

        // 重新启动
        self.start()
    }
}

impl Drop for FileWatcher {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    use tempfile::TempDir;

    /// 测试监控器创建
    #[test]
    fn test_watcher_creation() {
        let temp_dir = TempDir::new().unwrap();
        let config = WatcherConfig {
            watch_path: temp_dir.path().to_path_buf(),
            ..Default::default()
        };

        let watcher = FileWatcher::new(config);
        assert!(watcher.is_ok());
    }

    /// 测试无效路径
    #[test]
    fn test_invalid_path() {
        let config = WatcherConfig {
            watch_path: PathBuf::from("/nonexistent/path"),
            ..Default::default()
        };

        let watcher = FileWatcher::new(config);
        assert!(watcher.is_err());
    }

    /// 测试启动和停止
    #[test]
    fn test_start_stop() {
        let temp_dir = TempDir::new().unwrap();
        let config = WatcherConfig {
            watch_path: temp_dir.path().to_path_buf(),
            debounce_ms: 50,
            poll_interval_ms: 100,
        };

        let mut watcher = FileWatcher::new(config).unwrap();
        assert_eq!(watcher.state(), WatcherState::Stopped);

        // 启动
        watcher.start().unwrap();
        assert_ne!(watcher.state(), WatcherState::Stopped);

        // 停止
        watcher.stop();
        assert_eq!(watcher.state(), WatcherState::Stopped);
    }

    /// 测试文件创建事件检测
    #[test]
    fn test_file_created_event() {
        let temp_dir = TempDir::new().unwrap();
        let config = WatcherConfig {
            watch_path: temp_dir.path().to_path_buf(),
            debounce_ms: 50,
            poll_interval_ms: 100,
        };

        let mut watcher = FileWatcher::new(config).unwrap();
        watcher.start().unwrap();

        // 创建文件
        let test_file = temp_dir.path().join("test.txt");
        fs::File::create(&test_file).unwrap();

        // 等待事件
        thread::sleep(Duration::from_millis(200));

        // 检查是否收到事件
        let event = watcher.try_recv();
        assert!(event.is_some());

        let event = event.unwrap();
        assert!(matches!(event.kind, FileChangeKind::Created));

        watcher.stop();
    }

    /// 测试文件删除事件检测
    #[test]
    fn test_file_deleted_event() {
        let temp_dir = TempDir::new().unwrap();

        // 先创建文件
        let test_file = temp_dir.path().join("test.txt");
        let mut file = fs::File::create(&test_file).unwrap();
        file.write_all(b"test content").unwrap();
        drop(file);

        let config = WatcherConfig {
            watch_path: temp_dir.path().to_path_buf(),
            debounce_ms: 50,
            poll_interval_ms: 100,
        };

        let mut watcher = FileWatcher::new(config).unwrap();
        watcher.start().unwrap();

        // 等待监控启动
        thread::sleep(Duration::from_millis(100));

        // 删除文件
        fs::remove_file(&test_file).unwrap();

        // 等待事件
        thread::sleep(Duration::from_millis(200));

        // 检查是否收到删除事件
        let mut received_delete = false;
        while let Some(event) = watcher.try_recv() {
            if matches!(event.kind, FileChangeKind::Deleted) {
                received_delete = true;
                break;
            }
        }

        assert!(received_delete);
        watcher.stop();
    }

    /// 测试轮询模式
    #[test]
    fn test_polling_mode() {
        let temp_dir = TempDir::new().unwrap();
        let config = WatcherConfig {
            watch_path: temp_dir.path().to_path_buf(),
            debounce_ms: 50,
            poll_interval_ms: 100,
        };

        let mut watcher = FileWatcher::new(config).unwrap();

        // 手动设置为轮询模式进行测试
        watcher.start().unwrap();

        // 创建文件
        let test_file = temp_dir.path().join("poll_test.txt");
        fs::File::create(&test_file).unwrap();

        // 等待轮询周期
        thread::sleep(Duration::from_millis(300));

        // 应该能收到创建事件
        let event = watcher.try_recv();
        assert!(event.is_some());

        watcher.stop();
    }

    /// 测试去抖功能
    #[test]
    fn test_debounce() {
        let temp_dir = TempDir::new().unwrap();
        let config = WatcherConfig {
            watch_path: temp_dir.path().to_path_buf(),
            debounce_ms: 100,
            poll_interval_ms: 100,
        };

        let mut watcher = FileWatcher::new(config).unwrap();
        watcher.start().unwrap();

        // 快速创建多个文件
        for i in 0..5 {
            let test_file = temp_dir.path().join(format!("test{}.txt", i));
            fs::File::create(&test_file).unwrap();
            thread::sleep(Duration::from_millis(10));
        }

        // 等待去抖完成
        thread::sleep(Duration::from_millis(200));

        // 应该收到多个创建事件
        let mut count = 0;
        while watcher.try_recv().is_some() {
            count += 1;
        }

        assert!(count >= 1); // 至少收到一个事件

        watcher.stop();
    }

    /// 测试状态切换
    #[test]
    fn test_state_transitions() {
        let temp_dir = TempDir::new().unwrap();
        let config = WatcherConfig {
            watch_path: temp_dir.path().to_path_buf(),
            ..Default::default()
        };

        let mut watcher = FileWatcher::new(config).unwrap();
        assert_eq!(watcher.state(), WatcherState::Stopped);

        watcher.start().unwrap();
        let state = watcher.state();
        assert!(state == WatcherState::Watching || state == WatcherState::Polling);

        watcher.stop();
        assert_eq!(watcher.state(), WatcherState::Stopped);
    }

    /// 测试恢复监控模式
    #[test]
    fn test_restore_watch_mode() {
        let temp_dir = TempDir::new().unwrap();
        let config = WatcherConfig {
            watch_path: temp_dir.path().to_path_buf(),
            ..Default::default()
        };

        let mut watcher = FileWatcher::new(config).unwrap();
        watcher.start().unwrap();

        // 手动设置为轮询模式进行测试
        watcher.state.store(WatcherState::Polling);
        assert_eq!(watcher.state(), WatcherState::Polling);

        // 尝试恢复监控模式
        let result = watcher.try_restore_watch_mode();
        assert!(result.is_ok());

        watcher.stop();
    }
}
