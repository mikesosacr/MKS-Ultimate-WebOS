//! Terminal PTY Manager - Real terminal emulation with portable-pty

use std::collections::HashMap;
use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result};
use portable_pty::{native_pty_system, Child, CommandBuilder, PtySize};
use serde::{Deserialize, Serialize};
use tauri::async_runtime::{self, Mutex as AsyncMutex};
use tauri::{AppHandle, Emitter, Manager, Window};
use tokio::sync::mpsc;
use uuid::Uuid;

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
}

/// El writer del PTY no es `Sync`, por lo que el trait solo exige `Send`.
pub trait PtyWriter: Send {
    fn write(&mut self, data: &[u8]) -> Result<()>;
    fn resize(&mut self, size: PtySize) -> Result<()>;
}

/// Envoltorio del writer del PTY que además puede redimensionar la terminal.
///
/// `portable-pty` expone `MasterPty::resize`, pero el writer es un `Box<dyn Write>`
/// independiente, así que guardamos un `Arc<Mutex<MasterPty>>` para poder
/// invocar el resize sobre el master original.
struct TauriPtyWriter {
    writer: Box<dyn std::io::Write + Send>,
    master: Arc<Mutex<Option<Box<dyn portable_pty::MasterPty + Send>>>>,
}

impl PtyWriter for TauriPtyWriter {
    fn write(&mut self, data: &[u8]) -> Result<()> {
        self.writer.write_all(data)?;
        self.writer.flush()?;
        Ok(())
    }

    fn resize(&mut self, size: PtySize) -> Result<()> {
        let master = self.master.lock().map_err(|_| anyhow::anyhow!("PTY master poisoned"))?;
        if let Some(master) = master.as_ref() {
            master.resize(size).context("Failed to resize PTY")?;
        }
        Ok(())
    }
}

pub struct TerminalManager {
    sessions: Arc<AsyncMutex<HashMap<String, ActiveSession>>>,
    reader_threads: Arc<AsyncMutex<HashMap<String, std::thread::JoinHandle<()>>>>,
    app_handle: Option<AppHandle>,
}

impl TerminalManager {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(AsyncMutex::new(HashMap::new())),
            reader_threads: Arc::new(AsyncMutex::new(HashMap::new())),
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
        let size = PtySize { rows, cols, pixel_width: 0, pixel_height: 0 };

        let mut cmd = CommandBuilder::new(&shell);
        cmd.cwd(&cwd);
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        cmd.env("PS1", "\\[$\\e[1;32m\\]\\u@\\h\\[$\\e[m\\] \\[$\\e[1;34m\\]\\w\\[$\\e[m\\] \\[$\\e[1;36m\\]\\$\\[$\\e[m\\] ");

        let pair = pty_system.openpty(size).context("Failed to open PTY")?;
        let mut child = pair.slave.spawn_command(cmd).context("Failed to spawn shell")?;

        // Guardamos el master para poder redimensionar la terminal más adelante.
        let master: Arc<Mutex<Option<Box<dyn portable_pty::MasterPty + Send>>>> =
            Arc::new(Mutex::new(Some(pair.master)));

        let writer = {
            let m = master
                .lock()
                .map_err(|_| anyhow::anyhow!("PTY master poisoned"))?;
            m.as_ref()
                .map(|m| m.take_writer())
                .transpose()
                .context("Failed to get PTY writer")?
                .context("Failed to get PTY writer")?
        };

        let reader = {
            let m = master
                .lock()
                .map_err(|_| anyhow::anyhow!("PTY master poisoned"))?;
            m.as_ref()
                .map(|m| m.try_clone_reader())
                .transpose()
                .context("Failed to clone PTY reader")?
                .context("Failed to clone PTY reader")?
        };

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
            writer: Box::new(TauriPtyWriter { writer, master }),
            child,
        };

        self.sessions.lock().await.insert(session_id.clone(), active_session);

        // Spawn reader task
        let window_clone = window.clone();
        let session_id_clone = session_id.clone();
        let sessions_clone = self.sessions.clone();

        // `portable-pty` expone un `std::io::Read` síncrono, no un `AsyncRead`.
        // Por eso la lectura corre en un thread dedicado y los datos viajan por
        // un canal `tokio::sync::mpsc` para poder emitirlos desde el async runtime.
        let (out_tx, mut out_rx) = mpsc::unbounded_channel::<String>();

        let reader_thread = std::thread::spawn(move || {
            let mut reader = reader;
            let mut buf = [0u8; 8192];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break, // EOF
                    Ok(n) => {
                        let data = String::from_utf8_lossy(&buf[..n]).to_string();
                        if out_tx.send(data).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });

        async_runtime::spawn(async move {
            while let Some(data) = out_rx.recv().await {
                let _ = window_clone.emit(
                    "terminal-output",
                    TerminalMessage {
                        session_id: session_id_clone.clone(),
                        message_type: TerminalMessageType::Output,
                        data,
                    },
                );
            }

            // Cleanup
            sessions_clone.lock().await.remove(&session_id_clone);
            let _ = window_clone.emit("terminal-closed", session_id_clone);
        });

        // El handle del thread se guarda para poder cerrarlo al terminar.
        self.reader_threads.lock().await.insert(session_id.clone(), reader_thread);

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
            session.writer.resize(PtySize { rows, cols, pixel_width: 0, pixel_height: 0 })?;
            session.session.cols = cols;
            session.session.rows = rows;
        }
        Ok(())
    }

    pub async fn close_session(&self, session_id: &str) -> Result<()> {
        {
            let mut sessions = self.sessions.lock().await;
            if let Some(mut session) = sessions.remove(session_id) {
                // Kill the child process
                let _ = session.child.kill();
            }
        }

        // El thread de lectura termina solo cuando el PTY se cierra.
        let handle = self.reader_threads.lock().await.remove(session_id);
        if let Some(handle) = handle {
            // No bloqueamos el hilo async esperando al thread.
            async_runtime::spawn_blocking(move || {
                let _ = handle.join();
            });
        }

        Ok(())
    }

    pub async fn list_sessions(&self) -> Vec<TerminalSession> {
        let sessions = self.sessions.lock().await;
        sessions.values().map(|s| s.session.clone()).collect()
    }

    fn default_shell() -> String {
        default_shell()
    }

    fn default_cwd() -> String {
        default_cwd()
    }
}

/// Detecta el shell por defecto del sistema.
pub fn default_shell() -> String {
    #[cfg(target_os = "windows")]
    {
        if std::path::Path::new(r"C:\Windows\System32\wsl.exe").exists() {
            "wsl.exe".to_string()
        } else if std::path::Path::new(r"C:\Program Files\PowerShell\7\pwsh.exe").exists() {
            "pwsh.exe".to_string()
        } else if std::path::Path::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe")
            .exists()
        {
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

/// Detecta el directorio de trabajo inicial.
pub fn default_cwd() -> String {
    #[cfg(target_os = "windows")]
    {
        std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\".to_string())
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("HOME").unwrap_or_else(|_| "/".to_string())
    }
}
