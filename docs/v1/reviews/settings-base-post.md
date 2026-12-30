# 设置 → 通用独立后审

2026-12-29，审查人 `general_post`，目标 `settings.base`，用户要求“设置->通用页面, 完全对齐到原版.”。**结论为 IN_PROGRESS。** macOS 正式页面、主要交互及本地 ad hoc 包的部分系统行为已有证据。自动更新没有原生发行依据，真实登录、提权安装和多平台效果未闭合。保留开放项，不签结。

## 范围和证据

- 先从干净的 `../FlyEnv` master `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 追踪 `src/render/App.vue` → `Aside/Index.vue` → 路由与 Main → `Setup/Index.vue` → Common 与各平台分支。再从 Rust `App.tsx` → AppShell → Main、Router → `src/modules/Setup/Index.tsx` → `General/Index.tsx` 反查存储、桌面、终端、网络及进程消费者。核对了[前审](settings-base-pre.md)、[验收表](../modules/settings-base.md)、[控件](../migration/settings-base/controls.json)、[桌面](../migration/settings-base/desktop.json)及[实测记录和截图](../evidence/macos/settings-base.md)。
- Rust main 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 含大量未提交工作。按冻结的 `dirty.json`、`before/<路径>` 与 `initial` 复核 `changed.lst` 的 220 处差异，含 96 张 PNG 与两份离线测量日志。六签、权限组件、启动组、偏好补丁与托盘已有实现，本轮改动集中于通用正文、浮标、语言、网络、换源与启动。
- 按[对照步骤](../evidence/macos/settings-base.md#对照步骤)独立复跑归档画面、色彩及反例，与 `offline38`、`offline48` 一致。复跑过 JS 控制器测试，按固定原版核查代理样本。实窗、Rust 和系统结果按原始日志与脚本交叉确认。后审未另开 GUI、编译、提权、改动个人配置或联网。

```sh
D=docs/v1/evidence/macos/settings-base
MAGICK_THREAD_LIMIT=1 python3 -B tests/parity/verify-general-layout.py --original "$D" --native "$D" --log "$D/native.log" --self-test \
  --srgb-profile "/System/Library/ColorSync/Profiles/sRGB Profile.icc"
node --experimental-transform-types tests/architecture/settings-base.mjs
```

- 原版运行固定树的 Vue、Element Plus、SCSS、浮标和精简侧栏，IPC、语言及源状态由适配器提供。原生为独立数据目录下的正式 App，安装状态取宿主。逐文件核对 96 张 PNG，原版 `orig34`、原生 `compare37` 各 46 张，法语、工具、助手和另一滚动位置的 MacPorts 预览 4 张来自 `compare36`。两份归档日志的各 48 条测量与实跑对应，含两次拖动。另核对原生 16 份文字列表与 `ui37` 从六个连续页签至末尾的实测文字逐项一致。
- `ui37` 的 16 组正文共 718 个框。横纵偏移最大 0.4375、0.25 点，宽高差最大 0.8671875、0 点。五种宽度均测得 14 张卡片与两列控件。959 和 960 宽两端截图里，强制启动和助手的卡片主体均在屏外，顶部截图有部分标题框进入视口。中英文另有 800 和 1200 宽中段可见图、双行编辑、快设和预览。人工看图仍有字重、阴影、命令截断和侧栏内容差异。960 宽两端工具浮标都碰到 MacPorts 按钮右沿。侧栏样本不同，部分截图来自进程内绘制，整窗像素与系统合成效果未证实一致。
- **尺寸反例** `tray-card-red` 记录中文托盘组原版高 30、原生 32 点。现按原版两枚单选实际框测量。五种宽度页底均为卡片 90 点、组与两按钮 30 点，末行修复按钮 32 点且比较宽度。`measure33` 的代理按钮仅 30 点，`Proxy.tsx` 改为整高并共用相邻边框，`measure34` 与最新结果中只读和编辑按钮均为 32 点。
- **文字计数与顺序** 以原版页签及 `.setup-common` 整段文字逐组对照。`labels36` 抽样后 `ui37` 正式采集，16 组从六签起共 552 项。13 组与原版全文一致，800 顶部缺屏外末 6 项，959 和 960 顶部各缺屏外末 2 项。按卡片和控件中心复核顺序，视口内共 329 处，其中完整可见 311 处，上下边缘另有 18 处框与视口相交。双行编辑的取消和确定各出现两次。文字列表不能证明字形没有截断。
  - `order-mutations-red` 仅比次数会放过错序、额外同名、未知按钮和跨行转移，`order-mutations-green` 均拒绝。另发现 800 宽顶部两源标题框下缘越界 0.75 点，删去这段仍可通过。`view38-red` 复现，现仅可略去完全在屏外的首尾项。
- 原生 PNG 含显示器 ICC 配置，直接比 RGB 会高估差异。统一到 sRGB 后，背景、卡片、输入和选择控件、开关、单选及预览留白共 324 个采样点的 3 × 3 像素众色最大通道差为 1。结论仅限这些平色点。
- 中英文各核对 10 个提示，覆盖语言刷新与目录、三处代理说明、强制启动、登录、自动启动、启动隐藏和托盘样式。共 20 组文字与框通过，横纵偏移最大 1 和 0.6015625 点，宽高差最大 1.5234375 和 0.6015625 点。`check_help` 核对悬停出现、辅助功能与可见文字、窗内位置及移出消失。逐对查看换行、箭头朝向和颜色，仍能看到阴影与字形差异。代码的 600 ms 和 300 ms 分支没有用时钟测量。
- 8 组菜单涵盖中英文各 34 种语言、3 个主题、6 个 Brew、14 个 MacPorts 项。`ui37` 用 Home、翻页及 End 遍历虚拟列表，114 项的次序与唯一选中项均相符，重复项 selected 一致，Esc 退出。行距 34 点，横坐标及纵向中心最大差 0，宽差 0.5 点。间隙 12 点，箭头居中。边框、阴影和初现滚动条仍有差异。`menus16.log` 另见 800 宽 MacPorts 上翻，触发框 y 为 383，箭头约 363.93。
- `--self-test` 每次只改一项，共 18 例均在预期断言处被拒。覆盖选择器偏移，托盘卡片及组各增 2 点，复制及快设确认各少 2 点，修复按钮变宽，两个 Cancel 缺一、上述四项顺序与多余文字、边缘源标题缺失，语言漏选，MacPorts 多选，丢箭头，提示改字，预览按钮上移及拖动无响应。

## 逐项双向观察

F 从用户入口核结果，R 反查额外动作、失败与恢复。`ui36` 跑完整流程，`ui37` 用相同生产代码重采画面和文字。隔离文件与替身不外推为真实用户系统写入。

### 正文与偏好

- **SGB01F** 六签次序为通用、模块、UI、许可证、关于、插件市场。顶部语言和主题并列，代理跨栏，macOS 双源，四行成对设置，帮助程序居末行左半。窄窗仍双栏，间隔 30，侧栏在 960 两侧切换，正文滚到末行时签条保留。**SGB01R** 正式入口初访未落盘。切签与复入有会话状态，检查无品牌行、强调色、旧版导入、额外保存或终端快捷项。移除原生旧按钮有影响，`LegacyVersions` 失去唯一普通窗口入口。引导仍可导入旧偏好，`LegacyImportCapture.tsx` 只能验证隔离流程。未见原版依据支持在其他页面补挂版本导入。
- **SGB02F** `LangSet` 对应 `Appearance.tsx`、`Preferences.ts`、`settings/language.rs`。独立逐包核对 34 个内置项与原版目录、标签及命名空间数据，按码排序。实窗法语出现 Langue 和侧栏 Paramètres。无文件取系统语言首段和 zh 映射有 Rust 断言。**SGB02R** 先准备再串行合并保存。夹具覆盖过时刷新、新选择、无效包、提交失败及旧窗口无关字段更新。实窗将偏好路径换成目录，写入拒绝后仍显示中文。损坏包启动回退与保存值分离。代码采用活动包和英语短语回退，不能据此认定所有菜单、其他窗口和模块均已翻译。原版准备令牌过期、跨进程广播和原生其他控件语言未逐项等效实证。
- **SGB03F** 挂载与手动刷新共用进行中状态。自定义 zz 追加，修改词典、刷新和重开均读到新文本。`folder24` 通过辅助功能观察 Finder 失败。改用现有自动化权限后，`folder30` 正式页中文补 zh、法语补 en，各核对 47 个命名空间和 index.json。每种语言打开两次，保留编辑过的 base.json 并补回删除的 setup.json。**SGB03R** 初读不建模板，链接输出被拒、目标为空，偏好不变。损坏包保留最后成功文本。并发多窗刷新未测。
  - 复核 `verify-settings-language-folder.py` 和 `settings-language-finder.swift`。脚本先限定测试宿主、私有目录与标记，查询既有 Finder 权限且禁止弹出申请。点击前记录窗口 ID，点击后按目标 URL 和标记匹配。仅对新增 ID 再次核对 URL 后关闭，四次均有匹配与关闭记录。未请求用户授权，也未按同名窗口标题执行关闭。
- **SGB04F** 原版 Theme 顺序为暗色、亮色、系统，原生无配置显示解析值，显式选择系统保留“系统”。切换与重开据实窗和偏好测试核对。**SGB04R** 旧 system 与新配置来源分开，编辑器、字体和已存强调色由合并补丁保留。`ui36` 用损坏字节启动，尝试浅色失败后原字节不变。修复成中文深色、指定强调色及经典托盘，在原窗口重试只改主题，保留其他恢复字段。未在实机切换系统深浅色分别观察固定主题、跟随主题和托盘。
- **SGB05F** 从 ServerManager、EnvSync、Axios 追至原生代理解析、请求准入、共享客户端和下载线程。回环夹具捕获指向 packages.invalid:443 的 CONNECT，返回受控 502，真实子进程回读变量。**SGB05R** 关闭、清空、重开和两实例隔离有断言，未执行用户命令、修改系统代理或把代理授权头带到该请求。环境只接收 HTTP、HTTPS、ALL、NO_PROXY 对应变量，客户端从首个带协议的值提取 HTTP(S) 主机与端口。原版环境字典更宽，SOCKS、专用客户端、服务和用户终端未证明同效。启动时检查系统代理属于原版独立流程，打开通用不触发。另见下文包管理反例。
- **SGB06F** 实窗双行同时进入编辑，快设去首尾空白生成大小写六项，手填保留额外等号且不反推快设。确认、复制反馈和重开可见。**SGB06R** 回车未代替确认，交叉取消只影响本行，关闭代理仍可改命令且不自动开启。Unix 和 PowerShell 引号、空值及特殊字符据控制器断言。原版捕获复制文本，原生有提示与调用路径，未读回系统剪贴板。

### 源切换、授权和终态

- **SGB07F** 原版 `BrewSrc`、`fork/module/Brew`、`static/sh/macOS/brew-src.sh` 对应 `General/Sources.tsx`、`settings/sources/brew.rs`。六项覆盖默认、清华、北外、腾讯、阿里云、中科大。在临时用户根和 Git 仓库核对两个启动文件的三项变量、主库和已有 core/cask 的 origin，切回默认保留无关内容。**SGB07R** 没有 BrewCellar 禁用，读取失败空值，未知远端回默认，同源只在 UI 禁止。无安装 tap、更新或联网探测。拒写链接和并发改动，独立步骤继续，汇总失败。与原脚本差异为切换时不主动 source、错误不会被末尾 echo 掩盖，失败文案可能含原生错误。发现路径沿用已有登录 Shell 快照，不能保证用户启动脚本从不运行。`with-sources20` 按 combobox 核对可用，Brew 按钮改选启用、选回禁用。`without-sources20` 两工具不可见时，两个菜单及按钮都禁用。均未改偏好。
  - `brew21` 只用独立 HOME、模拟 Brew、三个临时 Git 仓库并预检沙箱限制。Cellar 可用、仓库未建时菜单有箭头、无选中、不能提交。建库后切清华，重开确认并切默认，移除私有 Brew 后复核禁用。双启动文件、三个 origin、无关 PATH 及偏好正确。未改真实安装。
  - `brew-red` → `brew-green`。链接 .zshrc 被拒写但主库已改为北外，重试曾因同源误报成功。移除后端提前成功后两次均失败，链接目标未变。用户修复冲突再提交才更新运行环境，各保留单份导出。重开页面仅据 origin 显示的新源无法证明两文件都完成。
  - **SGB05R / SGB07R** `prop-red` 复现查询 --prefix、info 与升级清理丢失代理或镜像。对照原版 EnvSync、UpgradeCatalog、NodePTY，查询线程现继承 NetworkProfile，升级保留禁止自动更新与统计的参数。`prop-green` 两项通过，登录快照仅保留三个镜像变量。未在真实 Brew 独立启动环境观察继承与重启。
- **SGB08F** MacPorts 按首条默认 rsync 匹配 14 个镜像，未知源回默认，同源可提交，未安装禁用。实窗查看说明、路径、两份配置及终端按钮。临时根逐源检查 sources.conf、macports.conf、rsync_server 与 rsync_dir。**SGB08R** 预览只建临时副本，禁止同时提交，未提权。超时保留旧视图和旧快照的断言见下文。
  - 对照原版 `MacPortsSrc/index.vue` 与 `Controller.ts`。仅预览时原版保留最小 256 点空容器。原生 `Sources.tsx` 以相同高度留白，`prepare` 成功清空输出，仅 `apply` 设置 hasOutput 后才挂终端。`ui36` 预览时终端不存在，应用按钮可用，切签复入仍持有快照。两种语言共 14 个区域横纵偏差最大 0 和 0.75 点，宽高差最大 0.6796875 和 0.5 点。原版为样例文本，原生读取实际配置，滚动条长度和字形仍有差异。安装后的终端布局未实测。
  - `resize-red-log` 找不到拖动柄，`resize-green2-log` 有拖动柄却不改变高度。现每框独立记录高度，拖动柄避开页滚动条。`orig34`、`ui37` 两种宽度先下拖第一框 32 点，再上拖第二框 120 点，均由 136、136 到 168、136 再到 168、31。核对 `readonly32-log` 和实窗用例，两个只读框分别尝试输入 x，值不变。拖动后仍无终端，系统两文件字节不变。
- **SGB09F** 只有再次按“在终端中打开”才从 `MacPortsController` 请求安装。固定源表、随机令牌、文件内容比对、专属会话 owner、固定 `/opt/local/etc/macports` 下两个文件，参数传给固定的 sudo、install、root、wheel、0644 命令。TS 不传目标路径或任意命令。逐文件记录，均为 completed 且进程正常结束才释放成功快照并报成功。**SGB09R** 临时非提权 install 覆盖两项成功、第一项失败第二项仍完成、回执缺失为 unknown。Rust PTY 回执夹具与 TS 注入通道分开核实。切签只卸载视图，重入不再启动，日志重挂可见。首次打开应答丢失只恢复，会话完成后的首次结果丢失会重读，夹具实际两次读取、一次安装，返回 completed 和 failed，保留副本，显式重试成功才清空。未运行真实 sudo，未验证管理员取消、文件所有权、凭据提示、长输出截断及异常结束清理的全部系统路径。

### 开关和桌面

- **SGB10F** 强制启动默认关，显示原说明，开关回写与重开有实窗。**SGB10R** 固定树 ServerManager 仅传递标志，结合 `18704ec3` 删除分支核查，未恢复按开关强杀进程、追加重试或改变服务成功条件。
- **SGB11F** 显示助手默认开，关闭即时移除，重新开启并点击可见问候与清空。**SGB11R** `FloatingActions.tsx` 隐藏展开中的当前按钮，`Assistant.tsx` 会话行在模块内保留，清空不提交偏好。现有原生实现只覆盖问候、本地站点错误提示和默认答复，未验证完整助手任务、草稿、多语言内容或模型交互。未见新增远程 AI 请求。
- **SGB12F** 工具默认开。四种组合核对 40 点圆形浮标、右下各 20、间隔 15，工具在上，单按钮居下。`ui36` 与 `ui37` 均从中段打开工具与助手。两种宽度按关闭按钮与内边距核对 90% 抽屉宽度，当前浮标隐藏，另一枚保持原位。**SGB12R** Esc 关闭后浮标恢复，强制启动开关 y 仍为 347、值不变。未另写模块选择或新增工具后端。编辑态由 SiteForm、ProjectEditor 控制。焦点归还、遮罩穿透及工具内全部流程未逐项验证。
- **SGB13F** 实窗确认默认开、切换、持久化和重开。原版 `render/store/app.ts` 初始化调用 checkUpdate(true)，`fork/module/App/index.ts` 按系统和架构经代理读取清单。原生从 `App.tsx` 首次加载偏好进入 `src/app/AutoUpdate.ts`，使用无参数的 NSH checkForUpdate。**SGB13R 仍阻断**。固定原版 Electron 4.21.2 与原生 `com.flyenv.native.poc` 0.1.0 发行线不同。核对 `nsh.json` 和 NSH 0.8.1 `runtime/updater.rs`，缺少配置即返回空结果，未到清单请求。没有擅用 Electron 清单、安装或猜测更新源。
  - `js-48` 的注入测试覆盖关闭零调用，空结果、离线及无效清单无提示。模拟新版时核对标题、描述、三键语言键、操作顺序、Esc 和部分角色。取消或关闭不跳转，日志和下载各向替身传入 GitHub releases 和候选 URL。`scheduling.mjs` 断言初始化回调一次，切模块与轮询不重放。
  - `check-release8` 首次异应用 ID 拒绝断言失败。`check-release9` 五种桌面平台与架构字符串均见 ID 改动仍返回候选。NSH 0.8.1 `nsh-updater/src/lib.rs` 的 open 反序列化清单，check 比较语义版本并查平台，未比较清单 ID。受控新、等、旧版、缺平台和非法版本断言通过。接入正式源前还需验证发行物归属。
- **SGB14F** `General/Login.ts` 挂载读状态，操作先请求系统再提交偏好，Windows 走原权限控制器。**SGB14R** 控制器替身验证迟到读取不反转值、忙时去重、系统拒绝不写偏好、系统成功而偏好失败不重放。NSH 0.8.1 的 `desktop/login_item.rs`、`element/desktop.rs` 显示开发宿主后端不可用时读 false，不能认定读到了系统真实登录项。未切换系统项。独立 macOS 包的实际注册、待批准与禁用回读，Linux 带引号 Exec、权限 0755 和移除，Windows FlyEnvStartup 拒绝与禁用失败仍缺上机结果。
- **SGB15F** 复用 StartupGroup 与 AutoStart 所有者，默认关。核对 `tray18` 与 `verify-tray-lifecycle.py --with-auto-start`，实窗建立只含 Redis 的默认组，确认原先未运行。通用开启后启动 PID 81702，退出再以同根冷启动得到 PID 81963，两次都查到回环监听、相应 PID 和 PONG。**SGB15R** 切编辑器签再返回通用并关闭自启，PID 不变且仍可响应。退出后再重开，测试观察期内没有监听或新 PID 文件。Unix 未就绪两秒重试和释放、Windows 非交互、已运行及旧模式分流另有控制器测试。多成员真实冷启动及其他系统未实测。
- **SGB16F** 仅在首次成功加载设置后执行启动隐藏。实窗切开关未立即隐藏，复用目录重开，`hidden7` 显示普通窗口仍存在且 visible 为 false，对应 PID 屏幕上普通窗口数为 0。**SGB16R** 控制器替身记录一次隐藏、Dock 关、Dock 开和两次聚焦，未再次隐藏。
  - `dock18` 的 `TrayProbe.tsx` 走 `applyStartupVisibility` 和 `showMain`。AppKit 与 Core Graphics 观察开发宿主 PID 71976，激活策略与屏幕普通窗口数从 2、1 变为 1、0，再变为 0、1。`tray18` 另见同样的策略变化。`DockVisibility` 分别映射 Accessory 与 Regular。
- **SGB17F** 经典、现代两枚单选和提示，Linux 默认经典，其余默认现代，实窗切换与重开。**SGB17R** 同值守卫，改回经典时关面板。定位夹具覆盖四边和副屏。`tray3`、`tray8`、`tray18` 均见隐藏主窗后 Redis 8.6.0 仍响应，最近一次端口 57378、PID 81150，重开保留经典。菜单、失焦和存量差异另见下节。
- **SGB18F** 实窗 macOS 末行左半显示帮助程序，右半留空。`helper-ready18`、`helper-live18` 与 `crates/application/tests/helper.rs` 核实已正常安装的 Helper，两次 settings.helperCheck 都返回 true。正式 App 三种尺寸点击修复后显示成功，不弹安装，切签到编辑器并返回仍可见。监听的策略、密钥、二进制和 hosts 文件身份保持，未产生 site-network.json。**SGB18R** `helper-context18`、`helper-messages18` 为隔离平台与消息夹具，含长消息滚动。`js-helper-messages-18` 的 35 例覆盖维护、去重、超时、失败、Unix 迟到和 Windows 目录错误等。未触发真实管理员授权，缺损坏后修复、Linux 实机提示、UAC 切换警告和 Windows 实机高亮结果。
  - `helper-dialogs17` 中 Windows 授权标题 x 为 294、原版 297。修正位置后脚本超时，`helper-dialogs19` 在同窗分段完成，x 为 297.5。核对 18 组测试、66 对画面及六个终端的行列数。三个宽度的 Linux 等待态均报终端 clipped，800 宽原版有滚动条，两端均见底部确认按钮，未证明全部滚动区域可读。

## macOS 系统托盘与本地包复核

- 按[打包步骤和系统测试](../evidence/macos/settings-base/packaged.md)核对 `pack39`、`pack-status39`、`packaged49`、`pack-status49`。ThinLTO 构建与脚本均退出 0。后审独立复验原件严格深度签名，arm64、0.1.0、ad hoc，主程序 59,254,880 字节，19 项动态链接均为系统路径。无 `nsh-updater.json`，无 Developer ID 或公证证据。
- `verify-packaged-general.py` 拒绝带源的输入包。14 个 PID 均从验签副本启动，核对可执行路径、存活与退出前偏好字节。服务模块隐藏。前三次共用应用初始化的私有启动组目录，其余各用独立根。Swift 按 PID、窗口层级和激活策略判断结果。状态项检查所属 PID，定向按键限私有包。
- **启动与恢复** 前七次未改副本且关闭自动检查。常规为策略 0、一个 1200 × 800 主窗。隐藏为策略 1，无普通窗口或面板。中文经典菜单 AX 选择“显示主界面”，同进程恢复策略 0 和一个主窗。结合下述现代恢复，支持 SGB16 在 macOS 的启动显隐与恢复等价结论。
- **菜单边界与动作** 经典总开关加 14 个空组时无 More。加 17 个空组时第 15 至 17 组依次进 More，显示和退出仍在顶层。按 AX 标题与顺序核验，未点组操作。另三个进程分别打开现代 270 × 435 面板，Esc 仅关面板。两次 Shift+Tab 再空格恢复主窗。一次 Shift+Tab 再空格则另见 260 × 218 确认框，Esc 后只余主窗，进程未退出。
- **更新测试副本** 后七次仅向副本写入临时公钥与随机回环端口，重做 ad hoc 签名并严格验签，`bundle.nshc` 与原件相同。原件末次验签通过，临时目录已回收。仅提供清单和签名，按路径与顺序核对共 11 次 GET。默认英文与显式开启中文均为 1.0.0 同架构，先取清单再取签名，分别多出 260 × 296 和 260 × 282 窗口，Esc 后只余主窗。关闭时零请求，等版、旧版和仅 x86_64 各取两项，503 仅取清单。这五例两次观察均只见主窗。未验证错误签名拒绝、真实发布源、代理转发、链接打开或安装，SGB13 仍属夹具。
- **同进程切换** `hot-final` 的 `verify-settings-tray.py` 从 `App.tsx` 进通用，沿子进程和可执行路径核对 PID 30690。按状态项后仅新增一个已聚焦的现代面板。选经典后只剩主窗，系统菜单出现显示和退出。重选时偏好 inode 和纳秒修改时间不变，不能据此断言系统项未重建。关窗后从经典菜单恢复。切现代再按状态项两次，面板先开后关。再选经典、切简中，AX 查到“显示主界面”和“退出”，整份偏好仅样式和语言变化。未统计全部回调次数。
- **失焦与交互限制** `focus48-log` 未找到可定位主窗，`blur49-log` 的 AXRaise 返回 −25206，面板仍有焦点。另用 `TrayProbe.tsx` 复用正式 `openTrayPanel`，确认主窗失焦及面板聚焦后仅调用主窗 `focus()`，主窗重获焦点且面板移除。未测切出应用。`pack-tray40`、`feed40` 锁屏时窗口 AX 树不可用，`modern41` 定向指针未恢复主窗。打包结果不能证明前台焦点、Dock 像素、鼠标命中、逐字文案、窗口对象相同或采样间无瞬时弹窗。
- **SGB17 存量差异** 固定原版 `TrayManager.addModernStyleListener` 将右键交给现代面板，双击关面板并由 `Application.initTrayManager` 调 `show("index")` 显示主窗。起点与当前 `Tray.ts` 均用 `Tray.set`。NSH 0.8.1 macOS `tray.rs` 将右键及 Control 点击交给原生菜单，未专门处理双击恢复。此为源码对照，实测为 AXPress。Windows 失焦缓冲与防重开时序未验。认同已测范围的 OS_VERIFIED，保留 UNRESOLVED。

## 复验与剩余门禁

- **SGB02R** `alias-red`、`alias-js-red` 复现别名拒绝与返回值错配，修复后不匹配的 requestedLocale 不提交。`ui36` 选择 zh_TW 和 pt_BR，分别显示語言、Idioma，保存 zhhant、pt-br。首次系统语言 zh_TW、pt_BR 另分别取 zh-CN、pt。
- **SGB03R 元数据** `label-red` 复现删除 label 后 zz 不可用。改为仅列表要求字符串标签，已保存的词典仍检查 lang。`libs20` 验证缺标签和数值标签不入菜单，已存词典仍可加载，语言码不符仍拒绝。
  - `arrow-red20` 复现 zz 仍加载但菜单箭头缺失。`Fields.tsx` 无匹配项时按首行定位，不改绑定值。`locale31` 与 `ui36` 在重开后遍历 37 个选项，全部有选中标记读数且均为 false。新词典仍显示，箭头可见，旧标签消失，Esc 后保存值仍为 zz。
- **SGB03R 目录别名** 独立复现 `LanguageRepository.listCustom` 与 `zh-original` 的结果。zh、zh-CN、pt_BR、en、zz 中列出 pt_BR、zh-CN、zz，选择 zh-CN 仍读内置 zh。`zh-red` 漏列 zh-CN，改为按原目录名排除内置、加载时再归一。`zh-green` 六项通过。`ui36` 选别名后显示内置“语言”并保存 zh-CN，重开只选中内置项。
  - `sort-red` 实窗将 BB 排在 aa 前，qq-2 排在 qq_5 前。原生自定义项现先折叠大小写、处理下划线顺序，再区分大小写。`locale31`、`ui36` 的八项与 `sort-original` 一致。后审在 Node en-US 用 aAzZqQhH09-_ 的 1,728 个三字符组合比较原版 localeCompare 与新规则的码点排序模型，次序相同。带重音或特殊标点的目录名仍可能有差异，其他系统区域未测。
- **SGB03R** `AppContext::language_directory` 已补关闭准入，随后才取偏好锁。`set4` 拒绝已关闭上下文，未新建目录，既有模板保护和导入事务恢复同轮通过。
- **实窗复跑** `ui36` 无配置滚到页底，代理与强制启动关闭，工具、助手、自动检查开启，服务自启与隐藏关闭，现代托盘选中，未生成偏好。`legacy36` 隔离入口可打开旧导入对话框，正式通用页无这两个按钮。
- **SGB08R** `preview-red` 缺少旧令牌，`preview-green` 复验请求带 previousToken。Rust 保留最后交付字节，连续丢两次应答、系统原文件变化后仍可重建，运行中不替换，关闭时释放。`crlf-red` 曾把 Manitoba 错认成默认，修复后通过混合注释与多默认行复测。
- **SGB08R 追加反例** 以等长字节替换换行会给 U+2028 与 U+2029 增加锚点。后审以 JS 核对匹配位置，`marker-red` 复现 Rust 截断崩溃。改为字符映射后 `marker-green` 六项通过。原版缺失结果键，原生补 completed、failed、unknown 对应中英文提示。
- **SGB05R 重复变量** 据 `shared/installProxyEnv.ts` 与 `fork/util/Axios.ts`，同名键保留首次位置、取最后赋值，再找首个带协议的值。独立复核清空与重设 https_proxy 两例。`order-red` 曾留下三项，`order-green` 两例均通过。
  - `parser-red`、`extra-parsed` 分别有 22、66 个差异。核对 Rust 提取源码和 JS 的 ASCII 边界、BOM、U+0085、export 与 PowerShell 处理顺序。后审以固定原版逐条核对 Object.entries。`parser-final19`、`extra-final19` 的 2,716 例共 2,703 种输入均无差异。`libs20` 覆盖重复键、混排和禁用隔离。网络消费者差异仍见 SGB05。
- **Rust 边界** `AppContext::settings_operation` 在偏好锁内分发 get、save、patch，成功后发布网络配置。语言读取不写偏好，开目录仅传语言码。仅 macOS Brew 附带三个镜像变量。MacPorts 无退出码、中断、取消和非零退出均不得成功。`libs20` 覆盖镜像、回执、关闭准入及并行查询。
- **测试记录** `libs20` 的应用、核心、平台库分别通过 182、126、64 项，合计忽略 12 项。`apps20` 通过 7 项，`mods20` 五库通过 90 项、忽略 5 项。`unit-status51` 五套 JS 均通过。`build36` 产出 232 个资源，跳过 @font-face。`locales48` 匹配 34 包各 76 个原版键、两份镜像表与 Messages.ts。`tray-nsh52` 因 tests/ui 缺独立 tsconfig.json 失败。根目录检查通过，`nsh check -- --listFiles` 的 `nsh-includes52` 含 App.tsx、General/Index.tsx 和 TrayProbe.tsx。
- **相邻页面回归** `editor-ui24`、`editor-commands24`、`shell-ui24`、`gate0-ui24`、`appearance24`、`probes36` 通过。`shellnav17` 和 `clean-shellnav18` 在 960 点边界保留显式展开用例超时，服务开关通过。`no-nginx19` 和 `shellnav24` 两项均通过，超时根因未明。
- **跨平台夹具** `headless36` 直接挂载 General，三端核对源、末行、登录和服务开关、默认托盘及复制已提交命令。剪贴板初值、快设地址和复制结果均不同。[Windows](../evidence/windows/settings-base.md) 的 `windows-helper36` 20 项和 `windows-command36` 7 项通过，含拒绝、取消、登录成功后保存、不重放未知结果及命令环境。[Linux](../evidence/linux/settings-base.md) 核对经典托盘和帮助程序显隐。`check-windows`、`check-linux` 在 macOS 离线检查 Windows x64 与 Linux arm64 的应用和宿主库，警告均在改动外。未链接发行包或实测桌面。
- **桥和边界** `wire20` 校核 102 个 DTO 或枚举及 651 个模块方法，越界行数与非法 trayStyle 的反例被拒绝。`wire.rs` 对语言及别名走实际请求，部分源与回执使用手写 JSON 样本，只能说明契约形状。`arch51`、`arch-self51`、`runtime20` 和 `clippy20` 均通过。新增 ZIP 离线内置资源、正则及 macOS 原生 Dock 绑定，核对了应用与宿主锁文件，未见运行期下载语言。
- **仍失败** `plan52` 识别全部 18 项，`target51` 缺 `docs/v1/acceptance/settings.base.json`。`migrate51` 和 `migrate-self51` 仍被 `module.apache/apache.foreground-service` 过期后审阻塞，起点同样复现。检查器自身 55 项通过。改动范围格式通过，全仓 `rustfmt51` 与 `start-fmt` 均在 schema.rs、caddy_service.rs、ai-cli/src/lib.rs 和 php 扩展 approval.rs 有差异。`ohmyrust doctor`、`deps` 通过。`audit51` 与 `audit36` 明细相同，87 错误与起点持平，警告从 228 增至 270，新增 42 条均为 NSH 生成文件。
- **关闭条件** 核实原生发行线与托盘交互差异，补正式安装包、受控授权、服务启动及 Windows、Linux 实机证据。未决事项和验收门禁均保留。
