# Caddy 普通服务

## NOW · module.caddy · BLOCKED

2026-12-23，macOS arm64。仅处理 Web Server → Caddy。冻结原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 从 1fc8ff05 开始。7c7c98dd 补来源和监管，18338d5f 修运行行，adb6b1d7 接首站，e857368d 收紧 MacPorts 并补反例，b1fc0488 核宿主 PATH 和默认草稿，9f22e93a 补异目录另存测试。后续记录提交不改变运行产物。

- **CLOSED** 复用 [站点 HTTP](../evidence/macos/caddy-sites-http.md)、[TLS](../evidence/macos/caddy-sites-tls.md)、[日志](../evidence/macos/caddy-journal.md)和[恢复](../evidence/macos/caddy-recovery.md)未受影响的路径。
- **DELTA** `caddy.consumers` 两项 VERIFIED。`caddy.foreground-service` 实现已接入，22 个断言中 20 个有通过证据，两个 BLOCKED。Caddy 模块持有服务与配置，系统面板由原生宿主管理。跨桥新增 `caddy.ext.reloadChanged`、`caddy.ext.firstSiteReady`，不修改公共 DTO。
- **NEW** `caddy.static` 收录新静态源与其共用的版本页来源回归，10 项 VERIFIED。合计三个行为，两个 VERIFIED，一个 IMPLEMENTED。32 项 PASSED、两项 BLOCKED。未签署完整目标。见[行为清单](../migration/caddy-service.json)、[实测与重测触发条件](../evidence/macos/caddy-delta.md)、[独立后审](../reviews/caddy-post.md)。
- **唯一下一步** 主 Agent 在解锁桌面运行 `python3 tests/ui/verify-caddy-actions.py files /tmp/caddy-panel-recheck`，只恢复 CAD.panels.native 与 CAD.files.collision。上次 AX 只返回两个应用角色，CGSSessionScreenIsLocked=1。完成后按实际结果补审，将[工作底稿](../evidence/macos/caddy-delta/checkpoint.json)转成正式报告，再跑目标严验。全仓 NSH 类型检查另有 Neo4j 既有错误，详见证据。

| 范围 | 当前验收 |
| --- | --- |
| 安装发现 | 在 Web 服务的正式入口中精确探测 `caddy version`，复用版本缓存和自定义目录。Homebrew 与 MacPorts 走共用软件源接口。 |
| 配置 | 共用一份有修订校验的 Caddyfile 及默认副本。启动前由选中引擎运行 `adapt` 和 `validate`。运行文件与证书存储由应用数据目录拥有。首段普通服务使用回环 HTTP，默认不安装系统证书。 |
| 监管 | 进程以前台模式受监管。通过真实 HTTP 及当前运行代次的标识判断就绪。候选的新端口被外部程序使用时保留原运行服务。从另一行启动、退出回收及启动组沿用公共操作。 |
| 日志 | 按原版路径读取和清理应用私有的 `caddy.log`。正常窗口的搜索能定位实际请求。启动诊断保留真正引擎的错误。 |
| 差异 | 沿用受管目录、回环高端口、私有 CA 和按 ID 生成站点配置。原版 --watch 改为连续两次读到相同外改内容才尝试安全换代，应用保存仍由 800 ms 合并重启处理。首站仅在 macOS、模块可见、有明确非特权监听、完整列表只有该站且没有活跃 Web 引擎时尝试启动。失败保留已保存站点。 |
| 限制 | Homebrew 和 MacPorts 写操作仅用隔离替身，不修改系统安装、PATH 或信任。未测其他平台、系统低端口及任意旧自定义模板。 |

[原版前审](../reviews/caddy-service-pre.md) · [运行证据](../evidence/macos/caddy-service.md)

## module.caddy 单目标增量

起点 1fc8ff05a1af8b2cc278f03b16012f1bffe30873，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。[独立前审](../reviews/caddy-pre.md)。复用既有站点、日志和故障恢复的独立结果。DELTA 为安装行、首选与状态、菜单、包管理、日志清空、配置变动和直接消费者。NEW 为 macOS Static。

版本页沿用 StaticController，Rust Caddy 实例持有 Packages 和下载 revision。选中版本绑定 macOS 架构、发布标签、摘要与 tar.gz，临时树验证后才发布，离页保留，退出取消并等待回收。失败不发布，发布后刷新失败只重扫。按原确认快照和 operation 锁卸载，仅停止匹配的进程，不删共享配置和日志。服务继续由 OwnedService 持有代次，退出或显式停止释放进程和日志工作线程。
