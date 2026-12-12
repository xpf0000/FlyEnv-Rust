# PostgreSQL 旧状态查询与新实例的收尾边界

2026-12-12，macOS 15.0.1 arm64，Rust 1.100.1。原版固定 `c39c72d`，新版失败基线 `cbcefb0`。前置审查中已核对 `PG-LIFECYCLE`、`PG-STOP` 和 `PG-DIAG`。原版 `src/render/core/Module/Module.ts::onItemStart` 等待前一实例停止，`src/fork/module/Postgresql/index.ts::_stopServer` 保护停止期间产生的新 PID 登记。历史 `a64eb084`（#896）修复旧实例已退出时被错误停止阻断的情况，`b7cd3eca` 保持同一次停止的发现快照。新版保留已审查的一次一个受管进程及准确身份契约。[独立前审](../../reviews/postgresql-pre.md) · [既有独立后审](../../reviews/postgresql-post.md)

以普通用户在两份临时数据库中用真实 Homebrew PostgreSQL 17.10 和 18.4 建库。通过固定快停命令停掉夹具自己的 postmaster，再在隔离 Git 归档加一次性同步点，使旧状态请求在观察到进程已退出之后暂停。应用经正常 AppContext 启动新实例，真实 psql 可读回原标记。恢复旧状态请求后，旧实现错误地清除了新实例的目录和网络身份，正常 Restart 报 `inUse`。此时实时 SQL 仍成功。

修正沿用 PostgreSQL 已有的服务操作锁。常规状态读取在当前操作进行时只返回观察结果，旧实例的清理由持锁的操作负责。状态读取接管清理前加锁重新观察当前进程。清理 pgAdmin 时释放进程观察锁，并保留要收尾的目录身份直到清理成功。应用的服务启停、配置写后重启和退出均使用同一流程。

| 实测 | 结果 |
| --- | --- |
| 模块回归 `status_leaves_retirement_to_the_in_flight_service_operation` | 旧实现退出 101，实际清除了在途操作拥有的目录。修复后通过。 |
| 插入同步点的双真库实验 | 修复前，SQL 可读但 Restart 返回 `inUse`，测试退出 101。修复后，同一顺序下 SQL 和 Restart 均成功，重启后仍读到同一数据，测试退出 0。 |
| 未加同步点的生产路径回归 | 两版建库、失败保留、独立 SQL、正常切换、未提交事务回滚、旧 PID 拒绝和重开回收，1/1 通过。 |
| PostgreSQL 模块和静态检查 | 单元 3 项通过，两项依外部软件的 pgAdmin 用例按前置条件跳过。该模块全目标 Clippy、fmt、架构运行时、架构负例及迁移清单通过。 |
| macOS 锁定 Rust 工作区 | 229 项通过，61 项按前置条件跳过，共 140 个目标，退出 0。 |
| 固定原版回放 | PostgreSQL 启动诊断、停止规划、文档身份和真实两库各自的数据保留通过。原版驱动的隔离测试另行复跑了 `pg_upgrade --check` 与 `--copy`，执行结果与第一次前审一致。 |
| 正常 AppKit 窗口 | 使用含本次修订的 `App.tsx` 后端，在两个正常窗口通过 24 段独立操作，退出 0。复查了配置写后重启、重开并读取两个数据库、端口被占时保护正在运行的 18.4、释放端口后直接切换到 17.10，最终回收实际进程。 |
| pgAdmin 相关回归 | 真实 PostgreSQL 的 IPv4 监听所有权拒绝 1/1。另一项需要本地 9.17 完整依赖，首次预装因 jsonformatter 仅提供源码包而失败，允许源码构建后再次尝试在下载阶段超时。该次未运行完整双版本面板用例。 |

```sh
cargo test --locked --offline -p flyenv-postgresql --lib
FLYENV_TEST_PG_CTLS=/opt/homebrew/opt/postgresql@17/bin/pg_ctl:/opt/homebrew/opt/postgresql@18/bin/pg_ctl \
  cargo test --locked --offline -p flyenv-application --test postgresql_service -- --include-ignored --test-threads=1
cargo clippy --locked --offline -p flyenv-postgresql --all-targets -- -D warnings
python3 tests/ui/verify-postgresql.py \
  --pg-ctl /opt/homebrew/opt/postgresql@17/bin/pg_ctl /opt/homebrew/opt/postgresql@18/bin/pg_ctl
```

前两次 AppKit 运行在冷编译期间超过等待窗口的上限，尚未启动窗口。复用已完成的临时宿主编译后，生产窗口脚本通过，随后清理 Rust 与 NSH 临时输出。同步点仅用于隔离副本的可重复调度，产品路径与已提交的模块用例直接检验操作作用域。本次新增修订的独立复核仍待代理服务可用。随后使用含该修订的签名集成包复验两版持久化、重开、切换及正常回收。[macOS 集成包](release-preflight-1044e6e.md)

Linux arm64 准备包含该修订的 `service.rs`，SHA-256 `c72a4891e414fa89d1a2a216a060cc68e0c2ba742776e819a9d88fce0df2b5db`。从 PostgreSQL 官方核对 17.10 和 18.4 源码，启动隔离 CoreOS 虚拟机并传入源码与锁定依赖。固定 Debian Rust 镜像拉取 490 秒仍未完成，测试未开始。该项保持 NOT_RUN，虚拟机与其资料已回收。[PostgreSQL 17.10 下载](https://www.postgresql.org/ftp/source/v17.10/) · [PostgreSQL 18.4 下载](https://www.postgresql.org/ftp/source/v18.4/)

后续改用已核验的 Debian bookworm-slim arm64 与 Rust 1.100.1 分发文件。补齐 Perl 后，两版官方源码均成功构建并打印出 `pg_ctl` 版本。Rust 启动时把相对 vendor 路径解析到了隔离工程的上一级，退出 101，尚未执行 PostgreSQL 测试。用户随后确认本次只验收 macOS，停止 Linux 复测并回收隔离机器和临时输入。此段为历史记录。[任务边界](../../GOAL.md)
