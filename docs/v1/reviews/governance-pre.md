# 服务治理独立前审

2026-12-31，governance_review。先独立追踪相邻 FlyEnv 的正式入口、子组件、系统效果和历史测试，发出四段清单后才接收主清单、核对 Rust 存量和处置。开始时在两仓运行 `git status --short --branch` 和 `git rev-parse HEAD`，原版 master 为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust main 为 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f`，两边均干净。复拍脚本在交换时出现，属于本轮，起点 dirty 为 `{}`。

下列 G1–G11 是五个目标各自需要核对的公共入口。模块小节补齐参数、侧效及例外。[双向计划](governance-plans-pre.md)关联每项来源、影响范围和两个断言。原版路径以 `../FlyEnv` 为根，C 指 `src/render/components`，F 指 `src/fork/module`，B、A、K 分别为 Server.BaseDir、AppDir、Cache，V 为完整版本，M 为主版本。审查依据为源码、历史 diff、测试断言和交换后核对的原版隔离复拍。本次前审未执行原版专项测试或实际启动这些服务。

## 入口、安装与失败边界

- G1　`src/render/core/{AppModules,type,ASide}.ts`、C/Aside/{Index,ServiceSwitch}.vue、各模块 Module.ts 和 aside.vue。服务治理在缓存与队列之后、邮件服务之前。Aside 的 allList 按 typeFlag 小写排序，先过滤平台、显隐，用户同类自定义项置前，无可见项则隐藏分类。内置按 Consul、etcd、R-Nacos、Temporal、Temporal CLI 排列，均有 service 与 tray，原版三个平台均注册。无同类插件，Podman 的映像和编排另有消费者。五个图标槽内 SVG 均 28，除 R-Nacos 内距 0 外均为 5，两个 Temporal 共用 temporal.svg。点击标题导航，开关不导航，运行着色跟随当前 path、version。版本初始化中、正在操作、无版本、未选择分别检查禁用和提示。
- G2　`src/render/core/Module.ts`、`Module/Module.ts`、`src/render/store/brew.ts`。模块显示触发扫描，隐藏有安装的模块触发停止。首次挂载有 current.version 默认服务，无则为版本管理，已打开页不因扫描自动跳走，会话内分模块保留 tab。扫描按 path 和 version 合并，保留 run、running，刷新静态勾选及备注。有效偏好保留，空或失效偏好改为首个有版本且 enable 的项并保存。另查 currentVersion 在无 current 时取首行的分支。覆盖空根、首进不点行、坏行、同版本不同路径、冷启动重开。版本文字仅发事件，五个 Index.vue 都未绑定手选，目标版本随行启动切换。
- G3　C/ServiceManager/{index.vue,setup.ts,customPath.vue,EXT/index.vue,EXT/store.ts}。工具栏依次为标题、自定义目录、模块工具、右侧刷新。列为版本 140、路径弹性、备注 140、环境 100、别名 120、服务 110、操作 100，末两列右固定。目录增改删、取消、关闭后重扫分别检查。路径点击打开目录，错误路径红色并有诊断，禁错误启动。备注双击或笔编辑，200 字上限、清空、回车或失焦保存、Esc 撤销。环境区分外部、受管与忙，按 bin 存别名。更多菜单在 macOS 仅有添加到环境变量、设置别名，Windows 另有删除。展开逐项点击，核实 PATH 两入口、别名实际命令、拒绝和重开。非当前行悬停显示启动，运行时停止/重启，操作中本行转圈并禁止同模块重入。
- G4　F/Version/index.ts、各 F 模块 allInstalledVersions、`src/fork/util/{Version,BinVersionCache}.ts`。Unix 取系统根、/opt、/opt/local、/usr、自定义目录和 which 的一层，以及 A 和匹配 Cellar 的两层。Windows 用 where.exe 和自定义、A。检查直接文件、bin、sbin，实路径去重。TaskQueue 运行各自命令，识别 2–5 段，versionFixed 数值降序，比较 1.9 和 1.10。保留独立失败的红行，核实启动实际程序。非空成功项按真实文件指纹复用，重开、替换、失败重试、并发请求和 60 秒扫描超时后的迟到结果都要核对。
- G5　C/VersionManager/{index.vue,setup.ts,static/index.vue,static/setup.ts}、`src/render/util/Brew.ts`。默认 Static，按模块保留会话来源。macOS 有小号分段和官网，单来源也保留分段。Windows 是标题、官网和 Static，Linux 没有 MacPorts 和官网。刷新图标在请求期间旋转禁用。Static 表头与行均 59，库名和进度弹性、版本 200、安装标志与操作各 120。库名复制原下载 URL，列表归一化降序。冷查由 F/Base/index.ts 一次 POST `https://api.one-env.com/api/version/fetch`，app 见各模块，os 为 mac、win 或 linux，arch 为 arm 或 x86，Windows 固定 x86，30 秒并沿用代理。失败回空，非空缓存 fetchVerion-<flag> 一小时。刷新和安装后命中缓存只重验包和对应 bin，同版本其他路径不能冒充该行已装。
- G6　`src/render/core/Module/{Module,ModuleStaticItem}.ts`、F/Base/index.ts 的 installSoft、C/ServiceManager/{delDialog.vue,VersionDeleteController.ts}。点击安装沿用行 URL，不另查版本。优先尝试缓存包，解包抛错后清理再 GET 一次，计数区分应用请求和传输重定向。离页重开按 URL、版本、bin 接回同一任务，同行忙，静态行没有专用取消按钮。原版只在已知总量时报告比例，检查空进度、未知总量、部分、完成和取消不发布。原版存在 code 0 携 false 或缓存解包未确认 bin 的误报，验收按正式目录、有效程序和刷新结果判断。卸载弹窗有备注，普通确认定位目录，受管目录才允许再次键入 Force Delete。核实取消、重复提交、换目录、删除前后身份、仅停目标、删除后刷新失败不重复删除。
- G7　C/VersionManager/{brew,port}/setup.ts、brew/Controller.ts、F/Brew/index.ts。管理器缺失、错误和空表分别验证。检查命令复制、授权时点、拒绝零执行、内嵌 PTY、升级检查、清理、取消、离页接回以及结束后重查目标行。批查询部分失败保留独立成功，不能用复制命令代替实际执行。只有前三个模块有 Homebrew，只有 Consul 有 MacPorts。三个模块的 tap 规则分别见下。
- G8　`src/render/core/Module/ModuleInstalledItem.ts`、F/Base/index.ts、`src/fork/util/ServiceStart.ts`。各模块默认独占，允许安装并存。启停合并请求，启动总预算含前置步骤共 360 秒。换版先成功停止再保存请求目标，停止失败或取消保留原选择与运行 PID，重启禁止继续。Unix Cellar 程序有非阻塞 unlink/link 尝试。Base 启动预清理、检查 B/pid 可写，再进入模块。默认 cwd 为 bin 所在目录，环境合并、追加 start-out/error，清旧模块 PID。早退提示只含本次错误，通常 2 秒存活并返回正 PID，记 B/<flag>/<flag>.pid 与 B/pid/<flag>.pid，尾部写失败仅诊断。Unix 停止默认 INT、10 秒，例外见各项。核实父子树归属、查询失败、同号无关 PID、信号后重新查询、失败保留和重试回收。分别检查启动失败和意外退出消息、过渡态、离页及迟到代次。
- G9　C/Conf/{index.vue,conf.vue,tool.vue,setup.ts}。均为原文编辑，不显示常用表单。无文件、无目标及 Unix 受限目录只读。按序验证定位、保存和 Cmd+S、恢复默认、导入、另存、可选文档。默认与导入先改变编辑器，核对显式保存前后磁盘，原版赋值可能导致保存被误判为未变。导入超过 5 MiB 拒绝，另存默认名 apache-custom.conf，过滤扩展依模块。核实取消、含等号和表外项、并发写入保护、搜索和滚动。写成功后仅对运行中的当前项约 800 ms 后安排重启，重启失败不抹去已写结果。除 R-Nacos 外，缺主文件才同时建主副本，已有手改文件不改写。
- G10　C/Log/{index.vue,setup.ts,tool.vue}。日志只读，缺文件提示且操作禁用。定位、刷新、清空、查找、追加监听与切换卸载分别验。读失败沿原版可请求辅助读取，macOS 清空失败直接提示。分开核对界面显示渠道和磁盘上实际标准流，长日志滚动、切版本后清空不得写错对象。
- G11　`src/main/core/{mcpToolMetadata,MCPTools}.ts`、F 各模块的 getConfigFiles/getLogFiles、`src/fork/BaseManager.ts` 与 ASide。核对托盘、侧栏、组启停、请求指定版本、后台非交互、应用退出和旧客户端。状态须与真实进程对应。模块专属指令、标准接口和旧协议分验，拒绝越界路径与失效身份。外部接口的配置及日志清单不能直接用来增加页面入口。

## 模块差异

五个页面分别核对 C 下同名目录的 Index.vue、Config.vue、Logs.vue、aside.vue 和对应 F 目录的 index.ts。各版本页 URL 中 GitHub 路径以下均相对 `https://github.com/`。

### Consul

- C1　`consul.navigation`、`consul.discovery`、`consul.sources`。服务、版本、配置、日志。程序和目录关键词均为 consul，执行 `consul version` 取 v 后数字。app 为 consul，官网 `https://developer.hashicorp.com/consul/install`，行名 Consul-V，K/consul-V.zip 直接解至 A/consul/V/consul。
- C2　`consul.packages`。第一次有 Brew、列表空且未标记 consulBrewInitiated 时，异步 addTap hashicorp/tap 与首次查 consul 并行，回调记已尝试，新增返回 2 才再尝试拉取。不可让独立查询因 tap 失败失去结果。MacPorts 匹配 `^consul\d*$`、原版服务网格描述及 /opt/local/bin/<name> 的真实 version，同版本才标已装。核实复制和 PTY 中 clean、install 或 uninstall --follow-dependents 顺序。
- C3　`consul.files`、`consul.server-lifecycle`。仅有主版本时使用 B/consul/consul-M.json 和 consul-M.default，后者没有 .json。模板启用 server 和 ui_config.enabled，bootstrap_expect 为 1，client_addr 为 127.0.0.1，Windows 另用 boltdb。运行 `agent`，依次传 config-file、data-dir、log-file、bind、pid-file。原版取首选物理 IPv4，其次可用接口，最后回环。日志页只显示 consul.log。Unix INT 最多 60 秒，覆盖 16 秒延迟、快速退出、超时后继续持有同一 PID 与端口再重试。
- C4　`consul.web`、`consul.consumers`。任一行运行才显示网页、目录路径、编辑。网页从当前主版本 JSON 读 ports.http，Number 转换后须为 1–65535 整数，缺失或无效回退 8500，打开回环 /ui/。C/Consul/setup.ts 按 bin 持久化 flyenv-consul-storage-dir，目录默认 B/consul/consul-M-data。点击路径打开，选目录取消不写，提交后下次启动生效。aside.vue 的 startExtParam 必须用本次目标的 bin、M。切换或启动组指向其他版本时不能拿上一项的目录。

### etcd

- E1　`etcd.navigation`、`etcd.discovery`、`etcd.sources`、`etcd.packages`。C/Etcd 注册 label 为 Etcd，页面标题和侧栏为 etcd，后端确为 F/ETCD。五个一级页依次为服务、版本、配置、日志、错误日志，无运行网页。程序和 Cellar 关键词为 etcd，`etcd --version` 取 etcd Version 后数字。app 和配方为 etcd，无专属 tap。官网 etcd-io/etcd/releases。行名 etcd-V，K/etcd-V.zip 解包提升子目录到 A/etcd/V，保留配套发行文件。
- E2　`etcd.files`、`etcd.server-lifecycle`、`etcd.consumers`。打开配置或启动时初始化共享 B/etcd/etcd.yaml 与 .yaml.default，打开配置不依赖已选版本。name 为 etcd-flyenv-test，监听 0.0.0.0 的 2379 和 2380，通告回环，日志 info、stdout。原版只传 --config-file 和主文件，未另传 data-dir，默认成员数据可能在 bin 目录。旧库以真实客户端读回既有键值核对。Unix TERM 最多 10 秒。start-out 与 start-error 各用完整版本，外部无版本时仍返回两份配置，不列日志。

### R-Nacos

- R1　`rnacos.navigation`、`rnacos.discovery`、`rnacos.sources`、`rnacos.packages`。四个一级页。程序 rnacos，`--version` 识别不区分大小写的 rnacos 和可选 v。Cellar 关键词、配方及 app 均为 r-nacos。Brew 每次查询先列 tap，缺失先加 r-nacos/r-nacos，再查 r-nacos，失败向该查询传播。官网 r-nacos/r-nacos/releases。行名 R-Nacos-V，K/rnacos-V.tgz 解至 A/rnacos/V/rnacos，macOS 解包后处理该二进制的隔离属性，Windows 用 zip。
- R2　`rnacos.files`、`rnacos.server-lifecycle`。配置页创建 B/rnacos/rnacos.env，中文与英文初始化注释带真实 data 路径。恢复取 static/tmpl/rnacos[.zh].env，数据目录注释留空，模板读取失败有内嵌回退。导出扩展 env，文档 `https://r-nacos.github.io/docs/env_config/`。直接启动不先创建 env，缺文件仍传 `-e <env>`。已有文件逐行 trim、过滤空和 #，首个等号切分，保留空值和内等号，重复项后者覆盖，始终设置 RNACOS_DATA_DIR 为 B/rnacos/data。1.5 秒存活，默认 INT。日志页二级为日志、错误日志，按版本分流。
- R3　`rnacos.web`、`rnacos.consumers`。运行时网页仅读 B/rnacos/rnacos.conf，`src/shared/ServiceWebAddress.ts` 取首个 RNACOS_HTTP_CONSOLE_PORT，允许带引号，非法则回退 10848，路径 /rnacos/。让 .env 与 .conf 值不同，分别验启动、点击计算和真正打开。外部配置名 R-Nacos Env，日志枚举目录的 rnacos-*.log。

### Temporal

- T1　`TM1`、`temporal.discovery`、`TM2`。四页，程序 temporal-server，Cellar 关键词 temporal，`--version` 识别 version 后数字。仅 Static，app 为 temporal，官网 temporalio/temporal/releases，行名 Temporal-V，K/temporal-V.tar.gz 解至 A/temporal/V/temporal-server。与 CLI 均在缺目标时尝试提升一层，Unix chmod 0755，macOS 尽力处理隔离属性，再执行 --version。Windows 用 zip、.exe。
- T2　`TM3`。F/Temporal/util.ts 在 Unix 补齐绝对根，YAML 文件内规范斜线。全高编辑器分 Server 和 UI，按路径变更监听，进度 200 不代表终态。Server 需版本，B/temporal/config/temporal-vV.yaml 及 .default，data/default.db 和 visibility.db 双 SQLite 及自动 setup，默认 7233、7243。UI 独立初始化 temporal-ui.yaml 和 .default，回环 7233、8233。文档 `https://docs.temporal.io/`。日志顺序 server-out、server-error、ui-out、ui-error，前两项按版本，后两项使用 temporal-ui-start-*.log。无版本仅后两项，切换后保留仍存在的选项。
- T3　`TM5`。主程序使用 `--config-file <绝对文件> start`。成功后异步查 A/temporal-cli，子目录按逆字典序找首个有 temporal 的项，执行 `operator namespace create --namespace default --address 127.0.0.1:7233`。每次先等 3 秒，最多 3 次，already exist 视为成功。缺 CLI 跳过，失败仍保留主服务。测先前未打开、隐藏和未选 CLI、两套不同版本、启动后很快停止，禁止迟到任务作用于其他实例。
- T4　`TM6`。只有服务运行时显示网页，加载中禁点、居中转圈，失败红色并报告错误，允许重试。点击先看 A/temporal-ui/ui-server 和可选 version.txt，已安装不查网。缺失才 GET `https://api.github.com/repos/temporalio/ui-server/releases/latest`，匹配 ui-server_<去v版本>_<darwin|linux|windows>_<arm64|amd64>.tar.gz 和 browser_download_url，优先用缓存，写 version.txt，UI 的 --version 失败不阻断。缺资产、下载失败、进度和重复点击分验。启动仅用 `-r <B/temporal> -c config -e temporal-ui start`，成功后重读首个去空格后以 port: 开头的行，取末段，回退 8233，打开回环根路径。
- T5　`TM7`。确认已有 UI PID 的命令与归属才复用并登记。读取或查询失败、活 PID 归属未知、根消失但子进程仍存时不盲目再开。独立 UI 有 temporal-ui.pid，丢登记可按 ui-server 名结合可执行文件及配置路径恢复。Unix 对确认的根发 INT，重新核实整棵树退出。停止父服务先停 UI，失败不继续，单独停 UI 保留父登记。应用退出同时核对父、面板与另一个 CLI 服务。外部仅列实际存在的配置，日志按两路主服务和两路 UI 返回。

### Temporal CLI

- L1　`temporal-cli.navigation`、`temporal-cli.discovery`、`temporal-cli.sources`。四页，独立模块 temporal-cli，程序和 Cellar 关键词是 temporal。按 --version 的 version 后数字提取。仅 Static，app 为 temporal-cli，官网 temporalio/cli/releases，行名 Temporal-CLI-V，K/temporal-cli-V.tar.gz 解至 A/temporal-cli/V/temporal。避免把父服务二进制当成 CLI。
- L2　`temporal-cli.files`。按完整版本初始化 B/temporal-cli/temporal-cli-vV.conf 和 .default，未选择时不发送空文件请求。文档 `https://docs.temporal.io/cli`。F/TemporalCli/util.ts 的默认值按顺序为回环 ip、port 7233、http-port 7243、回环 ui-ip、ui-port 8233、db-filename 指向 data/dev.db、log-level info、log-format text、headless false。日志页仅 start-out。
- L3　`TM4`、`temporal-cli.consumers`。用 `server start-dev`，逐行 trim，按首等号切分并修剪键和值，跳过空键值、注释和无等号行。保留重复参数顺序、内等号及 --headless=false。运行时读当前配置首个 ui-port 前缀行，取最后一段等号后的值，缺省 8233，打开回环根路径，无伴随 UI 安装。区分网页解析、启动解析和实际监听。独立 PID 和组控，外部仍列 start-error，作为 T3 引导工具不应启动开发服务。

## 历史依据与实窗对照

运行过 `git log -- <path>`、`git log -S <symbol> --all -- <path>`、`git log --all --diff-filter=D` 和对应 `git show`。原版 817241a3 缓存有效版本探测。292a6cb0 将 Consul 目录从当前项改为本次启动目标，34b874db 加入运行态网页并收窄工具显隐，1e1782a4 将 Consul 优雅停止延长至 60 秒。b303f14f 的控制台改为读 rnacos.conf。Temporal 的 b33b8c59 改为绝对配置文件，d713dc4b 避免 CLI 空路径触发权限，e583eb43 与 0692031e 排除配置和安装中的进度回调，d3c26164 指定 GitHub 最新 UI 资产，f84aed13 收紧面板复用、独立登记、退出与失败重试。

- 当前 `scripts/consul-stop-test.ts` 断言 16 秒和快速退出、超时两份登记及活进程保留。`scripts/renderer-operation-boundaries-test.ts` 覆盖侧栏禁用原因和控制器归属。
- 885e2c2b 删除的脚本最后存在于 `043533fa41973ca81e9bb3863a99314fb637bbe3`。该提交 `scripts/service-web-panel-test.ts` 明确验证 R-Nacos 的 .conf、引号和回退、Consul 的 JSON 及 /ui/。`scripts/temporal-module-test.ts` 核绝对路径、双库、主程序参数、面板来源与状态，`scripts/temporal-cli-module-test.ts` 核初始参数、空值和内等号。旧用例的源码字符串断言以固定 HEAD 的实际行为为准，不能恢复已删调试日志作为验收条件。
- 同一提交 `scripts/postgresql-pgadmin4-test.ts` 第 1085–1092 行明确排除 Consul 扩展参数读取旧 currentVersion。`scripts/bin-version-cache-test.ts` 将 Consul 同步探测限定于 MacPorts 查询。`scripts/service-spawn-smoke.ts` 包含 etcd 3.6.1 样本。

`src/render/style/index.scss` 中侧栏为 280 或 45，窗口宽度 ≤960 且未手动展开时折叠，一级组选项左外距增加 20。主区内距 8/14/0，一级按钮 28，组内距 4、边框 1、间距 2。正文内距 20/8/20/0，卡头内距 14/12。正式路径还需核对 Main、语言提供器、工具栏、滚动容器和侧栏选中行。在有效最窄、断点两侧、常宽、宽屏、明暗、中英及有数据状态比较完整图标前景、点击框、文字和末行。空页不能代替实际展开、确认、取消、回到目标页。

交换后抽查 `tests/parity/original-renderer/governance-captures.cjs` 生成的 1200×800 英文浅色原版样本和 composer-renderer.log。卡片左上为 (294,78)，宽 884，高 702。卡头 59，服务表头约 53.2，行高 53，Static 表头及行 59。五个模块实际菜单均为 Add To PATH、Set Alias。运行网页按钮的点击框依次为 Consul 36×26、R-Nacos 26×26、Temporal 40×26、CLI 36×26，内部 SVG 均 20×20。Temporal 的 scoped 高度 32 被共享样式覆盖，采用渲染实值。etcd 运行时仅有目录工具。单行侧栏、注入文件和预置版本只支持该状态的几何与菜单对照，不能证明分类顺序、真实首次扫描、端口及服务启动。

## 交换与处置核验

主执行者逐项接受 G1–G11 与模块清单，选择复用 managedServicePages 和既有文件、服务、下载、包终端。交换后运行五个目标的 `python3 scripts/check-migration.py --plan module.<flag>`，从各 `src/modules/*/Module.tsx` 及 `crates/modules/{consul,etcd,rnacos,temporal}/src` 对照 Rust 起点。governance_review 对[36 项前审计划](governance-plans-pre.md)给出 **APPROVED**，结论限以下处置。该审查不确认实现或平台已经通过。

1. 正式页复用前核实 G1–G3。起点 etcd 的首次选择选项和两个 Temporal 的版本文字交互与其他服务不完全相同，须逐入口核对。主清单中的多版本并行限安装共存和独立任务，五项各自仍为独占服务。C4 的页面目录及链接按当前选择计算，启动扩展参数始终用请求目标。保留已有目录授权边界，未经登记的导入目录处理不能给所有停服行额外添加编辑入口。
2. G5–G7、T4 的原版来源与 Rust 真实可达调用已反查。Rust 起点 `crates/modules/consul/src/packages.rs` 关于远端校验清单的旧注释与 3cca3746 删除的代码不一致。五个 Publisher 都没有覆写 `crates/core/src/download/managed_zip.rs` 的 download_archive 去取远端摘要。主执行者已接受修正，禁止额外请求 HashiCorp SHA256SUMS、GitHub digest、统计或版本目录。保留原有可信来源、归档边界、身份、权限、受管凭据与本地指纹。T4 缺 UI 的 latest 与资产请求单列。用正常成功但夹带一次额外请求的反例验证记录能识别偏差。
3. G8–G11 按 AGENTS.md 的“涉及既有安全保护、数据保护或强制平台约束的冲突，保留相关保护”逐项标明差异。起点已有版本指纹、目录和文件身份、保存 revision、受管删除、权限确认、网关范围及实际就绪检查。保留其适用范围，不得用同一个理由扩大权限、改变无关模块或新增失败条件。桌面旧根优先衔接，测试私有根和受管/外部安装分开。空根不预建业务数据，旧根标记用真实客户端读回。数据目录替换、同端口其他进程、服务失败后重试分别核对。
4. C3 首选 IP 和 E2 原版通配监听与起点回环边界冲突，保留受限运行，模板原文与运行快照分别取证。R2 缺文件直启不先写用户 env，受限环境及私有快照按现有约束处理。C4、R3、T4、L3 区分原版点击端口计算与起点 PID、代次和监听者检查。配置指向另一进程时不能借改端口绕过已有保护。原版与受保护行为冲突时记录差异和拒绝效果。
5. T3 原版逆字典序与固定 7233 对照起点 `temporal/src/service.rs` 数值排序、受管 CLI、所属 gRPC 及代次核验。仅在可用且已核实身份的范围内恢复顺序，不能向无关进程写入命名空间。T4 补原版旧安装发现，发现文件不等于接管或可删。服务停机、面板失败、可选引导和已安装主程序分开给结论。
6. 后审需核实每项双向实测、变更文件、原版同状态截图和系统结果。条件组重点核实嵌套交互、长内容重排、持久库和 Temporal 的可选依赖。公共探针不能替代各目标入口。macOS arm64 单独收证，Windows、Linux 按实际实现和验证状态登记，未验不得签结。

计划写入后再次运行五次 `--plan`，依次识别 8、7、8、7、6 项。原始清单尚缺 23 个新增行为，原 TM4 仍因文档同名归入 Temporal。实施时须将 TM4 和同包内其他 CLI 行为显式绑定 `acceptanceTarget = module.temporal-cli`，其余 TM 行为归主服务。在内存补入计划行并调用 `migration_acceptance.related_items` 已核实该分配。另以 `migration_parity.read_plans` 及原版 Git 树校验 36 项的唯一路径引用、72 个不同的断言 ID 与每目标 14 类覆盖。以上只核对前审计划，后续仍需实际写回行为、证据和验收索引。
