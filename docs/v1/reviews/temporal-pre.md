# Temporal 与 Temporal CLI 原版独立前置审查

原版固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`（FlyEnv 4.21.2），范围为 macOS，ARM 发行源有独立实查。先读原版 Vue、共享组件、fork/main、历史及已删除断言，审查时未读迁移主清单。原版工作树清洁。网络仅查公开版本与源码资料，本轮未启动数据库、UI 或 CLI，未安装软件、执行包管理器、修改工作树或拍摄 Temporal 页面。

## 两模块和界面

| 行为 | 固定提交给出的边界 |
| --- | --- |
| 入口与侧栏 | `src/render/components/{Temporal,TemporalCli}/{Module.ts,aside.vue}` 都位列服务治理组 `serviceGovernance`，侧栏序 50、51，均支持服务和托盘。两个标签分别为 Temporal 与 Temporal CLI。固定提交两处都用 `temporal.svg`，侧栏图标 28 × 28，5 点内缩。历史 `e583eb43` 曾换独立 CLI 图标，`b1c099ba` 又换回；以固定提交为准。`89f834c4` 换用共享 ServiceSwitch，保留禁用提示。 |
| 顶部及公共组件 | 两个 `Index.vue` 都以 `soft-index-panel main-right-panel`、`mt-3` 单选组、`main-block` 直接挂载原版 Service、Version Manager、Config、Log。英文为 Service / Version / Configuration / Log，中文为 服务 / 版本管理 / 配置文件 / 日志。共用 `AppModuleSetup.checkVersion`，无当前版本进入 Version。Service 是共用七列服务表，侧栏开关沿用模块当前版本。 |
| Temporal Service 的 UI 按钮 | 任一 temporal 安装行运行时才显示 `tool-left`。使用独立 `temporal-ui-button` 槽样式 40×32、margin-left 10、居中，默认图标 20×20 绿色 `#01cc74`，等待用 Loading 图标且禁用，失败用红色 `#f56c6c` 并显示错误。状态为该 `Index.vue` 的局部 ref，切换内部子页同组件存续，整模块重挂载是否保留取决于外层生命周期，固定源码没有 ClickHouse 那样独立单例。 |
| Temporal CLI Service 的 UI 按钮 | 任一 temporal-cli 行运行时显示绿色图标，20×20、图标 margin-left 10。链接仅从所选版本 conf 取第一条以 `ui-port` 起头的行，默认 8233，外开 `http://127.0.0.1:<端口>/`。没有另外的 UI 安装、进度、失败色或启动调用。原版未按 `headless` 判断此按钮。 |
| Version 检索与官网 | 二者在原版明确禁用 Homebrew、MacPorts 的源反显，SDKMAN 默认关闭。保留 Static、刷新及官方链接，分别是 [Server Releases](https://github.com/temporalio/temporal/releases) 与 [CLI Releases](https://github.com/temporalio/cli/releases)。macOS Homebrew 可能提供 `temporal`，落在已安装版本发现的范围。无两模块的 brew/port 安装面板、构建脚本或系统服务安装。 |
| Temporal Config | `Config.vue` 使用全高 `module-config h-full overflow-hidden flex flex-col` → `app-base-el-card flex-1 overflow-hidden`，两项原文 Server / UI，默认 Server。文件路径变化替换底层编辑器和绑定的工具栏，隐藏共用命令区域，扩展名 yaml，文档链接 [Temporal Docs](https://docs.temporal.io/)。底层 `Conf/conf.vue` 没有配置语言 prop，`Conf/setup.ts` 默认 ini；不能把文件扩展名当成固定提交已启用 YAML 高亮的证据。 |
| Temporal CLI Config | `Config.vue` 直接挂完整共享 `Conf/index.vue`，无 Server/UI 内页，编辑当前版本的 .conf 及 .default，保留隐藏 Common 与文档入口。没有当前版本时文件名空。两模块都在路径变化（含首次及异步版本到达）时检查存在，只有缺失才发对应初始化。IPC `code=200` 是进度，终态成功后 nextTick 调用已挂编辑器 `update`，典型错误需求是快速切文件、防止迟到回包、没有和选择版本时正确显示。 [CLI 文档](https://docs.temporal.io/cli) |
| Logs | Server 按顺序显示 `server-out`、`server-error`、`ui-out`、`ui-error`，前两项仅当前版本可用时存在，后两项即使没有当前版本仍有。按选中路径重挂共享 LogVM，不再可用则回到第一项。CLI 是单一当前版本 stdout 视图，无日志选择标题。均有共享底栏打开、刷新、清空。CLI stderr 存在并由 fork/main 通用接口列出，但没有独立 GUI 选择器。 |

## 软件、下载与许可

- 两个静态源走 `src/fork/module/Base/index.ts::_fetchOnlineVersion`，`POST https://api.one-env.com/api/version/fetch` 的 `app=temporal` 或 `temporal-cli`、mac ARM 为 `os=mac,arch=arm`，并继承代理设置、30 秒超时和静态安装进度。实查前者 20 条、后者 11 条，全部为 `temporalio` 官方 darwin_arm64 tar.gz。首行是 Server 1.32.3、CLI 1.10.4；GitHub CLI latest 接口采样时一度返回 1.10.2，但 1.10.4 精确接点有官方 ARM 资产。应绑定选中版本、资产名、平台、官方 SHA-256 与落位身份，动态 latest 不能替代版本身份。
- Server 缓存 `<Cache>/temporal-<version>.tar.gz`、安装 `<AppDir>/temporal/<version>/temporal-server`；CLI 为 `<Cache>/temporal-cli-<version>.tar.gz` 与 `<AppDir>/temporal-cli/<version>/temporal`。解压时直接或处理单层目录，权限 0755，原版对目标二进制最佳努力清理 quarantine 扩展属性，随后执行该二进制 `--version`。共享 Base 根据已落位文件存在性划安装终态，安装失败若留下同名文件，验收应证实坏资产不会被认作已装。发行按已验证的受管资产限界处理系统属性，没有安装全局 go/npm 工具或需要源码编译。本次只读官方 metadata，未执行这些步骤。
- 已装发现用同一 `versionLocalFetch`，输入各自配置目录、原版公共常用系统根、AppDir、Homebrew Cellar 的 temporal 子路径、MacPorts `/opt/local` 等及 `which`。Server 以 `temporal-server` 验证，CLI 以 `temporal` 验证，经 realpath 去重和版本排序。数值探测来自 `--version` 的 `version <数字>`，验证失败保留不可用记录与错误。不能把用于操作 Server 的 CLI 当作 Server 可执行文件。
- Temporal Web UI 伴随版本从官方 `https://api.github.com/repos/temporalio/ui-server/releases/latest` 取 tag，并精确匹配 `ui-server_<version>_darwin_arm64.tar.gz`（原版 mac x64 为 amd64）。下载到通用缓存，独立安装到 `<AppDir>/temporal-ui/ui-server`，记录 `version.txt`。原版检查安装用文件存在，重装先清空 UI 安装目录，`--version` 最佳努力，失败只记日志。当前 v2.60.1 的官方源码明确提供 `--version`，应区分包校验、二进制可执行及真正能启动监听三阶段。安装完成前不打开浏览器，受管更新应防止破坏现有可用程序。 [UI 官方命令源码](https://github.com/temporalio/ui-server/blob/v2.60.1/cmd/server/main.go)
- 精确版本实查官方 ARM 资产 SHA-256，Server 1.32.3 为 `be602a827fe9457cc32e8e665347f598cfc04e4eebdc6f79ec6db4617bb91872`，CLI 1.10.4 为 `25d8a7ecb19bb87d0e0052a4e30230c5734ab9830d3055240a4404b19b69bf1c`，UI 2.60.1 为 `ddfd43871b179dd1a8fd35c7775849ff8a22bacd8871ccddf4c3b4ef032592a8`。官方发布提供 checksum 文件，三个仓库根 LICENSE 均 MIT。随实际分发的资产保留对应许可和依赖告知，原版 FlyEnv 迁移源码顶层 BSD-3-Clause 版权仍应保留。 [Server v1.32.3](https://github.com/temporalio/temporal/releases/tag/v1.32.3) [CLI v1.10.4](https://github.com/temporalio/cli/releases/tag/v1.10.4) [UI v2.60.1](https://github.com/temporalio/ui-server/releases/tag/v2.60.1) [Server MIT](https://github.com/temporalio/temporal/blob/v1.32.3/LICENSE) [CLI MIT](https://github.com/temporalio/cli/blob/v1.10.4/LICENSE) [UI MIT](https://github.com/temporalio/ui-server/blob/v2.60.1/LICENSE)

## Temporal Server 与独立 Web UI

- 服务根 `<Server.BaseDir>/temporal`。原版 macOS 对 fork 中缺起始斜杠的 BaseDir 做 `posix.resolve('/',base)`，避免用二进制 cwd 或来历不明路径解析。选中版本只分 `config/temporal-v<version>.yaml` 和 `.default`，SQLite 双库存放 `data/default.db`、`data/visibility.db`，同模块各版本共享这两库。配置缺失时创建 parent 和 data、写当前与默认内容；已有配置保留，现有版本没有迁移模板内容。独立 UI 的 `config/temporal-ui.yaml` 与 `.default` 不按 server 版本建目录。
- 命令 `<temporal-server> --config-file <绝对版本配置文件> start`。历史先用 root/env/config 目录组合、后来尝试 cwd `/`，固定提交明确用绝对文件并取消 cwd workaround。上游 1.32.3 也明确 `--config-file` 与旧 `--config/-c`、`--env/-e`、`--root/-r`、zone 排斥。共用真实启动目录默认是二进制父目录，参数数组直接 spawn，以桌面用户执行，无 sudo。启动 stdout/stderr 分流 `temporal-<版本>-start-out.log` 与 `temporal-<版本>-start-error.log`；PID `temporal.pid`。原版两秒早退检查看到进程仍存活即登记，真实验收仍须检查端口和服务健康。 [Server 命令源码](https://github.com/temporalio/temporal/blob/v1.32.3/cmd/server/main.go)
- YAML 使用上游示例派生 SQLite default / visibility 两套存储与 schema setup，4 个 History Shards，stdout/info。外部前端 gRPC 7233 与 HTTP 7243 显式绑定回环，RPC matching 7235、history 7234，membership 配 6933、6935、6934、6939，pprof 配 7936。后面端口的真实监听地址要通过在选中官方版本上观察进程确认，特别是 worker 和 pprof，不能从前端回环反推全部接口。 默认模板未启 TLS / 鉴权，仅为本地工作流；保留自定义配置读写，中途检查和就绪探测不应覆盖用户配置。 [SQLite 官方示例](https://learn.temporal.io/tutorials/infrastructure/configuring-sqlite-binary/)
- Server 主进程启动后异步最佳努力建立 `default` namespace。仅搜索 FlyEnv 受管 `<AppDir>/temporal-cli/<version>/temporal`，将目录字符串逆序选第一份存在的二进制，当前不按语义版本排序，不从 PATH、Homebrew 安装或联网取 CLI。存在才以参数数组执行 `operator namespace create --namespace default --address 127.0.0.1:7233`。间隔 3 秒最多三次，already exist 视为完成，全部失败给出手工命令和日志，Server 已启动不回滚。新产品如真实执行这一步，必须在受管进程通过健康和目标身份确认后才变更 namespace。原版固定写 7233，自定义端口、第三方或另一个模块占有 7233 时不可把本模块动作发给对方；备选是从启动时有效 YAML 取本模块回环 gRPC。
- 在本模块存在运行行、且选中版本可用时点击 UI，按 `uiServerInfo` → 缺失才 `fetchUiLatest` → `installUiLatest` → `startUiServer` → 外开浏览器。进度 `code=200` 不解除锁、不显示错误，成功终态才到下一步。失败文案可来自字符串、Error 或 message/msg/error 字段，回退原版 i18n。按钮失败变红；再次点击可重试。UI 已安装或已运行分别复用，独立启动或已有复用均登记至生命周期收尾。若安装与启动之间二进制消失，固定 fork 返回空 PID，旧渲染层只判 `code=0`；新验收要覆盖此竞态和存在却未监听的失败。
- UI 命令 `<ui-server> -r <绝对Temporal根> -c config -e temporal-ui start`。上游 v2.60.1 的 `-c` 相对 `-r`，此处不能把 Server 的绝对配置文件参数套给 UI。独立 PID `temporal-ui.pid`，日志 `temporal-ui-start-out.log`、`temporal-ui-start-error.log`。YAML 默认 `temporalGrpcAddress: 127.0.0.1:7233`、`host: 127.0.0.1`、`port: 8233`、`enableUi: true`、默认 namespace `default`、CORS `http://localhost:8233`。上游监听代码确实用 host + port，模板无 auth/TLS，允许在 YAML 里保存用户已有的上游设置。浏览器 URL 固定回环，端口从 YAML 第一处 `port:` 行读，缺失回退 8233。自定义界面端口、Server gRPC 变更及用户 UI 已配置地址是三项独立可复核输入。 [UI 启动源码](https://github.com/temporalio/ui-server/blob/v2.60.1/cmd/server/main.go) [UI 监听源码](https://github.com/temporalio/ui-server/blob/v2.60.1/server/server.go)

## Temporal CLI 本地开发服务与二者冲突边界

- 服务根 `<Server.BaseDir>/temporal-cli`，conf 为 `temporal-cli-v<version>.conf` 和对应 `.default`。同模块的各版本共用 `data/dev.db`，与 Server 双库分开。初始 conf 写 `ip=127.0.0.1`、`port=7233`、`http-port=7243`、`ui-ip=127.0.0.1`、`ui-port=8233`、`db-filename`、`log-level=info`、`log-format=text` 和 `headless=false`，已有文件保留。
- 将配置按行 trim，跳过首字符 `#` 注释、空行、无等号、空 key/value，按第一处 `=` 切分，其后等号保留，接受空格与布尔值。生成顺序一致的 `--key=value`，以参数数组附加到 `<temporal> server start-dev`。原版允许额外上游参数，未列一套业务白名单。文件只由用户保存与模块配置调用读取；渲染桥不应另接任意 shell 命令或任意可执行路径。CLI 独立 PID `temporal-cli.pid`，读 `temporal-cli-<版本>-start-out.log` 与 `...-start-error.log`。上游 dev 已自建 default namespace，外开 UI 为同进程的内置界面。官方明确 dev 服务用于本地开发，缺省会省略某些 HTTP 安全检查。 [CLI 官方命令与参数](https://docs.temporal.io/cli/command-reference/server#start-dev)
- Server 和 CLI 都可以安装，同一安装选择各自独立。默认 7233、7243 和 8233 有冲突，通常先运行其中之一。保留可改配置后独立运行的可能，错误应明确哪个启动失败，不能替用户停止另一模块或外部监听进程。旁路 UI 已占 8233 则数据库与 UI 状态分别记录。用户设 headless、端口重复、端口设置与原版 URL 解析不一致、模板被修改、路径有空格和引号，均适合作为固定版本验收输入。配置 UI 开启和外开地址应来自同一份实际可用配置，保留上游各设置；不应将一个未就绪的本地页面归到当前 FlyEnv 实例。

## 进程所有权、权限与公共入口

- 两个数据库入口均依共用 `Base.startService` 验所选版本与二进制、链接版本最佳努力，先通过统一停止入口清理本模块目标，之后绝对二进制 spawn。Unix `Base._stopServer` 用缓存首张快照、应用 PID/模块 PID/调用候选与名称恢复，Temporal Server 名称 `temporal-server`，CLI 名称 `temporal`。名称只给候选，PID 和进程树仍需本版本真实标识（固定原版匹配其 bin/path）。CLI 名称可能命中短暂的 workflow 查询/namespace 命令，采用可信已登记的 `server start-dev` 进程身份和真实配置路径可守住边界。复用 PID、同名外部进程、另外一个版本或另外一个模块不能被共享路径授权。停止 SIGINT 后用新鲜快照确认退出，保留无法确认的活记录。
- Server UI 另由 `isUiServerRunning` 读 PID 与本机查询，以自身 UI bin/配置路径查归属。缺文件、空记录、确知没有活根的情形可启动，进程查询失败、记录不可读、根命令不可读、PID 活着却不匹配和有残余子树需保留失败状态。停止走共享缓存首张快照，允许用 ui-server 名称找遗失记录的候选，只发信号给核实根；完整子树等待退出，10 秒上限，错误保留 PID。停止 Server 先停 UI，UI 停止失败阻断父停止。原版停止的未知活候选会被筛掉但记录不删，后续需测试状态是否如实呈现。 `BaseManager` 调用模块的 `companionStopArgs`，为独立打开或复用附 `uiOnly`，`IPCHandler` 用 stopArgs 与 companion 标记登记，应用退出/全停会迭代实际伴随身份，普通服务状态不把 UI 当作 Server。
- 默认服务端口、私有配置初始化和受管日志路径无需 root。共用 Unix 严格停止在桌面用户下发信号，权限失败可见。 `AppNodeFn.fs_readFile` 在 macOS 普通读取错误遵守旧只读空返回或 strict 失败，缺失文档不能触发 helper。原版共用 startup 可在用户对父目录有写权限时把遗留 root 日志改名保存（不 chmod/chown 系统文件）；新产品先复用现有宿主权限边界。对私有配置确实权限失败应据实报错，不偷偷提权、变更用户系统路径或执行全局卸载。
- `mcpToolMetadata.ts` 将两个 flag 作为 lifecycle、queryable、installable，未列为 database；继承通用安装、版本、状态、启动/停止/重启、配置/日志枚举。Temporal fork 配置仅选中版本存在时才列出实际存在的当前/默认 YAML；CLI 返回当前/默认候选文件，日志列 stdout+stderr。无需衍生 Workflow 管理、Temporal Cloud、CORS/授权界面或新 MCP 命令。官方 UI 和 CLI 自身的操作能力不变。

## 历史与待验证矩阵

| 历史依据 | 具体判据 |
| --- | --- |
| `60aee3f9`、`88757255`、`9786e053`、`b33b8c59` | macOS 缺斜杠与已有绝对路径两种输入得到完整路径，路径含空格也为单一 argv；Server 始终只用绝对 `--config-file`。UI 仍走 `-r/-c/-e` 并复用同一配置目录。 |
| `9a3c1507`、`d713dc4b`、`e583eb43` | Server 配置编辑器全高，CLI 第一次进入和异步选择版本到达均加载，ENOENT 无 helper 弹窗，中途进度不吞终态，切 Server/UI 文件时显示正确草稿。 |
| `734ea8f6`、`736fedf3`、`0692031e`、`d3c26164`、`730f0e25` | 点击单独触发组件下载，加载显示准确、拖延中不能重复、成功才外开、终态错误可重试。CLI 官网与图标独立核查。 |
| `0dbdbe08`、`f84aed13`、`1a276797` | 真实 UI 生命周期进入统一退出回收。按 PID/进程快照和正确路径验证归属，不误停其他实例，UI 清理失败保持记录。区分原版旧快照消费与发信号后的实际退出确认。 |
| `885e2c2b^` 的 `scripts/temporal-module-test.ts`、`scripts/temporal-cli-module-test.ts` | 历史含 Unix Path、模板端口、命令 argv、CLI 注释与等号、UI API 与启动本体源码断言。更晚实现移除某些 trace 字符串、改写 ENOENT 分支以及 watcher 结构。脚本文本匹配不是固定提交端到端证明。本轮已逐段阅读，未运行。 |

视觉前置可用现有隔离原版 Electron 探针，在 1200×800 英文浅色与 900×800 中文深色（折叠侧栏）挂原版两个 `Index.vue`。状态包括首次空版本自动 Version、已装未运行与运行、Temporal 面板未安装→下载/中途包→终态成功或红色失败→已安装复用、CLI 开内置 UI 与端口回退、Temporal Server/UI 配置与四路日志、CLI 配置与单个 stdout。分别断言官网 URL、只有 Static、初始化读写请求顺序、进度过滤、日志空/缺状态、选择器与底栏的几何。现有用户参考六图均是 Nginx 公共 UI，对应静态表及日志可辅助观察；本轮没有 Temporal 原版图。

真实 macOS ARM 验收使用隔离数据根，保留版本、官方散列、实际 argv、UID、PID/启动身份、内存与盘占用、日志和监听信息。对两模块分别安装启动，核验 HTTP/gRPC/可用 namespace、UI 打开、数据保留重启和生命周期退出。额外复测自定义端口或并行、占用、缓存不完整、拒绝权限、切换版本时保留历史数据、面板没有包/有包却启动失败、URI 为空或未确认进程的错误、退出失败重试和旧 PID 复用。测试对目标真实身份与文件不用系统包命令，也不触碰第三方服务或现有用户数据。

盲审交付后，独立 reviewer `rustup_page` 与 [TM1–7](../modules/temporal.md) 核对并准入实现。主清单补入按版本选资产、配置初始化进度与缺失状态、互斥端口与 namespace 重试、独立面板复用/就绪保护和许可证要求。其后同一 reviewer 已运行[固定原版四十图、布局及请求](../evidence/macos/original/temporal/README.md)。
