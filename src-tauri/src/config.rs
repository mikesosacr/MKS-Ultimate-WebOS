//! Application Configuration - Persistent settings management

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use tauri::async_runtime::{self, Mutex as AsyncMutex};
use tauri::{AppHandle, Manager};
use tauri_plugin_store::StoreExt;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    // General
    pub theme: Theme,
    pub language: String,
    pub auto_start: bool,
    pub start_minimized: bool,
    pub check_updates: bool,
    pub update_channel: UpdateChannel,

    // Appearance
    pub accent_color: AccentColor,
    pub night_light: NightLightConfig,
    pub desktop_brightness: u8,
    pub animations_enabled: bool,
    pub transparency_enabled: bool,
    pub blur_enabled: bool,
    pub corner_radius: u8,

    // Dock
    pub dock_position: DockPosition,
    pub dock_size: u32,
    pub dock_autohide: bool,
    pub dock_magnification: bool,
    pub dock_magnification_size: u32,

    // Window Management
    pub snap_enabled: bool,
    pub snap_layouts_enabled: bool,
    pub auto_maximize: bool,
    pub double_click_titlebar: TitlebarAction,

    // Terminal
    pub terminal: TerminalConfig,

    // SSH
    pub ssh_hosts: Vec<SshHostConfig>,

    // Browser
    pub browser: BrowserConfig,

    // File System
    pub file_manager: FileManagerConfig,

    // System Monitor
    pub sysmon: SysMonConfig,

    // Privacy
    pub telemetry_enabled: bool,
    pub crash_reporting: bool,

    // Advanced
    pub custom_css: Option<String>,
    pub developer_mode: bool,
    pub experimental_features: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum UpdateChannel {
    Stable,
    Beta,
    Nightly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccentColor {
    pub id: String,
    pub name: String,
    pub hex: String,
    pub glow: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NightLightConfig {
    pub enabled: bool,
    pub schedule: NightLightSchedule,
    pub temperature: u32, // Kelvin
    pub intensity: f32,   // 0.0 - 1.0
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum NightLightSchedule {
    Off,
    SunsetToSunrise,
    Custom { start: String, end: String }, // HH:MM format
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DockPosition {
    Bottom,
    Top,
    Left,
    Right,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TitlebarAction {
    Maximize,
    Minimize,
    Shade,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalConfig {
    pub default_shell: String,
    pub font_family: String,
    pub font_size: u16,
    pub font_ligatures: bool,
    pub cursor_style: CursorStyle,
    pub cursor_blink: bool,
    pub scrollback_lines: u32,
    pub bell_style: BellStyle,
    pub theme: TerminalTheme,
    pub working_directory: String,
    pub env_vars: HashMap<String, String>,
    pub keybindings: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum CursorStyle {
    Block,
    Underline,
    Bar,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum BellStyle {
    None,
    Visual,
    Audio,
    Both,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TerminalTheme {
    Dark,
    Light,
    SolarizedDark,
    SolarizedLight,
    Dracula,
    Nord,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshHostConfig {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth_type: String, // "password" | "key"
    pub password: Option<String>,
    pub key_path: Option<String>,
    pub key_passphrase: Option<String>,
    pub keepalive_interval: Option<u64>,
    pub timeout: Option<u64>,
    pub compression: Option<bool>,
    pub forward_agent: bool,
    pub forward_x11: bool,
    pub jump_host: Option<String>,
    pub local_forwards: Vec<PortForward>,
    pub remote_forwards: Vec<PortForward>,
    pub created_at: DateTime<Local>,
    pub last_connected: Option<DateTime<Local>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortForward {
    pub local_port: u16,
    pub remote_host: String,
    pub remote_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserConfig {
    pub homepage: String,
    pub search_engine: String,
    pub default_download_dir: String,
    pub block_popups: bool,
    pub block_third_party_cookies: bool,
    pub enable_javascript: bool,
    pub enable_webgl: bool,
    pub hardware_acceleration: bool,
    pub user_agent: Option<String>,
    pub custom_headers: HashMap<String, String>,
    pub privacy_mode: bool,
    pub clear_on_exit: ClearOnExitConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClearOnExitConfig {
    pub history: bool,
    pub cookies: bool,
    pub cache: bool,
    pub downloads: bool,
    pub form_data: bool,
    pub passwords: bool,
    pub site_data: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileManagerConfig {
    pub default_view: ViewMode,
    pub show_hidden_files: bool,
    pub show_file_extensions: bool,
    pub single_click: bool,
    pub preview_pane: bool,
    pub details_pane: bool,
    pub sort_by: SortBy,
    pub sort_order: SortOrder,
    pub column_widths: HashMap<String, u32>,
    pub quick_access: Vec<String>,
    pub excluded_patterns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ViewMode {
    Icons,
    List,
    Details,
    Tiles,
    Compact,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SortBy {
    Name,
    Size,
    Type,
    Modified,
    Created,
    Accessed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    Ascending,
    Descending,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SysMonConfig {
    pub refresh_interval_ms: u64,
    pub show_in_tray: bool,
    pub tray_show_cpu: bool,
    pub tray_show_memory: bool,
    pub tray_show_network: bool,
    pub tray_show_disk: bool,
    pub alert_cpu_threshold: f32,
    pub alert_memory_threshold: f32,
    pub alert_disk_threshold: f32,
    pub alert_temperature_threshold: f32,
    pub history_duration_hours: u32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            language: "es-ES".to_string(),
            auto_start: false,
            start_minimized: false,
            check_updates: true,
            update_channel: UpdateChannel::Stable,

            accent_color: AccentColor {
                id: "zorin-blue".to_string(),
                name: "Azul Zorin".to_string(),
                hex: "#0078d4".to_string(),
                glow: "rgba(56, 189, 248, 0.55)".to_string(),
            },
            night_light: NightLightConfig {
                enabled: false,
                schedule: NightLightSchedule::SunsetToSunrise,
                temperature: 3500,
                intensity: 0.5,
            },
            desktop_brightness: 100,
            animations_enabled: true,
            transparency_enabled: true,
            blur_enabled: true,
            corner_radius: 14,

            dock_position: DockPosition::Bottom,
            dock_size: 48,
            dock_autohide: false,
            dock_magnification: true,
            dock_magnification_size: 64,

            snap_enabled: true,
            snap_layouts_enabled: true,
            auto_maximize: false,
            double_click_titlebar: TitlebarAction::Maximize,

            terminal: TerminalConfig::default(),

            ssh_hosts: Vec::new(),

            browser: BrowserConfig::default(),

            file_manager: FileManagerConfig::default(),

            sysmon: SysMonConfig::default(),

            telemetry_enabled: false,
            crash_reporting: false,

            custom_css: None,
            developer_mode: false,
            experimental_features: false,
        }
    }
}

impl Default for TerminalConfig {
    fn default() -> Self {
        #[cfg(target_os = "windows")]
        let default_shell = if std::path::Path::new(r"C:\Windows\System32\wsl.exe").exists() {
            "wsl.exe".to_string()
        } else {
            "powershell.exe".to_string()
        };
        #[cfg(not(target_os = "windows"))]
        let default_shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());

        Self {
            default_shell,
            font_family: "JetBrains Mono".to_string(),
            font_size: 13,
            font_ligatures: true,
            cursor_style: CursorStyle::Block,
            cursor_blink: true,
            scrollback_lines: 10000,
            bell_style: BellStyle::Visual,
            theme: TerminalTheme::Dark,
            working_directory: Self::default_working_dir(),
            env_vars: HashMap::new(),
            keybindings: HashMap::new(),
        }
    }
}

impl TerminalConfig {
    fn default_working_dir() -> String {
        #[cfg(target_os = "windows")]
        {
            std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\".to_string())
        }
        #[cfg(not(target_os = "windows"))]
        {
            std::env::var("HOME").unwrap_or_else(|_| "/".to_string())
        }
    }
}

impl Default for BrowserConfig {
    fn default() -> Self {
        Self {
            homepage: "https://www.google.com".to_string(),
            search_engine: "https://www.google.com/search?q={query}".to_string(),
            default_download_dir: Self::default_download_dir(),
            block_popups: true,
            block_third_party_cookies: true,
            enable_javascript: true,
            enable_webgl: true,
            hardware_acceleration: true,
            user_agent: None,
            custom_headers: HashMap::new(),
            privacy_mode: false,
            clear_on_exit: ClearOnExitConfig::default(),
        }
    }
}

impl BrowserConfig {
    fn default_download_dir() -> String {
        #[cfg(target_os = "windows")]
        {
            format!(
                "{}\\Downloads",
                std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\".to_string())
            )
        }
        #[cfg(not(target_os = "windows"))]
        {
            format!("{}/Downloads", std::env::var("HOME").unwrap_or_else(|_| "/".to_string()))
        }
    }
}

impl Default for ClearOnExitConfig {
    fn default() -> Self {
        Self {
            history: false,
            cookies: false,
            cache: true,
            downloads: false,
            form_data: false,
            passwords: false,
            site_data: false,
        }
    }
}

impl Default for FileManagerConfig {
    fn default() -> Self {
        Self {
            default_view: ViewMode::Icons,
            show_hidden_files: false,
            show_file_extensions: true,
            single_click: false,
            preview_pane: false,
            details_pane: false,
            sort_by: SortBy::Name,
            sort_order: SortOrder::Ascending,
            column_widths: HashMap::new(),
            quick_access: Vec::new(),
            excluded_patterns: vec![
                "*.tmp".to_string(),
                "*.log".to_string(),
                ".git".to_string(),
                "node_modules".to_string(),
                "__pycache__".to_string(),
                "target".to_string(),
                ".DS_Store".to_string(),
                "Thumbs.db".to_string(),
            ],
        }
    }
}

impl Default for SysMonConfig {
    fn default() -> Self {
        Self {
            refresh_interval_ms: 1000,
            show_in_tray: true,
            tray_show_cpu: true,
            tray_show_memory: true,
            tray_show_network: false,
            tray_show_disk: false,
            alert_cpu_threshold: 90.0,
            alert_memory_threshold: 90.0,
            alert_disk_threshold: 90.0,
            alert_temperature_threshold: 85.0,
            history_duration_hours: 24,
        }
    }
}

impl AppConfig {
    const STORE_KEY: &'static str = "mks-settings";

    pub async fn load() -> Result<Self> {
        Ok(Self::default())
    }

    pub async fn save(&self, app: &AppHandle) -> Result<()> {
        let store = app.store(Self::STORE_KEY)?;
        store.set("config", serde_json::to_value(self)?);
        store.save()?;
        Ok(())
    }

    pub async fn load_from_store(app: &AppHandle) -> Result<Self> {
        let store = app.store(Self::STORE_KEY)?;
        if let Some(value) = store.get("config") {
            Ok(serde_json::from_value(value.clone())?)
        } else {
            Ok(Self::default())
        }
    }

    /// Genera las variables CSS del acento para inyectar en el frontend.
    pub fn get_accent_css_vars(&self) -> String {
        format!(
            "--accent: {}; --accent-soft: {}36; --accent-glow: {};",
            self.accent_color.hex, self.accent_color.hex, self.accent_color.glow
        )
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// PRESET CONFIGURATIONS
// ─────────────────────────────────────────────────────────────────────────────

pub fn get_accent_presets() -> Vec<AccentColor> {
    vec![
        AccentColor {
            id: "zorin-blue".to_string(),
            name: "Azul Zorin".to_string(),
            hex: "#0078d4".to_string(),
            glow: "rgba(56, 189, 248, 0.55)".to_string(),
        },
        AccentColor {
            id: "zorin-teal".to_string(),
            name: "Teal Zorin".to_string(),
            hex: "#0d9488".to_string(),
            glow: "rgba(45, 212, 191, 0.55)".to_string(),
        },
        AccentColor {
            id: "fluent-violet".to_string(),
            name: "Violeta Fluent".to_string(),
            hex: "#7c3aed".to_string(),
            glow: "rgba(196, 181, 253, 0.55)".to_string(),
        },
        AccentColor {
            id: "amber-warm".to_string(),
            name: "Ámbar".to_string(),
            hex: "#d97706".to_string(),
            glow: "rgba(251, 191, 36, 0.55)".to_string(),
        },
        AccentColor {
            id: "emerald".to_string(),
            name: "Esmeralda".to_string(),
            hex: "#10b981".to_string(),
            glow: "rgba(16, 185, 129, 0.55)".to_string(),
        },
        AccentColor {
            id: "rose".to_string(),
            name: "Rosa".to_string(),
            hex: "#e11d48".to_string(),
            glow: "rgba(225, 29, 72, 0.55)".to_string(),
        },
        AccentColor {
            id: "indigo".to_string(),
            name: "Índigo".to_string(),
            hex: "#4f46e5".to_string(),
            glow: "rgba(79, 70, 229, 0.55)".to_string(),
        },
        AccentColor {
            id: "orange".to_string(),
            name: "Naranja".to_string(),
            hex: "#ea580c".to_string(),
            glow: "rgba(234, 88, 12, 0.55)".to_string(),
        },
    ]
}

pub fn get_terminal_themes() -> Vec<TerminalThemeConfig> {
    vec![
        TerminalThemeConfig {
            name: "Dark".to_string(),
            background: "#070b14".to_string(),
            foreground: "#e2e8f0".to_string(),
            cursor: "#38bdf8".to_string(),
            selection: "rgba(56, 189, 248, 0.3)".to_string(),
            black: "#0f172a".to_string(),
            red: "#ef4444".to_string(),
            green: "#22c55e".to_string(),
            yellow: "#eab308".to_string(),
            blue: "#3b82f6".to_string(),
            magenta: "#a855f7".to_string(),
            cyan: "#06b6d4".to_string(),
            white: "#f1f5f9".to_string(),
            bright_black: "#475569".to_string(),
            bright_red: "#f87171".to_string(),
            bright_green: "#4ade80".to_string(),
            bright_yellow: "#facc15".to_string(),
            bright_blue: "#60a5fa".to_string(),
            bright_magenta: "#c084fc".to_string(),
            bright_cyan: "#22d3ee".to_string(),
            bright_white: "#ffffff".to_string(),
        },
        TerminalThemeConfig {
            name: "Solarized Dark".to_string(),
            background: "#002b36".to_string(),
            foreground: "#839496".to_string(),
            cursor: "#268bd2".to_string(),
            selection: "rgba(38, 139, 210, 0.3)".to_string(),
            black: "#073642".to_string(),
            red: "#dc322f".to_string(),
            green: "#859900".to_string(),
            yellow: "#b58900".to_string(),
            blue: "#268bd2".to_string(),
            magenta: "#d33682".to_string(),
            cyan: "#2aa198".to_string(),
            white: "#eee8d5".to_string(),
            bright_black: "#002b36".to_string(),
            bright_red: "#cb4b16".to_string(),
            bright_green: "#586e75".to_string(),
            bright_yellow: "#657b83".to_string(),
            bright_blue: "#839496".to_string(),
            bright_magenta: "#6c71c4".to_string(),
            bright_cyan: "#93a1a1".to_string(),
            bright_white: "#fdf6e3".to_string(),
        },
        TerminalThemeConfig {
            name: "Dracula".to_string(),
            background: "#282a36".to_string(),
            foreground: "#f8f8f2".to_string(),
            cursor: "#bd93f9".to_string(),
            selection: "rgba(189, 147, 249, 0.3)".to_string(),
            black: "#21222c".to_string(),
            red: "#ff5555".to_string(),
            green: "#50fa7b".to_string(),
            yellow: "#f1fa8c".to_string(),
            blue: "#bd93f9".to_string(),
            magenta: "#ff79c6".to_string(),
            cyan: "#8be9fd".to_string(),
            white: "#f8f8f2".to_string(),
            bright_black: "#6272a4".to_string(),
            bright_red: "#ff6e6e".to_string(),
            bright_green: "#69ff94".to_string(),
            bright_yellow: "#ffffa5".to_string(),
            bright_blue: "#d6acff".to_string(),
            bright_magenta: "#ff92df".to_string(),
            bright_cyan: "#a4ffff".to_string(),
            bright_white: "#ffffff".to_string(),
        },
        TerminalThemeConfig {
            name: "Nord".to_string(),
            background: "#2e3440".to_string(),
            foreground: "#d8dee9".to_string(),
            cursor: "#88c0d0".to_string(),
            selection: "rgba(136, 192, 208, 0.3)".to_string(),
            black: "#3b4252".to_string(),
            red: "#bf616a".to_string(),
            green: "#a3be8c".to_string(),
            yellow: "#ebcb8b".to_string(),
            blue: "#81a1c1".to_string(),
            magenta: "#b48ead".to_string(),
            cyan: "#88c0d0".to_string(),
            white: "#e5e9f0".to_string(),
            bright_black: "#4c566a".to_string(),
            bright_red: "#bf616a".to_string(),
            bright_green: "#a3be8c".to_string(),
            bright_yellow: "#ebcb8b".to_string(),
            bright_blue: "#81a1c1".to_string(),
            bright_magenta: "#b48ead".to_string(),
            bright_cyan: "#88c0d0".to_string(),
            bright_white: "#eceff4".to_string(),
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalThemeConfig {
    pub name: String,
    pub background: String,
    pub foreground: String,
    pub cursor: String,
    pub selection: String,
    pub black: String,
    pub red: String,
    pub green: String,
    pub yellow: String,
    pub blue: String,
    pub magenta: String,
    pub cyan: String,
    pub white: String,
    pub bright_black: String,
    pub bright_red: String,
    pub bright_green: String,
    pub bright_yellow: String,
    pub bright_blue: String,
    pub bright_magenta: String,
    pub bright_cyan: String,
    pub bright_white: String,
}
