# 后续开发手册

## 从用户操作找到源码

| 要改的行为 | 从这里进入 | 实际执行或保存的位置 |
|---|---|---|
| 窗口、导航、退出确认 | [App.tsx](../App.tsx)、[FlyEnv.tsx](../src/FlyEnv.tsx) | [导航注册表](../src/navigation.ts)、[共享控件](../src/ui.tsx) |
| 列表中的版本、当前服务、侧栏开关 | [NginxService.tsx](../src/NginxService.tsx)、[共享状态与动作](../src/store.ts) | [版本扫描](../crates/nginx/src/scan.rs)、[进程控制](../crates/nginx/src/service.rs) |
| 版本目录、下载进度、取消、卸载 | [Versions.tsx](../src/Versions.tsx) | [下载与安装](../crates/nginx/src/download.rs)、[发布元数据](../crates/nginx/src/github.rs)、[解包](../crates/nginx/src/archive.rs) |
| 编辑器、配置检查、实时日志 | [Files.tsx](../src/Files.tsx) | [文件与游标](../crates/nginx/src/files.rs)、[初始配置](../crates/nginx/src/nginx.conf)、[原生高亮](../ext/flyenv-native/src/highlight.rs)。配置检查调用所选 Nginx 的 `-t` |
| Homebrew、终端输入、隐藏后恢复 | [Terminal.tsx](../src/Terminal.tsx) | [会话注册表](../crates/terminal/src/lib.rs)、[命令参数](../crates/terminal/src/command.rs)、[PTY 生命周期](../crates/terminal/src/session.rs)、[输出缓冲](../crates/terminal/src/output.rs) |
| 外观、语言和版本偏好 | [主题](../src/theme.json)、[词典](../src/i18n.ts)、[外观状态](../src/preferences.ts)、[版本偏好](../src/store.ts) | [数据目录、校验与原子写入](../ext/flyenv-native/src/settings.rs) |

## 修改 TSX 与 Rust 之间的调用

以保存配置为例，Editor 先通过 `nginx("configRead")` 得到文本和 `revision`。保存时提交 `{ text, revision }`，TSX 的 `nginx()` 自动加上 `nginx.` 前缀。原生扩展在工作线程分发，Rust 后端核对磁盘修订，再替换文件并返回新修订。另一个程序已写入该文件时返回 `conflict`；UI 应保留用户草稿，让用户决定如何处理。沿这条成功与失败路径可核对各层对同一请求的理解。[TSX 桥和返回类型](../src/bridge.ts) · [原生扩展路由](../ext/flyenv-native/src/lib.rs) · [Nginx 方法分发](../crates/nginx/src/lib.rs)

| 路由族 | 状态和接口约定 |
|---|---|
| `nginx.scan/status/start/stop/restart/check` | 服务页和侧栏共用 store。扫描发现的外部二进制可用于启动；服务前缀、PID、配置和日志归 PoC 所有。控制服务使用本实例持有的进程，异常后通过 status 重新读取状态。 |
| `nginx.catalog/download/downloadStatus/cancel/uninstall` | catalog 建立可下载版本；download 接收版本号。进度总量未知时 percent 可为空。视图通过 watchDownload 接收快照，卸载视图时解除订阅。取消任务与关闭页面是两种操作。卸载传 `confirmed: true`。 |
| `nginx.configRead/configSave/logs/logClear` | configSave 使用上次读取的 revision。日志按 access 或 error 区分；下一次读取传回后端给出的 cursor，遇到 reset 时替换显示内容。保留单次有界读取和目录归属校验。 |
| `terminal.open/read/write/resize/close/closeAll` | key 用于恢复会话，后续读写用返回的 id，read 用 after 继续读取。面板隐藏可恢复同一 Shell；用户结束会话时 close，退出应用时回收会话。Homebrew 安装和卸载需要明确确认。 |
| `settings.get/save`、`nginxPreferences.get/save` | 前者存语言、主题、强调色，后者存扫描目录、备注、所选二进制。TSX 按顺序提交偏好变更，Rust 在独立数据根原子写入。 |

添加操作时沿已有路由同步调整调用者、TSX 类型、原生分发和领域 crate。对外返回 JSON，错误由桥包装为带 code 和 message 的 BackendError。新增用户可见错误时，在 store 和词典中补上双语提示，保留程序的原始诊断。持续回调使用调用上下文 `CallCx.start`，已有 watchDownload 展示了如何在页面卸载时停止回调。[桥接实机修复记录](GATE-0.md)

## 按改动选择验证

在仓库根运行以下命令。macOS 原生测试需要图形登录会话；运行桌面用例前可执行 `export FLYENV_POC_HOME="$(mktemp -d)"`。每个并行应用实例使用独立目录，重启持久化测试则复用同一目录。完整 E2E 脚本自行创建目录和临时回环端口。

| 变更范围 | 可复现命令 | 前提与观察点 |
|---|---|---|
| Rust 业务或扩展 | `cargo fmt --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked` | 默认集会跳过依赖真实环境的用例，留意 ignored 数。 |
| Nginx 服务与下载 | `cargo test -p flyenv-nginx --locked --test workflow -- --include-ignored --nocapture` | 完整运行需本机已有可扫描到的 Nginx、版本接口与包源可达。验证临时前缀内的实际监听、HTTP、日志、取消与回收。 |
| Shell 与 PTY | `cargo test -p flyenv-terminal --locked -- --include-ignored --nocapture`、`nsh test crates/terminal/tests/terminal.test.tsx --target macos` | 已实测 macOS，Homebrew 用例需 brew；验证退出码、Ctrl+C 与会话恢复。 |
| NSH 控件、桥或 Editor | `nsh check`、`nsh test tests/Gate0.test.tsx --target macos`、`nsh test tests/ui/EditorCommands.test.tsx --target macos` | 检查实际宿主挂载与原生输入。编辑器支持的快捷键随平台变化。 |
| 外观与语言 | `nsh test tests/ui/Appearance.test.tsx --target macos` | 检查共享控件和翻译；磁盘偏好及跨进程恢复由下一行覆盖。 |
| 跨层工作流 | `python3 scripts/verify-workflow.py` | macOS、网络、Homebrew。验证真实下载、保存后的磁盘内容、HTTP 200 和正文、access.log、只读 brew 命令、重启后偏好；会更新工作树中的部分截图。 |

若严格质量门报错，先定位文件。已知 NSH 0.8.1 生成的 runner 含无 reason 的 allow 属性；历史工作树检查与干净检出结果分别保存在 Gate 6。此次修改的结果以实际命令输出为准。需要重建时可复用同一绝对路径的 CARGO_TARGET_DIR，统一设置后再调用 cargo 和 nsh，减少重复编译。[质量门对照](GATE-6.md) · [打包命令](../README.md)

## 下一项任务从哪里开始

以下是选型仍需补齐的证据，可按用户当次目标独立开展。

| 方向 | 起点 | 可以验收的结果 |
|---|---|---|
| Windows 或 Linux 原生支持 | [平台矩阵](PLATFORM-COMPATIBILITY.md)，从 service.rs 和 PTY 开始 | 在对应平台编译并启动原生窗口，记录启停、宿主异常退出、无关进程存活、终端中断和文件替换的实际结果。现有 AppKit 脚本固定 macOS，移植时需更换宿主和平台特有断言。 |
| 下一项服务模块 | [原版行为对照](FEATURE-MAPPING.md)、[源码分析](SOURCE-ANALYSIS.md) | 先选一个用户操作，沿原版入口找到真实系统效果。复用已有桥、公共控件和终端，在独立目录验证成功与失败路径，再连接导航。 |
| 第三方插件 | [签名实验及宿主缺口](PLUGIN-FEASIBILITY.md) | 已有签名包正反验签；接续验证受限能力调用、装卸、撤销和后台任务回收。现有 flyenv-native 桥仅供受信任的内置页面调用。 |
| 桌面交互和系统安装 | [终端实机范围](TERMINAL-FEASIBILITY.md)、[配置与日志](GATE-4.md) | 已有中文输入与拖选记录。系统剪贴板往返、候选窗位置、带密码交互各自需要独立证据。实际 Homebrew 安装与卸载应在允许变更的账户中验收。 |
