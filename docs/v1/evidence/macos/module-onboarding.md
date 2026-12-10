# 首次使用的技术栈选择

macOS arm64，Darwin 24.0.0，2026-12-11。原版基准为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 `src/render/components/ModuleOnboarding/{index.vue,presets.ts,persistence.ts,startupGate.ts}` 与英文/中文 setup 词典。NSH 使用原版七个彩色 SVG 和已有 Rust 图标。版本 1 和每个可见性键由 Rust 在同一事务中保存。独立正常窗口由 `nsh run --background` 启动，`nsh test --attach` 只驱动该临时进程。

| 原版状态 | 实际产品断言 |
| --- | --- |
| 默认的 PHP，多选八项，勾选基础模块后给出当前系统的计数 | [1200×800 英文浅色](onboarding-wide.png)。仅 PHP 被按下，显示 11 项。去掉 PHP 剩 startup-group、hosts、tools 三项，选 Node.js 后为 9 项。原版每组的支持模块、多个预设并集和全部可见还在 Mac/Linux/Windows 注册表上逐项断言。 |
| 弹窗宽 780、高 600、最高 75% 窗高；正文可滚动，三个操作置底 | [860×640 中文深色](onboarding-narrow.png)。卡片按窗口宽度重新排版。按 Escape 和点对话框外均保留选择，关闭未完成窗口后开新进程仍需选择。 |
| 应用并开始使用 | 锁住临时根真实 module-visibility.lock，保存显示错误、按钮恢复、Node.js 保持按下。磁盘版本仍为 0，也没有创建 Nginx 数据目录。释放锁后以同一选择重试，版本变成 1；磁盘只启用 Node.js 的集合加三个基础项。此后才打开 Nginx，下一进程直接进入主界面。 |
| 自定义模块；显示全部；旧安装接续 | 中文深色窗口点自定义，进入 Settings→Module；原有隐藏 Nginx 和未知插件键保持原值，Nginx 根未创建。单独全新根点显示全部，本平台条目全部启用。只有旧 settings.json 的根跳过引导，旧文件逐字节不变。 |
| 请求尚未确认时不创建业务，不启动后台观察 | 新根的原生对话框中无侧栏、无终端入口和 Nginx 目录。独立调度断言延迟真实接口形状的回调，确认前初始化、sessions.activate、needsObservation 均 0 次，成功后各 1 次。 |

**实际执行。** 所有运行使用独立临时根。下表中的非首启业务验收显式提供完成版本 1；ShellNavigation 与 EditorCommands 在新根点击“显示全部模块”。

| 命令 | 退出码及结果 |
| --- | --- |
| `python3 tests/ui/verify-onboarding.py --screenshots-dir /tmp/flyenv-onboarding-delivery` | 0。六次正常 AppKit 窗口启动及系统文件锁验证，两个窗口截图以 @2x 保存。 |
| `node --experimental-transform-types tests/architecture/scheduling.mjs` | 0。八个原版预设、当前平台成员、基础集合、多选并集、失败重试与迟到窗口、首次激活及已有运行服务观察。 |
| `nsh test tests/ui/ShellNavigation.test.tsx --target macos` / `nsh test tests/ui/EditorCommands.test.tsx --target macos` | 各 0，2/2 与 1/1。 |
| `python3 scripts/verify-redis.py --screenshots-dir /tmp/flyenv-onboard-redis-images` | 0。真实 RESP 64882、HTTP 64908、Redis 配置超时 23 秒，两个端口关闭，真实终端验证通过。 |
| `python3 tests/ui/verify-config-restart.py` | 0。Nginx 的响应内容随新配置生效且 PID 84542→84571；Redis 用 CONFIG GET 验证 31→42 且 PID 84689→84696。 |
| `python3 tests/ui/verify-package-sources.py --screenshots-dir /tmp/flyenv-onboard-source-images` | 0。Nginx、Redis 的 Homebrew 和 MacPorts 四个真实行命令与独立系统剪贴板一致，Redis 全新业务数据仍先进入 Version，显式选择跨进程保留。 |
| `cargo check --locked -p flyenv-native`、`nsh check`、`python3 scripts/check-architecture.py --self-test` | 各 0。 |

独立复核发现，首读文件损坏后临时进入 Settings，修复成版本 0 后点“应用”仍停留在 Settings。修订前正常 AppKit 的 `nginx-tabs` 等待 5 秒超时。修订后运行 `python3 tests/ui/verify-onboarding.py --screenshots-dir /tmp/flyenv-onboard-repair-final`，退出 0。九次独立正常窗口覆盖原有六次及三个修复分支。Apply 和 Show all 分别回到 Nginx，自定义进入 Settings→Module；三个临时根都写为版本 1。读失败时保留损坏文件，修复后完成引导前均未创建 Nginx 目录。另复跑 `nsh check`、架构 self-test 与调度测试，退出均为 0。最终宽窄图均使用顶部 15% 窗高、780px 弹窗及 16px 横向留白，原版图见[原版宽窗](original/original-onboarding-wide.png)和[原版窄窗](original/original-onboarding-narrow.png)。

Win/Linux 的平台选择是注册表断言；本次窗口、持久化和服务复验运行在 macOS。多窗口写事务及旧客户端差异另由 Rust 公共路由测试覆盖。
