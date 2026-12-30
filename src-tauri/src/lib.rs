mod core;

use core::{
    choose_uninstall_plan, compare_versions, decide_update, derive_install_root,
    display_name_score, is_allowed_official_url, mirror_url, normalize_product_code,
    normalize_win_path, notes_summary, parse_firefox_latest_version, parse_sha256_sidecar,
    parse_sha256sums, parse_vlc_latest_version,
    parse_export_list, parse_gimp_latest_version, parse_highest_version, parse_libreoffice_latest_version,
    parse_mirrorlist_sha256, parse_self_release, process_image_running, validate_remote_catalog, remove_installed_record, restart_helper_script,
    safe_zip_entry, shortcut_file_name, silent_install_args, sort_uninstaller_candidates,
    split_args, synthesize_release_from_tag, tag_from_release_url,
    parse_github_repo_url, score_windows_asset, infer_install_type, preflight_need_bytes,
    uninstall_exit_ok, validate_portable_delete_dir, verify_download, UninstallKind,
    UninstallPlan, UninstallProbe, UpdateStatus, VerifyOutcome, MIRRORS,
};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State};

const CATALOG_JSON: &str = include_str!("../../src/catalog.json");
const PROBE_URL: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe";

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Settings {
    default_dir: String,
    mirror_mode: String, // auto | manual（软件下载）
    mirror: String,      // 线路名，manual 时有效
    /// 自更新镜像：auto（多线竞速）| official（官方源）| manual（手动选线）
    #[serde(default = "default_update_mirror_mode")]
    update_mirror_mode: String,
    #[serde(default)]
    update_mirror: String, // 自更新手动线路名
    /// 关窗口最小化到托盘（v0.7.0，默认开，设置可关）
    #[serde(default = "default_true")]
    tray_minimize: bool,
    /// 已装软件有新版时系统通知（v0.7.0，默认开，设置可关）
    #[serde(default = "default_true")]
    update_notify: bool,
    /// 下载并发数 1-5（v0.8.0）
    #[serde(default = "default_concurrency")]
    concurrency: u32,
    /// HTTP 代理，如 http://127.0.0.1:7890（v0.8.0，空为直连）
    #[serde(default)]
    proxy: String,
}
fn default_concurrency() -> u32 { 2 }
fn default_true() -> bool { true }

fn default_update_mirror_mode() -> String { "auto".into() }

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct InstalledApp {
    version: String,
    dir: String,
    exe_path: String,
    installed_at: String,
    install_type: String,
    /// 安装时用户所选根目录（便携删除的范围校验依据）；旧记录缺失时按设置推导。
    #[serde(default)]
    install_root: String,
    /// 安装后从注册表捕获的卸载信息（exe/msi/wizard），卸载时优先使用。
    #[serde(default)]
    uninstall_string: String,
    #[serde(default)]
    quiet_uninstall_string: String,
    #[serde(default)]
    product_code: String,
}

#[derive(Default, Serialize, Deserialize)]
struct Persist {
    settings: Option<Settings>,
    installed: HashMap<String, InstalledApp>,
    /// 粘贴仓库链接添加的自定义软件 meta（v0.8.0）
    #[serde(default)]
    custom_apps: Vec<serde_json::Value>,
}

struct AppState {
    settings: Settings,
    installed: HashMap<String, InstalledApp>,
    custom_apps: Vec<serde_json::Value>,
    cancels: HashMap<String, Arc<AtomicBool>>,
    data_dir: PathBuf,
}

type Shared = Mutex<AppState>;

fn default_settings() -> Settings {
    #[cfg(windows)]
    let dir = if Path::new("D:\\").exists() {
        "D:\\OpenVaultApps".to_string()
    } else if let Ok(home) = std::env::var("USERPROFILE") {
        format!("{}\\OpenVaultApps", home)
    } else {
        "C:\\OpenVaultApps".to_string()
    };
    #[cfg(not(windows))]
    let dir = "~/OpenVaultApps".to_string();
    Settings { default_dir: dir, mirror_mode: "auto".into(), mirror: String::new(), update_mirror_mode: "auto".into(), update_mirror: String::new(), tray_minimize: true, update_notify: true, concurrency: 2, proxy: String::new() }
}

fn load_persist(data_dir: &Path) -> Persist {
    std::fs::read_to_string(data_dir.join("state.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_persist(state: &AppState) {
    let p = Persist {
        settings: Some(state.settings.clone()),
        installed: state.installed.clone(),
        custom_apps: state.custom_apps.clone(),
    };
    let _ = std::fs::create_dir_all(&state.data_dir);
    if let Ok(s) = serde_json::to_string_pretty(&p) {
        let _ = std::fs::write(state.data_dir.join("state.json"), s);
    }
}

fn builtin_catalog() -> serde_json::Value {
    serde_json::from_str(CATALOG_JSON).unwrap_or_else(|_| serde_json::json!({"version":1,"apps":[]}))
}

/// 远程热更新目录（校验通过后注入；None 时用内置目录）。
static REMOTE_CATALOG: std::sync::OnceLock<Mutex<Option<serde_json::Value>>> = std::sync::OnceLock::new();
/// 当前镜像线路表（远程 catalog 下发，异常回退内置表）。
static CURRENT_MIRRORS: std::sync::OnceLock<Mutex<Vec<(String, String)>>> = std::sync::OnceLock::new();

fn catalog() -> serde_json::Value {
    let cell = REMOTE_CATALOG.get_or_init(|| Mutex::new(None));
    if let Some(v) = cell.lock().unwrap().clone() {
        return v;
    }
    builtin_catalog()
}

fn current_mirrors() -> Vec<(String, String)> {
    CURRENT_MIRRORS
        .get_or_init(|| Mutex::new(MIRRORS.iter().map(|(n, p)| (n.to_string(), p.to_string())).collect()))
        .lock().unwrap().clone()
}

fn apply_remote_catalog(v: serde_json::Value) -> Result<usize, String> {
    let mirrors = validate_remote_catalog(&v)?;
    let count = v["apps"].as_array().map(|a| a.len()).unwrap_or(0);
    *CURRENT_MIRRORS.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap() = mirrors;
    *REMOTE_CATALOG.get_or_init(|| Mutex::new(None)).lock().unwrap() = Some(v);
    Ok(count)
}

/// 自定义添加软件（粘贴仓库链接，v0.8.0），与目录合并展示。
static CUSTOM_APPS: std::sync::OnceLock<Mutex<Vec<serde_json::Value>>> = std::sync::OnceLock::new();
fn custom_apps() -> Vec<serde_json::Value> {
    CUSTOM_APPS.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap().clone()
}
fn set_custom_apps(v: Vec<serde_json::Value>) {
    *CUSTOM_APPS.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap() = v;
}
/// HTTP 代理（设置页配置，下载与更新检查共用，v0.8.0）。
static PROXY_URL: std::sync::OnceLock<Mutex<String>> = std::sync::OnceLock::new();
fn set_proxy(p: &str) {
    *PROXY_URL.get_or_init(|| Mutex::new(String::new())).lock().unwrap() = p.trim().to_string();
}
fn proxy_url() -> String {
    PROXY_URL.get_or_init(|| Mutex::new(String::new())).lock().unwrap().clone()
}

fn find_app(id: &str) -> Option<serde_json::Value> {
    if let Some(a) = catalog()["apps"].as_array().and_then(|arr| arr.iter().find(|a| a["id"] == id).cloned()) {
        return Some(a);
    }
    custom_apps().into_iter().find(|a| a["id"] == id)
}

#[tauri::command]
fn get_catalog() -> serde_json::Value {
    let mut cat = catalog();
    let custom = custom_apps();
    if !custom.is_empty() {
        if let Some(apps) = cat["apps"].as_array_mut() {
            for c in custom {
                if !apps.iter().any(|a| a["id"] == c["id"]) {
                    apps.push(c);
                }
            }
        }
    }
    cat
}

#[tauri::command]
fn get_state(state: State<Shared>) -> serde_json::Value {
    let s = state.lock().unwrap();
    let (portable, _install_dir) = detect_install_mode();
    serde_json::json!({
        "settings": s.settings,
        "installed": s.installed,
        "appVersion": env!("CARGO_PKG_VERSION"),
        "portable": portable,
        "mirrors": current_mirrors().iter().map(|(n,p)| serde_json::json!({"name":n,"prefix":p})).collect::<Vec<_>>(),
        "catalogMeta": {
            "version": catalog()["version"],
            "generated": catalog()["generated"],
            "count": catalog()["apps"].as_array().map(|a| a.len()).unwrap_or(0),
            "remote": REMOTE_CATALOG.get_or_init(|| Mutex::new(None)).lock().unwrap().is_some()
        }
    })
}

#[tauri::command]
fn save_settings(state: State<Shared>, settings: Settings) -> serde_json::Value {
    let mut s = state.lock().unwrap();
    let mut settings = settings;
    settings.concurrency = settings.concurrency.clamp(1, 5);
    set_proxy(&settings.proxy);
    s.settings = settings;
    save_persist(&s);
    serde_json::json!({"ok": true})
}

#[tauri::command]
async fn pick_directory(app: AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog().file().pick_folder(move |f| {
        let _ = tx.send(f.map(|p| p.to_string()));
    });
    rx.await.ok().flatten()
}

fn http_client() -> reqwest::Client {
    let mut builder = reqwest::Client::builder()
        .user_agent(concat!("OpenVault/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10));
    let proxy = proxy_url();
    if !proxy.is_empty() {
        if let Ok(p) = reqwest::Proxy::all(&proxy) {
            builder = builder.proxy(p);
        }
    }
    builder.build().unwrap_or_default()
}

async fn probe(client: &reqwest::Client, prefix: &str) -> Option<u64> {
    let url = mirror_url(prefix, PROBE_URL)?;
    let start = Instant::now();
    let resp = client
        .get(&url)
        .header("Range", "bytes=0-65535")
        .timeout(Duration::from_secs(8))
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() && resp.status().as_u16() != 206 {
        return None;
    }
    let mut stream = resp.bytes_stream();
    let mut got = 0usize;
    while let Some(chunk) = stream.next().await {
        got += chunk.ok()?.len();
        if got >= 65536 {
            break;
        }
    }
    if got == 0 {
        return None;
    }
    Some(start.elapsed().as_millis() as u64)
}

#[tauri::command]
async fn speed_test() -> serde_json::Value {
    let client = http_client();
    let mut results = Vec::new();
    for (name, prefix) in current_mirrors() {
        let ms = probe(&client, &prefix).await;
        results.push(serde_json::json!({"name": name, "prefix": prefix, "ms": ms, "ok": ms.is_some()}));
    }
    serde_json::Value::Array(results)
}

/// 按设置生成候选下载地址顺序：手动选线优先，其余按测速排序，官方源兜底。
async fn candidate_urls(client: &reqwest::Client, settings: &Settings, original: &str) -> Vec<(String, String)> {
    candidate_urls_ex(client, settings, original, false).await
}

/// strict=true 时只用手动所选线路（自更新手动/官方模式），失败不自动换线，
/// 由 UI 提示一键切自动重试；strict=false 为原有行为（手动优先、失败切换、官方兜底）。
async fn candidate_urls_ex(client: &reqwest::Client, settings: &Settings, original: &str, strict: bool) -> Vec<(String, String)> {
    // 官网直链通道：只走官网域名白名单直连，不经 GitHub 镜像、不测速
    if is_allowed_official_url(original) {
        return vec![("官网直连".to_string(), original.to_string())];
    }
    let mirrors = current_mirrors();
    let mut order: Vec<(String, String)> = Vec::new();
    if settings.mirror_mode == "manual" {
        if let Some(m) = mirrors.iter().find(|(n, _)| *n == settings.mirror) {
            order.push(m.clone());
        }
    }
    if strict && !order.is_empty() {
        return order.iter()
            .filter_map(|(name, prefix)| mirror_url(prefix, original).map(|u| (name.clone(), u)))
            .collect();
    }
    // 测速其余线路
    let mut scored: Vec<(u64, String, String)> = Vec::new();
    for (name, prefix) in &mirrors {
        if order.iter().any(|(n, _)| n == name) {
            continue;
        }
        if let Some(ms) = probe(client, prefix).await {
            scored.push((ms, name.clone(), prefix.clone()));
        }
    }
    scored.sort_by_key(|(ms, _, _)| *ms);
    for (_, name, prefix) in scored {
        order.push((name, prefix));
    }
    // 测速失败的线路也排在后面尝试，最后官方源兜底
    for m in &mirrors {
        if !order.iter().any(|(n, _)| n == &m.0) {
            order.push(m.clone());
        }
    }
    order
        .iter()
        .filter_map(|(name, prefix)| mirror_url(prefix, original).map(|u| (name.clone(), u)))
        .collect()
}

fn emit_progress(app: &AppHandle, id: &str, phase: &str, percent: f64, downloaded: u64, total: u64, speed: u64, message: &str) {
    emit_progress_event(app, "install-progress", id, phase, percent, downloaded, total, speed, message)
}

#[allow(clippy::too_many_arguments)]
fn emit_progress_event(app: &AppHandle, event: &str, id: &str, phase: &str, percent: f64, downloaded: u64, total: u64, speed: u64, message: &str) {
    let _ = app.emit(
        event,
        serde_json::json!({"id":id,"phase":phase,"percent":percent,"downloaded":downloaded,"total":total,"speed":speed,"message":message}),
    );
}

fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

async fn download_with_fallback(
    app: &AppHandle,
    id: &str,
    settings: &Settings,
    original_url: &str,
    total_expected: u64,
    dest: &Path,
    cancel: Arc<AtomicBool>,
) -> Result<String, String> {
    download_with_fallback_event(app, "install-progress", id, settings, original_url, total_expected, dest, cancel).await
}

#[allow(clippy::too_many_arguments)]
async fn download_with_fallback_event(
    app: &AppHandle,
    event: &str,
    id: &str,
    settings: &Settings,
    original_url: &str,
    total_expected: u64,
    dest: &Path,
    cancel: Arc<AtomicBool>,
) -> Result<String, String> {
    download_with_fallback_event_ex(app, event, id, settings, original_url, total_expected, dest, cancel, false).await
}

#[allow(clippy::too_many_arguments)]
async fn download_with_fallback_event_ex(
    app: &AppHandle,
    event: &str,
    id: &str,
    settings: &Settings,
    original_url: &str,
    total_expected: u64,
    dest: &Path,
    cancel: Arc<AtomicBool>,
    strict: bool,
) -> Result<String, String> {
    let client = http_client();
    emit_progress_event(app, event, id, "测速选线", 0.0, 0, total_expected, 0,
        if is_allowed_official_url(original_url) { "正在连接官网直连（不经镜像）…" }
        else if strict { "正在连接所选更新线路…" } else { "正在测速选择镜像线路…" });
    let candidates = candidate_urls_ex(&client, settings, original_url, strict).await;
    let part = dest.with_extension("part");
    let mut last_err = String::new();
    for (line_name, url) in candidates {
        if cancel.load(Ordering::SeqCst) {
            return Err("已取消".into());
        }
        match download_one(app, event, id, &client, &url, total_expected, &part, cancel.clone(), &line_name).await {
            Ok(()) => {
                std::fs::rename(&part, dest).map_err(|e| e.to_string())?;
                return Ok(line_name);
            }
            Err(e) => {
                if e == "已取消" {
                    return Err(e);
                }
                last_err = format!("{}: {}", line_name, e);
                emit_progress_event(app, event, id, "下载中", 0.0, 0, total_expected, 0, &format!("线路 {} 失败，切换下一条…", line_name));
            }
        }
    }
    Err(format!("所有线路下载失败（{}）", last_err))
}

async fn download_one(
    app: &AppHandle,
    event: &str,
    id: &str,
    client: &reqwest::Client,
    url: &str,
    total_expected: u64,
    part: &Path,
    cancel: Arc<AtomicBool>,
    line_name: &str,
) -> Result<(), String> {
    let existing = std::fs::metadata(part).map(|m| m.len()).unwrap_or(0);
    let mut req = client.get(url).timeout(Duration::from_secs(3600));
    if existing > 0 {
        req = req.header("Range", format!("bytes={}-", existing));
    }
    let resp = req.send().await.map_err(|e| e.to_string())?;
    let status = resp.status().as_u16();
    if status != 200 && status != 206 {
        return Err(format!("HTTP {}", status));
    }
    let resume = status == 206 && existing > 0;
    let mut downloaded: u64 = if resume { existing } else { 0 };
    let total = if total_expected > 0 {
        total_expected
    } else {
        resp.content_length().map(|l| l + downloaded).unwrap_or(0)
    };
    if let Some(parent) = part.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut file = if resume {
        std::fs::OpenOptions::new().append(true).open(part)
    } else {
        std::fs::File::create(part)
    }
    .map_err(|e| e.to_string())?;
    let mut stream = resp.bytes_stream();
    let start = Instant::now();
    let start_bytes = downloaded;
    let mut last_emit = Instant::now();
    while let Some(chunk) = stream.next().await {
        if cancel.load(Ordering::SeqCst) {
            return Err("已取消".into());
        }
        let chunk = chunk.map_err(|e| e.to_string())?;
        file.write_all(&chunk).map_err(|e| e.to_string())?;
        downloaded += chunk.len() as u64;
        if last_emit.elapsed() > Duration::from_millis(250) {
            last_emit = Instant::now();
            let secs = start.elapsed().as_secs_f64().max(0.1);
            let speed = ((downloaded - start_bytes) as f64 / secs) as u64;
            let percent = if total > 0 { downloaded as f64 * 100.0 / total as f64 } else { 0.0 };
            emit_progress_event(app, event, id, "下载中", percent.min(100.0), downloaded, total, speed, &format!("经 {} 下载中", line_name));
        }
    }
    file.flush().map_err(|e| e.to_string())?;
    if total > 0 && downloaded < total {
        return Err(format!("下载不完整 {}/{}", downloaded, total));
    }
    Ok(())
}

fn extract_zip(pkg: &Path, dir: &Path, strip_top: bool) -> Result<(), String> {
    let file = std::fs::File::open(pkg).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    // 检测单一顶层目录
    let mut top: Option<String> = None;
    let mut single_top = true;
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|e| e.to_string())?;
        if let Some(safe) = safe_zip_entry(entry.name()) {
            let first = safe.split('/').next().unwrap_or("").to_string();
            match &top {
                None => top = Some(first),
                Some(t) if *t != first => single_top = false,
                _ => {}
            }
        }
    }
    let strip = strip_top && single_top;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let safe = match safe_zip_entry(entry.name()) {
            Some(s) => s,
            None => continue, // 跳过穿越条目
        };
        let rel = if strip {
            match safe.split_once('/') {
                Some((_, rest)) => rest.to_string(),
                None => continue,
            }
        } else {
            safe
        };
        if rel.is_empty() {
            continue;
        }
        let out = dir.join(&rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        } else {
            if let Some(p) = out.parent() {
                std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
            }
            let mut f = std::fs::File::create(&out).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut f).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn extract_7z(pkg: &Path, dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    sevenz_rust::decompress_file(pkg, dir).map_err(|e| format!("7z 解压失败: {}", e))
}

fn find_exe(dir: &Path, exe_name: &str) -> Option<PathBuf> {
    if exe_name.is_empty() {
        return None;
    }
    let direct = dir.join(exe_name);
    if direct.exists() {
        return Some(direct);
    }
    // 递归找同名文件（限深 4 层）
    fn walk(dir: &Path, name: &str, depth: usize) -> Option<PathBuf> {
        if depth > 4 {
            return None;
        }
        for e in std::fs::read_dir(dir).ok()?.flatten() {
            let p = e.path();
            if p.is_dir() {
                if let Some(f) = walk(&p, name, depth + 1) {
                    return Some(f);
                }
            } else if p.file_name().map(|n| n.to_string_lossy().eq_ignore_ascii_case(name)).unwrap_or(false) {
                return Some(p);
            }
        }
        None
    }
    walk(dir, exe_name, 0)
}

#[cfg(windows)]
fn create_shortcut(exe: &Path, name: &str) {
    let script = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut([Environment]::GetFolderPath('Desktop')+'\\{}.lnk');$s.TargetPath='{}';$s.WorkingDirectory='{}';$s.Save()",
        shortcut_file_name(name).map(|f| f.trim_end_matches(".lnk").to_string()).unwrap_or_else(|| name.replace('\'', "")),
        exe.display(),
        exe.parent().map(|p| p.display().to_string()).unwrap_or_default()
    );
    use std::os::windows::process::CommandExt;
    // 不等待、不弹窗：快捷方式创建失败不阻塞安装完成
    let _ = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .spawn();
}

#[cfg(not(windows))]
fn create_shortcut(_exe: &Path, _name: &str) {}

fn now_string() -> String {
    // 无 chrono 依赖：用系统时间秒数表示，前端可直接展示
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{}", secs)
}



/* ---------------- 目录热更新 + 死链巡检（v0.7.0） ---------------- */

const REMOTE_CATALOG_URL: &str = "https://raw.githubusercontent.com/SadLIU666/OpenVault/main/catalog.json";
const REMOTE_CATALOG_SHA_URL: &str = "https://raw.githubusercontent.com/SadLIU666/OpenVault/main/catalog.sha256";

/// 拉远程 catalog（官方 raw + 镜像双源），SHA256 校验+结构校验通过才启用，
/// 失败回退当前目录（内置或上次缓存），如实报告每条线路结果。
#[tauri::command]
async fn refresh_catalog(state: State<'_, Shared>) -> Result<serde_json::Value, String> {
    let data_dir = state.lock().unwrap().data_dir.clone();
    let client = http_client();
    let mut sources: Vec<(String, String, String)> = vec![(
        "官方源".into(), REMOTE_CATALOG_URL.into(), REMOTE_CATALOG_SHA_URL.into())];
    for (name, prefix) in current_mirrors().into_iter().skip(1) {
        sources.push((name,
            format!("{}{}", prefix, REMOTE_CATALOG_URL),
            format!("{}{}", prefix, REMOTE_CATALOG_SHA_URL)));
    }
    let mut attempts = Vec::new();
    for (name, url, sha_url) in sources {
        let res: Result<(Vec<u8>, String), String> = async {
            let resp = client.get(&url).timeout(Duration::from_secs(25)).send().await
                .map_err(|e| e.to_string())?;
            if !resp.status().is_success() { return Err(format!("HTTP {}", resp.status().as_u16())); }
            let bytes = resp.bytes().await.map_err(|e| e.to_string())?.to_vec();
            let sha_resp = client.get(&sha_url).timeout(Duration::from_secs(15)).send().await
                .map_err(|e| e.to_string())?;
            if !sha_resp.status().is_success() { return Err(format!("校验文件 HTTP {}", sha_resp.status().as_u16())); }
            let sha_text = sha_resp.text().await.map_err(|e| e.to_string())?;
            Ok((bytes, sha_text))
        }.await;
        match res {
            Ok((bytes, sha_text)) => {
                let expect = sha_text.split_whitespace().next().unwrap_or("").to_ascii_lowercase();
                let actual = format!("{:x}", Sha256::digest(&bytes));
                if expect.len() != 64 || actual != expect {
                    attempts.push(format!("{}：SHA256 校验不一致，已拒绝", name));
                    continue;
                }
                let v: serde_json::Value = match serde_json::from_slice(&bytes) {
                    Ok(v) => v,
                    Err(e) => { attempts.push(format!("{}：目录解析失败 {}", name, e)); continue; }
                };
                match apply_remote_catalog(v) {
                    Ok(count) => {
                        let _ = std::fs::write(data_dir.join("catalog-remote.json"), &bytes);
                        return Ok(serde_json::json!({
                            "ok": true, "source": name, "count": count,
                            "version": catalog()["version"], "generated": catalog()["generated"],
                            "message": format!("目录已更新：{} 款（{}）", count, name)
                        }));
                    }
                    Err(e) => attempts.push(format!("{}：{}", name, e)),
                }
            }
            Err(e) => attempts.push(format!("{}：{}", name, e)),
        }
    }
    Ok(serde_json::json!({
        "ok": false,
        "message": format!("目录热更新失败，继续使用当前目录。{}", attempts.join("；"))
    }))
}

/// 死链巡检：对指定 id（空=全部）的资产链接做 Range 可达检查。
#[tauri::command]
async fn check_dead_links(ids: Vec<String>) -> Result<serde_json::Value, String> {
    let cat = catalog();
    let apps = cat["apps"].as_array().cloned().unwrap_or_default();
    let targets: Vec<(String, String)> = apps.iter()
        .filter(|a| ids.is_empty() || ids.iter().any(|i| Some(i.as_str()) == a["id"].as_str()))
        .filter_map(|a| Some((a["id"].as_str()?.to_string(), a["asset"]["url"].as_str()?.to_string())))
        .collect();
    let client = http_client();
    let mut out = Vec::new();
    for chunk in targets.chunks(12) {
        let mut futs = Vec::new();
        for (id, url) in chunk {
            let c = client.clone();
            let (id, url) = (id.clone(), url.clone());
            futs.push(tokio::spawn(async move {
                let r = c.get(&url).header("Range", "bytes=0-0")
                    .timeout(Duration::from_secs(12)).send().await;
                match r {
                    Ok(resp) => {
                        let code = resp.status().as_u16();
                        serde_json::json!({"id": id, "ok": code == 200 || code == 206, "status": code})
                    }
                    Err(e) => serde_json::json!({"id": id, "ok": false, "status": e.to_string()}),
                }
            }));
        }
        for f in futs {
            if let Ok(v) = f.await { out.push(v); }
        }
    }
    Ok(serde_json::Value::Array(out))
}

/// 导入清单校验（收藏+已装导出文件）。
#[tauri::command]
fn parse_import_list(text: String) -> Result<serde_json::Value, String> {
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("清单解析失败: {}", e))?;
    let (favorites, installed) = parse_export_list(&v)?;
    Ok(serde_json::json!({"favorites": favorites, "installed": installed}))
}

/// 已装软件更新系统通知（设置可关，前端检查更新后调用）。
#[tauri::command]
fn notify_updates(app: AppHandle, state: State<Shared>, count: u32, names: String) {
    if count == 0 || !state.lock().unwrap().settings.update_notify {
        return;
    }
    use tauri_plugin_notification::NotificationExt;
    let _ = app.notification().builder()
        .title("开源宝库 · 软件更新")
        .body(format!("{} 款已装软件有新版本：{}", count, names))
        .show();
}

/* ---------------- 官网直链通道 ---------------- */

struct OfficialAsset {
    version: String,
    url: String,
    name: String,
    sha256: String,
}

async fn fetch_text(client: &reqwest::Client, url: &str) -> Result<String, String> {
    if !is_allowed_official_url(url) {
        return Err(format!("官网域名不在白名单: {}", url));
    }
    let resp = client.get(url).timeout(Duration::from_secs(20)).send().await
        .map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status().as_u16()));
    }
    resp.text().await.map_err(|e| e.to_string())
}

/// 探测官网最新版并取官方公布 SHA256。探测失败如实报错，
/// 不拿目录里的旧版配方冒充新版安装。
async fn resolve_official_asset(meta: &serde_json::Value) -> Result<OfficialAsset, String> {
    let client = http_client();
    let kind = meta["official"]["kind"].as_str().unwrap_or("");
    match kind {
        "firefox" => {
            let json = fetch_text(&client, "https://product-details.mozilla.org/1.0/firefox_versions.json").await
                .map_err(|e| format!("Firefox 官网版本探测失败（{}），未安装旧版冒充新版", e))?;
            let version = parse_firefox_latest_version(&json)
                .ok_or("Firefox 官网版本探测失败（无法解析版本号），未安装旧版冒充新版")?;
            let sums_url = format!("https://ftp.mozilla.org/pub/firefox/releases/{}/SHA256SUMS", version);
            let sums = fetch_text(&client, &sums_url).await
                .map_err(|e| format!("Firefox 官方校验和获取失败（{}），拒绝无校验安装", e))?;
            let rel = format!("win64/zh-CN/Firefox Setup {}.exe", version);
            let sha256 = parse_sha256sums(&sums, &rel)
                .ok_or("Firefox 官方 SHA256SUMS 中未找到简体中文 x64 安装包哈希，拒绝无校验安装")?;
            Ok(OfficialAsset {
                url: format!("https://ftp.mozilla.org/pub/firefox/releases/{}/win64/zh-CN/Firefox%20Setup%20{}.exe", version, version),
                name: format!("Firefox Setup {}.exe", version),
                version,
                sha256,
            })
        }
        "vlc" => {
            let html = fetch_text(&client, "https://www.videolan.org/vlc/download-windows.html").await
                .map_err(|e| format!("VLC 官网版本探测失败（{}），未安装旧版冒充新版", e))?;
            let version = parse_vlc_latest_version(&html)
                .ok_or("VLC 官网版本探测失败（无法解析版本号），未安装旧版冒充新版")?;
            let name = format!("vlc-{}-win64.exe", version);
            let hash_url = format!("https://get.videolan.org/vlc/{}/win64/{}.sha256", version, name);
            let sidecar = fetch_text(&client, &hash_url).await
                .map_err(|e| format!("VLC 官方校验和获取失败（{}），拒绝无校验安装", e))?;
            let sha256 = parse_sha256_sidecar(&sidecar)
                .ok_or("VLC 官方 .sha256 文件无法解析，拒绝无校验安装")?;
            Ok(OfficialAsset {
                url: format!("https://get.videolan.org/vlc/{}/win64/{}", version, name),
                name,
                version,
                sha256,
            })
        }
        "blender" => {
            // 官网 download.blender.org 对程序化访问返回 403，走 Blender 官方镜像网络
            // （mirrors.ocf.berkeley.edu 为官方镜像），官方 .sha256 校验兜底。
            let listing = fetch_text(&client, "https://mirrors.ocf.berkeley.edu/blender/release/").await
                .map_err(|e| format!("Blender 官网版本探测失败（{}）", e))?;
            let series = parse_highest_version(&listing, "Blender")
                .ok_or("Blender 官网版本探测失败（无法解析系列）")?;
            let dir = fetch_text(&client, &format!("https://mirrors.ocf.berkeley.edu/blender/release/Blender{}/", series)).await
                .map_err(|e| format!("Blender 官网版本探测失败（{}）", e))?;
            let version = parse_highest_version(&dir, "blender-")
                .ok_or("Blender 官网版本探测失败（无法解析版本号）")?;
            let base = format!("https://mirrors.ocf.berkeley.edu/blender/release/Blender{}", series);
            let sums = fetch_text(&client, &format!("{}/blender-{}.sha256", base, version)).await
                .map_err(|e| format!("Blender 官方校验和获取失败（{}），拒绝无校验安装", e))?;
            let name = format!("blender-{}-windows-x64.msi", version);
            let sha256 = parse_sha256sums(&sums, &name)
                .ok_or("Blender 官方 .sha256 中未找到 Windows MSI 哈希，拒绝无校验安装")?;
            Ok(OfficialAsset { url: format!("{}/{}", base, name), name, version, sha256 })
        }
        "gimp" => {
            // 先探 v3.x 目录的 LATEST 标记；大版本目录变化时回退目录快照系列
            let mut found: Option<(String, String)> = None;
            for series in ["3.2", "3.0", "2.10"] {
                if let Ok(html) = fetch_text(&client,
                    &format!("https://download.gimp.org/gimp/v{}/windows/", series)).await {
                    if let Some(v) = parse_gimp_latest_version(&html) {
                        found = Some((series.to_string(), v));
                        break;
                    }
                }
            }
            let (series, version) = found.ok_or("GIMP 官网版本探测失败，未安装旧版冒充新版")?;
            let name = format!("gimp-{}-setup.exe", version);
            let sums = fetch_text(&client,
                &format!("https://download.gimp.org/gimp/v{}/windows/SHA256SUMS", series)).await
                .map_err(|e| format!("GIMP 官方校验和获取失败（{}），拒绝无校验安装", e))?;
            let sha256 = parse_sha256sums(&sums, &name)
                .ok_or("GIMP 官方 SHA256SUMS 中未找到该版本哈希，拒绝无校验安装")?;
            Ok(OfficialAsset {
                url: format!("https://download.gimp.org/gimp/v{}/windows/{}", series, name),
                name, version, sha256 })
        }
        "libreoffice" => {
            let listing = fetch_text(&client,
                "https://download.documentfoundation.org/libreoffice/stable/").await
                .map_err(|e| format!("LibreOffice 官网版本探测失败（{}）", e))?;
            let version = parse_libreoffice_latest_version(&listing)
                .ok_or("LibreOffice 官网版本探测失败（无法解析版本号）")?;
            let name = format!("LibreOffice_{}_Win_x86-64.msi", version);
            let base = format!("https://download.documentfoundation.org/libreoffice/stable/{}/win/x86_64", version);
            let ml = fetch_text(&client, &format!("{}/{}.mirrorlist", base, name)).await
                .map_err(|e| format!("LibreOffice 官方校验和获取失败（{}），拒绝无校验安装", e))?;
            let sha256 = parse_mirrorlist_sha256(&ml)
                .ok_or("LibreOffice 官方 mirrorlist 中未找到 SHA256，拒绝无校验安装")?;
            Ok(OfficialAsset { url: format!("{}/{}", base, name), name, version, sha256 })
        }
        "krita" => {
            let listing = fetch_text(&client, "https://download.kde.org/stable/krita/").await
                .map_err(|e| format!("Krita 官网版本探测失败（{}）", e))?;
            let version = parse_highest_version(&listing, "href=\"")
                .filter(|v| v.matches('.').count() >= 2)
                .ok_or("Krita 官网版本探测失败（无法解析版本号）")?;
            let name = format!("krita-x64-{}-setup.exe", version);
            let sidecar = fetch_text(&client,
                &format!("https://download.kde.org/stable/krita/{}/{}.sha256", version, name)).await
                .map_err(|e| format!("Krita 官方校验和获取失败（{}），拒绝无校验安装", e))?;
            let sha256 = parse_sha256_sidecar(&sidecar)
                .ok_or("Krita 官方 .sha256 文件无法解析，拒绝无校验安装")?;
            Ok(OfficialAsset {
                url: format!("https://download.kde.org/stable/krita/{}/{}", version, name),
                name, version, sha256 })
        }
        "inkscape" | "dolphin" => {
            // 钉版校验：官网无稳定版本探测+官方 SHA256 通道（Inkscape 哈希经
            // winget 社区清单与实下载核对钉版；Dolphin 无官方校验和，首次下载
            // 自算 SHA256 钉版）。只装目录快照版本，目录热更新下发新版配方。
            Ok(OfficialAsset {
                version: meta["version"].as_str().unwrap_or("").to_string(),
                url: meta["asset"]["url"].as_str().unwrap_or("").to_string(),
                name: meta["asset"]["name"].as_str().unwrap_or("package.bin").to_string(),
                sha256: meta["asset"]["sha256"].as_str().unwrap_or("").to_ascii_lowercase(),
            })
        }
        _ => Err("未知官网源类型".into()),
    }
}

async fn probe_official_version(meta: &serde_json::Value) -> Result<String, String> {
    Ok(resolve_official_asset(meta).await?.version)
}

#[tauri::command]
async fn install_app(app: AppHandle, state: State<'_, Shared>, id: String, dir: String) -> Result<serde_json::Value, String> {
    let meta = find_app(&id).ok_or("目录中找不到该软件")?;
    let (settings, data_dir, cancel) = {
        let mut s = state.lock().unwrap();
        let cancel = Arc::new(AtomicBool::new(false));
        s.cancels.insert(id.clone(), cancel.clone());
        (s.settings.clone(), s.data_dir.clone(), cancel)
    };
    let result = install_inner(&app, &meta, &settings, &data_dir, &id, &dir, cancel).await;
    let mut s = state.lock().unwrap();
    s.cancels.remove(&id);
    match result {
        Ok(mut installed) => {
            // exe/msi/wizard：安装后立刻从注册表捕获卸载信息，卸载时不必再猜
            if !installed.install_type.starts_with("portable") {
                if let Some(meta) = find_app(&id) {
                    capture_registry_uninstall(&meta, &mut installed);
                }
            }
            s.installed.insert(id.clone(), installed);
            save_persist(&s);
            emit_progress(&app, &id, "完成", 100.0, 0, 0, 0, "安装完成");
            Ok(serde_json::json!({"ok": true, "message": "安装完成"}))
        }
        Err(e) => {
            emit_progress(&app, &id, "失败", 0.0, 0, 0, 0, &e);
            Ok(serde_json::json!({"ok": false, "message": e}))
        }
    }
}

async fn install_inner(
    app: &AppHandle,
    meta: &serde_json::Value,
    settings: &Settings,
    data_dir: &Path,
    id: &str,
    dir: &str,
    cancel: Arc<AtomicBool>,
) -> Result<InstalledApp, String> {
    let asset = &meta["asset"];
    // 官网直链款：安装前探测官网最新版+官方哈希，动态解析资产；
    // 目录里的版本/哈希只是快照，探测失败如实报错不装旧版冒充新版。
    let official = if meta["sourceType"].as_str() == Some("official") {
        emit_progress(app, id, "测速选线", 0.0, 0, 0, 0, "正在探测官网最新版…");
        Some(resolve_official_asset(meta).await?)
    } else {
        None
    };
    let url_owned;
    let name_owned;
    let sha_owned;
    let version_owned;
    let (url, asset_name, size, expect_sha, record_version) = match &official {
        Some(o) => {
            url_owned = o.url.clone();
            name_owned = o.name.clone();
            sha_owned = o.sha256.clone();
            version_owned = o.version.clone();
            // 动态版本大小未知，下载时以 Content-Length 为准；与目录快照同版时用快照大小
            let size = if o.version == meta["version"].as_str().unwrap_or("") {
                asset["size"].as_u64().unwrap_or(0)
            } else { 0 };
            (url_owned.as_str(), name_owned.as_str(), size, sha_owned.clone(), version_owned.as_str())
        }
        None => (
            asset["url"].as_str().ok_or("资产地址缺失")?,
            asset["name"].as_str().unwrap_or("package.bin"),
            asset["size"].as_u64().unwrap_or(0),
            asset["sha256"].as_str().unwrap_or("").to_ascii_lowercase(),
            meta["version"].as_str().unwrap_or(""),
        ),
    };
    let install = &meta["install"];
    let install_type = install["type"].as_str().unwrap_or("wizard").to_string();
    let exe_name = install["exe"].as_str().unwrap_or("").to_string();
    let target_dir = PathBuf::from(dir);
    std::fs::create_dir_all(&target_dir).map_err(|e| format!("创建安装目录失败: {}", e))?;

    let dl_dir = data_dir.join("downloads");
    std::fs::create_dir_all(&dl_dir).map_err(|e| e.to_string())?;
    let pkg = dl_dir.join(asset_name);

    // 已下载且校验通过则复用
    let reuse = pkg.exists() && !expect_sha.is_empty() && sha256_file(&pkg).map(|h| h == expect_sha).unwrap_or(false);
    if !reuse {
        download_with_fallback(app, id, settings, url, size, &pkg, cancel).await?;
    }
    emit_progress(app, id, "校验中", 100.0, size, size, 0, "正在校验 SHA256…");
    if !expect_sha.is_empty() {
        let actual = sha256_file(&pkg).map_err(|e| e.to_string())?;
        if actual != expect_sha {
            let _ = std::fs::remove_file(&pkg);
            return Err("SHA256 校验不一致，已拒绝执行该安装包".into());
        }
    }
    emit_progress(app, id, "安装中", 100.0, size, size, 0, "正在安装…");

    match install_type.as_str() {
        "portable-zip" => {
            let strip = install["stripTopDir"].as_bool().unwrap_or(true);
            extract_zip(&pkg, &target_dir, strip)?;
        }
        "portable-7z" => {
            extract_7z(&pkg, &target_dir)?;
            // 单层顶目录时上移一层（Dolphin-x64/Dolphin.exe 结构）
            if find_exe(&target_dir, &exe_name).map(|p| p.parent() != Some(target_dir.as_path())).unwrap_or(false) {
                if let Ok(entries) = std::fs::read_dir(&target_dir) {
                    let dirs: Vec<_> = entries.flatten().filter(|e| e.path().is_dir()).collect();
                    if dirs.len() == 1 {
                        let inner = dirs[0].path();
                        if let Ok(items) = std::fs::read_dir(&inner) {
                            for it in items.flatten() {
                                let _ = std::fs::rename(it.path(), target_dir.join(it.file_name()));
                            }
                        }
                        let _ = std::fs::remove_dir(&inner);
                    }
                }
            }
        }
        "portable-exe" => {
            let dest_name = if exe_name.is_empty() { asset_name } else { &exe_name };
            std::fs::copy(&pkg, target_dir.join(dest_name)).map_err(|e| e.to_string())?;
        }
        "exe-silent" => {
            let template = install["args"].as_str().unwrap_or("/S /D={dir}");
            let args = split_args(template, dir, &pkg.display().to_string());
            let status = std::process::Command::new(&pkg)
                .args(&args)
                .status()
                .map_err(|e| format!("启动安装器失败: {}", e))?;
            if !status.success() {
                return Err(format!("安装器退出码异常: {:?}", status.code()));
            }
        }
        "msi-silent" => {
            let template = install["args"].as_str().unwrap_or("/qn INSTALLDIR=\"{dir}\"");
            let mut args = vec!["/i".to_string(), pkg.display().to_string()];
            args.extend(split_args(template, dir, &pkg.display().to_string()));
            let status = std::process::Command::new("msiexec")
                .args(&args)
                .status()
                .map_err(|e| format!("启动 msiexec 失败: {}", e))?;
            let code = status.code().unwrap_or(-1);
            if code != 0 && code != 3010 {
                return Err(format!("MSI 安装失败，退出码 {}", code));
            }
        }
        _ => {
            // wizard：打开安装器由用户完成，不假装一键
            #[cfg(windows)]
            {
                let _ = std::process::Command::new(&pkg).spawn();
            }
            #[cfg(not(windows))]
            {
                let _ = &pkg;
            }
            return Ok(InstalledApp {
                version: record_version.into(),
                dir: dir.into(),
                exe_path: find_exe(&target_dir, &exe_name).map(|p| p.display().to_string()).unwrap_or_default(),
                installed_at: now_string(),
                install_type,
                install_root: derive_install_root(dir, &settings.default_dir),
                uninstall_string: String::new(),
                quiet_uninstall_string: String::new(),
                product_code: String::new(),
            });
        }
    }

    let mut exe_path = if exe_name.is_empty() {
        // 自定义添加的便携包不知道主程序名：取目录内最大的 exe
        let mut found: Vec<PathBuf> = Vec::new();
        fn collect(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
            if depth > 3 { return; }
            if let Ok(entries) = std::fs::read_dir(dir) {
                for e in entries.flatten() {
                    let p = e.path();
                    if p.is_dir() { collect(&p, depth + 1, out); }
                    else if p.extension().map(|x| x.eq_ignore_ascii_case("exe")).unwrap_or(false) { out.push(p); }
                }
            }
        }
        collect(&target_dir, 0, &mut found);
        found.into_iter().max_by_key(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0))
    } else {
        find_exe(&target_dir, &exe_name)
    };
    if exe_path.is_none() {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            exe_path = find_exe(&PathBuf::from(local), &exe_name);
        }
    }
    if let Some(exe) = &exe_path {
        create_shortcut(exe, meta["name"].as_str().unwrap_or(id));
    }
    Ok(InstalledApp {
        version: record_version.into(),
        dir: dir.into(),
        exe_path: exe_path.map(|p| p.display().to_string()).unwrap_or_default(),
        installed_at: now_string(),
        install_type,
        install_root: derive_install_root(dir, &settings.default_dir),
        uninstall_string: String::new(),
        quiet_uninstall_string: String::new(),
        product_code: String::new(),
    })
}


/// v0.8.0 粘贴 GitHub 仓库链接安装：解析 latest release，选 Windows x64 资产，
/// 推断安装类型（exe 推断不了静默参数如实标 wizard），存入自定义软件并返回 meta。
#[tauri::command]
async fn resolve_repo(state: State<'_, Shared>, url: String) -> Result<serde_json::Value, String> {
    let (owner, repo) = parse_github_repo_url(&url)
        .ok_or("不是 GitHub 仓库链接。粘贴形如 https://github.com/作者/仓库 的链接")?;
    let client = http_client();
    let api = format!("https://api.github.com/repos/{}/{}/releases/latest", owner, repo);
    let resp = client.get(&api)
        .header("Accept", "application/vnd.github+json")
        .send().await.map_err(|e| format!("访问 GitHub 失败：{}", e))?;
    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Err(format!("仓库 {}/{} 没有发布 Release，无法自动安装", owner, repo));
    }
    if !resp.status().is_success() {
        return Err(format!("GitHub 返回 {}，稍后重试", resp.status()));
    }
    let rel: serde_json::Value = serde_json::from_str(&resp.text().await.map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let version = rel["tag_name"].as_str().unwrap_or("").to_string();
    let assets = rel["assets"].as_array().cloned().unwrap_or_default();
    let mut best: Option<(i32, serde_json::Value)> = None;
    for a in &assets {
        let name = a["name"].as_str().unwrap_or("");
        if let Some(score) = score_windows_asset(name) {
            if best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
                best = Some((score, a.clone()));
            }
        }
    }
    let (_, asset) = best.ok_or(format!(
        "仓库 {}/{} 最新版 {} 没有可识别的 Windows x64 安装包（exe/msi/zip/7z）",
        owner, repo, version))?;
    let asset_name = asset["name"].as_str().unwrap_or("package.bin").to_string();
    let digest = asset["digest"].as_str().unwrap_or("")
        .strip_prefix("sha256:").unwrap_or("").to_ascii_lowercase();
    // 仓库元信息（名称/简介/星标/许可证），失败不阻断
    let mut desc = String::new();
    let mut stars = 0u64;
    let mut license = String::new();
    if let Ok(r) = client.get(format!("https://api.github.com/repos/{}/{}", owner, repo))
        .header("Accept", "application/vnd.github+json").send().await {
        if let Ok(t) = r.text().await { if let Ok(v) = serde_json::from_str::<serde_json::Value>(&t) {
            desc = v["description"].as_str().unwrap_or("").to_string();
            stars = v["stargazers_count"].as_u64().unwrap_or(0);
            license = v["license"]["spdx_id"].as_str().unwrap_or("").to_string();
        } }
    }
    let id = format!("custom-{}-{}", owner.to_ascii_lowercase(), repo.to_ascii_lowercase())
        .chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' }).collect::<String>();
    let install_type = infer_install_type(&asset_name);
    let meta = serde_json::json!({
        "id": id,
        "name": repo,
        "desc": if desc.is_empty() { format!("自定义添加 · {}/{}", owner, repo) } else { desc },
        "category": "效率工具",
        "repo": format!("{}/{}", owner, repo),
        "license": if license.is_empty() { "未标注".to_string() } else { license },
        "stars": stars,
        "version": version,
        "asset": {
            "name": asset_name,
            "url": asset["browser_download_url"].as_str().unwrap_or(""),
            "size": asset["size"].as_u64().unwrap_or(0),
            "sha256": digest,
            "shaSource": if digest.is_empty() { "无官方校验值，下载后自算标注" } else { "GitHub 官方 digest" }
        },
        "install": { "type": install_type, "args": "", "exe": "", "stripTopDir": true },
        "icon": "",
        "homepage": format!("https://github.com/{}/{}", owner, repo),
        "source": "自定义添加",
        "zh": "未确认"
    });
    {
        let mut s = state.lock().unwrap();
        s.custom_apps.retain(|a| a["id"] != meta["id"]);
        s.custom_apps.push(meta.clone());
        set_custom_apps(s.custom_apps.clone());
        save_persist(&s);
    }
    Ok(serde_json::json!({ "ok": true, "app": meta,
        "message": format!("已识别 {} {}，安装类型 {}（{}）", repo, version, install_type,
            if install_type == "wizard" { "exe 静默参数无法推断，将打开安装向导" } else { "可一键安装" }) }))
}

/// v0.8.0 安装前预检：磁盘空间 / VC++ 运行库 / WebView2。
#[tauri::command]
fn preflight_install(dir: String, size: u64) -> serde_json::Value {
    let need = preflight_need_bytes(size);
    let free = disk_free_bytes(&dir);
    let space_ok = free.map(|f| f >= need);
    #[cfg(windows)]
    let (vcpp, webview2) = {
        let sys = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
        let vcpp = Path::new(&format!("{}\\System32\\vcruntime140.dll", sys)).exists()
            || Path::new(&format!("{}\\System32\\msvcp140.dll", sys)).exists();
        let webview2 = registry_uninstall_entries().iter()
            .any(|e| e.display_name.to_ascii_lowercase().contains("webview2"))
            || Path::new(&format!("{}\\System32\\MicrosoftEdgeWebView", sys)).exists();
        (Some(vcpp), Some(webview2))
    };
    #[cfg(not(windows))]
    let (vcpp, webview2): (Option<bool>, Option<bool>) = (None, None);
    serde_json::json!({
        "needBytes": need,
        "freeBytes": free,
        "spaceOk": space_ok,
        "vcpp": vcpp,
        "webview2": webview2,
        "vcppUrl": "https://aka.ms/vs/17/release/vc_redist.x64.exe",
        "webview2Url": "https://developer.microsoft.com/microsoft-edge/webview2/"
    })
}

#[cfg(windows)]
fn disk_free_bytes(dir: &str) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    extern "system" {
        fn GetDiskFreeSpaceExW(
            dir: *const u16,
            free_to_caller: *mut u64,
            total: *mut u64,
            total_free: *mut u64,
        ) -> i32;
    }
    // 取盘符根目录；目录不存在时退到盘根
    let root = if dir.len() >= 2 && dir.as_bytes()[1] == b':' {
        format!("{}\\", &dir[..2])
    } else {
        dir.to_string()
    };
    let wide: Vec<u16> = std::ffi::OsStr::new(&root).encode_wide().chain(Some(0)).collect();
    let mut free: u64 = 0;
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) };
    if ok != 0 { Some(free) } else { None }
}
#[cfg(not(windows))]
fn disk_free_bytes(_dir: &str) -> Option<u64> { None }

/// v0.8.0 旧版本回滚：用目录 prev 配方装回上一版。
#[tauri::command]
async fn install_prev(app: AppHandle, state: State<'_, Shared>, id: String, dir: String) -> Result<serde_json::Value, String> {
    let mut meta = find_app(&id).ok_or("目录中找不到该软件")?;
    let prev = meta["prev"].clone();
    if prev.is_null() || prev["asset"]["url"].as_str().unwrap_or("").is_empty() {
        return Ok(serde_json::json!({ "ok": false, "message": "该软件没有保留的上一版配方，无法回滚" }));
    }
    meta["version"] = prev["version"].clone();
    meta["asset"] = prev["asset"].clone();
    if !prev["install"].is_null() {
        meta["install"] = prev["install"].clone();
    }
    let (settings, data_dir, cancel) = {
        let mut s = state.lock().unwrap();
        let cancel = Arc::new(AtomicBool::new(false));
        s.cancels.insert(id.clone(), cancel.clone());
        (s.settings.clone(), s.data_dir.clone(), cancel)
    };
    let result = install_inner(&app, &meta, &settings, &data_dir, &id, &dir, cancel).await;
    let mut s = state.lock().unwrap();
    s.cancels.remove(&id);
    match result {
        Ok(mut installed) => {
            if !installed.install_type.starts_with("portable") {
                capture_registry_uninstall(&meta, &mut installed);
            }
            s.installed.insert(id.clone(), installed);
            save_persist(&s);
            emit_progress(&app, &id, "完成", 100.0, 0, 0, 0, "已回滚到上一版");
            Ok(serde_json::json!({ "ok": true, "message": "已回滚到上一版" }))
        }
        Err(e) => {
            emit_progress(&app, &id, "失败", 0.0, 0, 0, 0, &e);
            Ok(serde_json::json!({ "ok": false, "message": e }))
        }
    }
}

#[tauri::command]
fn cancel_install(state: State<Shared>, id: String) {
    let s = state.lock().unwrap();
    if let Some(c) = s.cancels.get(&id) {
        c.store(true, Ordering::SeqCst);
    }
}

/* ---------------- 卸载 ----------------
   流程：探测（配方 → MSI ProductCode → 目录内卸载程序 → 注册表）→
   运行中检查 → 执行卸载/删便携目录 → 验证主程序已消失 →
   成功后才清本地记录与桌面快捷方式。失败保留已装状态，
   找不到卸载程序如实报 not-found，绝不只删记录冒充卸载。 */

#[derive(Clone, Default)]
struct RegistryUninstallEntry {
    display_name: String,
    uninstall_string: String,
    quiet_uninstall_string: String,
    install_location: String,
    key_name: String,
}

/// 读取注册表三处 Uninstall 项（HKCU / HKLM / HKLM WOW6432Node）。
#[cfg(windows)]
fn registry_uninstall_entries() -> Vec<RegistryUninstallEntry> {
    use std::os::windows::process::CommandExt;
    let script = "$roots=@('HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*',\
        'HKLM:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*',\
        'HKLM:\\Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*'); \
        $items=@(); foreach($r in $roots){ $items += Get-ItemProperty $r -ErrorAction SilentlyContinue | \
        Where-Object { $_.DisplayName } | ForEach-Object { [PSCustomObject]@{ \
        displayName=[string]$_.DisplayName; uninstallString=[string]$_.UninstallString; \
        quietUninstallString=[string]$_.QuietUninstallString; \
        installLocation=[string]$_.InstallLocation; keyName=[string]$_.PSChildName } } }; \
        $items | ConvertTo-Json -Compress -Depth 3";
    let out = match std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", script])
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .output()
    {
        Ok(o) => o,
        Err(_) => return Vec::new(),
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let v: serde_json::Value = match serde_json::from_str(text.trim()) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let arr = match v {
        serde_json::Value::Array(a) => a,
        other @ serde_json::Value::Object(_) => vec![other],
        _ => Vec::new(),
    };
    arr.iter()
        .map(|e| RegistryUninstallEntry {
            display_name: e["displayName"].as_str().unwrap_or("").to_string(),
            uninstall_string: e["uninstallString"].as_str().unwrap_or("").to_string(),
            quiet_uninstall_string: e["quietUninstallString"].as_str().unwrap_or("").to_string(),
            install_location: e["installLocation"].as_str().unwrap_or("").to_string(),
            key_name: e["keyName"].as_str().unwrap_or("").to_string(),
        })
        .collect()
}

#[cfg(not(windows))]
fn registry_uninstall_entries() -> Vec<RegistryUninstallEntry> {
    Vec::new()
}

/// 在注册表项中找与软件最匹配的一条：DisplayName 评分 + InstallLocation
/// 与记录目录/主程序目录一致加权。低于阈值视为没找到，避免误卸别的软件。
fn match_registry_entry(
    entries: &[RegistryUninstallEntry],
    app_name: &str,
    exe_name: &str,
    dir: &str,
    exe_path: &str,
) -> Option<RegistryUninstallEntry> {
    let exe_dir = Path::new(exe_path)
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let mut best: Option<(u32, RegistryUninstallEntry)> = None;
    for e in entries {
        let mut score = display_name_score(&e.display_name, app_name, exe_name);
        let loc = normalize_win_path(&e.install_location);
        if !e.install_location.trim().is_empty()
            && (loc == normalize_win_path(dir)
                || (!exe_dir.is_empty() && loc == normalize_win_path(&exe_dir)))
        {
            score += 100;
        } else if !dir.trim().is_empty()
            && e.uninstall_string
                .to_ascii_lowercase()
                .contains(&dir.trim().trim_end_matches(['\\', '/']).to_ascii_lowercase())
        {
            score += 40;
        }
        if score >= 50 && best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
            best = Some((score, e.clone()));
        }
    }
    best.map(|(_, e)| e)
}

/// 安装后捕获注册表卸载信息写入记录（找不到不阻塞安装）。
fn capture_registry_uninstall(meta: &serde_json::Value, rec: &mut InstalledApp) {
    let entries = registry_uninstall_entries();
    let app_name = meta["name"].as_str().unwrap_or("");
    let exe_name = meta["install"]["exe"].as_str().unwrap_or("");
    if let Some(e) = match_registry_entry(&entries, app_name, exe_name, &rec.dir, &rec.exe_path) {
        rec.uninstall_string = e.uninstall_string;
        rec.quiet_uninstall_string = e.quiet_uninstall_string;
        if let Some(code) = normalize_product_code(&e.key_name) {
            rec.product_code = code;
        }
    }
}

/// 扫描目录（限深 2 层）收集卸载程序候选完整路径。
fn scan_uninstallers(dir: &Path, depth: usize, out: &mut Vec<String>) {
    if depth > 2 {
        return;
    }
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                scan_uninstallers(&p, depth + 1, out);
            } else if p.extension().map(|x| x.eq_ignore_ascii_case("exe")).unwrap_or(false) {
                out.push(p.display().to_string());
            }
        }
    }
}

/// 当前运行进程镜像名（tasklist）。
#[cfg(windows)]
fn running_image_names() -> Vec<String> {
    use std::os::windows::process::CommandExt;
    let out = match std::process::Command::new("tasklist")
        .args(["/FO", "CSV", "/NH"])
        .creation_flags(0x0800_0000)
        .output()
    {
        Ok(o) => o,
        Err(_) => return Vec::new(),
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"'))
        .filter_map(|l| l.split('"').next().map(|s| s.to_string()))
        .collect()
}

#[cfg(not(windows))]
fn running_image_names() -> Vec<String> {
    Vec::new()
}

/// 经用户确认后结束主程序进程（按完整路径匹配，避免误杀同名程序）。
#[cfg(windows)]
fn kill_process_by_path(exe_path: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    if exe_path.trim().is_empty() {
        return Err("不知道主程序路径，无法自动结束进程，请手动关闭后重试".into());
    }
    let script = format!(
        "Get-Process -ErrorAction SilentlyContinue | Where-Object {{ $_.Path -eq '{}' }} | Stop-Process -Force -ErrorAction SilentlyContinue",
        exe_path.replace('\'', "''")
    );
    let _ = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(0x0800_0000)
        .status();
    for _ in 0..25 {
        if !process_image_running(exe_path, &running_image_names()) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    Err("程序仍在运行，未能自动结束，请手动关闭后重试".into())
}

#[cfg(not(windows))]
fn kill_process_by_path(_exe_path: &str) -> Result<(), String> {
    Err("当前平台不支持自动结束进程".into())
}

fn ps_single_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// 运行卸载命令并等待完成（超时 10 分钟）。需要管理员权限（740）时
/// 经 UAC 提权重试一次。返回退出码。
fn run_uninstall_command(program: &str, args: &[String]) -> Result<Option<i32>, String> {
    let mut child = match std::process::Command::new(program).args(args).spawn() {
        Ok(c) => c,
        Err(e) if e.raw_os_error() == Some(740) => {
            // ERROR_ELEVATION_REQUIRED：提权重试
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                let arg_list = args
                    .iter()
                    .map(|a| ps_single_quote(a))
                    .collect::<Vec<_>>()
                    .join(",");
                let script = if args.is_empty() {
                    format!(
                        "$p=Start-Process -FilePath {} -Verb RunAs -Wait -PassThru; exit $p.ExitCode",
                        ps_single_quote(program)
                    )
                } else {
                    format!(
                        "$p=Start-Process -FilePath {} -ArgumentList @({}) -Verb RunAs -Wait -PassThru; exit $p.ExitCode",
                        ps_single_quote(program),
                        arg_list
                    )
                };
                return match std::process::Command::new("powershell")
                    .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
                    .creation_flags(0x0800_0000)
                    .status()
                {
                    Ok(st) => Ok(st.code()),
                    Err(e2) => Err(format!("提权启动卸载程序失败: {}", e2)),
                };
            }
            #[cfg(not(windows))]
            {
                return Err(format!("启动卸载程序失败: {}", e));
            }
        }
        Err(e) => return Err(format!("启动卸载程序失败: {}", e)),
    };
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status.code()),
            Ok(None) => {
                if start.elapsed() > Duration::from_secs(600) {
                    let _ = child.kill();
                    return Err("卸载程序运行超过 10 分钟，已停止等待；请确认软件是否已卸载".into());
                }
                std::thread::sleep(Duration::from_millis(250));
            }
            Err(e) => return Err(format!("等待卸载程序失败: {}", e)),
        }
    }
}

/// 删除桌面快捷方式（用户桌面 / 公共桌面 / OneDrive 桌面），返回是否删掉过。
fn remove_desktop_shortcut(app_name: &str) -> bool {
    let file = match shortcut_file_name(app_name) {
        Some(f) => f,
        None => return false,
    };
    let mut removed = false;
    #[cfg(windows)]
    {
        let mut dirs: Vec<PathBuf> = Vec::new();
        if let Ok(home) = std::env::var("USERPROFILE") {
            dirs.push(PathBuf::from(&home).join("Desktop"));
            dirs.push(PathBuf::from(&home).join("OneDrive").join("Desktop"));
        }
        if let Ok(public) = std::env::var("PUBLIC") {
            dirs.push(PathBuf::from(public).join("Desktop"));
        }
        for d in dirs {
            if std::fs::remove_file(d.join(&file)).is_ok() {
                removed = true;
            }
        }
    }
    removed
}

fn uninstall_result(ok: bool, status: &str, message: String) -> serde_json::Value {
    serde_json::json!({"ok": ok, "status": status, "message": message})
}

/// 卸载主体（阻塞执行，放 spawn_blocking）。成功才清记录与快捷方式。
fn uninstall_inner(
    app: &AppHandle,
    state: &Shared,
    id: &str,
    force_kill: bool,
) -> serde_json::Value {
    let (rec, settings_root) = {
        let s = state.lock().unwrap();
        match s.installed.get(id) {
            Some(r) => (r.clone(), s.settings.default_dir.clone()),
            None => return uninstall_result(false, "no-record", "未找到已安装记录".into()),
        }
    };
    let meta = find_app(id);
    let app_name = meta
        .as_ref()
        .and_then(|m| m["name"].as_str())
        .unwrap_or(id)
        .to_string();
    let exe_name = meta
        .as_ref()
        .and_then(|m| m["install"]["exe"].as_str())
        .unwrap_or("")
        .to_string();
    let install_root = if rec.install_root.trim().is_empty() {
        derive_install_root(&rec.dir, &settings_root)
    } else {
        rec.install_root.clone()
    };
    let emit = |phase: &str, percent: f64, message: &str| {
        emit_progress_event(app, "uninstall-progress", id, phase, percent, 0, 0, 0, message);
    };

    // 程序运行中：未确认结束进程时先返回，让前端弹确认
    let image_probe = if !rec.exe_path.trim().is_empty() {
        rec.exe_path.clone()
    } else {
        exe_name.clone()
    };
    if process_image_running(&image_probe, &running_image_names()) {
        if !force_kill {
            return uninstall_result(
                false,
                "running",
                format!("{} 正在运行，请先关闭它，或确认结束进程后继续卸载", app_name),
            );
        }
        emit("结束进程", 10.0, "正在结束运行中的程序…");
        if let Err(e) = kill_process_by_path(&rec.exe_path) {
            return uninstall_result(false, "failed", e);
        }
    }

    emit("探测卸载方式", 20.0, "正在查找卸载程序…");
    // 目录内探测：记录目录 + 主程序所在目录
    let mut candidates: Vec<String> = Vec::new();
    scan_uninstallers(Path::new(&rec.dir), 0, &mut candidates);
    if let Some(parent) = Path::new(&rec.exe_path).parent() {
        if normalize_win_path(&parent.display().to_string()) != normalize_win_path(&rec.dir) {
            scan_uninstallers(parent, 0, &mut candidates);
        }
    }
    // 注册表：记录里已有卸载串则用记录的，否则实时查注册表匹配
    let (mut reg_uninstall, mut reg_quiet, mut product_code) = (
        (!rec.uninstall_string.trim().is_empty()).then(|| rec.uninstall_string.clone()),
        (!rec.quiet_uninstall_string.trim().is_empty()).then(|| rec.quiet_uninstall_string.clone()),
        (!rec.product_code.trim().is_empty()).then(|| rec.product_code.clone()),
    );
    if reg_uninstall.is_none() && reg_quiet.is_none() && !rec.install_type.starts_with("portable") {
        let entries = registry_uninstall_entries();
        if let Some(e) = match_registry_entry(&entries, &app_name, &exe_name, &rec.dir, &rec.exe_path) {
            if !e.uninstall_string.trim().is_empty() {
                reg_uninstall = Some(e.uninstall_string);
            }
            if !e.quiet_uninstall_string.trim().is_empty() {
                reg_quiet = Some(e.quiet_uninstall_string);
            }
            if product_code.is_none() {
                product_code = normalize_product_code(&e.key_name);
            }
        }
    }
    let install_meta = meta.as_ref().map(|m| m["install"].clone()).unwrap_or_default();
    let recipe_str = |keys: &[&str]| -> Option<String> {
        keys.iter()
            .find_map(|k| install_meta[*k].as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };
    let probe = UninstallProbe {
        install_type: rec.install_type.clone(),
        dir: rec.dir.clone(),
        install_root: install_root.clone(),
        recipe_exe: recipe_str(&["uninstallExe", "uninstall_exe"])
            .or_else(|| install_meta["uninstall"]["exe"].as_str().map(|s| s.to_string())),
        recipe_args: recipe_str(&["uninstallArgs", "uninstall_args"])
            .or_else(|| install_meta["uninstall"]["args"].as_str().map(|s| s.to_string())),
        recipe_product_code: recipe_str(&["productCode", "product_code"]),
        product_code,
        dir_uninstallers: sort_uninstaller_candidates(candidates),
        registry_uninstall: reg_uninstall,
        registry_quiet: reg_quiet,
    };

    let mut notes: Vec<String> = Vec::new();
    match choose_uninstall_plan(&probe) {
        UninstallPlan::NotFound { reason } => {
            emit("失败", 0.0, &reason);
            uninstall_result(false, "not-found", format!(
                "未找到 {} 的卸载程序（{}）。已保留已安装状态；可在 Windows 设置或控制面板中卸载。",
                app_name, reason
            ))
        }
        UninstallPlan::PortableDelete { dir } => {
            // choose 已校验，删除前再校验一次（防探测与删除之间记录被改）
            if let Err(e) = validate_portable_delete_dir(&dir, &install_root) {
                return uninstall_result(false, "invalid-path", e);
            }
            emit("删除目录", 55.0, "正在删除便携版安装目录…");
            let path = PathBuf::from(&dir);
            if path.exists() {
                if let Err(e) = std::fs::remove_dir_all(&path) {
                    emit("失败", 0.0, &e.to_string());
                    return uninstall_result(false, "failed", format!(
                        "删除安装目录失败：{}。文件可能被占用，请关闭相关程序后重试；已保留已安装状态。",
                        e
                    ));
                }
            } else {
                notes.push("安装目录已不存在".into());
            }
            finish_uninstall_success(app, state, id, &app_name, notes)
        }
        UninstallPlan::Run(cmd) => {
            emit("运行卸载程序", 45.0, &format!("{}，正在卸载…", cmd.source));
            // 配方/注册表指向的卸载程序不存在时如实失败，不删记录
            if cmd.kind != UninstallKind::Msi
                && is_drive_absolute_path(&cmd.program)
                && !Path::new(&cmd.program).exists()
            {
                let msg = format!("卸载程序不存在：{}。已保留已安装状态。", cmd.program);
                emit("失败", 0.0, &msg);
                return uninstall_result(false, "not-found", msg);
            }
            match run_uninstall_command(&cmd.program, &cmd.args) {
                Err(e) => {
                    emit("失败", 0.0, &e);
                    uninstall_result(false, "failed", format!("{}。已保留已安装状态。", e))
                }
                Ok(code) if !uninstall_exit_ok(cmd.kind, code) => {
                    let hint = if cmd.kind == UninstallKind::Msi
                        && matches!(code, Some(1603) | Some(1925) | Some(1625))
                    {
                        "（可能需要管理员权限，可在 Windows 设置中卸载）"
                    } else {
                        ""
                    };
                    let msg = format!(
                        "卸载程序退出码异常：{}{}。已保留已安装状态。",
                        code.map(|c| c.to_string()).unwrap_or_else(|| "未知".into()),
                        hint
                    );
                    emit("失败", 0.0, &msg);
                    uninstall_result(false, "failed", msg)
                }
                Ok(_) => {
                    // 验证主程序确实消失（防卸载向导被取消却退出码为 0）
                    emit("验证卸载", 82.0, "正在确认程序已移除…");
                    if !rec.exe_path.trim().is_empty() && Path::new(&rec.exe_path).exists() {
                        let mut gone = false;
                        for _ in 0..32 {
                            std::thread::sleep(Duration::from_millis(250));
                            if !Path::new(&rec.exe_path).exists() {
                                gone = true;
                                break;
                            }
                        }
                        if !gone {
                            let msg = format!(
                                "卸载程序已运行，但主程序仍存在（{}），可能卸载未完成或被取消。已保留已安装状态。",
                                rec.exe_path
                            );
                            emit("失败", 0.0, &msg);
                            return uninstall_result(false, "failed", msg);
                        }
                    }
                    // 清理残留目录：仅当路径通过便携删除校验（在所选根内、非系统目录）
                    let dir_path = PathBuf::from(&rec.dir);
                    if dir_path.exists()
                        && validate_portable_delete_dir(&rec.dir, &install_root).is_ok()
                    {
                        emit("清理残留", 92.0, "正在清理残留文件…");
                        if std::fs::remove_dir_all(&dir_path).is_err() {
                            notes.push(format!("残留目录 {} 未能删除，可手动删除", rec.dir));
                        }
                    } else if dir_path.exists() {
                        notes.push(format!("安装目录 {} 已保留（如含个人数据可手动处理）", rec.dir));
                    }
                    finish_uninstall_success(app, state, id, &app_name, notes)
                }
            }
        }
    }
}

fn is_drive_absolute_path(p: &str) -> bool {
    let n = normalize_win_path(p);
    n.len() >= 3 && n.as_bytes()[1] == b':' && n.as_bytes()[2] == b'\\'
}

/// 卸载已确认成功后：清本地记录 + 桌面快捷方式 + Toast 文案。
fn finish_uninstall_success(
    app: &AppHandle,
    state: &Shared,
    id: &str,
    app_name: &str,
    mut notes: Vec<String>,
) -> serde_json::Value {
    {
        let mut s = state.lock().unwrap();
        remove_installed_record(&mut s.installed, id);
        save_persist(&s);
    }
    if remove_desktop_shortcut(app_name) {
        notes.push("桌面快捷方式已删除".into());
    }
    let message = if notes.is_empty() {
        format!("已卸载 {}", app_name)
    } else {
        format!("已卸载 {}（{}）", app_name, notes.join("；"))
    };
    emit_progress_event(app, "uninstall-progress", id, "完成", 100.0, 0, 0, 0, &message);
    uninstall_result(true, "done", message)
}

#[tauri::command]
async fn uninstall_app(
    app: AppHandle,
    state: State<'_, Shared>,
    id: String,
    force: Option<bool>,
) -> Result<serde_json::Value, String> {
    let busy_key = format!("uninstall:{}", id);
    {
        let mut s = state.lock().unwrap();
        if s.cancels.contains_key(&id) {
            return Ok(uninstall_result(false, "busy", "该软件正在安装中，请等安装完成后再卸载".into()));
        }
        if s.cancels.contains_key(&busy_key) {
            return Ok(uninstall_result(false, "busy", "该软件正在卸载中".into()));
        }
        s.cancels.insert(busy_key.clone(), Arc::new(AtomicBool::new(false)));
    }
    // 阻塞卸载放 spawn_blocking，真实状态通过 app.state 取
    let app2 = app.clone();
    let id2 = id.clone();
    let force_kill = force.unwrap_or(false);
    let result = tokio::task::spawn_blocking(move || {
        let st = app2.state::<Shared>();
        uninstall_inner(&app2, &st, &id2, force_kill)
    })
    .await
    .unwrap_or_else(|e| uninstall_result(false, "failed", format!("卸载任务异常: {}", e)));
    state.lock().unwrap().cancels.remove(&busy_key);
    Ok(result)
}

/// 仅移除本应用的已安装记录（不卸载软件本身）。仅在找不到卸载程序时
/// 由用户明确选择，避免把「删记录」冒充「已卸载」。
#[tauri::command]
fn remove_installed_record_cmd(state: State<Shared>, id: String) -> serde_json::Value {
    let mut s = state.lock().unwrap();
    match remove_installed_record(&mut s.installed, &id) {
        Some(_) => {
            save_persist(&s);
            serde_json::json!({"ok": true, "status": "record-removed",
                "message": "已移除本应用的安装记录（软件本身未卸载）"})
        }
        None => serde_json::json!({"ok": false, "status": "no-record", "message": "未找到已安装记录"}),
    }
}

/// 打开 Windows 设置「应用」页或控制面板「程序和功能」。
#[tauri::command]
fn open_system_uninstall(target: String) -> serde_json::Value {
    #[cfg(windows)]
    {
        let spawned = if target == "control" {
            std::process::Command::new("control.exe").arg("appwiz.cpl").spawn()
        } else {
            std::process::Command::new("cmd")
                .args(["/c", "start", "", "ms-settings:appsfeatures"])
                .spawn()
        };
        match spawned {
            Ok(_) => serde_json::json!({"ok": true}),
            Err(e) => serde_json::json!({"ok": false, "message": format!("打开失败: {}", e)}),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = target;
        serde_json::json!({"ok": false, "message": "当前平台没有 Windows 设置"})
    }
}


#[tauri::command]
fn open_path(path: String) -> serde_json::Value {
    #[cfg(windows)]
    {
        if path.starts_with("http://") || path.starts_with("https://") {
            let _ = std::process::Command::new("cmd").args(["/c", "start", "", &path]).spawn();
        } else {
            let _ = std::process::Command::new("explorer").arg(&path).spawn();
        }
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open").arg(&path).spawn();
    }
    serde_json::json!({"ok": true})
}

#[tauri::command]
fn launch_app(state: State<Shared>, id: String) -> serde_json::Value {
    let s = state.lock().unwrap();
    match s.installed.get(&id) {
        Some(rec) if !rec.exe_path.is_empty() => {
            let exe = PathBuf::from(&rec.exe_path);
            let mut cmd = std::process::Command::new(&exe);
            if let Some(parent) = exe.parent() {
                cmd.current_dir(parent);
            }
            match cmd.spawn() {
                Ok(_) => serde_json::json!({"ok": true, "message": "已启动"}),
                Err(e) => serde_json::json!({"ok": false, "message": format!("启动失败: {}", e)}),
            }
        }
        _ => serde_json::json!({"ok": false, "message": "未找到主程序，请打开安装目录确认"}),
    }
}

#[tauri::command]
async fn check_updates(state: State<'_, Shared>) -> Result<serde_json::Value, String> {
    let installed: Vec<(String, String)> = {
        let s = state.lock().unwrap();
        s.installed.iter().map(|(k, v)| (k.clone(), v.version.clone())).collect()
    };
    let client = http_client();
    let mut out = Vec::new();
    for (id, cur) in installed {
        let meta = find_app(&id);
        // 官网直链款：探测官网最新版比较，不走 GitHub API
        if meta.as_ref().map(|m| m["sourceType"].as_str() == Some("official")).unwrap_or(false) {
            match probe_official_version(meta.as_ref().unwrap()).await {
                Ok(latest) => {
                    let has = compare_versions(&latest, &cur) > 0;
                    out.push(serde_json::json!({"id":id,"latestVersion":latest,"hasUpdate":has,"error":""}));
                }
                Err(e) => out.push(serde_json::json!({"id":id,"latestVersion":cur,"hasUpdate":false,"error":e})),
            }
            continue;
        }
        let repo = meta.as_ref().and_then(|m| m["repo"].as_str()).unwrap_or("").to_string();
        if repo.is_empty() {
            out.push(serde_json::json!({"id":id,"latestVersion":cur,"hasUpdate":false,"error":"无仓库信息"}));
            continue;
        }
        let api = format!("https://api.github.com/repos/{}/releases/latest", repo);
        let mut latest: Option<String> = None;
        let mut err = String::new();
        // 先官方 API，失败再试镜像前缀
        let mut urls = vec![api.clone()];
        for (_, prefix) in MIRRORS.iter().skip(1) {
            urls.push(format!("{}{}", prefix, api));
        }
        for u in urls {
            match client.get(&u).header("Accept", "application/vnd.github+json").timeout(Duration::from_secs(10)).send().await {
                Ok(resp) if resp.status().is_success() => {
                    if let Ok(t) = resp.text().await {
                        let v: serde_json::Value = serde_json::from_str(&t).unwrap_or_default();
                        latest = v["tag_name"].as_str().map(|s| s.to_string());
                        if latest.is_some() {
                            break;
                        }
                    }
                }
                Ok(resp) => err = format!("HTTP {}", resp.status().as_u16()),
                Err(e) => err = e.to_string(),
            }
        }
        match latest {
            Some(tag) => {
                let has = compare_versions(&tag, &cur) > 0;
                out.push(serde_json::json!({"id":id,"latestVersion":tag,"hasUpdate":has,"error":""}));
            }
            None => out.push(serde_json::json!({"id":id,"latestVersion":cur,"hasUpdate":false,"error":format!("检查失败（{}），保留已验证版本", err)})),
        }
    }
    Ok(serde_json::Value::Array(out))
}

/* ---------------- 自更新（开源宝库本体） ---------------- */

const SELF_UPDATE_ID: &str = "__self_update__";

/// 检测安装模式：返回 (是否便携版, 安装目录)。
/// 判据：exe 同目录有 uninstall.exe（NSIS 安装版标志），或注册表卸载项
/// InstallLocation 与 exe 目录一致 → 安装版；否则便携版。非 Windows 一律便携。
fn detect_install_mode() -> (bool, PathBuf) {
    // 注册表查询较慢，结果缓存（运行期间安装模式不会变）
    static CACHE: std::sync::OnceLock<(bool, PathBuf)> = std::sync::OnceLock::new();
    CACHE.get_or_init(detect_install_mode_uncached).clone()
}

fn detect_install_mode_uncached() -> (bool, PathBuf) {
    let exe = std::env::current_exe().unwrap_or_default();
    let exe_dir = exe.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    #[cfg(windows)]
    {
        let has_uninstall = exe_dir.join("uninstall.exe").exists();
        let reg_loc = registry_install_location();
        let portable = core::is_portable_install(
            &exe_dir.display().to_string(),
            has_uninstall,
            reg_loc.as_deref(),
        );
        (portable, exe_dir)
    }
    #[cfg(not(windows))]
    {
        (true, exe_dir)
    }
}

/// 从注册表卸载项里找本应用的 InstallLocation（HKCU 优先，currentUser 安装）。
#[cfg(windows)]
fn registry_install_location() -> Option<String> {
    use std::os::windows::process::CommandExt;
    let script = "$roots=@('HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*',\
        'HKLM:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*'); \
        foreach($r in $roots){ Get-ItemProperty $r -ErrorAction SilentlyContinue | \
        Where-Object { $_.DisplayName -like '*开源宝库*' -or $_.DisplayName -like '*OpenVault*' } | \
        ForEach-Object { if($_.InstallLocation){ $_.InstallLocation } } }";
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", script])
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines().map(|l| l.trim()).find(|l| !l.is_empty()).map(|l| l.to_string())
}

/// 一条线路的元数据请求结果（UI 显示线路与失败原因用）。
#[derive(Clone)]
struct MetaAttempt { name: String, ok: bool, ms: Option<u64>, detail: String }

/// 最新 Release 元数据 + 来源线路/延迟/各线尝试/可信度。
/// trust: official（官方源）| cross-checked（镜像元数据已与官方交叉核对一致）
///        | mirror-unverified（镜像元数据未能与官方核对，校验值不可信）
///        | web（网页跳转构造，无 digest）
struct MetaFetch {
    release: core::SelfRelease,
    source: String,
    ms: Option<u64>,
    attempts: Vec<MetaAttempt>,
    trust: String,
}

/// 按自更新镜像设置决定参与线路：auto=全部竞速，official=仅官方源，
/// manual=仅所选线路（失败由 UI 提示一键切自动重试）。
fn update_lines(settings: &Settings) -> Vec<(&'static str, &'static str)> {
    match settings.update_mirror_mode.as_str() {
        "official" => vec![MIRRORS[0]],
        "manual" => MIRRORS.iter()
            .find(|(n, _)| *n == settings.update_mirror)
            .map(|m| vec![*m])
            .unwrap_or_else(|| vec![MIRRORS[0]]),
        _ => MIRRORS.to_vec(),
    }
}

async fn fetch_meta_one(
    client: reqwest::Client,
    name: &'static str,
    prefix: &'static str,
) -> (MetaAttempt, Option<core::SelfRelease>) {
    let api = format!("https://api.github.com/repos/{}/releases/latest", core::SELF_REPO);
    let url = format!("{}{}", prefix, api);
    let start = Instant::now();
    let fail = |detail: String| (MetaAttempt {
        name: name.into(), ok: false,
        ms: Some(start.elapsed().as_millis() as u64), detail,
    }, None);
    match client.get(&url)
        .header("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(12))
        .send().await
    {
        Ok(resp) if resp.status().is_success() => {
            match resp.text().await {
                Ok(t) => match serde_json::from_str::<serde_json::Value>(&t) {
                    Ok(v) => match parse_self_release(&v) {
                        Some(rel) => (MetaAttempt {
                            name: name.into(), ok: true,
                            ms: Some(start.elapsed().as_millis() as u64),
                            detail: "已连接".into(),
                        }, Some(rel)),
                        None => fail("Release 数据解析失败".into()),
                    },
                    Err(_) => fail("返回内容不是有效 JSON（镜像可能不支持 API）".into()),
                },
                Err(e) => fail(format!("读取响应失败：{}", e)),
            }
        }
        Ok(resp) => fail(format!("HTTP {}", resp.status().as_u16())),
        Err(e) => fail(if e.is_timeout() { "连接超时".into() } else { format!("连接失败：{}", e) }),
    }
}

/// 拉取最新 Release 元数据：按设置选线，auto 多线竞速先到先得、失败逐条记录；
/// 全部 API 失败再试网页 /releases/latest 跳转（同线路范围，无 digest）。
/// 镜像元数据带 digest 时与官方源交叉核对一次：一致才可信，
/// 不一致拒绝使用，核对不了标注 mirror-unverified（UI 显示未校验）。
async fn fetch_latest_release(
    client: &reqwest::Client,
    settings: &Settings,
) -> Result<MetaFetch, (String, Vec<MetaAttempt>)> {
    let lines = update_lines(settings);
    let mut attempts: Vec<MetaAttempt> = Vec::new();
    let mut found: Option<(String, Option<u64>, core::SelfRelease)> = None;
    if lines.len() == 1 {
        let (att, rel) = fetch_meta_one(client.clone(), lines[0].0, lines[0].1).await;
        if let Some(r) = rel { found = Some((att.name.clone(), att.ms, r)); }
        attempts.push(att);
    } else {
        // 多线竞速：先成功者胜出，其余取消；失败逐条记录原因
        let mut set = tokio::task::JoinSet::new();
        for (name, prefix) in &lines {
            set.spawn(fetch_meta_one(client.clone(), name, prefix));
        }
        while let Some(joined) = set.join_next().await {
            if let Ok((att, rel)) = joined {
                if let Some(r) = rel {
                    found = Some((att.name.clone(), att.ms, r));
                    attempts.push(att);
                    set.abort_all();
                    break;
                }
                attempts.push(att);
            }
        }
        // 未跑完的线路如实标注
        for (name, _) in &lines {
            if !attempts.iter().any(|a| a.name == *name) {
                attempts.push(MetaAttempt {
                    name: name.to_string(), ok: false, ms: None,
                    detail: if found.is_some() { "未完成（已有线路先返回）".into() } else { "未完成".into() },
                });
            }
        }
    }
    if let Some((source, ms, release)) = found {
        let trust = if source == "官方源" {
            "official".to_string()
        } else {
            // 与官方源交叉核对版本与资产 digest
            let (_, official) = fetch_meta_one(client.clone(), MIRRORS[0].0, MIRRORS[0].1).await;
            match official {
                Some(off) => {
                    let same = off.version == release.version
                        && off.assets.len() == release.assets.len()
                        && off.assets.iter().zip(release.assets.iter())
                            .all(|(a, b)| a.name == b.name && a.digest == b.digest && a.size == b.size);
                    if same {
                        "cross-checked".to_string()
                    } else {
                        return Err((
                            format!("镜像线路 {} 返回的更新信息与官方源不一致，已拒绝使用，请切换官方源或自动模式重试", source),
                            attempts,
                        ));
                    }
                }
                None => "mirror-unverified".to_string(),
            }
        };
        return Ok(MetaFetch { release, source, ms, attempts, trust });
    }
    // 备用：网页最新版跳转（同线路范围），只取 tag 构造资产（无 digest）
    let web = format!("https://github.com/{}/releases/latest", core::SELF_REPO);
    for (name, prefix) in &lines {
        let start = Instant::now();
        let url = format!("{}{}", prefix, web);
        if let Ok(resp) = client.get(&url).timeout(Duration::from_secs(12)).send().await {
            if let Some(tag) = tag_from_release_url(resp.url().as_str()) {
                if let Some(rel) = synthesize_release_from_tag(&tag) {
                    attempts.push(MetaAttempt {
                        name: name.to_string(), ok: true,
                        ms: Some(start.elapsed().as_millis() as u64),
                        detail: "网页跳转获取版本（无校验值）".into(),
                    });
                    return Ok(MetaFetch {
                        release: rel, source: name.to_string(),
                        ms: Some(start.elapsed().as_millis() as u64),
                        attempts, trust: "web".into(),
                    });
                }
            }
        }
    }
    let summary = attempts.iter()
        .map(|a| format!("{}：{}", a.name, a.detail))
        .collect::<Vec<_>>().join("；");
    Err((format!("所有更新线路均失败（{}）", summary), attempts))
}

fn attempts_json(attempts: &[MetaAttempt]) -> serde_json::Value {
    serde_json::Value::Array(attempts.iter().map(|a| serde_json::json!({
        "name": a.name, "ok": a.ok, "ms": a.ms, "detail": a.detail,
    })).collect())
}

fn self_update_json(
    decision: &core::UpdateDecision,
    release: Option<&core::SelfRelease>,
    portable: bool,
) -> serde_json::Value {
    self_update_json_meta(decision, release, portable, None, &[])
}

fn self_update_json_meta(
    decision: &core::UpdateDecision,
    release: Option<&core::SelfRelease>,
    portable: bool,
    meta: Option<&MetaFetch>,
    attempts: &[MetaAttempt],
) -> serde_json::Value {
    serde_json::json!({
        "status": decision.status.as_str(),
        "currentVersion": env!("CARGO_PKG_VERSION"),
        "latestVersion": decision.latest_version,
        "message": decision.message,
        "portable": portable,
        "notes": release.map(|r| notes_summary(&r.notes, 600)).unwrap_or_default(),
        "releaseUrl": release.map(|r| r.html_url.clone()).unwrap_or_default(),
        "metaSource": meta.map(|m| m.source.clone()).unwrap_or_default(),
        "metaMs": meta.and_then(|m| m.ms),
        "metaTrust": meta.map(|m| m.trust.clone()).unwrap_or_default(),
        "attempts": attempts_json(if attempts.is_empty() {
            meta.map(|m| m.attempts.as_slice()).unwrap_or(&[])
        } else { attempts }),
        "asset": decision.asset.as_ref().map(|a| serde_json::json!({
            "name": a.name,
            "size": a.size,
            "hasDigest": a.digest.as_deref().map(|d| d.starts_with("sha256:")).unwrap_or(false)
                && meta.map(|m| m.trust == "official" || m.trust == "cross-checked").unwrap_or(true),
        })),
    })
}

#[tauri::command]
async fn check_self_update(state: State<'_, Shared>) -> Result<serde_json::Value, String> {
    let (portable, _) = detect_install_mode();
    let settings = state.lock().unwrap().settings.clone();
    let client = http_client();
    match fetch_latest_release(&client, &settings).await {
        Ok(meta) => {
            let d = decide_update(env!("CARGO_PKG_VERSION"), portable, Some(&meta.release), None);
            Ok(self_update_json_meta(&d, Some(&meta.release), portable, Some(&meta), &[]))
        }
        Err((e, attempts)) => {
            let d = decide_update(env!("CARGO_PKG_VERSION"), portable, None, Some(&e));
            let mut v = self_update_json_meta(&d, None, portable, None, &attempts);
            v["updateMirrorMode"] = serde_json::json!(settings.update_mirror_mode);
            Ok(v)
        }
    }
}

#[tauri::command]
fn cancel_self_update(state: State<Shared>) {
    let s = state.lock().unwrap();
    if let Some(c) = s.cancels.get(SELF_UPDATE_ID) {
        c.store(true, Ordering::SeqCst);
    }
}

/// 下载并应用自更新。安装版：镜像下载 setup.exe → 校验 → 静默覆盖安装 →
/// 辅助脚本等安装器退出后自动重启新版，本应用退出。便携版：下载 zip 后
/// 返回路径与手动替换步骤，不假装已覆盖。
#[tauri::command]
async fn download_self_update(app: AppHandle, state: State<'_, Shared>) -> Result<serde_json::Value, String> {
    let (settings, data_dir, cancel) = {
        let mut s = state.lock().unwrap();
        if s.cancels.contains_key(SELF_UPDATE_ID) {
            return Ok(serde_json::json!({"status":"busy","message":"已有更新任务进行中"}));
        }
        let cancel = Arc::new(AtomicBool::new(false));
        s.cancels.insert(SELF_UPDATE_ID.to_string(), cancel.clone());
        (s.settings.clone(), s.data_dir.clone(), cancel)
    };
    let result = download_self_update_inner(&app, &settings, &data_dir, cancel).await;
    state.lock().unwrap().cancels.remove(SELF_UPDATE_ID);
    Ok(result)
}

async fn download_self_update_inner(
    app: &AppHandle,
    settings: &Settings,
    data_dir: &Path,
    cancel: Arc<AtomicBool>,
) -> serde_json::Value {
    let (portable, install_dir) = detect_install_mode();
    let client = http_client();
    emit_progress_event(app, "self-update-progress", SELF_UPDATE_ID, "检查更新", 0.0, 0, 0, 0, "正在获取最新版本信息…");
    let meta = match fetch_latest_release(&client, settings).await {
        Ok(m) => m,
        Err((e, attempts)) => {
            let d = decide_update(env!("CARGO_PKG_VERSION"), portable, None, Some(&e));
            let mut v = self_update_json_meta(&d, None, portable, None, &attempts);
            v["updateMirrorMode"] = serde_json::json!(settings.update_mirror_mode);
            return v;
        }
    };
    let release = meta.release.clone();
    // 校验值可信度：官方源或已交叉核对才用 digest 校验（见下方 digest_for_verify）；
    // 镜像元数据未核对时 digest 不可信，按未校验处理（仅核对大小并如实标注）。
    let decision = decide_update(env!("CARGO_PKG_VERSION"), portable, Some(&release), None);
    if decision.status != UpdateStatus::UpdateAvailable {
        return self_update_json_meta(&decision, Some(&release), portable, Some(&meta), &[]);
    }
    let asset = decision.asset.clone().unwrap();
    let dl_dir = data_dir.join("updates");
    if let Err(e) = std::fs::create_dir_all(&dl_dir) {
        return serde_json::json!({"status":"error","message":format!("创建更新目录失败: {}", e)});
    }
    let pkg = dl_dir.join(&asset.name);
    // 已下载且校验通过则复用，避免重复下载
    let reuse = (meta.trust == "official" || meta.trust == "cross-checked") && pkg.exists()
        && matches!(
            verify_download(
                asset.digest.as_deref(),
                &sha256_file(&pkg).unwrap_or_default(),
                asset.size,
                std::fs::metadata(&pkg).map(|m| m.len()).unwrap_or(0),
            ),
            VerifyOutcome::Verified
        );
    // 更新包下载走自更新镜像设置：auto 多线测速切换+官方兜底；
    // official/manual 严格只走所选线路，失败由 UI 提示一键切自动重试。
    let (eff_settings, strict) = {
        let mut eff = settings.clone();
        match settings.update_mirror_mode.as_str() {
            "official" => { eff.mirror_mode = "manual".into(); eff.mirror = "官方源".into(); (eff, true) }
            "manual" => { eff.mirror_mode = "manual".into(); eff.mirror = settings.update_mirror.clone(); (eff, true) }
            _ => { eff.mirror_mode = "auto".into(); (eff, false) }
        }
    };
    if !reuse {
        if let Err(e) = download_with_fallback_event_ex(
            app, "self-update-progress", SELF_UPDATE_ID, &eff_settings, &asset.url, asset.size, &pkg, cancel, strict,
        )
        .await
        {
            let status = if e == "已取消" { "cancelled" } else { "network-error" };
            return serde_json::json!({
                "status": status,
                "currentVersion": env!("CARGO_PKG_VERSION"),
                "latestVersion": release.version,
                "portable": portable,
                "message": if e == "已取消" { "已取消更新".to_string() } else { format!("下载更新失败：{}", e) },
                "metaSource": meta.source,
                "metaTrust": meta.trust,
                "updateMirrorMode": settings.update_mirror_mode,
            });
        }
    }
    emit_progress_event(app, "self-update-progress", SELF_UPDATE_ID, "校验中", 100.0, asset.size, asset.size, 0, "正在校验更新包…");
    let actual_size = std::fs::metadata(&pkg).map(|m| m.len()).unwrap_or(0);
    let actual_sha = sha256_file(&pkg).unwrap_or_default();
    let digest_for_verify = if meta.trust == "official" || meta.trust == "cross-checked" {
        asset.digest.as_deref()
    } else { None };
    let verified = match verify_download(digest_for_verify, &actual_sha, asset.size, actual_size) {
        VerifyOutcome::Verified => true,
        VerifyOutcome::UnverifiedSizeOk => false,
        VerifyOutcome::Failed(msg) => {
            let _ = std::fs::remove_file(&pkg);
            emit_progress_event(app, "self-update-progress", SELF_UPDATE_ID, "失败", 0.0, 0, asset.size, 0, &msg);
            return serde_json::json!({
                "status": UpdateStatus::VerifyFailed.as_str(),
                "currentVersion": env!("CARGO_PKG_VERSION"),
                "latestVersion": release.version,
                "portable": portable,
                "message": msg,
            });
        }
    };
    let verify_note = if verified {
        "SHA256 校验通过".to_string()
    } else if meta.trust == "mirror-unverified" {
        format!("未校验（更新信息来自镜像线路 {}，未能与官方源交叉核对校验值，仅核对了文件大小）", meta.source)
    } else {
        "未校验（Release 未提供校验值，仅核对了文件大小）".to_string()
    };

    if portable {
        emit_progress_event(app, "self-update-progress", SELF_UPDATE_ID, "完成", 100.0, actual_size, actual_size, 0, "便携版更新包已下载");
        return serde_json::json!({
            "status": "portable-downloaded",
            "currentVersion": env!("CARGO_PKG_VERSION"),
            "latestVersion": release.version,
            "portable": true,
            "verified": verified,
            "path": pkg.display().to_string(),
            "dir": dl_dir.display().to_string(),
            "message": format!(
                "新版便携包已下载（{}）。你当前运行的是便携版，无法自动覆盖：请退出本应用，解压 {}，用其中的新版程序替换当前程序后再打开；或改用安装版以便今后一键更新。",
                verify_note, asset.name
            ),
        });
    }

    // 安装版：静默覆盖安装 + 等安装器退出后自动重启新版
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let exe_name = std::env::current_exe()
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
            .unwrap_or_else(|| "open-source-store.exe".to_string());
        let new_exe = install_dir.join(&exe_name);
        let args = silent_install_args(&install_dir.display().to_string());
        emit_progress_event(app, "self-update-progress", SELF_UPDATE_ID, "安装中", 100.0, actual_size, actual_size, 0, "正在启动安装器，应用即将退出…");
        match std::process::Command::new(&pkg).args(&args).spawn() {
            Ok(child) => {
                let script = restart_helper_script(child.id(), &new_exe.display().to_string());
                let _ = std::process::Command::new("powershell")
                    .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
                    .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
                    .spawn();
                // 给前端留出显示提示的时间，随后退出让安装器覆盖文件
                let app2 = app.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(Duration::from_millis(1500)).await;
                    app2.exit(0);
                });
                serde_json::json!({
                    "status": "installing",
                    "currentVersion": env!("CARGO_PKG_VERSION"),
                    "latestVersion": release.version,
                    "portable": false,
                    "verified": verified,
                    "message": format!(
                        "更新包{}，正在静默覆盖安装到原目录，应用即将退出；安装完成后会自动重新打开新版，如未自动打开请手动启动。",
                        verify_note
                    ),
                })
            }
            Err(e) => serde_json::json!({
                "status": "error",
                "currentVersion": env!("CARGO_PKG_VERSION"),
                "latestVersion": release.version,
                "portable": false,
                "verified": verified,
                "message": format!("启动安装器失败：{}。更新包已保留在 {}，可手动运行安装。", e, pkg.display()),
            }),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = install_dir;
        serde_json::json!({
            "status": "portable-downloaded",
            "currentVersion": env!("CARGO_PKG_VERSION"),
            "latestVersion": release.version,
            "portable": true,
            "verified": verified,
            "path": pkg.display().to_string(),
            "dir": dl_dir.display().to_string(),
            "message": format!("更新包已下载（{}）：{}", verify_note, pkg.display()),
        })
    }
}


pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .on_window_event(|window, event| {
            // 关窗口最小化到托盘（设置可关）
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let tray = window.state::<Shared>().lock().map(|s| s.settings.tray_minimize).unwrap_or(false);
                if tray {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .setup(|app| {
            let data_dir = app.path().app_data_dir().unwrap_or_else(|_| PathBuf::from("."));
            let _ = std::fs::create_dir_all(&data_dir);
            let persist = load_persist(&data_dir);
            // 启动加载上次热更新缓存目录（校验通过且不旧于内置才启用）
            if let Ok(bytes) = std::fs::read(data_dir.join("catalog-remote.json")) {
                if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                    let remote_ver = v["version"].as_u64().unwrap_or(0);
                    let builtin_ver = builtin_catalog()["version"].as_u64().unwrap_or(0);
                    if remote_ver >= builtin_ver {
                        let _ = apply_remote_catalog(v);
                    }
                }
            }
            // 系统托盘：显示主窗口 / 退出
            {
                use tauri::menu::{Menu, MenuItem};
                use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
                let show = MenuItem::with_id(app, "show", "显示开源宝库", true, None::<&str>)?;
                let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
                let menu = Menu::with_items(app, &[&show, &quit])?;
                let icon = app.default_window_icon().cloned();
                let mut builder = TrayIconBuilder::new()
                    .menu(&menu)
                    .tooltip("开源宝库")
                    .on_menu_event(|app, event| match event.id.as_ref() {
                        "show" => {
                            if let Some(w) = app.get_webview_window("main") {
                                let _ = w.show();
                                let _ = w.set_focus();
                            }
                        }
                        "quit" => app.exit(0),
                        _ => {}
                    })
                    .on_tray_icon_event(|tray, event| {
                        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                            if let Some(w) = tray.app_handle().get_webview_window("main") {
                                let _ = w.show();
                                let _ = w.set_focus();
                            }
                        }
                    });
                if let Some(icon) = icon {
                    builder = builder.icon(icon);
                }
                let _ = builder.build(app);
            }
            let settings0 = persist.settings.unwrap_or_else(default_settings);
            set_proxy(&settings0.proxy);
            set_custom_apps(persist.custom_apps.clone());
            app.manage(Mutex::new(AppState {
                settings: settings0,
                installed: persist.installed,
                custom_apps: persist.custom_apps,
                cancels: HashMap::new(),
                data_dir,
            }));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_catalog,
            get_state,
            save_settings,
            pick_directory,
            speed_test,
            install_app,
            cancel_install,
            uninstall_app,
            remove_installed_record_cmd,
            open_system_uninstall,
            open_path,
            launch_app,
            check_updates,
            check_self_update,
            download_self_update,
            cancel_self_update,
            refresh_catalog,
            check_dead_links,
            parse_import_list,
            notify_updates,
            resolve_repo,
            preflight_install,
            install_prev
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
