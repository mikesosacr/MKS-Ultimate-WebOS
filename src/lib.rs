//! MKS Desktop Ultimate - Native Backend Library

pub mod terminal;
pub mod ssh;
pub mod scanner;
pub mod filesystem;
pub mod browser;
pub mod installer;
pub mod system;
pub mod config;

// Re-export commonly used types
pub use terminal::{TerminalManager, TerminalSession, TerminalMessage, TerminalMessageType, PtyWriter};
pub use ssh::{SshManager, SshHostConfig, SshHost, SshSession, SshSessionStatus, SftpFile};
pub use scanner::{ToolScanner, ToolInfo, ToolCategory, ToolCapability, ScanResult, ScanSummary};
pub use filesystem::{FileSystemManager, FileEntry, FileMetadata, FileEvent, FileEventType};
pub use browser::{BrowserManager, BrowserTab, BrowserHistoryEntry, BrowserBookmark};
pub use installer::{InstallerManager, InstallTarget, InstallProgress, FileAssociation};
pub use system::{SystemMonitor, SystemStats, CpuStats, MemoryStats, DiskStats, NetworkStats, ComponentStats, ProcessInfo, LoadAverage};
pub use config::{AppConfig, Theme, AccentColor, TerminalConfig, SshHostConfig, BrowserConfig, FileManagerConfig, SysMonConfig, get_accent_presets, get_terminal_themes, TerminalThemeConfig};