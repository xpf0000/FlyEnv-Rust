# PostgreSQL 服务、数据目录与大版本升级前审

审查基线为原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 工作树基线为 `579a390`。本次准入范围为已安装 PostgreSQL 的发现和选择、一个受管前台服务、按 major 保留数据库及其配置和日志。PostgreSQL 引擎允许两个 profile 同时运行；固定版 FlyEnv 的模块明确采用单活动版本，此处应保留其切换行为。

## 固定版契约

| 行为 | 上游入口与实际约束 | 原生验收 |
| --- | --- | --- |
| PG-INSTALLED | `src/fork/module/Postgresql/index.ts::allInstalledVersions` 探测 `pg_ctl --version`， Unix 加自定义目录及 MacPorts `/opt/local/lib/postgresql*/bin/pg_ctl`，Windows 用 `pg_ctl.exe`。去重、排队探测和版本排序沿用共用逻辑。Brew 查询版本 formula，Port 查询 PostgreSQL 描述及该工具，Windows 压缩包落在 `postgresql-<version>/pgsql/bin`。 | 用两套真实工具的完整可执行路径选择。兄弟 `postgres`、`initdb` 或 `pg_ctl` 缺失、工具身份失效时给出原因；有效版本独立保留。源目录与包管理写操作另验。 |
| PG-PROFILE | `PostgreSql/{Index.vue,setup.ts,aside.vue}` 默认 `PostgreSqlDir/postgresql<major>`，用户指定目录按当前 `version.bin` 持久化在 `flyenv-postgresql-storage-dir`。目录选择器在任一版本运行时禁用。侧栏将同一目录传给 start 与 stop。| 默认同 major 的不同补丁复用原数据库，不得因重新扫描分配空库。自定义目录、默认目录、选中的可执行文件、运行时使用的目录分别验证；允许访问外部目录需要用户授权和文件身份校验。首段可仅准入应用受管根并明确此边界。 |
| PG-INIT-DOC | `_startServer` 在已有 `postgresql.conf` 时直接启动；仅在目录不存在或为空时初始化。Unix 运行兄弟 `initdb -D <dir> -U root --locale=<locale> --encoding=UTF8`，Windows 用 `initdb.exe`，补写 locale。首次复制 `postgresql.conf.default`。非空目录缺配置直接报错。 `root` 是数据库角色，initdb 由普通 OS 用户执行。 | 识别 `PG_VERSION`、控制文件与配置的不同缺失状态，初始化中断不能重试覆盖已有字节。默认副本只在成功首建时发布。原 `Config.vue` 和 fork 的文件清单只看默认路径，但 `Logs.vue` 跟随自选目录；原生三者须解析同一个 profile，保存/清空/重载绑定原目标并核验版本或文件身份。 |
| PG-LIFECYCLE | `App.vue`、`PostgreSql/Module.ts`、`core/Module/Module.ts::onItemStart` 确认 `isOnlyRunOne`。开始另一行时等待旧版成功停止再换行。Unix 前台兄弟 `postgres -D <dir>` 的 stdout/stderr 均进该目录的 `pg.log`。Windows 使用 `pg_ctl -D … -l … start` 再查实际 postmaster。 | 运行身份取自被监管进程与实际数据目录。用本地 libpq/psql 握手及读取目标身份判就绪；连接失败、另一实例占据 endpoint、切换时停止失败都须保留可判别错误。服务页、侧栏和组入口共用同一 owner，停止或退出后重开仍读到本库。默认配置中的端口应保留，测试使用私有 socket/端口。 |
| PG-STOP | `planPostgresStop` 和 `_stopServer` 的 Unix 原生停止只在登记 PID 与精确 `postgres -D <dir>` 根一致时调用。冷启动和确已消失的记录跳过 native stop；不匹配的存活实例报错。发现复用本次请求进程列表；退出确认重新查询、核验登记，macOS 等共享内存释放。Windows 另查完整 exe、数据目录、进程身份，调用 `pg_ctl stop -m fast -w -t 10`。 | 原生按实际子进程、generation 和目录停止，核对原进程/回收结果。外部 postmaster、另一数据根、重用 PID、后写入的登记要保留。已停止的 owner 等幂，未确认不能谎报退出。 |
| PG-DIAG | `startupDiagnosis.ts` 与 `scripts/postgresql-startup-diagnosis-test.ts` 聚焦 Windows。只追本次启动偏移之后的有限日志。绑定权限、地址占用、数据版本不兼容、权限、锁冲突在有证据时保留原文，不把旧日志或就绪后的客户端错误当成本次原因。Unix 保留当前前台进程的 stderr。 | 准备已带旧 FATAL 的日志，确认本次失败只归因于本次进程/新增内容，读取失败时返回实际错误和日志位置。 |
| PG-UPGRADE | 固定版数据库 UI、fork manager、历史服务诊断没有提供 `pg_upgrade` 或 `pg_dumpall` 数据升级操作。选择或安装新 major 沿用它自己的数据目录；显式把旧 PGDATA 交给不兼容二进制会失败。 | 独立保留旧 major；切换、重选、刷新或安装升级不得暗中转换、清空或改名旧库。真正的跨 major 数据迁移独立立项，必须验证新集群读写、新版本设置和旧集群可恢复。 |

`PostgreSql/Index.vue` 的 `AppModuleSetup('nginx')` 是独立发现的初始页签误用。新 UI 应按 PostgreSQL 当前选择决定 Versions 或 Service。行内扩展、pgvector、平台专用包来源与 pgAdmin 的安装、SSO/浏览器、Python 兼容性、独立 stop/随服务联停和多份日志均有独立消费方。单服务验收不能覆盖这些入口。

## 原版历史断言

- `a64eb084` 修复 #896，数据库本来已停时无条件执行 `pg_ctl stop` 会阻断冷启动。`b7cd3eca` 保留同一停止请求的快照复用。最后含测试的版本可由 `git show 885e2c2b^:scripts/postgresql-stop-plan-test.ts` 提取。本次在固定版源码上回放了 6 类身份输入及两项接线/查询断言。
- `20d92201`、`f42a8401`、`e75432e2` 先后限制错误来源、归属和读量。固定版诊断脚本在本机通过 12 项。该套 Windows 日志输入在 macOS 执行，Windows 真实进程仍待测。

## 两个实际 postmaster 及升级结果

在 macOS arm64 以普通用户使用已有 Homebrew PostgreSQL 17.10、18.4。运行下列脚本，从原版 Git 对象解出固定源码和历史测试，读取本地既有 node_modules。数据、日志、socket、升级输出和 HOME 置入本次临时目录，结束回收。

```sh
python3 tests/parity/verify-original-postgresql-profiles.py \
  --original-checkout ../FlyEnv \
  --old-bin /opt/homebrew/opt/postgresql@17/bin \
  --new-bin /opt/homebrew/opt/postgresql@18/bin
```

1. 固定版 Manager 返回 `postgresql17/postgresql.conf` 以及服务/pgAdmin 四项日志。受管候选目录已有哨兵文件、缺配置时，实际启动入口报错，哨兵保持。
2. 两个真实前台 postmaster 按原版 Unix 初始化参数建立独立集群。隔离用例通过 `-k/-p` 强制私有 Unix socket，并关闭 TCP。各版真实 psql 读出自己的 `server_version`、`data_directory` 和测试行。停 18 后，在 17 的在用 endpoint 上重启 18 会失败；17 继续返回原行。
3. 以 18 二进制直接启动已停止的 17 数据根得到 `database files are incompatible with server`。随后重新启动 17 仍读回原行。本机 17 默认 data checksums 为 off，18 默认为 on。
4. 在另一个空目标进行真实 `pg_upgrade --check`，校验和不匹配时确实失败。以 `--no-data-checksums` 初始化本次新目标后，`--check` 与 `--copy` 均成功。用 18 查询升级所得表并更新该行，同时用 17 查旧库仍为原值。第三座独立原生 18 库重开也保留自己的行。该结果限定为这两个具体版本与简单表，扩展、collation、tablespace、复制槽、大库磁盘预算、失败重试和正式前端均须另验。

**裁定** 允许实施 Unix/macOS 首段安装表、单活动服务与多 major 的持久数据目录。新实现须由生产路由和实际窗口再验证，升级数据操作与系统软件包升级分别验收。
