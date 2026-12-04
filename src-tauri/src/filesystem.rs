//! Real File System Manager - Native file operations

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use anyhow::{Context, Result};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use tauri::async_runtime::{self, Mutex as AsyncMutex};
use tokio::fs;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub size: u64,
    pub mime_type: Option<String>,
    pub modified: DateTime<Local>,
    pub accessed: DateTime<Local>,
    pub created: DateTime<Local>,
    pub permissions: Option<String>,
    pub owner: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMetadata {
    pub path: String,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub size: u64,
    pub mime_type: Option<String>,
    pub modified: DateTime<Local>,
    pub accessed: DateTime<Local>,
    pub created: DateTime<Local>,
    pub permissions: String,
    pub owner: String,
    pub group: String,
    pub inode: Option<u64>,
    pub device: Option<u64>,
}

pub struct FileSystemManager {
    watchers: Arc<AsyncMutex<HashMap<String, tokio::sync::broadcast::Sender<FileEvent>>>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEvent {
    pub event_type: FileEventType,
    pub path: String,
    pub timestamp: DateTime<Local>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileEventType {
    Created,
    Modified,
    Deleted,
    Renamed { from: String, to: String },
}

impl FileSystemManager {
    pub fn new() -> Self {
        Self {
            watchers: Arc::new(AsyncMutex::new(HashMap::new())),
        }
    }
    pub async fn read_dir(&self, path: &str) -> Result<Vec<FileEntry>> {
        let path = PathBuf::from(path);
        if !path.exists() {
            return Err(anyhow::anyhow!("Path does not exist: {}", path.display()));
        }

        let mut entries = Vec::new();
        let mut dir = fs::read_dir(&path).await.context("Failed to read directory")?;

        while let Some(entry) = dir.next_entry().await.context("Failed to read entry")? {
            let metadata = entry.metadata().await.context("Failed to read metadata")?;
            let file_name = entry.file_name().to_string_lossy().to_string();
            let full_path = entry.path().to_string_lossy().to_string();

            let mime_type = if metadata.is_file() {
                Some(mime_guess::from_path(&entry.path()).first_or_octet_stream().to_string())
            } else {
                None
            };

            entries.push(FileEntry {
                name: file_name,
                path: full_path,
                is_dir: metadata.is_dir(),
                is_symlink: metadata.file_type().is_symlink(),
                size: metadata.len(),
                mime_type,
                modified: DateTime::from(metadata.modified().context("Failed to get modified time")?),
                accessed: DateTime::from(metadata.accessed().context("Failed to get accessed time")?),
                created: DateTime::from(metadata.created().context("Failed to get created time")?),
                permissions: Self::format_permissions(&metadata),
                owner: Self::get_owner(&metadata).await,
            });
        }

        // Sort: directories first, then files, both alphabetically
        entries.sort_by(|a, b| {
            match (a.is_dir, b.is_dir) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            }
        });

        Ok(entries)
    }

    pub async fn read_file(&self, path: &str) -> Result<Vec<u8>> {
        let data = fs::read(path).await.context("Failed to read file")?;
        Ok(data)
    }

    pub async fn write_file(&self, path: &str, data: Vec<u8>) -> Result<()> {
        let path = PathBuf::from(path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).await.context("Failed to create parent directories")?;
        }
        fs::write(&path, data).await.context("Failed to write file")?;
        Ok(())
    }

    pub async fn create_dir(&self, path: &str) -> Result<()> {
        fs::create_dir_all(path).await.context("Failed to create directory")?;
        Ok(())
    }

    pub async fn remove(&self, path: &str, recursive: bool) -> Result<()> {
        let path = PathBuf::from(path);
        if recursive {
            fs::remove_dir_all(&path).await.context("Failed to remove directory recursively")?;
        } else if path.is_dir() {
            fs::remove_dir(&path).await.context("Failed to remove empty directory")?;
        } else {
            fs::remove_file(&path).await.context("Failed to remove file")?;
        }
        Ok(())
    }

    pub async fn copy(&self, from: &str, to: &str) -> Result<()> {
        let from = PathBuf::from(from);
        let to = PathBuf::from(to);
        
        if from.is_dir() {
            Self::copy_dir_recursive(&from, &to).await
        } else {
            if let Some(parent) = to.parent() {
                fs::create_dir_all(parent).await.context("Failed to create parent directories")?;
            }
            fs::copy(&from, &to).await.context("Failed to copy file")?;
            Ok(())
        }
    }

    async fn copy_dir_recursive(from: &Path, to: &Path) -> Result<()> {
        fs::create_dir_all(to).await.context("Failed to create target directory")?;
        
        let mut entries = fs::read_dir(from).await.context("Failed to read source directory")?;
        while let Some(entry) = entries.next_entry().await.context("Failed to read entry")? {
            let src = entry.path();
            let dst = to.join(entry.file_name());
            
            if src.is_dir() {
                Self::copy_dir_recursive(&src, &dst).await?;
            } else {
                fs::copy(&src, &dst).await.context("Failed to copy file")?;
            }
        }
        Ok(())
    }

    pub async fn move_path(&self, from: &str, to: &str) -> Result<()> {
        fs::rename(from, to).await.context("Failed to move/rename")?;
        Ok(())
    }

    pub async fn metadata(&self, path: &str) -> Result<FileMetadata> {
        let path = PathBuf::from(path);
        let metadata = fs::metadata(&path).await.context("Failed to read metadata")?;
        
        let mime_type = if metadata.is_file() {
            Some(mime_guess::from_path(&path).first_or_octet_stream().to_string())
        } else {
            None
        };

        Ok(FileMetadata {
            path: path.to_string_lossy().to_string(),
            is_dir: metadata.is_dir(),
            is_symlink: metadata.file_type().is_symlink(),
            size: metadata.len(),
            mime_type,
            modified: DateTime::from(metadata.modified().context("Failed to get modified time")?),
            accessed: DateTime::from(metadata.accessed().context("Failed to get accessed time")?),
            created: DateTime::from(metadata.created().context("Failed to get created time")?),
            permissions: Self::format_permissions(&metadata),
            owner: Self::get_owner(&metadata).await,
            group: Self::get_group(&metadata).await,
            inode: Self::get_inode(&metadata),
            device: Self::get_device(&metadata),
        })
    }

    pub async fn search(&self, root: &str, pattern: &str) -> Result<Vec<FileEntry>> {
        let root = PathBuf::from(root);
        let pattern_lower = pattern.to_lowercase();
        let mut results = Vec::new();

        for entry in WalkDir::new(&root).into_iter().filter_map(|e| e.ok()) {
            let file_name = entry.file_name().to_string_lossy().to_lowercase();
            if file_name.contains(&pattern_lower) {
                let metadata = entry.metadata().ok();
                if let Some(meta) = metadata {
                    let full_path = entry.path().to_string_lossy().to_string();
                    let name = entry.file_name().to_string_lossy().to_string();
                    
                    results.push(FileEntry {
                        name,
                        path: full_path,
                        is_dir: meta.is_dir(),
                        is_symlink: meta.file_type().is_symlink(),
                        size: meta.len(),
                        mime_type: if meta.is_file() {
                            Some(mime_guess::from_path(entry.path()).first_or_octet_stream().to_string())
                        } else {
                            None
                        },
                        modified: DateTime::from(meta.modified().ok()?),
                        accessed: DateTime::from(meta.accessed().ok()?),
                        created: DateTime::from(meta.created().ok()?),
                        permissions: Self::format_permissions(&meta),
                        owner: Self::get_owner(&meta).await,
                    });
                }
            }
        }

        Ok(results)
    }

    pub async fn mount_network(
        &self,
        server: &str,
        share: &str,
        mount_point: &str,
        username: Option<String>,
        password: Option<String>,
    ) -> Result<()> {
        let mount_path = PathBuf::from(mount_point);
        fs::create_dir_all(&mount_path).await.context("Failed to create mount point")?;

        #[cfg(target_os = "linux")]
        {
            use std::process::Command;
            
            let mut args = vec!["-t", "cifs", "//".to_string() + server + "/" + share, mount_point];
            
            let mut options = vec!["rw".to_string(), "vers=3.0".to_string()];
            if let Some(user) = username {
                options.push(format!("username={}", user));
            }
            if let Some(pass) = password {
                options.push(format!("password={}", pass));
            }
            options.push("iocharset=utf8".to_string());
            options.push("file_mode=0777".to_string());
            options.push("dir_mode=0777".to_string());
            
            args.push("-o".to_string());
            args.push(options.join(","));

            let output = Command::new("mount")
                .args(&args)
                .output()
                .context("Failed to execute mount command")?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(anyhow::anyhow!("Mount failed: {}", stderr));
            }
        }

        #[cfg(target_os = "windows")]
        {
            use std::process::Command;
            
            let drive_letter = Self::find_free_drive_letter()
                .ok_or_else(|| anyhow::anyhow!("No free drive letters"))?;
            
            let mut args = vec!["/c", "net", "use", &format!("{}:", drive_letter), &format!("\\\\{}\\{}", server, share)];
            
            if let Some(user) = username {
                args.push("/user:");
                args.push(&user);
            }
            if let Some(pass) = password {
                args.push(&pass);
            }
            args.push("/persistent:no");

            let output = Command::new("cmd")
                .args(&args)
                .output()
                .context("Failed to execute net use")?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(anyhow::anyhow!("Mount failed: {}", stderr));
            }
        }

        Ok(())
    }

    #[cfg(target_os = "windows")]
    fn find_free_drive_letter() -> Option<char> {
        for c in 'Z'..='D' {
            let path = format!("{}:\\", c);
            if !Path::new(&path).exists() {
                return Some(c);
            }
        }
        None
    }

    fn format_permissions(metadata: &fs::Metadata) -> String {
        #[cfg(not(target_os = "windows"))]
        {
            use std::os::unix::fs::MetadataExt;
            let mode = metadata.mode();
            let mut perms = String::new();
            perms.push(if mode & 0o400 != 0 { 'r' } else { '-' });
            perms.push(if mode & 0o200 != 0 { 'w' } else { '-' });
            perms.push(if mode & 0o100 != 0 { 'x' } else { '-' });
            perms.push(if mode & 0o040 != 0 { 'r' } else { '-' });
            perms.push(if mode & 0o020 != 0 { 'w' } else { '-' });
            perms.push(if mode & 0o010 != 0 { 'x' } else { '-' });
            perms.push(if mode & 0o004 != 0 { 'r' } else { '-' });
            perms.push(if mode & 0o002 != 0 { 'w' } else { '-' });
            perms.push(if mode & 0o001 != 0 { 'x' } else { '-' });
            format!("{:o} ({})", mode & 0o777, perms)
        }
        #[cfg(target_os = "windows")]
        {
            let mut perms = String::new();
            let readonly = metadata.permissions().readonly();
            perms.push_str(if readonly { "r--" } else { "rw-" });
            perms.push_str(if readonly { "r--" } else { "rw-" });
            perms.push_str("r--");
            perms
        }
    }

    async fn get_owner(metadata: &fs::Metadata) -> Option<String> {
        #[cfg(not(target_os = "windows"))]
        {
            use std::os::unix::fs::MetadataExt;
            let uid = metadata.uid();
            // Could resolve via /etc/passwd
            Some(uid.to_string())
        }
        #[cfg(target_os = "windows")]
        {
            None // Would require Windows API
        }
    }

    async fn get_group(metadata: &fs::Metadata) -> Option<String> {
        #[cfg(not(target_os = "windows"))]
        {
            use std::os::unix::fs::MetadataExt;
            let gid = metadata.gid();
            Some(gid.to_string())
        }
        #[cfg(target_os = "windows")]
        {
            None
        }
    }

    fn get_inode(metadata: &fs::Metadata) -> Option<u64> {
        #[cfg(not(target_os = "windows"))]
        {
            use std::os::unix::fs::MetadataExt;
            Some(metadata.ino())
        }
        #[cfg(target_os = "windows")]
        {
            None
        }
    }

    fn get_device(metadata: &fs::Metadata) -> Option<u64> {
        #[cfg(not(target_os = "windows"))]
        {
            use std::os::unix::fs::MetadataExt;
            Some(metadata.dev())
        }
        #[cfg(target_os = "windows")]
        {
            None
        }
    }
}

/// Lista las unidades/root mounts disponibles del sistema.
pub fn list_drives() -> Vec<String> {
    #[cfg(target_os = "windows")]
    {
        let mut drives = Vec::new();
        for letter in b'C'..=b'Z' {
            let path = format!("{}:\\", letter as char);
            if std::path::Path::new(&path).exists() {
                drives.push(path);
            }
        }
        drives
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut mounts = vec!["/".to_string()];
        // Añadir puntos de montaje reales desde /proc/mounts (Linux)
        #[cfg(target_os = "linux")]
        if let Ok(content) = std::fs::read_to_string("/proc/mounts") {
            for line in content.lines() {
                let mut parts = line.split_whitespace();
                let _device = parts.next();
                if let Some(mount) = parts.next() {
                    if mount.starts_with("/media/")
                        || mount.starts_with("/mnt/")
                        || mount.starts_with("/run/media/")
                    {
                        if !mounts.contains(&mount.to_string()) {
                            mounts.push(mount.to_string());
                        }
                    }
                }
            }
        }
        mounts
    }
}