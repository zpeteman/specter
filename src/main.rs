mod utils;
mod dashboard;
mod config;

use dashboard::render_dashboard;
use utils::get_sys_info;
use config::Config;

fn main() {
    let config = Config::load();
    let sys_info = get_sys_info();
    render_dashboard(&sys_info, &config);
}