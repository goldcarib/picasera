use std::time::{Duration, Instant};
use sysinfo::{Pid, System};

/// Resource monitor for extension processes
pub struct ResourceMonitor {
    system: System,
    start_time: Instant,
    max_memory_mb: u64,
    max_cpu_percent: f32,
}

impl ResourceMonitor {
    /// Creates a new resource monitor with default limits
    pub fn new() -> Self {
        Self {
            system: System::new_all(),
            start_time: Instant::now(),
            max_memory_mb: 2048, // 2 GB default (image processing needs more)
            max_cpu_percent: 400.0, // 400% CPU default (allow multi-core usage)
        }
    }
    
    /// Creates a new resource monitor with custom limits
    pub fn with_limits(max_memory_mb: u64, max_cpu_percent: f32) -> Self {
        Self {
            system: System::new_all(),
            start_time: Instant::now(),
            max_memory_mb,
            max_cpu_percent,
        }
    }
    
    /// Checks if a process is within resource limits
    pub fn check_limits(&mut self, pid: u32) -> Result<ResourceUsage, String> {
        let pid = Pid::from_u32(pid);
        self.system.refresh_process(pid);
        
        let process = self.system.process(pid)
            .ok_or("Process not found")?;
        
        let memory_mb = process.memory() / 1024 / 1024;
        let cpu_percent = process.cpu_usage();
        
        let usage = ResourceUsage {
            memory_mb,
            cpu_percent,
            elapsed: self.start_time.elapsed(),
        };
        
        if memory_mb > self.max_memory_mb {
            return Err(format!(
                "Memory limit exceeded: {} MB > {} MB",
                memory_mb, self.max_memory_mb
            ));
        }
        
        if cpu_percent > self.max_cpu_percent {
            return Err(format!(
                "CPU limit exceeded: {:.1}% > {:.1}%",
                cpu_percent, self.max_cpu_percent
            ));
        }
        
        Ok(usage)
    }
    
    /// Gets current resource usage for a process
    pub fn get_usage(&mut self, pid: u32) -> Option<ResourceUsage> {
        let pid = Pid::from_u32(pid);
        self.system.refresh_process(pid);
        
        let process = self.system.process(pid)?;
        
        Some(ResourceUsage {
            memory_mb: process.memory() / 1024 / 1024,
            cpu_percent: process.cpu_usage(),
            elapsed: self.start_time.elapsed(),
        })
    }
}

impl Default for ResourceMonitor {
    fn default() -> Self {
        Self::new()
    }
}

/// Resource usage information
#[derive(Debug, Clone)]
pub struct ResourceUsage {
    pub memory_mb: u64,
    pub cpu_percent: f32,
    pub elapsed: Duration,
}
