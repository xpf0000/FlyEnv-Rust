# MongoDB · macOS arm64

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，起点 aefb61857a9d3585b1e3ee5c9240bbe50134bebc。main 有用户 WIP（包括 ManagerTable、升级、主题、STATUS），无 MongoDB 私有改动。原版 master 干净。

## COMPLETE — MongoDB macOS V1

当前版本 [8861ecd2 共用 Homebrew 版本页终端](../evidence/macos/mongodb-goal/README.md#homebrew-版本页内置终端)，前次修复 [ed04a9f1 单配方信任修复](../evidence/macos/mongodb-goal/README.md#单配方信任修复)，首次选版修复 a105e4d9，见[首次进入与未信任来源复验](../evidence/macos/mongodb-goal/README.md#首次进入与未信任来源复验)。原验收生产代码冻结 20cd66c84c102476bffddf0083b91694bab6be6a，正式 App.tsx 开发宿主 SHA256 93755d446c922c083a9ec43cced4ffbc57e0c35eaf5c0463d25034406226ee29。行为 VERIFIED 5/5，断言 PASSED 20/20，未通过与阻塞均为 0。整项 CLOSED 0、DELTA 4、NEW 1。

[前审](../reviews/mongodb-goal-pre.md)已核实。子项沿用 [受管身份与数据](../evidence/macos/mongodb-owner.md) 的文件归属、[安装](../evidence/macos/mongodb-installed.md) 的持久化格式、[面板](../evidence/macos/mongodb-dbgate.md) 的认证与停止、[软件来源](../evidence/macos/mongodb-sources.md) 的受控命令校验。DELTA 覆盖服务行、版本表、DbGate 跨页、日志和直接消费者。NEW 受管 YAML 安全选项。Windows ZIP 与 mongosh.exe 不适用。

MongoModule 以 bin、major.minor 文件和 PID 收据监管单实例。启动完成须协议可用，失败终止自有进程，停止先回收面板。配置按 kind 与 revision 隔离，清空按日志身份。CatalogOperations 持有来源和 PTY，会话退出后分别刷新。WebPanel 按模块代次与启动 PID 去重，离页保留，终态关闭提示，过期结果不打开浏览器。

[主清单](../migration/mongodb.json)含 installed-and-service S1–S6、managed-yaml Y1–Y2、dbgate D1–D4、consumers C1–C4。[来源](../migration/mongodb-package-sources.json)含 package-sources P1–P4。各项 owner 见清单。[命令、实机结果、旧证据有效性及截图](../evidence/macos/mongodb-goal/README.md)和[独立后审](../reviews/mongodb-goal-post.md)覆盖当前范围。

YAML 仅接受受管选项，未建用户或初始化集群。系统来源只读和取消预览，安装卸载用隔离夹具。真实浏览器交接与匿名拒绝已测，工作台未手工操作。未验 Windows、Linux 或发行包。依赖 Clippy 与全仓 audit 仍有既有失败，详见证据。无活动工作包，唯一下一动作是停止本目标。
