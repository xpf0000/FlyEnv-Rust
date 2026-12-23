# module.nginx · macOS arm64

IN_PROGRESS。仅 Nginx 及直接消费者。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 def1b833c7ae00cd2cd6a108125ec22c2a5e0468，四处既有改动指纹见[前审](../reviews/module.nginx-pre.md)。代码至 a271d5ede91d88feca35353e45b024a651a87322。尚无冻结包。隔离根与非特权回环端口，未改系统包和全局 PATH。

[服务](../migration/module.nginx/service.json) · [版本](../migration/module.nginx/versions.json) · [文件](../migration/module.nginx/files.json) · [配置](../migration/module.nginx/config.json) · [实测及复测原因](../evidence/macos/module.nginx.md) · [后审](../reviews/module.nginx-post.md) · [静态表消费审查](../reviews/version-static-post.md)

本体 CLOSED 0，DELTA 25 中 14 VERIFIED，NEW 12 中 8 VERIFIED。共 22/37，47 PASSED，27 NOT_RUN。另补签 version.static-table 两向断言。当前用户不可写的 root 日志按[用户决定](../approvals/module.nginx-log.json)取消备份准备，保留原日志并显示启动失败原因。

服务由 Service::operation 串行控制，等待旧进程实际退出后切换。Transfer 按版本管理归档，取消不发布，卸载保留缓存，退出回收。NG01 入口与标签，NG03/05 进程归属与失败，NG04 包源、取消、缓存及卸载，NG06/08/09 导入导出与配置保护待补验。逐项见清单 parity.open。全仓 nsh check 既有 Neo4j TS2339，ohmyrust audit 退出 2。目标级验收索引与冻结构建待行为全部核实后生成。其余平台未验。

当前活动 NG08/09，主 Agent 负责 nginx.goal.temp。唯一下一步为修复首次启动补写时机并验证删除 run 后安全重建。执行 cargo test --locked -p flyenv-application --test workflow macos_factory -- --ignored。已通过的 [扫描和终端](../evidence/macos/module.nginx/commands.md)、[选版及备注](../evidence/macos/module.nginx/selection.md)、[MacPorts](../evidence/macos/module.nginx/port.md) 和 [缓存异常](../evidence/macos/module.nginx/retry.md) 无需重跑。
