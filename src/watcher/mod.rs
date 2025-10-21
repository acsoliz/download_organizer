use notify::{RecursiveMode};
use notify_debouncer_full::{new_debouncer, DebounceEventResult};
use std::path::Path;
use std::sync::mpsc::channel;
use std::time::Duration;
use crate::organizer::Organizer;

pub struct FileWatcher {
    organizer: Organizer,
}

impl FileWatcher {
    pub fn new(organizer: Organizer) -> Self {
        Self { organizer }
    }
    
    /// Inicia el modo de vigilancia
    pub fn start_watch_mode(&self, watch_path: &Path) -> Result<(), String> {
        println!("🔍 Iniciando modo vigilancia...");
        println!("✅ Vigilando: {}", watch_path.display());
        println!("⏳ Presiona Ctrl+C para detener\n");
        
        // Crear canal para recibir eventos
        let (tx, rx) = channel();
        
        // Crear debouncer para evitar eventos duplicados
        let mut debouncer = new_debouncer(
            Duration::from_millis(500),
            None,
            move |result: DebounceEventResult| {
                if let Ok(events) = result {
                    for event in events {
                        let _ = tx.send(event);
                    }
                }
            },
        ).map_err(|e| format!("Error creando debouncer: {}", e))?;
        
        // Empezar a vigilar
        debouncer
            .watch(watch_path, RecursiveMode::NonRecursive)
            .map_err(|e| format!("Error vigilando directorio: {}", e))?;
        
        // Loop infinito procesando eventos
        loop {
            match rx.recv() {
                Ok(event) => {
                    self.handle_event(&event);
                }
                Err(e) => {
                    eprintln!("❌ Error recibiendo evento: {}", e);
                    break;
                }
            }
        }
        
        Ok(())
    }
    
    /// Maneja un evento de archivo
    fn handle_event(&self, event: &notify_debouncer_full::DebouncedEvent) {
        use notify::EventKind;
        
        match event.kind {
            // Archivo creado o modificado
            EventKind::Create(_) | EventKind::Modify(_) => {
                for path in &event.paths {
                    if path.is_file() {
                        // Pequeño delay para asegurar que el archivo se terminó de escribir
                        std::thread::sleep(Duration::from_millis(100));
                        
                        println!("📥 Nuevo archivo detectado: {}", path.display());
                        
                        if let Err(e) = self.organizer.organize_file(path) {
                            eprintln!("  ❌ Error: {}", e);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}