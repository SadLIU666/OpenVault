//! 纯逻辑模块：不依赖 Tauri，可用 rustc --test 独立测试。

/// 内置镜像线路（名称, 前缀）。前缀为空表示官方源。
/// 镜像域名可能变化，设置页可手动选线；自动模式测速选最快，失败逐条切换。
pub const MIRRORS: &[(&str, &str)] = &[
    ("官方源", ""),
    ("gh-proxy", "https://gh-proxy.com/"),
    ("ghfast", "https://ghfast.top/"),
    ("ghproxy-mirror", "https://mirror.ghproxy.com/"),
    ("ghproxy.net", "https://ghproxy.net/"),
    ("gh.llkk", "https://gh.llkk.cc/"),
];

/// 拼接镜像下载地址。只允许 https 的 github.com 原始地址。
pub fn mirror_url(prefix: &str, original: &str) -> Option<String> {
    if !original.starts_with("https://github.com/") {
        return None;
    }
    if prefix.is_empty() {
        return Some(original.to_string());
    }
    if !prefix.starts_with("https://") {
        return None;
    }
    Some(format!("{}{}", prefix, original))
}

/// 把静默参数模板切成参数数组，支持双引号包裹，替换 {dir} 与 {pkg}。
/// 例：/VERYSILENT /DIR="{dir}" -> ["/VERYSILENT", "/DIR=C:\\Apps\\X"]
/// NSIS 的 /D={dir} 必须不带引号且为最后一个参数，模板里写 /D={dir} 即可。
pub fn split_args(template: &str, dir: &str, pkg: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut has = false;
    for ch in template.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                has = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if has || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                    has = false;
                }
            }
            c => {
                cur.push(c);
                has = true;
            }
        }
    }
    if has || !cur.is_empty() {
        out.push(cur);
    }
    out.into_iter()
        .map(|a| a.replace("{dir}", dir).replace("{pkg}", pkg))
        .collect()
}

/// zip 条目路径安全检查：拒绝绝对路径与 .. 穿越，返回规范化相对路径（正斜杠）。
pub fn safe_zip_entry(name: &str) -> Option<String> {
    let n = name.replace('\\', "/");
    if n.starts_with('/') || n.contains(':') {
        return None;
    }
    let mut parts: Vec<&str> = Vec::new();
    for p in n.split('/') {
        match p {
            "" | "." => continue,
            ".." => return None,
            _ => parts.push(p),
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(parts.join("/"))
}

/// 版本号规范化比较：去掉 v 前缀，按数字段比较。返回 -1/0/1（a<b / a==b / a>b）。
pub fn compare_versions(a: &str, b: &str) -> i32 {
    fn nums(v: &str) -> Vec<u64> {
        v.trim()
            .trim_start_matches(['v', 'V'])
            .split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty())
            .map(|s| s.parse::<u64>().unwrap_or(0))
            .collect()
    }
    let (na, nb) = (nums(a), nums(b));
    for i in 0..na.len().max(nb.len()) {
        let x = na.get(i).copied().unwrap_or(0);
        let y = nb.get(i).copied().unwrap_or(0);
        if x != y {
            return if x < y { -1 } else { 1 };
        }
    }
    0
}

/// 从资产文件名猜测是否为 Windows x64 包（目录校验与更新匹配的辅助判断）。
pub fn looks_like_windows_x64(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    if !(n.ends_with(".exe") || n.ends_with(".msi") || n.ends_with(".zip") || n.ends_with(".7z")) {
        return false;
    }
    for bad in ["arm64", "aarch64", "linux", "macos", "darwin", ".dmg", "android", ".apk", "win32", "x86_32", "i386", "ia32"] {
        if n.contains(bad) {
            return false;
        }
    }
    true
}



/* ---------------- 官网直链通道（v0.6.1 小通道：Firefox + VLC） ----------------
   官网源与 GitHub 源并存：catalog 条目 sourceType="official" 时，
   下载只走官网域名白名单直连，不经 GitHub 镜像；安装前探测官网
   最新版并取官方公布的 SHA256，校验失败拒绝执行。 */

/// 官网直链允许的初始域名（重定向到官网镜像网络由哈希校验兜底）。
pub const OFFICIAL_HOSTS: &[&str] = &[
    "download.mozilla.org",
    "ftp.mozilla.org",
    "download-installer.cdn.mozilla.net",
    "product-details.mozilla.org",
    "get.videolan.org",
    "download.videolan.org",
    "www.videolan.org",
    // v0.7.0 官网 6 款
    "download.blender.org",
    "www.blender.org",
    "mirrors.ocf.berkeley.edu",
    "download.gimp.org",
    "www.gimp.org",
    "download.documentfoundation.org",
    "www.libreoffice.org",
    "download.kde.org",
    "krita.org",
    "media.inkscape.org",
    "inkscape.org",
    "dl.dolphin-emu.org",
    "dolphin-emu.org",
];

pub fn is_allowed_official_url(url: &str) -> bool {
    let rest = match url.strip_prefix("https://") {
        Some(r) => r,
        None => return false,
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    OFFICIAL_HOSTS.contains(&host)
}

/// 从 Mozilla product-details JSON 取 LATEST_FIREFOX_VERSION。
pub fn parse_firefox_latest_version(json_text: &str) -> Option<String> {
    let key = "\"LATEST_FIREFOX_VERSION\"";
    let pos = json_text.find(key)? + key.len();
    let rest = &json_text[pos..];
    let start = rest.find('"')? + 1;
    let end = rest[start..].find('"')? + start;
    let v = rest[start..end].trim().to_string();
    if v.is_empty() { None } else { Some(v) }
}

/// 从 VideoLAN 下载页 HTML 取最高 vlc-X.Y.Z 版本号。
pub fn parse_vlc_latest_version(html: &str) -> Option<String> {
    let mut best: Option<String> = None;
    let bytes = html.as_bytes();
    let mut i = 0;
    while i + 4 < bytes.len() {
        if &html[i..i + 4] == "vlc-" {
            let mut j = i + 4;
            while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == b'.') {
                j += 1;
            }
            let v = html[i + 4..j].trim_end_matches('.').to_string();
            if v.matches('.').count() >= 2
                && best.as_ref().map(|b| compare_versions(&v, b) > 0).unwrap_or(true)
            {
                best = Some(v);
            }
            i = j;
        } else {
            i += 1;
        }
    }
    best
}

/// 从 Mozilla SHA256SUMS 文本取指定相对路径的哈希。
pub fn parse_sha256sums(text: &str, rel_path: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if let Some((hash, path)) = line.split_once(char::is_whitespace) {
            let path = path.trim().trim_start_matches('*');
            if path == rel_path && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
                return Some(hash.to_ascii_lowercase());
            }
        }
    }
    None
}

/// 从 .sha256 旁文件取哈希（形如 "<hash>  <filename>"）。
pub fn parse_sha256_sidecar(text: &str) -> Option<String> {
    let hash = text.split_whitespace().next()?;
    if hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(hash.to_ascii_lowercase())
    } else {
        None
    }
}


/// 从 HTML 中取 marker 后最高版本号（如 href="5.3.5/"、Blender5.3/）。
pub fn parse_highest_version(html: &str, marker: &str) -> Option<String> {
    let mut best: Option<String> = None;
    let mut rest = html;
    while let Some(pos) = rest.find(marker) {
        let after = &rest[pos + marker.len()..];
        let v: String = after.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
        let v = v.trim_end_matches('.').to_string();
        if v.contains('.') && v.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)
            && best.as_ref().map(|b| compare_versions(&v, b) > 0).unwrap_or(true) {
            best = Some(v);
        }
        rest = after;
    }
    best
}

/// GIMP 目录页 0.0_LATEST-IS-3.2.8 标记。
pub fn parse_gimp_latest_version(html: &str) -> Option<String> {
    parse_highest_version(html, "LATEST-IS-")
}

/// LibreOffice stable 目录版本子目录（href="26.8.4/"）。
pub fn parse_libreoffice_latest_version(html: &str) -> Option<String> {
    parse_highest_version(html, "href=\"")
        .filter(|v| v.matches('.').count() >= 2)
}

/// 从 mirrorlist 页面取官方 SHA256（64 位十六进制）。
pub fn parse_mirrorlist_sha256(html: &str) -> Option<String> {
    let bytes = html.as_bytes();
    let mut i = 0;
    while i + 64 <= bytes.len() {
        let w = &html[i..i + 64];
        if w.chars().all(|c| c.is_ascii_hexdigit())
            && (i == 0 || !bytes[i - 1].is_ascii_hexdigit())
            && (i + 64 == bytes.len() || !bytes[i + 64].is_ascii_hexdigit()) {
            return Some(w.to_ascii_lowercase());
        }
        i += 1;
    }
    None
}

/* ---------------- 目录热更新 / 镜像线路远程更新（v0.7.0） ---------------- */

/// 远程 catalog 校验：结构、数量、资产 URL 白名单、镜像表清洗。
/// 返回清洗后的镜像线路（名称, 前缀）；catalog 本体由调用方保存。
pub fn validate_remote_catalog(v: &serde_json::Value) -> Result<Vec<(String, String)>, String> {
    let apps = v["apps"].as_array().ok_or("远程目录缺少 apps 数组")?;
    if apps.len() < 100 {
        return Err(format!("远程目录只有 {} 款，疑似异常，已拒绝", apps.len()));
    }
    if v["version"].as_u64().unwrap_or(0) == 0 {
        return Err("远程目录缺少 version".into());
    }
    let mut seen = std::collections::HashSet::new();
    for a in apps {
        let id = a["id"].as_str().ok_or("远程目录条目缺 id")?;
        if !seen.insert(id.to_string()) {
            return Err(format!("远程目录 id 重复: {}", id));
        }
        let url = a["asset"]["url"].as_str().ok_or("远程目录条目缺 asset.url")?;
        let ok = url.starts_with("https://github.com/") || is_allowed_official_url(url);
        if !ok {
            return Err(format!("远程目录条目 {} 资产域名不在白名单", id));
        }
        let sha = a["asset"]["sha256"].as_str().unwrap_or("");
        if sha.len() != 64 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("远程目录条目 {} sha256 非法", id));
        }
    }
    // 镜像线路表：随 catalog 下发，只接受 https 前缀，官方源固定第一条
    let mut mirrors: Vec<(String, String)> = vec![("官方源".into(), String::new())];
    if let Some(list) = v["mirrors"].as_array() {
        for m in list {
            let name = m["name"].as_str().unwrap_or("").trim();
            let prefix = m["prefix"].as_str().unwrap_or("").trim();
            if name.is_empty() || name == "官方源" || mirrors.iter().any(|(n, _)| n == name) {
                continue;
            }
            if prefix.starts_with("https://") && prefix.ends_with('/') && !prefix.contains(char::is_whitespace) {
                mirrors.push((name.to_string(), prefix.to_string()));
            }
        }
    }
    if mirrors.len() < 2 {
        // 远程表异常时回退内置表，不让用户只剩官方源
        return Ok(MIRRORS.iter().map(|(n, p)| (n.to_string(), p.to_string())).collect());
    }
    Ok(mirrors)
}

/// 导出清单解析（收藏+已装）：返回 (收藏 id, 已装 id)。
pub fn parse_export_list(v: &serde_json::Value) -> Result<(Vec<String>, Vec<String>), String> {
    if v["app"].as_str() != Some("OpenVault") {
        return Err("不是开源宝库导出的清单文件".into());
    }
    let ids = |key: &str| -> Vec<String> {
        v[key].as_array().map(|a| a.iter()
            .filter_map(|x| x.as_str().or_else(|| x["id"].as_str()).map(|s| s.to_string()))
            .collect()).unwrap_or_default()
    };
    Ok((ids("favorites"), ids("installed")))
}

/* ---------------- 自更新（开源宝库本体）纯逻辑 ---------------- */

/// 自更新只允许的仓库与资产命名模式。
pub const SELF_REPO: &str = "SadLIU666/OpenVault";

#[derive(Clone, Debug, PartialEq)]
pub struct SelfAsset {
    pub name: String,
    pub url: String,
    pub size: u64,
    /// Release 资产 digest，形如 "sha256:abc…"，取不到为 None。
    pub digest: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SelfRelease {
    pub tag: String,
    pub version: String, // 去掉 v 前缀
    pub name: String,
    pub notes: String,
    pub html_url: String,
    pub assets: Vec<SelfAsset>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateStatus {
    UpToDate,
    UpdateAvailable,
    NetworkError,
    VerifyFailed,
    AssetMissing,
}

impl UpdateStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            UpdateStatus::UpToDate => "up-to-date",
            UpdateStatus::UpdateAvailable => "update-available",
            UpdateStatus::NetworkError => "network-error",
            UpdateStatus::VerifyFailed => "verify-failed",
            UpdateStatus::AssetMissing => "asset-missing",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateDecision {
    pub status: UpdateStatus,
    pub latest_version: String,
    pub asset: Option<SelfAsset>,
    pub message: String,
}

/// 版本号规范化：去空白与 v/V 前缀，只保留数字与点。
pub fn normalize_version(v: &str) -> String {
    v.trim().trim_start_matches(['v', 'V']).trim().to_string()
}

/// 资产名是否符合自更新命名模式（版本段须与目标版本一致）。
pub fn is_self_asset_name(name: &str, version: &str, portable: bool) -> bool {
    let expect = if portable {
        format!("OpenVault_{}_portable.zip", version)
    } else {
        format!("OpenVault_{}_x64-setup.exe", version)
    };
    name == expect
}

/// 下载地址白名单：必须是 SadLIU666/OpenVault 的 Release 资产直链，
/// 且文件名与版本、模式一致。镜像前缀在下载引擎里另行拼接，不经过这里。
pub fn is_allowed_self_url(url: &str, tag: &str, version: &str, portable: bool) -> bool {
    let prefix = format!(
        "https://github.com/{}/releases/download/{}/",
        SELF_REPO, tag
    );
    match url.strip_prefix(&prefix) {
        Some(file) => !file.contains('/') && is_self_asset_name(file, version, portable),
        None => false,
    }
}

/// 从 Release 里按模式（安装版 setup.exe / 便携版 portable.zip）选资产并校验白名单。
pub fn select_self_asset(release: &SelfRelease, portable: bool) -> Option<SelfAsset> {
    release
        .assets
        .iter()
        .find(|a| {
            is_self_asset_name(&a.name, &release.version, portable)
                && is_allowed_self_url(&a.url, &release.tag, &release.version, portable)
        })
        .cloned()
}

/// 更新状态机（纯逻辑）：网络失败不假装已是最新；有新版但资产缺失单独报。
pub fn decide_update(
    current_version: &str,
    portable: bool,
    release: Option<&SelfRelease>,
    network_error: Option<&str>,
) -> UpdateDecision {
    let release = match release {
        Some(r) => r,
        None => {
            return UpdateDecision {
                status: UpdateStatus::NetworkError,
                latest_version: String::new(),
                asset: None,
                message: format!(
                    "检查更新失败：{}。无法确认是否为最新版本，请稍后重试。",
                    network_error.unwrap_or("网络不可用")
                ),
            }
        }
    };
    if compare_versions(&release.version, current_version) <= 0 {
        return UpdateDecision {
            status: UpdateStatus::UpToDate,
            latest_version: release.version.clone(),
            asset: None,
            message: "已是最新版本".to_string(),
        };
    }
    match select_self_asset(release, portable) {
        Some(asset) => UpdateDecision {
            status: UpdateStatus::UpdateAvailable,
            latest_version: release.version.clone(),
            asset: Some(asset),
            message: format!("发现新版本 v{}", release.version),
        },
        None => UpdateDecision {
            status: UpdateStatus::AssetMissing,
            latest_version: release.version.clone(),
            asset: None,
            message: format!(
                "发现新版本 v{}，但 Release 中缺少{}，无法自动更新，请到 GitHub 发布页手动下载。",
                release.version,
                if portable { "便携版压缩包" } else { "安装包" }
            ),
        },
    }
}

/// 解析 GitHub Release API 的 JSON（serde_json::Value）为 SelfRelease。
pub fn parse_self_release(v: &serde_json::Value) -> Option<SelfRelease> {
    let tag = v["tag_name"].as_str()?.to_string();
    let version = normalize_version(&tag);
    if version.is_empty() || !version.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
        return None;
    }
    let assets = v["assets"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|a| {
                    Some(SelfAsset {
                        name: a["name"].as_str()?.to_string(),
                        url: a["browser_download_url"].as_str()?.to_string(),
                        size: a["size"].as_u64().unwrap_or(0),
                        digest: a["digest"].as_str().map(|s| s.to_string()),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Some(SelfRelease {
        tag,
        version,
        name: v["name"].as_str().unwrap_or("").to_string(),
        notes: v["body"].as_str().unwrap_or("").to_string(),
        html_url: v["html_url"].as_str().unwrap_or("").to_string(),
        assets,
    })
}

/// API 全失败时的备用路径：由网页 /releases/latest 跳转到的 tag 构造 Release。
/// 资产大小未知（0）、无 digest——校验环节会如实标注「未校验」，不假装校验过。
pub fn synthesize_release_from_tag(tag: &str) -> Option<SelfRelease> {
    let version = normalize_version(tag);
    if version.is_empty() || !version.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
        return None;
    }
    let mk = |name: String| SelfAsset {
        url: format!(
            "https://github.com/{}/releases/download/{}/{}",
            SELF_REPO, tag, name
        ),
        name,
        size: 0,
        digest: None,
    };
    Some(SelfRelease {
        tag: tag.to_string(),
        version: version.clone(),
        name: String::new(),
        notes: String::new(),
        html_url: format!("https://github.com/{}/releases/tag/{}", SELF_REPO, tag),
        assets: vec![
            mk(format!("OpenVault_{}_x64-setup.exe", version)),
            mk(format!("OpenVault_{}_portable.zip", version)),
        ],
    })
}

/// 从跳转后 URL 提取 tag：…/releases/tag/v0.4.0
pub fn tag_from_release_url(url: &str) -> Option<String> {
    let marker = "/releases/tag/";
    let idx = url.find(marker)? + marker.len();
    let tag = url[idx..].split(['/', '?', '#']).next()?.trim();
    if tag.is_empty() {
        None
    } else {
        Some(tag.to_string())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum VerifyOutcome {
    /// digest 存在且 SHA256 一致（大小也一致，如已知）。
    Verified,
    /// 无 digest：仅大小校验通过（或大小未知），必须在 UI 标注「未校验」。
    UnverifiedSizeOk,
    /// 校验失败：拒绝执行。
    Failed(String),
}

/// 下载后校验判定。digest 形如 "sha256:hex"；大小为 0 表示未知。
pub fn verify_download(
    digest: Option<&str>,
    actual_sha256: &str,
    expected_size: u64,
    actual_size: u64,
) -> VerifyOutcome {
    if expected_size > 0 && actual_size != expected_size {
        return VerifyOutcome::Failed(format!(
            "文件大小不一致（期望 {} 字节，实际 {} 字节），已拒绝执行",
            expected_size, actual_size
        ));
    }
    if actual_size == 0 {
        return VerifyOutcome::Failed("下载文件为空，已拒绝执行".to_string());
    }
    match digest.and_then(|d| d.strip_prefix("sha256:")) {
        Some(expect) if !expect.trim().is_empty() => {
            if actual_sha256.eq_ignore_ascii_case(expect.trim()) {
                VerifyOutcome::Verified
            } else {
                VerifyOutcome::Failed("SHA256 校验不一致，已拒绝执行该更新包".to_string())
            }
        }
        _ => VerifyOutcome::UnverifiedSizeOk,
    }
}

/// Windows 路径词法规范化（小写、反斜杠、折叠 `.`/`..`/重复分隔符、去尾分隔符）。
/// 盘符根保留为 `c:\`，UNC 保留 `\\server\share` 前缀；不访问文件系统。
pub fn normalize_win_path(p: &str) -> String {
    let raw = p.trim().replace('/', "\\");
    let lower = raw.to_ascii_lowercase();
    let (prefix, rest) = if let Some(r) = lower.strip_prefix("\\\\") {
        // UNC：\\server\share\...
        let mut it = r.splitn(3, '\\');
        let server = it.next().unwrap_or("");
        let share = it.next().unwrap_or("");
        (format!("\\\\{}\\{}", server, share), it.next().unwrap_or("").to_string())
    } else if lower.len() >= 2 && lower.as_bytes()[1] == b':' {
        (format!("{}:\\", &lower[..1]), lower[2..].trim_start_matches('\\').to_string())
    } else if let Some(r) = lower.strip_prefix('\\') {
        ("\\".to_string(), r.to_string())
    } else {
        (String::new(), lower.clone())
    };
    let mut parts: Vec<&str> = Vec::new();
    for seg in rest.split('\\') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    if parts.is_empty() {
        return prefix;
    }
    if prefix.is_empty() {
        parts.join("\\")
    } else if prefix.ends_with('\\') {
        format!("{}{}", prefix, parts.join("\\"))
    } else {
        format!("{}\\{}", prefix, parts.join("\\"))
    }
}

/// 便携版判据：同目录有 uninstall.exe（NSIS 安装版标志），或注册表
/// InstallLocation 与 exe 所在目录一致 → 安装版；否则便携版。
pub fn is_portable_install(
    exe_dir: &str,
    has_uninstall_exe: bool,
    registry_install_location: Option<&str>,
) -> bool {
    if has_uninstall_exe {
        return false;
    }
    if let Some(loc) = registry_install_location {
        if !loc.trim().is_empty() && normalize_win_path(loc) == normalize_win_path(exe_dir) {
            return false;
        }
    }
    true
}

/// NSIS 静默覆盖安装参数：/S 在前，/D=原安装目录 必须不带引号且为最后一个参数。
pub fn silent_install_args(install_dir: &str) -> Vec<String> {
    vec!["/S".to_string(), format!("/D={}", install_dir.trim_end_matches(['\\', '/']))]
}

/// 更新说明摘要：去掉 Markdown 标题符号，截断到 max_chars 个字符。
pub fn notes_summary(notes: &str, max_chars: usize) -> String {
    let mut lines: Vec<String> = Vec::new();
    for line in notes.lines() {
        let t = line.trim().trim_start_matches('#').trim();
        if !t.is_empty() {
            lines.push(t.to_string());
        }
        if lines.len() >= 6 {
            break;
        }
    }
    let joined = lines.join("\n");
    if joined.chars().count() > max_chars {
        let cut: String = joined.chars().take(max_chars).collect();
        format!("{}…", cut.trim_end())
    } else {
        joined
    }
}

/// 自动重启辅助脚本（PowerShell）：等安装器进程退出后启动新版 exe。
/// 安装器失败时也会重启旧版，避免用户面对「应用消失」；结果以界面提示为准。
pub fn restart_helper_script(installer_pid: u32, exe_path: &str) -> String {
    let exe = exe_path.replace('\'', "''");
    format!(
        "try {{ Wait-Process -Id {pid} -Timeout 600 -ErrorAction SilentlyContinue }} catch {{}}; \
         Start-Sleep -Seconds 1; \
         if (Test-Path -LiteralPath '{exe}') {{ Start-Process -FilePath '{exe}' }}",
        pid = installer_pid,
        exe = exe
    )
}

/* ---------------- 卸载（纯逻辑） ----------------
   探测顺序（choose_uninstall_plan）：
   1. 便携版（portable-zip / portable-exe）→ 校验路径后删安装目录；
   2. catalog 配方卸载命令（uninstallExe/uninstallArgs 或 productCode）；
   3. MSI：配方/记录/注册表项的 ProductCode → msiexec /x {GUID} /quiet；
   4. 安装目录内卸载程序探测（unins*.exe=Inno、uninstall*.exe=NSIS）；
   5. 注册表 Uninstall 项（QuietUninstallString 优先，其次 UninstallString，
      Inno/NSIS/MSI 自动补静默参数）；
   6. 都没有 → NotFound，如实提示，绝不只删记录冒充卸载。
*/

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UninstallKind {
    PortableDelete,
    Inno,
    Nsis,
    Msi,
    Recipe,
    Registry,
}

impl UninstallKind {
    pub fn label(&self) -> &'static str {
        match self {
            UninstallKind::PortableDelete => "便携版删除目录",
            UninstallKind::Inno => "Inno Setup 卸载程序",
            UninstallKind::Nsis => "NSIS 卸载程序",
            UninstallKind::Msi => "MSI 卸载",
            UninstallKind::Recipe => "配方卸载命令",
            UninstallKind::Registry => "注册表卸载命令",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UninstallCommand {
    pub program: String,
    pub args: Vec<String>,
    pub kind: UninstallKind,
    /// 命令来源说明（给用户看的探测结果，如「安装目录内发现 unins000.exe」）。
    pub source: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UninstallPlan {
    PortableDelete { dir: String },
    Run(UninstallCommand),
    NotFound { reason: String },
}

/// 路径分段（规范化后）：盘符/UNC 前缀之后的分段，小写。
fn win_path_segments(norm: &str) -> Vec<&str> {
    let rest = if let Some(r) = norm.strip_prefix("\\\\") {
        // 跳过 server\share
        match r.splitn(3, '\\').nth(2) {
            Some(tail) => tail,
            None => "",
        }
    } else if norm.len() >= 3 && norm.as_bytes()[1] == b':' {
        &norm[3..]
    } else {
        norm.trim_start_matches('\\')
    };
    rest.split('\\').filter(|s| !s.is_empty()).collect()
}

fn is_drive_absolute(norm: &str) -> bool {
    norm.len() >= 3 && norm.as_bytes()[1] == b':' && norm.as_bytes()[2] == b'\\'
        && norm.as_bytes()[0].is_ascii_alphabetic()
}

/// 系统目录黑名单：命中任一前缀即拒绝删除（任一盘符）。
const SYSTEM_DIR_PREFIXES: &[&str] = &[
    "windows",
    "program files",
    "program files (x86)",
    "programdata",
    "$recycle.bin",
    "system volume information",
    "recovery",
    "boot",
    "perflogs",
];

/// 校验便携版可删目录：必须是用户所选安装根目录的严格子目录，
/// 且不是盘符根、不是根目录本身、不是系统目录、不含穿越/通配/引号。
/// 返回规范化路径（小写比较用；实际删除用原始路径）。
pub fn validate_portable_delete_dir(dir: &str, install_root: &str) -> Result<String, String> {
    let d_raw = dir.trim();
    let r_raw = install_root.trim();
    if d_raw.is_empty() {
        return Err("安装目录为空，拒绝删除".into());
    }
    if r_raw.is_empty() {
        return Err("未记录安装根目录，无法校验删除范围，已拒绝删除".into());
    }
    for bad in ['*', '?', '"', '<', '>', '|', '\n', '\r'] {
        if d_raw.contains(bad) || r_raw.contains(bad) {
            return Err("安装路径含有非法字符，拒绝删除".into());
        }
    }
    // 原始路径含 .. 分段一律拒绝（穿越），不靠折叠后蒙混
    let has_dotdot = |p: &str| p.replace('/', "\\").split('\\').any(|s| s == "..");
    if has_dotdot(d_raw) || has_dotdot(r_raw) {
        return Err("安装路径含有 .. 穿越分段，拒绝删除".into());
    }
    let d = normalize_win_path(d_raw);
    let r = normalize_win_path(r_raw);
    if !is_drive_absolute(&d) {
        return Err(format!("安装目录不是本地盘符绝对路径（{}），拒绝删除", dir));
    }
    if !is_drive_absolute(&r) {
        return Err(format!("安装根目录不是本地盘符绝对路径（{}），拒绝删除", install_root));
    }
    let d_segs = win_path_segments(&d);
    let r_segs = win_path_segments(&r);
    if d_segs.is_empty() {
        return Err("安装目录是盘符根目录，拒绝删除".into());
    }
    if d == r {
        return Err("安装目录就是安装根目录本身，拒绝删除".into());
    }
    // 必须严格位于根目录之下（分段级前缀，防 D:\Apps2 冒充 D:\Apps 子目录）
    if d_segs.len() <= r_segs.len() || d_segs[..r_segs.len()] != r_segs[..] {
        return Err(format!(
            "安装目录 {} 不在所选安装根目录 {} 之内，拒绝删除",
            dir, install_root
        ));
    }
    if d[..1] != r[..1] {
        return Err("安装目录与安装根目录不在同一盘符，拒绝删除".into());
    }
    // 系统目录：第一段命中黑名单，或 users\<账户> 本身 / users\<账户>\appdata
    if SYSTEM_DIR_PREFIXES.contains(&d_segs[0]) {
        return Err(format!("安装目录位于系统目录 {} 之下，拒绝删除", d_segs[0]));
    }
    if d_segs[0] == "users" && (d_segs.len() <= 2 || d_segs.get(2) == Some(&"appdata")) {
        return Err("安装目录是用户配置目录或 AppData，拒绝删除".into());
    }
    // 分段尾随点/空格是 Windows 路径混淆手法
    if d_segs.iter().any(|s| s.ends_with('.') || s.ends_with(' ')) {
        return Err("安装路径分段以点或空格结尾，拒绝删除".into());
    }
    Ok(d)
}

/// 由安装目录与设置根目录推导记录用的安装根：目录在设置根之下则用设置根，
/// 否则用户在详情页自选了目录，取其父目录为根（删除范围只含该目录本身）。
pub fn derive_install_root(dir: &str, settings_root: &str) -> String {
    let d = normalize_win_path(dir);
    let r = normalize_win_path(settings_root);
    let d_segs = win_path_segments(&d);
    let r_segs = win_path_segments(&r);
    if is_drive_absolute(&d) && is_drive_absolute(&r)
        && d_segs.len() > r_segs.len()
        && d_segs[..r_segs.len()] == r_segs[..]
        && d[..1] == r[..1]
    {
        return settings_root.trim().to_string();
    }
    // 父目录（原始路径去最后一段）
    let trimmed = dir.trim().trim_end_matches(['\\', '/']);
    match trimmed.rfind(['\\', '/']) {
        Some(i) if i > 2 => trimmed[..i].to_string(),
        Some(i) => trimmed[..=i].to_string(), // D:\App -> D:\
        None => settings_root.trim().to_string(),
    }
}

/// 校验并规范化 MSI ProductCode（带或不带花括号均可），返回 {GUID}。
pub fn normalize_product_code(code: &str) -> Option<String> {
    let t = code.trim().trim_start_matches('{').trim_end_matches('}');
    let parts: Vec<&str> = t.split('-').collect();
    let lens = [8usize, 4, 4, 4, 12];
    if parts.len() != 5 {
        return None;
    }
    for (p, len) in parts.iter().zip(lens.iter()) {
        if p.len() != *len || !p.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
    }
    Some(format!("{{{}}}", t.to_ascii_uppercase()))
}

/// MSI 静默卸载命令：msiexec /x {ProductCode} /quiet /norestart
pub fn msi_uninstall_command(product_code: &str, source: &str) -> Option<UninstallCommand> {
    let code = normalize_product_code(product_code)?;
    Some(UninstallCommand {
        program: "msiexec".into(),
        args: vec!["/x".into(), code, "/quiet".into(), "/norestart".into()],
        kind: UninstallKind::Msi,
        source: source.to_string(),
    })
}

/// 按卸载程序文件名分类：unins*.exe → Inno；uninstall*.exe / uninst*.exe → NSIS。
pub fn classify_uninstaller_filename(name: &str) -> Option<UninstallKind> {
    let n = name.trim().to_ascii_lowercase();
    if !n.ends_with(".exe") {
        return None;
    }
    let stem = &n[..n.len() - 4];
    if stem.starts_with("unins") && stem[5..].chars().all(|c| c.is_ascii_digit()) && stem.len() > 5 {
        return Some(UninstallKind::Inno); // unins000.exe
    }
    if stem == "uninstall" || stem.starts_with("uninstall-") || stem.starts_with("uninstall_")
        || stem == "uninst" || stem.ends_with("-uninstall") || stem.ends_with("_uninstall")
    {
        return Some(UninstallKind::Nsis);
    }
    None
}

/// 为目录内探测到的卸载程序构造静默命令。
/// NSIS 追加 `_?=<dir>`：阻止卸载器复制到临时目录后原进程先退出，
/// 这样等待退出码才是真卸载完成，且能删净安装目录。
pub fn dir_uninstaller_command(path: &str, dir: &str) -> Option<UninstallCommand> {
    let file = path.rsplit(['\\', '/']).next().unwrap_or(path);
    let kind = classify_uninstaller_filename(file)?;
    let args = match kind {
        UninstallKind::Inno => vec![
            "/VERYSILENT".into(),
            "/SUPPRESSMSGBOXES".into(),
            "/NORESTART".into(),
        ],
        UninstallKind::Nsis => {
            let mut a = vec!["/S".into()];
            let d = dir.trim().trim_end_matches(['\\', '/']);
            if !d.is_empty() {
                a.push(format!("_?={}", d));
            }
            a
        }
        _ => return None,
    };
    Some(UninstallCommand {
        program: path.to_string(),
        args,
        kind,
        source: format!("安装目录内发现卸载程序 {}", file),
    })
}

/// 切分一条 Windows 命令行（程序 + 参数）：支持引号包裹的程序路径，
/// 以及未加引号但含空格的 .exe 路径（以 .exe 边界切分）。
pub fn parse_windows_command_line(s: &str) -> Option<(String, Vec<String>)> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let (program, rest) = if let Some(stripped) = t.strip_prefix('"') {
        let end = stripped.find('"')?;
        (stripped[..end].to_string(), stripped[end + 1..].trim().to_string())
    } else {
        let lower = t.to_ascii_lowercase();
        match lower.find(".exe") {
            Some(i) => {
                let cut = i + 4;
                // .exe 后必须是空白或结尾，否则不是程序边界（如 .exe.config）
                if cut < t.len() && !t[cut..].starts_with(char::is_whitespace) {
                    return None;
                }
                (t[..cut].to_string(), t[cut..].trim().to_string())
            }
            None => {
                // 无 .exe：第一个空白前为程序（如 msiexec /x {...}）
                match t.find(char::is_whitespace) {
                    Some(i) => (t[..i].to_string(), t[i..].trim().to_string()),
                    None => (t.to_string(), String::new()),
                }
            }
        }
    };
    if program.trim().is_empty() {
        return None;
    }
    // 参数切分复用 split_args（空模板替换无影响），但其引号处理与 Windows 一致够用
    let args = if rest.is_empty() { Vec::new() } else { split_args(&rest, "", "") };
    Some((program, args))
}

fn args_contain(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a.eq_ignore_ascii_case(flag))
}

/// 解析注册表卸载字符串为可执行命令：
/// - QuietUninstallString 优先，原样使用（已是静默命令）；
/// - MsiExec /I{GUID} 或 /X{GUID} → 改写为 /x {GUID} /quiet /norestart；
/// - Inno unins*.exe 缺静默参数时补 /VERYSILENT 等；
/// - NSIS uninstall*.exe 缺 /S 时补 /S 与 _?=<dir>；
/// - 其他程序原样运行（可能弹向导，如实标注来源）。
pub fn parse_registry_uninstall(
    uninstall_string: Option<&str>,
    quiet_string: Option<&str>,
    install_dir: &str,
) -> Option<UninstallCommand> {
    if let Some(q) = quiet_string.map(str::trim).filter(|s| !s.is_empty()) {
        if let Some((program, args)) = parse_windows_command_line(q) {
            // Quiet 串也可能是 msiexec /x：统一补 /quiet
            let file = program.rsplit(['\\', '/']).next().unwrap_or(&program).to_ascii_lowercase();
            if file == "msiexec" || file == "msiexec.exe" {
                if let Some(code) = args.iter().find_map(|a| {
                    let up = a.to_ascii_uppercase();
                    up.strip_prefix("/X").or_else(|| up.strip_prefix("/I"))
                        .and_then(normalize_product_code)
                }) {
                    return msi_uninstall_command(&code, "注册表 QuietUninstallString（MSI）");
                }
            }
            // NSIS 的 Quiet 串同样补 _?=<dir>，等真卸载完成再返回
            let qfile = program.rsplit(['\\', '/']).next().unwrap_or(&program).to_string();
            let mut args = args;
            if classify_uninstaller_filename(&qfile) == Some(UninstallKind::Nsis) {
                let d = install_dir.trim().trim_end_matches(['\\', '/']);
                if !d.is_empty() && !args.iter().any(|a| a.starts_with("_?=")) {
                    args.push(format!("_?={}", d));
                }
            }
            return Some(UninstallCommand {
                program,
                args,
                kind: UninstallKind::Registry,
                source: "注册表 QuietUninstallString".into(),
            });
        }
    }
    let raw = uninstall_string.map(str::trim).filter(|s| !s.is_empty())?;
    let (program, mut args) = parse_windows_command_line(raw)?;
    let file = program.rsplit(['\\', '/']).next().unwrap_or(&program).to_string();
    let file_lower = file.to_ascii_lowercase();
    if file_lower == "msiexec" || file_lower == "msiexec.exe" {
        let code = args.iter().find_map(|a| {
            let up = a.to_ascii_uppercase();
            up.strip_prefix("/X").or_else(|| up.strip_prefix("/I"))
                .and_then(normalize_product_code)
        })?;
        return msi_uninstall_command(&code, "注册表 UninstallString（MSI）");
    }
    match classify_uninstaller_filename(&file) {
        Some(UninstallKind::Inno) => {
            for flag in ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"] {
                if !args_contain(&args, flag) && !args_contain(&args, "/SILENT") {
                    args.push(flag.into());
                }
            }
            Some(UninstallCommand {
                program,
                args,
                kind: UninstallKind::Inno,
                source: "注册表 UninstallString（Inno）".into(),
            })
        }
        Some(UninstallKind::Nsis) => {
            if !args_contain(&args, "/S") {
                args.insert(0, "/S".into());
            }
            let d = install_dir.trim().trim_end_matches(['\\', '/']);
            if !d.is_empty() && !args.iter().any(|a| a.starts_with("_?=")) {
                args.push(format!("_?={}", d));
            }
            Some(UninstallCommand {
                program,
                args,
                kind: UninstallKind::Nsis,
                source: "注册表 UninstallString（NSIS）".into(),
            })
        }
        _ => Some(UninstallCommand {
            program,
            args,
            kind: UninstallKind::Registry,
            source: "注册表 UninstallString".into(),
        }),
    }
}

/// catalog 配方卸载字段 → 命令。exe 可为相对安装目录的文件名或绝对路径；
/// args 模板支持 {dir} 占位。productCode 单独走 MSI。
pub fn recipe_uninstall_command(
    uninstall_exe: Option<&str>,
    uninstall_args: Option<&str>,
    dir: &str,
) -> Option<UninstallCommand> {
    let exe = uninstall_exe.map(str::trim).filter(|s| !s.is_empty())?;
    let program = if is_drive_absolute(&normalize_win_path(exe)) || exe.contains('\\') || exe.contains('/') {
        exe.replace("{dir}", dir.trim_end_matches(['\\', '/']))
    } else {
        format!("{}\\{}", dir.trim_end_matches(['\\', '/']), exe)
    };
    let file = program.rsplit(['\\', '/']).next().unwrap_or(&program).to_string();
    let kind = classify_uninstaller_filename(&file).unwrap_or(UninstallKind::Recipe);
    let mut args = match uninstall_args.map(str::trim).filter(|s| !s.is_empty()) {
        Some(tpl) => split_args(tpl, dir, ""),
        None => match kind {
            UninstallKind::Inno => vec!["/VERYSILENT".into(), "/SUPPRESSMSGBOXES".into(), "/NORESTART".into()],
            UninstallKind::Nsis => vec!["/S".into(), format!("_?={}", dir.trim_end_matches(['\\', '/']))],
            _ => Vec::new(),
        },
    };
    if kind == UninstallKind::Nsis && !args.iter().any(|a| a.starts_with("_?=")) {
        args.push(format!("_?={}", dir.trim_end_matches(['\\', '/'])));
    }
    Some(UninstallCommand {
        program,
        args,
        kind,
        source: "catalog 配方卸载命令".into(),
    })
}

#[derive(Clone, Debug, Default)]
pub struct UninstallProbe {
    pub install_type: String,
    pub dir: String,
    pub install_root: String,
    /// 配方字段（catalog install.uninstallExe / uninstallArgs / productCode）
    pub recipe_exe: Option<String>,
    pub recipe_args: Option<String>,
    pub recipe_product_code: Option<String>,
    /// 记录/注册表得到的 ProductCode
    pub product_code: Option<String>,
    /// 安装目录内探测到的卸载程序完整路径（已按优先级排序）
    pub dir_uninstallers: Vec<String>,
    /// 注册表卸载字符串
    pub registry_uninstall: Option<String>,
    pub registry_quiet: Option<String>,
}

/// 按探测顺序选卸载计划。便携版路径校验失败直接返回 NotFound 并说明原因
/// （调用方不得绕过校验删目录，也不得只删记录）。
pub fn choose_uninstall_plan(p: &UninstallProbe) -> UninstallPlan {
    let t = p.install_type.to_ascii_lowercase();
    if t.starts_with("portable") {
        return match validate_portable_delete_dir(&p.dir, &p.install_root) {
            Ok(_) => UninstallPlan::PortableDelete { dir: p.dir.clone() },
            Err(e) => UninstallPlan::NotFound { reason: e },
        };
    }
    // 配方命令优先（exe 静默/wizard）
    if let Some(cmd) = recipe_uninstall_command(p.recipe_exe.as_deref(), p.recipe_args.as_deref(), &p.dir) {
        return UninstallPlan::Run(cmd);
    }
    // MSI：配方或记录/注册表 ProductCode
    if t.contains("msi") {
        if let Some(code) = p.recipe_product_code.as_deref().or(p.product_code.as_deref()) {
            if let Some(cmd) = msi_uninstall_command(code, "ProductCode") {
                return UninstallPlan::Run(cmd);
            }
        }
    }
    // 安装目录内卸载程序
    for path in &p.dir_uninstallers {
        if let Some(cmd) = dir_uninstaller_command(path, &p.dir) {
            return UninstallPlan::Run(cmd);
        }
    }
    // 注册表卸载字符串
    if let Some(cmd) = parse_registry_uninstall(
        p.registry_uninstall.as_deref(),
        p.registry_quiet.as_deref(),
        &p.dir,
    ) {
        return UninstallPlan::Run(cmd);
    }
    // 非 MSI 类型但拿到 ProductCode（如 wizard 实为 MSI）也可走 MSI
    if let Some(code) = p.product_code.as_deref() {
        if let Some(cmd) = msi_uninstall_command(code, "注册表 ProductCode") {
            return UninstallPlan::Run(cmd);
        }
    }
    UninstallPlan::NotFound {
        reason: "未找到卸载程序：安装目录内没有卸载程序，注册表里也没有匹配的卸载项".into(),
    }
}

/// 目录内卸载程序候选排序：unins*.exe（Inno）> uninstall.exe > 其他 uninstall*。
pub fn sort_uninstaller_candidates(mut paths: Vec<String>) -> Vec<String> {
    fn rank(path: &str) -> (u8, String) {
        let file = path.rsplit(['\\', '/']).next().unwrap_or(path).to_ascii_lowercase();
        let r = match classify_uninstaller_filename(&file) {
            Some(UninstallKind::Inno) => 0,
            Some(UninstallKind::Nsis) if file == "uninstall.exe" => 1,
            Some(UninstallKind::Nsis) => 2,
            _ => 3,
        };
        (r, file)
    }
    paths.retain(|p| {
        let file = p.rsplit(['\\', '/']).next().unwrap_or(p);
        classify_uninstaller_filename(file).is_some()
    });
    paths.sort_by_key(|p| rank(p));
    paths.dedup();
    paths
}

/// 注册表 DisplayName 与软件名匹配评分：0 不匹配，越高越可信。
/// 规范化后去空格/标点比较；相等 100，一方包含另一方（短名≥3）60，
/// 与主程序名（去 .exe）相等 80。避免 "App" 误配一堆。
pub fn display_name_score(display_name: &str, app_name: &str, exe_name: &str) -> u32 {
    fn norm(s: &str) -> String {
        s.to_ascii_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric() || (*c as u32) > 127)
            .collect()
    }
    let d = norm(display_name);
    let a = norm(app_name);
    if d.is_empty() || a.is_empty() {
        return 0;
    }
    if d == a {
        return 100;
    }
    let exe_stem = norm(exe_name.trim_end_matches(".exe").trim_end_matches(".EXE"));
    if !exe_stem.is_empty() && d == exe_stem {
        return 80;
    }
    if a.chars().count() >= 3 && d.contains(&a) {
        return 60;
    }
    if d.chars().count() >= 3 && a.contains(&d) {
        return 50;
    }
    0
}

/// 卸载进程退出码是否算成功。MSI 3010/1641 = 成功但需重启。
pub fn uninstall_exit_ok(kind: UninstallKind, code: Option<i32>) -> bool {
    match code {
        Some(0) => true,
        Some(3010) | Some(1641) => kind == UninstallKind::Msi,
        _ => false,
    }
}

/// 主程序是否在运行进程镜像名列表中（按文件名大小写不敏感匹配）。
pub fn process_image_running(exe_path: &str, image_names: &[String]) -> bool {
    let file = exe_path.rsplit(['\\', '/']).next().unwrap_or("").trim();
    if file.is_empty() {
        return false;
    }
    image_names.iter().any(|n| n.trim().eq_ignore_ascii_case(file))
}

/// 桌面快捷方式文件名（与创建时一致）：去掉非法字符与引号。
pub fn shortcut_file_name(app_name: &str) -> Option<String> {
    let cleaned: String = app_name
        .chars()
        .filter(|c| !matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\''))
        .collect();
    let t = cleaned.trim().trim_end_matches('.');
    if t.is_empty() {
        None
    } else {
        Some(format!("{}.lnk", t))
    }
}

/// 从已安装状态表中移除记录（纯逻辑，返回被移除的记录）。
pub fn remove_installed_record<V>(
    installed: &mut std::collections::HashMap<String, V>,
    id: &str,
) -> Option<V> {
    installed.remove(id)
}


/// v0.8.0 粘贴仓库链接：解析 GitHub 仓库 URL -> (owner, repo)。
/// 只接受 github.com 域名；支持 https://github.com/owner/repo[/...] 与 owner/repo 简写。
pub fn parse_github_repo_url(input: &str) -> Option<(String, String)> {
    let s = input.trim().trim_end_matches('/');
    let path = if let Some(rest) = s.strip_prefix("https://github.com/") {
        rest
    } else if let Some(rest) = s.strip_prefix("http://github.com/") {
        rest
    } else if let Some(rest) = s.strip_prefix("github.com/") {
        rest
    } else if s.contains("://") || s.contains('.') && !s.contains('/') {
        return None;
    } else {
        s
    };
    let mut parts = path.split('/').filter(|p| !p.is_empty());
    let owner = parts.next()?;
    let repo = parts.next()?.trim_end_matches(".git");
    let valid = |v: &str| !v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || "-_ .".contains(c));
    if valid(owner) && valid(repo) {
        Some((owner.to_string(), repo.to_string()))
    } else {
        None
    }
}

/// v0.8.0 粘贴安装：给 release 资产打分选 Windows x64 包，None 表示不像 Windows 包。
pub fn score_windows_asset(name: &str) -> Option<i32> {
    let n = name.to_ascii_lowercase();
    if n.ends_with(".sha256") || n.ends_with(".sig") || n.ends_with(".asc")
        || n.contains("source") || n.ends_with(".tar.gz") || n.ends_with(".dmg")
        || n.ends_with(".deb") || n.ends_with(".rpm") || n.ends_with(".appimage") {
        return None;
    }
    let ext_ok = n.ends_with(".exe") || n.ends_with(".msi") || n.ends_with(".zip") || n.ends_with(".7z");
    if !ext_ok { return None; }
    if n.contains("arm64") || n.contains("aarch64") || n.contains("linux") || n.contains("macos")
        || n.contains("darwin") || n.contains("-mac") || n.contains("win32") || n.contains("i386")
        || n.contains("x86_32") || n.contains("32bit") || n.contains("32-bit") {
        return None;
    }
    let mut score = 0;
    if n.contains("windows") || n.contains("win64") || n.contains("win") { score += 40; }
    if n.contains("x64") || n.contains("amd64") || n.contains("x86_64") { score += 30; }
    if n.contains("setup") || n.contains("installer") { score += 10; }
    if n.contains("portable") { score += 8; }
    if n.ends_with(".msi") { score += 6; }
    if n.ends_with(".exe") { score += 5; }
    if n.ends_with(".zip") { score += 4; }
    Some(score)
}

/// v0.8.0 粘贴安装：按资产名推断安装类型。exe 推断不了静默参数，如实标 wizard。
pub fn infer_install_type(name: &str) -> &'static str {
    let n = name.to_ascii_lowercase();
    if n.ends_with(".zip") { "portable-zip" }
    else if n.ends_with(".7z") { "portable-7z" }
    else if n.ends_with(".msi") { "msi-silent" }
    else { "wizard" }
}

/// v0.8.0 安装前预检：需要空间 = 包大小 * 2.2（下载包+解压/安装余量），至少 200MB。
pub fn preflight_need_bytes(pkg_size: u64) -> u64 {
    let need = (pkg_size as f64 * 2.2) as u64;
    need.max(200 * 1024 * 1024)
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn official_whitelist() {
        assert!(is_allowed_official_url("https://download.mozilla.org/?product=firefox-latest-ssl&os=win64&lang=zh-CN"));
        assert!(is_allowed_official_url("https://ftp.mozilla.org/pub/firefox/releases/162.0.2/SHA256SUMS"));
        assert!(is_allowed_official_url("https://get.videolan.org/vlc/3.0.24/win64/vlc-3.0.24-win64.exe"));
        assert!(!is_allowed_official_url("http://download.mozilla.org/x.exe"));
        assert!(!is_allowed_official_url("https://download.mozilla.org.evil.com/x.exe"));
        assert!(!is_allowed_official_url("https://github.com/a/b/releases/download/v1/x.exe"));
    }

    #[test]
    fn official_version_parse() {
        let j = r#"{"LATEST_FIREFOX_VERSION": "162.0.2", "FIREFOX_ESR": "153.9.0esr"}"#;
        assert_eq!(parse_firefox_latest_version(j).as_deref(), Some("162.0.2"));
        assert!(parse_firefox_latest_version("{}").is_none());
        let html = "old vlc-2.0.10 new vlc-3.0.24-win64.exe";
        assert_eq!(parse_vlc_latest_version(html).as_deref(), Some("3.0.24"));
        assert!(parse_vlc_latest_version("no version").is_none());
    }

    #[test]
    fn official_hash_parse() {
        let sums = "abc  update/win64/zh-CN/x.mar\n6afeb09540618de84cb373eba8c1c80be3625eae8249e90169920eea703ee759  win64/zh-CN/Firefox Setup 162.0.2.exe\n";
        assert_eq!(parse_sha256sums(sums, "win64/zh-CN/Firefox Setup 162.0.2.exe").as_deref(),
            Some("6afeb09540618de84cb373eba8c1c80be3625eae8249e90169920eea703ee759"));
        let sums2 = "d711e1e1fe52052748c39080c7dce63f6b7e4c315efedf1774a3f1957b782ff3  vlc-3.0.24-win64.exe\n";
        assert_eq!(parse_sha256_sidecar(sums2).as_deref(), Some("d711e1e1fe52052748c39080c7dce63f6b7e4c315efedf1774a3f1957b782ff3"));
        assert!(parse_sha256_sidecar("notahash file").is_none());
    }

    #[test]
    fn official_hosts_v7() {
        assert!(is_allowed_official_url("https://download.gimp.org/gimp/v3.2/windows/gimp-3.2.8-setup.exe"));
        assert!(is_allowed_official_url("https://dl.dolphin-emu.org/releases/2612/dolphin-2612-x64.7z"));
        assert!(!is_allowed_official_url("https://download.gimp.org.evil.com/x.exe"));
    }

    #[test]
    fn official_v7_parse() {
        assert_eq!(parse_gimp_latest_version("href=\"0.0_LATEST-IS-3.2.8\"").as_deref(), Some("3.2.8"));
        assert_eq!(parse_highest_version("href=\"5.3.5/\" href=\"6.0.5/\"", "href=\"").as_deref(), Some("6.0.5"));
        let ml = "SHA256: ee44cbdb322e78eb730ccc4f6a3363443f71918b8ac7970dd3297a44da4588db end";
        assert_eq!(parse_mirrorlist_sha256(ml).as_deref(),
            Some("ee44cbdb322e78eb730ccc4f6a3363443f71918b8ac7970dd3297a44da4588db"));
    }

    #[test]
    fn remote_catalog_validate() {
        let mut apps = Vec::new();
        for i in 0..120 {
            apps.push(serde_json::json!({"id": format!("a{}", i),
                "asset": {"url": "https://github.com/a/b/releases/download/v1/x.exe",
                          "sha256": "a".repeat(64)}}));
        }
        let v = serde_json::json!({"version": 7, "apps": apps,
            "mirrors": [{"name": "gh-proxy", "prefix": "https://gh-proxy.com/"},
                        {"name": "evil", "prefix": "http://evil.com/"}]});
        let m = validate_remote_catalog(&v).unwrap();
        assert_eq!(m.len(), 2);
        assert_eq!(m[1].0, "gh-proxy");
        let bad = serde_json::json!({"version": 7, "apps": []});
        assert!(validate_remote_catalog(&bad).is_err());
    }

    #[test]
    fn export_list_parse() {
        let v = serde_json::json!({"app": "OpenVault", "favorites": ["a"],
            "installed": [{"id": "b"}, "c"]});
        let (f, i) = parse_export_list(&v).unwrap();
        assert_eq!(f, vec!["a"]);
        assert_eq!(i, vec!["b", "c"]);
        assert!(parse_export_list(&serde_json::json!({"app": "x"})).is_err());
    }

    #[test]
    fn mirror_join() {
        let u = "https://github.com/a/b/releases/download/v1/x.exe";
        assert_eq!(mirror_url("", u).unwrap(), u);
        assert_eq!(
            mirror_url("https://gh-proxy.com/", u).unwrap(),
            "https://gh-proxy.com/https://github.com/a/b/releases/download/v1/x.exe"
        );
        assert!(mirror_url("https://gh-proxy.com/", "https://evil.com/x.exe").is_none());
        assert!(mirror_url("http://gh-proxy.com/", u).is_none());
    }

    #[test]
    fn args_split_inno() {
        let v = split_args("/VERYSILENT /DIR=\"{dir}\"", "D:\\My Apps\\X", "p.exe");
        assert_eq!(v, vec!["/VERYSILENT", "/DIR=D:\\My Apps\\X"]);
    }

    #[test]
    fn args_split_nsis() {
        let v = split_args("/S /D={dir}", "D:\\Apps\\X", "p.exe");
        assert_eq!(v, vec!["/S", "/D=D:\\Apps\\X"]);
    }

    #[test]
    fn zip_slip_blocked() {
        assert_eq!(safe_zip_entry("app/bin/x.exe").unwrap(), "app/bin/x.exe");
        assert!(safe_zip_entry("../evil.exe").is_none());
        assert!(safe_zip_entry("a/../../evil.exe").is_none());
        assert!(safe_zip_entry("/abs.exe").is_none());
        assert!(safe_zip_entry("C:\\evil.exe").is_none());
        assert_eq!(safe_zip_entry("./a/./b.txt").unwrap(), "a/b.txt");
    }

    #[test]
    fn version_cmp() {
        assert_eq!(compare_versions("v1.2.0", "1.2.0"), 0);
        assert_eq!(compare_versions("v1.10.0", "v1.9.9"), 1);
        assert_eq!(compare_versions("2.0", "10.0"), -1);
        assert_eq!(compare_versions("v0.1", "v0.1.1"), -1);
    }

    #[test]
    fn asset_filter() {
        assert!(looks_like_windows_x64("App-1.0-win-x64-setup.exe"));
        assert!(looks_like_windows_x64("app-windows.zip"));
        assert!(!looks_like_windows_x64("app-linux-x64.tar.gz"));
        assert!(!looks_like_windows_x64("app-arm64.exe"));
        assert!(!looks_like_windows_x64("app.dmg"));
    }

    fn sample_release() -> SelfRelease {
        parse_self_release(&serde_json::json!({
            "tag_name": "v0.4.0",
            "name": "开源宝库 v0.4.0",
            "body": "# 开源宝库 v0.4.0\n\n新增桌面主题分类与自更新。",
            "html_url": "https://github.com/SadLIU666/OpenVault/releases/tag/v0.4.0",
            "assets": [
                {"name":"OpenVault_0.4.0_x64-setup.exe","size":7000000,
                 "digest":"sha256:aaaa",
                 "browser_download_url":"https://github.com/SadLIU666/OpenVault/releases/download/v0.4.0/OpenVault_0.4.0_x64-setup.exe"},
                {"name":"OpenVault_0.4.0_portable.zip","size":5600000,
                 "digest":"sha256:bbbb",
                 "browser_download_url":"https://github.com/SadLIU666/OpenVault/releases/download/v0.4.0/OpenVault_0.4.0_portable.zip"},
                {"name":"evil.exe","size":1,
                 "browser_download_url":"https://github.com/evil/OpenVault/releases/download/v0.4.0/evil.exe"}
            ]
        }))
        .unwrap()
    }

    #[test]
    fn self_update_version_compare() {
        assert_eq!(normalize_version(" v0.4.0 "), "0.4.0");
        assert_eq!(compare_versions("v0.4.0", "0.3.0"), 1);
        assert_eq!(compare_versions("0.4.0", "0.4.0"), 0);
        assert_eq!(compare_versions("v0.3.0", "0.4.0"), -1);
        assert_eq!(compare_versions("v1.0.0", "0.9.9"), 1);
    }

    #[test]
    fn self_update_state_machine() {
        let rel = sample_release();
        // 无更新
        let d = decide_update("0.4.0", false, Some(&rel), None);
        assert_eq!(d.status, UpdateStatus::UpToDate);
        assert_eq!(d.message, "已是最新版本");
        // 当前更高也不回退
        assert_eq!(decide_update("0.5.0", false, Some(&rel), None).status, UpdateStatus::UpToDate);
        // 有更新（安装版选 setup，便携版选 zip）
        let d = decide_update("0.3.0", false, Some(&rel), None);
        assert_eq!(d.status, UpdateStatus::UpdateAvailable);
        assert_eq!(d.asset.unwrap().name, "OpenVault_0.4.0_x64-setup.exe");
        let d = decide_update("0.2.0", true, Some(&rel), None);
        assert_eq!(d.asset.unwrap().name, "OpenVault_0.4.0_portable.zip");
        // 网络失败：不假装已是最新
        let d = decide_update("0.3.0", false, None, Some("连接超时"));
        assert_eq!(d.status, UpdateStatus::NetworkError);
        assert!(d.message.contains("无法确认是否为最新版本"));
        // 资产缺失
        let mut bare = sample_release();
        bare.assets.retain(|a| a.name == "evil.exe");
        let d = decide_update("0.3.0", false, Some(&bare), None);
        assert_eq!(d.status, UpdateStatus::AssetMissing);
        assert!(d.asset.is_none());
    }

    #[test]
    fn self_asset_whitelist() {
        assert!(is_allowed_self_url(
            "https://github.com/SadLIU666/OpenVault/releases/download/v0.4.0/OpenVault_0.4.0_x64-setup.exe",
            "v0.4.0", "0.4.0", false
        ));
        // 别的仓库 / 别的版本 / 路径穿越 / http 一律拒绝
        for bad in [
            "https://github.com/evil/OpenVault/releases/download/v0.4.0/OpenVault_0.4.0_x64-setup.exe",
            "https://github.com/SadLIU666/OpenVault/releases/download/v0.4.0/OpenVault_9.9.9_x64-setup.exe",
            "https://github.com/SadLIU666/OpenVault/releases/download/v0.4.0/sub/OpenVault_0.4.0_x64-setup.exe",
            "http://github.com/SadLIU666/OpenVault/releases/download/v0.4.0/OpenVault_0.4.0_x64-setup.exe",
            "https://github.com/SadLIU666/OpenVault/releases/download/v0.4.0/OpenVault_0.4.0_portable.zip",
        ] {
            assert!(!is_allowed_self_url(bad, "v0.4.0", "0.4.0", false), "{}", bad);
        }
    }

    #[test]
    fn self_verify_outcomes() {
        assert_eq!(verify_download(Some("sha256:ABCD"), "abcd", 100, 100), VerifyOutcome::Verified);
        // 校验失败
        assert!(matches!(verify_download(Some("sha256:abcd"), "ffff", 100, 100), VerifyOutcome::Failed(_)));
        // 大小不一致优先失败
        assert!(matches!(verify_download(Some("sha256:abcd"), "abcd", 100, 99), VerifyOutcome::Failed(_)));
        // 无 digest：只算大小通过，标注未校验
        assert_eq!(verify_download(None, "abcd", 100, 100), VerifyOutcome::UnverifiedSizeOk);
        assert_eq!(verify_download(Some(""), "abcd", 0, 100), VerifyOutcome::UnverifiedSizeOk);
        assert!(matches!(verify_download(None, "", 0, 0), VerifyOutcome::Failed(_)));
    }

    #[test]
    fn portable_detection() {
        // NSIS 安装版：同目录有 uninstall.exe
        assert!(!is_portable_install("C:\\Users\\a\\AppData\\Local\\开源宝库", true, None));
        // 注册表 InstallLocation 与 exe 目录一致（大小写/斜杠不敏感）
        assert!(!is_portable_install("D:/Apps/OpenVault/", false, Some("d:\\apps\\openvault")));
        // 注册表指向别处（旧安装残留）+ 无 uninstall.exe → 便携
        assert!(is_portable_install("D:\\下载\\OpenVault", false, Some("C:\\Program Files\\开源宝库")));
        assert!(is_portable_install("D:\\下载\\OpenVault", false, None));
    }

    #[test]
    fn self_install_args_and_restart_script() {
        assert_eq!(silent_install_args("C:\\Apps\\开源宝库\\"), vec!["/S", "/D=C:\\Apps\\开源宝库"]);
        let script = restart_helper_script(1234, "C:\\Apps\\开源宝库\\open-source-store.exe");
        assert!(script.contains("Wait-Process -Id 1234"));
        assert!(script.contains("Start-Process"));
        assert!(script.contains("open-source-store.exe"));
    }

    #[test]
    fn notes_and_tag_helpers() {
        let s = notes_summary("# 标题\n\n- 第一项\n- 第二项", 100);
        assert!(s.starts_with("标题"));
        assert!(notes_summary(&"长".repeat(50), 10).ends_with('…'));
        assert_eq!(
            tag_from_release_url("https://github.com/SadLIU666/OpenVault/releases/tag/v0.3.0").unwrap(),
            "v0.3.0"
        );
        let rel = synthesize_release_from_tag("v0.5.0").unwrap();
        assert_eq!(rel.assets.len(), 2);
        assert!(rel.assets.iter().all(|a| a.digest.is_none() && a.size == 0));
        assert_eq!(
            decide_update("0.4.0", false, Some(&rel), None).status,
            UpdateStatus::UpdateAvailable
        );
    }

#[test]
    fn portable_delete_path_validation() {
        // 正常：根目录严格子目录
        assert!(validate_portable_delete_dir("D:\\OpenVaultApps\\Notepad++", "D:\\OpenVaultApps").is_ok());
        assert!(validate_portable_delete_dir("D:/OpenVaultApps/App/", "d:\\openvaultapps").is_ok());
        assert!(validate_portable_delete_dir("D:\\App", "D:\\").is_ok());
        // 根目录本身 / 盘符根
        assert!(validate_portable_delete_dir("D:\\OpenVaultApps", "D:\\OpenVaultApps").is_err());
        assert!(validate_portable_delete_dir("D:\\", "D:\\").is_err());
        assert!(validate_portable_delete_dir("C:\\", "C:\\Apps").is_err());
        // 不在根内 / 前缀冒充 / 异盘
        assert!(validate_portable_delete_dir("D:\\Other\\App", "D:\\OpenVaultApps").is_err());
        assert!(validate_portable_delete_dir("D:\\OpenVaultApps2\\App", "D:\\OpenVaultApps").is_err());
        assert!(validate_portable_delete_dir("E:\\OpenVaultApps\\App", "D:\\OpenVaultApps").is_err());
        // 穿越
        assert!(validate_portable_delete_dir("D:\\OpenVaultApps\\..\\Windows", "D:\\OpenVaultApps").is_err());
        assert!(validate_portable_delete_dir("D:\\OpenVaultApps\\App\\..\\..\\x", "D:\\OpenVaultApps").is_err());
        // 系统目录（即使根目录也设在系统目录下）
        assert!(validate_portable_delete_dir("C:\\Windows\\Temp\\App", "C:\\Windows\\Temp").is_err());
        assert!(validate_portable_delete_dir("C:\\Program Files\\App", "C:\\Program Files").is_err());
        assert!(validate_portable_delete_dir("C:\\ProgramData\\App", "C:\\").is_err());
        assert!(validate_portable_delete_dir("C:\\Users\\liu", "C:\\Users").is_err());
        assert!(validate_portable_delete_dir("C:\\Users\\liu\\AppData\\Local\\App", "C:\\Users\\liu\\AppData\\Local").is_err());
        // 相对路径 / UNC / 空 / 通配
        assert!(validate_portable_delete_dir("Apps\\App", "Apps").is_err());
        assert!(validate_portable_delete_dir("\\\\server\\share\\App", "\\\\server\\share").is_err());
        assert!(validate_portable_delete_dir("", "D:\\Apps").is_err());
        assert!(validate_portable_delete_dir("D:\\Apps\\*", "D:\\Apps").is_err());
        // 用户目录下普通位置可删
        assert!(validate_portable_delete_dir("C:\\Users\\liu\\Downloads\\App", "C:\\Users\\liu\\Downloads").is_ok());
    }

    #[test]
    fn derive_root_and_normalize() {
        assert_eq!(derive_install_root("D:\\OpenVaultApps\\App", "D:\\OpenVaultApps"), "D:\\OpenVaultApps");
        assert_eq!(derive_install_root("E:\\MyApps\\App", "D:\\OpenVaultApps"), "E:\\MyApps");
        assert_eq!(derive_install_root("D:\\App", "D:\\OpenVaultApps"), "D:\\");
        assert_eq!(normalize_win_path("D:/Apps/./App/../App2/"), "d:\\apps\\app2");
        assert_eq!(normalize_win_path("C:\\"), "c:\\");
        assert_eq!(normalize_win_path("C:\\Users\\LIU\\AppData\\Local\\开源宝库"), "c:\\users\\liu\\appdata\\local\\开源宝库");
    }

    #[test]
    fn uninstaller_classify_and_dir_command() {
        assert_eq!(classify_uninstaller_filename("unins000.exe"), Some(UninstallKind::Inno));
        assert_eq!(classify_uninstaller_filename("UNINS001.EXE"), Some(UninstallKind::Inno));
        assert_eq!(classify_uninstaller_filename("uninstall.exe"), Some(UninstallKind::Nsis));
        assert_eq!(classify_uninstaller_filename("Uninstall App.exe"), None);
        assert_eq!(classify_uninstaller_filename("app-uninstall.exe"), Some(UninstallKind::Nsis));
        assert_eq!(classify_uninstaller_filename("setup.exe"), None);
        let c = dir_uninstaller_command("D:\\Apps\\X\\unins000.exe", "D:\\Apps\\X").unwrap();
        assert_eq!(c.args, vec!["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]);
        let c = dir_uninstaller_command("D:\\Apps\\X\\uninstall.exe", "D:\\Apps\\X").unwrap();
        assert_eq!(c.args, vec!["/S", "_?=D:\\Apps\\X"]);
        // 候选排序 Inno 优先
        let sorted = sort_uninstaller_candidates(vec![
            "D:\\Apps\\X\\uninstall.exe".into(),
            "D:\\Apps\\X\\unins000.exe".into(),
            "D:\\Apps\\X\\setup.exe".into(),
        ]);
        assert_eq!(sorted.len(), 2);
        assert!(sorted[0].ends_with("unins000.exe"));
    }

    #[test]
    fn msi_command_and_product_code() {
        let c = msi_uninstall_command("{12345678-1234-1234-1234-123456789abc}", "t").unwrap();
        assert_eq!(c.program, "msiexec");
        assert_eq!(c.args, vec!["/x", "{12345678-1234-1234-1234-123456789ABC}", "/quiet", "/norestart"]);
        assert!(msi_uninstall_command("12345678-1234-1234-1234-123456789ABC", "t").is_some());
        assert!(msi_uninstall_command("not-a-guid", "t").is_none());
        assert!(msi_uninstall_command("{1234}", "t").is_none());
        assert!(uninstall_exit_ok(UninstallKind::Msi, Some(3010)));
        assert!(!uninstall_exit_ok(UninstallKind::Inno, Some(3010)));
        assert!(!uninstall_exit_ok(UninstallKind::Nsis, Some(1)));
        assert!(!uninstall_exit_ok(UninstallKind::Nsis, None));
    }

    #[test]
    fn registry_string_parsing() {
        // 引号路径 Inno，补静默参数
        let c = parse_registry_uninstall(Some("\"C:\\Program Files\\App\\unins000.exe\""), None, "C:\\Program Files\\App").unwrap();
        assert_eq!(c.program, "C:\\Program Files\\App\\unins000.exe");
        assert_eq!(c.kind, UninstallKind::Inno);
        assert!(c.args.contains(&"/VERYSILENT".to_string()));
        // 未加引号含空格 NSIS
        let c = parse_registry_uninstall(Some("C:\\Program Files\\My App\\uninstall.exe"), None, "C:\\Program Files\\My App").unwrap();
        assert_eq!(c.program, "C:\\Program Files\\My App\\uninstall.exe");
        assert_eq!(c.args, vec!["/S", "_?=C:\\Program Files\\My App"]);
        // 已有 /S 不重复
        let c = parse_registry_uninstall(Some("\"D:\\Apps\\X\\uninstall.exe\" /S"), None, "D:\\Apps\\X").unwrap();
        assert_eq!(c.args.iter().filter(|a| *a == "/S").count(), 1);
        // MSI /I 改写 /x /quiet
        let c = parse_registry_uninstall(
            Some("MsiExec.exe /I{12345678-1234-1234-1234-123456789ABC}"), None, "").unwrap();
        assert_eq!(c.kind, UninstallKind::Msi);
        assert_eq!(c.args[0], "/x");
        assert!(c.args.contains(&"/quiet".to_string()));
        // Quiet 优先于普通串
        let c = parse_registry_uninstall(
            Some("\"D:\\Apps\\X\\uninstall.exe\""),
            Some("\"D:\\Apps\\X\\uninstall.exe\" /S /custom"),
            "D:\\Apps\\X").unwrap();
        assert!(c.args.contains(&"/custom".to_string()));
        assert!(c.args.iter().any(|a| a == "_?=D:\\Apps\\X"));
        assert!(c.source.contains("Quiet"));
        // 空 / 垃圾
        assert!(parse_registry_uninstall(None, None, "").is_none());
        assert!(parse_registry_uninstall(Some("  "), Some(""), "").is_none());
        // 通用卸载程序原样（可能弹向导）
        let c = parse_registry_uninstall(Some("\"D:\\Apps\\X\\remove.exe\" --all"), None, "D:\\Apps\\X").unwrap();
        assert_eq!(c.kind, UninstallKind::Registry);
        assert_eq!(c.args, vec!["--all"]);
    }

    #[test]
    fn recipe_command() {
        let c = recipe_uninstall_command(Some("unins000.exe"), None, "D:\\Apps\\X").unwrap();
        assert_eq!(c.program, "D:\\Apps\\X\\unins000.exe");
        assert!(c.args.contains(&"/VERYSILENT".to_string()));
        let c = recipe_uninstall_command(Some("{dir}\\uninstall.exe"), Some("/S"), "D:\\Apps\\X").unwrap();
        assert_eq!(c.program, "D:\\Apps\\X\\uninstall.exe");
        assert!(c.args.iter().any(|a| a == "_?=D:\\Apps\\X"));
        assert!(recipe_uninstall_command(None, Some("/S"), "D:\\Apps\\X").is_none());
    }

    #[test]
    fn plan_selection_order() {
        let base = UninstallProbe {
            install_type: "exe-silent".into(),
            dir: "D:\\Apps\\X".into(),
            install_root: "D:\\Apps".into(),
            ..Default::default()
        };
        // 无任何线索 → NotFound（不假装成功）
        assert!(matches!(choose_uninstall_plan(&base), UninstallPlan::NotFound { .. }));
        // 目录探测
        let mut p = base.clone();
        p.dir_uninstallers = vec!["D:\\Apps\\X\\uninstall.exe".into()];
        p.registry_uninstall = Some("\"D:\\Apps\\X\\unins000.exe\"".into());
        match choose_uninstall_plan(&p) {
            UninstallPlan::Run(c) => assert_eq!(c.kind, UninstallKind::Nsis),
            other => panic!("{:?}", other),
        }
        // 配方优先于目录探测
        p.recipe_exe = Some("unins000.exe".into());
        match choose_uninstall_plan(&p) {
            UninstallPlan::Run(c) => assert_eq!(c.kind, UninstallKind::Inno),
            other => panic!("{:?}", other),
        }
        // MSI 走 ProductCode
        let mut p = base.clone();
        p.install_type = "msi-silent".into();
        p.product_code = Some("{12345678-1234-1234-1234-123456789ABC}".into());
        match choose_uninstall_plan(&p) {
            UninstallPlan::Run(c) => assert_eq!(c.program, "msiexec"),
            other => panic!("{:?}", other),
        }
        // 便携版：路径合法删目录，非法拒绝
        let mut p = base.clone();
        p.install_type = "portable-zip".into();
        assert!(matches!(choose_uninstall_plan(&p), UninstallPlan::PortableDelete { .. }));
        p.dir = "C:\\Windows\\X".into();
        p.install_root = "C:\\Windows".into();
        assert!(matches!(choose_uninstall_plan(&p), UninstallPlan::NotFound { .. }));
    }

    #[test]
    fn registry_match_and_state_cleanup() {
        assert_eq!(display_name_score("Notepad++", "Notepad++", "notepad++.exe"), 100);
        assert!(display_name_score("Notepad++ (64-bit x64)", "Notepad++", "") >= 60);
        assert_eq!(display_name_score("Some Other App", "Notepad++", "notepad++.exe"), 0);
        assert_eq!(display_name_score("OBS Studio", "OBS", "obs64.exe"), 60);
        assert_eq!(display_name_score("X", "Y", ""), 0);
        let mut map = std::collections::HashMap::new();
        map.insert("a".to_string(), 1);
        map.insert("b".to_string(), 2);
        assert_eq!(remove_installed_record(&mut map, "a"), Some(1));
        assert_eq!(remove_installed_record(&mut map, "a"), None);
        assert_eq!(map.len(), 1);
        assert!(process_image_running("D:\\Apps\\X\\App.exe", &["app.EXE".into(), "other.exe".into()]));
        assert!(!process_image_running("D:\\Apps\\X\\App.exe", &["other.exe".into()]));
        assert_eq!(shortcut_file_name("Notepad++").unwrap(), "Notepad++.lnk");
        assert_eq!(shortcut_file_name("a/b:c").unwrap(), "abc.lnk");
        assert!(shortcut_file_name("///").is_none());
    }

    /// 宿主实测（默认忽略）：OPENVAULT_RELEASE_JSON=/tmp/openvault-latest.json cargo test -- --ignored
    /// 文件由真实请求 api.github.com/repos/SadLIU666/OpenVault/releases/latest 得到。
    #[test]
    #[ignore]
    fn real_release_json_parse_and_decide() {
        let path = std::env::var("OPENVAULT_RELEASE_JSON").expect("set OPENVAULT_RELEASE_JSON");
        let text = std::fs::read_to_string(&path).expect("read release json");
        let v: serde_json::Value = serde_json::from_str(&text).expect("parse json");
        let rel = parse_self_release(&v).expect("parse release");
        println!("real tag={} version={} assets={}", rel.tag, rel.version, rel.assets.len());
        for a in &rel.assets {
            println!("asset {} size={} digest={:?}", a.name, a.size, a.digest);
        }
        // 当前版本 == 最新 tag → 已是最新；当前 0.0.1 → 有更新且资产可选
        assert_eq!(decide_update(&rel.version, false, Some(&rel), None).status, UpdateStatus::UpToDate);
        let d = decide_update("0.0.1", false, Some(&rel), None);
        assert_eq!(d.status, UpdateStatus::UpdateAvailable);
        assert!(d.asset.unwrap().digest.is_some());
        let d = decide_update("0.0.1", true, Some(&rel), None);
        assert!(d.asset.unwrap().name.ends_with("_portable.zip"));
        if rel.version == "0.3.0" {
            // 宿主实测场景：当前 0.3.0 已是最新；当前 0.2.0 判定有更新
            assert_eq!(decide_update("0.3.0", false, Some(&rel), None).status, UpdateStatus::UpToDate);
            let d = decide_update("0.2.0", false, Some(&rel), None);
            assert_eq!(d.status, UpdateStatus::UpdateAvailable);
            println!("simulate current=0.3.0 -> up-to-date; current=0.2.0 -> update-available ({})",
                d.asset.unwrap().name);
        }
    }
    #[test]
    fn v8_paste_repo_parse_and_asset_score() {
        assert_eq!(parse_github_repo_url("https://github.com/owner/repo"), Some(("owner".into(),"repo".into())));
        assert_eq!(parse_github_repo_url("https://github.com/owner/repo/releases"), Some(("owner".into(),"repo".into())));
        assert_eq!(parse_github_repo_url("owner/repo"), Some(("owner".into(),"repo".into())));
        assert_eq!(parse_github_repo_url("https://example.com/owner/repo"), None);
        assert!(score_windows_asset("app-windows-x64.zip").unwrap() > score_windows_asset("app.zip").unwrap());
        assert_eq!(score_windows_asset("app-linux-x64.tar.gz"), None);
        assert_eq!(score_windows_asset("app-windows-arm64.exe"), None);
        assert_eq!(infer_install_type("a.zip"), "portable-zip");
        assert_eq!(infer_install_type("a.msi"), "msi-silent");
        assert_eq!(infer_install_type("setup.exe"), "wizard");
        assert!(preflight_need_bytes(100*1024*1024) >= 200*1024*1024);
        assert_eq!(preflight_need_bytes(1024*1024*1024), (1024.0*1024.0*1024.0*2.2) as u64);
    }
}
