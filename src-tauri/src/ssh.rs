//! SSH Manager - Native SSH/SFTP client for VPS connections

use std::collections::HashMap;
use std::io::Read;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use ssh2::{Session, Sftp};
use tauri::async_runtime::{self, Mutex as AsyncMutex};
use tokio::sync::mpsc;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshHostConfig {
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
    #[serde(default)]
    pub forward_agent: bool,
    #[serde(default)]
    pub forward_x11: bool,
}

impl Default for SshHostConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            host: String::new(),
            port: 22,
            username: String::new(),
            auth_type: "key".to_string(),
            password: None,
            key_path: None,
            key_passphrase: None,
            keepalive_interval: Some(30),
            timeout: Some(10),
            compression: Some(true),
            forward_agent: false,
            forward_x11: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshHost {
    pub id: String,
    pub config: SshHostConfig,
    pub status: SshHostStatus,
    pub last_connected: Option<DateTime<Local>>,
    pub fingerprint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SshHostStatus {
    Disconnected,
    Connecting,
    Connected,
    Error(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshSession {
    pub id: String,
    pub host_id: String,
    pub status: SshSessionStatus,
    pub created_at: DateTime<Local>,
    pub last_activity: DateTime<Local>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SshSessionStatus {
    Active,
    Idle,
    Closed,
    Error(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SftpFile {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub permissions: u32,
    pub owner: u32,
    pub group: u32,
    pub modified: DateTime<Local>,
    pub accessed: DateTime<Local>,
}

struct ActiveSshSession {
    session: SshSession,
    ssh_session: Session,
    sftp: Option<Sftp>,
    tx: mpsc::UnboundedSender<SshMessage>,
}

#[derive(Debug, Clone)]
enum SshMessage {
    ExecCommand { command: String, respond: tokio::sync::oneshot::Sender<Result<(String, String, i32)>> },
    SftpList { path: String, respond: tokio::sync::oneshot::Sender<Result<Vec<SftpFile>>> },
    SftpRead { path: String, respond: tokio::sync::oneshot::Sender<Result<Vec<u8>>> },
    SftpWrite { path: String, data: Vec<u8>, respond: tokio::sync::oneshot::Sender<Result<()>> },
    Close,
}

pub struct SshManager {
    hosts: Arc<AsyncMutex<HashMap<String, SshHost>>>,
    sessions: Arc<AsyncMutex<HashMap<String, ActiveSshSession>>>,
    app_handle: Option<AppHandle>,
}

impl SshManager {
    pub fn new() -> Self {
        Self {
            hosts: Arc::new(AsyncMutex::new(HashMap::new())),
            sessions: Arc::new(AsyncMutex::new(HashMap::new())),
            app_handle: None,
        }
    }

    pub fn set_app_handle(&mut self, handle: AppHandle) {
        self.app_handle = Some(handle);
    }

    pub async fn list_hosts(&self) -> Result<Vec<SshHost>> {
        Ok(self.hosts.lock().await.values().cloned().collect())
    }

    pub async fn add_host(&self, config: SshHostConfig) -> Result<String> {
        let id = Uuid::new_v4().to_string();
        let host = SshHost {
            id: id.clone(),
            config,
            status: SshHostStatus::Disconnected,
            last_connected: None,
            fingerprint: None,
        };
        self.hosts.lock().await.insert(id.clone(), host);
        self.save_hosts().await?;
        Ok(id)
    }

    pub async fn remove_host(&self, host_id: &str) -> Result<()> {
        self.hosts.lock().await.remove(host_id);
        self.save_hosts().await?;
        Ok(())
    }

    pub async fn connect(&self, host_id: &str) -> Result<String> {
        let host = {
            let hosts = self.hosts.lock().await;
            hosts.get(host_id).cloned()
                .ok_or_else(|| anyhow::anyhow!("Host no encontrado"))?
        };

        // Update status to connecting
        {
            let mut hosts = self.hosts.lock().await;
            if let Some(h) = hosts.get_mut(host_id) {
                h.status = SshHostStatus::Connecting;
            }
        }

        let session_id = Uuid::new_v4().to_string();
        let config = host.config.clone();

        // Spawn connection task
        let hosts_clone = self.hosts.clone();
        let sessions_clone = self.sessions.clone();
        let session_id_clone = session_id.clone();
        let host_id_clone = host_id.to_string();

        async_runtime::spawn(async move {
            match Self::establish_connection(config).await {
                Ok((ssh_session, sftp)) => {
                    let session = SshSession {
                        id: session_id_clone.clone(),
                        host_id: host_id_clone.clone(),
                        status: SshSessionStatus::Active,
                        created_at: Local::now(),
                        last_activity: Local::now(),
                    };

                    let (tx, mut rx) = mpsc::unbounded_channel::<SshMessage>();
                    let active = ActiveSshSession {
                        session: session.clone(),
                        ssh_session,
                        sftp: Some(sftp),
                        tx,
                    };

                    sessions_clone.lock().await.insert(session_id_clone.clone(), active);

                    // Update host status
                    {
                        let mut hosts = hosts_clone.lock().await;
                        if let Some(h) = hosts.get_mut(&host_id_clone) {
                            h.status = SshHostStatus::Connected;
                            h.last_connected = Some(Local::now());
                        }
                    }

                    // Handle messages
                    while let Some(msg) = rx.recv().await {
                        match msg {
                            SshMessage::ExecCommand { command, respond } => {
                                let sessions = sessions_clone.clone();
                                let session_id = session_id_clone.clone();
                                let result = async_runtime::spawn(async move {
                                    let sessions = sessions.lock().await;
                                    if let Some(active) = sessions.get(&session_id) {
                                        Self::exec_command_on_session(&active.ssh_session, &command).await
                                    } else {
                                        Err(anyhow::anyhow!("Sesión no encontrada"))
                                    }
                                }).await;
                                let _ = respond.send(result.unwrap_or_else(|e| Err(anyhow::anyhow!(e))));
                            }
                            SshMessage::SftpList { path, respond } => {
                                let sessions = sessions_clone.clone();
                                let session_id = session_id_clone.clone();
                                let result = async_runtime::spawn(async move {
                                    let sessions = sessions.lock().await;
                                    if let Some(active) = sessions.get(&session_id) {
                                        if let Some(sftp) = &active.sftp {
                                            Self::sftp_list(sftp, &path).await
                                        } else {
                                            Err(anyhow::anyhow!("SFTP no disponible"))
                                        }
                                    } else {
                                        Err(anyhow::anyhow!("Sesión no encontrada"))
                                    }
                                }).await;
                                let _ = respond.send(result.unwrap_or_else(|e| Err(anyhow::anyhow!(e))));
                            }
                            SshMessage::SftpRead { path, respond } => {
                                let sessions = sessions_clone.clone();
                                let session_id = session_id_clone.clone();
                                let result = async_runtime::spawn(async move {
                                    let sessions = sessions.lock().await;
                                    if let Some(active) = sessions.get(&session_id) {
                                        if let Some(sftp) = &active.sftp {
                                            Self::sftp_read(sftp, &path).await
                                        } else {
                                            Err(anyhow::anyhow!("SFTP no disponible"))
                                        }
                                    } else {
                                        Err(anyhow::anyhow!("Sesión no encontrada"))
                                    }
                                }).await;
                                let _ = respond.send(result.unwrap_or_else(|e| Err(anyhow::anyhow!(e))));
                            }
                            SshMessage::SftpWrite { path, data, respond } => {
                                let sessions = sessions_clone.clone();
                                let session_id = session_id_clone.clone();
                                let result = async_runtime::spawn(async move {
                                    let sessions = sessions.lock().await;
                                    if let Some(active) = sessions.get(&session_id) {
                                        if let Some(sftp) = &active.sftp {
                                            Self::sftp_write(sftp, &path, &data).await
                                        } else {
                                            Err(anyhow::anyhow!("SFTP no disponible"))
                                        }
                                    } else {
                                        Err(anyhow::anyhow!("Sesión no encontrada"))
                                    }
                                }).await;
                                let _ = respond.send(result.unwrap_or_else(|e| Err(anyhow::anyhow!(e))));
                            }
                            SshMessage::Close => break,
                        }
                    }

                    // Cleanup
                    sessions_clone.lock().await.remove(&session_id_clone);
                    {
                        let mut hosts = hosts_clone.lock().await;
                        if let Some(h) = hosts.get_mut(&host_id_clone) {
                            h.status = SshHostStatus::Disconnected;
                        }
                    }
                }
                Err(e) => {
                    let mut hosts = hosts_clone.lock().await;
                    if let Some(h) = hosts.get_mut(&host_id_clone) {
                        h.status = SshHostStatus::Error(e.to_string());
                    }
                }
            }
        });

        Ok(session_id)
    }

    async fn establish_connection(config: SshHostConfig) -> Result<(Session, Sftp)> {
        let tcp = std::net::TcpStream::connect(format!("{}:{}", config.host, config.port))
            .context("Failed to connect to SSH server")?;
        
        let mut session = Session::new().context("Failed to create SSH session")?;
        session.set_tcp_stream(tcp);
        session.set_timeout(config.timeout.unwrap_or(10) * 1000);
        if config.compression.unwrap_or(true) {
            session.compression(true).ok();
        }
        session.handshake().context("SSH handshake failed")?;

        // Authentication
        match config.auth_type.as_str() {
            "password" => {
                let password = config.password.ok_or_else(|| anyhow::anyhow!("Password requerido"))?;
                session.userauth_password(&config.username, &password)
                    .context("Password authentication failed")?;
            }
            "key" => {
                let key_path = config.key_path.ok_or_else(|| anyhow::anyhow!("Ruta de llave requerida"))?;
                let key_path = PathBuf::from(&key_path);
                if !key_path.exists() {
                    return Err(anyhow::anyhow!("Archivo de llave no encontrado: {}", key_path.display()));
                }
                
                let mut agent = session.agent().ok();
                if let Some(agent) = agent.as_mut() {
                    agent.connect().ok();
                    agent.list_identities().ok();
                }

                let passphrase = config.key_passphrase.as_deref();
                session.userauth_pubkey_file(&config.username, None, &key_path, passphrase)
                    .context("Public key authentication failed")?;
            }
            _ => return Err(anyhow::anyhow!("Tipo de autenticación no soportado")),
        }

        if !session.authenticated() {
            return Err(anyhow::anyhow!("Autenticación fallida"));
        }

        // Setup keepalive
        if let Some(interval) = config.keepalive_interval {
            session.set_blocking(true);
            std::thread::spawn(move || {
                loop {
                    std::thread::sleep(Duration::from_secs(interval));
                    let _ = session.channel_direct_tcpip("localhost", 22, "localhost", 22);
                }
            });
        }

        let sftp = session.sftp().context("Failed to initialize SFTP")?;

        Ok((session, sftp))
    }

    async fn exec_command_on_session(session: &Session, command: &str) -> Result<(String, String, i32)> {
        let mut channel = session.channel_session().context("Failed to create channel")?;
        channel.exec(command).context("Failed to execute command")?;

        let mut stdout = String::new();
        let mut stderr = String::new();
        
        channel.read_to_string(&mut stdout).ok();
        channel.stderr().read_to_string(&mut stderr).ok();
        
        channel.wait_close().ok();
        let exit_code = channel.exit_status().unwrap_or(-1);

        Ok((stdout, stderr, exit_code))
    }

    async fn sftp_list(sftp: &Sftp, path: &str) -> Result<Vec<SftpFile>> {
        let entries = sftp.readdir(PathBuf::from(path)).context("Failed to read directory")?;
        let mut files = Vec::new();
        
        for entry in entries {
            let (path_buf, stat) = entry;
            let name = path_buf.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown")
                .to_string();
            let full_path = path_buf.to_string_lossy().to_string();
            
            files.push(SftpFile {
                name: name.clone(),
                path: full_path,
                size: stat.size.unwrap_or(0),
                is_dir: stat.file_type().is_dir(),
                is_symlink: stat.file_type().is_symlink(),
                permissions: stat.perm.unwrap_or(0),
                owner: stat.uid.unwrap_or(0),
                group: stat.gid.unwrap_or(0),
                modified: DateTime::from_timestamp(stat.mtime.unwrap_or(0) as i64, 0)
                    .unwrap_or_else(|| Local::now()),
                accessed: DateTime::from_timestamp(stat.atime.unwrap_or(0) as i64, 0)
                    .unwrap_or_else(|| Local::now()),
            });
        }
        
        Ok(files)
    }

    async fn sftp_read(sftp: &Sftp, path: &str) -> Result<Vec<u8>> {
        let mut file = sftp.open(PathBuf::from(path)).context("Failed to open file")?;
        let mut contents = Vec::new();
        std::io::Read::read_to_end(&mut file, &mut contents).context("Failed to read file")?;
        Ok(contents)
    }

    async fn sftp_write(sftp: &Sftp, path: &str, data: &[u8]) -> Result<()> {
        let mut file = sftp.create(PathBuf::from(path)).context("Failed to create file")?;
        std::io::Write::write_all(&mut file, data).context("Failed to write file")?;
        Ok(())
    }

    pub async fn disconnect(&self, session_id: &str) -> Result<()> {
        let mut sessions = self.sessions.lock().await;
        if let Some(mut session) = sessions.remove(session_id) {
            session.tx.send(SshMessage::Close).ok();
        }
        Ok(())
    }

    pub async fn exec_command(&self, session_id: &str, command: &str) -> Result<(String, String, i32)> {
        let sessions = self.sessions.lock().await;
        if let Some(active) = sessions.get(session_id) {
            let (tx, rx) = tokio::sync::oneshot::channel();
            active.tx.send(SshMessage::ExecCommand { 
                command: command.to_string(), 
                respond: tx 
            }).map_err(|_| anyhow::anyhow!("Canal cerrado"))?;
            rx.await.unwrap_or_else(|e| Err(anyhow::anyhow!(e)))
        } else {
            Err(anyhow::anyhow!("Sesión no encontrada"))
        }
    }

    pub async fn sftp_list(&self, session_id: &str, path: &str) -> Result<Vec<SftpFile>> {
        let sessions = self.sessions.lock().await;
        if let Some(active) = sessions.get(session_id) {
            let (tx, rx) = tokio::sync::oneshot::channel();
            active.tx.send(SshMessage::SftpList { 
                path: path.to_string(), 
                respond: tx 
            }).map_err(|_| anyhow::anyhow!("Canal cerrado"))?;
            rx.await.unwrap_or_else(|e| Err(anyhow::anyhow!(e)))
        } else {
            Err(anyhow::anyhow!("Sesión no encontrada"))
        }
    }

    pub async fn sftp_read(&self, session_id: &str, path: &str) -> Result<Vec<u8>> {
        let sessions = self.sessions.lock().await;
        if let Some(active) = sessions.get(session_id) {
            let (tx, rx) = tokio::sync::oneshot::channel();
            active.tx.send(SshMessage::SftpRead { 
                path: path.to_string(), 
                respond: tx 
            }).map_err(|_| anyhow::anyhow!("Canal cerrado"))?;
            rx.await.unwrap_or_else(|e| Err(anyhow::anyhow!(e)))
        } else {
            Err(anyhow::anyhow!("Sesión no encontrada"))
        }
    }

    pub async fn sftp_write(&self, session_id: &str, path: &str, data: Vec<u8>) -> Result<()> {
        let sessions = self.sessions.lock().await;
        if let Some(active) = sessions.get(session_id) {
            let (tx, rx) = tokio::sync::oneshot::channel();
            active.tx.send(SshMessage::SftpWrite { 
                path: path.to_string(), 
                data, 
                respond: tx 
            }).map_err(|_| anyhow::anyhow!("Canal cerrado"))?;
            rx.await.unwrap_or_else(|e| Err(anyhow::anyhow!(e)))
        } else {
            Err(anyhow::anyhow!("Sesión no encontrada"))
        }
    }

    pub async fn sftp_download(&self, session_id: &str, remote_path: &str, local_path: &str) -> Result<()> {
        let data = self.sftp_read(session_id, remote_path).await?;
        tokio::fs::write(local_path, data).await.context("Failed to write local file")?;
        Ok(())
    }

    pub async fn sftp_upload(&self, session_id: &str, local_path: &str, remote_path: &str) -> Result<()> {
        let data = tokio::fs::read(local_path).await.context("Failed to read local file")?;
        self.sftp_write(session_id, remote_path, data).await
    }

    pub async fn test_connection(&self, config: &SshHostConfig) -> Result<bool> {
        match Self::establish_connection(config.clone()).await {
            Ok((session, _)) => {
                drop(session);
                Ok(true)
            }
            Err(_) => Ok(false),
        }
    }

    async fn save_hosts(&self) -> Result<()> {
        // Implementation would save to store
        Ok(())
    }
}