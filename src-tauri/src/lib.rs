mod commands;
mod gateway;
mod tray;

pub use gateway::OpenClawGateway;

use log::{info, warn};
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .manage(OpenClawGateway::new())
    .invoke_handler(tauri::generate_handler![
      commands::start_gateway,
      commands::stop_gateway,
      commands::gateway_status,
      commands::gateway_health,
      commands::control_ui_connect_defaults,
      commands::reapply_local_model_defaults,
      commands::local_model_bootstrap_status,
      commands::local_model_bootstrap_diagnostics,
      commands::local_inference_completion,
    ])
    .setup(|app| {
      info!("ClawMan starting...");
      let gateway = app.state::<OpenClawGateway>();
      match gateway.start() {
        Ok(_) => info!("Auto-started OpenClaw Gateway"),
        Err(e) => warn!("Failed to auto-start OpenClaw Gateway: {e}"),
      }
      if let Err(e) = tray::create_tray(app.handle()) {
        warn!("System tray unavailable: {e}");
      }
      Ok(())
    })
    .on_window_event(|window, event| {
      if let tauri::WindowEvent::CloseRequested { api, .. } = event {
        info!("Window close requested; hiding (Gateway keeps running)");
        api.prevent_close();
        let _ = window.hide();
      }
    })
    .build(tauri::generate_context!())
    .expect("error while building tauri application")
    .run(|_app_handle, event| {
      if let tauri::RunEvent::ExitRequested { api, code, .. } = event {
        if code.is_none() {
          api.prevent_exit();
        }
      }
    });
}
