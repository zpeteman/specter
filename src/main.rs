mod dashboard;
mod utils;

use std::{thread, time::Duration};
use chrono::Local;
use sysinfo::System;
use sysinfo::SystemExt;

use dashboard::render_dashboard;
use utils::get_sys_info;

fn main() {
    let mut sys = System::new();


    loop {
        let now = Local::now();
        let info = get_sys_info(&mut sys);

        render_dashboard(&info);

        println!("Time: {}", now.format("%Y-%m-%d %H:%M:%S"));

        thread::sleep(Duration::from_secs(2));
    }
}