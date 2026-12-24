# PostgreSQL 单模块高风险增量后审

独立 reviewer /root/post。审查 ID 为 `postgresql.service-profiles`、`postgresql.pgadmin-companion`、`postgresql.pgvector`。macOS arm64。固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust `d5928595..6703eda1`，另核工作树测试与下述后续修订。核对[前审七组](postgresql-goal-pre.md)、原版 PostgreSql/Index.vue、Extension/index.vue 与 setup.ts、共享 index.scss、Postgresql/index.ts、实际生产差异及应用测试。下述 OS 结果来自实施者的记录，截图由后审直接查阅。审查未向系统前缀安装软件。

## 旧证据的适用条件

- PG-ENTRY / PG-DISCOVERY。安装探测、排序、托盘和启动组分发没有在首批增量变更。[软件源](../evidence/macos/postgresql-package-sources.md)保留真实目录、精确行及确认取消，安装卸载仅证明受控 PTY 的命令、刷新和数据保留。不能计作系统包写入。新行菜单、服务工具栏和新增任务需独立核对。原版菜单顺序为 PATH、别名、扩展，NSH 模块动作槽在通用命令之前。
- PG-DIR / PG-LIFECYCLE / PG-HISTORY。[双版本后审](postgresql-post.md)保留原版配置、日志和版本切换依据。此次改变目录根、保存、初始化和日志句柄，旧成功记录无法单独证明这些路径。[旧状态竞争](../evidence/macos/postgresql-status-retirement.md)对应的 observe_runtime 和 status_during_operation 仍按 operation 锁收尾。复核 status 在锁忙时放弃清旧身份，未向并发新实例传播旧清理。原版冷停、精确进程归属和本次诊断要求由持有的前台子进程、fast shutdown 和本次日志偏移实现。原版系统 locale 与此处固定 C/UTF8 有差异。
- PG-ADMIN。[既有实机](../evidence/macos/postgresql-pgadmin.md)可支持未变的 Python、私有部署、并发、归属、冲突和 SQLite 注册逻辑。旧 AppKit 验过错误恢复，浏览器成功打开需新增证据。
- PG-VECTOR。[隔离构建](../evidence/macos/postgresql-vector.md)初版最终 blob `76d0b3ba701fc06a59b3b523a61f21456d1141dd` 与 git hash-object 一致。受管 PTY 验证扫描、下载、标签与提交、构建、重连、文件状态及重复安装拒绝。SQL 距离 5 来自替换模块路径的隔离脚本。未在系统库 CREATE EXTENSION。原版代理命令、共享 /tmp 及 sudo 适配为宿主环境、临时目录和普通用户权限。真实代理尚未测。

## 发现与复核

1. 高优先级。初版 database_endpoint 核对 generation、bin、PID 和受管子进程，Settings.connection 仍固定返回 127.0.0.1。仅 Unix socket 或 IPv6 可用时，同号 IPv4 可能由其他进程持有。pgAdmin 旧实机已有该输入。要求对外仅交付可归属的运行地址，并对同号外部监听复测。
2. 扩展状态和安装初版经 documents 读取数据库目录。外置卷丢失会阻断无关的安装操作。建议仅依赖已验证的行。确认对话框取消只能证明未发起操作，需另核运行中取消与重开。
3. 首次 1200×800 英文浅色同态截图中，原版 80% 抽屉含 55 点顶栏、贴边卡片、右上刷新与三列。原生宽度、顶栏、下载分支一致，额外 20 点边距、英文复数和表头高度不同。原版隔离截图仅验证抽屉内容，无法支持生产侧栏对比。
4. 外部目录由 Finder 入口绑定 dev/inode，旧私有路径格式继续可读。冷启验证私有目录、版本、关键文件及树，拒绝错版和链接。外部空目录 initdb --no-clean 可能留下部分文件，需检查后自行处理。已有库就绪需可用 root 角色与 postgres 数据库。测试移除 .flyenv-owned 模拟兼容旧库，不能外推任意第三方集群。

## 6aefda20 复核

直接核对 `git diff 6703eda1..6aefda20` 的四个生产文件、`tests/ui/verify-postgresql-goal.py`、本次 App.tsx 的七份 `/tmp/pg-ui-*` 记录与[截图目录](../evidence/macos/postgresql-goal/)。以下分支最终均记录 PASS。初次 mcp、zh、picker、group 的失败已由同分支重测覆盖。

- MCP 高优先级问题关闭。运行时返回私有 socket 目录作为 libpq host，socket 字段保留完整路径。mcp 在 IPv4 端口 62052 被另一监听占用、数据库禁用 TCP、启动后磁盘端口已改的组合输入下，核对 postmaster.pid、运行端口、host、socket 和文件映射，以返回的 host 和 root 执行 SELECT 42 成功。非运行状态沿用配置读取，不能作为活连接证明。
- PG-DIR。picker 通过原生目录面板选定外部目录，停机 MCP 返回该目录下的配置与写入端口，启机 PID 文件指向同一路径，改目录禁用，停止并恢复默认仍保留原文件。核对 picked 和 picker-running 两图。打开目录只验证点击，未断言 Finder 窗口。后端 postgresql_service 的私有双版本与外部目录各 1/1，分别见本次 pg-private、pg-test1 输出。后者包含旧库重开 SQL、错误大版本、替换目录不初始化和显式恢复。界面已提示 root 条件。
- PG-ENTRY / PG-DISCOVERY。group 经正常添加组、指定 17.10、运行、切回服务页确认 PID 和端口、停止并确认 PID 文件消失。group 图有对应版本与 Started。commands 以路径解析和执行 pgctl17 --version 验证 PATH 与别名。
- PG-VECTOR。vector_version 仅校验已扫描安装，消除了 PGDATA 依赖。修订后对比 1200×800 英浅及 800×640 中深的原版和 NSH 截图。已去除额外边距，标题、三列、下载按钮与分隔线位置吻合，字重和刷新图标略有不同。en、zh 均验证 80% 宽、刷新和放弃确认。vector 用复制工具及隔离 PGXS，真实克隆后在运行中关闭再打开，图中有 private-probe 及取消，取消后临时构建根消失。下一次注入 make 失败，图中有 expected-failure 和退出码 2，确认后恢复安装入口，无 vector.control 或残留工作根。未将注入失败计作真实权限拒绝。
- 公共影响。已读 MCP context 7/7、PostgreSQL 单元 4 通过 2 忽略 2 过滤，含旧状态收尾。架构、wire、模块 Clippy 的首轮退出 0。全仓 fmt 和 audit 首轮退出 1、2，不能报告全仓通过。早期扩展缓存写入静默丢错已在最终源码改为显式诊断。

## 0e144daa 复核

- `postgresql.pgvector`。本次 pg-vector-final.log 在解除外置卷依赖后重测 2/2，PGXS 仍向隔离前缀安装 v1.0.0。pg-audit-final.log 已无扩展缓存丢错，仓库整体仍为 fail。
- `postgresql.pgadmin-companion`。审阅 composition.rs 的 select_pgadmin_python 与 pgadmin/package.rs。原 macOS 系统 shim 虽通过版本检查，却不能创建 --copies venv。原版正常环境优先、非环境取最高兼容版本的规则，在筛过 3.9–3.13 后先将 /usr/bin/python3 降为最后候选。仍允许只有系统解释器时重开健康部署，单独依赖该 shim 首装仍无法建立私有副本。pg-select-final 1/1，覆盖兼容环境优先、无合适环境选较新解释器、排除 3.14 及仅有 shim。旧 6aefda20 探针失败与强制调整 PATH 后的热更新结果均未用作冻结通过。

[面板冻结复测](../evidence/macos/postgresql-panel/README.md)使用 0e144daa。核对 verify-postgresql-panel.py、本次 current.log 与 installing、running 截图。App.tsx 中 PostgreSQL 17.10 正常启动，安装通知与禁用状态可见，之后恢复打开入口。脚本核验 SQLite 桌面登记为 127.0.0.1 的 62499 端口和 root，lsof 核验面板 PID 29446 监听 127.0.0.1:5050。浏览器证据来自 /root/panel 的独立观察，06:33:06 UTC 的 Chrome 新标签 914809082 显示 pgAdmin 4 和对应 /browser/ 地址。已核对停止按钮回收该 PID 后数据库仍返回 42，数据库停止后端口 62499 已释放。未将浏览器标签出现推断为已通过 pgAdmin 内的凭证登录。

## 结论

本轮 macOS 高风险增量后审通过。`postgresql.service-profiles`、`postgresql.pgadmin-companion`、`postgresql.pgvector` 三项在上述范围内无待关闭的阻塞或高优先级发现。MCP 误指风险、扩展对离线数据盘的错误依赖、布局偏差、运行中取消与 Python 选择均已处置。证据等级和适用条件按上文保留，未覆盖跨平台、系统包提权或发行验收。

## 服务栏与日志复审

/root/pgui 核对实际 diff、原版回放与中英文窗口，复审 800 宽横滚、120pt 概览、安装等待、诊断抽屉及单停。公共 5 项日志测试通过。主执行者补核最终 17/18 复跑、目录复位、日志清空、SQL 保留和原版哈希。详见[证据](../evidence/macos/postgresql-goal/README.md#服务栏与日志复验)。无阻断，保留 NSH 字形与缩略图差异。

## 版本行与错误

/root/pgrows 核对 diff、顶部错误、升级预览与双源截图，确认 MacPorts 参数透传后行距一致。按复核意见同步空表滚动区高度。见[验收](../evidence/macos/postgresql-goal/README.md#版本表与启动错误)。

### 服务行菜单

pgrows 复核 diff、四张窗口截图与五组探针，确认顺序与三项范围。针对停服后地球图标消失的问题，补充数据文件夹对话框中的诊断入口，主执行者复跑 legacy 通过。见[窗口实测](../evidence/macos/postgresql-goal/README.md#服务行菜单复验)。

### 移除额外操作

pgrows 后审通过，复核服务窗口、legacy 和 picker。原有标签恢复纯文本，右键诊断和两个额外界面已删除。测试使用预建的隔离集群，默认端口已有实例，本轮未复测空目录首次启动。

### pgAdmin 首装 Toast

pgrows 复核公共层与 PostgreSQL 接线、真实安装截图、中文生命周期测试和旧目录保护失败测试，确认顶部常驻、关闭不重弹、完成与销毁清理。见[安装提示复验](../evidence/macos/postgresql-goal/README.md#安装提示复验)。

## 共享 LogView 默认提示增量后审

/root/post。核对 d10b40da 至 a478082f、独立前审、[默认分支实测](../evidence/macos/module.nginx/toast-fallback.md)和 toast/pg 原始输出。c39c72df 的 PostgreSql/Logs.vue 按所选程序使用主版本或指定目录的 pg.log。原版清空成功用 MessageSuccess，Rust 既有 logCleared 文案差异保留。本次仅核对公共回调的兼容性。

- S03。PostgreSQL 和 VersionDocuments 的实现均未改。选中版本后经 document.log() 进入 FilePage，后端按该资料目录及游标身份清空。verify-log-default.py 用 PostgreSQL 17 的 initdb 创建临时簇，未启动服务。AppKit 显示专属测试行，确认后文件为零字节，只有一个 Log cleared 关闭按钮，无 Success。
- S01。取消后原文仍在，无通知关闭按钮。无选择时仍传 missingFile，沿用旧实窗的禁用断言。两条入口都未传 onCleared。按代码复核拒绝、失败及卸载无法到达成功回调，本次未对 PostgreSQL 注入写入错误。三段实窗通过，脚本退出 0。

PARITY module.postgresql postgresql.service-profiles /root/post APPROVED 11588130164aaea8bfad1c19100b9dbb3dcd50239b7707d6d879c61790b9a563

## FrankenPHP 共享实现增量复核

7315700b 至 a826c4f0 的[独立影响审查](frankenphp-service-post.md)由 `/root/post` 完成。仅更新该表列明的既有行为摘要，保留原审查角色和证据。没有对这些目标重新迁移或扩大验收范围。

公共工具条变更与摘要复核见 [独立增量后审](file-tools-post.md)（/root/post）。
