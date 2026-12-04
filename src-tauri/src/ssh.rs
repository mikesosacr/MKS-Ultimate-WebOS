//! Cliente SSH/SFTP nativo — implementado con `russh` (SSH puro en Rust).
//!
//! Ventajas frente a libssh2/openssl:
//! - Sin dependencias de C, Perl ni NASM → compila en cualquier plataforma
//! - Async nativo con Tokio
//! - Soporta SFTP, ejecución de comandos y túneles de puerto

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use chrono::{DateTime, Local};
use russh::client::{self, Config as ClientConfig, Handle};
use russh::keys::{load_secret_key, PrivateKey, PrivateKeyWithHashAlg, PublicKeyOrCertificate};
use russh::{ChannelMsg, Disconnect};
use russh_sftp::client::SftpSession;
use russh_sftp::protocol::OpenFlags;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::Mutex;
use uuid::Uuid;

// ─────────────────────────────────────────────────────────────────────────────
// TIPOS PÚBLICOS
// ─────────────────────────────────────────────────────────────────────────────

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

// ─────────────────────────────────────────────────────────────────────────────
// HANDLER
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
struct SshClientHandler {
    /// Huella de la clave pública del servidor (para mostrar en la UI).
    server_fingerprint: Arc<Mutex<Option<String>>>,
}

impl client::Handler for SshClientHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        server_public_key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        // En producción se debería validar contra `known_hosts`.
        // Aquí registramos la huella para que el usuario pueda verificarla.
        if let Ok(mut fp) = self.server_fingerprint.try_lock() {
            *fp = Some(format!("{server_public_key:?}"));
        }
        Ok(true)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// SESIÓN ACTIVA
// ─────────────────────────────────────────────────────────────────────────────

type SshHandle = Handle<SshClientHandler>;

struct ActiveSshSession {
    session: SshSession,
    handle: Arc<Mutex<SshHandle>>,
    sftp: Arc<Mutex<Option<SftpSession>>>,
}

pub struct SshManager {
    hosts: Arc<Mutex<HashMap<String, SshHost>>>,
    sessions: Arc<Mutex<HashMap<String, ActiveSshSession>>>,
}

impl SshManager {
    pub fn new() -> Self {
        Self {
            hosts: Arc::new(Mutex::new(HashMap::new())),
            sessions: Arc::new(Mutex::new(HashMap::new())),
        }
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

    /// Abre una conexión SSH y la deja lista para comandos y SFTP.
    pub async fn connect(&self, host_id: &str) -> Result<String> {
        let host = {
            let hosts = self.hosts.lock().await;
            hosts
                .get(host_id)
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("Host no encontrado"))?
        };

        {
            let mut hosts = self.hosts.lock().await;
            if let Some(h) = hosts.get_mut(host_id) {
                h.status = SshHostStatus::Connecting;
            }
        }

        match Self::establish_connection(host.config.clone()).await {
            Ok((handle, fingerprint)) => {
                let session_id = Uuid::new_v4().to_string();
                let session = SshSession {
                    id: session_id.clone(),
                    host_id: host_id.to_string(),
                    status: SshSessionStatus::Active,
                    created_at: Local::now(),
                    last_activity: Local::now(),
                };

                let active = ActiveSshSession {
                    session,
                    handle: Arc::new(Mutex::new(handle)),
                    sftp: Arc::new(Mutex::new(None)),
                };

                self.sessions.lock().await.insert(session_id.clone(), active);

                {
                    let mut hosts = self.hosts.lock().await;
                    if let Some(h) = hosts.get_mut(host_id) {
                        h.status = SshHostStatus::Connected;
                        h.last_connected = Some(Local::now());
                        h.fingerprint = fingerprint;
                    }
                }

                Ok(session_id)
            }
            Err(e) => {
                let mut hosts = self.hosts.lock().await;
                if let Some(h) = hosts.get_mut(host_id) {
                    h.status = SshHostStatus::Error(e.to_string());
                }
                Err(e)
            }
        }
    }

    async fn establish_connection(config: SshHostConfig) -> Result<(SshHandle, Option<String>)> {
        let timeout = Duration::from_secs(config.timeout.unwrap_or(10).max(5));

        let client_config = ClientConfig {
            inactivity_timeout: Some(Duration::from_secs(3600)),
            ..Default::default()
        };

        let handler = SshClientHandler {
            server_fingerprint: Arc::new(Mutex::new(None)),
        };
        let fingerprint_slot = handler.server_fingerprint.clone();

        let mut handle = tokio::time::timeout(
            timeout,
            client::connect(Arc::new(client_config), (config.host.as_str(), config.port), handler),
        )
        .await
        .context("Timeout al conectar con el servidor SSH")?
        .context("No se pudo establecer la conexión SSH")?;

        // Autenticación
        let auth_result = match config.auth_type.as_str() {
            "password" => {
                let password = config
                    .password
                    .ok_or_else(|| anyhow::anyhow!("Contraseña requerida para la autenticación"))?;
                handle
                    .authenticate_password(&config.username, &password)
                    .await
                    .context("Error en la autenticación por contraseña")?
            }
            _ => {
                let key_path = config
                    .key_path
                    .ok_or_else(|| anyhow::anyhow!("Ruta de llave privada requerida"))?;
                let key = Self::load_private_key(&key_path, config.key_passphrase.as_deref())?;

                // `best_supported_rsa_hash` devuelve `Option<Option<HashAlg>>`;
                // `PrivateKeyWithHashAlg::new` espera `Option<HashAlg>`.
                let hash_alg = handle
                    .best_supported_rsa_hash()
                    .await
                    .unwrap_or(None)
                    .flatten();
                let key = Arc::new(key);
                let private_key = PrivateKeyWithHashAlg::new(key, hash_alg);
                handle
                    .authenticate_publickey(&config.username, private_key)
                    .await
                    .context("Error en la autenticación por llave pública")?
            }
        };

        if !auth_result.success() {
            return Err(anyhow::anyhow!("Autenticación SSH rechazada por el servidor"));
        }

        let fingerprint = fingerprint_slot.try_lock().ok().and_then(|fp| fp.clone());

        Ok((handle, fingerprint))
    }

    /// Carga una llave privada, descifrándola si tiene passphrase.
    fn load_private_key(path: &str, passphrase: Option<&str>) -> Result<PrivateKey> {
        let expanded = Self::expand_tilde(path);
        let p = Path::new(&expanded);

        if !p.exists() {
            return Err(anyhow::anyhow!(
                "Archivo de llave privada no encontrado: {}",
                p.display()
            ));
        }

        match load_secret_key(p, passphrase) {
            Ok(key) => Ok(key),
            Err(_) if passphrase.is_some() => {
                // Reintento sin passphrase (llaves sin cifrar).
                load_secret_key(p, None).context("No se pudo cargar la llave privada (passphrase incorrecta)")
            }
            Err(e) => Err(anyhow::anyhow!("No se pudo cargar la llave privada: {e}")),
        }
    }

    fn expand_tilde(path: &str) -> String {
        if let Some(rest) = path.strip_prefix("~/") {
            if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
                return format!("{home}/{rest}");
            }
        }
        path.to_string()
    }

    pub async fn disconnect(&self, session_id: &str) -> Result<()> {
        let session = self.sessions.lock().await.remove(session_id);
        if let Some(active) = session {
            let handle = active.handle.lock().await;
            let _ = handle
                .disconnect(Disconnect::ByApplication, "", "English")
                .await;
        }
        Ok(())
    }

    /// Ejecuta un comando remoto y devuelve (stdout, stderr, exit_code).
    pub async fn exec_command(
        &self,
        session_id: &str,
        command: &str,
    ) -> Result<(String, String, i32)> {
        let (handle, sftp) = {
            let sessions = self.sessions.lock().await;
            let active = sessions
                .get(session_id)
                .ok_or_else(|| anyhow::anyhow!("Sesión SSH no encontrada"))?;
            (active.handle.clone(), active.sftp.clone())
        };

        // Cerramos cualquier sesión SFTP previa para no dejar el subsistema colgado.
        {
            let mut guard = sftp.lock().await;
            guard.take();
        }

        let mut handle = handle.lock().await;
        let mut channel = handle
            .channel_open_session()
            .await
            .context("No se pudo abrir el canal SSH")?;

        channel
            .exec(true, command)
            .await
            .context("No se pudo ejecutar el comando remoto")?;

        let mut stdout = String::new();
        let mut stderr = String::new();
        let mut exit_code: i32 = -1;

        while let Some(msg) = channel.wait().await {
            match msg {
                ChannelMsg::Data { data } => {
                    stdout.push_str(&String::from_utf8_lossy(&data));
                }
                ChannelMsg::ExtendedData { data, .. } => {
                    stderr.push_str(&String::from_utf8_lossy(&data));
                }
                ChannelMsg::ExitStatus { exit_status } => {
                    exit_code = exit_status as i32;
                }
                ChannelMsg::Close { .. } => break,
                _ => {}
            }
        }

        Ok((stdout, stderr, exit_code))
    }

    // ── SFTP ────────────────────────────────────────────────────────────────

    /// Devuelve (o crea) la sesión SFTP asociada a una sesión SSH.
    async fn ensure_sftp(&self, session_id: &str) -> Result<Arc<Mutex<Option<SftpSession>>>> {
        let (handle, sftp_slot) = {
            let sessions = self.sessions.lock().await;
            let active = sessions
                .get(session_id)
                .ok_or_else(|| anyhow::anyhow!("Sesión SSH no encontrada"))?;
            (active.handle.clone(), active.sftp.clone())
        };

        // Reutilizamos la sesión SFTP existente si sigue viva.
        {
            let mut guard = sftp_slot.lock().await;
            let alive = match guard.as_mut() {
                Some(existing) => existing.metadata(".").await.is_ok(),
                None => false,
            };
            if alive {
                drop(guard);
                return Ok(sftp_slot);
            }
            *guard = None;
        }

        let mut handle = handle.lock().await;
        let channel = handle
            .channel_open_session()
            .await
            .context("No se pudo abrir el canal para SFTP")?;

        channel
            .request_subsystem(true, "sftp")
            .await
            .context("El servidor no soporta el subsistema SFTP")?;

        let sftp = SftpSession::new(channel.into_stream())
            .await
            .context("No se pudo inicializar la sesión SFTP")?;

        {
            let mut guard = sftp_slot.lock().await;
            *guard = Some(sftp);
        }

        Ok(sftp_slot)
    }

    pub async fn sftp_list(&self, session_id: &str, path: &str) -> Result<Vec<SftpFile>> {
        let slot = self.ensure_sftp(session_id).await?;
        let mut guard = slot.lock().await;
        let sftp = guard
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("Sesión SFTP no disponible"))?;

        let entries = sftp
            .read_dir(path)
            .await
            .with_context(|| format!("No se pudo leer el directorio remoto: {path}"))?;

        let mut files = Vec::new();

        // `read_dir` devuelve un iterador síncrono sobre las entradas remotas.
        for entry in entries {
            let name = entry.file_name();
            if name == "." || name == ".." {
                continue;
            }

            let full_path = format!("{}/{}", path.trim_end_matches('/'), name);

            // `metadata` sigue symlinks; `symlink_metadata` no.
            let meta = match sftp.symlink_metadata(&full_path).await {
                Ok(m) => m,
                Err(_) => match sftp.metadata(&full_path).await {
                    Ok(m) => m,
                    Err(_) => continue,
                },
            };

            let is_symlink = sftp
                .symlink_metadata(&full_path)
                .await
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false);

            files.push(SftpFile {
                name: name.clone(),
                path: full_path,
                size: meta.size.unwrap_or(0),
                is_dir: meta.file_type().is_dir(),
                is_symlink,
                permissions: meta.permissions.unwrap_or(0),
                owner: meta.uid.unwrap_or(0),
                group: meta.gid.unwrap_or(0),
                modified: meta
                    .modified()
                    .map(|t| {
                        let secs = t
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_secs() as i64)
                            .unwrap_or(0);
                        DateTime::from_timestamp(secs, 0)
                            .map(|d| d.with_timezone(&Local))
                            .unwrap_or_else(|| Local::now())
                    })
                    .unwrap_or_else(|_| Local::now()),
                accessed: meta
                    .accessed()
                    .map(|t| {
                        let secs = t
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_secs() as i64)
                            .unwrap_or(0);
                        DateTime::from_timestamp(secs, 0)
                            .map(|d| d.with_timezone(&Local))
                            .unwrap_or_else(|| Local::now())
                    })
                    .unwrap_or_else(|_| Local::now()),
            });
        }

        // Directorios primero, luego archivos, orden alfabético.
        files.sort_by(|a, b| {
            match (a.is_dir, b.is_dir) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            }
        });

        Ok(files)
    }

    pub async fn sftp_read(&self, session_id: &str, path: &str) -> Result<Vec<u8>> {
        let slot = self.ensure_sftp(session_id).await?;
        let mut guard = slot.lock().await;
        let sftp = guard
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("Sesión SFTP no disponible"))?;

        let mut file = sftp
            .open(path)
            .await
            .with_context(|| format!("No se pudo abrir el archivo remoto: {path}"))?;

        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer)
            .await
            .context("Error leyendo el archivo remoto")?;

        Ok(buffer)
    }

    pub async fn sftp_write(&self, session_id: &str, path: &str, data: Vec<u8>) -> Result<()> {
        let slot = self.ensure_sftp(session_id).await?;
        let mut guard = slot.lock().await;
        let sftp = guard
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("Sesión SFTP no disponible"))?;

        let mut file = sftp
            .open_with_flags(
                path,
                OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE,
            )
            .await
            .with_context(|| format!("No se pudo crear el archivo remoto: {path}"))?;

        file.write_all(&data)
            .await
            .context("Error escribiendo el archivo remoto")?;
        file.flush().await.ok();

        Ok(())
    }

    pub async fn sftp_download(&self, session_id: &str, remote_path: &str, local_path: &str) -> Result<()> {
        let data = self.sftp_read(session_id, remote_path).await?;
        tokio::fs::write(local_path, data)
            .await
            .with_context(|| format!("No se pudo escribir el archivo local: {local_path}"))?;
        Ok(())
    }

    pub async fn sftp_upload(&self, session_id: &str, local_path: &str, remote_path: &str) -> Result<()> {
        let data = tokio::fs::read(local_path)
            .await
            .with_context(|| format!("No se pudo leer el archivo local: {local_path}"))?;
        self.sftp_write(session_id, remote_path, data).await
    }

    pub async fn test_connection(&self, config: &SshHostConfig) -> Result<bool> {
        match Self::establish_connection(config.clone()).await {
            Ok((handle, _)) => {
                let mut handle = handle;
                let _ = handle
                    .disconnect(Disconnect::ByApplication, "", "English")
                    .await;
                Ok(true)
            }
            Err(_) => Ok(false),
        }
    }

    async fn save_hosts(&self) -> Result<()> {
        // La persistencia de hosts se hace desde el frontend (store de Tauri).
        Ok(())
    }
}

/// Resuelve la ruta de un archivo remoto, asegurando que usa separadores POSIX.
pub fn normalize_remote_path(path: &str) -> String {
    let p = path.trim();
    if p.is_empty() {
        "/".to_string()
    } else if p.starts_with('/') {
        p.to_string()
    } else {
        format!("/{p}")
    }
}

/// Helper para construir rutas de descarga locales.
pub fn local_download_path(drives: &[String], file_name: &str) -> PathBuf {
    let base = drives
        .first()
        .map(|d| d.trim_end_matches(['\\', '/']))
        .unwrap_or("C:");
    PathBuf::from(format!("{base}/Downloads/{file_name}"))
}
