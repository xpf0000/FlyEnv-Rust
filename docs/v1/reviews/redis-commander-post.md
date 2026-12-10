# Redis Commander 独立后审

Reviewer visual，行为 `redis.commander`。macOS arm64 已验证私有 npm 安装、同一受管 Redis 的 SSO 和停止、正常窗口按钮，以及浏览器交接的受控回调。原版固定 c39c72d，所核新版包括 ac61115、79838fd、724889c 和检查原生 openUrl 返回 opened 的修订。[原版前审](redis-commander-pre.md) · [生产证据](../evidence/macos/redis-commander.md)

| 独立复核 | 结果 |
| --- | --- |
| 真进程和握手 | 私有带空格的临时根，用 MacPorts Node 22.14.0、其 npm、Redis 8.6.0 和 redis-commander 1.0.0。两次并发打开共用同一安装和监督进程，各自签发独立 URL，两次真实 HTTP SSO 均返回 303。Redis CLIENT LIST 可见 Commander。另验在途 npm 取消、同步 Node 发现、独立停面板不改 Redis PID、数据库退出级联关闭、凭据轮换，以及 shutdown 时回收。凭据文件为 0600；真实进程参数及 stdout/stderr 未见测试口令、密钥或 token。 |
| 修订与回归 | 首审反映两处问题：新 node_modules 已发布后末尾写 manifest 失败，会丢弃原目录；等待并发 open 的调用者在签发前未复核其 Node 绑定。724889c 让发布失败恢复先前目录，恢复异常保留可诊断的备份；每条签发路径调用会话 NodeBinding 的确认。独立运行 `cargo test --locked -p flyenv-redis --lib` 7/7，含 manifest 发布拒绝、原文件和旧树保留。修订后重跑 `cargo test --locked -p flyenv-application --test redis_commander -- --ignored --test-threads=1` 2/2，9.52 秒。 |
| 正常 AppKit 与失败交接 | 独立执行 `python3 tests/ui/verify-redis-commander.py --redis /opt/homebrew/bin/redis-server`。私有根启动实际 Redis，协议 PONG；仅运行中出现面板按钮，缺少已选 Node 时显示相应错误，按钮恢复，停止 Redis 后按钮消失。另运行 `nsh test tests/ui/RedisCommander.test.tsx --target macos` 1/1，覆盖冷装通知、重复点击、无效地址、浏览器拒绝后的重试和关闭控制器后的迟到结果。[正常窗口](../evidence/macos/redis-commander-selection.png) |

HTTP 的单点登录已在真实服务上执行。系统默认浏览器的成功跳转未实测；正常页面的成功交接在受控浏览器接口中验证。冷安装使用本次独立 npm 缓存，未使用全局安装。Windows、Linux、磁盘硬件故障中回滚也失败及真实 OS 拒绝终止均未实测。
