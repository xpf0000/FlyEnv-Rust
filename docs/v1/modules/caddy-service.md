# Caddy 普通服务

## NOW · COMPLETE — Caddy macOS V1

2026-12-23，macOS arm64。仅处理 Web Server → Caddy。冻结原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 从 1fc8ff05 开始。7c7c98dd 补来源和监管，18338d5f 修运行行，adb6b1d7 接首站，e857368d 收紧 MacPorts 并补反例，b1fc0488 核宿主 PATH 和默认草稿，9f22e93a 补异目录另存测试。ef97e8eb 在已解锁的桌面补验两个原生面板断言。56b0ec27 对齐默认模板，71ed058d 补验运行时恢复。

- **默认文件** 见[增量实测](../evidence/macos/caddy-delta.md#默认配置增量--56b0ec27-和-71ed058d)。保留私有 CA、管理端隔离、配置修订检查和进程代次保护。原版 ssl 模板按通配 import 位置加载受管站点，已有 ID 文件优先，注释导入即停用。旧 storage 配置沿用隐式加载。路径引用及站点合成仅在运行快照处理。
- **CLOSED** 复用 [站点 HTTP](../evidence/macos/caddy-sites-http.md)、[TLS](../evidence/macos/caddy-sites-tls.md)、[日志](../evidence/macos/caddy-journal.md)和[恢复](../evidence/macos/caddy-recovery.md)未受影响的路径。
- **DELTA** `caddy.consumers` 两项 VERIFIED。`caddy.foreground-service` 22 个断言均通过。Caddy 模块持有服务与配置，系统面板由原生宿主管理。跨桥新增 `caddy.ext.reloadChanged`、`caddy.ext.firstSiteReady`，不修改公共 DTO。
- **NEW** `caddy.static` 收录新静态源与其共用的版本页来源回归，10 项 VERIFIED。合计三个行为 VERIFIED，34 项 PASSED，独立后审和目标严格门禁均已通过。见[行为清单](../migration/caddy-service.json)、[实测与重测触发条件](../evidence/macos/caddy-delta.md)、[独立后审](../reviews/caddy-post.md)。
- **验收结束** [正式报告](../acceptance/module.caddy.json)已归档。十组公共探针与源码匹配，门禁自测 27 项通过。全仓 NSH 类型检查另有 Neo4j 的既有错误，详见证据。本轮未改动该模块。

| 范围 | 当前验收 |
| --- | --- |
| 安装发现 | 在 Web 服务的正式入口中精确探测 `caddy version`，复用版本缓存和自定义目录。Homebrew 与 MacPorts 走共用软件源接口。 |
| 配置 | 共用一份有修订校验的 Caddyfile 及默认副本。启动前由选中引擎运行 `adapt` 和 `validate`。运行文件与证书存储由应用数据目录拥有。首次进入配置或启动时仅在主文件缺失时生成两份原版内容。已有主文件即使为空也保留，不补缺失的副本。空模板不监听端口。恢复从磁盘读取副本，显式保存才写主文件。 |
| 监管 | 进程以前台模式受监管。通过真实 HTTP 及当前运行代次的标识判断就绪。候选的新端口被外部程序使用时保留原运行服务。从另一行启动、退出回收及启动组沿用公共操作。 |
| 日志 | 按原版路径读取和清理应用私有的 `caddy.log`。正常窗口的搜索能定位实际请求。启动诊断保留真正引擎的错误。 |
| 差异 | 沿用受管目录、回环高端口、私有 CA 和按 ID 生成站点配置。原版 --watch 改为连续两次读到相同外改内容才尝试安全换代，应用保存仍由 800 ms 合并重启处理。首站仅在 macOS、模块可见、有明确非特权监听、完整列表只有该站且没有活跃 Web 引擎时尝试启动。失败保留已保存站点。 |
| 限制 | Homebrew 和 MacPorts 写操作仅用隔离替身，不修改系统安装、PATH 或信任。未测其他平台、系统低端口及任意旧自定义模板。 |

[原版前审](../reviews/caddy-service-pre.md) · [运行证据](../evidence/macos/caddy-service.md)

## module.caddy 单目标增量

起点 1fc8ff05a1af8b2cc278f03b16012f1bffe30873，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。[独立前审](../reviews/caddy-pre.md)。复用既有站点、日志和故障恢复的独立结果。DELTA 为安装行、首选与状态、菜单、包管理、日志清空、配置变动和直接消费者。NEW 为 macOS Static。

版本页沿用 StaticController，Rust Caddy 实例持有 Packages 和下载 revision。选中版本绑定 macOS 架构、发布标签、摘要与 tar.gz，临时树验证后才发布，离页保留，退出取消并等待回收。失败不发布，发布后刷新失败只重扫。按原确认快照和 operation 锁卸载，仅停止匹配的进程，不删共享配置和日志。服务继续由 OwnedService 持有代次，退出或显式停止释放进程和日志工作线程。
