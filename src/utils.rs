use sysinfo::{System, SystemExt, CpuExt, ComponentExt};

pub struct SysInfo {
    pub os: String,
    pub os_version: String,
    pub cpu_name: String,
    pub cpu_usage: f32,
    pub total_memory: u64,
    pub used_memory: u64,
    pub motherboard: String,
    pub hostname: String,
    pub kernel_version: String,
    pub uptime: u64,
    pub temperature: f32,
}

pub fn get_sys_info() -> SysInfo {
    let mut sys = System::new_all();
    sys.refresh_all();

    let os = sys.name().unwrap_or("Unknown".to_string());
    let os_version = sys.os_version().unwrap_or("Unknown".to_string());
    let cpu_name = sys.global_cpu_info().brand().to_string();
    let cpu_usage = sys.global_cpu_info().cpu_usage();
    let total_memory = sys.total_memory();
    let used_memory = sys.used_memory();
    let hostname = sys.host_name().unwrap_or("Unknown".to_string());
    let kernel_version = sys.kernel_version().unwrap_or("Unknown".to_string());
    let uptime = sys.uptime();

    // Get motherboard info - simplified approach
    let motherboard = "Unknown".to_string(); // System name doesn't give motherboard info

    // Get temperature (first available component)
    let temperature = sys.components()
        .iter()
        .find(|c| c.label().contains("CPU") || c.label().contains("Core"))
        .map(|c| c.temperature())
        .unwrap_or(0.0);

    SysInfo {
        os,
        os_version,
        cpu_name,
        cpu_usage,
        total_memory,
        used_memory,
        motherboard,
        hostname,
        kernel_version,
        uptime,
        temperature,
    }
}