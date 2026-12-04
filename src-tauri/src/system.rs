//! Monitor del sistema en tiempo real — CPU, RAM, Swap, discos, red, temperaturas y procesos.
//!
//! Usa `sysinfo` 0.33, donde discos, redes y componentes son structs
//! independientes (`Disks`, `Networks`, `Components`) en lugar de métodos de
//! `System`.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use sysinfo::{Components, Disks, Networks, Pid, ProcessesToUpdate, System};
use tauri::async_runtime::{self, Mutex as AsyncMutex};
use tokio::time::interval;

// ─────────────────────────────────────────────────────────────────────────────
// TIPOS
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemStats {
    pub cpu: CpuStats,
    pub memory: MemoryStats,
    pub swap: MemoryStats,
    pub disks: Vec<DiskStats>,
    pub networks: Vec<NetworkStats>,
    pub components: Vec<ComponentStats>,
    pub processes: Vec<ProcessInfo>,
    pub uptime: u64,
    pub boot_time: DateTime<Local>,
    pub load_average: LoadAverage,
    pub timestamp: DateTime<Local>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuStats {
    pub global_usage: f32,
    pub per_core: Vec<f32>,
    pub core_count: usize,
    pub frequency_mhz: u64,
    pub vendor_id: String,
    pub brand: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryStats {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub available: u64,
    pub usage_percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskStats {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub usage_percent: f32,
    pub is_removable: bool,
    pub read_bytes: u64,
    pub write_bytes: u64,
    pub read_ops: u64,
    pub write_ops: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkStats {
    pub interface: String,
    pub received: u64,
    pub transmitted: u64,
    pub received_packets: u64,
    pub transmitted_packets: u64,
    pub errors_received: u64,
    pub errors_transmitted: u64,
    pub speed: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentStats {
    pub name: String,
    pub temperature: f32,
    pub max_temperature: Option<f32>,
    pub critical_temperature: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cmd: Vec<String>,
    pub cpu_usage: f32,
    pub memory: u64,
    pub virtual_memory: u64,
    pub status: String,
    pub user: Option<String>,
    pub start_time: DateTime<Local>,
    pub parent_pid: Option<u32>,
    pub read_bytes: u64,
    pub write_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadAverage {
    pub one: f64,
    pub five: f64,
    pub fifteen: f64,
}

// ─────────────────────────────────────────────────────────────────────────────
// MONITOR
// ─────────────────────────────────────────────────────────────────────────────

pub struct SystemMonitor {
    system: Arc<AsyncMutex<System>>,
    disks: Arc<AsyncMutex<Disks>>,
    networks: Arc<AsyncMutex<Networks>>,
    components: Arc<AsyncMutex<Components>>,
    last_network: Arc<AsyncMutex<HashMap<String, (u64, u64)>>>,
    last_disk: Arc<AsyncMutex<HashMap<String, (u64, u64)>>>,
    last_update: Arc<AsyncMutex<Option<std::time::Instant>>>,
}

impl SystemMonitor {
    pub fn new() -> Self {
        let mut system = System::new();
        system.refresh_cpu_usage();
        system.refresh_memory();
        system.refresh_processes(ProcessesToUpdate::All, true);

        Self {
            system: Arc::new(AsyncMutex::new(system)),
            disks: Arc::new(AsyncMutex::new(Disks::new_with_refreshed_list())),
            networks: Arc::new(AsyncMutex::new(Networks::new_with_refreshed_list())),
            components: Arc::new(AsyncMutex::new(Components::new_with_refreshed_list())),
            last_network: Arc::new(AsyncMutex::new(HashMap::new())),
            last_disk: Arc::new(AsyncMutex::new(HashMap::new())),
            last_update: Arc::new(AsyncMutex::new(None)),
        }
    }

    pub async fn get_stats(&self) -> Result<SystemStats> {
        {
            let mut system = self.system.lock().await;
            system.refresh_cpu_usage();
            system.refresh_memory();
            system.refresh_processes(ProcessesToUpdate::All, true);
        }
        self.disks.lock().await.refresh(true);
        self.networks.lock().await.refresh(true);
        self.components.lock().await.refresh(true);

        let now = std::time::Instant::now();
        let mut last_update = self.last_update.lock().await;
        let delta = if let Some(last) = *last_update {
            now.duration_since(last).as_secs_f32().max(0.001)
        } else {
            1.0
        };
        *last_update = Some(now);
        drop(last_update);

        let system = self.system.lock().await;
        let cpu = Self::get_cpu_stats(&system);
        let memory = Self::get_memory_stats(&system);
        let swap = Self::get_swap_stats(&system);
        let processes = Self::get_process_list(&system);
        drop(system);

        let disks = {
            let guard = self.disks.lock().await;
            Self::get_disk_stats(&guard)
        };
        let networks = {
            let guard = self.networks.lock().await;
            Self::get_network_stats(&self, &guard, delta).await
        };
        let components = {
            let guard = self.components.lock().await;
            Self::get_component_stats(&guard)
        };

        Ok(SystemStats {
            cpu,
            memory,
            swap,
            disks,
            networks,
            components,
            processes,
            uptime: System::uptime(),
            boot_time: Local::now() - chrono::Duration::seconds(System::uptime() as i64),
            load_average: Self::get_load_average(),
            timestamp: Local::now(),
        })
    }

    fn get_cpu_stats(system: &System) -> CpuStats {
        let per_core: Vec<f32> = system.cpus().iter().map(|c| c.cpu_usage()).collect();
        let global_usage = if per_core.is_empty() {
            0.0
        } else {
            per_core.iter().sum::<f32>() / per_core.len() as f32
        };

        let cpu = system.cpus().first();

        CpuStats {
            global_usage,
            per_core,
            core_count: system.cpus().len(),
            frequency_mhz: cpu.map(|c| c.frequency()).unwrap_or(0),
            vendor_id: cpu.map(|c| c.vendor_id().to_string()).unwrap_or_default(),
            brand: cpu.map(|c| c.brand().to_string()).unwrap_or_default(),
        }
    }

    fn get_memory_stats(system: &System) -> MemoryStats {
        let total = system.total_memory();
        let used = system.used_memory();
        MemoryStats {
            total,
            used,
            free: system.free_memory(),
            available: system.available_memory(),
            usage_percent: if total > 0 {
                (used as f32 / total as f32) * 100.0
            } else {
                0.0
            },
        }
    }

    fn get_swap_stats(system: &System) -> MemoryStats {
        let total = system.total_swap();
        let used = system.used_swap();
        MemoryStats {
            total,
            used,
            free: system.free_swap(),
            available: system.free_swap(),
            usage_percent: if total > 0 {
                (used as f32 / total as f32) * 100.0
            } else {
                0.0
            },
        }
    }

    fn get_disk_stats(disks: &Disks) -> Vec<DiskStats> {
        disks
            .list()
            .iter()
            .map(|disk| {
                let total = disk.total_space();
                let free = disk.available_space();
                let used = total.saturating_sub(free);

                DiskStats {
                    name: disk.name().to_string_lossy().to_string(),
                    mount_point: disk.mount_point().to_string_lossy().to_string(),
                    file_system: disk.file_system().to_string_lossy().to_string(),
                    total,
                    used,
                    free,
                    usage_percent: if total > 0 {
                        (used as f32 / total as f32) * 100.0
                    } else {
                        0.0
                    },
                    is_removable: disk.is_removable(),
                    read_bytes: 0,
                    write_bytes: 0,
                    read_ops: 0,
                    write_ops: 0,
                }
            })
            .collect()
    }

    async fn get_network_stats(
        &self,
        networks: &Networks,
        delta: f32,
    ) -> Vec<NetworkStats> {
        let mut last = self.last_network.lock().await;
        let mut out = Vec::new();

        for data in networks.list() {
            let interface = data.0.clone();
            let net = data.1;
            let received = net.total_received();
            let transmitted = net.total_transmitted();

            let speed = match last.get(&interface) {
                Some((last_r, last_t)) => {
                    let d_r = received.saturating_sub(*last_r);
                    let d_t = transmitted.saturating_sub(*last_t);
                    ((d_r + d_t) as f32 / delta * 8.0) as u64
                }
                None => 0,
            };

            out.push(NetworkStats {
                interface: interface.clone(),
                received,
                transmitted,
                received_packets: net.total_packets_received(),
                transmitted_packets: net.total_packets_transmitted(),
                errors_received: net.total_errors_on_received(),
                errors_transmitted: net.total_errors_on_transmitted(),
                speed,
            });

            last.insert(interface, (received, transmitted));
        }

        out
    }

    fn get_component_stats(components: &Components) -> Vec<ComponentStats> {
        components
            .list()
            .iter()
            .map(|c| ComponentStats {
                name: c.label().to_string(),
                temperature: c.temperature().unwrap_or(0.0),
                max_temperature: None,
                critical_temperature: None,
            })
            .collect()
    }

    fn get_process_list(system: &System) -> Vec<ProcessInfo> {
        let mut processes: Vec<ProcessInfo> = system
            .processes()
            .iter()
            .map(|(_, p)| {
                let disk = p.disk_usage();
                ProcessInfo {
                    pid: p.pid().as_u32(),
                    name: p.name().to_string_lossy().to_string(),
                    cmd: p
                        .cmd()
                        .iter()
                        .map(|s| s.to_string_lossy().to_string())
                        .collect(),
                    cpu_usage: p.cpu_usage(),
                    memory: p.memory(),
                    virtual_memory: p.virtual_memory(),
                    status: format!("{:?}", p.status()),
                    user: Self::get_process_user(p.pid()),
                    start_time: Local::now() - chrono::Duration::seconds(p.start_time() as i64),
                    parent_pid: p.parent().map(|p| p.as_u32()),
                    read_bytes: disk.total_read_bytes,
                    write_bytes: disk.total_written_bytes,
                }
            })
            .collect();

        processes.sort_by(|a, b| {
            b.cpu_usage
                .partial_cmp(&a.cpu_usage)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        processes.into_iter().take(50).collect()
    }

    fn get_process_user(pid: Pid) -> Option<String> {
        #[cfg(not(target_os = "windows"))]
        {
            use std::process::Command;
            let output = Command::new("ps")
                .args(["-o", "user=", "-p", &pid.to_string()])
                .output()
                .ok()?;
            let user = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if user.is_empty() {
                None
            } else {
                Some(user)
            }
        }
        #[cfg(target_os = "windows")]
        {
            let _ = pid;
            None
        }
    }

    fn get_load_average() -> LoadAverage {
        #[cfg(target_os = "linux")]
        if let Ok(content) = std::fs::read_to_string("/proc/loadavg") {
            let parts: Vec<&str> = content.split_whitespace().collect();
            if parts.len() >= 3 {
                return LoadAverage {
                    one: parts[0].parse().unwrap_or(0.0),
                    five: parts[1].parse().unwrap_or(0.0),
                    fifteen: parts[2].parse().unwrap_or(0.0),
                };
            }
        }

        LoadAverage {
            one: 0.0,
            five: 0.0,
            fifteen: 0.0,
        }
    }

    pub async fn get_processes(&self) -> Result<Vec<ProcessInfo>> {
        let mut system = self.system.lock().await;
        system.refresh_processes(ProcessesToUpdate::All, true);
        Ok(Self::get_process_list(&system))
    }

    pub async fn kill_process(&self, pid: u32) -> Result<bool> {
        let mut system = self.system.lock().await;
        system.refresh_processes(ProcessesToUpdate::All, true);
        if let Some(process) = system.process(Pid::from_u32(pid)) {
            Ok(process.kill())
        } else {
            Ok(false)
        }
    }

    /// Emite estadísticas periódicamente mediante el callback proporcionado.
    pub async fn start_monitoring(
        &self,
        interval_ms: u64,
        callback: impl Fn(SystemStats) + Send + 'static,
    ) {
        let monitor = self.clone();
        async_runtime::spawn(async move {
            let mut ticker = interval(Duration::from_millis(interval_ms));
            loop {
                ticker.tick().await;
                if let Ok(stats) = monitor.get_stats().await {
                    callback(stats);
                }
            }
        });
    }
}

impl Clone for SystemMonitor {
    fn clone(&self) -> Self {
        Self {
            system: self.system.clone(),
            disks: self.disks.clone(),
            networks: self.networks.clone(),
            components: self.components.clone(),
            last_network: self.last_network.clone(),
            last_disk: self.last_disk.clone(),
            last_update: self.last_update.clone(),
        }
    }
}

impl Default for SystemMonitor {
    fn default() -> Self {
        Self::new()
    }
}
