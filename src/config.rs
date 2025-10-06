use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub appearance: AppearanceConfig,
    pub display: DisplayConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppearanceConfig {
    pub title: String,
    pub border_style: BorderStyle,
    pub color_scheme: ColorScheme,
    pub show_logo: bool,
    pub show_borders: bool,
    pub compact_mode: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BorderStyle {
    pub top_left: char,
    pub top_right: char,
    pub bottom_left: char,
    pub bottom_right: char,
    pub horizontal: char,
    pub vertical: char,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ColorScheme {
    pub title: String,
    pub header: String,
    pub cpu: String,
    pub gpu: String,
    pub ram: String,
    pub temp: String,
    pub logo: String,
    pub borders: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DisplayConfig {
    pub show_temperature: bool,
    pub show_motherboard: bool,
    pub show_uptime: bool,
    pub show_kernel: bool,
    pub bar_style: BarStyle,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BarStyle {
    pub filled: char,
    pub empty: char,
    pub length: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            appearance: AppearanceConfig {
                title: "SYSTEM DASHBOARD".to_string(),
                border_style: BorderStyle {
                    top_left: '╔',
                    top_right: '╗',
                    bottom_left: '╚',
                    bottom_right: '╝',
                    horizontal: '═',
                    vertical: '║',
                },
                color_scheme: ColorScheme {
                    title: "magenta".to_string(),
                    header: "cyan".to_string(),
                    cpu: "yellow".to_string(),
                    gpu: "green".to_string(),
                    ram: "red".to_string(),
                    temp: "blue".to_string(),
                    logo: "cyan".to_string(),
                    borders: "magenta".to_string(),
                },
                show_logo: false,
                show_borders: true,
                compact_mode: false,
            },
            display: DisplayConfig {
                show_temperature: true,
                show_motherboard: true,
                show_uptime: true,
                show_kernel: true,
                bar_style: BarStyle {
                    filled: '█',
                    empty: '░',
                    length: 20,
                },
            },
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let config_path = "specter.toml";
        if Path::new(config_path).exists() {
            match fs::read_to_string(config_path) {
                Ok(content) => {
                    match toml::from_str(&content) {
                        Ok(config) => config,
                        Err(e) => {
                            eprintln!("Error parsing config file: {}", e);
                            eprintln!("Using default configuration");
                            Self::default()
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Error reading config file: {}", e);
                    eprintln!("Using default configuration");
                    Self::default()
                }
            }
        } else {
            // Create default config file
            let default_config = Self::default();
            if let Ok(toml) = toml::to_string_pretty(&default_config) {
                let _ = fs::write(config_path, toml);
                println!("Created default config file: {}", config_path);
            }
            default_config
        }
    }
}