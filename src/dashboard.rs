use crate::utils::SysInfo;
use crate::logo::get_logo;
use crossterm::{
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor, Attribute, SetAttribute},
    terminal::{Clear, ClearType},
};
use gfxinfo::active_gpu;
use std::io::stdout;

/// Render a horizontal bar for usage with colors
fn render_bar(current: f32, total: f32, length: usize) -> String {
    let percentage = (current / total) * 100.0;
    let filled = ((current / total) * length as f32).round() as usize;
    let empty = length - filled;
    
    // Color coding based on usage
    let color = if percentage > 90.0 {
        Color::Red
    } else if percentage > 70.0 {
        Color::Yellow
    } else {
        Color::Green
    };

    format!(
        "{}{}{}",
        SetForegroundColor(color),
        format!("[{}{}]", "█".repeat(filled), "░".repeat(empty)),
        ResetColor
    )
}

/// Format bytes to human readable
fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    format!("{:.1} {}", size, UNITS[unit_index])
}

/// Format uptime to human readable
fn format_uptime(seconds: u64) -> String {
    let days = seconds / (24 * 3600);
    let hours = (seconds % (24 * 3600)) / 3600;
    let minutes = (seconds % 3600) / 60;
    
    if days > 0 {
        format!("{}d {}h {}m", days, hours, minutes)
    } else if hours > 0 {
        format!("{}h {}m", hours, minutes)
    } else {
        format!("{}m", minutes)
    }
}

/// Render the enhanced dashboard
pub fn render_dashboard(info: &SysInfo) {
    execute!(stdout(), Clear(ClearType::All)).unwrap();

    // Get logo based on OS version
    let logo = get_logo(&info.os_version);

    // Try to get GPU info
    let gpu_info = match active_gpu() {
        Ok(gpu) => {
            let name = gpu.model();
            let vendor = gpu.vendor();
            let usage = gpu.info().load_pct() as f32;
            
            // Simplified GPU memory info since the memory() method doesn't exist
            format!(
                "GPU: {} ({}) - {:.1}% {}",
                name, 
                vendor, 
                usage, 
                render_bar(usage, 100.0, 15)
            )
        }
        Err(_) => "GPU: N/A".to_string(),
    };

    // Build stats lines with better formatting
    let stats = vec![
        format!("{}@{}", info.hostname, info.os),
        format!("{}", "─".repeat(30)),
        format!("OS: {} {}", info.os, info.os_version),
        format!("Kernel: {}", info.kernel_version),
        format!("Uptime: {}", format_uptime(info.uptime)),
        format!("Motherboard: {}", info.motherboard),
        "".to_string(), // Empty line as separator
        format!(
            "CPU: {} - {:.1}% {}",
            info.cpu_name,
            info.cpu_usage,
            render_bar(info.cpu_usage, 100.0, 15)
        ),
        format!("Temp: {:.1}°C", info.temperature),
        "".to_string(), // Empty line as separator
        gpu_info,
        "".to_string(), // Empty line as separator
        format!(
            "RAM: {}/{} - {:.1}% {}",
            format_bytes(info.used_memory),
            format_bytes(info.total_memory),
            (info.used_memory as f64 / info.total_memory as f64) * 100.0,
            render_bar(info.used_memory as f32, info.total_memory as f32, 15)
        ),
    ];

    // Print header
    execute!(
        stdout(),
        SetForegroundColor(Color::Magenta),
        SetAttribute(Attribute::Bold),
        Print("╔══════════════════════════════════════════════════╗\n"),
        Print("║               SYSTEM DASHBOARD                   ║\n"),
        Print("╚══════════════════════════════════════════════════╝\n"),
        ResetColor
    )
    .unwrap();

    println!();

    // Print logo + stats side by side
    let max_logo_lines = logo.len().max(stats.len());
    
    for i in 0..max_logo_lines {
        let logo_line = logo.get(i).unwrap_or(&"");
        let stats_line = stats.get(i).map(|s| s.as_str()).unwrap_or("");

        // Color logo based on OS
        let logo_color = if info.os_version.contains("10") {
            Color::Blue
        } else if info.os_version.contains("11") {
            Color::Cyan
        } else {
            Color::Magenta
        };

        execute!(
            stdout(),
            SetForegroundColor(logo_color),
            Print(format!("{:<20}", logo_line)),
            ResetColor
        )
        .unwrap();

        // Color stats based on content
        if stats_line.contains("CPU") || stats_line.contains("GPU") || stats_line.contains("RAM") {
            execute!(stdout(), SetForegroundColor(Color::Yellow)).unwrap();
        } else if stats_line.contains("Temp") && info.temperature > 70.0 {
            execute!(stdout(), SetForegroundColor(Color::Red)).unwrap();
        } else if !stats_line.is_empty() && !stats_line.contains("─") {
            execute!(stdout(), SetForegroundColor(Color::White)).unwrap();
        }

        println!("   {}", stats_line);
        execute!(stdout(), ResetColor).unwrap();
    }

    // Print footer
    println!();
    execute!(
        stdout(),
        SetForegroundColor(Color::Magenta),
        Print("╔══════════════════════════════════════════════════╗\n"),
        Print("║                 END OF REPORT                    ║\n"),
        Print("╚══════════════════════════════════════════════════╝\n"),
        ResetColor
    )
    .unwrap();
}