use crate::utils::SysInfo;
use crate::config::{Config, ColorScheme};
use crossterm::{
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor, Attribute, SetAttribute},
    terminal::{Clear, ClearType},
};
use gfxinfo::active_gpu;
use std::io::stdout;

/// Convert color string to Color enum
fn str_to_color(color_str: &str) -> Color {
    match color_str.to_lowercase().as_str() {
        "black" => Color::Black,
        "red" => Color::Red,
        "green" => Color::Green,
        "yellow" => Color::Yellow,
        "blue" => Color::Blue,
        "magenta" => Color::Magenta,
        "cyan" => Color::Cyan,
        "white" => Color::White,
        "grey" => Color::Grey,
        "darkred" => Color::DarkRed,
        "darkgreen" => Color::DarkGreen,
        "darkyellow" => Color::DarkYellow,
        "darkblue" => Color::DarkBlue,
        "darkmagenta" => Color::DarkMagenta,
        "darkcyan" => Color::DarkCyan,
        "darkgrey" => Color::DarkGrey,
        _ => Color::White, // default
    }
}

/// Render a horizontal bar for usage with colors
fn render_bar(current: f32, total: f32, bar_style: &crate::config::BarStyle, color_scheme: &ColorScheme, element: &str) -> String {
    let percentage = (current / total) * 100.0;
    let filled = ((current / total) * bar_style.length as f32).round() as usize;
    let empty = bar_style.length - filled;
    
    // Color coding based on usage and element type
    let color = if percentage > 90.0 {
        Color::Red
    } else if percentage > 70.0 {
        Color::Yellow
    } else {
        match element {
            "cpu" => str_to_color(&color_scheme.cpu),
            "gpu" => str_to_color(&color_scheme.gpu),
            "ram" => str_to_color(&color_scheme.ram),
            _ => Color::Green,
        }
    };

    format!(
        "{}{}{}",
        SetForegroundColor(color),
        format!("[{}{}]", 
            bar_style.filled.to_string().repeat(filled), 
            bar_style.empty.to_string().repeat(empty)
        ),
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
        format!("{} days, {} hrs, {} mins", days, hours, minutes)
    } else if hours > 0 {
        format!("{} hrs, {} mins", hours, minutes)
    } else {
        format!("{} mins", minutes)
    }
}

/// Print centered text with borders
fn print_centered_line(text: &str, width: usize, border_style: &crate::config::BorderStyle, color: Color) {
    let text_len = text.chars().count();
    let padding = (width - text_len) / 2;
    let left_padding = " ".repeat(padding);
    let right_padding = " ".repeat(width - text_len - padding);
    
    execute!(
        stdout(),
        SetForegroundColor(color),
        SetAttribute(Attribute::Bold),
        Print(format!("{}{}{}{}{}\n", 
            border_style.vertical, 
            left_padding, 
            text, 
            right_padding, 
            border_style.vertical
        )),
        ResetColor
    ).unwrap();
}

/// Render the enhanced dashboard
pub fn render_dashboard(info: &SysInfo, config: &Config) {
    execute!(stdout(), Clear(ClearType::All)).unwrap();

    let border = &config.appearance.border_style;
    let colors = &config.appearance.color_scheme;
    let display = &config.display;
    
    let width = 60;

    // Header
    if config.appearance.show_borders {
        execute!(
            stdout(),
            SetForegroundColor(str_to_color(&colors.borders)),
            Print(format!("{}{}{}\n", 
                border.top_left, 
                border.horizontal.to_string().repeat(width - 2), 
                border.top_right
            )),
            ResetColor
        ).unwrap();
    }

    print_centered_line(&config.appearance.title, width, border, str_to_color(&colors.title));

    if config.appearance.show_borders {
        execute!(
            stdout(),
            SetForegroundColor(str_to_color(&colors.borders)),
            Print(format!("{}{}{}\n", 
                border.vertical, 
                " ".repeat(width - 2), 
                border.vertical
            )),
            ResetColor
        ).unwrap();
    }

    // System Info Section
    print_centered_line(&format!("{}@{}", info.hostname, info.os), width, border, str_to_color(&colors.header));
    
    let mut info_lines = Vec::new();
    
    info_lines.push(format!("OS: {} {}", info.os, info.os_version));
    
    if display.show_kernel {
        info_lines.push(format!("Kernel: {}", info.kernel_version));
    }
    
    if display.show_uptime {
        info_lines.push(format!("Uptime: {}", format_uptime(info.uptime)));
    }
    
    if display.show_motherboard {
        info_lines.push(format!("Motherboard: {}", info.motherboard));
    }

    // Add empty line for spacing
    info_lines.push("".to_string());

    // Hardware Info Section
    info_lines.push(format!(
        "CPU: {} - {:.1}% {}",
        if info.cpu_name.len() > 30 {
            format!("{}...", &info.cpu_name[..30])
        } else {
            info.cpu_name.clone()
        },
        info.cpu_usage,
        render_bar(info.cpu_usage, 100.0, &display.bar_style, colors, "cpu")
    ));

    info_lines.push("".to_string());

    // GPU Info
    match active_gpu() {
        Ok(gpu) => {
            let name = gpu.model();
            let usage = gpu.info().load_pct() as f32;
            info_lines.push(format!(
                "GPU: {} - {:.1}% {}",
                if name.len() > 25 {
                    format!("{}...", &name[..25])
                } else {
                    name.to_string()
                },
                usage,
                render_bar(usage, 100.0, &display.bar_style, colors, "gpu")
            ));
        }
        Err(_) => {
            info_lines.push("GPU: N/A".to_string());
        }
    }

    info_lines.push("".to_string());

    // RAM Info
    info_lines.push(format!(
        "RAM: {}/{} - {:.1}% {}",
        format_bytes(info.used_memory),
        format_bytes(info.total_memory),
        (info.used_memory as f64 / info.total_memory as f64) * 100.0,
        render_bar(info.used_memory as f32, info.total_memory as f32, &display.bar_style, colors, "ram")
    ));

    // Display all info lines
    for line in info_lines {
        if line.is_empty() {
            execute!(
                stdout(),
                SetForegroundColor(str_to_color(&colors.borders)),
                Print(format!("{}{}{}\n", 
                    border.vertical, 
                    " ".repeat(width - 2), 
                    border.vertical
                )),
                ResetColor
            ).unwrap();
        } else {
            execute!(
                stdout(),
                SetForegroundColor(str_to_color(&colors.borders)),
                Print(border.vertical),
                ResetColor,
                SetForegroundColor(Color::White),
                Print(format!(" {:<width$} ", line, width = width - 3)),
                SetForegroundColor(str_to_color(&colors.borders)),
                Print(border.vertical),
                ResetColor,
                Print("\n")
            ).unwrap();
        }
    }

    // Footer
    if config.appearance.show_borders {
        execute!(
            stdout(),
            SetForegroundColor(str_to_color(&colors.borders)),
            Print(format!("{}{}{}\n", 
                border.bottom_left, 
                border.horizontal.to_string().repeat(width - 2), 
                border.bottom_right
            )),
            ResetColor
        ).unwrap();
    }
}