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

```sh
cargo test --locked --offline -p flyenv-postgresql --lib
FLYENV_TEST_PG_CTLS=/opt/homebrew/opt/postgresql@17/bin/pg_ctl:/opt/homebrew/opt/postgresql@18/bin/pg_ctl \
  cargo test --locked --offline -p flyenv-application --test postgresql_service -- --include-ignored --test-threads=1
cargo clippy --locked --offline -p flyenv-postgresql --all-targets -- -D warnings
```

同步点仅用于隔离副本的可重复调度，产品路径与已提交的模块用例直接检验操作作用域。本次新增修订的独立复核仍待代理服务可用。既有 macOS 预检包构建于此前的源码，需要在候选构建中包含此修订。
