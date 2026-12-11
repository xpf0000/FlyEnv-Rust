# PostgreSQL 17 与 18 的受管服务

本段在 macOS arm64 通过应用注册路由运行 PostgreSQL 17.10、18.4 和各自的 psql。已安装表、目录偏好、单个前台 postmaster、配置、日志及数据持久化获后端验证。对应的固定原版方案、跨大版本 `pg_upgrade` 实验与历史回归见[服务前审](../../reviews/postgresql-pre.md)。

## 生产接口

- 模块 `postgresql` 在 Unix 注册 `installations/service/check/config/logs`，版本偏好走标准 `postgresqlPreferences.get/save`。探测已安装的 `pg_ctl --version`，保留同包 `postgres`、`initdb`、`psql` 的文件身份，使用前复核。首次扫描不会代用户选择。正常服务切换允许一个活动的 postmaster；组的 `startVersion` 可以使用已验证的另一行并保留页面偏好。
- `postgresql.ext.dataProfile({bin?})` 返回 `{directory,defaultDirectory,customRoot}`。`setDataProfile({bin,directory?,target?})` 将用户选择保存在模块数据根的 `data-profiles.json`。省略目录恢复默认。此实现接收 `customRoot/<目录名>` 内的空目录或本模块、同数据格式所创的集群。任何实例运行时禁止更改。外部既有数据库导入仍待授权/迁移流程。
- `postgresql.ext.documentTarget({bin?})` 返回 `{major,kind,socketDirectory}`。配置和默认文件通过标准 `target: kind`；日志和清空用 `kind`。保存 revision 同时绑定工具、版本、数据目录及文件内容。`postgresql.ext.initialize({bin?,target?})` 显式首建，可在占用默认端口的机器上先设端口再启动。默认首次服务启动也会初始化。单独读配置不创建数据库。绑定的 `target` 用于拒绝确认期间同一行换目录的旧请求。
- `postgresql.check({bin})` 用已选引擎的 `postgres -C port` 检查实际配置；首次读/检查配置前须初始化。服务默认使用 5432、loopback 及应用会话私有的 0700 socket 目录。socket 上同一用户可用 `psql -h <socketDirectory> -p <port> -U root -d postgres`。TCP HBA 要求 SCRAM；initdb 不预设数据库密码。运行所有权来自受管进程回执、postmaster.pid、私有 socket 上 SQL 返回的完整版本和实际数据目录。
- `stopVersion` 拒绝另一行，`restartSaved` 核对实际 bin 与 generation。监督器向自己的实际 postmaster 发送 SIGINT（PostgreSQL fast shutdown），等待活事务断开、回滚及 postmaster 退出。退出不会删除持久集群。对已停止 profile 的残留登记，先用对应工具只读确认，允许 postgres 自身执行共享内存/锁复核；未知/存活登记保留。
- 原生保存和启动支持端口、loopback 监听、常用内存/连接/时间/语言配置，保存前用真实 postgres 校验。未支持的 include、数据/日志重定向、可执行钩子、恢复或 ALTER SYSTEM overrides 返回诊断。系统包管理、原有外部数据库、tablespace、复制配置、pgAdmin、扩展、跨 major 自动转换和 Windows 服务保留独立工作范围。

## 实测

```sh
export FLYENV_TEST_PG_CTLS=/opt/homebrew/opt/postgresql@17/bin/pg_ctl:/opt/homebrew/opt/postgresql@18/bin/pg_ctl
cargo test --locked -p flyenv-postgresql -p flyenv-application --lib --test postgresql_service -- --include-ignored
cargo clippy --locked -p flyenv-postgresql -p flyenv-application -p flyenv-platform --all-targets -- -D warnings
python3 scripts/check-wire.py --self-test
python3 scripts/check-architecture.py --self-test
```

两个真实服务先后由同一 AppContext 运行，psql 在各自 profile 创建、写入并查询同名表。先在 18 打开未提交事务，再切换到 17；18 的客户端随 fast shutdown 断开；重开 AppContext 后该行仍为提交前值。18 的自定义目录、所选 bin 和 17 的数据库各自持久。另测占用监听端口时返回本次 FATAL、过期 revision、配置真实解析拒绝、错误 major、活着的陌生 PID、残留死 PID、指向外部的链接、已换选的日志清空、错误版本停止、重复的定时重启及关闭时 PID 清理。测试使用本次临时目录和临时高端口。

后端单元与生产路由的数据库用例、Clippy、Wire 负例及架构负例均通过。当前隔离树运行架构 runtime 对照会报告 Rust 已注册 PostgreSQL、TS 模块尚未注册；正式前端集成时重跑。整个服务流程在 macOS 运行。Linux 和 Windows 尚无实机结果；本段未覆盖 NSH 页面及窗口交互。
