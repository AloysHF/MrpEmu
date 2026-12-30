/* MrpEmu site behaviour: bilingual labels, compatibility gallery, counters,
   reveal animation and the mobile menu. Gallery entries live in this file. */

(function () {
  "use strict";

  var LANG_KEY = "mrpemu-site-lang";
  var I18N = {
    zh: {
      "nav.features": "能力", "nav.gallery": "游戏库", "nav.architecture": "架构",
      "nav.quickstart": "快速开始", "nav.play": "在线试玩",
      "hero.eyebrow": "MYTHROAD / MRP / RUST",
      "hero.title": "让功能机游戏<br><span class=\"accent\">重新跑起来</span>",
      "hero.sub": "MrpEmu 用 Rust 复刻 Mythroad 运行时。固定时钟回放、可脚本化按键，桌面、libretro 与浏览器共用同一颗核心。",
      "hero.play": "体验浏览器核心（实验性）→", "hero.compat": "查看兼容性表", "hero.release": "下载发行版",
      "hero.note": "游戏文件需自行准备并合法获取；本项目不分发任何 .mrp 游戏数据。",
      "phone.left": "菜单", "phone.right": "返回",
      "stat.titles": "款游戏已截图", "stat.resolution": "典型分辨率", "stat.frontends": "套前端", "stat.targets": "个构建目标",
      "about.title": "一个核心，三种玩法", "about.sub": "从 .mrp 包到画面输出，路径保持简单可审计。",
      "flow.package": "资源包 + 设备文件", "flow.output": "画面与按键", "flow.outputSub": "桌面 / 手柄 / 浏览器",
      "features.title": "为可复现而设计", "features.sub": "不是“能打开就算兼容”，而是每次都能跑出同一帧。",
      "f1.title": "确定性回放", "f1.body": "固定 30 Hz guest 时钟，不用墙钟计时；同一个包和同一串按键在任意机器上得到相同帧序列。",
      "f2.title": "脚本化按键", "f2.body": "按帧注入软键、方向键和数字键，把启动提示一路走到标题、菜单甚至游戏画面。",
      "f3.title": "截图即证据", "f3.body": "无头截图记录非零像素与颜色数；单色帧直接拒绝，不拿黑屏冒充兼容。",
      "f4.title": "105 款实测", "f4.body": "热门游戏语料逐款捕获，状态与采集配方逐条登记；不验证游戏内操作就不标 Playable。",
      "f5.title": "三端共用核心", "f5.body": "桌面前端、libretro 核心与 EmulatorJS 浏览器核心都调用同一套 mrpemu-core 行为。",
      "f6.title": "本地运行", "f6.body": "浏览器模式用 blob URL 读取你选中的文件，不上传、不托管任何游戏数据。",
      "gallery.title": "游戏画面库", "gallery.sub": "105 张真实捕获帧。点开状态标签可以筛选；每张卡片都写明分辨率与采集方式。",
      "filter.all": "全部", "filter.partial": "交互画面", "filter.boots": "启动画面", "filter.network": "网络受限",
      "gallery.search": "搜索游戏", "gallery.empty": "没有匹配的游戏。", "gallery.more": "显示更多",
      "gallery.foot": "画面说明与完整采集配方见兼容性文档。截图只证明画面被渲染，不代表完整流程或音频已验证。",
      "arch.title": "架构一览", "arch.frontend": "前端", "arch.target": "目标平台",
      "quick.title": "三步开始", "quick.build": "构建", "quick.buildBody": "桌面前端不依赖游戏数据即可编译。",
      "quick.run": "运行", "quick.runBody": "传入合法获取的 .mrp 文件；可选 --system-dir 加载设备文件。",
      "quick.capture": "复现截图", "quick.captureBody": "或用批处理脚本一次捕获整个语料库。",
      "play.eyebrow": "BROWSER MODE", "play.title": "先试一下，再决定要不要装",
      "play.sub": "在浏览器里选择本地 .mrp 文件，由 EmulatorJS + WASM 核心直接运行。核心仍属实验性，并非所有游戏都能运行；文件不会离开你的设备。",
      "play.button": "打开在线试玩 →",
      "footer.about": "用 Rust 写的 Mythroad / MRP 应用模拟器。", "footer.project": "项目", "footer.releases": "发行版",
      "footer.docs": "文档", "footer.compat": "兼容性表", "footer.standalone": "桌面前端", "footer.arch": "架构",
      "footer.disclaimer": "游戏数据版权归各自权利人所有。"
    },
    en: {
      "nav.features": "Features", "nav.gallery": "Gallery", "nav.architecture": "Architecture",
      "nav.quickstart": "Quick start", "nav.play": "Play in browser",
      "hero.eyebrow": "MYTHROAD / MRP / RUST",
      "hero.title": "Feature-phone games<br><span class=\"accent\">back in action</span>",
      "hero.sub": "MrpEmu reimplements the Mythroad runtime in Rust. Fixed-clock replay, scripted keys and one core shared by desktop, libretro and the browser.",
      "hero.play": "Try the browser core (experimental) →", "hero.compat": "Compatibility table", "hero.release": "Get a release",
      "hero.note": "Bring your own legally obtained game files; this project ships no .mrp data.",
      "phone.left": "MENU", "phone.right": "BACK",
      "stat.titles": "games captured", "stat.resolution": "typical display", "stat.frontends": "frontends", "stat.targets": "build targets",
      "about.title": "One core, three ways in", "about.sub": "From an .mrp package to pixels, the path stays short and auditable.",
      "flow.package": "package + device files", "flow.output": "Pixels and keys", "flow.outputSub": "desktop / gamepad / browser",
      "features.title": "Built for reproducibility", "features.sub": "Not just “it opens”, but the same frame every time.",
      "f1.title": "Deterministic replay", "f1.body": "A fixed 30 Hz guest clock, never wall time: the same package and key schedule produce the same frames on any machine.",
      "f2.title": "Scripted keys", "f2.body": "Inject soft keys, directions and digits at exact frames to walk from an audio prompt into a title, menu or game.",
      "f3.title": "Screenshots as evidence", "f3.body": "Headless captures report non-zero pixels and color count; single-color frames are rejected instead of passed off as compatible.",
      "f4.title": "105 titles measured", "f4.body": "Every title in the hot-game corpus is captured, with its status and recipe recorded. No Playable rating without verified in-game controls.",
      "f5.title": "Three frontends, one core", "f5.body": "Desktop, libretro and the EmulatorJS browser core all call the same mrpemu-core behaviour.",
      "f6.title": "Local by design", "f6.body": "Browser mode reads your selected file through a blob URL. Nothing is uploaded or hosted.",
      "gallery.title": "Game gallery", "gallery.sub": "105 real captured frames. Filter by status; each card records display size and capture recipe.",
      "filter.all": "All", "filter.partial": "Interactive", "filter.boots": "Startup", "filter.network": "Network blocked",
      "gallery.search": "Search games", "gallery.empty": "No matching games.", "gallery.more": "Show more",
      "gallery.foot": "Observed notes and exact recipes live in the compatibility document. A screenshot proves a screen rendered, not a full playthrough or working audio.",
      "arch.title": "Architecture at a glance", "arch.frontend": "Frontends", "arch.target": "Targets",
      "quick.title": "Three steps in", "quick.build": "Build", "quick.buildBody": "The desktop frontend builds without any game data.",
      "quick.run": "Run", "quick.runBody": "Pass a legally obtained .mrp file; optionally add --system-dir for device files.",
      "quick.capture": "Reproduce a capture", "quick.captureBody": "Or capture the whole corpus with the batch script.",
      "play.eyebrow": "BROWSER MODE", "play.title": "Try before you install",
      "play.sub": "Pick a local .mrp file in the browser and run it through the EmulatorJS + WASM core. The core is experimental and not every game runs; the file never leaves your device.",
      "play.button": "Open browser player →",
      "footer.about": "A Mythroad / MRP emulator written in Rust.", "footer.project": "Project", "footer.releases": "Releases",
      "footer.docs": "Docs", "footer.compat": "Compatibility", "footer.standalone": "Desktop frontend", "footer.arch": "Architecture",
      "footer.disclaimer": "Game data remains the property of its respective owners."
    }
  };

  var GALLERY = [
    {
      "n": 1,
      "package": "007烈焰行动.mrp",
      "title": "007烈焰行动",
      "screen": "240×320",
      "image": "images/hot/007烈焰行动.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "Flame title art with 007烈焰行动 branding and a menu list."
    },
    {
      "n": 2,
      "package": "311061魔神傲世录.mrp",
      "title": "311061魔神傲世录",
      "screen": "240×320",
      "image": "images/hot/311061魔神傲世录.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "Save-slot menu with two empty 存档1 slots; no gameplay entered."
    },
    {
      "n": 3,
      "package": "399356三国战纪灭神录（资）.mrp",
      "title": "399356三国战纪灭神录（资）",
      "screen": "240×320",
      "image": "images/hot/399356三国战纪灭神录（资）.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Black story page with Chinese verse text and a 返回 softkey."
    },
    {
      "n": 4,
      "package": "[破解]水果争霸.mrp",
      "title": "[破解]水果争霸",
      "screen": "240×320",
      "image": "images/hot/[破解]水果争霸.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "是否开启声音? audio prompt over a checkerboard background; scripted presses do not advance it."
    },
    {
      "n": 5,
      "package": "cs反恐-沙漠之狐破解版.mrp",
      "title": "cs反恐-沙漠之狐破解版",
      "screen": "240×320",
      "image": "images/hot/cs反恐-沙漠之狐破解版.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "The entry no longer attempts the network; the capture shows the application's own startup screen."
    },
    {
      "n": 6,
      "package": "Super赛亚人传说.mrp",
      "title": "Super赛亚人传说",
      "screen": "240×320",
      "image": "images/hot/Super赛亚人传说.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Dark screen with faint title text; no menu or gameplay reached."
    },
    {
      "n": 7,
      "package": "Super赛亚人传说（已破解）(1).mrp",
      "title": "Super赛亚人传说（已破解）(1)",
      "screen": "240×320",
      "image": "images/hot/Super赛亚人传说（已破解）(1).png",
      "status": "Boots only",
      "capture": "200f idle",
      "note": "Idle capture shown: 声音设置 with 是否开启声音? / 开启 / 关闭. The scripted run did not render a frame."
    },
    {
      "n": 8,
      "package": "Super赛亚人传说（已破解）.mrp",
      "title": "Super赛亚人传说（已破解）",
      "screen": "240×320",
      "image": "images/hot/Super赛亚人传说（已破解）.png",
      "status": "Boots only",
      "capture": "200f idle",
      "note": "Idle capture shown: 声音设置 with 是否开启声音? / 开启 / 关闭. The scripted run did not render a frame."
    },
    {
      "n": 9,
      "package": "【古惑仔】.mrp",
      "title": "【古惑仔】",
      "screen": "240×320",
      "image": "images/hot/【古惑仔】.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "古惑仔 胜者为王 title art with 开始游戏 and a promotional footer."
    },
    {
      "n": 10,
      "package": "七龙珠悟空传说破解版.mrp",
      "title": "七龙珠悟空传说破解版",
      "screen": "240×320",
      "image": "images/hot/七龙珠悟空传说破解版.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "七龙珠悟空传说 title art with a 新篇冒险 menu; the SDK check completes on the first key."
    },
    {
      "n": 11,
      "package": "七龙珠暴力格斗破解版.mrp",
      "title": "七龙珠暴力格斗破解版",
      "screen": "240×320",
      "image": "images/hot/七龙珠暴力格斗破解版.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "The entry no longer attempts the network; the capture shows the application's own startup screen."
    },
    {
      "n": 12,
      "package": "万魔诛神-赤艳苍穹_1002.mrp",
      "title": "万魔诛神-赤艳苍穹_1002",
      "screen": "240×320",
      "image": "images/hot/万魔诛神-赤艳苍穹_1002.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Illustrated title art; no menu reached."
    },
    {
      "n": 13,
      "package": "三国战鼓争霸破解版.mrp",
      "title": "三国战鼓争霸破解版",
      "screen": "240×320",
      "image": "images/hot/三国战鼓争霸破解版.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "三国战鼓争霸 title card with 开始游戏 / 点击开始."
    },
    {
      "n": 14,
      "package": "三国猛将关羽传.mrp",
      "title": "三国猛将关羽传",
      "screen": "240×320",
      "image": "images/hot/三国猛将关羽传.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Instruction text with a 请稍候… prompt; gameplay not reached."
    },
    {
      "n": 15,
      "package": "三角洲特种部队2.mrp",
      "title": "三角洲特种部队2",
      "screen": "240×320",
      "image": "images/hot/三角洲特种部队2.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "三角洲特种部队2 title art with a 开始游戏 button."
    },
    {
      "n": 16,
      "package": "上海滩风雨迷情.mrp",
      "title": "上海滩风雨迷情",
      "screen": "240×320",
      "image": "images/hot/上海滩风雨迷情.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "The entry no longer attempts the network; the capture shows the application's own startup screen."
    },
    {
      "n": 17,
      "package": "仙女奇缘.mrp",
      "title": "仙女奇缘",
      "screen": "240×320",
      "image": "images/hot/仙女奇缘.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Red decorative screen with a character sprite; no menu visible."
    },
    {
      "n": 18,
      "package": "倚天屠龙绝情剑.mrp",
      "title": "倚天屠龙绝情剑",
      "screen": "240×320",
      "image": "images/hot/倚天屠龙绝情剑.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Loading bar with 加载游戏资源 24%."
    },
    {
      "n": 19,
      "package": "倩女幽魂-媚妖情缘.mrp",
      "title": "倩女幽魂-媚妖情缘",
      "screen": "240×320",
      "image": "images/hot/倩女幽魂-媚妖情缘.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "The entry no longer attempts the network; the capture shows the application's own startup screen."
    },
    {
      "n": 20,
      "package": "僵尸达人(令牌+广告条).mrp",
      "title": "僵尸达人(令牌+广告条)",
      "screen": "240×320",
      "image": "images/hot/僵尸达人(令牌+广告条).png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "Grass battlefield with tutorial text, unit icons and HUD; gameplay screen reached."
    },
    {
      "n": 21,
      "package": "六指琴魔.mrp",
      "title": "六指琴魔",
      "screen": "240×320",
      "image": "images/hot/六指琴魔.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "White splash with a green 巴米巴 logo."
    },
    {
      "n": 22,
      "package": "剑侠奇缘.mrp",
      "title": "剑侠奇缘",
      "screen": "240×320",
      "image": "images/hot/剑侠奇缘.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "Grid puzzle board with colored tiles and a bottom control bar."
    },
    {
      "n": 23,
      "package": "剑侠无双魔女情破解版.mrp",
      "title": "剑侠无双魔女情破解版",
      "screen": "240×320",
      "image": "images/hot/剑侠无双魔女情破解版.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "剑侠无双 魔女情 title art with a start button."
    },
    {
      "n": 24,
      "package": "劲爆摩托-破解版无rc.mrp",
      "title": "劲爆摩托-破解版无rc",
      "screen": "240×320",
      "image": "images/hot/劲爆摩托-破解版无rc.png",
      "status": "Boots only",
      "capture": "1200f + 6×lsk + lsk/ok 700–900",
      "note": "Title screen with 开始游戏; the payment-plugin download is answered by the offline simulator."
    },
    {
      "n": 25,
      "package": "华山论剑.mrp",
      "title": "华山论剑",
      "screen": "240×320",
      "image": "images/hot/华山论剑.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Dark story page ending with 杨过林要走！."
    },
    {
      "n": 26,
      "package": "华山论剑破解版.mrp",
      "title": "华山论剑破解版",
      "screen": "240×320",
      "image": "images/hot/华山论剑破解版.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "The same 杨过林要走！ story page in the cracked build."
    },
    {
      "n": 27,
      "package": "南京颂歌街头霸王.mrp",
      "title": "南京颂歌街头霸王",
      "screen": "240×320",
      "image": "images/hot/南京颂歌街头霸王.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "The entry no longer attempts the network; the capture shows the application's own startup screen."
    },
    {
      "n": 28,
      "package": "反恐奇兵-沙鹰行动.mrp",
      "title": "反恐奇兵-沙鹰行动",
      "screen": "240×320",
      "image": "images/hot/反恐奇兵-沙鹰行动.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "第1章 阿富汗 story text; gameplay not reached."
    },
    {
      "n": 29,
      "package": "变形战机.mrp",
      "title": "变形战机",
      "screen": "240×320",
      "image": "images/hot/变形战机.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "选择关卡 screen with a stage thumbnail and character portrait."
    },
    {
      "n": 30,
      "package": "口袋灵兽.mrp",
      "title": "口袋灵兽",
      "screen": "240×320",
      "image": "images/hot/口袋灵兽.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "Ice-block tile map with crystal pillars; a challenger's dialog opens over the lower part."
    },
    {
      "n": 31,
      "package": "合金弹头-万能战车.mrp",
      "title": "合金弹头-万能战车",
      "screen": "240×320",
      "image": "images/hot/合金弹头-万能战车.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "Side-scrolling stage with HUD and characters; gameplay reached, in-game controls unverified."
    },
    {
      "n": 32,
      "package": "合金弹头：东京沉没.mrp",
      "title": "合金弹头：东京沉没",
      "screen": "240×320",
      "image": "images/hot/合金弹头：东京沉没.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "START GAME menu with a 是否开启声音 prompt."
    },
    {
      "n": 33,
      "package": "名侦探柯南-南京颂歌（破解版）.mrp",
      "title": "名侦探柯南-南京颂歌（破解版）",
      "screen": "240×320",
      "image": "images/hot/名侦探柯南-南京颂歌（破解版）.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "The entry no longer attempts the network; the capture shows the application's own startup screen."
    },
    {
      "n": 34,
      "package": "周杰伦大灌篮.mrp",
      "title": "周杰伦大灌篮",
      "screen": "240×320",
      "image": "images/hot/周杰伦大灌篮.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "Basketball menu with 退出 / 新游戏 / 读游戏记录."
    },
    {
      "n": 35,
      "package": "圣剑封魔录.mrp",
      "title": "圣剑封魔录",
      "screen": "240×320",
      "image": "images/hot/圣剑封魔录.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Black story page with verse text and a 跳过 softkey; the SDK check completes on the first key."
    },
    {
      "n": 36,
      "package": "圣魔之血.mrp",
      "title": "圣魔之血",
      "screen": "240×320",
      "image": "images/hot/圣魔之血.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "声音设置 screen with 是否开启声音? and 是/否."
    },
    {
      "n": 37,
      "package": "地下城魔兽mrpyx.cn_1002.mrp",
      "title": "地下城魔兽mrpyx.cn_1002",
      "screen": "240×320",
      "image": "images/hot/地下城魔兽mrpyx.cn_1002.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "SPHINX 大连斯芬克斯 vendor logo after the SDK check."
    },
    {
      "n": 38,
      "package": "大富翁.mrp",
      "title": "大富翁",
      "screen": "240×320",
      "image": "images/hot/大富翁.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "大富翁4 board with a tutorial popup and HUD; gameplay reached."
    },
    {
      "n": 39,
      "package": "大话三国(三英现世)吞食天地系列.mrp",
      "title": "大话三国(三英现世)吞食天地系列",
      "screen": "240×320",
      "image": "images/hot/大话三国(三英现世)吞食天地系列.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "选择存档位置 dialog with 记录一 / 记录二."
    },
    {
      "n": 40,
      "package": "大鱼吃小鱼-破解版无rc.mrp",
      "title": "大鱼吃小鱼-破解版无rc",
      "screen": "240×320",
      "image": "images/hot/大鱼吃小鱼-破解版无rc.png",
      "status": "Boots only",
      "capture": "200f idle",
      "note": "Idle capture shown: title artwork with an audio prompt. The six-press run reaches a server-failure page."
    },
    {
      "n": 41,
      "package": "夺宝奇缘1.mrp",
      "title": "夺宝奇缘1",
      "screen": "240×320",
      "image": "images/hot/夺宝奇缘1.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Illustrated character art; no menu reached."
    },
    {
      "n": 42,
      "package": "夺宝奇缘2.mrp",
      "title": "夺宝奇缘2",
      "screen": "240×320",
      "image": "images/hot/夺宝奇缘2.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Red splash with 传奇无限 calligraphy."
    },
    {
      "n": 43,
      "package": "宠物王国白金.mrp",
      "title": "宠物王国白金",
      "screen": "240×320",
      "image": "images/hot/宠物王国白金.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Loading progress bar."
    },
    {
      "n": 44,
      "package": "寻仙记-问道.mrp",
      "title": "寻仙记-问道",
      "screen": "240×320",
      "image": "images/hot/寻仙记-问道.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Story text beginning 孤山派白衣少年…."
    },
    {
      "n": 45,
      "package": "少林寺2.mrp",
      "title": "少林寺2",
      "screen": "240×320",
      "image": "images/hot/少林寺2.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "加载中… dark loading screen."
    },
    {
      "n": 46,
      "package": "山脊赛车-无rc破解版.mrp",
      "title": "山脊赛车-无rc破解版",
      "screen": "240×320",
      "image": "images/hot/山脊赛车-无rc破解版.png",
      "status": "Boots only",
      "capture": "200f idle",
      "note": "Idle capture shown: 山脊赛车 title art with an audio prompt. The six-press run reaches a server-failure page."
    },
    {
      "n": 47,
      "package": "已破-斯芬克仙游九重天_大屏动作格斗.mrp",
      "title": "已破-斯芬克仙游九重天_大屏动作格斗",
      "screen": "240×320",
      "image": "images/hot/已破-斯芬克仙游九重天_大屏动作格斗.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "玩玩吧 我要冒泡 vendor splash after the SDK check."
    },
    {
      "n": 48,
      "package": "已破传奇地下城魔兽 240 320.mrp",
      "title": "已破传奇地下城魔兽 240 320",
      "screen": "240×320",
      "image": "images/hot/已破传奇地下城魔兽 240 320.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "SPHINX 大连斯芬克斯 vendor logo after the SDK check."
    },
    {
      "n": 49,
      "package": "幻想水浒武松传.mrp",
      "title": "幻想水浒武松传",
      "screen": "240×320",
      "image": "images/hot/幻想水浒武松传.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Blue story panel with narrative text."
    },
    {
      "n": 50,
      "package": "开心农场-破解版无rc.mrp",
      "title": "开心农场-破解版无rc",
      "screen": "240×320",
      "image": "images/hot/开心农场-破解版无rc.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "开心农场 title menu with 开始游戏 / 游戏帮助 / 退出游戏."
    },
    {
      "n": 51,
      "package": "异界传说之枪魂无敌.mrp",
      "title": "异界传说之枪魂无敌",
      "screen": "240×320",
      "image": "images/hot/异界传说之枪魂无敌.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "打开声音 / 关闭声音 dialog over illustrated background."
    },
    {
      "n": 52,
      "package": "弹弹达人堂.mrp",
      "title": "弹弹达人堂",
      "screen": "240×320",
      "image": "images/hot/弹弹达人堂.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "White splash with a green m logo."
    },
    {
      "n": 53,
      "package": "御剑江湖仙魔劫.mrp",
      "title": "御剑江湖仙魔劫",
      "screen": "240×320",
      "image": "images/hot/御剑江湖仙魔劫.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "三消教程 tutorial panel with illustrated mode choices."
    },
    {
      "n": 54,
      "package": "怪物猎人.mrp",
      "title": "怪物猎人",
      "screen": "240×320",
      "image": "images/hot/怪物猎人.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "The entry no longer attempts the network; the capture shows the application's own startup screen."
    },
    {
      "n": 55,
      "package": "恶魔猎手1.mrp",
      "title": "恶魔猎手1",
      "screen": "240×320",
      "image": "images/hot/恶魔猎手1.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "SPHINX 大连斯芬克斯 vendor logo after the SDK check."
    },
    {
      "n": 56,
      "package": "恶魔猎手2.mrp",
      "title": "恶魔猎手2",
      "screen": "240×320",
      "image": "images/hot/恶魔猎手2.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "SPHINX 大连斯芬克斯 vendor logo after the SDK check."
    },
    {
      "n": 57,
      "package": "恶魔猎手3正版.mrp",
      "title": "恶魔猎手3正版",
      "screen": "240×320",
      "image": "images/hot/恶魔猎手3正版.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "SPHINX 大连斯芬克斯 vendor logo after the SDK check."
    },
    {
      "n": 58,
      "package": "战国英雄传.mrp",
      "title": "战国英雄传",
      "screen": "240×320",
      "image": "images/hot/战国英雄传.png",
      "status": "Boots only",
      "capture": "200f idle",
      "note": "Idle capture shown: scroll-style title art. The six-press run reaches only a loading screen."
    },
    {
      "n": 59,
      "package": "指环王之霍比特人正版（240x400）.mrp",
      "title": "指环王之霍比特人正版（240x400）",
      "screen": "240×400",
      "image": "images/hot/指环王之霍比特人正版（240x400）.png",
      "status": "Boots only",
      "capture": "200f idle",
      "note": "Idle capture shown: a menu panel on a 240×400 screen. The six-press run reaches a server-failure page."
    },
    {
      "n": 60,
      "package": "掌娱最终幻想.mrp",
      "title": "掌娱最终幻想",
      "screen": "240×320",
      "image": "images/hot/掌娱最终幻想.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "最终幻想 title art with 开始游戏."
    },
    {
      "n": 61,
      "package": "斯芬克斯神兽传说3(破解版).mrp",
      "title": "斯芬克斯神兽传说3(破解版)",
      "screen": "240×320",
      "image": "images/hot/斯芬克斯神兽传说3(破解版).png",
      "status": "Partial",
      "capture": "900f + lsk 30,620,660,740 + ok 700 + rsk 800",
      "note": "Opening village after the prologue. With the original plugins/netpay.mrp mounted, the first herb-gathering quest loads. Later quests are unverified."
    },
    {
      "n": 62,
      "package": "新大唐双龙传.mrp",
      "title": "新大唐双龙传",
      "screen": "240×320",
      "image": "images/hot/新大唐双龙传.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Story text 宁汉末年，群雄并起，英雄辈出。"
    },
    {
      "n": 63,
      "package": "新少林寺2011.mrp",
      "title": "新少林寺2011",
      "screen": "240×320",
      "image": "images/hot/新少林寺2011.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "初始化中… progress screen with 确定 / 取消."
    },
    {
      "n": 64,
      "package": "新神兽传说使命召唤(破解版).mrp",
      "title": "新神兽传说使命召唤(破解版)",
      "screen": "240×320",
      "image": "images/hot/新神兽传说使命召唤(破解版).png",
      "status": "Partial",
      "capture": "1100f + lsk 30,620 + ok 900,1000",
      "note": "Town map with the hero and a villager's dialog after the title; gameplay reached, in-game controls unverified."
    },
    {
      "n": 65,
      "package": "新神兽传说使命召唤.mrp",
      "title": "新神兽传说使命召唤",
      "screen": "240×320",
      "image": "images/hot/新神兽传说使命召唤.png",
      "status": "Partial",
      "capture": "1100f + lsk 30,620 + ok 900,1000",
      "note": "Town map with the hero and a villager's dialog after the title; gameplay reached, in-game controls unverified."
    },
    {
      "n": 66,
      "package": "星际争霸.mrp",
      "title": "星际争霸",
      "screen": "240×320",
      "image": "images/hot/星际争霸.png",
      "status": "Boots only",
      "capture": "600f + 6×lsk with --system-dir",
      "note": "Title screen with 开始游戏 using the Flash engine plugin mounted from device files."
    },
    {
      "n": 67,
      "package": "最终幻想.mrp",
      "title": "最终幻想",
      "screen": "240×320",
      "image": "images/hot/最终幻想.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "最终幻想 title art with 开始游戏."
    },
    {
      "n": 68,
      "package": "最终幻想之水晶塔防.mrp",
      "title": "最终幻想之水晶塔防",
      "screen": "240×320",
      "image": "images/hot/最终幻想之水晶塔防.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "进入游戏是否运行? tutorial prompt with 确定 / 取消 and mode buttons."
    },
    {
      "n": 69,
      "package": "机甲风暴.mrp",
      "title": "机甲风暴",
      "screen": "240×320",
      "image": "images/hot/机甲风暴.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "Mech-training room with the 莱依老师 dialog, HUD and sprites; gameplay reached, in-game controls unverified."
    },
    {
      "n": 70,
      "package": "杀戮街头.mrp",
      "title": "杀戮街头",
      "screen": "240×320",
      "image": "images/hot/杀戮街头.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "凯科信息 / TrumpTek logo splash."
    },
    {
      "n": 71,
      "package": "枭龙战机.mrp",
      "title": "枭龙战机",
      "screen": "240×320",
      "image": "images/hot/枭龙战机.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "Top-down shooter stage with HUD and player ship."
    },
    {
      "n": 72,
      "package": "核心危机.mrp",
      "title": "核心危机",
      "screen": "240×320",
      "image": "images/hot/核心危机.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "是否开启声音? audio prompt; scripted presses do not advance it."
    },
    {
      "n": 73,
      "package": "梦幻修仙录(梦幻诛仙2).mrp",
      "title": "梦幻修仙录(梦幻诛仙2)",
      "screen": "240×320",
      "image": "images/hot/梦幻修仙录(梦幻诛仙2).png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Illustrated character cards splash."
    },
    {
      "n": 74,
      "package": "梦幻西游-无敌战神.mrp",
      "title": "梦幻西游-无敌战神",
      "screen": "240×320",
      "image": "images/hot/梦幻西游-无敌战神.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "The entry no longer attempts the network; the capture shows the application's own startup screen."
    },
    {
      "n": 75,
      "package": "植物僵尸2-破解版无rc.mrp",
      "title": "植物僵尸2-破解版无rc",
      "screen": "240×320",
      "image": "images/hot/植物僵尸2-破解版无rc.png",
      "status": "Partial",
      "capture": "900f + 6×lsk + lsk/ok 700–800",
      "note": "Lawn gameplay with HUD and planting controls; the payment-plugin download is answered by the offline simulator."
    },
    {
      "n": 76,
      "package": "武林Q传3-洞房花烛.mrp",
      "title": "武林Q传3-洞房花烛",
      "screen": "240×320",
      "image": "images/hot/武林Q传3-洞房花烛.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "人物到达相应装备等级要求后才可以穿上 with a progress bar."
    },
    {
      "n": 77,
      "package": "武林群侠令狐冲.mrp",
      "title": "武林群侠令狐冲",
      "screen": "240×320",
      "image": "images/hot/武林群侠令狐冲.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "武林群侠 令狐冲 title art with 开始游戏."
    },
    {
      "n": 78,
      "package": "水墨象棋破解版.mrp",
      "title": "水墨象棋破解版",
      "screen": "240×320",
      "image": "images/hot/水墨象棋破解版.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "水墨象棋 title art."
    },
    {
      "n": 79,
      "package": "江湖刀剑笑.mrp",
      "title": "江湖刀剑笑",
      "screen": "240×320",
      "image": "images/hot/江湖刀剑笑.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "江湖刀剑笑 title art with 开始游戏."
    },
    {
      "n": 80,
      "package": "漂流幻境之美眉岛_1005.mrp",
      "title": "漂流幻境之美眉岛_1005",
      "screen": "240×320",
      "image": "images/hot/漂流幻境之美眉岛_1005.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "Main menu with 开始游戏, 继续游戏 and 游戏相册; the SDK check completes on the first key."
    },
    {
      "n": 81,
      "package": "热血三国.mrp",
      "title": "热血三国",
      "screen": "240×320",
      "image": "images/hot/热血三国.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "是否开启音效? audio prompt."
    },
    {
      "n": 82,
      "package": "画皮.mrp",
      "title": "画皮",
      "screen": "240×320",
      "image": "images/hot/画皮.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "画皮 title art with a character illustration."
    },
    {
      "n": 83,
      "package": "真武三国志.mrp",
      "title": "真武三国志",
      "screen": "240×320",
      "image": "images/hot/真武三国志.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Story text 宁汉末年，群雄并起，英雄辈出。"
    },
    {
      "n": 84,
      "package": "神雕侠侣.mrp",
      "title": "神雕侠侣",
      "screen": "240×320",
      "image": "images/hot/神雕侠侣.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "神雕侠侣 title art with two characters."
    },
    {
      "n": 85,
      "package": "精灵勇士魔王大陆.mrp",
      "title": "精灵勇士魔王大陆",
      "screen": "240×320",
      "image": "images/hot/精灵勇士魔王大陆.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "World map with a 第一次运行游戏，是否进入教程? prompt and buttons."
    },
    {
      "n": 86,
      "package": "花木兰巾帼英雄.mrp",
      "title": "花木兰巾帼英雄",
      "screen": "240×320",
      "image": "images/hot/花木兰巾帼英雄.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "是否开启声音? prompt with a warning about closing sound."
    },
    {
      "n": 87,
      "package": "血战上海滩（模拟器可玩版）.mrp",
      "title": "血战上海滩（模拟器可玩版）",
      "screen": "240×320",
      "image": "images/hot/血战上海滩（模拟器可玩版）.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "血战上海滩 title art."
    },
    {
      "n": 88,
      "package": "西游战神-七十二变_1002.mrp",
      "title": "西游战神-七十二变_1002",
      "screen": "240×320",
      "image": "images/hot/西游战神-七十二变_1002.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "是否开启音效? prompt; the SDK check completes on the first key."
    },
    {
      "n": 89,
      "package": "西门庆Q传.mrp",
      "title": "西门庆Q传",
      "screen": "240×320",
      "image": "images/hot/西门庆Q传.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "The entry no longer attempts the network; the capture shows the application's own startup screen."
    },
    {
      "n": 90,
      "package": "让炮弹飞.mrp",
      "title": "让炮弹飞",
      "screen": "240×320",
      "image": "images/hot/让炮弹飞.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "The entry no longer attempts the network; the capture shows the application's own startup screen."
    },
    {
      "n": 91,
      "package": "诛仙2~倾城媚狐正版（240x400）.mrp",
      "title": "诛仙2~倾城媚狐正版（240x400）",
      "screen": "240×400",
      "image": "images/hot/诛仙2~倾城媚狐正版（240x400）.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "打开声音 / 进入游戏 menu on a 240×400 screen."
    },
    {
      "n": 92,
      "package": "诛仙九神器.mrp",
      "title": "诛仙九神器",
      "screen": "240×320",
      "image": "images/hot/诛仙九神器.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "诛仙九神器 title art with 开始游戏."
    },
    {
      "n": 93,
      "package": "轩辕之纹千年劫破解版.mrp",
      "title": "轩辕之纹千年劫破解版",
      "screen": "240×320",
      "image": "images/hot/轩辕之纹千年劫破解版.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "轩辕之纹 千年劫 title art with 新游戏 / 读取游戏."
    },
    {
      "n": 94,
      "package": "逍遥剑侠传.mrp",
      "title": "逍遥剑侠传",
      "screen": "240×320",
      "image": "images/hot/逍遥剑侠传.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "加载游戏资源 24% loading screen."
    },
    {
      "n": 95,
      "package": "逍遥寻秦录破解版.mrp",
      "title": "逍遥寻秦录破解版",
      "screen": "240×320",
      "image": "images/hot/逍遥寻秦录破解版.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "Tiled RPG field with sprites, HUD and instruction text; gameplay reached."
    },
    {
      "n": 96,
      "package": "野蛮女教师.mrp",
      "title": "野蛮女教师",
      "screen": "240×320",
      "image": "images/hot/野蛮女教师.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "载入中… with a progress bar."
    },
    {
      "n": 97,
      "package": "银河争霸：钢铁武姬.mrp",
      "title": "银河争霸：钢铁武姬",
      "screen": "240×320",
      "image": "images/hot/银河争霸：钢铁武姬.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "皇叔是否重生? dialog with 是 / 否."
    },
    {
      "n": 98,
      "package": "雪饮狂刀.mrp",
      "title": "雪饮狂刀",
      "screen": "240×320",
      "image": "images/hot/雪饮狂刀.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "雪饮狂刀 title art."
    },
    {
      "n": 99,
      "package": "雷电战机.mrp",
      "title": "雷电战机",
      "screen": "240×320",
      "image": "images/hot/雷电战机.png",
      "status": "Partial",
      "capture": "200f + 6×lsk",
      "note": "Top-down shooter stage with score and HUD; gameplay reached."
    },
    {
      "n": 100,
      "package": "飘渺傲剑录.mrp",
      "title": "飘渺傲剑录",
      "screen": "240×320",
      "image": "images/hot/飘渺傲剑录.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "飘渺傲剑录 title art with a character."
    },
    {
      "n": 101,
      "package": "魔神英雄传.mrp",
      "title": "魔神英雄传",
      "screen": "240×320",
      "image": "images/hot/魔神英雄传.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "MoxiGame splash."
    },
    {
      "n": 102,
      "package": "鸳鸯蝴蝶剑.mrp",
      "title": "鸳鸯蝴蝶剑",
      "screen": "240×320",
      "image": "images/hot/鸳鸯蝴蝶剑.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "失败 message with task text and a loading bar."
    },
    {
      "n": 103,
      "package": "龙剑江湖任务破解.mrp",
      "title": "龙剑江湖任务破解",
      "screen": "240×320",
      "image": "images/hot/龙剑江湖任务破解.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "The entry no longer attempts the network; the capture shows the application's own startup screen."
    },
    {
      "n": 104,
      "package": "龙珠z赛亚人来袭破解版.mrp",
      "title": "龙珠z赛亚人来袭破解版",
      "screen": "240×320",
      "image": "images/hot/龙珠z赛亚人来袭破解版.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "Story text 遥远的宇宙中… with a comet image."
    },
    {
      "n": 105,
      "package": "龙珠之进化破解版.mrp",
      "title": "龙珠之进化破解版",
      "screen": "240×320",
      "image": "images/hot/龙珠之进化破解版.png",
      "status": "Boots only",
      "capture": "200f + 6×lsk",
      "note": "The entry no longer attempts the network; the capture shows the application's own startup screen."
    }
  ];

  var currentLang = "zh";
  try {
    currentLang = localStorage.getItem(LANG_KEY) === "en" ? "en" : "zh";
  } catch (e) { /* storage may be unavailable */ }

  function applyLang(lang) {
    currentLang = lang;
    document.documentElement.lang = lang === "zh" ? "zh-CN" : "en";
    var dict = I18N[lang];
    var nodes = document.querySelectorAll("[data-i18n]");
    for (var i = 0; i < nodes.length; i++) {
      var key = nodes[i].getAttribute("data-i18n");
      if (dict[key] !== undefined) nodes[i].innerHTML = dict[key];
    }
    var toggle = document.getElementById("lang-toggle");
    if (toggle) toggle.textContent = lang === "zh" ? "EN" : "中文";
    document.title = lang === "zh"
      ? "MrpEmu — MRP 游戏，回到桌面"
      : "MrpEmu — MRP games, back in action";
    try { localStorage.setItem(LANG_KEY, lang); } catch (e) { /* ignore */ }
  }

  function setupLang() {
    var toggle = document.getElementById("lang-toggle");
    if (!toggle) return;
    toggle.addEventListener("click", function () {
      applyLang(currentLang === "zh" ? "en" : "zh");
      renderGallery();
    });
  }

  function setupBurger() {
    var burger = document.getElementById("nav-burger");
    var links = document.getElementById("nav-links");
    if (!burger || !links) return;
    burger.addEventListener("click", function () {
      var open = links.classList.toggle("open");
      burger.setAttribute("aria-expanded", open ? "true" : "false");
    });
    links.addEventListener("click", function (event) {
      if (event.target.tagName === "A") {
        links.classList.remove("open");
        burger.setAttribute("aria-expanded", "false");
      }
    });
  }

  function setupReveal() {
    if (!("IntersectionObserver" in window)) return;
    var targets = document.querySelectorAll(".section-title, .section-sub, .feature-card, .quick-card, .arch-box, .game-card, .stat, .flow-node");
    for (var i = 0; i < targets.length; i++) targets[i].classList.add("reveal");
    var observer = new IntersectionObserver(function (entries) {
      entries.forEach(function (entry) {
        if (entry.isIntersecting) {
          entry.target.classList.add("visible");
          observer.unobserve(entry.target);
        }
      });
    }, { threshold: 0.1 });
    targets.forEach(function (node) { observer.observe(node); });
  }

  function setupCounters() {
    var nodes = document.querySelectorAll("[data-count]");
    function run(node) {
      var target = Number(node.getAttribute("data-count"));
      var start = performance.now();
      function frame(now) {
        var p = Math.min(1, (now - start) / 1100);
        node.textContent = String(Math.round(target * (1 - Math.pow(1 - p, 3))));
        if (p < 1) requestAnimationFrame(frame);
      }
      requestAnimationFrame(frame);
    }
    if (!("IntersectionObserver" in window)) {
      nodes.forEach(run);
      return;
    }
    var observer = new IntersectionObserver(function (entries) {
      entries.forEach(function (entry) {
        if (entry.isIntersecting) {
          run(entry.target);
          observer.unobserve(entry.target);
        }
      });
    }, { threshold: 0.5 });
    nodes.forEach(function (node) { observer.observe(node); });
  }

  function docsRoot() {
    // Deployed site lives at the repository root; a local checkout serves
    // index.html from site/, so docs/ is one level up there.
    var path = window.location.pathname;
    if (/(^|\/)site\/(index\.html)?$/.test(path)) return new URL("../docs/", window.location.href);
    return new URL("docs/", window.location.href);
  }

  function imageUrl(entry) {
    return new URL(entry.image, docsRoot()).href;
  }

  function statusClass(status) {
    if (status === "Partial") return "badge-Partial";
    if (status.indexOf("Blocked") === 0) return "badge-Network";
    return "badge-Boots";
  }

  var activeFilter = "all";
  var query = "";
  var visibleCount = 24;
  var PAGE = 24;

  function renderGallery() {
    var grid = document.getElementById("gallery-grid");
    if (!grid) return;
    var data = GALLERY;
    var needle = query.trim().toLowerCase();
    var filtered = data.filter(function (entry) {
      var matchesFilter = activeFilter === "all" || entry.status === activeFilter;
      var haystack = (entry.title + " " + entry.package + " " + entry.note).toLowerCase();
      return matchesFilter && (!needle || haystack.indexOf(needle) !== -1);
    });

    grid.textContent = "";
    var slice = filtered.slice(0, visibleCount);
    slice.forEach(function (entry) {
      var card = document.createElement("article");
      card.className = "game-card";

      var shot = document.createElement("div");
      shot.className = "game-shot";
      var img = document.createElement("img");
      img.src = imageUrl(entry);
      img.alt = entry.title + " capture";
      img.loading = "lazy";
      img.width = 240;
      img.height = 320;
      var num = document.createElement("span");
      num.className = "game-num";
      num.textContent = "#" + entry.n;
      shot.appendChild(img);
      shot.appendChild(num);

      var info = document.createElement("div");
      info.className = "game-info";
      var title = document.createElement("h3");
      title.className = "game-title";
      title.textContent = entry.title;
      title.title = entry.package;
      var meta = document.createElement("div");
      meta.className = "game-meta";
      var badge = document.createElement("span");
      badge.className = "badge " + statusClass(entry.status);
      badge.textContent = entry.status;
      var screen = document.createElement("span");
      screen.textContent = entry.screen;
      var capture = document.createElement("span");
      capture.textContent = entry.capture;
      meta.appendChild(badge);
      meta.appendChild(screen);
      meta.appendChild(capture);
      var note = document.createElement("p");
      note.className = "game-note";
      note.textContent = entry.note;
      info.appendChild(title);
      info.appendChild(meta);
      info.appendChild(note);

      card.appendChild(shot);
      card.appendChild(info);
      grid.appendChild(card);
    });

    document.getElementById("gallery-empty").hidden = filtered.length !== 0;
    var more = document.getElementById("gallery-more");
    more.hidden = filtered.length <= visibleCount;
    more.textContent = I18N[currentLang]["gallery.more"] +
      " (" + Math.min(visibleCount, filtered.length) + "/" + filtered.length + ")";
  }

  function setupGallery() {
    var filters = document.getElementById("gallery-filters");
    if (filters) {
      filters.addEventListener("click", function (event) {
        var button = event.target.closest("button[data-filter]");
        if (!button) return;
        visibleCount = PAGE;
        activeFilter = button.getAttribute("data-filter");
        filters.querySelectorAll(".chip").forEach(function (chip) {
          chip.classList.toggle("is-active", chip === button);
        });
        renderGallery();
      });
    }
    var search = document.getElementById("gallery-search");
    if (search) {
      search.addEventListener("input", function () {
        query = search.value;
        visibleCount = PAGE;
        renderGallery();
      });
    }
    var more = document.getElementById("gallery-more");
    if (more) {
      more.addEventListener("click", function () {
        visibleCount += PAGE;
        renderGallery();
      });
    }

    var data = GALLERY;
    var heroShot = document.getElementById("hero-shot");
    if (heroShot && data.length) {
      var hero = data.filter(function (entry) { return entry.title === "大富翁"; })[0] || data[0];
      heroShot.src = imageUrl(hero);
      heroShot.alt = hero.title;
    }
    renderGallery();
  }

  applyLang(currentLang);
  setupLang();
  setupBurger();
  setupReveal();
  setupCounters();
  setupGallery();
})();
