use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::io::Read;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use std::{env, fs};

use log::{error, info, warn};
use serde::{Deserialize, Serialize};
use serde_json::json;

pub struct OpenClawGateway {
  process: Arc<Mutex<Option<Child>>>,
  start_time: Arc<Mutex<Option<Instant>>>,
  local_model_diagnostics: Arc<Mutex<Vec<String>>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayStatus {
  pub running: bool,
  pub uptime_seconds: Option<u64>,
  pub last_error: Option<String>,
}

const LOCAL_MODEL_BOOTSTRAP_MARKER: &str = ".desktop-local-model-bootstrap.v1";
const DEFAULT_OLLAMA_BASE_URL: &str = "http://127.0.0.1:11434";
/// Default stack targets native llama.cpp HTTP server (`llama-server`, port 8080).
const DEFAULT_LLAMACPP_HTTP_BASE: &str = "http://127.0.0.1:8080";
const DEFAULT_LLAMACPP_COMPLETION_URL: &str = "http://127.0.0.1:8080/completion";
const LLAMACPP_PROVIDER_ID: &str = "llamacpp";
const DEFAULT_LLAMACPP_MODEL_ID: &str = "local";
const DEFAULT_LOCAL_MODEL: &str = "llamacpp/local";
/// Ollama-backed default model targets use this prefix (keep aligned with `OLLAMA_MODEL_REF_PREFIX` in `src/agents/ollama-defaults.ts` and UI `OLLAMA_LOCAL_MODEL_PREFIX`).
const OLLAMA_LOCAL_MODEL_PREFIX: &str = "ollama/";
const LOCAL_MODEL_DIAGNOSTICS_LIMIT: usize = 200;
const GATEWAY_LISTEN_PORT: u16 = 18_789;
const GATEWAY_LISTEN_WAIT_MS: u64 = 45_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalModelBootstrapStatus {
  pub marker_present: bool,
  pub default_model_target: String,
  pub configured_primary_model: Option<String>,
  pub ollama_base_url: String,
  pub ollama_cli_available: bool,
  pub ollama_model_ready: bool,
  pub ollama_endpoint_reachable: bool,
  pub strict_startup_enabled: bool,
  pub strict_startup_block_reason: Option<String>,
  pub local_inference_autostart_enabled: bool,
  pub local_inference_start_command: String,
  pub local_inference_start_wait_ms: u64,
  pub local_inference_completion_url: String,
  pub local_inference_completion_reachable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalInferenceCompletionRequest {
  pub prompt: String,
  pub max_tokens: Option<u32>,
  pub temperature: Option<f32>,
  pub stop: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalInferenceCompletionResponse {
  pub text: String,
  pub endpoint: String,
}

/// Resolved from `openclaw dashboard --no-open` so the embedded control UI can connect without
/// manual token entry (`config get` redacts secrets).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlUiConnectDefaults {
  pub gateway_ws_url: String,
  pub token: Option<String>,
  pub token_unavailable_reason: Option<String>,
}

/// Repo root: `src-tauri/` -> one level up.
fn workspace_root() -> PathBuf {
  let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
  manifest_dir
    .parent()
    .map(PathBuf::from)
    .unwrap_or_else(|| manifest_dir.clone())
}

fn bootstrap_marker_path() -> Option<PathBuf> {
  let home = env::var("HOME").ok()?;
  Some(PathBuf::from(home).join(".openclaw").join(LOCAL_MODEL_BOOTSTRAP_MARKER))
}

fn should_skip_local_model_bootstrap() -> bool {
  let raw = env::var("CLAWMAN_SKIP_LOCAL_MODEL_BOOTSTRAP").unwrap_or_default();
  matches!(raw.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on")
}

fn desired_default_model() -> String {
  let raw = env::var("CLAWMAN_DEFAULT_LOCAL_MODEL").unwrap_or_default();
  let trimmed = raw.trim();
  if trimmed.is_empty() {
    DEFAULT_LOCAL_MODEL.to_string()
  } else {
    trimmed.to_string()
  }
}

fn desired_ollama_base_url() -> String {
  let raw = env::var("CLAWMAN_OLLAMA_BASE_URL").unwrap_or_default();
  let trimmed = raw.trim();
  if trimmed.is_empty() {
    DEFAULT_OLLAMA_BASE_URL.to_string()
  } else {
    trimmed.to_string()
  }
}

fn desired_llamacpp_http_base() -> String {
  let raw = env::var("CLAWMAN_LLAMACPP_BASE_URL").unwrap_or_default();
  let trimmed = raw.trim();
  if trimmed.is_empty() {
    DEFAULT_LLAMACPP_HTTP_BASE.to_string()
  } else {
    trimmed.trim_end_matches('/').to_string()
  }
}

/// Chooses Ollama vs llama.cpp HTTP defaults for autostart, completion probes, and config bootstrap.
fn infer_uses_ollama_stack(model: &str, stack_env_raw: &str) -> bool {
  let t = stack_env_raw.trim().to_ascii_lowercase();
  if t == "ollama" {
    return true;
  }
  if t == "llamacpp" || t == "llama.cpp" || t == "llama-cpp" {
    return false;
  }
  model.trim().starts_with(OLLAMA_LOCAL_MODEL_PREFIX)
}

fn uses_ollama_local_stack() -> bool {
  let stack_env = env::var("CLAWMAN_LOCAL_INFERENCE_STACK").unwrap_or_default();
  infer_uses_ollama_stack(&desired_default_model(), &stack_env)
}

fn probe_http_base_url_for_local_stack() -> String {
  if uses_ollama_local_stack() {
    desired_ollama_base_url()
  } else {
    desired_llamacpp_http_base()
  }
}

/// Default desktop completion probe targets Ollama `/api/generate` (same host/port as `baseUrl`).
fn ollama_generate_url_for_base(base_url: &str) -> String {
  let base = base_url.trim().trim_end_matches('/');
  format!("{base}/api/generate")
}

fn default_ollama_generate_completion_url() -> String {
  ollama_generate_url_for_base(&desired_ollama_base_url())
}

fn default_llamacpp_completion_url() -> String {
  let raw = env::var("CLAWMAN_LLAMACPP_COMPLETION_URL").unwrap_or_default();
  let trimmed = raw.trim();
  if trimmed.is_empty() {
    DEFAULT_LLAMACPP_COMPLETION_URL.to_string()
  } else {
    trimmed.to_string()
  }
}

fn default_local_inference_completion_url() -> String {
  if uses_ollama_local_stack() {
    default_ollama_generate_completion_url()
  } else {
    default_llamacpp_completion_url()
  }
}

fn llamacpp_openai_base_for_bootstrap() -> String {
  let base = desired_llamacpp_http_base();
  format!("{}/v1", base.trim_end_matches('/'))
}

fn strict_local_model_startup_enabled() -> bool {
  let raw = env::var("CLAWMAN_LOCAL_MODEL_STRICT_STARTUP").unwrap_or_default();
  parse_truthy_flag(&raw)
}

fn parse_truthy_flag(raw: &str) -> bool {
  matches!(raw.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on")
}

fn parse_local_inference_autostart_flag(raw: &str) -> bool {
  if raw.trim().is_empty() {
    return true;
  }
  !matches!(raw.trim().to_ascii_lowercase().as_str(), "0" | "false" | "no" | "off")
}

fn local_inference_autostart_enabled() -> bool {
  let raw = env::var("CLAWMAN_LOCAL_INFERENCE_AUTOSTART").unwrap_or_default();
  parse_local_inference_autostart_flag(&raw)
}

fn local_inference_start_command() -> String {
  let raw = env::var("CLAWMAN_LOCAL_INFERENCE_START_COMMAND").unwrap_or_default();
  let trimmed = raw.trim();
  if !trimmed.is_empty() {
    return trimmed.to_string();
  }
  if uses_ollama_local_stack() {
    "ollama serve".to_string()
  } else {
    String::new()
  }
}

fn local_inference_start_wait_ms() -> u64 {
  let raw = env::var("CLAWMAN_LOCAL_INFERENCE_START_WAIT_MS").unwrap_or_default();
  parse_local_inference_wait_ms(&raw)
}

fn local_inference_completion_url() -> String {
  let raw = env::var("CLAWMAN_LOCAL_INFERENCE_COMPLETION_URL").unwrap_or_default();
  let trimmed = raw.trim();
  if trimmed.is_empty() {
    default_local_inference_completion_url()
  } else {
    trimmed.to_string()
  }
}

fn completion_uses_ollama_generate_api(url: &str) -> bool {
  url.contains("/api/generate")
}

fn parse_http_url_for_post(url: &str) -> Result<(String, u16, String), String> {
  let trimmed = url.trim();
  let without_scheme = trimmed
    .strip_prefix("http://")
    .ok_or_else(|| format!("only http:// URLs are supported: '{url}'"))?;
  let (authority, path) = if let Some((a, p)) = without_scheme.split_once('/') {
    (a, format!("/{}", p))
  } else {
    (without_scheme, "/".to_string())
  };
  if authority.is_empty() {
    return Err(format!("invalid URL authority: '{url}'"));
  }
  let (host, port) = if let Some((h, p)) = authority.rsplit_once(':') {
    let parsed = p
      .parse::<u16>()
      .map_err(|e| format!("invalid URL port in '{url}': {e}"))?;
    (h.to_string(), parsed)
  } else {
    (authority.to_string(), 80)
  };
  Ok((host, port, path))
}

fn local_inference_completion_reachable(completion_url: &str) -> bool {
  let Ok((host, port, _path)) = parse_http_url_for_post(completion_url) else {
    return false;
  };
  connect_with_timeout(&host, port, 1_500).is_ok()
}

fn wait_for_local_inference_completion(completion_url: &str, wait_ms: u64) -> bool {
  if wait_ms == 0 {
    return local_inference_completion_reachable(completion_url);
  }
  let mut elapsed = 0_u64;
  let step_ms = 250_u64;
  while elapsed <= wait_ms {
    if local_inference_completion_reachable(completion_url) {
      return true;
    }
    thread::sleep(Duration::from_millis(step_ms));
    elapsed = elapsed.saturating_add(step_ms);
  }
  false
}

/// Wait until the gateway HTTP/WebSocket port accepts connections (child may spawn before bind).
fn wait_for_loopback_gateway_listen(port: u16, timeout_ms: u64) -> bool {
  let step_ms = 250_u64;
  let mut elapsed = 0_u64;
  while elapsed <= timeout_ms {
    if connect_with_timeout("127.0.0.1", port, 400).is_ok() {
      return true;
    }
    thread::sleep(Duration::from_millis(step_ms));
    elapsed = elapsed.saturating_add(step_ms);
  }
  false
}

fn http_post_json(url: &str, body: &str, read_timeout_ms: u64) -> Result<String, String> {
  use std::io::Write;
  let (host, port, path) = parse_http_url_for_post(url)?;
  let mut stream = connect_with_timeout(&host, port, 2_500)?;
  let _ = stream.set_read_timeout(Some(Duration::from_millis(read_timeout_ms)));
  let _ = stream.set_write_timeout(Some(Duration::from_millis(5_000)));
  let req = format!(
    "POST {path} HTTP/1.1\r\nHost: {host}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
    body.len(),
    body
  );
  stream
    .write_all(req.as_bytes())
    .map_err(|e| format!("request write failed: {e}"))?;
  let response = read_to_string_limited(&mut stream, 1_048_576)
    .map_err(|e| format!("response read failed: {e}"))?;
  extract_http_200_body(&response)
}

fn connect_with_timeout(host: &str, port: u16, timeout_ms: u64) -> Result<TcpStream, String> {
  let addrs = (host, port)
    .to_socket_addrs()
    .map_err(|e| format!("resolve failed for {host}:{port}: {e}"))?;
  let timeout = Duration::from_millis(timeout_ms);
  for addr in addrs {
    if let Ok(stream) = TcpStream::connect_timeout(&addr, timeout) {
      return Ok(stream);
    }
  }
  Err(format!("connect timeout for {host}:{port}"))
}

fn extract_http_200_body(response: &str) -> Result<String, String> {
  let (head, body_part) = response
    .split_once("\r\n\r\n")
    .ok_or_else(|| "invalid HTTP response (missing header separator)".to_string())?;
  let status_line = head.lines().next().unwrap_or_default();
  if !status_line.contains(" 200 ") {
    let body_preview = truncate_for_log(body_part.trim(), 4_096);
    return Err(format!(
      "endpoint returned non-200 status: {status_line}; body={body_preview}"
    ));
  }
  Ok(body_part.to_string())
}

fn extract_inference_text(payload: &serde_json::Value) -> Result<String, String> {
  if let Some(err) = payload.get("error") {
    if let Some(message) = err.as_str() {
      return Err(format!("inference error: {message}"));
    }
    if let Some(message) = err.get("message").and_then(|v| v.as_str()) {
      return Err(format!("inference error: {message}"));
    }
    return Err("inference error (unknown format)".to_string());
  }

  if let Some(response) = payload.get("response").and_then(|v| v.as_str()) {
    let trimmed = response.trim();
    if !trimmed.is_empty() {
      return Ok(trimmed.to_string());
    }
  }

  if let Some(content) = payload
    .get("choices")
    .and_then(|v| v.as_array())
    .and_then(|choices| choices.first())
    .and_then(|choice| choice.get("message"))
    .and_then(|msg| msg.get("content"))
    .and_then(|v| v.as_str())
  {
    let trimmed = content.trim();
    if !trimmed.is_empty() {
      return Ok(trimmed.to_string());
    }
  }

  let text = payload
    .get("content")
    .and_then(|v| v.as_str())
    .or_else(|| payload.get("text").and_then(|v| v.as_str()))
    .or_else(|| {
      payload
        .get("choices")
        .and_then(|v| v.as_array())
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("text"))
        .and_then(|v| v.as_str())
    })
    .unwrap_or_default()
    .to_string();

  if text.trim().is_empty() {
    return Err("inference response did not include content/text".to_string());
  }
  Ok(text)
}

fn truncate_for_log(s: &str, max_chars: usize) -> String {
  if s.chars().count() <= max_chars {
    return s.to_string();
  }
  let mut out = String::new();
  for (i, ch) in s.chars().enumerate() {
    if i >= max_chars {
      break;
    }
    out.push(ch);
  }
  out.push_str("…(truncated)");
  out
}

fn read_to_string_limited(stream: &mut TcpStream, max_bytes: usize) -> Result<String, String> {
  let mut buf = Vec::new();
  let mut chunk = [0_u8; 8192];
  loop {
    let n = stream.read(&mut chunk).map_err(|e| e.to_string())?;
    if n == 0 {
      break;
    }
    if buf.len().saturating_add(n) > max_bytes {
      return Err(format!("response too large (>{} bytes)", max_bytes));
    }
    buf.extend_from_slice(&chunk[..n]);
  }
  String::from_utf8(buf).map_err(|e| format!("invalid utf-8 response: {e}"))
}

fn parse_local_inference_wait_ms(raw: &str) -> u64 {
  raw.trim().parse::<u64>().ok().map(|v| v.min(60_000)).unwrap_or(8_000)
}

fn spawn_local_inference_start_command(command: &str) -> Result<(), String> {
  Command::new("sh")
    .arg("-lc")
    .arg(command)
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .map(|_| ())
    .map_err(|e| format!("failed to start local inference command '{command}': {e}"))
}

fn run_openclaw_command(root: &PathBuf, args: &[&str]) -> Result<String, String> {
  let output = Command::new("node")
    .current_dir(root)
    .arg("openclaw.mjs")
    .args(args)
    .output()
    .map_err(|e| format!("spawn failed for openclaw {:?}: {e}", args))?;
  if !output.status.success() {
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    return Err(format!(
      "openclaw {:?} exited with {}. stdout='{}' stderr='{}'",
      args,
      output.status,
      stdout,
      stderr
    ));
  }
  Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn run_openclaw_dashboard_no_open_combined(root: &PathBuf) -> Result<String, String> {
  let output = Command::new("node")
    .current_dir(root)
    .arg("openclaw.mjs")
    .arg("dashboard")
    .arg("--no-open")
    .output()
    .map_err(|e| format!("spawn failed for openclaw dashboard: {e}"))?;
  if !output.status.success() {
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    return Err(format!(
      "openclaw dashboard exited with {}. stdout='{}' stderr='{}'",
      output.status, stdout, stderr
    ));
  }
  let stdout = String::from_utf8_lossy(&output.stdout);
  let stderr = String::from_utf8_lossy(&output.stderr);
  Ok(format!("{stdout}\n{stderr}"))
}

fn http_url_to_ws_url(http_url: &str) -> Option<String> {
  let trimmed = http_url.trim();
  let (scheme, after_scheme) = if let Some(rest) = trimmed.strip_prefix("https://") {
    ("wss", rest)
  } else if let Some(rest) = trimmed.strip_prefix("http://") {
    ("ws", rest)
  } else {
    return None;
  };
  let (authority, path_part) = if let Some(idx) = after_scheme.find('/') {
    (&after_scheme[..idx], &after_scheme[idx..])
  } else {
    (after_scheme, "/")
  };
  if authority.is_empty() {
    return None;
  }
  let path = path_part.trim_end_matches('/');
  if path.is_empty() || path == "/" {
    Some(format!("{scheme}://{authority}"))
  } else {
    Some(format!("{scheme}://{authority}{path}"))
  }
}

fn decode_token_fragment(raw: &str) -> String {
  percent_encoding::percent_decode_str(raw)
    .decode_utf8_lossy()
    .to_string()
}

fn parse_dashboard_url_line(line: &str) -> Option<(String, Option<String>)> {
  let prefix = "Dashboard URL: ";
  let rest = line.trim().strip_prefix(prefix)?.trim();
  let (http_part, fragment) = if let Some((h, frag)) = rest.split_once('#') {
    (h.trim(), Some(frag.trim()))
  } else {
    (rest, None)
  };
  let ws = http_url_to_ws_url(http_part)?;
  let token = fragment.and_then(|f| {
    f.strip_prefix("token=").map(decode_token_fragment).and_then(|t| {
      let t = t.trim().to_string();
      if t.is_empty() {
        None
      } else {
        Some(t)
      }
    })
  });
  Some((ws, token))
}

fn scan_dashboard_token_warnings(output: &str) -> Option<String> {
  for line in output.lines() {
    let t = line.trim();
    if t.contains("Token auto-auth is disabled for SecretRef-managed") {
      return Some(
        "Gateway token is SecretRef-managed; set OPENCLAW_GATEWAY_TOKEN for the desktop app or resolve your secret provider."
          .to_string(),
      );
    }
    if let Some(rest) = t.strip_prefix("Token auto-auth unavailable: ") {
      let msg = rest.trim();
      if !msg.is_empty() {
        return Some(msg.to_string());
      }
    }
  }
  None
}

pub fn resolve_control_ui_connect_defaults() -> ControlUiConnectDefaults {
  let root = workspace_root();
  let combined = match run_openclaw_dashboard_no_open_combined(&root) {
    Ok(c) => c,
    Err(e) => {
      warn!("control UI connect defaults: `openclaw dashboard --no-open` failed: {e}");
      return ControlUiConnectDefaults {
        gateway_ws_url: "ws://127.0.0.1:18789".to_string(),
        token: None,
        token_unavailable_reason: Some(e),
      };
    }
  };
  let note_from_output = scan_dashboard_token_warnings(&combined);
  for line in combined.lines() {
    if let Some((ws, tok)) = parse_dashboard_url_line(line) {
      let token_unavailable_reason = if tok.is_none() {
        note_from_output
      } else {
        None
      };
      return ControlUiConnectDefaults {
        gateway_ws_url: ws,
        token: tok,
        token_unavailable_reason,
      };
    }
  }
  ControlUiConnectDefaults {
    gateway_ws_url: "ws://127.0.0.1:18789".to_string(),
    token: None,
    token_unavailable_reason: Some(note_from_output.unwrap_or_else(|| {
      "Dashboard URL line not found in `openclaw dashboard --no-open` output.".to_string()
    })),
  }
}

fn has_config_value(root: &PathBuf, path: &str) -> bool {
  match run_openclaw_command(root, &["config", "get", path]) {
    Ok(v) => {
      let trimmed = v.trim();
      !trimmed.is_empty() && trimmed != "null" && trimmed != "\"\""
    }
    Err(_) => false,
  }
}

fn get_config_value(root: &PathBuf, path: &str) -> Option<String> {
  run_openclaw_command(root, &["config", "get", path]).ok().and_then(|v| {
    let trimmed = v.trim().to_string();
    if trimmed.is_empty() || trimmed == "null" {
      None
    } else {
      Some(trimmed)
    }
  })
}

fn ollama_cli_available() -> bool {
  Command::new("ollama")
    .arg("--version")
    .output()
    .map(|o| o.status.success())
    .unwrap_or(false)
}

fn llama_server_cli_available() -> bool {
  Command::new("sh")
    .arg("-lc")
    .arg("command -v llama-server >/dev/null 2>&1")
    .status()
    .map(|s| s.success())
    .unwrap_or(false)
}

fn local_ollama_model_ready(model_ref: &str) -> bool {
  let model_ref = model_ref.trim();
  let Some(model_id) = model_ref.strip_prefix(OLLAMA_LOCAL_MODEL_PREFIX) else {
    return false;
  };
  let probe = Command::new("ollama").arg("show").arg(model_id).output();
  if let Ok(output) = probe {
    if output.status.success() {
      return true;
    }
  }
  false
}

fn parse_host_port(base_url: &str) -> Option<(String, u16)> {
  let without_scheme = base_url
    .trim()
    .strip_prefix("http://")
    .or_else(|| base_url.trim().strip_prefix("https://"))
    .unwrap_or(base_url.trim());
  let authority = without_scheme.split('/').next()?.trim();
  if authority.is_empty() {
    return None;
  }
  if let Some(stripped) = authority.strip_prefix('[') {
    let end = stripped.find(']')?;
    let host = stripped[..end].to_string();
    let rest = &stripped[end + 1..];
    let port = if let Some(p) = rest.strip_prefix(':') {
      p.parse::<u16>().ok()?
    } else {
      11434
    };
    return Some((host, port));
  }
  let mut parts = authority.rsplitn(2, ':');
  let tail = parts.next()?.trim();
  let head = parts.next().map(str::trim);
  if let Some(host) = head {
    if !host.is_empty() && tail.chars().all(|c| c.is_ascii_digit()) {
      return Some((host.to_string(), tail.parse::<u16>().ok()?));
    }
  }
  Some((authority.to_string(), 11434))
}

fn ollama_endpoint_reachable(base_url: &str) -> bool {
  let Some((host, port)) = parse_host_port(base_url) else {
    return false;
  };
  TcpStream::connect((host.as_str(), port)).is_ok()
}

fn detect_local_ollama_model(model_ref: &str) {
  let model_ref = model_ref.trim();
  if local_ollama_model_ready(model_ref) {
    if let Some(model_id) = model_ref.strip_prefix(OLLAMA_LOCAL_MODEL_PREFIX) {
      info!("Detected local Ollama model: {}", model_id);
    }
  } else if let Some(model_id) = model_ref.strip_prefix(OLLAMA_LOCAL_MODEL_PREFIX) {
    warn!(
      "Could not verify local Ollama model '{}'. Startup continues and you can pull/switch models later.",
      model_id
    );
  }
}

fn bootstrap_local_model_defaults(root: &PathBuf) -> Result<(), String> {
  if should_skip_local_model_bootstrap() {
    info!("Skipping local model bootstrap (CLAWMAN_SKIP_LOCAL_MODEL_BOOTSTRAP enabled)");
    return Ok(());
  }
  if let Some(marker) = bootstrap_marker_path() {
    if marker.exists() {
      return Ok(());
    }
  }

  let model_ref = desired_default_model();
  let uses_ollama = uses_ollama_local_stack();

  let mut updates = Vec::new();
  if !has_config_value(root, "models.mode") {
    updates.push(json!({"path":"models.mode","value":"merge"}));
  }

  if uses_ollama {
    let ollama_base_url = desired_ollama_base_url();
    detect_local_ollama_model(&model_ref);
    if !has_config_value(root, "models.providers.ollama.apiKey") {
      updates.push(json!({"path":"models.providers.ollama.apiKey","value":"ollama-local"}));
    }
    if !has_config_value(root, "models.providers.ollama.baseUrl") {
      updates.push(json!({"path":"models.providers.ollama.baseUrl","value":ollama_base_url}));
    }
    if !has_config_value(root, "models.providers.ollama.api") {
      updates.push(json!({"path":"models.providers.ollama.api","value":"ollama"}));
    }
  } else {
    let openai_base = llamacpp_openai_base_for_bootstrap();
    let llamacpp_models = json!([{
      "id": DEFAULT_LLAMACPP_MODEL_ID,
      "name": "Llama.cpp (local server)",
      "reasoning": false,
      "input": ["text"],
      "cost": {"input": 0, "output": 0, "cacheRead": 0, "cacheWrite": 0},
      "contextWindow": 8192,
      "maxTokens": 2048,
    }]);
    let pfx = format!("models.providers.{LLAMACPP_PROVIDER_ID}");
    if !has_config_value(root, &format!("{pfx}.apiKey")) {
      updates.push(json!({"path":format!("{pfx}.apiKey"), "value":"custom-local"}));
    }
    if !has_config_value(root, &format!("{pfx}.baseUrl")) {
      updates.push(json!({"path":format!("{pfx}.baseUrl"), "value":openai_base}));
    }
    if !has_config_value(root, &format!("{pfx}.api")) {
      updates.push(json!({"path":format!("{pfx}.api"), "value":"openai-completions"}));
    }
    if !has_config_value(root, &format!("{pfx}.models")) {
      updates.push(json!({"path":format!("{pfx}.models"), "value": llamacpp_models}));
    }
  }

  if !has_config_value(root, "agents.defaults.model.primary") {
    updates.push(json!({"path":"agents.defaults.model.primary","value":model_ref}));
  }

  if !updates.is_empty() {
    let batch = serde_json::to_string(&updates).map_err(|e| format!("batch encode failed: {e}"))?;
    run_openclaw_command(root, &["config", "set", "--batch-json", &batch])?;
    info!(
      "Initialized default local model config via batch transaction ({} updates).",
      updates.len()
    );
  } else {
    info!("Local model bootstrap found existing user config; no defaults overwritten.");
  }

  if let Some(marker) = bootstrap_marker_path() {
    if let Some(parent) = marker.parent() {
      let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(marker, "ok\n");
  }
  Ok(())
}

fn clear_bootstrap_marker() {
  if let Some(marker) = bootstrap_marker_path() {
    let _ = fs::remove_file(marker);
  }
}

impl OpenClawGateway {
  pub fn new() -> Self {
    Self {
      process: Arc::new(Mutex::new(None)),
      start_time: Arc::new(Mutex::new(None)),
      local_model_diagnostics: Arc::new(Mutex::new(Vec::new())),
    }
  }

  fn push_local_model_diagnostic(&self, message: impl Into<String>) {
    let mut guard = self.local_model_diagnostics.lock().unwrap();
    guard.push(message.into());
    if guard.len() > LOCAL_MODEL_DIAGNOSTICS_LIMIT {
      let drain = guard.len() - LOCAL_MODEL_DIAGNOSTICS_LIMIT;
      guard.drain(0..drain);
    }
  }

  pub fn start(&self) -> Result<String, String> {
    let mut process_guard = self.process.lock().unwrap();
    if process_guard.is_some() {
      return Ok("Gateway already running".to_string());
    }

    info!("Starting OpenClaw Gateway...");

    if Command::new("node").arg("--version").output().is_err() {
      return Err(
        "Node.js not found. Please install Node.js to run OpenClaw Gateway.".to_string(),
      );
    }

    let root = workspace_root();
    if let Err(e) = bootstrap_local_model_defaults(&root) {
      warn!("Local model bootstrap skipped due to setup error: {e}");
      self.push_local_model_diagnostic(format!("[warn] bootstrap skipped: {e}"));
    }

    let completion_url = local_inference_completion_url();
    if !local_inference_completion_reachable(&completion_url) && local_inference_autostart_enabled()
    {
      let start_cmd = local_inference_start_command();
      if start_cmd.trim().is_empty() {
        self.push_local_model_diagnostic(format!(
          "[info] local inference completion endpoint unreachable at {}; autostart command is empty (set CLAWMAN_LOCAL_INFERENCE_START_COMMAND or start your server manually)",
          completion_url
        ));
      } else {
        self.push_local_model_diagnostic(format!(
          "[info] local inference completion endpoint unreachable at {}; attempting autostart with '{}'",
          completion_url, start_cmd
        ));
        match spawn_local_inference_start_command(&start_cmd) {
          Ok(_) => {
            let wait_ms = local_inference_start_wait_ms();
            let reachable = wait_for_local_inference_completion(&completion_url, wait_ms);
            if reachable {
              self.push_local_model_diagnostic(format!(
                "[info] local inference autostart succeeded; completion endpoint became reachable within {}ms",
                wait_ms
              ));
            } else {
              self.push_local_model_diagnostic(format!(
                "[warn] local inference autostart attempted but completion endpoint still unreachable after {}ms",
                wait_ms
              ));
            }
          }
          Err(e) => {
            self.push_local_model_diagnostic(format!("[warn] local inference autostart failed: {e}"));
          }
        }
      }
    }

    let local_status = self.local_model_bootstrap_status();
    self.push_local_model_diagnostic(format!(
      "[info] status model={} configured={} cli={} api={} model_ready={}",
      local_status.default_model_target,
      local_status
        .configured_primary_model
        .clone()
        .unwrap_or_else(|| "unset".to_string()),
      local_status.ollama_cli_available,
      local_status.ollama_endpoint_reachable,
      local_status.ollama_model_ready
    ));
    let strict_blocks = if uses_ollama_local_stack() {
      strict_local_model_startup_enabled()
        && (!local_status.ollama_endpoint_reachable
          || !local_status.ollama_model_ready
          || !local_status.local_inference_completion_reachable)
    } else {
      strict_local_model_startup_enabled() && !local_status.local_inference_completion_reachable
    };
    if strict_blocks {
      let reason = format!(
        "Strict local-model startup gate blocked launch: ollama_stack={} endpoint_reachable={} model_ready={} completion_reachable={} target={} base_url={}",
        uses_ollama_local_stack(),
        local_status.ollama_endpoint_reachable,
        local_status.ollama_model_ready,
        local_status.local_inference_completion_reachable,
        local_status.default_model_target,
        local_status.ollama_base_url
      );
      self.push_local_model_diagnostic(format!("[error] {reason}"));
      return Err(reason);
    }

    let mut cmd = Command::new("node");
    cmd.current_dir(&root)
      .arg("openclaw.mjs")
      .arg("gateway")
      .arg("run")
      .arg("--port")
      .arg(GATEWAY_LISTEN_PORT.to_string())
      .arg("--control-ui");
    if env::var("OLLAMA_API_KEY").is_err() {
      cmd.env("OLLAMA_API_KEY", "ollama-local");
    }
    let child = cmd
      .spawn()
      .map_err(|e| {
        error!("Failed to start OpenClaw Gateway: {}", e);
        format!("Failed to start Gateway: {e}")
      })?;

    *process_guard = Some(child);
    *self.start_time.lock().unwrap() = Some(Instant::now());

    if wait_for_loopback_gateway_listen(GATEWAY_LISTEN_PORT, GATEWAY_LISTEN_WAIT_MS) {
      self.push_local_model_diagnostic(format!(
        "[info] gateway listen port {} is accepting connections",
        GATEWAY_LISTEN_PORT
      ));
    } else {
      warn!(
        "Gateway process spawned but port {} did not accept connections within {}ms (UI may retry)",
        GATEWAY_LISTEN_PORT, GATEWAY_LISTEN_WAIT_MS
      );
      self.push_local_model_diagnostic(format!(
        "[warn] gateway port {} not ready within {}ms; check logs if the UI cannot connect",
        GATEWAY_LISTEN_PORT, GATEWAY_LISTEN_WAIT_MS
      ));
    }

    info!("OpenClaw Gateway started from {}", root.display());
    self.push_local_model_diagnostic(format!(
      "[info] gateway started from {}",
      root.display()
    ));
    Ok("OpenClaw Gateway started".to_string())
  }

  pub fn stop(&self) -> Result<String, String> {
    let mut process_guard = self.process.lock().unwrap();
    if let Some(mut child) = process_guard.take() {
      info!("Stopping OpenClaw Gateway...");

      match child.kill() {
        Ok(_) => {
          *self.start_time.lock().unwrap() = None;
          info!("OpenClaw Gateway stopped successfully");
          Ok("OpenClaw Gateway stopped".to_string())
        }
        Err(e) => {
          error!("Failed to stop OpenClaw Gateway: {}", e);
          Err(format!("Failed to stop Gateway: {e}"))
        }
      }
    } else {
      warn!("Attempted to stop Gateway but it's not running");
      Ok("Gateway not running".to_string())
    }
  }

  pub fn status(&self) -> GatewayStatus {
    let process_guard = self.process.lock().unwrap();
    let start_time_guard = self.start_time.lock().unwrap();

    let running = process_guard.is_some();
    let uptime_seconds = start_time_guard.map(|start| start.elapsed().as_secs());

    GatewayStatus {
      running,
      uptime_seconds,
      last_error: None,
    }
  }

  pub fn is_healthy(&self) -> bool {
    let process_guard = self.process.lock().unwrap();
    if let Some(child) = process_guard.as_ref() {
      child.id() > 0
    } else {
      false
    }
  }

  pub fn reapply_local_model_defaults(&self) -> Result<String, String> {
    let root = workspace_root();
    clear_bootstrap_marker();
    bootstrap_local_model_defaults(&root)?;
    self.push_local_model_diagnostic("[info] re-applied local model defaults");
    Ok("Reapplied local model bootstrap defaults".to_string())
  }

  pub fn local_model_bootstrap_status(&self) -> LocalModelBootstrapStatus {
    let root = workspace_root();
    let default_model_target = desired_default_model();
    let uses_ollama = uses_ollama_local_stack();
    let ollama_base_url = probe_http_base_url_for_local_stack();
    let marker_present = bootstrap_marker_path().map(|p| p.exists()).unwrap_or(false);
    let strict_enabled = strict_local_model_startup_enabled();
    let ollama_cli_ok = if uses_ollama {
      ollama_cli_available()
    } else {
      llama_server_cli_available()
    };
    let completion_url = local_inference_completion_url();
    let completion_ok = local_inference_completion_reachable(&completion_url);
    let ollama_endpoint_ok = ollama_endpoint_reachable(&ollama_base_url);
    let ollama_model_ok = if uses_ollama {
      local_ollama_model_ready(&default_model_target)
    } else {
      completion_ok
    };
    let strict_gate_failed = if uses_ollama {
      strict_enabled && (!ollama_endpoint_ok || !ollama_model_ok || !completion_ok)
    } else {
      strict_enabled && !completion_ok
    };
    let strict_block_reason = if strict_gate_failed {
      Some(format!(
        "Strict startup is enabled and local model probes are not ready (ollama_stack={} endpoint_reachable={} model_ready={} completion_reachable={}, target={}, base_url={}, completion_url={}).",
        uses_ollama,
        ollama_endpoint_ok,
        ollama_model_ok,
        completion_ok,
        default_model_target,
        ollama_base_url,
        completion_url
      ))
    } else {
      None
    };
    LocalModelBootstrapStatus {
      marker_present,
      default_model_target: default_model_target.clone(),
      configured_primary_model: get_config_value(&root, "agents.defaults.model.primary"),
      ollama_base_url: ollama_base_url.clone(),
      ollama_cli_available: ollama_cli_ok,
      ollama_model_ready: ollama_model_ok,
      ollama_endpoint_reachable: ollama_endpoint_ok,
      strict_startup_enabled: strict_enabled,
      strict_startup_block_reason: strict_block_reason,
      local_inference_autostart_enabled: local_inference_autostart_enabled(),
      local_inference_start_command: local_inference_start_command(),
      local_inference_start_wait_ms: local_inference_start_wait_ms(),
      local_inference_completion_url: completion_url,
      local_inference_completion_reachable: completion_ok,
    }
  }

  pub fn local_model_bootstrap_diagnostics(&self) -> Vec<String> {
    self.local_model_diagnostics.lock().unwrap().clone()
  }

  pub fn local_inference_completion(
    &self,
    req: LocalInferenceCompletionRequest,
  ) -> Result<LocalInferenceCompletionResponse, String> {
    let endpoint = local_inference_completion_url();
    let use_ollama = completion_uses_ollama_generate_api(&endpoint);
    let read_timeout_ms = if use_ollama { 180_000 } else { 120_000 };
    let model_ref = desired_default_model();
    let trimmed_ref = model_ref.trim();
    let ollama_model_id = trimmed_ref
      .strip_prefix(OLLAMA_LOCAL_MODEL_PREFIX)
      .unwrap_or(trimmed_ref)
      .to_string();
    let body = if use_ollama {
      let mut options = serde_json::Map::new();
      options.insert(
        "num_predict".to_string(),
        json!(req.max_tokens.unwrap_or(256)),
      );
      options.insert(
        "temperature".to_string(),
        json!(req.temperature.unwrap_or(0.7)),
      );
      if let Some(stops) = &req.stop {
        if !stops.is_empty() {
          options.insert("stop".to_string(), json!(stops));
        }
      }
      let payload = json!({
        "model": ollama_model_id,
        "prompt": req.prompt,
        "stream": false,
        "options": options,
      });
      serde_json::to_string(&payload).map_err(|e| format!("payload encode failed: {e}"))?
    } else {
      let payload = json!({
        "prompt": req.prompt,
        "n_predict": req.max_tokens.unwrap_or(256),
        "temperature": req.temperature.unwrap_or(0.7),
        "stop": req.stop.unwrap_or_default(),
        "stream": false
      });
      serde_json::to_string(&payload).map_err(|e| format!("payload encode failed: {e}"))?
    };
    let raw = http_post_json(&endpoint, &body, read_timeout_ms)?;
    let parsed: serde_json::Value =
      serde_json::from_str(&raw).map_err(|e| format!("invalid JSON response: {e}"))?;
    let text = extract_inference_text(&parsed)?;
    self.push_local_model_diagnostic(format!(
      "[info] local inference completion succeeded via {endpoint}"
    ));
    Ok(LocalInferenceCompletionResponse { text, endpoint })
  }
}

#[cfg(test)]
mod tests {
  use super::{
    extract_http_200_body, extract_inference_text, http_url_to_ws_url, infer_uses_ollama_stack,
    ollama_generate_url_for_base, parse_dashboard_url_line, parse_http_url_for_post,
    parse_local_inference_autostart_flag, parse_local_inference_wait_ms, parse_truthy_flag,
    scan_dashboard_token_warnings, truncate_for_log,
  };
  use serde_json::json;

  #[test]
  fn infer_uses_ollama_stack_respects_env_and_model_prefix() {
    assert!(infer_uses_ollama_stack("ollama/llama3", ""));
    assert!(infer_uses_ollama_stack("  ollama/llama3  ", ""));
    assert!(!infer_uses_ollama_stack("llamacpp/local", ""));
    assert!(infer_uses_ollama_stack("llamacpp/local", "ollama"));
    assert!(!infer_uses_ollama_stack("ollama/llama3", "llamacpp"));
    assert!(!infer_uses_ollama_stack("ollama/llama3", "llama.cpp"));
  }

  #[test]
  fn parse_truthy_flag_handles_common_values() {
    assert!(parse_truthy_flag("1"));
    assert!(parse_truthy_flag("true"));
    assert!(parse_truthy_flag("YES"));
    assert!(parse_truthy_flag(" on "));
    assert!(!parse_truthy_flag("0"));
    assert!(!parse_truthy_flag("false"));
    assert!(!parse_truthy_flag(""));
  }

  #[test]
  fn parse_local_inference_autostart_defaults_to_enabled() {
    assert!(parse_local_inference_autostart_flag(""));
    assert!(parse_local_inference_autostart_flag("  "));
    assert!(parse_local_inference_autostart_flag("1"));
    assert!(parse_local_inference_autostart_flag("true"));
    assert!(!parse_local_inference_autostart_flag("0"));
    assert!(!parse_local_inference_autostart_flag("off"));
  }

  #[test]
  fn parse_local_inference_wait_ms_clamps_and_falls_back() {
    assert_eq!(parse_local_inference_wait_ms(""), 8_000);
    assert_eq!(parse_local_inference_wait_ms("abc"), 8_000);
    assert_eq!(parse_local_inference_wait_ms("1000"), 1_000);
    assert_eq!(parse_local_inference_wait_ms("60000"), 60_000);
    assert_eq!(parse_local_inference_wait_ms("120000"), 60_000);
  }

  #[test]
  fn parse_http_url_for_post_accepts_http_with_path_and_port() {
    let (host, port, path) = parse_http_url_for_post("http://127.0.0.1:8080/completion").unwrap();
    assert_eq!(host, "127.0.0.1");
    assert_eq!(port, 8080);
    assert_eq!(path, "/completion");
  }

  #[test]
  fn parse_http_url_for_post_accepts_ollama_generate_path() {
    let (host, port, path) =
      parse_http_url_for_post("http://127.0.0.1:11434/api/generate").unwrap();
    assert_eq!(host, "127.0.0.1");
    assert_eq!(port, 11434);
    assert_eq!(path, "/api/generate");
  }

  #[test]
  fn ollama_generate_url_for_base_trims_trailing_slash() {
    assert_eq!(
      ollama_generate_url_for_base("http://127.0.0.1:11434/"),
      "http://127.0.0.1:11434/api/generate"
    );
  }

  #[test]
  fn parse_http_url_for_post_defaults_path_and_port() {
    let (host, port, path) = parse_http_url_for_post("http://localhost").unwrap();
    assert_eq!(host, "localhost");
    assert_eq!(port, 80);
    assert_eq!(path, "/");
  }

  #[test]
  fn parse_http_url_for_post_rejects_non_http_scheme() {
    let err = parse_http_url_for_post("https://localhost:8080/completion").unwrap_err();
    assert!(err.contains("only http:// URLs are supported"));
  }

  #[test]
  fn extract_http_200_body_requires_separator() {
    let err = extract_http_200_body("HTTP/1.1 200 OK\r\nHeader: x\r\n").unwrap_err();
    assert!(err.contains("missing header separator"));
  }

  #[test]
  fn extract_http_200_body_rejects_non_200() {
    let err = extract_http_200_body("HTTP/1.1 500 Internal\r\n\r\nnope").unwrap_err();
    assert!(err.contains("non-200"));
    assert!(err.contains("500"));
  }

  #[test]
  fn extract_http_200_body_returns_body() {
    let body = extract_http_200_body("HTTP/1.1 200 OK\r\n\r\n{\"ok\":true}").unwrap();
    assert_eq!(body, "{\"ok\":true}");
  }

  #[test]
  fn extract_inference_text_prefers_error_field() {
    let err = extract_inference_text(&json!({"error":"model load failed"})).unwrap_err();
    assert!(err.contains("model load failed"));
  }

  #[test]
  fn extract_inference_text_accepts_ollama_response_field() {
    let text = extract_inference_text(&json!({"response":"hello"})).unwrap();
    assert_eq!(text, "hello");
  }

  #[test]
  fn extract_inference_text_accepts_openai_chat_message_content() {
    let payload = json!({"choices":[{"message":{"content":" hi "}}]});
    let text = extract_inference_text(&payload).unwrap();
    assert_eq!(text, "hi");
  }

  #[test]
  fn extract_inference_text_accepts_content() {
    let text = extract_inference_text(&json!({"content":"hello"})).unwrap();
    assert_eq!(text, "hello");
  }

  #[test]
  fn extract_inference_text_accepts_text() {
    let text = extract_inference_text(&json!({"text":"hello"})).unwrap();
    assert_eq!(text, "hello");
  }

  #[test]
  fn extract_inference_text_accepts_choices_text() {
    let text = extract_inference_text(&json!({"choices":[{"text":"hello"}]})).unwrap();
    assert_eq!(text, "hello");
  }

  #[test]
  fn truncate_for_log_keeps_short_strings() {
    assert_eq!(truncate_for_log("abc", 10), "abc");
  }

  #[test]
  fn truncate_for_log_truncates_long_strings() {
    let s = "x".repeat(50);
    let out = truncate_for_log(&s, 10);
    assert!(out.starts_with("xxxxxxxxxx"));
    assert!(out.contains("truncated"));
  }

  #[test]
  fn extract_http_200_body_truncates_non_200_body() {
    let huge = "x".repeat(10_000);
    let err = extract_http_200_body(&format!("HTTP/1.1 500 Nope\r\n\r\n{huge}")).unwrap_err();
    assert!(err.contains("500"));
    assert!(err.contains("truncated"));
  }

  #[test]
  fn http_url_to_ws_url_maps_schemes_and_paths() {
    assert_eq!(
      http_url_to_ws_url("http://127.0.0.1:18789/").as_deref(),
      Some("ws://127.0.0.1:18789")
    );
    assert_eq!(
      http_url_to_ws_url("http://127.0.0.1:18789/openclaw/").as_deref(),
      Some("ws://127.0.0.1:18789/openclaw")
    );
    assert_eq!(
      http_url_to_ws_url("https://127.0.0.1:18789/").as_deref(),
      Some("wss://127.0.0.1:18789")
    );
  }

  #[test]
  fn parse_dashboard_url_line_extracts_ws_and_token() {
    let line = "Dashboard URL: http://127.0.0.1:18789/#token=abc%2B1";
    let (ws, tok) = parse_dashboard_url_line(line).unwrap();
    assert_eq!(ws, "ws://127.0.0.1:18789");
    assert_eq!(tok.as_deref(), Some("abc+1"));
  }

  #[test]
  fn scan_dashboard_token_warnings_detects_secret_ref() {
    let msg = scan_dashboard_token_warnings(
      "x\nToken auto-auth is disabled for SecretRef-managed gateway.auth.token\n",
    );
    assert!(msg.unwrap().contains("SecretRef"));
  }
}
