use std::sync::mpsc::{self, Receiver};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem}, Icon, TrayIcon, TrayIconBuilder
};

#[derive(Debug, Clone)]
pub enum TrayMessage {
    OpenConfig,
    ShowStats,
    Quit,
}

pub struct TrayManager {
    _tray_icon: TrayIcon,
    menu_receiver: Receiver<TrayMessage>,
}

impl TrayManager {
    pub fn new() -> Result<Self, String> {
        // Crear icono (usando un icono simple generado)
        let icon = Self::create_icon()?;

        // Crear menú
        let (menu, menu_receiver) = Self::create_menu()?;

        // Crear tray icon
        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Organizador de Descargas")
            .with_icon(icon)
            .build()
            .map_err(|e| format!("Error creando tray icon: {}", e))?;

        Ok(Self {
            _tray_icon: tray_icon,
            menu_receiver,
        })
    }

    /// Crea el icono del tray (simple icono generado)
    fn create_icon() -> Result<Icon, String> {
        // Crear un icono simple de 32x32 píxeles
        // Color azul con un símbolo de carpeta
        let size = 32;
        let mut rgba = vec![0u8; size * size * 4];

        for y in 0..size {
            for x in 0..size {
                let idx = (y * size + x) * 4;

                // Dibujar un cuadrado azul simple
                if x > 4 && x < size - 4 && y > 4 && y < size - 4 {
                    rgba[idx] = 50; // R
                    rgba[idx + 1] = 150; // G
                    rgba[idx + 2] = 255; // B
                    rgba[idx + 3] = 255; // A
                } else {
                    rgba[idx + 3] = 0; // Transparente en bordes
                }
            }
        }

        Icon::from_rgba(rgba, size as u32, size as u32)
            .map_err(|e| format!("Error creando icono: {}", e))
    }

    /// Crea el menú del tray
    fn create_menu() -> Result<(Menu, Receiver<TrayMessage>), String> {
        let menu = Menu::new();

        let config_item = MenuItem::new("⚙️ Configuración", true, None);
        let stats_item = MenuItem::new("📊Estadísticas", true, None);
        let separator = PredefinedMenuItem::separator(); // Usa PredefinedMenuItem para separadores
        let quit_item = MenuItem::new("❌ Salir", true, None);

        // Guarda los IDs ANTES de mover los items al menú
        let config_id = config_item.id().clone();
        let stats_id = stats_item.id().clone();
        let quit_id = quit_item.id().clone();

        // Agrega los items al menú (esto consume/mueve los items)
        menu.append(&config_item)
            .map_err(|e| format!("Error agregando item: {}", e))?;
        menu.append(&stats_item)
            .map_err(|e| format!("Error agregando item: {}", e))?;
        menu.append(&separator)
            .map_err(|e| format!("Error agregando separator: {}", e))?;
        menu.append(&quit_item)
            .map_err(|e| format!("Error agregando item: {}", e))?;

        // NO necesitas leak - el menú mantiene los items vivos
        // Elimina estas líneas:
        // Box::leak(Box::new(config_item));
        // etc...

        // Canal para comunicar eventos del menú
        let (tx, rx) = mpsc::channel();

        // Spawner para escuchar eventos del menú
        std::thread::spawn(move || {
            let menu_channel = MenuEvent::receiver();

            loop {
                if let Ok(event) = menu_channel.recv() {
                    if event.id == config_id {
                        let _ = tx.send(TrayMessage::OpenConfig);
                    } else if event.id == stats_id {
                        let _ = tx.send(TrayMessage::ShowStats);
                    } else if event.id == quit_id {
                        let _ = tx.send(TrayMessage::Quit);
                        break; // Sale del loop cuando se cierra
                    }
                }
            }
        });

        Ok((menu, rx))
    }
    
    /// Verifica si hay mensajes del tray
    pub fn try_receive(&self) -> Option<TrayMessage> {
        self.menu_receiver.try_recv().ok()
    }
}
