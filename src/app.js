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
const APP_VERSION = "0.8.0";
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
  { group: "发现" },
  { page: "discover", label: "热门发现", icon: "compass" },
  { page: "bundles", label: "装机套装", icon: "download" },
  { group: "分类" },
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
  { group: "我的" },
  { page: "favorites", label: "我的收藏", icon: "sparkles" },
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
let settings = { defaultDir: "", mirrorMode: "auto", mirror: "", updateMirrorMode: "auto", updateMirror: "" };
let installed = {};
let mirrors = [];
let page = "discover";
let query = "";
let zhOnly = false;        // 只看中文软件筛选
let sortMode = "stars";    // stars|trending|size|updated|name
let filterPortable = false, filterInstalled = false, filterNoWizard = false;
let density = localStorage.getItem("ov-density") || "card";
let themeMode = localStorage.getItem("ov-theme") || "warm";
let glassLevel = Number(localStorage.getItem("ov-glass") || 100);
let catalogMeta = null;
let deadLinks = new Map(); // id -> status（死链巡检结果）
let favorites = new Set(JSON.parse(localStorage.getItem("ov-favorites") || "[]"));
let searchHistory = JSON.parse(localStorage.getItem("ov-search-history") || "[]");
let bundleQueue = null;    // {bundle, ids, idx, results, cancelled}
function saveFavorites() { localStorage.setItem("ov-favorites", JSON.stringify([...favorites])); }
function toggleFavorite(id) {
  if (favorites.has(id)) favorites.delete(id); else favorites.add(id);
  saveFavorites(); renderAll();
  if (drawerAppId === id) renderDrawer();
}
const BUNDLES = [
  { id: "newbie", name: "新手必备套装", desc: "装机第一天就用得上的基础工具",
    ids: ["7-zip", "notepad-plus-plus", "sharex", "ditto", "quicklook", "powertoys", "localsend", "peazip"] },
  { id: "desktop", name: "桌面美化套装", desc: "任务栏、壁纸、窗口与启动器一次配齐",
    ids: ["translucenttb", "rainmeter", "lively-wallpaper", "windhawk", "roundedtb", "glazewm", "seelen-ui"] },
  { id: "gamer", name: "游戏玩家套装", desc: "启动器、Mod 管理、存档备份与超分",
    ids: ["playnite", "heroic", "prism-launcher", "mod-organizer-2", "magpie", "ludusavi"] },
  { id: "ai", name: "AI 工具套装", desc: "本地大模型、AI 客户端与 OCR",
    ids: ["ollama", "cherry-studio", "umi-ocr", "anythingllm", "upscayl"] },
];
let customBundles = [];
try { customBundles = JSON.parse(localStorage.getItem("ov-custom-bundles") || "[]"); } catch (e) { customBundles = []; }
function saveCustomBundles() { localStorage.setItem("ov-custom-bundles", JSON.stringify(customBundles)); }
const ALIAS_KEYWORDS = [
  ["灵动岛", ["灵动岛", "dynamic island", "atoll", "刘海"]],
  ["任务栏", ["任务栏", "taskbar", "translucenttb", "roundedtb"]],
  ["截图", ["截图", "sharex", "snip", "screenshot", "greenshot"]],
  ["录屏", ["录屏", "obs", "screen recorder", "录制"]],
  ["壁纸", ["壁纸", "wallpaper", "lively"]],
  ["剪贴板", ["剪贴板", "ditto", "clipboard", "copyq"]],
  ["启动器", ["启动器", "launcher", "flow launcher", "ueli"]],
  ["模拟器", ["模拟器", "emulator", "pcsx2", "ppsspp", "dolphin"]],
  ["大模型", ["大模型", "ollama", "llm", "本地模型"]],
  ["笔记", ["笔记", "note", "思源", "joplin", "logseq"]],
  ["解压", ["解压", "7-zip", "peazip", "压缩"]],
  ["下载", ["下载", "motrix", "qbittorrent", "aria2"]],
];
const PINYIN = {"工": "gong", "具": "ju", "开": "kai", "器": "qi", "面": "mian", "源": "yuan", "桌": "zhuo", "文": "wen", "图": "tu", "化": "hua", "游": "you", "戏": "xi", "与": "yu", "件": "jian", "发": "fa", "理": "li", "动": "dong", "统": "tong", "端": "duan", "系": "xi", "效": "xiao", "网": "wang", "音": "yin", "率": "lv", "美": "mei", "视": "shi", "辑": "ji", "管": "guan", "频": "pin", "播": "bo", "放": "fang", "通": "tong", "片": "pian", "多": "duo", "中": "zhong", "编": "bian", "模": "mo", "办": "ban", "络": "luo", "学": "xue", "讯": "xun", "习": "xi", "作": "zuo", "代": "dai", "公": "gong", "设": "she", "本": "ben", "计": "ji", "的": "de", "键": "jian", "语": "yu", "用": "yong", "剪": "jian", "影": "ying", "制": "zhi", "台": "tai", "生": "sheng", "平": "ping", "支": "zhi", "客": "ke", "线": "xian", "户": "hu", "持": "chi", "量": "liang", "务": "wu", "载": "zai", "地": "di", "自": "zi", "含": "han", "体": "ti", "索": "suo", "程": "cheng", "言": "yan", "速": "su", "行": "xing", "下": "xia", "一": "yi", "合": "he", "版": "ban", "界": "jie", "替": "ti", "流": "liu", "原": "yuan", "拟": "ni", "式": "shi", "方": "fang", "引": "yin", "盘": "pan", "任": "ren", "栏": "lan", "简": "jian", "终": "zhong", "分": "fen", "态": "tai", "写": "xie", "加": "jia", "码": "ma", "机": "ji", "快": "kuai", "擎": "qing", "数": "shu", "轻": "qing", "成": "cheng", "软": "ruan", "启": "qi", "现": "xian", "标": "biao", "格": "ge", "大": "da", "复": "fu", "形": "xing", "小": "xiao", "库": "ku", "字": "zi", "风": "feng", "灵": "ling", "岛": "dao", "型": "xing", "应": "ying", "官": "guan", "时": "shi", "跨": "kua", "能": "neng", "记": "ji", "运": "yun", "换": "huan", "控": "kong", "全": "quan", "录": "lu", "实": "shi", "存": "cun", "转": "zhuan", "乐": "le", "画": "hua", "电": "dian", "屏": "ping", "包": "bao", "口": "kou", "直": "zhi", "单": "dan", "可": "ke", "板": "ban", "笔": "bi", "窗": "chuang", "幕": "mu", "插": "cha", "览": "lan", "组": "zu", "类": "lei", "安": "an", "强": "qiang", "示": "shi", "手": "shou", "据": "ju", "密": "mi", "增": "zeng", "重": "zhong", "离": "li", "站": "zhan", "三": "san", "备": "bei", "出": "chu", "识": "shi", "切": "qie", "到": "dao", "同": "tong", "天": "tian", "服": "fu", "内": "nei", "鼠": "shu", "险": "xian", "整": "zheng", "装": "zhuang", "优": "you", "高": "gao", "极": "ji", "聊": "liao", "导": "dao", "国": "guo", "产": "chan", "无": "wu", "译": "yi", "经": "jing", "清": "qing", "浏": "liu", "贴": "tie", "提": "ti", "入": "ru", "步": "bu", "析": "xi", "绘": "hui", "云": "yun", "像": "xiang", "典": "dian", "第": "di", "传": "chuan", "免": "mian", "接": "jie", "知": "zhi", "连": "lian", "输": "shu", "查": "cha", "费": "fei", "向": "xiang", "截": "jie", "套": "tao", "命": "ming", "令": "ling", "主": "zhu", "度": "du", "压": "ya", "驱": "qu", "好": "hao", "建": "jian", "词": "ci", "待": "dai", "壁": "bi", "纸": "zhi", "翻": "fan", "并": "bing", "置": "zhi", "色": "se", "调": "diao", "神": "shen", "推": "tui", "看": "kan", "定": "ding", "容": "rong", "页": "ye", "注": "zhu", "玻": "bo", "璃": "li", "上": "shang", "点": "dian", "脑": "nao", "先": "xian", "缩": "suo", "刻": "ke", "显": "xian", "见": "jian", "阅": "yue", "宠": "chong", "续": "xu", "读": "du", "改": "gai", "区": "qu", "搜": "sou", "按": "an", "歌": "ge", "个": "ge", "等": "deng", "题": "ti", "签": "qian", "去": "qu", "级": "ji", "聚": "ju", "日": "ri", "边": "bian", "说": "shuo", "菜": "cai", "精": "jing", "核": "he", "部": "bu", "集": "ji", "打": "da", "表": "biao", "为": "wei", "性": "xing", "即": "ji", "者": "zhe", "磁": "ci", "印": "yin", "批": "pi", "前": "qian", "隐": "yin", "联": "lian", "序": "xu", "弹": "dan", "卓": "zhuo", "档": "dang", "间": "jian", "进": "jin", "协": "xie", "后": "hou", "硬": "ying", "话": "hua", "逆": "ni", "镜": "jing", "媒": "mei", "试": "shi", "别": "bie", "维": "wei", "监": "jian", "节": "jie", "品": "pin", "子": "zi", "框": "kuang", "配": "pei", "局": "ju", "渲": "xuan", "染": "ran", "新": "xin", "空": "kong", "串": "chuan", "卡": "ka", "路": "lu", "构": "gou", "力": "li", "友": "you", "曲": "qu", "双": "shuang", "浮": "fu", "操": "cao", "创": "chuang", "使": "shi", "社": "she", "易": "yi", "钟": "zhong", "私": "si", "法": "fa", "猫": "mao", "微": "wei", "远": "yuan", "互": "hu", "箱": "xiang", "解": "jie", "项": "xiang", "场": "chang", "储": "chu", "架": "jia", "意": "yi", "排": "pai", "会": "hui", "层": "ceng", "链": "lian", "占": "zhan", "预": "yu", "议": "yi", "广": "guang", "告": "gao", "修": "xiu", "测": "ce", "历": "li", "映": "ying", "验": "yan", "明": "ming", "把": "ba", "牌": "pai", "素": "su", "值": "zhi", "夹": "jia", "漫": "man", "古": "gu", "隔": "ge", "投": "tou", "短": "duan", "域": "yu", "关": "guan", "感": "gan", "目": "mu", "找": "zhao", "景": "jing", "家": "jia", "种": "zhong", "超": "chao", "利": "li", "捷": "jie", "反": "fan", "悬": "xuan", "爽": "shuang", "不": "bu", "功": "gong", "份": "fen", "照": "zhao", "算": "suan", "资": "zi", "始": "shi", "更": "geng", "还": "hai", "展": "zhan", "抖": "dou", "书": "shu", "基": "ji", "低": "di", "于": "yu", "帧": "zhen", "变": "bian", "毛": "mao", "做": "zuo", "息": "xi", "防": "fang", "处": "chu", "谱": "pu", "果": "guo", "物": "wu", "老": "lao", "护": "hu", "立": "li", "选": "xuan", "心": "xin", "长": "zhang", "期": "qi", "忆": "yi", "消": "xiao", "兼": "jian", "所": "suo", "里": "li", "论": "lun", "常": "chang", "脚": "jiao", "各": "ge", "虚": "xu", "共": "gong", "万": "wan", "热": "re", "粘": "zhan", "结": "jie", "拖": "tuo", "拽": "zhuai", "史": "shi", "丰": "feng", "富": "fu", "便": "bian", "延": "yan", "段": "duan", "柄": "bing", "番": "fan", "号": "hao", "划": "hua", "顶": "ding", "铺": "pu", "外": "wai", "壳": "ke", "邮": "you", "门": "men", "带": "dai", "布": "bu", "状": "zhuang", "对": "dui", "摄": "she", "哔": "bi", "矢": "shi", "担": "dan", "款": "kuan", "颜": "yan", "专": "zhuan", "在": "zai", "射": "she", "团": "tuan", "队": "dui", "液": "ye", "伴": "ban", "千": "qian", "跑": "pao", "供": "gong", "商": "shang", "取": "qu", "独": "du", "活": "huo", "拆": "chai", "缘": "yuan", "糊": "hu", "事": "shi", "智": "zhi", "策": "ce", "零": "ling", "观": "guan", "审": "shen", "雪": "xue", "助": "zhu", "水": "shui", "思": "si", "块": "kuai", "侧": "ce", "完": "wan", "床": "chuang", "室": "shi", "人": "ren", "巧": "qiao", "参": "can", "烧": "shao", "拦": "lan", "背": "bei", "享": "xiang", "保": "bao", "叉": "cha", "质": "zhi", "茄": "jia", "账": "zhang", "符": "fu", "卸": "xie", "温": "wen", "透": "tou", "右": "you", "都": "dou", "信": "xin", "非": "fei", "环": "huan", "境": "jing", "过": "guo", "车": "che", "需": "xu", "扩": "kuo", "术": "shu", "哩": "li", "剧": "ju", "士": "shi", "略": "lve", "员": "yuan", "头": "tou", "叠": "die", "街": "jie", "移": "yi", "火": "huo", "除": "chu", "狗": "gou", "战": "zhan", "世": "shi", "扫": "sao", "描": "miao", "咪": "mi", "样": "yang", "沉": "chen", "浸": "jin", "义": "yi", "暂": "zan", "托": "tuo", "收": "shou", "侣": "lv", "条": "tiao", "首": "shou", "秒": "miao", "跃": "yue", "球": "qiu", "仪": "yi", "闻": "wen", "省": "sheng", "就": "jiu", "情": "qing", "额": "e", "给": "gei", "师": "shi", "径": "jing", "得": "de", "忘": "wang", "阿": "a", "十": "shi", "订": "ding", "纯": "chun", "驻": "zhu", "让": "rang", "积": "ji", "然": "ran", "百": "bai", "玩": "wan", "检": "jian", "二": "er", "纲": "gang", "断": "duan", "由": "you", "依": "yi", "群": "qun", "稳": "wen", "魔": "mo", "失": "shi", "请": "qing", "遥": "yao", "声": "sheng", "携": "xie", "荐": "jian", "彩": "cai", "残": "can", "留": "liu", "补": "bu", "飞": "fei", "扇": "shan", "沙": "sha", "盒": "he", "教": "jiao", "规": "gui", "桶": "tong", "有": "you", "红": "hong", "滤": "lv", "齐": "qi", "击": "ji", "其": "qi", "航": "hang", "必": "bi", "听": "ting", "瑞": "rui", "回": "hui", "想": "xiang", "念": "nian", "植": "zhi", "黑": "hei", "落": "luo", "位": "wei", "亮": "liang", "墙": "qiang", "差": "cha", "异": "yi", "比": "bi", "探": "tan", "科": "ke", "象": "xiang", "吉": "ji", "居": "ju", "细": "xi", "酷": "ku", "太": "tai", "交": "jiao", "雅": "ya", "觉": "jue", "册": "ce", "卷": "juan", "轴": "zhou", "正": "zheng", "醒": "xing", "删": "shan", "几": "ji", "乎": "hu", "幻": "huan", "拉": "la", "随": "sui", "干": "gan", "灯": "deng", "光": "guang", "哈": "ha", "校": "xiao", "和": "he", "横": "heng", "名": "ming", "未": "wei", "眼": "yan", "星": "xing", "棋": "qi", "则": "ze", "他": "ta", "最": "zui", "盖": "gai", "藏": "cang", "坊": "fang", "气": "qi", "纳": "na", "拼": "pin", "龙": "long", "执": "zhi", "故": "gu", "障": "zhang", "势": "shi", "金": "jin", "融": "rong", "白": "bai", "拷": "kao", "准": "zhun", "混": "hun", "市": "shi", "股": "gu", "票": "piao", "决": "jue", "送": "song", "察": "cha", "问": "wen", "答": "da", "喂": "wei", "身": "shen", "党": "dang", "洛": "luo", "六": "liu", "膨": "peng", "胀": "zhang", "志": "zhi", "了": "le", "择": "ze", "陪": "pei", "靠": "kao", "赖": "lai", "考": "kao", "已": "yi", "停": "ting", "己": "ji", "顿": "dun", "奏": "zou", "抠": "kou", "挂": "gua", "础": "chu", "施": "shi", "适": "shi", "汇": "hui", "碑": "bei", "根": "gen", "辨": "bian", "副": "fu", "旧": "jiu", "毒": "du", "氓": "mang", "警": "jing", "戒": "jie", "征": "zheng"};
function pinyinOf(text) {
  let full = "", initials = "";
  for (const ch of String(text || "")) {
    const py = PINYIN[ch];
    if (py) { full += py; initials += py[0]; }
    else if (/[a-z0-9]/i.test(ch)) { full += ch.toLowerCase(); initials += ch.toLowerCase(); }
  }
  return { full, initials };
}
function appKeywords(app) {
  const parts = [app.name, app.desc, app.repo, app.category, app.keywords || ""];
  for (const [alias, words] of ALIAS_KEYWORDS) {
    if (words.some((w) => parts.join(" ").toLowerCase().includes(w.toLowerCase()))) parts.push(alias);
  }
  return parts.join(" ");
}
function applyTheme() {
  document.documentElement.dataset.theme = themeMode;
  document.documentElement.style.setProperty("--glass-strength", String(glassLevel / 100));
  localStorage.setItem("ov-theme", themeMode);
  localStorage.setItem("ov-glass", String(glassLevel));
}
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
      settings: { defaultDir: "D:\\开源软件", mirrorMode: "auto", mirror: "", updateMirrorMode: "auto", updateMirror: "" },
      installed: {
        opencode: { version: "v2.6.0", dir: "D:\\开源软件\\OpenCode AI编程", installedAt: 1798000000000 },
        daozai: { version: "v0.6.81", dir: "D:\\开源软件\\岛仔 Daozai", installedAt: 1798000000000 },
        fluxdown: { version: "v0.6.14", dir: "D:\\开源软件\\FluxDown", installedAt: 1798000000000 },
      },
      catalogMeta: { version: 7, generated: "2026-12-29", count: 813, remote: false },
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
      updateMirrorMode: ["official", "manual"].includes(state.settings.updateMirrorMode)
        ? state.settings.updateMirrorMode : "auto",
      updateMirror: state.settings.updateMirror || "",
      trayMinimize: state.settings.trayMinimize !== false,
      updateNotify: state.settings.updateNotify !== false,
      concurrency: Math.min(5, Math.max(1, Number(state.settings.concurrency) || 2)),
      proxy: state.settings.proxy || "",
    };
  }
  installed = state.installed || {};
  if (state.catalogMeta) catalogMeta = state.catalogMeta;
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
  if (p === "favorites") return favorites.size;
  if (p === "bundles") return BUNDLES.length + customBundles.length;
  if (p === "installed") return Object.keys(installed).length;
  if (p === "downloads") return tasks.length;
  if (p === "settings") return null;
  return apps.filter((a) => appCategory(a) === p).length;
}

function renderNav() {
  const nav = $("#nav");
  nav.querySelectorAll(".nav-item,.nav-sep,.nav-group").forEach((el) => el.remove());
  for (const item of NAV_ITEMS) {
    if (item.group) {
      const g = document.createElement("div");
      g.className = "nav-group";
      g.textContent = item.group;
      nav.appendChild(g);
      continue;
    }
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
  ).join("") +
    '<button type="button" class="chip chip-zh' + (zhOnly ? " active" : "") +
    '" id="zhOnlyChip" aria-pressed="' + zhOnly + '">只看中文软件</button>';
  wrap.querySelectorAll("[data-chip]").forEach((el) => {
    el.addEventListener("click", () => { page = el.dataset.chip; renderAll(); });
  });
  const zhChip = wrap.querySelector("#zhOnlyChip");
  if (zhChip) zhChip.addEventListener("click", () => { zhOnly = !zhOnly; renderAll(); });
  wrap.insertAdjacentHTML("beforeend",
    '<span class="chip-sep"></span>' +
    [["filterPortable", "只看便携版", filterPortable],
     ["filterInstalled", "只看已安装", filterInstalled],
     ["filterNoWizard", "隐藏需向导", filterNoWizard]].map(([k, label, on]) =>
      '<button type="button" class="chip' + (on ? " active" : "") +
      '" data-filter="' + k + '" aria-pressed="' + on + '">' + label + "</button>").join("") +
    '<select class="chip-select" id="sortSelect" aria-label="排序方式">' +
    [["stars", "星标最高"], ["trending", "增星最快"], ["size", "体积最小"],
     ["updated", "最近更新"], ["name", "名称排序"]].map(([v, label]) =>
      '<option value="' + v + '"' + (sortMode === v ? " selected" : "") + ">" + label + "</option>").join("") +
    "</select>" +
    '<button type="button" class="chip" id="densityBtn">' +
    (density === "card" ? "小列表视图" : "大卡片视图") + "</button>");
  wrap.querySelectorAll("[data-filter]").forEach((el) => {
    el.addEventListener("click", () => {
      if (el.dataset.filter === "filterPortable") filterPortable = !filterPortable;
      if (el.dataset.filter === "filterInstalled") filterInstalled = !filterInstalled;
      if (el.dataset.filter === "filterNoWizard") filterNoWizard = !filterNoWizard;
      renderAll();
    });
  });
  const sortSel = wrap.querySelector("#sortSelect");
  if (sortSel) sortSel.addEventListener("change", () => { sortMode = sortSel.value; renderAll(); });
  const densBtn = wrap.querySelector("#densityBtn");
  if (densBtn) densBtn.addEventListener("click", () => {
    density = density === "card" ? "list" : "card";
    localStorage.setItem("ov-density", density);
    renderAll();
  });
}

function renderSearchPanel() {
  const panel = $("#searchPanel");
  if (!panel) return;
  const hot = ["灵动岛", "任务栏", "截图", "录屏", "壁纸", "大模型", "模拟器", "笔记"];
  const show = document.activeElement === $("#searchInput") || !!query;
  panel.hidden = !show;
  if (!show) return;
  panel.innerHTML =
    '<span class="search-panel-label">热门搜索</span>' +
    hot.map((w) => '<button type="button" class="chip" data-search-word="' + esc(w) + '">' + esc(w) + "</button>").join("") +
    (searchHistory.length
      ? '<span class="search-panel-label">历史</span>' +
        searchHistory.slice(0, 8).map((w) =>
          '<button type="button" class="chip" data-search-word="' + esc(w) + '">' + esc(w) + "</button>").join("") +
        '<button type="button" class="chip" id="clearHistoryBtn">清除历史</button>'
      : "");
  panel.querySelectorAll("[data-search-word]").forEach((el) => {
    el.addEventListener("click", () => {
      const input = $("#searchInput");
      input.value = el.dataset.searchWord;
      input.dispatchEvent(new Event("input"));
      input.focus();
    });
  });
  const clearBtn = panel.querySelector("#clearHistoryBtn");
  if (clearBtn) clearBtn.addEventListener("click", () => {
    searchHistory = [];
    localStorage.removeItem("ov-search-history");
    renderSearchPanel();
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
  if (page === "favorites") list = list.filter((a) => favorites.has(a.id));
  else if (page !== "discover" && page !== "installed" && page !== "downloads" && page !== "bundles") {
    list = list.filter((a) => appCategory(a) === page);
  }
  if (zhOnly) list = list.filter((a) => ["原生中文", "官方中文", "社区汉化"].includes(a.zh));
  if (filterPortable) list = list.filter((a) => String((a.install || {}).type || "").startsWith("portable"));
  if (filterInstalled) list = list.filter((a) => isInstalled(a.id));
  if (filterNoWizard) list = list.filter((a) => (a.install || {}).type !== "wizard");
  if (query) {
    const q = query.toLowerCase().replace(/\s+/g, "");
    list = list.filter((a) => {
      const kw = appKeywords(a).toLowerCase();
      if (kw.replace(/\s+/g, "").includes(q)) return true;
      const py = pinyinOf(a.name + " " + (a.desc || ""));
      return py.full.includes(q) || py.initials.includes(q);
    });
  }
  const trendVal = (a) => {
    const m = String(a.trending || "").match(/[\d,]+/);
    return m ? Number(m[0].replace(/,/g, "")) : 0;
  };
  if (sortMode === "size") list.sort((a, b) => ((a.asset || {}).size || 0) - ((b.asset || {}).size || 0));
  else if (sortMode === "name") list.sort((a, b) => String(a.name).localeCompare(String(b.name), "zh"));
  else if (sortMode === "trending") list.sort((a, b) => trendVal(b) - trendVal(a) || (b.stars || 0) - (a.stars || 0));
  else if (sortMode === "updated") list.sort((a, b) => String(b.starsDate || "").localeCompare(String(a.starsDate || "")) || (b.stars || 0) - (a.stars || 0));
  else list.sort((a, b) => (Number(b.stars) || 0) - (Number(a.stars) || 0));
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

function typeInfoLabel(app) {
  const t = (app.install || {}).type || "";
  if (t.startsWith("portable")) return "便携版";
  if (t === "wizard") return "需向导";
  return "静默安装";
}
function cardHTML(app, idx) {
  const type = installType(app);
  const tags = ['<span class="tag">' + esc(appCategory(app)) + "</span>"];
  if (app.trending) tags.push('<span class="tag tag-trending">近期热门 ' + esc(app.trending) + "</span>");
  if (app.source) tags.push('<span class="tag tag-source">' + esc(app.source) + "</span>");
  if (app.sourceType === "official") tags.push('<span class="tag tag-official">官网直连</span>');
  if (["原生中文", "官方中文", "社区汉化"].includes(app.zh)) {
    tags.push('<span class="tag tag-zh">中文</span>');
  }
  tags.push('<span class="tag">' + esc(typeInfoLabel(app)) + "</span>");
  if (((app.asset || {}).size || 0) > 500 * 1024 * 1024) {
    tags.push('<span class="tag tag-big">大体积 ' + esc(fmtSize(app.asset.size)) + "</span>");
  }
  if (type === "wizard" && !isInstalled(app.id)) tags.push('<span class="tag tag-wizard">需向导安装</span>');
  if (isInstalled(app.id)) {
    tags.push('<span class="tag tag-installed">' + (hasUpdate(app.id) ? "有更新" : "已安装") + "</span>");
  }
  return (
    '<article class="card" data-card="' + esc(app.id) + '" style="animation-delay:' + Math.min(idx * 35, 420) + 'ms" tabindex="0" role="button" aria-label="' + esc(app.name) + ' 详情">' +
      '<div class="card-top">' + iconHTML(app) +
        "<div><div class=\"card-name\">" + esc(app.name) + "</div>" +
        '<div class="card-stars">' + (app.sourceType === "official" ? "官网直连 · 官方源" : '<span class="star">★</span> ' + fmtStars(app.stars)) +
        (hasUpdate(app.id) ? '<span class="update-dot" title="有新版本"></span>' : "") + "</div></div>" +
      '<button type="button" class="fav-btn' + (favorites.has(app.id) ? " on" : "") +
      '" data-action="favorite" data-id="' + esc(app.id) + '" aria-label="收藏">' +
      (favorites.has(app.id) ? "★" : "☆") + "</button>" +
      "</div>" +
      '<p class="card-desc">' + esc(app.desc || "") + "</p>" +
      '<div class="card-meta">' + tags.join("") + "</div>" +
      '<div class="card-foot"><span class="meta-text">' + esc(fmtVersion(app.version)) + " · " +
        esc(fmtSize(app.asset && app.asset.size)) + "</span>" + cardActionHTML(app) + "</div>" +
    "</article>"
  );
}

function sectionHTML(title, items, targetPage) {
  if (!items.length) return "";
  return '<section class="discover-section"><div class="section-head"><h2>' + esc(title) +
    '</h2><button type="button" class="btn btn-ghost btn-small" data-goto="' +
    esc(targetPage) + '">查看全部</button></div>' +
    '<div class="section-row">' + items.slice(0, 15).map(cardHTML).join("") + "</div></section>";
}
function bundleHTML() {
  const customHTML = customBundles.map((b) => {
    const members = b.ids.map((id) => appById.get(id)).filter(Boolean);
    const total = members.reduce((sum, a) => sum + ((a.asset || {}).size || 0), 0);
    return '<article class="bundle-card"><h3>' + esc(b.name) + '（我的套装）</h3><p>' +
      members.length + " 款 · 共 " + esc(fmtSize(total)) + '</p><div class="bundle-members">' +
      members.map((a) =>
        '<label class="bundle-member"><input type="checkbox" data-bundle-member="' +
        esc(b.id) + '" value="' + esc(a.id) + '"' +
        (isInstalled(a.id) ? " disabled" : " checked") + "> " + esc(a.name) +
        (isInstalled(a.id) ? "（已装）" : "") + "</label>").join("") +
      '</div><div class="update-actions"><button type="button" class="btn btn-primary" data-bundle-install="' +
      esc(b.id) + '">一键安装所选</button>' +
      '<button type="button" class="btn btn-ghost btn-small" data-bundle-export="' + esc(b.id) + '">导出分享</button>' +
      '<button type="button" class="btn btn-ghost btn-small" data-bundle-delete="' + esc(b.id) + '">删除</button></div></article>';
  }).join("");
  const createHTML = page === "bundles"
    ? '<article class="bundle-card"><h3>新建我的套装</h3>' +
      '<p>把收藏或已装的软件存成套装，换电脑导入就能一键装回。</p>' +
      '<div class="dir-row"><input class="text-input" id="customBundleName" type="text" placeholder="套装名称，如 我的装机包">' +
      '<select class="text-input select-input" id="customBundleSource">' +
      '<option value="favorites">来自我的收藏</option><option value="installed">来自已安装</option></select></div>' +
      '<div class="update-actions"><button type="button" class="btn btn-primary" id="customBundleCreate">创建套装</button>' +
      '<button type="button" class="btn btn-ghost btn-small" id="customBundleImportBtn">导入套装 JSON</button>' +
      '<input type="file" id="customBundleImportFile" accept=".json,application/json" hidden></div></article>'
    : "";
  return '<div class="bundle-grid">' + createHTML + customHTML + BUNDLES.map((b) => {
    const members = b.ids.map((id) => appById.get(id)).filter(Boolean);
    const total = members.reduce((sum, a) => sum + ((a.asset || {}).size || 0), 0);
    const done = members.filter((a) => isInstalled(a.id)).length;
    return '<article class="bundle-card"><h3>' + esc(b.name) + "</h3><p>" + esc(b.desc) +
      '</p><p class="bundle-meta">' + members.length + " 款 · 共 " + esc(fmtSize(total)) +
      " · 已装 " + done + "/" + members.length + '</p><div class="bundle-members">' +
      members.map((a) =>
        '<label class="bundle-member"><input type="checkbox" data-bundle-member="' +
        esc(b.id) + '" value="' + esc(a.id) + '"' +
        (isInstalled(a.id) ? " disabled" : " checked") + "> " + esc(a.name) +
        (isInstalled(a.id) ? "（已装）" : "") + "</label>").join("") +
      '</div><button type="button" class="btn btn-primary" data-bundle-install="' +
      esc(b.id) + '">一键安装所选</button></article>';
  }).join("") + "</div>" +
  (bundleQueue
    ? '<div class="bundle-queue">套装队列：' + esc(bundleQueue.name) + " " +
      bundleQueue.idx + "/" + bundleQueue.ids.length +
      ' <button type="button" class="btn btn-ghost btn-small" id="bundleCancelBtn">取消队列</button></div>'
    : "");
}
function renderGrid() {
  const grid = $("#grid");
  const empty = $("#gridEmpty");
  grid.className = "grid" + (density === "list" ? " grid-list" : "");
  if (page === "bundles") {
    grid.innerHTML = bundleHTML();
    empty.hidden = true;
    bindGridActions(grid);
    return;
  }
  if (page === "discover" && !query && !zhOnly && !filterPortable &&
      !filterInstalled && !filterNoWizard && sortMode === "stars") {
    const byStars = apps.slice().sort((a, b) => (b.stars || 0) - (a.stars || 0));
    const trending = apps.filter((a) => a.trending)
      .sort((a, b) => String(b.trending).localeCompare(String(a.trending)));
    const zhApps = byStars.filter((a) =>
      ["原生中文", "官方中文", "社区汉化"].includes(a.zh));
    grid.innerHTML =
      sectionHTML("近期热门", trending.length ? trending : byStars, "discover") +
      sectionHTML("中文软件精选", zhApps, "discover") +
      sectionHTML("桌面美化", byStars.filter((a) => appCategory(a) === "桌面美化"), "桌面美化") +
      sectionHTML("开源游戏", byStars.filter((a) => appCategory(a) === "开源游戏"), "开源游戏") +
      sectionHTML("AI工具", byStars.filter((a) => appCategory(a) === "AI工具"), "AI工具") +
      '<section class="discover-section"><div class="section-head"><h2>装机套装</h2>' +
      '<button type="button" class="btn btn-ghost btn-small" data-goto="bundles">查看全部</button></div>' +
      bundleHTML() + "</section>";
    empty.hidden = true;
    bindGridActions(grid);
    return;
  }
  const list = visibleApps();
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
    if (query) {
      const recs = apps.slice().sort((a, b) => (b.stars || 0) - (a.stars || 0)).slice(0, 6);
      empty.innerHTML += '<p class="empty-text">热门推荐：' +
        recs.map((a) => esc(a.name)).join("、") + "</p>";
    }
  } else {
    empty.hidden = true;
  }
  bindGridActions(grid);
}
function bindGridActions(grid) {
  grid.querySelectorAll("[data-goto]").forEach((el) => {
    el.addEventListener("click", (e) => {
      e.stopPropagation();
      page = el.dataset.goto;
      if (page === "discover") zhOnly = true;
      renderAll();
    });
  });
  grid.querySelectorAll("[data-bundle-install]").forEach((el) => {
    el.addEventListener("click", (e) => {
      e.stopPropagation();
      const bid = el.dataset.bundleInstall;
      const ids = [...grid.querySelectorAll(
        '[data-bundle-member="' + bid + '"]:checked')].map((c) => c.value);
      startBundle(bid, ids);
    });
  });
  grid.querySelectorAll("[data-bundle-export]").forEach((el) => {
    el.addEventListener("click", (e) => { e.stopPropagation(); exportBundle(el.dataset.bundleExport); });
  });
  grid.querySelectorAll("[data-bundle-delete]").forEach((el) => {
    el.addEventListener("click", (e) => {
      e.stopPropagation();
      customBundles = customBundles.filter((b) => b.id !== el.dataset.bundleDelete);
      saveCustomBundles(); toast("套装已删除"); renderAll();
    });
  });
  const createBtn = grid.querySelector("#customBundleCreate");
  if (createBtn) createBtn.addEventListener("click", () => {
    const name = (grid.querySelector("#customBundleName").value || "").trim() || "我的套装";
    const src = grid.querySelector("#customBundleSource").value;
    const ids = (src === "installed" ? Object.keys(installed) : [...favorites])
      .filter((id) => appById.has(id));
    if (!ids.length) { toast(src === "installed" ? "还没有已装软件，先装几款再建套装" : "收藏是空的，先收藏几款软件"); return; }
    customBundles.push({ id: "custom-" + Date.now(), name: name, ids: ids });
    saveCustomBundles(); toast("套装「" + name + "」已创建（" + ids.length + " 款）"); renderAll();
  });
  const impBtn = grid.querySelector("#customBundleImportBtn");
  const impFile = grid.querySelector("#customBundleImportFile");
  if (impBtn && impFile) {
    impBtn.addEventListener("click", () => impFile.click());
    impFile.addEventListener("change", async () => {
      try {
        const v = JSON.parse(await impFile.files[0].text());
        const ids = (v.ids || []).filter((id) => appById.has(id));
        if (!ids.length) throw new Error("套装里没有目录中存在的软件");
        customBundles.push({ id: "custom-" + Date.now(), name: v.name || "导入的套装", ids: ids });
        saveCustomBundles(); toast("套装已导入（" + ids.length + " 款）"); renderAll();
      } catch (err) { toast("导入套装失败：" + errText(err)); }
      impFile.value = "";
    });
  }
  const cancelBtn = grid.querySelector("#bundleCancelBtn");
  if (cancelBtn) cancelBtn.addEventListener("click", () => {
    if (bundleQueue) bundleQueue.cancelled = true;
    toast("套装队列将在当前软件完成后停止");
  });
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
  const updCount = ids.filter((id) => { const u = updates.get(id); return u && u.hasUpdate; }).length;
  const bar = '<div class="installed-bar">' +
    '<button type="button" class="btn btn-ghost btn-small" id="checkAllUpdatesBtn">检查全部更新</button>' +
    '<button type="button" class="btn btn-primary btn-small" id="updateAllBtn"' + (updCount ? "" : " disabled") + '>一键更新全部' + (updCount ? "（" + updCount + "）" : "") + '</button>' +
    '<button type="button" class="btn btn-ghost btn-small" id="deadLinkBtn">死链巡检</button>' +
    '<button type="button" class="btn btn-ghost btn-small" id="exportListBtn2">导出清单</button>' +
    '<button type="button" class="btn btn-ghost btn-small" id="importListBtn2">导入清单</button>' +
    (bundleQueue ? '<span class="setting-hint">队列 ' + bundleQueue.idx + "/" + bundleQueue.ids.length +
      ' <button type="button" class="btn btn-ghost btn-small" id="queueCancelBtn">取消队列</button></span>' : "") +
    '</div>';
  wrap.innerHTML = bar + ids.map((id) => {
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

function bindInstalledBar() {
  const on = (sel, fn) => { const el = $(sel); if (el) el.addEventListener("click", fn); };
  on("#checkAllUpdatesBtn", () => checkUpdates(true));
  on("#updateAllBtn", updateAllInstalled);
  on("#deadLinkBtn", runDeadLinkCheck);
  on("#exportListBtn2", exportList);
  on("#importListBtn2", () => { const f = $("#importListFile"); if (f) f.click(); });
  on("#queueCancelBtn", () => { if (bundleQueue) bundleQueue.cancelled = true; toast("队列将在当前软件完成后停止"); });
}

function taskStatusPill(task) {
  if (task.status === "running") return '<span class="status-pill running">' + esc(task.phase) + " " + Math.round(task.percent) + "%</span>";
  if (task.status === "paused") return '<span class="status-pill">已暂停 ' + Math.round(task.percent) + "%</span>";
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
    const eta = task.status === "running" && task.speed > 0 && task.percent > 0 && task.percent < 100
      ? "剩余约 " + Math.max(1, Math.round((100 - task.percent) / task.percent *
          (Date.now() - task.startedAt) / 1000)) + " 秒" : "";
    const sub = [fmtDate(task.startedAt), task.dir, task.message,
      task.status === "running" ? fmtSpeed(task.speed) : "", eta].filter(Boolean).join(" · ");
    return (
      '<div class="list-row">' + iconHTML(app) +
        '<div class="list-main"><div class="list-name">' + esc(task.name) + "</div>" +
        '<div class="list-sub">' + esc(sub) + "</div></div>" +
        taskStatusPill(task) +
        (task.status === "running"
          ? '<div class="list-actions"><button type="button" class="btn-row-neutral" data-action="pause" data-id="' + esc(task.id) + '">暂停</button>' +
            '<button type="button" class="btn-row-neutral btn-row-danger" data-action="cancel" data-id="' + esc(task.id) + '">取消</button></div>'
          : task.status === "paused"
            ? '<div class="list-actions"><button type="button" class="btn-row-neutral" data-action="resume" data-id="' + esc(task.id) + '">继续</button></div>'
            : "") +
      "</div>"
    );
  }).join("");
}

function renderMain() {
  const titles = { discover: "热门发现", installed: "已安装", downloads: "下载管理", favorites: "我的收藏", bundles: "装机套装" };
  let title = titles[page] || page;
  let sub = "";
  if (query && page !== "installed" && page !== "downloads") {
    title = "搜索结果";
    sub = "「" + query + "」共找到 " + visibleApps().length + " 款软件";
  } else if (page === "discover") {
    sub = "共 " + apps.length + " 款精选开源软件，按星标热度排序" +
      (catalog.generated ? " · 目录更新于 " + fmtDate(catalog.generated) : "");
  } else if (page === "favorites") {
    sub = "已收藏 " + favorites.size + " 款软件";
  } else if (page === "bundles") {
    sub = "勾选成员后排队顺序安装，失败自动跳过并汇总";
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
  if (page === "installed") { renderInstalled(); bindInstalledBar(); }
  else if (page === "downloads") renderDownloads();
  else renderGrid();
  renderSearchPanel();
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
      '<div class="detail-stars">' + (app.sourceType === "official" ? "官网直连 · 官方源" : '<span class="star">★</span> ' + fmtStars(app.stars)) +
      (app.sourceType !== "official" && app.starsDate ? " · 星标数据 " + esc(fmtDate(app.starsDate)) : "") +
      (app.trending ? " · 近期热门 " + esc(app.trending) : "") +
      (app.source ? " · " + esc(app.source) : "") +
      (app.sourceType === "official" ? " · 官网直连" : "") +
      (app.zh ? " · 界面语言 " + esc(app.zh) : "") + "</div></div></div>" +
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
      '<div class="install-type-note"><b>' + esc(typeInfo.label) + "</b>　" + esc(typeInfo.note.replace(/^[^：]+：/, "")) + "</div>" +
      (app.sourceType === "official"
        ? '<p class="setting-hint">官网直连下载（不经 GitHub 镜像），安装前自动探测官网最新版并用官方公布的 SHA256 校验，校验不一致拒绝执行。</p>'
        : "") + "</div>" +
    '<div class="drawer-section"><div class="drawer-section-title">安装目录</div>' +
      '<div class="dir-row"><input class="text-input" id="drawerDirInput" type="text" spellcheck="false" value="' + esc(dirValue) + '">' +
      '<button class="btn btn-ghost" type="button" data-drawer-action="pick-dir">选择…</button></div>' +
      (rec ? '<p class="setting-hint">已安装版本 ' + esc(fmtVersion(rec.version || app.version)) + (rec.installedAt ? " · 安装于 " + esc(fmtDate(rec.installedAt)) : "") + "</p>" : "") +
    "</div>" +
    (app.screenshot
      ? '<div class="drawer-section"><div class="drawer-section-title">界面截图</div>' +
        '<img class="detail-shot" alt="' + esc(app.name) + ' 界面截图" onerror="this.remove()" src="' +
        esc(app.screenshot) + '">' +
        '<p class="setting-hint">截图来源：' + esc(app.screenshotSource || "项目 README") + '</p></div>'
      : app.repo
      ? '<div class="drawer-section"><div class="drawer-section-title">预览</div>' +
        '<img class="detail-shot" alt="' + esc(app.name) + ' 预览图" onerror="this.remove()" src="https://opengraph.githubassets.com/1/' +
        esc(app.repo) + '">' +
        '<p class="setting-hint">GitHub 社交预览卡（非软件界面截图）</p></div>'
      : "") +
    (app.zh
      ? '<div class="drawer-section"><div class="drawer-section-title">界面语言</div>' +
        '<p class="setting-hint">' + esc(
          app.zh === "原生中文" ? "原生中文界面，打开即中文。"
          : app.zh === "官方中文" ? "官方带简体中文，在软件设置里切换语言为简体中文即可。"
          : app.zh === "社区汉化" ? "社区汉化：需按项目说明安装汉化包后显示中文。"
          : app.zh === "无中文" ? "无中文界面，为英文界面。" : "未确认中文界面，可能为英文界面。") + "</p></div>"
      : "") +
    (() => {
      const similar = apps.filter((a) => a.id !== app.id)
        .map((a) => ({ a: a, score:
          (appCategory(a) === appCategory(app) ? 100 : 0) +
          (a.source && a.source === app.source ? 20 : 0) +
          (a.zh && a.zh === app.zh ? 10 : 0) +
          Math.min(30, Math.log10((a.stars || 0) + 1) * 5) }))
        .filter((x) => x.score >= 100)
        .sort((x, y) => y.score - x.score).slice(0, 4).map((x) => x.a);
      return similar.length
        ? '<div class="drawer-section"><div class="drawer-section-title">同类推荐</div>' +
          '<p class="setting-hint">按同分类、来源与星标本地排序，非用户行为数据。</p>' +
          '<div class="similar-row">' + similar.map((a) =>
            '<button type="button" class="similar-item" data-similar="' + esc(a.id) + '">' +
            iconHTML(a) + "<span>" + esc(a.name) + "</span></button>").join("") +
          "</div></div>"
        : "";
    })() +
    '<div class="drawer-section"><div class="drawer-section-title">安装前预检</div>' +
      '<div id="preflightResult"><p class="setting-hint">检查磁盘空间、VC++ 运行库与 WebView2。</p></div>' +
      '<button type="button" class="btn btn-ghost btn-small" data-drawer-action="preflight">开始预检</button>' +
      (app.prev && app.prev.version
        ? ' <button type="button" class="btn btn-ghost btn-small" data-drawer-action="install-prev">回滚到上一版 ' +
          esc(fmtVersion(app.prev.version)) + "</button>"
        : "") +
    "</div>" +
    '<div class="drawer-actions">' + mainBtn +
      '<button type="button" class="btn btn-ghost" data-drawer-action="favorite">' +
      (favorites.has(app.id) ? "★ 已收藏" : "☆ 收藏") + "</button>" +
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
  $("#drawerBody").querySelectorAll("[data-similar]").forEach((el) => {
    el.addEventListener("click", () => openDrawer(el.dataset.similar));
  });
  const shot = $("#drawerBody").querySelector(".detail-shot");
  if (shot) shot.addEventListener("error", () => { shot.style.display = "none"; });
}

function infoCell(key, val) {
  return '<div class="info-cell"><div class="info-key">' + esc(key) + '</div><div class="info-val" title="' + esc(val) + '">' + esc(val) + "</div></div>";
}

async function handleDrawerAction(action, el) {
  const app = appById.get(drawerAppId);
  if (action === "close") { closeDrawer(); return; }
  if (!app) return;
  if (action === "favorite") toggleFavorite(app.id);
  else if (action === "repo") openExternal(app.repo);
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
  } else if (action === "preflight") {
    runPreflight(app);
  } else if (action === "install-prev") {
    const dir = $("#drawerDirInput").value.trim() || defaultDirFor(app);
    closeDrawer();
    startInstallPrev(app, dir);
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
  const metaEl = $("#catalogMetaText");
  if (metaEl) {
    const m = catalogMeta || {};
    metaEl.textContent = "目录版本 v" + (m.version != null ? m.version : (catalog.version || "—")) +
      " · " + (m.count != null ? m.count : apps.length) + " 款" +
      ((m.generated || catalog.generated) ? " · 更新于 " + fmtDate(m.generated || catalog.generated) : "") +
      (m.remote ? " · 远程目录" : " · 内置目录");
  }
  const concSel = $("#concurrencySelect");
  if (concSel) concSel.value = String(Math.min(5, Math.max(1, Number(settings.concurrency) || 2)));
  const proxyInput = $("#proxyInput");
  if (proxyInput && document.activeElement !== proxyInput) proxyInput.value = settings.proxy || "";
  const trayCheck = $("#trayMinimizeCheck");
  if (trayCheck) trayCheck.checked = settings.trayMinimize !== false;
  const notifyCheck = $("#updateNotifyCheck");
  if (notifyCheck) notifyCheck.checked = settings.updateNotify !== false;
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
  const updSel = $("#updateMirrorSelect");
  if (updSel) {
    const cur = settings.updateMirrorMode === "manual" ? "manual:" + settings.updateMirror
      : settings.updateMirrorMode;
    updSel.innerHTML =
      '<option value="auto"' + (cur === "auto" ? " selected" : "") + ">自动测速（推荐，多线竞速）</option>" +
      '<option value="official"' + (cur === "official" ? " selected" : "") + ">官方源（GitHub 直连）</option>" +
      mirrors.filter((m) => m.prefix).map((m) =>
        '<option value="manual:' + esc(m.name) + '"' +
        (cur === "manual:" + m.name ? " selected" : "") + ">手动 · " + esc(m.name) +
        "（" + esc(m.prefix.replace(/^https:\/\//, "").replace(/\/$/, "")) + "）</option>"
      ).join("");
  }
  document.querySelectorAll("#themeSeg button").forEach((btn) => {
    const selected = btn.dataset.theme === themeMode;
    btn.classList.toggle("selected", selected);
    btn.setAttribute("aria-checked", String(selected));
  });
  const range = $("#glassRange");
  if (range) range.value = glassLevel;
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
  const lineEl = $("#selfUpdateLine");
  const retryBtn = $("#selfUpdateAutoRetryBtn");
  if (lineEl) { lineEl.hidden = true; lineEl.textContent = ""; }
  if (retryBtn) retryBtn.hidden = true;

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
  // 当前线路与各线结果
  if (lineEl) {
    const parts = [];
    if (u.metaSource) {
      parts.push("更新线路：" + u.metaSource +
        (u.metaMs != null ? "，延迟 " + Math.round(u.metaMs) + "ms" : "") +
        (u.metaTrust === "cross-checked" ? "（已与官方源交叉核对）"
          : u.metaTrust === "mirror-unverified" ? "（校验值未能与官方核对）"
          : u.metaTrust === "web" ? "（网页获取版本，无校验值）" : ""));
    }
    if (Array.isArray(u.attempts) && u.attempts.length &&
        (u.status === "network-error" || u.status === "error")) {
      parts.push(u.attempts.map((a) =>
        a.name + "：" + (a.ok ? "可用" : a.detail || "失败")).join("；"));
    }
    if (parts.length) { lineEl.hidden = false; lineEl.textContent = parts.join("。"); }
  }
  if (retryBtn) {
    retryBtn.hidden = !((u.status === "network-error" || u.status === "error") &&
      settings.updateMirrorMode !== "auto" && !selfUpdateBusy);
  }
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
      if (count && settings.updateNotify) {
        const names = (results || []).filter((r) => r.hasUpdate)
          .map((r) => (appById.get(r.id) || {}).name || r.id).slice(0, 5).join("、");
        try { await invoke("notify_updates", { count: count, names: names }); } catch (e) {}
      }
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

async function startInstall(app, dir, opts) {
  const running = tasks.filter((t) => t.status === "running").length;
  const limit = Math.min(5, Math.max(1, Number(settings.concurrency) || 2));
  if (running >= limit) {
    toast("同时下载上限 " + limit + " 个（设置里可调），等一个完成再装");
    return false;
  }
  if (tasks.some((t) => t.id === app.id && t.status === "running")) {
    toast(app.name + " 正在安装中");
    return false;
  }
  // 安装前预检：空间不足阻止；运行库缺失提醒（不阻止）
  if (invoke && !(opts && opts.skipPreflight)) {
    try {
      const pf = await invoke("preflight_install", { dir: dir, size: (app.asset && app.asset.size) || 0 });
      if (pf && pf.spaceOk === false) {
        toast("磁盘空间不足：需要约 " + fmtSize(pf.needBytes) + "，剩余 " + fmtSize(pf.freeBytes) + "，已阻止安装");
        return false;
      }
      if (pf && (pf.vcpp === false || pf.webview2 === false)) {
        toast("提醒：检测到缺少" + [pf.vcpp === false ? "VC++ 运行库" : "", pf.webview2 === false ? "WebView2" : ""]
          .filter(Boolean).join("、") + "，详情页预检里有官方下载入口");
      }
    } catch (e) { /* 预检失败不阻塞安装 */ }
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
    return new Promise((resolve) => {
      task._resolve = resolve;
      simulatePreviewInstall(app, dir, task);
    });
  }
  try {
    const res = await invoke((opts && opts.prev) ? "install_prev" : "install_app", { id: app.id, dir: dir });
    if (task.status === "cancelled" || task.status === "paused") return false;
    if (res && res.ok === false) throw new Error(res.message || "安装失败");
    await finishTask(task, true, (res && res.message) || "安装完成");
    return true;
  } catch (e) {
    if (task.status === "cancelled" || task.status === "paused") return false;
    await finishTask(task, false, errText(e));
    return false;
  }
}
async function pauseInstall(id) {
  const task = tasks.find((t) => t.id === id && t.status === "running");
  if (!task) return;
  task.status = "paused";
  task.phase = "已暂停";
  task.message = "已暂停，继续时将断点续传";
  clearInterval(previewInstallTimer);
  if (task._resolve) { task._resolve(false); task._resolve = null; }
  if (invoke) { try { await invoke("cancel_install", { id }); } catch (e) {} }
  toast("已暂停 " + task.name + "，点继续可断点续传");
  renderAll();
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
  if (task._resolve) { task._resolve(ok); task._resolve = null; }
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

/* ---------------- v0.7.0：批量更新 / 死链 / 导出导入 / 目录热更新 ---------------- */

async function runQueue(name, ids) {
  if (bundleQueue) { toast("已有队列进行中"); return; }
  bundleQueue = { name: name, ids: ids.slice(), idx: 0, results: [], cancelled: false };
  renderAll();
  const limit = Math.min(5, Math.max(1, Number(settings.concurrency) || 2));
  let cursor = 0;
  async function worker() {
    while (cursor < bundleQueue.ids.length && !bundleQueue.cancelled) {
      const id = bundleQueue.ids[cursor++];
      bundleQueue.idx = cursor;
      const app = appById.get(id);
      if (!app) { bundleQueue.results.push({ id: id, ok: false, msg: "目录中不存在" }); continue; }
      const rec = installed[id];
      const ok = await startInstall(app, rec && rec.dir ? rec.dir : defaultDirFor(app));
      bundleQueue.results.push({ id: id, ok: !!ok });
      renderAll();
    }
  }
  await Promise.all(Array.from({ length: Math.min(limit, ids.length) }, worker));
  const done = bundleQueue.results.filter((r) => r.ok).length;
  const failed = bundleQueue.results.filter((r) => !r.ok);
  toast(name + "完成：" + done + "/" + bundleQueue.ids.length + " 成功" +
    (failed.length ? "，失败 " + failed.length + " 款已跳过" : ""));
  bundleQueue = null;
  renderAll();
}

async function updateAllInstalled() {
  await checkUpdates(false);
  const ids = Object.keys(installed).filter((id) => {
    const u = updates.get(id); return u && u.hasUpdate;
  });
  if (!ids.length) { toast("没有可更新的软件"); return; }
  runQueue("批量更新", ids);
}

async function runDeadLinkCheck() {
  if (!invoke) { toast("预览模式：未真正巡检"); return; }
  toast("正在巡检已装软件链接…");
  try {
    const results = await invoke("check_dead_links", { ids: Object.keys(installed) });
    deadLinks = new Map((results || []).filter((r) => !r.ok).map((r) => [r.id, r.status]));
    toast(deadLinks.size
      ? "巡检完成：" + deadLinks.size + " 款链接失效（已标灰，刷新目录可尝试修复）"
      : "巡检完成：链接全部可用");
    renderAll();
  } catch (e) { toast("巡检失败：" + errText(e)); }
}

function exportBundle(bundleId) {
  const b = customBundles.find((x) => x.id === bundleId);
  if (!b) return;
  const blob = new Blob([JSON.stringify({ app: "OpenVault", kind: "bundle", name: b.name, ids: b.ids }, null, 2)],
    { type: "application/json" });
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = "openvault-bundle.json";
  a.click();
  URL.revokeObjectURL(a.href);
  toast("套装已导出，分享给朋友导入即可");
}

function exportList() {
  const data = {
    app: "OpenVault", version: 1, exportedAt: new Date().toISOString(),
    favorites: [...favorites],
    installed: Object.keys(installed).map((id) => ({
      id: id, name: (appById.get(id) || {}).name || id,
      version: installed[id].version || "",
    })),
  };
  const blob = new Blob([JSON.stringify(data, null, 2)], { type: "application/json" });
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = "openvault-list.json";
  a.click();
  URL.revokeObjectURL(a.href);
  toast("清单已导出（收藏 " + data.favorites.length + " · 已装 " + data.installed.length + "）");
}

async function importListFile(file) {
  try {
    const text = await file.text();
    let parsed;
    if (invoke) parsed = await invoke("parse_import_list", { text: text });
    else {
      const v = JSON.parse(text);
      if (v.app !== "OpenVault") throw new Error("不是开源宝库导出的清单文件");
      parsed = {
        favorites: v.favorites || [],
        installed: (v.installed || []).map((x) => x.id || x),
      };
    }
    (parsed.favorites || []).forEach((id) => { if (appById.has(id)) favorites.add(id); });
    saveFavorites();
    const toInstall = (parsed.installed || []).filter((id) => appById.has(id) && !installed[id]);
    toast("已恢复收藏，清单里 " + toInstall.length + " 款待安装");
    renderAll();
    if (toInstall.length) runQueue("导入安装", toInstall);
  } catch (e) { toast("导入失败：" + errText(e)); }
}

async function refreshCatalog() {
  const status = $("#catalogRefreshStatus");
  if (!invoke) { if (status) status.textContent = "预览模式：未真正拉取远程目录"; return; }
  if (status) status.textContent = "正在拉取远程目录…";
  try {
    const res = await invoke("refresh_catalog");
    if (status) status.textContent = res.message || "";
    if (res.ok) {
      await loadData();
      renderAll();
      renderSettings();
      toast(res.message);
    }
  } catch (e) {
    if (status) status.textContent = "刷新失败：" + errText(e);
  }
}

async function startBundle(bundleId, ids) {
  const bundle = BUNDLES.concat(customBundles).find((b) => b.id === bundleId);
  if (!bundle || !ids.length) { toast("请先勾选要安装的软件"); return; }
  if (bundleQueue) { toast("已有套装队列进行中"); return; }
  bundleQueue = { name: bundle.name, ids: ids.slice(), idx: 0,
                  results: [], cancelled: false };
  renderAll();
  const limit = Math.min(5, Math.max(1, Number(settings.concurrency) || 2));
  let cursor = 0;
  async function worker() {
    while (cursor < bundleQueue.ids.length && !bundleQueue.cancelled) {
      const id = bundleQueue.ids[cursor++];
      bundleQueue.idx = cursor;
      const app = appById.get(id);
      if (!app || isInstalled(id)) continue;
      const ok = await startInstall(app, defaultDirFor(app));
      bundleQueue.results.push({ id, name: app.name, ok: !!ok });
      renderAll();
    }
  }
  await Promise.all(Array.from({ length: Math.min(limit, ids.length) }, worker));
  const done = bundleQueue.results.filter((r) => r.ok).length;
  const failed = bundleQueue.results.filter((r) => !r.ok);
  toast(bundle.name + " 完成：成功 " + done + " 款" +
    (failed.length ? "，失败 " + failed.map((r) => r.name).join("、") : ""));
  bundleQueue = null;
  renderAll();
}
function handleAction(action, id, el) {
  const app = appById.get(id) || { id: id, name: id };
  if (action === "favorite") toggleFavorite(id);
  else if (action === "install") startInstall(app, defaultDirFor(app));
  else if (action === "pause") pauseInstall(id);
  else if (action === "resume") startInstall(app, defaultDirFor(app));
  else if (action === "open") launchApp(app);
  else if (action === "open-dir") openDirOf(app);
  else if (action === "uninstall") openUninstallModal(app);
  else if (action === "check-update") checkUpdates(true);
  else if (action === "cancel") cancelInstall(activeTask && activeTask.id === id ? activeTask : tasks.find((t) => t.id === id && t.status === "running"));
}

async function runPreflight(app) {
  const el = $("#preflightResult");
  if (!el) return;
  const dir = ($("#drawerDirInput") || {}).value || defaultDirFor(app);
  if (!invoke) {
    el.innerHTML = '<p class="setting-hint">预览模式：正式版将检测磁盘空间（需约 ' +
      esc(fmtSize(((app.asset && app.asset.size) || 0) * 2.2)) + '）、VC++ 运行库与 WebView2。</p>';
    return;
  }
  el.innerHTML = '<p class="setting-hint">预检中…</p>';
  try {
    const pf = await invoke("preflight_install", { dir: dir, size: (app.asset && app.asset.size) || 0 });
    const yn = (v) => v === true ? "✓ 已具备" : v === false ? "✗ 缺失" : "未知";
    el.innerHTML =
      '<p class="setting-hint">磁盘：需要约 ' + esc(fmtSize(pf.needBytes)) + '，剩余 ' +
      (pf.freeBytes != null ? esc(fmtSize(pf.freeBytes)) : "未知") +
      (pf.spaceOk === false ? "（不足，将阻止安装）" : pf.spaceOk ? "（充足）" : "") + "</p>" +
      '<p class="setting-hint">VC++ 运行库：' + yn(pf.vcpp) +
      (pf.vcpp === false ? ' <button type="button" class="btn btn-ghost btn-small" id="pfVcppBtn">官方下载</button>' : "") + "</p>" +
      '<p class="setting-hint">WebView2：' + yn(pf.webview2) +
      (pf.webview2 === false ? ' <button type="button" class="btn btn-ghost btn-small" id="pfWvBtn">官方下载</button>' : "") + "</p>";
    const vb = $("#pfVcppBtn"); if (vb) vb.addEventListener("click", () => openExternal(pf.vcppUrl));
    const wb = $("#pfWvBtn"); if (wb) wb.addEventListener("click", () => openExternal(pf.webview2Url));
  } catch (e) {
    el.innerHTML = '<p class="setting-hint">预检失败：' + esc(errText(e)) + "</p>";
  }
}

async function startInstallPrev(app, dir) {
  toast("正在回滚 " + app.name + " 到上一版 " + fmtVersion(app.prev && app.prev.version));
  await startInstall(app, dir, { prev: true });
}

async function resolveRepoUrl(url) {
  if (!invoke) { toast("预览模式：正式版粘贴 GitHub 仓库链接即可自动识别安装包"); return; }
  toast("正在识别仓库最新版安装包…");
  try {
    const res = await invoke("resolve_repo", { url: url });
    if (res && res.ok && res.app) {
      toast(res.message || "已添加");
      await loadData();
      renderAll();
      openDrawer(res.app.id);
    } else {
      toast((res && res.message) || "识别失败");
    }
  } catch (e) {
    toast("识别失败：" + errText(e));
  }
}

function openFeedback() {
  const title = encodeURIComponent("[反馈] ");
  const body = encodeURIComponent(
    "开源宝库版本：" + fmtVersion(appVersion) + "\n" +
    "目录版本：v" + ((catalogMeta && catalogMeta.version) || catalog.version || "—") +
    "（" + apps.length + " 款）\n" +
    "系统：Windows（请补充版本）\n\n问题描述：\n");
  openExternal("https://github.com/SadLIU666/OpenVault/issues/new?title=" + title + "&body=" + body);
}

function bindEvents() {
  // 图标加载失败时移除 img，露出首字母占位（捕获阶段监听，不用内联 onerror，兼容 CSP）
  document.addEventListener("error", (e) => {
    const t = e.target;
    if (t && t.tagName === "IMG" && t.closest && t.closest(".app-icon")) t.remove();
  }, true);

  const search = $("#searchInput");
  search.addEventListener("focus", renderSearchPanel);
  search.addEventListener("change", () => {
    const w = search.value.trim();
    if (w && !searchHistory.includes(w)) {
      searchHistory = [w, ...searchHistory].slice(0, 12);
      localStorage.setItem("ov-search-history", JSON.stringify(searchHistory));
    }
  });
  document.addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      search.focus();
      search.select();
    }
  });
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
  const catBtn = $("#catalogRefreshBtn");
  if (catBtn) catBtn.addEventListener("click", refreshCatalog);
  const trayCheck = $("#trayMinimizeCheck");
  if (trayCheck) trayCheck.addEventListener("change", () => {
    settings.trayMinimize = trayCheck.checked; saveSettings();
  });
  const notifyCheck = $("#updateNotifyCheck");
  if (notifyCheck) notifyCheck.addEventListener("change", () => {
    settings.updateNotify = notifyCheck.checked; saveSettings();
  });
  const concSel = $("#concurrencySelect");
  if (concSel) concSel.addEventListener("change", () => {
    settings.concurrency = Number(concSel.value) || 2; saveSettings();
    toast("同时下载数已设为 " + settings.concurrency);
  });
  const proxyInput = $("#proxyInput");
  if (proxyInput) proxyInput.addEventListener("change", () => {
    settings.proxy = proxyInput.value.trim(); saveSettings();
    toast(settings.proxy ? "代理已设置，下载与更新检查将走代理" : "代理已清除，直连");
  });
  const fbBtn = $("#feedbackBtn");
  if (fbBtn) fbBtn.addEventListener("click", openFeedback);
  const addBtn = $("#addRepoBtn");
  if (addBtn) addBtn.addEventListener("click", () => {
    const m = $("#repoModal"); m.hidden = false;
    const input = $("#repoUrlInput"); input.value = ""; input.focus();
  });
  const repoCancel = $("#repoCancelBtn");
  if (repoCancel) repoCancel.addEventListener("click", () => { $("#repoModal").hidden = true; });
  const repoGo = $("#repoGoBtn");
  if (repoGo) repoGo.addEventListener("click", () => {
    const url = $("#repoUrlInput").value.trim();
    if (!url) { toast("先粘贴 GitHub 仓库链接"); return; }
    $("#repoModal").hidden = true;
    resolveRepoUrl(url);
  });
  const expBtn = $("#exportListBtn");
  if (expBtn) expBtn.addEventListener("click", exportList);
  const impBtn = $("#importListBtn");
  const impFile = $("#importListFile");
  if (impBtn && impFile) impBtn.addEventListener("click", () => impFile.click());
  if (impFile) impFile.addEventListener("change", () => {
    if (impFile.files && impFile.files[0]) importListFile(impFile.files[0]);
    impFile.value = "";
  });
  document.querySelectorAll("#themeSeg button").forEach((btn) => {
    btn.addEventListener("click", () => {
      themeMode = btn.dataset.theme;
      applyTheme();
      renderSettings();
    });
  });
  const glassRange = $("#glassRange");
  if (glassRange) glassRange.addEventListener("input", () => {
    glassLevel = Number(glassRange.value);
    applyTheme();
  });
  const updSel = $("#updateMirrorSelect");
  if (updSel) updSel.addEventListener("change", (e) => {
    const v = e.target.value;
    if (v.startsWith("manual:")) {
      settings.updateMirrorMode = "manual";
      settings.updateMirror = v.slice("manual:".length);
    } else {
      settings.updateMirrorMode = v;
    }
    saveSettings();
    renderSettings();
  });
  const retryBtn = $("#selfUpdateAutoRetryBtn");
  if (retryBtn) retryBtn.addEventListener("click", async () => {
    settings.updateMirrorMode = "auto";
    saveSettings();
    renderSettings();
    toast("已切到自动测速，重新检查更新");
    await checkSelfUpdate();
  });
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
  applyTheme();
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
  if (invoke) {
    // 启动静默热更新目录（失败回退当前目录，不打扰）
    setTimeout(async () => {
      try {
        const res = await invoke("refresh_catalog");
        if (res && res.ok) { await loadData(); renderAll(); }
      } catch (e) { /* 静默失败 */ }
    }, 900);
  }
  if (invoke && Object.keys(installed).length > 0) {
    // 已装软件静默检查更新（不阻塞首屏，失败不打扰）
    setTimeout(() => checkUpdates(false), 1600);
  }
}

init();
