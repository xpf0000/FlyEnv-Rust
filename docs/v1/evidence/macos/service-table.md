# 已安装版本表首段验证

2026-12-11 macOS arm64，Darwin 24.0.0，Rust 1.100.1，NSH 0.8.1。使用隔离的 `FLYENV_POC_HOME` 和临时目录。Rust、AppKit 入口和实际服务各自验证不同结果。

| 命令 | 结果 |
| --- | --- |
| `python3 tests/ui/verify-service-table.py --screenshots-dir docs/v1/evidence/macos` | 退出 0。将本机真实 nginx 1.27.5 复制到两个不同的临时安装目录，在第三个候选返回不匹配的版本输出。两次启动 `App.tsx`，各 1/1。验证只有两个合法路径可选，失败行有原因且不可启动，选择第二行和给第一行写备注互不串行，第二行 Escape 后磁盘无备注。刷新并重启，第二行保持选中，第一行保留备注。移除扫描根并确认后两行及失败行离开列表，三个文件仍存在。 |
| `nsh test tests/ui/ServiceTable.test.tsx --target macos` | 退出 0，2/2。无 service 的 provider 不显示启停，支持空结果、刷新、目录打开错误与重试，窄窗可打开详情。选目录替身返回取消、错误、有效目录；覆盖替换、写失败重试及移除后取消，核实动作作用于正确的临时列表。 |
| `nsh test tests/architecture/Installed.test.tsx --target macos` | 退出 0，1/1。扫描共享、控制命令互斥、迟到的状态查询、单行错误及独立模块，另覆盖选 B、整轮失败时只读、不能启动 B、恢复后仍选择 B。 |
| `cargo test --locked -p flyenv-application --test service_directories` | 退出 0，1/1。模块仅能解析该次扫描的安装目录，拒绝未知身份、错模块、消失的可执行文件和移出的扫描根。两个相同版本保留不同目录，识别失败可打开其发现目录，但不能执行配置检查。目录选择校验拒绝文件和相对路径。 |
| `cargo test --locked -p flyenv-application --test installed_lists`、`cargo test --locked -p flyenv-module-api`、`python3 scripts/check-wire.py --write --self-test` | 均退出 0。缓存、批量查询及旧扫描入口保留已有语义，失败候选与合法项分离。20 个 DTO/枚举和 2 个模块方法通过协议对照。 |
| `python3 scripts/verify-redis.py --screenshots-dir "$(mktemp -d)"` | 退出 0。独立 harness 通过两张服务表启动 Redis 和 Nginx，真实 RESP PONG、CONFIG GET timeout=23、并发 HTTP 200，停止 Nginx 后 Redis 继续响应，然后核对两个日志与端口关闭。 |
| `nsh check`、`cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`python3 scripts/check-architecture.py` | 均退出 0。 |

[1200×800 正常页面](service-table-wide.png) · [860×640 窄窗](service-table-narrow.png)。两张 PNG 分别为 2400×1600 与 1720×1280 像素。测试器报告锁屏时截图从 AppKit 进程内绘制。安装目录打开与扫描目录选择分别通过实际 NSH `open_path` 与 `OpenDialog::folders` 调用；目录权属由 Rust 实测，UI 取消、确认、失败和重试由选择器替身实测。当前桌面锁定，系统文件面板完成选择和 Finder 可见窗口实测仍待补充。PATH 与 alias 的系统写入、Windows 删除、完整原版备注键及专属 EXT 不在此首段。[桌面权限观测](config-system-panel.md)

提交后的独立临时 Cargo target 从零编译并执行 `cargo test --workspace --locked`，退出 0，合计 87 项通过、6 项按既有环境条件跳过。`ohmyrust doctor`、`audit` 与 `deps` 退出 0；`ohmyrust gate --strict` 退出 2。其测试、fmt、deny、machete 通过，静态审计列出 `.nsh/rust` 自动生成宿主中的 42 条无 reason 的 allow，Clippy 子进程在 120 秒超时。另行运行的严格 workspace Clippy 退出 0。

## 长发行号

用实际形态的 MinIO 发布号补充 AppKit 回归。旧界面文本高度为 60 点，公共表更新后在 1080 点和 540 点窗宽下均低于 24 点。选择行的辅助功能标签保留完整发布号。`nsh test --target macos tests/ui/ServiceTable.test.tsx` 三项均通过，`nsh check` 和架构检查通过。实际 MinIO 正常页面、双版本服务与重启读回另有同轮证据。[MinIO 复验](minio-service.md)

用较长的隔离根复跑正常 Nginx 服务表时，详情里的安装、配置和日志路径使 860×640 点窗口的关闭按钮越界。将详情内容放入有高度上限的滚动区，关闭按钮留在窗口内。相同根目录长度、二份真实 nginx 1.27.5 和同一窄窗口的复测通过。两次打开正常应用均可关闭详情，选择及独立备注跨重开保留，移除扫描目录后测试文件仍在。AppKit 的三个服务表夹具再次通过。

公共表更新后再次执行 `python3 tests/ui/verify-redis-major.py --redis7 REDIS_7_2_1 --redis8 REDIS_8_6_0 --screenshots-dir OUTPUT`，退出 0。正常窗口分别操作 MacPorts Redis 7.2.1 提取出的测试程序和 Homebrew Redis 8.6.0。两版分别留存独立 RDB，与开窗时恢复的精确选择及业务值一起验收。私有监听 61524 和 61543 以及本次 PID 10417 和 10502 均已回收。[Redis 完整用户流程](redis-product.md)

## 系统目录面板取消

2026-12-12，解包运行签名已校验的 macOS arm64 `fd793df`。先用标准流程通过真实 Nginx HTTP 200、日志、配置和选择重开及正常退出。测试脚本随后在同一私有设置中预置一条扫描目录并启动第三次，从原生目录面板的真实 Cancel 按钮连续取消两次。每次重新启用 Add，Save 保持禁用，已有扫描设置逐字一致。脚本退出 0，由夹具回收第三次的受测进程。[先前包签名和工作流](release-preflight-fd793df.md)

同日从签名校验后的 `1044e6e` 复跑。通过原生面板增加夹具目录并发现其 Nginx，再从同一行更换到另一实际目录。核对旧行消失、新行出现、两份可执行文件均保留。应用正常退出并重开后仍显示新目录及其安装行。取消两次和正向两次都在此包退出 0。配置文件的 Finder 选中项已另验，安装行打开目录在 Finder 中的最终位置继续验收。[新包工作流](release-preflight-1044e6e.md) · [配置系统面板](config-system-panel.md)

从签名 `eae1a62` 复跑目录替换后，实际 AppKit 表中返回与新夹具绝对路径和二进制对应的 Open installation directory 按钮，按钮可用且声明 AXPress。后续包内探针未能可靠触发并独立确认 Finder 目标，定位仍为待验。目录面板、日志和配置的已通过流程单独记录。[当前 macOS 预检](release-preflight-eae1a62.md)

同包随后完整复跑通过。先为新扫描目录建立唯一标记并确认 Finder 还未显示它，再对安装表中该可执行文件对应的原生控件发送 AXPress。独立观察器确认实际显示该目录，依据动作前的 Finder 窗口快照只关闭新开的目标窗口。目录替换、重开与两个可执行文件保留也同时通过。应用 PID 45605、Nginx PID 45630、回环端口 53862，退出 0。[当前 macOS 预检](release-preflight-eae1a62.md)

```sh
python3 tests/ui/verify-packaged-nginx.py --app UNPACKED_APP --nginx NGINX_BIN --check-folder-cancel --check-scan-folders
```
