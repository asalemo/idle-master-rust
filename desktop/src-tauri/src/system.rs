//! Native commands accept requests from the main application only.
use crate::{Control, qr::main_only};
use tauri::{
    AppHandle, Manager, WebviewWindow,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_notification::NotificationExt;

pub fn restore(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn label(value: &str) -> bool {
    !value.trim().is_empty() && value.len() <= 180 && !value.chars().any(char::is_control)
}

#[tauri::command]
pub fn background(window: WebviewWindow, open: String, quit: String) -> Result<(), ()> {
    main_only(&window).map_err(|_| ())?;
    if !label(&open) || !label(&quit) || window.get_webview_window("steam-sign-in").is_some() {
        return Err(());
    }
    let app = window.app_handle();
    let open = MenuItem::with_id(app, "restore", open, true, None::<&str>).map_err(|_| ())?;
    let quit = MenuItem::with_id(app, "quit", quit, true, None::<&str>).map_err(|_| ())?;
    let menu = Menu::with_items(app, &[&open, &quit]).map_err(|_| ())?;
    if let Some(tray) = app.tray_by_id("idle") {
        tray.set_menu(Some(menu)).map_err(|_| ())?;
    } else {
        let icon = app.default_window_icon().ok_or(())?.clone();
        TrayIconBuilder::with_id("idle")
            .icon(icon)
            .tooltip("Idle Master Rust")
            .menu(&menu)
            .show_menu_on_left_click(true)
            .on_menu_event(|app, event| match event.id().as_ref() {
                "restore" => restore(app),
                "quit" => {
                    if let Ok(mut session) = app.state::<Control>().lock() {
                        session.pipe.take();
                    }
                    app.exit(0);
                }
                _ => {}
            })
            .build(app)
            .map_err(|_| ())?;
    }
    // Never hide the window before a working restore path exists. Launching
    // the same program again also restores it on desktops without a tray.
    window.hide().map_err(|_| ())
}

#[tauri::command]
pub fn launch_at_login(window: WebviewWindow, enabled: Option<bool>) -> Result<bool, ()> {
    main_only(&window).map_err(|_| ())?;
    let manager = window.autolaunch();
    match enabled {
        Some(true) => manager.enable().map_err(|_| ())?,
        Some(false) => manager.disable().map_err(|_| ())?,
        None => (),
    }
    manager.is_enabled().map_err(|_| ())
}

pub fn notify(app: &AppHandle, message: &str, count: u64) -> bool {
    if !label(message) || count == 0 {
        return false;
    }
    app.notification()
        .builder()
        .title("Idle Master Rust")
        .body(format!("{message} · {count}"))
        .show()
        .is_ok()
}

#[test]
fn desktop_labels_are_bounded() {
    assert!(label("Afficher Idle Master"));
    assert!(!label("Quit\nRestart"));
    assert!(!label(""));
    assert!(!label(&"A".repeat(181)));
}
