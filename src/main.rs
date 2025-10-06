mod utils;
mod dashboard;
mod logo;

use dashboard::render_dashboard;
use utils::get_sys_info;

fn main() {
    let sys_info = get_sys_info();
    render_dashboard(&sys_info);
}