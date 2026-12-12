# macOS Consul 已安装服务独立后审

**CHANGES_REQUESTED**。审查人 `/root/consul_post`，行为 `consul.server-lifecycle`。原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。核对 [C1–C8 前审](consul-pre.md)、后端 `0829411`、正式接入 `0b9b975` 和原版视觉采集至 `daa0042501aa2556fb9dd2de30cb7aef149a9353`。本轮只审 macOS 已安装服务，版本来源按 [CS1–8](consul-sources-pre.md)另审。

## 需修复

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

核对了 dist/.v1-work 下 consul-checks、consul-registry、consul-wire、consul-migration 日志和上述窗口 run.log。桥自测验证 43 个类型及 104 个方法。本次独立运行仅限私有数据实验。未另跑 Cargo、NSH、原版脚本、签名包或系统包操作。首次后审结果保留，五项均需针对性复测后再裁决。
