use download_organizer::{Config, Logger, Organizer, FileWatcher, ConfigGui, TrayManager};
use std::path::PathBuf;
use std::thread;
use std::time::Duration;
use std::fs;

#[cfg(target_os = "linux")]
use gtk::prelude::*;

fn main() {
    // ⭐ INICIALIZAR GTK PRIMERO (antes de cualquier cosa)
    #[cfg(target_os = "linux")]
    {
        if let Err(e) = gtk::init() {
            eprintln!("❌ Error inicializando GTK: {}", e);
            return;
        }
    }
    
    println!("📦 Organizador de Descargas v0.2.0");
    println!("🔍 Iniciando con System Tray...\n");
    
    // Ruta del archivo de configuración
    let config_path = PathBuf::from("config.json");
    
    // Cargar o crear configuración
    let config = if config_path.exists() {
        println!("📝 Cargando configuración...");
        Config::load_from_file(&config_path).unwrap_or_else(|e| {
            eprintln!("⚠️  Error cargando config: {}", e);
            eprintln!("📝 Usando configuración por defecto");
            Config::default()
        })
    } else {
        println!("📝 Creando configuración por defecto...");
        let cfg = Config::default();
        let _ = cfg.save_to_file(&config_path);
        cfg
    };
    
    // Verificar que el directorio exista
    if !config.watch_directory.exists() {
        eprintln!("❌ El directorio no existe: {}", config.watch_directory.display());
        eprintln!("💡 Haz clic derecho en el icono del tray → Configuración");
        eprintln!("   (El programa seguirá corriendo con el icono en la bandeja)");
    }
    
    // Crear System Tray
    let tray = match TrayManager::new() {
        Ok(t) => {
            println!("✅ Icono del system tray creado");
            t
        }
        Err(e) => {
            eprintln!("❌ Error creando tray icon: {}", e);
            eprintln!("💡 El programa seguirá funcionando sin icono");
            return;
        }
    };
    
    // Config compartido para el watcher thread
    let config_clone = config.clone();
    let config_path_clone = config_path.clone();
    
    // Iniciar watcher en un thread separado
    let _watcher_handle = thread::spawn(move || {
        run_watcher(config_clone, config_path_clone);
    });
    
    println!("✅ Organizador iniciado");
    println!("💡 Usa el icono en la bandeja del sistema para:");
    println!("   - Abrir configuración");
    println!("   - Ver estadísticas");
    println!("   - Salir del programa\n");
    
    // Loop principal manejando eventos del tray
    loop {
        // ⭐ Procesar eventos de GTK
        #[cfg(target_os = "linux")]
        {
            while gtk::events_pending() {
                gtk::main_iteration();
            }
        }
        
        if let Some(message) = tray.try_receive() {
            match message {
                download_organizer::tray::TrayMessage::OpenConfig => {
                    println!("🎨 Abriendo configuración...");
                    
                    // Recargar config actual
                    let current_config = Config::load_from_file(&config_path)
                        .unwrap_or_else(|_| Config::default());
                    
                    // Abrir ventana de configuración
                    ConfigGui::open_window(current_config, config_path.clone());
                }
                
                download_organizer::tray::TrayMessage::ShowStats => {
                    println!("📊 Mostrando estadísticas...");
                    show_stats(&config_path);
                }
                
                download_organizer::tray::TrayMessage::Quit => {
                    println!("\n👋 Cerrando organizador...");
                    std::process::exit(0);
                }
            }
        }
        
        // Pequeño sleep para no saturar CPU
        thread::sleep(Duration::from_millis(100));
    }
}

fn run_watcher(config: Config, _config_path: PathBuf) {
    // Crear logger
    let log_file = if config.enable_logging {
        Some(config.log_file.clone())
    } else {
        None
    };
    let logger = Logger::new(log_file, config.enable_logging);
    logger.log_startup(&config.watch_directory);
    
    // Crear organizador
    let organizer = Organizer::new(config.clone(), logger);
    
    // Organizar archivos existentes
    println!("📁 Organizando archivos existentes...\n");
    match organizer.organize_existing_files() {
        Ok(count) => {
            println!("✅ {} archivos existentes organizados\n", count);
        }
        Err(e) => {
            eprintln!("⚠️  Error organizando existentes: {}\n", e);
        }
    }
    
    // Crear watcher
    let watcher = FileWatcher::new(organizer);
    
    // Iniciar modo vigilancia
    println!("🔍 Iniciando vigilancia de archivos...");
    if let Err(e) = watcher.start_watch_mode(&config.watch_directory) {
        eprintln!("❌ Error en watch mode: {}", e);
    }
}

fn show_stats(config_path: &PathBuf) {
    let config = Config::load_from_file(config_path)
        .unwrap_or_else(|_| Config::default());
    
    println!("\n╔════════════════════════════════════════╗");
    println!("║        📊 ESTADÍSTICAS                ║");
    println!("╠════════════════════════════════════════╣");
    println!("║ 📁 Directorio vigilado:                ║");
    println!("║    {:<35} ║", config.watch_directory.display().to_string().chars().take(35).collect::<String>());
    println!("║                                        ║");
    println!("║ 📂 Categorías configuradas: {:<10} ║", config.categories.len());
    
    // Contar archivos en cada categoría
    for (name, category) in config.categories.iter() {
        let category_path = config.watch_directory.join(&category.destination);
        if category_path.exists() {
            let count = fs::read_dir(&category_path)
                .map(|entries| entries.count())
                .unwrap_or(0);
            println!("║   • {:<20} {:<11} ║", 
                name.chars().take(20).collect::<String>(), 
                format!("{} archivos", count)
            );
        }
    }
    
    println!("║                                        ║");
    
    // Leer log si existe
    if config.enable_logging && config.log_file.exists() {
        if let Ok(log_content) = fs::read_to_string(&config.log_file) {
            let lines = log_content.lines().count();
            println!("║ 📝 Entradas en log: {:<18} ║", lines);
        }
    }
    
    println!("╚════════════════════════════════════════╝\n");
}