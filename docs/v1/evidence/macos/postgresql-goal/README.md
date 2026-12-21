# PostgreSQL · macOS 增量验收

2026-12-21，macOS 15.0.1 arm64，NSH 0.8.1，Rust 1.100.1。原版 FlyEnv master 干净，固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。FlyEnv-Rust 起点 d59285951e0d65ca8a88e0d67ed80a728ecfdb1d，main 领先 83，已有 Homebrew、Tools、共享 UI、文档等改动，未归入提交。使用工作区 App.tsx、每个探针独立 FLYENV_POC_HOME、临时本地端口。代码 6703eda1 → 6aefda20 → 0e144daa。最后一次只改变 pgAdmin 的 Python 选择。开发宿主实测，未构建发行包。

## postgresql.service-profiles

| 断言 | 等级及结果（通过） |
| --- | --- |
| S01 入口和发现 | AppKit，6aefda20，[英](menu-en.png)及[中](menu-zh.png)。正式侧栏至数据库服务，17.10、18.4 精确行，服务/版本/配置/日志。当前安装决定初始页，修正原版 Index.vue 错用 nginx。托盘沿用 isTray → src/app/Tray.ts 的通用 service.toggle，见[共享托盘](../tray.md)，本次没有单独点击系统菜单。 |
| S02 来源和保留 | [b362f9d9](../postgresql-package-sources.md) 实际 Homebrew 与 MacPorts 查询、确认取消、隔离 PTY 双源装卸、三文件保留。未动系统包。原生扫描、来源规格及缓存键未变，沿用这些断言，不沿用旧包列表的当前版本值。 |
| S03 服务及文档 | [d96517f6 原窗口](../postgresql-window.md)及[同态后审](../../../reviews/postgresql-post.md)，配置编辑检查、保存重启、按行日志与不同库 SQL、退出重开。因配置根和日志句柄变化，6703eda1 的 private_postgres_profiles_switch_and_reopen_without_data_conversion 真实引擎 1/1，覆盖默认副本、过期目标、快停事务回滚、占用冲突、切换与重开。 |
| S04 历史 | [停止身份与历史脚本](../../../reviews/postgresql-pre.md)、[并发修复](../postgresql-status-retirement.md)。本轮复核 operation 与 active_profile 锁顺序，旧查询无法清掉新实例。模块回归 4/4 含收尾与配置限制。Windows 启动诊断、静态包及系统服务不适用于 macOS。 |
| S05 外部目录 | 6703eda1 新增 external_profile_binds_directory_identity_and_preserves_legacy_data，真实原生选择回调 1/1。普通请求和链接拒绝，初始化 0700，移除该测试库的专属标记模拟旧库，重开 SHOW data_directory、max_connections=47、日志非空。错版和同路径替换被拒绝，复位后旧控制文件存在。 |
| S06 系统面板 | 6aefda20 picker，[原生选择](picked.png)及[运行](picker-running.png)。Swift 只操作本探针的宿主 PID 和临时目录。停机 MCP 读到自选配置和端口 62163。运行目录与 PID 文件一致，运行中禁改，点打开、停止、重置后配置保留。仅核打开按钮和路径解析，未核 Finder 窗口选中。 |
| S07 PATH 与别名 | commands，隔离命令目录解析至 17.10 前缀，AppKit 键入 pgctl17，执行实际别名 --version 读到 17 系列。未写用户 shell 配置。 |
| S08 启动组 | group，[正式创建与启动](group.png)，按 bin 把 17.10 加入具名组，Started 后检查 postmaster.pid 中的目录、临时端口、服务页状态与停止回收。 |
| S09 MCP | [mcp](mcp-running.png)，私有 HTTP MCP 调用 get_database_connection_info、get_managed_file_map。后审发现仅监听 socket 时固定 IPv4 会误指。6aefda20 禁 TCP、另占 IPv4:62052，启动后改磁盘端口。返回运行端口 62052、root、私有 socket 目录与文件，按返回值实际 psql SELECT 42 成功。运行资料来自同一代进程，未运行仍保留原版配置推断。 |

## postgresql.pgvector

| 断言 | 等级及结果（通过） |
| --- | --- |
| V01 行菜单与同态 | [原版英浅](original/original-postgresql-pgvector-1200-en-light.png) / [原生](pgvector-en.png)，[原版中深](original/original-postgresql-pgvector-800-zh-dark.png) / [原生](pgvector-zh.png)。双版本已停，17 未安装扩展。原版 Vue + Element Plus 回放左侧占位，文件探测适配，原生为完整窗口。首轮多出 20 点边距、英文复数、行高差，修订后 en、zh 宽 960、640，刷新、取消确认、关闭均通过。首轮菜单顺序已由下方服务行菜单复验覆盖。 |
| V02 探测与安装 | [PG-VECTOR.PROBE/PTY/LATEST](../postgresql-vector.md)。6aefda20 解耦数据卷后再次运行 extension 2/2，四类位置、缓存、v1.0.0 校验、真实托管 PTY 编译安装到临时前缀、重接与重复拒绝。首次回退 v0.7.4 独立通过。 |
| V03 SQL | [PG-VECTOR.SQL](../postgresql-vector.md)。隔离安装产物注册至临时数据库，向量距离为 5。未写 Homebrew。 |
| V04 取消与失败 | vector，正式窗口、复制的 17 工具、测试 pg_config 和 PGXS。[关闭重开](vector-active.png)仍可取消正在运行的构建，临时目录消失。[注入 make 失败](vector-failed.png)显示退出码 2，确认后恢复安装，未发布 control 文件，无构建目录残留。 |

## postgresql.pgadmin-companion

- P01 至 P03 分别为 [9.17 私有包与注册凭据保留、并发与级联回收、IPv4 归属](../postgresql-pgadmin.md)。沿用 e0389a9、69dcdc5 针对真实双引擎的 AppContext 及旧部署拒绝证据。包部署逻辑、已有 SQLite 身份核对、监督与地址验证未变。
- P04 系统 Python 3.9.6 拒绝 venv --copies，Homebrew 3.12 与 MacPorts 3.13 支持。0e144daa 的 pgadmin_prefers_copy_capable_python_over_system_shim 1/1。先筛 3.9–3.13，保留环境优先和最高版本回退，系统 shim 降为最后选择。只有系统 Python 时仍需安装兼容解释器才能首装。
- P05 至 P06 为[联网安装与默认浏览器、单停与独立 SQL 回收](../postgresql-panel/README.md)。以其中冻结宿主结果为准。

[逐项测试结果摘录](results.txt)

## 命令与失效边界

以下按独立断言运行，最终成功命令退出 0。原生窗口初次失败的原因有虚拟侧栏未滚动到目标、中文对话框使用了英文 Cancel、组表单异步挂载未等待。分别加入滚动、按语言选择按钮、等待输入框，仅重试相应探针。首次 Rust 命令误中 MacPorts 1.86，按 README 修正 PATH。前后审修复触发的复测见表。测试在检查点之间保持对应实现及依赖不变。

```sh
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
export FLYENV_TEST_PG_CTLS=/opt/homebrew/opt/postgresql@17/bin/pg_ctl:/opt/homebrew/opt/postgresql@18/bin/pg_ctl
cargo test --locked -p flyenv-application --test postgresql_service -- --ignored --test-threads=1
cargo test --locked -p flyenv-postgresql --lib -- --skip extension
cargo test --locked -p flyenv-postgresql extension -- --include-ignored --nocapture
cargo test --locked -p flyenv-application --lib composition::mcp::context
cargo test --locked -p flyenv-application --lib pgadmin_prefers
python3 tests/parity/verify-original-renderer.py --original-checkout ../FlyEnv --views postgresql --postgresql-extension --screenshots-dir "$(mktemp -d)"
out="$(mktemp -d)"
for probe in en zh commands group mcp picker vector; do
  python3 -B tests/ui/verify-postgresql-goal.py "$probe" "$out"
done
```

L2 公共变化仅 ServiceProvider 可选运行端点，默认 None。MCP context 7/7 覆盖未提供端点的其他数据库、文件读取和掩码。模块单测中两项需指定离线包及解释器，沿用上述既有证据。架构普通、--runtime 和 --self-test、check-wire.py --write --self-test（82 类型和 600 方法）、nsh check、cargo fmt -p flyenv-postgresql --check、模块 Clippy、ohmyrust doctor 与 deps 通过。全仓 cargo fmt --all --check 退出 1，有既有未格式化代码。ohmyrust audit --cwd "$PWD" --json 退出 2，初次 389 个错误，修复缓存写诊断后 388 个，PostgreSQL 余项为未变的 pgadmin/mod.rs 和 package.rs。无全仓绿色声明，不运行 L3。

## 服务栏与日志复验

2026-12-21，macOS arm64，原版 c39c72df，f3f63f7f → e97a192c。S01、S03、S05–06 和 P05–06 的入口以本节为准。测试均在临时数据根运行。

| 状态 | 结果 |
| --- | --- |
| 1448×949 中文浅色 | [停机](ui/stopped.png)与[运行](ui/legacy-running.png)共用一行工具栏。仅在运行时出现绿色 pgAdmin，路径可打开，编辑锁定。[系统选择器](ui/picked.png)绑定外部目录，恢复默认后原配置仍在。 |
| 日志 | [缺文件](ui/missing.png)禁用操作。[运行](ui/log.png)直接显示当前版本的 pg.log。刷新、取消清空、停机后确认清空均通过，取消后文件非空，确认后为零字节。 |
| 800×640 | [服务](ui/compact.png)保留所有列，右侧操作固定。[日志](ui/compact-log.png)保留行号、换行、概览和页脚。 |
| 1200×800 英文浅色 | 同一 17.10 数据的[原服务](ui/original-postgresql-17-service.png)、[新服务](ui/postgresql-17-service.png)、[原日志](ui/original-postgresql-17-log.png)、[新日志](ui/postgresql-17-log.png)。原版回放只挂右侧组件。原生长路径省略保留编辑和刷新。PATH 继承状态来自隔离进程。NSH 字体、折行、当前行描边和缩略图着色与 Monaco 有细微差别。 |
| 双版本 | 17.10 / 18.4 分别使用 63706 / 63707，停机释放 PID 44253 / 44387。18 运行时选择 17，路径、配置和日志切至 17，保留 18 的 SQL、PID 和配置。重开后两库各自数据可查。端口被占时保留 PID 45111，冲突释放后切换至 45190。[原版读取两份配置与日志的哈希](ui/postgresql-renderer.log)。 |
| pgAdmin | [安装等待](ui/installing.png)禁用重复打开，[诊断](ui/diagnostics.png)单停 PID 42964 后数据库仍返回 42，随后释放 63316。另测旧部署拒绝并恢复入口。联网探针在最终启用窄表横向滚动前执行，未改变面板控制逻辑。 |

首次移动初始化入口后测试未关闭弹窗，已补关闭操作。800 宽初测表格路径被裁切，启用公共横向表格后复验。扩大概览后就绪文本和端口号可能折行，测试拼接可见文本再匹配完整内容。公共 LogReader 5/5，nsh check、架构和迁移检查通过。未重打发行包，Windows、Linux 未验。

```sh
out="$(mktemp -d)"
pg=/opt/homebrew/opt/postgresql@17/bin/pg_ctl
python3 -B tests/ui/verify-postgresql-goal.py legacy "$out/zh"
python3 -B tests/ui/verify-postgresql-goal.py picker "$out/pick"
python3 -B tests/ui/verify-postgresql.py --pg-ctl "$pg" /opt/homebrew/opt/postgresql@18/bin/pg_ctl --screenshots-dir "$out/native" --original-fixtures "$out/files"
python3 -B tests/parity/verify-original-renderer.py --original-checkout ../FlyEnv --views postgresql --postgresql-fixtures "$out/files" --screenshots-dir "$out/original"
python3 -B tests/ui/verify-postgresql-pgadmin.py --pg-ctl /opt/homebrew/opt/postgresql@18/bin/pg_ctl --screenshots-dir "$out/rejected"
python3 -Bu tests/ui/verify-postgresql-panel.py --pg-ctl "$pg" --screenshots-dir "$out/panel"
FLYENV_POC_HOME="$(mktemp -d)" nsh test tests/ui/LogReader.test.tsx --target macos
```

## 版本表与启动错误

2026-12-21，macOS arm64，17cea8dc → dbe74d35，原版 c39c72df。S02、S03 的界面以此处为准。

- [启动失败](ui/postgresql-start-error.png)复现 FATAL could not create any TCP/IP sockets。全局 MessageLayer 顶部单条，关闭后无表底副本。[切换失败](ui/postgresql-bind-error.png)保留运行实例 PID 55951 和 SQL，释放占用后切换到 56045。只去重已上报的同一错误。
- 1448×949 中文浅色，[Homebrew](ui/postgresql-brew-row.png)和[MacPorts](ui/postgresql-port-row.png)表头 59 pt，普通行 55.2 pt，逐行检查按钮纵坐标累计误差低于 1 pt。带升级限制原因的行允许增高。Homebrew 从 19 到 13，18.4、17.10 可更新和卸载。[17.10 → 17.12 预览](ui/postgresql-update.png)取消后无安装任务。MacPorts 本机索引有过期警告，未更新系统软件源。
- 隔离管理器在真实 PTY 各执行一次安装与卸载，保留选择、配置和数据库标记。Homebrew 使用版本页内终端，安装直接执行，卸载仍确认。系统源只查询和取消。初次测试因虚拟侧栏不可见超时，调整视口和滚动后通过。首次 MacPorts 复拍发现布局参数未透传，修正后双源复验通过。随后将空表容器同步为 59 pt，未单独复拍空表。
- 工作区已有 Homebrew 修订版本显示和升级冲突相关改动，测试在该工作区运行，提交仅含本次修改。公共升级用例 11/11、nsh check、架构与迁移检查通过。未重打包，未验 Windows、Linux。

```sh
out="$(mktemp -d)"
python3 -B tests/ui/verify-postgresql.py --pg-ctl /opt/homebrew/opt/postgresql@17/bin/pg_ctl /opt/homebrew/opt/postgresql@18/bin/pg_ctl --screenshots-dir "$out/service"
python3 -Bu tests/ui/verify-server-package-rows.py --modules postgresql --mode system --screenshots-dir "$out/catalog"
python3 -Bu tests/ui/verify-server-package-rows.py --modules postgresql --mode controlled --screenshots-dir "$out/private"
FLYENV_POC_HOME="$(mktemp -d)" nsh test tests/ui/PackageCatalogUpgrade.test.tsx --target macos
```

## 服务行菜单复验

macOS arm64 隔离目录运行 `python3 -B tests/ui/verify-postgresql-goal.py <probe> <输出目录>`。legacy 验证 18.4 [停服](ui/menu-stopped.png)和[运行](ui/menu-running.png)均依次显示添加到环境变量、设置别名、扩展，断言打开、数据文件夹和诊断项不存在。两种状态均打开扩展和诊断。zh、en 验证 17.10 [中文深色](ui/menu-zh.png)和[英文浅色](ui/menu-en.png)，commands 验证 PATH 与别名，picker 验证目录选择与复位，均通过。nsh check、InstalledRows 3 项、InstalledAlias 8 项通过。本轮未重打发行包，未实测其他平台。

## 移除额外操作

按用户要求撤销上轮另设的入口，早期诊断与复位截图仅作历史记录。[18.4 服务页](ui/service-18.png) 的目录标签为文字，地球仅打开 pgAdmin。legacy 验证停服无详情按钮、运行时右键无诊断，picker 验证选择路径和打开目录。verify-postgresql-pgadmin.py 验证已有目录保护、SQL 与停机。verify-postgresql.py 首次预置过早触发非空根保护，改为完成扫描后再准备隔离测试库，复跑 17.10 和 18.4 通过，覆盖配置、日志、端口冲突、切换和重开后 SQL 数据。上述测试为 macOS arm64 开发窗口，未重跑联网安装与发行包。

## 安装提示复验

macOS arm64，独立数据根。运行 `nsh test tests/ui/PgAdminToast.test.tsx --target macos`，中文常驻、主动关闭不重弹、完成和销毁清理、其他错误保留通过。verify-postgresql-pgadmin.py 用 17.10 触发旧目录保护，确认仅有统一错误提示。verify-postgresql-panel.py 用 18.4 实际联网首装，[信息 Toast](ui/pgadmin-toast.png) 顶部居中且无右下角重复通知。首次浏览器标题为 pgAdmin 4，但热更新导致脚本拒绝。独立编译因磁盘不足退出，清理临时构建后复用工作区重跑原脚本，无热更新且退出码为 0。验证提示收起、面板登记、SQL 返回 42、双进程联停与端口释放。nsh check、架构与迁移检查通过。本轮未重打发行包。
