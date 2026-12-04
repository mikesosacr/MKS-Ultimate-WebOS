//! MKS Desktop Ultimate - Native Backend
//! Aero Glass + Fluent + Zorin 18.1 Desktop Environment
//!
//! This is the Rust backend providing native system integration:
//! - Real PTY terminal (bash/PowerShell)
//! - SSH client for VPS Ubuntu
//! - System tool scanner
//! - Real file system operations
//! - Process management
//! - WebView browser management

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use sysinfo::{System, SystemExt, ProcessExt, CpuExt, DiskExt, NetworkExt, ComponentExt};
use tauri::{
    AppHandle, Manager, Runtime, State, Window,
    plugin::shell::process::CommandChild,
    async_runtime::{self, Mutex as AsyncMutex},
};
use tauri_plugin_shell::{ShellExt, process::CommandEvent};
use tauri_plugin_fs::FsExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_store::StoreExt;
use tokio::sync::mpsc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command as TokioCommand;
use portable_pty::{CommandBuilder, PtySize, native_pty_system, MasterPty, Child};
use uuid::Uuid;

// ─────────────────────────────────────────────────────────────────────────────
// MODULES
// ─────────────────────────────────────────────────────────────────────────────

mod terminal;
mod ssh;
mod scanner;
mod filesystem;
mod browser;
mod installer;
mod system;
mod config;

use terminal::{TerminalManager, TerminalSession, TerminalMessage, PtyWriter};
use ssh::{SshManager, SshHost, SshSession, SftpFile};
use scanner::{ToolScanner, ToolInfo, ScanResult};
use filesystem::{FileSystemManager, FileEntry, FileMetadata};
use browser::{BrowserManager, BrowserTab, BrowserHistoryEntry};
use installer::{InstallerManager, InstallTarget, InstallProgress};
use system::{SystemMonitor, SystemStats, ProcessInfo};
use config::{AppConfig, SshHostConfig, TerminalConfig};

// ─────────────────────────────────────────────────────────────────────────────
// GLOBAL STATE
// ─────────────────────────────────────────────────────────────────────────────

pub struct AppState {
    pub terminal_manager: TerminalManager,
    pub ssh_manager: SshManager,
    pub tool_scanner: ToolScanner,
    pub fs_manager: FileSystemManager,
    pub browser_manager: BrowserManager,
    pub installer_manager: InstallerManager,
    pub system_monitor: SystemMonitor,
    pub config: Arc<AsyncMutex<AppConfig>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            terminal_manager: TerminalManager::new(),
            ssh_manager: SshManager::new(),
            tool_scanner: ToolScanner::new(),
            fs_manager: FileSystemManager::new(),
            browser_manager: BrowserManager::new(),
            installer_manager: InstallerManager::new(),
            system_monitor: SystemMonitor::new(),
            config: Arc::new(AsyncMutex::new(AppConfig::default())),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// TAURI COMMANDS - SYSTEM INFO
// ─────────────────────────────────────────────────────────────────────────────

#[tauri::command]
async fn get_system_info(state: State<'_, AppState>) -> Result<SystemStats, String> {
    state.system_monitor.get_stats().await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_process_list(state: State<'_, AppState>) -> Result<Vec<ProcessInfo>, String> {
    state.system_monitor.get_processes().await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn kill_process(state: State<'_, AppState>, pid: u32) -> Result<bool, String> {
    state.system_monitor.kill_process(pid).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn launch_native_app(app_path: String, args: Vec<String>, cwd: Option<String>) -> Result<u32, String> {
    let mut cmd = TokioCommand::new(&app_path);
    cmd.args(&args);
    if let Some(cwd) = cwd {
        cmd.current_dir(cwd);
    }
    let child = cmd.spawn().map_err(|e| e.to_string())?;
    Ok(child.id().unwrap_or(0))
}

// ─────────────────────────────────────────────────────────────────────────────
// TAURI COMMANDS - TERMINAL (PTY)
// ─────────────────────────────────────────────────────────────────────────────

#[tauri::command]
async fn terminal_create(
    state: State<'_, AppState>,
    window: Window,
    shell: Option<String>,
    cwd: Option<String>,
    cols: Option<u16>,
    rows: Option<u16>,
) -> Result<String, String> {
    let session_id = state.terminal_manager
        .create_session(window, shell, cwd, cols, rows)
        .await
        .map_err(|e| e.to_string())?;
    Ok(session_id)
}

#[tauri::command]
async fn terminal_write(state: State<'_, AppState>, session_id: String, data: String) -> Result<(), String> {
    state.terminal_manager.write_to_session(&session_id, data)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn terminal_resize(state: State<'_, AppState>, session_id: String, cols: u16, rows: u16) -> Result<(), String> {
    state.terminal_manager.resize_session(&session_id, cols, rows)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn terminal_close(state: State<'_, AppState>, session_id: String) -> Result<(), String> {
    state.terminal_manager.close_session(&session_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn terminal_list_sessions(state: State<'_, AppState>) -> Result<Vec<TerminalSession>, String> {
    Ok(state.terminal_manager.list_sessions().await)
}

#[tauri::command]
async fn terminal_get_default_shell() -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        // Detectar si hay WSL
        if std::path::Path::new(r"C:\Windows\System32\wsl.exe").exists() {
            Ok("wsl.exe".to_string())
        } else if std::path::Path::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe").exists() {
            Ok("powershell.exe".to_string())
        } else {
            Ok("cmd.exe".to_string())
        }
    }
    #[cfg(target_os = "linux")]
    {
        // Detectar shell del usuario
        if let Ok(shell) = std::env::var("SHELL") {
            Ok(shell)
        } else {
            Ok("/bin/bash".to_string())
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(shell) = std::env::var("SHELL") {
            Ok(shell)
        } else {
            Ok("/bin/zsh".to_string())
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// TAURI COMMANDS - SSH / VPS
// ─────────────────────────────────────────────────────────────────────────────

#[tauri::command]
async fn ssh_list_hosts(state: State<'_, AppState>) -> Result<Vec<SshHost>, String> {
    state.ssh_manager.list_hosts().await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_add_host(
    state: State<'_, AppState>,
    name: String,
    host: String,
    port: u16,
    username: String,
    auth_type: String, // "password" | "key"
    password: Option<String>,
    key_path: Option<String>,
    key_passphrase: Option<String>,
) -> Result<String, String> {
    let config = SshHostConfig {
        name,
        host,
        port,
        username,
        auth_type,
        password,
        key_path,
        key_passphrase,
        ..Default::default()
    };
    state.ssh_manager.add_host(config).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_remove_host(state: State<'_, AppState>, host_id: String) -> Result<(), String> {
    state.ssh_manager.remove_host(&host_id).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_connect(state: State<'_, AppState>, host_id: String) -> Result<String, String> {
    state.ssh_manager.connect(&host_id).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_disconnect(state: State<'_, AppState>, session_id: String) -> Result<(), String> {
    state.ssh_manager.disconnect(&session_id).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_exec_command(
    state: State<'_, AppState>,
    session_id: String,
    command: String,
) -> Result<(String, String, i32), String> { // stdout, stderr, exit_code
    state.ssh_manager.exec_command(&session_id, &command).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_sftp_list(state: State<'_, AppState>, session_id: String, path: String) -> Result<Vec<SftpFile>, String> {
    state.ssh_manager.sftp_list(&session_id, &path).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_sftp_read(state: State<'_, AppState>, session_id: String, path: String) -> Result<Vec<u8>, String> {
    state.ssh_manager.sftp_read(&session_id, &path).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_sftp_write(state: State<'_, AppState>, session_id: String, path: String, data: Vec<u8>) -> Result<(), String> {
    state.ssh_manager.sftp_write(&session_id, &path, data).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_sftp_download(
    state: State<'_, AppState>,
    session_id: String,
    remote_path: String,
    local_path: String,
) -> Result<(), String> {
    state.ssh_manager.sftp_download(&session_id, &remote_path, &local_path).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_sftp_upload(
    state: State<'_, AppState>,
    session_id: String,
    local_path: String,
    remote_path: String,
) -> Result<(), String> {
    state.ssh_manager.sftp_upload(&session_id, &local_path, &remote_path).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_test_connection(
    state: State<'_, AppState>,
    host: String,
    port: u16,
    username: String,
    auth_type: String,
    password: Option<String>,
    key_path: Option<String>,
    key_passphrase: Option<String>,
) -> Result<bool, String> {
    let config = SshHostConfig {
        name: "test".to_string(),
        host,
        port,
        username,
        auth_type,
        password,
        key_path,
        key_passphrase,
        ..Default::default()
    };
    state.ssh_manager.test_connection(&config).await
        .map_err(|e| e.to_string())
}

// ─────────────────────────────────────────────────────────────────────────────
// TAURI COMMANDS - TOOL SCANNER
// ─────────────────────────────────────────────────────────────────────────────

#[tauri::command]
async fn scan_system_tools(state: State<'_, AppState>, deep: Option<bool>) -> Result<ScanResult, String> {
    state.tool_scanner.scan(deep.unwrap_or(false)).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_tool_info(state: State<'_, AppState>, tool_name: String) -> Result<Option<ToolInfo>, String> {
    Ok(state.tool_scanner.get_tool(&tool_name).await)
}

#[tauri::command>
async fn launch_tool(state: State<'_, AppState>, tool_name: String, args: Vec<String>) -> Result<u32, String> {
    state.tool_scanner.launch_tool(&tool_name, args).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn install_tool(state: State<'_, AppState>, tool_name: String) -> Result<InstallProgress, String> {
    state.installer_manager.install_tool(&tool_name).await
        .map_err(|e| e.to_string())
}

// ─────────────────────────────────────────────────────────────────────────────
// TAURI COMMANDS - FILE SYSTEM (REAL)
// ─────────────────────────────────────────────────────────────────────────────

#[tauri::command]
async fn fs_read_dir(state: State<'_, AppState>, path: String) -> Result<Vec<FileEntry>, String> {
    state.fs_manager.read_dir(&path).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_read_file(state: State<'_, AppState>, path: String) -> Result<Vec<u8>, String> {
    state.fs_manager.read_file(&path).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_write_file(state: State<'_, AppState>, path: String, data: Vec<u8>) -> Result<(), String> {
    state.fs_manager.write_file(&path, data).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_create_dir(state: State<'_, AppState>, path: String) -> Result<(), String> {
    state.fs_manager.create_dir(&path).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_remove(state: State<'_, AppState>, path: String, recursive: bool) -> Result<(), String> {
    state.fs_manager.remove(&path, recursive).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_copy(state: State<'_, AppState>, from: String, to: String) -> Result<(), String> {
    state.fs_manager.copy(&from, &to).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_move(state: State<'_, AppState>, from: String, to: String) -> Result<(), String> {
    state.fs_manager.move_path(&from, &to).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_metadata(state: State<'_, AppState>, path: String) -> Result<FileMetadata, String> {
    state.fs_manager.metadata(&path).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_search(state: State<'_, AppState>, root: String, pattern: String) -> Result<Vec<FileEntry>, String> {
    state.fs_manager.search(&root, &pattern).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_get_drives() -> Result<Vec<String>, String> {
    #[cfg(target_os = "windows")]
    {
        let mut drives = Vec::new();
        for letter in b'C'..=b'Z' {
            let path = format!("{}:\\", letter as char);
            if std::path::Path::new(&path).exists() {
                drives.push(path);
            }
        }
        Ok(drives)
    }
    #[cfg(target_os = "linux")]
    {
        Ok(vec!["/".to_string()])
    }
    #[cfg(target_os = "macos")]
    {
        Ok(vec!["/".to_string()])
    }
}

#[tauri::command]
async fn fs_mount_network(
    state: State<'_, AppState>,
    server: String,
    share: String,
    mount_point: String,
    username: Option<String>,
    password: Option<String>,
) -> Result<(), String> {
    state.fs_manager.mount_network(&server, &share, &mount_point, username, password).await
        .map_err(|e| e.to_string())
}

// ─────────────────────────────────────────────────────────────────────────────
// TAURI COMMANDS - BROWSER
// ─────────────────────────────────────────────────────────────────────────────

#[tauri::command]
async fn browser_create_tab(
    state: State<'_, AppState>,
    window: Window,
    url: Option<String>,
) -> Result<String, String> {
    state.browser_manager.create_tab(window, url).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn browser_close_tab(state: State<'_, AppState>, tab_id: String) -> Result<(), String> {
    state.browser_manager.close_tab(&tab_id).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn browser_navigate(state: State<'_, AppState>, tab_id: String, url: String) -> Result<(), String> {
    state.browser_manager.navigate(&tab_id, &url).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn browser_get_history(state: State<'_, AppState>, limit: Option<usize>) -> Result<Vec<BrowserHistoryEntry>, String> {
    Ok(state.browser_manager.get_history(limit.unwrap_or(100)).await)
}

#[tauri::command]
async fn browser_clear_history(state: State<'_, AppState>) -> Result<(), String> {
    state.browser_manager.clear_history().await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn browser_get_bookmarks(state: State<'_, AppState>) -> Result<Vec<BrowserBookmark>, String> {
    Ok(state.browser_manager.get_bookmarks().await)
}

#[tauri::command]
async fn browser_add_bookmark(
    state: State<'_, AppState>,
    title: String,
    url: String,
) -> Result<(), String> {
    state.browser_manager.add_bookmark(title, url).await
        .map_err(|e| e.to_string())
}

// ─────────────────────────────────────────────────────────────────────────────
// TAURI COMMANDS - INSTALLER / DEPLOYMENT
// ─────────────────────────────────────────────────────────────────────────────

#[tauri::command]
async fn installer_create_windows(
    state: State<'_, AppState>,
    target: InstallTarget,
    output_dir: String,
) -> Result<String, String> {
    state.installer_manager.create_windows_installer(target, &output_dir).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn installer_create_linux(
    state: State<'_, AppState>,
    target: InstallTarget,
    format: String, // "appimage" | "deb" | "rpm" | "snap"
    output_dir: String,
) -> Result<String, String> {
    state.installer_manager.create_linux_installer(target, &format, &output_dir).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn installer_create_macos(
    state: State<'_, AppState>,
    target: InstallTarget,
    output_dir: String,
) -> Result<String, String> {
    state.installer_manager.create_macos_installer(target, &output_dir).await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn installer_deploy_to_vps(
    state: State<'_, AppState>,
    ssh_session_id: String,
    remote_path: String,
    install_script: String,
) -> Result<(), String> {
    state.installer_manager.deploy_to_vps(&ssh_session_id, &remote_path, &install_script).await
        .map_err(|e| e.to_string())
}

// ─────────────────────────────────────────────────────────────────────────────
// TAURI COMMANDS - CONFIG
// ─────────────────────────────────────────────────────────────────────────────

#[tauri::command]
async fn config_get(state: State<'_, AppState>) -> Result<AppConfig, String> {
    Ok(state.config.lock().await.clone())
}

#[tauri::command]
async fn config_update(state: State<'_, AppState>, updates: serde_json::Value) -> Result<AppConfig, String> {
    let mut config = state.config.lock().await;
    if let Ok(patch) = serde_json::from_value::<AppConfig>(updates) {
        *config = patch;
    }
    config.save().await.map_err(|e| e.to_string())?;
    Ok(config.clone())
}

// ─────────────────────────────────────────────────────────────────────────────
// BOOKMARK TYPE
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserBookmark {
    pub id: String,
    pub title: String,
    pub url: String,
    pub created_at: DateTime<Local>,
    pub folder: Option<String>,
}

// ─────────────────────────────────────────────────────────────────────────────
// MAIN ENTRY POINT
// ─────────────────────────────────────────────────────────────────────────────

fn main() {
    // Inicializar logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "mks_desktop_ultimate=info,tauri=info".into())
        )
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_sql::Builder::new().build())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_websocket::init())
        .manage(AppState::default())
        .setup(|app| {
            let handle = app.handle();
            
            // Cargar configuración al inicio
            let config = handle.state::<AppState>().config.clone();
            tauri::async_runtime::spawn(async move {
                if let Ok(mut cfg) = AppConfig::load().await {
                    *config.lock().await = cfg;
                }
            });

            // Configurar atajos globales
            let global_shortcut = handle.global_shortcut();
            global_shortcut.register("Ctrl+Alt+T", || {
                // Abrir terminal
            }).ok();
            global_shortcut.register("Ctrl+Alt+B", || {
                // Abrir navegador
            }).ok();

            // Ventana principal
            if let Some(main_window) = handle.get_webview_window("main") {
                main_window.show().ok();
                main_window.set_decorations(false).ok();
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // System
            get_system_info,
            get_process_list,
            kill_process,
            launch_native_app,
            // Terminal
            terminal_create,
            terminal_write,
            terminal_resize,
            terminal_close,
            terminal_list_sessions,
            terminal_get_default_shell,
            // SSH
            ssh_list_hosts,
            ssh_add_host,
            ssh_remove_host,
            ssh_connect,
            ssh_disconnect,
            ssh_exec_command,
            ssh_sftp_list,
            ssh_sftp_read,
            ssh_sftp_write,
            ssh_sftp_download,
            ssh_sftp_upload,
            ssh_test_connection,
            // Tool Scanner
            scan_system_tools,
            get_tool_info,
            launch_tool,
            install_tool,
            // File System
            fs_read_dir,
            fs_read_file,
            fs_write_file,
            fs_create_dir,
            fs_remove,
            fs_copy,
            fs_move,
            fs_metadata,
            fs_search,
            fs_get_drives,
            fs_mount_network,
            // Browser
            browser_create_tab,
            browser_close_tab,
            browser_navigate,
            browser_get_history,
            browser_clear_history,
            browser_get_bookmarks,
            browser_add_bookmark,
            // Installer
            installer_create_windows,
            installer_create_linux,
            installer_create_macos,
            installer_deploy_to_vps,
            // Config
            config_get,
            config_update,
        ])
        .run(tauri::generate_context!())
        .expect("Error al iniciar MKS Desktop Ultimate");
}