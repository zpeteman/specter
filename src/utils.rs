use sysinfo::{System, SystemExt, CpuExt};

pub struct SysInfo {
    pub cpu_usage: f32,
    pub total_memory: u64,
    pub used_memory: u64,
    pub battery: Option<f32>,
}

pub fn get_sys_info(sys: &mut System) -> SysInfo {
    sys.refresh_all();

    let cpu_usage = sys.global_cpu_info().cpu_usage();
    let total_memory = sys.total_memory();
    let used_memory = sys.used_memory();
    let battery = None; // remove battery for now

    SysInfo { cpu_usage, total_memory, used_memory, battery }
}