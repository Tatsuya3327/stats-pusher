use anyhow::{Context, Result};
use std::collections::HashMap;
use tokio::fs;

#[derive(Default, Debug, Clone)]
pub struct CpuStat {
    pub user: u64,
    pub system: u64,
    pub idle: u64,
}

#[derive(Default, Debug, Clone)]
pub struct DiskStat {
    pub sectors_read: u64,
    pub sectors_written: u64,
}

pub struct StatsContext {
    pub proc_dir: String,
    pub last_cpu: HashMap<String, CpuStat>,
    pub last_disk: HashMap<String, DiskStat>,
}

impl StatsContext {
    pub fn new(proc_dir: String) -> Self {
        Self {
            proc_dir,
            last_cpu: HashMap::new(),
            last_disk: HashMap::new(),
        }
    }

    pub async fn read_cpu_deltas(&mut self) -> Result<HashMap<String, CpuStat>> {
        let content = fs::read_to_string(format!("{}/stat", self.proc_dir)).await.context("read stat")?;
        let mut deltas = HashMap::new();
        
        for line in content.lines() {
            if line.starts_with("cpu") && line.len() > 3 && line.as_bytes()[3].is_ascii_digit() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 5 {
                    let name = parts[0].to_string();
                    let user: u64 = parts[1].parse().unwrap_or(0);
                    let system: u64 = parts[3].parse().unwrap_or(0);
                    let idle: u64 = parts[4].parse().unwrap_or(0);
                    
                    let current = CpuStat { user, system, idle };
                    if let Some(prev) = self.last_cpu.get(&name) {
                        deltas.insert(name.clone(), CpuStat {
                            user: current.user.saturating_sub(prev.user),
                            system: current.system.saturating_sub(prev.system),
                            idle: current.idle.saturating_sub(prev.idle),
                        });
                    }
                    self.last_cpu.insert(name, current);
                }
            }
        }
        Ok(deltas)
    }

    pub async fn read_mem_stats(&self) -> Result<(u64, u64)> {
        let content = fs::read_to_string(format!("{}/meminfo", self.proc_dir)).await.context("read meminfo")?;
        let mut total = 0;
        let mut available = 0;
        for line in content.lines() {
            if line.starts_with("MemTotal:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    total = parts[1].parse().unwrap_or(0);
                }
            } else if line.starts_with("MemAvailable:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    available = parts[1].parse().unwrap_or(0);
                }
            }
        }
        Ok((total, available))
    }

    pub async fn read_disk_deltas(&mut self) -> Result<HashMap<String, DiskStat>> {
        // diskstats may not exist on all systems or in some container setups
        let path = format!("{}/diskstats", self.proc_dir);
        let content = match fs::read_to_string(&path).await {
            Ok(c) => c,
            Err(_) => return Ok(HashMap::new()), // Ignore if missing
        };
        
        let mut deltas = HashMap::new();
        
        for line in content.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 10 {
                let name = parts[2];
                if name.starts_with("loop") || name.starts_with("ram") {
                    continue;
                }
                let sectors_read: u64 = parts[5].parse().unwrap_or(0);
                let sectors_written: u64 = parts[9].parse().unwrap_or(0);
                
                let current = DiskStat { sectors_read, sectors_written };
                if let Some(prev) = self.last_disk.get(name) {
                    deltas.insert(name.to_string(), DiskStat {
                        sectors_read: current.sectors_read.saturating_sub(prev.sectors_read),
                        sectors_written: current.sectors_written.saturating_sub(prev.sectors_written),
                    });
                }
                self.last_disk.insert(name.to_string(), current);
            }
        }
        Ok(deltas)
    }
}
