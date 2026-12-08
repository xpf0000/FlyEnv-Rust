# A0 · Rust 回归基线

本轮在 macOS 15.0.1 arm64 上检查 FlyEnv-Rust `679d43e76334b5a41e18682ae73b8e6fc83e3aa7` 和相邻的 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。两个提交均与本轮 Review 引用一致。Rust 源码及用户的原版工作区保持原样。仓库检查开始时已有本轮任务文档及正在采集的 A0 证据。

## 可复现环境

使用 rustup stable 的 Rust/Cargo 1.100.1、Clippy 0.1.100、rustfmt 1.11.0、ohmyrust 0.2.1。令 `$HOME/.cargo/bin` 位于 PATH 首位，`RUSTUP_TOOLCHAIN=stable`，`CARGO_BUILD_JOBS=2`，`CARGO_INCREMENTAL=0`，`CARGO_TARGET_DIR=$PWD/target`。RUSTC_WRAPPER 未设置。实际后台工作流使用单独的临时 FLYENV_POC_HOME，Nginx 用例还各自建立临时数据根和回环端口。Homebrew 忽略用例仅读取版本。完整环境与 Cargo 成员可查 [工具版本](evidence/A0/rust-environment.txt) 和 [Cargo metadata](evidence/A0/cargo-metadata.json)。每次命令的 argv、退出码、耗时与起始 UTC 时间在 [命令记录](evidence/A0/rust-commands.jsonl)。

## 实际依赖边界

当前工作区含 `ext/flyenv-native`、`crates/nginx`、`crates/terminal`。native extension 在 `lib.rs` 中识别字符串路由、反序列化 JSON、选择数据根，并持有 Nginx 单例、NSH 回调及阻塞任务调度。Nginx 实例同时持有进程、下载、目录锁及文件读写锁。Terminal 目前把 PTY 生命周期、Homebrew 参数构造与共享状态放在同一个包。Terminal 的原生 VT 模拟器测试显式使用 `nsh-base` 作为 dev-dependency，运行时的业务不需要该依赖。这一区别要保留在架构检测和测试迁移中。

## A4/A5 拆分依据

| 具体边界 | 两侧已经存在的真实行为 | 可落地的拆分及回归 |
|---|---|---|
| 文件和日志 | PoC `files.rs` 将编码、换行、revision、同目录原子替换、日志开头/游标/轮转和路径合在一起。旧 `Nginx/index.ts::getConfigFiles/getLogFiles` 使用固定 common 相对位置；Redis 以大版本选择 conf/log/db，且有单独的 Commander 日志。 | 模块返回受管目录和允许的文件标识。文件执行器接收已验证的目标和 revision，返回具名 Snapshot；日志执行器接收有类型的 Cursor 并返回 Chunk。保留已有 UTF-16、BOM、权限、两次 revision 校验、内部软链保留/越界拒绝、日志硬链接拒绝、64 KiB 上限及跨块 UTF-8。Nginx 的 common、access/error 和 Redis 的主版本策略留在各自模块。 |
| 进程 | 旧 `Base::startService` 依次处理停止、启动、保存与登记 PID；`shared/ServiceProcessIdentity.ts` 查创建时间及归属；`main/core/ServiceProcess.ts` 用 generation 拒绝迟到的旧结果。Nginx 带 `-t/-g/-p`、PID 文件和 Unix QUIT。Redis 的 Unix 入口使用配置参数；Windows 特例可能自行 daemonize，Commander 的生存期不同于 Server。 | 将“持有 Child/受控看护、EOF、退出码、并发互斥、截止时间”交给进程监督器。模块提供参数数组、cwd、预检、就绪判据和停机策略，状态来自实际进程。对不同服务退出信号及 Windows 原生停止保留策略回调。Nginx 保留真实配置预检、验证 PID 和 stderr；Redis 切片使用自己的前台配置及 PING/PONG。测试宿主骤停、错误身份无操作、并存服务互不影响，以及旧操作不得注销新一代。 |
| 发现与目录 | 原 `fork/util/Version.ts` 搜索可执行文件、PATH、Cellar、自定义目录并去重，`module/Version/index.ts` 汇总查询。原 `ManagedVersionDirectory.ts` 复核目录及可执行路径的规范化归属；当前 PoC 扫描范围与可删除范围本已分离。 | 平台层提供 PATH/Cellar/canonicalize；模块提供候选名、版本探测 argv 和解析器。扫描结果可包含只读外部二进制，安装和删除仅接受本模块受管前缀中的记录。保留归属标记、确认及运行中拒绝。 |
| 下载和安装 | `Base::_fetchOnlineVersion/installSoft` 共用传输行为；Nginx 和 Redis 分别决定目录/包结构。PoC 的 `download.rs` 已有 cancel、size、stream、verify、install、publish 多阶段，在 rename 后保留清理警告。 | 公共任务负责序号、进度、取消、字节、未知长度、不变请求和一次终态；下载器写同盘暂存并校验规定摘要；archive 提供有界文件/目录提取。模块提供可信地址、签名/校验策略、可执行权限映射、根目录布局、版本验证后才允许发布。Nginx 的 GitHub 历史指纹、真实限流回退及 nginx.org ASC 留在 Nginx。保留二次检查、原子 rename 和提交后清理失败的部分成功；验证取消后可重试。 |
| PTY 与 Homebrew | 原 `Brew/index.ts` 提供 formula 快照，`HomebrewOperationCoordinator.ts` 持有预览、单一执行、运行目标、终态及后置刷新；`NodePTY.ts` 负责终端。当前 `terminal/command.rs` 和 `brew.sh` 把 Nginx formula 与通用会话编排混在一起。 | PTY 接受 `CommandSpec`（程序、独立 argv、cwd、env、尺寸）及获取/恢复/关闭会话；包管理 provider 决定可执行的固定命令、formula 白名单、互斥、用户确认和结果分类。先生成受信参数再交给会话。普通 shell 的交互输入不作为特权 API。 |
| 协议和退出 | 原 `fork/BaseManager.ts` 区分进度和终态；`ForkPromise.ts`、`ServiceStop.ts`、`ServiceLifecycle.ts` 允许本代精准收尾。当前 Nginx `Backend::dispatch`、Terminal `dispatch` 和 native extension 反复读写 JSON，均有自己的所有者。 | 在 A5 组合根将模块元信息和可选 Service/Version/Config/Logs capability 登记一次。路由边界只反序列化一次，保留现有前端契约和错误码。每服务/任务/会话有自己的所有者及锁。退出先停止接纳操作，取消并回收任务、停本代服务、关 PTY、汇总必要失败再释放根锁。NSH adapter 保留 blocking、在正确 engine 上交付回调及 Stop 取消订阅。 |
| 特权 | `fork/Helper.ts`、`shared/AppHelperCheck.ts`、`helper-go/contract/helper-contract.json` 有固定方法、参数、平台、版本/健康和认证要求。此提交的 `AppHelperCheck.ts` 将 `HelperVersion` 定为 50，Windows 还核验 SID、实例与计划任务身份。Darwin 关闭通用 root 执行，Linux 低端口/归属查询是独立能力。 | 本轮设计有版本的 Rust client 边界；真实实现仍以普通用户、隔离高端口运行。错误透传，不借 stop/cleanup 或发现异常触发提权、安装 Helper 或对旧服务发送信号。 |

上述结构是迁移计划。A4 先转移一个真实消费者和该能力的独立测试，再移动下一个；A5 的 registry 要覆盖重复 ID、未知命令、非法请求、订阅解除、并发与退出失败。保留 Nginx 完整组合测试作为回归，Redis 验证不同模块的路径、进程和结果能够独立运行。

## 工具扫描结果

`ohmyrust doctor` 退出 0，核心工具满足要求，显示 19 项可选工具 degraded。根目录 audit 退出 0，报告 warn、score 0；42 项均为 `.nsh/rust` 生成的 runner 中的 ALLOW_WITHOUT_REASON。附加运行 `ohmyrust audit --cwd "$PWD" --exclude .nsh,target --json`，手写 Rust 范围 score 100、0 findings。报告保留两个口径。deps 读取根锁文件，299 个包，15 个名称对应多个版本。[doctor](evidence/A0/ohmyrust-doctor.json) · [完整 audit](evidence/A0/ohmyrust-audit.json) · [手写部分](evidence/A0/ohmyrust-audit-authored.json) · [deps](evidence/A0/ohmyrust-deps.json)

## Rust 与原生后台工作流验收

| 命令 | 退出码 | 本机结果 |
|---|---:|---|
| `cargo fmt --all --check` | 0 | 格式符合，工具无输出。 |
| `cargo check --workspace --locked` | 0 | 工作区编译检查通过。 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | 全部 target 无 Clippy 错误。 |
| `cargo test --workspace --locked` | 0 | 19 项通过，4 项需要环境的测试按原规则忽略。 |
| `cargo test -p flyenv-nginx --locked --test workflow -- --include-ignored --nocapture` | 0 | 7 项通过。真实 Nginx 1.28.0 在传输 1,371 B 后取消，重试接收 1,825,696 B。PID 10825 通过 HTTP 与日志断言，之后停止并移除本次安装。还验证真实进程异常退出、单个宿主退出清理、保护既有目录、配置冲突、日志轮转和有界尾读。 |
| `cargo test -p flyenv-terminal --locked -- --include-ignored --nocapture` | 0 | 2 项单测、5 项集成通过；PTY 执行 Homebrew 7.0.17 的只读版本查询，以及 UTF-8/ANSI、Ctrl+C、resize、退出码和前台作业回收。 |
| `ohmyrust gate --cwd "$PWD" --strict --json` | 2 | static_audit 因 NSH 生成 runner 的上述 42 项警告失败。fmt、clippy、test、deny、machete 分项均通过。完整严格 gate 状态为 fail。 |

[检查输出](evidence/A0/cargo-check.txt) · [Clippy 输出](evidence/A0/cargo-clippy.txt) · [默认测试](evidence/A0/cargo-test.txt) · [Nginx 真实工作流](evidence/A0/nginx-workflow.txt) · [终端工作流](evidence/A0/terminal-workflow.txt) · [严格 gate](evidence/A0/ohmyrust-gate.json)

ohmyrust 0.2.1 的顶级 `--help` 返回命令帮助；对 doctor/audit/gate/deps 传入 `--help` 实际执行相应子命令，故帮助记录中含一次默认非 strict gate。验收使用独立的显式 strict 运行。Cargo/Rust 和 ohmyrust 帮助的实际调用输出见 [CLI 帮助记录](evidence/A0/rust-tool-help.txt)。

本基线验证当前 macOS arm64 的 Rust 行为。Windows/Linux 平台及 AppKit 前端由独立 Gate 证据覆盖。后续以真实动作、错误码、旧数据和退出清理进行前后对照。生成 runner 告警保留在整体口径中，便于 A4/A6 复核。
