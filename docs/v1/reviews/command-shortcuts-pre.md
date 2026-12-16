# 快捷命令 macOS 独立前审

审查人 shortcuts_parity_pre，2026-12-16。原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，master 干净。FlyEnv-Rust `43b2582f8b402441440243af364804f44d0a474a`，main 另有在研插件与 MCP 改动。以下条目从固定原版独立提取，未查阅本包主清单或以迁移实现反推要求。状态为待交换核差。仅核 macOS。

## 动作与所有权

关键用例是先录入同一文件夹的两条命令，拖动及重开后执行其中一条，同时更改目录。首次交接必须保留原目录和原多行命令，重复点击不能产生第二次交接。下一次显式执行应使用新目录。仅点黄色路径、仅打开终端和运行预设要分别观察。

下表中插件路径相对 `plugins/command-shortcuts/`，R 为其 `render/`，F 为其 `fork/`。宿主路径相对原版仓库。策略 REUSE 表示可沿用无框架依赖的规则和断言，ADAPT 表示替换平台接口、存储或控件且保留顺序与结果。REDESIGN 需要证明新宿主的授权、撤销和生命周期等价。

|ID|原版入口与策略|可复验的行为和失败边界|
|---|---|---|
|CS01|plugin.json、R/Module.ts、R/aside.vue、src/render/core/ASide.ts，ADAPT|官方 0.1.3、API 1，typeFlag 为 command-shortcuts，console 组，asideIndex 5，非服务、非托盘。随 showItem 显隐，点击进入 /command-shortcuts 时高亮。terminal.svg 外框 30、内边距 6，无运行灯或启停开关。标题按语言实测，注意宿主载荷也合并 module.label。|
|CS02|src/main/plugins/PluginManager.ts 649–731、src/main/Application.ts 1062 起、src/render/core/Plugin.ts 116–188、AppModules.ts、src/fork/PluginLoader.ts，REDESIGN|安装并启用后，渲染和普通 fork 入口一起可达。包未声明 dedicated worker、MCP 或服务。只接受已验证的可执行身份。冷启动、停用当前页、重启用、同版本重装、卸载及冲突时重验可见性、路由回退、样式、调用可用性。停用拒绝旧入口，切换不重放命令。插件失效不阻断主窗。存储与真实目录均保留。|
|CS03|R/Index.vue 1–37、147 起，R/manager.ts、controller.ts 43–69，ADAPT|挂载触发 load。全局控制器复用进行中的同一 Promise，成功后反复进页不再读盘。初始化前禁用新增，加载中展示遮罩。只有 no found、expire 变空目录。正常空库显示空态和第二个添加入口。其余异常或非法数据展示不可关闭错误条、详细原因和重试。失败后解除 loading，禁止写入直至重试成功。打开页面绝不自动执行。|
|CS04|shared.ts 25–66、R/manager.ts 10–16、src/render/util/Storage.ts 33–54，REUSE 数据结构、ADAPT 存储|独立键 flyenv-plugin-command-shortcuts-v1，StorageGetAsync 解包 data，StorageSetAsync 保存 version 1 和有序 folders，无主动过期。目录 id、name、path、commands，命令 id、description、command。所有层级 ID 全局唯一、非空字符串，读取不强制 UUID，新增用 randomUUID。名称、路径、说明、命令必为非全空白字符串，路径和命令拒 NUL。忽略旧目录 icon，自有深拷贝，不自动改写。验证错误版本、重复 ID、缺字段、坏 JSON、权限错误原值保留。|
|CS05|R/controller.ts 34–42、71–134，REUSE|写操作共享 saving，未初始化或写入期间拒绝第二次修改。快照复制、按 ID 修改、整体校验、持久化成功后才发布。保存失败不改变 UI 已发布数据，显示具体错误，允许显式重试。通知抛错不改变结果。新增追加，编辑保留 ID 和关联，目录重命名不丢命令。消失的行报 itemMissing，不凭位置操作。|
|CS06|R/FolderDialog.vue、R/controller.ts 90–96、src/main/core/AppNodeFn.ts 447–451，ADAPT|宽 560，顶标签，名称自动聚焦，可输入路径，追加选择目录按钮。openDirectory 传已有路径作默认值，取消不改、选中取首项、异常显示错误并恢复选择状态。选择中阻止保存。名称 trim，路径逐字保留。保存只校验目录数据形状，磁盘存在和绝对路径在打开时验证。覆盖路径含引号、尾空格、失效目录及关闭后选择返回。|
|CS07|R/CommandDialog.vue、R/controller.ts 98–112，ADAPT|宽 640，先头像、目录名、可换行可点击的黄色路径，后说明和 7 行等宽命令框。说明自动聚焦并 trim，命令关闭拼写检查、保留前后空格与多行原文，采用 unixHint。编辑回填。仅保存不执行。两个表单失焦和提交都拒绝纯空白，提交不刷新，遮罩点击不关，保存中禁止取消和关闭，失败保留输入，成功关闭且销毁草稿。检验 Tab、中文输入法、文本框回车和多行回车。|
|CS08|R/Index.vue 116–146、R/controller.ts 114–134，ADAPT|分别确认删除目录或命令，警告框插入目录名或命令说明，确认和取消均本地化。取消和关闭不写。删除目录只级联移除其预设，保留文件系统内容。删除命令只改所属卡。重开验证，失败保留原卡。|
|CS09|R/Index.vue 1–69、R/FolderCard.vue 1–167、213–232，ADAPT|复用原层级与可用 Tailwind。上方标题、副标题和添加按钮，正文滚动卡片网格，gap-4，默认单列，窗口 xl 两列、2xl 三列。悬浮阴影，卡头手柄、头像、截断名称和黄色路径。命令区有无数据都高 248，独立滚动，行高 h-14，说明和代码各一行省略且有完整悬浮提示。行尾依次执行、编辑、删除。卡底左添加命令，右仅打开终端、编辑目录、删除目录。核对图标、颜色、圆形小按钮、tooltip 与辅助标签。|
|CS10|R/avatar.ts、FolderAvatar.vue、lang/index.ts、R/lang.ts，REUSE|头像固定 w-12 h-12，白色加粗首个 Unicode 码点转大写，空名回退问号，按 ID 的 31 倍无符号散列选 4 种 135 度渐变。改名更换字符但保持颜色。翻译按小写完整语言、基础语言、英文、原键回退，替换所有同名占位。保留非字典异常。|
|CS11|R/Index.vue 36–65、89–115，R/controller.ts 136–147、165–174，ADAPT|两张及以上才出现目录拖柄，限定手柄及本组，ghost 透明度 0.35。拖动本地顺序独立，监听更新不能覆盖进行中的拖动。结束只提交有序 ID 数组，finally 恢复为控制器最新顺序。保存中或有命令拖动禁用目录拖动。|
|CS12|R/FolderCard.vue 27–56、181–212，R/controller.ts 149–174，ADAPT|同一目录命令数大于 1 才有行拖柄，分组禁跨目录。拖动时全页禁编辑、运行、目录动作与交叉拖动。两级排序都要求完整不重复的原 ID 排列，未变顺序成功且零写，非法排列报 invalidOrder，写失败回滚并解除拖动。验证保存中跨页、异步失败及重试只写一次。|
|CS13|R/FolderCard.vue、CommandDialog.vue → R/controller.ts 222–243 → R/path.ts、manager.ts → F/index.ts、terminal.ts → src/main/core/AppNodeFn.ts 464–467，ADAPT|两处黄色路径共享 pathOperations，按目录 ID 防重复。先验证点击时路径为真实目录，再调用系统文件管理器。原版宿主确认 true，Electron 空串也成功，错误串显示原文，其他值回退 pathOpenFailed。成功无额外弹窗，不能推断 Finder 窗口已打开。失败可重试，与终端操作互不排斥。|
|CS14|R/controller.ts 176–220、R/FolderCard.vue，REUSE|命令按目录 ID 加命令 ID 解析，交接内容只含 path 与 command。仅打开终端按目录 ID 解析，只含 path，空目录可用。operations 按命令 ID 或目录 ID 管理 opening、opened、failed。相同键等待期间拒绝重复，其他键并行，操作中允许编辑，不改变在途快照。跨页保留，成功分别通知 terminalOpened 和 directoryTerminalOpened。失败记录错误，解除忙碌，显式重试用最新值。|
|CS15|R/manager.ts → src/render/util/ForkTerminalRequest.ts → src/main/core/IPCHandler.ts 160 起 → ForkManager.ts 504 起 → src/fork/BaseManager.ts → F/index.ts，ADAPT|app-fork:command-shortcuts 仅需 validateDirectory 和 openTerminal。两者各等 60 秒，200 为进度，0 成功，1 按 msg 或操作默认文案失败，畸形回包和同步异常失败。超时或终态清监听，迟到结果不覆盖新请求。终端超时用 launchUnknown 提醒先查看系统终端，不自动重试，目录校验超时用 pathOpenFailed 并阻止打开。|
|CS16|F/terminal.ts 5–34、F/launch.ts 43–58，REUSE 校验和引用规则|打开前检查非空字符串、无 NUL、绝对路径、stat 为目录。普通文件、缺失、无权读取或相对路径不调用启动器。stat 可跟随指向目录的链接，保留原路径拼写。显式 command 非字符串、空白、含 NUL 必须失败，只有省略才进入纯目录模式。|
|CS17|F/terminal.ts 27–38、F/launch.ts 46–58、src/shared/child-process.ts 206–285，ADAPT|路径按 Unix 单引号字面量转义，纯目录只生成 cd -- 和引用路径。预设按原 if cd 成功才执行完整多行命令，失败分支 false，不退出交互 shell。AppleScript 再转义反斜线、双引号、CR 和 LF。使用绝对路径 /usr/bin/osascript，独立 -e 和单个脚本参数，shell 为 false。激活 Terminal 并 do script。验证含空格、中文、单引号和美元符号的目录，验证检查后目录消失时任何一行均未落标记，完成后终端工作目录仍保留。|
|CS18|F/launch.ts、R/controller.ts 204–220、README.md，ADAPT|交接之前由宿主负责系统启动器错误和终态，macOS 自动化拒绝、启动失败或超时均不得宣称执行成功。交接后输入、输出、退出码和终端窗口由用户的系统终端管理，无服务监管或内置 PTY 任务。离页或退出 FlyEnv 不终止已交接的终端。正常入口用合成目录和无害标记验证一次交接与命令结果的区别，分别记录 macOS 自动化授权和实际标记证据。|

## 历史、样式与验证

- `git log -- plugins/command-shortcuts` 及 `git log --all -S 'CommandShortcutsController' -- .` 只见 `b4e114ba`。引入时已含现有五个测试文件及页面边界断言。README 对 0.1.1 和 0.1.2 的描述可复核卡片换版、拖动及旧 icon 兼容，不能据此推断当时已跑通原生 Terminal。
- `f84aed13` 引入共享 fork 终态过滤。另一个消费方为 `plugins/mariadb-cluster/render/manager.ts`。宿主热更新的 `c3afd872` 加入 fork 缓存版本和 mtime，`182a1b59` 用请求序号合并同步并保证末次变化不丢。验证连续启停、重装期间最后一次状态生效以及失败刷新不把其他插件清空。
- 按路径和符号查历史，未见该插件测试删除。删除提交 `885e2c2b` 的父版 `043533fa41973ca81e9bb3863a99314fb637bbe3` 中 `scripts/plugin-system-test.ts` 148–189、`plugin-manager-test.ts` 536–538 涵盖显隐页插件标记与版本、移除路由、热同步、缓存失效及禁用再启用。已读这些旧断言，未执行旧套件。同期删除的 capturer-shortcut-startup-test 属于截图快捷键。
- UI 取 `src/render/style/index.scss` 226、244、315–324，`light.scss` 184、`dark.scss` 387，Tailwind 默认断点和 Element Plus card.scss。正文 padding 为 20px 8px 20px 0，卡头局部 padding-block 12px 要同祖先样式一起实测。未按文件名找到 ui-reference 专属图。建议隔离原版同数据中英深浅各拍空态、错误重试、单卡无命令、多卡长文本、编辑与校验、删除确认、两级拖动及动作忙碌。主窗 800 起，跨 1280 和 1536 断点对照网格，测量窗口与内容区的区别。
- 在 macOS 原版目录使用 Node v24.14.0 执行 `node --import tsx --test --test-name-pattern='^(?!Linux |Windows )' plugins/command-shortcuts/tests/*.test.ts`。Node 报告 29 项通过，包括平台字符串构造断言。真实执行仅本机 Bash 临时目录用例，macOS 启动器用注入 runner。另单独提取执行 `scripts/renderer-operation-boundaries-test.ts` 682–705 共 19 条断言，通过。要求页面和卡片不直接发送 IPC，卡片委托控制器，管理器独立存储和请求，禁用表格替代卡片。
- `plugins/registry.json` 固定版本的 artifact.url 为空，本机 `dist/plugins-release/command-shortcuts-0.1.3.flyenv-plugin` SHA-256 为 `3b2073b7229c3551753d151f621d87412d5cd3f2ceb1db2fb3c8901308419ae2`，与清单一致，实际入口 render/index.mjs 与 fork/index.mjs。仅核验摘要与包内清单，未安装或运行包。可用隔离本地目录模拟市场分发，不据此声称远程可下载。
- 本轮未运行 NSH、原版窗口、真实 Finder 或 Terminal，没有修改原版或用户配置。迁移后还需按以上行为逐一核实界面、存储、OS 交接和失败证据。

## 与主清单交换后的核差

2026-12-16，shortcuts_parity_pre。已逐项核对[主清单](../modules/command-shortcuts.md)和本页 CS01–18。独立前审结论 **APPROVED**。主清单按六组组织，并明确采用本页作为逐项验收依据。未发现阻止开始实现的遗漏。下列差异和补充条件随包保留，实施及实窗验收另计。

- CS01–02 的 18 点图标指可见图形，原版 30 点盒子两侧各 6 点内边距，含义一致。API 1 对应正式包的固定原生适配和已有安装身份检查。私有目录内的同名文件不能独立赋予执行权限。热更新需重验旧入口、缓存和路由。主清单没有把本地归档等同于线上下载。
- CS03–08 的新根独立存储适配已明确。读取原版 version 1 数据形状时同时验证目录和命令的 ID 全局唯一。保存时名称、说明各自 trim，路径和命令不裁剪，允许先保存尚不存在的目录。CS11–12 的拖动临时状态归页面，写入在控制器持有，离页期间保留保存防重和失败回滚。
- CS09–10 的[原版布局与回执](../evidence/macos/original/command-shortcuts/README.md)已独立运行 `python3 -B docs/v1/evidence/macos/original/command-shortcuts/verify.py`，英文浅色与中文深色各 18 个状态通过。catalog 英文和中文卡宽分别为 884、819，高均为 432，卡头高 73，头像 48，拖柄 20。两组都在单列范围，双列和三列断点仍须按原版验证。夹具未执行打开目录或命令动作。
- CS13–18 中单次 Promise 替代多帧消息可接受，保留原版超时、去重、失败释放和迟到结果丢弃。Finder 接受派发确认且无成功提示，目录终端不附带命令，预设执行按命令 ID 固定快照。三条路径的操作身份相互独立。必须分开记录启动器参数测试、文件管理器派发、Terminal 交接和真实工作目录标记。
