# 后续开发手册

## 从用户操作找到源码

迁移与修复从[原版调查工作流](../.agents/skills/flyenv-migration/SKILL.md)开始，已有原版调用链、历史回归和决策可查 [A7 索引](architecture/a7/README.md)。

| 要改的行为 | 从这里进入 | 实际执行或保存的位置 |
|---|---|---|
| 旧数据首启 | [路径选择](../crates/platform/src/paths.rs)、[应用初始化](../crates/application/src/lib.rs) | [浏览器数据读取与分发](../crates/application/src/desktop_storage/mod.rs)、[user.json](../crates/core/src/user_config.rs)、[键与消费端](v1/modules/desktop-storage.md) |
| 窗口、导航、退出 | [应用组装](../src/app/Composition.ts)、[AppShell](../src/app/AppShell.tsx) | [注册表](../src/core/AppModules.ts)、[退出流程](../src/app/Lifecycle.ts)、[应用资源关闭](../crates/application/src/lib.rs) |
| 服务治理 | [五个入口](FEATURE-MAPPING.md#服务治理)、[服务表](../src/components/VersionManager/ManagedService.tsx) | [桌面目录选择](../crates/core/src/user_config/server.rs)、[服务监管](../crates/core/src/service.rs)、[正式入口测试](../crates/application/tests/service_governance.rs) |
| 服务列表、所选版本、侧栏开关 | [模块状态](../src/modules/Nginx/Store.ts)、[服务项](../src/core/Module/ModuleInstalledItem.ts) | [Nginx 扫描](../crates/modules/nginx/src/scan.rs)、[软件参数](../crates/modules/nginx/src/service.rs)、[公共进程状态](../crates/core/src/service.rs) |
| 目录、下载、取消、卸载 | [版本 provider](../src/modules/Nginx/VersionProvider.ts)、[静态包任务](../src/core/Module/ModuleStaticItem.ts) | [Nginx 包策略](../crates/modules/nginx/src/download.rs)、[下载任务](../crates/core/src/download/task.rs)、[安全解包](../crates/shared/src/archive.rs) |
| 配置与日志 | [模块文件入口](../src/modules/Nginx/Files.tsx)、[文档 controller](../src/core/Module/DocumentController.ts) | [模块路径](../crates/modules/nginx/src/files.rs)、[文件修订与游标](../crates/core/src/files.rs)、[macOS 初始配置](../crates/modules/nginx/src/macos/nginx.conf) |
| 侧栏应用日志 | [只读抽屉](../src/app/layout/AppLog.tsx)、[共享日志编辑器](../src/components/Log/index.tsx) | [应用日志 owner](../crates/application/src/app_log.rs)、[私有日志文件与读取游标](../crates/core/src/files.rs)、[原版及实机验收](v1/evidence/macos/app-log.md) |
| 包管理与终端恢复 | [Homebrew controller](../src/components/VersionManager/brew/Controller.ts)、[终端会话](../src/components/Terminal/Sessions.ts) | [受控命令](../crates/core/src/package_manager/homebrew.rs)、[终端资源](../crates/application/src/terminal.rs)、[通用 PTY](../crates/terminal/src/session.rs) |
| 工具箱 → Web → Keycode 信息 | [注册与键盘事件](../src/modules/Tools/Module.tsx)、[字段与复制](../src/modules/Tools/KeycodeInfo.tsx) | 按键只留在当前页。[AppKit 验收](v1/evidence/macos/keycode-info/README.md)使用隔离数据根，系统复制用 Swift 包装器保存并恢复剪贴板。 |
| 偏好、通知、外观、语言 | [应用设置](../src/store/Preferences.ts)、[通知中心](../src/core/Notification.ts)、[全局 Toast](../src/components/UI/MessageLayer.tsx)、[主题](../src/theme/index.ts)、[词典注册](../src/lang/index.ts) | [应用偏好](../crates/application/src/settings.rs)、[模块偏好](../crates/modules/nginx/src/preferences.rs)、[持久化](../crates/shared/src/preferences.rs) |
| Markdown 正文和预览 | [共享 Markdown](../src/components/UI/Markdown.tsx) | [表格适配](../src/components/UI/MarkdownTables.ts)、[代码块复制与 macOS 对照](v1/evidence/macos/tools-references.md#共享-markdown-复验) |

[模块接入步骤](architecture/ADDING-A-MODULE.md) · [原版设计映射](architecture/LEGACY-MAPPING.md) · [功能对照](FEATURE-MAPPING.md)

## 修改 TSX 与 Rust 之间的调用

编辑器读取配置获得文本和 revision，保存通过模块 client 传递这两项。应用解码 `nginx.configSave` 并选择 ConfigProvider，模块校验文件归属，公共文件实现比对磁盘修订后原子替换。遇到 `conflict` 时 UI 保留草稿并提供重新读取入口。[模块 client](../src/bridge/ModuleClient.ts) · [应用协议](../crates/application/src/routes.rs) · [文档 controller](../src/core/Module/DocumentController.ts)

| 路由族 | 状态和接口约定 |
|---|---|
| `nginx.scan/status/start/stop/restart/check` | 服务页和侧栏消费同一模块拥有的状态。扫描发现的外部二进制可用于启动；服务前缀、PID、配置和日志归 PoC 所有。控制服务使用本实例持有的进程，异常后通过 status 重新读取状态。 |
| `nginx.catalog/download/downloadStatus/cancel/uninstall` | catalog 建立可下载版本；download 接收版本号。进度总量未知时 percent 可为空。静态包 Controller 通过模块订阅接收快照，并在其生命周期结束时释放订阅。取消任务与关闭页面是两种操作。卸载传 `confirmed: true`。 |
| `nginx.configRead/configSave/logs/logClear` | configSave 使用上次读取的 revision。日志按 access 或 error 区分；下一次读取传回后端给出的 cursor，遇到 reset 时替换显示内容。保留单次有界读取和目录归属校验。 |
| `terminal.open/read/write/resize/close/closeAll` | key 用于恢复会话，后续读写用返回的 id，read 用 after 继续读取。面板隐藏可恢复同一 Shell；用户结束会话时 close，退出应用时回收会话。Homebrew 安装和卸载需要明确确认。 |
| `settings.get/patch/save`、`nginxPreferences.get/save` | 通用页只提交本次编辑的字段，旧客户端仍可整份保存。Nginx 单独保存扫描目录、备注和所选二进制。TSX 顺序提交，Rust 在独立数据根原子写入。 |

已有能力通过 `ModuleClient` 到达 `AppContext::request`；新增 capability 时同步 ModuleDefinition、Rust trait、组合根以及协议测试。对外错误包含 code 和 message，模块 provider 本地化提示并保留程序诊断。宿主支持按模块观察下载、返回停止订阅的句柄。[宿主适配](../ext/flyenv-native/src/lib.rs) · [Rust 模块接口](../crates/module-api/src/module.rs)

## 按改动选择验证

[语言和运行时的 macOS 验证](v1/evidence/macos/language-runtime/README.md)覆盖 16 个正式入口。整窗用 verify-language-runtime.py 的 --full，原版对照用 tests/parity/original-renderer/language-runtime-probe.py。verify-runtime-services.py 执行独立 Python 虚拟环境或克隆 Flutter SDK 中的真实项目，需私有回环端口。verify-runtime-file-panels.py 使用前台开发窗口和辅助功能权限，只在临时目录导入与另存，--npmrc 还要求独立临时 HOME。不要并行操作两个前台文件面板。下载和发布测试按模块准备独立发行包及缓存。

`python3 -B tests/ui/verify-runtime-bindings.py` 从 16 个正式模块和 Java 下的 Maven 依次新开两次临时 HOME 会话，核对备注、PATH 和命令别名。可用 `--module python` 选择单个入口。进度条用 `verify-runtime-progress.py`，Node 的独立版本行追加 `--node`。托盘与启动组用 `verify-runtime-dispatch.py` 的默认参数与 `--groups` 分别验证。复现归档输入、系统条件和逐目标门禁见[运行步骤](v1/evidence/macos/language-runtime/measurements.md)。

设置 → 通用从 [General/Index.tsx](../src/modules/Setup/General/Index.tsx) 开始。语言、主题、代理和开关由 Preferences 串行提交。语言目录和 macOS 换源由 [Rust 设置模块](../crates/application/src/settings.rs) 处理。内置词典与镜像表可用 `python3 -B scripts/bundle-locales.py ../FlyEnv` 从固定提交重建，附加 `--check` 只读比对语言和镜像表。通用页不再提供旧版导入与强调色按钮。旧版通用偏好仍可经首次引导导入，版本导入现在仅保留实现及隔离夹具。

复测布局用[原版与原生双端命令](v1/evidence/macos/settings-base.md#对照步骤)。其中第一条脚本读取已归档的两端日志和截图，`--self-test` 同时检查 18 个反例。只测交互可运行 `python3 -B tests/ui/verify-settings-base.py --workflow-only`。另跑 `node --experimental-transform-types tests/architecture/settings-base.mjs` 和 `cargo test --locked -p flyenv-application --lib settings::`。窗口用例只在临时配置写入偏好。NSH 开发宿主的登录项查询固定返回关闭。主机 Homebrew 与 MacPorts 仅检测、选择或预览。完整对照的菜单项按已安装两者的主机复现，缺少其一时相关菜单不会打开，对照脚本会报告缺项。真实登录项和系统源切换需单独的授权环境。自动检查只调用 NSH 包自身声明的更新源，当前未配置。旧版选择器用例的 `LegacyImportCapture.tsx` 只用于隔离验证。

在已有辅助功能权限的 macOS 终端设置 `export CARGO_TARGET_DIR="$PWD/target"`，运行 `python3 -B tests/ui/verify-settings-tray.py`。脚本在同一个开发宿主切换托盘、隐藏和恢复主窗、切换菜单语言，另用 TrayProbe 核对面板失焦。只操作本次启动的进程。

在另有定向键盘权限的 macOS 终端，按[通用设置的打包步骤](v1/evidence/macos/settings-base/packaged.md)构建未配置更新源的本地测试包，运行 `python3 -B tests/ui/verify-packaged-general.py --app "$APP"`。脚本只向临时副本写入回环测试渠道，验证隐藏启动、两种托盘操作、更新请求及取消。没有实际登录项变更和更新安装。

在已有 Finder 自动化权限的 macOS 终端运行 `python3 -B tests/ui/verify-settings-language-folder.py`。它用临时设置从通用页打开语言目录，核对 Finder 目标、模板补缺、保留编辑及拒绝链接写入。没有权限时直接报告，脚本不请求新的系统授权。只有本次新建、带测试标记且路径匹配的 Finder 窗口才会被关闭。

在 macOS 运行 `python3 -B tests/ui/verify-settings-brew.py` 可从正式页面切换临时 Homebrew 源。使用系统 sandbox-exec、隔离 HOME、模拟的 brew 路径查询和三个本地 Git 仓库。选择框的禁用状态从 `role:combobox` 读取，外层 testID 仅用于定位。长菜单按页收集 `role:option` 的选中状态。若需要比较纯色区域，可按证据页给布局命令增加 `--srgb-profile`，此项另用 ImageMagick 读取截图内的 ICC。

`nsh test tests/ui/GeneralPlatforms.test.tsx` 在隔离剪贴板中验证复制、两种平台末行和托盘默认值。macOS 已有可用的 Helper 且已安装 Redis 时，可先运行只读检查 `cargo test --locked --offline -p flyenv-application --test helper live_helper_check_only -- --ignored`，再运行 `python3 -B tests/ui/verify-tray-lifecycle.py --redis "$(command -v redis-server)" --with-auto-start`。后者在私有目录建立仅含测试 Redis 的默认组，使用临时回环端口，核实开关、冷启动、关闭后重开和进程回收。省略 `--with-auto-start` 仍可独立验证托盘和隐藏窗口。

Nginx 的 `nginxPreferences.get/saveChecked` 仍使用 dirs、notes 和 selected 三字段。受管的 `nginx-preferences.json` 在选版时由 Rust 根据已扫描项保存可选 identity，`nginx.ext.versionProfile` 只读返回同一份偏好和身份。普通刷新按安装目录和版本核对，失效时选首个可用项。已有三字段文件没有历史版本，按 bin 兼容，不因打开文件补写，直到下一次明确选版或自动回退。身份只用于显示与选版，不授权执行程序。

在 macOS 上用 `python3 -B tests/ui/verify-nginx-selection.py` 验证失效路径、更新后重开及同路径换版，用 `node --experimental-transform-types tests/architecture/nginx-selection.mjs` 检查扫描与偏好竞争。运行 `python3 -B tests/ui/verify-nginx-notes.py` 需已有辅助功能权限并让测试宿主短暂获得前台焦点。加 `--path` 时检查 Finder 是否打开本次临时安装目录，只关闭命中该唯一名称的窗口。

工具箱 → 开发 → SSL证书使用系统 /usr/bin/openssl。在隔离目录运行 `python3 -B tests/ui/verify-ssl.py wide narrow issue panels`，panels 使用辅助功能操作 AppKit 和 Finder。签发写入所选目录，复用根会更新其旁 .srl，测试不修改系统信任。[验收范围](v1/modules/sslmake.md)

环境变量工具从 Tools → Development → System Env 进入。它直接读取用户 HOME 的配置，单设 FLYENV_POC_HOME 不隔离这些文件。用 `python3 -B tests/ui/verify-system-env.py save` 创建专用 HOME，其他用例见[验收索引](v1/evidence/macos/system-env/README.md)。

macOS 的 [ServerPaths](../crates/platform/src/paths.rs) 复用原版 RunPath.ts 的选择顺序，进程内固定同一个根。正常窗口会直接读写原版 Nginx 数据，详见 [数据与隔离](../README.md#数据与隔离)。离线升级检查由 Nginx 专属门禁 `NginxUpgrade` 执行，单跑用 `python3 -E -B tests/ui/verify-nginx-legacy.py --upgrade`。该模式只用版本探测夹具，不启动服务或请求在线目录。测试旧目录真实服务时执行 `python3 -B tests/ui/verify-nginx-legacy.py`。脚本通过 private_profile 在临时 HOME 模拟两个旧根和已下载版本，启动回环站点检查双日志。传入现有截图目录并追加 `--catalog` 可额外核对在线静态表、取消及确认卸载旧版包、另一版本刷新后仍可操作。运行 `cargo test --locked -p flyenv-application --test flyenv_versions` 验证默认 Node.js、FRPC、FRPS 和两种 Kafka 原版布局。不要对日常数据目录运行清空、卸载或故障注入。

复核迁移后的公共组件时，在同一正式窗口中用不同内容区分候选数据源。保存、清空等操作逐个检查提示来源、数量和位置，关闭上一条再触发下一条。核对目标行恢复可用及旁边的版本和文件未变，另查原版没有的按钮与成功路径上的诊断信息。隔离测试的根目录与正式用户的数据根选择分开验证。参见 [Nginx 复盘](v1/reviews/module.nginx-retrospective.md)。

在仓库根运行以下命令。macOS 原生测试需要图形登录会话；运行桌面用例前可执行 `export FLYENV_POC_HOME="$(mktemp -d)"`。每个并行应用实例使用独立目录，重启持久化测试则复用同一目录。完整 E2E 脚本自行创建目录和临时回环端口。

按实际 diff 和调用链选择回归。模块专属改动验证该模块的正常入口，以及本次触及的注册、桥接或依赖接口。共享实现改动先跑直接覆盖，再选受影响的实际消费者复验相应场景。例如共享配置布局调整时，可验证 Nginx 配置与 Redis 配置两个入口。只有影响 Nginx 或 Redis 的完整工作流，或进入约定的集成与发行验收时，才跑对应的完整实机套件。

macOS arm64 可从签名校验后的解包应用运行 `python3 tests/ui/verify-packaged-nginx.py --app "$app" --nginx "$nginx" --check-folder-cancel --check-scan-folders --check-config-panels --check-config-export --check-config-import --check-app-log-reveal`，以及 `python3 tests/ui/verify-packaged-postgresql.py --app "$app" --pg-ctl "$pg17_ctl" "$pg18_ctl"`。文件面板用例需要已解锁的图形会话和辅助功能授权，原生目录选择通过 LaunchServices 启动本次的测试应用并使用独立数据根。[包内实际运行记录](v1/evidence/macos/release-preflight-eae1a62.md)

Nginx 版本页使用 [CatalogOperations](../src/components/VersionManager/CatalogOperations.ts) 处理包操作。正常表格不显示固定公式底栏，缺少 Homebrew 时保留安装引导。复测见[版本页检查](v1/evidence/macos/module.nginx/brew-footer.md)。

为 Nginx 包内检查加上 `--check-package-sources`，可用现有 Homebrew、MacPorts 和 Homebrew 已下载的 API 索引验证两个版本目录以及原生确认面板的取消流程。运行期间使用 Homebrew 索引的临时副本。[系统包管理器实测](v1/evidence/macos/package-catalog-ui.md#签名包的系统包管理器确认)

ClickHouse 正常入口的验证使用 `tests/ui/verify-clickhouse.py`，需要两套官方 macOS 可执行文件。可提供原始预编译资产以覆盖 Static 安装，并提供 CH-UI 官方资产以覆盖真实面板打开、端口失败与重试。测试使用独立的数据根和回环端口。[验收命令与资产](v1/evidence/macos/clickhouse.md)

服务治理的五个入口统一按[服务治理验证](#验证服务治理)准备，包含原版对照、真实安装、进程、配置、日志、跨应用重开与外部调用。

独立发行预检可把源码解包、构建目录和测试数据根放在一次性工作目录，完成后回收。旧预检被新包替换时，可在同一轮记录 SHA-256 和实际回执后删除重复归档。性能对照所需的基线、仍待比较的产物和用户数据按各自用途保留。

V1 只执行 macOS 的实现和验收。Linux 早期工作区和发行包的命令与结果保存在历史证据中。[V1 任务边界](v1/GOAL.md) · [Linux 工作区记录](v1/evidence/linux/arm64-workspace.md) · [Ubuntu 发行记录](v1/evidence/linux/release-preflight-e89b50c.md)

| 变更范围 | 可复现命令 | 前提与观察点 |
|---|---|---|
| 模块注册与依赖边界 | `python3 scripts/check-architecture.py`、`python3 scripts/check-architecture.py --self-test`、`nsh test tests/architecture/Registry.test.tsx --target macos` | 确认 Rust 依赖方向、TS 导入、模块 ID 与 capability 一致。 |
| 单模块 Rust 业务或扩展 | `cargo fmt --all --check`、`cargo clippy --locked -p <crate> --all-targets -- -D warnings`、`cargo test --locked -p <crate>`，涉及应用入口时加 `cargo test --locked -p flyenv-application --test <suite>` | 复验当前实现和相关应用入口，环境依赖用例按需执行。 |
| Rust 工作区集成和发行验收 | `cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked` | 记录工作区结果和依赖真实环境而未运行的用例。 |
| Nginx 服务与下载 | `cargo test -p flyenv-application --locked --test workflow -- --include-ignored --nocapture --test-threads=1` | 完整运行需本机已有可扫描到的 Nginx、版本接口与包源可达。会话隔离用例另需 FLYENV_TEST_NGINX 与 FLYENV_TEST_REDIS_8 指向可执行文件。macOS 新根不预设监听，HTTP 用例显式写入替换端口后的旧样例。验证临时前缀内的实际监听、HTTP、日志、取消与回收。 |
| 正式 Redis 配置、日志与数据恢复 | `python3 tests/ui/verify-redis-major.py --redis7 /path/to/v7/bin/redis-server --redis8 /path/to/v8/bin/redis-server --screenshots-dir "$(mktemp -d)"` | macOS arm64、redis-cli、两个实际可执行版本。正常 App.tsx 使用临时数据根、私有 RDB 和回环端口。 |
| Redis 第二模块与隔离 | `python3 scripts/verify-redis.py --screenshots-dir "$(mktemp -d)"` | macOS 图形会话、PATH 中可用的 redis-server 和 nginx。脚本启用验证注册，以独立数据根和端口测试 RESP、HTTP、配置、日志和终端。 |
| Shell 与 PTY | `cargo test -p flyenv-terminal --locked -- --include-ignored --nocapture`、`nsh test crates/terminal/tests/terminal.test.tsx --target macos` | 已实测 macOS，Homebrew 用例需 brew；验证退出码、Ctrl+C 与会话恢复。 |
| 两种服务与多 PTY 的回收 | `cargo test -p flyenv-application --locked --test workflow services_and_terminal_sessions_stay_independent_and_close_on_shutdown -- --include-ignored --test-threads=1` | 以 `FLYENV_TEST_NGINX` 和 `FLYENV_TEST_REDIS_8` 指定真实二进制，`SHELL=/bin/sh`。核对 HTTP、RESP、独立会话与退出后 PID、端口。可用 `FLYENV_TEST_SOAK_SECONDS=300` 保持两个服务和两个会话五分钟，每约五秒复查。加 `--nocapture` 可查看检查次数和运行时长。[macOS 实测](v1/evidence/macos/mixed-runtime.md) · [Linux arm64 实测](v1/evidence/linux/mixed-runtime-ae259a8.md) |
| NSH 控件、桥或 Editor | `nsh check`、`nsh test tests/Gate0.test.tsx --target macos`、`nsh test tests/ui/EditorCommands.test.tsx --target macos` | 检查实际宿主挂载与原生输入。编辑器支持的快捷键随平台变化。 |
| 外观与语言 | `nsh test tests/ui/Appearance.test.tsx --target macos` | 检查共享控件和翻译；磁盘偏好及跨进程恢复由下一行覆盖。 |
| 跨层工作流 | `python3 scripts/verify-workflow.py` | macOS、网络、Homebrew。验证真实下载、保存后的磁盘内容、HTTP 200 和正文、access.log、只读 brew 命令、重启后偏好；会更新工作树中的部分截图。 |

Rust 改动运行 `ohmyrust doctor --json`、`ohmyrust audit --cwd "$PWD" --json`、`ohmyrust deps --cwd "$PWD" --json`，按上表运行受影响包的 Clippy 和测试。当前 `ohmyrust gate --cwd "$PWD" --strict --json` 会启动未过滤的 `cargo test`，仅在工作区集成或发行验收时运行。若严格质量门报错，先定位文件。已知 NSH 0.8.1 生成的 runner 含无 reason 的 allow 属性；历史工作树检查与干净检出结果分别保存在 Gate 6。此次修改的结果以实际命令输出为准。需要重建时可复用同一绝对路径的 CARGO_TARGET_DIR，统一设置后再调用 cargo 和 nsh，减少重复编译。[质量门对照](GATE-6.md) · [打包命令](../README.md)

### 验证旧数据与首启

正式入口先选 userData 与 RunPath，然后读取旧配置并按首启状态自动转存。测试默认使用临时 `FLYENV_POC_HOME`，并为安装扫描另设临时 `FLYENV_DATA_ROOT`。这两个环境变量不会隔离所有读取用户 HOME 的工具。验证旧版正式路径时用下列驱动建立独立 HOME，保留真实系统 hosts、用户配置和在用服务。运行真实 Electron 夹具需要相邻 FlyEnv 检出及其已安装的开发依赖。

```sh
cargo test --offline --locked -p flyenv-application --test desktop_data
python3 -B tests/parity/desktop-storage/run.py
python3 -B tests/ui/verify-runtime-appdir.py --desktop-storage --locked-storage --screenshots-dir "$(mktemp -d)"
nsh test tests/core/DesktopNotes.test.tsx --target macos
```

单独核对旧版存储键时运行 `python3 -B tests/parity/desktop-storage/run.py inventory`。该场景逐行检查[旧版调用点](v1/evidence/macos/desktop-storage/keys.tsv)对应的固定提交，生成两套 Electron 存储，检查正式启动后的分项结果及部分私有文件的值和权限。Tomcat 的旧脚本例外可用 `python3 -B tests/parity/desktop-storage/run.py log directories defaults` 复测。

首启的只读来源、分项结果、目录授权、插件边界及故障复测见[兼容说明](v1/modules/desktop-storage.md)和[实测记录](v1/evidence/macos/desktop-storage/checks.md)。不要用个人浏览器数据库或 npm 配置生成夹具。

## 下一项任务从哪里开始

以下是选型仍需补齐的证据，可按用户当次目标独立开展。

| 方向 | 起点 | 可以验收的结果 |
|---|---|---|
| Windows 或 Linux 原生支持 | [平台矩阵](PLATFORM-COMPATIBILITY.md)，从 service.rs 和 PTY 开始 | 在对应平台编译并启动原生窗口，记录启停、宿主异常退出、无关进程存活、终端中断和文件替换的实际结果。现有 AppKit 脚本固定 macOS，移植时需更换宿主和平台特有断言。 |
| 下一项服务模块 | [原版行为对照](FEATURE-MAPPING.md)、[源码分析](SOURCE-ANALYSIS.md) | 先选一个用户操作，沿原版入口确认系统效果，再依[模块接入手册](architecture/ADDING-A-MODULE.md)完成 provider、隔离测试和注册。 |
| 第三方插件 | [签名实验及宿主缺口](PLUGIN-FEASIBILITY.md) | 已有签名包正反验签；接续验证受限能力调用、装卸、撤销和后台任务回收。现有 flyenv-native 桥仅供受信任的内置页面调用。 |
| 桌面交互和系统安装 | [终端实机范围](TERMINAL-FEASIBILITY.md)、[配置与日志](GATE-4.md) | 已有中文输入与拖选记录。系统剪贴板往返、候选窗位置、带密码交互各自需要独立证据。实际 Homebrew 安装与卸载应在允许变更的账户中验收。 |

### 验证 PostgreSQL 单模块

服务栏编辑选中安装的数据文件夹。「数据文件夹」是普通文字。点击路径打开目录，停服后用铅笔选择目录，首次启动自动初始化空目录。运行时点击绿色地球打开 pgAdmin。需预设私有端口的窗口测试在应用接管临时根后使用 postgresql_fixture.py 准备数据库。运行 `python3 -B tests/ui/verify-postgresql-goal.py legacy "$(mktemp -d)"` 可拍摄中文宽窄窗口及缺日志状态。

使用已有 Homebrew 17、18 和临时数据根。外部目录由原生面板直接授权，普通请求只可设置私有 profiles 子目录或复位。运行中的 MCP host 为私有 socket 目录。按[断言及命令](v1/evidence/macos/postgresql-goal/README.md)选择探针。picker 需要辅助功能及前台窗口，vector 使用隔离前缀，pgAdmin 联网探针会打开默认浏览器。冻结验收期间将截图输出到仓库外的临时目录。

### 验证 MariaDB 单模块

从 [MariaDB](v1/modules/mariadb.md) 定位 [SQL](v1/evidence/macos/mariadb-management.md) 与 [实窗](v1/evidence/macos/mariadb-ui/README.md)。使用同一安装的 mariadbd、mariadb 和 mariadb-dump。设 FLYENV_TEST_MYSQL_BIN 指向 mariadbd，实窗用 --mariadb 指定服务器，verify-mysql-family.py 省略 --mysql 即只跑 MariaDB。隔离端口、配置与数据目录，共用 target 的编译和实窗串行。普通 socket 默认 /tmp/mysql.sock，测试前检查占用，跨服务并行使用独立路径。维护及初始化继续使用私有地址。

### 验证 MySQL 单模块

从 [MySQL 验收入口](v1/modules/mysql.md) 定位断言与冻结版本。使用已装的 mysqld 和同目录客户端，按 [管理测试](v1/evidence/macos/mysql-management.md) 设置 FLYENV_TEST_MYSQL_BIN。窗口使用 python3 -B tests/ui/verify-mysql.py /tmp/mysql-checks，按需加 --scenario reset、packages、install、switch 或 site。packages 对应验收日的四个真实公式和更新按钮，目录变动后需对照可用版本检查预期。install 使用隔离 brew 和实际 Homebrew mysql，switch 另需 MacPorts mysql57。versions 用 --mysql 指向服务端，检查 9.6.0、8.4.13、可选的 8.0.46 和 5.7.44 各行及所选服务的真实 SQL，附带 --php 时检查 phpMyAdmin 弹窗，site 还需 --php 指向 php-fpm。toast 验证服务页和抽屉的启动失败提示，transition 验证抽屉启停进度，优先指定 MacPorts mysql57，其他系列会短暂暂停已校验归属的测试子进程以采集停止截图。toast、transition、management、reset 和 site 通过常用面板设置含空格的独立 socket，其余启动场景和 two_series 需要 /tmp/mysql.sock 及其 .lock 空闲。遇到占用时保留对方文件。脚本新建临时根、端口和测试账号，输出目录放在仓库外。site 会下载校验过的 phpMyAdmin，仅在测试根建站，不改系统 hosts。

### 验证服务治理

[版本与目录表](v1/evidence/macos/service-governance/README.md)列出 macOS arm64 所需的二进制、客户端、官方包、窗口截图和复现命令。桌面用例会创建一次性 HOME 和原版数据目录。不要把真实用户目录、已有成员库或系统包管理前缀交给测试。窗口脚本串行运行，选取文件、剪贴板和 Finder 测试会与桌面交互。

```sh
python3 -B tests/ui/verify-governance.py --screenshots-dir "$SHOTS" --full --actions
python3 -B tests/ui/verify-governance-running.py --releases "$RELEASES" --screenshots-dir "$SHOTS" --restart
python3 -B tests/ui/verify-governance-persistence.py --releases "$RELEASES"
python3 -B tests/ui/verify-governance-persistence.py --releases "$RELEASES" --relative-sqlite
python3 -B tests/ui/verify-governance-web.py --releases "$RELEASES" --screenshots-dir "$SHOTS"
python3 -B tests/parity/original-renderer/governance-probe.py --screenshots-dir "$SHOTS/legacy" --temporal-failure
python3 -B tests/ui/verify-etcd-legacy.py --releases "$RELEASES" --negative --screenshots-dir "$SHOTS/legacy"
python3 -B tests/ui/verify-etcd-legacy.py --releases "$RELEASES" --older --screenshots-dir "$SHOTS/legacy"
python3 -B tests/ui/verify-etcd-legacy.py --releases "$RELEASES" --swap
python3 -B tests/ui/verify-governance-isolation.py --releases "$RELEASES"
python3 -B tests/ui/verify-governance-existing.py --releases "$RELEASES" --module consul --negative --expired --screenshots-dir "$SHOTS/existing"
python3 -B tests/ui/verify-governance-existing.py --releases "$RELEASES" --module rnacos --negative --screenshots-dir "$SHOTS/existing"
python3 -B tests/ui/verify-governance-existing.py --releases "$RELEASES" --module rnacos --switch --negative --screenshots-dir "$SHOTS/switch"
python3 -B tests/ui/verify-governance-overview.py --sizes --screenshots-dir "$SHOTS/overview"
python3 -B tests/ui/verify-governance-overview.py --failures --screenshots-dir "$SHOTS/overview"
nsh test tests/ui/TemporalPanel.test.tsx
for lang in zh en; do
  python3 -B tests/ui/verify-temporal-local-ui.py --releases "$RELEASES" --lang "$lang" --screenshots-dir "$SHOTS/legacy"
done
for name in consul etcd rnacos temporal temporal-cli; do
  python3 -B scripts/check-migration.py --target "module.$name" --self-test
done
```

[旧成员与本地面板复测](v1/evidence/macos/service-governance/legacy.md)使用 etcd 3.7.1、3.6.14 和同包的 etcdctl，Temporal Server 1.31.2、1.30.6，CLI 1.8.1、1.7.3，以及 `$RELEASES/temporal-ui/{ui-server,version.txt}`。脚本只复制发行文件，在临时桌面根另建成员和数据库。面板成功用例会调用默认浏览器。复现完整桌面行为时用独立 HOME 和一整套配对的运行根，清除 `FLYENV_POC_HOME`。设置该变量用于隔离验证，即使能扫描同一程序也不沿用桌面成员或面板。

[旧版 Consul 和 R-Nacos](v1/evidence/macos/service-governance/existing.md)另需 `$RELEASES/consul/2.0.3/consul` 和 `$RELEASES/rnacos/{0.8.6,0.7.10,0.8.9}/rnacos`。省略 `--negative --expired` 可直接测首次点击。脚本用一次性旧版目录写入业务值，分两次启动 App 读回。`--negative` 会破坏并还原测试库，`--expired` 在测试库模拟离线过期和人工备份。产品不移除 Consul 元数据。仅对所有者、路径、安装、模板、配置及内部文件均经核实的旧版 Consul 首次接入，将最末一级 0777 目录收紧到 0755。其他可写路径仍拒绝。编辑器检查使用独立样本，比较同一窗口内的坐标和宽度。

[Linux arm64 离线复测](v1/evidence/linux/service-governance-legacy.md)使用同版本的官方 Linux 归档。按记录准备三个测试二进制和 Debian 来宾，执行 `tests/parity/verify-governance-legacy-linux.py`，同时检查已占用 WAL、清日志后重开以及 UI 2.52.1 复用和工作流 API。另按[旧库实测](v1/evidence/linux/service-governance-existing.md)执行 `tests/parity/verify-governance-existing-linux.py`。R-Nacos 0.7.10 的旧程序可能监听通配地址，本测试在只有回环的来宾中运行它。

首次进入按模块复用原版安装和既有私有资料。正式桌面配置通常在 `server/<模块>`，可执行文件在 `app/<模块>/<版本>`，独立面板使用 `app/temporal-ui`。保留起点已有的目录、成员和进程身份检查。Temporal 相对 SQLite 文件与关联文件按实际校验过的数据根解析。卸载用例只清理测试安装。旧 `verify-consul.py`、`verify-etcd.py`、`verify-rnacos.py` 和 `verify-temporal.py` 使用隔离验证根，正式桌面验收还需上表的验证脚本。

复测历史私有目录时，在 macOS arm64 串行运行以下命令。前两项使用上表的官方二进制，etcd 每一版都需同目录下的 etcdctl。`RNACOS_ARCHIVE` 使用官方 0.8.9 包，Homebrew 交互由沙箱内的替身处理。[Temporal 历史样本](v1/evidence/macos/temporal.md)使用已核摘要的 Server 1.32.3 与 CLI 1.10.4 归档及其可执行文件。本组只检查内置 Web API，省略 `--skip-cli-browser` 会打开系统浏览器。

```sh
python3 -B tests/ui/verify-consul.py --bin "$RELEASES/consul/2.1.1/consul" --screenshots-dir "$SHOTS/private-consul"
python3 -B tests/ui/verify-etcd.py --bins "$RELEASES/etcd/3.6.14/etcd" "$RELEASES/etcd/3.7.1/etcd" --screenshots-dir "$SHOTS/private-etcd"
python3 -B tests/ui/verify-rnacos.py --bin "$RELEASES/rnacos/0.8.6/rnacos" --archive "$RNACOS_ARCHIVE" --screenshots-dir "$SHOTS/private-rnacos"
python3 -B tests/ui/verify-temporal.py --server "$SERVER" --cli "$CLI" --server-archive "$SERVER_ARCHIVE" --cli-archive "$CLI_ARCHIVE" --skip-cli-browser --screenshots-dir "$SHOTS/private-temporal"
```

Linux 使用[离线来宾与 GTK 桌面](v1/evidence/linux/service-governance.md)。[Windows 验证](v1/evidence/windows/service-governance.md)列出交叉检查、归档检查和实际系统待验操作。

### 验证 Unix 定时任务

安装行的 PATH 和别名由 Rust 复核最近一次有效扫描，默认数据根需明确确认才写 .bashrc 与 .zshrc。设置独立 FLYENV_POC_HOME 时只写其 command-env/profiles。用 `python3 -B tests/ui/verify-command-env.py <临时截图目录>` 测临时 HOME 的两份文件和真实 Ruby；另跑 `nsh test tests/ui/InstalledAlias.test.tsx --target macos`、`node --experimental-transform-types tests/architecture/command-environment.mjs`，详见[测试条件](v1/evidence/macos/path-alias.md)。

Ruby 与 Perl 使用 `python3 -B tests/ui/verify-ruby-perl.py --screenshots-dir <临时目录>`。按脚本指定两种 Ruby 和两种 Perl 的现有安装，版本与命令见[实测记录](v1/evidence/macos/ruby-perl.md)。`--probe-menu press` 和 `--probe-menu hover` 只复测两行菜单互斥。仅查询私有包管理器样本。

Bun 与 Deno 使用 `python3 tests/ui/verify-bun-deno.py --bun <1.3.14/bun> <1.2.23/bun> --deno <2.9.9/deno> <2.4.5/deno> --screenshots-dir <临时目录>`。原程序只作复制来源。添加 `--bun-archive <官方 zip> --deno-archive <官方 zip>` 验证缓存安装及移除。原版对照按[同状态探针](v1/evidence/macos/original/bun-deno/README.md)操作。

Qdrant 使用 `python3 tests/ui/verify-qdrant.py --releases <同时含 1.17.1/qdrant 和 1.18.3/qdrant 的目录> --dashboard <v0.2.13 的 dist-qdrant.zip> --archive <1.18.3 arm64 官方 tar.gz> --screenshots-dir <临时目录>`。仅复制程序。完整测试访问线上版本目录，使用系统剪贴板。`--service-only` 可单验离线服务，省略 --archive。见[窗口回放](v1/evidence/macos/qdrant-window.md)。
旧库登记、启动组、托盘、真实文件面板和浏览器按 [Qdrant 增量验收](v1/evidence/macos/qdrant-delta.md) 使用隔离副本。仅登记已停服、已备份的完整本地单节点安装，拒绝自定义存储和复合路径键。

Cron 的系统调度回归使用 `cargo test --locked -p flyenv-cron --lib`。它注入私有 crontab 命令并实际执行任务 wrapper；正式按钮和取消恢复使用 `nsh test tests/ui/CronSystem.test.tsx --target macos`。[系统任务边界与许可范围](v1/modules/cron-unix-scheduler.md)

### 设置、首次授权和常驻帮助程序

站点工具栏的导入与系统同步见 [Windows 站点备份](v1/modules/helper-host-backup.md)。验证用 `node --experimental-transform-types tests/architecture/site-state.mjs`、`nsh test tests/ui/WindowsSiteBackup.test.tsx`、`nsh test tests/ui/SiteToolbar.test.tsx` 和 `cargo test --locked --offline -p flyenv-application --test helper_site_backup`。Windows 从原生选择器直接发起预览，桥只接收 Rust 为该次选择颁发并立即收回的凭据。导入不是系统文件写入授权。登记后单独同步 Hosts，晚到或失败不能导致重复登记。Linux 在授权未返回时复测再次读取使用 `--scenario policy-pending`。

复核提示及错误顺序时运行 `node --experimental-transform-types tests/architecture/helper-messages.mjs`，再按[同状态界面和操作](v1/evidence/macos/helper.md#同状态界面和操作)先生成原版日志，再分别跑 `verify-helper-dialogs.py`、`verify-helper-windows-context.py` 和 `verify-helper-messages.py`。`verify-helper-windows-context.py`、`verify-helper-selection.py` 和 `tests/parity/verify-helper-terminal.py` 还需 ImageMagick 的 `magick` 命令测量字形。这些窗口脚本用 `tests/ui/HelperCapture.tsx` 复用正式设置页签与滚动区，覆盖常用宽度、侧栏断点、Windows 管理员状态和消息。Linux 的[图形授权和安装后补写](v1/evidence/linux/helper.md#桌面授权与安装后补写)从正式 GTK 应用进入，每个场景使用新的无磁盘系统，包含从未安装到安装和已安装后再次修复。

macOS 安装脚本使用 `python3 -B tests/parity/verify-helper-macos-installer.py -v` 做隔离回归。以普通用户运行，需本机 Go、已缓存依赖、macOS SDK、sandbox-exec 和代码签名工具。测试在临时目录内替换服务控制与发布路径，使用本地签名验证拒绝条件。不会调用 sudo、弹出系统授权或注册服务。真实安装、升级和切换登记只在专用环境验证。

从 [工作包](v1/modules/helper.md) 和 [同状态界面](v1/evidence/macos/helper.md) 进入。原设置行及对话框在 `src/components/FlyEnvHelper`，两种入口分别由设置页和 `src/bridge/index.ts` 的业务错误处理触发。Unix 的安装、就绪、权限和交互终端归 `crates/application/src/helper`、`crates/platform/src/helper` 和 `crates/terminal`。Windows 设置、授权代次及一次性操作由 `windows_privilege` 持有，系统适配见 `crates/platform/src/windows_helper`。原版与 v51/v52 的协议关系见 [Go 契约](../helper-go/contract/README.md)。

普通回归使用临时 FLYENV_POC_HOME。在已安装且健康的 macOS 环境运行 `cargo test --locked --offline -p flyenv-application --test helper -- --include-ignored` 之前，确认只选择当前目标的只读测试。组件回归使用 `nsh test tests/ui/Helper.test.tsx --target macos` 和 `nsh test tests/ui/WindowsHelper.test.tsx --target macos`。终端选文用 `nsh test tests/ui/HelperSelection.test.tsx` 的独立测试剪贴板复测。AppKit 拖选截图用 `python3 -B tests/ui/verify-helper-selection.py --renderer-log "$D/renderer/helper-renderer.log" --screenshots-dir "$D/selection"`，需要先完成原版取样。`python3 -B tests/ui/verify-helper-appkit-copy.py` 在离线临时宿主内逐字核对命名粘贴板，前提见 [AppKit 实测](v1/evidence/macos/helper.md#手动安装的终端内容区)。同状态原版和原生截图、交互终端及实际端口释放的复测命令见上方工作包。真实 Linux 安装、服务、DNS、FTP、证书和 sudo 只能在可还原的 [隔离来宾](v1/evidence/linux/helper.md) 等获准环境运行。Windows 替身和真实系统步骤见 [分项清单](v1/evidence/windows/helper.md)。`python3 -B scripts/test-package-helper.py` 检查发行输入和 Helper 资源。

`ShellNavigation.test.tsx` 的返回页签断言依赖没有已选的 Nginx。仅切换数据根不能屏蔽系统已安装的版本。无安装环境应回到版本列表，发现可用版本后则保留原错误日志页签。复测这两条路径时分别记录版本扫描结果。

[安装终端](v1/modules/helper-terminal.md)的原版截图使用真实 XTerm 和受控通信。原版命令生成的 `helper-renderer.log` 需要包含 6 组 `terminal` 网格记录。Linux 桌面验收的 `settings` 场景额外需要离线 `xclip` 包，只在来宾的私有 X 服务器核对提示文字复制。

Windows 分支的菜单、选择与文件操作在本机可用 `nsh test tests/ui/WindowsHelper.test.tsx` 和 `nsh test tests/ui/WindowsCommand.test.tsx` 运行。后者必须让无窗口测试器使用用例指定的 Windows 分支。不要传 `--target macos`。文件与日志的 Rust 反例在 macOS 运行 `cargo test --locked --offline -p flyenv-php --lib -- windows:: disabled::`。PHP-FPM 和 Tomcat 的同状态复测依赖独立测试发行版，见 [macOS 复现记录](v1/evidence/macos/helper.md#站点tomcat-与语言模块复测)。

授权后的文件操作用 [Windows 复核表](v1/evidence/windows/helper.md#原生文件选择与首次确认) 区分原生选择、普通权限、UAC 与 Helper。PHP 读写须覆盖多个 CGI 共用同一个安装根，检查弹窗期间权限变化后仍只按选择的方式继续。图片需同时测新建、已有目标、目录轮换、并发刷新和失去回执。Windows 条件分支的 Mac 测试结果不能替代 Windows NTFS、ACL 与 UAC 实测。

已装 Tomcat 走 [站点及文件链](v1/modules/helper.md#保存重启和信任的次序)。用测试 JDK、独立发行版与临时目录执行 [双安装和同名端口测试](v1/evidence/macos/helper.md#站点修复和同名端口)。只有默认受管目录中的指定 XML 和日志可以请求 Windows 文件授权。检查 [跨账户与轮换](v1/evidence/windows/helper.md#已装-tomcat-和文件恢复) 时分开记录初次读取、配置保存、停启服务和系统信任。

帮助程序的用户操作从 [HLP01 至 HLP06](v1/modules/helper.md#所有者与终态) 定位。脚本和受管模板也计入实现摘要。改动 Windows 协调代码时同步核对 PHP、Hosts、PATH、登录和项目 Shell 各自的普通权限入口。保持原始操作的路径、身份、修订和确认顺序。将未执行的系统步骤单列，遇到既有迁移记录过期时由对应工作包独立复审。

### 站点与常驻 Helper

macOS 打开桌面时，已有实际站点映射且允许写入的配置会尝试同步系统 hosts。缺少偏好时按原版默认开启处理。若帮助程序不可用，会出现安装确认，取消后继续启动。未使用站点的新目录应保持未初始化。[启动和编辑器记录](v1/modules/hosts-startup-editor-dns.md)说明了安装后的补写、手工刷新与 Finder 的定位边界。

在帮助程序不可用的隔离测试环境执行 `python3 -B tests/ui/verify-site-startup-helper.py --screenshots-dir "$D/startup"`。脚本只取消确认，核对七种启动输入、偏好和系统文件身份。若已存在普通文件 `/private/etc/resolver/test` 且允许查询访达选中项，加 `--finder`。保留 `missing.flyenv-check.invalid` 不存在的前提。无需创建解析文件或停止本机服务。可另用 `python3 -B tests/ui/verify-hosts-helper-states.py --screenshots-dir "$D/editor"` 在中英文、浅深色下检查真实抽屉和受控安装回调。串行执行两个窗口测试以及 `nsh test tests/ui/SystemHosts.test.tsx --target macos` 和 `nsh test tests/ui/SiteDns.test.tsx --target macos`。

macOS 的[图形授权提示](v1/modules/helper-macos-prompt.md)只在安装场景使用。本地构建和归档通过系统的 `osacompile` 生成 FlyEnv.app 并验签。改动提示、图标、安装脚本或策略后，运行 `python3 -B tests/parity/verify-helper-macos-prompt.py -v` 和 `python3 -B tests/parity/verify-helper-macos-installer.py -v`。两者均不请求管理员权限。打包时还要验证解包后的 `Contents/Helpers/FlyEnv.app`、宿主和常驻程序。

[站点工作包](v1/modules/module.hosts.md) 使用[仓库内的 Go Helper](../helper-go/README.md)。macOS 沿用 com.flyenv.helper。应用启动后只为已注册数据根恢复自动解析，设置位于该根的 site-network.json。未注册的临时根可运行 `python3 tests/ui/verify-site-dns.py` 和下方只读测试。请勿与真实系统写入并行运行文件身份断言。会替换服务或写入系统文件的验证须单独授权，见[当前站点网络验证](v1/evidence/macos/hosts-main/network.md)和[早期恢复记录](v1/evidence/macos/hosts-v51/README.md)。

macOS 站点表单保存自动 SSL 时会尝试使已登记的受管根获得系统信任。默认数据目录可能首次安装 Helper，绑定同一数据根的旧服务可能升级。仅在获准的环境验证这条路径。系统信任会影响该根签发的其他证书。诊断时点击自动 SSL 旁的问号，分别核对系统信任和钥匙串中的实际证书。随后按域名检查运行中服务返回的叶证书，不要跳过 TLS 校验。见[真实授权、升级、Chrome 核验与回归命令](v1/evidence/macos/hosts-ssl-dns/README.md)。

不改系统的视觉回归运行 `python3 -B tests/ui/verify-site-ssl-help.py --screenshots-dir "$D/ssl"`。脚本自建临时根，分别检查英文浅色和中文深色。原版驱动使用[双站样例](v1/evidence/macos/hosts-ssl-dns/example.json)。完整签发、改别名和清理运行 `tests/ui/verify-host-sites.py --generate-certificate`，参数见上方回归命令。使用未登记的隔离目录，不把测试 CA 导入系统。真实窗口测试期间请串行执行构建与检查，应用热重载会使本次窗口证据失效。

主界面用 `python3 tests/ui/verify-site-main.py --screenshots-dir "$D/light"`，另加 `--zh-dark` 并换输出目录验证中文深色。按 [主界面工作包](v1/modules/module.hosts-main.md) 复现同状态对照。站点行内菜单的任务范围运行 `python3 tests/ui/verify-site-cron.py`。导出备份从站点的更多菜单进入，选择空目录。已有的同名文件不会被覆盖。

站点行菜单可读写 Nginx、Apache、Caddy 和 FrankenPHP 的完整配置。模板位于数据目录下的 `hosts/VhostTemplate`，普通单站文件为 `hosts/vhost/<engine>/<id>.conf`。macOS 沿用旧站点表时，已由所选 RunPath 下 Nginx 主配置加载的单一站点文件在原处编辑，先校验登记、站点名、端口、文件身份和版本。手工保存允许监听、路径、证书及脚本等指令，只应使用可信内容。文件保存后由已运行的引擎校验和应用，失败可重开原文修正。外来备份的整份配置只归档。普通站点编辑按协议分别维护 Caddy 和 FrankenPHP 反代，删除最后一条规则时发送空数组。用[四引擎实测与复现](v1/evidence/macos/hosts-vhost/README.md)的 V01、V02、V05 和 V06 检查模板、实际请求、原版窗口对照及保存结果。

行菜单的独立验证使用 `python3 tests/ui/verify-site-operations.py park --screenshots-dir "$D/park"`。将 park 换成 logs 可检查站点日志轮转。使用 `cold --caddy /path/to/caddy` 验证仅从站点进入且不自动选版。旧格式与混合登记沿用六项菜单。old-format 验证编辑保存才应用，retry 检查失败后重试。quick 用受测窗口专属的双击驱动。finder、paths、qr-panel 分别验证定位、目录和证书选择、保存二维码。后四项需桌面解锁并允许辅助功能，依次执行。侧栏图标截图用主界面脚本的 `--aside`，对照原版时将导出的 rows.json 副本增加 `"aside": true` 并交给 `verify-original-renderer.py --views apache-hosts --apache-host-fixture`。

站点重写用 `python3 -B tests/ui/verify-site-rewrites.py --screenshots-dir "$D/rewrite"`。测试在独立数据根创建同域两个端口、自定义模板和旧编辑文件，检查外部变更、取消、保存、重开及邻站。原版模板逐字检查用 `python3 -B tests/parity/verify-original-site-rewrites.py --original ../FlyEnv`。编辑器轮询只在 macOS 抽屉挂载期间运行。运行规则仍须匹配已编译的模板，旧自定义片段不自动生效。

macOS 本机调试构建会用本仓库 Helper 源离线构建并固定摘要。运行应用不会自动安装。首次写入、启用或显式安装时，若缺少同根 v51，用户需在应用和系统内确认。真实系统探针 `tests/ui/verify-site-helper.py` 只适用于已授权且已独立备份、安排恢复的临时环境。它会替换同名系统服务、修改真实 hosts 并添加临时 resolver，不自行处理系统提权或恢复旧安装。请先查阅脚本的隔离根和标记条件。

已有站点登记时，应用启动和站点变更会在数据根自动维护 `app.hosts.txt`，包括系统写入关闭的情况。运行 `python3 -B tests/ui/verify-site-dns.py` 可在未绑定的新根核对新增、编辑别名和删除。主界面脚本加 `--copy-mappings` 或 `--copy-links` 会改写 macOS 剪贴板，宜在测试账户运行。复制文本仅含 IPv4，每站一行；定位打开的是独立的分行文件，受 IPv6 设置控制。

### 验证系统 hosts 手工编辑和只读预览

站点顶栏调用 `hosts.ext.systemHostsPreview` 时使用 `manual:true`。旧接口的空参数保留原有行为。手工编辑、定位、重新读取、未保存稿和确认按[手工系统 Hosts](v1/modules/helper-manual-hosts.md)与[同状态命令](v1/evidence/macos/helper.md#手工编辑系统-hosts)核对。Windows 分支单独运行 `nsh test tests/ui/WindowsSystemHosts.test.tsx`。Linux 运行 `nsh test tests/ui/LinuxSystemHosts.test.tsx`，再用[独立 RAM 客机](v1/evidence/linux/helper.md)的 `policy-allow` 和 `policy-lost` 验证 GTK 的确认框层次、实际写入及断联。只有窗口截图能发现抽屉挡住了仍在接收按键的提示。

在 macOS 运行 `python3 tests/ui/verify-system-hosts.py`。流程使用新数据根登记测试域名、重新打开站点抽屉、恢复无效清单，并检查系统文件的 inode、修改时间和摘要。授权状态、确认写入及私有 Unix Helper 的覆盖见[系统 hosts 写入](v1/modules/unix-hosts-writer.md)。文件合并、临时发布和冲突运行 `cargo test -p flyenv-hosts`；读取失败和迟到结果运行 `nsh test tests/ui/SystemHosts.test.tsx --target macos`。

### 验证站点保存后自动重启

用 `python3 -B tests/ui/verify-site-operations.py stopped --screenshots-dir "$D/light"` 验证停服时列表不显示启动提示，另用 `stopped --zh-dark --screenshots-dir "$D/dark"` 对照中文。用例会在临时数据根编辑和删除两条静态站点。另跑 `retry` 验证失败提示与恢复。配置好[四引擎环境](v1/evidence/macos/hosts-restart/README.md)后，运行 `cargo test --locked --offline -p flyenv-application --test host_sites registrations_restart_running_servers -- --ignored --nocapture --test-threads=1`，验证实际 PID、进程代际、启动次数、已停服务、旧修订和一次 park 生成三站。全局代际计数仅在串行测试时断言。运行同一测试文件的 `caddy_and_frankenphp_serve_their_registered_sites_and_retain_the_other_owner` 检查拒绝方案、重复失败、手动换代和恢复前后请求。窗口验收逐次运行，开发宿主热更新后需要重测相应窗口。

### 验证首站与运行中的 Tomcat

macOS 上用 `python3 tests/ui/verify-first-web-site.py --nginx /opt/homebrew/bin/nginx --fpm "$FLYENV_TEST_FPM"` 检查从站点页首次保存，直接执行 PHP 文件并核对版本。将 Nginx 换成 `--httpd /opt/homebrew/bin/httpd` 验证 Apache，不给 `--fpm` 则检查静态站点。使用独立根、可用高端口和本机已有发行版。Caddy 使用 `verify-caddy-first-site.py --caddy /path/to/caddy`，附加 `--conflict` 可验证首选失败不另启服务。完整的 `verify-host-sites.py` 先核实首站自动启动 Nginx，再执行手动启停和多站流程。

macOS 旧版 Nginx 升级回归使用 `python3 -B tests/ui/verify-host-sites.py --legacy-nginx ../FlyEnv --nginx /opt/homebrew/bin/nginx --openssl /opt/homebrew/bin/openssl --generate-certificate --screenshots-dir "$D/upgrade"`。脚本在临时 HOME 中从原版 Git 对象提取两代配置，以已启动的旧文件和一条旧站验证自动接入。不要给测试预先添加 `include flyenv-sites.conf;`。

**默认 80、443 会监听所有 IPv4 接口，局域网设备可能访问。** 在获准的隔离环境显式追加 `--default-ports`，用另一截图目录。该模式先启动旧站，占用 443 验证失败和原进程不变，释放后重试、同端口增删改并检查监听回收。默认使用高端口回环测试。[实测结果与命令](v1/evidence/macos/hosts-nginx-include/README.md)。

`JAVA_HOME="$(/usr/libexec/java_home)" python3 tests/ui/verify-tomcat-sites.py --distribution /path/to/disposable-tomcat --screenshots-dir "$D/tomcat" --web-change` 会在独立 Tomcat 运行时新增 Web 站点、只改备注、取消再确认删除，逐步核对 PID 和 JSP 响应。当前站点服务检查只询问已经持有的服务。站点菜单发现已安装的引擎会使用模块原有的安装扫描、目录准备、租约与缓存机制，不主动选择或启动服务。

### 验证同根 Apache 与 Nginx 站点

提供已安装的两个 PHP-FPM、Apache、Nginx、OpenSSL 路径，分别设置 FLYENV_TEST_FPM、FLYENV_TEST_FPM_2、FLYENV_TEST_HTTPD、FLYENV_TEST_NGINX、FLYENV_TEST_OPENSSL。执行 `cargo test --locked -p flyenv-application --test host_sites -- --ignored --nocapture --test-threads=1`。正常窗口执行 `python3 tests/ui/verify-host-sites.py --nginx "$FLYENV_TEST_NGINX" --httpd "$FLYENV_TEST_HTTPD" --openssl "$FLYENV_TEST_OPENSSL"`。系统 hosts、数据库和全局服务不参与此流。[实测范围](v1/evidence/macos/apache-host-sites.md)

### 验证 Apache 普通用户服务

[Apache 实窗、包来源与站点反代验证](v1/evidence/macos/apache-delta/README.md)按模式使用独立临时根。installed 和 removed 仅检查对应安装状态，真实系统包变更需另行授权。

macOS 有两套实际 httpd 时，可运行 `python3 tests/ui/verify-apache.py --httpd /opt/homebrew/bin/httpd --httpd /usr/sbin/httpd`。两套引擎的配置、运行回执、网站和日志都放在临时应用根。对实际二进制、端口冲突和退出来一次后端验证可运行 `FLYENV_TEST_APACHE_BINS=/opt/homebrew/bin/httpd:/usr/sbin/httpd cargo test -p flyenv-application --test apache_service -- --ignored --nocapture`。

### 重现 A6 的 macOS Release 对照

从仓库根运行以下命令。比较脚本使用同一台 Mac、两个 Release bundle 及每次启动独立的数据根。测量首窗和页面切换需要当前会话具备 macOS 辅助功能权限。

```sh
nsh package --target macos -o dist/architecture
python3 scripts/archive-macos.py --dist dist/architecture
python3 scripts/measure-architecture.py \
  --before "/path/to/baseline/FlyEnv Native PoC.app" \
  --after "dist/architecture/FlyEnv Native PoC.app" \
  --output /tmp/flyenv-release-comparison
```

## A7 开发验证

使用 `python3 scripts/check-wire.py --self-test` 比对生产 Serde 样本、模块专属操作和生成的 TypeScript。更新契约使用 --write。用 `python3 scripts/check-architecture.py --runtime` 比对 Rust 实际注册表，--self-test 运行第三模块与反向依赖负例。Node 24 运行 `node --experimental-transform-types tests/architecture/scheduling.mjs`。同名 PTY 的原生测试为 `python3 scripts/verify-redis.py --terminal-target macos --screenshots-dir "$(mktemp -d)"`。CI 运行锁定 Rust、边界及类型检查；本机原生与网络工作流、可选用例和实测限制见 [A7 回归矩阵](architecture/a7/REGRESSION-REPORT.md)。如果 GitHub 发布包的 HTTPS 直连超时，可在测试进程中配置本机已有的 HTTPS_PROXY，保留回环地址的 NO_PROXY 和发布者摘要验证。

## A8 版本查询和缓存排查

| 现象 | 核查入口 |
|---|---|
| 页面列表缺少安装项 | 在模块手动刷新，检查自定义目录、PATH 顺序、文件的真实路径与执行权限，以及对应模块的解析格式。读 application.installed 返回的 state 和 error，ready 空表、stale 历史行与 failed 有不同处理。 |
| 更换二进制后仍显示旧版本 | 比较实际命令文件的规范路径、指纹及模块解析规则。复核查询使用 refresh，并检查嵌套 bin、别名和链接目标。 |
| 同一软件重启后反复执行探测 | 使用同一绝对 FLYENV_POC_HOME 正常退出后再启动。在隔离数据根设置 FLYENV_VERSION_CACHE_METRICS=1，核对命中、执行与保存诊断。检查本根受管缓存目录的实例锁与写权限。schema 不匹配、文件损坏或无有效值会重新探测；保持其他模块配置和数据目录完整。 |
| 刷新变慢或包操作后列表过期 | 对照候选发现的包管理器命令、软件版本命令与获取许可的等待。核对安装发布点、卸载和 Shell 完成后对应的 revision 或显式失效；分别读取包操作与列表刷新的结果。 |

本地聚焦验证使用 `cargo test --locked -p flyenv-application --test installed_lists --test restart_probes --test installed_budget`。默认 workspace 测试和现有 macOS CI 已包括这些用例。restart_probes 在独立进程使用计数程序，installed_budget 检查真实子进程回收。另有一次真实软件比较，可在 Unix 且 PATH 已有 Nginx 与 redis-server 时运行 `python3 scripts/measure-version-discovery.py --revision HEAD --output /tmp/flyenv-a8.jsonl`。该脚本从指定 Git 提交构建，核对外部命令记录；工作树中的未提交改动不在测量中。产品实机数据与范围见 [A8 性能报告](architecture/a8/PERFORMANCE-REPORT.md) 和 [查询契约](architecture/a8/VERSION-DISCOVERY-CONTRACT.md)。

复验双模块原生注册使用 `FLYENV_ARCH_REDIS=1 nsh test tests/architecture/Manifest.test.tsx --target macos`。用相同版本和扫描范围单独比较持久化命中的耗时，可对测量命令增加 `--verify-revision HEAD --cache-control-output /tmp/flyenv-cache-control.jsonl`。

[A8.6 环境与目录缓存验收](architecture/a8/GATE-A8.6.md)记录管理器重探、批次目录变更与超过 256 个候选的重启复现步骤。包管理器位置在应用外发生变化时，查询会复核文件身份；主动重探可调用 application.redetectEnvironment。查看批次枚举次数时启用 FLYENV_VERSION_CACHE_METRICS=1，分别读取 reads、hits 和 walk_skips。

## V1 配置与迁移门禁

运行 `python3 scripts/check-migration.py --self-test` 核实固定原版清单、行为和对应证据。运行 `python3 scripts/verify-workflow.py --common-fields-only --screenshots-dir /tmp/flyenv-v1-conf-images` 检查配置字段的 AppKit 交互、真实文件、重开后模式、恢复默认及同状态中英文窗口。脚本自建临时数据根，离线分支无需下载安装包。独立文件边界测试使用 `cargo test --locked -p flyenv-core --test config_exchange`。

### 验证 Caddy 运行中清空和归档

Caddy 首次打开配置或启动才生成原版模板和副本。新目录没有示例站点，也不预占 8180。需要 HTTP 的用例应在隔离目录显式添加站点。用 Node 24 和相邻的原版 Git 仓库运行 `python3 tests/ui/verify-caddy-actions.py defaults /tmp/caddy-defaults`，脚本从固定提交提取初始化函数，比对两份文件。配置 FLYENV_TEST_CADDY_BINS 后运行 `cargo test --locked -p flyenv-application --test caddy_defaults -- --include-ignored --nocapture`。用 `python3 tests/ui/verify-caddy.py --restore-running --caddy BIN1 BIN2` 核实运行时恢复、保存和释放监听。

准备两套已安装的 Caddy，将规范二进制路径用冒号分隔写入 FLYENV_TEST_CADDY_BINS。运行 `cargo test --locked -p flyenv-application --test caddy_service -- --ignored --skip corrupt_static --nocapture --test-threads=1`，使用临时应用目录和回环监听验证外部编辑、停止覆盖和 gzip 归档。原版 1gb/5/720h 的换算、运行期清空与输出失败见[日志验收](v1/evidence/macos/caddy-journal.md)。

macOS 的 `corrupt_static` 单测和 `tests/ui/verify-caddy-static.py` 需要联网访问官方发布源，各自在临时根内安装和删除 2.11.9。首站测试用 `python3 tests/ui/verify-caddy-first-site.py --caddy CADDY_BIN`，加 `--conflict` 检查占端口后的数据保留。双服务手动启动脚本预置只读项目，避免触发新增首站策略。原生导入、另存和覆盖确认需要已解锁的交互桌面。见 [Caddy 测试入口及适用条件](v1/evidence/macos/caddy-delta.md)。

### 验证 FrankenPHP 内置 PHP 与 Caddy 共存

准备两版可执行文件，使用独立的 FLYENV_POC_HOME。运行 `cargo test --locked -p flyenv-application --test franken_catalog` 及 `python3 -B tests/ui/verify-franken-native.py --frankenphp /path/to/first/frankenphp /path/to/second/frankenphp --mode service --screenshots-dir OUTPUT`。按需单独使用 narrow、group、tray、restart、default、static 或 download。download 会访问真实目录和发布文件，安装与删除只在临时根。原生面板需要已解锁且具备辅助功能权限的会话。两套 Caddy、FrankenPHP、FPM 和证书的环境变量、其他定向命令及限制见[验收记录](v1/evidence/macos/frankenphp-native.md)。

### 验证搜索引擎

正式 macOS 窗口沿用原版用户目录和 RunPath，参见[桌面目录核验](v1/evidence/macos/plugin-desktop.md)。不要在给用户预览已有安装时保留测试用的 `FLYENV_POC_HOME`、`FLYENV_DATA_ROOT` 或 `PORTABLE_EXECUTABLE_DIR`。正常退出持有浏览器存储的原版后再打开新版。开发二进制重签可能触发新的系统授权，由用户决定，不能通过复制凭据或修改插件状态绕开。

配置文件一律复用 `Configuration` 的右侧查找、刷新组。自定义工具栏要接收并放置传入的 `fileTools`。日志通过 `LogView` 统一呈现，保留各自的跟随、清空和错误重试策略。主页面工具组避开右侧浮钮，项目文件一类外层自带抽屉的页面传入 `inSheet` 保留原边距。服务页网页入口用 `PanelButton`，已有 `IconButton` 的等效规格为 `size={20}` 和 32×32 的居中按钮。入口的运行条件、提示、忙态及打开地址仍由模块决定。复验参见[文件工具和面板的窗口检查](v1/evidence/macos/file-tools-and-panels.md)。

旧索引回归用 `python3 -B tests/ui/verify-typesense-legacy.py --server "$TYPESENSE_30_2" "$TYPESENSE_29_1" --screenshots-dir "$(mktemp -d)"`，两个二进制分别位于名为 `30.2` 和 `29.1` 的目录下。脚本以独立 HOME 建库和切换版本。OpenSearch 失败可用 `python3 -B tests/ui/verify-opensearch-plugin.py --startup-error` 重放。服务表轮询和保存重启分支用 `node --experimental-transform-types tests/ui/verify-version-preference-selection.mjs` 复核。运行条件与边界见[搜索引擎启动复测](v1/evidence/macos/search-startup.md)。

[搜索引擎验收](v1/evidence/macos/search-engines/README.md)列出四个内置模块、可选 OpenSearch 插件的原版复拍、真实包、进程、配置、MCP、系统面板及托盘测试。先用隔离数据根运行 `cargo test --locked -p flyenv-application --test search_engines`。真实安装测试还需要官方发行文件，在线目录用例访问原版版本接口。运行生产窗口时按手册使用临时 HOME，前台托盘与文件面板分开运行。

`managedServicePages` 只组合单一运行实例的公共表格和任务。具体发行地址、解包策略、配置模板和服务参数分别由各模块提供。四个 Static 提供方按版本追踪独立任务，离开页面后保持，单行取消不终止其他行。旧单任务接口保留。服务重扫调用 localReleases 复核已载入的版本和已装状态，只读取本地文件，不拉取远端目录。独立下载提供方的目录请求与本地快照分开加锁，MCP 查版本时不会用网络等待阻塞本地行状态更新。macOS 正式桌面优先识别原有 app、server/cache 及对应的 server 子目录，已有 Rust 私有配置和索引继续保留。不要用用户正在运行的安装做卸载、索引恢复或 TLS 签发测试。

### 验证 Typesense 本地索引

将两套已有程序的绝对路径写入 FLYENV_TEST_TYPESENSE_BINS（Unix 用冒号分隔），运行 `cargo test --locked -p flyenv-application --test typesense_service -- --include-ignored --nocapture`。原生流程使用 `python3 tests/ui/verify-typesense.py --server /path/to/first/typesense-server /path/to/second/typesense-server`。两版都使用临时数据根、独立索引和随机回环端口。[范围与实测](v1/evidence/macos/typesense-service.md)

### 验证 MinIO 私有对象存储

使用两个本机已有的 MinIO 发行版。macOS 上运行 `python3 tests/parity/verify-minio-service.py --server /path/to/first/minio /path/to/second/minio`。它在临时稀疏卷上执行 Rust 正式 bridge 的 SigV4、对象持久化和回滚用例。正常窗口使用 `python3 tests/ui/verify-minio.py --server /path/to/first/minio /path/to/second/minio`。两项均新建私有根及合成凭据，结束后卸载临时卷。[范围与实测](v1/evidence/macos/minio-service.md)

### 验证 Mailpit 本地收件

Mailpit 集成验收从仓库根运行 `python3 scripts/check-migration.py --target module.mailpit --self-test`。实窗用 `python3 -B tests/ui/verify-mailpit-delta.py handoff "$OUT" --bin "$BIN2"`，BIN2 为 1.31.2 的可执行文件，OUT 使用仓库外临时目录。新模板默认监听全部接口，驱动在启动前改用回环高端口。相对路径基于模块数据目录，外部文件不随版本卸载。FlyEnv 负责选项交接，第三方软件的业务逻辑及模板本身不属于验收范围。参见[证据与分项命令](v1/evidence/macos/mailpit-delta/README.md)及[旧版双引擎测试](v1/evidence/macos/mailpit-service.md)。

### macOS 项目目录验证

普通调试使用独立的绝对 FLYENV_POC_HOME，禁止指向默认根或旧版目录。项目目录也用独立临时目录。新增会建立 .flyenv，完整编辑可恢复该文件，手写命令只在已授权的 zsh 中执行。测试 shell 授权使用 `python3 tests/ui/verify-project-shell.py` 和 `cargo test --locked -p flyenv-application --test project_shell`。脚本为原生宿主单独创建临时 HOME 及 ZDOTDIR，验证取消、确认和删除，不要用个人 profile 替代。授权登记和重开回归见[项目环境](v1/evidence/macos/project-environment.md)。

### macOS Composer

PHP 第五标签与站点更多菜单共用新建项目。按[目录授权、离线 Composer 和站点交接实测](v1/evidence/macos/php-create.md)准备私有 HOME、真实 PHP-FPM 和校验过的 Composer 2.8.7。测试不联网更新。普通新建站点按安装列表默认选择首个 PHP，静态站点需显式确认。

语言项目共享列表按语言保留筛选，侧栏启停始终使用未过滤的完整登记。用 [列表和启停验证](v1/evidence/macos/language-project-list.md) 的正式入口脚本检查。退出测试要等应用完成回收再离开 live_window，避免把开发宿主 SIGINT 造成的进程退出计入产品结果。

NodeJS、Python 和 Go 新建项目与站点分段共用语言任务。按[三个正式入口、模板目录和离线 Go 实测](v1/evidence/macos/language-create.md)传入程序绝对路径。普通 PTY 回归只运行替身，禁止在用户目录测试脚手架。新建成功后确定打开目录，只有 PHP 支持交接建站。

Node 项目菜单的 package.json 打开后自动查依赖更新。项目、运行时目录能提供 .npmrc 源，隔离数据根不读个人认证。测试用显式回环源，运行 `python3 -B tests/ui/verify-node-updates.py --screenshots-dir "$OUTPUT"`。检查不会安装软件，写入必须勾选并确认，只改当前清单。见[隔离验证和文件边界](v1/evidence/macos/node-package-updates.md)。

NodeJS 第三个标签的 FlyEnv、fnm、nvm 入口见 [Node 版本验证](v1/evidence/macos/node-versions.md)。当前应用只管理自己数据根下 node/nodejs/vX 的安装，读旧版 app/nodejs 时不接管目录。Node 预编译包在线测试要求 nodejs.org 可访问。管理器回归用隔离命令，避免改动个人工具、Homebrew 和 MacPorts。

Node 用户 .npmrc 只在默认应用根按需读取，另设 FLYENV_POC_HOME 时禁用。复现使用 [Node 配置验证](v1/evidence/macos/node-npmrc.md) 的 verify-node-npmrc.py，在一次性 HOME 下走真实默认根，不要用个人配置测试。

给用户查看现有安装时按[正式启动](../README.md#数据与隔离)保留实际的用户配置与 RunPath。仅撤掉由本次调试注入的临时路径。不要把隔离测试窗口交给用户对照日常安装。需要复验旧浏览器数据时先确认旧应用已正常退出，保留占用保护。自动化、安装、启停和写入检查继续使用隔离根。

macOS 搜索引擎和已安装插件的正式首启回归用 `python3 -B tests/ui/verify-existing-search.py --screenshots-dir "$(mktemp -d)"`。需要相邻原版的 OpenSearch 0.1.1 发布包。测试使用临时 HOME 中原版布局的用户配置、插件和版本探针，检查五个模块及第二次打开，禁止触及真实用户钥匙串。身份与目录反例用 `cargo test --locked --offline -p flyenv-application --lib -- plugins::disk::`。实际加载受保护的插件需在用户的正常应用窗口另行核对，禁止从日志或脚本取出凭据。

解压本仓生成的 macOS arm64 归档后，用 `python3 -B tests/ui/verify-existing-search.py --app "$OUT/FlyEnv Native PoC.app"` 验证四个内置模块的默认目录扫描。每次使用独立的旧版临时 HOME，检查应用自己创建的版本缓存。插件注册可能晚于初始页面选择，仍需上面的桌面检查主动进入 OpenSearch。归档复现和测试边界见[本地归档](v1/evidence/macos/search-preview.md#本地归档)。

应用首次加载本地插件时可等待用户完成系统授权。相同安装身份的校验结果在当前宿主内复用。拒绝时不会自动重复询问。用 `node --experimental-transform-types tests/ui/verify-plugin-market-controller.mjs` 和 `node tests/architecture/plugin-replacement.cjs` 复验[启动和市场的并发行为](v1/evidence/macos/plugin-desktop-late.md)。

排查已安装版本漏项时，先确认原版所选 RunPath、应用配置根和 PATH。macOS 下运行 `cargo test --locked --offline -p flyenv-application --test runtime_cache`，再运行 `python3 -B tests/ui/verify-runtime-appdir.py --screenshots-dir "$(mktemp -d)"`。两者均在临时 HOME 下复现默认来源。前者对照 16 个模块及 Maven 的多版本、覆盖根、软链接和缓存，后者从服务页核对 Bun 三版、Node 失败行、全局配置与刷新恢复。见[扫描与配置复测](v1/evidence/macos/language-runtime/app-dir/checks.md)。

PHP 默认进入项目，使用配套的 bin/php 或指定 phpBin。PHP 的侧栏开关控制项目，PHP-FPM 控制池。见[私有 HTTP 项目、快编与重开测试](v1/evidence/macos/php-projects.md)。

PHP 与 PHP-FPM 分开保存本次所选标签，按行共享安装、配置与静态发行。运行[双池、菜单、隐藏和配置复测](v1/evidence/macos/php-entry.md)及[下载和系统包目录复测](v1/evidence/macos/php-versions.md)。使用独立数据根，PHP 私有目录中的 CA/cacert.pem 来自原版公共模板，候选函数列表独立于每行 php.ini。系统包变更测试使用临时管理器，两个实际 FPM 程序仅作为测试输入。

从 PHP 内进入 Composer，安装与别名使用独立表。运行 [Composer 复测命令](v1/evidence/macos/composer.md) 前准备 8.3.32 和 8.4.23 的 PHP 安装根，包含 bin/php 和 sbin/php-fpm。外部 PHAR 为 2.8.7 与 2.7.9。--empty-start 需要系统默认扫描位置没有 Composer，--release 仅用于当前公开目录存在的版本。脚本只在临时根运行命令，Homebrew 行用夹具。升级联验另见 [BU1–8](v1/modules/homebrew-upgrade.md)。

### macOS 扫描目录

[目录复测](v1/evidence/macos/custom-path.md)使用隔离根。打开安装表的目录按钮，每次有效修改都会写入，关窗后重扫。删除只影响登记。重复目录按行处理。不要在产品初始化前向受管目录放入偏好文件。验证真实选择器时，按 verify-packaged-nginx.py 使用专用临时目录。

Homebrew 更新和清理按[分层复测命令](v1/evidence/macos/homebrew-upgrade.md)执行。正常窗口运行 `python3 -B tests/ui/verify-homebrew-upgrade.py --screenshots-dir OUTPUT`。该脚本在私有目录录制命令。真实 Nginx 预览仅读取系统安装，需现有 brew 和 Nginx。精确停服测试将 FLYENV_TEST_PHP_FPM 指向可执行的 php-fpm，测试在临时目录运行独立副本。

语言项目编辑请按[抽屉和运行中修改验证](v1/evidence/macos/language-project-editor.md)在隔离目录运行。版本探测时允许并发读写，停服前再核对登记版本，实际重启时重验可执行文件。校验失败与已提交后的真实运行失败要分别验证磁盘和 PID。

[.NET 双版本工作流](v1/evidence/macos/dotnet.md) 使用两个 Microsoft macOS SDK 执行版本查询和前台进程，DNT4 的实包用例支持预填官方归档，产品按官方 URL 下载。静态目录与运行够用的 SDK 分开核对。

[Gradle 双版本及 SDKMAN](v1/evidence/macos/gradle.md) 需要可用的 JAVA_HOME、两套本机预编译工具和单独的 GRADLE_USER_HOME。应用只执行 --version。verify-gradle-static.py 真实下载并在离线重开时移除临时探测缓存，使用无效 JAVA_HOME 验证失败行的受管卸载。verify-sdkman-gradle.py 使用私有管理器模拟命令。InstallationIssue.source 标识发现来源，失败项只能通过静态目录里的受管身份确认删除。

[SDKMAN 首次安装](v1/evidence/macos/sdkman-bootstrap.md) 用 verify-sdkman-bootstrap.py 和私有 HOME、Homebrew、Bash、发行脚本夹具验证。真实 SDKMAN 安装会使用现有 Homebrew，确认后才进入共享受管终端。

[Zig 项目与两种官方包](v1/evidence/macos/zig.md)使用 verify-zig-projects.py 的 --zig 传入稳定版和开发版可执行文件。verify-zig-static.py 从官方源下载到独立目录，重开时用无监听的临时 HTTPS 代理端口验证缓存目录和卸载。测试不会编译用户代码。

[Erlang 项目和软件目录](v1/evidence/macos/erlang.md)需要两套可执行的 erl，可通过 --erl 传入两个路径。项目脚本只在临时 HOME 启用生产配置与 shell 授权，目录脚本以私有命令测试 PTY。新增模块时同时移除 src/navigation.ts 中的旧占位，check-architecture.py 已检查冲突。

### Tomcat 的站点与发行包

macOS 站点入口在 Site 的 Tomcat Projects。站点清单沿用 hosts/host.json 的修订校验和许可证，自动证书使用私有 CA。测试使用隔离应用根、可丢弃的 Apache 发行目录与 JDK。运行 `JAVA_HOME=$(/usr/libexec/java_home) FLYENV_TEST_TOMCAT="$TOMCAT10" cargo test --locked -p flyenv-application --test tomcat_sites -- --ignored`，再按[实窗记录](v1/evidence/macos/tomcat.md)验收 JSP、回环高端口、SNI、WAR 和 Rewrite。Homebrew 测试默认仅读目录。真实安装前单独核实依赖、交互确认和持久升级授权，测试后逐项核对新增项。勿对已有安装运行卸载测试。

旧版 startup.sh 首选和备注不会转给 catalina.sh。每套安装的外部 CATALINA_BASE 需重新选定，原件保留。用 [导入、登录环境与重开用例](v1/evidence/macos/tomcat-discovery.md) 验证。启动成功要求 JVM 归属和全部回环监听通过，不再发 HEAD 请求。应用内容另用 JSP 验证。停机超时测试 `tests/ui/verify-tomcat-consumers.py --transition` 只暂停临时根和发行目录均已核对的 JVM，务必使用隔离安装。

静态目录跳过无效地址和版本，保留 Apache dlcdn 三段版本。可解压但缺文件的缓存直接报错，手动重试时跳过同一旧文件。截断包的单次自动重下保持原样。[静态包用例](v1/evidence/macos/tomcat-static.md) 中手动重试和真实进度测试需要网络，复制中取消可离线运行。
