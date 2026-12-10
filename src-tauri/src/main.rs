#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod jiggler;

use std::sync::Mutex;
use std::time::Duration;

use tauri::{
    image::Image,
    menu::{CheckMenuItem, CheckMenuItemBuilder, MenuBuilder, MenuItem, SubmenuBuilder},
    tray::TrayIconBuilder,
    AppHandle, Manager,
};
use tauri_plugin_autostart::ManagerExt as AutostartExt;

use config::{Config, Method};

struct AppState {
    config: Mutex<Config>,
}

fn apply_autostart(app: &AppHandle, enabled: bool) {
    let manager = app.autolaunch();
    let _ = if enabled {
        manager.enable()
    } else {
        manager.disable()
    };
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .setup(|app| {
            let initial = config::load(app.handle());
            app.manage(AppState {
                config: Mutex::new(initial.clone()),
            });

            apply_autostart(app.handle(), initial.autostart);

            let toggle = CheckMenuItemBuilder::with_id("toggle", "Activo")
                .checked(initial.enabled)
                .build(app)?;

            let idle_defs: [(&str, &str, u64); 5] = [
                ("idle_60", "1 minuto", 60),
                ("idle_120", "2 minutos", 120),
                ("idle_180", "3 minutos", 180),
                ("idle_300", "5 minutos", 300),
                ("idle_600", "10 minutos", 600),
            ];
            let idle_items: Vec<CheckMenuItem<tauri::Wry>> = idle_defs
                .iter()
                .map(|(id, label, secs)| {
                    CheckMenuItemBuilder::with_id(*id, *label)
                        .checked(initial.idle_seconds == *secs)
                        .build(app)
                        .unwrap()
                })
                .collect();

            let mut idle_sub_builder = SubmenuBuilder::new(app, "Inactividad");
            for item in &idle_items {
                idle_sub_builder = idle_sub_builder.item(item);
            }
            let idle_sub = idle_sub_builder.build()?;

            let m_mouse = CheckMenuItemBuilder::with_id("method_mouse", "Mouse")
                .checked(initial.method == Method::Mouse)
                .build(app)?;
            let m_tecla = CheckMenuItemBuilder::with_id("method_tecla", "F15")
                .checked(initial.method == Method::Tecla)
                .build(app)?;
            let m_ambos = CheckMenuItemBuilder::with_id("method_ambos", "Ambos")
                .checked(initial.method == Method::Ambos)
                .build(app)?;
            let method_sub = SubmenuBuilder::new(app, "Método")
                .item(&m_mouse)
                .item(&m_tecla)
                .item(&m_ambos)
                .build()?;

            let screen = CheckMenuItemBuilder::with_id("screen", "Mantener pantalla encendida")
                .checked(initial.keep_screen_on)
                .build(app)?;
            let autostart = CheckMenuItemBuilder::with_id("autostart", "Iniciar con Windows")
                .checked(initial.autostart)
                .build(app)?;
            let quit = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;

            let menu = MenuBuilder::new(app)
                .item(&toggle)
                .separator()
                .item(&idle_sub)
                .item(&method_sub)
                .separator()
                .item(&screen)
                .item(&autostart)
                .separator()
                .item(&quit)
                .build()?;

            let toggle_c = toggle.clone();
            let idle_c = idle_items.clone();
            let mouse_c = m_mouse.clone();
            let tecla_c = m_tecla.clone();
            let ambos_c = m_ambos.clone();
            let screen_c = screen.clone();
            let autostart_c = autostart.clone();

            TrayIconBuilder::new()
                .icon(Image::from_bytes(include_bytes!("../icons/tray.png"))?)
                .tooltip("Mouse Moover")
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(move |app, event| {
                    let id = event.id().0.as_str();
                    let state = app.state::<AppState>();
                    let mut cfg = match state.config.lock() {
                        Ok(c) => c,
                        Err(_) => return,
                    };

                    match id {
                        "toggle" => {
                            cfg.enabled = !cfg.enabled;
                            let _ = toggle_c.set_checked(cfg.enabled);
                        }
                        "idle_60" | "idle_120" | "idle_180" | "idle_300" | "idle_600" => {
                            let secs: u64 = match id {
                                "idle_60" => 60,
                                "idle_120" => 120,
                                "idle_180" => 180,
                                "idle_300" => 300,
                                _ => 600,
                            };
                            cfg.idle_seconds = secs;
                            let values = [60u64, 120, 180, 300, 600];
                            for (idx, item) in idle_c.iter().enumerate() {
                                let _ = item.set_checked(secs == values[idx]);
                            }
                        }
                        "method_mouse" | "method_tecla" | "method_ambos" => {
                            cfg.method = match id {
                                "method_mouse" => Method::Mouse,
                                "method_tecla" => Method::Tecla,
                                _ => Method::Ambos,
                            };
                            let _ = mouse_c.set_checked(cfg.method == Method::Mouse);
                            let _ = tecla_c.set_checked(cfg.method == Method::Tecla);
                            let _ = ambos_c.set_checked(cfg.method == Method::Ambos);
                        }
                        "screen" => {
                            cfg.keep_screen_on = !cfg.keep_screen_on;
                            let _ = screen_c.set_checked(cfg.keep_screen_on);
                        }
                        "autostart" => {
                            cfg.autostart = !cfg.autostart;
                            let _ = autostart_c.set_checked(cfg.autostart);
                            apply_autostart(app, cfg.autostart);
                        }
                        "quit" => {
                            app.exit(0);
                            return;
                        }
                        _ => {}
                    }

                    config::save(app, &cfg);
                })
                .build(app)?;

            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                let state = handle.state::<AppState>();
                let (enabled, threshold, method, keep) = match state.config.lock() {
                    Ok(cfg) => (cfg.enabled, cfg.idle_seconds, cfg.method, cfg.keep_screen_on),
                    Err(_) => break,
                };

                if enabled {
                    jiggler::set_execution_state(keep);
                    if !jiggler::session_locked() && jiggler::idle_seconds() >= threshold {
                        match method {
                            Method::Mouse => {
                                jiggler::jiggle();
                            }
                            Method::Tecla => {
                                jiggler::press_f15();
                            }
                            Method::Ambos => {
                                jiggler::jiggle();
                                jiggler::press_f15();
                            }
                        }
                    }
                } else {
                    jiggler::release_execution_state();
                }

                std::thread::sleep(Duration::from_millis(1000));
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Mouse Moover");
}
