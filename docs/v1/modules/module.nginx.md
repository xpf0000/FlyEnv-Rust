# module.nginx · macOS arm64

BUDGET_LIMITED。多次上下文压缩后保存恢复点，库存仍为 IN_PROGRESS。仅 Nginx 及直接消费者。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 def1b833c7ae00cd2cd6a108125ec22c2a5e0468，四处既有改动指纹见[前审](../reviews/module.nginx-pre.md)。代码至 d11f6a26e7b1cbbde836bc3a6b487bc504614319。尚无冻结包。隔离根与非特权回环端口，未改系统包和全局 PATH。

[服务](../migration/module.nginx/service.json) · [版本](../migration/module.nginx/versions.json) · [文件](../migration/module.nginx/files.json) · [配置](../migration/module.nginx/config.json) · [实测及复测原因](../evidence/macos/module.nginx.md) · [后审](../reviews/module.nginx-post.md) · [静态表消费审查](../reviews/version-static-post.md)

本体 CLOSED 0，DELTA 25 中 16 VERIFIED，NEW 12 中 12 VERIFIED。共 28/37，57 PASSED，17 NOT_RUN。另补签 version.static-table 两向断言。当前用户不可写的 root 日志按[用户决定](../approvals/module.nginx-log.json)取消备份准备，保留原日志并显示启动失败原因。

服务由 Service::operation 串行控制，等待旧进程实际退出后切换。Transfer 按版本管理归档，取消不发布，卸载保留缓存，退出回收。NG01 入口与标签，NG03/05 进程归属与失败，NG04 包源、取消、缓存及卸载待补验。逐项见清单 parity.open。全仓 nsh check 既有 Neo4j TS2339，ohmyrust audit 退出 2。目标级验收索引与冻结构建待行为全部核实后生成。其余平台未验。

当前活动 NG04，主 Agent 负责 nginx.goal.uninstall。唯一下一步为给运行中卸载补上确认后目录被替换的失败测试，绑定所选安装身份，保留旧客户端安全拒绝。定位命令为 `rg -n 'uninstall|running' crates/application/tests/workflow.rs`，真实用例命令为 `cargo test --locked -p flyenv-application --test workflow live_install -- --ignored --nocapture`，仅在新增断言后执行。原版 delDialog 的手动定位和 Force Delete 两段确认可对照 ManagedRemoval.tsx；当前 Rust 只收普通确认且运行中拒删。后续变更须复核缓存、静态表及跨桥消费者。

另八项仍有缺口。catalog、static-ui、brew 需补三源刷新、进度画面和终端失败结果。aside、tabs 缺托盘与双宽度重进。flight、spawn、verify 缺重入、先验后停差异和 PID 延迟易主反例。详细断言见各清单。目标门禁缺 docs/v1/acceptance/module.nginx.json。

[面板](../evidence/macos/module.nginx/panels.md) · [出厂与恢复](../evidence/macos/module.nginx/factory.md) · [扫描和终端](../evidence/macos/module.nginx/commands.md) · [选版及备注](../evidence/macos/module.nginx/selection.md) · [MacPorts](../evidence/macos/module.nginx/port.md) · [缓存异常](../evidence/macos/module.nginx/retry.md)。
