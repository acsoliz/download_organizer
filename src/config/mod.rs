use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub watch_directory: PathBuf,
    pub enable_logging: bool,
    pub log_file: PathBuf,
    pub categories: HashMap<String, Category>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Category {
    pub extensions: Vec<String>,
    pub destination: String,
}

impl Config {
    /// Crea una configuración por defecto
    pub fn default() -> Self {
        let downloads = dirs::download_dir()
            .unwrap_or_else(|| PathBuf::from("./Downloads"));
        
        let mut categories = HashMap::new();
        
        categories.insert(
            "Documentos".to_string(),
            Category {
                extensions: vec![
                    "pdf", "doc", "docx", "txt", "xlsx", "pptx", "odt", "csv"
                ].iter().map(|s| s.to_string()).collect(),
                destination: "Documentos".to_string(),
            },
        );
        
        categories.insert(
            "Imagenes".to_string(),
            Category {
                extensions: vec![
                    "jpg", "jpeg", "png", "gif", "svg", "webp", "bmp", "ico"
                ].iter().map(|s| s.to_string()).collect(),
                destination: "Imagenes".to_string(),
            },
        );
        
        categories.insert(
            "Videos".to_string(),
            Category {
                extensions: vec![
                    "mp4", "avi", "mkv", "mov", "webm", "flv", "wmv"
                ].iter().map(|s| s.to_string()).collect(),
                destination: "Videos".to_string(),
            },
        );
        
        categories.insert(
            "Musica".to_string(),
            Category {
                extensions: vec![
                    "mp3", "wav", "flac", "m4a", "ogg", "aac", "wma"
                ].iter().map(|s| s.to_string()).collect(),
                destination: "Musica".to_string(),
            },
        );
        
        categories.insert(
            "Comprimidos".to_string(),
            Category {
                extensions: vec![
                    "zip", "rar", "7z", "tar", "gz", "bz2", "xz"
                ].iter().map(|s| s.to_string()).collect(),
                destination: "Comprimidos".to_string(),
            },
        );
        
        categories.insert(
            "Programas".to_string(),
            Category {
                extensions: vec![
                    "exe", "dmg", "deb", "appimage", "msi", "pkg", "rpm"
                ].iter().map(|s| s.to_string()).collect(),
                destination: "Programas".to_string(),
            },
        );
        
        categories.insert(
            "Codigo".to_string(),
            Category {
                extensions: vec![
                    "rs", "py", "js", "ts", "java", "cpp", "c", "h", "go", "rb"
                ].iter().map(|s| s.to_string()).collect(),
                destination: "Codigo".to_string(),
            },
        );
        
        categories.insert(
            "Otros".to_string(),
            Category {
                extensions: vec![],
                destination: "Otros".to_string(),
            },
        );
        
        Config {
            watch_directory: downloads,
            enable_logging: true,
            log_file: PathBuf::from("organizer.log"),
            categories,
        }
    }
    
    /// Carga la configuración desde un archivo JSON
    pub fn load_from_file(path: &PathBuf) -> Result<Self, String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("Error leyendo archivo: {}", e))?;
        
        let config: Config = serde_json::from_str(&content)
            .map_err(|e| format!("Error parseando JSON: {}", e))?;
        
        Ok(config)
    }
    
    /// Guarda la configuración en un archivo JSON
    pub fn save_to_file(&self, path: &PathBuf) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Error serializando: {}", e))?;
        
        fs::write(path, json)
            .map_err(|e| format!("Error escribiendo archivo: {}", e))?;
        
        Ok(())
    }
    
    /// Obtiene la categoría para una extensión dada
    pub fn get_category_for_extension(&self, extension: &str) -> Option<String> {
        let ext_lower = extension.to_lowercase();
        
        for (_category_name, category) in &self.categories {
            if category.extensions.contains(&ext_lower) {
                return Some(category.destination.clone());
            }
        }
        
        // Si no encuentra categoría, retorna "Otros"
        Some("Otros".to_string())
    }
}