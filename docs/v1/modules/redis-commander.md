# Redis Commander

受管面板沿用固定原版 `c39c72d` 的 Redis/RedisCommander.ts、RedisCommanderRequest.ts、RedisCommanderPanel.ts 与 Redis 服务的伴随进程停止顺序。依赖安装、服务和文件均由后端拥有。源行为、历史失败以及原版实机结果见[独立前审](../reviews/redis-commander-pre.md)。

| 入口 | 验收条件 |
| --- | --- |
| 解析运行环境 | 已有正式 Redis 的实际运行快照。Node 模块用当前偏好的 dirs 强制扫描并确认显式选中的 bin。必须区分运行中 Redis 和后续切换的选项，并保留同版本但不同路径的 Node。 |
| 首次与再次打开 | 所选 Node 相邻的 npm 仅在私有根安装实际 redis-commander 并验证包入口。安装失败、缺少 npm 或中断可重试。已安装入口可离线使用。包清单保留已有依赖，用户 npm 配置、缓存和全局安装独立。 |
| 服务与 SSO | 面板监听 127.0.0.1:8081–8100。用实际监听进程和认证 HTTP 确认就绪。每次打开获得独立的 60 秒 SSO，实际 HTTP 重定向通过。凭据、Redis 密码和令牌不得进入参数、公开日志和持久化 UI。 |
| 并发及退出 | 并发打开共用安装和进程，停止作废未完成的打开。单独停止面板后 Redis 仍响应；停止或重启 Redis、正常退出均先收回已拥有的面板。遇陈旧存活 PID 保留原进程及标记并报告。 |
| UI 与日志 | 正常注册入口使用 redis.ext.commanderOpen、commanderStatus、commanderStop。仅 open 返回短效 URL。Log 按 stdout/stderr 两个固定 kind 读取、清空、显示原文件，沿用文件身份和增量游标。真实浏览器打开和平台窗口由 UI 包单验。 |

首次实现面向 macOS 实机。Windows、Linux 的监听 PID、私有 npm 与出退流程需要本平台的实证。
