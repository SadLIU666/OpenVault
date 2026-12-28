mod core;

use core::{compare_versions, mirror_url, safe_zip_entry, split_args, MIRRORS};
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
    mirror_mode: String, // auto | manual
    mirror: String,      // 线路名，manual 时有效
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct InstalledApp {
    version: String,
    dir: String,
    exe_path: String,
    installed_at: String,
    install_type: String,
}

#[derive(Default, Serialize, Deserialize)]
struct Persist {
    settings: Option<Settings>,
    installed: HashMap<String, InstalledApp>,
}

struct AppState {
    settings: Settings,
    installed: HashMap<String, InstalledApp>,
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
    Settings { default_dir: dir, mirror_mode: "auto".into(), mirror: String::new() }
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
    };
    let _ = std::fs::create_dir_all(&state.data_dir);
    if let Ok(s) = serde_json::to_string_pretty(&p) {
        let _ = std::fs::write(state.data_dir.join("state.json"), s);
    }
}

fn catalog() -> serde_json::Value {
    serde_json::from_str(CATALOG_JSON).unwrap_or_else(|_| serde_json::json!({"version":1,"apps":[]}))
}

fn find_app(id: &str) -> Option<serde_json::Value> {
    catalog()["apps"].as_array()?.iter().find(|a| a["id"] == id).cloned()
}

#[tauri::command]
fn get_catalog() -> serde_json::Value {
    catalog()
}

#[tauri::command]
fn get_state(state: State<Shared>) -> serde_json::Value {
    let s = state.lock().unwrap();
    serde_json::json!({
        "settings": s.settings,
        "installed": s.installed,
        "mirrors": MIRRORS.iter().map(|(n,p)| serde_json::json!({"name":n,"prefix":p})).collect::<Vec<_>>()
    })
}

#[tauri::command]
fn save_settings(state: State<Shared>, settings: Settings) -> serde_json::Value {
    let mut s = state.lock().unwrap();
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
    reqwest::Client::builder()
        .user_agent("OpenVault/0.1")
        .connect_timeout(Duration::from_secs(10))
        .build()
        .unwrap_or_default()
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
    for (name, prefix) in MIRRORS {
        let ms = probe(&client, prefix).await;
        results.push(serde_json::json!({"name": name, "prefix": prefix, "ms": ms, "ok": ms.is_some()}));
    }
    serde_json::Value::Array(results)
}

/// 按设置生成候选下载地址顺序：手动选线优先，其余按测速排序，官方源兜底。
async fn candidate_urls(client: &reqwest::Client, settings: &Settings, original: &str) -> Vec<(String, String)> {
    let mut order: Vec<(&str, &str)> = Vec::new();
    if settings.mirror_mode == "manual" {
        if let Some(m) = MIRRORS.iter().find(|(n, _)| *n == settings.mirror) {
            order.push(*m);
        }
    }
    // 测速其余线路
    let mut scored: Vec<(u64, &str, &str)> = Vec::new();
    for (name, prefix) in MIRRORS {
        if order.iter().any(|(n, _)| n == name) {
            continue;
        }
        if let Some(ms) = probe(client, prefix).await {
            scored.push((ms, name, prefix));
        }
    }
    scored.sort_by_key(|(ms, _, _)| *ms);
    for (_, name, prefix) in scored {
        order.push((name, prefix));
    }
    // 测速失败的线路也排在后面尝试，最后官方源兜底
    for m in MIRRORS {
        if !order.iter().any(|(n, _)| *n == m.0) {
            order.push(*m);
        }
    }
    order
        .iter()
        .filter_map(|(name, prefix)| mirror_url(prefix, original).map(|u| (name.to_string(), u)))
        .collect()
}

fn emit_progress(app: &AppHandle, id: &str, phase: &str, percent: f64, downloaded: u64, total: u64, speed: u64, message: &str) {
    let _ = app.emit(
        "install-progress",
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
    let client = http_client();
    emit_progress(app, id, "测速选线", 0.0, 0, total_expected, 0, "正在测速选择镜像线路…");
    let candidates = candidate_urls(&client, settings, original_url).await;
    let part = dest.with_extension("part");
    let mut last_err = String::new();
    for (line_name, url) in candidates {
        if cancel.load(Ordering::SeqCst) {
            return Err("已取消".into());
        }
        match download_one(app, id, &client, &url, total_expected, &part, cancel.clone(), &line_name).await {
            Ok(()) => {
                std::fs::rename(&part, dest).map_err(|e| e.to_string())?;
                return Ok(line_name);
            }
            Err(e) => {
                if e == "已取消" {
                    return Err(e);
                }
                last_err = format!("{}: {}", line_name, e);
                emit_progress(app, id, "下载中", 0.0, 0, total_expected, 0, &format!("线路 {} 失败，切换下一条…", line_name));
            }
        }
    }
    Err(format!("所有线路下载失败（{}）", last_err))
}

async fn download_one(
    app: &AppHandle,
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
            emit_progress(app, id, "下载中", percent.min(100.0), downloaded, total, speed, &format!("经 {} 下载中", line_name));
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
        name.replace('\'', ""),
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
        Ok(installed) => {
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
    let url = asset["url"].as_str().ok_or("资产地址缺失")?;
    let asset_name = asset["name"].as_str().unwrap_or("package.bin");
    let size = asset["size"].as_u64().unwrap_or(0);
    let expect_sha = asset["sha256"].as_str().unwrap_or("").to_ascii_lowercase();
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
                version: meta["version"].as_str().unwrap_or("").into(),
                dir: dir.into(),
                exe_path: find_exe(&target_dir, &exe_name).map(|p| p.display().to_string()).unwrap_or_default(),
                installed_at: now_string(),
                install_type,
            });
        }
    }

    let mut exe_path = find_exe(&target_dir, &exe_name);
    if exe_path.is_none() {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            exe_path = find_exe(&PathBuf::from(local), &exe_name);
        }
    }
    if let Some(exe) = &exe_path {
        create_shortcut(exe, meta["name"].as_str().unwrap_or(id));
    }
    Ok(InstalledApp {
        version: meta["version"].as_str().unwrap_or("").into(),
        dir: dir.into(),
        exe_path: exe_path.map(|p| p.display().to_string()).unwrap_or_default(),
        installed_at: now_string(),
        install_type,
    })
}

#[tauri::command]
fn cancel_install(state: State<Shared>, id: String) {
    let s = state.lock().unwrap();
    if let Some(c) = s.cancels.get(&id) {
        c.store(true, Ordering::SeqCst);
    }
}

#[tauri::command]
fn uninstall_app(state: State<Shared>, id: String) -> serde_json::Value {
    let mut s = state.lock().unwrap();
    let rec = match s.installed.remove(&id) {
        Some(r) => r,
        None => return serde_json::json!({"ok": false, "message": "未找到已安装记录"}),
    };
    save_persist(&s);
    drop(s);
    let dir = PathBuf::from(&rec.dir);
    let mut message = "已卸载".to_string();
    if rec.install_type == "exe-silent" || rec.install_type == "msi-silent" || rec.install_type == "wizard" {
        // 尝试运行目录内的卸载程序
        let mut ran = false;
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                if name.starts_with("unins") && name.ends_with(".exe") {
                    let _ = std::process::Command::new(e.path()).args(["/VERYSILENT", "/SUPPRESSMSGBOXES"]).status();
                    ran = true;
                    break;
                }
                if name.contains("uninstall") && name.ends_with(".exe") {
                    let _ = std::process::Command::new(e.path()).arg("/S").status();
                    ran = true;
                    break;
                }
            }
        }
        if !ran {
            message = "已移除记录；未找到卸载程序，请在 Windows 设置中卸载或手动删除目录".into();
        }
    }
    // 便携版或卸载后残留：删除目录（仅当目录在记录路径内）
    if dir.exists() && (rec.install_type.starts_with("portable") || message == "已卸载") {
        let _ = std::fs::remove_dir_all(&dir);
    }
    // 删除桌面快捷方式
    #[cfg(windows)]
    {
        if let Some(meta) = find_app(&id) {
            if let Some(name) = meta["name"].as_str() {
                if let Ok(home) = std::env::var("USERPROFILE") {
                    let _ = std::fs::remove_file(PathBuf::from(home).join("Desktop").join(format!("{}.lnk", name)));
                }
            }
        }
    }
    serde_json::json!({"ok": true, "message": message})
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

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir().unwrap_or_else(|_| PathBuf::from("."));
            let _ = std::fs::create_dir_all(&data_dir);
            let persist = load_persist(&data_dir);
            app.manage(Mutex::new(AppState {
                settings: persist.settings.unwrap_or_else(default_settings),
                installed: persist.installed,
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
            open_path,
            launch_app,
            check_updates
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
