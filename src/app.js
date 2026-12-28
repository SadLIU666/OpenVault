"use strict";
/* 开源宝库前端：原生 JS，Tauri 2 withGlobalTauri。
   无 Tauri 环境（浏览器预览）时降级：fetch('catalog.json') + 内置示例 state，
   安装等操作走 Toast + 模拟进度，方便截图验收 UI。示例 state 不冒充真实目录。 */

const $ = (sel) => document.querySelector(sel);

const TAURI = window.__TAURI__ || null;
const invoke = TAURI && TAURI.core && TAURI.core.invoke ? TAURI.core.invoke.bind(TAURI.core) : null;
const listen = TAURI && TAURI.event && TAURI.event.listen ? TAURI.event.listen.bind(TAURI.event) : null;
const isPreview = !invoke;

/* ---------------- 常量 ---------------- */

const CATEGORIES = ["AI工具", "视频剪辑", "图片设计", "效率工具", "办公学习", "影音播放", "开发工具", "桌面美化", "开源游戏", "系统工具", "网络通讯"];
const APP_VERSION = "0.4.0";
// 目录里 category 写法未必与导航完全一致，用关键词兜底匹配
const CATEGORY_KEYWORDS = {
  "AI工具": ["ai", "人工智能", "大模型"],
  "视频剪辑": ["视频", "剪辑", "录屏", "video"],
  "效率工具": ["效率", "productivity", "启动器", "剪贴板"],
  "办公学习": ["办公", "学习", "office", "笔记", "阅读"],
  "影音播放": ["影音", "播放", "音乐", "media", "player"],
  "开发工具": ["开发", "编程", "dev", "ide", "终端"],
  "桌面美化": ["桌面", "主题", "壁纸", "任务栏", "灵动岛", "美化", "图标包", "desktop", "theme", "wallpaper", "dock", "widget"],
  "开源游戏": ["游戏", "模拟器", "game", "emulator", "mod", "手柄"],
  "系统工具": ["系统", "system", "清理", "驱动"],
  "图片设计": ["图片", "设计", "绘图", "摄影", "image", "photo"],
  "网络通讯": ["网络", "通讯", "聊天", "会议", "chat", "mail"],
};

const NAV_ITEMS = [
  { page: "discover", label: "热门发现", icon: "compass" },
  { page: "AI工具", label: "AI工具", icon: "sparkles" },
  { page: "视频剪辑", label: "视频剪辑", icon: "clapper" },
  { page: "图片设计", label: "图片设计", icon: "image" },
  { page: "效率工具", label: "效率工具", icon: "bolt" },
  { page: "办公学习", label: "办公学习", icon: "book" },
  { page: "影音播放", label: "影音播放", icon: "play" },
  { page: "开发工具", label: "开发工具", icon: "code" },
  { page: "桌面美化", label: "桌面美化", icon: "desktop" },
  { page: "开源游戏", label: "开源游戏", icon: "gamepad" },
  { page: "系统工具", label: "系统工具", icon: "wrench" },
  { page: "网络通讯", label: "网络通讯", icon: "chat" },
  { sep: true },
  { page: "installed", label: "已安装", icon: "checkBox" },
  { page: "downloads", label: "下载管理", icon: "download" },
  { page: "settings", label: "设置", icon: "gear" },
];

const ICONS = {
  compass: '<circle cx="12" cy="12" r="9"/><path d="M15.5 8.5l-2 5-5 2 2-5z"/>',
  sparkles: '<path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z"/><path d="M19 15.5l.8 2.2 2.2.8-2.2.8-.8 2.2-.8-2.2-2.2-.8 2.2-.8z"/>',
  clapper: '<rect x="3" y="9" width="18" height="11" rx="2"/><path d="M3.5 9L5 4.5A1.5 1.5 0 0 1 6.8 3.4L20 6.2A1.5 1.5 0 0 1 21 8l-.3 1H3.5z"/><path d="M8 4.2L6.8 9M13.5 5.3L12.3 9M18.8 6.4L17.6 9"/>',
  bolt: '<path d="M13 2L4.5 13.5H11L9.5 22 19 10h-6.5z"/>',
  book: '<path d="M5 4a2 2 0 0 1 2-2h13v16H7a2 2 0 0 0-2 2z"/><path d="M5 18a2 2 0 0 1 2-2h13v6H7a2 2 0 0 1-2-2z"/>',
  play: '<circle cx="12" cy="12" r="9"/><path d="M10 8.5l6 3.5-6 3.5z"/>',
  code: '<path d="M8 6l-6 6 6 6M16 6l6 6-6 6"/>',
  wrench: '<path d="M14.5 6.5a4.5 4.5 0 0 1 5.9-4.3L17 5.6l1 2.6 3.4.6a4.5 4.5 0 0 1-5.9 4.7L7 22a2.1 2.1 0 0 1-3-3l8.5-8.5a4.5 4.5 0 0 1 2-4z"/>',
  checkBox: '<rect x="3.5" y="3.5" width="17" height="17" rx="4.5"/><path d="M8.5 12.5l2.5 2.5 4.5-5.5"/>',
  download: '<path d="M12 3v11M7 10l5 5 5-5"/><path d="M4 19h16"/>',
  image: '<rect x="3" y="5" width="18" height="14" rx="2.5"/><circle cx="8.5" cy="10" r="1.8"/><path d="M21 15.5l-4.5-4.5L9 18.5"/>',
  chat: '<path d="M21 12a8 8 0 0 1-8 8H4l2.3-2.9A8 8 0 1 1 21 12z"/><path d="M8.5 11h.01M12 11h.01M15.5 11h.01"/>',
  desktop: '<rect x="3" y="4.5" width="18" height="12.5" rx="2.5"/><path d="M9.5 20.5h5M12 17v3.5"/><path d="M15.8 7.6l.7 1.9 1.9.7-1.9.7-.7 1.9-.7-1.9-1.9-.7 1.9-.7z"/>',
  gamepad: '<path d="M7.5 8h9a4.5 4.5 0 0 1 4.4 5.6l-.7 2.6a2.4 2.4 0 0 1-4.2 1.1L14.6 15H9.4l-1.4 2.3a2.4 2.4 0 0 1-4.2-1.1l-.7-2.6A4.5 4.5 0 0 1 7.5 8z"/><path d="M7.8 11v3M6.3 12.5h3"/><circle cx="15.8" cy="11.6" r=".4" fill="currentColor"/><circle cx="17.8" cy="13.6" r=".4" fill="currentColor"/>',
  gear: '<circle cx="12" cy="12" r="3.2"/><path d="M12 2.8v3M12 18.2v3M2.8 12h3M18.2 12h3M5.5 5.5l2.1 2.1M16.4 16.4l2.1 2.1M18.5 5.5l-2.1 2.1M7.6 16.4l-2.1 2.1"/>',
};

const PHASE_LABELS = {
  speed: "测速选线", "speed-test": "测速选线", speedtest: "测速选线", probing: "测速选线",
  download: "下载中", downloading: "下载中",
  verify: "校验中", verifying: "校验中", checksum: "校验中",
  install: "安装中", installing: "安装中", extract: "安装中", extracting: "安装中",
  done: "完成", complete: "完成", completed: "完成", success: "完成", finished: "完成",
  error: "失败", failed: "失败", fail: "失败",
  cancelled: "已取消", canceled: "已取消",
};
const INSTALL_TYPE_INFO = {
  portable: { label: "便携版", note: "便携版：解压到安装目录即可使用，不写注册表，删除文件夹即卸载。" },
  silent: { label: "静默安装", note: "静默安装：将以静默参数运行官方安装程序，全程无需手动点击。" },
  wizard: { label: "需向导安装", note: "需向导安装：下载完成后会打开官方安装向导，请按向导提示完成安装（安装目录已为你预填好，如向导允许修改请保持一致）。" },
};

/* ---------------- 状态 ---------------- */

let catalog = { version: "", generated: "", apps: [] };
let apps = [];
let appById = new Map();
let catalogLoadError = "";
let settings = { defaultDir: "", mirrorMode: "auto", mirror: "" };
let installed = {};
let mirrors = [];
let page = "discover";
let query = "";
let updates = new Map();       // id -> {latestVersion, hasUpdate, error}
let tasks = [];                // 下载历史（前端内存）
let activeTask = null;
let drawerAppId = null;
let speedResults = [];         // [{name, prefix, ms, ok}]
let speedTesting = false;
let checkingUpdates = false;
let appVersion = APP_VERSION;
let appPortable = null;        // true 便携版 / false 安装版 / null 未知（预览）
let selfUpdate = null;         // 后端 check_self_update 结果
let selfUpdateBusy = false;    // 检查或下载中
let selfUpdateDir = "";        // 便携版更新包所在文件夹
let barHideTimer = null;
let uninstalling = new Set();  // 正在卸载的软件 id
let uninstallTarget = null;    // 卸载弹窗当前软件 {app, force}
let previewInstallTimer = null;

/* ---------------- 工具 ---------------- */

function esc(s) {
  return String(s == null ? "" : s)
    .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;").replace(/'/g, "&#39;");
}

function fmtStars(n) {
  n = Number(n) || 0;
  if (n >= 10000) return (n / 10000).toFixed(1).replace(/\.0$/, "") + "万";
  return n.toLocaleString("zh-CN");
}

function fmtSize(bytes) {
  const b = Number(bytes) || 0;
  if (!b) return "大小未知";
  if (b >= 1024 * 1024 * 1024) return (b / 1024 / 1024 / 1024).toFixed(2) + " GB";
  if (b >= 1024 * 1024) return (b / 1024 / 1024).toFixed(1) + " MB";
  if (b >= 1024) return (b / 1024).toFixed(0) + " KB";
  return b + " B";
}

function fmtSpeed(bytesPerSec) {
  const b = Number(bytesPerSec) || 0;
  if (!b) return "";
  if (b >= 1024 * 1024) return (b / 1024 / 1024).toFixed(1) + " MB/s";
  if (b >= 1024) return (b / 1024).toFixed(0) + " KB/s";
  return b.toFixed(0) + " B/s";
}

function fmtVersion(v) {
  if (!v) return "版本未知";
  const s = String(v);
  return /^v/i.test(s) ? s : "v" + s;
}

function fmtDate(ts) {
  if (!ts) return "";
  const d = typeof ts === "number" ? new Date(ts) : new Date(ts);
  if (isNaN(d.getTime())) return String(ts);
  const p = (x) => String(x).padStart(2, "0");
  return d.getFullYear() + "-" + p(d.getMonth() + 1) + "-" + p(d.getDate()) + " " + p(d.getHours()) + ":" + p(d.getMinutes());
}

function installType(app) {
  const t = app && app.install && app.install.type ? String(app.install.type).toLowerCase() : "";
  if (t.includes("portable") || t.includes("便携")) return "portable";
  if (t.includes("wizard") || t.includes("向导") || t.includes("manual")) return "wizard";
  if (t.includes("silent") || t.includes("静默") || t.includes("installer") || t.includes("setup")) return "silent";
  return t || "portable";
}

function isInstalled(id) { return !!installed[id]; }

function hasUpdate(id) {
  const u = updates.get(id);
  return !!(u && u.hasUpdate);
}

function appCategory(app) {
  const raw = String(app.category || "");
  if (CATEGORIES.includes(raw)) return raw;
  const lower = raw.toLowerCase();
  for (const cat of CATEGORIES) {
    if (CATEGORY_KEYWORDS[cat].some((k) => lower.includes(k.toLowerCase()))) return cat;
  }
  return raw || "其他";
}

function defaultDirFor(app) {
  const base = String(settings.defaultDir || "").replace(/[\\/]+$/, "");
  if (!base) return app.name;
  return base + "\\" + app.name;
}

function iconHTML(app, cls) {
  const letter = esc(String(app.name || "?").trim().charAt(0).toUpperCase() || "?");
  const img = app.icon
    ? '<img src="' + esc(app.icon) + '" alt="" loading="lazy">'
    : "";
  return '<div class="app-icon ' + (cls || "") + '"><span class="icon-letter">' + letter + "</span>" + img + "</div>";
}

function toast(msg) {
  const stack = $("#toastStack");
  const el = document.createElement("div");
  el.className = "toast";
  el.textContent = msg;
  stack.appendChild(el);
  while (stack.children.length > 3) stack.firstChild.remove();
  setTimeout(() => {
    el.classList.add("leaving");
    setTimeout(() => el.remove(), 480);
  }, 3200);
}

function errText(e) {
  if (!e) return "未知错误";
  return typeof e === "string" ? e : (e.message || String(e));
}

/* ---------------- 数据加载 ---------------- */

async function loadData() {
  if (invoke) {
    const [cat, state] = await Promise.all([invoke("get_catalog"), invoke("get_state")]);
    catalog = cat || catalog;
    applyState(state);
  } else {
    // 浏览器预览降级：真实目录文件 + 内置示例 state（不冒充目录数据）
    try {
      const res = await fetch("catalog.json");
      if (!res.ok) throw new Error("HTTP " + res.status);
      catalog = await res.json();
    } catch (e) {
      catalog = { version: "", generated: "", apps: [] };
      catalogLoadError = "预览模式未找到 catalog.json（" + errText(e) + "）。目录文件就绪后刷新即可看到真实软件列表；正式版由应用内置目录加载。";
    }
    applyState({
      settings: { defaultDir: "D:\\开源软件", mirrorMode: "auto", mirror: "" },
      installed: {},
      mirrors: [
        { name: "直连 GitHub", prefix: "" },
        { name: "镜像线路 A（预览示例）", prefix: "https://example.invalid/" },
        { name: "镜像线路 B（预览示例）", prefix: "https://example.invalid/" },
      ],
    });
  }
  apps = Array.isArray(catalog.apps) ? catalog.apps.slice() : [];
  appById = new Map(apps.map((a) => [a.id, a]));
}

function applyState(state) {
  if (!state) return;
  if (state.settings) {
    settings = {
      defaultDir: state.settings.defaultDir || "",
      mirrorMode: state.settings.mirrorMode === "manual" ? "manual" : "auto",
      mirror: state.settings.mirror || "",
    };
  }
  installed = state.installed || {};
  if (state.appVersion) appVersion = String(state.appVersion);
  if (typeof state.portable === "boolean") appPortable = state.portable;
  if (Array.isArray(state.mirrors)) mirrors = state.mirrors;
}

async function refreshState() {
  if (!invoke) return;
  try {
    applyState(await invoke("get_state"));
  } catch (e) { /* 刷新失败保持现有状态，下一次操作会再同步 */ }
}

/* ---------------- 渲染：导航 / 胶囊 / 工具栏 ---------------- */

function navCount(p) {
  if (p === "discover") return apps.length;
  if (p === "installed") return Object.keys(installed).length;
  if (p === "downloads") return tasks.length;
  if (p === "settings") return null;
  return apps.filter((a) => appCategory(a) === p).length;
}

function renderNav() {
  const nav = $("#nav");
  nav.querySelectorAll(".nav-item,.nav-sep").forEach((el) => el.remove());
  for (const item of NAV_ITEMS) {
    if (item.sep) {
      const sep = document.createElement("div");
      sep.className = "nav-sep";
      nav.appendChild(sep);
      continue;
    }
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "nav-item" + (page === item.page ? " active" : "");
    btn.dataset.page = item.page;
    const count = navCount(item.page);
    btn.innerHTML =
      '<svg viewBox="0 0 24 24" aria-hidden="true">' + ICONS[item.icon] + "</svg>" +
      '<span class="nav-label">' + esc(item.label) + "</span>" +
      (count == null ? "" : '<span class="nav-badge">' + count + "</span>");
    btn.addEventListener("click", () => {
      if (item.page === "settings") { openSettings(); return; }
      page = item.page;
      renderAll();
    });
    nav.appendChild(btn);
  }
  $("#sidebarFoot").textContent = catalog.generated
    ? "目录更新于 " + fmtDate(catalog.generated)
    : "软件来自 GitHub 开源项目";
  requestAnimationFrame(moveLens);
}

function moveLens() {
  const lens = $("#navLens");
  const active = $("#nav .nav-item.active");
  if (!active) { lens.style.opacity = "0"; return; }
  lens.style.opacity = "1";
  lens.style.height = active.offsetHeight + "px";
  lens.style.transform = "translateY(" + active.offsetTop + "px)";
}

function renderChips() {
  const wrap = $("#chips");
  const show = page !== "installed" && page !== "downloads";
  wrap.style.display = show ? "" : "none";
  if (!show) return;
  const items = [{ page: "discover", label: "全部热门" }].concat(
    CATEGORIES.map((c) => ({ page: c, label: c }))
  );
  wrap.innerHTML = items.map((it) =>
    '<button type="button" class="chip' + (page === it.page ? " active" : "") +
    '" data-chip="' + esc(it.page) + '" role="tab" aria-selected="' + (page === it.page) + '">' +
    esc(it.label) + "</button>"
  ).join("");
  wrap.querySelectorAll("[data-chip]").forEach((el) => {
    el.addEventListener("click", () => { page = el.dataset.chip; renderAll(); });
  });
}

function renderToolbar() {
  const modeText = settings.mirrorMode === "manual"
    ? (settings.mirror || "手动选择")
    : "自动测速" + (settings.mirror ? " · " + settings.mirror : "");
  $("#mirrorPillText").textContent = modeText;
  $("#toolbarDirText").textContent = settings.defaultDir || "未设置默认目录";
  $("#toolbarDir").title = "默认安装目录：" + (settings.defaultDir || "未设置");
  $("#previewBadge").hidden = !isPreview;
}

/* ---------------- 渲染：主区 ---------------- */

function visibleApps() {
  let list = apps.slice();
  if (page !== "discover" && page !== "installed" && page !== "downloads") {
    list = list.filter((a) => appCategory(a) === page);
  }
  if (query) {
    const q = query.toLowerCase();
    list = list.filter((a) =>
      [a.name, a.desc, a.repo, a.category].some((f) => String(f || "").toLowerCase().includes(q))
    );
  }
  list.sort((a, b) => (Number(b.stars) || 0) - (Number(a.stars) || 0));
  return list;
}

function cardActionHTML(app) {
  if (activeTask && activeTask.id === app.id && activeTask.status === "running") {
    return '<button type="button" class="btn btn-neutral" disabled>安装中…</button>';
  }
  if (uninstalling.has(app.id)) {
    return '<button type="button" class="btn btn-neutral" disabled>卸载中…</button>';
  }
  if (isInstalled(app.id)) {
    const main = hasUpdate(app.id)
      ? '<button type="button" class="btn btn-primary btn-small" data-action="install" data-id="' + esc(app.id) + '">更新</button>'
      : '<button type="button" class="btn btn-neutral btn-small" data-action="open" data-id="' + esc(app.id) + '">打开</button>';
    return '<span class="card-actions">' + main +
      '<button type="button" class="btn btn-danger-outline btn-small" data-action="uninstall" data-id="' + esc(app.id) + '">卸载</button></span>';
  }
  return '<button type="button" class="btn btn-primary" data-action="install" data-id="' + esc(app.id) + '">一键安装</button>';
}

function cardHTML(app, idx) {
  const type = installType(app);
  const tags = ['<span class="tag">' + esc(appCategory(app)) + "</span>"];
  if (app.trending) tags.push('<span class="tag tag-trending">近期热门 ' + esc(app.trending) + "</span>");
  if (type === "wizard" && !isInstalled(app.id)) tags.push('<span class="tag tag-wizard">需向导安装</span>');
  if (isInstalled(app.id)) {
    tags.push('<span class="tag tag-installed">' + (hasUpdate(app.id) ? "有更新" : "已安装") + "</span>");
  }
  return (
    '<article class="card" data-card="' + esc(app.id) + '" style="animation-delay:' + Math.min(idx * 35, 420) + 'ms" tabindex="0" role="button" aria-label="' + esc(app.name) + ' 详情">' +
      '<div class="card-top">' + iconHTML(app) +
        "<div><div class=\"card-name\">" + esc(app.name) + "</div>" +
        '<div class="card-stars"><span class="star">★</span> ' + fmtStars(app.stars) + "</div></div>" +
      "</div>" +
      '<p class="card-desc">' + esc(app.desc || "") + "</p>" +
      '<div class="card-meta">' + tags.join("") + "</div>" +
      '<div class="card-foot"><span class="meta-text">' + esc(fmtVersion(app.version)) + " · " +
        esc(fmtSize(app.asset && app.asset.size)) + "</span>" + cardActionHTML(app) + "</div>" +
    "</article>"
  );
}

function renderGrid() {
  const list = visibleApps();
  const grid = $("#grid");
  const empty = $("#gridEmpty");
  grid.innerHTML = list.map(cardHTML).join("");
  if (list.length === 0) {
    empty.hidden = false;
    if (catalogLoadError && apps.length === 0) {
      empty.innerHTML = '<div class="empty-title">目录还没就绪</div><p class="empty-text">' + esc(catalogLoadError) + "</p>";
    } else if (query) {
      empty.innerHTML = '<div class="empty-title">没有找到「' + esc(query) + '」</div><p class="empty-text">换个关键词试试，或清空搜索查看全部软件。</p>';
    } else {
      empty.innerHTML = '<div class="empty-title">这个分类暂时没有软件</div><p class="empty-text">目录更新后这里会自动出现新收录的软件。</p>';
    }
  } else {
    empty.hidden = true;
  }
}

function renderInstalled() {
  const wrap = $("#installedList");
  const ids = Object.keys(installed);
  if (ids.length === 0) {
    wrap.innerHTML = '<div class="empty-card" style="box-shadow:none;border:none;background:none">' +
      '<div class="empty-title">还没有安装任何软件</div>' +
      '<p class="empty-text">去「热门发现」挑一款，一键安装后会出现在这里。</p></div>';
    return;
  }
  wrap.innerHTML = ids.map((id) => {
    const app = appById.get(id) || { id: id, name: id, desc: "" };
    const rec = installed[id] || {};
    const upd = updates.get(id);
    const updText = upd && upd.hasUpdate
      ? " · 有新版本 " + fmtVersion(upd.latestVersion)
      : "";
    return (
      '<div class="list-row">' + iconHTML(app) +
        '<div class="list-main"><div class="list-name">' + esc(app.name) + "</div>" +
        '<div class="list-sub">' + esc(fmtVersion(rec.version || app.version)) + esc(updText) +
        " · " + esc(rec.dir || "") +
        (rec.installedAt ? " · 安装于 " + esc(fmtDate(rec.installedAt)) : "") + "</div></div>" +
        (upd && upd.hasUpdate
          ? '<button type="button" class="btn btn-primary btn-small" data-action="install" data-id="' + esc(id) + '">更新</button>'
          : "") +
        '<div class="list-actions">' +
          '<button type="button" class="btn-row-neutral" data-action="open" data-id="' + esc(id) + '">打开</button>' +
          '<button type="button" class="btn-row-neutral" data-action="open-dir" data-id="' + esc(id) + '">打开目录</button>' +
          '<button type="button" class="btn-row-neutral" data-action="check-update" data-id="' + esc(id) + '">检查更新</button>' +
          (uninstalling.has(id)
            ? '<button type="button" class="btn-row-neutral btn-row-danger" disabled>卸载中…</button>'
            : '<button type="button" class="btn-row-neutral btn-row-danger" data-action="uninstall" data-id="' + esc(id) + '">卸载</button>') +
        "</div></div>"
    );
  }).join("");
}

function taskStatusPill(task) {
  if (task.status === "running") return '<span class="status-pill running">' + esc(task.phase) + " " + Math.round(task.percent) + "%</span>";
  if (task.status === "done") return '<span class="status-pill ok">已完成</span>';
  if (task.status === "cancelled") return '<span class="status-pill">已取消</span>';
  return '<span class="status-pill fail">失败</span>';
}

function renderDownloads() {
  const wrap = $("#downloadsList");
  if (tasks.length === 0) {
    wrap.innerHTML = '<div class="empty-card" style="box-shadow:none;border:none;background:none">' +
      '<div class="empty-title">暂无下载任务</div>' +
      '<p class="empty-text">安装软件时，下载进度会显示在这里和屏幕底部的浮动条上。</p></div>';
    return;
  }
  wrap.innerHTML = tasks.slice().reverse().map((task) => {
    const app = appById.get(task.id) || { id: task.id, name: task.name };
    const sub = [fmtDate(task.startedAt), task.dir, task.message].filter(Boolean).join(" · ");
    return (
      '<div class="list-row">' + iconHTML(app) +
        '<div class="list-main"><div class="list-name">' + esc(task.name) + "</div>" +
        '<div class="list-sub">' + esc(sub) + "</div></div>" +
        taskStatusPill(task) +
        (task.status === "running"
          ? '<div class="list-actions"><button type="button" class="btn-row-neutral btn-row-danger" data-action="cancel" data-id="' + esc(task.id) + '">取消</button></div>'
          : "") +
      "</div>"
    );
  }).join("");
}

function renderMain() {
  const titles = { discover: "热门发现", installed: "已安装", downloads: "下载管理" };
  let title = titles[page] || page;
  let sub = "";
  if (query && page !== "installed" && page !== "downloads") {
    title = "搜索结果";
    sub = "「" + query + "」共找到 " + visibleApps().length + " 款软件";
  } else if (page === "discover") {
    sub = "共 " + apps.length + " 款精选开源软件，按星标热度排序" +
      (catalog.generated ? " · 目录更新于 " + fmtDate(catalog.generated) : "");
  } else if (page === "installed") {
    sub = "已安装 " + Object.keys(installed).length + " 款软件";
  } else if (page === "downloads") {
    sub = tasks.length ? "共 " + tasks.length + " 条安装记录（本次运行）" : "安装记录会显示在这里";
  } else {
    sub = page + " · 共 " + visibleApps().length + " 款";
  }
  $("#mainTitle").textContent = title;
  $("#mainSub").textContent = sub;
  $("#gridSection").hidden = page === "installed" || page === "downloads";
  $("#installedSection").hidden = page !== "installed";
  $("#downloadsSection").hidden = page !== "downloads";
  $("#checkUpdatesBtn").style.display = page === "downloads" ? "none" : "";
  $("#mainFoot").textContent = isPreview
    ? "预览模式：当前为浏览器降级预览，安装与测速为模拟效果；正式版在应用内完成真实下载、校验与安装。"
    : "软件来自 GitHub 开源项目，下载后会先校验 SHA-256 再安装。";
  if (page === "installed") renderInstalled();
  else if (page === "downloads") renderDownloads();
  else renderGrid();
}

function renderAll() {
  renderNav();
  renderChips();
  renderToolbar();
  renderMain();
}

/* ---------------- 详情抽屉 ---------------- */

function openDrawer(appId) {
  const app = appById.get(appId);
  if (!app) return;
  drawerAppId = appId;
  renderDrawer();
  showScrim(true);
  const drawer = $("#drawer");
  drawer.classList.add("open");
  drawer.setAttribute("aria-hidden", "false");
}

function closeDrawer() {
  drawerAppId = null;
  const drawer = $("#drawer");
  drawer.classList.remove("open");
  drawer.setAttribute("aria-hidden", "true");
  if (!$("#settingsDrawer").classList.contains("open")) showScrim(false);
}

function renderDrawer() {
  const app = appById.get(drawerAppId);
  if (!app) return;
  const type = installType(app);
  const typeInfo = INSTALL_TYPE_INFO[type] || { label: type, note: "安装类型：" + type };
  const rec = installed[app.id];
  const upd = updates.get(app.id);
  const repoText = String(app.repo || "").replace(/^https?:\/\/(www\.)?github\.com\//, "");
  const dirValue = rec && rec.dir ? rec.dir : defaultDirFor(app);

  let mainBtn;
  if (activeTask && activeTask.id === app.id && activeTask.status === "running") {
    mainBtn = '<button type="button" class="btn btn-primary btn-large" disabled>安装中…</button>';
  } else if (rec && upd && upd.hasUpdate) {
    mainBtn = '<button type="button" class="btn btn-primary btn-large" data-drawer-action="install">更新到 ' + esc(fmtVersion(upd.latestVersion)) + "</button>";
  } else if (rec) {
    mainBtn = '<button type="button" class="btn btn-primary btn-large" data-drawer-action="open">打开软件</button>';
  } else {
    mainBtn = '<button type="button" class="btn btn-primary btn-large" data-drawer-action="install">一键安装</button>';
  }

  $("#drawerBody").innerHTML =
    '<div class="drawer-top"><div class="detail-head" style="margin:0">' + iconHTML(app, "large") +
      "<div><div class=\"detail-name\">" + esc(app.name) + "</div>" +
      '<div class="detail-stars"><span class="star">★</span> ' + fmtStars(app.stars) +
      (app.starsDate ? " · 星标数据 " + esc(fmtDate(app.starsDate)) : "") +
      (app.trending ? " · 近期热门 " + esc(app.trending) : "") + "</div></div></div>" +
      '<button class="icon-btn" type="button" data-drawer-action="close" aria-label="关闭详情">' +
      '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18"/></svg></button></div>' +
    '<p class="detail-desc" style="margin-top:16px">' + esc(app.desc || "") + "</p>" +
    '<div class="info-grid">' +
      infoCell("版本", fmtVersion(app.version)) +
      infoCell("大小", fmtSize(app.asset && app.asset.size)) +
      infoCell("分类", appCategory(app)) +
      infoCell("许可证", app.license || "未标注") +
      '<div class="info-cell"><div class="info-key">仓库</div>' +
        (app.repo
          ? '<div class="info-val link" data-drawer-action="repo" title="' + esc(app.repo) + '">' + esc(repoText || app.repo) + "</div>"
          : '<div class="info-val">—</div>') + "</div>" +
      (app.homepage
        ? '<div class="info-cell"><div class="info-key">主页</div><div class="info-val link" data-drawer-action="homepage" title="' + esc(app.homepage) + '">' + esc(String(app.homepage).replace(/^https?:\/\//, "")) + "</div></div>"
        : infoCell("安装类型", typeInfo.label)) +
    "</div>" +
    '<div class="drawer-section"><div class="drawer-section-title">安装方式</div>' +
      '<div class="install-type-note"><b>' + esc(typeInfo.label) + "</b>　" + esc(typeInfo.note.replace(/^[^：]+：/, "")) + "</div></div>" +
    '<div class="drawer-section"><div class="drawer-section-title">安装目录</div>' +
      '<div class="dir-row"><input class="text-input" id="drawerDirInput" type="text" spellcheck="false" value="' + esc(dirValue) + '">' +
      '<button class="btn btn-ghost" type="button" data-drawer-action="pick-dir">选择…</button></div>' +
      (rec ? '<p class="setting-hint">已安装版本 ' + esc(fmtVersion(rec.version || app.version)) + (rec.installedAt ? " · 安装于 " + esc(fmtDate(rec.installedAt)) : "") + "</p>" : "") +
    "</div>" +
    '<div class="drawer-actions">' + mainBtn +
      (rec
        ? '<div class="drawer-actions-row">' +
            (upd && upd.hasUpdate
              ? '<button type="button" class="btn btn-ghost" data-drawer-action="open">打开软件</button>'
              : "") +
            '<button type="button" class="btn btn-ghost" data-drawer-action="open-dir">打开目录</button>' +
            (uninstalling.has(app.id)
              ? '<button type="button" class="btn btn-danger-ghost" disabled>卸载中…</button>'
              : '<button type="button" class="btn btn-danger-ghost" data-drawer-action="uninstall">卸载</button>') +
          "</div>"
        : "") +
    "</div>";

  $("#drawerBody").querySelectorAll("[data-drawer-action]").forEach((el) => {
    el.addEventListener("click", () => handleDrawerAction(el.dataset.drawerAction, el));
  });
}

function infoCell(key, val) {
  return '<div class="info-cell"><div class="info-key">' + esc(key) + '</div><div class="info-val" title="' + esc(val) + '">' + esc(val) + "</div></div>";
}

async function handleDrawerAction(action, el) {
  const app = appById.get(drawerAppId);
  if (action === "close") { closeDrawer(); return; }
  if (!app) return;
  if (action === "repo") openExternal(app.repo);
  else if (action === "homepage") openExternal(app.homepage);
  else if (action === "open") launchApp(app);
  else if (action === "open-dir") openDirOf(app);
  else if (action === "uninstall") openUninstallModal(app);
  else if (action === "pick-dir") {
    const picked = await pickDirectory();
    if (picked) $("#drawerDirInput").value = picked;
  } else if (action === "install") {
    const dir = $("#drawerDirInput").value.trim() || defaultDirFor(app);
    closeDrawer();
    startInstall(app, dir);
  }
}

/* ---------------- 设置浮层 ---------------- */

function openSettings() {
  renderSettings();
  showScrim(true);
  const d = $("#settingsDrawer");
  d.classList.add("open");
  d.setAttribute("aria-hidden", "false");
}

function closeSettings() {
  const d = $("#settingsDrawer");
  d.classList.remove("open");
  d.setAttribute("aria-hidden", "true");
  if (!$("#drawer").classList.contains("open")) showScrim(false);
}

function showScrim(show) {
  const scrim = $("#scrim");
  if (show) {
    scrim.hidden = false;
    requestAnimationFrame(() => scrim.classList.add("show"));
  } else {
    scrim.classList.remove("show");
    setTimeout(() => { scrim.hidden = true; }, 360);
  }
}

function renderSettings() {
  $("#settingsDirInput").value = settings.defaultDir || "";
  document.querySelectorAll("#mirrorModeSeg button").forEach((btn) => {
    const selected = btn.dataset.mode === settings.mirrorMode;
    btn.classList.toggle("selected", selected);
    btn.setAttribute("aria-checked", String(selected));
  });
  const select = $("#mirrorSelect");
  select.innerHTML = mirrors.map((m) =>
    '<option value="' + esc(m.name) + '"' + (m.name === settings.mirror ? " selected" : "") + ">" + esc(m.name) + "</option>"
  ).join("");
  select.disabled = settings.mirrorMode !== "manual";
  renderMirrorList();
  renderSelfUpdate();
}

function renderMirrorList() {
  const wrap = $("#mirrorList");
  const fastest = speedResults.filter((r) => r.ok && r.ms != null)
    .reduce((best, r) => (best == null || r.ms < best.ms ? r : best), null);
  const list = mirrors.map((m) => {
    const r = speedResults.find((x) => x.name === m.name);
    let msHTML = '<span class="mirror-ms">未测速</span>';
    if (speedTesting && !r) msHTML = '<span class="mirror-ms">测速中…</span>';
    else if (r && r.ok && r.ms != null) {
      msHTML = '<span class="mirror-ms' + (fastest && fastest.name === m.name ? " fast" : "") + '">' +
        Math.round(r.ms) + " ms" + (fastest && fastest.name === m.name ? " · 最快" : "") + "</span>";
    } else if (r) msHTML = '<span class="mirror-ms bad">不可用</span>';
    const selected = settings.mirrorMode === "manual" && settings.mirror === m.name;
    return '<div class="mirror-row' + (settings.mirrorMode === "manual" ? " selectable" : "") +
      (selected ? " selected" : "") + '" data-mirror="' + esc(m.name) + '">' +
      '<span class="mirror-name">' + esc(m.name) + "</span>" +
      '<span class="mirror-prefix" title="' + esc(m.prefix || "直连") + '">' + esc(m.prefix || "直连") + "</span>" +
      msHTML + "</div>";
  }).join("");
  wrap.innerHTML = list || '<p class="setting-hint">暂无镜像线路。</p>';
  wrap.querySelectorAll("[data-mirror]").forEach((row) => {
    row.addEventListener("click", () => {
      if (settings.mirrorMode !== "manual") return;
      settings.mirror = row.dataset.mirror;
      saveSettings();
      renderSettings();
      renderToolbar();
    });
  });
}

let saveTimer = null;
function saveSettings() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(async () => {
    if (!invoke) { toast("设置已保存（预览模式）"); return; }
    try {
      await invoke("save_settings", { settings: settings });
      toast("设置已保存");
    } catch (e) {
      toast("保存设置失败：" + errText(e));
    }
  }, 350);
}

async function runSpeedTest() {
  if (speedTesting) return;
  speedTesting = true;
  const btn = $("#speedTestBtn");
  btn.disabled = true;
  btn.textContent = "测速中…";
  renderMirrorList();
  try {
    if (invoke) {
      speedResults = await invoke("speed_test");
    } else {
      await new Promise((r) => setTimeout(r, 900));
      speedResults = mirrors.map((m, i) => ({
        name: m.name, prefix: m.prefix,
        ms: 90 + i * 160 + Math.round(Math.random() * 120), ok: true,
      }));
      toast("测速完成（预览模拟数据）");
    }
  } catch (e) {
    toast("测速失败：" + errText(e));
  } finally {
    speedTesting = false;
    btn.disabled = false;
    btn.textContent = "测速";
    renderMirrorList();
  }
}


/* ---------------- 软件自更新（设置页） ---------------- */

function renderSelfUpdate() {
  const cur = $("#selfUpdateCurrent");
  if (!cur) return;
  cur.textContent = fmtVersion(appVersion);
  $("#aboutVersion").textContent = fmtVersion(appVersion);
  $("#selfUpdateMode").textContent =
    appPortable === true ? " · 便携版" : appPortable === false ? " · 安装版" : "";
  const statusEl = $("#selfUpdateStatus");
  const notesEl = $("#selfUpdateNotes");
  const checkBtn = $("#selfUpdateCheckBtn");
  const nowBtn = $("#selfUpdateNowBtn");
  const cancelBtn = $("#selfUpdateCancelBtn");
  const openDirBtn = $("#selfUpdateOpenDirBtn");
  checkBtn.disabled = selfUpdateBusy;
  checkBtn.textContent = selfUpdateBusy && !selfUpdateDownloading ? "检查中…" : "检查更新";
  cancelBtn.hidden = !selfUpdateDownloading;
  openDirBtn.hidden = !selfUpdateDir;

  if (!selfUpdate) {
    statusEl.className = "update-status";
    statusEl.textContent = isPreview
      ? "预览模式无法联网检查更新，正式版中可在此一键更新。"
      : "点击「检查更新」查看是否有新版本。";
    notesEl.hidden = true;
    nowBtn.hidden = true;
    return;
  }
  const u = selfUpdate;
  const kind =
    u.status === "up-to-date" || u.status === "installing" || u.status === "portable-downloaded"
      ? " ok"
      : u.status === "update-available"
        ? " has-update"
        : u.status === "cancelled"
          ? ""
          : " bad";
  statusEl.className = "update-status" + kind;
  let text = u.message || "";
  if (u.status === "update-available" && u.asset) {
    text += " · 安装包 " + fmtSize(u.asset.size) +
      (u.asset.hasDigest ? " · 将校验 SHA-256" : " · 未校验（Release 未提供校验值，仅核对大小）") +
      (u.portable ? " · 便携版需手动替换" : " · 将静默覆盖安装并自动重启");
  }
  if ((u.status === "installing" || u.status === "portable-downloaded") && u.verified === false) {
    text += "（未校验）";
  }
  statusEl.textContent = text;
  if (u.notes) {
    notesEl.hidden = false;
    notesEl.textContent = u.notes;
  } else {
    notesEl.hidden = true;
  }
  nowBtn.hidden = !(u.status === "update-available" && !selfUpdateBusy);
  nowBtn.textContent = u.portable ? "下载新版便携包" : "立即更新";
}

let selfUpdateDownloading = false;

async function checkSelfUpdate() {
  if (selfUpdateBusy) return;
  if (!invoke) {
    toast("预览模式无法联网检查更新");
    renderSelfUpdate();
    return;
  }
  selfUpdateBusy = true;
  selfUpdateDir = "";
  renderSelfUpdate();
  try {
    selfUpdate = await invoke("check_self_update");
    if (selfUpdate && selfUpdate.currentVersion) appVersion = String(selfUpdate.currentVersion);
    if (selfUpdate && typeof selfUpdate.portable === "boolean") appPortable = selfUpdate.portable;
    if (selfUpdate && selfUpdate.status === "update-available") {
      toast("发现新版本 " + fmtVersion(selfUpdate.latestVersion));
    }
  } catch (e) {
    selfUpdate = { status: "network-error", message: "检查更新失败：" + errText(e) + "。无法确认是否为最新版本，请稍后重试。" };
  } finally {
    selfUpdateBusy = false;
    renderSelfUpdate();
  }
}

async function startSelfUpdate() {
  if (selfUpdateBusy || !invoke) return;
  selfUpdateBusy = true;
  selfUpdateDownloading = true;
  selfUpdateDir = "";
  const prog = $("#selfUpdateProgress");
  prog.hidden = false;
  $("#selfUpdateProgressFill").style.width = "0%";
  $("#selfUpdatePhase").textContent = "准备中";
  $("#selfUpdateSpeed").textContent = "";
  $("#selfUpdatePercent").textContent = "";
  renderSelfUpdate();
  try {
    const res = await invoke("download_self_update");
    selfUpdate = res || { status: "error", message: "更新失败：后端无返回" };
    if (selfUpdate.dir) selfUpdateDir = selfUpdate.dir;
    if (selfUpdate.status === "installing") {
      toast("正在安装新版，应用即将退出并自动重启");
    } else if (selfUpdate.status === "portable-downloaded") {
      toast("新版便携包已下载，请按提示手动替换");
    } else if (selfUpdate.status === "cancelled") {
      toast("已取消更新");
    }
  } catch (e) {
    selfUpdate = { status: "error", message: "更新失败：" + errText(e) };
  } finally {
    selfUpdateBusy = false;
    selfUpdateDownloading = false;
    if (!selfUpdate || selfUpdate.status !== "installing") prog.hidden = true;
    renderSelfUpdate();
  }
}

async function cancelSelfUpdate() {
  if (!invoke) return;
  try { await invoke("cancel_self_update"); } catch (e) { /* 后端可能已结束 */ }
}

function onSelfUpdateProgress(payload) {
  if (!payload) return;
  const prog = $("#selfUpdateProgress");
  prog.hidden = false;
  $("#selfUpdatePhase").textContent = phaseLabel(payload.phase);
  $("#selfUpdateSpeed").textContent = fmtSpeed(payload.speed);
  const pct = Math.max(0, Math.min(100, Number(payload.percent) || 0));
  $("#selfUpdateProgressFill").style.width = pct + "%";
  $("#selfUpdatePercent").textContent = payload.total > 0 ? Math.round(pct) + "%" : "";
  if (payload.message) $("#selfUpdateStatus").textContent = payload.message;
}

/* ---------------- 通用操作 ---------------- */

async function pickDirectory() {
  if (!invoke) {
    toast("预览模式无法打开文件夹选择，可直接在输入框里修改路径");
    return null;
  }
  try {
    return await invoke("pick_directory");
  } catch (e) {
    toast("选择目录失败：" + errText(e));
    return null;
  }
}

async function openExternal(url) {
  if (!url) return;
  if (!invoke) { window.open(url, "_blank"); return; }
  try { await invoke("open_path", { path: url }); }
  catch (e) { toast("打开链接失败：" + errText(e)); }
}

async function openDirOf(app) {
  const rec = installed[app.id];
  const dir = rec && rec.dir ? rec.dir : defaultDirFor(app);
  if (!invoke) { toast("预览模式：将打开目录 " + dir); return; }
  try { await invoke("open_path", { path: dir }); }
  catch (e) { toast("打开目录失败：" + errText(e)); }
}

async function launchApp(app) {
  if (!invoke) { toast("预览模式：将打开 " + app.name); return; }
  try { await invoke("launch_app", { id: app.id }); }
  catch (e) { toast("打开失败：" + errText(e)); }
}

/* ---------------- 卸载确认弹窗 ---------------- */

function openUninstallModal(app) {
  if (uninstalling.has(app.id)) return;
  const rec = installed[app.id] || {};
  const type = String(rec.installType || (app.install && app.install.type) || "");
  const portable = type.startsWith("portable") || installType(app) === "portable";
  uninstallTarget = { app: app, force: false, busy: false };
  $("#uninstallTitle").textContent = "卸载 " + app.name;
  $("#uninstallText").textContent = portable
    ? "这是便携版，卸载将删除整个安装目录和桌面快捷方式。"
    : "将运行该软件自带的卸载程序（静默卸载），完成后删除桌面快捷方式。";
  $("#uninstallDir").textContent = "安装目录：" + (rec.dir || defaultDirFor(app)) +
    (rec.version ? "　·　版本 " + fmtVersion(rec.version) : "");
  $("#uninstallNote").textContent = portable
    ? "注意：安装目录内的个人数据和配置也会一并删除；目录之外的文件不受影响。"
    : "个人数据说明：软件在 AppData、文档等位置保存的个人数据通常会保留；若安装目录有残留文件，应用会在安全范围内清理或在结果中说明。";
  $("#uninstallError").hidden = true;
  $("#uninstallProgress").hidden = true;
  $("#uninstallActions").hidden = false;
  $("#uninstallFallbackActions").hidden = true;
  $("#uninstallCancelBtn").textContent = "取消";
  $("#uninstallCancelBtn").disabled = false;
  $("#uninstallConfirmBtn").textContent = "确认卸载";
  $("#uninstallConfirmBtn").disabled = false;
  $("#uninstallScrim").hidden = false;
  $("#uninstallConfirmBtn").focus();
}

function closeUninstallModal() {
  if (uninstallTarget && uninstallTarget.busy) return;
  uninstallTarget = null;
  $("#uninstallScrim").hidden = true;
}

function setUninstallBusy(busy, phaseText) {
  if (uninstallTarget) uninstallTarget.busy = busy;
  $("#uninstallProgress").hidden = !busy;
  $("#uninstallCancelBtn").disabled = busy;
  $("#uninstallConfirmBtn").disabled = busy;
  if (busy) {
    $("#uninstallPhase").textContent = phaseText || "正在卸载…";
    $("#uninstallProgressFill").style.width = "15%";
    $("#uninstallPercent").textContent = "";
    $("#uninstallConfirmBtn").textContent = "卸载中…";
  }
}

function showUninstallError(message, showFallback) {
  const err = $("#uninstallError");
  err.hidden = false;
  err.textContent = message;
  $("#uninstallProgress").hidden = true;
  if (showFallback) {
    $("#uninstallActions").hidden = true;
    $("#uninstallFallbackActions").hidden = false;
  } else {
    $("#uninstallActions").hidden = false;
    $("#uninstallFallbackActions").hidden = true;
    $("#uninstallCancelBtn").textContent = "关闭";
    $("#uninstallCancelBtn").disabled = false;
    $("#uninstallConfirmBtn").textContent = "重试卸载";
    $("#uninstallConfirmBtn").disabled = false;
  }
}

async function doUninstall() {
  if (!uninstallTarget || uninstallTarget.busy) return;
  const app = uninstallTarget.app;
  const force = uninstallTarget.force;
  uninstalling.add(app.id);
  setUninstallBusy(true, force ? "正在结束进程并卸载…" : "正在查找卸载程序…");
  renderAll();
  if (drawerAppId === app.id) renderDrawer();
  try {
    let res;
    if (invoke) {
      res = await invoke("uninstall_app", { id: app.id, force: force });
    } else {
      // 预览模拟：不冒充真实卸载
      await new Promise((r) => setTimeout(r, 900));
      delete installed[app.id];
      res = { ok: true, status: "done", message: "已卸载 " + app.name + "（预览模拟）" };
    }
    if (res && res.ok) {
      updates.delete(app.id);
      if (invoke) await refreshState();
      uninstalling.delete(app.id);
      if (uninstallTarget) uninstallTarget.busy = false;
      closeUninstallModal();
      toast(res.message || ("已卸载 " + app.name));
      renderAll();
      if (drawerAppId === app.id) renderDrawer();
      return;
    }
    const status = res && res.status;
    const message = (res && res.message) || "卸载失败";
    uninstalling.delete(app.id);
    if (status === "running" && !force) {
      // 程序运行中：弹窗内二次确认结束进程
      if (uninstallTarget) { uninstallTarget.force = true; uninstallTarget.busy = false; }
      setUninstallBusy(false);
      $("#uninstallProgress").hidden = true;
      $("#uninstallText").textContent = message + "。结束进程可能丢失未保存的数据。";
      $("#uninstallCancelBtn").textContent = "取消";
      $("#uninstallCancelBtn").disabled = false;
      $("#uninstallConfirmBtn").textContent = "结束进程并卸载";
      $("#uninstallConfirmBtn").disabled = false;
      renderAll();
      if (drawerAppId === app.id) renderDrawer();
      return;
    }
    if (uninstallTarget) uninstallTarget.busy = false;
    setUninstallBusy(false);
    // 找不到卸载程序 / 路径校验拒绝：给 Windows 设置、控制面板与仅移除记录的出口
    showUninstallError(message, status === "not-found" || status === "invalid-path");
    toast("卸载未完成：" + app.name);
    renderAll();
    if (drawerAppId === app.id) renderDrawer();
  } catch (e) {
    uninstalling.delete(app.id);
    if (uninstallTarget) uninstallTarget.busy = false;
    setUninstallBusy(false);
    showUninstallError("卸载失败：" + errText(e) + "。已保留已安装状态。", false);
    renderAll();
    if (drawerAppId === app.id) renderDrawer();
  }
}

async function removeRecordOnly() {
  if (!uninstallTarget) return;
  const app = uninstallTarget.app;
  try {
    if (invoke) {
      const res = await invoke("remove_installed_record_cmd", { id: app.id });
      if (res && res.ok === false) throw new Error(res.message || "移除记录失败");
      await refreshState();
      toast(res.message);
    } else {
      delete installed[app.id];
      toast("已移除本应用的安装记录（软件本身未卸载，预览模拟）");
    }
    updates.delete(app.id);
    closeUninstallModal();
    renderAll();
    if (drawerAppId === app.id) renderDrawer();
  } catch (e) {
    toast("移除记录失败：" + errText(e));
  }
}

async function openSystemUninstall(target) {
  if (!invoke) { toast("预览模式：将打开 Windows " + (target === "control" ? "控制面板" : "设置")); return; }
  try {
    const res = await invoke("open_system_uninstall", { target: target });
    if (res && res.ok === false) throw new Error(res.message || "打开失败");
  } catch (e) {
    toast("打开失败：" + errText(e));
  }
}

function onUninstallProgress(payload) {
  if (!payload || !uninstallTarget || payload.id !== uninstallTarget.app.id) return;
  $("#uninstallProgress").hidden = false;
  $("#uninstallPhase").textContent = payload.message || phaseLabel(payload.phase);
  const pct = Math.max(0, Math.min(100, Number(payload.percent) || 0));
  $("#uninstallProgressFill").style.width = pct + "%";
  $("#uninstallPercent").textContent = pct ? Math.round(pct) + "%" : "";
}

async function checkUpdates(manual) {
  if (checkingUpdates) return;
  checkingUpdates = true;
  const btn = $("#checkUpdatesBtn");
  btn.classList.add("spinning");
  try {
    if (invoke) {
      const results = await invoke("check_updates");
      updates = new Map((results || []).map((r) => [r.id, r]));
      const count = (results || []).filter((r) => r.hasUpdate).length;
      if (manual) toast(count ? "发现 " + count + " 个软件有更新" : "已是最新版本");
    } else if (manual) {
      await new Promise((r) => setTimeout(r, 700));
      toast("预览模式：未真正联网检查更新");
    }
    renderAll();
    if (drawerAppId) renderDrawer();
  } catch (e) {
    if (manual) toast("检查更新失败：" + errText(e));
  } finally {
    checkingUpdates = false;
    btn.classList.remove("spinning");
  }
}

/* ---------------- 安装与进度 ---------------- */

function phaseLabel(phase) {
  if (!phase) return "准备中";
  const key = String(phase).toLowerCase();
  return PHASE_LABELS[key] || String(phase);
}

async function startInstall(app, dir) {
  if (activeTask && activeTask.status === "running") {
    toast("已有安装任务进行中，请等它完成");
    return;
  }
  const task = {
    id: app.id, name: app.name, dir: dir,
    phase: "测速选线", percent: 0, speed: 0, message: "",
    status: "running", startedAt: Date.now(),
  };
  tasks.push(task);
  activeTask = task;
  showDownloadBar(task);
  renderAll();

  if (!invoke) {
    simulatePreviewInstall(app, dir, task);
    return;
  }
  try {
    const res = await invoke("install_app", { id: app.id, dir: dir });
    if (task.status === "cancelled") return;
    if (res && res.ok === false) throw new Error(res.message || "安装失败");
    await finishTask(task, true, (res && res.message) || "安装完成");
  } catch (e) {
    if (task.status === "cancelled") return;
    await finishTask(task, false, errText(e));
  }
}

function simulatePreviewInstall(app, dir, task) {
  toast("预览模式：模拟安装 " + app.name);
  const phases = [
    { phase: "测速选线", to: 6 }, { phase: "下载中", to: 82 },
    { phase: "校验中", to: 92 }, { phase: "安装中", to: 100 },
  ];
  let stage = 0;
  clearInterval(previewInstallTimer);
  previewInstallTimer = setInterval(() => {
    if (task.status !== "running") { clearInterval(previewInstallTimer); return; }
    task.phase = phases[stage].phase;
    task.percent = Math.min(phases[stage].to, task.percent + 2 + Math.random() * 5);
    task.speed = task.phase === "下载中" ? (6 + Math.random() * 9) * 1024 * 1024 : 0;
    if (task.percent >= phases[stage].to && stage < phases.length - 1) stage++;
    updateDownloadBar(task);
    if (page === "downloads") renderDownloads();
    if (task.percent >= 100) {
      clearInterval(previewInstallTimer);
      installed[app.id] = {
        version: app.version, dir: dir,
        exePath: dir + "\\" + ((app.install && app.install.exe) || app.name + ".exe"),
        installedAt: Date.now(),
      };
      finishTask(task, true, "安装完成（预览模拟）");
    }
  }, 140);
}

async function finishTask(task, ok, message) {
  task.status = ok ? "done" : "failed";
  task.phase = ok ? "完成" : "失败";
  task.percent = ok ? 100 : task.percent;
  task.speed = 0;
  task.message = message || "";
  updateDownloadBar(task);
  if (invoke) await refreshState();
  if (ok) updates.delete(task.id);
  toast(ok ? task.name + " 安装完成" : task.name + " 安装失败：" + message);
  renderAll();
  if (drawerAppId === task.id) renderDrawer();
  scheduleBarHide(ok ? 2600 : 5200);
}

async function cancelInstall(task) {
  if (!task || task.status !== "running") return;
  task.status = "cancelled";
  task.phase = "已取消";
  task.message = "已取消安装";
  clearInterval(previewInstallTimer);
  updateDownloadBar(task);
  if (invoke) {
    try { await invoke("cancel_install", { id: task.id }); } catch (e) { /* 后端可能已结束 */ }
    await refreshState();
  }
  toast("已取消安装 " + task.name);
  renderAll();
  scheduleBarHide(1600);
}

function showDownloadBar(task) {
  clearTimeout(barHideTimer);
  const bar = $("#downloadBar");
  bar.hidden = false;
  bar.classList.remove("leaving", "done", "failed");
  updateDownloadBar(task);
}

function scheduleBarHide(delay) {
  clearTimeout(barHideTimer);
  barHideTimer = setTimeout(() => {
    const bar = $("#downloadBar");
    bar.classList.add("leaving");
    setTimeout(() => {
      bar.hidden = true;
      bar.classList.remove("leaving");
      if (activeTask && activeTask.status !== "running") activeTask = null;
      renderAll();
    }, 520);
  }, delay);
}

function updateDownloadBar(task) {
  const bar = $("#downloadBar");
  if (bar.hidden) return;
  bar.classList.toggle("done", task.status === "done");
  bar.classList.toggle("failed", task.status === "failed");
  $("#downloadName").textContent = task.name;
  $("#downloadPhase").textContent = task.phase;
  $("#downloadSpeed").textContent = fmtSpeed(task.speed);
  $("#downloadMessage").textContent = task.message ? "· " + task.message : "";
  const pct = Math.max(0, Math.min(100, task.percent || 0));
  $("#progressFill").style.width = pct + "%";
  $("#downloadPercent").textContent = Math.round(pct) + "%";
  const cancelBtn = $("#downloadCancel");
  cancelBtn.textContent = task.status === "running" ? "取消" : "关闭";
}

function onInstallProgress(payload) {
  if (!payload) return;
  const task = tasks.find((t) => t.id === payload.id && t.status === "running") || activeTask;
  if (!task) return;
  task.phase = phaseLabel(payload.phase);
  if (payload.total > 0 && payload.downloaded != null) {
    // 下载阶段按字节算，其余阶段以后端 percent 为准（取较大者避免回退）
    const bytePct = (payload.downloaded / payload.total) * 100;
    task.percent = Math.max(task.percent, Math.min(bytePct, 96));
  }
  if (payload.percent != null) {
    // 约定 percent 为 0–100
    task.percent = Math.max(task.percent, Number(payload.percent) || 0);
  }
  if (task.phase === "完成") task.percent = 100;
  task.speed = payload.speed || 0;
  if (payload.message) task.message = payload.message;
  updateDownloadBar(task);
  if (page === "downloads") renderDownloads();
}

/* ---------------- 事件绑定 ---------------- */

function handleAction(action, id, el) {
  const app = appById.get(id) || { id: id, name: id };
  if (action === "install") startInstall(app, defaultDirFor(app));
  else if (action === "open") launchApp(app);
  else if (action === "open-dir") openDirOf(app);
  else if (action === "uninstall") openUninstallModal(app);
  else if (action === "check-update") checkUpdates(true);
  else if (action === "cancel") cancelInstall(activeTask && activeTask.id === id ? activeTask : tasks.find((t) => t.id === id && t.status === "running"));
}

function bindEvents() {
  // 图标加载失败时移除 img，露出首字母占位（捕获阶段监听，不用内联 onerror，兼容 CSP）
  document.addEventListener("error", (e) => {
    const t = e.target;
    if (t && t.tagName === "IMG" && t.closest && t.closest(".app-icon")) t.remove();
  }, true);

  const search = $("#searchInput");
  search.addEventListener("input", () => {
    query = search.value.trim();
    $("#searchClear").hidden = !query;
    if (query && (page === "installed" || page === "downloads")) page = "discover";
    renderAll();
  });
  $("#searchClear").addEventListener("click", () => {
    search.value = "";
    query = "";
    $("#searchClear").hidden = true;
    renderAll();
    search.focus();
  });

  $("#mirrorPill").addEventListener("click", openSettings);
  $("#checkUpdatesBtn").addEventListener("click", () => checkUpdates(true));
  $("#settingsClose").addEventListener("click", closeSettings);
  $("#scrim").addEventListener("click", () => { closeDrawer(); closeSettings(); });

  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      if (!$("#uninstallScrim").hidden) closeUninstallModal();
      else { closeDrawer(); closeSettings(); }
    }
  });

  // 卸载弹窗
  $("#uninstallCancelBtn").addEventListener("click", closeUninstallModal);
  $("#uninstallCloseBtn").addEventListener("click", closeUninstallModal);
  $("#uninstallConfirmBtn").addEventListener("click", doUninstall);
  $("#uninstallRemoveRecordBtn").addEventListener("click", removeRecordOnly);
  $("#uninstallOpenSettingsBtn").addEventListener("click", () => openSystemUninstall("settings"));
  $("#uninstallOpenControlBtn").addEventListener("click", () => openSystemUninstall("control"));
  $("#uninstallScrim").addEventListener("click", (e) => {
    if (e.target === e.currentTarget) closeUninstallModal();
  });
  window.addEventListener("resize", moveLens);

  // 卡片 / 列表统一委托
  $("#main").addEventListener("click", (e) => {
    const actionEl = e.target.closest("[data-action]");
    if (actionEl) {
      e.stopPropagation();
      handleAction(actionEl.dataset.action, actionEl.dataset.id, actionEl);
      return;
    }
    const card = e.target.closest("[data-card]");
    if (card) openDrawer(card.dataset.card);
  });
  $("#main").addEventListener("keydown", (e) => {
    if (e.key !== "Enter") return;
    const card = e.target.closest && e.target.closest("[data-card]");
    if (card && !e.target.closest("[data-action]")) openDrawer(card.dataset.card);
  });

  // 下载浮动条
  $("#downloadCancel").addEventListener("click", () => {
    if (activeTask && activeTask.status === "running") cancelInstall(activeTask);
    else scheduleBarHide(0);
  });

  // 设置
  $("#settingsDirPick").addEventListener("click", async () => {
    const picked = await pickDirectory();
    if (picked) {
      settings.defaultDir = picked;
      $("#settingsDirInput").value = picked;
      saveSettings();
      renderToolbar();
    }
  });
  $("#settingsDirInput").addEventListener("change", (e) => {
    settings.defaultDir = e.target.value.trim();
    saveSettings();
    renderToolbar();
  });
  document.querySelectorAll("#mirrorModeSeg button").forEach((btn) => {
    btn.addEventListener("click", () => {
      settings.mirrorMode = btn.dataset.mode;
      if (settings.mirrorMode === "manual" && !settings.mirror && mirrors.length) {
        settings.mirror = mirrors[0].name;
      }
      saveSettings();
      renderSettings();
      renderToolbar();
    });
  });
  $("#mirrorSelect").addEventListener("change", (e) => {
    settings.mirror = e.target.value;
    saveSettings();
    renderSettings();
    renderToolbar();
  });
  $("#speedTestBtn").addEventListener("click", runSpeedTest);
  $("#selfUpdateCheckBtn").addEventListener("click", checkSelfUpdate);
  $("#selfUpdateNowBtn").addEventListener("click", startSelfUpdate);
  $("#selfUpdateCancelBtn").addEventListener("click", cancelSelfUpdate);
  $("#selfUpdateOpenDirBtn").addEventListener("click", async () => {
    if (!selfUpdateDir) return;
    if (!invoke) { toast("预览模式：将打开 " + selfUpdateDir); return; }
    try { await invoke("open_path", { path: selfUpdateDir }); }
    catch (e) { toast("打开文件夹失败：" + errText(e)); }
  });
}

/* ---------------- 启动 ---------------- */

async function init() {
  bindEvents();
  try {
    await loadData();
  } catch (e) {
    catalogLoadError = "目录加载失败：" + errText(e);
    toast("目录加载失败，请重启应用重试");
    apps = [];
    appById = new Map();
  }
  renderAll();
  if (listen) {
    try {
      await listen("install-progress", (e) => onInstallProgress(e && e.payload ? e.payload : e));
      await listen("self-update-progress", (e) => onSelfUpdateProgress(e && e.payload ? e.payload : e));
      await listen("uninstall-progress", (e) => onUninstallProgress(e && e.payload ? e.payload : e));
    } catch (e) { /* 事件监听失败不阻塞界面，安装结果仍由 invoke 返回 */ }
  }
  if (invoke && Object.keys(installed).length > 0) {
    // 已装软件静默检查更新（不阻塞首屏，失败不打扰）
    setTimeout(() => checkUpdates(false), 1600);
  }
}

init();
