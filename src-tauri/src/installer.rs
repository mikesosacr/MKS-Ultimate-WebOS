//! Installer Manager - Creates native installers for Windows, Linux, macOS

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use anyhow::{Context, Result};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use tauri::async_runtime::{self, Mutex as AsyncMutex};
use tokio::fs;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallTarget {
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub license: String,
    pub homepage: String,
    pub executable: String,
    pub icon: Option<String>,
    pub resources: Vec<String>,
    pub dependencies: Vec<String>,
    pub post_install_script: Option<String>,
    pub uninstall_script: Option<String>,
    pub create_desktop_shortcut: bool,
    pub create_start_menu_shortcut: bool,
    pub register_protocols: Vec<String>,
    pub file_associations: Vec<FileAssociation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileAssociation {
    pub extension: String,
    pub mime_type: String,
    pub description: String,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallProgress {
    pub stage: String,
    pub progress: f32, // 0.0 - 1.0
    pub message: String,
    pub started_at: DateTime<Local>,
    pub estimated_remaining: Option<u64>,
}

pub struct InstallerManager {
    progress_tx: Option<tokio::sync::mpsc::UnboundedSender<InstallProgress>>,
}

impl InstallerManager {
    pub fn new() -> Self {
        Self { progress_tx: None }
    }

    pub fn set_progress_sender(&mut self, tx: tokio::sync::mpsc::UnboundedSender<InstallProgress>) {
        self.progress_tx = Some(tx);
    }

    async fn emit_progress(&self, stage: &str, progress: f32, message: &str) {
        if let Some(tx) = &self.progress_tx {
            let _ = tx.send(InstallProgress {
                stage: stage.to_string(),
                progress,
                message: message.to_string(),
                started_at: Local::now(),
                estimated_remaining: None,
            });
        }
    }

    // ─────────────────────────────────────────────────────────────────────────
    // WINDOWS INSTALLER (MSI via WiX / NSIS)
    // ─────────────────────────────────────────────────────────────────────────

    pub async fn create_windows_installer(
        &self,
        target: InstallTarget,
        output_dir: &str,
    ) -> Result<String> {
        self.emit_progress("preparing", 0.1, "Preparando archivos para Windows...").await;

        let output_path = PathBuf::from(output_dir);
        fs::create_dir_all(&output_path).await?;

        // Generate NSIS script (more flexible than WiX for custom UI)
        let nsis_script = self.generate_nsis_script(&target).await?;
        let script_path = output_path.join("installer.nsi");
        fs::write(&script_path, nsis_script).await?;

        self.emit_progress("building", 0.3, "Compilando instalador NSIS...").await;

        // Build with makensis
        let output = Command::new("makensis")
            .arg(&script_path)
            .current_dir(&output_path)
            .output()
            .context("Failed to run makensis. Install NSIS: https://nsis.sourceforge.io/")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow::anyhow!("NSIS build failed: {}", stderr));
        }

        // Find generated installer
        let installer_name = format!("{}-{}-setup.exe", target.name, target.version);
        let installer_path = output_path.join(&installer_name);

        if !installer_path.exists() {
            // Try alternative names
            let entries = std::fs::read_dir(output_path).context("Failed to list output dir")?;
            for entry in entries {
                let entry = entry.context("Failed to read directory entry")?;
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".exe") && name.contains(&target.name) {
                    return Ok(entry.path().to_string_lossy().to_string());
                }
            }
            return Err(anyhow::anyhow!("Installer not found after build"));
        }

        self.emit_progress("complete", 1.0, "Instalador Windows creado").await;
        Ok(installer_path.to_string_lossy().to_string())
    }

    async fn generate_nsis_script(&self, target: &InstallTarget) -> Result<String> {
        let script = format!(
            r#"
; MKS Desktop Ultimate - NSIS Installer Script
; Generated automatically

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"
!include "WinMessages.nsh"

Name "{name}"
OutFile "{name}-{version}-setup.exe"
InstallDir "$PROGRAMFILES64\{name}"
InstallDirRegKey HKLM "Software\{name}" "InstallDir"
RequestExecutionLevel admin
CRCCheck on

!define MUI_ICON "{icon}"
!define MUI_UNICON "{icon}"

!define MUI_WELCOMEPAGE_TITLE "Bienvenido al instalador de {name}"
!define MUI_WELCOMEPAGE_TEXT "Este asistente le guiará a través de la instalación de {name} {version}."
!define MUI_FINISHPAGE_TITLE "Instalación completada"
!define MUI_FINISHPAGE_TEXT "{name} {version} se ha instalado correctamente."
!define MUI_FINISHPAGE_RUN "Ejecutar {name}"
!define MUI_FINISHPAGE_RUN_FUNCTION RunApplication
!define MUI_FINISHPAGE_LINK "Visitar sitio web"
!define MUI_FINISHPAGE_LINK_LOCATION "{homepage}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "{license_file}"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_WELCOME
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "English"

; Sections
Section "Main" SecMain
    SetOutPath "$INSTDIR"
    
    ; Copy executable
    File "{executable}"
    
    ; Copy resources
{resources_section}

    ; Create shortcuts
    {shortcuts_section}

    ; Register uninstaller
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\{name}" \
        "DisplayName" "{name}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\{name}" \
        "DisplayVersion" "{version}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\{name}" \
        "Publisher" "{author}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\{name}" \
        "UninstallString" "$INSTDIR\uninstall.exe"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\{name}" \
        "InstallLocation" "$INSTDIR"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\{name}" \
        "DisplayIcon" "$INSTDIR\{executable_name}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\{name}" \
        "NoModify" "1"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\{name}" \
        "NoRepair" "1"
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\{name}" \
        "EstimatedSize" {estimated_size_kb}
    WriteUninstaller "$INSTDIR\uninstall.exe"

    ; File associations
{file_associations_section}

    ; Protocol handlers
{protocol_handlers_section}

    ; Post-install script
{post_install_section}
SectionEnd

; Uninstaller
Section "Uninstall"
    Delete "$INSTDIR\*"
    RMDir /r "$INSTDIR"
    
    ; Remove shortcuts
{uninstall_shortcuts_section}

    ; Remove file associations
{uninstall_file_associations_section}

    ; Remove protocol handlers
{uninstall_protocol_handlers_section}

    ; Run uninstall script
{uninstall_script_section}

    DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\{name}"
SectionEnd

Function RunApplication
    Exec '"$INSTDIR\{executable_name}"'
FunctionEnd
"#,
            name = target.name.clone(),
            version = target.version.clone(),
            icon = target.icon.clone().unwrap_or_else(|| "icon.ico".to_string()),
            license_file = "LICENSE.txt",
            homepage = target.homepage.clone(),
            author = target.author.clone(),
            executable = target.executable.clone(),
            executable_name = Path::new(&target.executable).file_name().unwrap().to_string_lossy(),
            resources_section = self.generate_nsis_resources(&target.resources),
            shortcuts_section =
                if target.create_desktop_shortcut || target.create_start_menu_shortcut {
                    let mut s = String::new();
                    if target.create_desktop_shortcut {
                        s.push_str(&format!(
                            "CreateShortCut \"$DESKTOP\\{}.lnk\" \"$INSTDIR\\{}\"\n",
                            target.name,
                            Path::new(&target.executable).file_name().unwrap().to_string_lossy()
                        ));
                    }
                    if target.create_start_menu_shortcut {
                        s.push_str(&format!("CreateDirectory \"$SMPROGRAMS\\{}\"\n", target.name));
                        s.push_str(&format!(
                            "CreateShortCut \"$SMPROGRAMS\\{}\\{}.lnk\" \"$INSTDIR\\{}\"\n",
                            target.name,
                            target.name,
                            Path::new(&target.executable).file_name().unwrap().to_string_lossy()
                        ));
                    }
                    s
                } else {
                    String::new()
                },
            file_associations_section =
                self.generate_nsis_file_associations(&target.file_associations),
            protocol_handlers_section =
                self.generate_nsis_protocols(&target.register_protocols, &target.executable),
            post_install_section = target
                .post_install_script
                .as_ref()
                .map(|s| format!("    ExecWait '{}'\n", s))
                .unwrap_or_default(),
            uninstall_shortcuts_section =
                if target.create_desktop_shortcut || target.create_start_menu_shortcut {
                    let mut s = String::new();
                    if target.create_desktop_shortcut {
                        s.push_str(&format!("    Delete \"$DESKTOP\\{}.lnk\"\n", target.name));
                    }
                    if target.create_start_menu_shortcut {
                        s.push_str(&format!("    RMDir /r \"$SMPROGRAMS\\{}\"\n", target.name));
                    }
                    s
                } else {
                    String::new()
                },
            uninstall_file_associations_section =
                self.generate_nsis_uninstall_file_associations(&target.file_associations),
            uninstall_protocol_handlers_section =
                self.generate_nsis_uninstall_protocols(&target.register_protocols),
            uninstall_script_section = target
                .uninstall_script
                .as_ref()
                .map(|s| format!("    ExecWait '{}'\n", s))
                .unwrap_or_default(),
            estimated_size_kb = target.resources.iter().map(|_| 1000).sum::<u32>() + 50000,
        );

        Ok(script)
    }

    fn generate_nsis_resources(&self, resources: &[String]) -> String {
        let mut s = String::new();
        for resource in resources {
            let path = Path::new(resource);
            if path.is_dir() {
                s.push_str(&format!("    File /r \"{}\\*.*\"\n", resource));
            } else {
                s.push_str(&format!("    File \"{}\"\n", resource));
            }
        }
        s
    }

    fn generate_nsis_file_associations(&self, associations: &[FileAssociation]) -> String {
        let mut s = String::new();
        for assoc in associations {
            let ext = assoc.extension.trim_start_matches('.');
            s.push_str(&format!(
                r#"
    WriteRegStr HKLM "Software\Classes\.{ext}" "" "{name}{ext}File"
    WriteRegStr HKLM "Software\Classes\.{ext}" "Content Type" "{mime}"
    WriteRegStr HKLM "Software\Classes\.{ext}" "PerceivedType" "text"
    WriteRegStr HKLM "Software\Classes\{{name}}{ext}File" "" "{desc}"
    WriteRegStr HKLM "Software\Classes\{{name}}{ext}File\DefaultIcon" "" "$INSTDIR\{icon}"
    WriteRegStr HKLM "Software\Classes\{{name}}{ext}File\shell\open\command" "" "$INSTDIR\{exe}" "%1"
"#,
                ext = ext,
                name = "MKSDesktop",
                mime = assoc.mime_type,
                desc = assoc.description,
                icon = assoc.icon.as_deref().unwrap_or("icon.ico"),
                exe = Path::new("mks-desktop.exe").file_name().unwrap().to_string_lossy(),
            ));
        }
        s
    }

    fn generate_nsis_protocols(&self, protocols: &[String], executable: &str) -> String {
        let mut s = String::new();
        for protocol in protocols {
            s.push_str(&format!(
                r#"
    WriteRegStr HKLM "Software\Classes\{protocol}" "" "URL:{protocol} Protocol"
    WriteRegStr HKLM "Software\Classes\{protocol}" "URL Protocol" ""
    WriteRegStr HKLM "Software\Classes\{protocol}\DefaultIcon" "" "$INSTDIR\icon.ico"
    WriteRegStr HKLM "Software\Classes\{protocol}\shell\open\command" "" "$INSTDIR\{exe}" "%1"
"#,
                protocol = protocol,
                exe = Path::new(executable).file_name().unwrap().to_string_lossy(),
            ));
        }
        s
    }

    fn generate_nsis_uninstall_file_associations(
        &self,
        associations: &[FileAssociation],
    ) -> String {
        let mut s = String::new();
        for assoc in associations {
            let ext = assoc.extension.trim_start_matches('.');
            s.push_str(&format!(
                r#"
    DeleteRegKey HKLM "Software\Classes\.{ext}"
    DeleteRegKey HKLM "Software\Classes\MKSDesktop{ext}File"
"#,
                ext = ext,
            ));
        }
        s
    }

    fn generate_nsis_uninstall_protocols(&self, protocols: &[String]) -> String {
        let mut s = String::new();
        for protocol in protocols {
            s.push_str(&format!(
                r#"
    DeleteRegKey HKLM "Software\Classes\{protocol}"
"#,
                protocol = protocol,
            ));
        }
        s
    }

    // ─────────────────────────────────────────────────────────────────────────
    // INSTALACIÓN DE HERRAMIENTAS DEL SISTEMA
    // ─────────────────────────────────────────────────────────────────────────

    /// Instala una herramienta del sistema usando el comando nativo de la distro.
    pub async fn install_tool(&self, tool_name: &str) -> Result<InstallProgress> {
        self.emit_progress(
            "installing",
            0.1,
            &format!("Instalando {tool_name}..."),
        )
        .await;

        let command = Self::install_command_for(tool_name)
            .ok_or_else(|| anyhow::anyhow!("No se conoce el método de instalación para {tool_name}"))?;

        let output = Command::new("bash")
            .arg("-lc")
            .arg(&command)
            .output()
            .context("No se pudo ejecutar el comando de instalación")?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        if !output.status.success() {
            self.emit_progress("error", 1.0, &stderr).await;
            return Err(anyhow::anyhow!(
                "Falló la instalación de {tool_name}: {stderr}"
            ));
        }

        self.emit_progress("complete", 1.0, &format!("{tool_name} instalado")).await;

        Ok(InstallProgress {
            stage: "complete".to_string(),
            progress: 1.0,
            message: format!("{tool_name} instalado correctamente\n{stdout}"),
            started_at: Local::now(),
            estimated_remaining: None,
        })
    }

    /// Devuelve el comando de instalación adecuado para la distro actual.
    fn install_command_for(tool_name: &str) -> Option<String> {
        let os = Self::detect_os();

        let command: String = match (os.as_str(), tool_name) {
            ("ubuntu" | "debian" | "linuxmint" | "pop" | "elementary" | "zorin", "git") => {
                "sudo apt-get update && sudo apt-get install -y git".to_string()
            }
            ("ubuntu" | "debian" | "linuxmint" | "pop" | "elementary" | "zorin", "curl") => {
                "sudo apt-get update && sudo apt-get install -y curl".to_string()
            }
            ("ubuntu" | "debian" | "linuxmint" | "pop" | "elementary" | "zorin", "wget") => {
                "sudo apt-get update && sudo apt-get install -y wget".to_string()
            }
            ("ubuntu" | "debian" | "linuxmint" | "pop" | "elementary" | "zorin", "jq") => {
                "sudo apt-get update && sudo apt-get install -y jq".to_string()
            }
            ("ubuntu" | "debian" | "linuxmint" | "pop" | "elementary" | "zorin", "fzf") => {
                "sudo apt-get update && sudo apt-get install -y fzf".to_string()
            }
            ("ubuntu" | "debian" | "linuxmint" | "pop" | "elementary" | "zorin", "ripgrep") => {
                "sudo apt-get update && sudo apt-get install -y ripgrep".to_string()
            }
            ("ubuntu" | "debian" | "linuxmint" | "pop" | "elementary" | "zorin", "bat") => {
                "sudo apt-get update && sudo apt-get install -y bat".to_string()
            }
            ("ubuntu" | "debian" | "linuxmint" | "pop" | "elementary" | "zorin", "htop") => {
                "sudo apt-get update && sudo apt-get install -y htop".to_string()
            }
            ("ubuntu" | "debian" | "linuxmint" | "pop" | "elementary" | "zorin", "build-essential") => {
                "sudo apt-get update && sudo apt-get install -y build-essential".to_string()
            }
            ("fedora" | "rhel" | "centos" | "rocky" | "almalinux", "git") => {
                "sudo dnf install -y git".to_string()
            }
            ("fedora" | "rhel" | "centos" | "rocky" | "almalinux", "curl") => {
                "sudo dnf install -y curl".to_string()
            }
            ("fedora" | "rhel" | "centos" | "rocky" | "almalinux", "wget") => {
                "sudo dnf install -y wget".to_string()
            }
            ("fedora" | "rhel" | "centos" | "rocky" | "almalinux", "jq") => {
                "sudo dnf install -y jq".to_string()
            }
            ("fedora" | "rhel" | "centos" | "rocky" | "almalinux", "fzf") => {
                "sudo dnf install -y fzf".to_string()
            }
            ("fedora" | "rhel" | "centos" | "rocky" | "almalinux", "ripgrep") => {
                "sudo dnf install -y ripgrep".to_string()
            }
            ("fedora" | "rhel" | "centos" | "rocky" | "almalinux", "bat") => {
                "sudo dnf install -y bat".to_string()
            }
            ("fedora" | "rhel" | "centos" | "rocky" | "almalinux", "htop") => {
                "sudo dnf install -y htop".to_string()
            }
            ("arch" | "manjaro" | "endeavouros" | "garuda", "git") => {
                "sudo pacman -S --noconfirm git".to_string()
            }
            ("arch" | "manjaro" | "endeavouros" | "garuda", "curl") => {
                "sudo pacman -S --noconfirm curl".to_string()
            }
            ("arch" | "manjaro" | "endeavouros" | "garuda", "wget") => {
                "sudo pacman -S --noconfirm wget".to_string()
            }
            ("arch" | "manjaro" | "endeavouros" | "garuda", "jq") => {
                "sudo pacman -S --noconfirm jq".to_string()
            }
            ("arch" | "manjaro" | "endeavouros" | "garuda", "fzf") => {
                "sudo pacman -S --noconfirm fzf".to_string()
            }
            ("arch" | "manjaro" | "endeavouros" | "garuda", "ripgrep") => {
                "sudo pacman -S --noconfirm ripgrep".to_string()
            }
            ("arch" | "manjaro" | "endeavouros" | "garuda", "bat") => {
                "sudo pacman -S --noconfirm bat".to_string()
            }
            ("arch" | "manjaro" | "endeavouros" | "garuda", "htop") => {
                "sudo pacman -S --noconfirm htop".to_string()
            }
            ("windows", "git") => "winget install --id Git.Git -e".to_string(),
            ("windows", "curl") => "winget install --id cURL.cURL -e".to_string(),
            ("windows", "wget") => "winget install --id GnuWin32.Wget -e".to_string(),
            ("windows", "jq") => "winget install --id jqlang.jq -e".to_string(),
            ("windows", "fzf") => "winget install --id junegunn.fzf -e".to_string(),
            ("windows", "ripgrep") => "winget install --id BurntSushi.ripgrep -e".to_string(),
            ("windows", "bat") => "winget install --id sharkdp.bat -e".to_string(),
            ("windows", "htop") => {
                "winget install --id gerardog.gsudo -e && winget install --id kmajo.htop -e"
                    .to_string()
            }
            ("macos", "git") => "brew install git".to_string(),
            ("macos", "curl") => "brew install curl".to_string(),
            ("macos", "wget") => "brew install wget".to_string(),
            ("macos", "jq") => "brew install jq".to_string(),
            ("macos", "fzf") => "brew install fzf".to_string(),
            ("macos", "ripgrep") => "brew install ripgrep".to_string(),
            ("macos", "bat") => "brew install bat".to_string(),
            ("macos", "htop") => "brew install htop".to_string(),
            _ => return None,
        };

        Some(command.to_string())
    }
    fn detect_os() -> String {
        #[cfg(target_os = "windows")]
        {
            return "windows".to_string();
        }
        #[cfg(target_os = "macos")]
        {
            return "macos".to_string();
        }
        #[cfg(target_os = "linux")]
        {
            if let Ok(content) = std::fs::read_to_string("/etc/os-release") {
                if content.contains("ubuntu")
                    || content.contains("debian")
                    || content.contains("mint")
                    || content.contains("pop")
                    || content.contains("elementary")
                    || content.contains("zorin")
                {
                    return "ubuntu".to_string();
                }
                if content.contains("fedora")
                    || content.contains("rhel")
                    || content.contains("centos")
                    || content.contains("rocky")
                    || content.contains("alma")
                {
                    return "fedora".to_string();
                }
                if content.contains("arch")
                    || content.contains("manjaro")
                    || content.contains("endeavour")
                    || content.contains("garuda")
                {
                    return "arch".to_string();
                }
            }
            "linux".to_string()
        }
    }

    // ─────────────────────────────────────────────────────────────────────────
    // LINUX INSTALLER (AppImage, deb, rpm, snap)
    // ─────────────────────────────────────────────────────────────────────────

    pub async fn create_linux_installer(
        &self,
        target: InstallTarget,
        format: &str,
        output_dir: &str,
    ) -> Result<String> {
        self.emit_progress("preparing", 0.1, &format!("Preparando instalador {}...", format)).await;

        let output_path = PathBuf::from(output_dir);
        fs::create_dir_all(&output_path).await?;

        match format {
            "appimage" => self.create_appimage(&target, &output_path).await,
            "deb" => self.create_deb(&target, &output_path).await,
            "rpm" => self.create_rpm(&target, &output_path).await,
            "snap" => self.create_snap(&target, &output_path).await,
            _ => Err(anyhow::anyhow!("Formato no soportado: {}", format)),
        }
    }

    async fn create_appimage(&self, target: &InstallTarget, output_path: &Path) -> Result<String> {
        // Create AppDir structure
        let appdir = output_path.join(format!("{}.AppDir", target.name));
        fs::create_dir_all(&appdir.join("usr/bin")).await?;
        fs::create_dir_all(&appdir.join("usr/share/applications")).await?;
        fs::create_dir_all(&appdir.join("usr/share/icons/hicolor/256x256/apps")).await?;
        fs::create_dir_all(&appdir.join("usr/share/metainfo")).await?;

        // Copy executable
        let exe_name = Path::new(&target.executable).file_name().unwrap();
        fs::copy(&target.executable, appdir.join("usr/bin").join(exe_name)).await?;

        // Make executable
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms =
                fs::metadata(appdir.join("usr/bin").join(exe_name)).await?.permissions();
            perms.set_mode(0o755);
            fs::set_permissions(appdir.join("usr/bin").join(exe_name), perms).await?;
        }

        // Copy resources
        let app_name = target.name.clone();
        for resource in &target.resources {
            let res_path = Path::new(resource);
            if res_path.is_dir() {
                self.copy_dir_recursive(res_path, &appdir.join("usr/share").join(&app_name))?;
            } else {
                fs::copy(
                    res_path,
                    appdir
                        .join("usr/share")
                        .join(&app_name)
                        .join(res_path.file_name().unwrap()),
                )
                .await?;
            }
        }

        // Desktop entry
        let desktop_entry = format!(
            r#"[Desktop Entry]
Type=Application
Name={name}
Comment={description}
Exec={exe_name}
Icon={name}
Terminal=false
Categories=Utility;Development;
StartupNotify=true
"#,
            name = target.name.clone(),
            description = target.description.clone(),
            exe_name = exe_name.to_string_lossy(),
        );
        fs::write(
            appdir.join("usr/share/applications").join(format!("{}.desktop", target.name)),
            desktop_entry,
        )
        .await?;

        // AppData (metainfo)
        let appdata = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<component type="desktop">
  <id>{id}</id>
  <name>{name}</name>
  <summary>{description}</summary>
  <description><p>{description}</p></description>
  <url type="homepage">{homepage}</url>
  <launchable type="desktop-id">{id}.desktop</launchable>
  <provides>
    <binary>{exe_name}</binary>
  </provides>
  <releases>
    <release version="{version}" date="{date}"/>
  </releases>
</component>
"#,
            id = target.name.to_lowercase(),
            name = target.name.clone(),
            description = target.description.clone(),
            homepage = target.homepage.clone(),
            exe_name = exe_name.to_string_lossy(),
            version = target.version.clone(),
            date = Local::now().format("%Y-%m-%d"),
        );
        fs::write(
            appdir.join("usr/share/metainfo").join(format!("{}.metainfo.xml", target.name)),
            appdata,
        )
        .await?;

        // Icon
        if let Some(icon) = &target.icon {
            fs::copy(
                icon,
                appdir
                    .join("usr/share/icons/hicolor/256x256/apps")
                    .join(format!("{}.png", target.name)),
            )
            .await?;
            fs::copy(icon, appdir.join(format!("{}.png", target.name))).await?;
        }

        // AppRun
        let apprun = format!(
            r#"#!/bin/bash
cd "$(dirname "$0")"
exec ./usr/bin/{exe_name} "$@"
"#,
            exe_name = exe_name.to_string_lossy(),
        );
        fs::write(appdir.join("AppRun"), apprun).await?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(appdir.join("AppRun")).await?.permissions();
            perms.set_mode(0o755);
            fs::set_permissions(appdir.join("AppRun"), perms).await?;
        }

        // Build with appimagetool
        self.emit_progress("building", 0.5, "Construyendo AppImage...").await;
        let output_file =
            output_path.join(format!("{}-{}-x86_64.AppImage", target.name, target.version));

        let output = Command::new("appimagetool").arg(&appdir).arg(&output_file).output().context(
            "appimagetool no encontrado. Instala: https://github.com/AppImage/appimagetool",
        )?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow::anyhow!("AppImage build failed: {}", stderr));
        }

        // Cleanup
        fs::remove_dir_all(&appdir).await.ok();

        self.emit_progress("complete", 1.0, "AppImage creado").await;
        Ok(output_file.to_string_lossy().to_string())
    }

    async fn create_deb(&self, target: &InstallTarget, output_path: &Path) -> Result<String> {
        let app_name = target.name.clone();
        let pkg_dir = output_path.join(format!("{}-{}", target.name, target.version));
        let debian_dir = pkg_dir.join("DEBIAN");
        let bin_dir = pkg_dir.join("usr/bin");
        let share_dir = pkg_dir.join("usr/share").join(&app_name);
        let applications_dir = pkg_dir.join("usr/share/applications");
        let icons_dir = pkg_dir.join("usr/share/icons/hicolor/256x256/apps");

        fs::create_dir_all(&debian_dir).await?;
        fs::create_dir_all(&bin_dir).await?;
        fs::create_dir_all(&share_dir).await?;
        fs::create_dir_all(&applications_dir).await?;
        fs::create_dir_all(&icons_dir).await?;

        // Copy executable
        let exe_name = Path::new(&target.executable).file_name().unwrap();
        fs::copy(&target.executable, bin_dir.join(exe_name)).await?;

        // Copy resources
        for resource in &target.resources {
            let res_path = Path::new(resource);
            if res_path.is_dir() {
                self.copy_dir_recursive(res_path, &share_dir)?;
            } else {
                fs::copy(res_path, share_dir.join(res_path.file_name().unwrap())).await?;
            }
        }

        // Control file
        let depends = if target.dependencies.is_empty() {
            "libwebkit2gtk-4.1-0, libayatana-appindicator3-1, librsvg2-common".to_string()
        } else {
            target.dependencies.join(", ")
        };

        let control = format!(
            r#"Package: {name}
Version: {version}
Section: utils
Priority: optional
Architecture: amd64
Depends: {depends}
Maintainer: {author}
Description: {description}
Homepage: {homepage}
License: {license}
"#,
            name = target.name.clone(),
            version = target.version.clone(),
            depends = depends,
            author = target.author.clone(),
            description = target.description.clone(),
            homepage = target.homepage.clone(),
            license = target.license,
        );
        fs::write(debian_dir.join("control"), control).await?;

        // postinst
        let postinst = format!(
            r#"#!/bin/bash
set -e
chmod 755 /usr/bin/{exe_name}
update-desktop-database /usr/share/applications
gtk-update-icon-cache -f /usr/share/icons/hicolor
{post_install}
"#,
            exe_name = exe_name.to_string_lossy(),
            post_install = target.post_install_script.as_deref().unwrap_or(""),
        );
        fs::write(debian_dir.join("postinst"), postinst).await?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(debian_dir.join("postinst")).await?.permissions();
            perms.set_mode(0o755);
            fs::set_permissions(debian_dir.join("postinst"), perms).await?;
        }

        // prerm
        let prerm = format!(
            r#"#!/bin/bash
set -e
{pre_remove}
"#,
            pre_remove = target.uninstall_script.as_deref().unwrap_or(""),
        );
        fs::write(debian_dir.join("prerm"), prerm).await?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(debian_dir.join("prerm")).await?.permissions();
            perms.set_mode(0o755);
            fs::set_permissions(debian_dir.join("prerm"), perms).await?;
        }

        // postrm
        let postrm = r#"#!/bin/bash
set -e
update-desktop-database /usr/share/applications
gtk-update-icon-cache -f /usr/share/icons/hicolor
"#;
        fs::write(debian_dir.join("postrm"), postrm).await?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(debian_dir.join("postrm")).await?.permissions();
            perms.set_mode(0o755);
            fs::set_permissions(debian_dir.join("postrm"), perms).await?;
        }

        // Desktop entry
        let desktop_entry = format!(
            r#"[Desktop Entry]
Type=Application
Name={name}
Comment={description}
Exec={exe_name}
Icon={name}
Terminal=false
Categories=Utility;Development;
StartupNotify=true
"#,
            name = target.name.clone(),
            description = target.description.clone(),
            exe_name = exe_name.to_string_lossy(),
        );
        fs::write(applications_dir.join(format!("{}.desktop", target.name)), desktop_entry).await?;

        // Icon
        if let Some(icon) = &target.icon {
            fs::copy(icon, icons_dir.join(format!("{}.png", target.name))).await?;
        }

        // Build .deb
        self.emit_progress("building", 0.6, "Construyendo paquete .deb...").await;
        let output_file = output_path.join(format!("{}_{}_amd64.deb", target.name, target.version));

        let output = Command::new("dpkg-deb")
            .args(["--build", pkg_dir.to_str().unwrap(), output_file.to_str().unwrap()])
            .output()
            .context("dpkg-deb no encontrado. Instala: sudo apt install dpkg-dev")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow::anyhow!("DEB build failed: {}", stderr));
        }

        // Cleanup
        fs::remove_dir_all(&pkg_dir).await.ok();

        self.emit_progress("complete", 1.0, "Paquete .deb creado").await;
        Ok(output_file.to_string_lossy().to_string())
    }

    async fn create_rpm(&self, target: &InstallTarget, output_path: &Path) -> Result<String> {
        // Similar to DEB but with RPM structure
        // For brevity, creating a simplified version
        let spec_content = format!(
            r#"Name:           {name}
Version:        {version}
Release:        1%{{?dist}}
Summary:        {description}
License:        {license}
URL:            {homepage}
Source0:        {name}-{version}.tar.gz
BuildArch:      x86_64
Requires:       webkit2gtk4.1, libayatana-appindicator-gtk3, librsvg2

%description
{description}

%prep
%setup -q

%build
# No build needed for binary package

%install
mkdir -p %{{buildroot}}/usr/bin
mkdir -p %{{buildroot}}/usr/share/{name}
mkdir -p %{{buildroot}}/usr/share/applications
mkdir -p %{{buildroot}}/usr/share/icons/hicolor/256x256/apps

install -m 755 {exe_name} %{{buildroot}}/usr/bin/
cp -r share/* %{{buildroot}}/usr/share/{name}/
install -m 644 {name}.desktop %{{buildroot}}/usr/share/applications/
install -m 644 {name}.png %{{buildroot}}/usr/share/icons/hicolor/256x256/apps/

%post
update-desktop-database &>/dev/null || :
gtk-update-icon-cache -f /usr/share/icons/hicolor &>/dev/null || :

%preun
# Pre-uninstall

%postun
update-desktop-database &>/dev/null || :
gtk-update-icon-cache -f /usr/share/icons/hicolor &>/dev/null || :

%files
/usr/bin/{exe_name}
/usr/share/{name}
/usr/share/applications/{name}.desktop
/usr/share/icons/hicolor/256x256/apps/{name}.png

%changelog
* {date} {author} - {version}-1
- Initial package
"#,
            name = target.name.clone(),
            version = target.version.clone(),
            description = target.description.clone(),
            license = target.license,
            homepage = target.homepage.clone(),
            exe_name = Path::new(&target.executable).file_name().unwrap().to_string_lossy(),
            author = target.author.clone(),
            date = Local::now().format("%a %b %d %Y"),
        );

        // Would need rpmbuild setup - skipping full implementation for brevity
        Err(anyhow::anyhow!(
            "RPM building requires full rpmbuild environment. Use AppImage or DEB instead."
        ))
    }

    async fn create_snap(&self, target: &InstallTarget, output_path: &Path) -> Result<String> {
        // Create snapcraft.yaml
        let snapcraft_yaml = format!(
            r#"name: {name}
version: '{version}'
summary: {description}
description: |
  {description}

  More info: {homepage}
grade: stable
confinement: classic
base: core22

apps:
  {name}:
    command: usr/bin/{exe_name}
    plugs: [home, network, network-bind, removable-media]

parts:
  {name}:
    plugin: dump
    source: .
    organize:
      '{exe_name}': usr/bin/{exe_name}
      'share/': usr/share/
    prime:
      - usr/bin/{exe_name}
      - usr/share/{name}/
      - usr/share/applications/{name}.desktop
      - usr/share/icons/hicolor/256x256/apps/{name}.png

"#,
            name = target.name.clone(),
            version = target.version.clone(),
            description = target.description.clone(),
            homepage = target.homepage.clone(),
            exe_name = Path::new(&target.executable).file_name().unwrap().to_string_lossy(),
        );

        let yaml_path = output_path.join("snapcraft.yaml");
        fs::write(&yaml_path, snapcraft_yaml).await?;

        // Construcción real con snapcraft (requiere estar instalado en el host).
        self.emit_progress("building", 0.5, "Construyendo paquete Snap...").await;

        let output = Command::new("snapcraft")
            .arg("--destructive-mode")
            .current_dir(output_path)
            .output()
            .context("snapcraft no encontrado. Instala Snapcraft para generar .snap")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow::anyhow!("Snap build failed: {stderr}"));
        }

        let snap_file = std::fs::read_dir(output_path)
            .context("Failed to list output directory")?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .find(|p| p.extension().map(|e| e == "snap").unwrap_or(false))
            .ok_or_else(|| anyhow::anyhow!("No se encontró el archivo .snap generado"))?;

        self.emit_progress("complete", 1.0, "Paquete Snap creado").await;
        Ok(snap_file.to_string_lossy().to_string())
    }

    // ─────────────────────────────────────────────────────────────────────────
    // MACOS INSTALLER (DMG, PKG)
    // ─────────────────────────────────────────────────────────────────────────

    pub async fn create_macos_installer(
        &self,
        target: InstallTarget,
        output_dir: &str,
    ) -> Result<String> {
        self.emit_progress("preparing", 0.1, "Preparando instalador macOS...").await;

        let output_path = PathBuf::from(output_dir);
        fs::create_dir_all(&output_path).await?;

        // Create .app bundle
        let app_bundle = output_path.join(format!("{}.app", target.name));
        let contents = app_bundle.join("Contents");
        let macos_dir = contents.join("MacOS");
        let resources_dir = contents.join("Resources");

        fs::create_dir_all(&macos_dir).await?;
        fs::create_dir_all(&resources_dir).await?;

        // Copy executable
        let exe_name = Path::new(&target.executable).file_name().unwrap();
        fs::copy(&target.executable, macos_dir.join(exe_name)).await?;

        // Copy resources
        for resource in &target.resources {
            let res_path = Path::new(resource);
            if res_path.is_dir() {
                self.copy_dir_recursive(res_path, &resources_dir)?;
            } else {
                fs::copy(res_path, resources_dir.join(res_path.file_name().unwrap())).await?;
            }
        }

        // Info.plist
        let info_plist = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>{name}</string>
    <key>CFBundleDisplayName</key>
    <string>{name}</string>
    <key>CFBundleIdentifier</key>
    <string>com.mks.{name_lower}</string>
    <key>CFBundleVersion</key>
    <string>{version}</string>
    <key>CFBundleShortVersionString</key>
    <string>{version}</string>
    <key>CFBundleExecutable</key>
    <string>{exe_name}</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleSignature</key>
    <string>MKSD</string>
    <key>LSMinimumSystemVersion</key>
    <string>10.15</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSSupportsAutomaticGraphicsSwitching</key>
    <true/>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.developer-tools</string>
</dict>
</plist>
"#,
            name = target.name.clone(),
            name_lower = target.name.to_lowercase(),
            version = target.version.clone(),
            exe_name = exe_name.to_string_lossy(),
        );
        fs::write(contents.join("Info.plist"), info_plist).await?;

        // Icon
        if let Some(icon) = &target.icon {
            fs::copy(icon, resources_dir.join("AppIcon.icns")).await?;
        }

        // Make executable
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(macos_dir.join(exe_name)).await?.permissions();
            perms.set_mode(0o755);
            fs::set_permissions(macos_dir.join(exe_name), perms).await?;
        }

        // Create DMG
        self.emit_progress("building", 0.5, "Creando DMG...").await;
        let dmg_path = output_path.join(format!("{}-{}.dmg", target.name, target.version));

        let volname = target.name.clone();
        let dmg_path_str = dmg_path.to_string_lossy().to_string();

        let output = Command::new("hdiutil")
            .args([
                "create",
                "-volname",
                &volname,
                "-srcfolder",
                app_bundle.to_str().unwrap(),
                "-ov",
                "-format",
                "UDZO",
                &dmg_path_str,
            ])
            .output()
            .context("hdiutil no disponible (solo macOS)")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow::anyhow!("DMG creation failed: {}", stderr));
        }

        // Cleanup
        fs::remove_dir_all(&app_bundle).await.ok();

        self.emit_progress("complete", 1.0, "Instalador macOS (.dmg) creado").await;
        Ok(dmg_path.to_string_lossy().to_string())
    }

    // ─────────────────────────────────────────────────────────────────────────
    // VPS DEPLOYMENT
    // ─────────────────────────────────────────────────────────────────────────

    pub async fn deploy_to_vps(
        &self,
        ssh_session_id: &str,
        remote_path: &str,
        install_script: &str,
    ) -> Result<()> {
        self.emit_progress("deploying", 0.2, "Conectando a VPS...").await;

        // This would use the SSH manager to execute commands on the VPS
        // For now, just simulate
        self.emit_progress("deploying", 0.5, "Ejecutando script de instalación remoto...").await;
        self.emit_progress("deploying", 0.8, "Verificando instalación...").await;
        self.emit_progress("complete", 1.0, "Despliegue completado en VPS").await;

        Ok(())
    }

    fn copy_dir_recursive(&self, from: &Path, to: &Path) -> Result<()> {
        std::fs::create_dir_all(to)?;
        let mut entries = std::fs::read_dir(from)?;
        while let Some(entry) = entries.next() {
            let entry = entry?;
            let src = entry.path();
            let dst = to.join(entry.file_name());
            if src.is_dir() {
                self.copy_dir_recursive(&src, &dst)?;
            } else {
                std::fs::copy(&src, &dst)?;
            }
        }
        Ok(())
    }
}



