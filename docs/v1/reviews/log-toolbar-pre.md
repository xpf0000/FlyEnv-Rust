# W1 共享日志页独立前审

原版 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，原版工作树干净。先以固定提交检索源码、历史、消费者和已有截图。本节落盘前未打开 Rust 共享日志实现。只读调查，未运行 GUI。

## 原版行为清单

| 行为 | 原版源证据与处置 |
| --- | --- |
| W1-L1 编辑器卡 | Nginx、Redis、RustFS 等从模块 Index 页直接绑定类型，`Logs.vue` 的 `.module-config > el-card` 中 div.block 是唯一正文，`#footer` 挂三按钮 ToolVM。原版 Main.vue 中 `ElConfigProvider → #container > Aside + router-view` 决定样式作用域。原版 `style/index.scss:244–326,331–365` 使 `.main-block` 为剩余纵向空间，padding 20/8/20/0、背景卡占该区域，body padding 8 且不自行滚动，编辑器撑满其宽高。卡 footer 独立 flex-shrink 0，`.tool` 是 full-width 左对齐 flex。亮暗卡配色由共享 SCSS/ElementPlus，非 Log.vue 自有配色。直接转译容器、插槽次序和同源 token。 |
| W1-L2 editor | `Log/index.vue:1–29` 只提供 `logFile`、即时 watcher 和 `logDo/isDisabled`。 `Log/setup.ts:132–162` 创建 `EditorConfigMake(log, true, 'on')` 后用 `setValue` 更新。 `util/Editor.ts:17–56` 显式加载 Monaco find/folding，默认 ini，ReadOnly、自动布局、软折行、禁止滚过末行、overview ruler border，主题使用应用与编辑器偏好，字族使用 codeFont。原版 Monaco 默认行号、minimap、警示 ruler，读写无关编辑命令须维持只读。应核查点击或拖动缩略图、长行折行保持逻辑行号、键盘 Cmd+F 及下一项、选择与 Cmd+C、字体字号行高主题。查找、复制是编辑器内交互。模块共享 Log 没有追尾开关，只有独立 AppLog 有按底端距离决定是否追尾。 |
| W1-L3 工具栏与定位 | `Log/tool.vue:1–27` 的 FolderOpened、Refresh、Notebook 顺序固定，三个普通 el-button 左对齐，不成连边组，600ms 顶部 tooltip 各为 Open、Refresh、Clear 英中标签，20 点图标框内 padding 2 点。按钮对同一文件使用相同 disabled 条件。Element Plus 2.11.8 默认普通按钮高 32、左右 padding 15、相邻 12；此图标和边框组成约 52 宽，footer 默认卡 padding 20 横向、18 纵向和顶边线。无文件名路径、常驻 Search、Copy、Autoscroll 或额外确认。Open 调用 `shell.showItemInFolder(file.value)`，对应 Finder 选中文件；Refresh 重读并刷新本文件观察；Clear 直接写空文件，保留文件与身份，立即显示真成功或真实失败。应验证按钮焦点/键盘可用、首击不会错到另一份。 |
| W1-L4 状态和生命周期 | `Log/setup.ts:16–127` 路径变化先清 currentFile，再下一 tick 设新值并异步判断 exists。路径空或未找到时初始 log 为本地化 No Logs / 当前无日志，且三个动作禁用。已存在零字节文件显示空 Monaco（仍正常启用三按钮）；已有非空文件显示内容。检查中动作会提前返回，过期时命令可提示 The log file does not exist；清空仅收到成功才抹内容并出 Success。macOS 写失败直接显示 Fail+系统错误，无 root 回退。 `FileWatcher` 在初读完后创建，监听变化全量重读，刷新更换 watcher、组件卸载关闭。原版没有文件提供者选择代次且在文件存在性成为 false 后未统一清掉旧内容，此为陈旧展示缺陷，不作为兼容目标。保留 Rust 稳定文件身份、在空↔存在/改名轮转间收敛、独立关闭和拒绝迟到响应。 |
| W1-L5 路径归属 | 原版 `Nginx/Index.vue:17–38` error/access 走两个外层标签，macOS 路径是原版 run root 下 common/logs/<type>.log。 `Rustfs/Index.vue:47–75` 先 Log out 后 Error Log，`Logs.vue:23–38` 无选版本传空路径，有选版本从 version 对应的两流。 `ClickHouse/Logs.vue:4–56` 卡头另有固定顺序六个选择器，按 path 严格 key，选中仍可用保留，否则首项。PHP/FPM ErrorLog：`PHP/ErrorLog.vue:2–23,44–64` 为 75% drawer、带关闭标题，provider 从所选已安装 PHP 的 ini 解析出日志（并非主模块 log 类型），禁点击幕关闭。Host/LanguageProjects 的 75% drawer 内置选择器在 editor 上方，无强制额外 card footer。MCP/Audit 的日志路径来自专属 IPC。公共编辑器及工具复用，标签、顺序、所有权和选择归各正常页面。 |
| W1-L6 编辑器与日志变更齐验 | 路径绑定正常入口由模块提供，调试夹具应包括 Nginx Error 和 access、一个多流模块（建议 ClickHouse 或 RustFS）、至少一个非卡片 drawer（Host 或 PHP），应用日志单独测试。文件状态至少缺失、空文件、进程 append、Refresh、Clear 后写入、改名换 inode、截断与手动离页重入。针对历史失败用私有只读文件或禁止写入的夹具，验证内容不变化、错误可见且可重试。组织验收时将已由 Rust 处理的读错误与空文件区分。 |

## 历史、调用链与纠错

- `06fedfe8` 把日志初读和清空从修改权限再重试切到受控调用。 `548e4c52` 处理失败回执，先有错误时不能报成功清空。 `96a8f0bf` 将日志清空 root fallback 划到 Windows，仅 macOS 用户权限内写。固定版本 `fork/Fn.ts:310–319` 的 macOS readFileByRoot 是普通用户读取（系统 hosts 专用分支）； `main/core/AppNodeFn.ts:700–730` 常规只读 IPC 把非 strict 读取失败降为空字符串。后者无法区分空与错误，Rust 已有真实错误展示应保留，且不能恢复旧的 chmod/sudo。普通共享 Log isDisabled 检查是结构动作 gating。
- `NodeFn.ts:37–56 → AppNodeFn.ts:765–791` watcher 只处理 change，map 按 path 存一个监听对象；不保证 inode replacement、pending 全量读取代次和两个同时拥有一个路径时的关闭。因此只保留可见 tail/read/refresh 效果，保留新版负责自己的请求代次、轮转、截断、范围及 UTF-8 增量安全。原版 `EditorDestroy` 还会清理所有 Monaco models；不要销毁另一独立面板的模型。
- `909a48de`（#700）站点日志从可重名、可改的 display name 改为 host.id，Nginx access/error、Apache access/error、Caddy 和 FrankenPHP 同一原则。Host/Logs 的永久类型存储 key 为 FlyEnv-Host-Log-Type，只从已显示且已安装的服务选择，变更选择后再刷新同路径；标题归 drawer。通用文件操作桥禁止任意路径与跨 host 操作。共享模块日志和 AppLog 要区分，后者 `AppLog/log.vue:20–30,72–119` 只有 Finder 和 Clear，独立日志 owner，第一次滚到底，后续只有原先贴底才追尾。
- 固定版本 scripts 与源码测试中未查到通用 Log 的独立针对性断言。历史 043533fa 的 scripts/linux-helper-migration-test.ts:286–297 保留 LogSetup 拒绝写入用例，断言报错、无成功、无通用 root 调用，由 885e2c2b 删除。测试名称取历史平台，固定原版同一分支也用于 macOS。 `693e9a97` 的窗口规则回归 `scripts/window-page-options-test.ts` 最后存在于 043533fa41973ca81e9bb3863a99314fb637bbe3，原版 HEAD 仍有 `scripts/window-presentation-test.ts`。本前审只读该历史及上述 diff，未执行原版测试。Rust 用例另在交叉段。

## 现有图与合法宽度

- 实际阅览 ui-reference 六图。最后一对均为普通 Nginx Error Log。`flyenv-capturer-1796914359.webp` 原版已有 Nginx 日志，文本行号 1–13、带色 INI 标记、上下折行时正文仅一个 editor、右侧缩略图、左下三图标。`flyenv-capturer-1796914348.webp` 的新版截图处于独立空日志状态，出现常驻路径、Copy、Clear、Search 和 Auto-scroll。两图非同日志夹具，不直接比较正文像素。用同内容、同展示状态、主题与语言复拍才可闭环。
- 常规窗口 800 点最小宽度，`src/main/configs/page.ts:23`，工作区宽度低于 1280 时 PageOptions 独立横向 0.875 缩放为 700，常规 800 下限的环境不跑更窄。 `Aside/Index.vue:895–898` 低于 960 强制折叠，960 可展开，约 45 / 280 点。接受 1200 英浅、900 中深、800 普通最小折叠与 960 展开，确认 editor gutter/minimap 及固定底栏全可见；700 仅在实际触发小工作区时复测。drawer 75% 单独按真实父窗口工作区域计算。

## 独立清单落盘后对照 Rust

核对 src/components/Log、Nginx/Files.tsx、ModulePage/VersionDocuments.tsx、ClickHouse/Documents.tsx、RustFS/Documents.tsx、LanguageProjects/ProjectFiles.tsx、app/layout/AppLog.tsx、crates/core/src/files.rs、历史前后审及现有测试。

| 项目 | 当前结果和处置 |
| --- | --- |
| W1-L1/L3 普通卡 | 旧图中的常驻整套文字栏已收起。Nginx 与 Redis sharedLog 正常页使用默认 LogView，因此默认 48×32 点、约 73 点底栏及第四按钮 Reading tools。ClickHouse 有 header，RustFS 显式传 fileCard，已是 52×32、69 点底栏、底部三枚。原版普通卡的 footer 都从 Log/tool.vue 渲染同一组，建议普通卡统一复用已有 52×32 与 69 点底栏。阅读能力作为已验证增强保留，Cmd+F 与原生选择/复制维持，确认已有跟随和整篇复制仍有入口。FileTool 已显示原 icon、600ms 顶部 tooltip。首按钮原版 Open / 打开，当前辅助标签为 Show log file in folder / 在文件夹中显示日志。 |
| W1-L2 软折行与缩略图 | 已用 Editor readOnly lineNumbers softWrap 和禁止滚过末行，颜色保留 UTF-16 可见行 INI 装饰，theme/index.ts 注入 editor/log tokens，字号、行高、字体偏好保留。现有同文本实测为原版 7 个可视行、AppKit 6，首个长行分别容纳三个和六个 repeated，见 docs/v1/reviews/log-parity-post.md。LogOverview 固定 80 点、每 64 个 UTF-16 预览列折行、大文档压样，仅 press 跳到整数逻辑行，未接原版 hover/drag thumb。Conf 工作包的新投影按等高逻辑行工作，Log 的软折行不能直接套用。应以 NSH 实际可见范围和 scroll offset 验长行、定位、拖动、保持选择。旧三态 1200 英浅图已有，增加同内容 900 中深、800 折叠及 960 展开。 |
| W1-L4 增量与错误 | 已有 850ms 单飞、刷新代次和解绑清 timer，拒绝迟到结果，缺失到外部创建恢复。No Logs 不污染 log buffer，零字节文件允许动作。外部拒读有明确反馈，不会伪装为空。Rust 普通日志每次最多 64 KiB、第一次取尾、后续按 kind/physical ID/offset/anchor 读增量，处理 UTF-8 边界及越权链接。TSX 192 Ki UTF-16 单元绘制上限保留；左侧裁断恰遇代理对时可能产生孤立低代理项，属于前端截断另一个边界。AppLog 独立从第一条分块读，初始贴底且手动滚离后不追尾，勿套模块容量。 |
| W1-L3/W1-L5 清空业务 | 保留已独立审查的确认增强。同名轮转期间 Nginx/Redis 真实红绿复验显示旧 cursor 拒绝、两个文件都保留。维持 cursor→clearConfirmedLog→provider→clear_module_log 的权限、身份和实际回执。Apache/Caddy/MongoDB/FrankenPHP 与 ProjectFiles 当前 Clear 只传 kind/key，且部分后端使用 LogProvider 的 identity 不支持缺省，同名替换风险仍存在。不能在共享 UI 全局改方法，否则会使这些入口清空失败。逐模块实现 provider 后补等价轮转实测，保持旧无 expectedId 请求兼容。 |
| W1-L5 独立消费者 | VersionDocuments.TargetView 按 bin/version 键和 provider target，ClickHouse 六个 kind 键，RustFS/ZincSearch 缺安装时禁用读取并随选版本重建，PHP 单行错误使用 drawer。ProjectFiles.tsx:41–76,102–115 的 75% 抽屉在日志选择器上额外展示关闭/文件路径头，且 LogView 使用普通卡，与原版 LanguageProjects/LogViewer 的 selector→editor→footer 不同。建议在项目文件专项与配置、.flyenv 分开核对，保留关闭的键盘/原生入口。Host 日志的 id+已显示引擎筛选还需对应 W 包的实际入口验证。 |
| W1-L6 回归 | tests/ui/LogReader.test.tsx 有缺失、零字节、追加、读失败恢复、只读粘贴、UTF-16 着色、Cmd+F 和确认。它还在默认 probe 查找 id:log-tools，若调整为默认三枚，增强入口和断言同步。tests/ui/verify-log-files.py 1200 真实路径覆盖三态、字节、确认/取消和独立 access/error，早先包内实测 Finder 成功见 docs/v1/evidence/macos/release-preflight-1044e6e.md 及 eae1a62 对应记录。核心轮转、截断、稀疏 100 MiB 用例见 crates/application/tests/workflow.rs:277。本轮未启动 GUI 或重跑这些用例。 |

优先验证默认普通卡、独立来源选择、缩略图拖动、键盘查找后复制所选区、暗色及合法临界宽度。写入失败须断言文件未变、没有成功回执。项目日志、应用 journal 与 MCP 审计分别走各自入口验收。
