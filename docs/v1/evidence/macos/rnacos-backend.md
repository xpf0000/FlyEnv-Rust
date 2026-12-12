# R-Nacos 已安装服务 · macOS 后端

[前审 R2–R6](../../reviews/rnacos-pre.md) 对照 FlyEnv c39c72d，原生基线 880b69f，模块实现 1c94219。仅覆盖 Rust 已安装服务。应用注册、侧栏、托盘、启动组页面、安装来源和视觉验收另记。

## 原版行为与适配

- R2 根据 `src/fork/module/Rnacos/index.ts` 使用 rnacos 程序和 r-nacos 公式名。沿用共享探索、目录批次和文件身份成功缓存，隔离探测运行 `--version`。按数字版本排序，同版不同路径保留，失败单列。独立测试进程重读同一缓存，成功探测只执行一次，失败探测两次，换包重新执行。
- R3 根据 494c7bfa、fork 的 initConfig 和 `static/tmpl/rnacos{,.zh}.env` 嵌入两份原模板。配置首次打开可按 zh 或 en 写入实际 data 注释，无安装也可读写。默认操作返回原模板，路径示例为空。保存由现有文档修订保护。先从服务启动时，若用户文件不存在则传空的私有快照，保留编辑器首次初始化语言。用夹具检查 `-e`、cwd、数据环境和编辑器随后初始化。
- R4 复核原版 ServiceStart、8a7d6544 和 `scripts/service-start-diagnostics-test.ts`。工作目录为程序父目录。传入 `-e` 加本次启动的 rnacos.env 私有快照，支持以首个等号分隔、后值覆盖、空行和整行注释。环境强制指向模块 data、私有 HOME 和 TMPDIR，保护监管进程的 PATH 并拒绝注入动态库等启动变量。错误只取本次 stderr 尾部，遮盖密码等敏感配置值。服务自身输出仍写入专属日志。启动成功要求实际进程、所有 TCP 端口归属、HTTP readiness 返回 200 OK，以及可识别的数据文件。
- R5 复用 OwnedService 和专属进程组。根据实际 PID 登记 rnacos.pid，已就绪目标使用 SIGINT，等待上限 10 秒。切换前检查程序、配置、数据、PID、日志和候选端口，启动失败后重核旧计划恢复。显式操作、保存重启和关闭沿用共享意图检查。无关 PID 不用于发信号。
- R6 复核 b303f14f、`ServiceWebAddress.ts` 和历史 043533fa 的 `scripts/service-web-panel-test.ts`。已扫描且选中的停止目标可通过 consoleUrl 查询 rnacos.conf 首个匹配值，兼容引号和空白，缺失或非法回退 10848。运行时只返回所属目标已核实的回环控制台地址，避免打开遗留配置指向的其他服务。按 `Rnacos/Logs.vue` 以选中完整版本定位 out 与 error，测试覆盖轮转、旧游标拒绝清空和符号链接保护。

## 私有实测

使用已安装的 macOS arm64 发行程序副本。测试指定独立 HOME、FLYENV_DATA_ROOT、临时工作目录和随机回环端口。未安装、编译或改写第三方程序，没有操作用户服务。

- 0.8.6 未明确指定主机时注入 RNACOS_SDK_HOST、RNACOS_CONSOLE_HOST 为 127.0.0.1，显式配置保留。与原版默认值存在差异。首次独立探测 PID 75942 的三个 IPv4 TCP 监听均为回环。HTTP 61492 的 readiness 返回 200 OK，控制台 61494 的 /rnacos/ 返回 302，gRPC 61493。单独验证控制台与 HTTP 共用 63129 时返回 200。两版未指定 gRPC、控制台端口时各按 HTTP 加 1000、2000 推算。
- 0.7.10 可扫描。仅在 macOS sandbox-exec 禁止入站的进程中验证启动。即使明确设置两项 HOST，程序仍尝试将三地址绑定到 0.0.0.0，随后因 PermissionDenied 退出。旧版保留原版启动入口，实际使用可能监听全部网卡。本次没有放开该限制，旧版在线请求和 0.7.10 与 0.8.6 间的数据库互开尚未验证。
- 0.8.6 中环境 RNACOS_DATA_DIR 覆盖文件内的其他路径。实测创建 data/index、log_1、db_lock 和 ns_instance_meta。SIGINT 后重启，数据目录和 index 的设备号、inode 保持。登记目录和 index 身份，重开核对 Raft 索引、编号段存在与文件前缀，拒绝链接和未登记的非空数据。仅验证必要文件和归属，未校验任意内部损坏或执行迁移修复。
- 0.8.6 模块回归在 HTTP 54694、gRPC 54695、控制台 54696 启动 PID 83155。通过 /nacos/v1/cs/configs 写入 retained。PID 文件异常、数据目录夹带链接和候选端口占用均保留原进程。故障候选退出后恢复 PID 83204，同版异路径切换到 83216，按保存世代重启到 83229，旧保存和错误目标停止被拒。停服后移走 index 或 log_1 均阻止空库重建，复原后以具名目标重开 PID 83249，可读回 retained。关机后三个端口均不可连接。

## 复验

设置 FLYENV_RNACOS_BIN 为 0.8.6 和 FLYENV_RNACOS_LEGACY_BIN 为 0.7.10 的本地可执行文件路径，执行 `cargo test --locked -p flyenv-rnacos -- --include-ignored --nocapture`。2 项单元和 5 项集成测试通过，集成测试 6.95 秒。首启夹具使用默认端口作短暂预检，须确保 8848、9848、10848 空闲。

模块 fmt、Clippy 全目标禁止警告、ohmyrust audit 100/100、迁移检查含七项自测通过。独立工作树运行 `python3 scripts/check-architecture.py` 检出尚未接线的 rnacos 与基线 Consul 的 versions 差异，须由集成主线复验。
