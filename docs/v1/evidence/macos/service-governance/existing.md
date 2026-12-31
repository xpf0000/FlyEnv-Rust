# 原版 Consul、R-Nacos 启动和共享编辑器回归

2026-12-31，macOS arm64。原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 起点 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 加本轮开始前的 317 个工作区文件。起始内容摘要、独立清单和裁决见[增补前审](../../../reviews/governance-existing-pre.md)。[操作手册](../../../../DEVELOPMENT.md#验证服务治理)列出可复现命令。截图来自独立 HOME、测试目录和临时端口，不含用户库。

## 从四个现象定位

| 入口 | 改动前的隔离复现 | 同入口复验 |
| --- | --- | --- |
| R-Nacos 0.8.6 启动 | [原库无新版登记，被当作身份变化](existing/before-rnacos-failed.png) | [原 env](existing/rnacos-original-config.png) · [第一次启动](existing/rnacos-reopen-1.png) · [应用重开](existing/rnacos-reopen-2.png) |
| Consul 2.0.3 启动 | [0777 目录拒读](existing/before-consul-failed.png) · [仅改权限仍拒接旧库](existing/before-consul-data.png) | [第一次启动](existing/consul-reopen-1.png) · [应用重开](existing/consul-reopen-2.png) |
| Consul 配置 | [不可用时底栏上移](existing/before-consul-unavailable.png) | [原 JSON](existing/consul-original-config.png) · [权限仍异常](existing/consul-1200-refused.png) · [重试成功](existing/consul-1200-recovered.png) |
| etcd 配置和日志 | [配置 85](existing/before-etcd-config.png) · [日志 120](existing/before-etcd-log.png) | [配置 85](existing/after-etcd-config.png) · [日志 85](existing/after-etcd-log.png) |

## 原址接续的范围

- 原版 `fork/module/Rnacos/index.ts` 的不同版本都用 `server/rnacos/data`。首次接续仅识别正式桌面根、受信任的原安装、默认目录、与版本及路径相符的最近成功启动、未占用的锁及完整的存储结构。验证 `db_lock`、index 长度前缀、已有分段及 [Raft 文件头和预分配范围](https://github.com/nacos-group/r-nacos/blob/v0.8.6/src/raft/filestore/raftlog/mod.rs)。验证实际监听和就绪后先独占登记 PID，再记录身份。并发出现同号 PID 的失败路径只清理自己持有的文件。既有环境、端口覆盖和控制台解析规则不变。
- 原版 `fork/module/Consul/index.ts` 会把新建的模块目录设为 0777。经用户确认，仅在 Unix 上准确匹配正式桌面、安装和所有者、原主版本 JSON、默认模板、可信子树且没有既有私有冲突时，通过核对后的目录句柄将这一层收紧至 0755。未递归修改权限。配置加载与启动走同一处理。别的模块、其他权限值、符号链接、硬链接及其他所有者不获得例外。
- Consul 默认单机库核对主版本、同一节点的成功启动和正常关停、节点 ID、目录和锁、[bbolt 两个元页与分配上界](https://raw.githubusercontent.com/etcd-io/bbolt/v1.4.3/internal/common/meta.go)及 [WAL 首个已提交批次](https://raw.githubusercontent.com/hashicorp/raft-wal/v0.4.2/segment/format.go)。这些是启动前的边界检查，完整的一致性恢复仍由服务负责。保留回环、私有快照、PID 和监听归属、实际选主检查。仅就绪后登记。自定义数据目录继续按原有选择和登记处理。两个模块均使用宿主私有登记，未向原库写入发布标记。
- 同一节点已有成功关停时，后续因离线过期被拒的记录不抹除该次成功。单独一次拒绝不能作为启动成功的证明。保留 [Consul 离线时限](https://developer.hashicorp.com/consul/docs/reference/agent/configuration-file/general#server_rejoin_age_max)。启动未就绪时在本次私有进程组内核实前台 PID，仅向该进程请求中断，等待退出并返回本次 `server_rejoin_age_max` 诊断。尚有活进程时保持回收责任，不发布运行状态，不重试拉起，不自动删除或移动 `server_metadata.json`。
- 原版 `fork/util/ServiceStart.ts` 以追加方式打开启动输出。实机发现首开既有日志可能只更新 ctime，导致原先跨阶段的完整指纹比较误拒。先在测试里复现纯状态时间变化失败，再将适配限制在 `desktop_store::History` 的两次稳定读取之间。核对相同路径、文件身份、长度、完整 mtime、Unix 所有者及权限和至多 4 MiB 原始尾部摘要。每次读内继续校验完整指纹、句柄与路径、读取长度及候选时间。未改可执行文件指纹。两项核心测试覆盖同长度异文恢复 mtime、无损原字节与有损显示的区别、换 inode、改权限、读取期间变化、同时间歧义、更新的冲突记录及硬链接。

## 实际服务

[正式窗口脚本](../../../../../tests/ui/verify-governance-existing.py)用原程序和原路径生成库，通过服务 API 写入 `retained`，正常关停，再从 `App.tsx` 侧栏进入。先省略反例进行首次点击，再用独立目录重复下表。每次启动核对 PID、监听归属、业务值、配置字节和模式、目录与关键文件身份。应用关闭重开后重复读取。

| 实测 | 结果 |
| --- | --- |
| Consul 2.0.3 | 两次启动均读回同一 KV、node-id 与 wal-meta.db。配置页读取原 JSON，目录从 0777 降至 0755。 |
| 原版离线十天样本 | [保留拒绝](existing/consul-expired.png)。恰好启动一次，元数据原字节保留，退出后无 PID、运行登记或新数据标记。测试驱动模拟人工备份后两次启动成功。 |
| R-Nacos 0.8.6 | 两次读取同一配置值、目录、index、log_1。另一个窗口样本验证 0.8.6 → 0.8.9 → 0.8.6，跨版本及重开保持数据。0.7.10 的进程另在 [Linux 离线来宾](../../linux/service-governance-existing.md)实测。 |
| 反例 | 拒绝不完整或不匹配的最后启动、被占用的锁和端口、缺失或清零的段、软链接、硬链接、替换已登记文件。首次和已登记后均拒绝截断至 8192 字节的 Bolt、32 或 48 字节的 WAL、20 或 21 字节的 index、32 或 4096 字节的 log_1。另查无效或悬空元数据、同 PID 竞争。失败时校验原文、登记和竞争文件。 |

用户本机另经确认单次处理离线超过 168 小时的本地单节点。在服务已停且节点、元数据、路径和归属均核实后，只把原 `server_metadata.json` 移至数据目录外的独立备份。未重建数据库。原生窗口启用后核实选主、服务自行写回新元数据、旧备份、节点 ID、Raft 文件身份、配置和控制台 HTTP 200。R-Nacos 也核实原数据身份、readiness 和控制台 HTTP 200。实机未写测试 KV。此操作不进入产品自动化和普通测试。

## 配置、日志及全局使用者

原版 `Conf/setup.ts`、`Log/setup.ts` 通过 `util/Editor.ts` 使用同一编辑器。旧 TSX 配置页按编辑区和字号算宽，日志另外选 120 或 80 点。现由 [OverviewCanvas.ts](../../../../../src/components/UI/OverviewCanvas.ts) 统一，沿用配置页按实际整行宽度减 96、按字号换算并限制在 40 至 120 列、加 8 点留白的规则。日志的软折行、拖动、定位及设置预览随之使用实际尺寸。34 个 TSX 文件共 36 处 LogView 均使用共享组件。二次布局同偏移事件不会再取消首次定位末尾。详见[共享后审](../../../reviews/governance-shared-editor-post.md)。

[同窗口探针](../../../../../tests/ui/verify-governance-overview.py)核对配置和日志缩略图的左缘、宽度、正文右缘及底栏。五模块四次尺寸切换，另查 etcd 和 R-Nacos 的错误日志、Temporal 的其他三路日志及两档字号，共 27 对。中文浅色 1200×800 和深色同状态的 288 行 etcd 样本均为 x=1084、宽 85。旧日志为 x=1049、宽 120。侧栏折叠后同一窗口会变宽，配置与日志仍一致。

| 窗口和字号 | 配置宽度 | 日志宽度 |
| --- | ---: | ---: |
| 1200×800，16，侧栏展开 | 85 | 85 |
| 800×600，16 | 68 | 68 |
| 1480×800，16 | 128 | 128 |
| 回到 1200×800，16，侧栏收起 | 108 | 108 |
| 980×740，24 | 48 | 48 |
| 1480×800，12 | 128 | 128 |

配置卡片沿用原版 flex 正文与底栏。1200×800 时故障底栏从 y=194 回到 729，800×600 时为 529。[无版本](existing/consul-1200-empty.png)、拒读、重试恢复分别检查按钮可用性。独立[加载探针](existing/loading-1200.png)没有外层导航，加载及完成时底栏均为 749 或 549。故障样本的 0666 配置文件未被自动改写。

## 验证边界

- `nsh check` 通过。NSH 的 LogReader 6 项、ConfigurationOverview 1 项、FileSearchRefresh 2 项和 ConfigActionsReview 2 项通过。另验编辑器设置、FrankenPHP 日志与应用日志。OCR 读取打开、上滚、追加、回到底部和再次追加后的首行依次为 142、4、4、182、222。对受影响的 25 个已验目标重放 ConfigActionsReview、ConfigScrollbar、LogReader 共 75 组。
- 按[开发手册](../../../../DEVELOPMENT.md#验证服务治理)跑窗口命令。Rust 用 `cargo test --offline --locked -p flyenv-core --lib`、两个模块的常规测试及各自 `--lib --test server -- --include-ignored --test-threads=1`。核心库 146 项通过，需人工 sudo 提示的一项保持忽略。R-Nacos 9 项单测和 6 项服务测试，Consul 9 项单测和 8 项服务测试。早期一次私有 R-Nacos 实例的业务请求返回 404，原请求保持不变，全套复跑及定向连续三次均通过。没有在产品中加入重试或吞错。
- `python3 scripts/check-architecture.py --runtime --self-test`、`python3 scripts/check-wire.py --self-test`、两模块定向 Clippy 和改动 Rust 文件格式检查通过。协议匹配 104 项 DTO 及枚举、682 个方法。Windows 仅做交叉检查，待在 Windows 桌面用独立样本复验原库、文件锁、运行和退出。
- `ohmyrust doctor`、`ohmyrust deps` 通过。测试辅助函数改为传播错误，生产代码逐字节一致，再验 `cargo test --offline --locked -p flyenv-core --lib desktop_store::` 两项通过，包括读取中权限先改后还原。`ohmyrust audit` 仍退出 2，按路径、规则和信息与增补开始前逐项比较均为 87 个错误、271 个警告，新增和消失均为 0。
