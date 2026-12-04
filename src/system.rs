//! System Monitor - Real-time system statistics (CPU, RAM, Disk, Network, GPU)

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use sysinfo::{System, SystemExt, ProcessExt, CpuExt, DiskExt, NetworkExt, ComponentExt, Pid};
use tauri::async_runtime::{self, Mutex as AsyncMutex};
use tokio::time::interval;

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
    pub speed: u64, // bits per second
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

pub struct SystemMonitor {
    system: Arc<AsyncMutex<System>>,
    last_network: Arc<AsyncMutex<HashMap<String, (u64, u64)>>>,
    last_disk: Arc<AsyncMutex<HashMap<String, (u64, u64)>>>,
    last_update: Arc<AsyncMutex<Option<std::time::Instant>>>,
}

impl SystemMonitor {
    pub fn new() -> Self {
        let mut system = System::new_all();
        system.refresh_all();
        
        Self {
            system: Arc::new(AsyncMutex::new(system)),
            last_network: Arc::new(AsyncMutex::new(HashMap::new())),
            last_disk: Arc::new(AsyncMutex::new(HashMap::new())),
            last_update: Arc::new(AsyncMutex::new(None)),
        }
    }

    pub async fn get_stats(&self) -> Result<SystemStats> {
        let mut system = self.system.lock().await;
        system.refresh_all();

        let now = std::time::Instant::now();
        let mut last_update = self.last_update.lock().await;
        let delta = if let Some(last) = *last_update {
            now.duration_since(last).as_secs_f32().max(0.001)
        } else {
            1.0
        };
        *last_update = Some(now);

        // CPU
        let cpu_stats = self.get_cpu_stats(&system).await;
        
        // Memory
        let memory = MemoryStats {
            total: system.total_memory(),
            used: system.used_memory(),
            free: system.free_memory(),
            available: system.available_memory(),
            usage_percent: (system.used_memory() as f32 / system.total_memory() as f32) * 100.0,
        };
        
        let swap = MemoryStats {
            total: system.total_swap(),
            used: system.used_swap(),
            free: system.free_swap(),
            available: system.free_swap(),
            usage_percent: if system.total_swap() > 0 {
                (system.used_swap() as f32 / system.total_swap() as f32) * 100.0
            } else { 0.0 },
        };

        // Disks
        let disks = self.get_disk_stats(&system, &mut *self.last_disk.lock().await, delta).await;
        
        // Networks
        let networks = self.get_network_stats(&system, &mut *self.last_network.lock().await, delta).await;
        
        // Components (temperatures)
        let components = self.get_component_stats(&system).await;
        
        // Processes (top 50 by CPU)
        let processes = self.get_process_list(&system).await;

        // Load average (Linux/Unix only)
        let load_average = Self::get_load_average();

        Ok(SystemStats {
            cpu: cpu_stats,
            memory,
            swap,
            disks,
            networks,
            components,
            processes,
            uptime: System::uptime(),
            boot_time: Local::now() - chrono::Duration::seconds(System::uptime() as i64),
            load_average,
            timestamp: Local::now(),
        })
    }

    async fn get_cpu_stats(&self, system: &System) -> CpuStats {
        system.refresh_cpu();
        
        let per_core: Vec<f32> = system.cpus().iter().map(|c| c.cpu_usage()).collect();
        let global_usage = per_core.iter().sum::<f32>() / per_core.len().max(1) as f32;
        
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

    async fn get_disk_stats(
        &self,
        system: &System,
        last_disk: &mut HashMap<String, (u64, u64)>,
        delta: f32,
    ) -> Vec<DiskStats> {
        system.refresh_disks();
        
        let mut disks = Vec::new();
        for disk in system.disks() {
            let name = disk.name().to_string_lossy().to_string();
            let mount_point = disk.mount_point().to_string_lossy().to_string();
            let file_system = String::from_utf8_lossy(disk.file_system()).to_string();
            
            let total = disk.total_space();
            let available = disk.available_space();
            let used = total - available;
            
            let (mut read_bytes, mut write_bytes) = (0u64, 0u64);
            if let Some((last_read, last_write)) = last_disk.get(&name) {
                // Note: sysinfo doesn't provide per-disk I/O stats directly
                // This would need platform-specific code
            }
            
            disks.push(DiskStats {
                name: name.clone(),
                mount_point,
                file_system,
                total,
                used,
                free: available,
                usage_percent: if total > 0 { (used as f32 / total as f32) * 100.0 } else { 0.0 },
                is_removable: disk.is_removable(),
                read_bytes: 0,
                write_bytes: 0,
                read_ops: 0,
                write_ops: 0,
            });
            
            // Update last values (would need actual I/O counters)
            last_disk.insert(name, (read_bytes, write_bytes));
        }
        disks
    }

    async fn get_network_stats(
        &self,
        system: &System,
        last_network: &mut HashMap<String, (u64, u64)>,
        delta: f32,
    ) -> Vec<NetworkStats> {
        system.refresh_networks();
        
        let mut networks = Vec::new();
        for (interface, data) in system.networks() {
            let received = data.total_received();
            let transmitted = data.total_transmitted();
            
            let (speed, last_recv, last_trans) = if let Some((last_r, last_t)) = last_network.get(interface) {
                let speed = ((received.saturating_sub(*last_r) + transmitted.saturating_sub(*last_t)) as f32 / delta * 8.0) as u64;
                (speed, *last_r, *last_t)
            } else {
                (0, received, transmitted)
            };
            
            networks.push(NetworkStats {
                interface: interface.clone(),
                received,
                transmitted,
                received_packets: data.total_packets_received(),
                transmitted_packets: data.total_packets_transmitted(),
                errors_received: data.total_errors_on_received(),
                errors_transmitted: data.total_errors_on_transmitted(),
                speed,
            });
            
            last_network.insert(interface.clone(), (received, transmitted));
        }
        networks
    }

    async fn get_component_stats(&self, system: &System) -> Vec<ComponentStats> {
        system.refresh_components();
        
        system.components().iter().map(|c| ComponentStats {
            name: c.label().to_string(),
            temperature: c.temperature(),
            max_temperature: c.max_temperature(),
            critical_temperature: c.critical_temperature(),
        }).collect()
    }

    async fn get_process_list(&self, system: &System) -> Vec<ProcessInfo> {
        system.refresh_processes();
        
        let mut processes: Vec<ProcessInfo> = system.processes().values()
            .filter_map(|p| {
                let cpu = p.cpu_usage();
                let mem = p.memory();
                let vmem = p.virtual_memory();
                
                Some(ProcessInfo {
                    pid: p.pid().as_u32(),
                    name: p.name().to_string(),
                    cmd: p.cmd().iter().map(|s| s.to_string_lossy().to_string()).collect(),
                    cpu_usage: cpu,
                    memory: mem,
                    virtual_memory: vmem,
                    status: format!("{:?}", p.status()),
                    user: Self::get_process_user(p.pid()),
                    start_time: Local::now() - chrono::Duration::seconds(p.start_time() as i64),
                    parent_pid: p.parent().map(|p| p.as_u32()),
                    read_bytes: p.disk_usage().total_read_bytes,
                    write_bytes: p.disk_usage().total_written_bytes,
                })
            })
            .collect();
        
        // Sort by CPU usage descending
        processes.sort_by(|a, b| b.cpu_usage.partial_cmp(&a.cpu_usage).unwrap_or(std::cmp::Ordering::Equal));
        
        // Return top 50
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
            if user.is_empty() { None } else { Some(user) }
        }
        #[cfg(target_os = "windows")]
        {
            None // Would need WMI
        }
    }

    fn get_load_average() -> LoadAverage {
        #[cfg(not(target_os = "windows"))]
        {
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
        }
        LoadAverage { one: 0.0, five: 0.0, fifteen: 0.0 }
    }

    pub async fn get_processes(&self) -> Result<Vec<ProcessInfo>> {
        let system = self.system.lock().await;
        Ok(self.get_process_list(&system).await)
    }

    pub async fn kill_process(&self, pid: u32) -> Result<bool> {
        let system = self.system.lock().await;
        if let Some(process) = system.process(Pid::from_u32(pid)) {
            Ok(process.kill())
        } else {
            Ok(false)
        }
    }

    pub async fn start_monitoring(&self, interval_ms: u64, callback: impl Fn(SystemStats) + Send + 'static) {
        let monitor = self.clone();
        async_runtime::spawn(async move {
            let mut interval = interval(Duration::from_millis(interval_ms));
            loop {
                interval.tick().await;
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
            last_network: self.last_network.clone(),
            last_disk: self.last_disk.clone(),
            last_update: self.last_update.clone(),
        }
    }
}