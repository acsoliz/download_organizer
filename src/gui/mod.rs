use eframe::egui;
use std::path::PathBuf;
// use std::sync::mpsc::{Sender, Receiver, channel};
use crate::config::Config;

pub enum GuiMessage {
    Open,
    Close,
}

pub struct ConfigGui {
    config: Config,
    config_path: PathBuf,
    status_message: String,
    show_success: bool,
    
    // Para editar categorías
    new_category_name: String,
    new_category_dest: String,
    new_category_exts: String,
    selected_category: Option<String>,
    
    // Para comunicación
    should_close: bool,
}

impl ConfigGui {
    pub fn new(config: Config, config_path: PathBuf) -> Self {
        Self {
            config,
            config_path,
            status_message: String::new(),
            show_success: false,
            new_category_name: String::new(),
            new_category_dest: String::new(),
            new_category_exts: String::new(),
            selected_category: None,
            should_close: false,
        }
    }
    
    /// Abre la ventana de configuración
    pub fn open_window(config: Config, config_path: PathBuf) {
        std::thread::spawn(move || {
            let options = eframe::NativeOptions {
                viewport: egui::ViewportBuilder::default()
                    .with_inner_size([800.0, 600.0])
                    .with_title("⚙️ Configuración - Organizador de Descargas")
                    .with_resizable(true),
                ..Default::default()
            };
            
            let _ = eframe::run_native(
                "Download Organizer Config",
                options,
                Box::new(|_cc| Ok(Box::new(ConfigGui::new(config, config_path)))),
            );
        });
    }
    
    fn save_config(&mut self) {
        match self.config.save_to_file(&self.config_path) {
            Ok(_) => {
                self.status_message = "✅ Configuración guardada correctamente".to_string();
                self.show_success = true;
            }
            Err(e) => {
                self.status_message = format!("❌ Error guardando: {}", e);
                self.show_success = false;
            }
        }
    }
}

impl eframe::App for ConfigGui {
 fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.should_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("⚙️ Configuración del Organizador");
            ui.add_space(10.0);
            
            // Sección: Directorio a vigilar
            ui.group(|ui| {
                ui.label(egui::RichText::new("📁 Directorio de Descargas").strong());
                ui.add_space(5.0);
                
                ui.horizontal(|ui| {
                    let current_path = self.config.watch_directory.to_string_lossy().to_string();
                    let mut path_text = current_path.clone();
                    
                    if ui.text_edit_singleline(&mut path_text).changed() {
                        self.config.watch_directory = PathBuf::from(&path_text);
                    }
                    
                    if ui.button("📂 Seleccionar").clicked() {
                        if let Some(path) = rfd::FileDialog::new().pick_folder() {
                            self.config.watch_directory = path;
                        }
                    }
                });
            });
            
            ui.add_space(10.0);
            
            // Sección: Logging
            ui.group(|ui| {
                ui.label(egui::RichText::new("📝 Registro de Actividad").strong());
                ui.add_space(5.0);
                
                ui.checkbox(&mut self.config.enable_logging, "Habilitar logging");
                
                if self.config.enable_logging {
                    ui.horizontal(|ui| {
                        ui.label("Archivo de log:");
                        let mut log_path = self.config.log_file.to_string_lossy().to_string();
                        if ui.text_edit_singleline(&mut log_path).changed() {
                            self.config.log_file = PathBuf::from(&log_path);
                        }
                    });
                }
            });
            
            ui.add_space(10.0);
            
            // Sección: Categorías
            ui.group(|ui| {
                ui.label(egui::RichText::new("📂 Categorías de Archivos").strong());
                ui.add_space(5.0);
                
                egui::ScrollArea::vertical()
                    .max_height(250.0)
                    .show(ui, |ui| {
                        for (category_name, category) in self.config.categories.iter() {
                            ui.horizontal(|ui| {
                                let is_selected = self.selected_category.as_ref() == Some(category_name);
                                
                                if ui.selectable_label(is_selected, format!("📁 {}", category_name)).clicked() {
                                    self.selected_category = Some(category_name.clone());
                                }
                                
                                ui.label(format!("→ {}", category.destination));
                                ui.label(format!("({})", category.extensions.join(", ")));
                            });
                        }
                    });
            });
            
            ui.add_space(10.0);
            
            // Sección: Agregar nueva categoría
            ui.group(|ui| {
                ui.label(egui::RichText::new("➕ Agregar Nueva Categoría").strong());
                ui.add_space(5.0);
                
                ui.horizontal(|ui| {
                    ui.label("Nombre:");
                    ui.text_edit_singleline(&mut self.new_category_name);
                });
                
                ui.horizontal(|ui| {
                    ui.label("Destino:");
                    ui.text_edit_singleline(&mut self.new_category_dest);
                });
                
                ui.horizontal(|ui| {
                    ui.label("Extensiones:");
                    ui.text_edit_singleline(&mut self.new_category_exts);
                });
                ui.label(egui::RichText::new("(separadas por comas, ej: pdf,docx,txt)").italics().small());
                
                ui.add_space(5.0);
                
                if ui.button("➕ Agregar Categoría").clicked() {
                    if !self.new_category_name.is_empty() && !self.new_category_exts.is_empty() {
                        let extensions: Vec<String> = self.new_category_exts
                            .split(',')
                            .map(|s| s.trim().to_lowercase().to_string())
                            .collect();
                        
                        let destination = if self.new_category_dest.is_empty() {
                            self.new_category_name.clone()
                        } else {
                            self.new_category_dest.clone()
                        };
                        
                        self.config.categories.insert(
                            self.new_category_name.clone(),
                            crate::config::Category {
                                extensions,
                                destination,
                            },
                        );
                        
                        // Limpiar campos
                        self.new_category_name.clear();
                        self.new_category_dest.clear();
                        self.new_category_exts.clear();
                        
                        self.status_message = "✅ Categoría agregada".to_string();
                        self.show_success = true;
                    }
                }
            });
            
            ui.add_space(10.0);
            
            // Botones de acción
            ui.horizontal(|ui| {
                if ui.button("💾 Guardar Configuración").clicked() {
                    self.save_config();
                }
                
                if ui.button("🔄 Recargar Valores por Defecto").clicked() {
                    self.config = Config::default();
                    self.status_message = "✅ Configuración reseteada".to_string();
                    self.show_success = true;
                }
                
                if ui.button("✖ Cerrar").clicked() {
                    self.should_close = true;
                }
            });
            
            // Mensaje de estado
            if !self.status_message.is_empty() {
                ui.add_space(10.0);
                ui.separator();
                
                let color = if self.show_success {
                    egui::Color32::from_rgb(0, 200, 0)
                } else {
                    egui::Color32::from_rgb(200, 0, 0)
                };
                
                ui.label(
                    egui::RichText::new(&self.status_message)
                        .color(color)
                        .strong()
                );
            }
        });
    }
}