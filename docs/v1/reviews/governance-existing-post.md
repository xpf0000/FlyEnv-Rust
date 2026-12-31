# 服务治理增补后审 · 原版数据重开与共享编辑器

2026-12-31，`governance_edge_post`。核对[前审和增补裁决](governance-existing-pre.md)、[共享组件独立审查](governance-shared-editor-post.md)与[实测记录](../evidence/macos/service-governance/existing.md)。本次只读核查两仓业务代码、验收材料及隔离实验，仅写后审记录，未另行启动服务或访问用户数据。实机操作由实施人完成。下列短文件名位于实施时的临时根 `/tmp/fly-gov-existing-Co2n0Zma`，复验按实测记录新建样本。

## 起点及双向范围

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Rust 从 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 叠加 `start/` 的 317 个文件。逐项核对文件摘要，按前审格式复算清单为 `d9b5f55baaea1fd5364e607ecf73587ea6c143788b7b82949700f3988784bc8f`。取冻结的清单、前审计划、验收索引、实现、使用方、双向断言、场景观测及探针回执，独立复算 36 个起点签章，全数与起点后审相符。对照 `python3 -B "$T/delta"`、Git 差异及新增文件，再从实际操作回到旧入口和用户授权。

| 目标 | 行为 | 场景 | 回执 | 本轮所涉入口 |
| --- | ---: | ---: | ---: | --- |
| [Consul](governance-consul-post.md) | 8 | 38 | 10 | 主版本配置、共享日志、数据路径、旧库识别、启动、停止和失败诊断 |
| [etcd](governance-etcd-post.md) | 7 | 38 | 10 | 配置、普通日志和错误日志 |
| [R-Nacos](governance-rnacos-post.md) | 8 | 35 | 10 | 环境文件、分版本两路日志、跨版旧库、健康检查及 PID 登记 |
| [Temporal](governance-temporal-post.md) | 7 | 32 | 8 | Server 与 UI 配置、四路日志 |
| [Temporal CLI](governance-temporal-cli-post.md) | 6 | 31 | 8 | 独立配置、开发服务输出 |
| 合计 | 36 | 174 | 46 | 72 条方向观察 |

逐一比对五个 `--plan` 结果与验收索引。新版台账仅在 `consul.files`、`etcd.files`、`rnacos.files`、`TM3`、`temporal-cli.files` 和两项旧库服务行为补充实现、依据、裁决说明及实际效果。再次核对 72 条方向观察与 174 个场景的证据原文，原始断言、方向证明及场景索引保持不变。库存只为这五个目标补充证据链接。除自动推导项外，保留 Consul、etcd 各自的数据库三项，这两个目标及 R-Nacos 的终端会话，Temporal 冷依赖与 CLI 的重启缓存，共 11 个附加场景。R-Nacos 固定数据目录的测试仍在其服务生命周期中。

Consul 的模块声明虽也被下载和扫描条目引用，差异限存储和权限入口。Consul 的面板沿用 JSON 端口。R-Nacos 沿用 `rnacos.conf` 偏好和运行时的监听归属检查，健康检查没有改写控制台地址。etcd 原版默认成员识别、Temporal 的本地面板优先、缺包取 latest 的通知和伴随进程回收、CLI 的 `server start-dev` 均无新增业务步骤。保留用户选择的 UI 2.52.1 与 Safari 验证边界。公共服务新增的未就绪中断只有 Consul 调用。未将旧库策略或停止策略用于其他模块。

## 从正式服务入口复查

- 原版 `fork/module/Consul/index.ts`、`Consul/aside.vue` 与历史 `38052b81`、`292a6cb0` 对应[权限处理](../../../crates/modules/consul/src/permissions.rs)、配置和目录。旧版建立 0777 目录，新版原有保护拒绝其中的 JSON。按用户授权，只在桌面精确路径、当前用户、对应程序及主版本、真实配置、原版模板、无本地绑定且文件树通过检查时，对已打开的目录从 0777 收至 0755，复核身份和内容。没有递归 chmod。隔离用例核对其他模式、链接、可写配置、错模板及已有绑定均拒绝。目录改权未修改其中文件。外部目录沿用按 bin 的授权选择，MCP 仍取默认目录。
- 原版 `fork/module/Rnacos/index.ts` 及 `38347f3f` 以 `-e` 加载环境文件，强制共享 `server/rnacos/data`。原版 `ServiceStart.ts` 保留分版本启动输出。两库第一次接续都先由[公共检查](../../../crates/core/src/desktop_store.rs)确认桌面根、安装程序、文件所有者、身份和可写性，再由各自模块验证非空旧库及一次完整启动记录。临时根、其他安装路径、已有私有数据或已登记库继续走原有边界。首次登记限当前启动意图、进程和监听已确认、原库再核一致时，写入私有资料。候选被拒、进程提前退出或被抢占均不得靠退出检查点认领旧库。成功后清空历史输出仍能按登记重开。
- 实施人报告本机两模块首次打开旧日志时 ctime 变化而误拒。原版 `5d29e88b`、`548e4c52` 与 `ServiceStart.ts` 在启动前以追加方式打开输出。核对 `desktop_store::History` 两次取样，单次读取仍比较含 ctime 的完整文件指纹、候选时间、长度及文件句柄。两次稳定取样间，Unix 逐项比较路径、设备、文件号、所有者、组、权限、大小、mtime 和最多 4 MiB 原始尾部摘要，容许只有 ctime 不同。Windows 保留文件指纹。`history-red.log` 复现仅 ctime 变化被拒，`history-green.log` 两例通过。另核对同长度覆写并恢复 mtime、解码后相同但字节不同、同内容换文件、权限变化、读取中变更、同时间候选和硬链接反例。全局程序指纹及配置修订未改。
- [R-Nacos 存储](../../../crates/modules/rnacos/src/storage/original.rs)核对 `db_lock`、目录、索引和分段，限制只在运行中接受正常追加和轮换。对照两版上游索引初始化及日志布局，拒绝只余 20 字节、长度越界的 21 字节索引和保留头部的 32、4096 字节日志。0.7.10 每次健康探测取 `/health`，要求 200 和 `success`。0.8.6 保留 readiness 与 `OK`，无第二次兜底请求。两版的 404、错正文均有反例。确认监听归属后先以不覆盖方式创建私有 PID，再登记旧库，最后发布运行态。退出用持有的文件身份和本次进程号核对，同号外来 PID 文件保留。
- [Consul 存储](../../../crates/modules/consul/src/storage/original.rs)限定对应主版本默认数据路径、配置、节点 UUID 和成功运行后正常关闭的同一记录。后续同节点的 `server_rejoin_age_max` 拒绝可以跟在完整记录之后，单独的拒绝无效。元数据存在时须合法。核对 [Raft 边界](../../../crates/modules/consul/src/storage/raft.rs)、上游 [WAL 格式](https://github.com/hashicorp/raft-wal/blob/v0.4.2/segment/format.go)与[首批提交](https://github.com/hashicorp/raft-wal/blob/v0.4.2/segment/writer.go)。检查 Bolt 两个元页、页面上界与各段首批提交边界，保留合法分段轮换。未据此推断全库完整性。首次与登记后都拒绝 8192 字节元文件、32 或 48 字节截段。原版库不写 `.flyenv-release`。
- 原版 `consul-stop-test.ts`、`service-start-diagnostics-test.ts` 及 `86ff55af`、`c1e56ebc` 对应[进程入口](../../../crates/modules/consul/src/service.rs)。保留新版 30 秒监听及选主期限和 Unix 60 秒停止期限。仅从当前两个流的本次偏移提取诊断。未发布 PID 时以本次私有启动回执核对组内前台进程，通过 INT 回收，拒绝组长、无效 PID、外组及已就绪进程。超时保留监管及实际状态，轮询不重发，明确重试重新查归属。未退出、取消或意图过期时不恢复旧计划。旧元数据移出是用户授权的本机单节点一次性操作，产品保留 Consul 自身的超龄拒绝。
- 本次后审发现早退出时 `status()` 撤回空目录标记失败会盖过本次启动原错。隔离脚本先将目录设为 0500，使标记无法撤回，再输出 `candidate-refused-before-ready` 并退出。`cleanup-red.log` 只见权限错误。修复后 `start` 持有标记至收集诊断，若仍有子进程则由运行状态保存至实际退出。`cleanup-green.log` 与服务套件同时断言本次原错、权限错误、无运行 PID 及标记保留，已通过。

## 实测结果与边界

- 复核 `tests/ui/verify-governance-existing.py`、`pass1-r.log`、`pass1-c.log`、`official-r.log`、`official-c.log`、`official-switch.log` 及实窗截图。隔离桌面由正式入口启动、停止、重开应用并回读 `retained`，核对目录与关键文件身份、配置字节和权限、Consul 节点 ID。`clean-rnacos.log` 与 `clean-consul.log` 另验日志校验修正后两库均能在第一次启动时接续旧库，应用重开后再次读回。两库均覆盖启动记录残缺或错配、锁占用、端口占用、缺段、零段、链接、同 inode 截断和原内容换文件。R-Nacos 另验同号 PID 抢占。Consul 另验坏元数据、悬空链接、真实超龄单次拒绝，确认元数据保留且无登记，夹具单独移出后成功接续。macOS 实窗 R-Nacos 跨版为 0.8.6 → 0.8.9 → 0.8.6。
- `ctime-consul-real.log` 为 9 项单元和 8 项服务测试。`ctime-rnacos-real.log` 为 9 项单元和 6 项服务测试。此前 `edge-rnacos-real.log` 曾在业务值读取遇到一次 HTTP 404，原用例单独重跑及完整组重跑通过。`again-rnacos-1.log` 至 `again-rnacos-3.log` 连续三次通过，未确认该次失败原因。`ctime-core-real.log` 的真实 PID 和中断重试 5 例通过。
- 复核 [Linux 离线来宾](../evidence/linux/service-governance-existing.md)、两模块来宾测试、`linux/vm5.log` 与 `linux/ctime.log`。仅回环的 Linux arm64 来宾以普通用户启动 R-Nacos 0.7.10 并写入配置值，再从模块重开该版和 0.8.6 两轮。Consul 2.0.3 两轮确认相同节点和 KV。两次来宾均以 0 退出。0.7.10 会忽略主机变量，此证据不覆盖 macOS 对外监听行为。`windows/ctime.log` 为 Windows x64 交叉检查，保留 9 个 core 警告。静态核对普通与扩展盘符、UNC 对应关系和不同盘、共享名反例，仅在比较默认目录时转换表示。未在 Windows 运行。
- 原版 `Conf/index.vue`、`Log/index.vue`、`style/index.scss` 第 331–366 行及 `EditorConfigMake` 共用布局。核对新版 34 个 TSX 文件的 36 处 `LogView`，直接调用 `LogOverview` 的只有日志正文和设置预览。差异来自此前日志另设 120 或 80 点，配置按整行和字号计算。现沿用[配置页算法](../../../src/components/UI/OverviewCanvas.ts)，绘制与拖动共用有效列数，保留配置折叠及日志只读折行。加载或拒绝时正文填满剩余高度，工具栏保持原顺序与禁用状态。
- 对照固定原版 Vue 图、`before/`、`after/`、`reopen/`、`identical/` 和布局测量。逐项核对已归档的 19 张实测图片的 SHA-256，均与隔离原图相同。仅取 `before.log` 在后续退出步骤失败前已完成的 etcd 布局数据，`red-gov.log` 的反例也显示 85 与 120 点。`same.log` 同字号、同窗口下两者的 x 都为 1084、宽均为 85 点。`overview-full.log` 记录五个入口、十条日志通道共 27 对。16 号字时 1200、800、1480 点窗口分别为 85、68、128 点，侧栏折叠后回到 1200 点时为 108 点。同一行宽和字号下配置与日志左沿、宽度及下方操作高度逐对相同。etcd 字号及尺寸边界为 48、128 点。`overview-error.log` 中 Consul 拒读、重试及未选版本的底栏 y 为 729、529，加载夹具前后为 749、549。补核配置缩略点击与拖动、长行、搜索刷新、设置预览、日志滚动与追加跟随。`follow2.log` 首行序列为 142、4、4、182、222。图中文字、测试数据和宿主控件依场景有别，测点相符不代表全图逐像素相同。
- 按 `migration_acceptance.probe_digest` 复核 46 条探针回执及退出码。15 条输入变化分属五个目标，每个目标 `ConfigActionsReview`、`ConfigScrollbar`、`LogReader` 各重跑一次，`accept/*.probe-reuse` 均为 2、1、6 例通过，其余 31 条沿用原回执。未将原有 174 项全部记作本轮重跑。
- `ctime_before.rs` 与当前 `desktop_store.rs` 在测试模块前逐字节相同。末次修改仅及测试夹具，`history-finish.log` 两例通过，读取中撤销并恢复权限也被拒。架构及协议检查通过。对照 `audit-before.json` 与 `audit-end.log`，ohmyrust 仍报 87 个错误与 271 个警告。按文件、规则、级别、消息和次数比较无新增或减少，未将基线问题计为通过。

## 结论

逐项执行 `python3 -B scripts/check-migration.py --target <库存 ID> --self-test`，五个目标均以 0 退出。每次运行同一组 57 个门禁自测，全部通过。再次独立复算 36 项签章，无缺失或失效。

APPROVED，限上述五个目标的本次增量。原签章键沿用 `governance_post`，本次复核者为 `governance_edge_post`。
