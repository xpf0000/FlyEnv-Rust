# A8 验证记录

macOS 15.0.1 arm64，Apple M1，rustup stable 1.100.1，Node 24.14.0，Native Shell 0.8.1。测试使用独立 FLYENV_POC_HOME；HTTP、RESP、PID、日志、配置和终端沿用 A7 的隔离脚本。真实下载使用本机已有 HTTPS 代理，回环访问直连。

| 范围 | 实际结果与复跑入口 |
|---|---|
| Cargo | fmt、workspace locked check、all-targets Clippy -D warnings、workspace locked test 均返回 0。[命令、耗时和退出码](evidence/A8.5/commands.tsv) |
| 架构、协议、调度 | runtime 及 self-test 通过；wire 校验了 19 个 DTO/枚举和 2 个模块方法，拒绝八项故意破坏。64 个模块只激活一个，服务隐藏与空闲清理仍通过。[wire](evidence/A8.5/python3-scripts-check-wire.py---self-test.log) |
| 列表刷新竞态 | 集成复核时补测“第二次刷新尚未结束又发生变化”。旧版 TS controller 只扫描两次，新的第三次扫描验证通过。Redis Shell 退出和全局失效均接入 refreshAfterChange。节点测试保留同时请求合并与旧 owner 失效断言。[回归失败](evidence/A8.5/node---experimental-transform-types-tests-architecture-scheduling.mjs-run2.log) · [修复复跑](evidence/A8.5/node---experimental-transform-types-tests-architecture-scheduling.mjs-run3.log) |
| 真实 Nginx | 7 个 workflow 用例通过，含取消并重试真实发行包、摘要、安装/卸载、配置、HTTP、日志、端口冲突和异常退出。操作只针对临时前缀。[原始日志](evidence/A8.5/cargo-test--p-flyenv-application---locked---test-workflow------include-ignored---nocapture---test-th.log) |
| 真实 Redis 与 PTY | Redis 本地实例的重启、占用端口和配置边界通过，终端真实 brew 查询、会话和回收通过。[Redis](evidence/A8.5/cargo-test--p-flyenv-redis---locked------include-ignored---nocapture---test-threads-1.log) · [PTY](evidence/A8.5/cargo-test--p-flyenv-terminal---locked------include-ignored---nocapture.log) |
| 探测与预算 | 两模块生产路由、缓存跨进程命中/失效、受控数据根、真实短命令与回收均通过。[缓存](GATE-A8.3.md) · [预算与撤销](GATE-A8.4.md) |
| ohmyrust | doctor、audit、deps 返回 0。gate --strict 返回 2，静态审计定位到 NSH 生成 runner 的 42 项 ALLOW_WITHOUT_REASON，与 A7 数量一致。fmt、Clippy、test、deny、machete 子门均通过。[strict 全部结果](evidence/A8.5/ohmyrust-gate---cwd-.---strict---json.log) |
| 托管 CI 和其他平台 | 扩充现有 architecture.yml，运行本地等价检查。本轮只提交本地分支。Windows/Linux 没有在对应系统编译或运行，macOS 上仅安装了 aarch64-apple-darwin Rust target。 |

## AppKit

A8.3 与 A8.4 均生成原生 Release .app。第一次运行 verify-workflow.py 时，开发宿主在编译 xml5ever / nsh-core 时遇到 ENOSPC，测试窗口尚未启动。结束并行的 Release 链接后重新使用共享 Cargo 目录运行。首窗和第一条可选择安装项通过独立 Release 启动测量。[性能报告](PERFORMANCE-REPORT.md)

复跑 verify-workflow 两次正常打开应用。第一次从空数据根真实下载安装，检查 HTTP 200 正文、访问日志、配置和偏好。第二次同根启动，打开该包的安装详情，确认来源，保存中文界面的备注后手动刷新，核对保存的选中程序及其备注键，确认暗色主题与中文设置。[完整日志](evidence/A8.5/python3-scripts-verify-workflow.py---screenshots-dir-SCREENSHOTS-run2.log) · [重新打开后的界面](evidence/A8.5/poc-relaunch-zh.jpg)

聚焦缓存测试六项通过。保存期间另一线程提交的新规则在后续两个独立进程均命中，计数文件未创建；持续运行的缓存 owner 在 2 秒防抖后也会写入磁盘。[保存、重启和并发复跑](evidence/A8.5/cargo-test--p-flyenv-platform---locked-version_cache-tests-run2.log)

Redis opt-in 的 AppKit 实测取得 RESP PONG 与运行中配置值，验证同时运行的 Nginx HTTP 200、停止 Nginx 后 Redis 继续工作、两个日志与退出后的端口关闭。独立的 AppKit 终端脚本验证同键模块 PTY 与全局 PTY 的输出、退出回调隔离。[双服务日志](evidence/A8.5/python3-scripts-verify-redis.py---screenshots-dir-SCREENSHOTS.log) · [三终端日志](evidence/A8.5/python3-scripts-verify-redis.py---terminal-target-macos---screenshots-dir-SCREENSHOTS.log)

Gate 0、8 个架构测试文件、4 个 UI 测试文件和独立原生 Terminal 测试共 15 个用例最终通过。初次把 tests/architecture 和 tests/ui 目录交给 nsh test，CLI 寻找 App.tsx，退出 1。改为逐一传入 .test.tsx。ManifestProbe 同时比对两模块，在默认注册下正确报模块数不符，设置 FLYENV_ARCH_REDIS=1 后通过。[Manifest 两模块复跑](evidence/A8.5/env-FLYENV_ARCH_REDIS-1-nsh-test-tests-architecture-Manifest.test.tsx---target-macos.log) · [所有运行](evidence/A8.5/commands.tsv)
