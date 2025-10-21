use std::fs;
use std::path::{Path, PathBuf};
use crate::config::Config;
use crate::logger::Logger;

pub struct Organizer {
    config: Config,
    logger: Logger,
}

impl Organizer {
    pub fn new(config: Config, logger: Logger) -> Self {
        Self { config, logger }
    }
    
    /// Organiza un archivo específico
    pub fn organize_file(&self, file_path: &Path) -> Result<(), String> {
        // Verificar que sea un archivo
        if !file_path.is_file() {
            return Ok(());
        }
        
        // Ignorar archivos temporales
        if self.is_temporary_file(file_path) {
            return Ok(());
        }
        
        // Obtener extensión
        let extension = match file_path.extension() {
            Some(ext) => ext.to_str().unwrap_or("").to_string(),
            None => return Ok(()), // Sin extensión, ignorar
        };
        
        // Clasificar
        let category = match self.config.get_category_for_extension(&extension) {
            Some(cat) => cat,
            None => return Ok(()),
        };
        
        // Mover archivo
        self.move_to_category(file_path, &category)?;
        
        Ok(())
    }
    
    /// Mueve un archivo a su categoría correspondiente
    fn move_to_category(&self, file_path: &Path, category: &str) -> Result<(), String> {
        // Crear directorio de categoría
        let category_dir = self.config.watch_directory.join(category);
        fs::create_dir_all(&category_dir)
            .map_err(|e| format!("Error creando directorio {}: {}", category, e))?;
        
        // Obtener nombre del archivo
        let file_name = file_path
            .file_name()
            .ok_or("No se pudo obtener nombre del archivo")?;
        
        // Construir nueva ruta
        let mut new_path = category_dir.join(file_name);
        
        // Manejar duplicados
        new_path = self.handle_duplicate(&new_path);
        
        // Mover archivo
        match fs::rename(file_path, &new_path) {
            Ok(_) => {
                let message = format!(
                    "✓ {} → {}/",
                    file_name.to_string_lossy(),
                    category
                );
                println!("  {}", message);
                self.logger.log(&message);
                Ok(())
            }
            Err(e) => {
                let error = format!(
                    "✗ Error moviendo {}: {}",
                    file_name.to_string_lossy(),
                    e
                );
                eprintln!("  {}", error);
                self.logger.log(&error);
                Err(error)
            }
        }
    }
    
    /// Maneja archivos duplicados agregando un sufijo
    fn handle_duplicate(&self, path: &PathBuf) -> PathBuf {
        if !path.exists() {
            return path.clone();
        }
        
        let file_stem = path.file_stem().unwrap().to_string_lossy();
        let extension = path.extension().map(|e| e.to_string_lossy().to_string());
        let parent = path.parent().unwrap();
        
        let mut counter = 1;
        loop {
            let new_name = if let Some(ext) = &extension {
                format!("{}_{}.{}", file_stem, counter, ext)
            } else {
                format!("{}_{}", file_stem, counter)
            };
            
            let new_path = parent.join(new_name);
            
            if !new_path.exists() {
                return new_path;
            }
            
            counter += 1;
        }
    }
    
    /// Verifica si es un archivo temporal que debe ignorarse
    fn is_temporary_file(&self, path: &Path) -> bool {
        let file_name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        
        // Ignorar archivos temporales comunes
        file_name.ends_with(".tmp") ||
        file_name.ends_with(".crdownload") ||  // Chrome
        file_name.ends_with(".part") ||        // Firefox
        file_name.starts_with(".") ||          // Archivos ocultos
        file_name.starts_with("~")             // Temporales
    }
    
    /// Organiza todos los archivos existentes en el directorio
    pub fn organize_existing_files(&self) -> Result<usize, String> {
        use walkdir::WalkDir;
        
        let mut count = 0;
        
        for entry in WalkDir::new(&self.config.watch_directory)
            .max_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            
            if path.is_file() && path.parent() == Some(self.config.watch_directory.as_path()) {
                if self.organize_file(path).is_ok() {
                    count += 1;
                }
            }
        }
        
        Ok(count)
    }
}