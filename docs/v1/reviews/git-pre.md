# Git macOS 独立前置审查

独立审查人 git_pre，主清单对照见文末 GT1 至 GT5。

范围为 FlyEnv 正常入口 `/git`、固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。原版 `master` 无工作树修改。调查时 Rust `main` 为 `c1132ebed5a274fe3e1e013ff59a0f71d03c71df`，已有多组独立修改。执行平台 macOS 15.0.1 arm64。先独立读固定版本源码、历史和测试；本记录的行为清单形成时未读主清单。

## 正常入口与诊断

| 行为 | 原版证据和断言 | 迁移处置建议 |
|---|---|---|
| GIT-NAV | `src/render/components/Git/Module.ts:4–14` 注册 other 类型，排序 21，Git GitHub 30×30 图标，普通页面、无托盘/服务开关。 `src/render/core/AppModules.ts:7–23` glob 收集，`router/index.ts:21–38` 注册 `/git`，`Git/aside.vue:2–19` 的点击、选中、设置显隐由 `core/ASide.ts:23–46,80–82` 提供。 `Setup/module/index.vue:26–95` 使用同模块定义和既有显隐机制。 | REUSE 公共注册、显隐及导航。Git 无自动启动、项目列表、服务管理/托盘入口。 |
| GIT-PAGE | `Git/Index.vue:1–20` 一项硬编码 Git 标签，`.soft-index-panel.main-right-panel` 内先 `.mt-3` 选择器，后 `.main-block` 中 tab 0 的 General。AppModuleTab 是进程内响应式状态，正常初值 0。 | REUSE 通用页面外壳，保留单标签及顺序。 |
| GIT-STATUS | `Git/setup.ts:54–93,198–215` 挂载和重开先发 `app-fork:git / checkInstalled`，成功返回 `{installed,version}`，若 installed 再发 `check`。Refresh 同顺序，已有行在诊断加载/失败时保留；诊断失败 `MessageError(res.msg ?? base.fail)`。原版刷新按钮在 fetching 或 installing 时 disabled，只有 fetching 时刷新图标旋转。初次 checking 为 true 且数据为空，显示表格加载层，refresh 原版仍可按；一旦 checkInstalled 回来就清 checking，后续刷新 missing 时会暂留 missing 表单直到结果更新。 | ADAPT 到真实环境读取。保留阶段、行级独立性、前一成功快照及手动重试，重复点击/重新挂载可以合并请求并用代次排除迟到结果。 |
| GIT-ROWS | `src/main/core/IPCHandler.ts:154–270` 筹备代理及全局配置 → `src/fork/BaseManager.ts:692–697` 懒加载 Git singleton → `src/fork/module/Git/index.ts:33–69,84–117`。checkInstalled 先 `EnvSync.clean()`，执行 `"git" --version`。check 再执行这一命令，接着依次执行 `"which" git`、`"ssh" -V`、`"git-lfs" --version`。每行独立 `label/ok/value/message`，顺序固定为 Git Version、Git Path、SSH、Git LFS，命令显示不含外围 shell 引号。正常退出即 OK，message 为 trim(stdout 或 stderr)，所以 SSH 仅 stderr 有版本号也 OK；子命令失败只影响自身行，继续后续检查，尽量显示子进程错误，最后 fallback `Check failed`。`check` 还返回 platform `macOS`、arch `arm64`、installed（Git Version.ok）。缺 Git 后进入安装表单，SSH/Git LFS 缺失不会显示安装表单。 | ADAPT 使用可执行 argv 和有效应用 PATH 做只读检查，保住已成功的独立观察。可测前置不同 PATH 中优先命中的 git，SSH 输出仅 stderr，Git LFS 非零退出/缺失，刷新后可发现新 PATH。 |
| GIT-ENV | `src/shared/child-process.ts:132–152` 先 `EnvSync.sync()`，macOS 用 /bin/zsh。 `src/shared/EnvSyncLocal.ts:67–88,187–194` shell env 保持 PATH 原顺序、扩展 HOME、去重，补 /opt/homebrew/bin 和 /sbin、/usr/local/Homebrew/bin、/opt/local/bin 和 /sbin、/usr/local/bin、系统路径等。EnvSync 对当代快照叠加代理，缓存、本地/远程失效和请求合并见 `src/shared/EnvSync.ts:45–171`，读方等已登记的 invalidate，代次变化重取。显式刷新/安装完成/确认/重进重新读取 Git，未在 Git 层持久化可用性或选定版本。 | REUSE 现有环境构建与已集成包管理器配置；检查名的查找和 PATH 行必须是同一环境，保留原有搜索优先级，撤销或失败后避免陈旧缓存结果。Apple /usr/bin/git stub 只有命令可用才算 OK，应保证探测不会在缺工具链时绕过用户明确选定的官方操作而触发系统安装。 |
| GIT-SCOPE | `Version/index.ts:396–401` 的统一版本查询返回 Git 的空列表。`Git/index.ts:72–81,120–127` 的线上版本、已安装版本、配置、日志均返回空数组；`_installSoftHandle:23–31` 仅留 Windows 兼容覆写，正常页面没有消费者。 `mcpToolMetadata.ts:38–89,102–151` 把 Git 列为 queryable/installable，但 `MCPTools.ts:767–797` 线上查询为空，按版本安装以 `No online version available for git` 终止；无生命周期/数据库注册。查找同名调用者还见 Homebrew 元数据的 git remote 和 safe-directory、Flutter 安装后的 git init、工具页 GitCheatsheet、GitHub 授权、Windows Git Bash；这些分别独立于 Git 页，没有调用其检查/安装状态。 | 不引入发布目录、专属已安装版本列表、Env/Path 编辑器、Git 仓库管理、配置持久化、日志浏览或对其余消费者的生命周期操作。 |

## 缺失、三条安装路径及终端

- **GIT-SOURCES** `General.vue:25–52` 在 `!checking && !installed && !installing` 时显示原版 `.p-5`，先 `pre.app-html-block.mb-6.text-xl`，英文 “Install Git”，中文 “安装Git”，Git 的蓝色链接目标 `https://git-scm.com`。生产 `src/render/App.vue:270–275` 通过 `window.openUrl` → shell.openExternal。之后是 top label 的表单（label-width 150px），用 `util.nodeToolInstallBy` 的 “Installation”/“安装方式”，三段依序为 Official/官方、Homebrew、原文 **Macports**。默认选 Official；在挂载时各用 `!!window.Server.BrewCellar` 和 `!!window.Server.MacPorts` 决定后二者可用性。不存在时仍显示且禁用，Official 保持可选。按钮 `type=primary.mt-3` 使用 Install/安装，左对齐。installLib 是 Git renderer 级状态，离开页面再进入保留选择、进程重启回到 Official。缺 Git 时仅从此表单操作，已安装路径无修改/重装入口。
- **GIT-COMMANDS** `Git/setup.ts:95–105,127–154` 首先屏蔽重入并设置安装状态，nextTick 后挂 PTY，然后把代理变量放在命令前。macOS Official 执行 `(brew install git || xcode-select --install)`，即先尝试 Homebrew，只有 brew 缺失或失败时才调用 Xcode 的现有官方入口。显式 Homebrew 只 `brew install git`；显式 MacPorts 只 `sudo port install git`，交互 sudo 在终端走。Windows winget、Linux apt/yum/dnf/pacman 在条件分支，超出本轮。建议 ADAPT 通过已集成管理器提交固定的 Git package 参数，Official 保留先 brew 后官方 Xcode 的依赖次序和原版所及的范围；无 FlyEnv 下载器/编译器、git 压缩包或管理器的自举步骤。代理从现有环境安全传递到固定进程，禁止拼接任意用户脚本。
- **GIT-PTY** `General.vue:20–24,79–85` 安装优先于其他状态，正文为 `.w-full.h-full.overflow-hidden.p-5` 的全尺寸终端，无额外进度或弹窗；footer 运行中 Cancel，结束态 primary Confirm；两者 click.stop。 `Git/setup.ts:148–175,198–215` 自然完成保持终端并立即重探 Git，有 Git 则取诊断；Confirm 释放终端、关闭 footer，再重探。原版 Cancel 先退出 UI 的安装状态，再 stop 当前 XTerm 等回执后 destroy；通常不立刻重新探测，重进/刷新会重探。解挂仅移除视图，保留本次操作和有限日志。重开对同 PTY ID 重新订阅/重播并继续状态，不得重发安装命令。 `XTerm.ts:27–130,133–209,216–292` 提供 terminal theme、resize、focus、已选文本 Ctrl+C 拷贝、否则正常输入，键入走敏感 IPC，运行结束后不再转发；本页仅调用 `send(commands,false)`，没有 reportExitCode。
- **GIT-FAIL** `IPCHandler.ts:1154–1186` → `NodePTY.ts:26–65,158–188,276–325,384–426` 旧 PTY `false` 模式把命令连 `&&`，添加临时完成标记让 watcher kill shell。非零命令不写标记，shell 可能驻留、footer 永久为取消直至用户关掉。普通 stop 的 IPC 回信由 main 立即发送并不足以证明子进程收净；XTerm.stop 又会 resolve 未完 send，因而旧 `installGit` await 可能在取消后写 `installEnd=true`/重探，取消的异步 destroy 也会读取共享的 `GitSetup.xterm` 而误清新操作。也有在 mount/exec 拒绝后缺 catch、以及 refresh 直接重置 fetching 带来的竞态。建议 ADAPT 以宿主拥有的单操作 ID 分离每次任务，运行、成功、失败、取消均实际终态；只允许当前 generation 改状态，stop 先收净进程树，日志保留至 Confirm；页面解挂仅退监听，重新进入只恢复视图；可验证 apt 等无关进程不被结束。Git status 不依赖管理器是否成功报告，失败消息和实际重新探测结果分别保留；即使 xcode-select 退出 0，用户仍需在系统 UI 完成后重新探测。正式命令不在此次验证执行。
- **归属和失败输入** Git 状态页应用级 Git controller，复用环境解析与通用包运行器；操作资源是实际管理器二进制、固定 package `git`、PTY 进程树和每次 run id。输入 SSH stderr-only、missing LFS、安装非零、授权失败、运行中离开/回来、旧终态回包和中断后重试。成功条件是精确一组可读诊断或一次操作真实终止，后续重新探测生效。取消保留已经发生的外部包管理器副作用和日志，不由 FlyEnv 做回滚。

## 历史和回归

- `4f77db96d94c636fd6fe2bb161c8ab9db069a07b` Git 首次进入，管理与下载当时限 Windows，含后来删除的 Service.vue。最后含已删除页面的提交 `00ea40c81e1c77afed0a9e4a50c2e6594690a1fe`。 `13136d4a80f85f14b6fcd07eb67420db0b56a8a2` 改为当前单 Git 页并加入 macOS 官方/Homebrew/MacPorts 命令。不恢复以前管理器或 Windows 下载目录。
- `56de2d9c49e438c27d62b28e37395139924f4f58` 修复探测前未刷新 EnvSync；当前共享失效屏障由 `5cb2876b5503ca36c8711da44e804677eedcec05` 引入。 `c9264299da981063f688475dd8090bc3a0325dfa` 明确无配置/日志；`5e0463d9217832496f6154f0a5489638c520864a` 恢复空版本接口给通用 IPC/MCP 容错。
- Git 模块的目录提交和 `git log --all -S 'app-fork:git'` 未见专属回归测试。共享 `scripts/env-sync-coordinator-test.ts`、`scripts/helper-terminal-pty-test.ts`、`scripts/macports-source-terminal-test.ts` 在固定版本已移除，最后含它们的 `043533fa41973ca81e9bb3863a99314fb637bbe3` 可读。EnvSync 断言并发共用快照、代理覆盖、clean 注销并等待下一新 revision、过期/失败重试；helper PTY 断言写入不等于退出、stop 等真实退出、退出码不丢、固定命令不经可写文件；MacPorts source terminal 是另一条旧修复，不能成为 Git 自编译需求。现有 `scripts/homebrew-package-runner-test.ts` 包含 fake brew、含引号路径、TTY/resize/input/非零/信号、取消及清理 PID 等共享保障。均作源码核对。
- 只读本机实测 `command -v git; git --version; /usr/bin/which git; /usr/bin/ssh -V; command -v git-lfs; xcode-select -p`。Git 为 `/usr/bin/git`, `git version 2.39.5 (Apple Git-154)`；SSH 9.8p1, LibreSSL 3.3.6；当前会话 PATH 未找到 git-lfs；Xcode 已配置于 `/Applications/Xcode.app/Contents/Developer`。此系统观察未经过原版 Electron fork 或 Rust，未变更 Git 和工具链。

## 原版界面来源

`General.vue:1–87` 模板逐项：`app-base-el-card version-manager`；第一行 header 为 flex center space-between，左 “Git Environment” 硬编码全语言，右 link style 图标按钮，refresh 取 `icon_refresh.svg` 24×24，诊断时 `.fa-spin`；正文优先 PTY，其次 missing，最后诊断表。表启用 ElementPlus loading + overflow tooltip，四列英文字面量 `Item` 160px、`Status` 120px、`Command / Path` 和 `Result` 平分剩余。第一列标题和行内容分别用 block/truncate 和内联 padding 2px 12px 2px 24px。状态使用 Element Plus success/danger tag，文字是硬编码 “OK”/“Missing”，无服务操作列。terminal footer 是卡片最后一项。链接及终端按钮按 `src/lang/{en,zh}/{base,util,nodejs}.json` 本地化。侧栏标题和 tab 的 Git 均保留英文。

共享布局样式 `src/render/style/index.scss:125–230,240–323,2653–2685,2799–2836` 为原版 DOM 直接作用条件：280px 侧栏、折叠 45px；`#container > .main-right-panel` padding 8px 14px 0；顶部分段 `.mt-3`、边框 1px、padding 4px、gap 2px、内按钮高度 28px，选中 theme primary，文字 12px；`.main-block` 20px 8px 20px 0，卡片标题 14px 12px；共享版本卡 body flex 1、padding 0、overflow hidden，footer 不缩；`body .app-html-block a` 为 #4096ff；`.el-table .cell` padding 0 12px，line-height 2.3。`tailwind.config.ts` 内容范围覆盖 Vue，darkMode selector，spacing 未改。Element Plus 原版样式 + `src/render/style/{light,dark}.scss` 和 `src/render/index.scss` 提供暗/亮色、边框、tag/按钮及布局。 `Main.vue:1–17` 为 Element Plus locale 及容器祖先；真实侧栏宽度阈值及锁折叠规则在 `Aside/Index.vue:878–945`。

## 同状态运行记录

复拍入口见[运行证据](../evidence/macos/original/git/README.md)，复用仓库 `tests/parity/original-renderer/composer-probe.py` 的固定提交 archive、私有 Electron profile、Vite 和 host。原版 Git Index、General、setup、XTerm 和 aside 原样运行，使用共享 CSS 和真实的 Element Plus 组件、Main 的语言包加载器；保留 #container > .main-right-panel、aside-inner/scrollbar/top-menu，不实例化其他侧栏模块和工具栏按钮。IPC 安装及站点外部打开只记录内存事件，网络外部请求被拒。截图是隔离内容窗的 2× 设备尺寸。

- 证据目录中的 `original-git-{en,zh}-{initial,checking,status,missing,manager-unavailable,terminal,completed}.png` 共 14 张。测量和命令记录见[渲染记录](../evidence/macos/original/git/renderer.log)。英浅 1200×800 CSS、侧栏 280；中文深色 900×800 CSS、强制折叠侧栏 45 且 Git 标题隐藏。英文 Git tab x294 y20、卡片 x294 y78 w884 h702；窄窗 tab x79 y20、卡片 x59 y78 w819 h702。折叠时主题样式另外给 tab 左移内边距，正文依旧从 x59 开始。
- 两状态标题高 59、body y138。表头高 53.2、诊断行高 49.2，前两列 160/120，英文后两列均 301，中文 269/268。绿色 OK 与红色 Missing 的标签高 24、12px 字体，可见长诊断省略号。初次 checking 有 loading overlay，refresh 可用，取诊断时图标 spin+disabled；四行渲染成功后，下一次诊断模拟失败仍保留四行并触发错误消息。模拟刷新失去 Git 后才显示安装面板，且未读取诊断。
- 安装说明 x315（英）/80（中）、y158、20px；表单标签 y210.5；来源 y240.5、32px 高；主按钮 y302.5、32px 高。Homebrew/Macports 同时可用和均禁用分开取样。校验了官网 inline 处理的目标，隔离 CSP 未跳转外部站点。终端起始 x315（英）/80（中）、y158，footer y710、按钮 y729。运行 Cancel/取消、结束 OK/确定与原版相同。
- IPC 断言了原版 Official 一次送出 `(brew install git || xcode-select --install)`；leave/reopen 同一 PTY 且安装命令计数仍为一；完成和确认都会再探测。Homebrew 与 MacPorts 分别送出正确命令及代理前置，取消发给实际 MacPorts fixture PTY。一次初始、一次 Brew 自然完成、一次确认、一次 MacPorts 取消共四个 checkInstalled 请求，证实旧 XTerm 的 stop 使旧 send Promise 完成并从旧安装分支继续探测。
- 原版 worker 的隔离验证通过。读固定 Git worker 源由 esbuild 转译，调度、EnvSync 和进程入口替换为隔离观测。断言诊断命令精确顺序，refresh 每次清缓存，stdout 优先和 SSH stderr 回退，失败独立保留，所有通用目录为空。再用同一 worker 和受限 `/usr/bin:/bin` 执行真实只读 zsh 探测，Git/which/SSH 为 OK，LFS 为 Missing。此探针对进程 PATH 的观测有意隔离，完整 Electron fork 路由仍为源码追踪。
- 登录环境验证通过。使用固定 checkout 安装的 `shell-env`，只变更临时 HOME 的 `.zprofile`，两次同步分别以 fixture-one/bin、fixture-two/bin 为 PATH 首项，进程继承 PATH 始终 /usr/bin:/bin。在 fixture 中 HOME、ZDOTDIR、CFFIXED_USER_HOME 指向同一个私有用户目录，证明从登录 shell 获得的用户环境可以完整保留隔离数据边界。
- 未实跑系统安装分支、sudo 交互、真实包管理器副作用、Xcode 提示、缺命令行工具下的系统 shim、键盘/输入法与悬停弹出提示、Linux/Windows 或 macOS Intel。终端视觉及跨页交互来自原版 XTerm/模拟 PTY，生产进程收净需由 Rust 隔离进程工作流验收。

## 交换主清单后的差异

读取 [主清单](../modules/git.md) 后逐项比对。

| 主项 | 前置结论 |
|---|---|
| GT1 | 主清单一致。补初次 checking 源码保留 refresh、后续 fetching 图标 spin+disabled，表格 overflow tooltip、长错误省略，卡片正式测量见上。侧栏设置和单入口继承。 |
| GT2 | **仅复用 DiscoveryEnvironment 不足以匹配原行为。** 当前 `crates/platform/src/discovery_env.rs:18–41,469–511` 的默认源读取 Rust 进程 PATH 和管理器/Cellar，失效也不会重新加载用户 shell。原版 `fork/runtime.ts:53–66` 把 worker 设置为 EnvSync provider，`main/core/ForkManager.ts:302–306,355–360` 中心接管，`EnvSyncCoordinator.ts:41–97` 用 revision 缓存、合并加载和失效。原版 `EnvSyncLocal.ts:187–194` 通过 shell-env `-ilc` 读当前用户的活动 shell profile，再追加 PATH 固定目录。迁移方案需提供受监督的 Git 登录环境来源，保留独立虚拟用户，重新取源后在同代运行版本和行探测；管理器发现可继续复用。只读进程 PATH 会在改 `.zprofile` 后显示旧结果，尤其 Finder 启动和不同于终端进程 PATH 的状态。 |
| GT3 | 三个命令、管理器独立显隐和 shim 风险一致。加 git-scm.com 链接、Official 默认、source choice renderer 生命周期与中英文文字。官网链接与 Official 安装按钮是不同操作。 |
| GT4 | 主清单的终态刷新是合理适配，但不是旧 Cancel 的明确顺序。旧版取消可见退出后 stop，观察到旧 Promise 恢复产生第四次探测。继续保留“自然完成时探测、确认再探测”和跨页同步，使用实际退出事件和当前操作代次。诊断失败保留已成功行，单条检测失败保留其他行。 |
| GT5 | 已查固定版本 MCP metadata 声明，实际查询得到空列表，安装返回无在线版本，与其非服务行为一致。无专属 IPC 消费者。历史补明确空配置、日志和空版本接口两个提交，不迁旧 Windows 引入的目录。 |
