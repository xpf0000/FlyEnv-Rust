# A8.3 跨重启的版本探测缓存

在 A8.2 上启动两个独立测试进程，再查相同两个文件，两种命令计数都由 1 变为 2，验收断言失败。接入新版缓存后，同一断言通过。实机另走 AppContext 生产查询入口，正常退出后用同根启动新进程。五轮的真实 Homebrew Nginx 与 Redis 每轮首次共执行两条版本命令，再次启动共执行零条；每次强制刷新仍枚举安装来源。A8.3 的目录查询较 A7 耗时更长，实测值及后续对照见[性能报告](PERFORMANCE-REPORT.md)。

平台层的 VersionCache 取代了进程全局探测表。一份受管数据根、一份内存状态和一条有排他租约的落盘通道；指纹、解析规则、有效值、失败重试、保存代次与退出确认见[查询契约](VERSION-DISCOVERY-CONTRACT.md)。工作区测试覆盖重启、改变解析规则、同大小和 mtime 的替换、损坏/schema/值校验、写入失败后重试、保存中产生新修订、并发探测与结构化返回值。测试用两个独立进程打开真实 provider，并以可计数的程序验证真实命令调用。选择校验会重新识别待操作的程序；启停命令、监督器和停止策略沿用原实现。

[命令和实际退出码](evidence/A8.3/commands.tsv) · [真实两模块对照](evidence/A8.3/performance.jsonl) · [跨进程失效、降级与异常退出](evidence/A8.3/invalidations.jsonl)

一次生成 runner 的全平台离线 Cargo metadata 读取因本机没有 Linux 的 cairo-rs 包而退出 101。两份锁文件均由 Cargo 更新，macOS 定向 metadata 及 workspace 锁定测试通过。Windows 文件身份代码尚待 Windows 构建和实机边界测试。
