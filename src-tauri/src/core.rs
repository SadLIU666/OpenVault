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

#[cfg(test)]
mod tests {
    use super::*;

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
}
