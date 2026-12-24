# NOW · FrankenPHP macOS arm64 · PARTIAL

仅 module.frankenphp。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 7315700bef3dc359b74c63fcaa6499346855b4d7，最后产品代码 9c0602a59598be6a9a5379800a9f73bce4151304。其后的驱动、证据及审查不更改产品。5bb47c5a 续验的 NSH 开发宿主 SHA256 6f7998bb12025b4d79cb5816372367b0469e8a891e5d0f9c733cdf257b9cfb33，逐次构建脚本，拒绝热更新。不涉及其他平台或发行验收。

旧目标专属门禁按用户要求移除，旧测试结果不计入本轮。保留共享消费者的断言。9 项由 /root 负责，CLOSED 0，DELTA 6，NEW 3（catalog、static、brew）。行为 IN_PROGRESS 5，BLOCKED 4，VERIFIED 0。18 个方向断言 PASSED 13、NOT_RUN 0、BLOCKED 5。实测仅限[索引](../evidence/macos/frankenphp-native.md)所列范围，33 项公共条件单独列出。没有签发严格通过索引。

| 工作包和行为（前缀 frankenphp.） | 进度与未决条件 | 定向恢复 |
|---|---|---|
| entry、discovery | 实窗选择、窄窗、菜单及缓存替换通过。分流探测修复、三进程缓存、失败行及 Finder 目录已核对 | 原生图标、焦点链及非标准版本字符仍需对照 |
| catalog、static、brew | 静态真实下载 1.14.2 通过。503 及有效缓存计数已测。授权安装卸载 1.13.6，新增 9 项依赖，实际升级 5 项。卸载后刷新受信任限制，另一个隔离实例已验证恢复。升级与清理仅测隔离预览取消 | 保留 tap 确认与信任保护，查询次数、普通复制失败重下和完整请求计数待核，不重复实包变更 |
| config、logs | [默认副本只读和重进](../evidence/macos/frankenphp-defaults.md)、运行中保存换代、轮转和普通用户拒绝写入已测。另存冲突、跨块文本和过时游标已核对。日志卡片对齐，缺文件、空文件和写入后显示通过。预检顺序和 root 日志保护分支未签结 | 见 files、restart、franken_catalog。需受控特权夹具才能补 root 所属文件分支 |
| foreground-service、sites | 两版真实请求、托盘、组控、MCP、TLS 及反代已测。1.12.2 间歇早退 139。既有 PID、候选校验、监听和 worker 约束保留。Host 补缺、旧字段及模板差异待解 | 见 no-sites.txt 及 default。补上游进程诊断，真正确认根因前不能改线程默认值或放宽检查 |

跨页静态任务归模块 provider，下载取消后不发布。包任务归共享终端会话，结束确认后刷新。服务归 OwnedService，以所选执行文件和代次监管，停止和退出释放。配置保存按修订保护。未申请后台提权，未改系统 PATH、证书或服务。

下一步仅定位 1.12.2 启动崩溃。[续验](../evidence/macos/frankenphp-native.md#调试器对照)已解决 LLDB 启动超时，但四组受控对照均未捕获既往 SIGSEGV。须在能再现故障的隔离环境捕获首次异常线程及原生调用栈，不原样循环或更改默认线程数。

[行为记录](../migration/frankenphp-service.json) · [独立前审](../reviews/frankenphp-service-pre.md) · [独立后审](../reviews/frankenphp-service-post.md) · [实测及命令](../evidence/macos/frankenphp-native.md)
