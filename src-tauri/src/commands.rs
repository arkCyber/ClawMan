use tauri::State;

use crate::gateway::{
  ControlUiConnectDefaults, GatewayStatus, LocalInferenceCompletionRequest,
  LocalInferenceCompletionResponse, LocalModelBootstrapStatus, OpenClawGateway,
};

#[tauri::command]
pub async fn start_gateway(gateway: State<'_, OpenClawGateway>) -> Result<String, String> {
  gateway.start()
}

#[tauri::command]
pub async fn stop_gateway(gateway: State<'_, OpenClawGateway>) -> Result<String, String> {
  gateway.stop()
}

#[tauri::command]
pub fn gateway_status(gateway: State<'_, OpenClawGateway>) -> Result<GatewayStatus, String> {
  Ok(gateway.status())
}

#[tauri::command]
pub fn gateway_health(gateway: State<'_, OpenClawGateway>) -> Result<bool, String> {
  Ok(gateway.is_healthy())
}

#[tauri::command]
pub fn control_ui_connect_defaults() -> Result<ControlUiConnectDefaults, String> {
  Ok(crate::gateway::resolve_control_ui_connect_defaults())
}

#[tauri::command]
pub fn reapply_local_model_defaults(gateway: State<'_, OpenClawGateway>) -> Result<String, String> {
  gateway.reapply_local_model_defaults()
}

#[tauri::command]
pub fn local_model_bootstrap_status(
  gateway: State<'_, OpenClawGateway>,
) -> Result<LocalModelBootstrapStatus, String> {
  Ok(gateway.local_model_bootstrap_status())
}

#[tauri::command]
pub fn local_model_bootstrap_diagnostics(
  gateway: State<'_, OpenClawGateway>,
) -> Result<Vec<String>, String> {
  Ok(gateway.local_model_bootstrap_diagnostics())
}

#[tauri::command]
pub fn local_inference_completion(
  gateway: State<'_, OpenClawGateway>,
  req: LocalInferenceCompletionRequest,
) -> Result<LocalInferenceCompletionResponse, String> {
  gateway.local_inference_completion(req)
}
