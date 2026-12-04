//! MKS Ultimate WebOS - Native Backend Library
//!
//! Aero Glass + Fluent + Zorin 18.1 Native Desktop Environment

pub mod browser;
pub mod config;
pub mod filesystem;
pub mod installer;
pub mod scanner;
pub mod ssh;
pub mod system;
pub mod terminal;

use std::sync::Arc;

use tauri::async_runtime::Mutex as AsyncMutex;
use tauri::{Manager, State, Window};

use browser::{BrowserBookmark, BrowserHistoryEntry, BrowserManager};
use config::AppConfig;
use filesystem::{FileEntry, FileMetadata, FileSystemManager};
use installer::{InstallProgress, InstallTarget, InstallerManager};
use scanner::{ScanResult, ToolInfo, ToolScanner};
use ssh::{SftpFile, SshHost, SshHostConfig, SshManager};
use system::{ProcessInfo, SystemMonitor, SystemStats};
use terminal::{TerminalManager, TerminalSession};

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
// SYSTEM INFO
// ─────────────────────────────────────────────────────────────────────────────

#[tauri::command]
async fn get_system_info(state: State<'_, AppState>) -> Result<SystemStats, String> {
    state.system_monitor.get_stats().await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_process_list(state: State<'_, AppState>) -> Result<Vec<ProcessInfo>, String> {
    state.system_monitor.get_processes().await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn kill_process(state: State<'_, AppState>, pid: u32) -> Result<bool, String> {
    state.system_monitor.kill_process(pid).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn launch_native_app(
    app_path: String,
    args: Vec<String>,
    cwd: Option<String>,
) -> Result<u32, String> {
    let mut cmd = tokio::process::Command::new(&app_path);
    cmd.args(&args);
    if let Some(cwd) = cwd {
        cmd.current_dir(cwd);
    }
    let child = cmd.spawn().map_err(|e| e.to_string())?;
    Ok(child.id().unwrap_or(0))
}

// ─────────────────────────────────────────────────────────────────────────────
// TERMINAL (PTY)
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
    state
        .terminal_manager
        .create_session(window, shell, cwd, cols, rows)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn terminal_write(
    state: State<'_, AppState>,
    session_id: String,
    data: String,
) -> Result<(), String> {
    state.terminal_manager.write_to_session(&session_id, data).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn terminal_resize(
    state: State<'_, AppState>,
    session_id: String,
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    state.terminal_manager.resize_session(&session_id, cols, rows).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn terminal_close(state: State<'_, AppState>, session_id: String) -> Result<(), String> {
    state.terminal_manager.close_session(&session_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn terminal_list_sessions(
    state: State<'_, AppState>,
) -> Result<Vec<TerminalSession>, String> {
    Ok(state.terminal_manager.list_sessions().await)
}

#[tauri::command]
async fn terminal_get_default_shell() -> Result<String, String> {
    Ok(terminal::default_shell())
}

// ─────────────────────────────────────────────────────────────────────────────
// SSH / VPS
// ─────────────────────────────────────────────────────────────────────────────

#[tauri::command]
async fn ssh_list_hosts(state: State<'_, AppState>) -> Result<Vec<SshHost>, String> {
    state.ssh_manager.list_hosts().await.map_err(|e| e.to_string())
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn ssh_add_host(
    state: State<'_, AppState>,
    name: String,
    host: String,
    port: u16,
    username: String,
    auth_type: String,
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
    state.ssh_manager.add_host(config).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_remove_host(state: State<'_, AppState>, host_id: String) -> Result<(), String> {
    state.ssh_manager.remove_host(&host_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_connect(state: State<'_, AppState>, host_id: String) -> Result<String, String> {
    state.ssh_manager.connect(&host_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_disconnect(state: State<'_, AppState>, session_id: String) -> Result<(), String> {
    state.ssh_manager.disconnect(&session_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_exec_command(
    state: State<'_, AppState>,
    session_id: String,
    command: String,
) -> Result<(String, String, i32), String> {
    state.ssh_manager.exec_command(&session_id, &command).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_sftp_list(
    state: State<'_, AppState>,
    session_id: String,
    path: String,
) -> Result<Vec<SftpFile>, String> {
    state.ssh_manager.sftp_list(&session_id, &path).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_sftp_read(
    state: State<'_, AppState>,
    session_id: String,
    path: String,
) -> Result<Vec<u8>, String> {
    state.ssh_manager.sftp_read(&session_id, &path).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_sftp_write(
    state: State<'_, AppState>,
    session_id: String,
    path: String,
    data: Vec<u8>,
) -> Result<(), String> {
    state.ssh_manager.sftp_write(&session_id, &path, data).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_sftp_download(
    state: State<'_, AppState>,
    session_id: String,
    remote_path: String,
    local_path: String,
) -> Result<(), String> {
    state
        .ssh_manager
        .sftp_download(&session_id, &remote_path, &local_path)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn ssh_sftp_upload(
    state: State<'_, AppState>,
    session_id: String,
    local_path: String,
    remote_path: String,
) -> Result<(), String> {
    state
        .ssh_manager
        .sftp_upload(&session_id, &local_path, &remote_path)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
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
    state.ssh_manager.test_connection(&config).await.map_err(|e| e.to_string())
}

// ─────────────────────────────────────────────────────────────────────────────
// TOOL SCANNER
// ─────────────────────────────────────────────────────────────────────────────

#[tauri::command]
async fn scan_system_tools(
    state: State<'_, AppState>,
    deep: Option<bool>,
) -> Result<ScanResult, String> {
    state.tool_scanner.scan(deep.unwrap_or(false)).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_tool_info(
    state: State<'_, AppState>,
    tool_name: String,
) -> Result<Option<ToolInfo>, String> {
    Ok(state.tool_scanner.get_tool(&tool_name).await)
}

#[tauri::command]
async fn launch_tool(
    state: State<'_, AppState>,
    tool_name: String,
    args: Vec<String>,
) -> Result<u32, String> {
    state.tool_scanner.launch_tool(&tool_name, args).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn install_tool(
    state: State<'_, AppState>,
    tool_name: String,
) -> Result<InstallProgress, String> {
    state.installer_manager.install_tool(&tool_name).await.map_err(|e| e.to_string())
}

// ─────────────────────────────────────────────────────────────────────────────
// FILE SYSTEM (REAL)
// ─────────────────────────────────────────────────────────────────────────────

#[tauri::command]
async fn fs_read_dir(state: State<'_, AppState>, path: String) -> Result<Vec<FileEntry>, String> {
    state.fs_manager.read_dir(&path).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_read_file(state: State<'_, AppState>, path: String) -> Result<Vec<u8>, String> {
    state.fs_manager.read_file(&path).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_write_file(
    state: State<'_, AppState>,
    path: String,
    data: Vec<u8>,
) -> Result<(), String> {
    state.fs_manager.write_file(&path, data).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_create_dir(state: State<'_, AppState>, path: String) -> Result<(), String> {
    state.fs_manager.create_dir(&path).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_remove(
    state: State<'_, AppState>,
    path: String,
    recursive: bool,
) -> Result<(), String> {
    state.fs_manager.remove(&path, recursive).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_copy(state: State<'_, AppState>, from: String, to: String) -> Result<(), String> {
    state.fs_manager.copy(&from, &to).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_move(state: State<'_, AppState>, from: String, to: String) -> Result<(), String> {
    state.fs_manager.move_path(&from, &to).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_metadata(state: State<'_, AppState>, path: String) -> Result<FileMetadata, String> {
    state.fs_manager.metadata(&path).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_search(
    state: State<'_, AppState>,
    root: String,
    pattern: String,
) -> Result<Vec<FileEntry>, String> {
    state.fs_manager.search(&root, &pattern).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_get_drives() -> Result<Vec<String>, String> {
    Ok(filesystem::list_drives())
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
    state
        .fs_manager
        .mount_network(&server, &share, &mount_point, username, password)
        .await
        .map_err(|e| e.to_string())
}

// ─────────────────────────────────────────────────────────────────────────────
// BROWSER
// ─────────────────────────────────────────────────────────────────────────────

#[tauri::command]
async fn browser_create_tab(
    state: State<'_, AppState>,
    window: Window,
    url: Option<String>,
) -> Result<String, String> {
    state.browser_manager.create_tab(window, url).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn browser_close_tab(state: State<'_, AppState>, tab_id: String) -> Result<(), String> {
    state.browser_manager.close_tab(&tab_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn browser_navigate(
    state: State<'_, AppState>,
    tab_id: String,
    url: String,
) -> Result<(), String> {
    state.browser_manager.navigate(&tab_id, &url).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn browser_get_history(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> Result<Vec<BrowserHistoryEntry>, String> {
    Ok(state.browser_manager.get_history(limit.unwrap_or(100)).await)
}

#[tauri::command]
async fn browser_clear_history(state: State<'_, AppState>) -> Result<(), String> {
    state.browser_manager.clear_history().await.map_err(|e| e.to_string())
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
    state.browser_manager.add_bookmark(title, url).await.map_err(|e| e.to_string())
}

// ─────────────────────────────────────────────────────────────────────────────
// INSTALLER
// ─────────────────────────────────────────────────────────────────────────────

#[tauri::command]
async fn installer_create_windows(
    state: State<'_, AppState>,
    target: InstallTarget,
    output_dir: String,
) -> Result<String, String> {
    state
        .installer_manager
        .create_windows_installer(target, &output_dir)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn installer_create_linux(
    state: State<'_, AppState>,
    target: InstallTarget,
    format: String,
    output_dir: String,
) -> Result<String, String> {
    state
        .installer_manager
        .create_linux_installer(target, &format, &output_dir)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn installer_create_macos(
    state: State<'_, AppState>,
    target: InstallTarget,
    output_dir: String,
) -> Result<String, String> {
    state
        .installer_manager
        .create_macos_installer(target, &output_dir)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn installer_deploy_to_vps(
    state: State<'_, AppState>,
    ssh_session_id: String,
    remote_path: String,
    install_script: String,
) -> Result<(), String> {
    state
        .installer_manager
        .deploy_to_vps(&ssh_session_id, &remote_path, &install_script)
        .await
        .map_err(|e| e.to_string())
}

// ─────────────────────────────────────────────────────────────────────────────
// CONFIG
// ─────────────────────────────────────────────────────────────────────────────

#[tauri::command]
async fn config_get(state: State<'_, AppState>) -> Result<AppConfig, String> {
    Ok(state.config.lock().await.clone())
}

#[tauri::command]
async fn config_update(
    state: State<'_, AppState>,
    updates: serde_json::Value,
) -> Result<AppConfig, String> {
    let mut config = state.config.lock().await;
    if let Ok(patch) = serde_json::from_value::<AppConfig>(updates) {
        *config = patch;
    }
    Ok(config.clone())
}

// ─────────────────────────────────────────────────────────────────────────────
// RUN
// ─────────────────────────────────────────────────────────────────────────────

pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "mks_ultimate_webos=info,tauri=info".into()),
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
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_websocket::init())
        .manage(AppState::default())
        .setup(|app| {
            let handle = app.handle();

            // Cargar configuración persistida
            let config = handle.state::<AppState>().config.clone();
            let app_handle = handle.clone();
            tauri::async_runtime::spawn(async move {
                if let Ok(cfg) = AppConfig::load_from_store(&app_handle).await {
                    *config.lock().await = cfg;
                }
            });

            // ── Menú de la bandeja del sistema ───────────────────────────────
            use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
            use tauri::tray::TrayIconBuilder;

            let show_item =
                MenuItem::with_id(handle, "show", "Mostrar MKS Desktop", true, None::<&str>)?;
            let terminal_item =
                MenuItem::with_id(handle, "terminal", "Nueva Terminal", true, None::<&str>)?;
            let browser_item =
                MenuItem::with_id(handle, "browser", "Navegador", true, None::<&str>)?;
            let settings_item =
                MenuItem::with_id(handle, "settings", "Ajustes", true, None::<&str>)?;
            let sep1 = PredefinedMenuItem::separator(handle)?;
            let sep2 = PredefinedMenuItem::separator(handle)?;
            let quit_item = MenuItem::with_id(handle, "quit", "Salir", true, None::<&str>)?;

            let menu = Menu::with_items(
                handle,
                &[
                    &show_item,
                    &terminal_item,
                    &browser_item,
                    &sep1,
                    &settings_item,
                    &sep2,
                    &quit_item,
                ],
            )?;

            if let Some(tray) = app.tray_by_id("main") {
                tray.set_menu(Some(menu))?;
            } else {
                TrayIconBuilder::with_id("main")
                    .icon(handle.default_window_icon().cloned().unwrap())
                    .menu(&menu)
                    .build(app)?;
            }

            // ── Atajos globales ───────────────────────────────────────────────
            use tauri_plugin_global_shortcut::GlobalShortcutExt;

            let global_shortcut = handle.global_shortcut();
            let _ = global_shortcut.on_shortcut("Ctrl+Alt+T", |app, _sc, _state| {
                if let Some(win) = app.get_webview_window("terminal") {
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            });
            let _ = global_shortcut.on_shortcut("Ctrl+Alt+B", |app, _sc, _state| {
                if let Some(win) = app.get_webview_window("browser") {
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            });
            // Mostrar ventana principal
            if let Some(main_window) = handle.get_webview_window("main") {
                let _ = main_window.show();
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_system_info,
            get_process_list,
            kill_process,
            launch_native_app,
            terminal_create,
            terminal_write,
            terminal_resize,
            terminal_close,
            terminal_list_sessions,
            terminal_get_default_shell,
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
            scan_system_tools,
            get_tool_info,
            launch_tool,
            install_tool,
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
            browser_create_tab,
            browser_close_tab,
            browser_navigate,
            browser_get_history,
            browser_clear_history,
            browser_get_bookmarks,
            browser_add_bookmark,
            installer_create_windows,
            installer_create_linux,
            installer_create_macos,
            installer_deploy_to_vps,
            config_get,
            config_update,
        ])
        .run(tauri::generate_context!())
        .expect("Error al iniciar MKS Ultimate WebOS");
}
