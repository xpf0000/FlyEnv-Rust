# macOS Consul 已安装服务独立后审

**APPROVED**。审查人 `/root/consul_post`，行为 `consul.server-lifecycle`。原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。按 [C1–C8 前审](consul-pre.md)复核至 `5261f14f1020782de424e4fe8ed4618788b4d36e`，初审五项问题均已处理。通过范围为 macOS arm64 已安装服务的本机单成员流程。版本来源按 [CS1–8](consul-sources-pre.md)另审。

## 修订复核

1. **C3、C6 保留已有数据库。** `15e1cc2` 在准备、切换和重新启动时核对数据根、标记、node-id、真实 WAL 目录和 wal-meta.db 身份。检查至少一个编号段及文件前缀，允许段轮换。旧记录在实际就绪后补存 WAL 身份。核对 `tests/server.rs` 的不完整首启与 missing_raft_storage 用例，覆盖只剩 snapshots 或 peers.info、移走 WAL、空或零填充文件、链接、替换元数据库和恢复原件。[后端专项](../evidence/macos/consul-backend.md)记录 2.0.3 和 2.1.1 先复现空库 404，修订后受损候选保留 PID 50670 和 51947，恢复原文件后 PID 52793 和 53495 读回旧 KV。此检查只验证两版默认 WAL 布局与关键文件，尚未验证其他后端格式及任意数据损伤。
2. **C3 区分切换失败和取消。** `742c98e` 把候选程序和启动快照失效分别归入 selection 和 ownership。恢复前再检查应用是否关闭和保存重启是否仍有效。核对 named_consul_recovers 的受管延迟退出用例。旧成员等待退出时，替换并重新扫描候选、改写候选启动快照分别触发恢复。后端记录 PID 64847、67210、69215，后两次均保留原 KV，候选未执行。取消时返回 closing 且无 PID。保存重启等待期间明确停止另验 superseded 且无 PID。
3. **C3、C4 按运行目标显示工具。** `742c98e` 在非当前的具名成员运行时允许重启该成员，保留保存世代和目标检查。后端 named_consul_keeps 用例让偏好 A 与真实运行的 B 并存，手动及保存重启 B 后保留 KV 和偏好 A，错误目标与旧世代都被拒绝。`d78b0e1` 的 runningMember 只传入无错误、在安装表内的运行 bin。Consul 版本文字不再单独切换选择。窗口替换文件后 PID 70467 仍可读取 KV，刷新后 Web 和目录工具隐藏，单独 Stop 成功。具名启动和重启的实测在 Rust 层，尚未在启动组窗口完整操作两版不同主版本的端口和目录。
4. **C2 首次和外部移走时回退。** `d78b0e1` 的 selectFirst 由 Consul 选择启用。成功扫描且没有有效选择时按排序取首个有效程序，写入队列中再次检查删除标记和已确认选择，扫描报错不会执行这次回退。窗口用例两次均未手选，读取 preferences.json 确认持久化。将选中程序移到另一安装目录再刷新，磁盘选择跟随新路径。[版本页用例](../evidence/macos/consul-sources.md)另有受管删除后回退到 2.0.3 并再次打开的记录。普通扫描与并发选择交错仅核对源码。
5. **C8 无安装时访问共享日志。** `d78b0e1` 用 sharedLog 直接挂载 LogView，读取、定位及按游标身份清空共用 consul，不再经过当前版本选择。最后一个程序移走后完成刷新，窗口仍能显示既有日志内容和三项工具。缺日志和轮转保护有后端断言，无安装时实际点击 Finder 与清空已轮转日志的窗口流程尚未实测。

**复核依据与范围。** 本次只审阅修订、测试、日志、[窗口实测](../evidence/macos/consul-window.md)和[视觉复核](consul-sources-visual.md)，未重跑 Cargo、GUI 或服务。`dist/.v1-work/consul-regression.log` 的 server 套件通过三项，另四项真实服务测试默认忽略。上文真实 WAL 与切换结果来自后端分轮专项记录和对应源码断言。独立核对 `/tmp/flyenv-consul-appkit.lIGStvk5/run.log` 的 14 组通过步骤和六张截图，两个窗口 PID 64820、70467，HTTP 58562。与原版相同的四标签顺序已恢复。新版有 PID 状态条，配置缩略图和日志断行差异仍在。原版物理网卡、旧库导入、系统选择器、Finder、浏览器、Intel Mac、发布包和 MCP 等范围没有据此判为通过。

## 初审 CHANGES_REQUESTED

以下保留后端 `0829411`、正式接入 `0b9b975` 和原版视觉采集至 `daa0042501aa2556fb9dd2de30cb7aef149a9353` 的发现和实测。修订后的结果见上文。

1. **C3、C6 已登记的库可能被当作空库启动。** `crates/modules/consul/src/storage.rs:82–103` 检查数据根的设备号与 inode、标记、node-id 和非空 raft 目录。只剩空的 snapshots 子目录也能通过。当前 `tests/server.rs` 只移走整个 raft，并未重建同名非空目录。在准备新计划、停旧实例和恢复旧计划时，应核实已登记成员仍有与实际存储格式匹配的持久内容。缺失时保留原文件和进程并报错，拒绝在原位置初始化新库。回归应覆盖只剩 snapshots 或 peers.info，移回原文件后仍能取回旧 KV。
2. **C3 候选身份失效可能跳过旧成员恢复。** `plan.rs:36–48` 将程序重新扫描后身份与计划不符、运行快照内容变化归为 superseded。`service.rs:264–277` 在旧进程退出后遇到该码直接返回。此时可能没有新的用户意图。应区分实际取消、关闭与候选不可用。用延时退出的 A，在 A 停止期间替换 B 并重新扫描，确认不启动替换物，且没有更新的用户操作时能恢复 A 并读回原 KV。另验明确停止和关闭不触发恢复。此项依据源码，未实跑时序。
3. **C3、C4 服务工具可能指向另一程序。** 原版 `Module.onItemStart` 在独占切换后更新当前版本，Consul 未订阅服务表版本文字点击。新版允许独立选中另一行，启动组的 startVersion 也可启动非当前版本。`src/modules/Consul/Module.tsx` 的工具用 list.running() 和 list.current()，因此运行 A、选中 B 时 Web 端口和数据目录操作取自 B。程序原地替换后服务表虽已分离旧 PID，工具仍可能指向替换后的同路径程序。应让工具与已验证的运行目标一致，身份失效时勿误改其他程序的偏好。复测具名启动、点击非运行行、替换后刷新、切换失败和停止后隐藏。
4. **C2 缺少普通扫描的选择恢复。** 原版 `src/render/core/Module/Module.ts:126–151,191` 在非 PHP 模块当前版本无效时回退首个可用版本。新版 `src/components/ServiceManager/Installations.ts` 仅在受管删除标志存在时尝试回退。`src/core/Module/ModuleInstalledItem.ts` 收到 confirmed 字符串时只按 bin 寻找，缺失或首次加载空字符串都让选择为空。需覆盖首次已有安装、外部移走选中版本后刷新、重开及并发用户选择。扫描失败不应覆盖偏好。当前窗口脚本显式点击选择，未覆盖此项。
5. **C8 共享日志错误依赖当前版本。** 原版 `Consul/Logs.vue` 与 fork 的 getLogFiles() 始终指向 consul.log。新版 VersionDocuments 的 FilePage 在没有已选行时直接返回未选择。删除最后一版或安装扫描失败后，用户无法从日志页复核既有日志。应保留独立读取、定位、刷新和绑定文件身份的清空，并验证无安装时的存量及缺失日志。

## 独立数据实验

只在 macOS arm64 临时目录运行已安装 Consul 2.0.3 的私有副本。沿用 W22wQnaF 的 JSON，重新分配五个 127.0.0.1 端口并关闭更新检查，HTTP 51176。设置私有 HOME、TMPDIR、日志、数据与 PID 文件。直接以与服务计划相同的 agent 参数启动，等待本机 leader。

- PID 36993 的 PUT 和 GET /v1/kv/private/item 都返回 200，内容为 owned。SIGINT 后退出码 1。初始 raft 下有 snapshots、peers.info、wal/wal-meta.db 和 67108864 字节的 .wal 段。
- 将本次私有 raft 移到该临时根下的备份位置，创建 raft/snapshots 空目录。数据根、.flyenv-release 和 node-id 均保留。PID 37019 正常选出预期 leader，GET 返回 404，node-id 与首次逐字节一致。再次 SIGINT 退出码 1。本次创建的进程和临时文件均已回收。
- 此实验复现真实服务在同身份下重新初始化的后果。Rust 接受这种目录的判断来自上述源码。未通过 Rust 窗口启动此损坏状态，未改动原版数据或系统包。

## 已复核的有效结果及限制

- **C1、C2**。普通侧栏、服务治理排序、安装扫描、文件指纹缓存、两至五段数字和按程序保留同版行接线成立。原版 292a6cb0 的目录按本次启动目标查找已落实到 Plan。注册测试首次报 web group order，修订后通过。环境和别名列当前显示信息，原版写入操作仍属共享验收。
- **C3、C4**。[后端](../evidence/macos/consul-backend.md)已测冲突端口保留旧 PID、退出 27 的候选诊断与恢复、切换空目录再切回后 KV 保留。原版 34b874db 与 885e2c2b 前的 service-web-panel-test.ts 要求运行态图标和点击读取 ports.http。已核对回环地址和 8500 回退。目录选择只能由宿主提交，桥测试核对回读并拒绝普通 ext.setStorage。实际系统选择器、Finder、浏览器未验。
- **C5、C6**。主版 JSON 和 .default、跨主版修订拒绝、旧文件无默认时不补造、私有启动快照和共享的 800 ms 重启调度均已接入。普通窗口验证了 ⌘S 后启动，本轮未实测运行中编辑自动重启、真实多版本成功切换或导入另存。启动诊断按本次文件偏移读取，原版 c1e56ebc 的旧错误隔离断言只读核对。原版优先物理网卡，当前服务限定本机回环单成员和部分配置字段。未将完整网络行为计为通过。
- **C7**。原版 1e1782a4 及 consul-stop-test.ts 的 60 秒等待、延迟 16 秒、快速停止及超时保留登记均已对照。新版延迟脚本在 70 毫秒超时后仍有 PID，再发 Stop 等到同一子进程退出。未等满正式 60 秒。原版 885e2c2b 之前的 module-lifecycle-single-flight-test.ts 追踪独占和终态释放，本轮仅阅读。窗口 7DyFX8gl 的 PID 31631 原先被旧行停止，6j1XD6YN 重跑 PID 32612、33711，换包后拒绝旧行并读回 KV，随后独立 Stop 成功。etcd-row.oxjAtFiQ 的两版回归通过。
- **C8 与视觉**。真实共享日志读取、轮转拒绝清旧文件及清空后文件长度已有后端断言。核对 [普通窗口](../evidence/macos/consul-window.md)、[原版四态图](../evidence/macos/original/consul/README.md)和 W22wQnaF 同快照四图。1200 × 800 英文浅色，停止时隐藏工具，运行时绿色 Web 和暂停、数据目录、编辑及重启对齐。新版增加 PID 状态条与选中底色。配置有五个文件动作和额外搜索等控件，未见原版缩略图。日志有三个文件动作，断行不同。此提交截图只有三标签，接入版本页后仍需复核四标签。

核对了 dist/.v1-work 下 consul-checks、consul-registry、consul-wire、consul-migration 日志和上述窗口 run.log。桥自测验证 43 个类型及 104 个方法。初审独立运行仅限私有数据实验。未另跑 Cargo、NSH、原版脚本、签名包或系统包操作。
