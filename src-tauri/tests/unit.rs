//! Tests unitarios del backend Rust de MKS Ultimate WebOS.
//!
//! Ejecutar con: cargo test --manifest-path src-tauri/Cargo.toml

use mks_ultimate_webos::config::{get_accent_presets, get_terminal_themes, AppConfig, Theme};
use mks_ultimate_webos::scanner::ToolCategory;
use mks_ultimate_webos::terminal::{default_cwd, default_shell};

#[cfg(test)]
mod config_tests {
    use super::*;

    #[test]
    fn default_config_has_expected_values() {
        let cfg = AppConfig::default();
        assert_eq!(cfg.theme, Theme::System);
        assert_eq!(cfg.brightness, 100);
        assert_eq!(cfg.corner_radius, 14);
        assert_eq!(cfg.dock_position, mks_ultimate_webos::config::DockPosition::Bottom);
        assert!(cfg.snap_enabled);
        assert!(!cfg.telemetry_enabled, "telemetry debe estar apagada por defecto");
    }

    #[test]
    fn config_roundtrips_through_json() {
        let cfg = AppConfig::default();
        let json = serde_json::to_string(&cfg).expect("serializar");
        let restored: AppConfig = serde_json::from_str(&json).expect("deserializar");

        assert_eq!(restored.brightness, cfg.brightness);
        assert_eq!(restored.accent.hex, cfg.accent.hex);
        assert_eq!(restored.theme, cfg.theme);
    }

    #[test]
    fn accent_css_vars_are_well_formed() {
        let cfg = AppConfig::default();
        let vars = cfg.get_accent_css_vars();

        assert!(vars.contains("--accent:"));
        assert!(vars.contains("--accent-soft:"));
        assert!(vars.contains("--accent-glow:"));
        assert!(vars.contains(&cfg.accent.hex));
    }

    #[test]
    fn accent_presets_have_unique_ids() {
        let presets = get_accent_presets();
        assert!(presets.len() >= 8, "debe haber al menos 8 acentos");

        let mut ids: Vec<_> = presets.iter().map(|a| a.id.clone()).collect();
        ids.sort();
        let count = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), count, "los IDs de acento deben ser únicos");
    }

    #[test]
    fn accent_presets_have_valid_hex_colors() {
        for preset in get_accent_presets() {
            assert!(
                preset.hex.starts_with('#') && preset.hex.len() == 7,
                "hex inválido: {}",
                preset.hex
            );
            assert!(
                preset.hex.chars().skip(1).all(|c| c.is_ascii_hexdigit()),
                "hex con caracteres no válidos: {}",
                preset.hex
            );
        }
    }

    #[test]
    fn terminal_themes_are_complete() {
        let themes = get_terminal_themes();
        assert!(themes.len() >= 4);

        for theme in themes {
            assert!(!theme.background.is_empty());
            assert!(!theme.foreground.is_empty());
            assert!(theme.background.starts_with('#'));
            assert!(theme.foreground.starts_with('#'));
        }
    }
}

#[cfg(test)]
mod terminal_tests {
    use super::*;

    #[test]
    fn default_shell_is_non_empty() {
        let shell = default_shell();
        assert!(!shell.is_empty(), "el shell por defecto no puede estar vacío");
    }

    #[test]
    fn default_cwd_is_absolute() {
        let cwd = default_cwd();
        assert!(
            cwd.starts_with('/') || (cfg!(windows) && cwd.len() > 2 && cwd.contains(':')),
            "el cwd debe ser absoluto: {}",
            cwd
        );
    }
}

#[cfg(test)]
mod scanner_tests {
    use super::*;

    #[test]
    fn tool_category_serializes_to_snake_case() {
        let json = serde_json::to_string(&ToolCategory::VersionControl).unwrap();
        assert_eq!(json, "\"version_control\"");
    }

    #[test]
    fn tool_category_has_stable_representation() {
        assert_eq!(
            serde_json::to_string(&ToolCategory::BuildTool).unwrap(),
            "\"build_tool\""
        );
        assert_eq!(
            serde_json::to_string(&ToolCategory::PackageManager).unwrap(),
            "\"package_manager\""
        );
    }
}

#[cfg(test)]
mod filesystem_tests {
    use mks_ultimate_webos::filesystem::list_drives;

    #[test]
    fn list_drives_returns_at_least_root() {
        let drives = list_drives();
        assert!(!drives.is_empty(), "debe haber al menos una unidad");
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_drives_are_letter_prefixed() {
        for drive in list_drives() {
            assert!(
                drive.len() >= 2 && drive.as_bytes()[1] == b':',
                "drive inválido: {}",
                drive
            );
        }
    }
}
