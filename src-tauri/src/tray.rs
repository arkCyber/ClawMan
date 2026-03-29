use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::gateway::OpenClawGateway;

pub fn create_tray(app: &AppHandle) -> tauri::Result<()> {
  let show_i = MenuItem::with_id(app, "show", "Show OpenClaw", true, None::<&str>)?;
  let reapply_local_i = MenuItem::with_id(
    app,
    "reapply-local-model-defaults",
    "Reapply Local Model Defaults",
    true,
    None::<&str>,
  )?;
  let quit_i = MenuItem::with_id(app, "quit", "Quit completely", true, None::<&str>)?;
  let menu = Menu::with_items(app, &[&show_i, &reapply_local_i, &quit_i])?;

  let icon = app
    .default_window_icon()
    .ok_or_else(|| tauri::Error::Io(std::io::Error::new(
      std::io::ErrorKind::NotFound,
      "missing default window icon for tray",
    )))?
    .clone();

  let _ = TrayIconBuilder::with_id("openclaw-tray")
    .tooltip("OpenClaw")
    .icon(icon)
    .menu(&menu)
    .show_menu_on_left_click(false)
    .on_menu_event(move |app, event| match event.id.as_ref() {
      "quit" => {
        if let Some(gw) = app.try_state::<OpenClawGateway>() {
          let _ = gw.stop();
        }
        app.exit(0);
      }
      "show" => show_main_window(app),
      "reapply-local-model-defaults" => {
        if let Some(gw) = app.try_state::<OpenClawGateway>() {
          let _ = gw.reapply_local_model_defaults();
        }
      }
      _ => {}
    })
    .on_tray_icon_event(|tray, event| {
      if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
      } = event
      {
        let app = tray.app_handle();
        show_main_window(&app);
      }
    })
    .build(app);

  Ok(())
}

fn show_main_window(app: &AppHandle) {
  if let Some(window) = app.get_webview_window("main") {
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
  }
}
