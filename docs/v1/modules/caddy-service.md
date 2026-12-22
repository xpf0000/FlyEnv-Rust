# Caddy 普通服务

| 范围 | 当前验收 |
| --- | --- |
| 安装发现 | 在 Web 服务的正式入口中精确探测 `caddy version`，复用版本缓存和自定义目录。Homebrew 与 MacPorts 走共用软件源接口。 |
| 配置 | 共用一份有修订校验的 Caddyfile 及默认副本。启动前由选中引擎运行 `adapt` 和 `validate`。运行文件与证书存储由应用数据目录拥有。首段普通服务使用回环 HTTP，默认不安装系统证书。 |
| 监管 | 进程以前台模式受监管。通过真实 HTTP 及当前运行代次的标识判断就绪。候选的新端口被外部程序使用时保留原运行服务。从另一行启动、退出回收及启动组沿用公共操作。 |
| 日志 | 按原版路径读取和清理应用私有的 `caddy.log`。正常窗口的搜索能定位实际请求。启动诊断保留真正引擎的错误。 |
| 待验 | Caddy 站点登记、自动 HTTPS 与站点证书、反向代理和 PHP 模板、原版文件监视模式、静态包、真实系统软件包操作及跨平台。 |

[原版前审](../reviews/caddy-service-pre.md) · [运行证据](../evidence/macos/caddy-service.md)

## module.caddy 单目标增量

起点 1fc8ff05a1af8b2cc278f03b16012f1bffe30873，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。[独立前审](../reviews/caddy-pre.md)。复用既有站点、日志和故障恢复的独立结果。DELTA 为安装行、首选与状态、菜单、包管理、日志清空、配置变动和直接消费者。NEW 为 macOS Static。冻结前不计目标级通过。

版本页沿用 StaticController，Rust Caddy 实例持有 Packages 和下载 revision。选中版本绑定 macOS 架构、发布标签、摘要与 tar.gz，临时树验证后才发布，离页保留，退出取消并等待回收。失败不发布，发布后刷新失败只重扫。按原确认快照和 operation 锁卸载，仅停止匹配的进程，不删共享配置和日志。服务继续由 OwnedService 持有代次，退出或显式停止释放进程和日志工作线程。
