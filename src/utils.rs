use sysinfo::System;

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
}

pub fn get_sys_info() -> SysInfo {
    let mut sys = System::new_all();
    sys.refresh_all();

    // Get system information
    let os = System::name().unwrap_or("Unknown".to_string());
    let os_version = System::os_version().unwrap_or("Unknown".to_string());
    let cpu_name = sys.global_cpu_info().brand().to_string();
    let cpu_usage = sys.global_cpu_info().cpu_usage();
    let total_memory = sys.total_memory();
    let used_memory = sys.used_memory();
    let hostname = System::host_name().unwrap_or("Unknown".to_string());
    let kernel_version = System::kernel_version().unwrap_or("Unknown".to_string());
    let uptime = System::uptime();

    // Get motherboard info
    let motherboard = if cfg!(target_os = "windows") {
        "System".to_string()
    } else {
        "Unknown".to_string()
    };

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
    }
}