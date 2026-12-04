//! Terminal PTY Manager - Real terminal emulation with portable-pty

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result};
use portable_pty::{CommandBuilder, PtySize, native_pty_system, MasterPty, Child};
use tauri::{AppHandle, Manager, Window, Runtime};
use tauri::async_runtime::{self, Mutex as AsyncMutex};
use tokio::sync::mpsc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use uuid::Uuid;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalSession {
    pub id: String,
    pub shell: String,
    pub cwd: String,
    pub cols: u16,
    pub rows: u16,
    pub pid: Option<u32>,
    pub created_at: chrono::DateTime<chrono::Local>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalMessage {
    pub session_id: String,
    pub message_type: TerminalMessageType,
    pub data: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TerminalMessageType {
    Output,
    Error,
    Resize,
    Close,
    Bell,
    TitleChange,
}

struct ActiveSession {
    session: TerminalSession,
    writer: Box<dyn PtyWriter + Send>,
    child: Box<dyn Child + Send + Sync>,
    tx: mpsc::UnboundedSender<TerminalMessage>,
}

pub trait PtyWriter: Send + Sync {
    fn write(&mut self, data: &[u8]) -> Result<()>;
    fn resize(&mut self, size: PtySize) -> Result<()>;
}

pub struct TerminalManager {
    sessions: Arc<AsyncMutex<HashMap<String, ActiveSession>>>,
    app_handle: Option<AppHandle>,
}

impl TerminalManager {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(AsyncMutex::new(HashMap::new())),
            app_handle: None,
        }
    }

    pub fn set_app_handle(&mut self, handle: AppHandle) {
        self.app_handle = Some(handle);
    }

    pub async fn create_session(
        &self,
        window: Window,
        shell: Option<String>,
        cwd: Option<String>,
        cols: Option<u16>,
        rows: Option<u16>,
    ) -> Result<String> {
        let session_id = Uuid::new_v4().to_string();
        let shell = shell.unwrap_or_else(|| Self::default_shell());
        let cwd = cwd.unwrap_or_else(|| Self::default_cwd());
        let cols = cols.unwrap_or(120);
        let rows = rows.unwrap_or(30);

        let pty_system = native_pty_system();
        let size = PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        };

        let mut cmd = CommandBuilder::new(&shell);
        cmd.cwd(&cwd);
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        cmd.env("PS1", "\\[$\\e[1;32m\\]\\u@\\h\\[$\\e[m\\] \\[$\\e[1;34m\\]\\w\\[$\\e[m\\] \\[$\\e[1;36m\\]\\$\\[$\\e[m\\] ");

        let pair = pty_system.openpty(size).context("Failed to open PTY")?;
        let mut child = pair.slave.spawn_command(cmd).context("Failed to spawn shell")?;
        let writer = pair.master.take_writer().context("Failed to get PTY writer")?;
        let reader = pair.master.try_clone_reader().context("Failed to clone PTY reader")?;

        let (tx, mut rx) = mpsc::unbounded_channel::<TerminalMessage>();
        let session = TerminalSession {
            id: session_id.clone(),
            shell: shell.clone(),
            cwd: cwd.clone(),
            cols,
            rows,
            pid: child.process_id(),
            created_at: chrono::Local::now(),
        };

        let active_session = ActiveSession {
            session: session.clone(),
            writer: Box::new(TauriPtyWriter(writer)),
            child,
            tx: tx.clone(),
        };

        self.sessions.lock().await.insert(session_id.clone(), active_session);

        // Spawn reader task
        let window_clone = window.clone();
        let session_id_clone = session_id.clone();
        let sessions_clone = self.sessions.clone();
        
        async_runtime::spawn(async move {
            let mut reader = BufReader::new(reader);
            let mut buffer = vec![0u8; 8192];
            
            loop {
                tokio::select! {
                    result = reader.read(&mut buffer) => {
                        match result {
                            Ok(0) => break, // EOF
                            Ok(n) => {
                                let data = String::from_utf8_lossy(&buffer[..n]).to_string();
                                let _ = window_clone.emit("terminal-output", TerminalMessage {
                                    session_id: session_id_clone.clone(),
                                    message_type: TerminalMessageType::Output,
                                    data,
                                });
                            }
                            Err(e) => {
                                let _ = window_clone.emit("terminal-output", TerminalMessage {
                                    session_id: session_id_clone.clone(),
                                    message_type: TerminalMessageType::Error,
                                    data: e.to_string(),
                                });
                                break;
                            }
                        }
                    }
                    msg = rx.recv() => {
                        if let Some(msg) = msg {
                            match msg.message_type {
                                TerminalMessageType::Resize => {
                                    if let Some(session) = sessions_clone.lock().await.get_mut(&session_id_clone) {
                                        let _ = session.writer.resize(PtySize {
                                            rows: msg.data.parse().unwrap_or(30),
                                            cols: msg.data.parse().unwrap_or(120),
                                            pixel_width: 0,
                                            pixel_height: 0,
                                        });
                                    }
                                }
                                TerminalMessageType::Close => break,
                                _ => {}
                            }
                        } else {
                            break;
                        }
                    }
                }
            }
            
            // Cleanup
            sessions_clone.lock().await.remove(&session_id_clone);
            let _ = window_clone.emit("terminal-closed", session_id_clone);
        });

        // Notify frontend
        window.emit("terminal-created", &session).ok();

        Ok(session_id)
    }

    pub async fn write_to_session(&self, session_id: &str, data: String) -> Result<()> {
        let mut sessions = self.sessions.lock().await;
        if let Some(session) = sessions.get_mut(session_id) {
            session.writer.write(data.as_bytes())?;
        }
        Ok(())
    }

    pub async fn resize_session(&self, session_id: &str, cols: u16, rows: u16) -> Result<()> {
        let mut sessions = self.sessions.lock().await;
        if let Some(session) = sessions.get_mut(session_id) {
            session.writer.resize(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })?;
            session.session.cols = cols;
            session.session.rows = rows;
        }
        Ok(())
    }

    pub async fn close_session(&self, session_id: &str) -> Result<()> {
        let mut sessions = self.sessions.lock().await;
        if let Some(mut session) = sessions.remove(session_id) {
            session.tx.send(TerminalMessage {
                session_id: session_id.to_string(),
                message_type: TerminalMessageType::Close,
                data: String::new(),
            }).ok();
            
            // Kill the child process
            let _ = session.child.kill();
        }
        Ok(())
    }

    pub async fn list_sessions(&self) -> Vec<TerminalSession> {
        let sessions = self.sessions.lock().await;
        sessions.values().map(|s| s.session.clone()).collect()
    }

    fn default_shell() -> String {
        #[cfg(target_os = "windows")]
        {
            // Prefer WSL > PowerShell > cmd
            if std::path::Path::new(r"C:\Windows\System32\wsl.exe").exists() {
                "wsl.exe".to_string()
            } else if std::path::Path::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe").exists() {
                "powershell.exe".to_string()
            } else {
                "cmd.exe".to_string()
            }
        }
        #[cfg(target_os = "linux")]
        {
            std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string())
        }
        #[cfg(target_os = "macos")]
        {
            std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".to_string())
        }
    }

    fn default_cwd() -> String {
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

struct TauriPtyWriter(Box<dyn std::io::Write + Send>);

impl PtyWriter for TauriPtyWriter {
    fn write(&mut self, data: &[u8]) -> Result<()> {
        self.0.write_all(data)?;
        self.0.flush()?;
        Ok(())
    }

    fn resize(&mut self, size: PtySize) -> Result<()> {
        // The writer doesn't handle resize directly; the master PTY does
        Ok(())
    }
}