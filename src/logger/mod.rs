use chrono::Local;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

pub struct Logger {
    log_file: Option<PathBuf>,
    enabled: bool,
}

impl Logger {
    pub fn new(log_file: Option<PathBuf>, enabled: bool) -> Self {
        Self { log_file, enabled }
    }
    
    pub fn log(&self, message: &str) {
        if !self.enabled {
            return;
        }
        
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
        let log_entry = format!("[{}] {}\n", timestamp, message);
        
        if let Some(ref path) = self.log_file {
            if let Ok(mut file) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                let _ = file.write_all(log_entry.as_bytes());
            }
        }
    }
    
    pub fn log_startup(&self, watch_dir: &PathBuf) {
        let message = format!("=== Organizador iniciado - Vigilando: {} ===", watch_dir.display());
        self.log(&message);
    }
    
    pub fn log_shutdown(&self) {
        self.log("=== Organizador detenido ===");
    }
}