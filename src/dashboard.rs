use crate::utils::SysInfo;
use crossterm::{
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{Clear, ClearType},
};
use std::io::stdout;

/// ASCII logo for Specter
fn get_logo() -> Vec<&'static str> {
    vec![
        "   👻 Specter",
        "  .----.",
        " /      \\",
        "|        |",
        "|        |",
        " \\      /",
        "  '----'",
    ]
}

/// Render a horizontal bar for usage
fn render_bar(current: f32, total: f32, length: usize) -> String {
    let filled = ((current / total) * length as f32).round() as usize;
    let empty = length - filled;
    format!(
        "[{}{}]",
        "#".repeat(filled),
        " ".repeat(empty)
    )
}

/// Render the Neofetch-style dashboard
pub fn render_dashboard(info: &SysInfo) {
    execute!(stdout(), Clear(ClearType::All)).unwrap();

    let logo = get_logo();

    // Build stats lines
    let stats = vec![
        format!("OS: Windows 11"),
        format!("CPU: {:>5.2}% {}", info.cpu_usage, render_bar(info.cpu_usage, 100.0, 20)),
        format!("RAM: {:>5} / {:<5} MB {}", info.used_memory / 1024, info.total_memory / 1024,
                render_bar(info.used_memory as f32, info.total_memory as f32, 20)),
        format!("Time: {}", chrono::Local::now().format("%H:%M:%S")),
    ];

    // Print logo + stats side by side
    for i in 0..logo.len() {
        let logo_line = logo.get(i).unwrap_or(&"");
        let stats_line = stats.get(i).map(|s| s.as_str()).unwrap_or("");

    // Color logo cyan
        execute!(
            stdout(),
            SetForegroundColor(Color::Cyan),
            Print(format!("{:<12}", logo_line)),
            ResetColor
        )
        .unwrap();

        println!("   {}", stats_line);
    }


    println!(); // extra spacing
}