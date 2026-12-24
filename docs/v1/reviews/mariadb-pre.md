# MariaDB 独立前审 · macOS arm64

Reviewer /root/pre 先在相邻 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c（clean）独立调查并发送行为清单，再对照 FlyEnv-Rust 9cab0963、主清单和既有 [普通服务](../modules/mysql-family.md) 范围。高风险前审通过，可以进入实现。本次只核源码、历史和测试断言，未运行服务、包管理器、窗口或原版测试。独立 mariadb-cluster 插件、Windows ZIP 和 Windows 专属依赖提示不属于本轮。

## 原版发现与对表

- **mariadb.entry · DELTA**。src/render/components/MariaDB/{Module.ts,aside.vue,Index.vue} 注册 dataBaseServer 第 7 位、30px 图标、导航与开关事件分离、禁用原因、全局启停与托盘。checkVersion 和 fetchInstalled 后初始化管理记录。正式窗口从侧栏到 mt-3 单选组依次核对服务、版本管理、配置、日志、慢日志。服务左侧 29px phpMyAdmin、600ms 提示、行菜单 SetUp 管理。核对中英文浅深色、800 和常规宽度、空表、扫描与运行中、滚动焦点、弹窗取消。当前 MySQLFamily/Module.tsx 的 mysql 条件遗漏 MariaDB 入口，接入时保留现有运行实例 socket 信息或说明替代位置。
- **发现和切换**。src/fork/module/Mariadb/index.ts 的 allInstalledVersions 查自定目录、本地和 MacPorts 的 mariadbd-safe，用同目录前台 mariadbd -V 去重、排序、保留版本错误。Rust 直接识别真实引擎时保持供应商隔离，MySQL 扫描排除 MariaDB。检查非当前行悬停可启动、稳定运行与操作中分离、切换旧停失败不启动、迟到请求不覆盖新实例。043533fa:scripts/module-lifecycle-single-flight-test.ts（885e2c2b 删除）含等待所有停止的断言。消费者含引导、侧栏、托盘、开机与退出，AI/Fn/Mariadb.ts 使用已选或可用版本，main/core/MCPContextResolver.ts 读取实例配置、端口和数据路径。核对受影响契约即可。
- **mariadb.packages · NEW**。官网 https://mariadb.com/downloads/ 。brewinfo 查询 mariadb 与 mariadb@数字版本。portinfo 过滤 mariadb-数字版本、描述和 ≥10.5，检查 lib 下 mariadbd-safe。此下限不套给 Brew 或本地扫描。ModuleMacportsItem.ts 和 VersionManager/port/setup.ts 同增删 -server。核对列表排序、刷新、操作终端、取消、离页重挂、失败与安装状态重扫。Mysql/MacPortsResources.ts 在缺本地 share 时建立用户目录资源视图，复制完成才可初始化，不能因此扩大系统写权限。
- **mariadb.common · DELTA**。Config.vue 依当前 X.Y 的 my-X.Y.cnf 使用 [mariadbd]，后端兼容 [mysqld]。原文与常用设置的启用、移除、socket 引号、500ms 联动涉及 port、socket、key_buffer_size、query_cache_size、tmp_table_size、innodb_buffer_pool_size、innodb_log_buffer_size、sort_buffer_size、read_buffer_size、read_rnd_buffer_size、thread_cache_size、table_open_cache、max_connections。核对立即保存、换版防串写、其他节和注释不变、运行值与受管路径限制。Logs.vue 原版共用 error.log、slow.log。
- **mariadb.accounts · NEW**。Mysql/Manage/index.vue 抽屉绑定点击行，运行就绪重查、停服提示、忙锁、启停重启。manage.ts 原版按 bin 缓存，database.vue 从仍有授权的保存用户、首个有效用户、root 选择，支持多选、遮显、复制库名/用户名/口令和备注。仅成功全量查询后清理失效记录。改按模块和数据系列持久化，防跨实例和关闭后的迟到结果，禁日志泄密。建库可先启动，库名联动用户名、密码生成和校验、utf8mb4 默认及 utf8/gbk/big5、切换重置校对、≥10.10.1 才追加 utf8mb4_uca1400_ai_ci。验证排除系统库、既有用户更新、授权范围、部分成功与刷新。7e39c2da、ac1285c3、7f510231、4df146d3、b12e1355 涉及排序、权限字面量、反斜杠和参数化。
- **mariadb.reset · NEW**。setPassword.vue 分开仅保存与确认重置，覆盖 root 和普通用户。原版停服后通过带完整版本的维护 socket 修改 localhost 和 127.0.0.1，再精停和启动，可能吞掉两次失败。接受受管 localhost 账户、私有维护 socket 与无网络维护，验证真实认证再判断结果。失败时区分已改密、未恢复、未清理，拒绝错代、并发或非自有服务。
- **mariadb.backup · NEW**。setBackupDir.vue 目录输入、选择和取消，无保存目录临时选择，无选中或重复请求不执行。manage.ts 可先启服，成功打开目录。694e7ef8、fa020056 及 Mysql/DatabaseDump.ts 使用同安装 mariadb-dump、实例 defaults 和端口，≥11.4 的本地 TLS 参数，MYSQL_PWD、utf8mb4、single-transaction、skip-add-locks、no-tablespaces、--result-file 分库暂存并发布。核对 Unicode、同名保护、无效目录、逐库失败续作、清理、导入验证和凭证保护。
- **mariadb.phpmyadmin · NEW**。ServiceManager/setup.ts 查 isAppPHPMyAdmin，Mysql/Manage/index.vue 查 phpmyadmin.test。按 SSL 和运行的 nginx/apache/caddy 顺序选端口，缺站进入安装。复用 Host 时记录查询差异，验证当前行身份、已有站、缺 PHP、创建取消与失败，不扩大 hosts 或证书权限。

## 保留边界

普通服务 DB-INIT-AUTH、PROFILE、STOP 和日志文件沿用未失效证据。0c5d79cb 的端口和版本维护 socket 经 8b24415a 合并后原版默认 3306 和 /tmp/mysql.sock。空目录 mariadb-install-db 回退 mysql_install_db，前台 mariadbd、MacPorts 消息目录、首启设密。保留新版单服务、自有进程、私有目录和失败保全，禁止因初始化失败删除旧配置或数据。7c23438a 相关停止路径复用初始快照，精确 defaults-file 树、TERM、终态复查、按当前值清双 PID。scripts/mariadb-stop-test.ts 明确只跑 Windows。若新配置、重置、发现影响这些依赖，针对受影响行为复验。后审需要真实 diff、同状态窗口和系统结果，旧证据不能替代新增路径。

对照索引。原 [管理准备清单](mysql-family-management-pre.md) 的 mysql-family.database-accounts 和 mysql-family.logical-backup 分别由上述 mariadb.accounts、mariadb.reset 和 mariadb.backup 覆盖。

## Tomcat 共享 BrewLookup 变更的 L2 前审

/root/review 仅核对 mariadb.packages。Tomcat 任务起点见下。独立复核时 Rust HEAD 为 b8ab77d7，VersionedSearch 草案已在工作区，尚未提交。本次审查在草案形成之后，限于判断其对既有 MariaDB 查询的影响，不追认此前未执行的审查。

原版 Mariadb/index.ts 的 brewinfo 先放入 mariadb，再由 fork/util/Version.ts 的 brewSearch 合并编号配方。空结果和普通搜索失败都保留主配方。Rust 的 mysql-family/src/lib.rs 仍注册 IndependentVersions。新增枚举未跨桥序列化，只有 Tomcat 选择 VersionedSearch。MariaDB 保持原主配方查询及 catalog/operation.rs 的兄弟安装处理。此次不改 MacPorts、终端、权限或服务操作。

- 正向记录搜索只返回 mariadb@11.8 时的实际 info 参数和两条结果。
- 反向分别让搜索返回空和普通非零退出。两次仅对 mariadb 查询 info，失败时保留 Rust 原有告警，不调用包变更。关闭或超时仍遵循既有保护。
- [P1](../evidence/macos/mariadb.md) 与 [P4](../evidence/macos/mariadb-ui/README.md) 只作历史对照。定向夹具须注明模拟范围并独立记录，未在本次前审执行。仅批准以上影响核对范围。

PARITY {"start":"75bc79e825d7acd012b64262f401c29daf0287f3","dirty":{".agents/skills/flyenv-migration/SKILL.md":"68c475b75736379e714f9d5adbc5e3974583dca899ec28f3a61a000016c89b44","AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","FlyEnv-Rust-单模块迁移-Goal任务书.md":"7f608dbc082bae5b7bf7e9e287700578f32198202d29d42d05c868c7aaaecaf2","FlyEnv-Rust-Bidirectional-Parity-Goal.md":"b8ed6bd8cdcd33c39fb446d01e5e707a06adf84a83fbfd965d1256a0a83ac315"},"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","platform":"macos","target":"module.mariadb","behavior":"mariadb.packages","reviewer":"/root/review","categories":["WORKFLOW","FAILURE","DEPENDENCY"],"source":"src/fork/module/Mariadb/index.ts","expected":"MariaDB 始终查询主配方 mariadb，并合并搜索返回的编号配方。搜索为空或普通失败时仍查询主配方。","scope":"macOS Tomcat 新增 BrewLookup 枚举分支对 MariaDB 现有 IndependentVersions 查询的影响，仅核对配方选择与失败隔离","forward":"mariadb.packages.brew.forward","reverse":"mariadb.packages.brew.reverse"}
