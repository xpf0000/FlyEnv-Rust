# macOS R-Nacos 独立后审

**APPROVED**。审查人 `/root/rnacos_post`。原版仓库固定在 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，原生初审 `298e0a03ba1b50e6dc7400e8e37c5ba5f3450cad` 及当时未提交的应用注册、TSX、桥和来源改动。对照 [R1–R8 前审](rnacos-pre.md)，范围为 macOS arm64 本地已安装服务、受管发行包和隔离 Homebrew 入口。业务与视觉分开记录。修订复验已关闭下述四项。仅批准 `rnacos.server-lifecycle` 和 `rnacos.sources` 的上述已验路径，其他原版能力保留在清单中。

## 初审 CHANGES_REQUESTED

1. **R4 首次启动未就绪后再试。** 初版 `service.rs::launch` 通过全部监听和 HTTP 检查后才登记数据，`storage.rs::check_directory` 拒绝未登记的非空目录。程序可先写入 Raft，再因控制台未监听而超时。即使改回正常地址，用户也不能在应用内重试。应只接纳本次已登记的同一目录，拒绝陌生或残缺的数据，禁止为重试清空现有文件。
2. **R4、R5 丢失实际日志段仍显示就绪。** `storage.rs::inspect` 原先只要求存在任意有非零前缀的 `log_N`。如果索引指向 1，只有 `log_2` 也能通过。程序在同一目录新建空段后正常响应健康检查，实际配置丢失。需在切换及重开时复核已登记的段，防止正常轮转与文件被移走混淆。
3. **R6 过期 Web 点击。** 运行过程中点击后子进程退出，Rust 可走停止目标的 `.conf` 回退分支。前端仅比较本地安装路径，轮询未刷新时可能打开另一服务。保留兼容查询，实际执行打开前应重查运行状态及实例身份。该时序为源码审查所得。
4. **R2、R7 受管安装后服务列表遗漏。** AppKit 首轮带发行包的 BpGrH1Rb 窗口显示 0.8.9 已安装，点击卸载等待 25 秒未见第一层确认。原生 `crates/platform/src/discovery.rs` 对受管包和 Cellar 都按公式名筛目录。实际公式 `r-nacos` 无法匹配受管目录 `rnacos-0.8.9`，于是 `ManagedArchiveSource` 找不到该安装。应区分受管程序名与 Cellar 名称，保留收据校验。

## 独立复现与验证

在 macOS arm64 临时目录直接运行 GitHub 0.8.9 的预编译程序，先用 `shasum -a 256` 确认归档为 `f4eb03958aaf162937d64371094959a51bb565466d5248b54c8197dc6318fcf9`。使用私有 HOME、TMPDIR、数据目录及空闲端口，传入 `-e` 和同内容环境。只访问回环，不操作用户目录、系统安装或用户服务。

- 设置 `RNACOS_SDK_HOST=127.0.0.1`、`RNACOS_CONSOLE_HOST=127.0.0.127`。PID 88829 的 `lsof -nP -a -p 88829 -i4TCP -sTCP:LISTEN -Fn` 仅有 56063 和 56064，缺 56065。已产生 index、log_1、db_lock 和 ns_instance_meta。SIGINT 停止后修正控制台主机为 127.0.0.1，沿用相同数据，PID 88872 监听 56069、56070、56071，HTTP readiness 返回 OK。此实验只验证程序的写入时序及可重开性，首次失败时 Rust 如何拒绝再启动来自源码检查。
- 在新目录通过 `/nacos/v1/cs/configs?dataId=review&group=DEFAULT_GROUP` 写入 retained，读取 HTTP 200。SIGINT 后仅将 log_1 改名 log_2。再次直接启动，旧键读取 404，readiness 仍为 OK。两轮均复现，先后 PID 89076 → 89105、89421 → 89435。第二轮数据保留前后副本交主线核对。以上程序均已 SIGINT 回收。
- 在新的临时 HOME 和 FLYENV_DATA_ROOT 直接复跑主线已生成的两项测试产物 `flyenv_rnacos-d1386012122ab2c1` 与 `server-481e047546b25e81`，6 项单元与 3 项普通集成通过，2 项显式真实程序测试未在初审命令执行。覆盖跨进程热缓存、失败重试、文档冲突、日志轮转、启动快照、控制台回退、发行目录、摘要和修改随包 .env 后阻止删除。检查 `rnacos-regression.log` 的 wire 负例、43 个类型和 105 个方法、架构检查及 NSH 结果。没有另行编译、运行 UI 或执行系统包管理器。

## 原版与真实入口

- **R1、R2**。核对原版 `Rnacos/{Module.ts,Index.vue}`、fork 的版本探测与原生组合根、服务表。原版按 rnacos 加可选 v 解析，原生保留两至五段数字，实际安装按路径去重。确认治理类第 4 项、版本文字无额外切换行为、无有效选择时回退、目录批次和成功缓存。未将环境和别名写入、托盘、启动组 UI 及 MCP 消费判为本次通过。
- **R3、R4、R5**。核对原版 `Rnacos/Config.vue`、`Conf/setup.ts`、fork `Rnacos/index.ts`、`ServiceStart.ts`，以及 `043533fa` 的独占启动断言。[后端记录](../evidence/macos/rnacos-backend.md)含 0.8.6 三监听、启动环境覆盖、冲突时保留旧 PID、候选失败后恢复、同版异路径切换、旧世代重启拒绝和停机重开。初版配置首次按当前语言写入实际 data 注释，恢复默认则留空。运行中保存由公共控制器延迟 800 ms 并绑定世代。0.8.6 默认注入回环是原生适配，0.7.10 仍可能监听全部网卡，该版只核对禁止入站的探测记录。
- **R6**。原版 `b303f14f` 和 `043533fa:scripts/service-web-panel-test.ts` 核对的是读取 `rnacos.conf` 和端口解析。原版可见编辑和启动用 `rnacos.env`。原生运行实例由实际端口与进程身份决定，停止目标查询仍可兼容旧配置。两份日志由已选完整版本定位。对照 [原版七张图](../evidence/macos/original/rnacos/README.md)和 eBAwIEar 的七张截图，1200 × 800 pt、英语浅色。Web、暂停和重启仅在运行时可见，配置与日志内容对应，Static 四行及 Homebrew 一行。新版保留服务 PID、选中背景、搜索和刷新，日志换行、缩略图和工具位置有差异。两次实际启动 PID 85696、86271，端口 54997–54999，第二个窗口重读 retained 后停止。首轮 Error log 大小写和原版不同。
- **R7、R8**。核对原版 `416f6c7b`、`043533fa` 的在线缓存及安装状态同步断言、单公式查询和原版关闭 MacPorts 的开关。[来源记录](../evidence/macos/rnacos-static.md)含在线目录、校验、坏缓存重取及取消。原版自动加 tap，原生由用户明确确认。源码跟踪至 `ManagedArchiveSource`、`managed_zip`、`releases.rs`、`packages.rs` 和包管理器命令。程序身份和随包 .env 在删除前重查，单独保存的配置、数据与归档不在删除树内。核对当前原版 `scripts/service-start-diagnostics-test.ts` 的旧日志隔离与 `scripts/version-delete-test.ts` 的精确短语及换目录断言，未实际运行原版历史断言。

## 修订复验

- **R4、R5**。核对 `storage.rs` 与 `service.rs` 的修订内容（Git 对象 17dfd22、c0f6e6d）。在派生进程前为私有空目录登记身份，启动成功和观察到退出时再记录目录、索引及各日志段的身份和长度。已有库离线复用要求记录一致。活跃期间允许增长及新编号轮转，不能把原文件的简单改名认作轮转。受损文件不会被重写或删除。新测试 `first_listener_failure_can_reopen_only_the_same_initialized_store` 明确使用三端口及上述不可用控制台地址。
- 我用临时 HOME、TMPDIR 和 0.8.9 发行程序副本设置 `FLYENV_RNACOS_RETRY_BIN`，运行主线修订后 `server-481e047546b25e81 --exact first_listener_failure_can_reopen_only_the_same_initialized_store --ignored --nocapture`。56668、56669、56670 首次启动监听验证超时，未留下运行 PID 文件。修正地址后重新打开模块，PID 94937 写入并读取 retained。停机后改名、复制同内容但身份不同的文件、原地截断到 10 字节依次被拒。恢复原段后 PID 94950 再读到 retained。1 项通过，退出码 0，31.94 秒。另核对主线 `rnacos-real.log` 全部 6 项单元和 6 项集成通过，0.8.9 独立于本轮的另一次回归为 PID 92921、92958。未在长期写入中复现真实多段轮转或任意 Raft 损伤，不将文件身份检查等同于完整校验数据库。
- **R6**。前端 `Module.tsx`（Git 对象 199cbcb）在调用控制台查询前要求运行中、PID 存在且无控制操作。返回后等待状态刷新，再核对当前模块、程序路径、世代和 PID，任一失效即放弃打开。已核对首轮 Error Log 大小写修订。系统浏览器交互和进程退出同时点击未在实机触发。
- **R2、R7**。共享 `discovery.rs`（Git 对象 9d0d474）仅对受管根补认程序名加连字符，Cellar 保留公式筛选。R-Nacos 发布目录仍须通过 `owned_bin` 及收据核对。主线 `rnacos-platform.log` 的已有目录去重和深度测试通过。
- **R1–R3、R6、R7**。核对[普通窗口记录](../evidence/macos/rnacos-window.md)、`tests/ui/verify-rnacos.py`、bYZEW4zF 的 18 组通过步骤和补拍截图。PID 96479、96783 先后使用 56627、56628、56629。首窗新保存配置后启动 0.8.6，写入 retained。停服后通过真实目录和预置 0.8.9 包检验发布、程序版本、服务页可同时发现受管和原有外部程序。末尾多空格的短语禁止确认，返回并取消保留目录。再次打开输入框为空，精确输入 Force Delete 后删除受管目录，缓存摘要、原配置和外部程序不变。第二个窗口按原选择启动且可取回 retained。复拍含 Error Log、0.8.9 对应 Uninstall 及受管目标路径和确认框。
- **R8**。从隔离前缀读取单公式名，完整命令确认后隐藏终端，核对退出后的安装状态。首次取消不写标记，随后只添加一次 `r-nacos/r-nacos`，按 `r-nacos/r-nacos/r-nacos` 的完整名称安装和卸载，未发起 Homebrew search。首窗单公式名复制的是短命令。原生窗口没有 MacPorts 页，后端 `CatalogSpec::supports` 同时限制查询和变更。命令由私有模拟管理器接收，不能证明系统软件已实际安装。

## 仍未验证

0.7.10 真实在线请求、不同版本数据库互开、旧版数据导入、长期轮转、进程意外退出与浏览器竞争、运行中从窗口保存并等待重启、Finder 和文件面板、完整网络传输、系统 Homebrew 变更、Intel Mac 及签名包均不在本次通过结论。0.5.23 缺发布方 SHA-256，目前在目录中可见，安装会被拒。未宣称整个模块或 V1 已完整验收。
